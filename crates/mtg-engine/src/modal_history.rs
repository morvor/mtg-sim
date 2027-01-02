//! Modes already chosen for a modal ability, for "choose one that hasn't been chosen" and
//! "choose one that hasn't been chosen this turn" ([`ModeChooser::Unchosen`], CR 700.2).
//!
//! * The history belongs to one object's ability: a permanent that leaves the battlefield
//!   and returns is a new object with no memory of the modes chosen for it (CR 400.7), and
//!   two permanents with the same ability track their modes separately.
//! * A mode counts as chosen once the ability is put on the stack with it (CR 700.2b), even
//!   if the ability is later countered or its targets become illegal.
//! * With every mode already chosen, no mode can be chosen, so the ability is removed from
//!   the stack (CR 700.2b, 603.3c).
//! * An ability that goes and comes back, or whose text is changed, is the same one: its
//!   modes stay chosen (`ability_origin::counted_as`).
//!
//! Also the numbers chosen for an object by "choose a number between 1 and 5 that hasn't
//! been chosen" ([`crate::ability::ChoiceKind::NumberNotChosen`]): kept for that object
//! only, so a permanent that leaves and returns, or a second copy, has no memory of them
//! (The Toymaker's Trap's rulings).

use crate::ability::ModeChooser;
use crate::game::Game;
use crate::object::StackKind;
use crate::types::ObjectId;
use std::collections::BTreeMap;

/// Which modes have been chosen for each object's modal ability, and on which turn.
#[derive(Clone, Debug, Default)]
pub struct ModalHistory {
    /// (source object, ability, `ability_origin::counted_as`) → (mode index, turn number) for
    /// each choice.
    pub chosen: BTreeMap<(ObjectId, u64), Vec<(usize, u32)>>,
    /// Source object → the numbers chosen for it by "that hasn't been chosen" choices.
    pub numbers: BTreeMap<ObjectId, Vec<i32>>,
}

/// The numbers from `min` to `max` not yet chosen for `src`.
pub fn unchosen_numbers(g: &Game, src: ObjectId, min: i32, max: i32) -> Vec<i32> {
    let chosen = g.modal_history.numbers.get(&src);
    (min..=max)
        .filter(|n| !chosen.is_some_and(|v| v.contains(n)))
        .collect()
}

/// Records that `n` was chosen for `src`.
pub fn record_number(g: &mut Game, src: ObjectId, n: i32) {
    g.modal_history.numbers.entry(src).or_default().push(n);
}

/// Whose ability a stack object is: the source and the ability ([`of_ability`]); a spell is its
/// own source.
fn key(g: &Game, stack_obj: ObjectId) -> (ObjectId, u64) {
    match g.obj(stack_obj).stack.as_ref().map(|s| &s.kind) {
        Some(StackKind::Activated { source, ability })
        | Some(StackKind::Triggered { source, ability }) => of_ability(*source, ability.uid),
        _ => (stack_obj, 0),
    }
}

/// What the choices for the ability `uid` of `source` are kept under.
fn of_ability(source: ObjectId, uid: u64) -> (ObjectId, u64) {
    (source, crate::ability_origin::counted_as(uid))
}

/// Whether mode `i` may be chosen under this chooser for the ability `(source, uid)`, or for
/// that of the stack object `(stack_obj, None)`.
pub fn may_choose(
    g: &Game,
    (obj, uid): (ObjectId, Option<u64>),
    chooser: &ModeChooser,
    i: usize,
) -> bool {
    let ModeChooser::Unchosen { this_turn } = chooser else {
        return true;
    };
    let turn = g.turn.number;
    !g.modal_history
        .chosen
        .get(&uid.map_or_else(|| key(g, obj), |uid| of_ability(obj, uid)))
        .is_some_and(|v| v.iter().any(|(m, t)| *m == i && (!this_turn || *t == turn)))
}

/// Records the modes chosen for the stack object (as it's put on the stack).
pub fn record(g: &mut Game, stack_obj: ObjectId, chooser: &ModeChooser, modes: &[usize]) {
    if !matches!(chooser, ModeChooser::Unchosen { .. }) {
        return;
    }
    let k = key(g, stack_obj);
    let turn = g.turn.number;
    g.modal_history
        .chosen
        .entry(k)
        .or_default()
        .extend(modes.iter().map(|m| (*m, turn)));
}
