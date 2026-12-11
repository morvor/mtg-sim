//! `arena-replay`: compares our engine with MTG Arena's game rules engine on recorded games.
//!
//! ```text
//! mtg-tools arena-replay <log or replay json>... [--grp-map FILE]... [--every-state] [--verbose]
//! ```
//!
//! A record (an Arena client log, or a 17lands replay export) is one player's view of
//! one or more games: the GRE's state messages, a full state followed by diffs. A whole
//! game isn't determined by it (hidden hands and libraries, unlogged shuffles and
//! opponent choices, auto-passing), so this verifies segments anchored on Arena's own
//! states (`docs/agents/reports/arena-logs-1.md`):
//!
//! * **static** — at the first state of each turn (no until-end-of-turn effects can be
//!   live, nothing has resolved yet), every permanent is placed on our battlefield as
//!   Arena has it (controller, owner, tapped, damage, +1/+1 and loyalty counters,
//!   attachments); characteristics are computed and compared (power/toughness, types,
//!   supertypes, subtypes, colors) for every *real* permanent (see `build.rs` for what a
//!   proxy is and which objects are left uncompared).
//! * **combat** — for each combat damage step, the battlefield and combat (attackers,
//!   their targets, blockers) before it are rebuilt, our damage step runs with Arena's
//!   damage assignment, and life totals, damage dealt to creatures, creatures that died
//!   (state-based actions) and triggered abilities put on the stack (by source) are
//!   compared.
//!
//! Nothing personal is printed: no player names, screen names or account ids, and match
//! ids only as a short index.

pub mod build;
pub mod cards;
pub mod checks;
pub mod log;
pub mod state;

#[cfg(test)]
mod tests;

use cards::{CardMap, Coverage, Via};
use checks::{DamageStep, Outcome};
use log::Item;
use serde_json::Value;
use state::{obj, Annotation, ArenaState};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

/// Counts of one kind of check.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub run: usize,
    pub passed: usize,
    pub diverged: usize,
    pub skipped: BTreeMap<String, usize>,
    /// Objects/quantities compared in the checks run.
    pub compared: usize,
}

impl Tally {
    fn add(&mut self, o: &Outcome) {
        match o {
            Outcome::Passed { compared } => {
                self.run += 1;
                self.passed += 1;
                self.compared += compared;
            }
            Outcome::Diverged { compared, .. } => {
                self.run += 1;
                self.diverged += 1;
                self.compared += compared;
            }
            Outcome::Skipped(r) => {
                *self.skipped.entry(r.clone()).or_default() += 1;
            }
        }
    }
    fn skipped_total(&self) -> usize {
        self.skipped.values().sum()
    }
    fn line(&self) -> String {
        let mut s = format!(
            "run {} (passed {}, diverged {}; {} values compared), skipped {}",
            self.run,
            self.passed,
            self.diverged,
            self.compared,
            self.skipped_total()
        );
        if !self.skipped.is_empty() {
            let mut v: Vec<_> = self.skipped.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1));
            let parts: Vec<String> = v.iter().map(|(k, n)| format!("{n} {k}")).collect();
            s.push_str(&format!(" [{}]", parts.join("; ")));
        }
        s
    }
}

/// A divergence found.
#[derive(Clone, Debug)]
pub struct Divergence {
    pub check: &'static str,
    pub turn: u32,
    pub step: String,
    pub diffs: Vec<String>,
}

/// One game's results.
#[derive(Clone, Debug, Default)]
pub struct GameReport {
    pub label: String,
    pub messages: usize,
    pub snapshots: usize,
    pub full_states: usize,
    pub gaps: usize,
    pub client_messages: usize,
    /// The logging player's messages to the GRE by type (`PerformActionResp`, ...).
    pub client_types: BTreeMap<String, usize>,
    pub turns: u32,
    /// Card and token ids seen, with whether the object is a basic land by its types.
    pub card_ids: BTreeMap<u32, bool>,
    pub coverage: Coverage,
    pub coverage_base: Option<Coverage>,
    /// Battlefield objects seen at static checks: real vs proxy reasons.
    pub proxies: BTreeMap<String, usize>,
    /// The proxies' full reasons (with card names or ids), for `--verbose`.
    pub proxy_details: BTreeMap<String, usize>,
    pub static_checks: Tally,
    /// `--every-state`: the static check at later states of each turn.
    pub static_more: Tally,
    /// What the combat checks run involved (blocks, deaths, triggers, keywords, ...).
    pub combat_features: BTreeMap<&'static str, usize>,
    pub combat_checks: Tally,
    pub divergences: Vec<Divergence>,
}

