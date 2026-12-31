//! Situations of the "Name the Rule" quiz on Secrets of Strixhaven (docs/question-sets/README.md)
//! in our own words: spells copied as they're cast, paradigm, and costs.

use crate::ntr_common::*;
use crate::r_p053_common::concede;
use crate::r_s01_common::{creatures, stack_library, tokens, triggers_on_stack};
use crate::r_s11_common::spells_copied;
use crate::r_s17_common::name_of;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Advances to P0's next precombat main phase, whose abilities are then on the stack.
fn next_main(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
}

#[test]
fn the_spells_among_cards_exiled_and_a_paradigm_spell_copied() {
    cr!("702.192a", "707.10", "608.2g", "712.8b", "712.11b", "716.3a", "723.3");
    question!("name-the-rule", "sos-3");
    const CAPSTONE: &str = "Improvisation Capstone";
    const RESEARCHERS: &str = "Joined Researchers // Secret Rendezvous";
    const LINDBLUM: &str = "Lindblum, Industrial Regency // Mage Siege";
    const GWEN: &str = "Gwen Stacy // Ghost-Spider";
    for face in ["Gwen Stacy", "Ghost-Spider"] {
        let mut t = game(&[
            "Aziza, Mage Tower Captain",
            CAPSTONE,
            "Rearing Embermare",
            RESEARCHERS,
            LINDBLUM,
            GWEN,
        ]);
        t.battlefield(P0, "Aziza, Mage Tower Captain");
        for _ in 0..2 {
            creature_token(&mut t, P0, "Spirit", "W", (1, 1));
        }
        let top = stack_library(
            &mut t,
            P0,
            &["Rearing Embermare", RESEARCHERS, LINDBLUM, GWEN],
        );
        let capstone = t.hand(P0, CAPSTONE);
        cast_for(&mut t, P0, capstone, "RRCCCCC", &[]);
        t.settle();
        let team: Vec<Entity> = creatures(&t, P0).iter().map(|c| o(*c)).collect();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &team);
        t.resolve();
        assert_eq!(spells_copied(&t), 1);
        // The copy: the Embermare.
        t.answer_choose_moved(P0, &[o(top[0])]);
        t.resolve();
        assert_eq!(t.zone(top[0]), Zone::Stack);
        t.resolve();
        assert!(t.on_battlefield(top[0]));
        // The card itself: three cards, 2 + 0 + 2.
        choose_option(&mut t, P0, &[face, "Mage Siege", "Joined Researchers"]);
        t.answer_choose_moved(P0, &[o(top[1]), o(top[2]), o(top[3])]);
        let from = t.asked().len();
        t.resolve();
        assert!(top[1..].iter().all(|c| t.zone(*c) == Zone::Stack));
        let mut names: Vec<String> = top[1..].iter().map(|c| name_of(&t, *c)).collect();
        names.sort();
        let mut expected = ["Joined Researchers", "Mage Siege", face].map(String::from);
        expected.sort();
        assert_eq!(names, expected);
        let options = options_offered(&t, P0, from).concat();
        assert!(
            !options.iter().any(|x| x.contains("Rendezvous")),
            "{options:?}"
        );
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), 3);
        // Only the first Capstone that resolved made an ability; it's one copy each turn.
        for _ in 0..2 {
            next_main(&mut t);
            assert_eq!(triggers_on_stack(&t, ""), 1);
            t.answer_yes(P0, false);
            t.resolve_all();
        }
    }
}

#[test]
fn a_paradigm_spell_copied_from_a_card_of_a_player_who_leaves() {
    cr!("702.192a", "108.3", "707.10", "800.4a", "603.7");
    question!("name-the-rule", "sos-10");
    supported("Reenact the Crime");
    let mut t = main_phase(3);
    for p in [P0, P1, P2] {
        stack_library(&mut t, p, &["Wastes"; 20]);
    }
    let dissertation = t.hand(P1, "Decorum Dissertation");
    t.g.discard(P1, dissertation, None);
    t.settle();
    let dissertation = t.g.current(dissertation);
    let reenact = t.hand(P0, "Reenact the Crime");
    t.answer_targets(P0, &[o(dissertation)]);
    add_mana(&mut t, P0, "UUUC");
    t.cast(P0, reenact).go();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P2.into()]);
    t.resolve_all();
    assert_eq!((t.hand_size(P2), t.life(P2)), (2, 18));
    for gone in [false, true] {
        if gone {
            concede(&mut t, P1);
        }
        let life = t.life(P2);
        t.advance_to(P2, Step::End);
        let hand = t.hand_size(P2);
        t.advance_to(P0, Step::PrecombatMain);
        t.settle();
        assert_eq!(waiting(&t), 1, "{gone}");
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[P2.into()]);
        t.resolve_all();
        assert_eq!(
            (t.hand_size(P2), t.life(P2)),
            (hand + 2, life - 2),
            "{gone}"
        );
    }
}

