//! What a player may choose as a source of damage (CR 609.7a): also an object that an object on
//! the stack, or a delayed triggered ability waiting to trigger, refers to by what its text says
//! of it ("enchanted creature", "return it"), though it's no longer where it was.

use mtg_engine::events::MoveCause;
use mtg_engine::prevention::source_candidates;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0's Aura enters enchanting P1's Hill Giant, which dies in response to its ability.
fn aura_ability_after_its_creature_died(aura: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    if aura == "Cartouche of Knowledge" {
        t.g.objects[giant.0 as usize].base_controller = P0;
        t.g.dirty = true;
        t.g.recompute();
    }
    t.lands(P0, "Island", 3);
    let aura = t.hand(P0, aura);
    t.cast(P0, aura).target(giant).go();
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.g.destroy(giant, None);
    t.settle();
    (t, giant)
}

#[test]
fn an_ability_refers_to_the_creature_it_calls_enchanted() {
    cr!("609.7a", "608.2h");
    let (t, giant) = aura_ability_after_its_creature_died("Waterknot");
    assert!(source_candidates(&t.g).contains(&giant));
    // "When this Aura enters, draw a card" doesn't speak of it.
    let (t, giant) = aura_ability_after_its_creature_died("Cartouche of Knowledge");
    assert!(!source_candidates(&t.g).contains(&giant));
}

/// The card in the graveyard is another object than the creature that died (CR 400.7): an
/// ability refers to it if it does something with it.
#[test]
fn a_dies_ability_refers_to_the_card_it_returns() {
    cr!("609.7a", "400.7");
    for (name, returned) in [("Strangleroot Geist", true), ("Solemn Simulacrum", false)] {
        let mut t = TestGame::new(2);
        let creature = t.battlefield(P0, name);
        t.g.destroy(creature, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let card = t.g.current(creature);
        assert_eq!(source_candidates(&t.g).contains(&card), returned, "{name}");
    }
}

/// "Whenever you cast an instant or sorcery spell with a single target" speaks of the target
/// (Spinerock Tyrant); "whenever you cast an instant or sorcery spell" doesn't (Guttersnipe).
#[test]
fn an_ability_refers_to_the_single_target_of_the_spell_it_triggered_on() {
    cr!("609.7a", "603.3");
    for (name, refers) in [("Spinerock Tyrant", true), ("Guttersnipe", false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        let elves = t.battlefield(P1, "Llanowar Elves");
        t.lands(P0, "Mountain", 1);
        let bolt = t.hand(P0, "Lightning Bolt");
        let bolt = t.cast(P0, bolt).target(elves).go();
        t.settle();
        assert_eq!(t.stack_len(), 2);
        t.g.counter_or_fizzle(bolt, MoveCause::Counter);
        t.g.destroy(elves, None);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        assert_eq!(source_candidates(&t.g).contains(&elves), refers, "{name}");
    }
}

/// "If one or more permanents were sacrificed to activate it" speaks of them (Ashnod the
/// Uncaring), though the ability they were sacrificed for has left the stack.
#[test]
fn an_ability_refers_to_what_was_sacrificed_to_activate_another() {
    cr!("609.7a", "602.2b", "608.2h");
    for ashnod in [true, false] {
        let mut t = TestGame::new(2);
        if ashnod {
            t.battlefield(P0, "Ashnod the Uncaring");
        }
        let seer = t.battlefield(P0, "Viscera Seer");
        let elves = t.battlefield(P0, "Llanowar Elves");
        t.answer_choose(P0, &[Entity::Object(elves)]);
        let scry = t
            .activate(P0, seer, 0, &[])
            .expect("activate")
            .expect("on the stack");
        t.settle();
        assert!(!t.on_battlefield(elves));
        t.g.counter_or_fizzle(scry, MoveCause::Counter);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(ashnod));
        assert_eq!(source_candidates(&t.g).contains(&elves), ashnod);
        // The ability is copied as it last was, countered or not.
        if ashnod {
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(t.stack_len(), 1);
        }
    }
}
