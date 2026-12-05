//! CR 118.3, 602.2b, 701.20a: a cost to reveal cards with a quality from your hand is paid
//! only with cards that have it: an answer naming another card doesn't pay it.

use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn martyr_of_spores_reveals_only_green_cards() {
    cr!("118.3", "602.2b", "701.20a");
    ruling!(
        "Martyr of Spores",
        "Each card that’s revealed to pay the cost remains revealed until the ability leaves the stack."
    );
    // "{1}, Reveal X green cards from your hand, Sacrifice this creature: Target creature
    // gets +X/+X until end of turn." X = 1; P0 names Shock, which isn't green.
    let mut t = TestGame::new(2);
    let martyr = t.battlefield(P0, "Martyr of Spores");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.hand(P0, "Llanowar Elves");
    let shock = t.hand(P0, "Shock");
    t.g.players[0].mana_pool.add_type(ManaType::C, 1);
    t.answer(P0, DecisionKind::X, Answer::Number(1));
    t.answer_choose(P0, &[Entity::Object(shock)]);
    t.activate(P0, martyr, 0, &[Entity::Object(bears)])
        .expect("activate Martyr of Spores");
    let revealed: Vec<ObjectId> = t.g.reveals.revealed.iter().map(|r| r.card).collect();
    assert_eq!(revealed, vec![elves]);
    assert!(mtg_engine::reveal::is_revealed(&t.g, elves));
    t.resolve_all();
    assert_eq!(t.pt(bears), (3, 3));
    // It stops being revealed once the ability has left the stack.
    assert!(!mtg_engine::reveal::is_revealed(&t.g, elves));
}

/// casting.rs fresh mutation sample, `4179:41`: whether a reveal cost can be paid counts
/// only the cards in hand with its quality. Draconic Roar's optional "reveal a Dragon card
/// from your hand" isn't offered with no Dragon card in hand; without the reveal (and no
/// Dragon controlled) there's no bonus damage to the creature's controller, with it there is.
#[test]
fn a_reveal_cost_is_payable_only_with_cards_that_have_its_quality() {
    cr!("118.3", "601.2b", "701.20a");
    ruling!(
        "Draconic Roar",
        "If you don’t reveal a Dragon card from your hand, you must control a Dragon as you are finished casting the spell to get the bonus."
    );
    // (Dragon card in hand, revealed, P1's life after.)
    for (dragon, reveal, life) in [(false, false, 20), (true, false, 20), (true, true, 17)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
        t.lands(P0, "Mountain", 2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.hand(P0, "Hill Giant");
        if dragon {
            t.hand(P0, "Shivan Dragon");
        }
        let roar = t.hand(P0, "Draconic Roar");
        t.cast(P0, roar).kicked(reveal).target(bears).go();
        let offered = t
            .asked()
            .iter()
            .any(|(p, d)| *p == P0 && matches!(d, Decision::OptionalCost { .. }));
        assert_eq!(
            offered, dragon,
            "the reveal is offered only with a Dragon card in hand"
        );
        t.resolve();
        assert!(!t.on_battlefield(bears));
        assert_eq!(t.life(P1), life, "Dragon card {dragon}, revealed {reveal}");
    }
}
