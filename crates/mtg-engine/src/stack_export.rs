//! Export of the engine's targets and resolution (CR 115, 601.2c–d, 608.2b, 115.7, 707.10c,
//! 707.10e) to the input vocabulary of the clean-room reference `crates/mtg-stack-ref`, with
//! what this engine decided, for the differential harness `mtg-tools stack-diff` (work item
//! nversion-stack-2).
//!
//! The engine doesn't depend on the reference: this module writes plain JSON, which the
//! harness translates into the reference's model (`mtg-tools/src/stack_diff/model.rs`). A
//! record with a construct the reference's vocabulary can't express carries the reason it's
//! skipped (`skip`, the first construct that stops it) and is never compared.
//!
//! # Records
//!
//! While recording is on ([`start`] in a thread, or `MTG_STACK_SNAPSHOT=<dir>` for the
//! engine's tests, see [`snapshot_test_game`]), hooks append one record
//!
//! - per announcement (`"kind": "announce"`, [`announced`], called by
//!   `Game::choose_modes_and_targets` for spells, activated and triggered abilities): the
//!   legal targets of each instance of the word "target" as the engine computes them (CR
//!   115, 601.2c, before the "another target" and relation filters narrow them for the
//!   player), the modes that could be chosen (CR 700.2a), the modes chosen ([`modes_picked`],
//!   also when the announcement then fails: a modal triggered ability with no mode chosen is
//!   removed, 700.2b), whether a choice could be made and the modes, targets and division
//!   chosen (601.2c–d);
//! - per resolution of a spell or ability with targets (`"resolve"`, [`rechecked`],
//!   [`resolve_begin`], [`resolve_end`]): which targets the engine found still legal (608.2b),
//!   whether it resolved, and the events of its resolution;
//! - per change of targets (`"change"`, from `target_rules::change_targets_among`; the copy's
//!   new targets of 707.10c are marked `copy`): the kind of change (115.7a–d), whether each
//!   target was legal before, the new targets offered for each, the set the player ended up
//!   with and whether it was taken;
//! - per copy with a specified new target (`"copy_target"`, 707.10e): which of the objects
//!   or players offered the engine found legal for each instance, and whether the copy was
//!   made.
//!
//! # Translation
//!
//! The board is the players (life, hexproof, shroud, protection) and the objects on the
//! battlefield, on the stack and in graveyards, plus every object a record refers to (as
//! last known when it has left its zone). Characteristics are the engine's, as computed.
//! What a target slot describes (its kind, zone and filter: `Game::target_description_matches`)
//! is evaluated here, by the engine: each object it describes carries a tag (`s<slot>`, or
//! `s<slot>p<player>` for "for each opponent ... that player controls"), and the reference's
//! slot names the tag; "any target" and the player kinds are the reference's own. Hexproof,
//! shroud, protection, "hexproof from" and "can't be the target of" are given in the
//! reference's qualities (a color, monocolored, a card type, everything); a quality or
//! restriction the vocabulary can't express is evaluated here against the targeting spell
//! or ability and given as "everything" when it applies (counted in `pre`). A permanent's
//! "can't be the target" ability about the objects in another zone ("Cards in graveyards
//! can't be the targets of spells or abilities") is the reference's zone ban on that
//! permanent (`zone_bans`).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::target_rules::Targeting;
use crate::types::*;
use serde_json::{json, Value as J};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

/// The environment variable naming the snapshot directory.
pub const SNAPSHOT_ENV: &str = "MTG_STACK_SNAPSHOT";

/// The skip reason of a record whose export panicked (an error of the harness run).
pub const EXPORT_PANICKED: &str = "export panicked";

#[derive(Default)]
struct Recorder {
    records: Vec<J>,
    /// Started by the snapshot variable (written when its `TestGame` is dropped).
    from_env: bool,
    /// Resolutions whose targets were checked again, waiting for their end.
    resolving: Vec<(ObjectId, J)>,
    /// The final set of targets the player chose in the change being recorded.
    attempt: Option<Vec<ChosenMode>>,
    /// The modes chosen for each spell or ability being announced (`modes_picked`), until
    /// its announcement is recorded.
    picked: Vec<(ObjectId, Vec<usize>)>,
}

thread_local! {
    static REC: RefCell<Option<Recorder>> = const { RefCell::new(None) };
    static COPYING: Cell<u32> = const { Cell::new(0) };
}

fn snapshot_dir() -> Option<&'static std::path::Path> {
    use std::sync::OnceLock;
    static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var_os(SNAPSHOT_ENV)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

/// Runs `f` on this thread's recorder, starting one if the snapshot variable is set.
fn with_rec<R>(f: impl FnOnce(&mut Recorder) -> R) -> Option<R> {
    REC.with(|r| {
        let mut b = r.try_borrow_mut().ok()?;
        if b.is_none() {
            snapshot_dir()?;
            *b = Some(Recorder {
                from_env: true,
                ..Default::default()
            });
        }
        b.as_mut().map(f)
    })
}

/// Whether this thread records (cheap; the hooks return at once otherwise).
pub fn recording() -> bool {
    REC.with(|r| r.try_borrow().map(|b| b.is_some()).unwrap_or(false)) || snapshot_dir().is_some()
}

/// Starts recording in this thread.
pub fn start() {
    REC.with(|r| *r.borrow_mut() = Some(Recorder::default()));
}

/// Stops recording in this thread and returns the records.
pub fn finish() -> Vec<J> {
    REC.with(|r| r.borrow_mut().take())
        .map(|r| r.records)
        .unwrap_or_default()
}

fn take() -> Vec<J> {
    with_rec(|r| std::mem::take(&mut r.records)).unwrap_or_default()
}

fn push(j: J) {
    with_rec(|r| r.records.push(j));
}

/// While alive, a change of targets being recorded is a copy's new targets (CR 707.10c).
pub struct CopyScope(());

impl CopyScope {
    pub fn enter() -> CopyScope {
        COPYING.with(|c| c.set(c.get() + 1));
        CopyScope(())
    }
}

impl Drop for CopyScope {
    fn drop(&mut self) {
        COPYING.with(|c| c.set(c.get().saturating_sub(1)));
    }
}

/// Called by `Game::choose_modes_and_targets` once the modes of the modal spell or ability
/// `id` are chosen (before its targets): the announcement's record keeps them, also when the
/// announcement then fails (a triggered ability with no mode chosen is removed from the
/// stack, CR 700.2b).
pub fn modes_picked(id: ObjectId, picks: &[usize]) {
    if !recording() {
        return;
    }
    with_rec(|r| {
        r.picked.retain(|(i, _)| *i != id);
        r.picked.push((id, picks.to_vec()));
    });
}

/// Runs an export, catching a panic (the record is then marked [`EXPORT_PANICKED`]).
fn guarded(kind: &str, f: impl FnOnce() -> J) -> J {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(j) => j,
        Err(_) => json!({"kind": kind, "skip": EXPORT_PANICKED}),
    }
}

// ---------------------------------------------------------------------------
// Vocabulary
// ---------------------------------------------------------------------------

fn pid(p: PlayerId) -> u32 {
    p.0 as u32
}

fn oid(o: ObjectId) -> u32 {
    o.0
}

fn target(e: Entity) -> J {
    match e {
        Entity::Player(p) => json!({"p": pid(p)}),
        Entity::Object(o) => json!({"o": oid(o)}),
    }
}

fn card_type(t: CardType) -> Option<&'static str> {
    Some(match t {
        CardType::Artifact => "artifact",
        CardType::Battle => "battle",
        CardType::Creature => "creature",
        CardType::Enchantment => "enchantment",
        CardType::Instant => "instant",
        CardType::Land => "land",
        CardType::Planeswalker => "planeswalker",
        CardType::Sorcery => "sorcery",
        _ => return None,
    })
}

