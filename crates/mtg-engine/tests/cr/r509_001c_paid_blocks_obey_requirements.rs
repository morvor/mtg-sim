//! CR 509.1c–d: a player isn't required to pay a cost to block to obey a requirement, but a
//! creature whose cost to block is paid still blocks as its requirements say (register
//! `block-requirements-once-a-cost-is-paid`; found by the differential harness against the
//! clean-room combat reference, work item nversion-combat-2).

use crate::r506_common::*;
use mtg_engine::combat::{block_declaration_legal, block_options};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Archangel of Tithes attacks enchanted with Lure ("All creatures able to block enchanted
/// creature do so."), with Hill Giant; while it attacks, creatures can't block unless their
/// controller pays {1} for each. P1 (one Plains, Giant Spider) proposes the blocks
/// `blocks(spider, angel, giant)` returns.
type Blocks = fn(ObjectId, ObjectId, ObjectId) -> Vec<(ObjectId, ObjectId)>;

fn lured_tax(blocks: Blocks) -> (TestGame, ObjectId, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    t.lands(P1, "Plains", 1);
    let angel = t.battlefield(P0, "Archangel of Tithes");
    let lure = t.battlefield(P0, "Lure");
    t.g.attach(lure, Entity::Object(angel));
    t.g.dirty = true;
    let giant = t.battlefield(P0, "Hill Giant");
    let spider = t.battlefield(P1, "Giant Spider");
    let blocks = blocks(spider, angel, giant);
    t.attack(
        &[(angel, Entity::Player(P1)), (giant, Entity::Player(P1))],
        &blocks,
    );
    (t, angel, giant, spider)
}

fn blocking(t: &TestGame, attacker: ObjectId) -> Vec<ObjectId> {
    t.g.combat
        .as_ref()
        .map(|c| c.blockers_of(attacker))
        .unwrap_or_default()
}

/// Declarations of blockers, each with whether it should be legal.
type Decls = Vec<(Vec<(ObjectId, ObjectId)>, bool)>;

/// The board of [`lured_tax`] (with `extra` set up on the Archangel too) at the declare
/// attackers step, the attack declared: P1's block declarations `decls(spider, angel,
/// giant)` are legal or not as each says (CR 509.1b–c; whether the costs can be paid is
/// checked apart).
fn check_blocks(
    extra: impl FnOnce(&mut TestGame, ObjectId),
    decls: impl FnOnce(ObjectId, ObjectId, ObjectId) -> Decls,
) {
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Archangel of Tithes");
    let lure = t.battlefield(P0, "Lure");
    t.g.attach(lure, Entity::Object(angel));
    t.g.dirty = true;
    let giant = t.battlefield(P0, "Hill Giant");
    let spider = t.battlefield(P1, "Giant Spider");
    extra(&mut t, angel);
    t.set_step(P0, Step::BeginningOfCombat);
    declare(
        &mut t,
        &[(angel, Entity::Player(P1)), (giant, Entity::Player(P1))],
    );
    go_to(&mut t, Step::DeclareAttackers);
    let opts = block_options(&t.g, &[P1]);
    for (decl, legal) in decls(spider, angel, giant) {
        assert_eq!(
            block_declaration_legal(&t.g, &opts, &decl),
            legal,
            "{decl:?}"
        );
    }
}

#[test]
fn a_creature_blocking_for_a_cost_must_block_the_lured_attacker() {
    cr!("509.1c", "509.1d");
    interp!("block-requirements-once-a-cost-is-paid");
    ruling!(
        "Archangel of Tithes",
        "The same is true with respect to an attacking Archangel of Tithes and a creature that must block if able"
    );
    // Not blocking (declining to pay the {1}) and paying to block the lured Archangel are
    // legal; paying to block Hill Giant instead isn't.
    check_blocks(
        |_, _| {},
        |spider, angel, giant| {
            vec![
                (vec![], true),
                (vec![(spider, angel)], true),
                (vec![(spider, giant)], false),
            ]
        },
    );
    // Giant Spider (reach) pays {1} to block Hill Giant instead of the lured Archangel:
    // illegal, so the engine declares a legal block (none, which needs no cost).
    let (t, angel, giant, spider) = lured_tax(|spider, _, giant| vec![(spider, giant)]);
    assert!(
        blocking(&t, giant).is_empty(),
        "the paid block on Hill Giant is illegal"
    );
    assert!(!blocking(&t, angel).contains(&spider));
    // Paying to block the lured Archangel is legal.
    let (t, angel, _, spider) = lured_tax(|spider, angel, _| vec![(spider, angel)]);
    assert_eq!(blocking(&t, angel), vec![spider]);
}

#[test]
fn declining_to_pay_leaves_the_creature_free() {
    cr!("509.1c");
    interp!("block-requirements-once-a-cost-is-paid");
    ruling!(
        "Lure",
        "If there’s a cost associated with having the creature block, no player is forced to pay that cost, so it doesn’t block if that cost isn’t paid."
    );
    ruling!(
        "Breaker of Armies",
        "If there’s a cost associated with having it block, its controller isn’t forced to pay that cost. If they don’t, the creature doesn’t have to block."
    );
    // Not blocking at all pays nothing and obeys nothing: legal, and the engine keeps it.
    check_blocks(|_, _| {}, |_, _, _| vec![(vec![], true)]);
    let (t, angel, giant, _) = lured_tax(|_, _, _| vec![]);
    assert!(blocking(&t, angel).is_empty());
    assert!(blocking(&t, giant).is_empty());
}

/// A tax to block at all paid, while obeying the requirement would need another cost too
/// (Awesome Presence on the lured attacker: "Enchanted creature can't be blocked unless
/// defending player pays {3} for each creature they control that's blocking it"): the
/// creature may pay only the tax and block another attacker, as a player isn't required to
/// pay the {3} (CR 509.1c). (Awesome Presence alone, a cost only to block the lured
/// creature, binds nothing else: `tests/rulings/r_p098_lure.rs`.)
#[test]
fn a_paid_tax_doesnt_oblige_paying_another_cost_to_obey() {
    cr!("509.1c", "509.1d");
    interp!("block-requirements-once-a-cost-is-paid");
    let presence = |t: &mut TestGame, angel: ObjectId| {
        let aura = t.battlefield(P0, "Awesome Presence");
        t.g.attach(aura, Entity::Object(angel));
        t.g.dirty = true;
    };
    check_blocks(presence, |spider, angel, giant| {
        vec![
            (vec![], true),
            (vec![(spider, giant)], true),
            (vec![(spider, angel)], true),
        ]
    });
}
