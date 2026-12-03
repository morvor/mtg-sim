//! CR 118.9, 608.2g: an instruction to cast a spell with a keyword from the hand paying its
//! keyword cost rather than its mana cost (The Face of Boe's wording, with suspend). For a
//! keyword that is itself an alternative cost (evoke: "You may cast this card by paying
//! [cost] rather than paying its mana cost", CR 702.74a), the spell is cast that way, so
//! "if its evoke cost was paid" applies. (Suspend: `tests/cards/m_the_face_of_boe.rs`.)

use crate::r105_util::card_from_text;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

const EVOKE: &str = "{T}: You may cast a spell with evoke from your hand. If you do, pay its evoke cost rather than its mana cost.";

#[test]
fn a_spell_cast_for_its_evoke_cost_is_evoked() {
    cr!("118.9", "608.2g", "702.74a");
    ruling!(
        "Mulldrifter",
        "If you pay the evoke cost, you can have Mulldrifter's own triggered ability resolve before the evoke triggered ability."
    );
    let mut t = TestGame::new(2);
    let c = card_from_text("Evoke Engine", "{3}", "Artifact", None, EVOKE);
    let engine = t.custom(P0, c, Zone::Battlefield);
    // Mulldrifter ({4}{U}; evoke {2}{U}) with three Islands: cast for {2}{U}.
    let drifter = t.hand(P0, "Mulldrifter");
    let islands = t.lands(P0, "Island", 3);
    t.library_top(P0, "Plains");
    t.library_top(P0, "Plains");
    t.answer_choose(P0, &[Entity::Object(drifter)]);
    t.activate(P0, engine, 0, &[]).unwrap();
    t.resolve();
    assert!(islands.iter().all(|i| t.obj_now(*i).tapped));
    assert_eq!(t.stack_len(), 1, "Mulldrifter is on the stack");
    t.resolve_all();
    // It entered, drew two cards, and was sacrificed: its evoke cost was paid.
    assert_eq!(t.hand_size(P0), 2);
    assert!(t.in_graveyard(P0, "Mulldrifter"));
    assert!(t.named_on_battlefield("Mulldrifter").is_empty());
}

#[test]
fn a_card_without_the_keyword_isnt_offered() {
    cr!("118.9", "608.2g");
    let mut t = TestGame::new(2);
    let c = card_from_text("Evoke Engine", "{3}", "Artifact", None, EVOKE);
    let engine = t.custom(P0, c, Zone::Battlefield);
    let bears = t.hand(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 2);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    t.activate(P0, engine, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.stack_len(), 0);
    assert!(t.in_hand(P0, "Grizzly Bears"));
}