/// A quality filter (protection, "hexproof from", "can't be the target of ... sources") in
/// the reference's qualities: a color, monocolored, a card type or everything.
fn qualities(f: &Filter) -> Option<Vec<String>> {
    match f {
        Filter::Any => Some(vec!["all".into()]),
        Filter::Color(c) => Some(vec![c.letter().to_string()]),
        Filter::Monocolored => Some(vec!["mono".into()]),
        Filter::Type(t) => card_type(*t).map(|s| vec![format!("t:{s}")]),
        Filter::Or(v) => {
            let mut out = Vec::new();
            for x in v {
                out.extend(qualities(x)?);
            }
            Some(out)
        }
        _ => None,
    }
}

fn zone_name(z: Zone) -> &'static str {
    match z {
        Zone::Battlefield => "battlefield",
        Zone::Stack => "stack",
        Zone::Graveyard(_) => "graveyard",
        Zone::Hand(_) => "hand",
        Zone::Library(_) => "library",
        Zone::Exile => "exile",
        _ => "other",
    }
}

fn zone_kind_name(z: ZoneKind) -> &'static str {
    match z {
        ZoneKind::Battlefield => "battlefield",
        ZoneKind::Stack => "stack",
        ZoneKind::Graveyard => "graveyard",
        ZoneKind::Hand => "hand",
        ZoneKind::Library => "library",
        ZoneKind::Exile => "exile",
        _ => "other",
    }
}

fn item_kind(o: &GameObject) -> Option<&'static str> {
    o.stack.as_deref().map(|si| match si.kind {
        StackKind::Spell => "spell",
        StackKind::Activated { .. } => "activated",
        StackKind::Triggered { .. } => "triggered",
    })
}

/// The player filter of a target slot in the reference's player kinds.
fn player_kind(f: &PlayerFilter) -> Result<&'static str, String> {
    match f {
        PlayerFilter::Any => Ok("any"),
        PlayerFilter::Opponent | PlayerFilter::NotYou => Ok("opponent"),
        PlayerFilter::AsChosen(inner) => player_kind(inner),
        _ => Err("player filter outside the vocabulary".into()),
    }
}

// ---------------------------------------------------------------------------
// Target slots
// ---------------------------------------------------------------------------

/// One target slot as exported: the slot's place in the reference's flattened list (the
/// slots of every mode, in order), its spec and the context its description is evaluated in.
struct Slot {
    index: usize,
    spec: TargetSpec,
    mode: Option<usize>,
    /// The first index of its mode's slots (for "another target", which names slots of the
    /// same mode).
    base: usize,
}

fn tag(index: usize, player: Option<PlayerId>) -> String {
    match player {
        Some(p) => format!("s{index}p{}", p.0),
        None => format!("s{index}"),
    }
}

/// The slots of a body: its own, or each mode's in order.
fn slots_of(body: &Body) -> Vec<Slot> {
    let mut out = Vec::new();
    match &body.modal {
        Some(modal) => {
            for (m, mode) in modal.modes.iter().enumerate() {
                let base = out.len();
                for s in &mode.targets {
                    out.push(Slot {
                        index: out.len(),
                        spec: s.clone(),
                        mode: Some(m),
                        base,
                    });
                }
            }
        }
        None => {
            for s in &body.targets {
                out.push(Slot {
                    index: out.len(),
                    spec: s.clone(),
                    mode: None,
                    base: 0,
                });
            }
        }
    }
    out
}

/// The global slot index of slot `i` of a chosen mode.
fn global_slot(slots: &[Slot], mode: Option<usize>, i: usize) -> Option<usize> {
    slots
        .iter()
        .filter(|s| s.mode == mode)
        .nth(i)
        .map(|s| s.index)
}

/// Why a target slot is outside the reference's vocabulary, if it is.
fn slot_skip(spec: &TargetSpec) -> Option<String> {
    if spec.chosen_by_opponent || spec.chosen_by.is_some() {
        return Some("targets chosen by another player".into());
    }
    if spec.random {
        return Some("targets chosen at random".into());
    }
    if spec.related_to.is_some() {
        return Some("targets related to another slot's".into());
    }
    if spec.divide_up_to {
        return Some("distribute up to N".into());
    }
    if let Some(g) = &spec.together {
        // A relation among one instance's targets says nothing about a single target ("target
        // card from an opponent's graveyard" is one opponent's, `TargetGroup::SameOwner`):
        // the slot is exported without it (`slot_json`).
        let single = spec.max.as_const().is_some_and(|m| m <= 1);
        if !single
            && !matches!(
                g,
                TargetGroup::DifferentControllers | TargetGroup::ShareCardType
            )
        {
            return Some(format!("relation among targets: {}", group_name(g)));
        }
    }
    if let Some(pf) = &spec.per_player {
        if !matches!(pf, PlayerFilter::Opponent | PlayerFilter::NotYou) {
            return Some("targets chosen for each player of another kind".into());
        }
        if spec.divide.is_some() {
            return Some("divided targets for each opponent".into());
        }
    }
    if let TargetKind::Object(f) = &spec.what {
        for z in crate::stack::target_zones(f) {
            if !matches!(
                z,
                ZoneKind::Battlefield | ZoneKind::Graveyard | ZoneKind::Stack
            ) {
                return Some(format!("targets in {z:?}"));
            }
        }
    }
    None
}

fn group_name(g: &TargetGroup) -> String {
    let s = format!("{g:?}");
    s.split(['(', ' ', '{']).next().unwrap_or("").to_string()
}

/// The reference's filter of a slot (see the module docs).
fn filter_json(spec: &TargetSpec, tag: &str) -> Result<J, String> {
    Ok(match &spec.what {
        TargetKind::Object(f) => {
            let mut parts = Vec::new();
            for z in crate::stack::target_zones(f) {
                parts.push(match z {
                    ZoneKind::Battlefield => json!({"perm": tag}),
                    ZoneKind::Graveyard => json!({"gy": tag}),
                    ZoneKind::Stack => json!({"stack": tag}),
                    z => return Err(format!("targets in {z:?}")),
                });
            }
            if parts.len() == 1 {
                parts.pop().unwrap_or(J::Null)
            } else {
                json!({ "or": parts })
            }
        }
        TargetKind::Player(pf) => json!({"player": player_kind(pf)?}),
        TargetKind::AnyTarget => json!({"any_target": true}),
        TargetKind::ObjectOrPlayer(_, pf) => {
            json!({"or": [{"perm": tag}, {"player": player_kind(pf)?}]})
        }
        TargetKind::Spell(f) => {
            if crate::stack::filter_allows_permanent(f) {
                json!({"or": [{"spell": tag}, {"perm": tag}]})
            } else {
                json!({ "spell": tag })
            }
        }
        TargetKind::Ability(_) | TargetKind::SpellOrAbility(_) => json!({ "stack": tag }),
    })
}

