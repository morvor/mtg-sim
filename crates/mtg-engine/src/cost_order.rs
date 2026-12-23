//! CR 601.2h, 602.2b: the parts of a total cost may be paid in any order. Cards that
//! discarding or sacrificing for one part of a cost puts into the payer's graveyard can
//! then be exiled for an "exile ... from your graveyard" part of the same cost (Underworld
//! Breach's ruling: "If a spell you're casting with escape has an additional cost of
//! discarding cards or sacrificing permanents, you may exile cards discarded or sacrificed
//! this way to pay that part of its escape cost").
//!
//! A payment pays such a cost's discard and sacrifice parts before its graveyard-exile
//! parts ([`order_parts`]), and a graveyard-exile part counts as payable when the cards
//! the other parts could add make up what the graveyard lacks ([`payable_with_fed_cards`]).
//!
//! CR 601.2g, 602.2b: mana abilities are activated before the total cost is paid, so a
//! permanent sacrificed for its own mana ("Sacrifice this creature: Add {R}{R}.") is in the
//! graveyard by then too, and can be exiled for such a part ([`plan_with_fed_cards`]).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::{CostNeed, FedToDelve, ManaCost, ManaType, SpendContext};
use crate::mana_abilities::{plan_payment_by, ManaSource};
use crate::object::{Characteristics, FaceState, GameObject, Zone};
use crate::replacement::{EtbInfo, MoveEv, ReplEvent};
use crate::rule_statics::payment::CostOf;
use crate::types::*;

/// "Exile [cards] from your graveyard".
pub(crate) fn exiles_from_graveyard(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Exile {
            zone: ZoneKind::Graveyard,
            ..
        }
    )
}

/// A part that puts cards into a graveyard: discarding or sacrificing.
fn feeds_graveyard(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Discard { .. }
            | CostPart::DiscardHand
            | CostPart::DiscardSelf
            | CostPart::Sacrifice { .. }
            | CostPart::SacrificeSelf
    )
}

/// Orders the parts about to be paid so that, when the cost has both, the discard and
/// sacrifice parts come before the graveyard-exile parts (otherwise in their order).
pub fn order_parts(parts: &mut [&CostPart]) {
    if parts.iter().any(|c| feeds_graveyard(c)) && parts.iter().any(|c| exiles_from_graveyard(c)) {
        parts.sort_by_key(|c| exiles_from_graveyard(c));
    }
}

/// Whether the graveyard-exile `part` of `cost` could be paid once the cost's discard and
/// sacrifice parts have put their cards into `p`'s graveyard: the cards there now that
/// could be exiled, plus the cards in `p`'s hand that could be discarded and the nontoken
/// permanents `p` owns that could be sacrificed (each that the exile part could use; a
/// token ceases to exist, CR 111.7), up to the number each part takes.
pub fn payable_with_fed_cards(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    part: &CostPart,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    let CostPart::Exile {
        filter,
        zone: ZoneKind::Graveyard,
        count,
    } = part
    else {
        return false;
    };
    if !cost.parts.iter().any(feeds_graveyard) {
        return false;
    }
    let need = g.eval_value(count, ctx).max(0) as usize;
    let there = exilable_now(g, p, filter, src, ctx);
    there + fed_by_parts(g, p, cost.parts.iter(), filter, src, ctx, &[]) >= need
}

/// How many cards of `p`'s graveyard match an exile part's `filter` now.
fn exilable_now(g: &Game, p: PlayerId, filter: &Filter, src: Option<ObjectId>, ctx: &Ctx) -> usize {
    g.exile_cost_cards(p, ZoneKind::Graveyard, filter, ctx)
        .into_iter()
        .filter(|c| Some(*c) != src && g.matches(*c, filter, ctx))
        .count()
}

