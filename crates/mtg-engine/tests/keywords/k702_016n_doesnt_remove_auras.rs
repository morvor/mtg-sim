//! CR 702.16n: "This effect doesn't remove Auras" (Spectra Ward) keeps the Auras already
//! attached from being put into graveyards by the state-based action, no more: a colored Aura
//! that isn't attached to the creature can't become attached to it (register
//! `doesnt-remove-auras-exempts-only-those-attached`).

use crate::common_k702_011_017::*;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// P0's Spectra Ward attached to `host`.
fn spectra_ward_on(t: &mut TestGame, host: ObjectId) -> ObjectId {
    let ward = t.battlefield(P0, "Spectra Ward");
    assert!(t.g.attach(ward, obj(host)));
    t.settle();
    assert_eq!(t.obj_now(ward).attached_to, Some(obj(host)));
    ward
}

/// Sun Titan returns Holy Strength: the player it enters under the control of chooses a legal
/// object to enchant (303.4f), and the creature with Spectra Ward isn't one. With no other
/// creature the Aura stays in the graveyard (303.4g).
#[test]
fn an_aura_put_onto_the_battlefield_cant_enchant_the_creature() {
    cr!("702.16n", "702.16c", "303.4f", "303.4g");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    assert_supported("Sun Titan");
    assert_supported("Spectra Ward");
    for other_creature in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let titan = t.battlefield(P0, "Sun Titan");
        let already = t.battlefield(P0, "Holy Strength");
        assert!(t.g.attach(already, obj(titan)));
        let ward = spectra_ward_on(&mut t, titan);
        assert_eq!(t.obj_now(already).attached_to, Some(obj(titan)));
        let bears = other_creature.then(|| t.battlefield(P0, "Grizzly Bears"));
        let strength = t.graveyard(P0, "Holy Strength");
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[obj(strength)]);
        attack_with(&mut t, &[(titan, Entity::Player(P1))]);
        t.resolve_all();
        match bears {
            Some(bears) => assert_eq!(t.obj_now(strength).attached_to, Some(obj(bears))),
            None => assert_eq!(t.zone(strength), Zone::Graveyard(P0), "{}", t.dump_log()),
        }
        // The Auras attached to it all along stay.
        assert_eq!(t.obj_now(already).attached_to, Some(obj(titan)));
        assert_eq!(t.obj_now(ward).attached_to, Some(obj(titan)));
    }
}

/// Light-Paws, enchanted by the Spectra Ward P0 just cast, can't have a colored Aura put onto
/// the battlefield attached to it: the card found stays in the library.
#[test]
fn light_paws_with_spectra_ward_finds_no_colored_aura() {
    cr!("702.16n", "303.4i");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    ruling!(
        "Light-Paws, Emperor's Voice",
        "If the Aura card you find can't be attached to Light-Paws for any reason, it stays in your library and does not enter the battlefield."
    );
    assert_supported("Light-Paws, Emperor's Voice");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let paws = t.battlefield(P0, "Light-Paws, Emperor's Voice");
    let strength = t.library_top(P0, "Holy Strength");
    t.lands(P0, "Plains", 5);
    let ward = t.hand(P0, "Spectra Ward");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(strength)]);
    t.cast(P0, ward).target(paws).go();
    t.resolve_all();
    assert_eq!(t.obj_now(ward).attached_to, Some(obj(paws)));
    assert_eq!(t.zone(strength), Zone::Library(P0), "{}", t.dump_log());
}

/// Aura Graft can't move a colored Aura to it either.
#[test]
fn aura_graft_cant_move_an_aura_to_the_creature() {
    cr!("702.16n", "701.3b", "303.4j");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    ruling!(
        "Aura Graft",
        "If there is no legal place to move the enchantment, then it doesn’t move but you still control it."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    spectra_ward_on(&mut t, bears);
    let giant = t.battlefield(P1, "Hill Giant");
    let strength = t.battlefield(P1, "Holy Strength");
    assert!(t.g.attach(strength, obj(giant)));
    t.lands(P0, "Island", 2);
    let graft = t.hand(P0, "Aura Graft");
    t.cast(P0, graft).target(strength).go();
    t.resolve_all();
    assert_eq!(t.obj_now(strength).controller, P0);
    assert_eq!(t.obj_now(strength).attached_to, Some(obj(giant)));
}

/// Auras that enter together with Spectra Ward (Retether) are attached to a creature that
/// doesn't have the protection yet, and once they are the effect doesn't remove them. White
/// Ward's "doesn't remove this Aura" says nothing of the others: Holy Strength goes.
#[test]
fn auras_that_enter_together_with_the_one_granting_the_protection() {
    cr!("702.16n", "303.4f", "704.5m");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    ruling!(
        "Retether",
        "All the Auras return to the battlefield simultaneously"
    );
    assert_supported("White Ward");
    for (ward, stays) in [("Spectra Ward", true), ("White Ward", false)] {
        for ward_first in [true, false] {
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::PrecombatMain);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let names = if ward_first {
                [ward, "Holy Strength"]
            } else {
                ["Holy Strength", ward]
            };
            for n in names {
                t.graveyard(P0, n);
            }
            t.lands(P0, "Plains", 4);
            let retether = t.hand(P0, "Retether");
            t.cast(P0, retether).go();
            t.resolve_all();
            let on = t.named_on_battlefield(ward);
            assert_eq!(on.len(), 1, "{ward}");
            assert_eq!(t.obj_now(on[0]).attached_to, Some(obj(bears)));
            assert_eq!(t.in_graveyard(P0, "Holy Strength"), !stays, "{ward}");
        }
    }
}

