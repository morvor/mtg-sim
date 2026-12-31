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

/// Whether a static ability of a permanent (or an object in the command zone), or an effect of
/// a resolved spell or ability, may read the cards of a hand, a library or a graveyard: a card
/// leaving one to be cast may change the permanents then (CR 601.2a). What only replaces a move
/// between zones (Rest in Peace) or sets a maximum hand size (Reliquary Tower) names those zones
/// too, but changes nothing of what a spell being cast has to go by.
pub(crate) fn zones_read_in_play(g: &Game) -> bool {
    std::thread_local! {
        /// The answer for each ability, by its uid.
        static READS: std::cell::RefCell<std::collections::HashMap<u64, bool>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let reads = |text: String| {
        ["Hand", "Hellbent", "Graveyard", "Library"]
            .iter()
            .any(|z| text.contains(z))
    };
    let ability_reads = |a: &Ability| {
        let AbilityKind::Static(s) = &a.kind else {
            return false;
        };
        if about_moves_or_hand_size(&s.effect) {
            return false;
        }
        READS.with_borrow_mut(|m| {
            if m.len() > 50_000 {
                m.clear();
            }
            *m.entry(a.uid).or_insert_with(|| reads(format!("{s:?}")))
        })
    };
    g.battlefield
        .iter()
        .chain(g.command.iter())
        .any(|id| g.obj(*id).chars.abilities.iter().any(ability_reads))
        || g.effects
            .iter()
            .any(|e| !fixed_effect(e) && reads(format!("{e:?}")))
}

/// Whether a static ability only replaces a move between zones or says how many cards a player
/// may keep in hand.
fn about_moves_or_hand_size(e: &StaticEffect) -> bool {
    match e {
        StaticEffect::Replacement(d) => matches!(
            d.event,
            ReplacementEvent::ZoneChange { .. } | ReplacementEvent::Dies(_)
        ),
        StaticEffect::PlayerEffect { effect, .. } => matches!(
            effect,
            PlayerModification::MaxHandSize(_) | PlayerModification::HandSizeDelta(_)
        ),
        _ => false,
    }
}

/// Whether an effect of a resolved spell or ability plainly reads nothing: it changes given objects
/// in a way fixed when it began, for a time that depends on nothing. (A quick answer for the
/// common ones: writing an effect out to look for the zones it reads takes much longer.)
fn fixed_effect(e: &crate::game::ContinuousEffect) -> bool {
    let fixed = |m: &Modification| {
        matches!(
            m,
            Modification::ChangeText { .. }
                | Modification::AddTypes(_)
                | Modification::AddSubtypes(_)
                | Modification::SetColors(_)
                | Modification::AddColors(_)
                | Modification::SetChosenColors
                | Modification::ModifyPT(Value::Const(_), Value::Const(_))
        )
    };
    matches!(e.affected, crate::game::Affected::Objects(_))
        && matches!(e.duration, Duration::Permanent | Duration::EndOfTurn)
        && e.layer1.is_none()
        && e.mods.iter().all(fixed)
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

#[cfg(test)]
mod tests {
    use super::zones_read_in_play;
    use crate::testing::{TestGame, P0, P1};

    /// Permanents that name a hand, a library or a graveyard only to replace moves or to set
    /// a maximum hand size don't read them; one that counts their cards does.
    #[test]
    fn replaced_moves_and_hand_sizes_read_no_zone() {
        let mut t = TestGame::new(2);
        for name in ["Rest in Peace", "Wheel of Sun and Moon", "Reliquary Tower"] {
            t.battlefield(P0, name);
        }
        t.battlefield(P1, "Recycle");
        assert!(!zones_read_in_play(&t.g));
        // Maro's power and toughness are the number of cards in its controller's hand.
        let mut with_maro = TestGame::new(2);
        with_maro.battlefield(P1, "Maro");
        assert!(zones_read_in_play(&with_maro.g));
        // An effect of a resolved spell: +1/+1 until end of turn reads nothing.
        let bears = t.battlefield(P0, "Grizzly Bears");
        let growth = t.hand(P0, "Giant Growth");
        t.lands(P0, "Forest", 1);
        t.cast(P0, growth).target(bears).go();
        t.resolve_all();
        assert_eq!(t.pt(bears), (5, 5));
        assert!(!t.g.effects.is_empty() && !zones_read_in_play(&t.g));
    }
}
