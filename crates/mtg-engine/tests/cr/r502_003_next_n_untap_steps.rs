//! CR 502.3: "doesn't untap during its controller's next three untap steps" (the compiled
//! form of Telekinesis's "next two untap steps" with a longer count).

use crate::r506_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Advances to `p`'s next upkeep (its untap step has passed) and says whether `id` is
/// tapped then.
fn tapped_after_untap_step(t: &mut TestGame, p: PlayerId, id: ObjectId) -> bool {
    let turn = t.g.turn.number;
    let ok = t.g.run_until(10_000, |g| {
        g.turn.number != turn && g.turn.active == p && g.turn.step == Step::Upkeep
    });
    assert!(ok);
    t.obj_now(id).tapped
}

#[test]
fn a_creature_stays_tapped_through_its_controllers_next_three_untap_steps() {
    cr!("502.3", "611.2a");
    // No card in the pool counts more than two untap steps (Telekinesis); the compiler
    // reads "three" too.
    let mut def = custom_card(
        "Long Hold",
        "Instant",
        None,
        "Tap target creature. It doesn't untap during its controller's next three untap steps.",
    );
    def.faces[0].chars.mana_cost = Some(mtg_engine::mana::ManaCost::generic(0));
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let hold = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, hold).target(giant).go();
    t.resolve();
    assert!(t.obj_now(giant).tapped);
    assert!(tapped_after_untap_step(&mut t, P1, giant), "first");
    assert!(tapped_after_untap_step(&mut t, P1, giant), "second");
    assert!(tapped_after_untap_step(&mut t, P1, giant), "third");
    assert!(
        !tapped_after_untap_step(&mut t, P1, giant),
        "fourth: it untaps"
    );
}
