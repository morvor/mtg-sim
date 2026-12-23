//! CR 101.4, 703.4k, 702.22j: the damage the defending player assigns for an attacking
//! creature blocked by a creature with banding is assigned after the attacking player's, so
//! it doesn't count toward lethal damage for the attacking player's tramplers (CR 702.19b;
//! register `banded-attackers-damage-comes-after-the-attacking-players`).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_attacking_player_assigns_before_the_banded_attackers_damage() {
    cr!("702.19b", "702.22j", "703.4k", "101.4");
    interp!("banded-attackers-damage-comes-after-the-attacking-players");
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
    // P0 assigns the Dreadmaw's damage first: 4 to Palace Guard, 2 to P1 (a try at sending
    // all 6 to P1, counting on the Rats' deathtouch damage, isn't legal). P1 then puts the
    // Rats' damage on Palace Guard.
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![0, 6]));
    t.answer(P1, DecisionKind::Damage, Answer::Numbers(vec![1, 0]));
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
    // The Dreadmaw's damage is asked for first, of P0: Palace Guard needs 4, whatever the
    // Rats could deal it.
    assert_eq!(asked[0].0, P0);
    assert_eq!(asked[0].1, dreadmaw);
    assert_eq!(asked[0].2, vec![Entity::Object(guard), Entity::Player(P1)]);
    assert_eq!(asked[0].3, vec![4]);
    // Then the Rats', of P1, among its blockers.
    assert_eq!(asked[1].0, P1);
    assert_eq!(asked[1].1, rats);
    assert_eq!(
        asked[1].2,
        vec![Entity::Object(guard), Entity::Object(hero)]
    );
    assert!(t.life(P1) >= 18, "at most 2 tramples over");
    assert!(!t.on_battlefield(guard));
}

#[test]
fn the_active_player_assigns_a_banded_blockers_damage_first() {
    cr!("702.22k", "703.4k", "101.4");
    // One Palace Guard (1/4, "can block any number of creatures") blocks two Bears; the other
    // blocks Benalish Hero (banding) and Hill Giant, so the active player assigns its damage
    // (702.22k), and does so before the defending player assigns the first Guard's, and that
    // of Craw Wurm, blocked by their own Benalish Hero and a Bear (702.22j).
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Benalish Hero");
    let giant = t.battlefield(P0, "Hill Giant");
    let b1 = t.battlefield(P0, "Grizzly Bears");
    let b2 = t.battlefield(P0, "Grizzly Bears");
    let g1 = t.battlefield(P1, "Palace Guard");
    let g2 = t.battlefield(P1, "Palace Guard");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let theirs = t.battlefield(P1, "Benalish Hero");
    let bear = t.battlefield(P1, "Grizzly Bears");
    let p1 = Entity::Player(P1);
    t.attack(
        &[(hero, p1), (giant, p1), (b1, p1), (b2, p1), (wurm, p1)],
        &[
            (g1, b1),
            (g1, b2),
            (g2, hero),
            (g2, giant),
            (theirs, wurm),
            (bear, wurm),
        ],
    );
    let asked: Vec<(PlayerId, ObjectId)> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::AssignCombatDamage { creature, .. } => Some((p, creature)),
            _ => None,
        })
        .collect();
    assert_eq!(asked, vec![(P0, g2), (P1, wurm), (P1, g1)]);
}
