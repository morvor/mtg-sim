//! CR 601.3e, 716.3a: whether a card can be cast as a spell with certain qualities is judged
//! by the characteristics the spell would have. A land card with an Adventure (Lindblum //
//! Mage Siege) can be cast only as the Adventure, an instant of mana value 3; the land, with
//! no mana cost, says nothing about it.

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";

/// "Whenever you cast a spell from your hand, reveal the top X cards of your library, where X
/// is that spell's mana value. You may cast a spell with mana value X or less from among cards
/// revealed this way without paying its mana cost. Put the rest on the bottom of your library
/// in a random order." P0 casts `spell`, with Lindblum on top of the library: whether Mage
/// Siege was cast.
fn invocation(spell: &str, land: &str) -> bool {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, "Sunbird's Invocation");
    t.lands(P0, land, 3);
    let lindblum = t.library_top(P0, LINDBLUM);
    let s = t.hand(P0, spell);
    t.answer_yes(P0, true);
    t.answer_choose_moved(P0, &[lindblum.into()]);
    t.cast(P0, s).go();
    t.resolve_all();
    let now = t.g.current(lindblum);
    let cast = t.named_on_battlefield("Wizard Token").len() == 1;
    // On an adventure in exile, or on the bottom of the library with the rest.
    let to = if cast { Zone::Exile } else { Zone::Library(P0) };
    assert_eq!(t.zone(now), to, "{spell}");
    cast
}

#[test]
fn a_land_cards_adventure_is_judged_as_the_spell_it_would_be() {
    cr!("601.3e", "716.3a", "202.3a");
    // Quicken ({U}): mana value 1 or less. Lindblum's is 0, Mage Siege's 3.
    assert!(!invocation("Quicken", "Island"));
    // Divination ({2}{U}).
    assert!(invocation("Divination", "Island"));
}
