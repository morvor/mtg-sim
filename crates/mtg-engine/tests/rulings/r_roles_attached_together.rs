//! Roles controlled by one player that become attached to a permanent at the same time by an
//! effect that attaches several Auras at once (Heavenly Blademaster's "you may attach any
//! number of Auras and Equipment you control to it"): their new timestamps (CR 613.7e) are
//! given in the order their controller chooses (613.7m), which decides the one 704.5z keeps
//! — the choice the Role rulings give that player. Found by the review of nversion-settle-2
//! (the engine gave them timestamps in its own order without asking).

use crate::r_s03_common::in_hand_with_mana;
use crate::r_s15_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Casts Monstrous Rage ("Target creature gets +2/+0 until end of turn. Create a Monster
/// Role token attached to it.") for P0 on `target` and resolves it; returns the Role.
fn monster_role_on(t: &mut TestGame, target: ObjectId) -> ObjectId {
    let rage = in_hand_with_mana(t, P0, "Monstrous Rage");
    t.g.turn.priority = Some(P0);
    t.cast(P0, rage).target(target).go();
    t.resolve();
    let roles = roles_on(t, target);
    assert_eq!(roles.len(), 1);
    roles[0]
}

/// Two Roles P0 controls, on two creatures, attached to Heavenly Blademaster as it enters,
/// with `order` as how P0 orders their timestamps (first = oldest). Returns the Role kept.
fn kept_of_two_roles_moved_together(order: Vec<usize>) -> (ObjectId, [ObjectId; 2]) {
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    let role_a = monster_role_on(&mut t, a);
    let role_b = monster_role_on(&mut t, b);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(role_a), Entity::Object(role_b)]);
    t.answer(P0, DecisionKind::Order, Answer::Indices(order));
    let from = t.asked().len();
    let blademaster = t.enter(P0, "Heavenly Blademaster");
    t.resolve_all();
    // Both became attached to the Blademaster at the same time: P0 ordered them.
    assert_eq!(orders_asked_of(&t, P0, from), 1);
    let roles = roles_on(&t, blademaster);
    assert_eq!(roles.len(), 1, "only one of P0's two Roles stays (704.5z)");
    assert!(roles_on(&t, a).is_empty() && roles_on(&t, b).is_empty());
    let left = t.g.permanents().filter(|o| o.chars.has_subtype("Role"));
    assert_eq!(left.count(), 1, "the other one is gone");
    (roles[0], [role_a, role_b])
}

#[test]
fn roles_attached_together_by_one_effect_are_kept_as_their_controller_chooses() {
    cr!("613.7e", "613.7m", "704.5z", "303.7a");
    ruling!(
        "Monstrous Rage",
        "If two or more Roles controlled by the same player become attached to a permanent at the same time (perhaps due to an effect such as that of Doubling Season), that player chooses which one to keep"
    );
    // The Role ordered last has the most recent timestamp and is kept.
    let (kept, [_, second]) = kept_of_two_roles_moved_together(vec![0, 1]);
    assert_eq!(kept, second);
    let (kept, [first, _]) = kept_of_two_roles_moved_together(vec![1, 0]);
    assert_eq!(kept, first);
}