/// A slot in the reference's terms. `active`: its condition (a kicker paid, ...) holds.
fn slot_json(g: &Game, s: &Slot, active: bool, ctx: &Ctx) -> Result<J, String> {
    if let Some(r) = slot_skip(&s.spec) {
        return Err(r);
    }
    let spec = &s.spec;
    let t = tag(s.index, None);
    let min = g.target_min(spec, ctx);
    let max = g.eval_value(&spec.max, ctx).max(0) as usize;
    // An amount a cost sets ("that Equipment's mana value", Captain America, First Avenger)
    // isn't known as the targets are chosen: it's divided once the player has said what pays
    // the cost (register `division-names-the-cost-payment-first`), so the slot has no amount to divide here.
    let after_costs = spec
        .divide
        .as_ref()
        .is_some_and(|d| crate::stack::amount_awaits_costs(d, ctx));
    let divided = match &spec.divide {
        Some(_) if after_costs => None,
        Some(d) => Some(g.eval_value(d, ctx).max(0)),
        None => None,
    };
    // (Another relation is on a slot of a single target, where it says nothing: `slot_skip`.)
    let relation = match &spec.together {
        Some(TargetGroup::DifferentControllers) => json!("different_controllers"),
        Some(TargetGroup::ShareCardType) => json!("share_card_type"),
        _ => J::Null,
    };
    Ok(json!({
        "filter": filter_json(spec, &t)?,
        "min": min,
        "max": max,
        "mode": s.mode,
        "only_if_kicked": !active,
        "other_than": spec.distinct_from.iter().map(|d| s.base + *d as usize).collect::<Vec<_>>(),
        "for_each_opponent": spec.per_player.is_some(),
        "relation": relation,
        "divided": divided,
        "divided_after_costs": after_costs,
        "text": spec.text,
    }))
}

/// The opponents of `p` in the reference's order (turn order starting after them).
fn opponents_order(g: &Game, p: PlayerId) -> Vec<PlayerId> {
    let n = g.players.len();
    (1..n)
        .map(|k| PlayerId(((p.0 as usize + k) % n) as u8))
        .filter(|q| g.player(*q).in_game())
        .collect()
}

/// The chosen targets as the reference's instances (in its order), and for each engine
/// position (mode, slot, position, in order) the instance and index it became.
#[allow(clippy::type_complexity)]
fn instances(
    g: &Game,
    slots: &[Slot],
    chosen: &[ChosenMode],
    ctl: PlayerId,
    inactive: &BTreeSet<usize>,
) -> Result<(Vec<J>, Vec<(usize, usize)>), String> {
    let mut out: Vec<J> = Vec::new();
    let mut positions = Vec::new();
    for cm in chosen {
        for (i, v) in cm.targets.iter().enumerate() {
            let Some(gs) = global_slot(slots, cm.mode, i) else {
                return Err("targets without a slot".into());
            };
            let spec = &slots[gs].spec;
            if inactive.contains(&gs) {
                if !v.is_empty() {
                    return Err("targets for a slot whose condition didn't hold".into());
                }
                continue;
            }
            let div = cm.divided.get(i).cloned().unwrap_or_default();
            let division = |idx: &[usize]| -> Vec<u32> {
                if spec.divide.is_some() && div.len() == v.len() {
                    idx.iter().map(|k| div[*k]).collect()
                } else {
                    vec![]
                }
            };
            if spec.per_player.is_some() {
                let ps = cm.target_players.get(i).cloned().unwrap_or_default();
                if ps.len() != v.len() {
                    return Err("targets for each opponent without their players".into());
                }
                let mut seen = vec![false; v.len()];
                // The controller's opponents in order; then any other player a target was
                // chosen for (a copy controlled by one of them keeps them, CR 707.10).
                let mut players = opponents_order(g, ctl);
                for p in &ps {
                    if !players.contains(p) {
                        players.push(*p);
                    }
                }
                for q in players {
                    let idx: Vec<usize> = (0..v.len()).filter(|k| ps[*k] == q).collect();
                    let inst = out.len();
                    for (j, k) in idx.iter().enumerate() {
                        seen[*k] = true;
                        positions.push((*k, inst, j));
                    }
                    out.push(json!({
                        "slot": gs,
                        "bound": pid(q),
                        "targets": idx.iter().map(|k| target(v[*k])).collect::<Vec<_>>(),
                        "division": division(&idx),
                    }));
                }
                if seen.iter().any(|s| !s) {
                    return Err("a target chosen for a player who isn't an opponent".into());
                }
            } else {
                let inst = out.len();
                let idx: Vec<usize> = (0..v.len()).collect();
                for k in 0..v.len() {
                    positions.push((k, inst, k));
                }
                out.push(json!({
                    "slot": gs,
                    "bound": J::Null,
                    "targets": v.iter().map(|e| target(*e)).collect::<Vec<_>>(),
                    "division": division(&idx),
                }));
            }
            // Keep the engine's position order within the slot.
            let start = positions.len() - v.len();
            positions[start..].sort_by_key(|(k, _, _)| *k);
        }
    }
    Ok((out, positions.into_iter().map(|(_, i, j)| (i, j)).collect()))
}

// ---------------------------------------------------------------------------
// The board
// ---------------------------------------------------------------------------

/// Builds the board around a spell or ability (`item`), tagging the objects the slots
/// describe.
struct Board<'a> {
    g: &'a Game,
    item: ObjectId,
    ctl: PlayerId,
    /// Quality and restriction checks the vocabulary couldn't express, made here.
    pre: BTreeSet<String>,
    tags: BTreeMap<ObjectId, Vec<String>>,
    /// The reference's `ZoneBan`s of each permanent: its bans on the objects in another zone
    /// ("Cards in graveyards can't be the targets of spells or abilities").
    zone_bans: BTreeMap<ObjectId, Vec<J>>,
}

impl<'a> Board<'a> {
    fn new(g: &'a Game, item: ObjectId, ctl: PlayerId) -> Self {
        Board {
            g,
            item,
            ctl,
            pre: BTreeSet::new(),
            tags: BTreeMap::new(),
            zone_bans: BTreeMap::new(),
        }
    }

    /// The source the qualities are read from (CR 702.16b, 113.7a).
    fn source(&self) -> ObjectId {
        self.g.ability_source_of(self.item)
    }

    fn universe(&self, extra: &[ObjectId]) -> Vec<ObjectId> {
        let g = self.g;
        let mut ids: BTreeSet<ObjectId> = BTreeSet::new();
        for z in [ZoneKind::Battlefield, ZoneKind::Graveyard] {
            ids.extend(g.objects_in_zone_kind(z));
        }
        ids.extend(g.stack.iter().copied());
        ids.extend(extra.iter().copied());
        ids.insert(self.item);
        ids.insert(self.source());
        ids.into_iter().collect()
    }

    /// Tags the objects slot `s` describes (for each opponent with "for each opponent").
    fn tag_slot(&mut self, s: &Slot, ctx: &Ctx, ids: &[ObjectId]) -> Result<(), String> {
        let g = self.g;
        let spec = &s.spec;
        // For "for each opponent": what the slot describes for each player (an instance of
        // a copy may be bound to its own controller, CR 707.10; the reference's slot asks
        // that the object be controlled by the instance's player).
        let players: Vec<Option<PlayerId>> = if spec.per_player.is_some() {
            g.players_in_game().into_iter().map(Some).collect()
        } else {
            vec![None]
        };
        let src = if g.is_live(self.item) {
            Some(self.item)
        } else {
            ctx.source
        };
        for q in players {
            let c = match q {
                Some(q) => crate::per_player_targets::ctx_for(ctx, q),
                None => ctx.clone(),
            };
            let mut c = c;
            c.target_legality = true;
            for &o in ids {
                let e = Entity::Object(o);
                if !g.target_description_matches(spec, e, &c) {
                    continue;
                }
                if crate::kw::target_forbidden(g, spec, e, src)
                    || crate::game_rules::target_forbidden(g, spec, e, src)
                {
                    return Err("a rule outside the vocabulary forbids a target".into());
                }
                if !crate::multiplayer::range::sees_object(g, self.ctl, src, o) {
                    return Err("range of influence".into());
                }
                if let Some(q) = q {
                    if g.obj(o).controller != q {
                        return Err("a target for an opponent not controlled by them".into());
                    }
                }
                if !matches!(spec.what, TargetKind::AnyTarget) {
                    // Players' own kinds are the reference's; only objects are tagged.
                    self.tags.entry(o).or_default().push(tag(s.index, None));
                }
            }
            for p in g.players_in_game() {
                let e = Entity::Player(p);
                if !g.target_description_matches(spec, e, &c) {
                    continue;
                }
                if crate::kw::target_forbidden(g, spec, e, src) {
                    return Err("a rule outside the vocabulary forbids a target".into());
                }
                if !crate::multiplayer::range::sees_player(g, self.ctl, src, p) {
                    return Err("range of influence".into());
                }
            }
        }
        Ok(())
    }

