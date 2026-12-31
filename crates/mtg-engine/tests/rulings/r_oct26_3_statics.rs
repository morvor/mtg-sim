//! Rulings item rulings-oct26-3 — static abilities and effects that last: Warp Speed, The City
//! on the Edge of Forever, Nog, Ambitious Cadet, Mr. Spock, Science Officer and The Traveler.

use crate::r_oct26_1_common::{e, named};
use crate::r_oct26_3_common::*;
use crate::r_p001_common::replacement_choices_since;
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::{can_cast, can_play_land};
use crate::r_s03_common::respond;
use crate::r_s04_common::{add_mana, can_cycle};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{attach_new, give_control, has_kw};
use crate::r_s08_common::is_tapped;
use crate::r_s21_common::genesis_wave;
use crate::r_s25_common::{abilities_from, cast_new};
use crate::r_s30_common::pick_replacement;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// Warp Speed: "Lands you control enter untapped."
// ---------------------------------------------------------------------------------------

#[test]
fn warp_speed_is_ordered_with_a_lands_own_enters_tapped() {
    cr!("614.1d", "614.12", "616.1e", "616.1f");
    ruling!(
        "Warp Speed",
        "If a land has an ability that says it enters the battlefield tapped, you choose the order in which that ability's effect and Warp Speed's effect apply. This means you can choose to have the land enter tapped or untapped. If a land you control is simply put onto the battlefield tapped without a replacement effect being applied, it always enters untapped if you control Warp Speed."
    );
    supported("Warp Speed");
    // Boros Guildgate: "This land enters tapped." The effect applied last decides.
    for (warp_first, tapped) in [(true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        let gate = t.hand(P0, "Boros Guildgate");
        let from = t.asked().len();
        if warp_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Warp Speed"));
        } else {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Guildgate"));
        }
        t.play_land(P0, gate).unwrap();
        let choices = replacement_choices_since(&t, P0, from);
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].len(), 2, "{choices:?}");
        assert!(t.on_battlefield(gate));
        assert_eq!(is_tapped(&t, gate), tapped);
    }
    // Sacred Foundry: "you may pay 2 life. If you don't, it enters tapped." With Warp Speed's
    // effect applied last, it enters untapped though P0 doesn't pay.
    for (warp_first, pay, tapped) in [
        (true, false, true),
        (true, true, false),
        (false, false, false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        let foundry = t.hand(P0, "Sacred Foundry");
        if warp_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Warp Speed"));
        } else {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Sacred Foundry"));
        }
        t.answer_yes(P0, pay);
        t.play_land(P0, foundry).unwrap();
        assert_eq!(is_tapped(&t, foundry), tapped);
        assert_eq!(t.life(P0), if pay { 18 } else { 20 });
    }
    // Without Warp Speed, or for an opponent's land: tapped, with nothing to choose.
    for warp in [None, Some(P1)] {
        let mut t = TestGame::new(2);
        if let Some(p) = warp {
            t.battlefield(p, "Warp Speed");
        }
        let gate = t.hand(P0, "Boros Guildgate");
        let from = t.asked().len();
        t.play_land(P0, gate).unwrap();
        assert!(is_tapped(&t, gate));
        assert!(replacement_choices_since(&t, P0, from).is_empty());
    }
}

#[test]
fn warp_speed_untaps_a_land_an_effect_puts_onto_the_battlefield_tapped() {
    cr!("110.5b", "614.1d");
    // The last sentence of the ruling above, with three instructions that say "tapped".
    ruling!(
        "Warp Speed",
        "If a land you control is simply put onto the battlefield tapped without a replacement effect being applied, it always enters untapped if you control Warp Speed."
    );
    for (caster, tapped) in [(P0, false), (P1, true)] {
        for spell in ["Final Frontier", "Rampant Growth", "Splendid Reclamation"] {
            supported(spell);
            let mut t = TestGame::new(2);
            t.battlefield(P0, "Warp Speed");
            t.set_step(caster, Step::PrecombatMain);
            let forest = if spell == "Splendid Reclamation" {
                t.graveyard(caster, "Forest")
            } else {
                t.library_top(caster, "Forest")
            };
            t.answer_choose_moved(caster, &[e(forest)]);
            let from = t.asked().len();
            cast_new(&mut t, caster, spell, &[]);
            t.resolve_all();
            assert!(t.on_battlefield(forest), "{spell}");
            assert_eq!(is_tapped(&t, forest), tapped, "{spell}");
            assert!(replacement_choices_since(&t, P0, from).is_empty());
        }
    }
    // Both at once: Boros Guildgate returned tapped by Splendid Reclamation. Its own effect
    // still has a say.
    for (warp_first, tapped) in [(true, true), (false, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Warp Speed");
        let gate = t.graveyard(P0, "Boros Guildgate");
        if warp_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Warp Speed"));
        } else {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Guildgate"));
        }
        cast_new(&mut t, P0, "Splendid Reclamation", &[]);
        t.resolve_all();
        assert_eq!(is_tapped(&t, gate), tapped);
    }
}

