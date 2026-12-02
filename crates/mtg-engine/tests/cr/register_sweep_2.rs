//! Checks from the register sweep of Dec 2026 (docs/agents/items/register-sweep-2.md,
//! report docs/agents/reports/register-sweep-2.md) that need custom cards or a variant:
//! judgment calls mutation-2's triggers.rs run named "latent" (an attachment phasing out
//! with its permanent, a battle entering under a limited range of influence), pinned with
//! the register entries the sweep added.

use super::r800_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// An Aura with "Whenever enchanted creature phases out, you gain 2 life." (no printed
/// card has one), attached to P0's Grizzly Bears; Reality Ripple phases the Bears out and
/// the Aura with it, indirectly (CR 702.26g). The Aura's ability looks back in time (CR
/// 603.10b): it existed immediately before the event, so it triggers.
#[test]
fn an_aura_phasing_out_with_its_creature_sees_the_creature_phase_out() {
    cr!("603.10", "603.10b", "702.26g", "303.4b");
    interp!("phase-out-look-back-includes-attachments");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let def = custom_card(
        "Phasing Ward",
        "Enchantment — Aura",
        None,
        "Enchant creature\nWhenever enchanted creature phases out, you gain 2 life.",
    );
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

/// "Whenever another permanent enters, you gain 1 life." on an enchantment of P0's, in a
/// five-player game with range of influence 1 (P1 and P4 are within P0's range, P2 and P3
/// aren't). A battle P2 controls and P1 protects is within P0's range (CR 801.2d), but the
/// engine counts the player it enters under as part of the event: its entering doesn't
/// trigger P0's ability. A battle P1 controls does.
#[test]
fn a_battle_entering_under_an_out_of_range_controller_isnt_seen_though_its_protector_is_in_range() {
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
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
    // (P2's Knight token, from the Siege's own enters ability, is out of P0's range too.)
    // A battle P1 controls (protected by P2) enters, and then P1's Knight token: P0 gains
    // 1 for each.
    t.answer_choose(P1, &[Entity::Player(P2)]);
    t.enter(P1, "Invasion of Belenon // Belenon War Anthem");
    t.settle();
    t.resolve_all();
    assert_eq!(t.life(P0), 22, "{}", t.dump_log());
}