/// One GRE state message with the state after it.
struct Step {
    post: ArenaState,
    anns: Vec<Annotation>,
    new_game: bool,
    gap: bool,
    full: bool,
}

/// Replays one record; returns a report per game.
#[cfg(test)]
pub fn replay(rec: &log::Record, cards: &CardMap, base: Option<&CardMap>) -> Vec<GameReport> {
    replay_with(rec, cards, base, false)
}

/// The board as the static check sees it, to check each distinct board once.
fn board_signature(s: &ArenaState) -> String {
    let mut out = String::new();
    for id in s.battlefield() {
        let o = &s.objects[&id];
        out.push_str(&format!(
            "{id}:{:?}:{:?}:{:?}:{:?}:{:?};",
            obj::grp(o),
            obj::stat(o, "power"),
            obj::stat(o, "toughness"),
            o.get("cardTypes"),
            o.get("subtypes")
        ));
    }
    for (id, a) in &s.persistent {
        out.push_str(&format!("a{id}:{:?};", a.affected));
    }
    out
}

/// Runs one check. A panic (of our engine on a state it doesn't expect, or of this tool on
/// a malformed record) is reported as a divergence to look into instead of ending the run.
fn guarded(check: impl FnOnce() -> Outcome) -> Outcome {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(check)) {
        Ok(o) => o,
        Err(e) => {
            let msg = e
                .downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| e.downcast_ref::<String>().cloned())
                .unwrap_or_else(|| "(no message)".into());
            Outcome::Diverged {
                compared: 0,
                diffs: vec![format!("the check panicked: {msg}")],
            }
        }
    }
}

/// What a record says of itself, for each of its games.
struct RecordFacts {
    /// Objects carry abilities and colors (not a sanitized capture).
    complete: bool,
    synthetic: bool,
    every_state: bool,
}

