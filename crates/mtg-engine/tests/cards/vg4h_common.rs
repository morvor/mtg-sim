//! Helpers for the `vg4h_pumps_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities that change power and toughness, first half. The cases count exactly
//! what triggers for an event and for its near misses, compare the power and toughness of
//! every candidate, check exactly which targets were offered, and run every "until end of
//! turn" to its end.

#![allow(dead_code)]

pub use super::vg4b_common::{creature_type, mode_choices, tap_for};
pub use super::vg4f_common::give;
pub use super::vg4g_common::*;

pub const COMBAT: Step = Step::BeginningOfCombat;

/// The power and toughness of each of `ids`.
pub fn pts<const N: usize>(t: &TestGame, ids: [ObjectId; N]) -> [(i32, i32); N] {
    ids.map(|i| t.pt(i))
}

/// The combat of `p`'s turn begins: exactly `n` abilities trigger and resolve. (The targets
/// are queued.)
pub fn combat_n(t: &mut TestGame, p: PlayerId, n: usize) {
    trigger_at(t, p, COMBAT, n);
    t.resolve_all();
}

/// Until end of turn: each `id` has the power and toughness `now` and the keywords, still has
/// them in the turn's end step, and has the power and toughness `after` without the keywords
/// in the next turn (which it becomes).
pub fn wear_off(t: &mut TestGame, xs: &[(ObjectId, (i32, i32), (i32, i32), &[K])]) {
    let ap = t.g.turn.active;
    let holds = |t: &TestGame, when: &str| {
        for (id, now, _, kws) in xs {
            let name = t.obj_now(*id).chars.name.clone();
            assert_eq!(t.pt(*id), *now, "{name} {when}");
            for k in *kws {
                assert!(kw(t, *id, *k), "{name} has {k:?} {when}");
            }
        }
    };
    holds(t, "now");
    t.advance_to(ap, Step::End);
    holds(t, "in the end step");
    let next = PlayerId((ap.0 + 1) % t.g.players.len() as u8);
    t.advance_to(next, Step::Upkeep);
    for (id, _, after, kws) in xs {
        let name = t.obj_now(*id).chars.name.clone();
        assert!(t.on_battlefield(*id));
        assert_eq!(t.pt(*id), *after, "{name}, the next turn");
        for k in *kws {
            assert!(!kw(t, *id, *k), "{name} has no {k:?} the next turn");
        }
    }
}

pub fn wears_off(t: &mut TestGame, id: ObjectId, now: (i32, i32), after: (i32, i32), kws: &[K]) {
    wear_off(t, &[(id, now, after, kws)]);
}

/// Asserts that P0's last target choice was of exactly one target, and offered exactly the
/// objects `ids`.
#[track_caller]
pub fn only_targets(t: &TestGame, ids: &[ObjectId]) {
    only_targets_of(t, (1, 1), ids);
}

/// As [`only_targets`], for a choice of `n.0` to `n.1` targets ("up to").
#[track_caller]
pub fn only_targets_of(t: &TestGame, n: (u32, u32), ids: &[ObjectId]) {
    assert_eq!(bounds(t), n, "how many targets");
    let want: Vec<Entity> = ids.iter().map(|i| obj(*i)).collect();
    let c = target_choices(t, P0).pop().expect("no target was chosen");
    let names: Vec<String> = c
        .iter()
        .map(|e| match e {
            Entity::Object(o) => t.obj_now(*o).chars.name.to_string(),
            e => format!("{e:?}"),
        })
        .collect();
    assert!(exactly(&c, &want), "offered {names:?} {c:?}, not {want:?}");
}

/// P0's last target choice's (min, max).
pub fn bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { min, max, .. } if p == P0 => Some((min, max)),
            _ => None,
        })
        .expect("no target choice")
}

/// `id` leaves the battlefield for exile now, without anything resolving.
pub fn vanish(t: &mut TestGame, id: ObjectId) {
    let cur = t.g.current(id);
    t.g.move_object(cur, Zone::Exile, MoveCause::Effect, None);
    t.g.recompute();
}

/// A noncreature permanent isn't one of the "creatures" an ability changes: `id`, a Mishra's
/// Factory (or a Firdoch Core, which has every creature type) that was there as the ability
/// resolved, becomes a creature later in the turn, a plain 2/2 (or 4/4) (CR 611.2c).
#[track_caller]
pub fn wakes_unchanged(t: &mut TestGame, id: ObjectId) {
    let p = t.obj_now(id).controller;
    let (mana, n) = if t.obj_now(id).is(CardType::Land) {
        (1, 2)
    } else {
        (4, 4)
    };
    t.g.player_mut(p).mana_pool.add_type(ManaType::C, mana);
    act(t, p, id, &format!("becomes a {n}/{n}"), &[]).expect("it's animated");
    t.resolve_all();
    assert!(t.obj_now(id).is_creature());
    assert_eq!(t.pt(id), (n, n), "it wasn't a creature");
    for k in [
        K::FirstStrike,
        K::DoubleStrike,
        K::Flying,
        K::Haste,
        K::Lifelink,
        K::Trample,
        K::Vigilance,
    ] {
        assert!(!kw(t, id, k), "{k:?}: it wasn't a creature");
    }
}

/// P1 gets energy too (setup), so that a "you may pay {E}" wrongly asked of P1 shows.
pub fn tempt_p1(t: &mut TestGame) {
    t.g.add_counters(pl(P1), "energy", 5, None);
}

