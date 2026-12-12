//! Raiding Party (compiled: `Effect::Procedure`, `oracle/patterns/procedures.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn plains_not_saved_by_white_creatures_are_destroyed() {
    cr!("701.8a");
    ruling!(
        "Raiding Party",
        "The creatures are tapped during spell resolution"
    );
    let mut t = TestGame::new(2);
    let rp = t.battlefield(P0, "Raiding Party");
    let orc = t.battlefield(P0, "Orcish Artillery");
    let lions = t.battlefield(P1, "Savannah Lions");
    let plains = t.lands(P1, "Plains", 3);
    t.answer_choose(P1, &[Entity::Object(lions)]);
    t.answer_choose(P1, &[Entity::Object(plains[0]), Entity::Object(plains[1])]);
    t.answer_choose(P0, &[Entity::Object(orc)]);
    t.activate(P0, rp, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(lions).tapped);
    assert!(t.on_battlefield(plains[0]));
    assert!(t.on_battlefield(plains[1]));
    assert!(!t.on_battlefield(plains[2]));
}

/// Each sentence is an action of its own (CR 608.2e): both players choose what to tap, in
/// APNAP order, before either chooses Plains; then both choose Plains, in APNAP order.
/// Plains chosen by either player survive.
#[test]
fn players_tap_then_choose_plains_in_apnap_order() {
    cr!("608.2e", "101.4");
    ruling!(
        "Raiding Party",
        "A player can choose zero or one Plains if they want"
    );
    let mut t = TestGame::new(2);
    let rp = t.battlefield(P0, "Raiding Party");
    let orc = t.battlefield(P0, "Orcish Artillery");
    let mine = t.battlefield(P0, "Savannah Lions");
    let theirs = t.battlefield(P1, "Savannah Lions");
    let my_plains = t.lands(P0, "Plains", 2);
    let their_plains = t.lands(P1, "Plains", 2);
    t.answer_choose(P0, &[Entity::Object(orc)]);
    t.answer_choose(P0, &[Entity::Object(mine)]);
    t.answer_choose(P1, &[Entity::Object(theirs)]);
    // P0 saves one of P1's Plains; P1 saves one Plains of its own, up to two allowed.
    t.answer_choose(P0, &[Entity::Object(their_plains[0])]);
    t.answer_choose(P1, &[Entity::Object(their_plains[1])]);
    let from = t.asked().len();
    t.activate(P0, rp, 0, &[]).unwrap();
    t.resolve_all();
    let order: Vec<(PlayerId, String)> = t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { prompt, .. }
                if prompt == "Tap any number of them" || prompt == "Choose permanents to save" =>
            {
                Some((*p, prompt.clone()))
            }
            _ => None,
        })
        .collect();
    let tap = "Tap any number of them".to_string();
    let save = "Choose permanents to save".to_string();
    assert_eq!(
        order,
        vec![(P0, tap.clone()), (P1, tap), (P0, save.clone()), (P1, save)]
    );
    assert!(t.obj_now(mine).tapped && t.obj_now(theirs).tapped);
    assert!(t.on_battlefield(their_plains[0]) && t.on_battlefield(their_plains[1]));
    assert!(!t.on_battlefield(my_plains[0]) && !t.on_battlefield(my_plains[1]));
}
