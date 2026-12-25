//! A player isn't offered what can't be done (CR 608.2d), and is asked only once whether to do
//! what can.

use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn yes_no(t: &TestGame, from: usize) -> Vec<String> {
    let asked = t.asked();
    let prompts = asked[from..].iter().filter_map(|(_, d)| match d {
        Decision::YesNo { prompt, .. } => Some(prompt.clone()),
        _ => None,
    });
    prompts.collect()
}

/// "As many times as you choose, you may exile the top card of your library": not once more
/// with no card there.
#[test]
fn dance_with_calamity_stops_asking_once_the_library_is_empty() {
    cr!("608.2d");
    for cards in [0, 2] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 8);
        t.g.players[P0.idx()].library.clear();
        for _ in 0..cards {
            t.library_top(P0, "Mountain");
        }
        let spell = t.hand(P0, "Dance with Calamity");
        t.set_step(P0, Step::PrecombatMain);
        let from = t.asked().len();
        for _ in 0..5 {
            t.answer_yes(P0, true);
        }
        t.cast(P0, spell).go();
        t.resolve_all();
        let asked = yes_no(&t, from);
        assert_eq!(asked.len(), cards, "{asked:?}");
        assert_eq!(t.g.exile.len(), cards);
    }
}

/// "For each copy, the player may cast the copy": one question for each copy.
#[test]
fn eye_of_the_storm_asks_once_whether_to_cast_a_copy() {
    cr!("608.2d", "707.12");
    ruling!(
        "Eye of the Storm",
        "That player then chooses which of those copies to cast, if any."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Eye of the Storm");
    t.lands(P0, "Mountain", 2);
    t.set_step(P0, Step::PrecombatMain);
    for (spell, copies, life) in [("Lightning Bolt", 1, 17), ("Shock", 2, 12)] {
        let card = t.hand(P0, spell);
        let from = t.asked().len();
        for _ in 0..copies {
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[Entity::Player(P1)]);
        }
        t.cast(P0, card).target(P1).go();
        t.resolve_all();
        let asked = yes_no(&t, from);
        assert_eq!(asked.len(), copies, "{asked:?}");
        assert_eq!(t.life(P1), life);
    }
}