#[test]
fn warp_speed_is_too_late_for_a_land_that_enters_with_it() {
    cr!("614.12", "614.4");
    ruling!(
        "Warp Speed",
        "If Warp Speed would enter the battlefield at the same time a land you control would enter the battlefield tapped, that land still enters the battlefield tapped."
    );
    // By the land's own effect: Genesis Wave puts the permanent cards onto the battlefield.
    let mut t = TestGame::new(2);
    let from = t.asked().len();
    let ids = genesis_wave(
        &mut t,
        &["Warp Speed", "Boros Guildgate", "Forest", "Memnite"],
        &[],
    );
    assert!(ids.iter().all(|i| t.on_battlefield(*i)));
    assert!(is_tapped(&t, ids[1]));
    assert!(!is_tapped(&t, ids[2]));
    assert!(replacement_choices_since(&t, P0, from).is_empty());
    // By the instruction: Branching Timeline puts "all permanent cards revealed this way onto
    // the battlefield tapped".
    supported("Branching Timeline");
    let mut t = TestGame::new(2);
    let cards = crate::r_s01_common::stack_library(&mut t, P0, &["Forest", "Warp Speed"]);
    // Forest and Wastes: X is 2.
    cast_new(&mut t, P0, "Branching Timeline", &[]);
    t.resolve_all();
    assert!(cards.iter().all(|c| t.on_battlefield(*c)));
    assert!(is_tapped(&t, cards[0]) && is_tapped(&t, cards[1]));
    // One that comes afterwards is untapped.
    let later = t.library_top(P0, "Swamp");
    t.answer_choose_moved(P0, &[e(later)]);
    cast_new(&mut t, P0, "Rampant Growth", &[]);
    t.resolve_all();
    assert!(t.on_battlefield(later) && !is_tapped(&t, later));
}

// ---------------------------------------------------------------------------------------
// The City on the Edge of Forever
// ---------------------------------------------------------------------------------------

const CITY: &str = "The City on the Edge of Forever";

/// P0's City enters with P0 controlling Grizzly Bears and P1 Hill Giant and Darksteel Ingot:
/// they've phased out, and P0 has the Human token. Returns the three and the token.
fn city() -> (TestGame, [ObjectId; 3], ObjectId) {
    supported(CITY);
    let mut t = TestGame::new(2);
    let out = [
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P1, "Hill Giant"),
        t.battlefield(P1, "Darksteel Ingot"),
    ];
    let exploration = t.battlefield(P1, "Exploration");
    t.enter(P0, CITY);
    t.resolve_all();
    assert!(out.iter().all(|i| !phased_in(&t, *i)));
    assert!(phased_in(&t, exploration));
    let made = tokens(&t, P0);
    assert_eq!(made.len(), 1);
    assert_eq!(t.pt(made[0]), (0, 1));
    (t, out, made[0])
}

#[test]
fn nothing_phases_in_while_the_citys_human_is_there() {
    cr!("502.1", "702.26a", "702.26c", "101.2");
    ruling!(
        "The City on the Edge of Forever",
        "A permanent that's phased out while the creature token created by this Saga's first chapter ability is on the battlefield won't phase in during its controller's untap step as normal. Once there are no permanents with the ability \"Permanents can't phase in\" on the battlefield (which will usually be once that token leaves the battlefield), each phased-out permanent will phase in during its controller's next untap step as normal."
    );
    let (mut t, [bears, giant, ingot], human) = city();
    // Breezekeeper (phasing), which came later, phases out at P1's untap step all the same.
    let keeper = t.battlefield(P1, "Breezekeeper");
    t.advance_to(P1, Step::Upkeep);
    assert!([giant, ingot, keeper].iter().all(|i| !phased_in(&t, *i)));
    // Two more turns of each player's (chapter II resolves meanwhile).
    for p in [P0, P1] {
        t.advance_to(p, Step::Upkeep);
        t.resolve_all();
        for id in [bears, giant, ingot, keeper] {
            assert!(!phased_in(&t, id), "{p}");
        }
    }
    // "Simultaneously, all phased-out creatures phase in and ..." doesn't do it either.
    supported("Time and Tide");
    cast_new(&mut t, P1, "Time and Tide", &[]);
    t.resolve_all();
    assert!([bears, giant, keeper].iter().all(|i| !phased_in(&t, *i)));
    // Chapter III: the Human is the only creature token, and is sacrificed in P0's main phase.
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_in(&t, bears) && phased_in(&t, human));
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    assert!(tokens(&t, P0).is_empty());
    assert!([bears, giant, ingot, keeper]
        .iter()
        .all(|i| !phased_in(&t, *i)));
    // Each player's phase in during their next untap step, before the player untaps.
    t.advance_to(P1, Step::Upkeep);
    assert!([giant, ingot, keeper].iter().all(|i| phased_in(&t, *i)));
    assert!(!phased_in(&t, bears));
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_in(&t, bears));
}

