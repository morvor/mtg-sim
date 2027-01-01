//! CR 701.65 airbend, 701.66 earthbend, 701.67 waterbend.
//!
//! * Airbending exiles the objects; for each card exiled this way, for as long as it
//!   remains exiled, its owner may cast it by paying {2} rather than its mana cost
//!   (CR 701.65a): the cards are recorded in `KwaState::airbent`, and [`AirbentCasting`]
//!   offers the casting option. "Whenever [a player] airbends" triggers when the player
//!   exiles one or more objects this way (CR 701.65b).
//! * "Earthbend N": target land you control becomes a 0/0 land creature with haste in
//!   addition to its other types, gets N +1/+1 counters, and a delayed triggered ability
//!   returns it to the battlefield tapped under your control when it dies or is put into
//!   exile (CR 701.66a). "Whenever [a player] earthbends" triggers as that delayed
//!   ability is created (CR 701.66b).
//! * "Waterbend [cost]": pay the cost, tapping untapped artifacts and creatures you
//!   control for any of its generic mana (CR 701.67a) — only the waterbend part of a total
//!   cost (CR 701.67b): a waterbend cost is a cost part of its own
//!   (`CostPart::Effect(KeywordAction::Waterbend)`). "Whenever [a player] waterbends"
//!   triggers whenever they pay a waterbend cost, however they paid it (CR 701.67c).

use super::*;
use crate::casting::CastOption;
use crate::decision::{Answer, Decision};
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{CostNeed, ManaCost};
use crate::mana_abilities::price::{at_the_least, Price};
use crate::object::{CastMethod, FaceState, ObjKind};
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::counters;

/// `Event::Custom` names reported when a player airbends, earthbends, or waterbends.
pub const AIRBENT_EVENT: &str = "airbend";
pub const EARTHBENT_EVENT: &str = "earthbend";
pub const WATERBENT_EVENT: &str = "waterbend";

/// The permanent that `ev` reports as airbent (as it last existed on the battlefield; one of
/// them, if there were several), by which the ability that triggers on it looks back at the
/// battlefield as it was.
pub fn airbent(ev: &crate::events::Event) -> Option<ObjectId> {
    match ev {
        crate::events::Event::Custom { name, obj, .. } if name.as_str() == AIRBENT_EVENT => *obj,
        _ => None,
    }
}

/// The `CastMethod::Alternative` id of casting an airbent card for {2}.
pub const AIRBEND_METHOD: u64 = 0x0A1B_E4D0_0701_0065;

// ---------------------------------------------------------------------------
// Airbend
// ---------------------------------------------------------------------------

/// `p` airbends `objs` (permanents and/or spells) (CR 701.65a). Returns the cards
/// exiled.
pub fn airbend(g: &mut Game, p: PlayerId, objs: &[ObjectId], ctx: &mut Ctx) -> Vec<ObjectId> {
    let moves: Vec<MoveEv> = objs
        .iter()
        .filter(|o| g.is_live(**o) && matches!(g.obj(**o).zone, Zone::Battlefield | Zone::Stack))
        .map(|o| MoveEv {
            obj: *o,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: crate::events::MoveCause::Exile,
            by: Some(p),
            etb: EtbInfo::default(),
            source: ctx.source,
        })
        .collect();
    let permanents: Vec<ObjectId> = moves
        .iter()
        .map(|m| m.obj)
        .filter(|o| g.obj(*o).zone == Zone::Battlefield)
        .collect();
    let mut exiled_any = false;
    let mut cards = vec![];
    let exiled: Vec<ObjectId> = g.move_objects(moves).into_iter().flatten().collect();
    // Each card a melded or merged permanent was is exiled this way (CR 713.8c, 731.3c).
    for new in crate::merge::found_moved(g, exiled, ctx) {
        if !g.is_live(new) || g.obj(new).zone != Zone::Exile {
            continue;
        }
        exiled_any = true;
        // Tokens and copies of spells cease to exist; only cards may be cast.
        if g.obj(new).kind == ObjKind::Card {
            g.kwa.airbent.push(new);
            cards.push(new);
        }
    }
    ctx.set_var(
        kvars::AIRBENT,
        cards.iter().map(|c| Entity::Object(*c)).collect(),
    );
    // CR 701.65b: one or more objects exiled.
    if exiled_any {
        g.log(|_| format!("{p} airbends"));
        let permanent = permanents.into_iter().find(|o| {
            let new = g.obj(*o).next;
            new.is_some_and(|n| g.obj(n).zone == Zone::Exile)
        });
        emit(g, AIRBENT_EVENT, p, permanent, cards.len() as i32);
    }
    cards
}