/// After [`tempt_p1`]: P1 was never asked to pay, and kept its energy.
#[track_caller]
pub fn p1_unasked(t: &TestGame) {
    assert_eq!((asked_yes(t, P1), t.g.player(P1).counter("energy")), (0, 5));
}

pub fn energy(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counters.get("energy").copied().unwrap_or(0)
}

/// The active player attacks as told (a new combat phase of the turn) and stops in the
/// declare attackers step; exactly `n` abilities trigger. They stay on the stack.
pub fn attack_as(t: &mut TestGame, attackers: &[(ObjectId, Entity)], n: usize) {
    let ap = t.g.turn.active;
    declare(t, attackers);
    t.advance_to(ap, Step::DeclareAttackers);
    for (a, _) in attackers {
        assert!(t.g.is_attacking(*a), "{} attacks", t.obj_now(*a).chars.name);
    }
    stacked(t, n, "attackers were declared");
}

/// In the declare attackers step: `blocks` (of one defending player) are declared, and
/// exactly `n` abilities trigger. They stay on the stack.
pub fn block_n(t: &mut TestGame, blocks: &[(ObjectId, ObjectId)], n: usize) {
    let ap = t.g.turn.active;
    let dp = t.obj_now(blocks[0].0).controller;
    block(t, dp, blocks);
    t.advance_to(ap, Step::DeclareBlockers);
    for (b, _) in blocks {
        assert!(t.g.is_blocking(*b), "{} blocks", t.obj_now(*b).chars.name);
    }
    stacked(t, n, "blockers were declared");
}

/// `p` takes a special action; exactly `n` abilities trigger. They stay on the stack.
pub fn special_n(t: &mut TestGame, p: PlayerId, a: SpecialAction, n: usize) {
    t.g.turn.priority = Some(p);
    t.g.perform_action(p, Action::Special(a))
        .expect("the special action");
    t.g.flush_events();
    stacked(t, n, "a special action was taken");
}

/// P0 casts a new `name` face down for {3} and it resolves: a 2/2 without a name. Exactly
/// `n` abilities trigger when it enters; they resolve.
pub fn face_down(t: &mut TestGame, name: &str, k: K, n: usize) -> ObjectId {
    t.lands(P0, "Wastes", 3);
    let c = t.hand(P0, name);
    cast_card_as(t, P0, c, CastMethod::FaceDown(k), &[], 0);
    t.resolve();
    stacked(t, n, "it entered face down");
    t.resolve_all();
    let id = t.g.current(c);
    assert!(t.on_battlefield(id) && t.obj(id).face_down);
    assert_eq!((t.pt(id), t.obj(id).chars.name.as_str()), ((2, 2), ""));
    id
}

/// `p` turns `id` face up, tapping as many lands as the new `lands`; exactly `n` abilities
/// trigger. They stay on the stack.
pub fn turn_up(t: &mut TestGame, p: PlayerId, id: ObjectId, lands: &[&str], n: usize) {
    for l in lands {
        t.battlefield(p, l);
    }
    let tapped_lands = |t: &TestGame| {
        t.g.permanents()
            .filter(|o| o.controller == p && o.is(CardType::Land) && o.tapped)
            .count()
    };
    let before = tapped_lands(t);
    special_n(t, p, SpecialAction::TurnFaceUp { obj: id }, n);
    assert!(!t.obj(id).face_down && t.on_battlefield(id));
    assert_eq!(tapped_lands(t), before + lands.len(), "the cost was paid");
}

/// Checks that "When this creature is turned face up" triggers neither when `n` enters
/// face up, nor when another permanent is turned face up, nor when it dies face down
/// (revealed, CR 708.9), but once when an effect turns it face up: returns that game (its
/// ability resolved) and the creature.
pub fn only_when_itself_turned_up(n: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    enters(&mut t, P0, n, 0);
    let other = face_down(&mut t, "Scornful Egotist", K::Morph, 0);
    turn_up(&mut t, P0, other, &["Island"], 0);
    let f = face_down(&mut t, n, K::Morph, 0);
    dying(&mut t, f, 0);
    // "Turn target face-down creature an opponent controls face up."
    let mut t = TestGame::new(2);
    let f = face_down(&mut t, n, K::Morph, 0);
    cast_n(&mut t, P1, "Break Open", &[obj(f)], 0);
    t.resolve();
    assert!(!t.obj(f).face_down && t.on_battlefield(f));
    stacked(&mut t, 1, "an effect turned it face up");
    t.resolve_all();
    (t, f)
}

/// `p` pays with four new `land`s to unlock the locked door `half` of `room`; exactly `n`
/// abilities trigger and resolve.
pub fn unlock_n(t: &mut TestGame, p: PlayerId, room: ObjectId, half: usize, land: &str, n: usize) {
    t.lands(p, land, 4);
    let a = SpecialAction::Other {
        name: format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION),
        obj: Some(room),
    };
    special_n(t, p, a, n);
    assert!(mtg_engine::rooms::unlocked(&t.g, room)[half]);
    t.resolve_all();
}

/// Creates two 1/1 white Soldier creature tokens under `p`'s control (Raise the Alarm).
pub fn soldiers(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    let before = all_tokens(t, p);
    cast_resolve(t, p, "Raise the Alarm", &[]);
    let v: Vec<ObjectId> = all_tokens(t, p)
        .into_iter()
        .filter(|x| !before.contains(x))
        .collect();
    assert_eq!(v.len(), 2);
    v
}