/// "This effect doesn't remove this Aura": the same limits for the Aura itself, which can move
/// to a creature that doesn't have its protection, and a second one with the same words, which
/// can't join the first.
#[test]
fn a_ward_that_doesnt_remove_itself() {
    cr!("702.16n", "702.16c", "701.3a");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    for ward in ["White Ward", "Tattoo Ward"] {
        assert_supported(ward);
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let first = t.battlefield(P0, ward);
        assert!(t.g.attach(first, obj(bears)));
        t.settle();
        assert_eq!(t.obj_now(first).attached_to, Some(obj(bears)), "{ward}");
        let second = t.battlefield(P0, ward);
        assert!(!t.g.attach(second, obj(bears)), "{ward}");
        assert!(t.g.attach(second, obj(giant)), "{ward}");
        // Nor can the first join the second.
        assert!(!t.g.attach(first, obj(giant)), "{ward}");
        t.settle();
        assert_eq!(t.obj_now(first).attached_to, Some(obj(bears)), "{ward}");
        assert_eq!(t.obj_now(second).attached_to, Some(obj(giant)), "{ward}");
    }
}

/// Bruna, Light of Alabaster ("you may attach to it any number of Auras on the battlefield and
/// you may put onto the battlefield attached to it any number of Aura cards that could enchant it
/// from your graveyard and/or hand") takes Spectra Ward together with a white Aura, both judged
/// before either is attached. While it has the Ward, no other white Aura can join it.
#[test]
fn bruna_takes_the_ward_with_another_aura_but_none_after_it() {
    cr!("702.16n", "702.16c", "701.3b", "303.4j");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    ruling!(
        "Bruna, Light of Alabaster",
        "Only Auras that could legally enchant Bruna may be attached to it, whether they're being moved from other permanents or being put onto the battlefield."
    );
    assert_supported("Bruna, Light of Alabaster");
    for has_ward in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bruna = t.battlefield(P0, "Bruna, Light of Alabaster");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let ward = spectra_ward_on(&mut t, if has_ward { bruna } else { bears });
        let giant = t.battlefield(P0, "Hill Giant");
        let strength = t.battlefield(P0, "Holy Strength");
        assert!(t.g.attach(strength, obj(giant)));
        t.settle();
        let in_hand = t.hand(P0, "Holy Strength");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(ward), obj(strength)]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(in_hand)]);
        attack_with(&mut t, &[(bruna, Entity::Player(P1))]);
        t.resolve_all();
        assert_eq!(t.obj_now(ward).attached_to, Some(obj(bruna)));
        let host = if has_ward { giant } else { bruna };
        assert_eq!(t.obj_now(strength).attached_to, Some(obj(host)));
        // The Ward is on Bruna by the time cards would enter attached to it.
        assert_eq!(t.zone(in_hand), Zone::Hand(P0), "{}", t.dump_log());
    }
}

/// Spectra Ward moved by Aura Graft to a creature that has a white Aura doesn't remove it: the
/// Aura is attached already as the protection starts. So is Benevolent Blessing's ("Auras and
/// Equipment you control that are already attached to it"), which was on the battlefield before
/// the other Aura but is attached to its creature only now; White Ward spares itself alone.
#[test]
fn a_ward_moved_to_a_creature_leaves_its_auras_there() {
    cr!("702.16n", "702.16p", "702.16c", "701.3c");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    for (ward, stays) in [
        ("Spectra Ward", true),
        ("Benevolent Blessing", true),
        ("White Ward", false),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P1, "Grizzly Bears");
        if ward == "Benevolent Blessing" {
            let white = Color::ALL.iter().position(|c| *c == Color::White).unwrap();
            t.answer(P1, DecisionKind::Option, Answer::Index(white));
        }
        // P1's only creature.
        let first = t.enter(P1, ward);
        t.settle();
        assert_eq!(t.obj_now(first).attached_to, Some(obj(bears)), "{ward}");
        let giant = t.battlefield(P0, "Hill Giant");
        let strength = t.battlefield(P0, "Holy Strength");
        assert!(t.g.attach(strength, obj(giant)));
        t.lands(P0, "Island", 2);
        let graft = t.hand(P0, "Aura Graft");
        t.cast(P0, graft).target(first).go();
        t.resolve_all();
        assert_eq!(t.obj_now(first).attached_to, Some(obj(giant)), "{ward}");
        assert!(t.g.protected_from(giant, strength), "{ward}");
        assert_eq!(
            t.obj_now(strength).attached_to == Some(obj(giant)),
            stays,
            "{ward}: {}",
            t.dump_log()
        );
        assert_eq!(t.in_graveyard(P0, "Holy Strength"), !stays, "{ward}");
    }
}

/// The creature phases out and in again with its Auras (702.26g): they're attached to it all
/// along, so the effect doesn't remove them.
#[test]
fn auras_that_phase_in_with_the_creature_stay_on_it() {
    cr!("702.16n", "702.26d", "702.26g");
    interp!("doesnt-remove-auras-exempts-only-those-attached");
    // Teferi's Protection: "All permanents you control phase out."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let strength = t.battlefield(P0, "Holy Strength");
    assert!(t.g.attach(strength, obj(bears)));
    let ward = spectra_ward_on(&mut t, bears);
    t.lands(P0, "Plains", 3);
    let protection = t.hand(P0, "Teferi's Protection");
    t.cast(P0, protection).go();
    t.resolve_all();
    let phased_out = |t: &TestGame, id| t.obj_now(id).phased_out;
    assert!([bears, strength, ward].iter().all(|x| phased_out(&t, *x)));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    for aura in [strength, ward] {
        assert!(!phased_out(&t, aura) && t.on_battlefield(aura));
        assert_eq!(t.obj_now(aura).attached_to, Some(obj(bears)));
    }
    assert_eq!(t.pt(bears), (5, 6));
}