pub struct Airbend;

impl KeywordActionRules for Airbend {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::Airbend]
    }

    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let objs = g.resolve_objects(a.what, ctx);
        let p = g.eval_player(a.who, ctx).unwrap_or(ctx.controller);
        airbend(g, p, &objs, ctx);
    }
}

inventory::submit! { KeywordActionRegistration(&Airbend) }

/// Casting airbent cards for {2} (CR 701.65a).
pub struct AirbentCasting;

impl crate::kw::KeywordRules for AirbentCasting {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn global_cast_options(&self, g: &Game, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
        let o = g.obj(card);
        if o.zone != Zone::Exile || o.owner != p || !g.kwa.airbent.contains(&card) {
            return vec![];
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Alternative(AIRBEND_METHOD);
        opt.alt_cost = Some(Cost::mana(ManaCost::generic(2)));
        opt.tag = Some("airbend");
        // "Its owner may cast it": as any face or half it could be cast as.
        crate::cast_faces::for_each_face(g, card, opt)
    }
}

inventory::submit! { crate::kw::KeywordRegistration(&AirbentCasting) }

// ---------------------------------------------------------------------------
// Earthbend
// ---------------------------------------------------------------------------

/// `p` earthbends N targeting `land` (CR 701.66a–b).
pub fn earthbend(g: &mut Game, p: PlayerId, land: ObjectId, n: u32, ctx: &mut Ctx) {
    if !on_battlefield(g, land) {
        return;
    }
    let this = Sel::All(Filter::Objects(vec![land]));
    let mut c = ctx.clone();
    c.controller = p;
    g.exec(
        &Effect::Modify {
            what: this,
            mods: vec![
                Modification::AddTypes(vec![CardType::Creature]),
                Modification::SetPT(Some(Value::c(0)), Some(Value::c(0))),
                Modification::AddKeyword(Keyword::new(KeywordKind::Haste)),
            ],
            duration: Duration::Permanent,
        },
        &mut c,
    );
    // It's a 0/0 creature before it gets the counters.
    g.sequential_step();
    g.put_counters(
        Entity::Object(land),
        counters::PLUS1,
        n,
        crate::event_causes::CounterPut::by_player(p, ctx),
    );
    // "When that land dies or is put into exile, return it to the battlefield tapped
    // under your control."
    let it = Filter::Objects(vec![land]);
    let mut back = Destination::battlefield();
    back.tapped = true;
    back.controller = Some(PlayerRef::You);
    g.exec(
        &Effect::DelayedTrigger {
            trigger: TriggerCond::AnyOf(vec![
                TriggerCond::Dies(it.clone()),
                TriggerCond::ZoneChange {
                    filter: it,
                    from: Some(ZoneKind::Battlefield),
                    to: Some(ZoneKind::Exile),
                },
            ]),
            body: Box::new(Body::effect(Effect::Move {
                what: Sel::TriggerObject,
                to: back,
            })),
            once: true,
        },
        &mut c,
    );
    g.kwa.earthbent.push((land, p));
    g.log(|g| format!("{p} earthbends {n}: {}", g.describe(land)));
    emit(g, EARTHBENT_EVENT, p, Some(land), n as i32);
}

pub struct Earthbend;

impl KeywordActionRules for Earthbend {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::Earthbend]
    }

    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let n = number(g, a.n, ctx);
        let p = g.eval_player(a.who, ctx).unwrap_or(ctx.controller);
        let mut any = false;
        for land in g.resolve_objects(a.what, ctx) {
            any |= on_battlefield(g, land);
            earthbend(g, p, land, n, ctx);
        }
        // "Earthbend N. When you do, ..." (CR 603.12): the reflexive ability triggers if
        // a land was earthbent.
        ctx.prev_happened = any;
    }
}

inventory::submit! { KeywordActionRegistration(&Earthbend) }

// ---------------------------------------------------------------------------
// Waterbend
// ---------------------------------------------------------------------------

