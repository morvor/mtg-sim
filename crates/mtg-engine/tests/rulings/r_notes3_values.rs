//! Notes on Marvel Super Heroes (item rulings-notes-3): numbers looked at once, as an ability
//! or spell resolves, or as an object last existed, and mana values with {X}.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s02_common::destroy;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::has_kw;
use crate::r_s07_common::damage_on;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn bast_counts_the_creatures_once() {
    cr!("608.2h", "611.2d");
    release_note!("Bast, Panther Goddess", "d4c72482");
    const BAST: &str = "Bast, Panther Goddess";
    supported(BAST);
    // How many creatures of P0's come (or one goes) in response, then once it has resolved.
    for (before, x) in [(0i32, 3), (2, 5), (-1, 2)] {
        let mut t = TestGame::new(2);
        let bast = t.battlefield(P0, BAST);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let third = t.battlefield(P0, "Hill Giant");
        t.battlefield(P1, "Craw Wurm");
        t.answer_targets(P0, &[e(bears)]);
        attack_with(&mut t, &[(bears, P1.into())]);
        assert_eq!(waiting(&t, bast), 1);
        for _ in 0..before {
            t.battlefield(P0, "Ornithopter");
        }
        if before < 0 {
            destroy(&mut t, third);
        }
        t.resolve();
        assert_eq!(t.pt(bears), (2 + x, 2 + x), "{before}");
        t.battlefield(P0, "Ornithopter");
        t.settle();
        assert_eq!(t.pt(bears), (2 + x, 2 + x), "{before}");
        destroy(&mut t, bast);
        assert_eq!(t.pt(bears), (2 + x, 2 + x), "{before}");
    }
}

#[test]
fn firebirds_and_storms_power_is_looked_at_once_even_when_they_are_gone() {
    cr!("608.2h", "611.2d", "113.7a");
    release_note!("Firebird, Blazing Ranger", "e91da16a");
    release_note!("Firebird, Blazing Ranger", "362037e9");
    release_note!("Storm, Queen of Wakanda", "de0ebd5c");
    for (name, base) in [
        ("Firebird, Blazing Ranger", 1),
        ("Storm, Queen of Wakanda", 4),
    ] {
        supported(name);
        for (grown, gone) in [(0, false), (2, false), (2, true), (0, true)] {
            let mut t = TestGame::new(2);
            let id = t.battlefield(P0, name);
            let giant = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Craw Wurm");
            t.answer_targets(P0, &[e(giant)]);
            attack_with(&mut t, &[id, giant, bears].map(|c| (c, P1.into())));
            assert_eq!(waiting(&t, id), 1);
            if grown > 0 {
                grow(&mut t, P0, id, grown);
            }
            if gone {
                destroy(&mut t, id);
            }
            t.resolve();
            let x = base + grown;
            // Firebird: every other attacker. Storm: her target, which gains flying.
            let others = if base == 1 { x } else { 0 };
            assert_eq!(t.pt(giant), (3 + x, 3), "{name} {grown} {gone}");
            assert_eq!(has_kw(&t, giant, KeywordKind::Flying), base == 4);
            assert_eq!(t.pt(bears), (2 + others, 2), "{name} {grown} {gone}");
            assert_eq!(t.pt(home), (6, 4));
            if !gone {
                assert_eq!(t.pt(id).0, x);
                grow(&mut t, P0, id, 3);
                assert_eq!(t.pt(giant), (3 + x, 3), "{name}");
                destroy(&mut t, id);
                assert_eq!(t.pt(giant), (3 + x, 3), "{name}");
            }
        }
    }
}

