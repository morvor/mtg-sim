//! A "waterbend {X}" cost is part of the total cost like a "waterbend {N}" one, so cost
//! reductions reduce it (CR 601.2f, 701.67b).
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Katara, Water Tribe's Hope: "Waterbend {X}: ..." with X = 3 under Training Grounds ("cost
/// {2} less to activate") costs {1}.
#[test]
fn training_grounds_reduces_a_waterbend_x_ability() {
    cr!("601.2f", "602.2b", "701.67b");
    ruling!(
        "Training Grounds",
        "reduces the generic mana in waterbend costs for activated abilities"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Training Grounds");
    let katara = t.battlefield(P0, "Katara, Water Tribe's Hope");
    // Tapped, so that she can't help to pay.
    t.g.tap(katara);
    t.lands(P0, "Island", 1);
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    t.activate(P0, katara, 0, &[]).expect("X = 3 costs {1}");
    t.resolve_all();
    assert_eq!(t.obj(katara).chars.power, Some(3));
}

/// Crashing Wave ({U}{U}, "As an additional cost to cast this spell, waterbend {X}") with
/// X = 1 and Baral, Chief of Compliance ("Instant and sorcery spells you cast cost {1} less
/// to cast") costs {U}{U}.
#[test]
fn a_reduction_reduces_a_waterbend_x_additional_cost() {
    cr!("601.2f", "701.67b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let baral = t.battlefield(P0, "Baral, Chief of Compliance");
    t.g.tap(baral);
    t.lands(P0, "Island", 2);
    let wave = t.hand(P0, "Crashing Wave");
    t.cast(P0, wave).x(1).try_go().expect("X = 1 costs {U}{U}");
}
