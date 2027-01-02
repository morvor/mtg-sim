//! CR 700.13: what "you've committed a crime this turn" counts. Omenport Vigilante ("has
//! double strike as long as you've committed a crime this turn") shows it for each player:
//! only what that player cast, activated or put on the stack this turn, whatever becomes of
//! it, and neither a copy nor a spell whose casting was reversed.

use crate::r700_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// A game with an Omenport Vigilante for each player, and cards to draw.
fn vigilantes() -> (TestGame, [ObjectId; 2]) {
    supported("Omenport Vigilante");
    let mut t = TestGame::new(2);
    for p in [P0, P1] {
        for _ in 0..10 {
            t.library_top(p, "Forest");
        }
    }
    let v = [P0, P1].map(|p| t.battlefield(p, "Omenport Vigilante"));
    (t, v)
}

/// Which of the two players have committed a crime this turn.
fn committed(t: &mut TestGame, v: [ObjectId; 2]) -> [bool; 2] {
    t.settle();
    v.map(|id| t.obj_now(id).has_keyword(KeywordKind::DoubleStrike))
}

#[test]
fn a_copy_and_a_reversed_spell_are_no_crimes() {
    cr!("700.13", "707.10", "734.1");
    supported("Twincast");
    let (mut t, v) = vigilantes();
    let own = t.battlefield(P0, "Hill Giant");
    // No mana to pay for it: casting Shock on P1 is reversed.
    let shock = t.hand(P0, "Shock");
    assert!(t.cast(P0, shock).target(P1).try_go().is_err());
    t.clear_answers();
    assert_eq!(committed(&mut t, v), [false, false], "reversed");
    // Shock on P0's own creature, and a copy of it aimed at P1: the copy isn't cast.
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Island", 2);
    let shock = t.cast(P0, shock).target(own).go();
    let twincast = t.hand(P0, "Twincast");
    t.cast(P0, twincast).target(shock).go();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    t.resolve();
    assert_eq!(committed(&mut t, v), [false, false], "the copy is made");
    t.resolve();
    assert_eq!(t.life(P1), 18, "the copy was aimed at P1");
    assert_eq!(committed(&mut t, v), [false, false], "the copy resolved");
}

#[test]
fn a_crime_counts_until_the_turn_ends_even_if_its_spell_was_countered() {
    cr!("700.13");
    ruling!(
        "Omenport Vigilante",
        "constituted a crime doesn't have to have resolved yet or at all"
    );
    let (mut t, v) = vigilantes();
    let theirs = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Plains", 2);
    let pacifism = t.hand(P0, "Pacifism");
    let pacifism = t.cast(P0, pacifism).target(theirs).go();
    assert_eq!(committed(&mut t, v), [true, false], "on the stack");
    t.g.counter(pacifism, None);
    assert!(t.in_graveyard(P0, "Pacifism"));
    assert_eq!(committed(&mut t, v), [true, false], "countered");
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(committed(&mut t, v), [false, false], "the next turn");
    // In the other player's turn.
    t.lands(P0, "Mountain", 1);
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(P1).go();
    t.resolve_all();
    assert_eq!(committed(&mut t, v), [true, false], "in P1's turn");
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(committed(&mut t, v), [false, false], "the turn after");
}

#[test]
fn a_graveyard_a_trigger_and_an_activated_ability() {
    cr!("700.13");
    supported("Cremate");
    supported("Flametongue Kavu");
    supported("Prodigal Sorcerer");
    let (mut t, v) = vigilantes();
    let giant = t.battlefield(P0, "Hill Giant");
    // A card in one's own graveyard, then one in an opponent's.
    let own = t.graveyard(P0, "Grizzly Bears");
    let theirs = t.graveyard(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 2);
    for (card, crime) in [(own, false), (theirs, true)] {
        let cremate = t.hand(P0, "Cremate");
        t.cast(P0, cremate).target(card).go();
        assert_eq!(committed(&mut t, v), [crime, false]);
        t.resolve_all();
    }
    // A creature spell has no target; the ability it puts on the stack does.
    t.advance_to(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 4);
    let kavu = t.hand(P1, "Flametongue Kavu");
    t.cast(P1, kavu).go();
    assert_eq!(committed(&mut t, v), [false, false], "the spell");
    t.answer_targets(P1, &[Entity::Object(giant)]);
    t.resolve();
    assert_eq!(committed(&mut t, v), [false, true], "its ability");
    t.resolve_all();
    // An activated ability, at oneself and at the opponent.
    t.advance_to(P0, Step::PrecombatMain);
    for (target, crime) in [(P0, false), (P1, true)] {
        let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
        t.activate(P0, sorcerer, 0, &[Entity::Player(target)])
            .unwrap();
        assert_eq!(committed(&mut t, v), [crime, false]);
        t.resolve_all();
    }
}
