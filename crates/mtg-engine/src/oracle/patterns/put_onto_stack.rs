//! "Whenever a spell or ability is put onto the stack, if it has a single target,
//! reselect its target at random." (Grip of Chaos): a trigger on any spell or ability
//! being put onto the stack (CR 601.2a, 602.2a, 603.3: cast, copied, activated or
//! triggered; not a mana ability, which doesn't use the stack, CR 605.3a; a copy of an
//! ability isn't seen yet, see `kw/put_onto_stack.rs`). "It" is that
//! spell or ability (`Sel::TriggerSpell`), as the intervening "if" and the instruction
//! read it (`copy_spell_grammar_2`, `spell_targets_6`).

use super::TriggerPattern;
use crate::ability::*;

/// `TriggerCond::Custom`: a spell or ability is put onto the stack
/// (`kw/put_onto_stack.rs`).
pub const SPELL_OR_ABILITY_PUT_ONTO_STACK: &str = "stack: a spell or ability is put onto the stack";

fn put_onto_stack(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    match crate::oracle::phrases::end(t.trim()) {
        "a spell or ability is put onto the stack" => Some((
            TriggerCond::Custom(SPELL_OR_ABILITY_PUT_ONTO_STACK.into()),
            Sel::TriggerSpell,
            PlayerRef::ControllerOf(Box::new(Sel::TriggerSpell)),
        )),
        _ => None,
    }
}

inventory::submit! { TriggerPattern { name: "a spell or ability is put onto the stack", priority: 100, parse: put_onto_stack } }
