//! Henzie "Toolbox" Torre: "Each creature spell you cast with mana value 4 or greater has
//! blitz. The blitz cost is equal to its mana cost." The back face of a modal
//! double-faced card is cast with that face's characteristics (CR 712.11b, 601.3e), so
//! it may be cast with the blitz Henzie gives it.

use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn henzie_blitz_casts_a_modal_double_faced_cards_back_face() {
    cr!("712.11b", "702.152a", "601.3e");
    ruling!(
        "Henzie \"Toolbox\" Torre",
        "If the back face of a modal double-faced card is a creature with mana value 4 or greater, you may cast it using the blitz ability granted by Henzie."
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Henzie \"Toolbox\" Torre");
    t.lands(P0, "Island", 4);
    t.library_top(P0, "Plains");
    // Kianne, Dean of Substance ({2}{G}, mana value 3) // Imbraham, Dean of Theory
    // ({2}{U}{U}, mana value 4): only the back face has blitz, for {2}{U}{U}.
    let card = t.hand(P0, "Kianne, Dean of Substance // Imbraham, Dean of Theory");
    let blitz: Vec<_> =
        t.g.cast_options(P0, card)
            .into_iter()
            .filter(|o| o.method == CastMethod::Keyword(KeywordKind::Blitz))
            .map(|o| o.face)
            .collect();
    assert_eq!(blitz, vec![FaceState::Back]);
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Blitz))
        .go();
    t.resolve_all();
    let imbraham = t.named_on_battlefield("Imbraham, Dean of Theory");
    assert_eq!(imbraham.len(), 1, "{}", t.dump_log());
    let i = imbraham[0];
    assert!(
        t.obj_now(i).has_keyword(KeywordKind::Haste),
        "blitz gives haste"
    );
    // Sacrificed at the beginning of the next end step; its controller draws a card.
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(!t.on_battlefield(i));
    assert!(t.in_hand(P0, "Plains"), "{}", t.dump_log());
}