#[test]
fn the_citys_human_that_phased_out_stops_nothing() {
    cr!("702.26b", "702.26c", "502.1");
    // "Once there are no permanents with the ability ... on the battlefield": a phased-out
    // Human is treated as though it doesn't exist. P0's phases in with the rest of P0's.
    supported("Teferi's Protection");
    let (mut t, [bears, giant, ingot], human) = city();
    // Without the Saga, the Human isn't sacrificed.
    let saga = named(&t, P0, CITY)[0];
    move_to(&mut t, saga, Zone::Exile);
    cast_new(&mut t, P0, "Teferi's Protection", &[]);
    t.resolve_all();
    assert!(!phased_in(&t, human));
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_in(&t, giant) && phased_in(&t, ingot));
    assert!(!phased_in(&t, bears) && !phased_in(&t, human));
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_in(&t, bears) && phased_in(&t, human));
    // It's back: what phases out from now on stays out.
    let keeper = t.battlefield(P1, "Breezekeeper");
    t.advance_to(P1, Step::Upkeep);
    assert!(!phased_in(&t, keeper));
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    assert!(!phased_in(&t, keeper));
}

#[test]
fn a_permanent_with_the_citys_ability_needs_the_ability() {
    cr!("702.26a", "613.1f", "611.3a");
    // "Once there are no permanents with the ability "Permanents can't phase in" on the
    // battlefield": it's the ability that counts, not the token. Disciple of Caelus Nin has
    // it too, so without the Human nothing phases in either.
    supported("Disciple of Caelus Nin");
    let (mut t, [bears, giant, _], human) = city();
    let disciple = t.battlefield(P0, "Disciple of Caelus Nin");
    dies(&mut t, human);
    t.advance_to(P1, Step::Upkeep);
    assert!(!phased_in(&t, giant));
    dies(&mut t, disciple);
    t.advance_to(P0, Step::Upkeep);
    assert!(phased_in(&t, bears) && !phased_in(&t, giant));
    // With Humility ("All creatures lose all abilities"), the Human stops nothing.
    let (mut t, [_, giant, ingot], human) = city();
    t.battlefield(P0, "Humility");
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_in(&t, human) && phased_in(&t, giant) && phased_in(&t, ingot));
}

