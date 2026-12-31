//! CR 101.4: "each player may [do something with an object they choose]": each player makes all
//! their choices, whether to do it and with what, before the next player makes any, and then
//! those who do it do it at once.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Resolves `spell`, cast by P0, with P0, P1 and P2 doing it or not: who was asked what (whether
/// to, which object or how many), in order.
fn resolved(t: &mut TestGame, spell: &str, yes: [bool; 3]) -> Vec<(PlayerId, &'static str)> {
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 2);
    t.lands(P0, "Plains", 1);
    let spell = t.hand(P0, spell);
    t.cast(P0, spell).go();
    for (p, yes) in [P0, P1, P2].into_iter().zip(yes) {
        t.answer_yes(p, yes);
    }
    let from = t.asked().len();
    t.resolve();
    let asked = t.asked().split_off(from).into_iter();
    asked
        .map(|(p, d)| match d {
            Decision::YesNo { .. } => (p, "whether"),
            Decision::ChooseEntities { .. } => (p, "which"),
            Decision::ChooseNumber { .. } => (p, "how many"),
            _ => (p, "something else"),
        })
        .collect()
}

/// Show and Tell: "Each player may put an artifact, creature, enchantment, or land card from
/// their hand onto the battlefield."
#[test]
fn each_player_decides_and_chooses_before_the_next_player_does() {
    cr!("101.4", "608.2e");
    ruling!(
        "Show and Tell",
        "The current player chooses first, then each other player chooses in turn order."
    );
    let mut t = TestGame::new(3);
    let bears = [P0, P1, P2].map(|p| {
        t.hand(p, "Shorecomber Crab");
        t.hand(p, "Grizzly Bears")
    });
    t.answer_choose(P0, &[Entity::Object(bears[0])]);
    t.answer_choose(P2, &[Entity::Object(bears[2])]);
    let asked = resolved(&mut t, "Show and Tell", [true, false, true]);
    let expected = [
        (P0, "whether"),
        (P0, "which"),
        (P1, "whether"),
        (P2, "whether"),
        (P2, "which"),
    ];
    assert_eq!(asked, expected);
    let there = bears.map(|c| t.on_battlefield(t.g.current(c)));
    assert_eq!(there, [true, false, true]);
}

/// Truce: "Each player may draw up to two cards. For each card less than two a player draws this
/// way, that player gains 2 life." That counts those who don't draw, all of them too.
#[test]
fn the_rest_of_the_effect_counts_the_players_who_dont_do_it() {
    cr!("101.4", "608.2c");
    for (p1_draws, life) in [(true, [24, 22, 24]), (false, [24, 24, 24])] {
        let mut t = TestGame::new(3);
        t.answer(P1, DecisionKind::Number, Answer::Number(1));
        let hand = t.hand_size(P1);
        let asked = resolved(&mut t, "Truce", [false, p1_draws, false]);
        let mut expected = vec![(P0, "whether"), (P1, "whether"), (P2, "whether")];
        if p1_draws {
            expected.insert(2, (P1, "how many"));
        }
        assert_eq!(asked, expected);
        assert_eq!(t.hand_size(P1), hand + p1_draws as usize);
        assert_eq!([P0, P1, P2].map(|p| t.life(p)), life);
    }
}
