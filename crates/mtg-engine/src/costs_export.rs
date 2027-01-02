//! Export of the costs of spells and activated abilities to the input vocabulary of the
//! clean-room reference implementation of costs (`crates/mtg-costs-ref`), with what this
//! engine decided, for the differential harness `mtg-tools costs-diff` (work item
//! nversion-costs-2).
//!
//! The engine doesn't depend on the reference: this module writes plain JSON, which the
//! harness translates into the reference's model (`mtg-tools/src/costs_diff/model.rs`).
//! A record with a construct the reference's vocabulary can't express carries the reason
//! it's skipped (the first construct that stops it), and is never compared.
//!
//! # Records
//!
//! While recording is on ([`start`] in a thread, or `MTG_COSTS_SNAPSHOT=<dir>` for the
//! engine's tests, see [`snapshot_test_game`]), hooks in `casting.rs` (and the cost-change
//! code they call) append one record per spell cast and per non-mana ability activated
//! once its total cost is determined (CR 601.2f, 602.2b):
//!
//! - the announced choices (CR 601.2b): the alternative cost paid (if any), the
//!   additional costs announced (as the costs they add), X and how each Phyrexian symbol
//!   will be paid;
//! - each cost-changing effect that applied, with its amount as the engine evaluated it
//!   (the comparison is about costs, not about which effects apply or how they count);
//! - the total cost the engine locked in, the spell's mana value on the stack, the
//!   greatest X it offered;
//! - the payer's resources as the payment begins: life, mana pool, hand, graveyard and
//!   permanents with their mana abilities (only those of the forms the reference models);
//!   objects a cost part may take carry a tag (`tags`) the cost part names, so the
//!   engine's filters are evaluated here, as fixed sets;
//! - whether the engine found the cost payable and paid it, and how: the mana abilities
//!   activated and the mana they made, the permanents tapped for convoke or improvise,
//!   the cards exiled by delve, the objects sacrificed, discarded, exiled and tapped, the
//!   life paid, the mana spent and the mana left.

use crate::ability::*;
use crate::casting::{CastOption, PaidCost};
use crate::cost_order::put_elsewhere;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::mana::{ManaCost, ManaSymbol, ManaType};
use crate::object::{CastMethod, GameObject, Zone};
use crate::replacement::ReplEvent;
use crate::rule_statics::payment::CostOf;
use crate::types::*;
use serde_json::{json, Map, Value as J};
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};

/// The environment variable naming the snapshot directory.
pub const SNAPSHOT_ENV: &str = "MTG_COSTS_SNAPSHOT";

/// The skip reason of a record whose export panicked (an error of the harness run).
pub const EXPORT_PANICKED: &str = "export panicked";

/// The most outputs one mana ability is exported with.
const OUTPUT_CAP: usize = 64;

/// A triggered mana ability (CR 605.1b, 605.4a) could add mana as the cost is paid.
const TRIGGERED_MANA: &str = "triggered mana ability";

#[derive(Default)]
struct Recorder {
    records: Vec<J>,
    /// The record waiting for its payment.
    pending: Option<Pending>,
    /// Cost changes captured while the final total cost was determined.
    changes: Vec<J>,
    /// Why a captured change can't be expressed (the first one).
    change_skip: Option<String>,
    /// The spell's own additional costs added to its total cost.
    own: Vec<Cost>,
    /// The values of X offered at the last announcement, with the spell or ability they
    /// were offered for (a casting reversed before its total cost was determined leaves
    /// them behind: they're taken only by the record of the same spell or ability).
    x_offered: Option<(XFor, i64, i64)>,
    /// X one more than the greatest offered (`x_next_spell`, `x_next_ability`).
    x_next: Option<J>,
    /// The cost changes with each choice of targets tried for that X, while they're recorded
    /// (`x_next_targets`).
    by_targets: Option<Vec<J>>,
    /// The total cost before the ways of paying its hybrid and Phyrexian symbols are
    /// announced (CR 118.13a, `choose_payment_ways_for`).
    total_open: Option<Cost>,
    /// The total costs the player could choose from by announcing the halves of its hybrid
    /// symbols (CR 601.2b, `hybrid_halves::reduced`), `total_open` first.
    totals_open: Vec<Cost>,
    /// The player chose an order of the reductions that costs more than the cheapest
    /// (`activation_costs::choose_total`).
    dearer_order: bool,
    /// Started by the snapshot variable (written when its `TestGame` is dropped).
    from_env: bool,
}

struct Pending {
    rec: J,
    payer: PlayerId,
    /// The payer's permanents and whether each was tapped, as the payment began.
    perms: BTreeMap<ObjectId, bool>,
    hand: Vec<ObjectId>,
    graveyard: Vec<ObjectId>,
    life: i32,
    /// The life paid ([`life_paid`]), and whether an effect replaced losing some of it
    /// ([`losing_life`]).
    life_paid: u64,
    life_replaced: bool,
    /// Mana abilities activated during the payment: (source, ability uid, mana made).
    activated: Vec<(ObjectId, u64, Vec<ManaType>)>,
    /// Mana abilities of the payer's permanents: (source, uid) → index in the record.
    ability_index: BTreeMap<(ObjectId, u64), usize>,
}

/// What a value of X was offered for: the spell on the stack, or the source and ability
/// activated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum XFor {
    Spell(ObjectId),
    Ability(ObjectId, u64),
}

