//! Phyrexian Unlife (compiled; was hand-written): at 0 or less life,
//! damage is dealt to its controller as though its source had infect (CR 120.3b).

use mtg_engine::testing::*;
use mtg_engine::*;

fn bolt_p0(t: &mut TestGame) {
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.cast(P1, bolt).target(P0).go();
    t.resolve();
}

#[test]
fn damage_from_positive_life_is_dealt_normally_then_as_infect() {
    cr!("120.3a", "120.3b", "104.3b");
    ruling!(
        "Phyrexian Unlife",
        "won't affect damage that reduces your life total from a positive number to 0 or less"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Phyrexian Unlife");
    t.g.players[0].life = 1;
    bolt_p0(&mut t);
    assert_eq!(t.life(P0), -2);
    assert!(!t.has_lost(P0));
    assert_eq!(t.g.player(P0).poison(), 0);
    bolt_p0(&mut t);
    assert_eq!(t.life(P0), -2);
    assert_eq!(t.g.player(P0).poison(), 3);
}

#[test]
fn only_its_controller_is_affected() {
    cr!("120.3a", "104.3b");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Phyrexian Unlife");
    t.g.players[0].life = -1;
    t.g.players[1].life = 2;
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert_eq!(t.g.player(P1).poison(), 0);
    assert_eq!(t.life(P1), -1);
    // Both are at -1 life: P1 loses the game, P0 doesn't.
    assert!(t.has_lost(P1) && !t.has_lost(P0));
}

#[test]
fn simultaneous_combat_damage_from_positive_life_is_all_dealt_normally() {
    cr!("120.3a", "510.2");
    interp!("as-though-infect-checked-once-for-simultaneous-damage");
    ruling!(
        "Phyrexian Unlife",
        "won't affect damage that reduces your life total from a positive number to 0 or less"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Phyrexian Unlife");
    t.g.players[0].life = 1;
    // Three attackers: the life total goes from 1 to -1 with the first one's damage, and
    // neither the second's nor the third's (dealt at the same time) is dealt as though its
    // source had infect.
    let attackers: Vec<(ObjectId, Entity)> = (0..3)
        .map(|_| (t.battlefield(P1, "Grizzly Bears"), Entity::Player(P0)))
        .collect();
    t.set_step(P1, mtg_engine::turn::Step::BeginningOfCombat);
    t.attack(&attackers, &[]);
    assert_eq!(t.life(P0), -5);
    assert_eq!(t.g.player(P0).poison(), 0);
}
