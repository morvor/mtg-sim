//! CR 608.2h, 611.2c: what an effect created by a resolving ability determines as it
//! begins (the `resolve.rs` fresh mutation sample of mutation-2; no card in the pool has
//! these wordings, so the cards are custom ones with compiled text).

use crate::r506_common::custom_card;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

/// "Add {R}" before an instruction that makes a land lose its land types: the land loses
/// them (and its abilities), and nothing makes it the color of the mana added (only "~
/// becomes that color" does, Foraging Wickermaw).
#[test]
fn losing_land_types_after_adding_mana_isnt_becoming_its_color() {
    cr!("608.2c", "613.1d", "613.1f");
    let mut t = TestGame::new(2);
    let rod = t.custom(
        P0,
        custom_card(
            "Unmaking Rod",
            "Artifact",
            None,
            "{0}: Add {R}. Target land loses all land types and abilities until end of turn.",
        ),
        Zone::Battlefield,
    );
    let forest = t.battlefield(P1, "Forest");
    t.activate(P0, rod, 0, &[Entity::Object(forest)])
        .expect("activated");
    t.resolve_all();
    let f = t.obj_now(forest);
    assert!(f.chars.subtypes.is_empty(), "{:?}", f.chars.subtypes);
    assert!(f.chars.abilities.is_empty());
    assert!(!f.chars.colors.contains(Color::Red), "it didn't become red");
}

/// "{X}: Creatures with power X or less don't untap during target player's next untap
/// step": X is determined as the effect begins (CR 608.2h, 107.3a), the creatures it
/// applies to as they would untap.
#[test]
fn an_untap_restrictions_amount_is_fixed_as_it_begins() {
    cr!("608.2h", "107.3a", "502.3");
    let mut t = TestGame::new(2);
    let rod = t.custom(
        P0,
        custom_card(
            "Binding Rod",
            "Artifact",
            None,
            "{X}: Creatures with power X or less don't untap during target player's next untap step.",
        ),
        Zone::Battlefield,
    );
    t.lands(P0, "Wastes", 2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.g.tap(bears);
    t.g.tap(giant);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.activate(P0, rod, 0, &[Entity::Player(P1)])
        .expect("activated");
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    assert!(t.obj_now(bears).tapped, "power 2: kept tapped");
    assert!(!t.obj_now(giant).tapped, "power 3: untapped");
}
