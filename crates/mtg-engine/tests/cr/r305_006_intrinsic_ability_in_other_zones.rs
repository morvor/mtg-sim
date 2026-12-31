//! CR 305.6: a land with a basic land type has that type's intrinsic mana ability, "even if the
//! text box doesn't actually contain that text", and not only on the battlefield: a Dryad Arbor
//! card isn't "a creature card with no abilities", and on top of a library it has an activated
//! ability to lend. Found by the structure case of Fang-Druid Summoner (item `verified-gap-6`):
//! its search offered the Arbor.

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

fn exile(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.move_object(id, object::Zone::Exile, events::MoveCause::Effect, None);
}

/// Ruxa enters under P0's control (and leaves again) and its ability is put on the stack
/// targeting `target`, if it can: what it could target.
fn ruxa_could_target(t: &mut TestGame, target: ObjectId) -> Vec<Entity> {
    let from = t.offered().len();
    t.answer_targets(P0, &[obj(target)]);
    let ruxa = t.enter(P0, "Ruxa, Patient Professor");
    t.settle();
    t.clear_answers();
    exile(t, ruxa);
    let mut targets: Vec<Entity> = t
        .offered()
        .into_iter()
        .skip(from)
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .flatten()
        .collect();
    targets.sort();
    targets
}

#[test]
fn a_dryad_arbor_card_has_an_ability_in_a_graveyard() {
    cr!("305.6", "115.1");
    ruling!(
        "Ruxa, Patient Professor",
        "A creature or creature card with no abilities is one with no rules text at all"
    );
    let mut t = TestGame::new(2);
    t.graveyard(P0, "Dryad Arbor");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let lions = t.graveyard(P0, "Savannah Lions");
    let targets = ruxa_could_target(&mut t, bears);
    assert_eq!(targets, [obj(bears), obj(lions)]);
    t.resolve_all();
    assert_eq!(t.zone(bears), object::Zone::Hand(P0));
}

/// In a graveyard too an effect can take the ability away: "Cards in graveyards lose all
/// abilities" (CR 613.1f).
#[test]
fn a_dryad_arbor_card_in_a_graveyard_can_lose_its_ability() {
    cr!("305.6", "613.1f", "608.2b");
    ruling!(
        "Ruxa, Patient Professor",
        "and creatures that have lost their abilities"
    );
    let mut t = TestGame::new(2);
    let jailer = t.battlefield(P1, "Yixlid Jailer");
    let arbor = t.graveyard(P0, "Dryad Arbor");
    let angel = t.graveyard(P0, "Serra Angel");
    let bears = t.graveyard(P0, "Grizzly Bears");
    let targets = ruxa_could_target(&mut t, arbor);
    assert_eq!(targets, [obj(arbor), obj(angel), obj(bears)]);
    t.resolve_all();
    assert_eq!(t.zone(arbor), object::Zone::Hand(P0));
    // Without the Jailer the ability is back, and the target illegal (CR 608.2b).
    let arbor = t.graveyard(P0, "Dryad Arbor");
    let targets = ruxa_could_target(&mut t, arbor);
    assert!(targets.contains(&obj(arbor)));
    exile(&mut t, jailer);
    t.resolve_all();
    assert_eq!(t.zone(arbor), object::Zone::Graveyard(P0));
}

/// A creature card that an effect gives an ability in the graveyard isn't one with none.
#[test]
fn a_card_given_an_ability_in_a_graveyard_has_one() {
    cr!("113.10", "613.1f");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    // "Each creature card in your graveyard has unearth {2}{B}."
    let sedris = t.battlefield(P0, "Sedris, the Traitor King");
    assert_eq!(ruxa_could_target(&mut t, bears), []);
    assert_eq!(t.stack_len(), 0, "no target");
    exile(&mut t, sedris);
    assert_eq!(ruxa_could_target(&mut t, bears), [obj(bears)]);
    t.resolve_all();
    assert_eq!(t.zone(bears), object::Zone::Hand(P0));
}

/// The activated abilities `id` has.
fn activated(t: &mut TestGame, id: ObjectId) -> Vec<String> {
    t.g.recompute();
    let all = &t.obj_now(id).chars.abilities;
    all.iter()
        .filter(|a| matches!(a.kind, ability::AbilityKind::Activated(_)))
        .map(|a| a.text.clone())
        .collect()
}

/// Skill Borrower has the activated abilities of an artifact or creature card on top of its
/// controller's library: a Dryad Arbor card has one there.
#[test]
fn skill_borrower_taps_for_the_mana_of_a_dryad_arbor_on_top() {
    cr!("305.6", "113.10");
    let mut t = TestGame::new(2);
    let borrower = t.battlefield(P0, "Skill Borrower");
    // Neither an artifact nor a creature card; a creature card without an ability.
    t.library_top(P0, "Forest");
    assert_eq!(activated(&mut t, borrower), Vec::<String>::new());
    t.library_top(P0, "Grizzly Bears");
    assert_eq!(activated(&mut t, borrower), Vec::<String>::new());
    t.library_top(P0, "Dryad Arbor");
    assert_eq!(activated(&mut t, borrower), ["{T}: Add {G}."]);
    t.activate(P0, borrower, 0, &[]).expect("it can be tapped");
    assert_eq!(t.stack_len(), 0, "a mana ability");
    let pool = &t.g.player(P0).mana_pool;
    assert_eq!((pool.total(), pool.count(mana::ManaType::G)), (1, 1));
    // The same once an effect that reaches libraries has their cards computed.
    t.battlefield(P0, "Maskwood Nexus");
    assert_eq!(activated(&mut t, borrower), ["{T}: Add {G}."]);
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