thread_local! {
    static REC: RefCell<Option<Recorder>> = const { RefCell::new(None) };
    static CAPTURE: Cell<bool> = const { Cell::new(false) };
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
        let mut b = r.borrow_mut();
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

/// Whether this thread records costs (cheap; the hooks return at once otherwise).
pub fn recording() -> bool {
    REC.with(|r| r.borrow().is_some()) || snapshot_dir().is_some()
}

/// Starts recording in this thread.
pub fn start() {
    REC.with(|r| *r.borrow_mut() = Some(Recorder::default()));
}

/// Stops recording in this thread and returns the records.
pub fn finish() -> Vec<J> {
    CAPTURE.with(|c| c.set(false));
    REC.with(|r| r.borrow_mut().take().map(|x| x.records).unwrap_or_default())
}

/// The records so far (recording goes on).
pub fn take() -> Vec<J> {
    REC.with(|r| {
        r.borrow_mut()
            .as_mut()
            .map(|x| std::mem::take(&mut x.records))
            .unwrap_or_default()
    })
}

// ---------------------------------------------------------------------------
// Capture of the cost changes (hooks in `total_cost_reduced`, `CostChanges::add`, the
// keyword reductions)
// ---------------------------------------------------------------------------

/// Whether the cost changes being applied are captured (the final determination of a
/// recorded total cost is under way).
pub(crate) fn capturing() -> bool {
    CAPTURE.with(|c| c.get())
}

/// Starts capturing the changes of the total cost about to be determined.
pub(crate) fn begin_total() {
    if !recording() {
        return;
    }
    with_rec(|r| {
        r.changes.clear();
        r.own.clear();
        r.change_skip = None;
        r.total_open = None;
        r.totals_open.clear();
        r.dearer_order = false;
    });
    CAPTURE.with(|c| c.set(true));
}

/// Stops capturing.
pub(crate) fn end_total() {
    CAPTURE.with(|c| c.set(false));
}

/// Runs `f`, which goes over changes already captured once more, without capturing them.
pub(crate) fn uncaptured<R>(f: impl FnOnce() -> R) -> R {
    let was = CAPTURE.with(|c| c.replace(false));
    let r = f();
    CAPTURE.with(|c| c.set(was));
    r
}

/// The total costs just determined, before the ways of paying hybrid and Phyrexian symbols
/// are announced (CR 118.13a), the least mana first: that the reductions' default order is
/// the cheapest is checked on the first, so it's left out when the player chose another
/// order; that every announcement of the hybrid halves is offered, on them all.
pub(crate) fn total_open(totals: &[Cost]) {
    if !recording() {
        return;
    }
    with_rec(|r| {
        r.total_open = totals.first().filter(|_| !r.dearer_order).cloned();
        r.totals_open = totals.to_vec();
    });
}

/// The player chose the order of the reductions; `dearer`: not the default one.
pub(crate) fn reductions_ordered(dearer: bool) {
    if recording() {
        with_rec(|r| r.dearer_order = dearer);
    }
}

fn take_total_open(g: &Game, ctx: &Ctx) -> J {
    with_rec(|r| r.total_open.take())
        .flatten()
        .and_then(|t| total_json(g, &t, ctx).ok())
        .unwrap_or(J::Null)
}

fn take_totals_open(g: &Game, ctx: &Ctx) -> J {
    let totals = with_rec(|r| std::mem::take(&mut r.totals_open)).unwrap_or_default();
    let all: Result<Vec<J>, String> = totals.iter().map(|t| total_json(g, t, ctx)).collect();
    all.map_or(J::Null, J::Array)
}

fn push_change(j: Result<J, String>) {
    with_rec(|r| match j {
        Ok(j) => r.changes.push(j),
        Err(e) => {
            if r.change_skip.is_none() {
                r.change_skip = Some(e);
            }
        }
    });
}

/// A cost change applied (`CostChanges::add`), its values evaluated in `ctx`.
pub(crate) fn change(g: &Game, change: &CostChange, ctx: &Ctx) {
    if !capturing() {
        return;
    }
    let n = |v: &Value| g.eval_value(v, ctx).max(0) as u64;
    let j = match change {
        CostChange::IncreaseGeneric(v) => {
            Ok(json!({"kind": "increase", "cost": {"mana": format!("{{{}}}", n(v))}}))
        }
        CostChange::IncreaseMana(m) => mana_text(m)
            .map(|s| json!({"kind": "increase", "cost": {"mana": s}}))
            .map_err(|e| format!("cost increase: {e}")),
        CostChange::AdditionalCost(c) => {
            let c = crate::kw::cumulative_upkeep::expand_repeated(g, c, ctx);
            loose_cost_spec(g, &c, ctx)
                .map(|s| json!({"kind": "increase", "cost": s}))
                .map_err(|e| format!("cost increase: {e}"))
        }
        CostChange::ReduceGeneric(v) => {
            Ok(json!({"kind": "reduce_generic", "amount": n(v), "floor_one": false}))
        }
        CostChange::ReduceGenericMinOne(v) => {
            Ok(json!({"kind": "reduce_generic", "amount": n(v), "floor_one": true}))
        }
        CostChange::ReduceColored(c, v) => Ok(json!({
            "kind": "reduce_mana",
            "cost": format!("{{{}}}", c.letter()),
            "times": n(v),
            "colored_only": false,
        })),
        CostChange::ReduceMana { mana, colored_only } => mana_text(mana)
            .map(|s| {
                json!({"kind": "reduce_mana", "cost": s, "times": 1, "colored_only": colored_only})
            })
            .map_err(|e| format!("cost reduction: {e}")),
        _ => return,
    };
    push_change(j);
}

/// A spell's own additional cost ("As an additional cost to cast this spell, ..."), as
/// added to its total cost.
pub(crate) fn own_additional(c: &Cost) {
    if !capturing() {
        return;
    }
    with_rec(|r| r.own.push(c.clone()));
}

/// A generic reduction a keyword makes (affinity, emerge, undaunted).
pub(crate) fn keyword_reduction(name: &str, n: u32) {
    if !capturing() || n == 0 {
        return;
    }
    push_change(Ok(
        json!({"kind": "reduce_generic", "amount": n, "floor_one": false, "keyword": name}),
    ));
}

/// The values of X the player was offered (CR 601.2b) for `what`.
pub(crate) fn x_offered(what: XFor, min: i64, max: i64) {
    if !recording() {
        return;
    }
    with_rec(|r| {
        r.x_offered = Some((what, min, max));
        r.x_next = None;
    });
}

/// The changes captured since [`begin_total`] (and the spell's own additional costs), taken.
fn take_changes() -> (Vec<J>, Option<String>) {
    with_rec(|r| {
        r.own.clear();
        (std::mem::take(&mut r.changes), r.change_skip.take())
    })
    .unwrap_or_default()
}

/// The minimum total mana a spell's total cost is raised to (Trinisphere, CR 601.2f): the
/// effects' own amount (the reference raises the total cost to it).
fn minimum_of(g: &Game, p: PlayerId, id: ObjectId, chars: &crate::object::Characteristics) -> u64 {
    crate::cast_rules::minimum_spell_cost(g, p, id, chars, false) as u64
}

/// What a reduction of the alternative cost itself still takes off what its {X} stands for with
/// X = `x` (a foretell cost "equal to its mana cost reduced by {2}", `ManaCost::x_reduced`): the
/// reference is given the cost as it's written, and this as a reduction of the total cost.
fn off_x(opt: &CastOption, x: i64) -> Option<J> {
    let m = opt.alt_cost.as_ref()?.mana.as_ref()?;
    let x = u32::try_from(x).ok()?;
    let n = (x * m.x_count()).saturating_sub(m.x_amount(x));
    (n > 0).then(|| json!({"kind": "reduce_generic", "amount": n, "floor_one": false}))
}

/// X one more than the greatest offered for the spell `id` (`n`, CR 601.2b;
/// `default-numbers`), for the harness's check that a greater X couldn't be paid: whether
/// anything but its cost rules it out (`allowed`: the text's bounds and what lets it be cast,
/// checked by the caster; here the alternative cost's parts described with X, the targets and the
/// prohibitions, as `cast_inner` checks each value), whether the engine's own check finds its cost
/// payable, and the cost changes of its total cost (captured as for the final total).
#[allow(clippy::too_many_arguments)]
pub(crate) fn x_next_spell(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    id: ObjectId,
    chars: &crate::object::Characteristics,
    opt: &CastOption,
    extra: &Cost,
    cast: &crate::object::CastInfo,
    n: i64,
    allowed: bool,
) {
    if !recording() {
        return;
    }
    let j = g.with_spell_x(id, n, |g| {
        guarded(|| {
            let alt_ok = match &opt.alt_cost {
                Some(c) if crate::x_cost_filters::payable_x_values(g, p, Some(id), c).is_some() => {
                    crate::x_cost_filters::payable_with_x(g, p, Some(id), c, n)
                }
                _ => true,
            };
            let other_ok = allowed
                && alt_ok
                && crate::default_x::spell_x_targets_possible(g, p, id, cast, n)
                && !g.proposed_cast_prohibited(p, card, id, n);
            let cost_payable =
                crate::default_x::spell_x_cost_payable(g, p, id, chars, opt, extra, cast, n);
            begin_total();
            let _ = g.total_cost_ways(p, id, chars, opt, n as u32, extra);
            end_total();
            let (mut effects, skip) = take_changes();
            effects.extend(off_x(opt, n));
            Ok(json!({
                "x": n,
                "other_ok": other_ok,
                "cost_payable": cost_payable,
                "effects": effects,
                "minimum": minimum_of(g, p, id, chars),
                "skip": skip,
            }))
        })
    });
    let j = j.unwrap_or_else(|e| json!({"x": n, "skip": e}));
    with_rec(|r| r.x_next = Some(j));
}

/// Whether some targets the spell of the last [`x_next_spell`] could have with that X leave
/// it a cost that could be paid (CR 601.2c, 601.2f: Fireball's "{1} more to cast for each
/// target beyond the first", Hinata's "{1} less to cast for each target"), as `payable`, the
/// engine's own check, says (`None`: too many to try). If none does, the cost changes with each
/// choice of targets are recorded (`by_targets`), for the harness to check that none of them can
/// be paid for; `x_next_spell`'s own changes suppose the targets that make it cheapest.
pub(crate) fn x_next_targets(payable: impl FnOnce() -> Option<bool>) {
    if !recording() {
        return;
    }
    with_rec(|r| r.by_targets = Some(vec![]));
    let ok = payable();
    with_rec(|r| {
        let tried = r.by_targets.take().unwrap_or_default();
        let Some(next) = r.x_next.as_mut() else {
            return;
        };
        match ok {
            Some(true) => {}
            Some(false) => next["by_targets"] = json!(tried),
            None => next["skip"] = json!("too many choices of targets"),
        }
    });
}

/// Whether the choices of targets tried are recorded ([`x_next_targets`]).
pub(crate) fn recording_targets() -> bool {
    recording() && with_rec(|r| r.by_targets.is_some()).unwrap_or(false)
}

/// The spell `id` with the targets it now has was tried ([`x_next_targets`]): the changes of
/// its total cost, unless other targets gave the same.
pub(crate) fn targets_tried(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    chars: &crate::object::Characteristics,
    opt: &CastOption,
    x: u32,
    extra: &Cost,
) {
    let j = guarded(|| {
        begin_total();
        let _ = g.total_cost_ways(p, id, chars, opt, x, extra);
        end_total();
        let (mut effects, skip) = take_changes();
        effects.extend(off_x(opt, i64::from(x)));
        Ok(json!({
            "effects": effects,
            "minimum": minimum_of(g, p, id, chars),
            "skip": skip,
        }))
    });
    let j = j.unwrap_or_else(|e| json!({ "skip": e }));
    with_rec(|r| {
        if let Some(tried) = r.by_targets.as_mut().filter(|v| !v.contains(&j)) {
            tried.push(j);
        }
    });
}

/// [`x_next_spell`] for an activated ability's X (`allowed`: the text's bounds and
/// conditions on X), its total cost determined as `activate_inner` does before the targets
/// are chosen.
#[allow(clippy::too_many_arguments)]
pub(crate) fn x_next_ability(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
    alt: Option<&Cost>,
    ctx: &Ctx,
    n: i64,
    allowed: bool,
) {
    if !recording() {
        return;
    }
    let j = guarded(|| {
        begin_total();
        let _ = g.ability_total_cost_with(p, src, a, act, None, n.max(0) as u32, alt);
        end_total();
        let (effects, skip) = take_changes();
        let cost_payable =
            uncaptured(|| g.activation_payable_with_x(p, src, a, act, n.max(0), alt, ctx));
        Ok(json!({
            "x": n,
            "other_ok": allowed,
            "cost_payable": cost_payable,
            "effects": effects,
            "minimum": 0,
            "skip": skip,
        }))
    });
    let j = j.unwrap_or_else(|e| json!({"x": n, "skip": e}));
    with_rec(|r| r.x_next = Some(j));
}

// ---------------------------------------------------------------------------
// Translation helpers
// ---------------------------------------------------------------------------

fn pid(p: PlayerId) -> u32 {
    p.0 as u32
}

fn oid(o: ObjectId) -> u32 {
    o.0
}

fn mana_type(t: ManaType) -> &'static str {
    match t {
        ManaType::W => "W",
        ManaType::U => "U",
        ManaType::B => "B",
        ManaType::R => "R",
        ManaType::G => "G",
        ManaType::C => "C",
    }
}

fn card_type(t: CardType) -> Option<&'static str> {
    Some(match t {
        CardType::Artifact => "artifact",
        CardType::Battle => "battle",
        CardType::Creature => "creature",
        CardType::Enchantment => "enchantment",
        CardType::Instant => "instant",
        CardType::Kindred => "kindred",
        CardType::Land => "land",
        CardType::Planeswalker => "planeswalker",
        CardType::Sorcery => "sorcery",
        _ => return None,
    })
}

