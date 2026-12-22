//! CR 702.19b with 702.22j: the damage the defending player assigns for an attacking
//! creature blocked by a creature with banding is part of the attacking creatures' damage
//! assignment, so it counts toward lethal damage for the attacking player's tramplers
//! (register `banded-attackers-damage-counts-for-trample`, provisional; the clean-room
//! combat reference's reading 6 counts only damage announced earlier, and the defending
//! player's assignment comes after the attacking player's; work item nversion-combat-3,
//! found in random Two-Headed Giant games).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn deathtouch_damage_the_defending_player_assigns_for_a_banded_attacker_counts_for_trample() {
    cr!("702.19b", "702.22j", "702.2c");
    interp!("banded-attackers-damage-counts-for-trample");
    ruling!(
        "Benalish Hero",
        "If a creature in combat has banding, its controller assigns damage for creatures blocking or blocked by it."
    );
    let mut t = TestGame::new(2);
    // Colossal Dreadmaw: a 6/6 with trample. Typhoid Rats: a 1/1 with deathtouch.
    // Palace Guard (1/4, "can block any number of creatures") blocks both; Benalish Hero
    // (1/1, banding) blocks the Rats too, so P1 assigns the Rats' damage (702.22j).
    let dreadmaw = t.battlefield(P0, "Colossal Dreadmaw");
    let rats = t.battlefield(P0, "Typhoid Rats");
    let guard = t.battlefield(P1, "Palace Guard");
    let hero = t.battlefield(P1, "Benalish Hero");
    // P1 puts the Rats' deathtouch damage on Palace Guard; P0 then assigns all of the
    // Dreadmaw's damage to P1, Palace Guard counting as assigned lethal damage.
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![1, 0]));
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![0, 6]));
    t.attack(
        &[(dreadmaw, Entity::Player(P1)), (rats, Entity::Player(P1))],
        &[(guard, dreadmaw), (guard, rats), (hero, rats)],
    );
    let asked: Vec<(PlayerId, ObjectId, Vec<Entity>, Vec<u32>)> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::AssignCombatDamage {
                creature,
                recipients,
                lethal,
                ..
            } if creature == dreadmaw || creature == rats => {
                Some((p, creature, recipients, lethal))
            }
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 2, "{asked:?}");
    // The Rats' damage is asked for first, of P1, among its blockers.
    assert_eq!(asked[0].0, P1);
    assert_eq!(asked[0].1, rats);
    assert_eq!(
        asked[0].2,
        vec![Entity::Object(guard), Entity::Object(hero)]
    );
    // Then the Dreadmaw's, of P0: Palace Guard needs no more damage before the rest goes
    // to P1.
    assert_eq!(asked[1].0, P0);
    assert_eq!(asked[1].1, dreadmaw);
    assert_eq!(asked[1].2, vec![Entity::Object(guard), Entity::Player(P1)]);
    assert_eq!(asked[1].3, vec![0]);
    assert_eq!(t.life(P1), 14);
    assert!(!t.on_battlefield(guard));
}
