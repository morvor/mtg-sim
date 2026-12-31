//! Situations of the "Name the Rule" quiz on Marvel's Spider-Man (docs/question-sets/README.md)
//! in our own words: characteristics, copies, transforming and counters.

use crate::ntr_common::*;
use crate::r_s06_common::activate_containing;
use crate::r_s17_common::name_of;
use crate::r_s24_common::pool;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::top_source;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::ring::ring_bearer;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const ORIGIN: &str = "Origin of Spider-Man";

#[test]
fn peter_parker_transforms_once_and_survives_the_shock() {
    cr!("701.27c", "701.27g", "707.10", "712.15");
    question!("name-the-rule", "spm-6");
    let mut t = game(&[
        "Peter Parker // Amazing Spider-Man",
        "Aunt May",
        "Peter Parker's Camera",
        "Shock",
    ]);
    let peter = t.battlefield(P0, "Peter Parker // Amazing Spider-Man");
    t.battlefield(P0, "Aunt May");
    let camera = t.battlefield(P0, "Peter Parker's Camera");
    counters(&mut t, camera, "film", 3);
    add_mana(&mut t, P0, "CGWU");
    activate_containing(&mut t, P0, peter, "Transform").unwrap();
    let ability = *t.g.stack.last().unwrap();
    let shock = t.hand(P1, "Shock");
    cast_for(&mut t, P1, shock, "R", &[o(peter)]);
    add_mana(&mut t, P0, "CC");
    activate_containing_at(&mut t, P0, camera, "Copy target", &[o(ability)]).unwrap();
    t.resolve();
    assert_eq!(t.stack_len(), 3);
    // The copy transforms it; it didn't enter, so Aunt May's ability doesn't trigger.
    t.resolve();
    assert_eq!(name_of(&t, peter), "Amazing Spider-Man");
    assert_eq!((t.stack_len(), waiting(&t)), (2, 0));
    // Shock.
    t.resolve();
    assert_eq!(t.obj_now(peter).damage, 2);
    assert_eq!(top_source(&t), peter);
    // The original does nothing.
    t.resolve();
    assert_eq!(name_of(&t, peter), "Amazing Spider-Man");
    assert_eq!((t.stack_len(), t.life(P0)), (0, 20));
    assert_eq!(t.counters(peter, "+1/+1"), 0);
}

#[test]
fn cheering_crowd_with_loading_zone_counts_both_counters() {
    cr!("614.1a", "614.6", "118.12", "608.2c");
    question!("name-the-rule", "spm-12");
    let mut t = game(&["Loading Zone", "Cheering Crowd"]);
    t.battlefield(P0, "Loading Zone");
    let crowd = t.battlefield(P0, "Cheering Crowd");
    t.set_step(P0, Step::Upkeep);
    main_step(&mut t, P0, Step::PrecombatMain);
    assert_eq!(waiting(&t), 1);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.counters(crowd, "+1/+1"), 2);
    assert_eq!(pool(&t, P0, ManaType::C), 2);
    assert_eq!(t.stack_len(), 0);
}

/// P0's Origin of Spider-Man with one lore counter, in P0's draw step.
fn before_chapter_two(others: &[&str]) -> TestGame {
    let mut t = game(&[&[ORIGIN], others].concat());
    let origin = t.battlefield(P0, ORIGIN);
    counters(&mut t, origin, "lore", 1);
    t.set_step(P0, Step::Draw);
    t
}

/// P0's precombat main phase begins, and the chapter ability resolves for `target`.
fn chapter_two(t: &mut TestGame, target: ObjectId) {
    t.answer_targets(P0, &[o(target)]);
    main_step(t, P0, Step::PrecombatMain);
    assert_eq!(waiting(t), 1);
    t.resolve();
    assert_eq!(t.counters(target, "+1/+1"), 1);
}