#[test]
fn what_oubliette_phased_out_stays_out_if_the_human_is_there_as_oubliette_leaves() {
    cr!("101.2", "502.1", "608.2c", "610.4", "610.4a", "702.26a");
    // P0's Oubliette phases out P1's Craw Wurm "until this enchantment leaves the
    // battlefield". Immediately after it leaves, a second effect phases the Wurm in, once. If
    // the Human is there then, it can't; and P1's untap steps don't phase the Wurm in either,
    // though they do P1's Hill Giant and Darksteel Ingot, which chapter I phased out, once the
    // Human is gone. (Disciple of Caelus Nin, with the same ability, has a ruling that says
    // so; the City's "each phased-out permanent will phase in" leaves it out:
    // docs/RULING_DISCREPANCIES.md.)
    for name in ["Oubliette", "Planar Cleansing", "Austere Command"] {
        supported(name);
    }
    for human_leaves in ["first", "together", "right after", "later"] {
        let (mut t, [_, giant, ingot], human) = city();
        // Without the Saga, the Human isn't sacrificed.
        let saga = named(&t, P0, CITY)[0];
        move_to(&mut t, saga, Zone::Exile);
        let wurm = t.battlefield(P1, "Craw Wurm");
        t.answer_targets(P0, &[e(wurm)]);
        let oubliette = enter(&mut t, P0, "Oubliette");
        t.resolve_all();
        // Which of the three are phased in: the Wurm, the Giant, the Ingot.
        let there = |t: &TestGame| [wurm, giant, ingot].map(|i| phased_in(t, i));
        assert_eq!(there(&t), [false; 3]);
        match human_leaves {
            "first" => {
                dies(&mut t, human);
                // The Wurm waits for Oubliette to leave, whether or not the Human is there.
                t.advance_to(P1, Step::Upkeep);
                assert_eq!(there(&t), [false, true, true]);
                dies(&mut t, oubliette);
            }
            "together" => {
                cast_new(&mut t, P0, "Planar Cleansing", &[]);
                t.resolve_all();
            }
            "right after" => {
                // "Destroy all enchantments", then "Destroy all creatures with mana value 3 or
                // less": the Human is still there between the two. (The Wurm costs more.)
                crate::r_s25_common::lands_for_cost(&mut t, P0, "Austere Command");
                let command = t.hand(P0, "Austere Command");
                t.cast(P0, command).modes(&[1, 2]).go();
                t.resolve_all();
            }
            _ => dies(&mut t, oubliette),
        }
        assert!(!t.on_battlefield(oubliette));
        assert_eq!(t.on_battlefield(human), human_leaves == "later");
        if matches!(human_leaves, "first" | "together") {
            // Nothing stops the second effect. "Tap that creature as it phases in this way."
            let others = human_leaves == "first";
            assert_eq!(there(&t), [true, others, others], "{human_leaves}");
            assert!(is_tapped(&t, wurm));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(there(&t), [true; 3], "{human_leaves}");
            continue;
        }
        assert_eq!(there(&t), [false; 3], "{human_leaves}");
        if human_leaves == "later" {
            // The rest of the turn, and untap steps with the Human there.
            t.advance_to(P0, Step::End);
            assert_eq!(there(&t), [false; 3]);
            for p in [P1, P0, P1] {
                t.advance_to(p, Step::Upkeep);
                assert_eq!(there(&t), [false; 3], "{p}");
            }
            // As the Human leaves, the second effect isn't tried again.
            dies(&mut t, human);
            assert_eq!(there(&t), [false; 3]);
        }
        // The Human is gone.
        for _ in 0..2 {
            t.advance_to(P0, Step::Upkeep);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(there(&t), [false, true, true], "{human_leaves}");
        }
        // "Other effects may cause it to phase in": that isn't "this way", so it's untapped.
        cast_new(&mut t, P1, "Time and Tide", &[]);
        t.resolve_all();
        assert_eq!(there(&t), [true; 3], "{human_leaves}");
        assert!(!is_tapped(&t, wurm));
        // Phased out again, by an effect without an "until", it's like any other permanent.
        cast_new(&mut t, P1, "Reality Ripple", &[e(wurm)]);
        t.resolve_all();
        assert_eq!(there(&t), [false, true, true]);
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(there(&t), [false, true, true]);
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(there(&t), [true; 3], "{human_leaves}");
    }
}

#[test]
fn whats_attached_comes_back_with_what_the_city_phased_out() {
    cr!("702.26g", "702.26h");
    // P1's Bonesplitter, an artifact, on P0's Grizzly Bears, and P1's Aura: they phase out
    // with it, indirectly, and in with it, in P0's untap step.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let splitter = attach_new(&mut t, P1, "Bonesplitter", e(bears));
    let aura = attach_new(&mut t, P1, "Unholy Strength", e(bears));
    let other = t.battlefield(P1, "Bonesplitter");
    t.enter(P0, CITY);
    t.resolve_all();
    let all = [bears, splitter, aura, other];
    assert!(all.iter().all(|i| !phased_in(&t, *i)));
    let human = tokens(&t, P0)[0];
    dies(&mut t, human);
    t.advance_to(P1, Step::Upkeep);
    assert!(phased_in(&t, other));
    assert!([bears, splitter, aura].iter().all(|i| !phased_in(&t, *i)));
    t.advance_to(P0, Step::Upkeep);
    assert!(all.iter().all(|i| phased_in(&t, *i)));
    assert_eq!(t.pt(bears), (6, 3));
}

