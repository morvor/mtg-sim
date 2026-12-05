//! "Whenever a spell or ability is put onto the stack" (Grip of Chaos): the events that
//! put a spell or ability onto the stack (CR 601.2a casting, 707.10 copying a spell,
//! 602.2a activating, 603.3 a triggered ability put on the stack, 707.10 copying an
//! activated or triggered ability, reported by `copy.rs` as [`crate::copy::ABILITY_COPIED`]);
//! mana abilities don't use the stack (CR 605.3a). See `oracle::patterns::put_onto_stack`.

use super::{KeywordRegistration, KeywordRules};
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::{EventInfo, Zone};
use crate::oracle::patterns::put_onto_stack::{SPELL_OR_ABILITY_PUT_ONTO_STACK, TARGETS_CHOSEN};

/// `Event::Custom` name: a player chose new targets for a spell or ability on the stack,
/// changing at least one (CR 115.7; `obj` = it, `player` = that player): reported by
/// `Effect::ChangeTargets` (unless the effect names the new target itself) and by the
/// copy of a spell or ability whose controller chose new targets for it (CR 707.10c,
/// `copy.rs`, `zones.rs`).
pub const TARGETS_CHANGED: &str = "stack: targets changed";

/// While this variable is set (to 1) in an effect's context, its target changes don't
/// report [`TARGETS_CHANGED`]: "Changing targets this way doesn't trigger abilities of
/// permanents named ~." (Psychic Battle; only "a player chooses one or more targets"
/// triggers on that event).
pub const QUIET_TARGET_CHANGES: crate::ability::Var = crate::ability::vars::USER + 9761;

/// Whether the stack object has chosen targets.
fn has_targets(g: &Game, id: ObjectId) -> bool {
    g.obj(id).stack.as_deref().is_some_and(|s| {
        s.chosen
            .iter()
            .any(|m| m.targets.iter().any(|v| !v.is_empty()))
    })
}
use crate::types::{ObjectId, PlayerId};

/// The spell or ability whose controller chose its targets as it was put onto the stack:
/// cast (CR 601.2c), activated (CR 602.2b) or put on the stack as a triggered ability
/// (CR 603.3d). A copy's targets are copied (CR 707.10) or specified by the effect copying
/// it (CR 707.10d, 707.10e); its controller choosing new targets for it is reported as
/// [`TARGETS_CHANGED`].
fn targets_chosen_as_put_on_stack(ev: &Event) -> Option<ObjectId> {
    match ev {
        Event::SpellCopied { .. } => None,
        Event::Custom { name, .. } if name == crate::copy::ABILITY_COPIED => None,
        ev => put_on_stack(ev),
    }
}

/// Reports that `player` chose new targets for the spell or ability `id` on the stack
/// ([`TARGETS_CHANGED`]).
pub fn report_new_targets(g: &mut Game, player: PlayerId, id: ObjectId) {
    g.emit(Event::Custom {
        name: TARGETS_CHANGED.into(),
        player: Some(player),
        obj: Some(id),
        amount: 0,
    });
}

/// The stack object an event put onto the stack.
pub fn put_on_stack(ev: &Event) -> Option<ObjectId> {
    match ev {
        Event::SpellCast { spell, .. } | Event::SpellCopied { spell, .. } => Some(*spell),
        Event::AbilityActivated {
            ability: Some(a),
            is_mana: false,
            ..
        } => Some(*a),
        Event::AbilityTriggeredOnStack { ability, .. } => Some(*ability),
        Event::Custom {
            name,
            obj: Some(a),
            ..
        } if name == crate::copy::ABILITY_COPIED => Some(*a),
        _ => None,
    }
}

struct PutOntoStack;

impl KeywordRules for PutOntoStack {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_trigger(
        &self,
        g: &Game,
        name: &str,
        _src: ObjectId,
        _ctl: PlayerId,
        ev: &Event,
    ) -> Option<Vec<EventInfo>> {
        if name == TARGETS_CHOSEN {
            let chosen = match ev {
                Event::Custom {
                    name,
                    obj: Some(id),
                    player: Some(p),
                    ..
                } if name == TARGETS_CHANGED => Some((*id, *p)),
                ev => targets_chosen_as_put_on_stack(ev)
                    .filter(|id| g.is_live(*id) && has_targets(g, *id))
                    .map(|id| (id, g.obj(id).controller)),
            };
            return Some(match chosen {
                Some((id, p)) if g.is_live(id) && g.obj(id).zone == Zone::Stack => {
                    vec![EventInfo {
                        object: Some(id),
                        spell: Some(id),
                        player: Some(p),
                        ..Default::default()
                    }]
                }
                _ => vec![],
            });
        }
        if name != SPELL_OR_ABILITY_PUT_ONTO_STACK {
            return None;
        }
        Some(match put_on_stack(ev) {
            Some(id) if g.is_live(id) && g.obj(id).zone == Zone::Stack => vec![EventInfo {
                object: Some(id),
                spell: Some(id),
                player: Some(g.obj(id).controller),
                ..Default::default()
            }],
            _ => vec![],
        })
    }
}

inventory::submit! { KeywordRegistration(&PutOntoStack) }