    /// Whether what's exported is a spell, an activated ability or a triggered one.
    fn targeting(&self) -> Targeting {
        Targeting::of(self.g, self.item, None)
    }

    /// The ban a "can't be the target of [whom]" restriction (`by`, of the source `rs`
    /// controlled by `rc`) puts on what it restricts, as the reference's `TargetBan`, if it
    /// applies to the spell or ability exported: a "whom" the vocabulary can't express is
    /// evaluated here against it and given as "everything" when it applies (counted in `pre`).
    fn ban_of(&mut self, by: &TargetRestriction, rs: Option<ObjectId>, rc: PlayerId) -> Option<J> {
        let g = self.g;
        let item = self.item;
        let ctl = self.ctl;
        let all = || json!({"q": ["all"], "spells": true, "abilities": true});
        match by {
            TargetRestriction::Any => Some(all()),
            TargetRestriction::Sources(f) => {
                let (q, spells_only) = match f {
                    Filter::And(v) if v.iter().any(|x| matches!(x, Filter::Spell)) => {
                        let rest: Vec<Filter> = v
                            .iter()
                            .filter(|x| !matches!(x, Filter::Spell))
                            .cloned()
                            .collect();
                        let rest = if rest.len() == 1 {
                            rest[0].clone()
                        } else {
                            Filter::And(rest)
                        };
                        (qualities(&rest), true)
                    }
                    f => (qualities(f), false),
                };
                match q {
                    Some(q) => Some(json!({"q": q, "spells": true, "abilities": !spells_only})),
                    None => {
                        self.pre.insert("can't be the target of [sources]".into());
                        let by = self.targeting();
                        by.source_matches(g, item, f, &Ctx::new(rs, rc)).then(all)
                    }
                }
            }
            TargetRestriction::Opponents => {
                self.pre
                    .insert("can't be the target of [opponents']".into());
                g.are_opponents(ctl, rc).then(all)
            }
            TargetRestriction::OpponentsSources(f) => {
                self.pre
                    .insert("can't be the target of [opponents' sources]".into());
                let by = self.targeting();
                (g.are_opponents(ctl, rc) && by.source_matches(g, item, f, &Ctx::new(rs, rc)))
                    .then(all)
            }
            TargetRestriction::SpellsOrActivatedAbilities => {
                self.pre
                    .insert("can't be the target of spells or activated abilities".into());
                (self.targeting() != Targeting::Triggered).then(all)
            }
        }
    }

    /// Whether a "can't be the target" restriction about `what` (of the source `rs`
    /// controlled by `rc`) restricts `o`, as the engine applies it (`Game::object_untargetable_by`).
    fn restricts(&self, what: &Filter, o: ObjectId, rs: Option<ObjectId>, rc: PlayerId) -> bool {
        let g = self.g;
        let zone = g.obj(o).zone;
        if zone != Zone::Battlefield
            && !matches!(what, Filter::Source | Filter::Any)
            && !zone
                .kind()
                .is_some_and(|z| crate::stack::target_zones(what).contains(&z))
        {
            return false;
        }
        g.matches(o, what, &Ctx::new(rs, rc))
    }

    /// The "can't be the target" restrictions on `o` as the reference's bans (which it reads
    /// on permanents only, its reading 10).
    fn bans(&mut self, o: ObjectId) -> Vec<J> {
        let g = self.g;
        let mut out = Vec::new();
        for (s, c, r) in &g.statics.restrictions {
            if let Restriction::CantBeTargeted { what, by } = r {
                if self.restricts(what, o, Some(*s), *c) {
                    out.extend(self.ban_of(by, Some(*s), *c));
                }
            }
        }
        for e in &g.rule_effects {
            if e.objects.as_ref().is_none_or(|v| v.contains(&o)) {
                if let Restriction::CantBeTargeted { what, by } = &e.restriction {
                    if self.restricts(what, o, e.source, e.controller) {
                        out.extend(self.ban_of(by, e.source, e.controller));
                    }
                }
            }
        }
        out
    }

    /// A permanent's "can't be the target" ability about the objects in another zone ("Cards
    /// in graveyards can't be the targets of spells or abilities", Dennick, Pious Apprentice)
    /// as the reference's `ZoneBan` on that permanent (its reading 10), for each such zone
    /// with objects it restricts. Err when the vocabulary can't express it: it restricts only
    /// some of the objects in that zone (Tomik, Distinguished Advokist's land cards), its
    /// source isn't a permanent on the battlefield, or it's an effect's.
    fn collect_zone_bans(&mut self) -> Result<(), String> {
        let g = self.g;
        let off = |what: &Filter| -> Vec<ZoneKind> {
            crate::stack::target_zones(what)
                .into_iter()
                .filter(|z| *z != ZoneKind::Battlefield)
                .collect()
        };
        for (s, c, r) in &g.statics.restrictions {
            let Restriction::CantBeTargeted { what, by } = r else {
                continue;
            };
            for z in off(what) {
                let in_zone: Vec<ObjectId> = g
                    .objects_in_zone_kind(z)
                    .into_iter()
                    .filter(|o| g.is_live(*o))
                    .collect();
                let hit = in_zone
                    .iter()
                    .filter(|o| self.restricts(what, **o, Some(*s), *c))
                    .count();
                if hit == 0 {
                    continue;
                }
                if hit < in_zone.len() {
                    return Err("a ban on some of the objects in a zone off the battlefield".into());
                }
                let src = g.obj(*s);
                if !g.is_live(*s) || src.zone != Zone::Battlefield || src.phased_out {
                    return Err(
                        "a ban on the objects in a zone off the battlefield from an object off it"
                            .into(),
                    );
                }
                if let Some(mut b) = self.ban_of(by, Some(*s), *c) {
                    b["zone"] = json!(zone_kind_name(z));
                    self.zone_bans.entry(*s).or_default().push(b);
                }
            }
        }
        for e in &g.rule_effects {
            let Restriction::CantBeTargeted { what, .. } = &e.restriction else {
                continue;
            };
            for z in off(what) {
                let hit = g.objects_in_zone_kind(z).into_iter().any(|o| {
                    g.is_live(o)
                        && e.objects.as_ref().is_none_or(|v| v.contains(&o))
                        && self.restricts(what, o, e.source, e.controller)
                });
                if hit {
                    return Err(
                        "an effect's ban on the objects in a zone off the battlefield".into(),
                    );
                }
            }
        }
        Ok(())
    }