#[test]
fn hydro_man_is_a_spider_hero_again_when_its_a_creature_again() {
    cr!("205.1a", "205.3d", "611.2a", "613.1d");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    question!("name-the-rule", "spm-15");
    let mut t = before_chapter_two(&["Hydro-Man, Fluid Felon"]);
    let hydro = t.battlefield(P0, "Hydro-Man, Fluid Felon");
    chapter_two(&mut t, hydro);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(types(&mut t, hydro), "Land");
    assert!(legendary(&mut t, hydro));
    assert_eq!(t.counters(hydro, "+1/+1"), 1);
    assert_eq!(taps_for(&mut t, hydro), "U");
    t.advance_to(P0, Step::Upkeep);
    let creature = "Creature — Elemental Hero Spider Villain";
    assert_eq!(types(&mut t, hydro), creature);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(types(&mut t, hydro), creature);
    assert!(legendary(&mut t, hydro));
    assert_eq!(t.pt(hydro), (3, 3));
    assert_eq!(taps_for(&mut t, hydro), "");
}

#[test]
fn restless_prairie_animated_again_is_a_llama_spider_hero() {
    cr!("205.1b", "205.3d", "611.2a", "613.4b", "613.4c");
    interp!("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    question!("name-the-rule", "spm-22");
    let mut t = before_chapter_two(&["Restless Prairie"]);
    let prairie = t.battlefield(P0, "Restless Prairie");
    let animate = |t: &mut TestGame| {
        add_mana(t, P0, "CCGW");
        activate_containing(t, P0, prairie, "becomes a 3/3").unwrap();
        t.resolve();
    };
    animate(&mut t);
    chapter_two(&mut t, prairie);
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(types(&mut t, prairie), "Land");
    assert!(legendary(&mut t, prairie));
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    animate(&mut t);
    assert_eq!(types(&mut t, prairie), "Creature Land — Hero Llama Spider");
    assert!(legendary(&mut t, prairie));
    assert_eq!(t.pt(prairie), (4, 4));
}

#[test]
fn an_aura_falls_off_a_vehicle_that_stops_being_a_creature() {
    cr!("514.2", "514.3a", "704.5m", "702.122a", "205.1a");
    question!("name-the-rule", "spm-16");
    let mut t = game(&[
        "Electro's Bolt",
        "Starling, Aerial Ally",
        "Passenger Ferry",
        "Spider-Man No More",
        "Guidelight Matrix",
    ]);
    let starling = t.battlefield(P1, "Starling, Aerial Ally");
    let ferry = t.battlefield(P1, "Passenger Ferry");
    let matrix = t.battlefield(P1, "Guidelight Matrix");
    let bolt = t.hand(P0, "Electro's Bolt");
    cast_for(&mut t, P0, bolt, "CCR", &[o(starling)]);
    crew(&mut t, P1, ferry, starling);
    t.resolve();
    assert!(!t.on_battlefield(starling));
    let aura = sorcery(&mut t, P0, "Spider-Man No More", "CU", &[o(ferry)]);
    assert_eq!(types(&mut t, ferry), "Artifact Creature — Citizen Vehicle");
    assert_eq!(t.pt(ferry), (1, 1));
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.zone(aura), Zone::Graveyard(P0));
    add_mana(&mut t, P1, "CC");
    activate_containing_at(&mut t, P1, matrix, "Target Vehicle", &[o(ferry)]).unwrap();
    t.resolve_all();
    assert_eq!(types(&mut t, ferry), "Artifact Creature — Vehicle");
    assert_eq!(t.pt(ferry), (4, 3));
    assert!(!has(&mut t, ferry, KeywordKind::Defender));
    assert!(has(&mut t, ferry, KeywordKind::Crew));
}

const FOREST: usize = 4;

