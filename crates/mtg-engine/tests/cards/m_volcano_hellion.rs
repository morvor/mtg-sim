//! Volcano Hellion (formerly hand-written; compiled by `src/oracle/patterns/damage_of_your_choice.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn deals_the_chosen_amount_to_you_and_the_target() {
    cr!("603.2");
    ruling!("Volcano Hellion", "you choose a number");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[Entity::Object(giant)]);
    t.answer(P0, DecisionKind::Number, Answer::Number(3));
    t.enter(P0, "Volcano Hellion");
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Hill Giant"));
    assert_eq!(t.life(P0), 17);
}

#[test]
fn zero_may_be_chosen() {
    cr!("603.2");
    ruling!("Volcano Hellion", "You may choose 0");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.answer_targets(P0, &[Entity::Object(giant)]);
    t.answer(P0, DecisionKind::Number, Answer::Number(0));
    t.enter(P0, "Volcano Hellion");
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert_eq!(t.life(P0), 20);
}

#[test]
fn the_damage_cant_be_prevented() {
    cr!("615.12");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    // Ethereal Haze: "Prevent all damage that would be dealt by creatures this turn." It
    // would prevent both parts of the Hellion's damage, which can't be prevented.
    t.lands(P1, "Plains", 1);
    t.answer_targets(P0, &[Entity::Object(giant)]);
    t.answer(P0, DecisionKind::Number, Answer::Number(4));
    let fog = t.hand(P0, "Ethereal Haze");
    t.lands(P0, "Plains", 1);
    t.cast(P0, fog).go();
    t.resolve();
    t.enter(P0, "Volcano Hellion");
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Hill Giant"));
    assert_eq!(t.life(P0), 16);
}

#[test]
fn only_that_damage_cant_be_prevented() {
    // "The damage can't be prevented" is about the damage the ability deals: damage the
    // Hellion deals later in the turn can be prevented.
    cr!("615.12");
    interp!("ability-damage-cant-be-prevented-while-it-resolves");
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer_targets(P0, &[Entity::Object(wurm)]);
    t.answer(P0, DecisionKind::Number, Answer::Number(0));
    let hellion = t.enter(P0, "Volcano Hellion");
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    // Prevent the next 3 damage to the Wurm, then the Hellion (6/5) fights it (6/4).
    t.lands(P0, "Plains", 1);
    let salve = t.hand(P0, "Healing Salve");
    t.cast(P0, salve).modes(&[1]).target(wurm).go();
    t.resolve();
    t.lands(P0, "Forest", 1);
    let prey = t.hand(P0, "Prey Upon");
    t.cast(P0, prey)
        .targets(&[hellion.into(), wurm.into()])
        .go();
    t.resolve();
    assert!(t.on_battlefield(wurm));
    assert_eq!(t.obj_now(wurm).damage, 3);
}

#[test]
fn the_amount_has_the_engines_ceiling_for_unbounded_numbers() {
    // "An amount of your choice" has no upper limit; the decision offers numbers from 0 (a
    // player can't choose a negative number, CR 107.1b) up to the engine's ceiling, and an
    // answer outside that range is invalid (the least number, 0, is used).
    cr!("107.1b", "608.2d");
    interp!("unbounded-number-ceiling");
    let max = mtg_engine::choices::MAX_CHOSEN_NUMBER as i64;
    for answer in [-3, max + 1] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P1, "Hill Giant");
        t.answer_targets(P0, &[Entity::Object(giant)]);
        t.answer(P0, DecisionKind::Number, Answer::Number(answer));
        t.enter(P0, "Volcano Hellion");
        t.resolve_all();
        let range: Vec<(i64, i64)> = t
            .asked()
            .into_iter()
            .filter_map(|(_, d)| match d {
                mtg_engine::decision::Decision::ChooseNumber { min, max, .. } => Some((min, max)),
                _ => None,
            })
            .collect();
        assert_eq!(range, [(0, max)], "answer {answer}");
        assert!(t.on_battlefield(giant), "answer {answer}");
        assert_eq!(t.life(P0), 20, "answer {answer}");
    }
}
