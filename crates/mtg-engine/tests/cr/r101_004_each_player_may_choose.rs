//! CR 101.4: "each player may [do something with an object they choose]": each player makes all
//! their choices, whether to do it and with what, before the next player makes any, and then
//! those who do it do it at once, or in turn if they draw cards (CR 121.2c).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Who has been asked what since `from`, in order: whether to do something, which objects, how
/// many.
fn asked_since(t: &TestGame, from: usize) -> Vec<(PlayerId, &'static str)> {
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

/// Resolves `spell`, cast by P0: who was asked what. `yes`: the answers to whether.
fn resolved(
    t: &mut TestGame,
    spell: &str,
    yes: &[(PlayerId, bool)],
) -> Vec<(PlayerId, &'static str)> {
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    t.lands(P0, "Plains", 1);
    let spell = t.hand(P0, spell);
    t.cast(P0, spell).go();
    for (p, yes) in yes {
        t.answer_yes(*p, *yes);
    }
    let from = t.asked().len();
    t.resolve();
    asked_since(t, from)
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
    let yes = [(P0, true), (P1, false), (P2, true)];
    let asked = resolved(&mut t, "Show and Tell", &yes);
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
    // Each is told what they decide about.
    let what = "You may put an artifact, creature, enchantment, or land card in your hand";
    let says =
        |d: &Decision| matches!(d, Decision::YesNo { prompt, .. } if prompt.starts_with(what));
    assert_eq!(t.asked().iter().filter(|(_, d)| says(d)).count(), 3);
}

/// Truce: "Each player may draw up to two cards. For each card less than two a player draws this
/// way, that player gains 2 life.": what P0's draw asks (Golgari Thug's dredge) comes after all
/// the players' choices. The life counts those who don't draw, all of them too. ("Each player
/// draws up to seven cards", Diminishing Returns, is one player's choice and draws after
/// another's by its ruling: `r_p047_wheels.rs`.)
#[test]
fn each_player_says_how_many_cards_they_draw_before_any_does() {
    cr!("101.4", "121.2c", "608.2c", "608.2e");
    let mut t = TestGame::new(3);
    t.graveyard(P0, "Golgari Thug");
    for (p, n) in [(P0, 2), (P1, 1)] {
        t.answer(p, DecisionKind::Number, Answer::Number(n));
    }
    let hands = [P0, P1, P2].map(|p| t.hand_size(p));
    let no_dredge = (P0, false);
    let yes = [(P0, true), (P1, true), (P2, false), no_dredge, no_dredge];
    let asked = resolved(&mut t, "Truce", &yes);
    let expected = [
        (P0, "whether"),
        (P0, "how many"),
        (P1, "whether"),
        (P1, "how many"),
        (P2, "whether"),
    ];
    assert_eq!(asked[..5], expected);
    assert!(asked.len() > 5 && asked[5..].iter().all(|(p, _)| *p == P0));
    let drawn = [P0, P1, P2].map(|p| t.hand_size(p));
    assert_eq!(drawn, [hands[0] + 2, hands[1] + 1, hands[2]]);
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 22, 24]);

    let mut t = TestGame::new(3);
    let asked = resolved(&mut t, "Truce", &[P0, P1, P2].map(|p| (p, false)));
    assert_eq!(asked, [P0, P1, P2].map(|p| (p, "whether")));
    assert_eq!([P0, P1, P2].map(|p| t.life(p)), [24; 3]);
}

/// Kamahl's Summons: "Each player may reveal any number of creature cards from their hand. Then
/// each player creates a 2/2 green Bear creature token for each card they revealed this way."
#[test]
fn no_card_is_revealed_before_all_have_chosen() {
    cr!("101.4", "101.4a", "608.2e", "701.20a");
    let mut t = TestGame::new(3);
    let cards = [P0, P1, P2].map(|p| ["Grizzly Bears", "Shorecomber Crab"].map(|n| t.hand(p, n)));
    for (p, n) in [(P0, 2), (P1, 1)] {
        let chosen = cards[p.idx()][..n].iter().map(|c| Entity::Object(*c));
        t.answer_choose(p, &chosen.collect::<Vec<_>>());
    }
    t.lands(P0, "Forest", 1);
    let yes = [(P0, true), (P1, true), (P2, false)];
    let asked = resolved(&mut t, "Kamahl's Summons", &yes);
    let expected = [
        (P0, "whether"),
        (P0, "which"),
        (P1, "whether"),
        (P1, "which"),
        (P2, "whether"),
    ];
    // (Then P0 orders the two tokens they create.)
    assert_eq!(asked[..5], expected);
    let bears = t.named_on_battlefield("Bear Token");
    let mut whose: Vec<_> = bears.iter().map(|b| t.obj_now(*b).controller).collect();
    whose.sort();
    assert_eq!(whose, [P0, P0, P1]);
}

/// Boldwyr Heavyweights: "When this creature enters, each opponent may search their library for a
/// creature card and put it onto the battlefield. ...": those who search look at their libraries
/// at the same time (CR 701.23i), once each opponent has decided whether to search.
#[test]
fn each_opponent_decides_whether_to_search_before_any_does() {
    cr!("101.4", "701.23i");
    let mut t = TestGame::new(4);
    for (p, yes) in [(P1, true), (P2, false), (P3, true)] {
        let bears = t.library_top(p, "Grizzly Bears");
        t.answer_choose(p, &[Entity::Object(bears)]);
        t.answer_yes(p, yes);
    }
    t.enter(P0, "Boldwyr Heavyweights");
    let from = t.asked().len();
    t.resolve_all();
    let asked = asked_since(&t, from);
    let whether = [P1, P2, P3].map(|p| (p, "whether"));
    assert_eq!(asked[..3], whether);
    assert_eq!(asked[3..], [P1, P3].map(|p| (p, "which")));
    let found = t.named_on_battlefield("Grizzly Bears");
    let mut whose: Vec<_> = found.iter().map(|b| t.obj_now(*b).controller).collect();
    whose.sort();
    assert_eq!(whose, [P1, P3]);
}
