//! A choice of objects that must go together ("two cards from a single graveyard"), answered
//! with objects that don't: the chosen objects that can be part of such a group are kept,
//! and the player chooses again what completes it (register
//! `together-choice-completed-by-the-player`). Found by the seat symmetry property
//! (docs/PROPERTIES.md): the group was replaced by the first one among the candidates in
//! the engine's order, which follows seats.

use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The questions to choose objects `p` was asked: their candidates, minimum and maximum.
fn choices(t: &TestGame, p: PlayerId) -> Vec<(Vec<Entity>, u32, u32)> {
    t.asked()
        .into_iter()
        .filter(|(q, _)| *q == p)
        .filter_map(|(_, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

#[test]
fn jotun_grunt_cards_from_two_graveyards_are_completed_from_the_first_ones_graveyard() {
    // "Cumulative upkeep—Put two cards from a single graveyard on the bottom of their
    // owner's library."
    cr!("702.24a");
    interp!("together-choice-completed-by-the-player");
    let mut t = TestGame::new(2);
    let grunt = t.battlefield(P0, "Jötun Grunt");
    let mine = t.graveyard(P0, "Grizzly Bears");
    let x = t.graveyard(P1, "Lightning Bolt");
    let y = t.graveyard(P1, "Shock");
    let v = t.graveyard(P1, "Hill Giant");
    t.answer_yes(P0, true);
    // A card from P1's graveyard, then one from P0's: they don't go together.
    t.answer_choose(P0, &[Entity::Object(x), Entity::Object(mine)]);
    // Asked again, P0 completes the group with the Hill Giant.
    t.answer_choose(P0, &[Entity::Object(v)]);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Draw);
    assert!(t.on_battlefield(grunt), "{}", t.dump_log());
    let asked = choices(&t, P0);
    assert_eq!(asked.len(), 2, "{asked:?}");
    // The second question offers what completes the Lightning Bolt: the other cards of
    // P1's graveyard.
    let (cands, min, max) = &asked[1];
    assert_eq!((*min, *max), (1, 1));
    let mut cands = cands.clone();
    cands.sort();
    let mut expected = vec![Entity::Object(y), Entity::Object(v)];
    expected.sort();
    assert_eq!(cands, expected);
    // The Lightning Bolt and the Hill Giant went to the bottom of P1's library; the Shock
    // and P0's card stay.
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.in_graveyard(P1, "Shock"));
    assert_eq!(t.graveyard_size(P1), 1);
    let bottom: Vec<String> = t
        .player(P1)
        .library
        .iter()
        .take(2)
        .map(|o| t.obj(*o).chars.name.to_string())
        .collect();
    assert!(
        bottom.contains(&"Lightning Bolt".to_string())
            && bottom.contains(&"Hill Giant".to_string()),
        "{bottom:?}"
    );
}

#[test]
fn jotun_grunt_a_chosen_card_no_group_can_hold_is_dropped_and_the_rest_completed() {
    // P0's card is alone in its graveyard, so no two cards from a single graveyard include
    // it: the Shock is kept, and the one card that completes it is taken without a second
    // question.
    cr!("702.24a");
    interp!("together-choice-completed-by-the-player");
    let mut t = TestGame::new(2);
    let grunt = t.battlefield(P0, "Jötun Grunt");
    let alone = t.graveyard(P0, "Grizzly Bears");
    t.graveyard(P1, "Lightning Bolt");
    let y = t.graveyard(P1, "Shock");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(alone), Entity::Object(y)]);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Draw);
    assert!(t.on_battlefield(grunt), "{}", t.dump_log());
    assert_eq!(choices(&t, P0).len(), 1);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.graveyard_size(P1), 0);
}

#[test]
fn night_soil_cards_exiled_from_two_graveyards_are_completed_from_the_first_ones_graveyard() {
    // "{1}, Exile two creature cards from a single graveyard: Create a 1/1 green Saproling
    // creature token." Found by the seat symmetry property too (game 1884 of
    // `--properties --property seat --seed 10`): the activation cost, paid with a choice
    // of cards from two graveyards, exiled the first two creature cards in seat order.
    cr!("601.2h", "602.2b");
    interp!("together-choice-completed-by-the-player");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let soil = t.battlefield(P0, "Night Soil");
    t.battlefield(P0, "Forest");
    let mine = [
        t.graveyard(P0, "Grizzly Bears"),
        t.graveyard(P0, "Hill Giant"),
    ];
    let x = t.graveyard(P1, "Savannah Lions");
    let y = t.graveyard(P1, "Craw Wurm");
    let v = t.graveyard(P1, "Serra Angel");
    t.answer_choose(P0, &[Entity::Object(x), Entity::Object(mine[0])]);
    t.answer_choose(P0, &[Entity::Object(v)]);
    t.activate(P0, soil, 0, &[]).unwrap();
    let asked = choices(&t, P0);
    assert_eq!(asked.len(), 2, "{asked:?}");
    let mut cands = asked[1].0.clone();
    cands.sort();
    let mut expected = vec![Entity::Object(y), Entity::Object(v)];
    expected.sort();
    assert_eq!(cands, expected);
    assert!(t.in_exile("Savannah Lions") && t.in_exile("Serra Angel"));
    assert!(t.in_graveyard(P1, "Craw Wurm"));
    assert_eq!(t.graveyard_size(P0), 2);
}
