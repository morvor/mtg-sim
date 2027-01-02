//! Redistributing life totals: a player who can't gain life can't receive a higher one, and a
//! player who can't lose life no lower one (CR 119.7, 119.8).

use super::r603_audit_common::supported;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;

/// Reverse the Sands ("Redistribute any number of players' life totals. (Each of those players
/// gets one life total back.)") redistributes the life totals of all players, `lives`, with the
/// named permanents out. Returns the life totals each player could be given when asked about, and
/// those they have then: for each question, `pick` is which is given.
fn redistribute(
    lives: &[i32],
    permanents: &[(PlayerId, &str)],
    pick: &[usize],
) -> (Vec<Vec<String>>, Vec<i32>) {
    supported("Reverse the Sands");
    let mut t = TestGame::new(lives.len());
    for (p, name) in permanents {
        supported(name);
        t.battlefield(*p, name);
    }
    for (i, life) in lives.iter().enumerate() {
        t.g.players[i].life = *life;
    }
    t.lands(P0, "Plains", 8);
    let card = t.hand(P0, "Reverse the Sands");
    t.cast(P0, card).go();
    let players: Vec<Entity> = (0..lives.len())
        .map(|i| Entity::Player(PlayerId(i as u8)))
        .collect();
    t.answer_choose(P0, &players);
    for i in pick {
        t.answer(P0, DecisionKind::Option, Answer::Index(*i));
    }
    let from = t.asked().len();
    t.resolve_all();
    let offered = (t.asked().into_iter().skip(from))
        .filter_map(|(_, d)| match d {
            Decision::ChooseOption { options, .. } => Some(options),
            _ => None,
        })
        .collect();
    (offered, t.g.players.iter().map(|p| p.life).collect())
}

#[test]
fn a_player_who_cant_gain_life_receives_no_higher_life_total() {
    cr!("119.5", "119.7");
    // Tibalt, Rakish Instigator: "Your opponents can't gain life."
    let tibalt = [(P0, "Tibalt, Rakish Instigator")];
    let (offered, lives) = redistribute(&[5, 20], &tibalt, &[1]);
    assert_eq!(offered, vec![vec!["5", "20"]]);
    assert_eq!(lives, [20, 5]);
    // P1 can't receive the 20, so each gets their own back.
    let (offered, lives) = redistribute(&[20, 5], &tibalt, &[1]);
    assert!(offered.is_empty());
    assert_eq!(lives, [20, 5]);
    // Neither P1 nor P2 can receive a higher one than theirs: only P2 can receive the 10.
    let (offered, lives) = redistribute(&[7, 5, 10], &tibalt, &[1, 1]);
    assert_eq!(offered, vec![vec!["7", "10"]]);
    assert_eq!(lives, [10, 5, 7]);
    // P1 can receive any of them, P2 only theirs.
    let (offered, lives) = redistribute(&[7, 20, 5], &tibalt, &[1]);
    assert_eq!(offered, vec![vec!["7", "20"]]);
    assert_eq!(lives, [20, 7, 5]);
}

#[test]
fn a_player_whose_life_total_cant_change_keeps_theirs() {
    cr!("119.5", "119.7", "119.8");
    // Platinum Emperion: "Your life total can't change."
    let (offered, lives) = redistribute(&[20, 5], &[(P0, "Platinum Emperion")], &[1]);
    assert!(offered.is_empty());
    assert_eq!(lives, [20, 5]);
    let (offered, lives) = redistribute(&[20, 5, 30], &[(P1, "Platinum Emperion")], &[1]);
    assert_eq!(offered, vec![vec!["20", "30"]]);
    assert_eq!(lives, [30, 5, 20]);
}
