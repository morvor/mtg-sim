//! CR 701.59: collect evidence; CR 701.61: forage.
//!
//! * To collect evidence N, a player exiles any number of cards from their graveyard with
//!   total mana value N or greater (CR 701.59a); the player chooses the cards.
//! * A player who can't exile cards with total mana value N or greater can't choose to
//!   collect evidence (CR 701.59b), whether it's optional or a cost
//!   (`CostPart::CollectEvidence`, or the optional additional cost [`EVIDENCE_COST`]).
//! * "If evidence was collected" refers to the linked optional additional cost
//!   (CR 701.59c): `Condition::CostPaid(EVIDENCE_COST)`.
//! * To forage means "Exile three cards from your graveyard or sacrifice a Food"
//!   (CR 701.61a).
//!
//! Both report an event (`Event::Custom`) for "whenever you collect evidence" / "whenever
//! you forage" triggers.
//!
//! "You may collect evidence N rather than pay the mana cost for spells you cast"
//! (Conspiracy Unraveler) is an alternative cost offered for the spells its controller
//! casts, from their hand or wherever else they may cast them (`kw/offered_costs.rs`,
//! [`ALT_COST_METHOD`]); paying it isn't the linked additional cost, so "if evidence was
//! collected" stays false.

use super::*;
use crate::zones::changing_zones_with_entering;
use std::collections::BTreeMap;

/// `Event::Custom` name reported when a player collects evidence (the amount is N).
pub const COLLECTED_EVIDENCE: &str = "collect evidence";
/// `Event::Custom` name reported when a player forages.
pub const FORAGED: &str = "forage";
/// The name of the optional additional cost "you may collect evidence N" (CR 701.59c).
pub const EVIDENCE_COST: &str = "collect evidence";
/// The `CastMethod::Alternative` id of a spell cast for "You may collect evidence N rather
/// than pay the mana cost for spells you cast": that of any alternative cost another object
/// offers.
pub const ALT_COST_METHOD: u64 = crate::kw::offered_costs::OFFERED_ALT_COST;

fn total_mana_value(g: &Game, cards: &[ObjectId]) -> u32 {
    cards.iter().map(|c| g.mana_value_of(*c)).sum()
}

/// Whether a mana ability activated to pay a cost can't take `o`: the cost is for it, or needs
/// it later (`Game::mana_reserve`, `Game::mana_keep`).
fn kept(g: &Game, o: ObjectId) -> bool {
    Some(o) == g.mana_reserve || g.mana_keep.contains(&o)
}

/// The cards in `p`'s graveyard that could be exiled to forage or collect evidence, other
/// than `excluded`: not a token just sacrificed for mana, which isn't a card (CR 108.2b) and
/// can't leave the graveyard (CR 111.8), and as a permanent enters, not those entering or
/// leaving along with it (CR 614.13a), nor what the payment of a cost needs later
/// ([`kept`]).
pub(crate) fn exilable(g: &Game, p: PlayerId, excluded: &[ObjectId]) -> Vec<ObjectId> {
    let free = |c: &ObjectId| {
        !excluded.contains(c)
            && !g.obj(*c).is_token()
            && !changing_zones_with_entering(g, *c)
            && !kept(g, *c)
    };
    g.player(p).graveyard.iter().copied().filter(free).collect()
}

/// Whether cards with the mana values `values` are enough to collect evidence N for each N of
/// `parts`, no card exiled twice (one cost can have two: Conspiracy Unraveler's alternative
/// cost and an additional cost).
pub(crate) fn enough_evidence(values: &[u32], parts: &[u32]) -> bool {
    let Some((last, others)) = parts.split_last() else {
        return true;
    };
    // The most that's left for the last part, by what the others still need.
    let mut most = BTreeMap::from([(others.to_vec(), 0)]);
    for v in values {
        for (need, left) in most.clone() {
            for i in (0..need.len()).filter(|i| need[*i] > 0) {
                let mut need = need.clone();
                need[i] = need[i].saturating_sub(*v);
                let now = most.entry(need).or_insert(left);
                *now = left.max(*now);
            }
            let now = most.entry(need).or_default();
            *now = (left + v).max(*now);
        }
    }
    let left = most.get(&vec![0; others.len()]);
    left.is_some_and(|left| left >= last)
}

/// The cards of `cards` with the least total mana value that's `n` or greater.
fn least_evidence(g: &Game, cards: &[ObjectId], n: u32) -> Vec<ObjectId> {
    let mut by_total: BTreeMap<u32, Vec<ObjectId>> = BTreeMap::from([(0, Vec::new())]);
    for c in cards {
        let v = g.mana_value_of(*c);
        let more: Vec<_> = by_total.range(..n).map(|(t, v)| (*t, v.clone())).collect();
        for (total, mut with) in more {
            with.push(*c);
            by_total.entry(total + v).or_insert(with);
        }
    }
    let least = by_total.range(n..).next();
    least.map_or(Vec::new(), |(_, cards)| cards.clone())
}

