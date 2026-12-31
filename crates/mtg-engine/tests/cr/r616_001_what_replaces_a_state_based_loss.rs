//! Several things a check of state-based actions would do with one object, and what the
//! replacement effects on them make of it (CR 616.1, 704.3).

use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 would lose the game as their enchanted creature would be destroyed: Lich's Mirror would
/// have the Aura shuffled into the library, its umbra armor would have it destroyed. The
/// creature's and the Aura's controller chooses.
#[test]
fn an_aura_to_be_destroyed_and_shuffled_goes_where_its_controller_says() {
    cr!("616.1", "704.3", "702.89a");
    ruling!(
        "Lich's Mirror",
        "that creature's controller has a choice to make"
    );
    for into_library in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Plains", 1);
        let umbra = t.hand(P0, "Hyena Umbra");
        t.cast(P0, umbra).target(bears).go();
        t.resolve_all();
        t.battlefield(P0, "Lich's Mirror");
        for _ in 0..10 {
            t.library_top(P0, "Island");
        }
        // (The prompts are looked at below.)
        t.answer_yes(P0, into_library);
        t.answer_yes(P0, into_library);
        t.g.players[0].life = 0;
        t.g.objects[bears.0 as usize].damage = 3;
        t.settle();
        assert_eq!(t.life(P0), 20);
        let asked: Vec<_> = t
            .asked()
            .into_iter()
            .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
            .collect();
        assert!(!asked.is_empty(), "{:?}\n{}", t.asked(), t.dump_log());
        assert_eq!(
            t.in_graveyard(P0, "Hyena Umbra"),
            !into_library,
            "{asked:?}\n{}",
            t.dump_log()
        );
    }
}
