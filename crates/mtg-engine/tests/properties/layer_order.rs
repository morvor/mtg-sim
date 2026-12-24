//! Characteristics don't depend on the order in which the engine lists objects and effects:
//! see `mtg_engine::properties::layer_order`.

use super::common::*;
use mtg_engine::ability::*;
use mtg_engine::properties::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// A board where order would show: control, type, ability and power changes that depend on
/// each other or apply by timestamp.
#[test]
fn a_board_of_interacting_effects_is_the_same_in_every_order() {
    cr!("613.7", "613.8a", "613.8b");
    let mut t = TestGame::new(2);
    for name in [
        "Blood Moon",
        "Urborg, Tomb of Yawgmoth",
        "Conspiracy",
        "Opalescence",
        "Humility",
        "Glorious Anthem",
        "Life and Limb",
        "Grizzly Bears",
        "Forest",
        "Steam Vents",
    ] {
        t.battlefield(P0, name);
        t.battlefield(P1, "Grizzly Bears");
    }
    t.g.recompute();
    let c = layer_order::check(&t.g, 1, 12).unwrap_or_else(|e| panic!("{e}"));
    assert!(c.objects > 100, "{c:?}");
}

/// The check isn't vacuous: an effect listed twice with the same timestamp has nothing but
/// the order of the list to decide it.
#[test]
fn an_order_dependent_board_is_reported() {
    cr!("613.7");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let timestamp = t.g.new_timestamp();
    for n in [3, 5] {
        t.g.effects.push(mtg_engine::game::ContinuousEffect {
            id: n as u32,
            source: None,
            controller: P0,
            timestamp,
            duration: Duration::Permanent,
            affected: mtg_engine::game::Affected::Objects(vec![bears]),
            mods: vec![Modification::SetPT(
                Some(Value::Const(n)),
                Some(Value::Const(n)),
            )],
            layer1: None,
            created_turn: 1,
        });
    }
    assert!(layer_order::check(&t.g, 1, 1).is_err());
}

#[test]
fn games_have_the_same_characteristics_in_every_order() {
    cr!("613.7", "613.8a");
    let s = &fixed_set()[0];
    let mut run = build(s, 0, Recording::default());
    let mut units = 0;
    let mut compared = 0;
    while run.step() {
        units += 1;
        if units % 10 == 0 {
            let c = layer_order::check(&run.game, units, 2).unwrap_or_else(|e| panic!("{e}"));
            compared += c.objects;
        }
    }
    assert!(compared > 1000, "{compared}");
}