/// The untapped artifacts and creatures `p` controls that they could tap for a waterbend cost
/// of `source` (not that itself, if the cost taps it for its own {T}, `taps_source`): first
/// those that couldn't make mana now (`source` last among them), then those with a mana ability
/// that taps or sacrifices them (fewest mana first). Tapping one of the latter for waterbend
/// pays {1} but gives up the mana it would make: a permanent tapped for mana, or sacrificed for
/// mana, can't also be tapped for waterbend (CR 118.3, 701.67a). Those that don't untap are last.
fn tappable(g: &Game, p: PlayerId, source: Option<ObjectId>, taps_source: bool) -> Vec<ObjectId> {
    let sources = crate::mana_abilities::mana_sources(g, p, None);
    let mana_made = |id: ObjectId| {
        sources
            .iter()
            .filter(|s| s.obj == id && (s.taps() || s.sacrifices()))
            .map(|s| s.units.len())
            .max()
    };
    let (mut free, mut makers): (Vec<ObjectId>, Vec<ObjectId>) = g
        .permanents()
        .filter(|o| o.controller == p && !o.tapped && (o.is_creature() || o.is(CardType::Artifact)))
        .map(|o| o.id)
        .filter(|id| !(taps_source && Some(*id) == source))
        .partition(|id| mana_made(*id).is_none());
    free.sort_by_key(|c| Some(*c) == source);
    makers.sort_by_key(|c| mana_made(*c));
    free.append(&mut makers);
    free.sort_by_key(|c| g.doesnt_untap(*c));
    free
}

/// The N of each "waterbend {N}" part of `cost`.
fn amounts(g: &Game, cost: &Cost, ctx: &Ctx) -> Vec<u32> {
    let amount = |part: &CostPart| match part {
        CostPart::Effect(e) => match &**e {
            Effect::KeywordAction {
                action: KeywordAction::Waterbend,
                n,
                ..
            } => Some(number(g, n, ctx)),
            _ => None,
        },
        _ => None,
    };
    cost.parts.iter().filter_map(amount).collect()
}

/// The generic mana of the "waterbend {N}" parts of `cost`: part of the total cost of a
/// spell or ability (CR 601.2f, 701.67b), whether mana or tapped artifacts and creatures
/// pay it.
pub(crate) fn waterbend_generic(g: &Game, cost: &Cost, ctx: &Ctx) -> u32 {
    amounts(g, cost, ctx).iter().sum()
}

/// Whether `cost` has a "waterbend {N}" part.
pub(crate) fn waterbends(cost: &Cost) -> bool {
    cost.parts.iter().any(is_waterbend)
}

fn is_waterbend(part: &CostPart) -> bool {
    matches!(part, CostPart::Effect(e) if matches!(&**e, Effect::KeywordAction {
        action: KeywordAction::Waterbend,
        ..
    }))
}

/// Whether `cost` has a "waterbend {X}" part.
pub(crate) fn waterbends_x(cost: &Cost) -> bool {
    cost.parts.iter().any(|part| {
        matches!(part, CostPart::Effect(e) if matches!(&**e, Effect::KeywordAction {
            action: KeywordAction::Waterbend,
            n: Value::X,
            ..
        }))
    })
}

/// `cost` with `x` for the X of its "waterbend {X}" parts.
pub(crate) fn with_waterbend_x(mut cost: Cost, x: u32) -> Cost {
    for part in cost.parts.iter_mut() {
        let CostPart::Effect(e) = part else {
            continue;
        };
        if let Effect::KeywordAction {
            action: KeywordAction::Waterbend,
            n: n @ Value::X,
            ..
        } = &mut **e
        {
            *n = Value::Const(x as i32);
        }
    }
    cost
}

/// `cost` without its "waterbend {N}" parts, of whose generic mana mana pays `rest`, with the
/// cost's own, and as many artifacts and creatures as `tapped` says the others (CR 701.67a-b).
fn paid_so(cost: &Cost, tapped: usize, rest: u32) -> Cost {
    let mut cost = cost.clone();
    cost.parts.retain(|part| !is_waterbend(part));
    if tapped > 0 {
        cost.parts.push(CostPart::TapUntapped {
            filter: Filter::Or(vec![
                Filter::Type(CardType::Artifact),
                Filter::Type(CardType::Creature),
            ]),
            count: Value::Const(tapped as i32),
        });
    }
    if rest > 0 {
        let mana = cost.mana.get_or_insert_with(ManaCost::default);
        mana.add(&ManaCost::generic(rest));
    }
    cost
}

