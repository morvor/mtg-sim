//! Situations next to those of the notes of item rulings-notes-4, worked out from the rules.

use crate::r_notes1_common::*;
use crate::r_s01_common::{stack_library, supported, tokens};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s07_common::cast_methods;
use crate::r_s11_common::{can_turn_face_up, turn_face_up};
use crate::r_s25_common::{spell_copies, targets_of, x_of};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const ELDA: &str = "Elda, Conjurer of Spectacle";

#[test]
fn elda_gives_demonstrate_to_what_is_a_creature_spell_as_its_cast() {
    cr!("702.103b", "702.144a", "708.4", "707.2", "707.10", "702.37e");
    interp!("a-copy-of-a-face-down-spell-is-face-up");
    // Bestowed, it's no creature spell: the next one is the first.
    let mut t = TestGame::new(2);
    t.battlefield(P0, ELDA);
    let giant = t.battlefield(P0, "Hill Giant");
    let satyr = t.hand(P0, "Boon Satyr");
    rich(&mut t, P0);
    let bestow = (cast_methods(&mut t, P0, satyr).into_iter())
        .find(|m| *m != CastMethod::Normal)
        .unwrap();
    let spell = t.cast(P0, satyr).method(bestow).target(e(giant)).go();
    t.settle();
    assert_eq!(t.g.stack, vec![spell]);
    t.resolve_all();
    cast_rich(&mut t, P0, "Grizzly Bears", &[]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    // Face down it's a creature spell with no name. Its copies have no name either, but are face up,
    // and so are the tokens they become.
    let mut t = TestGame::new(2);
    t.battlefield(P0, ELDA);
    let card = t.hand(P0, "Gudul Lurker");
    only_mana(&mut t, P0, "CCC");
    let down = (cast_methods(&mut t, P0, card).into_iter())
        .find(|m| matches!(m, CastMethod::FaceDown(_)))
        .unwrap();
    let spell = t.cast(P0, card).method(down).go();
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.answer_yes(P0, true);
    t.resolve();
    let copies = spell_copies(&t);
    assert_eq!(t.g.stack, vec![spell, copies[0], copies[1]]);
    let nameless = |t: &TestGame, id: ObjectId| {
        let o = t.obj(id);
        !o.face_down && o.chars.name.is_empty() && o.chars.abilities.is_empty()
    };
    assert!(copies.iter().all(|c| nameless(&t, *c)));
    t.resolve_all();
    for p in [P0, P1] {
        let made = tokens(&t, p);
        assert_eq!(made.len(), 1);
        assert!(nameless(&t, made[0]));
        assert_eq!(t.pt(made[0]), (2, 2));
    }
    // Only the Lurker itself can be turned face up: megamorph, a 1/1 with a counter.
    only_mana(&mut t, P0, "U");
    let lurker = t.g.current(spell);
    assert!(can_turn_face_up(&mut t, P0, lurker));
    assert!(turn_face_up(&mut t, P0, lurker));
    assert_eq!(t.obj_now(lurker).chars.name, "Gudul Lurker");
    assert_eq!((t.pt(lurker), plus1(&t, lurker)), ((2, 2), 1));
    // X is the same for all.
    let mut t = TestGame::new(2);
    t.battlefield(P0, ELDA);
    let card = t.hand(P0, "Hangarback Walker");
    only_mana(&mut t, P0, "CCCC");
    t.cast(P0, card).x(2).go();
    t.settle();
    t.answer_yes(P0, true);
    t.resolve();
    assert!(spell_copies(&t).iter().all(|c| x_of(&t, *c) == Some(2)));
    t.resolve_all();
    let all = t.named_on_battlefield("Hangarback Walker");
    assert_eq!(all.len(), 3);
    assert!(all.iter().all(|w| plus1(&t, *w) == 2));
}

const LORD: &str = "Tresserhorn's Lord, Returned";

#[test]
fn tresserhorns_lords_price_has_to_be_payable_in_full() {
    cr!("118.12a", "121.2b", "121.3a", "119.8", "614.17b", "608.2b");
    supported(LORD);
    // (What keeps P0 from paying.)
    for (whose, name, can) in [
        (P0, "Sol Ring", true),
        // P1 can't draw three cards, or can: P1's Narset limits P0.
        (P0, "Narset, Parter of Veils", false),
        (P1, "Narset, Parter of Veils", true),
        (P1, "Spirit of the Labyrinth", false),
        // P0 can't pay life.
        (P0, "Platinum Emperion", false),
        (P1, "Platinum Emperion", true),
        // P0's own ability makes P0 sacrifice.
        (P0, "Sigarda, Host of Herons", true),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(whose, name);
        let bears: Vec<Entity> = (0..3)
            .map(|_| e(t.battlefield(P0, "Grizzly Bears")))
            .collect();
        t.answer_targets(P0, &[P1.into()]);
        let lord = enter(&mut t, P0, LORD);
        let (from, life) = (t.asked().len(), t.life(P0));
        t.answer_yes(P0, true);
        t.answer_choose(P0, &bears);
        let theirs = t.hand_size(P1);
        t.resolve();
        assert_eq!(!yes_no(&t, P0, from).is_empty(), can, "{whose} {name}");
        assert_eq!(t.on_battlefield(lord), can, "{whose} {name}");
        assert_eq!(t.named_on_battlefield("Grizzly Bears").is_empty(), can);
        assert_eq!(t.life(P0), life - if can { 3 } else { 0 });
        assert_eq!(t.hand_size(P1), theirs + if can { 3 } else { 0 });
    }
    // P1 becomes an illegal target: the ability doesn't resolve, and the Lord stays.
    let mut t = TestGame::new(2);
    t.answer_targets(P0, &[P1.into()]);
    let lord = enter(&mut t, P0, LORD);
    cast_rich(&mut t, P1, "Blossoming Calm", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(lord));
    // P1 had hexproof all along: without a target the ability is removed from the stack.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Aegis of the Gods");
    let lord = enter(&mut t, P0, LORD);
    assert_eq!(t.stack_len(), 0);
    assert!(t.on_battlefield(lord));
}

#[test]
fn a_player_mogis_cant_make_sacrifice_takes_the_damage() {
    cr!("118.12a", "614.17b");
    for sigarda in [false, true] {
        let mut t = TestGame::new(2);
        let mogis = t.battlefield(P0, "Mogis, God of Slaughter");
        let bears = t.battlefield(P1, "Grizzly Bears");
        if sigarda {
            t.battlefield(P1, "Sigarda, Host of Herons");
        }
        t.advance_to(P1, Step::Upkeep);
        t.settle();
        assert_eq!(waiting(&t, mogis), 1);
        let from = t.asked().len();
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[e(bears)]);
        t.resolve();
        assert_eq!(yes_no(&t, P1, from).is_empty(), sigarda);
        assert_eq!(t.on_battlefield(bears), sigarda);
        assert_eq!(t.life(P1), if sigarda { 18 } else { 20 });
    }
}

