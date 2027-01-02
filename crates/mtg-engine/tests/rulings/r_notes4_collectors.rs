//! Notes on the Collectors of Reality Fracture (item rulings-notes-4): abilities that conjure
//! a Mox and trigger only once.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, block_and_finish, stack_library, supported};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s13_common::add;
use crate::r_s26_common::modify_until_eot;
use mtg_engine::ability::Modification;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::counters;
use mtg_engine::*;

/// How many cards named `name` `p` has in hand.
fn held(t: &TestGame, p: PlayerId, name: &str) -> usize {
    (t.g.player(p).hand.iter())
        .filter(|c| t.g.obj(**c).chars.name == name)
        .count()
}

/// A game with enough cards to draw.
fn library(players: usize) -> TestGame {
    let mut t = TestGame::new(players);
    for p in [P0, P1] {
        for _ in 0..30 {
            t.library_top(p, "Wastes");
        }
    }
    t
}

/// Goes on to `p`'s `n`th main phase of this turn, or of their next one.
fn to_main_phase(t: &mut TestGame, p: PlayerId, n: u32) {
    let there = t.g.run_until(10_000, |g| {
        g.turn.active == p
            && g.turn.step.is_main()
            && g.turn.main_phases == n
            && g.turn.stage == Stage::Priority
            && g.turn.priority == Some(p)
    });
    assert!(there);
    t.settle();
}

// --- Emerald Collector -----------------------------------------------------------------------------

const EMERALD: &str = "Emerald Collector";
const MOX_EMERALD: &str = "Mox Emerald";

#[test]
fn emerald_collector_waits_for_the_third_card_whenever_the_others_were_drawn() {
    cr!("603.2", "603.10", "400.7");
    release_note!("Emerald Collector", "bf4d6a23");
    supported(EMERALD);
    // It enters after this many cards were drawn this turn.
    for before in 0..=3usize {
        let mut t = library(2);
        for _ in 0..before {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve_all();
        }
        let id = enter(&mut t, P0, EMERALD);
        for n in before + 1..=6 {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve();
            assert_eq!(waiting(&t, id), usize::from(n == 3), "{before} {n}");
            t.resolve_all();
        }
        let got = usize::from(before < 3);
        assert_eq!(held(&t, P0, MOX_EMERALD), got);
        // It triggers only once, in whatever turn: on P1's turn, if not before.
        t.advance_to(P1, Step::PrecombatMain);
        for n in 1..=4 {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve();
            assert_eq!(waiting(&t, id), usize::from(n == 3 && before == 3));
            t.resolve_all();
        }
        assert_eq!(held(&t, P0, MOX_EMERALD), 1);
        // It comes back as a new object.
        let card = move_to(&mut t, id, Zone::Exile).unwrap();
        move_to(&mut t, card, Zone::Battlefield).unwrap();
        t.advance_to(P0, Step::PrecombatMain);
        for _ in 0..3 {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve_all();
        }
        assert_eq!(held(&t, P0, MOX_EMERALD), 2);
    }
    // The opponent's draws aren't P0's.
    let mut t = library(2);
    let id = enter(&mut t, P0, EMERALD);
    cast_rich(&mut t, P1, "Brainstorm", &[]);
    t.resolve();
    assert_eq!(waiting(&t, id), 0);
}