/// A printed (or announced) mana cost as text the reference parses; symbols it doesn't
/// know are an error.
fn mana_text(m: &ManaCost) -> Result<String, String> {
    let mut s = String::new();
    for sym in &m.symbols {
        match sym {
            ManaSymbol::Y | ManaSymbol::Z => return Err("{Y} or {Z}".into()),
            ManaSymbol::Half(_) => return Err("half mana".into()),
            ManaSymbol::Infinity => return Err("{∞}".into()),
            ManaSymbol::PhyrexianAny(..)
            | ManaSymbol::AnyType(..)
            | ManaSymbol::AnyTypeColorless => return Err("mana of any type in a cost".into()),
            _ => s.push_str(&sym.to_string()),
        }
    }
    Ok(s)
}

/// The total cost's mana as the engine locked it in: symbols as text, whether mana of any
/// type may pay its symbols (CR 118.14, 609.4b), and whether it's unpayable (CR 118.6).
fn total_mana(m: &ManaCost) -> Result<(Vec<String>, bool, bool), String> {
    let mut out = Vec::new();
    let mut any = false;
    let mut unpayable = false;
    for sym in &m.symbols {
        let t = match *sym {
            ManaSymbol::Y | ManaSymbol::Z => return Err("total cost: {Y} or {Z}".into()),
            ManaSymbol::Half(_) => return Err("total cost: half mana".into()),
            ManaSymbol::X => return Err("total cost: {X} left unannounced".into()),
            ManaSymbol::Infinity => {
                unpayable = true;
                continue;
            }
            ManaSymbol::PhyrexianAny(a, None) => {
                any = true;
                format!("{{{}/P}}", a.letter())
            }
            ManaSymbol::PhyrexianAny(a, Some(b)) => {
                any = true;
                format!("{{{}/{}/P}}", a.letter(), b.letter())
            }
            ManaSymbol::AnyType(a, None) => {
                any = true;
                format!("{{{}}}", a.letter())
            }
            ManaSymbol::AnyType(a, Some(b)) => {
                any = true;
                format!("{{{}/{}}}", a.letter(), b.letter())
            }
            ManaSymbol::AnyTypeColorless => {
                any = true;
                "{C}".into()
            }
            s => s.to_string(),
        };
        out.push(t);
    }
    Ok((out, any, unpayable))
}

/// Tags given to the objects a cost part may take ("sacrifice a creature": the creatures
/// the payer controls; the engine evaluates the filter, the reference reads a fixed set).
#[derive(Default)]
struct Tags {
    next: u32,
    of: BTreeMap<ObjectId, Vec<String>>,
    /// The permanents the total cost's sacrifice parts could take.
    sacrificed: Vec<ObjectId>,
    /// A graveyard-exile part, or delve, could take a card only a payment the engine doesn't plan
    /// puts there (`fed_cards`, `kw::delve::leaves_out_fed_cards`): the reference may find that
    /// payment.
    widened: bool,
}

impl Tags {
    /// The tags of a payment of `total`.
    fn of_total(g: &Game, p: PlayerId, total: &Cost, ctx: &Ctx) -> Self {
        let sacrificed = total.parts.iter().filter_map(|c| match c {
            CostPart::Sacrifice { filter, .. } => Some(g.objects_matching(filter, ctx)),
            _ => None,
        });
        Tags {
            sacrificed: sacrificed
                .flatten()
                .filter(|o| g.obj(*o).controller == p)
                .collect(),
            ..Default::default()
        }
    }

    fn tag(&mut self, objs: impl IntoIterator<Item = ObjectId>) -> String {
        self.next += 1;
        let t = format!("~t{}", self.next);
        for o in objs {
            self.of.entry(o).or_default().push(t.clone());
        }
        t
    }
}

fn count_of(g: &Game, v: &Value, ctx: &Ctx) -> Result<u64, String> {
    let n = g.eval_value(v, ctx);
    if n < 0 {
        return Err("negative count in a cost".into());
    }
    Ok(n as u64)
}

/// A cost as the reference's `CostSpec` (`mana`, `life`, `other`, `loyalty`). Objects the
/// parts may take are tagged in `tags`.
fn cost_spec(g: &Game, p: PlayerId, c: &Cost, ctx: &Ctx, tags: &mut Tags) -> Result<J, String> {
    let mut m = Map::new();
    if let Some(mc) = &c.mana {
        if !mc.symbols.is_empty() {
            m.insert("mana".into(), json!(mana_text(mc)?));
        }
    }
    let mut life = 0u64;
    let mut loyalty: Option<i64> = None;
    let mut other = Vec::new();
    let on_bf = |f: &Filter| -> Vec<ObjectId> {
        g.objects_matching(f, ctx)
            .into_iter()
            .filter(|o| g.is_in_zone(*o, Zone::Battlefield) && g.obj(*o).controller == p)
            .collect()
    };
    for part in &c.parts {
        // Objects chosen together ("with total mana value 8 or greater", "with fifteen
        // black mana symbols among them"): the reference takes each object on its own.
        if crate::x_cost_filters::part_has_x_filter(part)
            || format!("{part:?}").contains("Together(")
        {
            return Err("a cost part choosing objects by what they have together".into());
        }
        if let CostPart::TapUntapped { filter, .. } | CostPart::Sacrifice { filter, .. } = part {
            if crate::casting::filter_names_other_controller(filter) {
                return Err("a cost part taking another player's permanent".into());
            }
        }
        match part {
            // The reference pays the parts one by one.
            CostPart::And => {}
            CostPart::Tap => other.push(json!({"tap_self": true})),
            CostPart::Untap => other.push(json!({"untap_self": true})),
            CostPart::PayLife(v) => life += count_of(g, v, ctx)?,
            CostPart::Loyalty(n) => *loyalty.get_or_insert(0) += *n as i64,
            CostPart::SacrificeSelf => other.push(json!({"sacrifice_self": true})),
            CostPart::Sacrifice { filter, count } => {
                let t = tags.tag(on_bf(filter));
                other.push(json!({"sacrifice": t, "count": count_of(g, count, ctx)?}));
            }
            CostPart::Discard {
                filter,
                count,
                random: false,
            } => {
                let objs: Vec<ObjectId> = g.players[p.idx()]
                    .hand
                    .iter()
                    .copied()
                    .filter(|o| g.matches(*o, filter, ctx))
                    .collect();
                let t = tags.tag(objs);
                other.push(json!({"discard": t, "count": count_of(g, count, ctx)?}));
            }
            CostPart::Exile {
                filter,
                zone,
                count,
            } if matches!(zone, ZoneKind::Hand | ZoneKind::Graveyard) => {
                let others = g.players.iter().filter(|q| q.id != p).any(|q| {
                    let l = if *zone == ZoneKind::Hand {
                        &q.hand
                    } else {
                        &q.graveyard
                    };
                    l.iter().any(|o| g.matches(*o, filter, ctx))
                });
                if others {
                    return Err("a cost part taking another player's card".into());
                }
                let list = if *zone == ZoneKind::Hand {
                    &g.players[p.idx()].hand
                } else {
                    &g.players[p.idx()].graveyard
                };
                let mut objs: Vec<ObjectId> = list
                    .iter()
                    .copied()
                    .filter(|o| g.matches(*o, filter, ctx))
                    .collect();
                if *zone == ZoneKind::Graveyard {
                    let enough = objs.len() as u64 >= count_of(g, count, ctx)?;
                    objs.extend(fed_cards(g, p, part, filter, enough, ctx, tags));
                }
                let t = tags.tag(objs);
                let key = if *zone == ZoneKind::Hand {
                    "exile_hand"
                } else {
                    "exile_graveyard"
                };
                other.push(json!({key: t, "count": count_of(g, count, ctx)?}));
            }
            CostPart::TapUntapped { filter, count } => {
                let t = tags.tag(on_bf(filter));
                other.push(json!({"tap_untapped": t, "count": count_of(g, count, ctx)?}));
            }
            CostPart::RemoveCounters { kind, count } => other
                .push(json!({"remove_counters": kind.as_str(), "count": count_of(g, count, ctx)?})),
            CostPart::AddCounters { kind, count } => other
                .push(json!({"put_counters": kind.as_str(), "count": count_of(g, count, ctx)?})),
            other_part => return Err(format!("cost part {}", part_name(other_part))),
        }
    }
    if life > 0 {
        m.insert("life".into(), json!(life));
    }
    if let Some(l) = loyalty {
        m.insert("loyalty".into(), json!(l));
    }
    if !other.is_empty() {
        m.insert("other".into(), json!(other));
    }
    Ok(J::Object(m))
}

