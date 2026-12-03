//! "Whenever a spell or ability is put onto the stack, if it has a single target,
//! reselect its target at random." (Grip of Chaos): a trigger on any spell or ability
//! being put onto the stack (CR 601.2a, 602.2a, 603.3, 707.10: cast, activated, triggered
//! or copied, a spell or an ability; not a mana ability, which doesn't use the stack,
//! CR 605.3a; see `kw/put_onto_stack.rs`). "It" is that
//! spell or ability (`Sel::TriggerSpell`), as the intervening "if" and the instruction
//! read it (`copy_spell_grammar_2`, `spell_targets_6`).

use super::TriggerPattern;
use crate::ability::*;

/// `TriggerCond::Custom`: a spell or ability is put onto the stack
/// (`kw/put_onto_stack.rs`).
pub const SPELL_OR_ABILITY_PUT_ONTO_STACK: &str = "stack: a spell or ability is put onto the stack";

/// `TriggerCond::Custom`: a player chooses one or more targets (`kw/put_onto_stack.rs`):
/// a spell or ability with targets is put onto the stack (CR 601.2c, 602.2b, 603.3d,
/// 707.10c), or a player changes or chooses new targets for one (CR 115.7).
pub const TARGETS_CHOSEN: &str = "stack: a player chooses one or more targets";

fn put_onto_stack(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    match crate::oracle::phrases::end(t.trim()) {
        "a spell or ability is put onto the stack" => Some((
            TriggerCond::Custom(SPELL_OR_ABILITY_PUT_ONTO_STACK.into()),
            Sel::TriggerSpell,
            PlayerRef::ControllerOf(Box::new(Sel::TriggerSpell)),
        )),
        // "Whenever a player chooses one or more targets" (Psychic Battle): "the target or
        // targets" are that spell's or ability's.
        "a player chooses one or more targets" => Some((
            TriggerCond::Custom(TARGETS_CHOSEN.into()),
            Sel::TriggerSpell,
            PlayerRef::TriggerPlayer,
        )),
        _ => None,
    }
}

inventory::submit! { TriggerPattern { name: "a spell or ability is put onto the stack", priority: 100, parse: put_onto_stack } }
