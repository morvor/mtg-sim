//! CR 702.22j with trample (702.19b): the defending player who assigns a blocked trampler's
//! damage because a creature with banding blocks it may assign the excess to what it
//! attacks (register `banding-assigner-may-trample-over`, provisional; the clean-room
//! combat reference's reading 7 keeps it among the blockers; work item nversion-combat-2).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_defending_player_may_assign_a_tramplers_excess_to_themselves_under_banding() {
    cr!("702.22j", "702.19b");
    interp!("banding-assigner-may-trample-over");
    let mut t = TestGame::new(2);
    // Ghor-Clan Rampager: a 4/4 with trample. Benalish Hero: a 1/1 with banding.
    let rampager = t.battlefield(P0, "Ghor-Clan Rampager");
    let hero = t.battlefield(P1, "Benalish Hero");
    // P1 assigns the Rampager's damage: 1 to the Hero (lethal), 3 to themselves.
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![1, 3]));
    t.attack(&[(rampager, Entity::Player(P1))], &[(hero, rampager)]);
    let offered = t.asked().into_iter().find_map(|(p, d)| match d {
        Decision::AssignCombatDamage {
            creature,
            recipients,
            ..
        } if creature == rampager => Some((p, recipients)),
        _ => None,
    });
    assert_eq!(
        offered,
        Some((P1, vec![Entity::Object(hero), Entity::Player(P1)]))
    );
    assert_eq!(t.life(P1), 17);
}
