//! CR 800.4a, 603.6c: a permanent that leaves the game with its owner leaves the battlefield.
//! What asks about it sees it as it last existed there (CR 603.10a, 608.2h), as for a
//! permanent that went to another zone: a permanent, under the control of the player who
//! controlled it, attacking, with the counters it had. (The engine used to look for it on the
//! battlefield, where it no longer is, and took its owner for its controller.)

use super::r800_common::*;
use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::ability::{Duration, Effect, PlayerRef, Sel};
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `to` gains control of a permanent, for as long as they're in the game.
fn lend(t: &mut TestGame, to: PlayerId, id: ObjectId) {
    let gain = Effect::GainControl {
        what: Sel::Target(0),
        who: PlayerRef::You,
        duration: Duration::Permanent,
    };
    apply(t, to, gain, &[id]);
    assert_eq!(t.obj_now(id).controller, to);
}

#[test]
fn a_permanent_leaving_with_its_owner_is_seen_as_it_last_existed() {
    cr!("603.6c", "603.10a", "608.2h", "800.4a");
    for card in ["Super Shredder", "Nikara, Lair Scavenger", "The Ozolith"] {
        supported(card);
    }
    // P0 controls P2's Grizzly Bears, with a +1/+1 counter on them; P2 keeps an Ornithopter.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let shredder = t.battlefield(P0, "Super Shredder");
    let ozolith = t.battlefield(P0, "The Ozolith");
    for p in [P0, P1] {
        t.battlefield(p, "Nikara, Lair Scavenger");
        t.library_top(p, "Island");
    }
    let bears = t.battlefield(P2, "Grizzly Bears");
    t.battlefield(P2, "Ornithopter");
    lend(&mut t, P0, bears);
    t.g.add_counters(Entity::Object(bears), "+1/+1", 1, None);
    t.set_step(P0, Step::PrecombatMain);
    let hands = [P0, P1].map(|p| t.hand_size(p));
    concede(&mut t, P2);
    t.resolve_all();
    let log = t.dump_log();
    // "Whenever another permanent leaves the battlefield": both of them.
    assert_eq!(t.counters(shredder, "+1/+1"), 2, "{log}");
    // "Whenever a creature you control leaves the battlefield, if it had counters on it, put
    // those counters on The Ozolith."
    assert_eq!(t.counters(ozolith, "+1/+1"), 1, "{log}");
    // "Whenever another creature you control leaves the battlefield, if it had one or more
    // counters on it, you draw a card and you lose 1 life": P0's Nikara only.
    assert_eq!([P0, P1].map(|p| t.life(p)), [19, 20], "{log}");
    assert_eq!(
        [P0, P1].map(|p| t.hand_size(p)),
        [hands[0] + 1, hands[1]],
        "{log}"
    );
}

#[test]
fn a_permanent_that_left_the_game_left_the_battlefield_under_its_controllers_control() {
    cr!("603.6c", "800.4a");
    ruling!(
        "Airdrop Aeronauts",
        "Revolt abilities don't care why the permanent left the battlefield, who caused it to move, or where it moved to."
    );
    supported("Airdrop Aeronauts");
    // "Revolt — When this creature enters, if a permanent left the battlefield under your
    // control this turn, you gain 5 life."
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let bears = t.battlefield(P2, "Grizzly Bears");
    lend(&mut t, P0, bears);
    t.set_step(P0, Step::PrecombatMain);
    concede(&mut t, P2);
    for p in [P0, P1] {
        t.enter(p, "Airdrop Aeronauts");
        t.resolve_all();
    }
    assert_eq!([P0, P1].map(|p| t.life(p)), [25, 20], "{}", t.dump_log());
}

#[test]
fn another_players_ability_stays_as_its_source_leaves_with_its_owner() {
    cr!("113.7a", "113.8", "608.2h", "800.4a");
    supported("Prodigal Pyromancer");
    // "{T}: This creature deals 1 damage to any target." P0 activates it of P2's Pyromancer,
    // and P2 of P0's, which each of them controls; then P2 leaves the game. P0's ability
    // resolves, although its source is gone; P2's ceased to exist, although its source is P0's.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let theirs = t.battlefield(P2, "Prodigal Pyromancer");
    let mine = t.battlefield(P0, "Prodigal Pyromancer");
    lend(&mut t, P0, theirs);
    lend(&mut t, P2, mine);
    t.set_step(P0, Step::PrecombatMain);
    for (p, source) in [(P0, theirs), (P2, mine)] {
        t.g.objects[source.0 as usize].summoning_sick = false;
        let ability = t.activate(p, source, 0, &[Entity::Player(P1)]);
        assert!(ability.is_ok(), "{ability:?}");
    }
    assert_eq!(t.stack_len(), 2);
    concede(&mut t, P2);
    assert_eq!(t.stack_len(), 1);
    assert!(!t.on_battlefield(theirs) && t.on_battlefield(mine));
    t.resolve_all();
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
}

#[test]
fn an_attacking_token_leaving_with_its_owner_was_attacking() {
    cr!("506.4", "603.6c", "608.2h", "800.4a");
    supported("Zurgo Stormrender");
    // "Whenever a creature token you control leaves the battlefield, draw a card if it was
    // attacking. Otherwise, each opponent loses 1 life." P0 controls two of P2's Goblins:
    // one attacks P1 and the other doesn't.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    t.battlefield(P0, "Zurgo Stormrender");
    for _ in 0..3 {
        t.library_top(P0, "Island");
    }
    t.set_step(P2, Step::PrecombatMain);
    cast_resolve(&mut t, P2, "Dragon Fodder", &[]);
    let goblins = t.named_on_battlefield("Goblin Token");
    assert_eq!(goblins.len(), 2);
    for g in &goblins {
        lend(&mut t, P0, *g);
    }
    t.advance_to(P0, Step::BeginningOfCombat);
    declare(&mut t, &[(goblins[0], Entity::Player(P1))]);
    go_to(&mut t, Step::DeclareAttackers);
    let hand = t.hand_size(P0);
    concede(&mut t, P2);
    t.resolve_all();
    let log = t.dump_log();
    assert_eq!(t.hand_size(P0), hand + 1, "{log}");
    assert_eq!(t.life(P1), 19, "{log}");
}
