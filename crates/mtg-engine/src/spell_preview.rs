//! The characteristics a card not yet on the stack would have as the spell it's proposed
//! as (CR 601.3e): "the spell's characteristics are determined as if it were on the stack,
//! including effects that would apply to it there".
//!
//! [`Game::option_characteristics`] gives the printed characteristics of the face, half,
//! Adventure or face-down spell it would be cast as. When a continuous effect that applies
//! to spells is in play (Celestial Dawn's "spells you control are white", Encroaching
//! Mycosynth's "permanent spells you control are artifacts"), those may differ from the
//! spell's: [`spell_characteristics`] then computes them on a copy of the game with the
//! card put on the stack the way it would be cast (CR 601.2a), all layers applied.

use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::{Affected, Game};
use crate::object::*;
use crate::types::*;
use std::sync::Arc;

/// The characteristics `card` would have as a spell `p` casts with `opt` (CR 601.3e).
pub fn spell_characteristics(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    opt: &CastOption,
) -> Characteristics {
    let printed = g.option_characteristics(card, opt);
    if g.obj(card).zone == Zone::Stack
        || !(spell_effects_in_play(g) || own_effects_on_the_stack(&printed))
    {
        return printed;
    }
    let mut h = g.clone();
    // CR 601.2a, as `cast_inner` does: the card moves to the stack (a new object).
    let from = h.obj(card).zone;
    if let Some(list) = h.zone_list_mut(from) {
        list.retain(|x| *x != card);
    }
    let id = h.create_incarnation(card, Zone::Stack);
    {
        let o = &mut h.objects[id.0 as usize];
        o.zone = Zone::Stack;
        o.controller = p;
        o.base_controller = p;
        o.face = opt.face;
        if let CastMethod::FaceDown(_) = opt.method {
            o.face_down = true;
        }
        if let Some(d) = o.card.clone() {
            o.base = d.characteristics(opt.face);
        }
        let mut cast = CastInfo {
            method: opt.method.clone(),
            from: from.kind(),
            was_cast: true,
            by: Some(p),
            turn: g.turn.number,
            ..Default::default()
        };
        cast.paid.extend(opt.recorded());
        o.stack = Some(Box::new(StackInfo {
            kind: StackKind::Spell,
            chosen: vec![],
            x: None,
            cast,
            event: None,
            source_lki: None,
            chosen_values: Default::default(),
            source_attached_to: None,
            window: Default::default(),
        }));
    }
    h.stack.push(id);
    // Effects waiting for the next spell apply to it as it's put on the stack (CR 601.2a).
    crate::next_spell::spell_put_on_stack(&mut h, id, p);
    h.recompute();
    h.obj(id).chars.clone()
}

/// The context `p` would choose the targets of `card` in, cast as a spell with the
/// characteristics `chars`. If it isn't one yet, it's judged as on the stack already (CR
/// 601.2a, 601.2c), with those characteristics.
pub(crate) fn choosing_targets(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: Arc<Characteristics>,
) -> Ctx {
    let mut ctx = Ctx::new(Some(card), p);
    if g.obj(card).zone != Zone::Stack {
        ctx.casting_card = Some(card);
        ctx.casting_as = Some(chars);
    }
    ctx
}

/// Whether a continuous effect that may apply to spells is in play: a static ability of a
/// permanent (or an object in the command zone, or a spell on the stack) whose affected
/// objects include spells or that grants abilities to spells cast with a permission
/// (CR 611.3d), an effect of a resolved spell or ability that applies to spells, or an
/// effect waiting for the next spell cast. Otherwise a spell has its printed
/// characteristics.
pub fn spell_effects_in_play(g: &Game) -> bool {
    !g.next_spell_effects.is_empty()
        || g.effects
            .iter()
            .any(|e| matches!(&e.affected, Affected::Filter(f) if mentions_spells(f)))
        || g.battlefield
            .iter()
            .chain(g.command.iter())
            .chain(g.stack.iter())
            .any(|id| {
                g.obj(*id).chars.abilities.iter().any(|a| {
                    matches!(&a.kind, AbilityKind::Static(s)
                    if match &s.effect {
                        StaticEffect::Continuous { affected, .. } => mentions_spells(affected),
                        StaticEffect::CastGrant { .. } => true,
                        _ => false,
                    })
                })
            })
}

