//! CR 121.7: the card draws a replacement effect makes ("If you would lose the game, instead
//! draw seven cards ...") happen after the parts of the event that weren't replaced. For a
//! loss that is a state-based action, that's the rest of the check (CR 704.3, a single
//! event): a creature dying in it isn't there any more as the cards are drawn, nor is one
//! controlled by a player who lost in it.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_data::{cr, interp, ruling};
use mtg_engine::decision::Answer;
use mtg_engine::game::{GameConfig, GameResult};
use mtg_engine::testing::{DecisionKind, TestGame, P0, P1, P2, P3};
use mtg_engine::turn::Step;
use mtg_engine::types::{counters, Entity};

/// P1's Razorkin Needlehead ("Whenever an opponent draws a card, this creature deals 1
/// damage to them") and P0, at 2 life, are dealt 2 damage by P0's Earthquake.
fn earthquake(t: &mut TestGame) {
    t.library_top(P0, "Forest");
    t.battlefield(P1, "Razorkin Needlehead");
    for _ in 0..9 {
        t.library_top(P0, "Forest");
    }
    t.g.players[P0.idx()].life = 2;
    t.lands(P0, "Mountain", 3);
    let quake = t.hand(P0, "Earthquake");
    t.cast(P0, quake).x(2).go();
    t.resolve_all();
}

