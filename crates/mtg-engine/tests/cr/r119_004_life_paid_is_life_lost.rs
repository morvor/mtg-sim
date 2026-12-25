//! A player who pays life loses that much life (CR 119.4), so effects that replace losing life
//! apply to it, and the cost has been paid whatever they make of it (CR 118.11).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for name in names {
        let c = card(name);
        let u = c.unsupported_text();
        assert!(u.is_empty(), "{name}: {u:?}");
    }
}

/// P0's Enduring Angel transforms as P0 pays their last 2 life for Greed, and the card is
/// drawn.
#[test]
fn paying_the_last_life_transforms_enduring_angel() {
    cr!("119.4", "118.11", "614.6");
    ruling!(
        "Enduring Angel // Angelic Enforcer",
        "Enduring Angel's last ability is a replacement effect"
    );
    supported(&["Enduring Angel // Angelic Enforcer", "Greed"]);
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Enduring Angel // Angelic Enforcer");
    let greed = t.battlefield(P0, "Greed");
    t.lands(P0, "Swamp", 1);
    t.g.players[0].life = 2;
    let hand = t.hand_size(P0);
    t.activate(P0, greed, 0, &[]).unwrap();
    assert_eq!(t.life(P0), 3, "instead, P0's life total becomes 3");
    assert_eq!(t.obj_now(angel).chars.name, "Angelic Enforcer");
    t.resolve_all();
    assert!(!t.has_lost(P0));
    assert_eq!(t.hand_size(P0), hand + 1, "the cost was paid");
}

/// "If an opponent would lose life during your turn, they lose twice that much life instead":
/// also the life they pay.
#[test]
fn bloodletter_doubles_the_life_an_opponent_pays() {
    cr!("119.4", "118.11", "614.6");
    supported(&["Bloodletter of Aclazotz", "Greed"]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bloodletter of Aclazotz");
    let greed = t.battlefield(P1, "Greed");
    t.lands(P1, "Swamp", 3);
    t.set_step(P0, Step::PrecombatMain);
    t.activate(P1, greed, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    // The payment is of 2 life: it's possible with 3.
    t.g.players[1].life = 3;
    let hand = t.hand_size(P1);
    t.activate(P1, greed, 0, &[]).unwrap();
    assert!(t.hand_size(P1) == hand && t.life(P1) == -1);
    // Not during another player's turn.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Bloodletter of Aclazotz");
    let greed = t.battlefield(P1, "Greed");
    t.lands(P1, "Swamp", 1);
    t.set_step(P1, Step::PrecombatMain);
    t.activate(P1, greed, 0, &[]).unwrap();
    assert_eq!(t.life(P1), 18);
}