    fn object(&mut self, o: ObjectId) -> J {
        let g = self.g;
        let ob = g.obj(o);
        let c = &ob.chars;
        let live = g.is_live(o) && !ob.phased_out;
        let mut hexproof = false;
        let mut hexproof_from: Vec<String> = Vec::new();
        let mut protection: Vec<String> = Vec::new();
        let mut shroud = false;
        let mut bans = Vec::new();
        if ob.zone == Zone::Battlefield && live {
            let src = self.source();
            shroud = c.has_keyword(KeywordKind::Shroud);
            if shroud
                && crate::prohibitions::targetable_as_though_no(g, o, self.ctl, KeywordKind::Shroud)
            {
                self.pre.insert("as though it didn't have shroud".into());
                shroud = false;
            }
            let ignored = crate::kw::hexproof::hexproof_ignored(g, Entity::Object(o), self.ctl)
                || crate::prohibitions::targetable_as_though_no(
                    g,
                    o,
                    self.ctl,
                    KeywordKind::Hexproof,
                );
            for kw in c.keywords_of(KeywordKind::Hexproof) {
                if ignored {
                    self.pre.insert("as though it didn't have hexproof".into());
                    continue;
                }
                match &kw.filter {
                    None => hexproof = true,
                    Some(f) => match qualities(f) {
                        Some(q) => hexproof_from.extend(q),
                        None => {
                            self.pre.insert("hexproof from [quality]".into());
                            if crate::kw::hexproof::quality_stops(
                                g,
                                f,
                                o,
                                self.item,
                                self.targeting(),
                            ) {
                                hexproof_from.push("all".into());
                            }
                        }
                    },
                }
            }
            for kw in c.keywords_of(KeywordKind::Protection) {
                match &kw.filter {
                    None => protection.push("all".into()),
                    Some(f) => match qualities(f) {
                        Some(q) => protection.extend(q),
                        None => {
                            self.pre.insert("protection from [quality]".into());
                            if g.matches(src, f, &Ctx::new(Some(o), ob.controller)) {
                                protection.push("all".into());
                            }
                        }
                    },
                }
            }
        }
        if live {
            bans = self.bans(o);
        }
        let item = ob.stack.as_deref().map(|si| {
            let source = match &si.kind {
                StackKind::Spell => o,
                StackKind::Activated { source, .. } | StackKind::Triggered { source, .. } => {
                    *source
                }
            };
            let n: usize = si
                .chosen
                .iter()
                .flat_map(|m| m.targets.iter())
                .map(Vec::len)
                .sum();
            json!({
                "kind": item_kind(ob),
                "controller": pid(ob.controller),
                "source": oid(source),
                "copy": ob.kind == ObjKind::SpellCopy,
                "targets": n,
            })
        });
        json!({
            "id": oid(o),
            "name": c.name.as_str(),
            "zone": zone_name(ob.zone),
            "exists": live,
            "owner": pid(ob.owner),
            "controller": pid(ob.controller),
            "types": c.card_types.iter().filter_map(card_type).collect::<Vec<_>>(),
            "subtypes": c.subtypes.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "colors": c.colors.iter().map(|x| x.letter().to_string()).collect::<Vec<_>>(),
            "power": ob.power(),
            "toughness": ob.toughness(),
            "mana_value": g.mana_value_of(o),
            "flying": c.has_keyword(KeywordKind::Flying),
            "shroud": shroud,
            "hexproof": hexproof,
            "hexproof_from": hexproof_from,
            "protection": protection,
            "bans": bans,
            "zone_bans": self.zone_bans.get(&o).cloned().unwrap_or_default(),
            "ward": c.has_keyword(KeywordKind::Ward),
            "tags": self.tags.get(&o).cloned().unwrap_or_default(),
            "item": item,
        })
    }

    fn player(&mut self, p: PlayerId) -> J {
        let g = self.g;
        let pl = g.player(p);
        let src = self.source();
        let mut hexproof = false;
        let mut shroud = false;
        let mut protection: Vec<String> = Vec::new();
        let ignored = crate::kw::hexproof::hexproof_ignored(g, Entity::Player(p), self.ctl);
        for m in &pl.mods {
            match m {
                PlayerModification::Shroud => shroud = true,
                PlayerModification::Hexproof => {
                    if ignored {
                        self.pre.insert("as though it didn't have hexproof".into());
                    } else {
                        hexproof = true;
                    }
                }
                PlayerModification::HexproofFrom(f) => {
                    self.pre.insert("player hexproof from [quality]".into());
                    if !ignored && g.matches(src, f, &Ctx::new(None, p)) {
                        hexproof = true;
                    }
                }
                PlayerModification::ProtectionFrom(f) => match qualities(f) {
                    Some(q) => protection.extend(q),
                    None => {
                        self.pre.insert("player protection from [quality]".into());
                        if g.matches(src, f, &Ctx::new(None, p)) {
                            protection.push("all".into());
                        }
                    }
                },
                _ => {}
            }
        }
        // "can't be the target of ..." restrictions on players.
        let by_whom = self.targeting();
        let item = self.item;
        let mut check = |r: &Restriction, rs: Option<ObjectId>, rc: PlayerId| {
            let Restriction::PlayerCantBeTargeted { who, by } = r else {
                return;
            };
            if !g.player_filter_matches(who, p, &Ctx::new(rs, rc)) {
                return;
            }
            match by {
                TargetRestriction::Any => shroud = true,
                _ => {
                    self.pre
                        .insert("player can't be the target of [some]".into());
                    let applies = match by {
                        TargetRestriction::Opponents => g.are_opponents(self.ctl, p),
                        TargetRestriction::SpellsOrActivatedAbilities => {
                            by_whom != Targeting::Triggered
                        }
                        TargetRestriction::Sources(f) => {
                            by_whom.source_matches(g, item, f, &Ctx::new(rs, rc))
                        }
                        TargetRestriction::OpponentsSources(f) => {
                            g.are_opponents(self.ctl, rc)
                                && by_whom.source_matches(g, item, f, &Ctx::new(rs, rc))
                        }
                        TargetRestriction::Any => true,
                    };
                    if applies {
                        shroud = true;
                    }
                }
            }
        };
        for (s, c, r) in &g.statics.restrictions {
            check(r, Some(*s), *c);
        }
        for e in &g.rule_effects {
            check(&e.restriction, e.source, e.controller);
        }
        json!({
            "id": pid(p),
            "life": pl.life,
            "in_game": pl.in_game(),
            "hexproof": hexproof,
            "shroud": shroud,
            "protection": protection,
        })
    }

    /// The board, the slots tagged.
    fn export(
        mut self,
        slots: &[(&Slot, Ctx)],
        extra: &[ObjectId],
    ) -> Result<(J, BTreeSet<String>), String> {
        let g = self.g;
        let players = g.players_in_game();
        for a in &players {
            for b in &players {
                if a != b && !g.are_opponents(*a, *b) {
                    return Err("teams".into());
                }
            }
        }
        let ids = self.universe(extra);
        // The reference has no range of influence (CR 801): every player and object must be
        // within the controller's.
        let src = Some(self.item);
        for p in g.players_in_game() {
            if !crate::multiplayer::range::sees_player(g, self.ctl, src, p) {
                return Err("range of influence".into());
            }
        }
        for o in &ids {
            if g.is_live(*o) && !crate::multiplayer::range::sees_object(g, self.ctl, src, *o) {
                return Err("range of influence".into());
            }
        }
        self.collect_zone_bans()?;
        for (s, ctx) in slots {
            self.tag_slot(s, ctx, &ids)?;
        }
        let players: Vec<J> = (0..g.players.len())
            .map(|p| self.player(PlayerId(p as u8)))
            .collect();
        let objects: Vec<J> = ids.iter().map(|o| self.object(*o)).collect();
        Ok((json!({"players": players, "objects": objects}), self.pre))
    }
}

/// Whether "must be chosen as a target" effects apply (CR 601.2c; not modelled).
fn must_target_effects(g: &Game) -> bool {
    g.statics
        .restrictions
        .iter()
        .any(|(_, _, r)| matches!(r, Restriction::MustTarget { .. }))
        || g.rule_effects
            .iter()
            .any(|e| matches!(e.restriction, Restriction::MustTarget { .. }))
}

