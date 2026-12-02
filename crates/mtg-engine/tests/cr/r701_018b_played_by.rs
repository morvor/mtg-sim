//! "Creatures played by your opponents enter tapped." (Uphill Battle): "played by" is
//! about the player who played the creature (CR 701.18b: "To play a card means to play
//! that card as a land or to cast that card as a spell, whichever is appropriate."), not
//! the player it enters under the control of (Xantcha, Sleeper Agent; Gather Specimens)
//! nor the player who controls the spell as it resolves (Aethersnatch).

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn xantcha_cast_by_an_opponent_enters_tapped_under_uphill_battles_controller() {
    cr!("701.18b", "614.1d");
    supported("Uphill Battle");
    supported("Xantcha, Sleeper Agent");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Uphill Battle");
    // P0 casts Xantcha, which enters under P1's control: P0, an opponent of P1, played it.
    let x = cast_resolve(&mut t, P0, "Xantcha, Sleeper Agent", &[]);
    let x = t.g.current(x);
    assert_eq!(t.obj_now(x).controller, P1);
    assert!(t.obj_now(x).tapped, "{}", t.dump_log());
}

#[test]
fn xantcha_cast_by_uphill_battles_controller_enters_untapped_under_an_opponent() {
    cr!("701.18b", "614.1d");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Uphill Battle");
    // P0 played it; it enters under P1's control, but no opponent of P0 played it.
    let x = cast_resolve(&mut t, P0, "Xantcha, Sleeper Agent", &[]);
    let x = t.g.current(x);
    assert_eq!(t.obj_now(x).controller, P1);
    assert!(!t.obj_now(x).tapped, "{}", t.dump_log());
}

#[test]
fn a_creature_an_opponent_cast_enters_tapped_under_gather_specimens() {
    cr!("701.18b", "614.1d");
    ruling!(
        "Gather Specimens",
        "If a creature spell controlled by an opponent would resolve, it resolves, but the creature enters under your control instead of the opponent's control."
    );
    supported("Gather Specimens");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P0, "Uphill Battle");
    cast_resolve(&mut t, P0, "Gather Specimens", &[]);
    // P1 casts Grizzly Bears: it enters under P0's control, played by P0's opponent.
    let bears = cast_resolve(&mut t, P1, "Grizzly Bears", &[]);
    let bears = t.g.current(bears);
    assert_eq!(t.obj_now(bears).controller, P0);
    assert!(t.obj_now(bears).tapped, "{}", t.dump_log());
    // P0's own creature entering under P0's control: untapped.
    t.set_step(P0, Step::PrecombatMain);
    let own = cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
    assert!(!t.obj_now(t.g.current(own)).tapped);
}

/// A creature spell cast by one player (`by_uphill_battles_controller`: P0, who controls
/// Uphill Battle), whose control the other player gains with Aethersnatch ("Gain control
/// of target spell. ... (If that spell becomes a permanent, it enters under your
/// control.)"). Returns whether it entered tapped, under the player who took the spell.
fn snatched_bears_enter_tapped(by_uphill_battles_controller: bool) -> bool {
    let (caster, taker) = if by_uphill_battles_controller {
        (P0, P1)
    } else {
        (P1, P0)
    };
    let mut t = TestGame::new(2);
    t.set_step(caster, Step::PrecombatMain);
    t.battlefield(P0, "Uphill Battle");
    let bears = cast(&mut t, caster, "Grizzly Bears", &[]);
    cast_resolve(&mut t, taker, "Aethersnatch", &[obj(bears)]);
    let b = t.g.current(bears);
    assert!(t.on_battlefield(b), "{}", t.dump_log());
    assert_eq!(t.obj_now(b).controller, taker);
    t.obj_now(b).tapped
}

#[test]
fn a_creature_spell_whose_control_changed_was_played_by_its_caster() {
    cr!("701.18b", "614.1d");
    supported("Aethersnatch");
    // P1 casts it, P0 (Uphill Battle's controller) takes it: P0's opponent played it.
    assert!(snatched_bears_enter_tapped(false));
    // P0 casts it, P1 takes it: P0 played it, not an opponent of P0.
    assert!(!snatched_bears_enter_tapped(true));
}