/// What the payment itself may put into `p`'s graveyard for its graveyard-exile part `part`
/// to take (CR 601.2g-h, 602.2b; the reference's reading 6): the cards in `p`'s hand (another
/// part may discard them) and `p`'s permanents (another part may sacrifice them, or their own
/// mana ability first: Reckless Barbarian for Vault Robber's {1}) that `part` accepts as the
/// cards they would be there. Each is tagged whether or not the cost has such a part: the
/// reference exiles only what its payment has put into that graveyard, and knows what goes
/// elsewhere (tokens, other players' permanents, `not_to_graveyard`).
///
/// Where the graveyard lacks the cards (not `enough`), a permanent its own mana ability
/// sacrifices is left out if the engine plans no such payment with it (register
/// `default-cost-helpers`), unless a sacrifice part could take it too: the reference may then
/// pay in a way the engine doesn't plan (`Tags::widened`).
fn fed_cards(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    filter: &Filter,
    enough: bool,
    ctx: &Ctx,
    tags: &mut Tags,
) -> Vec<ObjectId> {
    let mut c = ctx.clone();
    let on_stack = |s: ObjectId| g.is_in_zone(s, Zone::Stack);
    c.cost_of = Some(if ctx.source.is_some_and(on_stack) {
        CostOf::Spell
    } else {
        CostOf::Ability
    });
    let chars = ctx.source.map(|s| g.obj(s).chars.clone());
    let chars = chars.unwrap_or_default();
    let planned = crate::cost_order::mana_permanents_for(g, p, part, &chars, &c);
    let there = crate::cost_order::anywhere(filter);
    let hand = g.players[p.idx()].hand.iter().copied();
    let mut out: Vec<ObjectId> = hand.filter(|o| g.matches(*o, &there, ctx)).collect();
    for o in g.battlefield.iter().copied() {
        let ob = g.obj(o);
        if ob.controller != p || !crate::cost_order::matches_as_card(g, ob, &there, ctx) {
            continue;
        }
        if !enough && sacrificed_for_its_mana(g, o) && !planned.contains(&o) {
            if !tags.sacrificed.contains(&o) {
                continue;
            }
            tags.widened = true;
        }
        out.push(o);
    }
    out
}

/// Whether `o` has a mana ability that costs sacrificing it.
fn sacrificed_for_its_mana(g: &Game, o: ObjectId) -> bool {
    g.obj(o).chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Activated(x)
            if x.is_mana_ability && x.cost.parts.iter().any(|c| matches!(c, CostPart::SacrificeSelf)))
    })
}

/// A cost a cost-changing effect adds (an increase): only mana, life and loyalty (objects
/// it would take aren't tagged).
fn loose_cost_spec(g: &Game, c: &Cost, ctx: &Ctx) -> Result<J, String> {
    if c.parts
        .iter()
        .any(|p| !matches!(p, CostPart::PayLife(_) | CostPart::Loyalty(_)))
    {
        return Err(format!(
            "non-mana cost part {}",
            c.parts.first().map(part_name).unwrap_or_default()
        ));
    }
    let mut tags = Tags::default();
    cost_spec(g, ctx.controller, c, ctx, &mut tags)
}

fn part_name(p: &CostPart) -> String {
    let d = format!("{p:?}");
    d.split(|c: char| !c.is_alphanumeric())
        .next()
        .unwrap_or("?")
        .to_string()
}

// ---------------------------------------------------------------------------
// The payer's resources
// ---------------------------------------------------------------------------

fn type_names(c: &crate::object::Characteristics) -> Vec<&'static str> {
    c.card_types.iter().filter_map(card_type).collect()
}

fn colors(c: &crate::object::Characteristics) -> Vec<String> {
    c.colors.iter().map(|x| x.letter().to_string()).collect()
}

/// `not_to_graveyard`: something would put the card somewhere else than into its owner's
/// graveyard if it were discarded, or the permanent if it were sacrificed (Rest in Peace,
/// madness; CR 614.6): no part of the cost can then exile it from there.
fn export_card(g: &Game, id: ObjectId, tags: &Tags) -> J {
    let o = g.obj(id);
    let c = &o.chars;
    json!({
        "id": oid(id),
        "name": c.name.as_str(),
        "mana_cost": c.mana_cost.as_ref().and_then(|m| mana_text(m).ok()),
        "types": type_names(c),
        "subtypes": c.subtypes.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "tags": tags.of.get(&id).cloned().unwrap_or_default(),
        "colors": colors(c),
        "snow": c.has_supertype(Supertype::Snow),
        "power": c.power.unwrap_or(0),
        "not_to_graveyard": matches!(o.zone, Zone::Hand(_))
            && put_elsewhere(g, o.owner, id, MoveCause::Discard),
    })
}

/// A mana ability in the reference's terms: `{T}`, "sacrifice this" and life costs, and
/// the outputs it can make. `Ok(None)`: it can't be activated now and needn't be modeled.
fn mana_ability(
    g: &Game,
    o: &GameObject,
    a: &Ability,
    act: &ActivatedAbility,
) -> Result<Option<J>, String> {
    let ctx = Ctx::new(Some(o.id), o.controller);
    // An ability that can't be activated (Katabatic Winds, "activated abilities of
    // artifacts can't be activated", a controlled player's lands only) isn't a resource.
    if g.activation_prohibited(o.controller, o.id, true)
        || !crate::kw::activation_allowed(g, o.controller, o.id, a)
        || !crate::player_control::mana_source_allowed(g, o.controller, o.id)
    {
        return Ok(None);
    }
    let taps = act.cost.parts.iter().any(|c| matches!(c, CostPart::Tap));
    let unusable = || taps && o.tapped;
    let fail = |e: String| if unusable() { Ok(None) } else { Err(e) };
    if act
        .cost
        .mana
        .as_ref()
        .is_some_and(|m| !m.symbols.is_empty())
    {
        return fail("mana ability with a mana cost".into());
    }
    if act.activator.is_some() || act.any_player || act.only_opponents {
        return fail("mana ability another player may activate".into());
    }
    if act.condition.is_some() || act.timing != ActivationTiming::Instant {
        return fail("mana ability with an activation restriction".into());
    }
    let mut life = 0u64;
    let mut sac = false;
    for part in &act.cost.parts {
        match part {
            CostPart::Tap => {}
            CostPart::SacrificeSelf => sac = true,
            CostPart::PayLife(v) => life += count_of(g, v, &ctx)?,
            other => return fail(format!("mana ability cost part {}", part_name(other))),
        }
    }
    // "Activate only once each turn" (CR 602.5b): one that has reached its limit isn't a
    // resource, and the reference would activate again and again one that neither taps nor
    // sacrifices its source (Kozilek's Translator; its reading 8).
    let used = crate::ability_origin::counted_as(a.uid);
    let this_turn = i64::from(o.activations_this_turn.get(&used).copied().unwrap_or(0));
    let in_all = i64::from(o.activations.get(&used).copied().unwrap_or(0));
    let limits = [
        act.max_per_turn.map(|n| i64::from(n) - this_turn),
        (act.max_per_turn_value.as_ref()).map(|v| g.eval_value(v, &ctx) - this_turn),
        act.max_total.map(|n| i64::from(n) - in_all),
    ];
    match limits.into_iter().flatten().min() {
        Some(left) if left <= 0 => return Ok(None),
        Some(_) if !taps && !sac => {
            return fail("mana ability with a limit on its activations".into())
        }
        _ => {}
    }
    // The cost as effects change it ("Mana abilities of ~ cost an additional 1 life").
    let total = g.ability_total_cost(o.controller, o.id, a, act);
    if format!("{:?}", total.parts) != format!("{:?}", act.cost.parts) || total.mana.is_some() {
        return fail("mana ability with a changed cost".into());
    }
    let mut self_damage = false;
    let effect = &act.body.effect;
    let plain = match effect {
        Effect::AddMana { .. } => true,
        Effect::Seq(v) => v.iter().all(|e| match e {
            Effect::AddMana { .. } => true,
            Effect::DealDamage { to, .. } if matches!(to, Sel::Players(PlayerRef::You)) => {
                self_damage = true;
                true
            }
            _ => false,
        }),
        _ => false,
    };
    if !plain {
        return fail("mana ability with another effect".into());
    }
    if crate::mana_abilities::effect_restriction(effect).is_some() {
        return fail("mana with a spend restriction".into());
    }
    let Some(ways) = crate::mana_abilities::production_ways(g, effect, &ctx) else {
        return fail("mana ability whose mana isn't known in advance".into());
    };
    let one = crate::mana_abilities::one_type_units(g, effect, &ctx);
    // Mana an effect makes the permanent produce instead (Ritual of Subdual): each way the
    // replacement effects can apply is an output.
    let mut all_outputs: Vec<Vec<ManaType>> = Vec::new();
    let made = ways.into_iter().flat_map(|(units, _)| {
        let made = crate::mana_abilities::Production::new(units, one);
        if taps {
            crate::mana_abilities::replaced_units(g, o.id, o.controller, made)
        } else {
            vec![made]
        }
    });
    for made in made {
        let mut outputs: Vec<Vec<ManaType>> = vec![vec![]];
        for (start, len, _) in made.choices() {
            let mut next = Vec::new();
            for o in &outputs {
                for t in &made.units[start] {
                    let mut v = o.clone();
                    v.extend(std::iter::repeat_n(*t, len));
                    next.push(v);
                }
            }
            outputs = next;
            if outputs.len() > OUTPUT_CAP {
                return fail("mana ability with too many outputs".into());
            }
        }
        all_outputs.extend(outputs);
    }
    let outputs = all_outputs;
    // Each output as a sorted multiset, without repeats.
    let mut set = BTreeSet::new();
    for mut o in outputs {
        o.sort();
        set.insert(o.iter().map(|t| mana_type(*t)).collect::<Vec<_>>());
    }
    Ok(Some(json!({
        "tap": taps,
        "sacrifice": sac,
        "life": life,
        "outputs": set.into_iter().collect::<Vec<_>>(),
        "self_damage": self_damage,
    })))
}