#[test]
fn emerald_collectors_ability_waits_for_the_end_of_what_makes_you_draw() {
    cr!("603.2", "603.3", "608.2c", "121.2");
    release_note!("Emerald Collector", "4bae749b");
    // (Drawn before, the spell, cards drawn by it.)
    for (before, spell, drawn) in [
        (0, "Brainstorm", 3),
        (1, "Brainstorm", 3),
        (2, "Brainstorm", 3),
        (1, "Divination", 2),
        (2, "Divination", 2),
        (0, "Divination", 2),
        (0, "Tidings", 4),
    ] {
        let mut t = library(2);
        let id = t.battlefield(P0, EMERALD);
        for _ in 0..before {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve_all();
        }
        let hand = t.hand_size(P0);
        cast_rich(&mut t, P0, spell, &[]);
        t.resolve();
        // All are drawn (and Brainstorm's two put back) before it goes on the stack.
        let back = if spell == "Brainstorm" { 2 } else { 0 };
        assert_eq!(t.hand_size(P0), hand + drawn - back, "{before} {spell}");
        let third = before < 3 && before + drawn >= 3;
        assert_eq!(waiting(&t, id), usize::from(third), "{before} {spell}");
        t.resolve_all();
        assert_eq!(held(&t, P0, MOX_EMERALD), usize::from(third));
    }
    // It's sacrificed by the spell that drew the third card, after that; or it enters by the
    // ability that did: it wasn't there.
    let mut t = library(2);
    let id = t.battlefield(P0, EMERALD);
    cast_rich(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    t.answer_choose(P0, &[e(id)]);
    cast_rich(&mut t, P0, "Perilous Research", &[]);
    t.resolve();
    assert!(!t.on_battlefield(id));
    assert_eq!(waiting(&t, id), 1);
    t.resolve_all();
    assert_eq!(held(&t, P0, MOX_EMERALD), 1);
    for before in [1usize, 2] {
        let mut t = library(2);
        let feroz = t.battlefield(P0, "Feroz, Ulgrotha's Warden");
        let card = t.hand(P0, EMERALD);
        for _ in 0..before {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve_all();
        }
        activate_containing(&mut t, P0, feroz, "Draw a card").unwrap();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(card)]);
        t.resolve();
        assert_eq!(t.named_on_battlefield(EMERALD).len(), 1);
        cast_rich(&mut t, P0, "Opt", &[]);
        t.resolve_all();
        assert_eq!(held(&t, P0, MOX_EMERALD), usize::from(before == 1));
    }
    // The cards drawn in the draw step count.
    let mut t = library(2);
    let id = t.battlefield(P0, EMERALD);
    t.battlefield(P1, "Howling Mine");
    t.battlefield(P1, "Howling Mine");
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Draw);
    t.settle();
    assert_eq!(waiting(&t, id), 0);
    t.resolve_all();
    assert_eq!(held(&t, P0, MOX_EMERALD), 1);
}

#[test]
fn emerald_collectors_size_is_set_over_what_set_it_before() {
    cr!("613.4b", "613.4c", "613.4d", "613.7a", "613.7b", "613.7d");
    release_note!("Emerald Collector", "52b41da0");
    release_note!("Emerald Collector", "5d8da048");
    let act = |t: &mut TestGame, id: ObjectId| {
        activate_containing(t, P0, id, "4/4").unwrap();
    };
    // Turn to Frog first (in response), or afterwards.
    for first in [true, false] {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, EMERALD);
        rich(&mut t, P0);
        act(&mut t, id);
        if !first {
            t.resolve_all();
            assert_eq!(t.pt(id), (4, 4));
        }
        cast_rich(&mut t, P1, "Turn to Frog", &[e(id)]);
        t.resolve();
        assert_eq!(t.pt(id), (1, 1));
        t.resolve_all();
        assert_eq!(t.pt(id), if first { (4, 4) } else { (1, 1) });
        assert!(t.obj_now(id).chars.has_subtype("Frog"));
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.pt(id), (1, 2));
    }
    // A static ability's effect has the time its source came.
    for first in [true, false] {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, EMERALD);
        rich(&mut t, P0);
        if first {
            enter(&mut t, P1, "Godhead of Awe");
            assert_eq!(t.pt(id), (1, 1));
        }
        act(&mut t, id);
        t.resolve_all();
        assert_eq!(t.pt(id), (4, 4));
        if !first {
            enter(&mut t, P1, "Godhead of Awe");
        }
        assert_eq!(t.pt(id), if first { (4, 4) } else { (1, 1) });
        // Once more.
        act(&mut t, id);
        t.resolve_all();
        assert_eq!(t.pt(id), (4, 4));
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.pt(id), (1, 1));
    }
    // Counters, an Equipment, Giant Growth and a switch, before or after.
    for bits in 0..16u32 {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, EMERALD);
        rich(&mut t, P0);
        let each = |t: &mut TestGame, later: bool| {
            for k in 0..4 {
                if (bits >> k & 1 == 1) != later {
                    continue;
                }
                match k {
                    0 => add(t, id, counters::PLUS1, 1),
                    1 => {
                        attach_new(t, P0, "Bramble Armor", id);
                    }
                    2 => {
                        cast_rich(t, P0, "Giant Growth", &[e(id)]);
                    }
                    _ => {
                        cast_rich(t, P0, "Twisted Image", &[e(id)]);
                    }
                }
                t.g.recompute();
                t.resolve_all();
            }
        };
        each(&mut t, false);
        rich(&mut t, P0);
        act(&mut t, id);
        t.resolve_all();
        each(&mut t, true);
        // 4/4, +1/+1, +2/+1, +3/+3: 10/9, switched.
        assert_eq!(t.pt(id), (9, 10), "{bits:b}");
    }
}

