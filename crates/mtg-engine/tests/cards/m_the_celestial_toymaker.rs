//! The Celestial Toymaker (formerly hand-written; compiled by `src/oracle/patterns/history_piles_guesses.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn opponents_lose_2_life_for_each_spell_that_made_piles() {
    cr!("700.3");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Celestial Toymaker");
    // Fact or Fiction: "Reveal the top five cards of your library. An opponent separates
    // those cards into two piles. ..."
    t.lands(P0, "Island", 8);
    for _ in 0..2 {
        let f = t.hand(P0, "Fact or Fiction");
        t.cast(P0, f).go();
        t.resolve_all();
    }
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
}

#[test]
fn nothing_without_piles() {
    cr!("603.2b");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Celestial Toymaker");
    t.lands(P0, "Island", 3);
    // A spell that divides cards, but not into piles ("Look at the top three cards of your
    // library. Put one of them into your hand and the rest into your graveyard."), and an
    // ability that has nobody guess ("Scry 2.").
    let planning = t.hand(P0, "Strategic Planning");
    t.cast(P0, planning).go();
    t.resolve_all();
    let ball = t.battlefield(P0, "Crystal Ball");
    t.activate(P0, ball, 0, &[]).unwrap();
    t.resolve_all();
    // The Toymaker's ability triggers all the same, and counts neither.
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
}

#[test]
fn opponents_lose_2_life_for_an_ability_that_made_a_player_guess() {
    cr!("603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Celestial Toymaker");
    // Liar's Pendulum: "{2}, {T}: Choose a card name. Target opponent guesses whether a
    // card with that name is in your hand. ..."
    let pendulum = t.battlefield(P0, "Liar's Pendulum");
    t.lands(P0, "Island", 2);
    t.activate(P0, pendulum, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn its_own_attack_ability_grouping_cards_into_piles_counts() {
    cr!("700.3", "508.3a");
    // Its first ability ("Exile any number of them in a face-down pile and the rest in a
    // face-up pile.") groups cards into piles: at the end step P1 loses 2 life for it.
    let mut t = TestGame::new(2);
    let toymaker = t.battlefield(P0, "The Celestial Toymaker");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(toymaker, Entity::Player(P1))], &[]);
    t.resolve_all();
    // After combat damage.
    t.advance_to(P0, Step::PostcombatMain);
    let life = t.life(P1);
    assert!(life < 20, "the Toymaker dealt combat damage");
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.life(P1), life - 2);
}
