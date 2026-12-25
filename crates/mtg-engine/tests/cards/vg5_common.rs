//! Helpers for the `vg5_*` structure-coverage tests (item `verified-gap-5`: spell, static,
//! activated and mana structures that alone keep round-trip cards from being verified).
//! Tables of cases as in `vg3_common`: each case names a real card and is a small test of
//! its own, with a decoy wherever a filter, restriction, condition or choice could be wrong.

#![allow(dead_code)]

use super::structure_activated_2::act;
pub use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Recomputes characteristics, and checks that `id` hasn't left the battlefield if it was
/// there: a creature that died shows its card's own power, toughness and keywords in the
/// graveyard, and "it's unaffected" would hold for it whatever had happened.
#[track_caller]
fn still_there(t: &mut TestGame, id: ObjectId) {
    t.g.recompute();
    let o = t.g.obj(id);
    assert!(
        o.zone != Zone::Battlefield || t.on_battlefield(id),
        "{} left the battlefield",
        o.chars.name
    );
}

/// Power and toughness after recomputing characteristics.
#[track_caller]
pub fn pt(t: &mut TestGame, id: ObjectId) -> (i32, i32) {
    still_there(t, id);
    t.pt(id)
}

/// Whether `id` has the keyword `k` after recomputing characteristics.
#[track_caller]
pub fn kw(t: &mut TestGame, id: ObjectId, k: KeywordKind) -> bool {
    still_there(t, id);
    t.obj_now(id).has_keyword(k)
}

/// Whether `id` is tapped.
#[track_caller]
pub fn tapped(t: &TestGame, id: ObjectId) -> bool {
    let o = t.g.obj(id);
    assert!(
        o.zone != Zone::Battlefield || t.on_battlefield(id),
        "{} left the battlefield",
        o.chars.name
    );
    t.obj_now(id).tapped
}

/// Whether `id` has the card type `ty` after recomputing characteristics.
pub fn is_a(t: &mut TestGame, id: ObjectId, ty: CardType) -> bool {
    t.g.recompute();
    t.obj_now(id).is(ty)
}

/// Puts `name` (an Equipment or Aura) onto P0's battlefield attached to `to`.
pub fn on(t: &mut TestGame, name: &str, to: ObjectId) -> ObjectId {
    let e = t.battlefield(P0, name);
    assert!(t.g.attach(e, obj(to)), "{name} can be attached");
    t.g.recompute();
    e
}

/// The targets offered by P0's most recent target choice.
pub fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

/// Asserts that P0's most recent target choice offered every one of `yes` and none of `no`.
pub fn offers(t: &TestGame, yes: &[Entity], no: &[Entity]) {
    let o = offered(t);
    for e in yes {
        assert!(o.contains(e), "{e:?} is a legal target");
    }
    for e in no {
        assert!(!o.contains(e), "{e:?} isn't a legal target");
    }
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds) choosing `modes`, one
/// target per slot, and resolves the stack.
pub fn cast_modes(t: &mut TestGame, name: &str, modes: &[usize], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).modes(modes).go();
    // How many modes the card lets its caster choose, for the wordings without a condition.
    let texts: Vec<String> = (mtg_data::cards().by_name(name).expect("a card").faces())
        .into_iter()
        .filter_map(|f| f.oracle_text)
        .collect();
    for (words, range) in [
        ("Choose one —", (1, 1)),
        ("Choose two —", (2, 2)),
        ("Choose one or both —", (1, 2)),
    ] {
        if (texts.iter()).any(|x| x.lines().any(|l| l == words) && !x.contains("Entwine")) {
            // (No more than there are modes that can be chosen.)
            let can = modes_offered(t);
            let most = u32::min(range.1, can.len() as u32);
            assert_eq!(
                mode_range(t),
                (range.0, most),
                "{words} of the modes {can:?}"
            );
        }
    }
    t.resolve_all();
}

