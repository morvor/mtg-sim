//! "Return it from your graveyard to ..." about a card discarded or milled by an earlier
//! instruction that went somewhere else: what RulesGuru's question 254 is about
//! (`rulesguru_rg12a_casting.rs`), on the other cards worded that way, and on those that say
//! "put it onto the battlefield from your graveyard" and "you may cast this card from your
//! graveyard" (the review's).

use crate::r_s01_common::triggers_on_stack;
use crate::r_s06_common::activate_containing;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::{order, top_source, yes_no_since};
use crate::rulesguru_rg11a_common::shuffles;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn sivriss_returns_the_milled_card_only_from_the_graveyard() {
    cr!("101.3", "608.2c", "614.6", "701.17a");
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

/// Mind Rot discards a card with madness and another one. If Pure Intentions's ability
/// resolves before the madness ability, the first is in exile and stays there; if it
/// resolves after P0 declined to cast that card, it's found in the graveyard.
#[test]
fn pure_intentions_returns_only_the_discarded_cards_in_the_graveyard() {
    cr!("101.3", "400.7k", "603.3b", "608.2c", "702.35a", "702.35c");
    let mut seen = vec![];
    for first in [0, 1] {
        let mut t = game(&["Pure Intentions", "Mind Rot", "Stromkirk Occultist"]);
        let intentions = t.hand(P0, "Pure Intentions");
        cast_for(&mut t, P0, intentions, "W", &[]);
        t.resolve_all();
        let mad = t.hand(P0, "Stromkirk Occultist");
        let bears = t.hand(P0, "Grizzly Bears");
        order(&mut t, P0, &[1 - first, first]);
        t.answer_yes(P0, false); // (to cast it with madness)
        sorcery(&mut t, P1, "Mind Rot", "BCC", &[Entity::Player(P0)]);
        assert_eq!(
            [t.zone(mad), t.zone(bears)],
            [Zone::Exile, Zone::Graveyard(P0)]
        );
        assert_eq!((t.stack_len(), triggers_on_stack(&t, "adness")), (2, 1));
        let madness_first = top_source(&t) == t.g.current(mad);
        seen.push(madness_first);
        t.resolve();
        if madness_first {
            assert_eq!(t.zone(mad), Zone::Graveyard(P0));
        } else {
            assert_eq!([t.zone(mad), t.zone(bears)], [Zone::Exile, Zone::Hand(P0)]);
        }
        t.resolve();
        let then = if madness_first {
            Zone::Hand(P0)
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!([t.zone(mad), t.zone(bears)], [then, Zone::Hand(P0)]);
    }
    assert_eq!(seen.len(), 2);
    assert_ne!(seen[0], seen[1], "P0 chose both orders");
}

/// "Whenever you discard one or more cards, exile them from your graveyard.", and "you may
/// exile one of them from your graveyard. If you do, you may cast it this turn.": a card with
/// madness is found in the graveyard if its ability resolved first and P0 didn't cast it,
/// like the one card of "Whenever you discard a card" (Bag of Holding).
#[test]
fn one_or_more_cards_discarded_are_found_after_madness() {
    cr!("400.7k", "603.3b", "702.35c");
    for name in [
        "Toluz, Clever Conductor",
        "Conspiracy Theorist",
        "Bag of Holding",
    ] {
        let mut seen = vec![];
        for first in [0, 1] {
            let mut t = game(&[name, "Mind Rot", "Stromkirk Occultist"]);
            let permanent = t.battlefield(P0, name);
            let mad = t.hand(P0, "Stromkirk Occultist");
            order(&mut t, P0, &[1 - first, first]);
            sorcery(&mut t, P1, "Mind Rot", "BCC", &[Entity::Player(P0)]);
            assert_eq!((t.stack_len(), t.zone(mad)), (2, Zone::Exile), "{name}");
            let madness_first = top_source(&t) != permanent;
            seen.push(madness_first);
            if madness_first {
                t.answer_yes(P0, false); // (to cast it with madness)
                t.resolve();
                assert_eq!(t.zone(mad), Zone::Graveyard(P0), "{name}");
                t.answer_yes(P0, true); // (Conspiracy Theorist's "you may")
                t.answer_choose(P0, &[Entity::Object(t.g.current(mad))]);
                t.resolve();
                assert_eq!(t.zone(mad), Zone::Exile, "{name}");
            } else {
                t.resolve();
                t.clear_answers();
                t.answer_yes(P0, false);
                t.resolve();
                assert_eq!(t.zone(mad), Zone::Graveyard(P0), "{name}");
            }
            assert_eq!(t.stack_len(), 0);
        }
        assert_ne!(seen[0], seen[1], "{name}: P0 chose both orders");
    }
}

/// The fourth Yidaro cycled is put onto the battlefield "from your graveyard", so not if
/// Leyline of the Void exiled it; the first three aren't shuffled into the library then
/// either, though the library is shuffled.
#[test]
fn the_fourth_yidaro_cycled_enters_only_from_the_graveyard() {
    cr!("101.3", "608.2c", "614.6", "702.29c");
    let yidaro = "Yidaro, Wandering Monster";
    ruling!(
        "Yidaro, Wandering Monster",
        "If you cycle Yidaro but it isn't in your graveyard as the triggered ability resolves, you can't put it onto the battlefield or shuffle it into your library. You'll still shuffle your library"
    );
    for leyline in [false, true] {
        let mut t = game(&[yidaro, "Leyline of the Void"]);
        if leyline {
            t.battlefield(P1, "Leyline of the Void");
        }
        for k in 1..=4 {
            for _ in 0..3 {
                t.library_top(P0, "Forest");
            }
            let card = t.hand(P0, yidaro);
            add_mana(&mut t, P0, "RC");
            let shuffled = shuffles(&t, P0);
            activate_containing(&mut t, P0, card, "Cycling").unwrap();
            t.resolve_all();
            let then = match (leyline, k) {
                (true, _) => Zone::Exile,
                (false, 4) => Zone::Battlefield,
                (false, _) => Zone::Library(P0),
            };
            assert_eq!(t.zone(card), then, "Leyline {leyline}, Yidaro {k}");
            assert_eq!(shuffles(&t, P0) - shuffled, usize::from(k < 4), "{k}");
        }
    }
}

/// Sand Golem's delayed trigger finds the card in the graveyard it was discarded to, not in
/// exile.
#[test]
fn sand_golem_comes_back_only_from_the_graveyard() {
    cr!("101.3", "603.7c", "608.2c", "614.6");
    for leyline in [false, true] {
        let mut t = game(&["Sand Golem", "Mind Rot", "Leyline of the Void"]);
        if leyline {
            t.battlefield(P1, "Leyline of the Void");
        }
        let golem = t.hand(P0, "Sand Golem");
        t.set_step(P1, Step::PrecombatMain);
        sorcery(&mut t, P1, "Mind Rot", "BCC", &[Entity::Player(P0)]);
        t.settle();
        // (It was discarded, wherever it went.)
        assert_eq!(t.stack_len(), 1);
        t.resolve_all();
        let discarded = if leyline {
            Zone::Exile
        } else {
            Zone::Graveyard(P0)
        };
        assert_eq!(t.zone(golem), discarded);
        t.advance_to(P1, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1, "the delayed triggered ability");
        t.resolve_all();
        if leyline {
            assert_eq!(t.zone(golem), Zone::Exile);
        } else {
            assert_eq!(t.zone(golem), Zone::Battlefield);
            assert_eq!(t.counters(golem, "+1/+1"), 1);
        }
    }
}

/// "You may cast this card from your graveyard" as an ability resolves: not a card exiled in
/// response.
#[test]
fn cards_cast_from_the_graveyard_by_their_own_triggers_must_still_be_there() {
    cr!("101.3", "400.7", "608.2g");
    type Setup = fn(&mut TestGame);
    let cases: [(&str, &str, Setup); 2] = [
        ("Sproutback Trudge", "GG", |t| {
            t.g.gain_life(P0, 9);
            t.advance_to(P0, Step::End);
        }),
        ("Syrix, Carrier of the Flame", "BRCC", |t| {
            let phoenix = t.battlefield(P0, "Shard Phoenix");
            t.g.destroy(phoenix, None);
        }),
    ];
    for (name, mana, trigger) in cases {
        for exiled in [false, true] {
            let mut t = game(&[name, "Shard Phoenix"]);
            let card = t.graveyard(P0, name);
            trigger(&mut t);
            t.settle();
            assert_eq!(t.stack_len(), 1, "{name}");
            if exiled {
                let now = t.g.current(card);
                t.g.move_object(now, Zone::Exile, MoveCause::Exile, None);
            }
            add_mana(&mut t, P0, mana);
            t.answer_yes(P0, true);
            t.resolve_all();
            let then = if exiled {
                Zone::Exile
            } else {
                Zone::Battlefield
            };
            assert_eq!(t.zone(card), then, "{name}");
        }
    }
}

/// "Return this card from your graveyard to the battlefield ..." as an activated ability: not
/// once the card was exiled in response, nor, activated twice, once the card came back and
/// died again.
#[test]
fn a_card_returned_by_its_own_ability_must_still_be_where_it_was() {
    cr!("101.3", "400.7");
    let sorcery_speed = [
        (
            "Garland, Knight of Cornelia // Chaos, the Endless",
            "BBRRCCC",
        ),
        ("Startled Awake // Persistent Nightmare", "UUCCC"),
    ];
    let at_any_time = [
        ("Razorlash Transmogrant", "BBCCCC"),
        ("Retrofitted Transmogrant", "BCCC"),
    ];
    for (name, mana) in sorcery_speed.into_iter().chain(at_any_time) {
        for times in [1, 2] {
            if times == 2 && !at_any_time.iter().any(|(n, _)| *n == name) {
                continue;
            }
            for gone in [false, true] {
                let mut t = game(&[name]);
                let card = t.graveyard(P0, name);
                for _ in 0..times {
                    add_mana(&mut t, P0, mana);
                    activate_containing(&mut t, P0, card, "graveyard").unwrap();
                }
                assert_eq!(t.stack_len(), times, "{name}");
                if times == 2 {
                    t.resolve();
                    assert_eq!(t.zone(card), Zone::Battlefield, "{name}");
                }
                let now = t.g.current(card);
                if gone && times == 2 {
                    t.g.destroy(now, None);
                } else if gone {
                    t.g.move_object(now, Zone::Exile, MoveCause::Exile, None);
                }
                t.settle();
                let there = t.zone(card);
                t.resolve_all();
                let then = if gone { there } else { Zone::Battlefield };
                assert_eq!(t.zone(card), then, "{name}, activated {times} times");
            }
        }
    }
}
