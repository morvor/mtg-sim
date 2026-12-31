//! Whether the parts of one cost can be paid together (CR 118.3, 601.2h, 702.24a: "Partial
//! payments aren't allowed"), when each could be paid alone: two parts can't be paid with the
//! same card or counter. Checked with the rest of the cost, before any of it is paid
//! (`Game::can_pay_cost_optimistic_in`, `Game::pay_total_cost`). Sacrifices are checked by
//! `cost_rules::sacrifices_jointly_payable`, life by `life_totals::life_payments_payable`.
//!
//! * [`moves_payable`]: "Put two cards from a single graveyard on the bottom of their
//!   owner's library" for each age counter (Jötun Grunt): a separate group for each.
//! * [`draws_payable`]: "Draw a card" for each age counter (Psychic Vortex): "the player
//!   can't pay a cost that includes drawing multiple cards" if they can't draw them all (CR
//!   121.2b).
//! * [`counters_payable`]: "remove any number of +1/+1 counters from among creatures you
//!   control" and "removing a counter from a creature you control" (Hierophant Bio-Titan
//!   cast with Falco Spara, Pactweaver): each counter pays one of them.
//! * [`taps_payable`]: "tap an untapped Vampire you control" (New Blood) and the creature that
//!   harmonize taps: a creature is tapped for only one of them. As one is paid, the permanents
//!   the others need are left ([`TapsLeft`]).

use crate::ability::*;
use crate::cost_needs::{cost_needs, each_way_to_reach, totals_needed};
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{CostNeed, SpendContext};
use crate::mana_abilities::needs_met;
use crate::types::*;

/// Whether the `parts` of an (expanded) cost of `p`'s that are still to be paid can be paid
/// together, as far as this module judges it. Each part alone is checked elsewhere.
pub(crate) fn jointly_payable(
    g: &Game,
    p: PlayerId,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    // An action repeated in one part, with a choice each time (`simultaneous::chosen_action`).
    let repeated =
        |c: &&CostPart| matches!(c, CostPart::Effect(e) if matches!(**e, Effect::Repeat { .. }));
    if parts.iter().any(repeated) {
        let each: Vec<CostPart> = parts.iter().flat_map(|c| each_time(g, c, ctx)).collect();
        return jointly_payable(g, p, &each.iter().collect::<Vec<_>>(), src, ctx);
    }
    if parts.len() < 2 {
        return true;
    }
    // The player paying performs the cost's actions ("you" is that player).
    let mut own = ctx.clone();
    own.controller = p;
    draws_payable(g, parts, &own)
        && moves_payable(g, parts, &own)
        && counters_payable(g, p, parts, src, ctx)
        && taps_payable(g, p, parts, src, ctx)
}

/// `part`, as many times as it's repeated ([`Effect::Repeat`]).
fn each_time(g: &Game, part: &CostPart, ctx: &Ctx) -> Vec<CostPart> {
    match part {
        CostPart::Effect(e) => match &**e {
            Effect::Repeat { times, effect } => {
                let n = g.eval_value(times, ctx).max(0) as usize;
                vec![CostPart::Effect(effect.clone()); n]
            }
            _ => vec![part.clone()],
        },
        _ => vec![part.clone()],
    }
}

/// Whether paying `part` taps untapped permanents other than the source ("Tap two untapped
/// creatures you control", teamwork).
fn taps_others(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::TapUntapped { .. } | CostPart::TapTotalPower { .. }
    )
}