fn export_permanent(
    g: &Game,
    p: PlayerId,
    o: &GameObject,
    tags: &Tags,
    index: &mut BTreeMap<(ObjectId, u64), usize>,
    omitted: &mut Vec<String>,
) -> Result<J, String> {
    let c = &o.chars;
    let mut abilities = Vec::new();
    for a in &c.abilities {
        let AbilityKind::Activated(act) = &a.kind else {
            if let AbilityKind::Triggered(t) = &a.kind {
                if t.is_mana_ability {
                    omitted.push(TRIGGERED_MANA.into());
                }
            }
            continue;
        };
        if !act.is_mana_ability {
            continue;
        }
        // A mana ability the reference can't model is left out: the reference then has
        // fewer resources than the engine (what it can pay, the engine can).
        match mana_ability(g, o, a, act) {
            Ok(Some(j)) => {
                index.insert((o.id, a.uid), abilities.len());
                abilities.push(j);
            }
            Ok(None) => {}
            Err(e) => omitted.push(e),
        }
    }
    let counters: Map<String, J> = o
        .counters
        .iter()
        .map(|(k, v)| (k.to_string(), json!(v)))
        .collect();
    Ok(json!({
        "id": oid(o.id),
        "name": c.name.as_str(),
        "controller": pid(p),
        "types": type_names(c),
        "subtypes": c.subtypes.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        "tags": tags.of.get(&o.id).cloned().unwrap_or_default(),
        "colors": colors(c),
        "snow": c.has_supertype(Supertype::Snow),
        "token": o.is_token(),
        "owner": pid(o.owner),
        "not_to_graveyard": put_elsewhere(g, p, o.id, MoveCause::Sacrifice),
        "mana_value": g.mana_value_of(o.id),
        "power": o.power(),
        "tapped": o.tapped,
        "sick": o.summoning_sick,
        "haste": o.has_keyword(KeywordKind::Haste)
            || crate::as_though::as_though_haste(g, o.id, crate::as_though::HasteUse::Activate(p)),
        "counters": counters,
        "mana_abilities": abilities,
    }))
}

fn pool_unit(g: &Game, m: &crate::mana::Mana) -> Result<J, String> {
    if m.restriction.is_some() || m.rider.is_some() {
        return Err("mana with a spend restriction or rider in the pool".into());
    }
    let source = m.source.map(|s| {
        let c = &g.obj(s).chars;
        json!({
            "types": type_names(c),
            "subtypes": c.subtypes.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "snow": m.snow,
        })
    });
    Ok(json!({"ty": mana_type(m.ty), "source": source, "snow": m.snow}))
}

/// What the payer has as the payment begins.
fn export_resources(
    g: &Game,
    p: PlayerId,
    tags: &Tags,
    index: &mut BTreeMap<(ObjectId, u64), usize>,
    omitted: &mut Vec<String>,
) -> Result<(J, J), String> {
    let mut players = Vec::new();
    for pl in &g.players {
        let mine = pl.id == p;
        let mut pool: Vec<J> = Vec::new();
        if mine {
            for m in &pl.mana_pool.mana {
                match pool_unit(g, m) {
                    Ok(j) => pool.push(j),
                    Err(e) => omitted.push(e),
                }
            }
        }
        players.push(json!({
            "id": pid(pl.id),
            "life": pl.life,
            "left": !pl.in_game(),
            "pool": pool,
            "hand": if mine { pl.hand.iter().map(|c| export_card(g, *c, tags)).collect::<Vec<_>>() } else { vec![] },
            "graveyard": if mine { pl.graveyard.iter().map(|c| export_card(g, *c, tags)).collect::<Vec<_>>() } else { vec![] },
        }));
    }
    if !crate::special_actions::mana_offers(g, p).is_empty() {
        omitted.push("mana from a special action (Channel)".into());
    }
    // "Exile this card from your hand: Add {R}." (Simian Spirit Guide, CR 113.6): the reference
    // knows the mana abilities of permanents only.
    if crate::mana_abilities::cards_with_mana_abilities(g, p)
        .next()
        .is_some()
    {
        omitted.push("mana ability of a card in a hand or a graveyard".into());
    }
    let mut perms = Vec::new();
    for o in g.permanents() {
        if o.controller == p {
            perms.push(export_permanent(g, p, o, tags, index, omitted)?);
        } else {
            // Another player's mana abilities the payer could activate aren't modeled, nor
            // triggered mana abilities (CR 605.4a, "Whenever a player taps a land for
            // mana, that player adds ...").
            for a in &o.chars.abilities {
                if let AbilityKind::Triggered(t) = &a.kind {
                    if t.is_mana_ability {
                        omitted.push(TRIGGERED_MANA.into());
                    }
                }
                if let AbilityKind::Activated(act) = &a.kind {
                    if act.is_mana_ability
                        && (act.any_player
                            || act.activator.is_some()
                            || crate::cast_rules::may_activate_others_mana_ability(g, p, o.id, a))
                    {
                        omitted.push("another player's mana ability the payer may activate".into());
                    }
                }
            }
        }
    }
    Ok((json!(players), json!(perms)))
}

/// Constructs the reference doesn't model that change how the total cost is stated: the
/// record is skipped. (Life paying mana symbols is announced with the ways of paying them,
/// so the locked-in total has the life, CR 118.13a.)
fn total_skips(g: &Game, p: PlayerId) -> Result<(), String> {
    if !crate::payment_rules::life_for_mana(g, p).is_empty() {
        return Err("life may pay mana symbols (K'rrik)".into());
    }
    Ok(())
}

/// Whether `total` has several payments of life (that for its symbols is one) and an effect may do
/// something else than take the life of each: the reference pays them all at once.
fn life_payments_changed(g: &Game, p: PlayerId, total: &Cost, ctx: &Ctx) -> bool {
    use crate::life_payments::{amounts, changed};
    let for_life = |s: &ManaSymbol| crate::cost_rules::life_for_symbol(*s, &[]).is_some();
    let symbols = (total.mana.as_ref()).is_some_and(|m| m.symbols.iter().any(for_life));
    amounts(g, &total.parts, ctx).len() + usize::from(symbols) > 1 && changed(g, p)
}

/// Constructs around the payment of `total` the reference doesn't model: only the payment isn't
/// compared.
fn payment_skips(g: &Game, p: PlayerId, total: &Cost, ctx: &Ctx) -> Result<(), String> {
    if g.special.pool_only.is_some() {
        return Err("paid from the mana pool alone".into());
    }
    // Paying life or sacrificing forbidden (Platinum Emperion, Angel of Jubilation, Sylex; Quark's
    // Treasures): the reference has no such restriction.
    use crate::rule_statics::payment::{forbids_life, forbids_sacrifice, CostOf};
    if g.cant_lose_life(p)
        || forbids_life(g, p, Some(CostOf::Spell))
        || forbids_life(g, p, Some(CostOf::Ability))
        || forbids_life(g, p, Some(CostOf::ManaAbility))
    {
        return Err("paying life forbidden".into());
    }
    if g.permanents().any(|o| {
        let mut costs = [CostOf::Spell, CostOf::Ability, CostOf::ManaAbility].into_iter();
        o.controller == p
            && (g.cant_be_sacrificed(o.id) || costs.any(|c| forbids_sacrifice(g, p, o.id, Some(c))))
    }) {
        return Err("sacrificing forbidden".into());
    }
    // Mana spent as though it were mana of another type or color (CR 609.4b: Celestial
    // Dawn, Sunglasses of Urza, Chromatic Orrery, Mycosynth Lattice, False Dawn).
    let rules = crate::kw::spend_rules::with_player_rules(g, p, &Default::default());
    if crate::as_though::spends_as_any_color(g, p)
        || !rules.as_color.is_empty()
        || !rules.colorless_only.is_empty()
        || rules.snow_any_color
    {
        return Err("mana spent as though it were mana of another type or color".into());
    }
    // A replacement of paying life (CR 118.11's kind: Ashiok, Wicked Manipulator).
    if g.statics.customs.iter().any(|(_, ctl, name)| {
        *ctl == p && name == crate::kw::pay_life_exile_instead::PAY_LIFE_EXILE_INSTEAD
    }) {
        return Err("a replacement of paying life".into());
    }
    if life_payments_changed(g, p, total, ctx) {
        return Err("several payments of life, and a replacement of losing it".into());
    }
    // Triggered mana abilities of resolved spells ("Until end of turn, whenever a player
    // taps an Island for mana, that player adds an additional {U}", CR 605.4a) and of planes.
    if crate::mana_abilities::mana_triggers_of_no_permanent(g) {
        return Err(TRIGGERED_MANA.into());
    }
    Ok(())
}

fn phyrexian_ways(g: &Game, stack_obj: ObjectId, announced: &ManaCost) -> Vec<J> {
    let mut out = Vec::new();
    let mut k = 0u16;
    for s in &announced.symbols {
        let (opts, life_too) = match s {
            ManaSymbol::Phyrexian(c) => (vec![*c], true),
            ManaSymbol::PhyrexianHybrid(a, b) => (vec![*a, *b], true),
            _ => continue,
        };
        let _ = life_too;
        let pick = crate::cost_rules::announced_phyrexian(g, Some(stack_obj), k);
        let way = match pick {
            Some(0) | None => "auto".to_string(),
            Some(i) if i == opts.len() + 1 => "life".to_string(),
            Some(i) => opts
                .get(i - 1)
                .map(|c| format!("mana:{}", c.letter()))
                .unwrap_or_else(|| "auto".into()),
        };
        out.push(json!({"symbol": s.to_string(), "way": way}));
        k += 1;
    }
    out
}