#[test]
fn the_citys_last_chapter_sacrifices_any_creature_token() {
    cr!("701.21a", "608.2c");
    ruling!(
        "The City on the Edge of Forever",
        "The chapter III ability isn't optional. You must sacrifice a creature token if you control one as that ability resolves, but it doesn't necessarily have to be the one created by the chapter I ability."
    );
    // The creature tokens P0 controls (a Soldier besides the Human, or none), and which goes.
    for case in 0..4 {
        let (mut t, _, human) = city();
        let soldier = crate::r_s02_common::create_token(&mut t, P0, "Soldier");
        let food = crate::r_s02_common::create_token(&mut t, P0, "Food");
        let nontoken = t.battlefield(P0, "Craw Wurm");
        let saga = named(&t, P0, CITY)[0];
        crate::r_s19_common::add_lore(&mut t, saga, 1);
        t.resolve_all();
        assert_eq!((t.life(P0), t.life(P1)), (18, 18));
        let goes = match case {
            0 => {
                t.answer_choose(P0, &[e(human)]);
                Some(human)
            }
            1 => {
                t.answer_choose(P0, &[e(soldier)]);
                Some(soldier)
            }
            2 => {
                // Only the Soldier is left, and P0 would rather keep it.
                move_to(&mut t, human, Zone::Exile);
                t.answer_choose(P0, &[]);
                t.answer_yes(P0, false);
                Some(soldier)
            }
            _ => {
                move_to(&mut t, human, Zone::Exile);
                move_to(&mut t, soldier, Zone::Exile);
                None
            }
        };
        let from = t.asked().len();
        crate::r_s19_common::add_lore(&mut t, saga, 1);
        t.resolve_all();
        assert!(!t
            .offered_since(from)
            .iter()
            .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
        for id in [human, soldier] {
            if Some(id) == goes {
                assert!(!t.on_battlefield(id), "{case}");
            }
        }
        if case < 2 {
            let kept = if case == 0 { soldier } else { human };
            assert!(t.on_battlefield(kept));
        }
        assert!(t.on_battlefield(food) && t.on_battlefield(nontoken));
        // "If you do, you gain 5 life."
        assert_eq!(t.life(P0), if goes.is_some() { 23 } else { 18 });
    }
}

// ---------------------------------------------------------------------------------------
// Nog, Ambitious Cadet
// ---------------------------------------------------------------------------------------

#[test]
fn nogs_changes_last() {
    cr!("611.2a", "205.1a", "613.4b", "400.7");
    ruling!(
        "Nog, Ambitious Cadet",
        "None of Nog's activated abilities have a duration. If one of them resolves, it will remain in effect until the game ends, Nog leaves the battlefield, or some subsequent effect changes his characteristics, whichever comes first."
    );
    supported(NOG);
    let mut t = TestGame::new(2);
    let nog = t.battlefield(P0, NOG);
    use_nog(&mut t, nog, 0);
    t.resolve_all();
    assert_eq!(types(&t, nog), ["Ferengi", "Scout"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(types(&t, nog), ["Ferengi", "Scout"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
    // Tapped: surveil 2.
    let library = t.library_size(P0);
    t.g.tap(nog);
    t.g.flush_events();
    t.settle();
    assert_eq!(abilities_from(&t, nog).len(), 1);
    let cards = crate::r_s33_common::library_top_first(&t, P0)[..2].to_vec();
    t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], cards));
    t.resolve_all();
    assert_eq!(t.library_size(P0), library - 2);
    // The other ability: an Officer, still a 3/4 with menace and what he had gained.
    use_nog(&mut t, nog, 1);
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(types(&t, nog), ["Ferengi", "Officer"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
    assert!(has_kw(&t, nog, KeywordKind::Menace));
    let forest = t.graveyard(P0, "Forest");
    assert!(can_play_land(&mut t, P0, forest));
    // A subsequent effect: Turn to Frog, until end of turn ("loses all abilities and becomes
    // a blue Frog with base power and toughness 1/1").
    cast_new(&mut t, P1, "Turn to Frog", &[e(nog)]);
    t.resolve_all();
    assert_eq!(types(&t, nog), ["Frog"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((1, 1), 0));
    assert!(!can_play_land(&mut t, P0, forest));
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(types(&t, nog), ["Ferengi", "Officer"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
    // He leaves and comes back: a new object, a 2/2 Rogue.
    move_to(&mut t, nog, Zone::Exile);
    move_to(&mut t, nog, Zone::Battlefield);
    assert!(t.on_battlefield(nog));
    assert_eq!(types(&t, nog), ["Ferengi", "Rogue"]);
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((2, 2), 0));
}

#[test]
fn nogs_type_is_checked_as_each_ability_resolves() {
    cr!("608.2c", "602.2");
    ruling!(
        "Nog, Ambitious Cadet",
        "You can activate Nog's activated abilities regardless of what creature types he is. Each of those abilities checks Nog's creature types when that ability resolves. If Nog isn't the appropriate creature type at that time, that ability does nothing."
    );
    // The last ability of a Rogue does nothing.
    let mut t = TestGame::new(2);
    let nog = t.battlefield(P0, NOG);
    let forest = t.graveyard(P0, "Forest");
    use_nog(&mut t, nog, 1);
    t.resolve_all();
    assert_eq!(types(&t, nog), ["Ferengi", "Rogue"]);
    assert!(!can_play_land(&mut t, P0, forest));
    // Activated by a Rogue who is a Scout as it resolves: it does all it says.
    use_nog(&mut t, nog, 1);
    use_nog(&mut t, nog, 0);
    t.resolve();
    assert_eq!(types(&t, nog), ["Ferengi", "Scout"]);
    t.resolve();
    assert_eq!(types(&t, nog), ["Ferengi", "Officer"]);
    assert!(can_play_land(&mut t, P0, forest));
    // An Officer is neither.
    for n in 0..2 {
        use_nog(&mut t, nog, n);
        t.resolve_all();
        assert_eq!(types(&t, nog), ["Ferengi", "Officer"]);
        assert_eq!(surveils(&t, nog), 1);
    }
    // The first ability activated twice: the second to resolve finds a Scout.
    let mut t = TestGame::new(2);
    let nog = t.battlefield(P0, NOG);
    use_nog(&mut t, nog, 0);
    use_nog(&mut t, nog, 0);
    t.resolve_all();
    assert_eq!(types(&t, nog), ["Ferengi", "Scout"]);
    assert_eq!(surveils(&t, nog), 1);
}

#[test]
fn nog_may_be_a_rogue_or_scout_in_any_way() {
    cr!("205.1a", "205.3m", "613.7a");
    ruling!(
        "Nog, Ambitious Cadet",
        "Nog's second ability checks whether he's a Rogue, and his last ability checks whether he's a Scout. It doesn't matter how he became the appropriate creature type or if he has any creature types other than the one being checked for."
    );
    supported("Maskwood Nexus");
    // Maskwood Nexus: "Creatures you control are every creature type." A Scout from the
    // start: the last ability works at once.
    let mut t = TestGame::new(2);
    let nog = t.battlefield(P0, NOG);
    t.battlefield(P0, "Maskwood Nexus");
    let forest = t.graveyard(P0, "Forest");
    use_nog(&mut t, nog, 1);
    t.resolve_all();
    assert!(can_play_land(&mut t, P0, forest));
    // It makes him a Ferengi Officer, later than the Nexus's effect: he isn't a Rogue.
    let has = |t: &TestGame, ty: &str| t.obj_now(nog).chars.has_subtype(ty);
    assert!(has(&t, "Officer") && !has(&t, "Rogue") && !has(&t, "Scout"));
    use_nog(&mut t, nog, 0);
    t.resolve_all();
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((2, 2), 0));
    // A second Nexus, later still: every type again, and the second ability works.
    t.battlefield(P0, "Maskwood Nexus");
    t.g.recompute();
    assert!(has(&t, "Rogue") && has(&t, "Scout"));
    use_nog(&mut t, nog, 0);
    t.resolve_all();
    assert_eq!((t.pt(nog), surveils(&t, nog)), ((3, 4), 1));
}

#[test]
fn nogs_graveyard_lands_are_played_at_the_usual_times() {
    cr!("116.2a", "305.1", "305.3");
    ruling!(
        "Nog, Ambitious Cadet",
        "The ability \"You may play lands from your graveyard\" doesn't change the times when you can play those land cards. You can still play lands only during your main phase when you have priority and the stack is empty. It also doesn't allow you to activate abilities (such as cycling) of land cards in your graveyard."
    );
    let (mut t, nog) = officer_nog();
    // Tranquil Thicket: "Cycling {G}".
    let thicket = t.graveyard(P0, "Tranquil Thicket");
    let spell = t.graveyard(P0, "Shock");
    add_mana(&mut t, P0, ManaType::G, 1);
    add_mana(&mut t, P0, ManaType::R, 1);
    assert!(can_play_land(&mut t, P0, thicket));
    assert!(!can_cycle(&mut t, P0, thicket));
    assert!(!can_cast(&mut t, P0, spell, CastMethod::Normal));
    let in_hand = t.hand(P0, "Tranquil Thicket");
    assert!(can_cycle(&mut t, P0, in_hand));
    // Something on the stack; another step; an opponent's turn.
    cast_new(&mut t, P0, "Giant Growth", &[e(nog)]);
    assert!(!can_play_land(&mut t, P0, thicket));
    t.resolve_all();
    assert!(can_play_land(&mut t, P0, thicket));
    for (active, step) in [
        (P0, Step::Upkeep),
        (P0, Step::BeginningOfCombat),
        (P0, Step::End),
        (P1, Step::PrecombatMain),
    ] {
        t.set_step(active, step);
        assert!(!can_play_land(&mut t, P0, thicket), "{active} {step:?}");
    }
    t.set_step(P0, Step::PostcombatMain);
    t.play_land(P0, thicket).unwrap();
    assert!(t.on_battlefield(thicket));
    // "Your graveyard" is that of the player who controls Nog, also if that changes.
    let theirs = t.graveyard(P1, "Forest");
    let mine = t.graveyard(P0, "Forest");
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can_play_land(&mut t, P0, mine) && !can_play_land(&mut t, P0, theirs));
    give_control(&mut t, nog, P1);
    assert!(!can_play_land(&mut t, P0, mine));
    t.set_step(P1, Step::PrecombatMain);
    assert!(can_play_land(&mut t, P1, theirs) && !can_play_land(&mut t, P1, mine));
}

#[test]
fn nogs_additional_land_adds_to_exploration() {
    cr!("305.2", "305.2a", "305.2b");
    ruling!(
        "Nog, Ambitious Cadet",
        "The effect of the ability \"You may play an additional land on each of your turns\" is cumulative with similar effects. For example, if you control both Nog with that ability and Exploration (an enchantment with \"You may play an additional land on each of your turns\"), you'll be able to play three lands during each of your turns."
    );
    supported("Exploration");
    for (exploration, lands) in [(true, 3), (false, 2)] {
        let (mut t, _) = officer_nog();
        if exploration {
            t.battlefield(P0, "Exploration");
        }
        for _turn in 0..2 {
            // From the graveyard and from the hand alike.
            for n in 0..4 {
                let land = if n % 2 == 0 {
                    t.graveyard(P0, "Forest")
                } else {
                    t.hand(P0, "Forest")
                };
                assert_eq!(can_play_land(&mut t, P0, land), n < lands, "{n}");
                assert_eq!(t.play_land(P0, land).is_ok(), n < lands, "{n}");
            }
            t.advance_to(P1, Step::PrecombatMain);
            t.advance_to(P0, Step::PrecombatMain);
        }
    }
}

// ---------------------------------------------------------------------------------------
// Mr. Spock, Science Officer: "If you would draw a card, draw two cards instead."
// ---------------------------------------------------------------------------------------

#[test]
fn mr_spock_doubles_each_of_several_draws() {
    cr!("121.2", "121.6", "614.5", "614.11");
    ruling!(
        "Mr. Spock, Science Officer",
        "If a spell or ability causes you to draw multiple cards, Mr. Spock's ability doubles each card draw. For example, if you cast Harmonize (\"Draw three cards\"), you'll draw six cards."
    );
    supported(SPOCK);
    let mut t = TestGame::new(2);
    t.battlefield(P0, SPOCK);
    cast_new(&mut t, P0, "Harmonize", &[]);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.library_size(P0)), (6, 24));
    // The draw step's draw as well; an opponent's draws aren't doubled.
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.hand_size(P1), 1);
    cast_new(&mut t, P1, "Harmonize", &[]);
    t.resolve_all();
    assert_eq!(t.hand_size(P1), 4);
    let hand = t.hand_size(P0);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.hand_size(P0), hand + 2);
}

