//! Rulings item rulings-oct26-3 — combat: what a change after blocks doesn't undo, losing
//! double strike between the damage steps, and a creature that can't attack alone.

use crate::r_oct26_1_common::e;
use crate::r_oct26_3_common::*;
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::destroy;
use crate::r_s03_common::to_blockers;
use crate::r_s04_common::add_mana;
use crate::r_s06_common::has_kw;
use crate::r_s09_common::{legal_attack, to_combat};
use crate::r_s12_common::attack_target;
use crate::r_s21_common::{blocks_now, legal_blocks};
use crate::r_s25_common::cast_new;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn menace_gained_after_blocks_changes_nothing() {
    cr!("509.1b", "509.1h", "702.111b");
    ruling!(
        "Organic Avulsion Unit",
        "Once an artifact creature you control has been legally blocked by a single creature, giving it menace won't have any impact on that combat. It will remain blocked."
    );
    supported("Organic Avulsion Unit");
    let setup = || {
        let mut t = TestGame::new(2);
        let unit = t.battlefield(P0, "Organic Avulsion Unit");
        let memnite = t.battlefield(P0, "Memnite");
        let wall = t.battlefield(P1, "Wall of Stone");
        add_mana(&mut t, P0, ManaType::C, 2);
        (t, unit, memnite, wall)
    };
    let (mut t, unit, memnite, wall) = setup();
    to_blockers(&mut t, &[(memnite, FOE)], &[(wall, memnite)]);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, unit, 0, &[]).unwrap();
    t.resolve_all();
    assert!(has_kw(&t, memnite, KeywordKind::Menace));
    assert_eq!(blocks_now(&t), vec![(wall, memnite)]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.obj(wall).damage, 1);
    // Before blocks it does: one creature can't block it, two can.
    let (mut t, unit, memnite, wall) = setup();
    attack_with(&mut t, &[(memnite, FOE)]);
    assert!(legal_blocks(&mut t, P1, &[(wall, memnite)]));
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, unit, 0, &[]).unwrap();
    t.resolve_all();
    assert!(!legal_blocks(&mut t, P1, &[(wall, memnite)]));
    let bears = t.battlefield(P1, "Grizzly Bears");
    assert!(legal_blocks(
        &mut t,
        P1,
        &[(wall, memnite), (bears, memnite)]
    ));
}

#[test]
fn a_blocker_that_becomes_an_artifact_keeps_blocking() {
    cr!("509.1b", "509.1h");
    ruling!(
        "Species 8472",
        "Once Species 8472 has been blocked, turning a creature blocking it into an artifact creature won't cause that creature to stop blocking it."
    );
    supported("Species 8472");
    // Liquimetal Coating: "{T}: Target permanent becomes an artifact in addition to its
    // other types until end of turn."
    let setup = || {
        let mut t = TestGame::new(2);
        let species = t.battlefield(P0, "Species 8472");
        let coating = t.battlefield(P0, "Liquimetal Coating");
        let wall = t.battlefield(P1, "Wall of Stone");
        (t, species, coating, wall)
    };
    let (mut t, species, coating, wall) = setup();
    to_blockers(&mut t, &[(species, FOE)], &[(wall, species)]);
    t.activate(P0, coating, 0, &[e(wall)]).unwrap();
    t.resolve_all();
    assert!(t.obj(wall).is(CardType::Artifact) && t.obj(wall).is(CardType::Creature));
    assert_eq!(blocks_now(&t), vec![(wall, species)]);
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.obj(wall).damage, 7);
    // An artifact creature before blocks can't block it.
    let (mut t, species, coating, wall) = setup();
    attack_with(&mut t, &[(species, FOE)]);
    assert!(legal_blocks(&mut t, P1, &[(wall, species)]));
    t.activate(P0, coating, 0, &[e(wall)]).unwrap();
    t.resolve_all();
    assert!(!legal_blocks(&mut t, P1, &[(wall, species)]));
}

