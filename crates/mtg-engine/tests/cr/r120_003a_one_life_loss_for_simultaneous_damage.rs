//! CR 120.3a, 120.4c-d: all the damage dealt to a player at the same time makes them lose
//! life once, the total (register `damage-life-loss-per-source`, decided by the user on
//! Dec 23), while life gained from lifelink is one event for each source (CR 119.9,
//! 702.15e).

use crate::r603_audit_common::supported;
use mtg_engine::events::Event;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The life `p` lost this turn, one number for each life loss event.
fn losses(t: &TestGame, p: PlayerId) -> Vec<u32> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::LifeLost { player, amount, .. } if *player == p => Some(*amount),
            _ => None,
        })
        .collect()
}

/// P0 attacks P1 with creatures of these names, unblocked, and everything resolves.
fn swing(t: &mut TestGame, names: &[&str]) {
    let attackers: Vec<(ObjectId, Entity)> = names
        .iter()
        .map(|n| (t.battlefield(P0, n), Entity::Player(P1)))
        .collect();
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&attackers, &[]);
    t.resolve_all();
}

#[test]
fn ob_nixilis_adds_up_the_combat_damage_dealt_to_an_opponent() {
    cr!("120.3a", "510.2", "603.2c");
    interp!("damage-life-loss-per-source");
    ruling!(
        "Ob Nixilis, Captive Kingpin",
        "if three 1/1 creatures deal combat damage to an opponent, that player loses 3 life. Ob Nixilis's ability won't trigger."
    );
    supported("Ob Nixilis, Captive Kingpin");
    // One 1/1 creature: P1 loses exactly 1 life, and Ob Nixilis gets a counter. Three:
    // P1 loses 3 life at once.
    for (attackers, counters) in [(1, 1), (3, 0)] {
        let mut t = TestGame::new(2);
        let ob = t.battlefield(P0, "Ob Nixilis, Captive Kingpin");
        t.library_top(P0, "Island");
        swing(&mut t, &vec!["Llanowar Elves"; attackers]);
        assert_eq!(losses(&t, P1), vec![attackers as u32]);
        assert_eq!(t.counters(ob, counters::PLUS1), counters);
    }
}

#[test]
fn ob_nixilis_triggers_for_the_opponent_who_loses_exactly_1_whatever_another_loses() {
    cr!("603.2c", "120.3a", "510.2");
    ruling!(
        "Ob Nixilis, Captive Kingpin",
        "Ob Nixilis's last ability will trigger if an opponent is dealt exactly 1 damage"
    );
    // A 2/2 hits P1 and a 1/1 P2 at once: "one or more opponents" is P2.
    let mut t = TestGame::with_config(3, GameConfig::free_for_all());
    let ob = t.battlefield(P0, "Ob Nixilis, Captive Kingpin");
    t.library_top(P0, "Island");
    let two = t.battlefield(P0, "Grizzly Bears");
    let one = t.battlefield(P0, "Llanowar Elves");
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(two, Entity::Player(P1)), (one, Entity::Player(P2))], &[]);
    t.resolve_all();
    assert_eq!((losses(&t, P1), losses(&t, P2)), (vec![2], vec![1]));
    assert_eq!(t.counters(ob, counters::PLUS1), 1);
}

#[test]
fn life_lost_is_one_event_but_life_gained_from_lifelink_is_one_for_each_source() {
    cr!("120.3a", "120.3f", "119.9", "702.15e");
    interp!("damage-life-loss-per-source");
    // Ajani's Pridemate ("Whenever you gain life, put a +1/+1 counter on this creature.")
    // counts P0's life gain events: one from Exquisite Blood for two creatures without
    // lifelink, two from two creatures with lifelink.
    for (blood, attackers, gains) in [
        (true, ["Grizzly Bears", "Hill Giant"], 1),
        (false, ["Child of Night", "Child of Night"], 2),
    ] {
        supported(attackers[0]);
        let mut t = TestGame::new(2);
        if blood {
            t.battlefield(P0, "Exquisite Blood");
        }
        let mate = t.battlefield(P0, "Ajani's Pridemate");
        swing(&mut t, &attackers);
        assert_eq!(losses(&t, P1).len(), 1, "{attackers:?}");
        assert_eq!(t.counters(mate, counters::PLUS1), gains, "{attackers:?}");
    }
}