#[test]
fn mr_spock_and_thought_reflection_quadruple_draws() {
    cr!("614.5", "614.11", "616.1f");
    ruling!(
        "Mr. Spock, Science Officer",
        "The effects of multiple such effects are cumulative. For example, if you control both Mr. Spock and Thought Reflection (an enchantment with the same ability), you'll draw four times the original number of cards."
    );
    supported("Thought Reflection");
    for (others, times) in [
        (vec!["Thought Reflection"], 4),
        (vec!["Thought Reflection", "Thought Reflection"], 8),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SPOCK);
        for other in &others {
            t.battlefield(P0, other);
        }
        cast_new(&mut t, P0, "Opt", &[]);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), times);
        cast_new(&mut t, P0, "Accumulated Knowledge", &[]);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), 2 * times);
        if times == 4 {
            cast_new(&mut t, P0, "Harmonize", &[]);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 5 * times);
        }
    }
}

#[test]
fn the_player_who_draws_orders_mr_spocks_effect_with_others() {
    cr!("614.5", "616.1", "616.1e", "616.1f", "616.1g", "702.52a");
    ruling!(
        "Mr. Spock, Science Officer",
        "If two or more replacement effects would apply to a card-drawing ability, the player who's drawing the card chooses the order in which to apply them."
    );
    // P1's Notion Thief: "If an opponent would draw a card except the first one they draw in
    // each of their draw steps, instead that player skips that draw and you draw a card." P0
    // chooses: applied first, P1 draws one card; after Mr. Spock's, one for each of the two.
    supported("Notion Thief");
    for (spock_first, stolen) in [(false, 1), (true, 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SPOCK);
        t.battlefield(P1, "Notion Thief");
        if spock_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Mr. Spock"));
        } else {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Notion Thief"));
        }
        let from = t.asked().len();
        cast_new(&mut t, P0, "Accumulated Knowledge", &[]);
        t.resolve_all();
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, stolen));
        assert!(!replacement_choices_since(&t, P0, from).is_empty());
        assert!(replacement_choices_since(&t, P1, from).is_empty());
    }
    // P1's Alms Collector: "If an opponent would draw two or more cards, instead you and that
    // player each draw a card." It applies to the two cards of Mr. Spock's effect, which can't
    // be applied again (CR 614.5); with Harmonize's three it applies first (CR 616.1g), and
    // Mr. Spock's to the card P0 is left with.
    supported("Alms Collector");
    for (spell, mine) in [("Accumulated Knowledge", 1), ("Harmonize", 2)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SPOCK);
        t.battlefield(P1, "Alms Collector");
        cast_new(&mut t, P0, spell, &[]);
        t.resolve_all();
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (mine, 1), "{spell}");
    }
    // Dredge, which replaces the draw as well: applied first, nothing is left to double.
    // After Mr. Spock's, it replaces one of the two draws.
    for (spock_first, hand, milled) in [(false, 1, 4), (true, 2, 4)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, SPOCK);
        let thug = t.graveyard(P0, "Golgari Thug");
        if spock_first {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "Mr. Spock"));
        } else {
            respond(&mut t, P0, |g, d| pick_replacement(g, d, "redge"));
        }
        t.answer_yes(P0, true);
        let library = t.library_size(P0);
        cast_new(&mut t, P0, "Accumulated Knowledge", &[]);
        t.resolve_all();
        assert_eq!(t.zone(thug), Zone::Hand(P0), "{spock_first}");
        assert_eq!(t.hand_size(P0), hand, "{spock_first}");
        let drawn = hand - 1;
        assert_eq!(t.library_size(P0), library - milled - drawn);
    }
}

