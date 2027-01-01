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
//! * **static** — at the first state of each turn, every permanent is placed on our
//!   battlefield as Arena has it (controller, owner, tapped, damage, ±1/±1 and loyalty
//!   counters, attachments, whether it entered this turn), with the combat, the players'
//!   designations and what resolved effects did to permanents, as far as the record tells;
//!   characteristics are computed and compared (power/toughness, types, supertypes,
//!   subtypes, colors, the keywords whose Arena numbers are known, the controller where an
//!   effect of ours decides it) for every *real* permanent (see `build.rs` for what a proxy
//!   is and which objects are left uncompared).
//! * **static+** (`--every-state`) — the same at every other state until the game ends.
//! * **combat** — for each combat damage step, the battlefield and combat (attackers,
//!   their targets, blockers) before it are rebuilt and compared as above, our damage step
//!   runs with Arena's damage assignment, and life totals, damage dealt to creatures,
//!   loyalty, creatures that died (state-based actions) and triggered abilities put on the
//!   stack (by source) are compared.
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
    /// Card and token ids seen.
    pub card_ids: BTreeMap<u32, SeenId>,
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
    /// What the static checks counted besides what differs.
    pub notes: checks::Notes,
    pub divergences: Vec<Divergence>,
}

/// What a record's objects say of one card id.
#[derive(Clone, Copy, Debug, Default)]
pub struct SeenId {
    /// A basic land by its types.
    pub basic: bool,
    /// Only seen on tokens.
    pub token: bool,
    /// The other face of a card whose id is mapped (`othersideGrpId`).
    pub other_face: bool,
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
pub fn replay(rec: &log::Record, cards: &CardMap, every_state: bool) -> Vec<GameReport> {
    let mut look = Look::default();
    rec.items.iter().for_each(|i| look.at(i));
    let mut out = Vec::new();
    let mut r = Replayer::new(cards, None, look.facts(&rec.about, every_state), &mut out);
    rec.items.iter().for_each(|i| r.push(i));
    r.finish();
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

/// What's known of a record before its first message is replayed, for each of its games.
#[derive(Default)]
struct RecordFacts {
    /// Objects carry abilities and colors (not a sanitized capture).
    complete: bool,
    synthetic: bool,
    /// [`ArenaState::older`].
    older: bool,
    /// [`ArenaState::export`].
    export: bool,
    every_state: bool,
}

/// The first look at a record: what its objects and annotations are like.
#[derive(Default)]
struct Look {
    abilities: bool,
    colors: bool,
    /// Some message has persistent annotations.
    persistent: bool,
    /// Some message has annotations of its own that describe the state.
    described: bool,
    /// The state so far, and the tokens seen with nothing changing them
    /// ([`CardMap::observe_token`]).
    state: ArenaState,
    tokens: CardMap,
}

impl Look {
    fn at(&mut self, it: &Item) {
        for o in item_objects(it) {
            self.abilities |= o.get("uniqueAbilities").is_some() || o.get("abilities").is_some();
            self.colors |= o.get("color").is_some();
        }
        let Some(gsm) = game_state(it) else { return };
        self.persistent |= gsm.get("persistentAnnotations").is_some()
            || gsm.get("diffDeletedPersistentAnnotationIds").is_some();
        if !self.persistent && !self.described {
            self.described = (gsm["annotations"].as_array().into_iter().flatten())
                .any(|a| Annotation::from_json(a).legacy_persistent());
        }
        self.state.older = self.older();
        self.state.apply(gsm);
        for o in gsm["gameObjects"].as_array().into_iter().flatten() {
            let Some(id) = obj::u(o, "instanceId") else {
                continue;
            };
            let on_battlefield = self
                .state
                .zone_of(id)
                .is_some_and(|z| z.kind == "Battlefield");
            if obj::kind(o) == "Token"
                && on_battlefield
                && !self.state.incomplete
                && !build::modified(&self.state, id)
            {
                self.tokens.observe_token(&self.state.objects[&id]);
            }
        }
    }
    fn older(&self) -> bool {
        self.described && !self.persistent
    }
    /// What the record shows of tokens' own characteristics goes to `cards`. A 17lands
    /// export doesn't tell when an effect gives a token an ability.
    fn learn_tokens(&self, about: &log::About, cards: &mut CardMap) {
        if about.export {
            return;
        }
        for (id, own) in &self.tokens.tokens {
            match own {
                Some(o) => cards.observe_token(o),
                None => {
                    cards.tokens.insert(*id, None);
                }
            }
        }
    }
    fn facts(&self, about: &log::About, every_state: bool) -> RecordFacts {
        RecordFacts {
            // A record whose objects never carry abilities or colors has been cut down (a
            // sanitized capture): proxies, tokens and colors can't be judged from it.
            complete: self.abilities && self.colors,
            synthetic: about.synthetic,
            older: self.older(),
            export: about.export,
            every_state,
        }
    }
}

/// Replays a record message by message, one game held at a time; the finished games'
/// reports go to `out`. With `every_state`, the static check also runs at every later
/// state of each turn ("static+").
struct Replayer<'a> {
    cards: &'a CardMap,
    base: Option<&'a CardMap>,
    facts: RecordFacts,
    out: &'a mut Vec<GameReport>,
    match_ids: Vec<String>,
    /// The states after each state message of the game being read, in order.
    steps: Vec<Step>,
    client_counts: Vec<BTreeMap<String, usize>>,
    state: ArenaState,
    clients_since: BTreeMap<String, usize>,
}

impl<'a> Replayer<'a> {
    fn new(
        cards: &'a CardMap,
        base: Option<&'a CardMap>,
        facts: RecordFacts,
        out: &'a mut Vec<GameReport>,
    ) -> Self {
        let state = ArenaState {
            older: facts.older,
            export: facts.export,
            ..Default::default()
        };
        Replayer {
            cards,
            base,
            facts,
            out,
            match_ids: Vec::new(),
            steps: Vec::new(),
            client_counts: Vec::new(),
            state,
            clients_since: BTreeMap::new(),
        }
    }

