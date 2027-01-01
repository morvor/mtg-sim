//! Flourishing Grapple: "Target creature or planeswalker an opponent controls that's red or white loses
//! all abilities until end of turn. Target creature you control deals damage equal to its power to that
//! permanent."

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// "That permanent" is the opponent's, not the creature that deals the damage.
#[test]
fn flourishing_grapple_damages_the_permanent_that_loses_its_abilities() {
    cr!("608.2c", "120.3c", "120.3e");
    for (theirs, is_creature) in [("Serra Angel", true), ("Chandra Nalaar", false)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let theirs = t.enter(P1, theirs);
        t.settle();
        let theirs = t.g.current(theirs);
        t.lands(P0, "Forest", 1);
        let grapple = t.hand(P0, "Flourishing Grapple");
        t.g.turn.priority = Some(P0);
        t.cast(P0, grapple)
            .targets(&[Entity::Object(theirs), Entity::Object(giant)])
            .go();
        t.resolve_all();
        assert!(t.obj(theirs).chars.abilities.is_empty());
        let damage = [giant, bears, theirs].map(|c| t.obj(c).damage);
        if is_creature {
            assert_eq!(damage, [0, 0, 3]);
        } else {
            assert_eq!(damage, [0; 3]);
            assert_eq!(t.counters(theirs, "loyalty"), 3);
        }
    }
}