/// How many cards that a graveyard-exile part with `filter` could take the discard and
/// sacrifice parts among `parts` could put into `p`'s graveyard, without sacrificing any of
/// `kept`. A card that would be put somewhere else instead doesn't count (Rest in Peace,
/// madness; CR 614.6).
fn fed_by_parts<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl Iterator<Item = &'a CostPart>,
    filter: &Filter,
    src: Option<ObjectId>,
    ctx: &Ctx,
    kept: &[ObjectId],
) -> usize {
    // The other cards are judged by what they are now, wherever they are.
    let filter = &anywhere(filter);
    let discarded =
        |c: ObjectId| g.matches(c, filter, ctx) && !put_elsewhere(g, p, c, MoveCause::Discard);
    let sacrificed = |c: ObjectId| {
        let o = g.obj(c);
        o.controller == p
            && o.owner == p
            && !o.is_token()
            && matches_as_card(g, o, filter, ctx)
            && !put_elsewhere(g, p, c, MoveCause::Sacrifice)
    };
    let hand = || g.player(p).hand.iter().copied().filter(|c| Some(*c) != src);
    let mut fed = 0usize;
    for part in parts {
        fed += match part {
            CostPart::Discard {
                filter: df, count, ..
            } => {
                let n = g.eval_value(count, ctx).max(0) as usize;
                n.min(
                    hand()
                        .filter(|c| g.matches(*c, df, ctx) && discarded(*c))
                        .count(),
                )
            }
            CostPart::DiscardHand => hand().filter(|c| discarded(*c)).count(),
            CostPart::DiscardSelf => src
                .filter(|s| g.obj(*s).zone == Zone::Hand(p) && discarded(*s))
                .map_or(0, |_| 1),
            CostPart::Sacrifice {
                filter: sf, count, ..
            } => {
                let n = g.eval_value(count, ctx).max(0) as usize;
                n.min(
                    g.battlefield
                        .iter()
                        .filter(|o| {
                            Some(**o) != src
                                && !kept.contains(o)
                                && g.matches(**o, sf, ctx)
                                && sacrificed(**o)
                        })
                        .count(),
                )
            }
            CostPart::SacrificeSelf => src
                .filter(|s| g.obj(*s).zone == Zone::Battlefield && sacrificed(*s))
                .map_or(0, |_| 1),
            _ => 0,
        };
    }
    fed
}

/// Whether something would put `o` somewhere other than into its owner's graveyard if `p`
/// discarded or sacrificed it now (Rest in Peace, madness, CR 614.6): no part of a cost can
/// then exile it from there. (Or change that move some other way: any replacement effect
/// that could apply counts.)
pub(crate) fn put_elsewhere(g: &Game, p: PlayerId, o: ObjectId, cause: MoveCause) -> bool {
    g.has_replacement_for(&ReplEvent::Move(MoveEv {
        obj: o,
        to: Zone::Graveyard(g.obj(o).owner),
        pos: LibraryPosition::Top,
        cause,
        by: Some(p),
        etb: EtbInfo::default(),
        source: None,
    }))
}

/// Whether the permanent `o` matches `f` (without zone conditions, [`anywhere`]) as the card
/// it will be in the graveyard: with its card's own characteristics, those of its front face
/// (CR 712.6a), not what effects make of it on the battlefield (a land that's a creature
/// this turn isn't a creature card, a copy isn't a card like what it copies, CR 400.7). What
/// effects do to cards in graveyards isn't looked for.
pub(crate) fn matches_as_card(g: &Game, o: &GameObject, f: &Filter, ctx: &Ctx) -> bool {
    let Some(card) = &o.card else {
        return g.matches(o.id, f, ctx);
    };
    let chars = card.characteristics(FaceState::Front);
    crate::casting::matches_with_chars_as(g, o.id, &chars, false, f, ctx)
}

