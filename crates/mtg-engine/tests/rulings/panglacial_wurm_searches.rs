//! Panglacial Wurm ("While you're searching your library, you may cast this card from your
//! library."): who decides whether it's cast, and at which moment of a search.

use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn opposition_agents_controller_decides_whether_the_wurm_is_cast() {
    cr!("724.5", "724.5a", "608.2g");
    ruling!(
        "Opposition Agent",
        "While controlling an opponent, you make all choices and decisions for that player."
    );
    // P0 searches with P1's Opposition Agent on the battlefield: whatever P0 would do, P1
    // decides, and P0 pays for the Wurm and controls it.
    for cast in [true, false] {
        let mut t = game(&["Opposition Agent", "Panglacial Wurm", "Rampant Growth"]);
        t.battlefield(P1, "Opposition Agent");
        let wurm = t.library_top(P0, "Panglacial Wurm");
        let forests = t.lands(P0, "Forest", 7);
        let theirs = t.lands(P1, "Forest", 7);
        t.answer_yes(P1, cast);
        t.answer_yes(P0, !cast);
        let growth = t.hand(P0, "Rampant Growth");
        cast_for(&mut t, P0, growth, "GC", &[]);
        t.resolve();
        assert!(theirs.iter().all(|f| !t.obj_now(*f).tapped));
        assert!(forests.iter().all(|f| t.obj_now(*f).tapped == cast));
        let zone = if cast { Zone::Stack } else { Zone::Library(P0) };
        assert_eq!(t.zone(wurm), zone);
        assert_eq!(t.obj_now(wurm).controller, P0);
        // Only while searching: P0's next decision is their own again.
        assert_eq!(mtg_engine::player_control::decider(&t.g, P0), P0);
    }
}

#[test]
fn the_wurm_cant_be_cast_once_the_search_has_found_a_card() {
    cr!("701.23h", "608.2g");
    ruling!(
        "Panglacial Wurm",
        "you must do so before you find any cards with the search effect"
    );
    // Verdant Crescendo: "Search your library for a basic land card and put it onto the
    // battlefield tapped. Search your library and graveyard for a card named Nissa, Nature's
    // Artisan, reveal it, put it into your hand, then shuffle." is one search.
    let mut t = game(&["Verdant Crescendo", "Panglacial Wurm"]);
    let nissa = t.library_top(P0, "Nissa, Nature's Artisan");
    let forest = t.library_top(P0, "Forest");
    let wurm = t.library_top(P0, "Panglacial Wurm");
    t.lands(P0, "Forest", 7);
    let from = t.asked().len();
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(forest)]);
    t.answer_choose(P0, &[Entity::Object(nissa)]);
    let crescendo = t.hand(P0, "Verdant Crescendo");
    cast_for(&mut t, P0, crescendo, "GCCC", &[]);
    t.resolve();
    assert!(t.on_battlefield(forest));
    assert!(t.in_hand(P0, "Nissa, Nature's Artisan"));
    let offer = |d: &Decision| matches!(d, Decision::YesNo { .. });
    assert_eq!(asked_of(&t, P0, from, offer), 1);
    assert_eq!(t.zone(wurm), Zone::Library(P0));
}
