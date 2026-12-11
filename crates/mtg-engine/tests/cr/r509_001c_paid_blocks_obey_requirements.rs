//! CR 509.1c–d: a player isn't required to pay a cost to block to obey a requirement, but a
//! creature whose cost to block is paid still blocks as its requirements say (register
//! `block-requirements-once-a-cost-is-paid`; found by the differential harness against the
//! clean-room combat reference, work item nversion-combat-2).

use mtg_engine::testing::*;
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

#[test]
fn a_creature_blocking_for_a_cost_must_block_the_lured_attacker() {
    cr!("509.1c", "509.1d");
    interp!("block-requirements-once-a-cost-is-paid");
    ruling!("Lure", "so it doesn’t block if that cost isn’t paid");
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
        "Breaker of Armies",
        "If there’s a cost associated with having it block, its controller isn’t forced to pay that cost. If they don’t, the creature doesn’t have to block."
    );
    ruling!(
        "Archangel of Tithes",
        "The same is true with respect to an attacking Archangel of Tithes and a creature that must block if able"
    );
    // Not blocking at all pays nothing and obeys nothing: legal.
    let (t, angel, giant, _) = lured_tax(|_, _, _| vec![]);
    assert!(blocking(&t, angel).is_empty());
    assert!(blocking(&t, giant).is_empty());
}
