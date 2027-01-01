//! What a player does at random because an instruction, a cost or the wording of a spell or
//! ability says so (CR 701.9b, 700.2, 601.2b-c, 603.3c-d): discarding cards, choosing modes,
//! choosing targets. Each is reported as an [`Event::Custom`] of that player, once for each
//! instruction, however many cards, modes or targets it's about ("Whenever you discard one or
//! more cards at random, select one or more targets at random, choose one or more modes at
//! random, flip one or more coins, or roll one or more dice", Chira, All In). Coins and dice
//! have their own events (`dice.rs`).
//!
//! The player who chooses modes or targets at random is the one who would choose them
//! otherwise, the controller of the spell or ability (as for facing a dilemma, register
//! `who-faces-a-dilemma`); targets another object's ability reselects at random (Grip of
//! Chaos) are chosen by that ability's controller.

use crate::ability::{PlayerRel, TargetSpec, TriggerCond};
use crate::events::Event;
use crate::game::Game;
use crate::object::ChosenMode;
use crate::types::{ObjectId, PlayerId};
use smol_str::SmolStr;

/// A player discarded one or more cards at random.
pub const DISCARDED_AT_RANDOM: &str = "random: a player discarded cards at random";
/// A player chose one or more targets at random.
pub const TARGETS_AT_RANDOM: &str = "random: a player chose targets at random";
/// A player chose one or more modes at random.
pub const MODES_AT_RANDOM: &str = "random: a player chose modes at random";

/// `p` did `what` at random, for `n` cards, modes or targets (none: it didn't happen).
pub(crate) fn acted(g: &mut Game, p: PlayerId, what: &str, by: Option<ObjectId>, n: usize) {
    if n == 0 {
        return;
    }
    g.emit(Event::Custom {
        name: SmolStr::new(what),
        player: Some(p),
        obj: by,
        amount: i32::try_from(n).unwrap_or(i32::MAX),
    });
}

/// The players of `cards` were instructed to discard them at random at the same time, which
/// they did for those with something in `done`: once for each player.
pub(crate) fn discarded(
    g: &mut Game,
    cards: &[(PlayerId, ObjectId)],
    done: &[Option<ObjectId>],
    source: Option<ObjectId>,
) {
    let mut each: Vec<(PlayerId, usize)> = Vec::new();
    for ((p, _), d) in cards.iter().zip(done) {
        let n = usize::from(d.is_some());
        match each.iter_mut().find(|(q, _)| q == p) {
            Some((_, m)) => *m += n,
            None => each.push((*p, n)),
        }
    }
    for (p, n) in each {
        acted(g, p, DISCARDED_AT_RANDOM, source, n);
    }
}

/// The targets of the spell or ability `id`, put on the stack by `p`, have been chosen:
/// those its text has chosen at random.
pub(crate) fn targets_chosen(
    g: &mut Game,
    p: PlayerId,
    id: ObjectId,
    specs: &[&[TargetSpec]],
    chosen: &[ChosenMode],
) {
    let n = specs
        .iter()
        .zip(chosen)
        .flat_map(|(specs, cm)| specs.iter().zip(&cm.targets))
        .filter(|(spec, _)| spec.random)
        .map(|(_, targets)| targets.len())
        .sum();
    acted(g, p, TARGETS_AT_RANDOM, Some(id), n);
}

/// "Whenever [who] [does what] at random".
pub fn trigger(what: &str, who: PlayerRel) -> TriggerCond {
    TriggerCond::PlayerAction {
        name: SmolStr::new(what),
        who,
    }
}