/// How many sets of cards that share none [`evidence_ways`] looks for.
const SETS_APART: usize = 3;

/// Sets of the cards of `cards` that collecting evidence N could take, for a payment to choose
/// from: as few as there can be, and those with the least total mana value; and the same of the
/// cards these leave, for other evidence that has to be collected too (another Cryptex's, or
/// that of the cost being paid). None if there aren't enough.
pub(crate) fn evidence_ways(g: &Game, cards: &[ObjectId], n: u32) -> Vec<Vec<ObjectId>> {
    let mut ways: Vec<Vec<ObjectId>> = Vec::new();
    for of in [fewest_cards, least_evidence] {
        let mut left = cards.to_vec();
        for _ in 0..SETS_APART {
            if total_mana_value(g, &left) < n {
                break;
            }
            let mut way = of(g, &left, n);
            left.retain(|c| !way.contains(c));
            way.sort();
            if !ways.contains(&way) {
                ways.push(way);
            }
        }
    }
    ways
}

/// The cards of `cards` with the highest mana values, as many as make `n`.
fn fewest_cards(g: &Game, cards: &[ObjectId], n: u32) -> Vec<ObjectId> {
    let mut sorted = cards.to_vec();
    sorted.sort_by_key(|c| std::cmp::Reverse(g.mana_value_of(*c)));
    let mut sum = 0;
    let enough = |c: &ObjectId| {
        let more = sum < n;
        sum += g.mana_value_of(*c);
        more
    };
    sorted.into_iter().take_while(enough).collect()
}

/// Whether `p` could collect evidence N (CR 701.59b).
pub fn can_collect_evidence(g: &Game, p: PlayerId, n: u32) -> bool {
    can_collect_evidence_without(g, p, n, &[])
}

/// Whether `p` could collect evidence N without exiling the cards `excluded` (cards the
/// same instruction exiles otherwise: "exile it and collect evidence 4").
pub fn can_collect_evidence_without(g: &Game, p: PlayerId, n: u32, excluded: &[ObjectId]) -> bool {
    total_mana_value(g, &exilable(g, p, excluded)) >= n
}

/// `p` collects evidence N (CR 701.59a): they choose cards in their graveyard with total
/// mana value N or greater and exile them. Returns false (doing nothing) if they can't.
pub fn collect_evidence(g: &mut Game, p: PlayerId, n: u32, src: Option<ObjectId>) -> bool {
    collect_evidence_without(g, p, n, src, &[], &|_, _| true)
}

/// `p` collects evidence N without exiling the cards `excluded`. The cards they choose must
/// be some that `fits` allows (those that leave enough for the rest of a cost). By default they're
/// those planned, if it's for a mana ability that a payment was planned with
/// ([`crate::mana_abilities::PlannedMana`]).
pub(crate) fn collect_evidence_without(
    g: &mut Game,
    p: PlayerId,
    n: u32,
    src: Option<ObjectId>,
    excluded: &[ObjectId],
    fits: &dyn Fn(&Game, &[ObjectId]) -> bool,
) -> bool {
    if !can_collect_evidence_without(g, p, n, excluded) {
        return false;
    }
    let gy = exilable(g, p, excluded);
    let valid = |g: &Game, picked: &[ObjectId]| {
        let mut distinct = picked.to_vec();
        distinct.sort();
        distinct.dedup();
        distinct.len() == picked.len()
            && picked.iter().all(|c| gy.contains(c))
            && total_mana_value(g, picked) >= n
            && fits(g, picked)
            && (g.mana_planned.as_ref()).is_none_or(|m| m.leaves_enough(g, picked))
    };
    let planned = g.mana_planned.as_ref().map(|m| m.evidence.clone());
    let planned = planned.filter(|cards| !cards.is_empty() && valid(g, cards));
    let (mut cards, mut least) = (gy.clone(), usize::from(n > 0));
    if let Some(planned) = &planned {
        cards.sort_by_key(|c| !planned.contains(c));
        least = fewest_cards(g, &gy, n).len();
    }
    let picked = g.ask_objects(
        p,
        src,
        &format!("Collect evidence {n}: exile cards with total mana value {n} or greater"),
        cards,
        least as u32,
        gy.len() as u32,
    );
    let chosen = if valid(g, &picked) {
        picked
    } else if let Some(planned) = planned {
        planned
    } else {
        // Fall back to the cards with the highest mana values (the fewest cards), or to those
        // that leave the most for other evidence.
        let mut chosen = fewest_cards(g, &gy, n);
        let least = least_evidence(g, &gy, n);
        if !fits(g, &chosen) && fits(g, &least) {
            chosen = least;
        }
        chosen
    };
    for c in chosen {
        g.exile_object(c, src);
    }
    g.log(|_| format!("{p} collects evidence {n}"));
    emit(g, COLLECTED_EVIDENCE, p, None, n as i32);
    true
}

