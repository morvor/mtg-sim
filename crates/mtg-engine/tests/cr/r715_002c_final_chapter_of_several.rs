//! The final chapter ability of a Saga (CR 715.2c): the one with the greatest
//! chapter number, which may be one of several numbers of the same ability.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn angels(t: &TestGame) -> usize {
    t.named_on_battlefield("Angel Token").len()
}

/// Fall of the Thran's "II, III — ...": as chapter II triggers it isn't the final chapter ability
/// yet, as chapter III does it is.
#[test]
fn only_the_last_number_of_a_shared_chapter_is_final() {
    cr!("715.2c", "715.2e");
    ruling!(
        "Historian's Boon",
        "the ability with the greatest chapter number among chapter abilities"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Historian's Boon");
    t.set_step(P0, Step::PrecombatMain);
    let saga = t.enter(P0, "Fall of the Thran");
    t.resolve_all();
    let mut seen = vec![angels(&t)];
    for _ in 0..2 {
        t.g.add_counters(saga.into(), "lore", 1, None);
        t.resolve_all();
        seen.push(angels(&t));
    }
    assert_eq!(seen, [0, 0, 1], "{}", t.dump_log());
}