// --- Jet Collector and Pearl Collector -----------------------------------------------------------------

const JET: &str = "Jet Collector";
const PEARL: &str = "Pearl Collector";

/// For the Jet Collector, four cards in P0's graveyard; for the Pearl Collector, 4 life
/// gained (in a main phase of P0's).
fn fulfil(t: &mut TestGame, name: &str) {
    if name == JET {
        while t.g.player(P0).graveyard.len() < 4 {
            t.graveyard(P0, "Wastes");
        }
    } else {
        let life = t.life(P0);
        cast_rich(t, P0, "Sacred Nectar", &[]);
        t.resolve_all();
        assert_eq!(t.life(P0), life + 4);
    }
}

#[test]
fn a_collectors_second_main_phase_is_the_second_one() {
    cr!("505.1b", "505.1a", "500.8", "603.4", "603.2b");
    release_note!("Jet Collector", "27402287");
    release_note!("Pearl Collector", "af427b21");
    supported(JET);
    for (name, mox) in [(JET, "Mox Jet"), (PEARL, "Mox Pearl")] {
        // Relentless Assault in the first main phase: three main phases. What the ability
        // needs is there from this one on.
        for since in 1..=4u32 {
            let mut t = library(2);
            let id = t.battlefield(P0, name);
            t.set_step(P1, Step::End);
            to_main_phase(&mut t, P0, 1);
            if since == 1 {
                fulfil(&mut t, name);
            }
            let spell = cast_rich(&mut t, P0, "Relentless Assault", &[]);
            t.resolve_all();
            move_to(&mut t, spell, Zone::Exile);
            t.settle();
            assert_eq!(waiting(&t, id), 0);
            for n in 2..=3 {
                to_main_phase(&mut t, P0, n);
                assert_eq!(
                    waiting(&t, id),
                    usize::from(n == 2 && since == 1),
                    "{name} {since} {n}"
                );
                t.resolve_all();
                if since == n {
                    fulfil(&mut t, name);
                    assert_eq!(waiting(&t, id), 0, "{name} {since} {n}");
                }
            }
            assert_eq!(held(&t, P0, mox), usize::from(since == 1));
            // P1's second main phase isn't P0's.
            fulfil(&mut t, name);
            to_main_phase(&mut t, P1, 2);
            assert_eq!(waiting(&t, id), 0);
            // In P0's next turn, if it hasn't triggered yet.
            to_main_phase(&mut t, P0, 1);
            fulfil(&mut t, name);
            to_main_phase(&mut t, P0, 2);
            assert_eq!(waiting(&t, id), usize::from(since != 1), "{name} {since}");
            t.resolve_all();
            assert_eq!(held(&t, P0, mox), 1);
            // And never again.
            to_main_phase(&mut t, P0, 1);
            fulfil(&mut t, name);
            to_main_phase(&mut t, P0, 2);
            assert_eq!(waiting(&t, id), 0);
        }
        // World at War, cast in the second main phase: the added main phase is the third.
        // Without a combat phase, the second main phase is the second all the same.
        for skipped in [false, true] {
            let mut t = library(2);
            let id = t.battlefield(P0, name);
            if skipped {
                t.answer_targets(P0, &[P0.into()]);
                enter(&mut t, P1, "Stonehorn Dignitary");
                t.resolve_all();
            }
            t.set_step(P1, Step::End);
            to_main_phase(&mut t, P0, 1);
            if skipped {
                fulfil(&mut t, name);
            }
            to_main_phase(&mut t, P0, 2);
            assert_eq!(waiting(&t, id), usize::from(skipped), "{name}");
            t.resolve_all();
            if !skipped {
                cast_rich(&mut t, P0, "World at War", &[]);
                t.resolve_all();
                fulfil(&mut t, name);
                to_main_phase(&mut t, P0, 3);
                assert_eq!(waiting(&t, id), 0, "{name}");
            }
        }
    }
}