#[test]
fn mindcrank_mills_the_total_once() {
    cr!("120.3a", "603.2c");
    interp!("damage-life-loss-per-source");
    ruling!(
        "Mindcrank",
        "Damage dealt to an opponent usually causes that opponent to lose life."
    );
    supported("Mindcrank");
    // "Whenever an opponent loses life, that player mills that many cards."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Mindcrank");
    for _ in 0..8 {
        t.library_top(P1, "Island");
    }
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    let deal = |t: &mut TestGame| {
        t.g.deal_damage_batch(
            vec![(a, Entity::Player(P1), 2), (b, Entity::Player(P1), 3)],
            false,
        );
        t.g.flush_events();
        t.settle();
    };
    deal(&mut t);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P1), 5);
}

#[test]
fn a_life_floor_applies_once_to_the_whole_loss() {
    cr!("120.3a", "120.4c", "120.4d");
    interp!("damage-life-loss-per-source");
    ruling!(
        "Worship",
        "It reduces your life total to 1, not the damage to 1."
    );
    // P1 at 4 life with a creature and Worship ("If you control a creature, damage that
    // would reduce your life total to less than 1 reduces it to 1 instead.") is dealt 5 by
    // two creatures: one life loss of 3, for which P0's Exquisite Blood gains 3.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Exquisite Blood");
    t.battlefield(P1, "Worship");
    t.battlefield(P1, "Gray Ogre");
    t.g.player_mut(P1).life = 4;
    swing(&mut t, &["Grizzly Bears", "Hill Giant"]);
    assert_eq!(t.life(P1), 1);
    assert_eq!(losses(&t, P1), vec![3]);
    assert_eq!(t.life(P0), 23);
}

#[test]
fn each_player_dealt_damage_at_the_same_time_loses_life_on_their_own() {
    cr!("120.3a", "603.2c");
    interp!("damage-life-loss-per-source");
    // Flame Rift ("Flame Rift deals 4 damage to each player.") with three players: P0's
    // Exquisite Blood triggers once for each opponent.
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Exquisite Blood");
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 2);
    let rift = t.hand(P0, "Flame Rift");
    t.cast(P0, rift).go();
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    for p in [P0, P1, P2] {
        assert_eq!(losses(&t, p), vec![4], "{p}");
    }
    assert_eq!(t.life(P0), 24);
}

#[test]
fn one_sentence_dealing_a_player_damage_twice_makes_them_lose_life_once() {
    cr!("120.3a", "120.4d", "608.2c");
    interp!("damage-life-loss-per-source");
    // Psionic Blast ("deals 4 damage to any target and 2 damage to you") at yourself: 6 life
    // lost at once, for which Vilis, Broker of Blood ("Whenever you lose life, draw that many
    // cards.") triggers once. At P1, each player loses life once. Two sentences are two
    // instructions.
    supported("Psionic Blast");
    supported("Vilis, Broker of Blood");
    for (target, mine, theirs) in [(P0, vec![6], vec![]), (P1, vec![2], vec![4])] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Vilis, Broker of Blood");
        t.lands(P0, "Island", 3);
        for _ in 0..8 {
            t.library_top(P0, "Island");
        }
        let blast = t.hand(P0, "Psionic Blast");
        t.set_step(P0, Step::PrecombatMain);
        t.cast(P0, blast).target(target).go();
        t.resolve();
        t.settle();
        assert_eq!(t.stack_len(), 1, "one Vilis trigger: {}", t.dump_log());
        t.resolve_all();
        assert_eq!(losses(&t, P0), mine);
        assert_eq!(losses(&t, P1), theirs);
        assert_eq!(t.hand_size(P0), mine[0] as usize);
    }
}
