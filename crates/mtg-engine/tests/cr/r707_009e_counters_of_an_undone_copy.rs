//! CR 707.9e: "If another copy effect is applied to that object after applying the copy effect
//! with that exception, the exception's effect doesn't happen", for the counters a permanent is to
//! enter with. Copy effects are applied before anything else (616.1c), so another one usually
//! comes before those counters are given. Here it applies only once something else has (616.2):
//! Dominion Saboteur ("... If you do, it enters with additional counters on it equal to the same
//! number and kinds of counters the copied permanent has on it.") copies an artifact that isn't a
//! creature, Displaced Dinosaurs makes it one as it enters, and then Essence of the Wild's effect
//! ("Creatures you control enter as a copy of this creature.") applies. Registers
//! `enters-with-if-it-copied-lost-to-a-later-copy-effect` and
//! `changed-counters-of-a-copy-effect-are-lost-with-it`.

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

/// Dominion Saboteur enters under P0's control as a copy of `of`, which has `n` counters of `kind`
/// on it, with `mine` on P0's battlefield; P0 answers `picks` to the choices among effects, and
/// has the permanent become, or enter as, a copy of Hill Giant if what it copied says it may.
fn saboteur(
    of: &str,
    (n, kind): (u32, &str),
    mine: &[&str],
    picks: &[usize],
) -> (TestGame, ObjectId) {
    supported("Dominion Saboteur");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    for c in mine {
        supported(c);
        t.battlefield(P0, c);
    }
    supported(of);
    let copied = t.battlefield(P1, of);
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.obj_mut(copied).counters.insert(kind.into(), n);
    t.g.dirty = true;
    pick_replacements(&mut t, P0, picks);
    for chosen in [copied, giant] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(chosen)]);
    }
    let it = t.enter(P0, "Dominion Saboteur");
    let it = t.g.current(it);
    (t, it)
}

/// What a Saboteur copying `of` enters as, and with how many charge counters, in whatever order
/// its controller applies the effects.
fn charge_counters(of: &str, n: u32, mine: &[&str]) -> BTreeSet<(String, u32)> {
    outcomes(|picks| {
        let (t, it) = saboteur(of, (n, "charge"), mine, picks);
        let entered = (
            t.obj_now(it).chars.name.to_string(),
            t.counters(it, "charge"),
        );
        (t, entered)
    })
}

fn all(name: &str, numbers: &[u32]) -> BTreeSet<(String, u32)> {
    numbers.iter().map(|n| (name.to_string(), *n)).collect()
}

/// A copy of Everflowing Chalice with three charge counters on it, which nothing else gives any.
#[test]
fn a_later_copy_effect_takes_the_counters_away_whatever_others_made_of_them() {
    cr!("707.9e", "616.1c", "616.1f", "616.2");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    interp!("changed-counters-of-a-copy-effect-are-lost-with-it");
    let (chalice, essence) = ("Everflowing Chalice", "Essence of the Wild");
    for (others, entered) in [
        (&[][..], &[3][..]),
        (&["Doubling Season"], &[6]),
        (&["Winding Constrictor"], &[4]),
        // (The one more is doubled too, or isn't.)
        (&["Doubling Season", "Winding Constrictor"], &[7, 8]),
    ] {
        let mut mine = others.to_vec();
        mine.push("Displaced Dinosaurs");
        let found = charge_counters(chalice, 3, &mine);
        assert_eq!(found, all(chalice, entered), "{others:?}");
        mine.push(essence);
        let found = charge_counters(chalice, 3, &mine);
        assert_eq!(found, all(essence, &[0]), "{others:?}");
    }
}

/// Tumble Magnet enters with three charge counters on it, and the one copied has two: those the
/// copy effect gives are lost, and of the Magnet's own there are as many as the other effects
/// would have made of them alone. (None if Displaced Dinosaurs comes before them: an Essence of
/// the Wild has no such ability.)
#[test]
fn counters_that_arent_the_copy_effects_stay_as_others_would_have_made_them() {
    cr!("707.9e", "616.1f", "616.2", "614.12");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    interp!("changed-counters-of-a-copy-effect-are-lost-with-it");
    let essence = "Essence of the Wild";
    for (other, left) in [
        (None, &[0, 3][..]),
        // Doubled, with the two of the copy effect or without, or before there were any others.
        (Some("Doubling Season"), &[0, 3, 6]),
        (Some("Winding Constrictor"), &[0, 3, 4]),
    ] {
        let mine: Vec<&str> = [essence, "Displaced Dinosaurs"]
            .into_iter()
            .chain(other)
            .collect();
        let found = charge_counters("Tumble Magnet", 2, &mine);
        assert_eq!(found, all(essence, left), "{other:?}");
    }
}

