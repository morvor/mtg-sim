//! CR 614.16: "if an effect would create one or more tokens" (Doubling Season) doesn't apply
//! to tokens created as a cost, unless another replacement effect has changed their creation;
//! "if one or more tokens would be created" (Primal Vigor) applies to any.
//!
//! The one cost of a card legal in some format that creates tokens is Varchild's War-Riders'
//! "Cumulative upkeep—Have an opponent create a 1/1 red Survivor creature token." The rulings
//! that say so are of a card that isn't legal in any format, B.O.B. (Bevy of Beebles), whose
//! loyalty costs create Beebles: "because such cards apply only to effects and not costs, you’d
//! still create only one Beeble", and "other cards like Primal Vigor don’t mention “effects.”"
//! (2020-02-29).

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

/// "They also apply if another replacement or prevention effect does so, even if the original
/// event being modified wasn’t itself an effect" (614.16): Kalitas, Traitor of Ghet's effect
/// creates the Zombie, though the creature died to pay a cost.
#[test]
fn a_token_a_replacement_effect_creates_for_an_event_of_a_cost_is_an_effects() {
    cr!("614.16", "609.1");
    // "If a nontoken creature an opponent controls would die, exile that card and create a 2/2
    // black Zombie creature token instead."
    for (name, zombies) in [("Forest", 1), ("Doubling Season", 2), ("Primal Vigor", 2)] {
        for card in ["Kalitas, Traitor of Ghet", "Viscera Seer", name] {
            supported(card);
        }
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let seer = t.battlefield(P1, "Viscera Seer");
        t.set_step(P1, Step::PrecombatMain);
        t.answer_choose(P1, &[obj(bears)]);
        t.activate(P1, seer, 0, &[]).unwrap();
        assert!(t.in_exile("Grizzly Bears"), "sacrificed to pay the cost");
        assert_eq!(t.named_on_battlefield("Zombie Token").len(), zombies);
    }
}

/// "You may [do something]. If you do, ...": 118.12 calls the action a cost, but the resolving
/// ability's effect has the player do it.
#[test]
fn what_you_may_do_so_that_something_else_happens_is_an_effects() {
    cr!("614.16", "118.12", "609.1");
    interp!("what-if-you-do-follows-is-done-by-an-effect");
    // "Whenever this creature or another Ally you control enters, you may create a 2/2 green
    // Wolf creature token. If you do, put a +1/+1 counter on this creature."
    supported("Turntimber Ranger");
    for (name, n) in [("Forest", 1), ("Doubling Season", 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.answer_yes(P0, true);
        let ranger = t.enter(P0, "Turntimber Ranger");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Wolf Token").len(), n, "{name}");
        assert_eq!(plus_counters(&t, ranger), n as u32, "{name}");
    }
    // "Whenever you cast an instant or sorcery spell, you may put three +1/+1 counters on target
    // land you control. If you do, that land becomes a 0/0 Elemental creature with haste ..."
    supported("Noyan Dar, Roil Shaper");
    for (name, n) in [("Forest", 3), ("Doubling Season", 6)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        t.battlefield(P0, "Noyan Dar, Roil Shaper");
        let land = t.battlefield(P0, "Island");
        t.answer_targets(P0, &[obj(land)]);
        t.answer_yes(P0, true);
        cast_resolve(&mut t, P0, "Opt", &[]);
        assert_eq!(plus_counters(&t, land), n, "{name}");
    }
    // Library of Leng: "If an effect causes you to discard a card, discard it, but you may put it
    // on top of your library instead of into your graveyard." Fissure Wizard: "When this creature
    // enters, you may discard a card. If you do, draw a card."
    supported("Library of Leng");
    supported("Fissure Wizard");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Library of Leng");
    t.hand(P0, "Shock");
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.enter(P0, "Fissure Wizard");
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 0);
    assert!(
        t.in_hand(P0, "Shock"),
        "put on top of the library and drawn"
    );
}