/// The most `p` could pay of the generic mana of a waterbend cost with each number of `cands`
/// tapped for it, up to `most`: that number, and the mana there could be then.
fn payable_tapping(g: &Game, p: PlayerId, cands: &[ObjectId], most: usize) -> Vec<usize> {
    let needs: Vec<CostNeed> = (0..=most).map(|k| to_tap(cands, k)).collect();
    let mana = crate::mana_abilities::potential_mana_leaving(g, p, None, &needs);
    let pool = g.player(p).mana_pool.total();
    let all = |(k, mana): (usize, &u32)| k + pool + *mana as usize;
    mana.iter().enumerate().map(all).collect()
}

/// The greatest X `p` could pay "waterbend {X}" for, an upper bound.
pub(crate) fn most_payable(g: &Game, p: PlayerId) -> usize {
    let cands = tappable(g, p, None, false);
    let most = payable_tapping(g, p, &cands, cands.len());
    most.into_iter().max().unwrap_or(0)
}

/// How many of `cands` could be tapped for the "waterbend {N}" parts of a cost, `n` in all, in
/// ascending order: with the mana there could be then, as much as `n` (each with what's over).
fn numbers(g: &Game, p: PlayerId, n: usize, cands: &[ObjectId]) -> Vec<(usize, usize)> {
    let most = payable_tapping(g, p, cands, n.min(cands.len()));
    let over = |(k, most): (usize, usize)| Some((k, most.checked_sub(n)?));
    most.into_iter().enumerate().filter_map(over).collect()
}

