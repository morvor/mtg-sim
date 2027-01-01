//! "Return it from your graveyard to ..." about a card discarded or milled by an earlier
//! instruction that went somewhere else: what RulesGuru's question 254 is about
//! (`rulesguru_rg12a_casting.rs`), on the other cards worded that way.

use crate::r_s01_common::triggers_on_stack;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::yes_no_since;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn sivriss_returns_the_milled_card_only_from_the_graveyard() {
    cr!("608.2c", "701.17a", "701.17c");
    for leyline in [false, true] {
        let mut t = game(&["Sivriss, Nightmare Speaker", "Leyline of the Void"]);
        let sivriss = t.battlefield(P0, "Sivriss, Nightmare Speaker");
        t.battlefield(P0, "Gray Ogre");
        if leyline {
            t.battlefield(P1, "Leyline of the Void");
        }
        let card = t.library_top(P0, "Craw Wurm");
        fresh(&mut t);
        activate_containing_at(&mut t, P0, sivriss, "you mill a card", &[]).unwrap();
        let from = t.asked().len();
        t.answer_yes(P1, false);
        t.resolve_all();
        assert_eq!(yes_no_since(&t, P1, from), 1);
        let then = if leyline { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(card), then);
    }
}

#[test]
fn pure_intentions_returns_only_the_discarded_cards_in_the_graveyard() {
    cr!("608.2c", "702.35a");
    let mut t = game(&["Pure Intentions", "Mind Rot", "Stromkirk Occultist"]);
    let intentions = t.hand(P0, "Pure Intentions");
    cast_for(&mut t, P0, intentions, "W", &[]);
    t.resolve_all();
    let mad = t.hand(P0, "Stromkirk Occultist");
    let bears = t.hand(P0, "Grizzly Bears");
    sorcery(&mut t, P1, "Mind Rot", "BCC", &[Entity::Player(P0)]);
    assert_eq!(
        [t.zone(mad), t.zone(bears)],
        [Zone::Exile, Zone::Graveyard(P0)]
    );
    t.settle();
    assert_eq!((t.stack_len(), triggers_on_stack(&t, "adness")), (2, 1));
    // Pure Intentions's ability resolves first.
    let top = *t.g.stack.last().unwrap();
    if t.g.describe(top).contains("adness") || t.g.ability_source_of(top) == t.g.current(mad) {
        t.g.stack.swap(0, 1);
    }
    t.resolve();
    assert_eq!([t.zone(mad), t.zone(bears)], [Zone::Exile, Zone::Hand(P0)]);
    assert_eq!(t.g.player(P0).hand.len(), 1);
}
