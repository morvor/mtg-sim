//! Ogre Enforcer (compiled; was hand-written): it isn't destroyed by
//! lethal damage unless lethal damage from a single source is marked on it (an exception
//! to CR 704.5g).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn damage_from_several_sources_doesnt_add_up() {
    cr!("704.5g");
    ruling!("Ogre Enforcer", "not possible to team up sources");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P1, "Ogre Enforcer");
    t.lands(P0, "Mountain", 2);
    for _ in 0..2 {
        let b = t.hand(P0, "Lightning Bolt");
        t.cast(P0, b).target(ogre).go();
        t.resolve();
    }
    assert_eq!(t.obj_now(ogre).damage, 6);
    assert!(t.on_battlefield(ogre));
}

#[test]
fn blocked_by_two_creatures_it_survives() {
    cr!("704.5g", "510.2");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P0, "Ogre Enforcer");
    let b1 = t.battlefield(P1, "Grizzly Bears");
    let b2 = t.battlefield(P1, "Hill Giant");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(ogre, Entity::Player(P1))], &[(b1, ogre), (b2, ogre)]);
    assert!(t.on_battlefield(ogre));
}

#[test]
fn lethal_damage_from_one_source_destroys_it() {
    cr!("704.5g");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P1, "Ogre Enforcer");
    t.lands(P0, "Mountain", 1);
    let b = t.hand(P0, "Lightning Bolt");
    t.cast(P0, b).target(ogre).go();
    t.resolve();
    t.lands(P0, "Mountain", 1);
    let f = t.hand(P0, "Flame Slash");
    t.cast(P0, f).target(ogre).go();
    t.resolve();
    assert!(!t.on_battlefield(ogre));
}

#[test]
fn toughness_zero_still_dies() {
    cr!("704.5f");
    ruling!("Ogre Enforcer", "If its toughness falls to zero or less");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P1, "Ogre Enforcer");
    // It isn't destroyed, so the regeneration shield doesn't save it.
    t.lands(P1, "Plains", 1);
    let ward = t.hand(P1, "Death Ward");
    t.cast(P1, ward).target(ogre).go();
    t.resolve();
    t.lands(P0, "Swamp", 4);
    let s = t.hand(P0, "Grasp of Darkness");
    t.cast(P0, s).target(ogre).go();
    t.resolve();
    assert!(!t.on_battlefield(ogre));
    assert!(t.in_graveyard(P1, "Ogre Enforcer"));
}

#[test]
fn one_sources_first_strike_and_regular_damage_add_up() {
    cr!("704.5g", "702.4b");
    interp!("single-source-lethal-damage-from-this-turns-damage");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P1, "Ogre Enforcer");
    // Ridgetop Raptor: a 2/1 with double strike, dealing 2 damage twice.
    let raptor = t.battlefield(P0, "Ridgetop Raptor");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(raptor, Entity::Player(P1))], &[(ogre, raptor)]);
    assert!(!t.on_battlefield(ogre));
}

/// `pinger` (Prodigal Sorcerer) deals 1 damage to `target` `n` times.
fn ping(t: &mut TestGame, pinger: ObjectId, target: ObjectId, n: usize) {
    for _ in 0..n {
        t.g.objects[pinger.0 as usize].tapped = false;
        t.activate(P0, pinger, 0, &[Entity::Object(target)])
            .expect("the pinger's ability");
        t.resolve();
    }
}

#[test]
fn wither_damage_isnt_marked_so_it_doesnt_count_for_its_source() {
    cr!("120.3d", "120.3e", "702.80a", "704.5g");
    ruling!(
        "Ogre Enforcer",
        "each source’s damage is checked independently"
    );
    interp!("single-source-lethal-damage-from-this-turns-damage");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P0, "Ogre Enforcer");
    // Stigma Lasher's 2 wither damage makes it a 2/2 with no damage marked by the Lasher; the
    // 1 damage from each Goblin is marked: 2 in all, no more than 1 from either.
    let lasher = t.battlefield(P1, "Stigma Lasher");
    let g1 = t.battlefield(P1, "Raging Goblin");
    let g2 = t.battlefield(P1, "Raging Goblin");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(
        &[(ogre, Entity::Player(P1))],
        &[(lasher, ogre), (g1, ogre), (g2, ogre)],
    );
    assert_eq!(t.pt(ogre), (2, 2));
    assert_eq!(t.obj_now(ogre).damage, 2);
    assert!(t.on_battlefield(ogre), "{}", t.dump_log());
}

#[test]
fn damage_removed_by_regeneration_doesnt_count_for_its_source() {
    cr!("120.6", "701.19a", "704.5g");
    interp!("single-source-lethal-damage-from-this-turns-damage");
    let mut t = TestGame::new(2);
    let ogre = t.battlefield(P1, "Ogre Enforcer");
    let a = t.battlefield(P0, "Prodigal Sorcerer");
    let b = t.battlefield(P0, "Prodigal Sorcerer");
    ping(&mut t, a, ogre, 3);
    // Regenerated: the 3 damage is removed.
    t.lands(P1, "Plains", 1);
    let ward = t.hand(P1, "Death Ward");
    t.cast(P1, ward).target(ogre).go();
    t.resolve();
    t.lands(P0, "Swamp", 2);
    let blade = t.hand(P0, "Doom Blade");
    t.cast(P0, blade).target(ogre).go();
    t.resolve();
    assert_eq!(t.obj_now(ogre).damage, 0);
    // 1 more from the first source and 3 from the second: 4 marked, 3 at most from one.
    ping(&mut t, a, ogre, 1);
    ping(&mut t, b, ogre, 3);
    assert_eq!(t.obj_now(ogre).damage, 4);
    assert!(t.on_battlefield(ogre), "{}", t.dump_log());
    // The second's fourth is lethal from one source.
    ping(&mut t, b, ogre, 1);
    assert!(!t.on_battlefield(ogre));
}

#[test]
fn damage_kept_past_cleanup_counts_for_its_source() {
    cr!("120.6", "514.2", "704.5g");
    interp!("single-source-lethal-damage-from-this-turns-damage");
    let mut t = TestGame::new(2);
    // "Damage isn't removed from creatures your opponents control during cleanup steps."
    t.battlefield(P0, "Patient Zero");
    let ogre = t.battlefield(P1, "Ogre Enforcer");
    let a = t.battlefield(P0, "Prodigal Sorcerer");
    for p in [P0, P1] {
        for _ in 0..5 {
            t.library_top(p, "Island");
        }
    }
    ping(&mut t, a, ogre, 3);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.obj_now(ogre).damage, 3);
    assert!(t.on_battlefield(ogre));
    ping(&mut t, a, ogre, 1);
    assert!(!t.on_battlefield(ogre), "4 marked, all from one source");
}
