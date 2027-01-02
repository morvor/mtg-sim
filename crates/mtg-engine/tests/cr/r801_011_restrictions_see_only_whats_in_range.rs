//! "~ can't be the target of nongreen spells or abilities from nongreen sources": whether a
//! spell or an ability's source is such is information from the game, which an ability gets only
//! from within its controller's range of influence (CR 801.11). It isn't "nongreen" to an
//! ability that doesn't see it.

use super::r603_audit_common::supported;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_restriction_on_targets_doesnt_see_what_is_out_of_its_controllers_range() {
    cr!("801.2a", "801.4", "801.11", "115.1");
    ruling!(
        "Gaea's Revenge",
        "applies to all nongreen spells and abilities from nongreen sources"
    );
    for name in ["Gaea's Revenge", "Prodigal Sorcerer", "Lightning Bolt"] {
        supported(name);
    }
    // At a table of five, P0 has range 1 and P2 range 2: P2 can affect what P0 controls, but P0's
    // abilities don't see what P2 controls. P1 is next to P0.
    for (p, damage) in [(P1, [0, 0]), (P2, [1, 4])] {
        let mut t = TestGame::with_config(
            5,
            GameConfig {
                range_of_influence: Some(1),
                player_ranges: vec![(P2, 2)],
                ..GameConfig::free_for_all()
            },
        );
        let revenge = t.battlefield(P0, "Gaea's Revenge");
        let sorcerer = t.battlefield(p, "Prodigal Sorcerer");
        t.lands(p, "Mountain", 1);
        let bolt = t.hand(p, "Lightning Bolt");
        t.set_step(p, Step::PrecombatMain);
        // (A target that isn't legal isn't accepted: something else is dealt the damage.)
        t.activate(p, sorcerer, 0, &[revenge.into()]).unwrap();
        t.resolve_all();
        assert_eq!(t.obj_now(revenge).damage, damage[0], "{p:?}'s ability");
        t.cast(p, bolt).target(revenge).go();
        t.resolve_all();
        assert_eq!(t.obj_now(revenge).damage, damage[1], "{p:?}'s spell");
    }
}