/// The modal part of a body, or why it's outside the vocabulary.
fn modal_json(g: &Game, body: &Body, ctx: &Ctx) -> Result<J, String> {
    let Some(modal) = &body.modal else {
        return Ok(json!({"modes": 0, "min": 0, "max": 0}));
    };
    if !matches!(modal.chooser, ModeChooser::Controller) {
        return Err("modes chosen by another player, at random or by history".into());
    }
    if modal.allow_repeat {
        return Err("the same mode chosen more than once".into());
    }
    if modal.different_players {
        return Err("each mode must target a different player".into());
    }
    if modal.optional {
        return Err("optional modes".into());
    }
    let min = g.eval_value(&modal.min, ctx).max(0);
    let max = g.eval_value(&modal.max, ctx).max(min);
    Ok(json!({"modes": modal.modes.len(), "min": min, "max": max}))
}

/// The item (spell or ability) in the reference's terms, without its chosen targets.
fn item_json(g: &Game, id: ObjectId, body: &Body, ctx: &Ctx, slots: &[J]) -> Result<J, String> {
    let o = g.obj(id);
    let si = o.stack.as_deref().ok_or("not on the stack")?;
    if matches!(si.kind, StackKind::Spell) {
        // Not modelled by the reference (its README): bestow and mutate (CR 608.3b).
        if si.cast.paid.iter().any(|p| p == "bestow") {
            return Err("bestow".into());
        }
        if crate::keyword_impls::is_mutating(g, id) {
            return Err("mutate".into());
        }
    }
    let (kind, source) = match &si.kind {
        StackKind::Spell => ("spell", id),
        StackKind::Activated { source, .. } => ("activated", *source),
        StackKind::Triggered { source, .. } => ("triggered", *source),
    };
    Ok(json!({
        "id": oid(id),
        "name": o.chars.name.as_str(),
        "kind": kind,
        "controller": pid(o.controller),
        "source": oid(source),
        "copy": o.kind == ObjKind::SpellCopy,
        "aura": kind == "spell" && o.chars.has_subtype("Aura"),
        "permanent": kind == "spell" && o.chars.is_permanent_type(),
        "modal": modal_json(g, body, ctx)?,
        "x": si.x,
        "slots": slots,
        // "This ability still resolves if its target becomes illegal." (an exception to
        // CR 608.2b the reference doesn't model).
        "resolves_despite": crate::game_rules::resolves_despite_illegal_targets(body),
    }))
}

fn entities(v: &[Entity]) -> Vec<J> {
    v.iter().map(|e| target(*e)).collect()
}

// ---------------------------------------------------------------------------
// Announcements
// ---------------------------------------------------------------------------

/// Called by `Game::choose_modes_and_targets` once the modes and targets of the spell or
/// ability `id` were chosen (`ok`), or couldn't be.
pub fn announced(g: &Game, id: ObjectId, body: &Body, ctx: &Ctx, ok: bool) {
    // The modes chosen for it, if it's modal and they were chosen.
    let picked = with_rec(|r| {
        let k = r.picked.iter().position(|(i, _)| *i == id)?;
        Some(r.picked.remove(k).1)
    })
    .flatten();
    // Nothing to compare without targets or modes (most spells and abilities).
    if body.targets.is_empty() && body.modal.is_none() {
        let aura = g
            .try_obj(id)
            .is_some_and(|o| o.chars.has_subtype("Aura") && o.stack.is_some());
        if !aura {
            return;
        }
    }
    let mut rec = guarded("announce", || announce_record(g, id, body, ctx, ok));
    if rec.get("skip").is_none() {
        // The modes chosen (before the targets): a triggered ability whose controller chose
        // none is removed from the stack (CR 700.2b), which `ok` alone doesn't tell.
        rec["engine"]["picked_modes"] = json!(picked);
    }
    push(rec);
}

fn announce_record(g: &Game, id: ObjectId, body: &Body, ctx: &Ctx, ok: bool) -> J {
    let mut rec = json!({"kind": "announce", "ok": ok});
    match announce_inner(g, id, body, ctx, ok) {
        Ok(j) => {
            if let J::Object(m) = j {
                for (k, v) in m {
                    rec[k] = v;
                }
            }
        }
        Err(e) => rec["skip"] = json!(e),
    }
    rec
}

fn announce_inner(g: &Game, id: ObjectId, body: &Body, ctx: &Ctx, ok: bool) -> Result<J, String> {
    if !g.is_live(id) || g.obj(id).stack.is_none() {
        return Err("not on the stack".into());
    }
    if must_target_effects(g) {
        return Err("\"must be chosen as a target\" effects".into());
    }
    let ctl = ctx.controller;
    if g.obj(id).controller != ctl {
        return Err("controller differs from the object's".into());
    }
    let slots = slots_of(body);
    let mut c = ctx.clone();
    c.target_legality = true;
    // Slots whose condition (a kicker paid, ...) doesn't hold have no targets (601.2c).
    let inactive: BTreeSet<usize> = slots
        .iter()
        .filter(|s| {
            s.spec
                .condition
                .as_ref()
                .is_some_and(|k| !g.eval_cond(k, &c))
        })
        .map(|s| s.index)
        .collect();
    let mut sj = Vec::new();
    for s in &slots {
        sj.push(slot_json(g, s, !inactive.contains(&s.index), &c)?);
    }
    let item = item_json(g, id, body, &c, &sj)?;
    let tagged: Vec<(&Slot, Ctx)> = slots.iter().map(|s| (s, c.clone())).collect();
    let si = g.obj(id).stack.as_deref().ok_or("not on the stack")?;
    let chosen_targets: Vec<ObjectId> = si
        .chosen
        .iter()
        .flat_map(|m| m.targets.iter().flatten())
        .filter_map(|e| e.object())
        .collect();
    let (board, pre) = Board::new(g, id, ctl).export(&tagged, &chosen_targets)?;
    // The engine's legal targets of each slot, on their own (CR 115, 601.2c).
    let mut candidates = Vec::new();
    for s in &slots {
        if inactive.contains(&s.index) {
            continue;
        }
        let players: Vec<Option<PlayerId>> = if s.spec.per_player.is_some() {
            opponents_order(g, ctl).into_iter().map(Some).collect()
        } else {
            vec![None]
        };
        for q in players {
            let cq = match q {
                Some(q) => crate::per_player_targets::ctx_for(&c, q),
                None => c.clone(),
            };
            let cands = g.legal_target_candidates(&s.spec, &cq, id);
            candidates.push(json!({
                "slot": s.index,
                "bound": q.map(pid),
                "targets": entities(&cands),
            }));
        }
    }
    let available = body.modal.as_ref().map(|m| {
        (0..m.modes.len())
            .filter(|i| g.targets_possible(&m.modes[*i].targets, &c, id))
            .collect::<Vec<_>>()
    });
    // Whether the engine's own check finds a legal choice of targets (what casting and
    // activating ask before the targets are chosen).
    // (A slot required only if a cost is paid counts as optional there: the check is made
    // before that is announced, so it isn't compared.)
    let possible = (body.modal.is_none() && body.targets.iter().all(|s| s.condition.is_none()))
        .then(|| g.targets_possible(&body.targets, &c, id));
    let mut engine = json!({
        "candidates": candidates,
        "available_modes": available,
        "possible": possible,
    });
    if ok {
        let (inst, _) = instances(g, &slots, &si.chosen, ctl, &inactive)?;
        let modes: Vec<usize> = si.chosen.iter().filter_map(|m| m.mode).collect();
        engine["chosen"] = json!(inst);
        engine["modes"] = json!(modes);
        engine["division_after_costs"] = json!(
            slots.iter().any(|s| s.spec.divide.is_some())
                && si.chosen.iter().any(|m| {
                    m.targets
                        .iter()
                        .zip(m.divided.iter().chain(std::iter::repeat(&Vec::new())))
                        .any(|(t, d)| !t.is_empty() && d.len() != t.len())
                })
        );
    }
    Ok(json!({
        "board": board,
        "pre": pre,
        "item": item,
        "engine": engine,
    }))
}

