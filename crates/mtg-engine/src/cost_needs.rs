//! What the parts of a cost other than its mana take, for the automatic mana payment.
//!
//! CR 601.2g: "If the total cost includes a mana payment, the player then has a chance to
//! activate mana abilities (see rule 605, “Mana Abilities”). Mana abilities must be
//! activated before costs are paid." CR 601.2h: "The player pays the total cost. ..." The
//! mana abilities the automatic payment activates (`mana_abilities::plan_payment`) come
//! first, so what they sacrifice, exile, discard or tap isn't there for the cost's other
//! parts: Bone Splinters' "As an additional cost to cast this spell, sacrifice a creature."
//! can't be paid with the creature Phyrexian Altar sacrificed for its {B}. The payment
//! plans with these needs ([`CostNeed`], `SpendContext::cost_needs`) and keeps enough
//! objects for them (register `automatic-mana-payment`).

use crate::ability::*;
use crate::cost_rules::tapped_for_part;
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{CostNeed, SpendContext, TotalNeed};
use crate::object::Zone;
use crate::target_groups::{find_together, together_of};
use crate::types::*;

/// The life `p` must have to pay the cost parts `parts` ([`crate::mana::SpendContext::life_needed`]),
/// a symbol announced as paid with life included (CR 601.2b). A payment that something else is
/// done instead of ("exile that many cards from the top of your library instead", Ashiok,
/// Wicked Manipulator) takes none, but the player must have that much life (CR 119.4). The
/// payments are made in any order (CR 601.2h): this is the least life with which one will do,
/// first those replaced, then the others. Where that depends on more than the sum
/// (`life_payments::changed`), what's found is tried with the life `p` has, and with less.
pub fn life_needed<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
) -> u32 {
    let amounts = crate::life_payments::amounts(g, parts, ctx);
    let estimate = life_estimated(g, p, &amounts);
    if amounts.len() < 2 || !crate::life_payments::changed(g, p) {
        return estimate;
    }
    let life = g.player(p).life.max(0) as u32;
    let payable = |n: &u32| crate::life_payments::payable_at(g, p, &amounts, ctx, *n as i32);
    if !payable(&life) {
        return estimate.max(life + 1);
    }
    (estimate.min(life)..=life).find(payable).unwrap_or(life)
}

/// [`life_needed`] for these payments, those replaced apart from the others.
fn life_estimated(g: &Game, p: PlayerId, amounts: &[u32]) -> u32 {
    let all = amounts.iter().fold(0u32, |a, n| a.saturating_add(*n));
    let least = amounts.iter().copied().min().unwrap_or(0);
    if least == 0 || !crate::kw::replaces_paying_life(g, p, least) {
        return all;
    }
    // Which of them are replaced: all the ways there are, of the first payments.
    let counted = amounts.len().min(12);
    (0..1u32 << counted)
        .filter_map(|which| {
            let replaced = amounts.iter().enumerate();
            let replaced = replaced.filter(|(i, _)| *i < counted && which & (1 << i) != 0);
            let (total, most) = replaced.fold((0, 0), |(t, m): (u32, u32), (_, n)| {
                (t.saturating_add(*n), m.max(*n))
            });
            (total == 0 || crate::kw::replaces_paying_life(g, p, total))
                .then_some(most.max(all - total))
        })
        .min()
        .unwrap_or(all)
}

/// The energy counters that paying the cost parts `parts` takes
/// ([`crate::mana::SpendContext::energy_kept`]).
pub fn energy_needed<'a>(
    g: &Game,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
) -> u32 {
    let energy = |part: &CostPart| match part {
        CostPart::PayEnergy(v) => g.eval_value(v, ctx).max(0) as u32,
        CostPart::PayPlayerCounters { kind, count } if kind == counters::ENERGY => {
            g.eval_value(count, ctx).max(0) as u32
        }
        _ => 0,
    };
    parts.into_iter().map(energy).sum()
}