#[test]
fn storm_deals_the_damage_she_would_have_dealt_though_she_is_gone() {
    cr!("608.2h", "113.7a", "508.3a");
    release_note!("Storm, Queen of Wakanda", "5235ff5d");
    const STORM: &str = "Storm, Queen of Wakanda";
    supported(STORM);
    for (grown, gone) in [(0, false), (0, true), (1, true), (1, false)] {
        let mut t = TestGame::new(2);
        let storm = t.battlefield(P0, STORM);
        let titan = t.battlefield(P1, "Serra Angel");
        grow(&mut t, P1, titan, 5);
        let walker = t.battlefield(P1, "Craw Wurm");
        t.set_step(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &[(titan, P0.into()), (walker, P0.into())]);
        // Only the flier.
        assert_eq!(waiting(&t, storm), 1);
        if grown > 0 {
            grow(&mut t, P0, storm, grown);
        }
        if gone {
            destroy(&mut t, storm);
        }
        t.resolve();
        assert_eq!(damage_on(&t, titan), 4 + grown as u32, "{grown} {gone}");
        assert_eq!(damage_on(&t, walker), 0);
    }
    // A flier attacking another player is no concern of hers.
    let mut t = TestGame::new(3);
    let storm = t.battlefield(P0, STORM);
    let angel = t.battlefield(P1, "Serra Angel");
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(&mut t, &[(angel, P2.into())]);
    assert_eq!(waiting(&t, storm), 0);
}

#[test]
fn first_family_draws_and_gains_the_same_x() {
    cr!("608.2h", "608.2c");
    release_note!("First Family", "cb6a3396");
    const FAMILY: &str = "First Family";
    supported(FAMILY);
    // The colors of P0's permanents and spells: with First Family itself (green and blue) at
    // least two; P1's don't count, colorless ones add nothing.
    for (mine, theirs, spell, x) in [
        (vec![], "Hill Giant", None, 2),
        (vec!["Hill Giant"], "Serra Angel", None, 3),
        (vec!["Grizzly Bears", "Sol Ring"], "Serra Angel", None, 2),
        (vec!["Hill Giant"], "Sol Ring", Some("Angel's Mercy"), 4),
    ] {
        let mut t = TestGame::new(2);
        for m in &mine {
            t.battlefield(P0, m);
        }
        t.battlefield(P1, theirs);
        if let Some(s) = spell {
            let id = cast_rich(&mut t, P0, s, &[]);
            t.g.counter(id, None);
            t.settle();
        }
        cast_rich(&mut t, P0, FAMILY, &[]);
        let hand = t.hand_size(P0);
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + x, "{mine:?}");
        assert_eq!(t.life(P0), 20 + x as i32, "{mine:?}");
    }
    // Words of Wind: "{1}: The next time you would draw a card this turn, each player returns a
    // permanent they control to its owner's hand instead." The Hill Giant, P0's only red
    // permanent, leaves while cards are drawn: X stays 3.
    let mut t = TestGame::new(2);
    let words = t.battlefield(P0, "Words of Wind");
    let giant = t.battlefield(P0, "Hill Giant");
    rich(&mut t, P0);
    t.activate(P0, words, 0, &[]).unwrap();
    t.resolve();
    cast_rich(&mut t, P0, FAMILY, &[]);
    t.answer_choose(P0, &[e(giant)]);
    let library = t.library_size(P0);
    t.resolve();
    assert_eq!(t.zone(giant), Zone::Hand(P0));
    assert_eq!(t.library_size(P0), library - 2);
    assert_eq!(t.life(P0), 23);
}

#[test]
fn flame_on_counts_the_graveyard_once() {
    cr!("608.2h");
    release_note!("Flame On!", "b4bef7ec");
    const FLAME: &str = "Flame On!";
    supported(FLAME);
    for (response, x) in [(0i32, 2), (2, 4), (-1, 1)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let shock = t.graveyard(P0, "Shock");
        for c in ["Sol Ring", "Forest", "Hill Giant", "Juggernaut", "Dryad Arbor"] {
            t.graveyard(P0, c);
        }
        t.graveyard(P1, "Shock");
        cast_rich(&mut t, P0, FLAME, &[e(bears)]);
        for _ in 0..response {
            t.graveyard(P0, "Glorious Anthem");
        }
        if response < 0 {
            move_to(&mut t, shock, Zone::Exile);
        }
        t.resolve();
        assert_eq!(plus1(&t, bears), x, "{response}");
        assert!(has_kw(&t, bears, KeywordKind::Flying));
        t.graveyard(P0, "Shock");
        t.settle();
        assert_eq!(plus1(&t, bears), x);
    }
}

