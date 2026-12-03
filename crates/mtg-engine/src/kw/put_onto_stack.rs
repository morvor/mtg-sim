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
use crate::oracle::patterns::put_onto_stack::SPELL_OR_ABILITY_PUT_ONTO_STACK;
use crate::types::{ObjectId, PlayerId};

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
