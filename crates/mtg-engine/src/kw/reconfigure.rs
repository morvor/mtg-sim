//! CR 702.151 Reconfigure. "Reconfigure [cost]" means "[Cost]: Attach this permanent to
//! another target creature you control. Activate only as a sorcery" and "[Cost]: Unattach
//! this permanent. Activate only if this permanent is attached to a creature and only as
//! a sorcery." (CR 702.151a). An Equipment that's also a creature can equip a creature
//! only if it has reconfigure (CR 301.5c, see `attach.rs`).
//!
//! Attaching an Equipment with reconfigure to another creature, by any means, causes the
//! Equipment to stop being a creature until it becomes unattached from that creature
//! (CR 702.151b); it also loses its creature types (CR 205.1a). That's an effect in layer 4
//! that begins as an Equipment that has reconfigure becomes attached
//! ([`KeywordRules::became_attached`]) and ends as it becomes unattached
//! ([`Duration::UntilUnattached`]):
//!
//! * It keeps applying whatever happens to the Equipment meanwhile: if it loses its
//!   abilities (Bronzeplate Boar's rulings), if it becomes a copy of something else, and if
//!   what it's attached to stops being a creature, until 704.5n unattaches it at the next
//!   check of state-based actions.
//! * An Equipment that had no reconfigure as it became attached, and has become a copy of an
//!   Equipment creature with reconfigure since (Gwyndala, Mirage Mirror), is a creature
//!   (register `reconfigure-gained-while-attached-doesnt-stop-it-being-a-creature`). It
//!   becomes unattached, as any attached creature does (CR 704.5p, see `sba.rs`); so does an
//!   Equipment with reconfigure that another effect makes a creature.
//! * One put onto the battlefield attached to a creature isn't a creature as it would exist
//!   there, either (CR 614.12, [`as_it_enters_attached`]).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::game::{Affected, ContinuousEffect, Game};
use crate::keywords::{Keyword, KeywordKind};
use crate::types::*;

pub struct Reconfigure;

/// Whether `obj` is an Equipment with reconfigure.
fn has_reconfigure(g: &Game, obj: ObjectId) -> bool {
    let o = g.obj(obj);
    o.has_keyword(KeywordKind::Reconfigure) && o.chars.has_subtype("Equipment")
}

/// What becoming attached does to the Equipment (CR 702.151b).
fn stops_being_a_creature(g: &Game, equipment: ObjectId) -> ContinuousEffect {
    let o = g.obj(equipment);
    ContinuousEffect {
        id: 0,
        source: Some(equipment),
        controller: o.controller,
        // The one the Equipment got as it became attached (CR 613.7e).
        timestamp: o.timestamp,
        duration: Duration::UntilUnattached,
        affected: Affected::Objects(vec![equipment]),
        mods: vec![
            Modification::RemoveTypes(vec![CardType::Creature]),
            Modification::RemoveAllCreatureTypes,
        ],
        layer1: None,
        created_turn: g.turn.number,
    }
}

/// Ends that effect: the Equipment has become unattached, or attached to something else.
fn end_effect(g: &mut Game, equipment: ObjectId) {
    let before = g.effects.len();
    g.effects.retain(|e| {
        !(matches!(e.duration, Duration::UntilUnattached)
            && matches!(&e.affected, Affected::Objects(v) if v.contains(&equipment)))
    });
    if g.effects.len() != before {
        g.dirty = true;
    }
}

/// An Equipment with reconfigure as it would exist on the battlefield, put there attached to
/// `to` (`Game::with_hypothetical_entry`, which removes the effect again): attached to it if
/// it can be (CR 301.5e), and so not a creature. Returns whether that changed it.
pub(crate) fn as_it_enters_attached(g: &mut Game, equipment: ObjectId, to: Entity) -> bool {
    if !has_reconfigure(g, equipment) || !crate::attach::can_attach(g, equipment, to) {
        return false;
    }
    g.objects[equipment.0 as usize].attached_to = Some(to);
    let e = stops_being_a_creature(g, equipment);
    g.effects.push(e);
    true
}

impl KeywordRules for Reconfigure {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Reconfigure]
    }

    fn became_attached(&self, g: &mut Game, obj: ObjectId) {
        end_effect(g, obj);
        if !has_reconfigure(g, obj) {
            return;
        }
        let mut e = stops_being_a_creature(g, obj);
        e.id = g.new_effect_id();
        g.effects.push(e);
        g.dirty = true;
    }

    fn became_unattached(&self, g: &mut Game, obj: ObjectId) {
        end_effect(g, obj);
    }

    fn derived(&self, kw: &Keyword) -> Option<Vec<Ability>> {
        let text = KeywordKind::Reconfigure.name();
        let cost = kw.cost.clone().unwrap_or_default();
        let attached_to_creature =
            Condition::SelMatches(Sel::AttachedTo, Filter::Type(CardType::Creature));
        let mut attach = ActivatedAbility::new(
            cost.clone(),
            Body::simple(
                vec![TargetSpec::object(
                    Filter::and(vec![
                        Filter::creature(),
                        Filter::ControlledBy(PlayerRel::You),
                        Filter::Other,
                    ]),
                    "another target creature you control",
                )],
                Effect::Attach {
                    what: Sel::This,
                    to: Sel::Target(0),
                },
            ),
        );
        attach.timing = ActivationTiming::Sorcery;
        let mut unattach =
            ActivatedAbility::new(cost, Body::effect(Effect::Unattach { what: Sel::This }));
        unattach.timing = ActivationTiming::Sorcery;
        unattach.condition = Some(attached_to_creature);
        Some(vec![
            AbilityDef::new(AbilityKind::Activated(attach), text),
            AbilityDef::new(AbilityKind::Activated(unattach), text),
        ])
    }
}

inventory::submit! { KeywordRegistration(&Reconfigure) }