#[test]
fn copies_of_a_land_of_the_chosen_type_and_of_the_assassins_ability() {
    cr!(
        "305.7", "603.6a", "603.6b", "614.12a", "707.9a", "707.9d", "604.3a", "208.5", "704.5f",
        "701.54a"
    );
    question!("name-the-rule", "spm-25");
    let mut t = game(&[
        "Multiversal Passage",
        "Living Lands",
        "Synth Infiltrator",
        "Elrond, Lord of Rivendell",
        "The Eleventh Hour",
        "Callidus Assassin",
        "Clash of the Eikons",
    ]);
    let forest = |t: &mut TestGame, p: PlayerId| {
        t.answer(p, DecisionKind::Option, Answer::Index(FOREST));
    };
    t.battlefield(P1, "Living Lands");
    forest(&mut t, P1);
    let passage = t.enter(P1, "Multiversal Passage");
    t.settle();
    assert_eq!(types(&mut t, passage), "Creature Land — Forest");
    t.answer_choose(P1, &[o(passage)]);
    forest(&mut t, P1);
    let synth = t.enter(P1, "Synth Infiltrator");
    t.settle();
    assert_eq!(name_of(&t, synth), "Multiversal Passage");
    assert_eq!(
        types(&mut t, synth),
        "Artifact Creature Land — Forest Synth"
    );
    t.clear_answers();

    let hour = t.battlefield(P0, "The Eleventh Hour");
    counters(&mut t, hour, "lore", 2);
    // (Its first two chapters: no Doctor, and two tokens.)
    t.resolve_all();
    let elrond = t.battlefield(P0, "Elrond, Lord of Rivendell");
    let assassin = t.hand(P0, "Callidus Assassin");
    cast_for(&mut t, P0, assassin, "CCCCUB", &[]);
    t.answer_choose(P0, &[o(synth)]);
    forest(&mut t, P0);
    t.resolve();
    let assassin = t.g.current(assassin);
    // It's a Forest, tapped, and lost the ability that would destroy something.
    assert_eq!(name_of(&t, assassin), "Multiversal Passage");
    assert_eq!(
        types(&mut t, assassin),
        "Artifact Creature Land — Forest Synth"
    );
    assert_eq!(taps_for(&mut t, assassin), "G");
    assert_eq!((waiting(&t), top_source(&t)), (1, elrond));
    t.resolve_all();
    assert!(t.on_battlefield(synth) && ring_bearer(&t.g, P0).is_none());

    let clash = t.hand(P0, "Clash of the Eikons");
    add_mana(&mut t, P0, "G");
    t.answer_targets(P0, &[o(hour)]);
    t.answer_targets(P0, &[o(assassin)]);
    let from = t.asked().len();
    t.cast(P0, clash).modes(&[2]).go();
    t.resolve();
    // The assassin is a creature the chapter ability can target.
    let choices = target_choices(&t, P0, from);
    assert!(choices.last().unwrap().contains(&o(assassin)));
    forest(&mut t, P0);
    t.resolve();
    let mut objects = t.g.objects.iter();
    let token = objects
        .find(|x| x.chars.name == "Prisoner Zero")
        .unwrap()
        .id;
    // "It's a legendary Alien": the ability that makes it the chosen type isn't copied, so
    // Living Lands gives it no power and toughness, and it has the copied trigger.
    assert!(!t.on_battlefield(token));
    let last = &t.g.obj(token).chars;
    assert!(last.has_subtype("Alien") && !last.has_subtype("Forest"));
    assert_eq!(waiting(&t), 2);
    // Nothing else is named Prisoner Zero.
    let named = target_choices(&t, P0, from);
    assert_eq!(named.len(), choices.len(), "{named:?}");
    t.answer_choose(P0, &[o(token)]);
    t.resolve_all();
    // Elrond's ability resolved a second time, the token being gone.
    assert_ne!(ring_bearer(&t.g, P0), Some(token));
    assert!(ring_bearer(&t.g, P0).is_some());
    assert!(t.on_battlefield(passage) && t.on_battlefield(synth));
}