fn total_json(g: &Game, total: &Cost, ctx: &Ctx) -> Result<J, String> {
    let (symbols, any, unpayable) = match &total.mana {
        Some(m) => total_mana(m)?,
        None => (vec![], false, false),
    };
    let mut life = 0u64;
    let mut loyalty: Option<i64> = None;
    let mut other = Vec::new();
    for part in &total.parts {
        match part {
            CostPart::PayLife(v) => life += count_of(g, v, ctx)?,
            CostPart::Loyalty(n) => *loyalty.get_or_insert(0) += *n as i64,
            CostPart::And => {}
            p => other.push(part_name(p)),
        }
    }
    other.sort();
    Ok(json!({
        "symbols": symbols,
        "any_type": any,
        "unpayable": unpayable,
        "life": life,
        "loyalty": loyalty,
        "other": other,
    }))
}

fn begin_pending(g: &Game, p: PlayerId, rec: J, index: BTreeMap<(ObjectId, u64), usize>) {
    let perms = g
        .permanents()
        .filter(|o| o.controller == p)
        .map(|o| (o.id, o.tapped))
        .collect();
    let pending = Pending {
        rec,
        payer: p,
        perms,
        hand: g.players[p.idx()].hand.clone(),
        graveyard: g.players[p.idx()].graveyard.clone(),
        life: g.players[p.idx()].life,
        life_paid: 0,
        life_replaced: false,
        activated: vec![],
        ability_index: index,
    };
    with_rec(|r| {
        // A record still waiting (a casting reversed before it was paid) is dropped.
        r.pending = Some(pending);
    });
}

/// What was captured for the total cost just determined, and the values of X offered for
/// `what` (with X one more than the greatest).
type Captured = (
    Vec<J>,
    Option<String>,
    Option<(i64, i64)>,
    Vec<Cost>,
    Option<J>,
);

/// Takes what was captured for the total cost of `what` just determined.
fn take_captured(what: XFor) -> Captured {
    with_rec(|r| {
        let offered = r.x_offered.take();
        let next = r.x_next.take();
        let (x_offered, x_next) = match offered {
            Some((w, a, b)) if w == what => (Some((a, b)), next),
            _ => (None, None),
        };
        (
            std::mem::take(&mut r.changes),
            r.change_skip.take(),
            x_offered,
            std::mem::take(&mut r.own),
            x_next,
        )
    })
    .unwrap_or_default()
}

fn guarded(f: impl FnOnce() -> Result<J, String>) -> Result<J, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(r) => r,
        Err(_) => Err(EXPORT_PANICKED.into()),
    }
}

/// CR 601.2f: a spell's total cost is determined (after the announcements, before
/// convoke and the like and before any mana ability is activated).
#[allow(clippy::too_many_arguments)]
pub(crate) fn cast_determined(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    opt: &CastOption,
    chars: &crate::object::Characteristics,
    x: i64,
    extra: &Cost,
    total: &Cost,
) {
    if !recording() {
        return;
    }
    let (changes, change_skip, x_offered, own, x_next) = take_captured(XFor::Spell(id));
    let mut index = BTreeMap::new();
    let rec = guarded(|| {
        let mut ctx = Ctx::new(Some(id), p);
        ctx.x = x as i32;
        ctx.x_defined = true;
        let mut tags = Tags::of_total(g, p, total, &ctx);
        let mut skip: Option<String> = change_skip;
        let mut note = |e: Result<J, String>| -> J {
            match e {
                Ok(j) => j,
                Err(e) => {
                    if skip.is_none() {
                        skip = Some(e);
                    }
                    J::Null
                }
            }
        };
        // What stops only the comparison of the payment (the total cost, the mana value and
        // the order of the reductions are still compared).
        let mut pay_skip: Option<String> = payment_skips(g, p, total, &ctx).err();
        if let Err(e) = total_skips(g, p) {
            note(Err(e));
        }
        // What the reference doesn't model about the spell or the way it's cast.
        if chars.mana_cost.as_ref().is_some_and(|m| {
            m.symbols
                .iter()
                .any(|s| matches!(s, ManaSymbol::Y | ManaSymbol::Z | ManaSymbol::Half(_)))
        }) {
            note(Err("mana cost with {Y}, {Z} or half mana".into()));
        }
        if crate::kw::partner::commander_tax(g, p, id) > 0 {
            note(Err("commander tax".into()));
        }
        // The changes the way it's cast brings: generic increases and reductions applied
        // with the others (`total_cost_reduced`).
        let mut changes = changes;
        // (The same for X one more than offered, `x_next`.)
        let mut way: Vec<J> = Vec::new();
        if let Some(c) = &opt.permission {
            if c.terms.cost_increase_each.is_some()
                || c.terms.cost_increase_unless_targets.is_some()
                || c.terms.spend_any_type
                || c.terms.spend_as_any_color
                || c.terms.spend_type_as_any_color.is_some()
                || c.terms.snow_as_any_color
            {
                note(Err("cost terms of a permission to cast".into()));
            }
            if c.terms.cost_increase > 0 {
                way.push(json!({"kind": "increase", "cost": {"mana": format!("{{{}}}", c.terms.cost_increase)}}));
            }
        } else if crate::kw::play_permission_terms::cost_increase(g, id) > 0 {
            note(Err("cost terms of a permission to play".into()));
        }
        let less = opt.alt_cost.as_ref().map_or(0, |_| opt.alt_cost_reduction)
            + opt
                .permission
                .as_ref()
                .map_or(0, |c| c.terms.cost_reduction)
            + if opt.any_time {
                g.resolution_cost_reduction
            } else {
                0
            };
        if less > 0 {
            way.push(json!({"kind": "reduce_generic", "amount": less, "floor_one": false}));
        }
        changes.extend(way.iter().cloned());
        changes.extend(off_x(opt, x));
        let x_next = x_next.map(|mut j| {
            let with_way = |j: &mut J| {
                if let Some(e) = j["effects"].as_array_mut() {
                    e.extend(way.iter().cloned());
                }
            };
            with_way(&mut j);
            let tried = j.get_mut("by_targets").and_then(J::as_array_mut);
            tried.into_iter().flatten().for_each(with_way);
            j
        });
        if opt
            .alt_cost
            .as_ref()
            .is_some_and(|c| c.parts.iter().any(crate::x_cost_filters::part_has_x_filter))
        {
            note(Err(
                "an alternative cost naming an object with X (Blazing Shoal)".into(),
            ));
        }
        if !g.any_color_mana(p, id, false).is_empty() {
            pay_skip.get_or_insert("mana spent as though it were mana of any color".into());
        }
        if matches!(
            opt.face,
            crate::object::FaceState::Back | crate::object::FaceState::Fused
        ) {
            note(Err(
                "a double-faced spell's back face or a fused split spell".into(),
            ));
        }
        if opt
            .alt_cost
            .as_ref()
            .is_some_and(|c| c.parts.iter().any(crate::casting::cost_part_has_x))
        {
            note(Err("X in a non-mana part of the alternative cost".into()));
        }
        // Another player paying part of it (assist), or a permanent sacrificed or a creature
        // tapped to reduce it (offering, harmonize): not modeled.
        if chars.has_keyword(KeywordKind::Assist)
            || matches!(
                opt.method,
                CastMethod::Keyword(KeywordKind::Offering | KeywordKind::Harmonize)
            )
        {
            note(Err("assist, offering or harmonize".into()));
        }
        if matches!(opt.method, CastMethod::FaceDown(_)) {
            note(Err("face-down spell".into()));
        }
        if opt.method != CastMethod::Normal
            && matches!(opt.method, CastMethod::Keyword(KeywordKind::Emerge))
        {
            note(Err("emerge".into()));
        }
        let rules = crate::payment_rules::spell_rules_for(chars, &opt.method);
        let mut x_colors: Option<Vec<String>> = None;
        for r in &rules {
            match r {
                CostRule::XOnlyColors {
                    colors,
                    distinct: false,
                } => x_colors = Some(colors.iter().map(|c| c.letter().to_string()).collect()),
                CostRule::XAtLeast(_) | CostRule::XAtMost(_) => {}
                other => {
                    note(Err(format!(
                        "spell cost rule {}",
                        format!("{other:?}")
                            .split(['(', ' ', '{'])
                            .next()
                            .unwrap_or("?")
                    )));
                }
            }
        }
        for c in [Some(extra), opt.alt_cost.as_ref(), opt.extra_cost.as_ref()]
            .into_iter()
            .flatten()
        {
            if crate::defined_x_costs::has_defined_x(c) {
                note(Err("an {X} the text defines".into()));
            }
        }
        let alt = match &opt.alt_cost {
            None => J::Null,
            Some(c) if c.mana.is_none() && c.parts.is_empty() => json!("free"),
            Some(c) => note(cost_spec(g, p, c, &ctx, &mut tags)),
        };
        let mut additional = Vec::new();
        for c in [extra, opt.extra_cost.as_ref().unwrap_or(&Cost::free())] {
            if c.mana.as_ref().is_some_and(|m| !m.symbols.is_empty()) || !c.parts.is_empty() {
                additional.push(note(cost_spec(g, p, c, &ctx, &mut tags)));
            }
        }
        let own_additional: Vec<J> = own
            .iter()
            .map(|c| note(cost_spec(g, p, c, &ctx, &mut tags)))
            .collect();
        let engine_total = note(total_json(g, total, &ctx));
        let engine_total_open = take_total_open(g, &ctx);
        let engine_totals_open = take_totals_open(g, &ctx);
        // The parts of the total cost may take other objects than the parts announced
        // (an increase that adds a sacrifice): tag them too (the tags of the total's parts
        // are those the harness uses for the payment).
        let total_spec = note(cost_spec(g, p, total, &ctx, &mut tags));
        let mut announced = match &opt.alt_cost {
            Some(c) => c.mana.clone(),
            None => chars.mana_cost.clone(),
        }
        .unwrap_or_default();
        for m in [
            &extra.mana,
            &opt.extra_cost.as_ref().and_then(|c| c.mana.clone()),
        ]
        .into_iter()
        .flatten()
        {
            announced.add(m);
        }
        let phyrexian = phyrexian_ways(g, id, &announced);
        let mut omitted = Vec::new();
        let (players, perms) = match export_resources(g, p, &tags, &mut index, &mut omitted) {
            Ok(v) => v,
            Err(e) => {
                note(Err(e));
                (J::Null, J::Null)
            }
        };
        tags.widened |= crate::kw::delve::leaves_out_fed_cards(g, p, chars, &opt.method);
        let minimum = minimum_of(g, p, id, chars);
        let spell = json!({
            "id": oid(id),
            "name": chars.name.as_str(),
            "mana_cost": chars.mana_cost.as_ref().and_then(|m| mana_text(m).ok()),
            "types": type_names(chars),
            "subtypes": chars.subtypes.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "colors": colors(chars),
            "snow": chars.has_supertype(Supertype::Snow),
            "power": chars.power.unwrap_or(0),
            "convoke": chars.has_keyword(KeywordKind::Convoke),
            "delve": chars.has_keyword(KeywordKind::Delve),
            "improvise": chars.has_keyword(KeywordKind::Improvise),
            "x_colors": x_colors,
        });
        // As the engine judges whether a spell can be cast: with what convoke, delve and
        // the like could pay (`can_begin_cast_checking`).
        let can_pay = {
            let mut c = total.clone();
            crate::kw::payable_otherwise(g, p, id, chars, &opt.method, &mut c);
            g.can_pay_cost_optimistic(p, &c, Some(id), chars)
        };
        let mut rec = json!({
            "kind": "cast",
            "payer": pid(p),
            "active": [pid(g.turn.active)],
            "main_phase": g.turn.step.is_main(),
            "players": players,
            "permanents": perms,
            "omitted": omitted,
            "spell": spell,
            "method": format!("{:?}", opt.method),
            "alt": alt,
            "additional": additional,
            "own_additional": own_additional,
            "graveyard_widened": tags.widened,
            "x_capped": rules.iter().any(|r| !matches!(r, CostRule::XOnlyColors { .. })),
            "x": x,
            "phyrexian": phyrexian,
            "effects": changes,
            "minimum": minimum,
            "total_spec": total_spec,
            "engine": {
                "total": engine_total,
                "total_open": engine_total_open,
                "totals_open": engine_totals_open,
                "mana_value": g.mana_value_of(id),
                "x_offered": x_offered.map(|(a, b)| json!([a, b])),
                "x_next": x_next,
                "can_pay": can_pay,
            },
        });
        // A part other than mana that uses X ("pay X life", "discard X cards"): its amount
        // in the record is the X announced, so X + 1 isn't checked.
        rec["x_in_parts"] = json!(
            [Some(extra), opt.alt_cost.as_ref(), opt.extra_cost.as_ref()]
                .into_iter()
                .flatten()
                .chain(own.iter())
                .any(|c| c.parts.iter().any(crate::casting::cost_part_has_x))
        );
        if omitted.iter().any(|o| o == TRIGGERED_MANA) {
            pay_skip.get_or_insert(TRIGGERED_MANA.into());
        }
        if let Some(s) = skip {
            rec["skip"] = json!(s);
        } else if let Some(s) = pay_skip {
            rec["payment_skip"] = json!(s);
        }
        Ok(rec)
    });
    let rec = rec.unwrap_or_else(|e| json!({"kind": "cast", "skip": e}));
    begin_pending(g, p, rec, index);
}

