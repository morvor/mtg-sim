//! What pays for the costs that a spell's own abilities ask for (CR 607.1, 607.2q), as opposed
//! to those another ability adds to it or lets it be cast for.
//!
//! "As an additional cost to cast this spell, sacrifice a creature." and "deals damage equal to
//! the sacrificed creature's power" (Fling) are linked, or one ability linked to itself (CR
//! 607.1c): the creature sacrificed for the casualty that Anhelo, the Painter gives it isn't
//! that one. The cards exiled for the escape that Underworld Breach gives Corpse Lunge aren't
//! "the exiled card", and those exiled for Chrome Mox's aren't exiled with it: its ability that
//! exiles a card isn't a cost of casting it. The parts of the total cost that a spell's own
//! abilities ask for are recognized as they're paid ([`note`]), and what paid for them is kept with
//! the link of the ability in `CastInfo::paid_for_own`.

use crate::ability::*;
use crate::casting::PaidCost;
use crate::game::Game;
use crate::object::Zone;
use crate::types::*;

/// The costs that the ability `a` of a spell has its caster pay, or lets them pay, for it.
fn costs_to_cast(a: &AbilityDef) -> Vec<&Cost> {
    match &a.kind {
        AbilityKind::Static(StaticAbility {
            effect:
                StaticEffect::CostModifier(CostModifier {
                    applies_to: CostTarget::ThisSpell,
                    change,
                    ..
                }),
            ..
        }) => match change {
            CostChange::AdditionalCost(c)
            | CostChange::AlternativeCost(c)
            | CostChange::AlternativeCostWithFlash(c)
            | CostChange::FlashForAdditionalCost(c)
            | CostChange::OptionalAdditionalCost { cost: c, .. } => vec![c],
            CostChange::AdditionalCostChoice(v) => v.iter().map(|(_, c)| c).collect(),
            _ => vec![],
        },
        // ("Escape—{3}{U}, Exile five other cards from your graveyard", "Kicker—Sacrifice a
        // land".)
        AbilityKind::Keyword(k) => k.cost.iter().chain(&k.costs).collect(),
        _ => vec![],
    }
}

/// A part, other than mana, of a cost that one of a spell's own abilities asks for.
struct OwnPart<'a> {
    /// The link of the ability.
    link: u16,
    part: &'a CostPart,
    /// Whether it's paid any number of times ("exile any number of creature cards from your
    /// graveyard").
    repeats: bool,
}

/// The parts, other than mana, of the costs that the own abilities of the spell `spell`, those of
/// its copiable values, ask for.
fn own_parts(g: &Game, spell: ObjectId) -> impl Iterator<Item = OwnPart<'_>> {
    let own = g.obj(spell).copiable.abilities.iter();
    let asked = own.flat_map(|a| costs_to_cast(a).into_iter().map(|c| (a.link, c)));
    asked.flat_map(|(link, cost)| {
        cost.parts.iter().flat_map(move |part| {
            let (parts, repeats) = match part {
                CostPart::Repeated { cost, .. } => (&cost.parts[..], true),
                _ => (std::slice::from_ref(part), false),
            };
            parts.iter().map(move |part| OwnPart {
                link,
                part,
                repeats,
            })
        })
    })
}

/// Whether `part`, a part of a spell's total cost, is `own`. (One that repeats has been
/// multiplied, or is there each time: `cumulative_upkeep::expand_repeated`.)
fn is_part(own: &OwnPart, part: &CostPart) -> bool {
    let text = |part: &CostPart| {
        let mut j = serde_json::to_value(part).unwrap_or_default();
        let fields = j.as_object_mut().and_then(|m| m.values_mut().next());
        if let Some(fields) = fields.and_then(|f| f.as_object_mut()) {
            if own.repeats {
                fields.remove("count");
            }
        }
        j
    };
    text(own.part) == text(part)
}

/// Notes that `paid.objects[from..]` paid for `part` of the total cost of the spell `spell`, if
/// that's a part one of its own abilities asks for. (Of two parts that are the same, "discard a
/// card" for Grab the Prize and for the jump-start Filigree Racer gives it, the first paid is the
/// spell's own: its caster pays them in the order they like, CR 601.2h.)
pub(crate) fn note(g: &Game, spell: ObjectId, part: &CostPart, from: usize, paid: &mut PaidCost) {
    let own = own_parts(g, spell).enumerate().find(|(i, own)| {
        let left = own.repeats || !paid.own_parts.contains(i);
        left && is_part(own, part)
    });
    if let Some((i, own)) = own {
        paid.own_parts.push(i);
        let objects = paid.objects[from..].iter();
        paid.for_own.extend(objects.map(|o| (own.link, *o)));
    }
}

/// What paid for the spell `spell`, as its text refers to it ("the sacrificed creature", "the
/// exiled card", "the discarded cards"): without what paid for another ability's cost. Cards
/// exiled for that aren't exiled with the spell either.
pub(crate) fn referred_to(g: &mut Game, spell: ObjectId, mut paid: PaidCost) -> PaidCost {
    let own: Vec<ObjectId> = paid.for_own.iter().map(|(_, o)| *o).collect();
    for v in [&mut paid.objects, &mut paid.sacrificed, &mut paid.exiled] {
        v.retain(|o| own.contains(o));
    }
    let exiled = exiled_with(g, spell);
    let linked = &mut g.objects[spell.0 as usize].linked;
    linked.clear();
    for (link, card) in exiled {
        linked.entry(link).or_default().push(card);
    }
    paid
}

/// CR 607.2q: the cards in exile that were exiled for the costs the own abilities of the spell
/// `spell` ask for, which are exiled with it and with the permanent it becomes, each with the link
/// of the ability. (Each card of a melded or merged permanent that was exiled, CR 713.8c, 731.3c.)
pub(crate) fn exiled_with(g: &Game, spell: ObjectId) -> Vec<(u16, ObjectId)> {
    let Some(si) = g.obj(spell).stack.as_deref() else {
        return Vec::new();
    };
    let mut out: Vec<(u16, ObjectId)> = Vec::new();
    for (link, o) in &si.cast.paid_for_own {
        for now in crate::merge::found_objects(g, g.current(*o)) {
            let there = g.is_live(now) && g.obj(now).zone == Zone::Exile;
            if there && !out.contains(&(*link, now)) {
                out.push((*link, now));
            }
        }
    }
    out
}
