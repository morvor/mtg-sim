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
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{CostNeed, PowerNeed, SpendContext};
use crate::object::Zone;
use crate::types::*;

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
    if let Some(s) = src
        .filter(|s| g.is_live(*s) && matches!(g.obj(*s).zone, Zone::Hand(_) | Zone::Graveyard(_)))
    {
        out.push(CostNeed {
            pool: vec![s],
            count: 1,
            taps: false,
        });
    }
    for part in parts {
        if crate::x_cost_filters::part_has_x_filter(part) {
            continue;
        }
        if let Some(n) = need_of(g, p, part, src, ctx) {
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
    out
}

/// The creatures the cost parts `parts` tap for their total power.
pub fn power_needed<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
) -> Vec<PowerNeed> {
    let need = |part: &CostPart| match part {
        CostPart::TapTotalPower {
            filter,
            power,
            keyword,
        } => Some(PowerNeed {
            pool: crate::kw::crew::with_power(g, p, filter, *keyword, ctx),
            total: g.eval_value(power, ctx),
        }),
        _ => None,
    };
    parts.into_iter().filter_map(need).collect()
}

/// How many ways to reach a total power are looked at.
const WAYS: usize = 32;

/// `spend` with the total power its cost's other parts need ([`SpendContext::power_needed`])
/// as numbers of creatures to tap ([`SpendContext::cost_needs`]), in each way: so many with
/// that power, and so many with another, none more than needed.
pub(crate) fn each_way_to_tap(spend: &SpendContext) -> Vec<SpendContext> {
    /// Adds to `ways` each way to have `total` more power from `groups`, creatures by their
    /// power, the greatest first, with those `chosen`.
    fn add(
        groups: &[(i64, Vec<ObjectId>)],
        total: i64,
        chosen: Vec<CostNeed>,
        ways: &mut Vec<Vec<CostNeed>>,
    ) {
        if total <= 0 {
            ways.push(chosen);
            return;
        }
        let Some(((power, pool), rest)) = groups.split_first() else {
            return;
        };
        let most = pool
            .len()
            .min(total.unsigned_abs().div_ceil(power.unsigned_abs()) as usize);
        for count in (0..=most).rev() {
            if ways.len() >= WAYS {
                return;
            }
            let mut chosen = chosen.clone();
            if count > 0 {
                chosen.push(CostNeed {
                    pool: pool.clone(),
                    count,
                    taps: true,
                });
            }
            add(rest, total - power * count as i64, chosen, ways);
        }
    }
    let mut out = vec![SpendContext {
        power_needed: Vec::new(),
        ..spend.clone()
    }];
    for need in &spend.power_needed {
        let mut groups: Vec<(i64, Vec<ObjectId>)> = Vec::new();
        for (o, power) in &need.pool {
            let power = (*power).min(need.total);
            match groups.iter_mut().find(|(n, _)| *n == power) {
                Some((_, group)) => group.push(*o),
                None => groups.push((power, vec![*o])),
            }
        }
        groups.sort_by_key(|(power, _)| std::cmp::Reverse(*power));
        let mut ways = Vec::new();
        add(&groups, need.total, Vec::new(), &mut ways);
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

/// The life the cost parts `parts` take from `p` (CR 119.4), which isn't there to pay for mana
/// ("an additional 3 life" for a target, with {R/P} to pay). 0 if an effect could have them pay
/// something else instead ("exile that many cards from the top of your library instead").
pub fn life_needed<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
) -> u32 {
    let life = |part: &CostPart| match part {
        CostPart::PayLife(v) => g.eval_value(v, ctx).max(0) as u32,
        _ => 0,
    };
    let needed: u32 = parts.into_iter().map(life).sum();
    if needed > 0 && crate::kw::pay_life_exile_instead::applies(g, p) {
        return 0;
    }
    needed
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
            removed(
                g.exile_cost_cards(p, *zone, filter, ctx)
                    .into_iter()
                    .filter(|c| {
                        (Some(*c) != src || own)
                            && crate::draw_rules::usable_for_cost(g, *c, filter, ctx)
                    })
                    .collect(),
                n(count),
            )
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
        // "Unattach an Equipment from ~" (Captain America, First Avenger): the Equipment
        // stays on the battlefield, but must be there, attached, as the cost is paid.
        CostPart::Effect(_) => {
            let (filter, count) = unattached(part)?;
            removed(g.objects_matching(filter, ctx), count)
        }
        _ => None,
    }
}
