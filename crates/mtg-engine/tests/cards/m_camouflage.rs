//! Camouflage (compiled: `GameRule::BlockersByRandomPiles` for this turn).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn blockers_go_into_piles_assigned_at_random() {
    cr!("509.1", "700.3");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Gray Ogre");
    t.battlefield(P1, "Wall of Stone");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(a, Entity::Player(P1)), (b, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.lands(P0, "Forest", 1);
    let c = t.hand(P0, "Camouflage");
    t.cast(P0, c).go();
    t.resolve_all();
    // The Wall goes into pile 1; the blockers P1 tries to declare are ignored.
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.advance_to(P0, Step::EndOfCombat);
    // Exactly one attacker was blocked by the Wall.
    assert_eq!(t.life(P1), 20 - 2);
}

#[test]
fn the_rule_lasts_only_this_turn() {
    cr!("509.1", "611.2a");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let wall = t.battlefield(P1, "Wall of Stone");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(a, Entity::Player(P1))]),
    );
    t.advance_to(P0, Step::DeclareAttackers);
    t.lands(P0, "Forest", 1);
    let c = t.hand(P0, "Camouflage");
    t.cast(P0, c).go();
    t.resolve_all();
    // No creature goes into a pile: the Bears aren't blocked.
    t.answer(P1, DecisionKind::Option, Answer::Index(0));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 18);
    // Next turn P1 declares blockers as usual.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(a, Entity::Player(P1))], &[(wall, a)]);
    assert_eq!(t.life(P1), 18);
    assert_eq!(t.obj_now(wall).damage, 2);
}

/// P0 attacks as `decl` declares and casts Camouflage in its declare attackers step.
fn camouflage_after(t: &mut TestGame, decl: Vec<(ObjectId, Entity)>) {
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(decl));
    t.advance_to(P0, Step::DeclareAttackers);
    t.lands(P0, "Forest", 1);
    let c = t.hand(P0, "Camouflage");
    t.cast(P0, c).go();
    t.resolve_all();
}

#[test]
fn a_creature_that_can_block_more_creatures_goes_into_more_piles() {
    cr!("509.1", "509.1a");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Gray Ogre");
    // "This creature can block any number of creatures."
    t.battlefield(P1, "Palace Guard");
    camouflage_after(
        &mut t,
        vec![(a, Entity::Player(P1)), (b, Entity::Player(P1))],
    );
    // The Guard goes into both piles: it blocks both attackers, whichever pile each gets.
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.answer(P1, DecisionKind::Option, Answer::Index(2));
    t.advance_to(P0, Step::DeclareBlockers);
    let c = t.g.combat.as_ref().unwrap();
    let mut blocked: Vec<ObjectId> = c
        .blockers
        .iter()
        .flat_map(|bl| bl.blocking.clone())
        .collect();
    blocked.sort();
    let mut both = vec![a, b];
    both.sort();
    assert_eq!(blocked, both);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn a_creature_in_a_pile_that_cant_block_its_attacker_doesnt_block() {
    cr!("509.1", "702.9b");
    let mut t = TestGame::new(2);
    let drake = t.battlefield(P0, "Wind Drake");
    t.battlefield(P1, "Wall of Stone");
    camouflage_after(&mut t, vec![(drake, Entity::Player(P1))]);
    // The Wall's pile is the flying Drake's.
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn each_defending_player_makes_piles_for_the_creatures_attacking_them() {
    cr!("509.1", "802.1");
    let mut t = TestGame::new(3);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Gray Ogre");
    let wall = t.battlefield(P1, "Wall of Stone");
    camouflage_after(
        &mut t,
        vec![(a, Entity::Player(P1)), (b, Entity::Player(P2))],
    );
    // P1 is the defending player only for the Bears: one pile, which the Wall goes into.
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.advance_to(P0, Step::DeclareBlockers);
    let asked_p1: Vec<Vec<String>> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            mtg_engine::decision::Decision::ChooseOption { options, .. } if p == P1 => {
                Some(options)
            }
            _ => None,
        })
        .collect();
    assert_eq!(asked_p1.last().map(|o| o.len()), Some(2), "{asked_p1:?}");
    assert_eq!(t.g.combat.as_ref().unwrap().blocking(wall), vec![a]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.life(P2), 18);
}

#[test]
fn a_lone_creature_in_the_pile_of_an_attacker_with_menace_blocks_it() {
    cr!("509.1");
    interp!("camouflage-piles-judged-creature-by-creature");
    let mut t = TestGame::new(2);
    // "Menace (This creature can't be blocked except by two or more creatures.)"
    let brute = t.battlefield(P0, "Boggart Brute");
    let wall = t.battlefield(P1, "Wall of Stone");
    camouflage_after(&mut t, vec![(brute, Entity::Player(P1))]);
    t.answer(P1, DecisionKind::Option, Answer::Index(1));
    t.advance_to(P0, Step::DeclareBlockers);
    assert_eq!(t.g.combat.as_ref().unwrap().blocking(wall), vec![brute]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
}