#[test]
fn while_a_life_total_cant_change_no_life_is_paid_gained_or_lost() {
    cr!("119.7", "119.8", "107.4f", "119.5", "701.12g", "120.3b");
    const FLARE: &str = "Flare of Fortitude";
    for flare in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        if flare {
            cast_rich(&mut t, P0, FLARE, &[]);
            t.resolve_all();
            assert!(has_kw(&t, bears, KeywordKind::Hexproof));
            assert!(has_kw(&t, bears, KeywordKind::Indestructible));
            // Not a permanent that comes later.
            let late = t.battlefield(P0, "Hill Giant");
            t.g.recompute();
            assert!(!has_kw(&t, late, KeywordKind::Hexproof));
        }
        let same = |n: i32| if flare { 20 } else { n };
        // Phyrexian mana.
        only_mana(&mut t, P0, "");
        let growth = t.hand(P0, "Mutagenic Growth");
        let can = t.cast(P0, growth).target(e(bears)).try_go().is_ok();
        assert_eq!(can, !flare);
        t.resolve_all();
        assert_eq!(t.life(P0), same(18));
        // P1 gains what P0 lost.
        let merchant = enter(&mut t, P1, "Gray Merchant of Asphodel");
        assert_eq!(waiting(&t, merchant), 1);
        t.resolve_all();
        assert_eq!(
            (t.life(P0), t.life(P1)),
            (same(16), if flare { 20 } else { 22 })
        );
        // Set, gained.
        cast_rich(&mut t, P0, "Lightning Helix", &[P1.into()]);
        t.resolve_all();
        assert_eq!(t.life(P0), same(19));
        t.answer_targets(P1, &[P0.into()]);
        enter(&mut t, P1, "Magister Sphinx");
        t.resolve_all();
        assert_eq!(t.life(P0), same(10));
        // Exchanged with a toughness of 13.
        let tree = t.battlefield(P1, "Tree of Perdition");
        t.answer_targets(P1, &[P0.into()]);
        activate_containing(&mut t, P1, tree, "Exchange").unwrap();
        t.resolve_all();
        assert_eq!(t.life(P0), same(13));
        assert_eq!(t.pt(tree), (0, if flare { 13 } else { 10 }));
        // Infect gives poison counters all the same.
        let agent = t.battlefield(P1, "Glistener Elf");
        crate::r_notes_2_common::hurt(&mut t, agent, P0.into(), 2);
        assert_eq!(t.g.player(P0).counter("poison"), 2);
    }
}