/// [`replay`]; with `every_state`, the static check also runs at every later state with a
/// new board, an empty stack and nobody in combat ("static+").
pub fn replay_with(
    rec: &log::Record,
    cards: &CardMap,
    base: Option<&CardMap>,
    every_state: bool,
) -> Vec<GameReport> {
    // A record whose objects never carry abilities or colors has been cut down (a
    // sanitized capture): proxies, tokens and colors can't be judged from it.
    let objs = record_objects(rec);
    let facts = RecordFacts {
        complete: objs
            .iter()
            .any(|o| o.get("uniqueAbilities").is_some() || o.get("abilities").is_some())
            && objs.iter().any(|o| o.get("color").is_some()),
        synthetic: rec.synthetic,
        every_state,
    };
    drop(objs);
    let mut games: Vec<GameReport> = Vec::new();
    let mut match_ids: Vec<String> = Vec::new();
    // The states after each state message of the game being read, in order: one game at a
    // time, as a long log holds thousands of states.
    let mut steps: Vec<Step> = Vec::new();
    let mut client_counts: Vec<BTreeMap<String, usize>> = Vec::new();
    let mut state = ArenaState::default();
    let mut clients_since: BTreeMap<String, usize> = BTreeMap::new();
    for it in &rec.items {
        match it {
            Item::Gre(m) => {
                let Some(gsm) = m.get("gameStateMessage") else {
                    continue;
                };
                let a = state.apply(gsm);
                if a.new_game && !steps.is_empty() {
                    games.push(replay_game(
                        &steps,
                        &client_counts,
                        &mut match_ids,
                        cards,
                        &facts,
                    ));
                    steps.clear();
                    client_counts.clear();
                }
                let anns = gsm["annotations"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(Annotation::from_json)
                    .collect();
                steps.push(Step {
                    post: state.clone(),
                    anns,
                    new_game: steps.is_empty(),
                    gap: a.gap,
                    full: a.full,
                });
                client_counts.push(std::mem::take(&mut clients_since));
            }
            Item::Client(p) => {
                let ty = p["type"]
                    .as_str()
                    .unwrap_or("?")
                    .trim_start_matches("ClientMessageType_")
                    .to_string();
                *clients_since.entry(ty).or_default() += 1;
            }
        }
    }
    if !steps.is_empty() {
        games.push(replay_game(
            &steps,
            &client_counts,
            &mut match_ids,
            cards,
            &facts,
        ));
    }
    for g in &mut games {
        g.coverage = coverage(&g.card_ids, cards);
        g.coverage_base = base.map(|b| coverage(&g.card_ids, b));
    }
    games
}

/// Checks one game: `steps` are its states, the first starting it.
fn replay_game(
    steps: &[Step],
    client_counts: &[BTreeMap<String, usize>],
    match_ids: &mut Vec<String>,
    cards: &CardMap,
    facts: &RecordFacts,
) -> GameReport {
    let first = &steps[0].post;
    let mid = first.match_id.clone().unwrap_or_default();
    let k = match match_ids.iter().position(|m| *m == mid) {
        Some(k) => k,
        None => {
            match_ids.push(mid);
            match_ids.len() - 1
        }
    };
    let mut g = GameReport {
        label: format!("match {} game {}", k + 1, first.game_number),
        ..Default::default()
    };
    let mut checked_turns: BTreeSet<u32> = BTreeSet::new();
    let mut last_board = String::new();
    // Life gained and lost by each seat so far this turn.
    let mut life_turn: (u32, BTreeMap<u32, (u32, u32)>) = (0, BTreeMap::new());
    let empty = ArenaState::default();
    for i in 0..steps.len() {
        let st = &steps[i];
        let nc: usize = client_counts[i].values().sum();
        g.messages += 1 + nc;
        g.client_messages += nc;
        for (k, n) in &client_counts[i] {
            *g.client_types.entry(k.clone()).or_default() += n;
        }
        g.snapshots += 1;
        g.full_states += st.full as usize;
        g.gaps += st.gap as usize;
        g.turns = g.turns.max(st.post.turn.turn_number);
        for o in st.post.objects.values() {
            if matches!(obj::kind(o), "Card" | "Token") {
                if let Some(id) = obj::grp(o) {
                    let basic = cards::basic_land(o).is_some();
                    let e = g.card_ids.entry(id).or_insert(basic);
                    *e |= basic;
                }
            }
        }
        let pre = if st.new_game || i == 0 {
            &empty
        } else {
            &steps[i - 1].post
        };
        if !checks::two_player(&st.post) {
            continue;
        }
        let life_before = life_turn.1.clone();
        if life_turn.0 != st.post.turn.turn_number {
            life_turn = (st.post.turn.turn_number, BTreeMap::new());
        } else {
            for seat in [1u32, 2] {
                if let (Some(a), Some(b)) = (pre.life(seat), st.post.life(seat)) {
                    let e = life_turn.1.entry(seat).or_default();
                    let gained = b.saturating_sub(a).max(0);
                    let lost = a.saturating_sub(b).max(0);
                    e.0 = obj::count(i64::from(e.0).saturating_add(gained));
                    e.1 = obj::count(i64::from(e.1).saturating_add(lost));
                }
            }
        }
        if !facts.complete || facts.synthetic || st.post.incomplete {
            let why = if facts.synthetic {
                "synthetic record"
            } else if !facts.complete {
                "record without object abilities or colors (sanitized)"
            } else {
                "messages missing since the last full state"
            };
            let tn = st.post.turn.turn_number;
            if tn > 0 && checked_turns.insert(tn) {
                g.static_checks.add(&Outcome::Skipped(why.into()));
            }
            if !st.new_game && checks::enters_damage_step(pre, &st.post) {
                g.combat_checks.add(&Outcome::Skipped(why.into()));
            }
            continue;
        }
        // (A) the first state of each turn.
        let tn = st.post.turn.turn_number;
        if tn > 0
            && !checked_turns.contains(&tn)
            && st.post.turn.phase.as_deref() == Some("Beginning")
            && !st.anns.iter().any(|a| a.is("ResolutionStart"))
        {
            checked_turns.insert(tn);
            let (placed, uncertain) = build::classify(&st.post, cards);
            for (id, p) in &placed {
                let k = match p {
                    // Real, but not compared (or not all of it): say so, so that the
                    // number of real permanents doesn't overstate what was compared.
                    build::Placed::Real { .. } if p.derived() => {
                        "real, not compared (token copy or token from Arena's characteristics)"
                            .to_string()
                    }
                    build::Placed::Real { name, .. } if uncertain.contains_key(id) => {
                        let r = &uncertain[id];
                        *g.proxy_details
                            .entry(format!("{name}: P/T not compared: {r}"))
                            .or_default() += 1;
                        format!("real, P/T not compared: {r}")
                    }
                    build::Placed::Real { .. } => "real".to_string(),
                    build::Placed::Proxy { reason } => {
                        *g.proxy_details.entry(reason.clone()).or_default() += 1;
                        format!("proxy: {}", checks::reason_kind(reason))
                    }
                };
                *g.proxies.entry(k).or_default() += 1;
            }
            let o = guarded(|| checks::static_check(&st.post, cards));
            if let Outcome::Diverged { diffs, .. } = &o {
                g.divergences.push(Divergence {
                    check: "static",
                    turn: tn,
                    step: st.post.turn.step_name(),
                    diffs: diffs.clone(),
                });
            }
            g.static_checks.add(&o);
            last_board = board_signature(&st.post);
        } else if facts.every_state && tn > 0 && st.post.ids_in("Stack").is_empty() {
            let in_combat = st.post.battlefield().iter().any(|id| {
                let o = &st.post.objects[id];
                o.get("attackState").and_then(Value::as_str) == Some("AttackState_Attacking")
                    || o.get("blockState").and_then(Value::as_str) == Some("BlockState_Blocking")
            });
            let sig = board_signature(&st.post);
            if !in_combat && sig != last_board {
                last_board = sig;
                let o = guarded(|| checks::static_check(&st.post, cards));
                if let Outcome::Diverged { diffs, .. } = &o {
                    g.divergences.push(Divergence {
                        check: "static+",
                        turn: tn,
                        step: st.post.turn.step_name(),
                        diffs: diffs.clone(),
                    });
                }
                g.static_more.add(&o);
            }
        }
        // (B) entering a combat damage step.
        if !st.new_game && checks::enters_damage_step(pre, &st.post) {
            let mut window: Vec<&Annotation> = st.anns.iter().collect();
            let mut end = &st.post;
            for nx in steps.iter().skip(i + 1) {
                // Until a player acts or something resolves (annotations, when the record
                // has them; anything leaving the stack, when it doesn't) or the step ends.
                let stack_before: BTreeSet<u32> = end.ids_in("Stack").into_iter().collect();
                let left_stack = stack_before
                    .iter()
                    .any(|x| !nx.post.ids_in("Stack").contains(x));
                if nx.new_game
                    || nx.post.turn.step_name() != st.post.turn.step_name()
                    || nx.post.turn.turn_number != tn
                    || left_stack
                    || nx
                        .anns
                        .iter()
                        .any(|a| a.is("ResolutionStart") || a.is("UserActionTaken"))
                {
                    break;
                }
                window.extend(nx.anns.iter());
                end = &nx.post;
            }
            let d = DamageStep {
                pre,
                post: &st.post,
                window,
                end,
                life_history: life_before,
            };
            let mut features = Vec::new();
            let o = guarded(|| checks::combat_check_with(&d, cards, &mut features));
            if !matches!(o, Outcome::Skipped(_)) {
                for f in features {
                    *g.combat_features.entry(f).or_default() += 1;
                }
            }
            if let Outcome::Diverged { diffs, .. } = &o {
                g.divergences.push(Divergence {
                    check: "combat",
                    turn: tn,
                    step: st.post.turn.step_name(),
                    diffs: diffs.clone(),
                });
            }
            g.combat_checks.add(&o);
        }
    }
    g
}

/// Mapping coverage of a game's card and token ids.
fn coverage(ids: &BTreeMap<u32, bool>, cards: &CardMap) -> Coverage {
    let mut c = Coverage {
        ids: ids.len(),
        ..Default::default()
    };
    for (id, basic) in ids {
        let via = if let Some((_, v)) = cards.direct(*id) {
            Some(v)
        } else if cards.inferred.contains_key(id) {
            Some(Via::TitleId)
        } else if *basic {
            Some(Via::BasicLand)
        } else {
            None
        };
        if let Some(v) = via {
            *c.mapped.entry(v).or_default() += 1;
        }
    }
    c
}

/// Every game object in a record's state messages (to learn title ids from).
fn record_objects(rec: &log::Record) -> Vec<&Value> {
    let mut out = Vec::new();
    for it in &rec.items {
        if let Item::Gre(m) = it {
            for o in m["gameStateMessage"]["gameObjects"]
                .as_array()
                .into_iter()
                .flatten()
            {
                out.push(o);
            }
        }
    }
    out
}

/// The command line.
#[derive(Debug, Default, PartialEq)]
pub struct Args {
    pub files: Vec<PathBuf>,
    pub maps: Vec<PathBuf>,
    pub verbose: bool,
    pub every_state: bool,
}

/// Parses the command line; `None` when it isn't valid (no record, an unknown option,
/// `--grp-map` without a file).
pub fn parse_args(args: &[String]) -> Option<Args> {
    let mut out = Args::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--grp-map" => out.maps.push(PathBuf::from(it.next()?)),
            "--verbose" | "-v" => out.verbose = true,
            "--every-state" => out.every_state = true,
            a if a.starts_with("--") => return None,
            a => out.files.push(PathBuf::from(a)),
        }
    }
    (!out.files.is_empty()).then_some(out)
}

