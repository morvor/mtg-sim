//! CR 602.2b, 107.3a, 601.2h: the values of X offered for an activated ability whose cost
//! uses X in a part other than mana ("Reveal X green cards from your hand"): up to the
//! greatest at which the cost could be paid (`default-numbers`), as for a spell's X. A
//! greater value couldn't be paid ("Unpayable costs can't be paid", CR 601.2h), and the
//! activation would be reversed (CR 733.1). Before work item register-sweep-6 (the casting.rs
//! mutation sample's "not fixed") the bound was the number of objects that could pay parts
//! of costs (Martyr of Spores with one green card in hand was offered X up to 6).

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The greatest X P0 was last offered.
fn offered_x_max(t: &TestGame) -> Option<i64> {
    t.asked().iter().rev().find_map(|(q, d)| match d {
        Decision::ChooseX { max, .. } if *q == P0 => Some(*max),
        _ => None,
    })
}

/// Martyr of Spores: "{1}, Reveal X green cards from your hand, Sacrifice this creature:
/// Target creature gets +X/+X until end of turn." With one or two green cards among the cards
/// in P0's hand, X is offered up to their number, and that X is paid and resolves.
#[test]
fn martyr_of_spores_is_offered_x_up_to_the_green_cards_it_could_reveal() {
    cr!("602.2b", "107.3a", "601.2h");
    interp!("default-numbers");
    for greens in [1i64, 2] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let martyr = t.battlefield(P0, "Martyr of Spores");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.lands(P0, "Forest", 1);
        let elves = t.hand(P0, "Llanowar Elves");
        let growth = (greens == 2).then(|| t.hand(P0, "Giant Growth"));
        t.hand(P0, "Shock");
        t.hand(P0, "Island");
        t.answer(P0, DecisionKind::X, Answer::Number(greens));
        t.activate(P0, martyr, 0, &[Entity::Object(bears)])
            .expect("activate Martyr of Spores");
        assert_eq!(
            offered_x_max(&t),
            Some(greens),
            "{greens} green card(s) in hand"
        );
        assert!(mtg_engine::reveal::is_revealed(&t.g, elves));
        if let Some(g) = growth {
            assert!(mtg_engine::reveal::is_revealed(&t.g, g));
        }
        t.resolve_all();
        assert_eq!(t.pt(bears), (2 + greens as i32, 2 + greens as i32));
    }
}
