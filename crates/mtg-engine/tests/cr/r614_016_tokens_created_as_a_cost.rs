//! CR 614.16: "if an effect would create one or more tokens" (Doubling Season) doesn't apply
//! to tokens created as a cost, unless another replacement effect has changed their creation;
//! "if one or more tokens would be created" (Primal Vigor) applies to any.
//!
//! The one cost of a card legal in some format that creates tokens is Varchild's War-Riders'
//! "Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token." The rulings
//! on it are those of B.O.B. (Bevy of Beebles), whose "+1: Create a Beeble" is such a cost
//! (the card isn't legal in any format, so the engine doesn't support it).

use crate::r614_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The Survivors P1 gets as P0 pays Varchild's War-Riders' first upkeep cost, while P1
/// controls `theirs` and P0 `ours`. No replacement effect's order is asked for.
fn survivors(theirs: &[&str], ours: &[&str]) -> usize {
    supported("Varchild's War-Riders");
    let mut t = TestGame::new(2);
    for n in theirs {
        supported(n);
        t.battlefield(P1, n);
    }
    for n in ours {
        supported(n);
        t.battlefield(P0, n);
    }
    let riders = t.battlefield(P0, "Varchild's War-Riders");
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    assert!(t.on_battlefield(riders), "the cost was paid");
    let made = t.named_on_battlefield("Survivor Token");
    assert!(made.iter().all(|s| t.g.obj(*s).controller == P1));
    made.len()
}

#[test]
fn an_effect_that_asks_for_an_effect_doesnt_apply_to_tokens_created_as_a_cost() {
    cr!("614.16", "702.24a", "118.12");
    ruling!(
        "B.O.B. (Bevy of Beebles)",
        "because such cards apply only to effects and not costs"
    );
    assert_eq!(survivors(&[], &[]), 1);
    assert_eq!(survivors(&["Doubling Season"], &[]), 1);
    assert_eq!(survivors(&["Parallel Lives"], &[]), 1);
    assert_eq!(survivors(&["Anointed Procession"], &[]), 1);
    // "If an effect would create one or more tokens", under any player's control. (Its other
    // effect doubles the age counter the upkeep ability puts, so the cost is paid twice.)
    assert_eq!(survivors(&[], &["Selesnya Loft Gardens"]), 2);
}

#[test]
fn an_effect_that_asks_only_for_tokens_applies_to_those_created_as_a_cost() {
    cr!("614.16", "702.24a", "614.1a");
    ruling!(
        "B.O.B. (Bevy of Beebles)",
        "other cards like Primal Vigor don’t mention “effects.”"
    );
    assert_eq!(survivors(&[], &["Primal Vigor"]), 2);
    assert_eq!(survivors(&["Mondrak, Glory Dominus"], &[]), 2);
    assert_eq!(survivors(&["Ojer Taq, Deepest Foundation"], &[]), 3);
}

#[test]
fn tokens_created_as_a_cost_are_an_effects_once_a_replacement_effect_changed_them() {
    cr!("614.16", "616.1f");
    interp!("tokens-of-a-cost-a-replacement-effect-changed-are-created-by-an-effect");
    assert_eq!(survivors(&["Doubling Season"], &["Primal Vigor"]), 2 * 2);
    assert_eq!(
        survivors(&["Doubling Season", "Parallel Lives"], &["Primal Vigor"]),
        2 * 2 * 2
    );
}

#[test]
fn tokens_an_effect_creates_while_a_cost_is_paid_for_something_else_are_an_effects() {
    cr!("614.16", "609.1");
    ruling!(
        "B.O.B. (Bevy of Beebles)",
        "you’d create eight Beebles as B.O.B. enters the battlefield"
    );
    // The sacrifice pays a cost; the ability it triggers creates the token.
    supported("Doomed Traveler");
    supported("Viscera Seer");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Doubling Season");
    let traveler = t.battlefield(P0, "Doomed Traveler");
    let seer = t.battlefield(P0, "Viscera Seer");
    t.answer_choose(P0, &[Entity::Object(traveler)]);
    t.activate(P0, seer, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Spirit Token").len(), 2);
}
