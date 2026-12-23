//! Facing a dilemma (CR 700.17): "A player faces a dilemma whenever they choose one or
//! more modes for a spell or ability." The player who chooses the modes (the controller,
//! or the opponent who chooses them, CR 700.2e) faces it as the modes are chosen
//! (`Game::choose_modes_and_targets`), reported as an [`Event::Custom`] named
//! [`FACED_DILEMMA`] whose object is the spell or ability on the stack. Modes chosen at
//! random are chosen by the controller, randomly (Umaro, Raging Yeti's ruling: "you choose a
//! mode at random"); a copy's modes are copied, not chosen (CR 700.2g). A triggered ability
//! removed from the stack once its modes were chosen, because its targets then can't be
//! (CR 603.3d), was a dilemma all the same; a spell or activation that can't be completed is
//! reversed, the dilemma with it (CR 734.1). Register `who-faces-a-dilemma`.
//!
//! * "Whenever you face a dilemma": [`trigger`] (Oracle pattern in
//!   `oracle/patterns/dilemma.rs`).
//! * "the number of dilemmas you've faced this turn" counts the spells and abilities the
//!   player chose modes for this turn: [`dilemmas_this_turn`] (each stack object once).
//! * "if you've faced a dilemma this turn": [`faced_this_turn`].

use crate::ability::{Cmp, Condition, PlayerRel, Sel, TriggerCond, Value};
use crate::events::Event;
use crate::game::Game;
use crate::types::{ObjectId, PlayerId};
use smol_str::SmolStr;

/// The event of a player facing a dilemma (object: the spell or ability whose modes they
/// chose).
pub const FACED_DILEMMA: &str = "dilemma: a player faced a dilemma";

/// `p` chose one or more modes for the spell or ability `stack_obj` (CR 700.17).
pub fn faced(g: &mut Game, p: PlayerId, stack_obj: ObjectId) {
    g.emit(Event::Custom {
        name: SmolStr::new(FACED_DILEMMA),
        player: Some(p),
        obj: Some(stack_obj),
        amount: 1,
    });
}

/// "Whenever [who] face(s) a dilemma".
pub fn trigger(who: PlayerRel) -> TriggerCond {
    TriggerCond::PlayerAction {
        name: SmolStr::new(FACED_DILEMMA),
        who,
    }
}

/// "The number of dilemmas [who] faced this turn": the spells and abilities they chose one
/// or more modes for this turn.
pub fn dilemmas_this_turn(who: PlayerRel) -> Value {
    Value::CountSel(Box::new(Sel::ThisTurn(Box::new(trigger(who)))))
}

/// "If [who] faced a dilemma this turn".
pub fn faced_this_turn(who: PlayerRel) -> Condition {
    Condition::Compare(dilemmas_this_turn(who), Cmp::Ge, Value::c(1))
}
