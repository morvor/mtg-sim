//! Skophos Maze-Warden (formerly hand-written; compiled by `src/oracle/patterns/target_of_ability_of.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn fights_a_creature_targeted_by_your_labyrinth() {
    cr!("701.14a", "603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Skophos Maze-Warden");
    let lab = t.battlefield(P0, "Labyrinth of Skophos");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Mountain", 4);
    t.set_step(P1, Step::DeclareBlockers);
    t.g.combat
        .as_mut()
        .unwrap()
        .attackers
        .push(mtg_engine::combat::AttackerInfo {
            id: bear,
            target: Some(Entity::Player(P0)),
            original_target: Some(Entity::Player(P0)),
            declared: true,
            blocked: false,
            blockers: vec![],
            band: None,
            defending_player: Some(P0),
        });
    t.answer_yes(P0, true);
    // The Labyrinth's second activated ability.
    t.activate(P0, lab, 1, &[Entity::Object(bear)]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
}

#[test]
fn a_spell_targeting_a_creature_doesnt_trigger_it() {
    cr!("603.2", "115.1");
    let mut t = TestGame::new(2);
    let warden = t.battlefield(P0, "Skophos Maze-Warden");
    t.battlefield(P0, "Labyrinth of Skophos");
    let bear = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.answer_yes(P0, true);
    t.cast(P0, growth).target(bear).go();
    t.settle();
    assert_eq!(t.stack_len(), 1, "only Giant Growth");
    t.resolve_all();
    assert!(t.on_battlefield(bear));
    assert!(t.on_battlefield(warden));
    assert_eq!(t.g.obj(t.g.current(warden)).damage, 0);
}