#[test]
fn a_creature_that_loses_double_strike_between_the_steps_deals_damage_once() {
    cr!("510.4", "702.4b", "702.4c");
    ruling!(
        "Primary Unimatrix Adjunct",
        "If a creature loses double strike after assigning combat damage in the first-strike combat damage step (perhaps because Primary Unimatrix Adjunct left the battlefield), that creature won't assign combat damage in the normal combat damage step."
    );
    supported("Primary Unimatrix Adjunct");
    for leaves in [true, false] {
        // Memnite, an artifact creature, attacks with Grizzly Bears.
        let mut t = TestGame::new(2);
        let adjunct = t.battlefield(P0, "Primary Unimatrix Adjunct");
        let memnite = t.battlefield(P0, "Memnite");
        let bears = t.battlefield(P0, "Grizzly Bears");
        assert!(has_kw(&t, memnite, KeywordKind::DoubleStrike));
        assert!(!has_kw(&t, bears, KeywordKind::DoubleStrike));
        attack_with(&mut t, &[(memnite, FOE), (bears, FOE)]);
        t.advance_to(P0, Step::FirstStrikeDamage);
        assert_eq!(t.life(P1), 19);
        if leaves {
            destroy(&mut t, adjunct);
            assert!(!has_kw(&t, memnite, KeywordKind::DoubleStrike));
        }
        t.advance_to(P0, Step::EndOfCombat);
        // The Bears deal 2 in the normal step, and Memnite 1 only if it still has double
        // strike.
        assert_eq!(t.life(P1), if leaves { 17 } else { 16 });
    }
    // One that has double strike again as the normal step begins does deal damage in it.
    let mut t = TestGame::new(2);
    let adjunct = t.battlefield(P0, "Primary Unimatrix Adjunct");
    let memnite = t.battlefield(P0, "Memnite");
    attack_with(&mut t, &[(memnite, FOE)]);
    t.advance_to(P0, Step::FirstStrikeDamage);
    destroy(&mut t, adjunct);
    assert!(!has_kw(&t, memnite, KeywordKind::DoubleStrike));
    crate::r_s05_common::enter(&mut t, P0, "Primary Unimatrix Adjunct");
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 18);
    // A blocker too: P1's Darksteel Myr (a 1/2 with a +1/+1 counter) blocks Craw Wurm.
    for leaves in [true, false] {
        let mut t = TestGame::new(2);
        let adjunct = t.battlefield(P1, "Primary Unimatrix Adjunct");
        let blocker = t.battlefield(P1, "Darksteel Myr");
        crate::r_s29_common::put_counters(&mut t, blocker, counters::PLUS1, 1);
        let wurm = t.battlefield(P0, "Craw Wurm");
        to_blockers(&mut t, &[(wurm, FOE)], &[(blocker, wurm)]);
        t.advance_to(P0, Step::FirstStrikeDamage);
        assert_eq!(t.obj(wurm).damage, 1);
        if leaves {
            destroy(&mut t, adjunct);
        }
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.obj(wurm).damage, if leaves { 1 } else { 2 });
    }
}

#[test]
fn pet_sehlat_needs_another_attacker_anywhere() {
    cr!("506.5", "508.1b", "508.1c");
    ruling!(
        "Pet Sehlat",
        "Although Pet Sehlat can't attack alone, other attacking creatures don't have to attack the same player, planeswalker, or battle. For example, Pet Sehlat could attack an opponent and another creature could attack a planeswalker that opponent controls."
    );
    supported("Pet Sehlat");
    let mut t = TestGame::new(3);
    let sehlat = t.battlefield(P0, "Pet Sehlat");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let walker = t.battlefield(P1, "Chandra Nalaar");
    let siege = siege(&mut t, P0, P1);
    to_combat(&mut t, P0);
    assert!(!legal_attack(&mut t, &[(sehlat, FOE)]));
    assert!(!legal_attack(&mut t, &[(sehlat, e(walker))]));
    assert!(legal_attack(&mut t, &[(bears, FOE)]));
    for other in [FOE, e(walker), e(siege), Entity::Player(P2)] {
        assert!(
            legal_attack(&mut t, &[(sehlat, FOE), (bears, other)]),
            "{other:?}"
        );
        assert!(legal_attack(&mut t, &[(sehlat, other), (bears, FOE)]));
    }
    attack_with(&mut t, &[(sehlat, FOE), (bears, e(walker))]);
    assert_eq!(attack_target(&t, sehlat), Some(FOE));
    assert_eq!(attack_target(&t, bears), Some(e(walker)));
}

#[test]
fn pet_sehlat_keeps_attacking_when_the_other_attacker_is_gone() {
    cr!("506.4", "506.5", "508.1c");
    ruling!(
        "Pet Sehlat",
        "Pet Sehlat can be declared as an attacker only if another creature is declared as an attacker at the same time. Once it's attacking, removing the other creature won't cause Pet Sehlat to stop attacking."
    );
    let mut t = TestGame::new(2);
    let sehlat = t.battlefield(P0, "Pet Sehlat");
    // A creature that can't attack is no help.
    let wall = t.battlefield(P0, "Wall of Stone");
    to_combat(&mut t, P0);
    assert!(!legal_attack(&mut t, &[(sehlat, FOE)]));
    assert!(!legal_attack(&mut t, &[(sehlat, FOE), (wall, FOE)]));
    let bears = t.battlefield(P0, "Grizzly Bears");
    attack_with(&mut t, &[(sehlat, FOE), (bears, FOE)]);
    cast_new(&mut t, P1, "Unsummon", &[e(bears)]);
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert_eq!(attack_target(&t, sehlat), Some(FOE));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 16);
}
