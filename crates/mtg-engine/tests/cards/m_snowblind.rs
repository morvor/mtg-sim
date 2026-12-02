//! Snowblind (formerly hand-written; compiled by `src/oracle/patterns/conditional_x_y.rs`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn shrinks_by_its_controllers_snow_lands_keeping_toughness_at_least_1() {
    cr!("613.4c");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P1, "Snow-Covered Forest", 2);
    let aura = t.battlefield(P0, "Snowblind");
    t.g.attach(aura, Entity::Object(giant));
    t.g.recompute();
    // X = 2; Y = min(2, 3 - 1) = 2.
    assert_eq!(t.pt(giant), (1, 1));
    t.lands(P1, "Snow-Covered Forest", 2);
    t.g.recompute();
    // X = 4; Y = min(4, 2) = 2.
    assert_eq!(t.pt(giant), (-1, 1));
}

#[test]
fn an_attacker_counts_the_defending_players_snow_lands() {
    cr!("613.4c", "508.1");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P0, "Hill Giant");
    t.lands(P1, "Snow-Covered Island", 1);
    let aura = t.battlefield(P1, "Snowblind");
    t.g.attach(aura, Entity::Object(giant));
    t.g.recompute();
    // Not attacking: P0 has no snow lands.
    assert_eq!(t.pt(giant), (3, 3));
    t.attack(&[(giant, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
    let _ = Step::End;
}

#[test]
fn an_attacker_counts_the_snow_lands_of_the_player_it_attacks() {
    // With several defending players, the defending player of an attacking creature is
    // the one it's attacking, determined for each attacking creature an effect applies to
    // (CR 508.5, 508.5a): the Giant attacking P2 counts P2's one snow land, not P1's two.
    cr!("508.5", "508.5a", "613.4c");
    let mut t = TestGame::new(3);
    let giant = t.battlefield(P0, "Hill Giant");
    t.lands(P1, "Snow-Covered Island", 2);
    t.lands(P2, "Snow-Covered Island", 1);
    let aura = t.battlefield(P1, "Snowblind");
    t.g.attach(aura, Entity::Object(giant));
    t.g.recompute();
    assert_eq!(t.pt(giant), (3, 3));
    // X = 1, Y = 1: a 2/2. Counting P1's snow lands it would be a 1/1.
    t.attack(&[(giant, Entity::Player(P2))], &[]);
    assert_eq!(t.life(P2), 18);
    assert_eq!(t.life(P1), 20);
}
