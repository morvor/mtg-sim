//! CR 800.4i: information about a player who has left the game is the last known: the
//! permanents they controlled and the cards in their graveyard just before they left.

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

fn treasures(t: &TestGame) -> usize {
    t.named_on_battlefield("Treasure Token").len()
}

/// Cavern-Hoard Dragon ("Whenever this creature deals combat damage to a player, you create
/// a Treasure token for each artifact that player controls.") of P0's attacks P1, at 5 life.
fn dragon(setup: impl FnOnce(&mut TestGame), blocks: impl Fn(&TestGame) -> Vec<ObjectId>) -> usize {
    supported("Cavern-Hoard Dragon");
    let mut t = TestGame::new(3);
    let d = t.battlefield(P0, "Cavern-Hoard Dragon");
    t.g.players[1].life = 5;
    setup(&mut t);
    let blocks: Vec<_> = blocks(&t).into_iter().map(|b| (b, d)).collect();
    t.attack(&[(d, Entity::Player(P1))], &blocks);
    t.resolve_all();
    assert!(t.has_lost(P1));
    treasures(&t)
}

#[test]
fn a_departed_player_controlled_what_they_did_just_before_they_left() {
    cr!("800.4i", "800.4a", "608.2h");
    let none = |_: &TestGame| vec![];
    let two = |t: &mut TestGame| {
        t.battlefield(P1, "Sol Ring");
        t.battlefield(P1, "Sol Ring");
        // Not theirs, and not an artifact.
        t.battlefield(P2, "Sol Ring");
        t.battlefield(P1, "Grizzly Bears");
    };
    assert_eq!(dragon(two, none), 2);
}

#[test]
fn what_dies_in_the_same_check_was_still_theirs() {
    cr!("800.4i", "704.3", "702.19b");
    // Ornithopter blocks; the Dragon tramples over it. It's destroyed as its controller
    // loses the game: a single event.
    let two = |t: &mut TestGame| {
        t.g.players[1].life = 4;
        t.battlefield(P1, "Ornithopter");
        t.battlefield(P1, "Sol Ring");
    };
    let blocks = |t: &TestGame| t.named_on_battlefield("Ornithopter");
    assert_eq!(dragon(two, blocks), 2);
}

#[test]
fn a_stolen_permanent_counts_for_the_player_who_had_it_as_it_was() {
    cr!("800.4i", "800.4a");
    // P1 controls P2's Ornithopter, which goes back to P2 as P1 leaves.
    let mut t = TestGame::new(3);
    let d = t.battlefield(P0, "Cavern-Hoard Dragon");
    t.g.players[1].life = 5;
    let thopter = t.battlefield(P2, "Ornithopter");
    let bears = t.battlefield(P2, "Grizzly Bears");
    let torque = t.battlefield(P0, "Liquimetal Torque");
    let steal = t.battlefield(P1, "Steal Artifact");
    t.g.attach(steal, Entity::Object(thopter));
    let magic = t.battlefield(P1, "Control Magic");
    t.g.attach(magic, Entity::Object(bears));
    t.settle();
    assert_eq!(t.obj_now(thopter).controller, P1);
    assert_eq!(t.obj_now(bears).controller, P1);
    declare_attack(&mut t, d);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert!(t.has_lost(P1));
    assert_eq!(t.stack_len(), 1);
    assert_eq!(t.obj_now(thopter).controller, P2);
    // Grizzly Bears becomes an artifact only now, under P2's control: it wasn't one when P1
    // controlled it.
    t.activate(P0, torque, 1, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    assert!(t
        .obj_now(bears)
        .chars
        .card_types
        .contains(CardType::Artifact));
    assert_eq!(treasures(&t), 1);
}

#[test]
fn players_who_leave_together_each_had_what_they_took_from_the_other() {
    cr!("800.4i", "704.3", "800.4a");
    let mut t = TestGame::new(4);
    let d1 = t.battlefield(P0, "Cavern-Hoard Dragon");
    let d2 = t.battlefield(P0, "Cavern-Hoard Dragon");
    for (thief, owner) in [(P1, P2), (P2, P1)] {
        t.g.players[thief.idx()].life = 5;
        let ring = t.battlefield(owner, "Sol Ring");
        let steal = t.battlefield(thief, "Steal Artifact");
        t.g.attach(steal, Entity::Object(ring));
    }
    t.settle();
    t.attack(&[(d1, Entity::Player(P1)), (d2, Entity::Player(P2))], &[]);
    t.resolve_all();
    assert!(t.has_lost(P1) && t.has_lost(P2));
    assert_eq!(treasures(&t), 2);
}

#[test]
fn an_intervening_if_about_a_departed_player_looks_at_what_they_had() {
    cr!("800.4i", "603.4");
    ruling!(
        "Archaeomancer's Map",
        "If that opponent doesn't still control more lands than you at that time, the ability won't resolve."
    );
    supported("Archaeomancer's Map");
    // With one of P1's three lands destroyed in response, P1 still controls more than P0's
    // one; with two, not.
    for (destroyed, put) in [(0, true), (1, true), (2, false)] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Archaeomancer's Map");
        t.lands(P0, "Plains", 1);
        let plains = t.hand(P0, "Plains");
        let lands = t.lands(P1, "Forest", 2);
        t.enter(P1, "Forest");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        for l in &lands[..destroyed] {
            t.g.destroy(*l, None);
        }
        concede(&mut t, P1);
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.on_battlefield(plains), put, "{destroyed} destroyed");
    }
}