/// CR 602.2b: an activated ability's total cost is determined.
#[allow(clippy::too_many_arguments)]
pub(crate) fn ability_determined(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    stack_obj: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
    alt: Option<&Cost>,
    x: i64,
    total: &Cost,
) {
    if !recording() {
        return;
    }
    let (changes, change_skip, x_offered, _own, x_next) = take_captured(XFor::Ability(src, a.uid));
    let mut index = BTreeMap::new();
    let rec = guarded(|| {
        let mut ctx = Ctx::new(Some(src), p);
        ctx.x = x as i32;
        ctx.x_defined = true;
        let mut tags = Tags::of_total(g, p, total, &ctx);
        let mut skip: Option<String> = change_skip;
        let mut note = |e: Result<J, String>| -> J {
            match e {
                Ok(j) => j,
                Err(e) => {
                    if skip.is_none() {
                        skip = Some(e);
                    }
                    J::Null
                }
            }
        };
        let mut pay_skip: Option<String> = payment_skips(g, p, total, &ctx).err();
        if let Err(e) = total_skips(g, p) {
            note(Err(e));
        }
        if !g.is_in_zone(src, Zone::Battlefield) {
            note(Err("an ability of a card not on the battlefield".into()));
        } else if g.obj(src).controller != p {
            note(Err("an ability of another player's permanent".into()));
        }
        if alt.is_some() {
            note(Err("alternative activation cost".into()));
        }
        if !g.ability_any_color_mana(p, src, act).is_empty() {
            pay_skip.get_or_insert("mana spent as though it were mana of any color".into());
        }
        let rules = crate::payment_rules::ability_rules(act);
        let mut x_colors: Option<Vec<String>> = None;
        for r in &rules {
            match r {
                CostRule::XOnlyColors {
                    colors,
                    distinct: false,
                } => x_colors = Some(colors.iter().map(|c| c.letter().to_string()).collect()),
                CostRule::XAtLeast(_) | CostRule::XAtMost(_) => {}
                other => {
                    note(Err(format!(
                        "ability cost rule {}",
                        format!("{other:?}")
                            .split(['(', ' ', '{'])
                            .next()
                            .unwrap_or("?")
                    )));
                }
            }
        }
        if crate::defined_x_costs::has_defined_x(&act.cost) {
            note(Err("an {X} the text defines".into()));
        }
        if act.is_loyalty && x != 0 {
            note(Err("loyalty −X".into()));
        }
        let base = note(cost_spec(g, p, &act.cost, &ctx, &mut tags));
        let engine_total = note(total_json(g, total, &ctx));
        let engine_total_open = take_total_open(g, &ctx);
        let engine_totals_open = take_totals_open(g, &ctx);
        let total_spec = note(cost_spec(g, p, total, &ctx, &mut tags));
        let announced = act.cost.mana.clone().unwrap_or_default();
        let phyrexian = phyrexian_ways(g, stack_obj, &announced);
        let mut omitted = Vec::new();
        let (players, perms) = match export_resources(g, p, &tags, &mut index, &mut omitted) {
            Ok(v) => v,
            Err(e) => {
                note(Err(e));
                (J::Null, J::Null)
            }
        };
        let mut rec = json!({
            "kind": "activate",
            "payer": pid(p),
            "active": [pid(g.turn.active)],
            "main_phase": g.turn.step.is_main(),
            "players": players,
            "permanents": perms,
            "omitted": omitted,
            "source": oid(src),
            "source_name": g.obj(src).chars.name.as_str(),
            "base": base,
            "graveyard_widened": tags.widened,
            "x_colors": x_colors,
            "loyalty_ability": act.is_loyalty,
            "x": x,
            "phyrexian": phyrexian,
            "effects": changes,
            "total_spec": total_spec,
            "engine": {
                "total": engine_total,
                "total_open": engine_total_open,
                "totals_open": engine_totals_open,
                "x_offered": x_offered.map(|(a, b)| json!([a, b])),
                "x_next": x_next,
                "can_pay": g.can_pay_cost(p, total, Some(src), &ctx),
            },
            "x_in_parts": act.cost.parts.iter().any(crate::casting::cost_part_has_x),
        });
        if omitted.iter().any(|o| o == TRIGGERED_MANA) {
            pay_skip.get_or_insert(TRIGGERED_MANA.into());
        }
        if let Some(s) = skip {
            rec["skip"] = json!(s);
        } else if let Some(s) = pay_skip {
            rec["payment_skip"] = json!(s);
        }
        Ok(rec)
    });
    let rec = rec.unwrap_or_else(|e| json!({"kind": "activate", "skip": e}));
    begin_pending(g, p, rec, index);
}

/// A mana ability was activated (CR 605.3) and made `mana`: noted for the payment under
/// way.
pub(crate) fn mana_activated(src: ObjectId, uid: u64, mana: &[ManaType]) {
    if !recording() {
        return;
    }
    with_rec(|r| {
        if let Some(pd) = r.pending.as_mut() {
            pd.activated.push((src, uid, mana.to_vec()));
        }
    });
}

/// `p` losing `n` life became `evs`: whether an effect replaced it (Bloodletter of Aclazotz,
/// Enduring Angel), noted for the payment under way, whose life is lost that way (CR 119.4).
pub(crate) fn losing_life(p: PlayerId, n: u32, evs: &[ReplEvent]) {
    if !recording() {
        return;
    }
    let as_it_was = matches!(evs, [ReplEvent::LoseLife { player, amount, .. }]
        if (*player, *amount) == (p, n));
    with_rec(|r| {
        if let Some(pd) = r.pending.as_mut().filter(|pd| pd.payer == p) {
            pd.life_replaced |= !as_it_was;
        }
    });
}

/// `p` paid `n` life: noted for the payment under way.
pub(crate) fn life_paid(p: PlayerId, n: u32) {
    if !recording() {
        return;
    }
    with_rec(|r| {
        if let Some(pd) = r.pending.as_mut().filter(|pd| pd.payer == p) {
            pd.life_paid += u64::from(n);
        }
    });
}