// ---------------------------------------------------------------------------
// Resolution
// ---------------------------------------------------------------------------

/// What [`resolve_begin`] started.
pub struct Resolving {
    id: ObjectId,
    events_start: usize,
}

/// Called as a spell or ability starts to resolve.
pub fn resolve_begin(g: &Game, id: ObjectId) -> Option<Resolving> {
    if !recording() {
        return None;
    }
    Some(Resolving {
        id,
        events_start: g.turn_events.len() + g.events.len(),
    })
}

/// Called once the targets of the resolving `id` were checked again (CR 608.2b): `after`
/// are its chosen modes with only the legal targets kept.
pub fn rechecked(g: &Game, id: ObjectId, body: &Body, ctx: &Ctx, after: &[ChosenMode]) {
    if !recording() {
        return;
    }
    let rec = guarded("resolve", || {
        let mut rec = json!({"kind": "resolve"});
        match resolve_inner(g, id, body, ctx, after) {
            Ok(Some(j)) => {
                if let J::Object(m) = j {
                    for (k, v) in m {
                        rec[k] = v;
                    }
                }
            }
            Ok(None) => return J::Null,
            Err(e) => rec["skip"] = json!(e),
        }
        rec
    });
    if rec.is_null() {
        return;
    }
    with_rec(|r| r.resolving.push((id, rec)));
}

fn resolve_inner(
    g: &Game,
    id: ObjectId,
    body: &Body,
    ctx: &Ctx,
    after: &[ChosenMode],
) -> Result<Option<J>, String> {
    let si = g.obj(id).stack.as_deref().ok_or("not on the stack")?;
    if si
        .chosen
        .iter()
        .all(|m| m.targets.iter().all(Vec::is_empty))
    {
        // Untargeted: nothing to compare.
        return Ok(None);
    }
    let ctl = g.obj(id).controller;
    let slots = slots_of(body);
    let inactive: BTreeSet<usize> = slots
        .iter()
        .filter(|s| s.spec.condition.is_some())
        .filter(|s| {
            !si.chosen.iter().any(|m| {
                m.mode == s.mode
                    && (0..m.targets.len()).any(|i| {
                        global_slot(&slots, m.mode, i) == Some(s.index) && !m.targets[i].is_empty()
                    })
            })
        })
        .map(|s| s.index)
        .collect();
    let mut c = ctx.clone();
    c.target_legality = true;
    let mut sj = Vec::new();
    let mut tagged = Vec::new();
    for s in &slots {
        // Requirements that apply only as the target is chosen aren't checked again.
        let relaxed = crate::target_rules::relaxed_on_resolution(&s.spec);
        let spec = relaxed.unwrap_or_else(|| s.spec.clone());
        let r = Slot {
            index: s.index,
            spec,
            mode: s.mode,
            base: s.base,
        };
        sj.push(slot_json(g, &r, !inactive.contains(&s.index), &c)?);
        tagged.push(r);
    }
    // The targets of each mode are evaluated with that mode's targets (CR 608.2b).
    let mut tagged_ctx = Vec::new();
    for r in &tagged {
        let mut cc = c.clone();
        if let Some(m) = si.chosen.iter().find(|m| m.mode == r.mode) {
            cc.targets = m.targets.clone();
        }
        tagged_ctx.push((r, cc));
    }
    let item = item_json(g, id, body, &c, &sj)?;
    let all: Vec<Entity> = si
        .chosen
        .iter()
        .flat_map(|m| m.targets.iter().flatten().copied())
        .collect();
    let extra: Vec<ObjectId> = all.iter().filter_map(|e| e.object()).collect();
    let (board, pre) = Board::new(g, id, ctl).export(&tagged_ctx, &extra)?;
    let (inst, positions) = instances(g, &tagged, &si.chosen, ctl, &inactive)?;
    // Which positions the engine kept (each kept entity used once per slot).
    let mut legal_flat = Vec::new();
    for (cm, kept) in si.chosen.iter().zip(after) {
        for (i, v) in cm.targets.iter().enumerate() {
            let mut left: Vec<Entity> = kept.targets.get(i).cloned().unwrap_or_default();
            for e in v {
                match left.iter().position(|x| x == e) {
                    Some(k) => {
                        left.remove(k);
                        legal_flat.push(true);
                    }
                    None => legal_flat.push(false),
                }
            }
        }
    }
    let mut legal: Vec<Vec<bool>> = inst
        .iter()
        .map(|i| vec![false; i["targets"].as_array().map_or(0, Vec::len)])
        .collect();
    for ((i, j), l) in positions.iter().zip(&legal_flat) {
        legal[*i][*j] = *l;
    }
    let modes: Vec<usize> = si.chosen.iter().filter_map(|m| m.mode).collect();
    Ok(Some(json!({
        "board": board,
        "pre": pre,
        "item": item,
        "chosen": inst,
        "modes": modes,
        "engine": {"legal": legal},
    })))
}

/// Called once the spell or ability [`resolve_begin`] started has finished resolving (or
/// didn't resolve): completes its record with whether it resolved and what happened.
pub fn resolve_end(g: &Game, r: Option<Resolving>) {
    let Some(r) = r else {
        return;
    };
    let Some(Some(mut rec)) = with_rec(|x| {
        let k = x.resolving.iter().rposition(|(i, _)| *i == r.id)?;
        Some(x.resolving.remove(k).1)
    }) else {
        return;
    };
    if rec.get("skip").is_none() {
        let events = g.turn_events.get(r.events_start..).unwrap_or_default();
        let resolved = events.iter().any(|e| match e {
            crate::events::Event::SpellResolved { spell } => *spell == r.id,
            crate::events::Event::AbilityResolved { ability, .. } => *ability == r.id,
            _ => false,
        });
        rec["engine"]["resolved"] = json!(resolved);
        rec["engine"]["events"] = json!(events_json(events));
    }
    push(rec);
}