/// Whether the spell's own characteristics include a static ability with a continuous effect
/// that functions on the stack: one its printed characteristics don't show applied. It may be
/// about the spell there ("as long as this spell is on the stack", "this spell ... wherever
/// it is") or define its characteristics (CR 604.3), which on the stack may differ from the
/// card's (register `permission-judges-defined-power-on-the-stack`).
fn own_effects_on_the_stack(c: &Characteristics) -> bool {
    c.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s)
            if (s.is_cda
                || matches!(s.zone, FunctionZone::Stack | FunctionZone::Anywhere | FunctionZone::AnywhereExcept(_)))
                && matches!(s.effect, StaticEffect::Continuous { .. }))
    })
}

/// Whether a static ability of a permanent (or of a spell on the stack, or an object in the
/// command zone), or an effect of a resolved spell or ability, may read the cards of `zone`, a
/// hand, a library, a graveyard or exile: a card leaving it to be cast may change the permanents
/// and spells then (CR 601.2a). What reads only other zones is the same without the card.
pub(crate) fn zone_read_in_play(g: &Game, zone: Zone) -> bool {
    let Some(words) = words_for(zone) else {
        return false;
    };
    std::thread_local! {
        /// Which of the zones each ability may read, by its uid: a bit for each entry of `ZONES`.
        static READS: std::cell::RefCell<std::collections::HashMap<u64, u8>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let named = |a: &Ability, s: &StaticAbility| {
        READS.with_borrow_mut(|m| {
            if m.len() > 50_000 {
                m.clear();
            }
            *m.entry(a.uid).or_insert_with(|| {
                if bears_on_casting(s) {
                    zones_named(s)
                } else {
                    0
                }
            })
        })
    };
    let reads = |id: &ObjectId| {
        let o = g.obj(*id);
        o.chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if named(a, s) & words != 0 && g.ability_functions(o, s.zone, s.is_cda))
        })
    };
    let mut in_play = g.battlefield.iter().chain(&g.command).chain(&g.stack);
    in_play.any(reads) || g.effects.iter().any(|e| zones_named(e) & words != 0)
}

/// Whether a static ability's effect can change whether another card can be cast at all: not
/// what its own spell costs, a player's maximum hand size, what a discard is replaced with, or a
/// delayed trigger a permanent enters with ("return it to its owner's hand").
fn bears_on_casting(s: &StaticAbility) -> bool {
    match &s.effect {
        StaticEffect::CostModifier(m) => !matches!(m.applies_to, CostTarget::ThisSpell),
        StaticEffect::PlayerEffect { effect, .. } => !matches!(
            effect,
            PlayerModification::MaxHandSize(_) | PlayerModification::HandSizeDelta(_)
        ),
        StaticEffect::Replacement(r) => !matches!(
            r.event,
            ReplacementEvent::Discard(..) | ReplacementEvent::DiscardCausedBy { .. }
        ),
        StaticEffect::DelayedTriggerAsEnters { .. } => false,
        _ => true,
    }
}

/// The words that name the zones a card is cast from, in an ability's or effect's definition
/// (in lower case, as in the name of a custom value: "cards_in_all_hands").
const ZONES: [&[&str]; 4] = [
    &["hand", "hellbent"],
    &["graveyard"],
    &["librar"],
    &["exile"],
];

/// The bit of [`ZONES`] for `zone`.
fn words_for(zone: Zone) -> Option<u8> {
    match zone {
        Zone::Hand(_) => Some(1),
        Zone::Graveyard(_) => Some(2),
        Zone::Library(_) => Some(4),
        Zone::Exile => Some(8),
        _ => None,
    }
}

/// The zones of [`ZONES`] the definition names, a bit for each.
fn zones_named(definition: &impl std::fmt::Debug) -> u8 {
    let text = format!("{definition:?}").to_lowercase();
    let named = |i: &usize| ZONES[*i].iter().any(|w| text.contains(w));
    (0..ZONES.len()).filter(named).map(|i| 1 << i).sum()
}

/// Whether a filter of affected objects can match spells.
fn mentions_spells(f: &Filter) -> bool {
    match f {
        Filter::Spell
        | Filter::SpellOnStack
        | Filter::InZone(ZoneKind::Stack)
        | Filter::CastBy(_)
        | Filter::CastFrom(_)
        | Filter::CastWithCost(_)
        | Filter::Targets(_)
        | Filter::StackTargets(_) => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(mentions_spells),
        _ => false,
    }
}