    fn push(&mut self, it: &Item) {
        match it {
            Item::Gre(m) => {
                let Some(gsm) = m.get("gameStateMessage") else {
                    return;
                };
                let a = self.state.apply(gsm);
                if a.new_game {
                    self.finish();
                }
                let anns = gsm["annotations"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(Annotation::from_json)
                    .collect();
                self.steps.push(Step {
                    post: self.state.clone(),
                    anns,
                    new_game: self.steps.is_empty(),
                    gap: a.gap,
                    full: a.full,
                });
                self.client_counts
                    .push(std::mem::take(&mut self.clients_since));
            }
            Item::Client(p) => {
                let ty = p["type"]
                    .as_str()
                    .unwrap_or("?")
                    .trim_start_matches("ClientMessageType_")
                    .to_string();
                *self.clients_since.entry(ty).or_default() += 1;
            }
        }
    }

    /// Checks the game read so far, if any (call at the end of the record).
    fn finish(&mut self) {
        if self.steps.is_empty() {
            return;
        }
        let mut g = replay_game(
            &self.steps,
            &self.client_counts,
            &mut self.match_ids,
            self.cards,
            &self.facts,
        );
        g.coverage = coverage(&g.card_ids, self.cards);
        g.coverage_base = self.base.map(|b| coverage(&g.card_ids, b));
        self.out.push(g);
        self.steps.clear();
        self.client_counts.clear();
    }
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
                    let token = obj::kind(o) == "Token";
                    let e = g.card_ids.entry(id).or_insert(SeenId {
                        token,
                        ..Default::default()
                    });
                    e.basic |= cards::basic_land(o).is_some();
                    e.token &= token;
                    e.other_face |= matches!(cards.resolve(o), Some((_, Via::OtherFace)));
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
        // (A) the first state of each turn, or every state until the game ends.
        let tn = st.post.turn.turn_number;
        let turn_starts = tn > 0
            && !checked_turns.contains(&tn)
            && st.post.turn.phase.as_deref() == Some("Beginning")
            && !st.anns.iter().any(|a| a.is("ResolutionStart"));
        if turn_starts {
            checked_turns.insert(tn);
            let build::Classes {
                placed,
                uncertain_pt: uncertain,
                ..
            } = build::classify(&st.post, cards);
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
        }
        if turn_starts || facts.every_state && tn > 0 && !st.post.over() {
            let o = guarded(|| checks::static_check_with(&st.post, cards, &mut g.notes));
            let (check, tally) = if turn_starts {
                ("static", &mut g.static_checks)
            } else {
                ("static+", &mut g.static_more)
            };
            tally.add(&o);
            if let Outcome::Diverged { diffs, .. } = o {
                g.divergences.push(Divergence {
                    check,
                    turn: tn,
                    step: st.post.turn.step_name(),
                    diffs,
                });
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
fn coverage(ids: &BTreeMap<u32, SeenId>, cards: &CardMap) -> Coverage {
    let mut c = Coverage {
        ids: ids.len(),
        ..Default::default()
    };
    for (id, seen) in ids {
        if let Some(v) = via(*id, seen, cards) {
            *c.mapped.entry(v).or_default() += 1;
        }
    }
    c
}

/// How a card id seen in a record is mapped.
fn via(id: u32, seen: &SeenId, cards: &CardMap) -> Option<Via> {
    if let Some((_, v)) = cards.direct(id) {
        Some(v)
    } else if cards.inferred.contains_key(&id) {
        Some(Via::TitleId)
    } else if seen.basic {
        Some(Via::BasicLand)
    } else if seen.other_face {
        Some(Via::OtherFace)
    } else {
        None
    }
}

/// The card ids of every game read by set (`CardMap::set_of`): mapped ids, then the
/// unmapped ones, tokens (which Scryfall's data mostly has no Arena id for) apart.
fn set_report(ids: &BTreeMap<u32, SeenId>, cards: &CardMap) -> Vec<String> {
    #[derive(Default)]
    struct Row {
        mapped: usize,
        unmapped: Vec<u32>,
        tokens: Vec<u32>,
    }
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    for (id, seen) in ids {
        let set = cards.set_of(*id).unwrap_or_else(|| "?".into());
        let r = rows.entry(set).or_default();
        if via(*id, seen, cards).is_some() {
            r.mapped += 1;
        } else if seen.token {
            r.tokens.push(*id);
        } else {
            r.unmapped.push(*id);
        }
    }
    rows.iter()
        .map(|(set, r)| {
            let mut s = format!("{set}: {} mapped", r.mapped);
            if !r.unmapped.is_empty() {
                s.push_str(&format!(", {} unmapped {:?}", r.unmapped.len(), r.unmapped));
            }
            if !r.tokens.is_empty() {
                s.push_str(&format!(", {} unmapped tokens", r.tokens.len()));
            }
            s
        })
        .collect()
}

/// A message's game state, if it has one.
fn game_state(it: &Item) -> Option<&Value> {
    match it {
        Item::Gre(m) => m.get("gameStateMessage"),
        Item::Client(_) => None,
    }
}

/// The game objects of a message's state.
fn item_objects(it: &Item) -> impl Iterator<Item = &Value> {
    game_state(it)
        .and_then(|g| g.get("gameObjects"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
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
        match cards.load(m) {
            Ok(n) => println!("grp map {}: {n}", m.display()),
            Err(e) => eprintln!("{e}"),
        }
    }
    let disputed = cards.disputed();
    if !disputed.is_empty() {
        let (changed, other): (Vec<_>, Vec<_>) =
            (disputed.iter()).partition(|(_, _, n)| n.starts_with("A-"));
        println!(
            "ids 17lands names otherwise than the maps before it: {} cards changed by Arena, \
             taken as those; {} others, as the maps before have them {:?}",
            changed.len(),
            other.len(),
            other.iter().map(|(id, ..)| id).collect::<Vec<_>>()
        );
    }
    let mut base = if maps.is_empty() {
        None
    } else {
        Some(CardMap::with_scryfall())
    };
    // Two passes over each file, message by message: the first learns title ids from every
    // record, the second replays each record, one game in memory at a time.
    let mut readable = Vec::new();
    for f in &files {
        let mut look = Look::default();
        let r = log::scan(f, &mut |it| {
            look.at(&it);
            for o in item_objects(&it) {
                cards.observe(o);
                if let Some(b) = base.as_mut() {
                    b.observe(o);
                }
            }
        });
        match r {
            Ok(about) => {
                look.learn_tokens(&about, &mut cards);
                readable.push((f, look.facts(&about, every)));
            }
            Err(e) => eprintln!("{}: {e}", f.display()),
        }
    }
    cards.infer();
    if let Some(b) = base.as_mut() {
        b.infer();
    }
    let mut total = GameReport::default();
    let mut all_ids: BTreeMap<u32, SeenId> = BTreeMap::new();
    for (f, facts) in readable {
        let mut games = Vec::new();
        let mut replayer = Replayer::new(&cards, base.as_ref(), facts, &mut games);
        let about = match log::scan(f, &mut |it| replayer.push(&it)) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("{}: {e}", f.display());
                continue;
            }
        };
        replayer.finish();
        let name = f
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        println!(
            "== {name}: {} items ({} JSON values ignored, {} unreadable){}: {} game(s)",
            about.messages,
            about.other_json,
            about.bad_json,
            if about.synthetic { " [synthetic]" } else { "" },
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
            if g.notes.outdated > 0 {
                println!("    creature types since updated: {}", g.notes.outdated);
            }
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
            for (id, seen) in &g.card_ids {
                let e = all_ids.entry(*id).or_insert(*seen);
                e.basic |= seen.basic;
                e.token &= seen.token;
                e.other_face |= seen.other_face;
            }
            merge(&mut total, g);
        }
    }
    println!("== card ids by set (an unmapped id's set guessed from its neighbours')");
    for r in set_report(&all_ids, &cards) {
        println!("  {r}");
    }
    println!("== total: {}", total.label);
    println!("  static: {}", total.static_checks.line());
    if every {
        println!("  static+: {}", total.static_more.line());
    }
    println!("  combat: {}", total.combat_checks.line());
    println!("  creature types since updated: {}", total.notes.outdated);
    if total.notes.abilities > 0 {
        let reworded = &total.notes.reworded;
        println!(
            "  abilities compared by text: {} ({} worded differently, {} ways); ids without a \
             text: {}",
            total.notes.abilities,
            reworded.values().sum::<usize>(),
            reworded.len(),
            total.notes.untexted
        );
        if verbose {
            for ((name, theirs, ours), n) in reworded {
                println!("    x{n} {name}: Arena {theirs:?}, ours {ours:?}");
            }
        }
    }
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
    t.notes.outdated += g.notes.outdated;
    t.notes.abilities += g.notes.abilities;
    t.notes.untexted += g.notes.untexted;
    for (k, n) in &g.notes.reworded {
        *t.notes.reworded.entry(k.clone()).or_default() += n;
    }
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
