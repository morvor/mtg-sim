//! "Whenever a player casts their first multicolored spell each turn, each other player
//! draws a card." (Zenith Chronicler): "each other player" is each player other than the
//! player who cast the spell, not other than the ability's controller ("you", CR 109.5). When
//! an opponent casts the spell, Zenith Chronicler's controller draws and the caster doesn't.
//! (Found by forge-compare-2: compiled as "each player other than you".)

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn cast_helix(t: &mut TestGame, caster: PlayerId, at: PlayerId) {
    t.lands(caster, "Mountain", 1);
    t.lands(caster, "Plains", 1);
    let helix = t.hand(caster, "Lightning Helix");
    t.cast(caster, helix).target(Entity::Player(at)).go();
    t.resolve_all();
}

#[test]
fn zenith_chronicler_an_opponent_casts_the_others_draw() {
    cr!("109.5", "603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zenith Chronicler");
    t.set_step(P1, Step::PrecombatMain);
    let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
    cast_helix(&mut t, P1, P0);
    assert_eq!(
        t.hand_size(P0),
        h0 + 1,
        "Zenith Chronicler's controller draws"
    );
    assert_eq!(t.hand_size(P1), h1, "the caster doesn't draw");
}

#[test]
fn zenith_chronicler_its_controller_casts_the_opponent_draws() {
    cr!("109.5", "603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Zenith Chronicler");
    t.set_step(P0, Step::PrecombatMain);
    let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
    cast_helix(&mut t, P0, P1);
    assert_eq!(t.hand_size(P0), h0);
    assert_eq!(t.hand_size(P1), h1 + 1);
}

#[test]
fn zenith_chronicler_in_multiplayer_everyone_but_the_caster_draws() {
    cr!("109.5", "603.2");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Zenith Chronicler");
    t.set_step(P1, Step::PrecombatMain);
    let hands: Vec<usize> = [P0, P1, P2].iter().map(|p| t.hand_size(*p)).collect();
    cast_helix(&mut t, P1, P2);
    assert_eq!(t.hand_size(P0), hands[0] + 1);
    assert_eq!(t.hand_size(P1), hands[1]);
    assert_eq!(t.hand_size(P2), hands[2] + 1);
}