/// The events of a resolution in a compact form (damage, zone changes, life, control).
fn events_json(events: &[crate::events::Event]) -> Vec<J> {
    use crate::events::Event as E;
    events
        .iter()
        .filter_map(|e| match e {
            E::Damage {
                source,
                target: t,
                amount,
                ..
            } => Some(json!({"damage": {"source": oid(*source), "to": target(*t), "n": amount}})),
            E::ZoneChange { old, from, to, .. } => Some(json!({"moved": {
                "obj": oid(*old), "from": zone_name(*from), "to": zone_name(*to)}})),
            E::Countered { what, .. } => Some(json!({ "countered": oid(*what) })),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Changing targets and copies
// ---------------------------------------------------------------------------

/// A change of targets being recorded.
pub struct ChangeRec {
    rec: J,
}

/// Called as a change of the targets of `id` starts (`target_rules::change_targets_among`):
/// `legal_before` and `alternatives` per target, in the order of the engine's positions.
pub fn change_begin(
    g: &Game,
    id: ObjectId,
    body: &Body,
    how: TargetChange,
    forced: Option<&[Entity]>,
    legal_before: Vec<bool>,
    alternatives: Vec<Vec<Entity>>,
) -> Option<ChangeRec> {
    with_rec(|r| r.attempt = None);
    let copy = COPYING.with(|c| c.get() > 0);
    let rec = guarded("change", || {
        let mut rec = json!({
            "kind": "change",
            "how": format!("{how:?}"),
            "copy": copy,
            "forced": forced.map(entities),
        });
        match stack_item_board(g, id, body) {
            Ok((j, positions)) => {
                if let J::Object(m) = j {
                    for (k, v) in m {
                        rec[k] = v;
                    }
                }
                rec["positions"] = json!(positions);
                rec["engine"] = json!({
                    "legal_before": legal_before,
                    "alternatives": alternatives.iter().map(|v| entities(v)).collect::<Vec<_>>(),
                });
            }
            Err(e) => rec["skip"] = json!(e),
        }
        rec
    });
    Some(ChangeRec { rec })
}

/// Called with the final set of targets the player chose, before it's checked (CR 115.7e).
pub fn change_attempt(cur: &[ChosenMode]) {
    if !recording() {
        return;
    }
    with_rec(|r| r.attempt = Some(cur.to_vec()));
}

/// Called as the change ends: whether it changed anything, and the targets now.
pub fn change_end(g: &Game, c: ChangeRec, id: ObjectId, changed: bool) {
    let mut rec = c.rec;
    let attempt = with_rec(|r| r.attempt.take()).flatten();
    if rec.get("skip").is_none() {
        let r = guarded("change", || {
            let si = g.obj(id).stack.as_deref();
            let Some(si) = si else {
                return J::Null;
            };
            let flat = |cms: &[ChosenMode]| -> Vec<J> {
                cms.iter()
                    .flat_map(|m| m.targets.iter().flatten().map(|e| target(*e)))
                    .collect()
            };
            json!({
                "changed": changed,
                "after": flat(&si.chosen),
                "attempt": attempt.as_deref().map(flat),
            })
        });
        if r.is_null() {
            rec["skip"] = json!("not on the stack after the change");
        } else {
            for k in ["changed", "after", "attempt"] {
                rec["engine"][k] = r[k].clone();
            }
        }
    }
    push(rec);
}

/// The board and item of a spell or ability on the stack with its chosen targets (for a
/// change of its targets or a copy of it), and the position map of `instances`.
#[allow(clippy::type_complexity)]
fn stack_item_board(
    g: &Game,
    id: ObjectId,
    body: &Body,
) -> Result<(J, Vec<(usize, usize)>), String> {
    let si = g.obj(id).stack.as_deref().ok_or("not on the stack")?;
    let ctl = g.obj(id).controller;
    let mut ctx = g.stack_ctx(id);
    ctx.target_legality = true;
    let slots = slots_of(body);
    // A slot whose description names another slot's target ("another target creature that
    // player controls") is tagged for the targets chosen; a change or copy that moves the
    // other target would need it evaluated again.
    for s in &slots {
        let others = slots.iter().filter(|x| x.mode == s.mode).count();
        if (0..others).any(|j| crate::stack::mentions_target(&s.spec, j)) {
            return Err("a target described by another target".into());
        }
    }
    let inactive: BTreeSet<usize> = slots
        .iter()
        .filter(|s| s.spec.condition.is_some())
        .filter(|s| {
            !si.chosen.iter().any(|m| {
                m.mode == s.mode
                    && (0..m.targets.len()).any(|i| {
                        global_slot(&slots, m.mode, i) == Some(s.index) && !m.targets[i].is_empty()
                    })
            })
        })
        .map(|s| s.index)
        .collect();
    let mut sj = Vec::new();
    for s in &slots {
        sj.push(slot_json(g, s, !inactive.contains(&s.index), &ctx)?);
    }
    let mut tagged = Vec::new();
    for s in &slots {
        let mut cc = ctx.clone();
        if let Some(m) = si.chosen.iter().find(|m| m.mode == s.mode) {
            cc.targets = m.targets.clone();
        }
        tagged.push((s, cc));
    }
    let item = item_json(g, id, body, &ctx, &sj)?;
    let extra: Vec<ObjectId> = si
        .chosen
        .iter()
        .flat_map(|m| m.targets.iter().flatten())
        .filter_map(|e| e.object())
        .collect();
    let (board, pre) = Board::new(g, id, ctl).export(&tagged, &extra)?;
    let (inst, positions) = instances(g, &slots, &si.chosen, ctl, &inactive)?;
    let modes: Vec<usize> = si.chosen.iter().filter_map(|m| m.mode).collect();
    Ok((
        json!({
            "board": board,
            "pre": pre,
            "item": item,
            "chosen": inst,
            "modes": modes,
        }),
        positions,
    ))
}

/// Called by `copy_rules::copy_with_target` (CR 707.10e): the objects or players offered as
/// the copy's target and whether the engine found each legal for every instance of
/// "target" of `spell`.
pub fn copy_with_target(
    g: &Game,
    spell: ObjectId,
    controller: PlayerId,
    verdicts: &[(Entity, bool)],
) {
    let rec = guarded("copy_target", || {
        let mut rec = json!({"kind": "copy_target", "controller": pid(controller)});
        if !g.is_live(spell) {
            rec["skip"] = json!("a spell copied as it last existed");
            return rec;
        }
        let body = g.stack_body(spell);
        let o = g.obj(spell);
        if o.chars.colors != o.copiable.colors || o.chars.card_types != o.copiable.card_types {
            // The copy has the copiable values, not the effects on the original (CR 707.2);
            // the reference copies what the original is.
            rec["skip"] = json!("the original's characteristics differ from its copiable values");
            return rec;
        }
        match stack_item_board(g, spell, &body) {
            Ok((j, _)) => {
                if let J::Object(m) = j {
                    for (k, v) in m {
                        rec[k] = v;
                    }
                }
                rec["engine"] = json!({
                    "verdicts": verdicts.iter().map(|(e, ok)| json!([target(*e), ok])).collect::<Vec<_>>(),
                });
            }
            Err(e) => rec["skip"] = json!(e),
        }
        rec
    });
    push(rec);
}

/// Called after [`copy_with_target`]'s copy was made, or not, for the target `e`.
pub fn copy_with_target_made(e: Entity, made: bool) {
    with_rec(|r| {
        if let Some(last) = r
            .records
            .iter_mut()
            .rev()
            .find(|x| x["kind"] == "copy_target")
        {
            last["engine"]["made"] = json!({"target": target(e), "created": made});
        }
    });
}

// ---------------------------------------------------------------------------
// Test snapshots
// ---------------------------------------------------------------------------

/// With `MTG_STACK_SNAPSHOT=<dir>` set, writes the records of a finished
/// [`crate::testing::TestGame`] (one JSON line each, with the test's name) to a file of its
/// own per process in that directory. Does nothing otherwise.
pub fn snapshot_test_game(_g: &mut Game) {
    let Some(dir) = snapshot_dir() else {
        return;
    };
    let from_env = REC.with(|r| {
        r.try_borrow()
            .map(|b| b.as_ref().is_some_and(|x| x.from_env))
            .unwrap_or(false)
    });
    if !from_env {
        return;
    }
    let records = take();
    with_rec(|r| {
        r.resolving.clear();
        r.attempt = None;
        r.picked.clear();
    });
    if records.is_empty() || std::thread::panicking() {
        return;
    }
    let test = std::thread::current()
        .name()
        .unwrap_or("unnamed")
        .to_string();
    for (i, mut r) in records.into_iter().enumerate() {
        r["test"] = json!(test);
        r["index"] = json!(i);
        write_line(dir, &r);
    }
}

fn write_line(dir: &std::path::Path, line: &J) {
    use std::sync::{Mutex, OnceLock};
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let f = FILE.get_or_init(|| {
        std::fs::create_dir_all(dir).ok()?;
        let path = dir.join(format!("stack-{}.jsonl", std::process::id()));
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
    if let Some(f) = f {
        // One write per record (`record_file`): a crashed test leaves no truncated line.
        if let Ok(mut f) = f.lock() {
            let _ = crate::record_file::write_record(&mut *f, line);
        }
    }
}