#[test]
fn a_collectors_condition_holds_as_the_phase_begins() {
    cr!("603.4", "603.2b");
    release_note!("Jet Collector", "cf0ceef6");
    release_note!("Jet Collector", "3a235157");
    release_note!("Pearl Collector", "076832ee");
    // Three cards, then the fourth during the phase (in this or the later one of the turn).
    let mut t = library(2);
    let id = t.battlefield(P0, JET);
    for _ in 0..3 {
        t.graveyard(P0, "Wastes");
    }
    to_main_phase(&mut t, P0, 2);
    assert_eq!(waiting(&t, id), 0);
    cast_rich(&mut t, P0, "Opt", &[]);
    t.resolve_all();
    assert_eq!(t.g.player(P0).graveyard.len(), 4);
    assert_eq!(waiting(&t, id), 0);
    t.advance_to(P0, Step::End);
    assert_eq!(held(&t, P0, "Mox Jet"), 0);
    // Four as it triggers and fewer as it resolves: nothing, then or in a later turn. Or
    // other cards as it resolves, four of them.
    for refilled in [false, true] {
        let mut t = library(2);
        let id = t.battlefield(P0, JET);
        fulfil(&mut t, JET);
        to_main_phase(&mut t, P0, 2);
        assert_eq!(waiting(&t, id), 1);
        for c in t.g.player(P0).graveyard.to_vec() {
            move_to(&mut t, c, Zone::Exile);
        }
        if refilled {
            fulfil(&mut t, JET);
        }
        t.resolve();
        assert_eq!(held(&t, P0, "Mox Jet"), usize::from(refilled));
        fulfil(&mut t, JET);
        to_main_phase(&mut t, P0, 1);
        to_main_phase(&mut t, P0, 2);
        assert_eq!(waiting(&t, id), 0);
        assert_eq!(held(&t, P0, "Mox Jet"), usize::from(refilled));
    }
    // Countered, it has triggered too.
    let mut t = library(2);
    let id = t.battlefield(P0, JET);
    fulfil(&mut t, JET);
    to_main_phase(&mut t, P0, 2);
    let ability = crate::r_s25_common::abilities_from(&t, id)[0];
    cast_rich(&mut t, P1, "Stifle", &[e(ability)]);
    t.resolve_all();
    to_main_phase(&mut t, P0, 1);
    to_main_phase(&mut t, P0, 2);
    assert_eq!((waiting(&t, id), held(&t, P0, "Mox Jet")), (0, 0));

    // The Pearl Collector adds up all the life gained this turn; life lost takes nothing away.
    let helix = "Lightning Helix";
    for (gains, lost, triggers) in [
        (vec![helix], 0, false),
        (vec!["Sacred Nectar"], 0, true),
        (vec![helix, helix], 0, true),
        (vec![helix, helix], 9, true),
    ] {
        let mut t = library(2);
        let id = t.battlefield(P0, PEARL);
        // Gained in P1's turn: not this turn.
        t.set_step(P1, Step::PostcombatMain);
        cast_rich(&mut t, P0, "Angel's Mercy", &[]);
        t.resolve_all();
        to_main_phase(&mut t, P0, 1);
        for spell in &gains {
            let at: &[Entity] = if *spell == helix {
                &[Entity::Player(P1)]
            } else {
                &[]
            };
            cast_rich(&mut t, P0, spell, at);
            t.resolve_all();
        }
        for _ in 0..lost / 3 {
            cast_rich(&mut t, P1, "Lightning Bolt", &[P0.into()]);
            t.resolve_all();
        }
        to_main_phase(&mut t, P0, 2);
        assert_eq!(waiting(&t, id), usize::from(triggers), "{gains:?} {lost}");
        t.resolve_all();
        // Too late.
        fulfil(&mut t, PEARL);
        assert_eq!(held(&t, P0, "Mox Pearl"), usize::from(triggers));
    }
}