pub fn run(args: &[String]) {
    let Some(Args {
        files,
        maps,
        verbose,
        every_state: every,
    }) = parse_args(args)
    else {
        eprintln!(
            "usage: mtg-tools arena-replay <log or replay json>... [--grp-map FILE]... \
             [--every-state] [--verbose]"
        );
        std::process::exit(2);
    };
    let mut cards = CardMap::with_scryfall();
    for m in &maps {
        match cards.load_extra(m) {
            Ok(n) => println!("grp map {}: {n} ids", m.display()),
            Err(e) => eprintln!("{e}"),
        }
    }
    let mut base = if maps.is_empty() {
        None
    } else {
        Some(CardMap::with_scryfall())
    };
    // Two passes, with one record in memory at a time (a parsed log takes some twenty
    // times its size): the first learns title ids from every record, the second replays
    // each record.
    let mut readable = Vec::new();
    for f in &files {
        match log::read(f) {
            Ok(r) => {
                let objs = record_objects(&r);
                cards.learn(&objs);
                if let Some(b) = base.as_mut() {
                    b.learn(&objs);
                }
                readable.push(f);
            }
            Err(e) => eprintln!("{}: {e}", f.display()),
        }
    }
    let mut total = GameReport::default();
    for f in readable {
        let rec = match log::read(f) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {e}", f.display());
                continue;
            }
        };
        let rec = &rec;
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        let games = replay_with(rec, &cards, base.as_ref(), every);
        println!(
            "== {name}: {} items ({} JSON values ignored, {} unreadable){}: {} game(s)",
            rec.items.len(),
            rec.other_json,
            rec.bad_json,
            if rec.synthetic { " [synthetic]" } else { "" },
            games.len()
        );
        for g in &games {
            println!(
                "  {}: {} messages ({} state, {} full, {} client), {} turns{}",
                g.label,
                g.messages,
                g.snapshots,
                g.full_states,
                g.client_messages,
                g.turns,
                if g.gaps > 0 {
                    format!(", {} gaps in state ids", g.gaps)
                } else {
                    String::new()
                }
            );
            print!("    mapping: {}", g.coverage.line());
            if let Some(b) = &g.coverage_base {
                print!(" (without --grp-map: {})", b.line());
            }
            println!();
            if !g.proxies.is_empty() {
                let parts: Vec<String> =
                    g.proxies.iter().map(|(k, n)| format!("{k} {n}")).collect();
                println!("    permanents at static checks: {}", parts.join(", "));
            }
            println!("    static: {}", g.static_checks.line());
            if every {
                println!("    static+: {}", g.static_more.line());
            }
            println!("    combat: {}", g.combat_checks.line());
            if !g.combat_features.is_empty() {
                let parts: Vec<String> = g
                    .combat_features
                    .iter()
                    .map(|(k, n)| format!("{k} {n}"))
                    .collect();
                println!("      involving: {}", parts.join(", "));
            }
            for d in &g.divergences {
                println!("    DIVERGED {} turn {} {}:", d.check, d.turn, d.step);
                for x in &d.diffs {
                    println!("      {x}");
                }
            }
            if verbose {
                println!("    card ids: {:?}", g.card_ids.keys().collect::<Vec<_>>());
                if !g.client_types.is_empty() {
                    println!("    client messages: {:?}", g.client_types);
                }
                for (r, n) in &g.proxy_details {
                    println!("    proxy x{n}: {r}");
                }
            }
            merge(&mut total, g);
        }
    }
    println!("== total: {}", total.label);
    println!("  static: {}", total.static_checks.line());
    if every {
        println!("  static+: {}", total.static_more.line());
    }
    println!("  combat: {}", total.combat_checks.line());
    let parts: Vec<String> = total
        .combat_features
        .iter()
        .map(|(k, n)| format!("{k} {n}"))
        .collect();
    println!("    involving: {}", parts.join(", "));
}

fn merge(t: &mut GameReport, g: &GameReport) {
    let games = t
        .label
        .split(' ')
        .next()
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0)
        + 1;
    t.messages += g.messages;
    t.snapshots += g.snapshots;
    t.label = format!(
        "{games} games, {} messages, {} states",
        t.messages, t.snapshots
    );
    for (dst, src) in [
        (&mut t.static_checks, &g.static_checks),
        (&mut t.static_more, &g.static_more),
        (&mut t.combat_checks, &g.combat_checks),
    ] {
        dst.run += src.run;
        dst.passed += src.passed;
        dst.diverged += src.diverged;
        dst.compared += src.compared;
        for (k, n) in &src.skipped {
            *dst.skipped.entry(k.clone()).or_default() += n;
        }
    }
    for (k, n) in &g.combat_features {
        *t.combat_features.entry(k).or_default() += n;
    }
}
