//! Checks from the register sweep of Dec 2026 (docs/agents/items/register-sweep-2.md,
//! report docs/agents/reports/register-sweep-2.md) that need custom cards or a variant:
//! judgment calls mutation-2's triggers.rs run named "latent" (an attachment phasing out
//! with its permanent, a battle entering under a limited range of influence), pinned with
//! the register entries the sweep added.

use super::r800_common::*;
use mtg_engine::card::CardDef;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// An Aura with "Whenever enchanted creature phases out, you gain 2 life." (no printed card
/// has one), compiled from its text.
fn phasing_ward() -> CardDef {
    custom_card(
        "Phasing Ward",
        "Enchantment — Aura",
        None,
        "Enchant creature\nWhenever enchanted creature phases out, you gain 2 life.",
    )
}

/// The Phasing Ward attached to P0's Grizzly Bears; Reality Ripple phases the Bears out and
/// the Aura with it, indirectly (CR 702.26g). The Aura's ability looks back in time (CR
/// 603.10b): it existed immediately before the event, so it triggers. (The compiler's
/// reading before register-sweep-2, any creature with an Aura attached, didn't trigger
/// here: the Bears' only Aura had phased out with them, so they weren't enchanted after
/// the event.)
#[test]
fn an_aura_phasing_out_with_its_creature_sees_the_creature_phase_out() {
    cr!("603.10", "603.10b", "702.26g", "303.4b");
    interp!("phase-out-look-back-includes-attachments");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let def = phasing_ward();
    // "Enchanted creature" is the creature this Aura enchants (CR 303.4b), not any
    // creature with an Aura attached (the compiler read it so before register-sweep-2).
    let trigger = format!("{:?}", def.front().chars.abilities);
    assert!(
        trigger.contains("PhasesOut(And([AttachedToSource"),
        "{trigger}"
    );
    let ward = t.custom(P0, def, Zone::Battlefield);
    assert!(t.g.attach(ward, Entity::Object(bears)));
    t.g.recompute();
    t.lands(P0, "Island", 2);
    let ripple = t.hand(P0, "Reality Ripple");
    t.cast(P0, ripple).target(bears).go();
    t.resolve();
    assert!(t.obj_now(bears).phased_out);
    assert!(t.obj_now(ward).phased_out, "it phased out with the Bears");
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 22, "{}", t.dump_log());
}

/// "Enchanted creature" is the creature this Aura enchants (CR 303.4b), not any creature
/// with an Aura attached, which the compiler read before register-sweep-2: P0's Phasing Ward
/// is on P0's Grizzly Bears, and P1's Hill Giant, enchanted by Holy Strength, which Spatial
/// Binding keeps from phasing out, phases out still enchanted. The Ward doesn't trigger.
#[test]
fn an_aura_doesnt_see_another_enchanted_creature_phase_out() {
    cr!("303.4b");
    ruling!(
        "Spatial Binding",
        "If used on an Aura and the permanent enchanted by that Aura phases out, the Aura will not phase out."
    );
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ward = t.custom(P0, phasing_ward(), Zone::Battlefield);
    assert!(t.g.attach(ward, Entity::Object(bears)));
    let giant = t.battlefield(P1, "Hill Giant");
    let strength = t.battlefield(P1, "Holy Strength");
    assert!(t.g.attach(strength, Entity::Object(giant)));
    t.g.recompute();
    let binding = t.battlefield(P0, "Spatial Binding");
    assert!(t
        .activate(P0, binding, 0, &[Entity::Object(strength)])
        .is_ok());
    t.resolve_all();
    assert_eq!(t.life(P0), 19);
    t.lands(P0, "Island", 2);
    let ripple = t.hand(P0, "Reality Ripple");
    t.cast(P0, ripple).target(giant).go();
    t.resolve();
    assert!(t.obj_now(giant).phased_out);
    assert!(!t.obj_now(strength).phased_out, "it can't phase out");
    assert!(!t.obj_now(bears).phased_out && !t.obj_now(ward).phased_out);
    t.settle();
    assert!(t.in_graveyard(P1, "Holy Strength"), "it fell off");
    t.resolve_all();
    assert_eq!(t.life(P0), 19, "{}", t.dump_log());
}

/// "Whenever another permanent enters, you gain 1 life." on an enchantment of P0's, in a
/// five-player game with range of influence 1 (P1 and P4 are within P0's range, P2 and P3
/// aren't). A battle P2 controls and P1 protects is within P0's range (CR 801.2d), and the
/// event the condition names is the permanent entering, not the player it enters under: its
/// entering triggers P0's ability, as that of a battle P1 controls does. "Whenever a
/// permanent an opponent controls enters" names that player, so it doesn't see P2's.
#[test]
fn a_battle_entering_is_seen_through_its_protector_in_range_whoever_controls_it() {
    cr!("801.7", "801.2d", "310.9a");
    interp!("entering-event-includes-its-controller-for-range");
    let mut t = ranged(5, 1);
    let watcher = custom_card(
        "Entry Watcher",
        "Enchantment",
        None,
        "Whenever another permanent enters, you gain 1 life.",
    );
    t.custom(P0, watcher, Zone::Battlefield);
    let namer = custom_card(
        "Opposing Entry Watcher",
        "Enchantment",
        None,
        "Whenever a permanent an opponent controls enters, you gain 10 life.",
    );
    t.custom(P0, namer, Zone::Battlefield);
    t.answer_choose(P2, &[Entity::Player(P1)]);
    let far = t.enter(P2, "Invasion of Belenon // Belenon War Anthem");
    assert_eq!(
        mtg_engine::battle::protector(&t.g, far),
        Some(P1),
        "{}",
        t.dump_log()
    );
    assert!(mtg_engine::multiplayer::range::object_in_range(
        &t.g, P0, far
    ));
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 21, "{}", t.dump_log());
    // (P2's Knight token, from the Siege's own enters ability, is out of P0's range.)
    // A battle P1 controls (protected by P2) enters, and then P1's Knight token: P0 gains
    // 1 for each, and 10 for each from the ability that names its controller.
    t.answer_choose(P1, &[Entity::Player(P2)]);
    t.enter(P1, "Invasion of Belenon // Belenon War Anthem");
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 43, "{}", t.dump_log());
}
