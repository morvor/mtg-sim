//! "Enchanted creature" in a trigger condition, then a revealed card: "that card" is the card,
//! "that creature" (and the "it" that gets power or a keyword) the enchanted creature
//! (Paroxysm's wording), CR 608.2k.

use super::basic_effects_common::oracle_card;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// An Aura of P0's with `text` on P1's Hill Giant, in P1's upkeep, with a new `card` on top of
/// P1's library; everything resolved. Returns the game and the Giant.
fn upkeep(text: &str, card: &str) -> (TestGame, ObjectId) {
    let aura = oracle_card("Test Aura", "Enchantment — Aura", text);
    assert!(aura.is_fully_supported(), "{:?}", aura.unsupported_text());
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let g = t.battlefield(P1, "Hill Giant");
    let a = t.custom(P0, aura, Zone::Battlefield);
    t.g.attach(a, Entity::Object(g));
    t.g.recompute();
    let c = t.library_top(P1, card);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.zone(c), Zone::Library(P1), "it's only revealed");
    (t, g)
}

#[test]
fn that_creature_is_the_enchanted_creature_and_not_the_revealed_card() {
    cr!("608.2k");
    let at = "Enchant creature\nAt the beginning of the upkeep of enchanted creature's controller, that player reveals the top card of their library.";
    // "It" gets a keyword, and a creature card revealed isn't "that creature".
    let text = format!("{at} If that card is a creature card, destroy that creature. Otherwise, it gains flying until end of turn.");
    let (t, g) = upkeep(&text, "Grizzly Bears");
    assert_eq!(t.zone(g), Zone::Graveyard(P1));
    let (mut t, g) = upkeep(&text, "Forest");
    assert!(t.on_battlefield(g));
    assert!(t.obj_now(g).chars.has_keyword(KeywordKind::Flying));
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj_now(g).chars.has_keyword(KeywordKind::Flying));
    // Paroxysm itself.
    let text = format!("{at} If that card is a land card, destroy that creature. Otherwise, it gets +3/+3 until end of turn.");
    let (t, g) = upkeep(&text, "Forest");
    assert_eq!(t.zone(g), Zone::Graveyard(P1));
    let (t, g) = upkeep(&text, "Shock");
    assert_eq!(t.pt(g), (6, 6));
}