#[test]
fn batrocs_last_ability_uses_his_last_power() {
    cr!("608.2h", "113.7a");
    release_note!("Batroc the Leaper", "c2316a7c");
    const BATROC: &str = "Batroc the Leaper";
    supported(BATROC);
    for (grown, gone) in [(0, false), (0, true), (3, true), (3, false)] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        grow(&mut t, P1, wurm, 9);
        rich(&mut t, P0);
        let card = t.hand(P0, BATROC);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(false));
        t.answer(P0, DecisionKind::Number, Answer::Number(2));
        t.cast(P0, card).go();
        t.clear_answers();
        t.answer_targets(P0, &[e(wurm), P1.into()]);
        t.resolve();
        let batroc = t.named_on_battlefield(BATROC)[0];
        // Kicked twice: 4/4, two targets.
        assert_eq!(t.pt(batroc), (4, 4));
        assert_eq!(abilities(&t), vec![(batroc, vec![e(wurm), P1.into()])]);
        if grown > 0 {
            grow(&mut t, P0, batroc, grown);
        }
        if gone {
            move_to(&mut t, batroc, Zone::Hand(P0));
        }
        t.resolve();
        assert_eq!(damage_on(&t, wurm), 4 + grown as u32, "{grown} {gone}");
        assert_eq!(t.life(P1), 20 - 4 - grown, "{grown} {gone}");
    }
}

#[test]
fn brawn_counts_the_hand_as_his_power_up_ability_resolves() {
    cr!("608.2h");
    release_note!("Brawn, Amadeus Cho", "1b64ee0e");
    const BRAWN: &str = "Brawn, Amadeus Cho";
    supported(BRAWN);
    for (then, x) in [(0i32, 2), (3, 5), (-1, 1), (-2, 0)] {
        let mut t = TestGame::new(2);
        let brawn = old(&mut t, P0, BRAWN);
        let hand = [t.hand(P0, "Forest"), t.hand(P0, "Shock")];
        t.hand(P1, "Shock");
        rich(&mut t, P0);
        t.activate(P0, brawn, 0, &[]).unwrap();
        for _ in 0..then {
            t.hand(P0, "Forest");
        }
        for c in hand.iter().take(-then.min(0) as usize) {
            move_to(&mut t, *c, Zone::Graveyard(P0));
        }
        t.resolve();
        assert_eq!(plus1(&t, brawn), x, "{then}");
        t.hand(P0, "Forest");
        t.settle();
        assert_eq!(plus1(&t, brawn), x);
    }
}

#[test]
fn hawkeye_counts_the_heroes_as_his_ability_resolves() {
    cr!("608.2h", "603.6a");
    release_note!("Hawkeye, Trick Shot", "9d05af69");
    const HAWKEYE: &str = "Hawkeye, Trick Shot";
    const HERO: &str = "Colleen Wing, Street Samurai";
    supported(HAWKEYE);
    for (case, n) in [
        ("as they are", 2),
        ("another arrives", 3),
        ("the other leaves", 1),
        ("both leave", 0),
        ("P1 gets one", 2),
        ("a Bear arrives", 2),
    ] {
        let mut t = TestGame::new(2);
        let hero = t.battlefield(P0, HERO);
        t.answer_targets(P0, &[P1.into()]);
        let hawkeye = enter(&mut t, P0, HAWKEYE);
        assert_eq!(waiting(&t, hawkeye), 1);
        match case {
            "another arrives" => {
                t.battlefield(P0, "Kid Loki");
            }
            "the other leaves" => destroy(&mut t, hero),
            "both leave" => {
                destroy(&mut t, hero);
                destroy(&mut t, hawkeye);
            }
            "P1 gets one" => {
                t.battlefield(P1, "Kid Loki");
            }
            "a Bear arrives" => {
                t.battlefield(P0, "Grizzly Bears");
            }
            _ => {}
        }
        t.resolve();
        assert_eq!(t.life(P1), 20 - n, "{case}");
    }
}

// --- {X} in a mana cost ------------------------------------------------------------------------