/// Runs `pay`, an attempt at the payment under way that's rolled back if it fails
/// (`Game::pay_total_cost` then pays in another order): what it noted is forgotten with it.
pub(crate) fn attempt<T, E>(pay: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    if !recording() {
        return pay();
    }
    let noted = with_rec(|r| {
        let pd = r.pending.as_ref()?;
        Some((pd.activated.len(), pd.life_paid, pd.life_replaced))
    });
    let out = pay();
    if let (Err(_), Some(Some((activated, paid, replaced)))) = (&out, noted) {
        with_rec(|r| {
            if let Some(pd) = r.pending.as_mut() {
                pd.activated.truncate(activated);
                (pd.life_paid, pd.life_replaced) = (paid, replaced);
            }
        });
    }
    out
}

/// Runs `f`, which activates mana abilities or pays life on a copy of the game to look ahead,
/// without noting them for the payment under way.
pub(crate) fn untracked<R>(f: impl FnOnce() -> R) -> R {
    if !recording() {
        return f();
    }
    let pending = with_rec(|r| r.pending.take()).flatten();
    let out = f();
    with_rec(|r| r.pending = pending);
    out
}

/// The payment of the pending record ended: `paid` is the engine's payment (or why it
/// failed), `otherwise` what convoke, improvise and the like tapped.
pub(crate) fn paid(g: &Game, paid: Result<&PaidCost, &str>, otherwise: &[ObjectId]) {
    if !recording() {
        return;
    }
    let Some(mut pd) = with_rec(|r| r.pending.take()).flatten() else {
        return;
    };
    let mut rec = std::mem::take(&mut pd.rec);
    if rec.get("skip").is_none() {
        let r = guarded(|| Ok(payment_json(g, &pd, paid, otherwise)));
        match r {
            Ok(j) => rec["engine"]["payment"] = j,
            Err(e) => rec["skip"] = json!(e),
        }
    }
    with_rec(|r| r.records.push(rec));
}

fn payment_json(
    g: &Game,
    pd: &Pending,
    paid: Result<&PaidCost, &str>,
    otherwise: &[ObjectId],
) -> J {
    let p = pd.payer;
    let pl = &g.players[p.idx()];
    let mut activated = Vec::new();
    let mut unknown = false;
    for (src, uid, mana) in &pd.activated {
        match pd.ability_index.get(&(*src, *uid)) {
            Some(i) => {
                let mut m: Vec<&str> = mana.iter().map(|t| mana_type(*t)).collect();
                m.sort();
                activated.push(json!({"source": oid(*src), "ability": i, "produced": m}));
            }
            None => unknown = true,
        }
    }
    let gone: Vec<u32> = pd
        .perms
        .keys()
        .filter(|o| !g.is_in_zone(**o, Zone::Battlefield))
        .map(|o| oid(*o))
        .collect();
    let newly_tapped: Vec<u32> = pd
        .perms
        .iter()
        .filter(|(o, was)| !**was && g.is_in_zone(**o, Zone::Battlefield) && g.obj(**o).tapped)
        .map(|(o, _)| oid(*o))
        .collect();
    let untapped: Vec<u32> = pd
        .perms
        .iter()
        .filter(|(o, was)| **was && g.is_in_zone(**o, Zone::Battlefield) && !g.obj(**o).tapped)
        .map(|(o, _)| oid(*o))
        .collect();
    let hand_gone: Vec<u32> = pd
        .hand
        .iter()
        .filter(|o| !pl.hand.contains(o))
        .map(|o| oid(*o))
        .collect();
    let gy_gone: Vec<u32> = pd
        .graveyard
        .iter()
        .filter(|o| !pl.graveyard.contains(o))
        .map(|o| oid(*o))
        .collect();
    // Cards the payment put into the payer's graveyard and then exiled from it (Blood
    // Vassal sacrificed for mana, then exiled for delve; a card discarded for one part of
    // the cost, then exiled for another; CR 601.2g-h), by the permanent or the card in hand
    // each was.
    let next = |o: ObjectId| g.obj(o).next;
    let fed_gone: Vec<u32> = pd
        .perms
        .keys()
        .chain(&pd.hand)
        .filter(|o| {
            next(**o).is_some_and(|c| {
                g.obj(c).zone == Zone::Graveyard(p)
                    && next(c).is_some_and(|e| g.obj(e).zone == Zone::Exile)
            })
        })
        .map(|o| oid(*o))
        .collect();
    // What the life total lost. If an effect replaced losing what was paid, that's no measure of
    // the payment, which was made all the same (CR 118.11, 119.4): the life paid.
    let life_lost = if pd.life_replaced {
        json!(pd.life_paid)
    } else {
        json!(i64::from(pd.life) - i64::from(pl.life))
    };
    let mut j = json!({
        "ok": paid.is_ok(),
        "mana_abilities": activated,
        "unknown_mana_ability": unknown,
        "otherwise": otherwise.iter().map(|o| oid(*o)).collect::<Vec<_>>(),
        "permanents_gone": gone,
        "newly_tapped": newly_tapped,
        "untapped": untapped,
        "hand_gone": hand_gone,
        "graveyard_gone": gy_gone,
        "fed_gone": fed_gone,
        "life_lost": life_lost,
        "pool_after": pl.mana_pool.mana.iter().map(|m| mana_type(m.ty)).collect::<Vec<_>>(),
    });
    match paid {
        Ok(c) => {
            let mut spent: Vec<&str> = c.mana_spent.iter().map(|t| mana_type(*t)).collect();
            spent.sort();
            j["spent"] = json!(spent);
            j["life_paid"] = json!(c.life);
        }
        Err(e) => j["error"] = json!(e),
    }
    j
}

// ---------------------------------------------------------------------------
// Test snapshots
// ---------------------------------------------------------------------------

/// With `MTG_COSTS_SNAPSHOT=<dir>` set, writes the cost records of a finished
/// [`crate::testing::TestGame`] (one JSON line each, with the test's name) to a file of
/// its own per process in that directory. Does nothing otherwise.
pub fn snapshot_test_game(_g: &mut Game) {
    let Some(dir) = snapshot_dir() else {
        return;
    };
    let from_env = REC.with(|r| r.borrow().as_ref().is_some_and(|x| x.from_env));
    if !from_env {
        return;
    }
    let records = take();
    with_rec(|r| r.pending = None);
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
        let path = dir.join(format!("costs-{}.jsonl", std::process::id()));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::*;
    use crate::turn::Step;

    /// P1's turn, with Bloodletter of Aclazotz ("If an opponent would lose life during your turn,
    /// they lose twice that much life instead") if `doubled`.
    fn game(doubled: bool) -> TestGame {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        if doubled {
            t.battlefield(P1, "Bloodletter of Aclazotz");
        }
        t.g.recompute();
        t
    }

    /// The life the record of a payment by P0, made by `pay`, says was lost.
    fn life_lost(t: &mut TestGame, pay: impl FnOnce(&mut Game)) -> J {
        start();
        begin_pending(&t.g, P0, json!({}), BTreeMap::new());
        pay(&mut t.g);
        paid(&t.g, Err("no payment"), &[]);
        finish()[0]["engine"]["payment"]["life_lost"].clone()
    }

    /// Whatever the life total lost is what the record says, unless an effect replaced losing the
    /// life paid (CR 118.11, 119.4); what another player pays isn't in it.
    #[test]
    fn the_life_lost_is_measured_unless_an_effect_replaced_losing_it() {
        for (doubled, unexplained, lost) in [(false, 0, 5), (false, 1, 6), (true, 0, 5)] {
            let mut t = game(doubled);
            let lost_by_record = life_lost(&mut t, |g| {
                assert!(g.pay_life(P0, 2) && g.pay_life(P0, 3) && g.pay_life(P1, 4));
                g.players[P0.idx()].life -= unexplained;
            });
            assert_eq!(lost_by_record, json!(lost));
            let life = if doubled { 10 } else { 15 };
            assert_eq!(t.life(P0), life - unexplained);
        }
    }

    /// Whether two payments of life can be made is tried on a copy of the game (CR 119.4).
    #[test]
    fn life_paid_on_a_copy_of_the_game_isnt_in_the_record() {
        let mut t = game(true);
        let part = |n| CostPart::PayLife(Value::c(n));
        let cost = Cost {
            parts: vec![part(2), part(3)],
            ..Cost::free()
        };
        let lost = life_lost(&mut t, |g| {
            let ctx = Ctx::new(None, P0);
            assert!(crate::life_totals::life_payments_payable(
                g, P0, &cost, &ctx, 0
            ));
            assert!(g.pay_life(P0, 1));
        });
        assert_eq!((lost, t.life(P0)), (json!(1), 18));
    }

    /// An attempt at a payment that's rolled back leaves nothing in the record.
    #[test]
    fn what_a_failed_attempt_noted_is_forgotten() {
        let mut t = game(true);
        let (land, uid) = (ObjectId(7), 1);
        start();
        begin_pending(&t.g, P0, json!({}), BTreeMap::from([((land, uid), 0)]));
        for ok in [false, true] {
            let snapshot = t.g.clone();
            let done = attempt(|| {
                mana_activated(land, uid, &[ManaType::B]);
                assert!(t.g.pay_life(P0, 2));
                ok.then_some(()).ok_or(())
            });
            if done.is_err() {
                t.g.roll_back(snapshot);
            }
        }
        paid(&t.g, Err("no payment"), &[]);
        let rec = finish().remove(0);
        let pay = &rec["engine"]["payment"];
        assert_eq!((&pay["life_lost"], t.life(P0)), (&json!(2), 16));
        assert_eq!(pay["mana_abilities"].as_array().unwrap().len(), 1);
    }
}