#[test]
fn jet_collectors_other_ability_brings_back_a_card_of_that_mana_value() {
    cr!("602.2b", "107.3g", "202.3e", "122.1h");
    const JET: &str = "Jet Collector";
    for (x, card, can) in [
        (2, "Grizzly Bears", true),
        (1, "Grizzly Bears", false),
        (0, "Hangarback Walker", true),
        (2, "Hooded Hydra", true),
        (4, "Hill Giant", true),
    ] {
        let mut t = TestGame::new(2);
        let jet = t.battlefield(P0, JET);
        let dead = t.graveyard(P0, card);
        t.graveyard(P1, card);
        only_mana(&mut t, P0, &format!("B{}", "C".repeat(x)));
        t.answer(
            P0,
            DecisionKind::X,
            mtg_engine::decision::Answer::Number(x as i64),
        );
        t.answer_targets(P0, &[e(dead)]);
        let from = t.asked().len();
        let done = activate_containing(&mut t, P0, jet, "finality");
        assert_eq!(done.is_ok(), can, "{x} {card}");
        if !can {
            continue;
        }
        let offered = crate::r_s02_common::target_candidates(&t, P0, from);
        assert!(offered.iter().all(|c| *c == vec![e(dead)]));
        t.resolve_all();
        if t.obj_now(dead).chars.power == Some(0) {
            // It died at once: a finality counter exiles it.
            assert_eq!(t.zone(dead), Zone::Exile, "{card}");
        } else {
            assert!(t.on_battlefield(dead));
            assert_eq!(t.counters(t.g.current(dead), "finality"), 1);
            crate::r_s02_common::destroy(&mut t, dead);
            assert_eq!(t.zone(dead), Zone::Exile);
        }
    }
}

#[test]
fn a_copy_of_consign_to_memory_finds_what_became_a_legal_target() {
    cr!("707.10c", "115.7d", "608.2b", "702.56a");
    // One target for two Consigns: without another to choose, the copy keeps the first
    // one's, and the card itself does nothing.
    let mut t = TestGame::new(2);
    let visionary = enter(&mut t, P1, "Elvish Visionary");
    let draw = crate::r_s25_common::abilities_from(&t, visionary)[0];
    only_mana(&mut t, P0, "UC");
    let card = t.hand(P0, "Consign to Memory");
    t.answer(
        P0,
        DecisionKind::OptionalCost,
        mtg_engine::decision::Answer::Number(1),
    );
    let spell = t.cast(P0, card).target(e(draw)).go();
    t.settle();
    // Consign's own triggered ability is a target too, but not as it resolves.
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    let copy = spell_copies(&t)[0];
    assert_eq!(targets_of(&t, copy), vec![e(draw)]);
    for c in crate::r_s02_common::target_candidates(&t, P0, from) {
        assert!(!c.contains(&e(copy)) && !c.contains(&e(spell)));
    }
    t.resolve();
    assert_eq!(t.g.stack, vec![spell]);
    let hand = t.hand_size(P1);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), hand);
    assert!(t.in_graveyard(P0, "Consign to Memory"));
}

#[test]
fn grandmother_goby_counts_mana_and_nothing_else_that_paid() {
    cr!("601.2h", "702.66a", "107.4f", "608.2h");
    const GOBY: &str = "Grandmother Goby";
    let fish = |t: &TestGame| crate::r_s05_common::tokens_with_subtype(t, P0, "Merfolk").len();
    // Phyrexian mana paid with life; delve; a cost paid otherwise.
    let mut t = TestGame::new(2);
    t.battlefield(P0, GOBY);
    let giant = t.battlefield(P1, "Hill Giant");
    only_mana(&mut t, P0, "CB");
    let dismember = t.hand(P0, "Dismember");
    t.cast(P0, dismember).target(e(giant)).go();
    t.resolve_all();
    assert_eq!((t.life(P0), fish(&t)), (18, 2));
    assert!(t.on_battlefield(giant));
    let mut t = TestGame::new(2);
    t.battlefield(P0, GOBY);
    stack_library(&mut t, P0, &["Forest", "Forest", "Forest", "Forest"]);
    let dead: Vec<Entity> = (0..7).map(|_| e(t.graveyard(P0, "Wastes"))).collect();
    only_mana(&mut t, P0, "U");
    let cruise = t.hand(P0, "Treasure Cruise");
    t.answer_choose(P0, &dead);
    t.cast(P0, cruise).go();
    t.resolve_all();
    assert_eq!(fish(&t), 1);
    // A copy of a noncreature spell isn't cast.
    let shock = cast_rich(&mut t, P1, "Shock", &[P0.into()]);
    cast_rich(&mut t, P0, "Dualcaster Mage", &[]);
    t.resolve();
    t.resolve_all();
    assert!(!t.g.stack.contains(&shock));
    assert_eq!(fish(&t), 1);
}