#[test]
fn a_second_lifelink_gains_pearl_collector_nothing() {
    cr!("702.15f", "702.15b");
    release_note!("Pearl Collector", "ff6d63b7");
    for n in 0..3 {
        let mut t = library(2);
        let id = t.battlefield(P0, PEARL);
        for _ in 0..n {
            modify_until_eot(
                &mut t,
                id,
                vec![Modification::AddKeyword(Keyword::new(
                    KeywordKind::Lifelink,
                ))],
            );
        }
        attack_with(&mut t, &[(id, P1.into())]);
        block_and_finish(&mut t, P1, &[]);
        assert_eq!((t.life(P0), t.life(P1)), (23, 17), "{n}");
    }
}

// --- Sapphire Collector -------------------------------------------------------------------------------------

#[test]
fn sapphire_collector_counts_the_noncreature_spells_cast_before_it_came() {
    cr!("603.2", "603.10", "601.2i", "707.10");
    release_note!("Sapphire Collector", "e26b15bd");
    const SAPPHIRE: &str = "Sapphire Collector";
    const MOX: &str = "Mox Sapphire";
    supported(SAPPHIRE);
    for before in 0..=2 {
        let mut t = library(2);
        for _ in 0..before {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve_all();
        }
        let id = enter(&mut t, P0, SAPPHIRE);
        for n in before + 1..=4 {
            // A creature spell between them isn't counted, nor is P1's spell.
            cast_rich(&mut t, P0, "Grizzly Bears", &[]);
            cast_rich(&mut t, P1, "Opt", &[]);
            t.settle();
            assert_eq!(waiting(&t, id), 0);
            t.resolve_all();
            // Prowess triggers each time.
            let spell = cast_rich(&mut t, P0, "Opt", &[]);
            t.settle();
            assert_eq!(waiting(&t, id), 1 + usize::from(n == 2), "{before} {n}");
            // A spell that's countered was cast.
            if n == 1 {
                cast_rich(&mut t, P1, "Counterspell", &[e(spell)]);
            }
            t.resolve_all();
        }
        let got = usize::from(before < 2);
        assert_eq!(held(&t, P0, MOX), got, "{before}");
        t.advance_to(P1, Step::PrecombatMain);
        for _ in 0..3 {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.resolve_all();
        }
        assert_eq!(held(&t, P0, MOX), 1);
    }
    // A copy isn't cast: the second spell cast is the one after it.
    let mut t = library(2);
    let id = t.battlefield(P0, SAPPHIRE);
    let bolt = cast_rich(&mut t, P0, "Lightning Bolt", &[P1.into()]);
    mtg_engine::copy::copy_spell(&mut t.g, bolt, P0, false).unwrap();
    t.g.flush_events();
    t.resolve_all();
    assert_eq!((t.life(P1), held(&t, P0, MOX)), (14, 0));
    cast_rich(&mut t, P0, "Opt", &[]);
    t.settle();
    assert_eq!(waiting(&t, id), 2);
}