#[test]
fn a_spells_x_counts_for_its_mana_value_and_a_permanents_doesnt() {
    cr!("202.3e", "107.3g", "603.2");
    release_note!("T'Challa, the Black Panther", "a86492ec");
    release_note!("Zuri, Warrior of Wakanda", "41a34804");
    release_note!("W'Kabi, Shield of the Nation", "e1750cf6");
    supported("Walking Ballista");
    // Walking Ballista ({X}{X}) and Chimeric Mass ({X}).
    for (name, x, big) in [
        ("Walking Ballista", 1, false),
        ("Walking Ballista", 2, true),
        ("Chimeric Mass", 3, false),
        ("Chimeric Mass", 4, true),
    ] {
        for who in ["T'Challa, the Black Panther", "Zuri, Warrior of Wakanda"] {
            let mut t = TestGame::new(2);
            let id = t.battlefield(P0, who);
            let bears = t.battlefield(P0, "Grizzly Bears");
            rich(&mut t, P0);
            let card = t.hand(P0, name);
            t.cast(P0, card).x(x).go();
            t.settle();
            assert_eq!(waiting(&t, id), usize::from(big), "{who}: {name} for {x}");
            if big {
                t.resolve();
                let two = who.starts_with("T'Challa");
                assert_eq!(plus1(&t, id), if two { 2 } else { 1 });
                assert_eq!(plus1(&t, bears), u32::from(!two));
            }
        }
        // On the battlefield X is 0, whatever it was: W'Kabi doesn't see it.
        let mut t = TestGame::new(2);
        let kabi = t.battlefield(P0, "W'Kabi, Shield of the Nation");
        let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
        t.g.objects[leader.0 as usize].is_commander = true;
        rich(&mut t, P0);
        let card = t.hand(P0, name);
        t.cast(P0, card).x(x).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(name).len(), 1);
        attack_with(&mut t, &[(leader, P1.into())]);
        assert_eq!(waiting(&t, kabi), 0, "{name} for {x}");
    }
}

#[test]
fn lady_loki_compares_the_spell_as_it_was_on_the_stack_with_the_card_in_exile() {
    cr!("202.3e", "107.3g", "608.2h");
    release_note!("Lady Loki, Agent of Chaos", "6c111a0d");
    release_note!("Lady Loki, Agent of Chaos", "f23cab3c");
    const LADY: &str = "Lady Loki, Agent of Chaos";
    supported(LADY);
    supported("Photon Blast Barrage");
    // The spell, its X, the first nonland card of the library, and the difference.
    for (spell, x, found, damage) in [
        ("Photon Blast Barrage", 2, "Living Laser", 1),
        ("Photon Blast Barrage", 6, "Living Laser", 3),
        ("Photon Blast Barrage", 3, "Living Laser", 0),
        ("Shock", 0, "Craw Wurm", 5),
        ("Living Laser", 0, "Shock", 4),
        // X of the card in exile is 0.
        ("Shock", 0, "Photon Blast Barrage", 1),
        ("Shock", 0, "Walking Ballista", 1),
    ] {
        let mut t = TestGame::new(3);
        let lady = t.battlefield(P0, LADY);
        let bears = t.battlefield(P1, "Grizzly Bears");
        stack_library(&mut t, P0, &["Forest", found, "Grizzly Bears"]);
        rich(&mut t, P0);
        let card = t.hand(P0, spell);
        let mut cast = t.cast(P0, card);
        if spell == "Photon Blast Barrage" {
            cast = cast.x(x);
        }
        if spell != "Living Laser" {
            cast = cast.target(bears);
        }
        cast.go();
        t.settle();
        assert_eq!(waiting(&t, lady), 1, "{spell}");
        only_from_or_spell(&mut t, lady, card);
        t.answer_yes(P0, false);
        t.resolve();
        assert_eq!(t.zone(card), Zone::Exile, "{spell}");
        assert!(t.in_exile(found) && t.in_exile("Forest"));
        assert!(!t.in_exile("Grizzly Bears"));
        assert_eq!(
            (t.life(P0), t.life(P1), t.life(P2)),
            (20, 20 - damage, 20 - damage),
            "{spell} for {x}, {found}"
        );
        t.resolve_all();
        assert!(t.on_battlefield(bears), "the spell was exiled");
    }
}

/// Counters the other abilities on the stack (Photon Blast Barrage's own), leaving the spell
/// and `source`'s ability.
fn only_from_or_spell(t: &mut TestGame, source: ObjectId, spell: ObjectId) {
    let spell = t.g.current(spell);
    let mine = crate::r_s25_common::abilities_from(t, source);
    for id in t.g.stack.clone() {
        if id != spell && !mine.contains(&id) {
            t.g.counter(id, None);
        }
    }
    t.settle();
    assert_eq!(t.g.stack, vec![spell, mine[0]]);
}