#[test]
fn a_mutating_creature_spell_copied_with_its_target_merges_twice() {
    cr!("707.10", "702.140c", "702.140d", "702.140e", "731.2d");
    // Double Major: "Copy target creature spell you control, except it isn't legendary if the
    // spell is legendary." No new target.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let rings: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P1, "Sol Ring")).collect();
    let gem = t.hand(P0, "Gemrazer");
    rich(&mut t, P0);
    let spell = t
        .cast(P0, gem)
        .method(CastMethod::Keyword(KeywordKind::Mutate))
        .target(e(bears))
        .go();
    cast_rich(&mut t, P0, "Double Major", &[e(spell)]);
    t.resolve();
    let copy = spell_copies(&t)[0];
    assert_eq!(targets_of(&t, copy), vec![e(bears)]);
    t.resolve();
    // The token on top: the Bears' permanent is a token now, and it's the same one.
    assert!(t.obj(bears).is_token());
    assert_eq!(waiting(&t, bears), 1);
    t.resolve();
    t.settle();
    assert_eq!(t.g.stack, vec![spell]);
    for r in &rings[1..] {
        t.answer_targets(P0, &[e(*r)]);
    }
    t.resolve();
    // Both Gemrazers' abilities see it mutate again.
    assert!(!t.obj(bears).is_token());
    assert_eq!(waiting(&t, bears), 2);
    t.resolve_all();
    assert!(rings.iter().all(|r| !t.on_battlefield(*r)));
    move_to(&mut t, bears, Zone::Graveyard(P0));
    assert!(t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P0, "Gemrazer"));
    assert_eq!(t.g.player(P0).graveyard.len(), 3, "and Double Major");
}

#[test]
fn a_collectors_once_is_for_each_object() {
    cr!("603.2", "400.7", "707.2");
    const EMERALD: &str = "Emerald Collector";
    let held = |t: &TestGame| {
        (t.g.player(P0).hand.iter())
            .filter(|c| t.g.obj(**c).chars.name == "Mox Emerald")
            .count()
    };
    let mut t = TestGame::new(2);
    let first = t.battlefield(P0, EMERALD);
    let second = t.battlefield(P0, EMERALD);
    cast_rich(&mut t, P0, "Brainstorm", &[]);
    t.resolve();
    assert_eq!((waiting(&t, first), waiting(&t, second)), (1, 1));
    t.resolve_all();
    assert_eq!(held(&t), 2);
    // A Clone that copies one that has triggered hasn't itself.
    t.advance_to(P1, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(first)]);
    let clone = enter(&mut t, P0, "Clone");
    assert_eq!(t.obj_now(clone).chars.name, EMERALD);
    cast_rich(&mut t, P0, "Brainstorm", &[]);
    t.resolve();
    assert_eq!((waiting(&t, first), waiting(&t, clone)), (0, 1));
}

#[test]
fn gustha_has_her_ability_in_each_opponents_turn() {
    cr!("603.2");
    const GUSTHA: &str = "Gustha Ebbasdotter";
    let mut t = TestGame::new(3);
    let gustha = t.battlefield(P0, GUSTHA);
    for (p, n) in [(P1, 1), (P2, 1), (P0, 0), (P1, 1)] {
        t.advance_to(p, Step::PrecombatMain);
        for first in [true, false] {
            // P1's own spells aren't P0's.
            cast_rich(&mut t, P1, "Shock", &[P2.into()]);
            t.settle();
            assert_eq!(waiting(&t, gustha), 0);
            cast_rich(&mut t, P0, "Shock", &[P2.into()]);
            t.settle();
            assert_eq!(waiting(&t, gustha), if first { n } else { 0 }, "{p}");
            // (P2 stays alive.)
            while let Some(top) = t.g.stack.last().copied() {
                t.g.counter(top, None);
                t.g.flush_events();
                t.settle();
            }
        }
    }
}
