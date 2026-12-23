//! CR 603.12, 608.2c: "Discard a card, then draw a card. When you discard a [quality] card
//! this way, ..." asks what the discard discarded. The draw after it has an outcome of its
//! own: with Underrealm Lich ("If you would draw a card, instead look at the top three cards
//! of your library, ...") nothing is drawn, and the discard still happened.

use crate::r614_audit_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 with (or without) Underrealm Lich, five Islands on top of the library and, with
/// `discard`, that card in hand.
fn game(lich: bool, discard: Option<&str>) -> TestGame {
    let mut t = TestGame::new(2);
    if lich {
        t.battlefield(P0, "Underrealm Lich");
    }
    for _ in 0..8 {
        t.library_top(P0, "Island");
    }
    if let Some(card) = discard {
        t.hand(P0, card);
    }
    t.set_step(P0, Step::PrecombatMain);
    t
}

#[test]
fn fiery_encore_deals_damage_though_underrealm_lich_replaced_the_draw() {
    cr!("603.12", "608.2c", "614.6");
    ruling!(
        "Fiery Encore",
        "If you have no cards in hand as Fiery Encore resolves, you won’t be able to discard a card, but you will draw a card. No damage will be dealt."
    );
    supported("Fiery Encore");
    // Hill Giant ({3}{R}) deals 4 to the Colossus; a land or no card, nothing.
    for lich in [false, true] {
        for (discard, damage) in [
            (Some("Hill Giant"), 4),
            (Some("Ornithopter"), 0),
            (Some("Swamp"), 0),
            (None, 0),
        ] {
            let mut t = game(lich, discard);
            let wall = t.battlefield(P1, "Colossus of Akros");
            t.answer_targets(P0, &[obj(wall)]);
            cast_resolve(&mut t, P0, "Fiery Encore", &[]);
            let what = format!("lich {lich}, {discard:?}: {}", t.dump_log());
            assert_eq!(t.obj_now(wall).damage, damage, "{what}");
            assert_eq!(t.hand_size(P0), 1, "{what}");
        }
    }
}

#[test]
fn each_copy_of_fiery_encore_asks_about_its_own_discard() {
    cr!("603.12", "608.2c", "702.40a");
    ruling!(
        "Fiery Encore",
        "As each copy resolves, if you discarded a nonland card, the reflexive triggered ability triggers and you pick a target to be dealt damage. That ability will resolve before you deal with the next copy of Fiery Encore."
    );
    // After a Shock, storm makes one copy, which resolves first. With Hill Giant discarded to
    // the copy and Swamp to the original, or the other way around, one of them deals damage.
    for (first, second, after_the_copy) in [("Hill Giant", "Swamp", 4), ("Swamp", "Hill Giant", 0)]
    {
        let mut t = game(true, Some(first));
        t.hand(P0, second);
        let wall = t.battlefield(P1, "Colossus of Akros");
        cast_resolve(&mut t, P0, "Shock", &[Entity::Player(P1)]);
        for card in [first, second] {
            let card = t.g.find_in_zone(Zone::Hand(P0), card)[0];
            t.answer_choose(P0, &[obj(card)]);
        }
        t.answer_targets(P0, &[obj(wall)]);
        cast(&mut t, P0, "Fiery Encore", &[]);
        t.settle();
        assert_eq!(t.stack_len(), 2, "storm triggered: {}", t.dump_log());
        t.resolve();
        assert_eq!(t.stack_len(), 2, "a copy: {}", t.dump_log());
        t.resolve();
        t.settle();
        let triggered = usize::from(after_the_copy > 0);
        assert_eq!(t.stack_len(), 1 + triggered, "{first}: {}", t.dump_log());
        if triggered > 0 {
            t.resolve();
        }
        // The original is still on the stack.
        assert_eq!(t.stack_len(), 1, "{first}: {}", t.dump_log());
        assert_eq!(t.obj_now(wall).damage, after_the_copy, "{first}");
        t.resolve_all();
        assert_eq!(t.obj_now(wall).damage, 4, "{first}: {}", t.dump_log());
        assert!(t.in_graveyard(P0, first) && t.in_graveyard(P0, second));
    }
}

#[test]
fn flamethrower_sonata_asks_about_the_discarded_card() {
    cr!("603.12", "608.2c", "614.6");
    ruling!(
        "Torrent Sculptor // Flamethrower Sonata",
        "When you discard an instant or sorcery card this way, the reflexive triggered ability triggers"
    );
    supported("Torrent Sculptor // Flamethrower Sonata");
    for lich in [false, true] {
        for (discard, damage) in [("Shock", 1), ("Divination", 3), ("Hill Giant", 0)] {
            let mut t = game(lich, Some(discard));
            let wall = t.battlefield(P1, "Colossus of Akros");
            t.lands(P0, "Mountain", 2);
            let card = t.hand(P0, "Torrent Sculptor // Flamethrower Sonata");
            t.answer_targets(P0, &[obj(wall)]);
            t.cast(P0, card)
                .method(mtg_engine::object::CastMethod::Half(1))
                .go();
            t.resolve_all();
            let what = format!("lich {lich}, {discard}: {}", t.dump_log());
            assert_eq!(t.obj_now(wall).damage, damage, "{what}");
        }
    }
}

#[test]
fn kujatas_third_chapter_asks_about_the_discarded_card() {
    cr!("603.12", "608.2c", "614.6", "715.2b");
    ruling!(
        "Summon: Kujata",
        "If the discarded card has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
    );
    supported("Summon: Kujata");
    // "III — Fire — Discard a card, then draw two cards. When you discard a card this way,
    // this creature deals damage equal to that card's mana value to each opponent."
    // Blaze ({X}{R}) has mana value 1.
    for lich in [false, true] {
        for (discard, life) in [(Some("Hill Giant"), 16), (Some("Blaze"), 19), (None, 20)] {
            let mut t = game(lich, discard);
            let kujata = t.battlefield(P0, "Summon: Kujata");
            t.g.add_counters(obj(kujata), counters::LORE, 3, None);
            t.resolve_all();
            let what = format!("lich {lich}, {discard:?}: {}", t.dump_log());
            assert_eq!(t.life(P1), life, "{what}");
        }
    }
}