#[test]
fn a_departed_defending_players_cards_are_known_too() {
    cr!("800.4i", "508.5", "603.4");
    // "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number
    // of creature cards in defending player's graveyard."
    let animus = "The Long Reach of Night // Animus of Night's Reach";
    supported(animus);
    let mut t = TestGame::new(3);
    let saga = t.battlefield(P0, animus);
    mtg_engine::dfc::transform(&mut t.g, saga);
    t.settle();
    let a = t.g.current(saga);
    assert_eq!(t.pt(a), (0, 4));
    for c in ["Grizzly Bears", "Hill Giant", "Lightning Bolt"] {
        t.graveyard(P1, c);
    }
    attack_then_concede(&mut t, a);
    assert_eq!(t.pt(a), (2, 4));

    // "Whenever this creature attacks, if defending player has two or fewer cards in hand, it
    // gains flying until end of turn.": 2 cards as it attacks, 3 as P1 leaves.
    let reaper = "Reaper of Night // Harvest Fear";
    supported(reaper);
    for (drawn, flies) in [(0, true), (1, false)] {
        let mut t = TestGame::new(3);
        let r = t.battlefield(P0, reaper);
        t.hand(P1, "Forest");
        t.hand(P1, "Forest");
        declare_attack(&mut t, r);
        assert_eq!(t.stack_len(), 1);
        t.g.draw_cards(P1, drawn);
        concede(&mut t, P1);
        t.resolve_all();
        assert_eq!(t.obj_now(r).chars.has_keyword(KeywordKind::Flying), flies);
    }
}

#[test]
fn curses_attached_to_a_departed_player_are_counted() {
    cr!("800.4i", "303.4c", "704.5m");
    // "At the beginning of enchanted player's upkeep, any number of target players other than
    // that player each draw cards equal to the number of Curses attached to that player."
    supported("Curse of Surveillance");
    let mut t = TestGame::new(3);
    for c in ["Curse of Surveillance", "Curse of Verbosity"] {
        let c = t.battlefield(P0, c);
        t.g.attach(c, Entity::Player(P1));
    }
    t.settle();
    t.answer_targets(P0, &[Entity::Player(P0)]);
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let hand = t.hand_size(P0);
    concede(&mut t, P1);
    t.settle();
    // The Curses are attached to nobody now.
    assert!(t.in_graveyard(P0, "Curse of Surveillance"));
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
}

#[test]
fn a_creature_attacking_a_departed_player_counts_what_they_controlled() {
    cr!("800.4i", "506.4", "800.4e");
    // "Whenever Jurin attacks, each creature you control attacking a player gets +1/+0 until
    // end of turn for each creature that player controls." P1's leaving doesn't remove Jurin
    // from combat (506.4 lists what does), nor what it attacks: only the damage it would
    // assign to P1 isn't assigned (800.4e).
    supported("Jurin, Leading the Charge");
    let mut t = TestGame::new(3);
    let jurin = t.battlefield(P0, "Jurin, Leading the Charge");
    for _ in 0..3 {
        t.battlefield(P1, "Grizzly Bears");
    }
    t.battlefield(P2, "Grizzly Bears");
    attack_then_concede(&mut t, jurin);
    assert_eq!(t.pt(jurin), (7, 6));
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.life(P2), 20);
}

/// `a` attacks P1.
fn declare_attack(t: &mut TestGame, a: ObjectId) {
    t.advance_to(P0, Step::BeginningOfCombat);
    let v = vec![(a, Entity::Player(P1))];
    t.answer(P0, DecisionKind::Attackers, Answer::Attackers(v));
    t.advance_to(P0, Step::DeclareAttackers);
    t.settle();
}

/// `a` attacks P1, who concedes before its ability resolves.
fn attack_then_concede(t: &mut TestGame, a: ObjectId) {
    declare_attack(t, a);
    assert_eq!(t.stack_len(), 1);
    concede(t, P1);
    t.resolve_all();
}
