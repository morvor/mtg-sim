//! Pyramids (formerly hand-written; compiled by `src/oracle/patterns/next_time_destroyed.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_next_destruction_of_the_land_is_replaced() {
    cr!("614.1a", "701.8a");
    let mut t = TestGame::new(2);
    let pyr = t.battlefield(P0, "Pyramids");
    let forest = t.battlefield(P0, "Forest");
    t.lands(P0, "Plains", 2);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.activate(P0, pyr, 0, &[Entity::Object(forest)]).unwrap();
    t.resolve_all();
    t.g.objects[forest.0 as usize].tapped = false;
    t.g.objects[forest.0 as usize].damage = 2;
    t.g.destroy(forest, None);
    assert!(t.on_battlefield(forest));
    assert_eq!(t.obj_now(forest).damage, 0);
    // Unlike regeneration, it isn't tapped.
    assert!(!t.obj_now(forest).tapped);
    // Used up.
    t.g.destroy(forest, None);
    assert!(!t.on_battlefield(forest));
}

#[test]
fn destroys_an_aura_attached_to_a_land() {
    cr!("701.8a", "601.2c", "602.2b");
    let mut t = TestGame::new(2);
    let pyr = t.battlefield(P0, "Pyramids");
    let forest = t.battlefield(P1, "Forest");
    let wg = t.battlefield(P1, "Wild Growth");
    t.g.attach(wg, Entity::Object(forest));
    let bears = t.battlefield(P1, "Grizzly Bears");
    let pacifism = t.battlefield(P1, "Pacifism");
    t.g.attach(pacifism, Entity::Object(bears));
    t.lands(P0, "Plains", 2);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.activate(P0, pyr, 0, &[Entity::Object(wg)]).unwrap();
    // The Aura attached to a creature isn't a legal target.
    let offered: Vec<Entity> = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(offered.contains(&Entity::Object(wg)));
    assert!(!offered.contains(&Entity::Object(pacifism)));
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Wild Growth"));
    assert!(t.on_battlefield(forest));
}