/// What those of `parts` that tap untapped permanents tap, for each way there is to reach a total
/// power. (The source isn't one of them if its own {T} is among `parts`.)
fn tapped_for(
    g: &Game,
    p: PlayerId,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> Vec<Vec<CostNeed>> {
    let taps = |c: &&CostPart| taps_others(c) || matches!(c, CostPart::Tap);
    let parts: Vec<&CostPart> = parts.iter().copied().filter(taps).collect();
    let spend = SpendContext {
        cost_needs: cost_needs(g, p, parts.iter().copied(), src, ctx),
        totals_needed: totals_needed(g, p, parts.iter().copied(), src, ctx),
        ..Default::default()
    };
    let ways = each_way_to_reach(&spend).into_iter();
    ways.map(|way| way.cost_needs).collect()
}

/// Whether the parts that tap untapped permanents can each tap different ones (CR 118.3).
fn taps_payable(
    g: &Game,
    p: PlayerId,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    parts.iter().filter(|c| taps_others(c)).count() < 2
        || tapped_for(g, p, parts, src, ctx)
            .iter()
            .any(|needs| needs_met(needs))
}

/// What those parts of a cost that are paid later tap, as one that taps others is paid.
pub(crate) struct TapsLeft {
    /// (As [`tapped_for`] says.)
    ways: Vec<Vec<CostNeed>>,
}

impl TapsLeft {
    /// `None` if no part of `later` taps permanents other than the source.
    pub(crate) fn of(
        g: &Game,
        p: PlayerId,
        later: &[&CostPart],
        src: Option<ObjectId>,
        ctx: &Ctx,
    ) -> Option<Self> {
        let taps = later.iter().any(|c| taps_others(c));
        taps.then(|| TapsLeft {
            ways: tapped_for(g, p, later, src, ctx),
        })
    }

    /// Whether they can still be paid once `tapped` are tapped.
    pub(crate) fn payable_without(&self, tapped: &[ObjectId]) -> bool {
        self.ways.iter().any(|needs| {
            let mut left = needs.clone();
            for need in &mut left {
                need.pool.retain(|o| !tapped.contains(o));
            }
            needs_met(&left)
        })
    }
}

/// `p`'s choice of the `n` permanents among `cands` that are tapped for a part of a cost ("Tap `n`
/// [permanents that match `filter`]"), such that its parts `later` can still be paid ([`TapsLeft`],
/// [`crate::cost_order::choose_leaving`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_to_tap(
    g: &mut Game,
    p: PlayerId,
    src: Option<ObjectId>,
    filter: &Filter,
    cands: Vec<ObjectId>,
    n: u32,
    later: &[&CostPart],
    ctx: &Ctx,
) -> Vec<ObjectId> {
    let prompt = "Choose permanents to tap (cost)";
    let Some(left) = TapsLeft::of(g, p, later, src, ctx) else {
        return crate::target_groups::choose_together(g, p, src, prompt, filter, cands, n, n, ctx);
    };
    let payable = |tapped: &[ObjectId]| left.payable_without(tapped);
    crate::cost_order::choose_leaving(g, p, src, prompt, filter, cands, n, ctx, &payable)
}

/// CR 121.2b: the draws of all the parts, counted for each player.
fn draws_payable(g: &Game, parts: &[&CostPart], ctx: &Ctx) -> bool {
    let mut drawn: Vec<(PlayerId, i64)> = Vec::new();
    for part in parts {
        let CostPart::Effect(e) = part else { continue };
        let Effect::Draw { who, n } = &**e else {
            continue;
        };
        let n = g.eval_value(n, ctx).max(0);
        for q in g.eval_players(who, ctx) {
            match drawn.iter_mut().find(|(r, _)| *r == q) {
                Some((_, total)) => *total += n,
                None => drawn.push((q, n)),
            }
        }
    }
    drawn.into_iter().all(|(q, n)| {
        n == 0 || crate::draw_rules::draws_left(g, q).is_none_or(|left| n <= i64::from(left))
    })
}

/// A part that moves `count` chosen objects: what they are, and those there are.
struct Moved<'a> {
    filter: &'a Filter,
    count: usize,
    cands: Vec<ObjectId>,
}

/// Whether different objects can be chosen for each part that moves chosen objects ("put
/// two cards from a single graveyard on the bottom of their owner's library", "exile a
/// creature card from your graveyard").
fn moves_payable(g: &Game, parts: &[&CostPart], ctx: &Ctx) -> bool {
    let moved: Vec<Moved<'_>> = parts
        .iter()
        .filter_map(|part| match part {
            CostPart::Effect(e) => match &**e {
                Effect::Move { what, .. } | Effect::Exile { what, .. } => Some(what),
                _ => None,
            },
            _ => None,
        })
        .filter_map(|what| match what {
            Sel::Choose {
                filter,
                count,
                up_to: false,
                ..
            } => Some(Moved {
                filter,
                count: g.eval_value(count, ctx).max(0) as usize,
                cands: g.objects_matching(filter, ctx),
            }),
            _ => None,
        })
        .filter(|m| m.count > 0)
        .collect();
    let [first, .., _] = moved.as_slice() else {
        return true;
    };
    // The same part several times, each time with the objects of one player: each player's
    // objects make as many groups as they can.
    let of_one_owner = |m: &Moved<'_>| {
        matches!(
            crate::target_groups::together_of(m.filter)[..],
            [TargetGroup::SameOwner]
        )
    };
    if moved
        .iter()
        .all(|m| of_one_owner(m) && m.count == first.count && m.cands == first.cands)
    {
        let mut owned = std::collections::BTreeMap::<PlayerId, usize>::new();
        for c in &first.cands {
            *owned.entry(g.obj(*c).owner).or_default() += 1;
        }
        return owned.values().map(|n| n / first.count).sum::<usize>() >= moved.len();
    }
    let mut budget = 10_000u32;
    assign(
        g,
        &moved,
        &mut Vec::new(),
        &mut Vec::new(),
        ctx,
        &mut budget,
    )
}

