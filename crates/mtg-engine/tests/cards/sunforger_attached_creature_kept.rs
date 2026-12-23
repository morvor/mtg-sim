//! Sunforger's "Unattach this Equipment" needs the creature it's attached to as the cost is
//! paid, after the mana abilities (CR 601.2g-h): the automatic payment doesn't sacrifice it.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Sunforger ("{R}{W}, Unattach this Equipment: ...") on Hill Giant, with Phyrexian Altar
/// ("Sacrifice a creature: Add one mana of any color."), one Plains and Grizzly Bears: the Bears
/// are to be sacrificed. Ruling (2020-08-07): "You can't pay the cost of unattaching Sunforger
/// unless Sunforger is attached to a creature."
#[test]
fn the_creature_sunforger_is_attached_to_isnt_sacrificed_for_its_mana() {
    cr!("601.2g", "601.2h", "118.3");
    ruling!(
        "Sunforger",
        "You can't pay the cost of unattaching Sunforger unless Sunforger is attached to a creature."
    );
    for bears in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let giant = t.battlefield(P0, "Hill Giant");
        if bears {
            t.battlefield(P0, "Grizzly Bears");
        }
        let forger = t.battlefield(P0, "Sunforger");
        assert!(t.g.attach(forger, Entity::Object(giant)));
        t.battlefield(P0, "Phyrexian Altar");
        t.lands(P0, "Plains", 1);
        t.library_top(P0, "Lightning Helix");
        t.g.recompute();
        let i = t
            .obj_now(forger)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
            .position(|a| a.text.contains("Unattach"))
            .expect("Sunforger's ability");
        let r = t.activate(P0, forger, i, &[]);
        // With the Bears, they pay; without them, nothing does but the Giant.
        assert_eq!(r.is_ok(), bears, "Grizzly Bears {bears}: {r:?}");
        assert!(t.on_battlefield(giant), "Grizzly Bears {bears}");
    }
}