/// The Foods `p` controls that could be sacrificed to forage ([`exilable`]), as a cost or an
/// instruction with `ctx`: not where it's a cost of casting a spell or activating an ability
/// and "players can't ... sacrifice nonland permanents to cast spells or activate abilities"
/// (Yasharn, Implacable Earth; CR 118.3).
pub(crate) fn foods(g: &Game, p: PlayerId, ctx: &Ctx) -> Vec<ObjectId> {
    g.permanents()
        .filter(|o| o.controller == p && o.chars.has_subtype("Food"))
        .map(|o| o.id)
        .filter(|o| {
            !changing_zones_with_entering(g, *o)
                && !kept(g, *o)
                && g.may_sacrifice_for_cost(*o, ctx)
        })
        .collect()
}

/// The cards `p` could exile from their graveyard to forage with `ctx`, three of them, and the
/// Foods they could sacrifice. Not a card considered for casting, nor what the payment of a cost
/// needs later ([`kept`]).
pub(crate) fn forageable(g: &Game, p: PlayerId, ctx: &Ctx) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let considered = ctx.casting_card.as_slice();
    (exilable(g, p, considered), foods(g, p, ctx))
}

/// Whether `p` could forage with `ctx`.
pub fn can_forage(g: &Game, p: PlayerId, ctx: &Ctx) -> bool {
    let (cards, foods) = forageable(g, p, ctx);
    cards.len() >= 3 || !foods.is_empty()
}

/// `p` forages (CR 701.61a), as a cost or an instruction with `ctx`: exiles three cards from
/// their graveyard or sacrifices a Food. Returns false (doing nothing) if they can do neither.
pub fn forage(g: &mut Game, p: PlayerId, src: Option<ObjectId>, ctx: &Ctx) -> bool {
    if g.dirty {
        g.recompute();
    }
    let (gy, foods) = forageable(g, p, ctx);
    let can_exile = gy.len() >= 3;
    if !can_exile && foods.is_empty() {
        return false;
    }
    let use_food = if can_exile && !foods.is_empty() {
        g.ask_option(
            p,
            src,
            "Forage",
            vec![
                "Exile three cards from your graveyard".into(),
                "Sacrifice a Food".into(),
            ],
        ) == 1
    } else {
        !can_exile
    };
    if use_food {
        let f = g
            .ask_objects(p, src, "Choose a Food to sacrifice", foods.clone(), 1, 1)
            .first()
            .copied()
            .filter(|f| foods.contains(f))
            .unwrap_or(foods[0]);
        g.sacrifice(f, p);
    } else {
        let mut pick = g.ask_objects(p, src, "Choose three cards to exile", gy.clone(), 3, 3);
        pick.sort();
        pick.dedup();
        if pick.len() != 3 || !pick.iter().all(|c| gy.contains(c)) {
            pick = gy[..3].to_vec();
        }
        for c in pick {
            g.exile_object(c, src);
        }
    }
    g.log(|_| format!("{p} forages"));
    emit(g, FORAGED, p, None, 0);
    true
}

pub struct CollectEvidence;

impl KeywordActionRules for CollectEvidence {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::CollectEvidence]
    }

    /// "Collect evidence N". `what`, if any, are cards that can't be exiled for it,
    /// because the same instruction exiles them otherwise ("you may exile it and collect
    /// evidence 4": it can't also be evidence).
    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let n = number(g, a.n, ctx);
        let excluded = excluded(g, a, ctx);
        let mut all = true;
        for p in g.eval_players(a.who, ctx) {
            all &= collect_evidence_without(g, p, n, ctx.source, &excluded, &|_, _| true);
        }
        // "If you do" (CR 701.59b: it may be impossible).
        ctx.prev_happened = all;
    }

    fn can_choose(&self, g: &Game, a: &Args, ctx: &Ctx) -> bool {
        let n = number(g, a.n, ctx);
        let excluded = excluded(g, a, ctx);
        g.eval_players(a.who, ctx)
            .into_iter()
            .all(|p| can_collect_evidence_without(g, p, n, &excluded))
    }
}

/// The cards an instruction to collect evidence can't exile (its `what`).
fn excluded(g: &Game, a: &Args, ctx: &Ctx) -> Vec<ObjectId> {
    if matches!(a.what, Sel::None) {
        return vec![];
    }
    g.eval_sel(a.what, ctx)
        .into_iter()
        .filter_map(|e| e.object())
        .map(|o| g.current(o))
        .collect()
}

inventory::submit! { KeywordActionRegistration(&CollectEvidence) }

pub struct Forage;

impl KeywordActionRules for Forage {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::Forage]
    }

    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let mut all = true;
        for p in g.eval_players(a.who, ctx) {
            all &= forage(g, p, ctx.source, ctx);
        }
        // "If you do": a player who can do neither doesn't forage.
        ctx.prev_happened = all;
    }

    fn can_choose(&self, g: &Game, a: &Args, ctx: &Ctx) -> bool {
        g.eval_players(a.who, ctx)
            .into_iter()
            .all(|p| can_forage(g, p, ctx))
    }
}

inventory::submit! { KeywordActionRegistration(&Forage) }
