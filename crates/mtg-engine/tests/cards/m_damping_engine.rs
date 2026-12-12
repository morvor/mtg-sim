//! Damping Engine (compiled; was hand-written): restrictions on the player who controls
//! more permanents than each other player, and the special action that ignores them
//! until end of turn (CR 116.2d).

use mtg_engine::decision::SpecialAction;
use mtg_engine::testing::*;
use mtg_engine::*;

fn specials(t: &mut TestGame, p: PlayerId) -> Vec<SpecialAction> {
    t.g.turn.priority = Some(p);
    t.g.legal_actions(p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Special(s) => Some(s),
            _ => None,
        })
        .collect()
}

#[test]
fn the_player_with_the_most_permanents_cant_play_lands_or_cast_permanents() {
    cr!("305.2", "601.3");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Damping Engine");
    t.lands(P0, "Forest", 3);
    let bears = t.hand(P0, "Grizzly Bears");
    let land = t.hand(P0, "Forest");
    assert!(t.cast(P0, bears).try_go().is_err());
    assert!(t.play_land(P0, land).is_err());
    // Instants aren't affected.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn sacrificing_a_permanent_ignores_it_until_end_of_turn() {
    cr!("116.2d");
    ruling!(
        "Damping Engine",
        "This is a special action that doesn’t use the stack"
    );
    let mut t = TestGame::new(2);
    let engine = t.battlefield(P1, "Damping Engine");
    t.lands(P0, "Forest", 4);
    let bears = t.hand(P0, "Grizzly Bears");
    // The other player isn't affected and can't take the action.
    assert!(specials(&mut t, P1).is_empty());
    // The compiled special action granted by the Engine's static ability (CR 116.2d).
    let sa = specials(&mut t, P0);
    assert!(
        matches!(sa.as_slice(), [SpecialAction::Static { source, .. }] if *source == engine),
        "{sa:?}"
    );
    t.g.take_action(P0, Action::Special(sa[0].clone()));
    assert_eq!(t.graveyard_size(P0), 1);
    // Still the most permanents, but ignoring the effect.
    t.cast(P0, bears).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
    // Only once each turn.
    assert!(specials(&mut t, P0).is_empty());
}

#[test]
fn only_a_player_with_more_permanents_than_each_other_player_is_affected() {
    cr!("601.3", "116.2d");
    ruling!(
        "Damping Engine",
        "A player can only sacrifice a permanent to end this effect if they have more permanents than any other player"
    );
    // Three players: P0 has three permanents, P1 two (the Engine and a land), P2 none.
    let mut t = TestGame::new(3);
    t.battlefield(P1, "Damping Engine");
    t.lands(P1, "Forest", 1);
    t.lands(P0, "Forest", 3);
    let bears = t.hand(P0, "Grizzly Bears");
    assert!(t.cast(P0, bears).try_go().is_err());
    assert_eq!(specials(&mut t, P0).len(), 1);
    // P1 has more than P2 but not more than P0: neither restricted nor offered the action.
    assert!(specials(&mut t, P1).is_empty());
    assert!(specials(&mut t, P2).is_empty());
    // P2 ties P0 at three: no player has more than each other player.
    t.lands(P2, "Forest", 3);
    t.g.recompute();
    assert!(specials(&mut t, P0).is_empty());
    let bears = t.g.current(bears);
    t.g.turn.priority = Some(P0);
    t.cast(P0, bears).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}
