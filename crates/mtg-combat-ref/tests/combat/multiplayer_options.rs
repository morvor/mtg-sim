//! Multiplayer options and variants that change who can be attacked (CR 803, 807, 809.3c)
//! and the effects that imitate them (Mystic Barrier, Pramikon), and sectors (702.158).

use mtg_combat_ref::*;
use mtg_data::{cr, ruling};

use crate::helpers::*;

/// `n` players in seat order, no multiplayer option.
fn table(n: u32) -> State {
    let mut s = multiplayer(n);
    s.options.attack_multiple_players = false;
    s
}

fn targets_ok(s: &State, id: ObjectId, all: &[Target]) -> Vec<Target> {
    all.iter()
        .copied()
        .filter(|t| legal_attack(s, &attack(&[(id, *t)])))
        .collect()
}

#[test]
fn attack_left_and_right() {
    cr!("803.1a", "803.1b", "506.2a");
    let mut s = table(4);
    s.options.attack_left = true;
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            planeswalker(42, P2, 3),
            planeswalker(44, P4, 3),
            battle(50, P3, P2, 4),
        ],
    );
    let all = [pl(P2), pl(P3), pl(P4), pm(42), pm(44), pm(50)];
    assert_eq!(targets_ok(&s, 10, &all), vec![pl(P2), pm(42), pm(50)]);
    s.options.attack_left = false;
    s.options.attack_right = true;
    assert_eq!(targets_ok(&s, 10, &all), vec![pl(P4), pm(44)]);
    // The nearest opponent to the right is more than one seat away (a teammate sits between):
    // no attack at all.
    for (i, t) in [1, 2, 3, 1].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    assert!(targets_ok(&s, 10, &all).is_empty());
}

/// Grand Melee: range of influence 1 and attack left; each turn marker's combat is its own
/// (807.4), so the state is that of one active player's combat.
#[test]
fn grand_melee() {
    cr!("807.2a", "807.2b", "807.4", "807.4a", "801.3");
    let mut s = table(10);
    s.options.attack_left = true;
    for p in &mut s.players {
        p.range_of_influence = Some(1);
    }
    // Player 5 also has a turn marker; this is player 1's combat.
    add(
        &mut s,
        [
            creature(10, P1, 2, 2),
            planeswalker(43, P3, 3),
            planeswalker(410, 10, 3),
        ],
    );
    let all = [pl(P2), pl(P3), pl(10), pm(43), pm(410)];
    assert_eq!(targets_ok(&s, 10, &all), vec![pl(P2)]);
    // Player 5's combat: player 6.
    s.active_player = 5;
    add(&mut s, [creature(11, 5, 2, 2)]);
    assert_eq!(targets_ok(&s, 11, &[pl(P4), pl(6), pl(P1)]), vec![pl(6)]);
}

/// Emperor: "A player can attack only an opponent seated immediately next to them, a
/// planeswalker controlled by a player seated immediately next to them, or a battle protected
/// by a player seated immediately next to them."
#[test]
fn emperor_adjacent_opponents() {
    cr!("809.3c");
    let mut s = multiplayer(6);
    s.options.attack_adjacent_only = true;
    for (i, t) in [1, 1, 1, 2, 2, 2].into_iter().enumerate() {
        s.players[i].team = Some(t);
    }
    // Player 3 (a general of team 1, next to player 4 of team 2) attacks.
    s.active_player = P3;
    add(
        &mut s,
        [
            creature(10, P3, 2, 2),
            planeswalker(44, P4, 3),
            planeswalker(45, 5, 3),
        ],
    );
    let all = [pl(P4), pl(5), pl(6), pm(44), pm(45)];
    assert_eq!(targets_ok(&s, 10, &all), vec![pl(P4), pm(44)]);
}

/// Mystic Barrier: "Each player may attack only the nearest opponent in the last chosen
/// direction and planeswalkers controlled by that opponent." Pramikon: the same with a
/// direction chosen as it enters. Written as "can't attack" effects on everything else.
#[test]
fn mystic_barrier_and_pramikon() {
    ruling!(
        "Mystic Barrier",
        "you may not attack a player or planeswalker unless that player or the controller of that planeswalker is the opponent seated nearest you in both directions"
    );
    ruling!(
        "Pramikon, Sky Rampart",
        "If two Pramikons on the battlefield disagree on which direction three or more players must attack, players can't attack at all."
    );
    cr!("508.1c");
    let only = |p: PlayerId| Effect::CantAttackTarget {
        creatures: Filter::ControlledBy(P1),
        targets: Targets::Not(Box::new(Targets::AnyOf(vec![
            Targets::Player(p),
            Targets::Permanents(Filter::All(vec![
                Filter::Type(CardType::Planeswalker),
                Filter::ControlledBy(p),
            ])),
        ]))),
    };
    // Two players: both directions lead to player 2.
    let mut s = game();
    add(&mut s, [creature(10, P1, 2, 2), planeswalker(40, P2, 3)]);
    s.effects.push(only(P2));
    s.effects.push(only(P2));
    assert_eq!(targets_ok(&s, 10, &[pl(P2), pm(40)]), vec![pl(P2), pm(40)]);
    // Three players, left and right: nobody.
    let mut s = multiplayer(3);
    add(&mut s, [creature(10, P1, 2, 2)]);
    s.effects.push(only(P2));
    s.effects.push(only(P3));
    assert!(targets_ok(&s, 10, &[pl(P2), pl(P3)]).is_empty());
}

/// Space Beleren: "+1: Creatures in each sector can be blocked this turn only by creatures in
/// the same sector."
#[test]
fn sectors() {
    ruling!(
        "Space Beleren",
        "unless Space Beleren’s first loyalty ability has been activated, sector assignments have no effect on combat"
    );
    ruling!(
        "Space Beleren",
        "As soon as there are no permanents with space sculptor on the battlefield, all sector assignments are lost."
    );
    cr!("702.158b", "702.158e", "509.1b");
    let in_sector = |mut p: Permanent, sec: &str| {
        p.sector = Some(sec.into());
        p
    };
    let mut s = game();
    add(
        &mut s,
        [
            in_sector(creature(10, P1, 2, 2), "alpha"),
            in_sector(creature(20, P2, 2, 2), "alpha"),
            in_sector(creature(21, P2, 2, 2), "beta"),
        ],
    );
    let c = combat_after(&s, &attack_p2(&[10]));
    // Without the +1, sectors don't matter.
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
    s.effects.push(Effect::BlockedOnlyWithinSector);
    assert!(legal_block(&s, &c, &block(&[(20, &[10])])));
    assert_eq!(
        check_block(&s, &c, &block(&[(21, &[10])])).violations,
        vec![Violation::OtherSector {
            attacker: 10,
            blocker: 21
        }]
    );
    // Sector assignments lost: no restriction.
    for p in &mut s.permanents {
        p.sector = None;
    }
    assert!(legal_block(&s, &c, &block(&[(21, &[10])])));
}