/// The permanents whose card their own mana ability would put into `p`'s graveyard
/// ("Sacrifice this creature: Add {B}{B}."), where another way of paying the same cost can
/// exile it (delve, or an "exile [cards] from your graveyard" part): nontoken permanents `p`
/// owns (a token isn't a card and ceases to exist, CR 111.7; a card goes to its owner's
/// graveyard, CR 400.3) that nothing would put somewhere else instead ([`put_elsewhere`]).
/// Left out, so that a payment that needs them isn't offered (register
/// `default-cost-helpers`): an ability that costs mana itself (Chromatic Star), and a
/// permanent sacrificed to another one's ability (Phyrexian Altar).
pub(crate) fn sacrificed_for_own_mana(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    let sacrifices_itself = |a: &Ability| {
        matches!(&a.kind, AbilityKind::Activated(act) if act.is_mana_ability
            && act.cost.mana.as_ref().is_none_or(|m| m.is_zero())
            && act.cost.parts.iter().any(|c| matches!(c, CostPart::SacrificeSelf)))
    };
    g.permanents()
        .filter(|o| {
            o.controller == p
                && o.owner == p
                && !o.is_token()
                && o.chars.abilities.iter().any(sacrifices_itself)
        })
        .map(|o| o.id)
        .filter(|o| !put_elsewhere(g, p, *o, MoveCause::Sacrifice))
        .collect()
}

/// Keywords by which something other than mana may help pay for a spell: no payment that
/// feeds the graveyard with a mana ability's permanent is planned for one (register
/// `default-cost-helpers`).
pub(crate) const PAY_TOO: [KeywordKind; 5] = [
    KeywordKind::Assist,
    KeywordKind::Convoke,
    KeywordKind::Harmonize,
    KeywordKind::Improvise,
    KeywordKind::Offering,
];

/// The permanents of [`sacrificed_for_own_mana`] that the graveyard-exile part `part` of a
/// cost could take once their mana ability has sacrificed them. None for the cost of a spell
/// that something other than mana may help pay for (delve included, which has its own plan:
/// `kw/delve.rs`), nor for a spell cast "if able" as something resolves, whose caster is
/// asked about mana abilities later.
pub(crate) fn mana_permanents_for(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    src: Option<ObjectId>,
    chars: &Characteristics,
    ctx: &Ctx,
) -> Vec<ObjectId> {
    let CostPart::Exile {
        filter,
        zone: ZoneKind::Graveyard,
        ..
    } = part
    else {
        return Vec::new();
    };
    if crate::x_cost_filters::part_has_x_filter(part)
        || g.special.casting_if_able == Some(p)
        || ctx.cost_of == Some(CostOf::Spell)
            && PAY_TOO
                .iter()
                .chain(&[KeywordKind::Delve])
                .any(|k| chars.has_keyword(*k))
    {
        return Vec::new();
    }
    let mut out = sacrificed_for_own_mana(g, p);
    if out.is_empty() {
        return out;
    }
    let f = anywhere(filter);
    out.retain(|o| {
        let ob = g.obj(*o);
        Some(*o) != src && ob.merged_with.is_empty() && matches_as_card(g, ob, &f, ctx)
    });
    out
}