#[test]
fn stunning_reversal_draws_after_the_creatures_dying_with_its_player() {
    cr!("121.7", "704.3", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    ruling!(
        "Stunning Reversal",
        "Stunning Reversal’s effect applies any time you would lose the game, even if you’re not losing due to your life total being 0 or less."
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 4);
    let reversal = t.hand(P0, "Stunning Reversal");
    t.cast(P0, reversal).go();
    t.resolve_all();
    let hand = t.hand_size(P0);
    earthquake(&mut t);
    // The Needlehead died in the check that replaced P0's loss: it saw none of the draws.
    assert!(t.in_graveyard(P1, "Razorkin Needlehead"));
    assert_eq!(t.hand_size(P0), hand + 7);
    assert!(!t.has_lost(P0), "{}", t.dump_log());
    assert_eq!(t.life(P0), 1);
}

#[test]
fn lichs_mirror_shuffles_with_the_check_and_draws_after_it() {
    // "... instead shuffle your hand, your graveyard, and all permanents you own into your
    // library, then draw seven cards": the shuffle is part of the event, the draws aren't.
    cr!("121.7", "704.3", "614.6");
    interp!("replacing-instructions-run-as-the-effect-applies");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lich's Mirror");
    earthquake(&mut t);
    assert!(t.in_graveyard(P1, "Razorkin Needlehead"));
    assert_eq!(t.hand_size(P0), 7);
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
}

#[test]
fn lichs_mirrors_player_is_at_20_life_whatever_happened_instead_of_a_draw() {
    // "... then draw seven cards and your life total becomes 20", with Words of Worship's "The
    // next time you would draw a card this turn, you gain 5 life instead." for one of them.
    cr!("119.5", "608.2c");
    ruling!(
        "Lich's Mirror",
        "For your life total to become 20, you actually gain or lose the necessary amount of life."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lich's Mirror");
    let words = t.battlefield(P0, "Words of Worship");
    t.lands(P0, "Wastes", 9);
    t.activate(P0, words, 0, &[]).expect("Words of Worship");
    t.resolve_all();
    t.g.players[P0.idx()].life = 0;
    t.settle();
    assert_eq!(t.hand_size(P0), 6, "{}", t.dump_log());
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
}

/// Twelve cards in P0's library, and P1's Narset, Parter of Veils ("Each opponent can't
/// draw more than one card each turn"): P0 can draw more only once P1 has left the game.
fn narset(t: &mut TestGame) {
    supported("Narset, Parter of Veils");
    for _ in 0..12 {
        t.library_top(P0, "Forest");
    }
    t.battlefield(P1, "Narset, Parter of Veils");
}

#[test]
fn the_draws_come_after_another_player_lost_in_the_same_check() {
    cr!("121.7", "704.3", "800.4a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    let mut t = TestGame::new(3);
    narset(&mut t);
    cast_resolve(&mut t, P0, "Stunning Reversal", &[]);
    let hand = t.hand_size(P0);
    t.g.players[P0.idx()].life = 0;
    t.g.players[P1.idx()].life = 0;
    t.settle();
    t.resolve_all();
    // P1 lost and left, with Narset, before P0's seven draws.
    assert!(t.has_lost(P1) && !t.has_lost(P0), "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), hand + 7);
    assert_eq!(t.life(P0), 1);
    assert_eq!(t.g.result, None);
}

/// P0's Triskaidekaphobia trigger, "Each player with exactly 13 life loses the game, then
/// each player gains 1 life", is on the stack; P0 and P1 are at 13 life.
fn thirteen(t: &mut TestGame) {
    supported("Triskaidekaphobia");
    t.battlefield(P0, "Triskaidekaphobia");
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.set_step(P2, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.g.players[P0.idx()].life = 13;
    t.g.players[P1.idx()].life = 13;
}

#[test]
fn the_draws_come_after_another_player_lost_to_the_same_effect() {
    cr!("121.7", "104.4a", "800.4a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    let mut t = TestGame::new(3);
    narset(&mut t);
    thirteen(&mut t);
    // (In response to the trigger: "this turn".)
    t.lands(P0, "Swamp", 4);
    let reversal = t.hand(P0, "Stunning Reversal");
    t.g.turn.priority = Some(P0);
    t.cast(P0, reversal).go();
    t.resolve();
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert!(t.has_lost(P1) && !t.has_lost(P0), "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), hand + 7);
    // (1 life from Stunning Reversal, then 1 life each from the trigger.)
    assert_eq!((t.life(P0), t.life(P2)), (2, 21));
}

#[test]
fn draws_that_replace_what_a_replaced_loss_does_come_after_the_other_losses_too() {
    // Exquisite Archangel's "your life total becomes equal to your starting life total" is
    // a life gain (CR 119.5) that Nefarious Lich's "If you would gain life, draw that many
    // cards instead" replaces.
    cr!("121.7", "616.2", "119.5", "104.4a");
    supported("Nefarious Lich");
    let mut t = TestGame::new(3);
    narset(&mut t);
    t.battlefield(P0, "Exquisite Archangel");
    t.battlefield(P0, "Nefarious Lich");
    thirteen(&mut t);
    t.resolve_all();
    assert!(t.has_lost(P1) && !t.has_lost(P0), "{}", t.dump_log());
    assert!(t.in_exile("Exquisite Archangel"));
    // 20 - 13 cards instead of the life, then one instead of the trigger's 1 life.
    assert_eq!((t.life(P0), t.hand_size(P0)), (13, 8), "{}", t.dump_log());
}

#[test]
fn draws_that_replace_what_a_replaced_death_does_come_after_a_loss_in_the_same_check() {
    // The Darkness Crystal: "If a nontoken creature an opponent controls would die, instead
    // exile it and you gain 2 life." Nefarious Lich has P0 draw two cards instead of the 2
    // life. P1, whose Grizzly Bears dies, controls Notion Thief ("If an opponent would draw a
    // card except the first one they draw in each of their draw steps, instead that player
    // skips that draw and you draw a card."): if P1 loses in the same check, both have left
    // the game before the draws.
    cr!("121.7", "616.2", "704.3", "800.4a");
    interp!("replacing-instructions-run-as-the-effect-applies");
    supported("The Darkness Crystal");
    supported("Nefarious Lich");
    supported("Notion Thief");
    for p1_loses in [false, true] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "The Darkness Crystal");
        t.battlefield(P0, "Nefarious Lich");
        t.battlefield(P1, "Notion Thief");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.objects[bears.0 as usize].damage = 2;
        if p1_loses {
            t.g.players[P1.idx()].life = 0;
        }
        t.settle();
        assert_eq!(t.has_lost(P1), p1_loses);
        let drew = if p1_loses { (2, 0) } else { (0, 2) };
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), drew, "{}", t.dump_log());
    }
}

#[test]
fn a_stolen_notion_thief_is_its_owners_again_as_the_draws_come_after_its_controllers_loss() {
    // As above, but the Notion Thief is P2's, which P1 gained control of for good: that effect
    // ends as P1 leaves the game, so P2 draws the cards in P0's place. One that entered under
    // P1's control is exiled, and P0 draws them.
    cr!("121.7", "704.3", "800.4a", "109.5");
    interp!("replacing-instructions-run-as-the-effect-applies");
    for entered_under_p1 in [false, true] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "The Darkness Crystal");
        t.battlefield(P0, "Nefarious Lich");
        t.set_step(P1, Step::PrecombatMain);
        let (thief, spell) = if entered_under_p1 {
            // "Put target creature card from a graveyard onto the battlefield under your
            // control. ..."
            t.lands(P1, "Swamp", 1);
            (t.graveyard(P2, "Notion Thief"), t.hand(P1, "Reanimate"))
        } else {
            // "When this creature enters, gain control of target permanent."
            t.lands(P1, "Island", 7);
            let thief = t.battlefield(P2, "Notion Thief");
            (thief, t.hand(P1, "Agent of Treachery"))
        };
        t.answer_targets(P1, &[Entity::Object(thief)]);
        t.cast(P1, spell).go();
        t.resolve_all();
        let thief = t.g.current(thief);
        assert_eq!(t.g.obj(thief).controller, P1, "{}", t.dump_log());
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.g.objects[bears.0 as usize].damage = 2;
        t.g.players[P1.idx()].life = 0;
        t.settle();
        assert!(t.has_lost(P1));
        let drew = if entered_under_p1 { (2, 0) } else { (0, 2) };
        assert_eq!((t.hand_size(P0), t.hand_size(P2)), drew, "{}", t.dump_log());
        assert_eq!(t.g.is_live(thief), !entered_under_p1);
    }
}

#[test]
fn no_cards_are_drawn_once_everyone_else_has_lost() {
    cr!("104.1", "104.2a", "121.7");
    ruling!(
        "Stunning Reversal",
        "you win the game as soon as everyone else has lost the game"
    );
    let mut t = TestGame::new(2);
    narset(&mut t);
    cast_resolve(&mut t, P0, "Stunning Reversal", &[]);
    let hand = t.hand_size(P0);
    t.g.players[P0.idx()].life = 0;
    t.g.players[P1.idx()].life = 0;
    t.settle();
    assert_eq!(t.g.result, Some(GameResult::Win(vec![P0])));
    assert_eq!(t.hand_size(P0), hand, "{}", t.dump_log());
}

#[test]
fn players_saved_at_the_same_time_draw_in_turn_order() {
    cr!("121.2c", "121.7");
    supported("Lich's Mirror");
    for (active, other) in [(P0, P1), (P1, P0)] {
        let mut t = TestGame::new(3);
        t.set_step(active, Step::PrecombatMain);
        for p in [P0, P1] {
            for _ in 0..8 {
                t.library_top(p, "Forest");
            }
            t.battlefield(p, "Lich's Mirror");
            t.g.players[p.idx()].life = 0;
        }
        t.settle();
        let drew = t.g.history.drawn.iter().map(|c| t.g.obj(*c).owner);
        let order = [[active; 7], [other; 7]].concat();
        assert_eq!(drew.collect::<Vec<_>>(), order, "{}", t.dump_log());
    }
}

#[test]
fn what_the_draws_do_is_an_event_of_its_own_after_the_checks() {
    // Moonshadow, "Whenever one or more permanent cards are put into your graveyard from
    // anywhere while this creature has a -1/-1 counter on it", sees a creature dying in the
    // check, and then each draw that Underrealm Lich replaces ("look at the top three cards
    // of your library, then put one into your hand and the rest into your graveyard").
    cr!("121.7", "704.3", "121.2", "603.2c");
    ruling!(
        "Underrealm Lich",
        "If an effect instructs you to draw multiple cards, each draw is performed—and replaced by Underrealm Lich's ability—one at a time."
    );
    supported("Moonshadow");
    supported("Underrealm Lich");
    let mut t = TestGame::new(2);
    for _ in 0..30 {
        t.library_top(P0, "Forest");
    }
    let moonshadow = t.battlefield(P0, "Moonshadow");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Underrealm Lich");
    cast_resolve(&mut t, P0, "Stunning Reversal", &[]);
    for (c, n) in [(moonshadow, 1), (bears, 5)] {
        let counters = &mut t.g.objects[c.0 as usize].counters;
        counters.insert(counters::MINUS1.into(), n);
    }
    t.g.dirty = true;
    t.g.players[P0.idx()].life = 0;
    t.settle();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert_eq!(t.life(P0), 1, "{}", t.dump_log());
    assert_eq!(t.stack_len(), 8, "{}", t.dump_log());
}

#[test]
fn a_teams_draws_come_after_the_rest_of_the_check() {
    cr!("121.7", "704.3", "810.8a");
    ruling!(
        "Lich's Mirror",
        "Instead, you'll do what Lich's Mirror says and your teammate won't do anything."
    );
    let mut t = TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]));
    for _ in 0..12 {
        t.library_top(P1, "Forest");
    }
    t.battlefield(P1, "Lich's Mirror");
    let needle = t.battlefield(P3, "Razorkin Needlehead");
    t.g.objects[needle.0 as usize].damage = 2;
    for p in [P0, P1] {
        t.g.players[p.idx()].life = 0;
    }
    t.settle();
    t.resolve_all();
    assert!(!t.has_lost(P0) && !t.has_lost(P1), "{}", t.dump_log());
    assert!(t.in_graveyard(P3, "Razorkin Needlehead"));
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 7));
}