/// The life that mana abilities `p` activates as they pay `cost`, which includes a mana payment,
/// could gain before its other parts are paid (CR 601.2g–h: The Great Henge's "{T}: Add {G}{G}.
/// You gain 2 life."), if `p` hasn't enough for those now; 0 if they do. Whether the mana can be
/// paid that way too, the payment's plan tells ([`life_needed`]).
pub fn life_gained_meanwhile(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> u32 {
    if life_needed(g, p, &cost.parts, ctx) <= g.player(p).life.max(0) as u32 {
        return 0;
    }
    let sources = crate::mana_abilities::mana_sources_with(g, p, src, true);
    sources.iter().map(|s| s.gains).sum()
}

/// What the cost parts `parts` (paid with `src`'s cost, by `p`) take once the mana abilities
/// are activated. Parts whose objects depend on X are left out (they're checked for each
/// value of X elsewhere), and so are parts about the source itself (the payment keeps the
/// source when its cost uses it: `Game::mana_reserve`). A source that's a card in a hand
/// or a graveyard (a spell cast from there, checked before it's put on the stack) can't
/// pay a mana ability's cost either: discarding or exiling it would leave nothing to cast.
pub fn cost_needs<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> Vec<CostNeed> {
    let mut out = Vec::new();
    let mut done_to = Vec::new();
    if let Some(s) = src
        .filter(|s| g.is_live(*s) && matches!(g.obj(*s).zone, Zone::Hand(_) | Zone::Graveyard(_)))
    {
        out.push(CostNeed {
            pool: vec![s],
            count: 1,
            taps: false,
        });
    }
    let parts: Vec<&CostPart> = parts.into_iter().collect();
    // Tapped for its own {T}, the source can't be tapped for another part (CR 118.3), nor
    // untapped for another once it's untapped for its {Q}.
    let taps_src = parts.iter().any(|part| matches!(part, CostPart::Tap));
    let untaps_src = parts.iter().any(|part| matches!(part, CostPart::Untap));
    for part in parts {
        match part {
            CostPart::Effect(e) => done_to.extend(acted_on(g, p, e, ctx)),
            CostPart::UntapTapped { count, .. } => {
                let pool = tapped_for_part(g, p, part, src, untaps_src, ctx);
                done_to.push(CostNeed {
                    pool: pool.unwrap_or_default(),
                    count: g.eval_value(count, ctx).max(0) as usize,
                    taps: false,
                });
            }
            CostPart::RemoveCountersFromOne {
                kind,
                filter,
                count,
            } => {
                let count = g.eval_value(count, ctx);
                let mut pool = g.objects_matching(filter, ctx);
                pool.retain(|o| g.obj(*o).controller == p && counters_on(g, *o, kind) >= count);
                done_to.push(CostNeed {
                    pool,
                    count: usize::from(count > 0),
                    taps: false,
                });
            }
            _ => {}
        }
        if crate::x_cost_filters::part_has_x_filter(part) {
            continue;
        }
        if let Some(mut n) = need_of(g, p, part, src, ctx) {
            // ("Return a tapped creature you control": one may be tapped for the mana first.)
            if let Some(pool) = tapped_for_part(g, p, part, src, untaps_src, ctx) {
                n.pool = pool;
            }
            if n.taps && taps_src {
                n.pool.retain(|o| Some(*o) != src);
            }
            if n.count > 0 {
                out.push(n);
            }
        }
        // "Unattach an Equipment from ~": ~ must still be there too.
        if let (Some(_), Some(s)) = (unattached(part), src) {
            if g.is_in_zone(s, Zone::Battlefield) {
                out.push(CostNeed {
                    pool: vec![s],
                    count: 1,
                    taps: false,
                });
            }
        }
        // "Unattach this Equipment" (Sunforger): the creature it's attached to must be.
        if let (CostPart::Effect(e), Some(s)) = (part, src) {
            if let (Effect::Unattach { what: Sel::This }, Some(Entity::Object(on))) =
                (&**e, g.obj(s).attached_to)
            {
                out.push(CostNeed {
                    pool: vec![on],
                    count: 1,
                    taps: false,
                });
            }
        }
    }
    // (One of those objects may also pay another part: a creature that's blighted, then
    // sacrificed. Then they aren't kept.)
    for n in done_to {
        let shared = |m: &CostNeed| m.pool.iter().any(|o| n.pool.contains(o));
        if n.count > 0 && !out.iter().any(shared) {
            out.push(n);
        }
    }
    out
}

/// The objects the action `e`, performed as a cost, is done to, which must be there as it's
/// paid: the creature to blight (CR 701.68b) or to put a counter on, what's beheld (CR 701.4a) or
/// chosen.
fn acted_on(g: &Game, p: PlayerId, e: &Effect, ctx: &Ctx) -> Option<CostNeed> {
    // ("You" is the player paying the cost.)
    let mut own = ctx.clone();
    own.controller = p;
    let ctx = &own;
    let (pool, count) = match e {
        Effect::KeywordAction {
            action: KeywordAction::Blight,
            ..
        } => (crate::kwa::blight::candidates(g, p), 1),
        Effect::KeywordAction {
            action: KeywordAction::Behold,
            what,
            n,
            ..
        } => {
            let quality = crate::behold::quality(what);
            let there = crate::behold::candidates(g, p, &quality, ctx);
            (there, g.eval_value(n, ctx).max(1))
        }
        Effect::AddCounters {
            what:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            kind,
            ..
        } => {
            let mut there = g.objects_matching(filter, ctx);
            there.retain(|o| !crate::counter_rules::counters_prevented(g, *o, kind));
            (there, g.eval_value(count, ctx))
        }
        Effect::Store {
            sel:
                Sel::Choose {
                    filter,
                    count,
                    up_to: false,
                    ..
                },
            ..
        } => (g.objects_matching(filter, ctx), g.eval_value(count, ctx)),
        Effect::Seq(v) => return v.iter().find_map(|e| acted_on(g, p, e, ctx)),
        _ => return None,
    };
    Some(CostNeed {
        pool,
        count: count.max(0) as usize,
        taps: false,
    })
}

/// The objects of which the cost parts `parts` (paid with `src`'s cost) need some total: the
/// creatures they tap for their total power, the permanents they remove counters from, the cards
/// they exile as evidence or to forage.
pub fn totals_needed<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> Vec<TotalNeed> {
    // The cards in `p`'s graveyard they could exile, each with what it counts for.
    let cards = |each: &dyn Fn(ObjectId) -> i64| -> Vec<(ObjectId, i64)> {
        let cards = g.player(p).graveyard.iter().copied();
        cards
            .filter(|c| crate::casting::cost_may_use_source(*c, src, ctx))
            .map(|c| (c, each(c)))
            .collect()
    };
    // (Of what there is, at most all: what the mana abilities put into the graveyard may make up
    // for the rest.)
    let of_these = |pool: Vec<(ObjectId, i64)>, total: i64| {
        let all: i64 = pool.iter().map(|(_, each)| each).sum();
        Some(TotalNeed {
            total: total.min(all),
            pool,
            taps: false,
        })
    };
    let evidence = |total| of_these(cards(&|c| i64::from(g.mana_value_of(c))), total);
    let need = |part: &CostPart| match part {
        CostPart::TapTotalPower {
            filter,
            power,
            keyword,
        } => Some(TotalNeed {
            pool: crate::kw::crew::with_power(g, p, src, filter, *keyword, ctx),
            total: g.eval_value(power, ctx),
            taps: true,
        }),
        CostPart::RemoveCountersFromAmong {
            kind,
            filter,
            count,
        } => {
            let there = g.objects_matching(filter, ctx).into_iter();
            Some(TotalNeed {
                pool: there.map(|o| (o, counters_on(g, o, kind))).collect(),
                total: g.eval_value(count, ctx),
                taps: false,
            })
        }
        CostPart::CollectEvidence(n) => evidence(i64::from(*n)),
        CostPart::CollectEvidenceOf(v) => evidence(g.eval_value(v, ctx)),
        // Three cards, or a Food, which counts for as much (CR 701.61a).
        CostPart::Forage => {
            let mut pool = cards(&|_| 1);
            let foods = crate::kwa::evidence_forage::foods(g, p, ctx);
            pool.extend(foods.into_iter().map(|f| (f, 3)));
            of_these(pool, 3)
        }
        _ => None,
    };
    let mut needs: Vec<TotalNeed> = parts.into_iter().filter_map(need).collect();
    needs
        .iter_mut()
        .for_each(|n| n.pool.retain(|(_, k)| *k > 0));
    needs.retain(|n| n.total > 0);
    needs
}

/// How many counters of `kind` (of any kind without one) are on `o`.
fn counters_on(g: &Game, o: ObjectId, kind: &Option<CounterKind>) -> i64 {
    let o = g.obj(o);
    match kind {
        Some(k) => i64::from(o.counter(k)),
        None => o.counters.values().map(|n| i64::from(*n)).sum(),
    }
}

/// How many ways to reach a total are looked at.
const WAYS: usize = 32;

/// `spend` with the totals its cost's other parts need ([`SpendContext::totals_needed`]) as
/// numbers of objects ([`SpendContext::cost_needs`]), in each way: so many that count for that
/// much, and so many for another amount, none more than needed.
pub(crate) fn each_way_to_reach(spend: &SpendContext) -> Vec<SpendContext> {
    /// Adds to `ways` each way to have `total` more from `groups`, objects by what they count
    /// for, the greatest first, with those `chosen`.
    fn add(
        groups: &[(i64, Vec<ObjectId>)],
        total: i64,
        taps: bool,
        chosen: Vec<CostNeed>,
        ways: &mut Vec<Vec<CostNeed>>,
    ) {
        if total <= 0 {
            ways.push(chosen);
            return;
        }
        let all = groups.iter().map(|(each, pool)| each * pool.len() as i64);
        let Some(((each, pool), rest)) = groups.split_first().filter(|_| all.sum::<i64>() >= total)
        else {
            return;
        };
        let most = pool
            .len()
            .min(total.unsigned_abs().div_ceil(each.unsigned_abs()) as usize);
        for count in (0..=most).rev() {
            if ways.len() >= WAYS {
                return;
            }
            let mut chosen = chosen.clone();
            if count > 0 {
                chosen.push(CostNeed {
                    pool: pool.clone(),
                    count,
                    taps,
                });
            }
            add(rest, total - each * count as i64, taps, chosen, ways);
        }
    }
    let mut out = vec![SpendContext {
        totals_needed: Vec::new(),
        ..spend.clone()
    }];
    for need in &spend.totals_needed {
        let of_need = |o: &ObjectId| need.pool.iter().any(|(x, _)| x == o);
        if !need.taps && spend.cost_needs.iter().any(|n| n.pool.iter().any(of_need)) {
            // (What another part takes may be one of these too, as in [`cost_needs`]: that isn't
            // worked out.)
            continue;
        }
        let mut groups: Vec<(i64, Vec<ObjectId>)> = Vec::new();
        for (o, each) in &need.pool {
            let each = (*each).min(need.total);
            match groups.iter_mut().find(|(n, _)| *n == each) {
                Some((_, group)) => group.push(*o),
                None => groups.push((each, vec![*o])),
            }
        }
        groups.sort_by_key(|(each, _)| std::cmp::Reverse(*each));
        let mut ways = Vec::new();
        add(&groups, need.total, need.taps, Vec::new(), &mut ways);
        let with = |s: &SpendContext| {
            let mut all = vec![s.clone(); ways.len()];
            for (s, way) in all.iter_mut().zip(&ways) {
                s.cost_needs.extend(way.iter().cloned());
            }
            all
        };
        out = out.iter().flat_map(with).take(WAYS).collect();
    }
    out
}

/// The filter and number of the attached objects an "Unattach an Equipment from ~" cost
/// part unattaches (the one chosen already, once an amount to divide is known by it:
/// `Game::divide_before_costs`).
fn unattached(part: &CostPart) -> Option<(&Filter, usize)> {
    let CostPart::Effect(e) = part else {
        return None;
    };
    match &**e {
        Effect::Unattach {
            what: Sel::Choose { filter, .. } | Sel::All(filter),
        } => Some((filter, 1)),
        _ => None,
    }
}

/// What one cost part takes, if it takes objects other than the source.
pub(crate) fn need_of(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> Option<CostNeed> {
    let n = |v: &Value| g.eval_value(v, ctx).max(0) as usize;
    let hand = |filter: &Filter| -> Vec<ObjectId> {
        g.player(p)
            .hand
            .iter()
            .copied()
            .filter(|c| Some(*c) != src && crate::draw_rules::usable_for_cost(g, *c, filter, ctx))
            .collect()
    };
    let removed = |pool: Vec<ObjectId>, count: usize| {
        Some(CostNeed {
            pool,
            count,
            taps: false,
        })
    };
    match part {
        // "Sacrifice all permanents you control": all there are once the mana abilities are
        // activated, one sacrificed for its mana not among them (CR 601.2g–h).
        CostPart::Sacrifice {
            filter,
            count: Value::Count(f),
        } if format!("{f:?}") == format!("{filter:?}") => None,
        CostPart::Sacrifice { filter, count } => Some(CostNeed {
            pool: g
                .objects_matching(filter, ctx)
                .into_iter()
                .filter(|o| g.obj(*o).controller == p && g.may_sacrifice_for_cost(*o, ctx))
                .collect(),
            count: n(count),
            // "Sacrifice an untapped creature": it must still be untapped then.
            taps: matches!(filter, Filter::And(all)
                if all.iter().any(|f| matches!(f, Filter::Untapped))),
        }),
        CostPart::Exile {
            filter,
            zone,
            count,
        } => {
            use crate::rule_statics::payment::CostOf;
            // The source of an activated ability may pay for its own ability (CR 602.2b);
            // a spell can't (it's on the stack, CR 601.2a).
            let own = matches!(ctx.cost_of, Some(CostOf::Ability | CostOf::ManaAbility));
            let pool: Vec<ObjectId> = g
                .exile_cost_cards(p, *zone, filter, ctx)
                .into_iter()
                .filter(|c| {
                    (Some(*c) != src || own)
                        && crate::draw_rules::usable_for_cost(g, *c, filter, ctx)
                })
                .collect();
            // Cards the graveyard lacks are those that the cost's other parts put there first
            // (`cost_order.rs`).
            let count = match zone {
                ZoneKind::Graveyard => n(count).min(pool.len()),
                _ => n(count),
            };
            removed(pool, count)
        }
        // Discarded at random: as many cards are needed, whichever they are.
        CostPart::Discard { filter, count, .. }
        | CostPart::RevealFromHand { filter, count }
        | CostPart::PutFromHandOnLibrary { filter, count, .. } => removed(hand(filter), n(count)),
        CostPart::ReturnToHand { filter, count } => removed(
            g.objects_matching(filter, ctx)
                .into_iter()
                .filter(|o| g.obj(*o).controller == p)
                .collect(),
            n(count),
        ),
        CostPart::TapUntapped { filter, count } => Some(CostNeed {
            pool: g
                .objects_matching(filter, ctx)
                .into_iter()
                .filter(|o| {
                    let ob = g.obj(*o);
                    !ob.tapped
                        && (ob.controller == p
                            || crate::casting::filter_names_other_controller(filter))
                })
                .collect(),
            count: n(count),
            taps: true,
        }),
        // Any number: the fewest there must be. If they must have something together ("with
        // four or more card types among them", Nethergoyf), one set of so few that do.
        CostPart::AnyNumberOf { part, min } => {
            let min = *min as usize;
            let (cands, filter, _) = g.set_cost_candidates(p, part, src, ctx)?;
            if together_of(filter).is_empty() {
                return removed(cands, min);
            }
            let set = (min..=cands.len()).find_map(|n| find_together(g, filter, &cands, n, ctx))?;
            let count = set.len();
            removed(set, count)
        }
        // "Unattach an Equipment from ~" (Captain America, First Avenger): the Equipment
        // stays on the battlefield, but must be there, attached, as the cost is paid.
        CostPart::Effect(_) => {
            let (filter, count) = unattached(part)?;
            removed(g.objects_matching(filter, ctx), count)
        }
        _ => None,
    }
}
