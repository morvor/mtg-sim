//! "If a spell or ability would cause its controller to gain life" (Rain of Gore): the spell or
//! ability that is resolving causes it, a mana ability too (CR 605.3b), not an effect an earlier
//! one left, applied to combat damage. See register
//! `modified-event-caused-only-by-a-resolving-spell-or-ability`.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        let u = c.unsupported_text();
        assert!(u.is_empty(), "{name}: {u:?}");
    }
}

#[test]
fn a_mana_ability_causes_its_controller_to_gain_life() {
    cr!("609.1", "605.3b", "614.1a");
    supported(&[
        "Rain of Gore",
        "Pristine Talisman",
        "Grove of the Burnwillows",
    ]);
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rain of Gore");
    let talisman = t.battlefield(P0, "Pristine Talisman");
    t.activate(P0, talisman, 0, &[]).unwrap();
    assert_eq!(t.life(P0), 19);
    // Not life it has another player gain.
    let grove = t.battlefield(P0, "Grove of the Burnwillows");
    t.activate(P0, grove, 1, &[]).unwrap();
    assert_eq!((t.life(P0), t.life(P1)), (19, 21));
}

/// Awe Strike's prevention effect applies to combat damage, which no spell or ability causes.
/// Purity's applies to what a resolving spell of the player gaining the life does.
#[test]
fn an_effect_left_by_a_spell_causes_no_life_gain() {
    cr!("609.1", "614.6");
    interp!("modified-event-caused-only-by-a-resolving-spell-or-ability");
    supported(&["Rain of Gore", "Awe Strike", "Purity", "Flame Rift"]);
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rain of Gore");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Plains", 1);
    let strike = t.hand(P0, "Awe Strike");
    t.set_step(P1, Step::BeginningOfCombat);
    t.cast(P0, strike).target(bears).go();
    t.resolve_all();
    t.attack(&[(bears, P0.into())], &[]);
    assert_eq!(t.life(P0), 22);

    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rain of Gore");
    t.battlefield(P0, "Purity");
    t.lands(P0, "Mountain", 2);
    let rift = t.hand(P0, "Flame Rift");
    t.cast(P0, rift).go();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (16, 16));
}