/// CR 601.2g-h, 602.2b: a payment of the mana `need` of a cost with `parts` that exiles, for
/// a graveyard-exile part, also cards the payment's own mana abilities put into the graveyard
/// first ([`mana_permanents_for`]; Reckless Barbarian sacrificed for Vault Robber's {1}, then
/// exiled): the planned activations of those permanents' mana abilities, in order. `None` if
/// the cost can be paid without them, or if no such payment is found, or if no mana is to be
/// paid (mana abilities are activated only for a mana payment, CR 601.2g). Whether a cost can
/// be paid and how it's paid are both decided with this, so what's offered can be paid for.
/// `spend` is the payment's context without what the cost's own parts need.
#[allow(clippy::too_many_arguments)]
pub(crate) fn plan_with_fed_cards(
    g: &Game,
    p: PlayerId,
    need: &ManaCost,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    chars: &Characteristics,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    ctx: &Ctx,
) -> Option<Vec<(ManaSource, Vec<ManaType>)>> {
    if need.is_zero() {
        return None;
    }
    let with_needs = |parts: &[&CostPart], more: Option<CostNeed>, fed: FedToDelve| {
        let mut s = spend.clone();
        let own = crate::cost_needs::cost_needs(g, p, parts.iter().copied(), src, ctx);
        s.cost_needs.extend(own);
        s.cost_needs.extend(more);
        s.fed = fed;
        s
    };
    let candidates: Vec<(usize, Vec<ObjectId>)> = parts
        .iter()
        .enumerate()
        .map(|(i, c)| (i, mana_permanents_for(g, p, c, src, chars, ctx)))
        .filter(|(_, v)| !v.is_empty())
        .collect();
    if candidates.is_empty() {
        return None;
    }
    // What each graveyard-exile part finds without the permanents: the cards there, and those
    // the discard and sacrifice parts add.
    let finds = |i: usize, kept: &[ObjectId]| {
        let CostPart::Exile { filter, count, .. } = parts[i] else {
            return (0, 0, 0);
        };
        let n = g.eval_value(count, ctx).max(0) as usize;
        let there = exilable_now(g, p, filter, src, ctx);
        let fed = fed_by_parts(g, p, parts.iter().copied(), filter, src, ctx, kept);
        (n, there, fed)
    };
    let enough = |i: usize| {
        let (n, there, fed) = finds(i, &[]);
        there + fed >= n
    };
    if candidates.iter().all(|(i, _)| enough(*i)) {
        let usual = with_needs(parts, None, FedToDelve::default());
        if plan_payment_by(g, p, need, &usual, reserve).is_some() {
            return None;
        }
    }
    for (i, permanents) in candidates {
        let (n, there, fed) = finds(i, &permanents);
        let mut others = parts.to_vec();
        others.remove(i);
        for k in n.saturating_sub(there + fed).max(1)..=n.min(permanents.len()) {
            // The rest of the part's cards come from those there now, as far as the other
            // parts don't add them.
            let CostPart::Exile { filter, .. } = parts[i] else {
                continue;
            };
            let rest = CostNeed {
                pool: g
                    .exile_cost_cards(p, ZoneKind::Graveyard, filter, ctx)
                    .into_iter()
                    .filter(|c| Some(*c) != src && g.matches(*c, filter, ctx))
                    .collect(),
                count: (n - k).min(there),
                taps: false,
            };
            let spend = with_needs(
                &others,
                Some(rest).filter(|r| r.count > 0),
                FedToDelve {
                    permanents: permanents.clone(),
                    generic: 0,
                    needed: k,
                },
            );
            let Some(plan) = plan_payment_by(g, p, need, &spend, reserve) else {
                continue;
            };
            if let Some(plan) = feeding_activations(plan) {
                return Some(plan);
            }
        }
    }
    None
}

/// The activations of `plan` that belong to the permanents whose card the payment then exiles
/// ([`ManaSource::delved`]), another ability of such a permanent included: it comes before
/// the sacrifice ("{T}: Add {B}. Sacrifice this artifact: Add {B}.", Skull of Ramos). `None`
/// if there are none, or if one of them takes other objects or costs mana.
pub(crate) fn feeding_activations(
    mut plan: Vec<(ManaSource, Vec<ManaType>)>,
) -> Option<Vec<(ManaSource, Vec<ManaType>)>> {
    let exiled: Vec<ObjectId> = plan
        .iter()
        .filter(|(s, _)| s.delved)
        .map(|x| x.0.obj)
        .collect();
    plan.retain(|(s, _)| exiled.contains(&s.obj));
    let simple = |s: &ManaSource| s.mana.is_none() && s.sac_count == 0 && s.tap_count == 0;
    (!plan.is_empty() && plan.iter().all(|(s, _)| simple(s))).then_some(plan)
}

/// `f` without its zone conditions ("... from your graveyard" names the zone the cards
/// will be in).
pub(crate) fn anywhere(f: &Filter) -> Filter {
    match f {
        Filter::And(v) => Filter::And(
            v.iter()
                .filter(|x| !matches!(x, Filter::InZone(_)))
                .map(anywhere)
                .collect(),
        ),
        f => f.clone(),
    }
}
