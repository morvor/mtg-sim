//! Helpers for the `vg4i_pumps_*` structure-coverage tests (item `verified-gap-4`): triggered
//! abilities that change power and toughness until end of turn, second half. Most cases count
//! the abilities that trigger for an event exactly (a near miss: none), then check the power,
//! toughness and combat keywords of what the ability affects and of what it doesn't, and that
//! the effect is over in the next turn.

#![allow(dead_code)]

pub use super::vg4a_common::{last_modes, offered_choice, target_bounds};
pub use super::vg4b_common::{creature_type, die_rolls, mutate};
pub use super::vg4f_common::{give, tap, untap};
pub use super::vg4g_common::*;
pub use super::vg4h_common::{p1_unasked, tempt_p1, vanish, wakes_unchanged};

/// The keywords [`is`] looks at.
const SHOWN: [K; 16] = [
    K::Deathtouch,
    K::Defender,
    K::DoubleStrike,
    K::FirstStrike,
    K::Flanking,
    K::Flying,
    K::Haste,
    K::Hexproof,
    K::Indestructible,
    K::Lifelink,
    K::Menace,
    K::Reach,
    K::Skulk,
    K::Trample,
    K::Vigilance,
    K::Wither,
];

/// Asserts `id`'s power and toughness, and that of the combat keywords (`SHOWN`) it has
/// exactly `kws`.
#[track_caller]
pub fn is(t: &TestGame, id: ObjectId, pt: (i32, i32), kws: &[K]) {
    let name = t.obj_now(id).chars.name.clone();
    assert!(t.on_battlefield(id), "{name} is on the battlefield");
    assert_eq!(t.pt(id), pt, "{name}'s power and toughness");
    let have: Vec<K> = SHOWN.into_iter().filter(|k| kw(t, id, *k)).collect();
    let want: Vec<K> = SHOWN.into_iter().filter(|k| kws.contains(k)).collect();
    assert_eq!(want.len(), kws.len(), "every keyword is one `is` looks at");
    assert_eq!(have, want, "{name}'s keywords");
}

/// `is` for objects without any of the keywords: plain power and toughness.
#[track_caller]
pub fn are(t: &TestGame, v: &[(ObjectId, (i32, i32))]) {
    for (id, pt) in v {
        is(t, *id, *pt, &[]);
    }
}

/// Moves past the cleanup step into the next turn: "until end of turn" is over for `id`,
/// which is `pt` with `kws` again.
#[track_caller]
pub fn over(t: &mut TestGame, id: ObjectId, pt: (i32, i32), kws: &[K]) {
    if t.g.turn.active == P0 {
        next_turn(t);
    } else {
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
    }
    is(t, id, pt, kws);
}

/// The active player attacks as told and the game stops in the declare attackers step;
/// exactly `n` abilities have triggered and are on the stack.
#[track_caller]
pub fn charge(t: &mut TestGame, attackers: &[(ObjectId, Entity)], n: usize) {
    let ap = t.g.turn.active;
    declare(t, attackers);
    t.advance_to(ap, Step::DeclareAttackers);
    for (a, _) in attackers {
        assert!(t.g.is_attacking(*a), "{} attacks", t.obj_now(*a).chars.name);
    }
    stacked(t, n, "attackers were declared");
}

/// From the declare attackers step (the stack empty): the defending player blocks as told,
/// and exactly `n` abilities trigger for the blocks. They stay on the stack.
#[track_caller]
pub fn blocks_n(t: &mut TestGame, blocks: &[(ObjectId, ObjectId)], n: usize) {
    let ap = t.g.turn.active;
    if let Some((b, _)) = blocks.first() {
        let dp = t.obj_now(*b).controller;
        block(t, dp, blocks);
    }
    t.advance_to(ap, Step::DeclareBlockers);
    for (b, _) in blocks {
        assert!(t.g.is_blocking(*b), "{} blocks", t.obj_now(*b).chars.name);
    }
    stacked(t, n, "blockers were declared");
}

/// It's P0's next precombat main phase (from any turn).
pub fn my_next(t: &mut TestGame) {
    next_main(t, P0);
}

/// The usual board: a Grizzly Bears of P0's, a Hill Giant of P1's and a Sol Ring of P0's.
pub struct Board {
    pub mine: ObjectId,
    pub theirs: ObjectId,
    pub ring: ObjectId,
}

pub fn board(t: &mut TestGame) -> Board {
    Board {
        mine: t.battlefield(P0, "Grizzly Bears"),
        theirs: t.battlefield(P1, "Hill Giant"),
        ring: t.battlefield(P0, "Sol Ring"),
    }
}

/// P0's `player`'s energy counters.
pub fn energy(t: &TestGame) -> u32 {
    t.g.player(P0).counter("energy")
}

/// The object on top of the stack is countered (setup).
pub fn counter_it(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    assert!(t.g.stack.contains(&id), "on the stack");
    t.g.counter(id, None);
}

/// Removes everything from the stack.
pub fn clear_stack(t: &mut TestGame) {
    while let Some(top) = t.g.stack.last().copied() {
        t.g.counter(top, None);
    }
}

/// How many target choices P0 has made so far, and the candidates of the `i`th from the end.
pub fn choice_back(t: &TestGame, i: usize) -> Vec<Entity> {
    let mut v = target_choices(t, P0);
    v.reverse();
    v[i].clone()
}

/// `id` is exiled in response: nothing on the stack resolves (`moves` resolves it all).
pub fn away(t: &mut TestGame, id: ObjectId) {
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    t.settle();
}