/// The ways to pay the "waterbend {N}" parts of `cost`, paid for `src`: that cost with each
/// number of artifacts and creatures tapped for them that could do, and the rest of N paid with
/// mana together with the cost's own mana, as the same mana can't pay both (CR 601.2h, 701.67a),
/// nor what's tapped make mana. The likeliest are first. `None` if there's no such part.
pub(crate) fn ways_to_pay(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> Option<Vec<Cost>> {
    let amounts = amounts(g, cost, ctx);
    if amounts.is_empty() {
        return None;
    }
    let n = amounts.iter().sum::<u32>() as usize;
    let mut numbers = numbers(g, p, n, &tappable(g, p, src, cost.has_tap()));
    numbers.sort_by_key(|(_, over)| std::cmp::Reverse(*over));
    let way = |(k, _): (usize, usize)| paid_so(cost, k, (n - k) as u32);
    Some(numbers.into_iter().map(way).collect())
}

/// What `p` taps for the "waterbend {N}" parts of a cost ([`choose_tapped`]).
pub(crate) struct Waterbent {
    /// The cost without them: the mana of N that the tapped permanents don't pay is part of its
    /// mana.
    pub cost: Cost,
    pub tapped: Vec<ObjectId>,
    amounts: Vec<u32>,
}

impl Waterbent {
    /// What's tapped has to be there, untapped, once the mana abilities are activated.
    pub fn needs(&self) -> CostNeed {
        to_tap(&self.tapped, self.tapped.len())
    }

    /// Taps it: the waterbend costs are paid (CR 701.67c). Returns false if it can't be.
    pub fn pay(&self, g: &mut Game, p: PlayerId) -> bool {
        for c in &self.tapped {
            if !g.is_in_zone(*c, Zone::Battlefield) || !g.tap(*c) {
                return false;
            }
        }
        let n: u32 = self.amounts.iter().sum();
        g.log(|_| format!("{p} waterbends {{{n}}} (tapping {})", self.tapped.len()));
        for n in &self.amounts {
            emit(g, WATERBENT_EVENT, p, None, *n as i32);
        }
        true
    }
}

fn to_tap(pool: &[ObjectId], count: usize) -> CostNeed {
    CostNeed {
        pool: pool.to_vec(),
        count,
        taps: true,
    }
}

/// `p` chooses which artifacts and creatures to tap for the "waterbend {N}" parts of `cost`,
/// paid for `src` (CR 701.67a). They're tapped as the cost is paid, after mana abilities are
/// activated (CR 601.2g-h), so they can't make the mana that pays the rest: `payable` gives, if
/// that can be paid, what it leaves to tap, and what that costs. If it can't be with those chosen,
/// and by default: as few as have the rest paid at the lowest price ([`at_the_least`]), and of those
/// that do, first artifacts and creatures that couldn't make mana (sparing the source), then the
/// others. `None` if nothing pays it.
pub(crate) fn choose_tapped(
    g: &mut Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
    payable: impl Fn(&Game, &Cost, CostNeed) -> Option<(Vec<ObjectId>, Price)>,
) -> Option<Waterbent> {
    let amounts = amounts(g, cost, ctx);
    let n = amounts.iter().sum::<u32>() as usize;
    let cands = tappable(g, p, src, cost.has_tap());
    let most = n.min(cands.len());
    let rest = |tapped: usize| paid_so(cost, 0, (n - tapped) as u32);
    let with = |g: &Game, pool: &[ObjectId], k: usize| {
        let (left, price) = payable(g, &rest(k), to_tap(pool, k))?;
        let price = price.with_tapped(g, &left);
        Some((left, price))
    };
    let mut tapped: Option<Vec<ObjectId>> = None;
    if most > 0 {
        let chosen = g.ask(
            p,
            Decision::ChooseEntities {
                source: src,
                prompt: format!(
                    "Waterbend {{{n}}}: tap artifacts and creatures to pay its generic mana"
                ),
                candidates: cands.iter().map(|c| Entity::Object(*c)).collect(),
                min: 0,
                max: most as u32,
            },
        );
        if let Answer::Entities(v) = chosen {
            let mut of: Vec<ObjectId> = v.iter().filter_map(|e| e.object()).collect();
            of.sort();
            of.dedup();
            if of.len() == v.len() && v.len() <= most && of.iter().all(|c| cands.contains(c)) {
                tapped = with(g, &of, of.len()).map(|(left, _)| left);
            }
        }
    }
    let tapped = tapped.or_else(|| {
        let numbers = numbers(g, p, n, &cands);
        let tapping = |g: &Game, i: usize| {
            let k = numbers[i].0;
            let (left, price) = with(g, &cands, k)?;
            Some(((k, left, price), price))
        };
        let (k, left, price) = at_the_least(g, p, numbers.len(), tapping)?;
        let first = with(g, &cands[..k], k).filter(|(_, of_first)| *of_first <= price);
        Some(first.map_or(left, |(first, _)| first))
    })?;
    Some(Waterbent {
        cost: rest(tapped.len()),
        tapped,
        amounts,
    })
}

/// "Waterbend {n}" as a cost of its own.
fn waterbend_cost(n: u32) -> Cost {
    let waterbend = Effect::KeywordAction {
        action: KeywordAction::Waterbend,
        who: PlayerRef::You,
        what: Sel::None,
        n: Value::Const(n as i32),
    };
    Cost {
        mana: None,
        parts: vec![CostPart::Effect(Box::new(waterbend))],
    }
}

/// Whether `p` could pay "waterbend {n}".
pub fn can_waterbend(g: &Game, p: PlayerId, n: u32, ctx: &Ctx) -> bool {
    g.can_pay_cost(p, &waterbend_cost(n), ctx.source, ctx)
}

/// `p` pays "waterbend {n}" (CR 701.67a). Returns false if they couldn't.
pub fn waterbend(g: &mut Game, p: PlayerId, n: u32, ctx: &Ctx) -> bool {
    g.pay_cost(p, &waterbend_cost(n), ctx.source, ctx)
}

/// CR 601.2f, 701.67b: the generic mana of a waterbend cost is part of the total cost, so
/// a generic cost reduction that the rest of the total cost can't absorb reduces it.
/// Returns how much of `n` was used.
pub fn reduce_waterbend_generic(cost: &mut Cost, n: u32) -> u32 {
    let mut used = 0;
    for part in cost.parts.iter_mut() {
        let CostPart::Effect(e) = part else {
            continue;
        };
        if let Effect::KeywordAction {
            action: KeywordAction::Waterbend,
            n: Value::Const(k),
            ..
        } = &mut **e
        {
            let take = ((*k).max(0) as u32).min(n - used);
            *k -= take as i32;
            used += take;
        }
    }
    used
}

pub struct Waterbend;

impl KeywordActionRules for Waterbend {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::Waterbend]
    }

    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let n = number(g, a.n, ctx);
        for p in g.eval_players(a.who, ctx) {
            waterbend(g, p, n, ctx);
        }
    }

    fn can_choose(&self, g: &Game, a: &Args, ctx: &Ctx) -> bool {
        let n = number(g, a.n, ctx);
        g.eval_players(a.who, ctx)
            .into_iter()
            .all(|p| can_waterbend(g, p, n, ctx))
    }
}

inventory::submit! { KeywordActionRegistration(&Waterbend) }