/// The fewest and most modes of the most recent choice of modes.
pub fn mode_range(t: &TestGame) -> (u32, u32) {
    (t.offered().into_iter().rev())
        .find_map(|(_, d)| match d {
            Decision::ChooseModes { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no choice of modes")
}

/// The modes that could be chosen in the most recent choice of modes.
pub fn modes_offered(t: &TestGame) -> Vec<usize> {
    (t.offered().into_iter().rev())
        .find_map(|(_, d)| match d {
            Decision::ChooseModes { available, .. } => Some(available),
            _ => None,
        })
        .expect("no choice of modes")
}

/// Whether P0 was offered to pay an optional cost (a kicker, entwine) of a spell: only one
/// that can be paid with the rest of its cost is.
pub fn extra_cost_offered(t: &TestGame) -> bool {
    (t.asked().iter()).any(|(p, d)| *p == P0 && matches!(d, Decision::OptionalCost { .. }))
}

/// The fewest and most objects of the most recent choice of objects that aren't targets.
pub fn choice_range(t: &TestGame) -> (u32, u32) {
    (t.asked().into_iter().rev())
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no choice of objects")
}

/// Casts `name` with X = `x` (paid with `x` extra Wastes), one target per slot, and
/// resolves the stack.
pub fn cast_x(t: &mut TestGame, name: &str, x: i64, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).x(x).go();
    t.resolve_all();
}

/// P0 declares `attackers` attacking P1; stops in the declare attackers step with its
/// triggers resolved.
pub fn declared(t: &mut TestGame, attackers: &[ObjectId]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    t.advance_to(P0, Step::DeclareAttackers);
    t.resolve_all();
}

/// Moves to the next turn's upkeep: every "until end of turn" effect has ended.
pub fn after_turn(t: &mut TestGame) {
    next_turn(t);
    t.g.recompute();
}

/// Checks that every creature on the battlefield but `id` has exactly the power, toughness
/// and abilities of its own card: what changes `id` ("this creature gets ...") changes no
/// other. `id`'s controller controls at least one of them.
#[track_caller]
pub fn alone(t: &mut TestGame, id: ObjectId) {
    still_there(t, id);
    let id = t.g.current(id);
    let me = t.obj_now(id).controller;
    let others: Vec<_> =
        t.g.battlefield
            .iter()
            .map(|o| t.g.obj(*o))
            .filter(|o| o.id != id && o.is_creature())
            .collect();
    assert!(
        others.iter().any(|o| o.controller == me),
        "no other creature of its controller's"
    );
    for o in others {
        // (Each text once: some keywords stand for abilities that repeat theirs. A land's
        // mana ability from its type isn't on the card.)
        let of = |c: &Characteristics| {
            let a: std::collections::BTreeSet<_> = c
                .abilities
                .iter()
                .map(|a| a.text.to_string())
                .filter(|a| !(o.is(CardType::Land) && a.starts_with("{T}: Add")))
                .collect();
            (c.power, c.toughness, a)
        };
        assert_eq!(
            of(&o.chars),
            of(&o.copiable),
            "{} is unaffected",
            o.chars.name
        );
    }
}

/// Checks that what has resolved this turn doesn't affect `v`, a Vehicle that wasn't a
/// creature then (CR 611.2c): crewed now, on a copy of the game, it has the power and
/// toughness printed on it.
#[track_caller]
pub fn crewed_later(t: &mut TestGame, v: ObjectId) {
    let (now, printed) = trial(t, |t| {
        let p = t.obj_now(v).controller;
        let pilot = t.battlefield(p, "Craw Wurm");
        t.answer_choose(p, &[obj(pilot)]);
        act(t, p, v, "crew", &[]).unwrap();
        t.resolve_all();
        t.g.recompute();
        let o = t.obj_now(v);
        assert!(o.is_creature(), "crewed");
        let pt = |c: &Characteristics| (c.power, c.toughness);
        (pt(&o.chars), pt(&o.copiable))
    });
    assert_eq!(now, printed, "it wasn't a creature");
}

/// Runs `f` on a copy of the game with no answers queued, then puts the game, the queued
/// answers and the log of decisions back as they were.
pub fn trial<R>(t: &mut TestGame, f: impl FnOnce(&mut TestGame) -> R) -> R {
    let g = t.g.clone();
    let (queues, asked) = {
        let s = t.script.lock().unwrap();
        (s.queues.clone(), s.asked.clone())
    };
    t.clear_answers();
    let r = f(t);
    t.g = g;
    let mut s = t.script.lock().unwrap();
    s.queues = queues;
    s.asked = asked;
    r
}

/// Checks that `id` has the keywords `ks` and what each does, on a copy of the game of its
/// own: its controller attacks an opponent with it, untapped and undamaged, in the turn
/// under way (made theirs), unblocked or blocked by a creature put there for it; or it's
/// blocking, being targeted or being destroyed.
#[track_caller]
pub fn works(t: &mut TestGame, id: ObjectId, ks: &[KeywordKind]) {
    let id = t.g.current(id);
    for k in ks {
        assert!(kw(t, id, *k), "{k:?}");
        trial(t, |t| keyword_works(t, id, *k));
    }
}

/// Whether `p` could target `id` with a Shock.
fn targetable(t: &mut TestGame, p: PlayerId, id: ObjectId) -> bool {
    trial(t, |t| {
        t.set_step(p, Step::PrecombatMain);
        cast_resolve(t, p, "Shock", &[pl(p)]);
        target_choices(t, p).last().unwrap().contains(&obj(id))
    })
}

#[track_caller]
fn keyword_works(t: &mut TestGame, id: ObjectId, k: KeywordKind) {
    use KeywordKind as K;
    let me = t.obj_now(id).controller;
    let foe = if me == P0 { P1 } else { P0 };
    t.g.combat = None;
    t.set_step(me, Step::PrecombatMain);
    let o = &mut t.g.objects[id.0 as usize];
    (o.tapped, o.summoning_sick, o.damage) = (false, k == K::Haste, 0);
    t.g.dirty = true;
    t.g.recompute();
    let (mine, theirs) = (t.life(me), t.life(foe));
    match k {
        K::Reach => {
            let air = t.battlefield(foe, "Air Elemental");
            t.set_step(foe, Step::PrecombatMain);
            declare(t, &[(air, pl(me))]);
            t.advance_to(foe, Step::DeclareAttackers);
            assert!(t.g.is_attacking(air) && t.g.can_block(id, air), "reach");
            return;
        }
        K::Indestructible => {
            kill(t, id);
            assert!(t.on_battlefield(id), "indestructible");
            return;
        }
        K::Shroud | K::Hexproof => {
            assert!(!targetable(t, foe, id), "{k:?}: not by an opponent");
            assert_eq!(targetable(t, me, id), k == K::Hexproof, "{k:?}");
            return;
        }
        _ => {}
    }
    declare(t, &[(id, pl(foe))]);
    t.advance_to(me, Step::DeclareAttackers);
    assert!(t.g.is_attacking(id), "{k:?}: it attacks");
    let power = pt(t, id).0;
    assert!(power > 0, "{k:?}: it deals damage");
    // `n` of `foe`'s `name`, which can block a flyer, block it (two at least if it has
    // menace); returns them.
    let blocked_by = |t: &mut TestGame, name: &str, n: usize| {
        let n = if kw(t, id, K::Menace) { n.max(2) } else { n };
        let b: Vec<_> = (0..n).map(|_| t.battlefield(foe, name)).collect();
        block(t, foe, &b.iter().map(|b| (*b, id)).collect::<Vec<_>>());
        t.advance_to(me, Step::DeclareBlockers);
        b
    };
    match k {
        K::Flying => {
            let ground = t.battlefield(foe, "Craw Wurm");
            let air = t.battlefield(foe, "Air Elemental");
            assert!(
                !t.g.can_block(ground, id),
                "not by a creature without flying"
            );
            assert!(t.g.can_block(air, id), "by a creature with flying");
        }
        K::Horsemanship => {
            let foot = t.battlefield(foe, "Craw Wurm");
            let rider = t.battlefield(foe, "Shu Cavalry");
            assert!(!t.g.can_block(foot, id), "not by one without horsemanship");
            assert!(t.g.can_block(rider, id), "by one with horsemanship");
        }
        K::Trample => {
            let b = blocked_by(t, "Birds of Paradise", 1);
            assert!(b.iter().all(|b| t.g.is_blocking(*b)), "it's blocked");
            let lethal: i32 = b.iter().map(|b| pt(t, *b).1).sum();
            assert!(lethal < power, "there is excess damage");
            t.advance_to(me, Step::EndOfCombat);
            assert_eq!(t.life(foe), theirs - (power - lethal), "trample");
        }
        K::Deathtouch => {
            let b = blocked_by(t, "Wall of Denial", 1);
            assert!(b.iter().all(|b| t.g.is_blocking(*b)), "it's blocked");
            assert!(power < pt(t, b[0]).1, "not lethal damage");
            t.advance_to(me, Step::EndOfCombat);
            assert!(b.iter().any(|b| !t.on_battlefield(*b)), "deathtouch");
        }
        K::FirstStrike => {
            let b = blocked_by(t, "Suntail Hawk", 1);
            assert!(b.iter().all(|b| t.g.is_blocking(*b)), "it's blocked");
            t.advance_to(me, Step::EndOfCombat);
            assert!(!t.on_battlefield(b[0]) && t.on_battlefield(id));
            assert_eq!(damage(t, id), 0, "first strike: no damage in return");
        }
        K::Menace => {
            trial(t, |t| {
                let b = t.battlefield(foe, "Air Elemental");
                block(t, foe, &[(b, id)]);
                t.advance_to(me, Step::EndOfCombat);
                assert_eq!(t.life(foe), theirs - power, "menace: not by one creature");
            });
            let b = blocked_by(t, "Air Elemental", 2);
            assert!(b.iter().all(|b| t.g.is_blocking(*b)), "by two creatures");
        }
        K::Vigilance | K::Haste | K::Lifelink | K::DoubleStrike => {
            let taps = !kw(t, id, K::Vigilance);
            assert_eq!(tapped(t, id), taps, "{k:?}: attacking taps it");
            t.advance_to(me, Step::EndOfCombat);
            let times = if k == K::DoubleStrike { 2 } else { 1 };
            assert_eq!(t.life(foe), theirs - times * power, "{k:?}: unblocked");
            if k == K::Lifelink {
                assert_eq!(t.life(me), mine + power, "lifelink");
            }
        }
        k => panic!("no check of what {k:?} does"),
    }
}
