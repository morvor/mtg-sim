//! "At the beginning of the [step] of enchanted creature's controller, ... that creature" is the
//! creature the Aura was on as the ability triggered (CR 608.2k).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The Aura moves with its ability on the stack: P1's `on`, which it was on, and `other`, which
/// it's on as the ability resolves.
fn moved(aura: &str, step: Step) -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let on = t.battlefield(P1, "Hill Giant");
    let other = t.battlefield(P1, "Horned Turtle");
    let aura = t.battlefield(P0, aura);
    t.g.attach(aura, Entity::Object(on));
    t.g.recompute();
    t.set_step(P1, Step::PrecombatMain);
    if step == Step::Upkeep {
        t.advance_to(P0, Step::Upkeep);
    }
    t.advance_to(P1, step);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.attach(aura, Entity::Object(other));
    t.g.recompute();
    (t, on, other)
}

#[test]
fn an_aura_moved_in_response_changes_nothing_for_its_ability() {
    cr!("608.2k");
    ruling!(
        "Aggression",
        "Moving the enchantment after the ability triggers will not affect which creatures are affected."
    );
    let (mut t, on, other) = moved("Aggression", Step::End);
    t.resolve_all();
    assert!(
        !t.on_battlefield(on) && t.on_battlefield(other),
        "{}",
        t.dump_log()
    );
    // "... put a -1/-1 counter on that creature."
    let (mut t, on, other) = moved("Unstable Mutation", Step::Upkeep);
    t.resolve_all();
    assert_eq!(
        (t.counters(on, "-1/-1"), t.counters(other, "-1/-1")),
        (1, 0)
    );
}
