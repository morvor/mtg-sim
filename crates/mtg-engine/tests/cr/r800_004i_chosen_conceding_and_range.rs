//! CR 800.4i: the last known information about a player who conceded includes the permanents
//! of other players they controlled, and it's known with a limited range of influence too. A
//! static ability about "the chosen player" finds nothing once that player has left the game,
//! as the rulings of cards of that design say.

use crate::r800_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    assert!(card(name).is_fully_supported(), "{name}");
}

#[test]
fn a_conceding_player_controlled_what_they_had_taken_too() {
    cr!("800.4i", "800.4a", "104.3a");
    // "Whenever this creature deals combat damage to a player, you create a Treasure token for
    // each artifact that player controls." P1 has a Sol Ring and P2's Ornithopter.
    supported("Cavern-Hoard Dragon");
    let mut t = TestGame::new(3);
    let d = t.battlefield(P0, "Cavern-Hoard Dragon");
    t.battlefield(P1, "Sol Ring");
    let thopter = t.battlefield(P2, "Ornithopter");
    let steal = t.battlefield(P1, "Steal Artifact");
    t.g.attach(steal, Entity::Object(thopter));
    t.settle();
    assert_eq!(t.obj_now(thopter).controller, P1);
    t.advance_to(P0, Step::BeginningOfCombat);
    let attack = vec![(d, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    concede(&mut t, P1);
    assert_eq!(t.obj_now(thopter).controller, P2);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Treasure Token").len(), 2);
}

#[test]
fn a_departed_player_who_was_in_range_is_still_known() {
    cr!("800.4i", "801.2c", "608.2h");
    // "Whenever this creature attacks, if defending player has two or fewer cards in hand, it
    // gains flying until end of turn." P1 is next to P0 as the turn begins.
    supported("Reaper of Night");
    for (cards, flies) in [(2, true), (3, false)] {
        let mut t = ranged(5, 1);
        let r = t.battlefield(P0, "Reaper of Night");
        t.hand(P1, "Forest");
        t.hand(P1, "Forest");
        t.advance_to(P0, Step::BeginningOfCombat);
        let attack = vec![(r, Entity::Player(P1))];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
        t.advance_to(P0, Step::DeclareAttackers);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.g.draw_cards(P1, cards - 2);
        concede(&mut t, P1);
        t.resolve_all();
        let flying = t.obj_now(r).chars.has_keyword(KeywordKind::Flying);
        assert_eq!(flying, flies, "{cards} cards");
    }
}

#[test]
fn a_static_ability_about_the_chosen_player_finds_nothing_once_they_have_left() {
    cr!("800.4a", "704.5f");
    interp!("the-chosen-player-has-nothing-once-they-leave");
    ruling!(
        "Entropic Specter",
        "It becomes 0/0 if the chosen player leaves the game."
    );
    ruling!(
        "Sewer Nemesis",
        "If the chosen player leaves the game, Sewer Nemesis's power and toughness each become 0."
    );
    // "... equal to the number of cards in the chosen player's hand / graveyard", "... equal to
    // the number of nonbasic lands the chosen player controls."
    for name in ["Entropic Specter", "Sewer Nemesis", "Skyshroud War Beast"] {
        supported(name);
        let mut t = TestGame::new(3);
        for _ in 0..3 {
            t.hand(P1, "Forest");
            t.graveyard(P1, "Forest");
            t.battlefield(P1, "Taiga");
        }
        t.answer_choose(P0, &[Entity::Player(P1)]);
        let c = t.enter(P0, name);
        t.settle();
        assert_eq!(t.pt(c), (3, 3), "{name}");
        concede(&mut t, P1);
        t.settle();
        assert!(!t.on_battlefield(c), "{name}: {:?}", t.pt(c));
    }
}

#[test]
fn nyxathid_is_as_printed_once_the_chosen_player_has_left() {
    cr!("800.4a");
    interp!("the-chosen-player-has-nothing-once-they-leave");
    ruling!(
        "Nyxathid",
        "if the chosen player leaves the game, Nyxathid's second ability simply won't do anything anymore"
    );
    supported("Nyxathid");
    let mut t = TestGame::new(3);
    for _ in 0..3 {
        t.hand(P1, "Forest");
    }
    t.answer_choose(P0, &[Entity::Player(P1)]);
    let c = t.enter(P0, "Nyxathid");
    t.settle();
    assert_eq!(t.pt(c), (4, 4));
    concede(&mut t, P1);
    t.settle();
    assert_eq!(t.pt(c), (7, 7));
}

#[test]
fn an_enchantment_about_the_chosen_players_permanents_ends_as_they_leave() {
    cr!("800.4a", "603.8");
    interp!("the-chosen-player-has-nothing-once-they-leave");
    // "White creatures get +2/+1 as long as the chosen player controls a nontoken permanent of
    // the chosen color. When the chosen player controls no nontoken permanents of the chosen
    // color, sacrifice this enchantment."
    supported("Jihad");
    let mut t = TestGame::new(3);
    t.battlefield(P1, "White Knight");
    let mine = t.battlefield(P0, "White Knight");
    let jihad = t.battlefield(P0, "Jihad");
    let choices = &mut t.g.objects[jihad.0 as usize].choices;
    choices.color = Some(Color::White);
    choices.player = Some(P1);
    t.g.dirty = true;
    t.settle();
    assert_eq!(t.pt(mine), (4, 3));
    concede(&mut t, P1);
    t.settle();
    assert_eq!(t.pt(mine), (2, 2));
    t.resolve_all();
    assert!(!t.on_battlefield(jihad));
}