// ---------------------------------------------------------------------------------------
// The Traveler
// ---------------------------------------------------------------------------------------

#[test]
fn the_travelers_power_is_defined_everywhere() {
    cr!("604.3", "208.2a", "109.5");
    ruling!(
        "The Traveler",
        "The ability that defines The Traveler's power applies in all zones, not just the battlefield."
    );
    supported("The Traveler");
    let mut t = TestGame::new(2);
    differently_named_lands(&mut t, P0, 4);
    t.lands(P0, "Forest", 3);
    // Outside the battlefield and the stack, "you" is the owner.
    differently_named_lands(&mut t, P1, 2);
    for (p, n) in [(P0, 4), (P1, 2)] {
        let everywhere = [
            t.hand(p, "The Traveler"),
            t.graveyard(p, "The Traveler"),
            t.exile(p, "The Traveler"),
            t.library_top(p, "The Traveler"),
            t.command(p, "The Traveler"),
            t.battlefield(p, "The Traveler"),
        ];
        t.g.recompute();
        for id in everywhere {
            assert_eq!(t.pt(id), (n, 3), "{:?}", t.zone(id));
        }
        t.battlefield(p, "Rogue's Passage");
        t.g.recompute();
        for id in everywhere {
            assert_eq!(t.pt(id), (n + 1, 3), "{:?}", t.zone(id));
        }
    }
    // On the stack.
    let mut t = TestGame::new(2);
    differently_named_lands(&mut t, P0, 5);
    let spell = cast_new(&mut t, P0, "The Traveler", &[]);
    assert_eq!(t.zone(spell), Zone::Stack);
    assert_eq!(t.pt(spell), (5, 3));
}
