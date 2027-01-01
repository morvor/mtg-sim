//! "You may move all counters from The Ozolith onto target creature": P0 can't choose to if one of
//! them can't be put on that creature. Matt Tabak, Mar 26, 2025
//! (https://bsky.app/profile/wotcmatt.bsky.social/post/3llcmvuqdk22f): "you can only make that
//! choice if you can move all the counters". An instruction to move all counters (Fate Transfer)
//! moves what can be moved.

use crate::r_s01_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::MINUS1;
use mtg_engine::*;

const HEXPROOF: &str = "hexproof";

fn on(t: &TestGame, o: ObjectId) -> (u32, u32) {
    (t.counters(o, MINUS1), t.counters(o, HEXPROOF))
}

#[test]
fn the_ozolith_moves_nothing_if_one_kind_cant_be_put_there() {
    cr!("608.2d", "122.5");
    interp!("moving-all-counters-needs-each-to-be-movable");
    ruling!(
        "The Ozolith",
        "You can't move only some of the counters from The Ozolith onto the target creature."
    );
    // Melira, Sylvok Outcast: "Creatures you control can't have -1/-1 counters put on them."
    supported("The Ozolith");
    supported("Melira, Sylvok Outcast");
    for (whose, can) in [(P0, false), (P1, true)] {
        let mut t = TestGame::new(2);
        let ozolith = t.battlefield(P0, "The Ozolith");
        t.battlefield(P0, "Melira, Sylvok Outcast");
        let giant = t.battlefield(whose, "Hill Giant");
        for kind in [MINUS1, HEXPROOF] {
            t.g.add_counters(Entity::Object(ozolith), kind, 1, None);
        }
        t.answer_targets(P0, &[Entity::Object(giant)]);
        t.set_step(P0, Step::PrecombatMain);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        let asked = t.asked()[from..].to_vec();
        let may = |(_, d): &&(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
        assert_eq!(asked.iter().filter(may).count(), usize::from(can));
        let (stay, moved) = if can {
            ((0, 0), (1, 1))
        } else {
            ((1, 1), (0, 0))
        };
        assert_eq!((on(&t, ozolith), on(&t, giant)), (stay, moved), "{whose:?}");
    }
}

#[test]
fn fate_transfer_moves_the_counters_that_can_be_moved() {
    cr!("609.3", "122.5");
    interp!("moving-all-counters-needs-each-to-be-movable");
    // "Move all counters from target creature onto another target creature.": as much as possible.
    supported("Fate Transfer");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Melira, Sylvok Outcast");
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    for kind in [MINUS1, "flying"] {
        t.g.add_counters(Entity::Object(giant), kind, 1, None);
    }
    t.lands(P0, "Swamp", 2);
    t.set_step(P0, Step::PrecombatMain);
    let transfer = t.hand(P0, "Fate Transfer");
    t.cast(P0, transfer).target(giant).target(bears).go();
    t.resolve_all();
    let on = |o: ObjectId| (t.counters(o, MINUS1), t.counters(o, "flying"));
    assert_eq!((on(giant), on(bears)), ((1, 0), (0, 1)), "{}", t.dump_log());
}