/// "As this artifact enters, you may have it become a copy of any creature on the battlefield
/// until end of turn, except it has haste." (Cursed Mirror) is a copy effect applied after the
/// one that made the permanent a Cursed Mirror.
#[test]
fn the_counters_are_lost_to_a_copy_effect_that_lasts_for_the_turn() {
    cr!("707.9e", "616.1c");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    let plus = "+1/+1";
    let (mut t, it) = saboteur("Cursed Mirror", (2, plus), &[], &[]);
    assert_eq!(t.obj_now(it).chars.name, "Hill Giant", "{}", t.dump_log());
    assert_eq!((t.counters(it, plus), t.pt(it)), (0, (3, 3)));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj_now(it).chars.name, "Cursed Mirror");
    assert_eq!(t.counters(it, plus), 0);

    // Left a Cursed Mirror, it has them.
    let mut t = TestGame::new(2);
    let mirror = t.battlefield(P1, "Cursed Mirror");
    t.g.obj_mut(mirror).counters.insert(plus.into(), 2);
    t.g.dirty = true;
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(mirror)]);
    t.answer_yes(P0, false);
    let it = t.enter(P0, "Dominion Saboteur");
    let it = t.g.current(it);
    assert_eq!(t.obj_now(it).chars.name, "Cursed Mirror");
    assert_eq!(t.counters(it, plus), 2);
}

/// The counters that go with the later copy effect are put: with Mystic Reflection ("The next time
/// one or more creatures or planeswalkers enter this turn, they enter as copies of the chosen
/// creature."), the Saboteur that was to enter as an Everflowing Chalice with three charge
/// counters is a Spark Double, which enters as a copy of Hill Giant "except it enters with an
/// additional +1/+1 counter on it if it's a creature".
#[test]
fn the_later_copy_effects_own_counters_are_put() {
    cr!("707.9e", "616.1f", "616.2");
    interp!("enters-with-if-it-copied-lost-to-a-later-copy-effect");
    for c in ["Mystic Reflection", "Spark Double", "Displaced Dinosaurs"] {
        supported(c);
    }
    let found = outcomes(|picks| {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Displaced Dinosaurs");
        let chalice = t.battlefield(P1, "Everflowing Chalice");
        t.g.obj_mut(chalice).counters.insert("charge".into(), 3);
        let giant = t.battlefield(P0, "Hill Giant");
        // (A Spark Double that copied nothing, kept alive by a counter.)
        t.answer_yes(P1, false);
        let spark = t.battlefield(P1, "Spark Double");
        t.g.obj_mut(spark).counters.insert("+1/+1".into(), 1);
        t.g.dirty = true;
        cast_resolve(&mut t, P0, "Mystic Reflection", &[obj(spark)]);
        pick_replacements(&mut t, P0, picks);
        for chosen in [chalice, giant] {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(chosen)]);
        }
        let it = t.enter(P0, "Dominion Saboteur");
        let it = t.g.current(it);
        let name = t.obj_now(it).chars.name.to_string();
        let on_it = ["charge", "+1/+1"].map(|k| t.counters(it, k));
        (t, (name, on_it))
    });
    let expected = [
        ("Hill Giant".to_string(), [0, 1]),
        // (Mystic Reflection's effect first: nothing is chosen for the Spark Double to copy.)
        ("Spark Double".to_string(), [0, 0]),
    ];
    assert_eq!(found, BTreeSet::from(expected));
}

/// An ability the exception gives the copy (CR 707.9a) has it enter with counters only if it has
/// the ability as it enters (614.12): Flesh Duplicate ("... except it has vanishing 3 if that
/// creature doesn't have vanishing") as a copy of a Cursed Mirror that March of the Machines
/// animates, which becomes a copy of Hill Giant.
#[test]
fn an_ability_of_the_earlier_copy_effect_gives_no_counters() {
    cr!("614.12", "616.1c", "702.63a", "707.9a");
    for c in ["Flesh Duplicate", "Cursed Mirror", "March of the Machines"] {
        supported(c);
    }
    for becomes in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "March of the Machines");
        let mirror = t.battlefield(P1, "Cursed Mirror");
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer_choose(P0, &[obj(mirror)]);
        t.answer_yes(P0, becomes);
        t.answer_choose(P0, &[obj(giant)]);
        let it = t.enter(P0, "Flesh Duplicate");
        let it = t.g.current(it);
        let (name, time) = match becomes {
            true => ("Hill Giant", 0),
            false => ("Cursed Mirror", 3),
        };
        assert_eq!(t.obj_now(it).chars.name, name, "{}", t.dump_log());
        assert_eq!(t.counters(it, "time"), time, "{name}");
    }
}