#[test]
fn cards_leaving_the_graveyard_as_a_flashback_spell_is_cast_and_paid_for() {
    cr!("601.2a", "601.2f", "601.2g", "603.2c", "702.34a", "605.3a");
    question!("name-the-rule", "sos-12");
    for rouser in [true, false] {
        let mut t = game(&[
            "Spirit Mascot",
            "Rubble Rouser",
            "Wilt in the Heat",
            "Flashback",
        ]);
        let mascot = t.battlefield(P0, "Spirit Mascot");
        let dwarf = t.battlefield(P0, "Rubble Rouser");
        let bear = t.battlefield(P1, "Grizzly Bears");
        let wilt = t.graveyard(P0, "Wilt in the Heat");
        let flashback = t.hand(P0, "Flashback");
        cast_for(&mut t, P0, flashback, "R", &[o(wilt)]);
        t.resolve_all();
        // Nothing but {W} and the Dwarf's {R}, or {W} and {R}.
        let wilt = t.g.current(wilt);
        if rouser {
            add_mana(&mut t, P0, "W");
        } else {
            tap(&mut t, dwarf);
            add_mana(&mut t, P0, "RW");
        }
        t.cast(P0, wilt)
            .method(CastMethod::Keyword(KeywordKind::Flashback))
            .target(bear)
            .go();
        t.settle();
        assert_eq!(t.zone(wilt), Zone::Stack);
        assert_eq!(
            triggers_on_stack(&t, "leave your graveyard"),
            1 + usize::from(rouser)
        );
        t.resolve_all();
        assert_eq!(t.counters(mascot, "+1/+1"), 1 + u32::from(rouser));
        assert_eq!(t.life(P1), 20 - i32::from(rouser));
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Wilt in the Heat"));
    }
}

#[test]
fn storm_counts_the_spells_cast_before_and_a_copy_counters_the_response() {
    cr!("702.40a", "608.2c", "608.2h", "608.2b", "707.10");
    question!("name-the-rule", "sos-14");
    let mut t = game(&[
        "Prismari, the Inspiration",
        "Snooping Page",
        "Burrog Barrage",
        "Masterful Flourish",
        "Brush Off",
    ]);
    let prismari = t.battlefield(P0, "Prismari, the Inspiration");
    let page = t.battlefield(P1, "Snooping Page");
    let barrage = t.hand(P0, "Burrog Barrage");
    cast_for(&mut t, P0, barrage, "GC", &[o(prismari), o(page)]);
    t.settle();
    // Storm triggers though nothing was cast before.
    assert_eq!(waiting(&t), 1);
    let flourish = t.hand(P1, "Masterful Flourish");
    let flourish = cast_for(&mut t, P1, flourish, "B", &[o(page)]);
    t.settle();
    let brush = t.hand(P0, "Brush Off");
    cast_for(&mut t, P0, brush, "UC", &[o(flourish)]);
    t.settle();
    t.answer_yes(P0, false);
    t.answer_yes(P0, false);
    t.resolve();
    assert_eq!(spells_copied(&t), 2);
    t.resolve();
    assert!(t.in_graveyard(P1, "Masterful Flourish"));
    t.resolve_all();
    assert_eq!(spells_copied(&t), 2);
    assert_eq!(t.pt(prismari), (8, 7));
    // (Without indestructible, the Page takes 8 damage.)
    assert!(t.in_graveyard(P1, "Snooping Page"));
}

#[test]
fn a_creature_that_makes_the_spell_cheaper_sacrificed_for_its_casualty_cost() {
    cr!("601.2f", "601.2h", "702.41a", "702.153a", "707.10", "702.34a");
    question!("name-the-rule", "sos-15");
    // Two creatures, Witherbloom among them, are counted before it's sacrificed; {2}{W}{W} is
    // enough, and less isn't.
    for mana in ["WWCC", "WWC"] {
        let mut t = game(&[
            "Silverquill, the Disputant",
            "Witherbloom, the Balancer",
            "Antiquities on the Loose",
        ]);
        t.battlefield(P0, "Silverquill, the Disputant");
        let witherbloom = t.battlefield(P0, "Witherbloom, the Balancer");
        let card = t.graveyard(P0, "Antiquities on the Loose");
        add_mana(&mut t, P0, mana);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer_choose(P0, &[o(witherbloom)]);
        let method = CastMethod::Keyword(KeywordKind::Flashback);
        let cast = t.cast(P0, card).method(method).try_go();
        if mana.len() == 3 {
            assert!(cast.is_err() && t.on_battlefield(witherbloom));
            continue;
        }
        cast.unwrap();
        t.settle();
        assert!(!t.on_battlefield(witherbloom));
        assert!(t.g.players[0].mana_pool.is_empty());
        t.resolve();
        assert_eq!((spells_copied(&t), t.stack_len()), (1, 2));
        // The copy wasn't cast at all: no counters.
        t.resolve();
        let first = tokens(&t, P0);
        assert_eq!(first.len(), 2);
        assert!(first.iter().all(|s| t.counters(*s, "+1/+1") == 0));
        t.resolve();
        let all = tokens(&t, P0);
        assert_eq!(all.len(), 4);
        assert!(all.iter().all(|s| t.counters(*s, "+1/+1") == 1));
    }
}
