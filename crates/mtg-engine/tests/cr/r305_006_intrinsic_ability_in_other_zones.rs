//! CR 305.6: a land with a basic land type has that type's intrinsic mana ability, "even if the
//! text box doesn't actually contain that text", and not only on the battlefield: a Dryad Arbor
//! card isn't "a creature card with no abilities". Found by the structure case of Fang-Druid
//! Summoner (item `verified-gap-6`): its search offered the Arbor.

use mtg_engine::testing::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn a_dryad_arbor_card_has_an_ability_in_a_library() {
    cr!("305.6", "701.23a");
    let mut t = TestGame::new(2);
    t.library_top(P0, "Dryad Arbor");
    let bears = t.library_top(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.enter(P0, "Fang-Druid Summoner");
    t.settle();
    t.resolve_all();
    let found: Vec<_> = t
        .offered()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(found, [vec![obj(bears)]]);
}

#[test]
fn a_dryad_arbor_card_has_an_ability_in_a_graveyard() {
    cr!("305.6", "115.1");
    ruling!(
        "Ruxa, Patient Professor",
        "A creature or creature card with no abilities is one with no rules text at all"
    );
    let mut t = TestGame::new(2);
    let arbor = t.graveyard(P0, "Dryad Arbor");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P0, "Savannah Lions");
    t.answer_targets(P0, &[obj(bears)]);
    t.enter(P0, "Ruxa, Patient Professor");
    t.settle();
    let targets: Vec<Entity> = t
        .offered()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(targets.contains(&obj(bears)) && !targets.contains(&obj(arbor)));
    t.resolve_all();
    assert_eq!(t.zone(bears), object::Zone::Hand(P0));
}

/// On the battlefield, an effect can take the ability away (CR 613.1f).
#[test]
fn a_dryad_arbor_that_lost_its_abilities_has_none() {
    cr!("305.6", "613.1f");
    ruling!(
        "Muraganda Petroglyphs",
        "the intrinsic mana ability it has stops Muraganda Petroglyphs from applying to it"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Muraganda Petroglyphs");
    let arbor = t.battlefield(P0, "Dryad Arbor");
    t.g.recompute();
    assert_eq!(t.pt(arbor), (1, 1));
    t.battlefield(P0, "Humility");
    t.g.recompute();
    assert_eq!(t.pt(arbor), (3, 3));
}