/// Whether the parts `left` can each get different objects, not among `used`: `picked` are
/// those tried for the first of them. The search gives up, answering yes, after a bounded
/// number of steps (a cost that can be paid isn't ruled out).
fn assign(
    g: &Game,
    left: &[Moved<'_>],
    used: &mut Vec<ObjectId>,
    picked: &mut Vec<ObjectId>,
    ctx: &Ctx,
    budget: &mut u32,
) -> bool {
    let Some(part) = left.first() else {
        return true;
    };
    if picked.len() == part.count {
        if !crate::target_groups::together_ok(g, part.filter, picked, ctx) {
            return false;
        }
        let before = used.len();
        used.extend(picked.iter().copied());
        let ok = assign(g, &left[1..], used, &mut Vec::new(), ctx, budget);
        used.truncate(before);
        return ok;
    }
    let from = picked
        .last()
        .and_then(|o| part.cands.iter().position(|c| c == o))
        .map_or(0, |i| i + 1);
    for c in &part.cands[from..] {
        if used.contains(c) {
            continue;
        }
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        picked.push(*c);
        let ok = assign(g, left, used, picked, ctx, budget);
        picked.pop();
        if ok {
            return true;
        }
    }
    false
}

/// The counters a part removes: how many, of `kind` (any kind without one), from these
/// permanents.
struct Removed {
    kind: Option<CounterKind>,
    count: u32,
    from: Vec<ObjectId>,
    /// All from one of them ("remove three counters from a creature you control").
    one: bool,
}

/// Whether the parts that remove counters can each be paid with different ones.
fn counters_payable(
    g: &Game,
    p: PlayerId,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    let n = |v: &Value| g.eval_value(v, ctx).max(0) as u32;
    let mut parts: Vec<Removed> = parts
        .iter()
        .filter_map(|part| match part {
            CostPart::RemoveCounters { kind, count } => Some(Removed {
                kind: Some(kind.clone()),
                count: n(count),
                from: src.into_iter().collect(),
                one: false,
            }),
            CostPart::RemoveCountersFromAmong {
                kind,
                filter,
                count,
            } => Some(Removed {
                kind: kind.clone(),
                count: n(count),
                from: g.objects_matching(filter, ctx),
                one: false,
            }),
            CostPart::RemoveCountersFromOne {
                kind,
                filter,
                count,
            } => Some(Removed {
                kind: kind.clone(),
                count: n(count),
                from: g
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| g.obj(*o).controller == p)
                    .collect(),
                one: n(count) > 1,
            }),
            _ => None,
        })
        .filter(|r| r.count > 0)
        .collect();
    if parts.len() < 2 {
        return true;
    }
    parts.sort_by_key(|r| !r.one);
    with_one_each(g, &mut parts, 0)
}

/// [`counters_payable`] with one permanent chosen for each part from the `k`th on that takes
/// all its counters from one.
fn with_one_each(g: &Game, parts: &mut Vec<Removed>, k: usize) -> bool {
    if !parts.get(k).is_some_and(|r| r.one) {
        return enough_counters(g, parts);
    }
    let from = std::mem::take(&mut parts[k].from);
    let ok = from.iter().any(|o| {
        parts[k].from = vec![*o];
        with_one_each(g, parts, k + 1)
    });
    parts[k].from = from;
    ok
}

/// Whether each part can get its counters, each counter paying one part: as many as the
/// parts take flow from the counters there are (augmenting paths, each moving one counter
/// at a time from part to part).
fn enough_counters(g: &Game, parts: &[Removed]) -> bool {
    // Each kind of counter on each permanent, and how many of them each part takes.
    let mut there: Vec<(ObjectId, CounterKind, u32)> = Vec::new();
    for o in parts.iter().flat_map(|r| &r.from) {
        if !there.iter().any(|(x, ..)| x == o) {
            let on = g.obj(*o).counters.iter().filter(|(_, n)| **n > 0);
            there.extend(on.map(|(k, n)| (*o, k.clone(), *n)));
        }
    }
    let may_take = |r: &Removed, i: usize| {
        let (o, k, _) = &there[i];
        r.from.contains(o) && r.kind.as_ref().is_none_or(|x| x == k)
    };
    let mut taken = vec![vec![0u32; there.len()]; parts.len()];
    fn augment(
        part: usize,
        there: &[(ObjectId, CounterKind, u32)],
        may_take: &dyn Fn(usize, usize) -> bool,
        taken: &mut [Vec<u32>],
        seen: &mut [bool],
    ) -> bool {
        for i in 0..there.len() {
            if seen[i] || !may_take(part, i) {
                continue;
            }
            seen[i] = true;
            let free = taken.iter().map(|t| t[i]).sum::<u32>() < there[i].2;
            let other = (0..taken.len()).find(|q| {
                !free && taken[*q][i] > 0 && *q != part && augment(*q, there, may_take, taken, seen)
            });
            if let Some(q) = other {
                taken[q][i] -= 1;
            }
            if free || other.is_some() {
                taken[part][i] += 1;
                return true;
            }
        }
        false
    }
    (0..parts.len()).all(|k| {
        (0..parts[k].count).all(|_| {
            let mut seen = vec![false; there.len()];
            augment(
                k,
                &there,
                &|q, i| may_take(&parts[q], i),
                &mut taken,
                &mut seen,
            )
        })
    })
}
