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

/// A Clone that enters as a copy of a Clone applies the copied "enter as a copy" ability too
/// (707.5): two copy effects made at one time, the later one on top of the earlier whatever the
/// order they're listed in.
#[test]
fn copy_effects_of_one_timestamp_apply_in_the_order_they_were_made() {
    cr!("613.7", "613.7b", "707.5");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Glorious Anthem");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let clone = t.battlefield(P1, "Clone");
    t.answer_yes(P0, true).answer_choose(P0, &[clone.into()]);
    t.answer_yes(P0, true).answer_choose(P0, &[bears.into()]);
    let copy = t.enter(P0, "Clone");
    t.g.recompute();
    let its = |e: &&mtg_engine::game::ContinuousEffect| {
        e.layer1.is_some()
            && matches!(&e.affected, mtg_engine::game::Affected::Objects(o) if o.contains(&copy))
    };
    let times: Vec<_> =
        t.g.effects
            .iter()
            .filter(its)
            .map(|e| e.timestamp)
            .collect();
    assert_eq!(times.len(), 2);
    assert_eq!(t.obj_now(copy).chars.name.as_str(), "Grizzly Bears");
    layer_order::check(&t.g, 1, 12).unwrap_or_else(|e| panic!("{e}"));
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
    // (No game has such a board: it isn't one to record for the layer reference, `layers-diff`.)
    t.g.effects.clear();
    t.g.dirty = true;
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
