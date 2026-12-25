//! CR 800.4i: more abilities that ask about a player who has left the game: compared with "each
//! other player", as a creature's controller, after an effect made them lose, after a loss that
//! was replaced; a target who has left isn't asked about (CR 608.2b). CR 728.1, 730.4: players
//! who lost another game haven't lost this one.

use crate::r800_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::game::GameConfig;
use mtg_engine::subgame;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    assert!(card(name).is_fully_supported(), "{name}");
}

fn treasures(t: &TestGame) -> usize {
    t.named_on_battlefield("Treasure Token").len()
}

#[test]
fn a_departed_player_is_compared_with_each_other_player() {
    cr!("800.4i", "608.2h");
    ruling!(
        "Battle Angels of Tyr",
        "Each condition is checked as the triggered ability resolves"
    );
    // "... draw a card if that player has more cards in hand than each other player. Then you
    // create a Treasure token if that player controls more lands than each other player. Then
    // you gain 3 life if that player has more life than each other player."
    supported("Battle Angels of Tyr");
    for most in [true, false] {
        let mut t = TestGame::new(3);
        let a = t.battlefield(P0, "Battle Angels of Tyr");
        t.library_top(P0, "Island");
        t.g.players[1].life = 4;
        t.hand(P1, "Forest");
        t.battlefield(P1, "Forest");
        if !most {
            // P2 has as many.
            t.hand(P2, "Forest");
            t.battlefield(P2, "Forest");
        }
        let hand = t.hand_size(P0);
        // No myriad token.
        t.answer_yes(P0, false);
        t.attack(&[(a, Entity::Player(P1))], &[]);
        t.resolve_all();
        assert!(t.has_lost(P1));
        let n = most as usize;
        assert_eq!(
            (t.hand_size(P0) - hand, treasures(&t), t.life(P0)),
            (n, n, 20)
        );
    }
}

#[test]
fn a_departed_creatures_controller_controlled_what_they_did() {
    cr!("800.4i", "608.2h");
    // "When this Aura enters, remove enchanted creature from combat. Then draw a card for each
    // tapped creature its controller controls."
    supported("Observed Stasis");
    let mut t = TestGame::new(3);
    for (p, tapped) in [(P1, true), (P1, true), (P1, false), (P2, true)] {
        let c = t.battlefield(p, "Grizzly Bears");
        t.g.objects[c.0 as usize].tapped = tapped;
    }
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    let bears = t.named_on_battlefield("Grizzly Bears")[0];
    t.lands(P0, "Island", 4);
    let stasis = t.hand(P0, "Observed Stasis");
    t.cast(P0, stasis).target(bears).go();
    t.g.resolve_top();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    concede(&mut t, P1);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0) - hand, 2);
}

#[test]
fn a_player_an_effect_makes_lose_had_what_they_had_taken_too() {
    cr!("800.4i", "800.4a", "104.3e");
    // "Whenever Phage deals combat damage to a player, that player loses the game." P1 has
    // P2's Ornithopter.
    supported("Phage the Untouchable");
    let mut t = TestGame::new(3);
    let phage = t.battlefield(P0, "Phage the Untouchable");
    let dragon = t.battlefield(P0, "Cavern-Hoard Dragon");
    let thopter = t.battlefield(P2, "Ornithopter");
    let steal = t.battlefield(P1, "Steal Artifact");
    t.g.attach(steal, Entity::Object(thopter));
    t.settle();
    t.advance_to(P0, Step::BeginningOfCombat);
    let attack = vec![(phage, Entity::Player(P1)), (dragon, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
    // Phage's ability resolves first.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.g.resolve_top();
    t.settle();
    assert!(t.has_lost(P1) && treasures(&t) == 0);
    assert_eq!(t.obj_now(thopter).controller, P2);
    t.resolve_all();
    assert_eq!(treasures(&t), 1);
}

#[test]
fn what_a_player_whose_loss_was_replaced_had_is_forgotten() {
    cr!("800.4i", "614.6");
    // Lich's Mirror shuffles P1's three Sol Rings away instead of the loss; when they do lose
    // later, they have an Ornithopter.
    supported("Lich's Mirror");
    let mut t = TestGame::new(3);
    let d = t.battlefield(P0, "Cavern-Hoard Dragon");
    t.battlefield(P1, "Lich's Mirror");
    for _ in 0..3 {
        t.battlefield(P1, "Sol Ring");
    }
    t.g.players[1].life = 0;
    t.settle();
    assert!(!t.has_lost(P1) && t.named_on_battlefield("Sol Ring").is_empty());
    t.battlefield(P1, "Ornithopter");
    t.g.players[1].life = 5;
    t.attack(&[(d, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(t.has_lost(P1));
    assert_eq!(treasures(&t), 1);
}

#[test]
fn a_target_player_who_has_left_isnt_asked_about() {
    cr!("608.2b", "800.4a");
    ruling!(
        "Call the Coppercoats",
        "Any target opponents that are no longer legal targets by the time Call the Coppercoats resolves won't have their creatures counted"
    );
    supported("Call the Coppercoats");
    let mut t = TestGame::new(4);
    for p in [P1, P1, P1, P2] {
        t.battlefield(p, "Grizzly Bears");
    }
    t.lands(P0, "Plains", 5);
    let spell = t.hand(P0, "Call the Coppercoats");
    t.cast(P0, spell)
        .targets(&[Entity::Player(P1), Entity::Player(P2)])
        .go();
    concede(&mut t, P1);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Human Soldier Token").len(), 1);
}

/// Four players, of whom P2 and P3 have lost the game.
fn two_have_lost() -> TestGame {
    let mut t = TestGame::with_config(
        4,
        GameConfig {
            skip_mulligans: true,
            ..Default::default()
        },
    );
    t.set_step(P0, Step::PrecombatMain);
    concede(&mut t, P2);
    concede(&mut t, P3);
    t
}

/// Whether Hot Pursuit ("At the beginning of combat on your turn, if two or more players have
/// lost the game, gain control of all goaded and/or suspected creatures until end of turn.")
/// triggers, and what Rampant Frogantua gets ("+10/+10 for each player who has lost the game").
fn lost(t: &mut TestGame) -> (usize, i32) {
    let f = t.battlefield(P0, "Rampant Frogantua");
    t.battlefield(P0, "Hot Pursuit");
    t.set_step(P0, Step::PrecombatMain);
    t.settle();
    let power = t.pt(f).0 - 3;
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    (t.stack_len(), power)
}

#[test]
fn players_who_lost_before_a_restart_or_outside_a_subgame_didnt_lose_the_new_game() {
    cr!("728.1", "730.1a", "730.4");
    supported("Hot Pursuit");
    supported("Rampant Frogantua");
    assert_eq!(lost(&mut two_have_lost()), (1, 20));
    // Karn Liberated restarts the game.
    let mut t = two_have_lost();
    let karn = t.battlefield(P0, "Karn Liberated");
    let loyalty = &mut t.g.objects[karn.0 as usize].counters;
    loyalty.insert("loyalty".into(), 14);
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
    assert_eq!(lost(&mut t), (0, 0));
    // Shahrazad's subgame.
    let mut t = two_have_lost();
    let sub = subgame::begin(&mut t.g);
    let mut s = TestGame {
        g: sub.game,
        script: t.script.clone(),
    };
    s.g.start();
    assert!(!s.g.player(P3).in_game());
    assert_eq!(lost(&mut s), (0, 0));
}
