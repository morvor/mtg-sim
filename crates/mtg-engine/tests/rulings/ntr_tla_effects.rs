//! Situations of the "Name the Rule" quiz on Avatar: The Last Airbender
//! (docs/question-sets/README.md) in our own words: triggered abilities, characteristics,
//! copies and combat.

use crate::ntr_common::*;
use crate::r_s01_common::{attack_with, stack_library, tokens};
use crate::r_s06_common::{activate_containing, attach_new};
use crate::r_s17_common::name_of;
use crate::r_s24_common::{pool, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::top_source;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const AANG: &str = "Avatar Aang // Aang, Master of Elements";

#[test]
fn an_earthbent_clue_land_with_honest_work() {
    cr!("205.1a", "205.1b", "613.1f", "613.4b", "613.7a");
    question!("name-the-rule", "tla-3");
    let mut t = game(&[
        "Toph, the Blind Bandit",
        "Scene of the Crime",
        "Honest Work",
    ]);
    let scene = t.battlefield(P0, "Scene of the Crime");
    t.answer_targets(P0, &[o(scene)]);
    t.enter(P0, "Toph, the Blind Bandit");
    t.resolve_all();
    assert_eq!((t.counters(scene, "+1/+1"), t.pt(scene)), (2, (2, 2)));
    let work = t.hand(P1, "Honest Work");
    t.set_step(P1, Step::PrecombatMain);
    cast_for(&mut t, P1, work, "U", &[o(scene)]);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(
        types(&mut t, scene),
        "Artifact Creature Land — Citizen Clue"
    );
    assert_eq!(t.pt(scene), (1, 1));
    assert_eq!(name_of(&t, scene), "Humble Merchant");
    assert_eq!(taps_for(&mut t, scene), "C");
    assert_eq!(ability_count(&mut t, scene), 1);
}

#[test]
fn the_boulder_earthbends_zero_after_fresh_start() {
    cr!("608.2h", "701.66a", "704.5f", "603.2");
    question!("name-the-rule", "tla-6");
    let mut t = game(&[
        "Bitter Work",
        "The Boulder, Ready to Rumble",
        "Rumble Arena",
        "Fresh Start",
    ]);
    t.battlefield(P0, "Bitter Work");
    let boulder = t.battlefield(P0, "The Boulder, Ready to Rumble");
    let arena = t.battlefield(P0, "Rumble Arena");
    // Bitter Work's ability below The Boulder's.
    crate::rulesguru_rg08_common::order(&mut t, P0, &[0, 1]);
    t.answer_targets(P0, &[o(arena)]);
    attack_with(&mut t, &[(boulder, P1.into())]);
    assert_eq!(waiting(&t), 2);
    respond(&mut t, P1, "Fresh Start", "CU", &[o(boulder)]);
    assert_eq!(t.pt(boulder), (-1, 4));
    let hand = t.hand_size(P0);
    let boulder_first = top_source(&t) == boulder;
    t.resolve();
    if !boulder_first {
        t.resolve();
    }
    // A 0/0 without a counter: it's put into the graveyard, and will return tapped.
    assert!(!t.g.is_live(arena));
    t.resolve_all();
    assert!(t.on_battlefield(arena) && tapped(&t, arena));
    assert_eq!(types(&mut t, arena), "Land");
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn firebending_with_negative_power_and_without_its_source() {
    cr!("702.189a", "107.1b", "113.7a", "608.2h", "500.5a");
    question!("name-the-rule", "tla-7");
    let mut t = game(&[
        "Firebending Student",
        "Fire Sages",
        "Mirkwood Trapper",
        "Razor Rings",
    ]);
    let student = t.battlefield(P0, "Firebending Student");
    let sages = t.battlefield(P0, "Fire Sages");
    let trapper = t.battlefield(P1, "Mirkwood Trapper");
    t.answer_targets(P1, &[o(student)]);
    attack_with(&mut t, &[(student, P1.into()), (sages, P1.into())]);
    assert_eq!((waiting(&t), top_source(&t)), (3, trapper));
    t.resolve();
    assert_eq!(t.pt(student), (-1, 2));
    respond(&mut t, P1, "Razor Rings", "CW", &[o(sages)]);
    assert!(!t.on_battlefield(sages));
    assert_eq!(t.life(P1), 22);
    t.resolve_all();
    let red = |t: &TestGame| pool(t, P0, ManaType::R);
    assert_eq!(red(&t), 1);
    for step in [Step::DeclareBlockers, Step::CombatDamage, Step::EndOfCombat] {
        t.advance_to(P0, step);
        assert_eq!(red(&t), 1);
    }
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(red(&t), 0);
}

#[test]
fn what_destined_confrontation_lets_players_keep_with_crovax() {
    cr!("101.4", "608.2e", "701.21a", "613.4c");
    question!("name-the-rule", "tla-9");
    for keep_crovax in [true, false] {
        let mut t = game(&[
            "Crovax, Ascendant Hero",
            "Alexios, Deimos of Kosmos",
            "Deserter's Disciple",
            "Fire Nation Raider",
            "Destined Confrontation",
        ]);
        let crovax = t.battlefield(P0, "Crovax, Ascendant Hero");
        let alexios = t.battlefield(P0, "Alexios, Deimos of Kosmos");
        counters(&mut t, alexios, "+1/+1", 1);
        let disciple = t.battlefield(P1, "Deserter's Disciple");
        let raider = t.battlefield(P1, "Fire Nation Raider");
        let powers = [crovax, alexios, disciple, raider].map(|c| t.pt(c).0);
        assert_eq!(powers, [4, 4, 1, 3]);
        let kept = if keep_crovax { crovax } else { alexios };
        t.answer_choose(P0, &[o(kept)]);
        t.answer_choose(P1, &[o(disciple), o(raider)]);
        let from = t.asked().len();
        sorcery(&mut t, P0, "Destined Confrontation", "CCWW", &[]);
        // Each may be chosen, not only the one that can't be sacrificed.
        let offered: Vec<_> = (t.asked()[from..].iter())
            .filter_map(|(p, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some((*p, candidates.len())),
                _ => None,
            })
            .collect();
        assert_eq!(offered, [(P0, 2), (P1, 2)]);
        t.resolve_all();
        assert_eq!(t.on_battlefield(crovax), keep_crovax);
        assert!(t.on_battlefield(alexios));
        assert!(t.on_battlefield(disciple) && t.on_battlefield(raider));
    }
}

#[test]
fn a_blocked_servo_that_becomes_a_flying_construct_stays_blocked() {
    cr!("205.1b", "509.1h", "509.1b", "702.9b", "613.4b");
    question!("name-the-rule", "tla-10");
    let mut t = game(&[
        "Master Trinketeer",
        "The Mechanist, Aerial Artisan",
        "Kyoshi Warriors",
    ]);
    let trinketeer = t.battlefield(P0, "Master Trinketeer");
    let mechanist = t.battlefield(P0, "The Mechanist, Aerial Artisan");
    let warriors = t.battlefield(P1, "Kyoshi Warriors");
    add_mana(&mut t, P0, "CCCW");
    activate_containing(&mut t, P0, trinketeer, "Servo").unwrap();
    t.resolve_all();
    let servo = tokens(&t, P0)[0];
    fresh(&mut t);
    assert_eq!(t.pt(servo), (2, 2));
    attack_with(&mut t, &[(servo, P1.into())]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(warriors, servo)]),
    );
    t.advance_to(P0, Step::DeclareBlockers);
    activate_containing_at(&mut t, P0, mechanist, "3/1", &[o(servo)]).unwrap();
    t.resolve_all();
    assert_eq!(types(&mut t, servo), "Artifact Creature — Construct");
    assert_eq!(t.pt(servo), (3, 1));
    assert!(has(&mut t, servo, KeywordKind::Flying));
    let combat = t.g.combat.as_ref().unwrap();
    assert_eq!(combat.blockers_of(servo), [warriors]);
    t.advance_to(P0, Step::CombatDamage);
    let mut dealt = combat_damage(&t);
    dealt.sort();
    let mut expected = [(servo, o(warriors), 3), (warriors, o(servo), 3)];
    expected.sort();
    assert_eq!(dealt, expected);
}

/// P0 waterbent and firebent this turn, and also earthbent or airbent, before Avatar Aang
/// was there. Returns him.
fn aang_after_bending(earth: bool) -> (TestGame, ObjectId) {
    let mut t = game(&[
        AANG,
        "Geyser Leaper",
        "Fire Sages",
        "Earthbending Lesson",
        "Airbending Lesson",
        "Whirlwind Technique",
        "Cracked Earth Technique",
    ]);
    let sages = t.battlefield(P0, "Fire Sages");
    attack_with(&mut t, &[(sages, P1.into())]);
    t.resolve_all();
    t.advance_to(P0, Step::PostcombatMain);
    let leaper = t.battlefield(P0, "Geyser Leaper");
    add_mana(&mut t, P0, "CCCC");
    t.answer_choose(P0, &[]);
    activate_containing(&mut t, P0, leaper, "Draw a card").unwrap();
    t.resolve_all();
    if earth {
        let land = t.battlefield(P0, "Forest");
        cast_out(&mut t, P0, "Earthbending Lesson", "CCCG", &[o(land)]);
    } else {
        cast_out(&mut t, P0, "Airbending Lesson", "CCW", &[o(sages)]);
    }
    let aang = t.battlefield(P0, AANG);
    assert_eq!(t.stack_len(), 0);
    (t, aang)
}

#[test]
fn how_often_avatar_aang_triggers_and_transforms() {
    cr!("701.65b", "701.66b", "701.27g", "603.2c");
    question!("name-the-rule", "tla-11");
    // One airbend of two creatures.
    let (mut t, aang) = aang_after_bending(true);
    let theirs = [0, 1].map(|_| o(t.battlefield(P1, "Shorecomber Crab")));
    let whirlwind = t.hand(P0, "Whirlwind Technique");
    add_mana(&mut t, P0, "CCCCUU");
    t.answer_targets(P0, &[P1.into()]);
    t.answer_targets(P0, &theirs);
    t.cast(P0, whirlwind).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Shorecomber Crab").len(), 0);
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(name_of(&t, aang), "Aang, Master of Elements");
    // Earthbending twice.
    let (mut t, aang) = aang_after_bending(false);
    let lands = [0, 1].map(|_| o(t.battlefield(P0, "Plains")));
    let technique = t.hand(P0, "Cracked Earth Technique");
    cast_for(&mut t, P0, technique, "CCCCG", &lands);
    t.resolve();
    assert_eq!(waiting(&t), 2);
    let hand = t.hand_size(P0);
    for resolved in 1..=2 {
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + resolved);
        assert_eq!(name_of(&t, aang), "Aang, Master of Elements");
    }
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn day_of_black_sun_takes_tophs_and_the_wellsprings_abilities() {
    cr!("613.6", "603.10a", "613.1d", "613.1f", "608.2c");
    question!("name-the-rule", "tla-12");
    let mut t = game(&[
        "Norn's Wellspring",
        "Toph, the First Metalbender",
        "Natural Emergence",
        "Valkyrie's Call",
        "Day of Black Sun",
    ]);
    let wellspring = t.battlefield(P0, "Norn's Wellspring");
    let toph = t.battlefield(P0, "Toph, the First Metalbender");
    t.battlefield(P0, "Natural Emergence");
    let call = t.battlefield(P0, "Valkyrie's Call");
    assert_eq!(types(&mut t, wellspring), "Artifact Creature Land");
    let sun = t.hand(P1, "Day of Black Sun");
    t.set_step(P1, Step::PrecombatMain);
    add_mana(&mut t, P1, "BBCCCC");
    t.cast(P1, sun).x(4).go();
    t.resolve();
    assert_eq!(t.zone(wellspring), Zone::Graveyard(P0));
    assert_eq!(t.zone(toph), Zone::Graveyard(P0));
    let sources: Vec<_> = (t.g.stack.iter())
        .map(|a| t.g.ability_source_of(*a))
        .collect();
    assert_eq!(sources, [call, call]);
    t.resolve_all();
    assert!(t.on_battlefield(wellspring) && t.on_battlefield(toph));
    assert_eq!(t.counters(wellspring, "oil"), 0);
}

#[test]
fn an_earthbent_island_under_zhaos_older_effect() {
    cr!("613.7a", "613.7b", "305.6", "305.7", "205.1b");
    question!("name-the-rule", "tla-14");
    let mut t = game(&[
        "The Legend of Kyoshi // Avatar Kyoshi",
        "Secret Tunnel",
        "Zhao, the Moon Slayer",
    ]);
    let tunnel = t.battlefield(P0, "Secret Tunnel");
    let legend = t.battlefield(P0, "The Legend of Kyoshi // Avatar Kyoshi");
    counters(&mut t, legend, "lore", 1);
    let zhao = t.battlefield(P1, "Zhao, the Moon Slayer");
    for _ in 0..3 {
        t.hand(P0, "Shorecomber Crab");
    }
    t.set_step(P0, Step::Upkeep);
    t.answer_targets(P0, &[o(tunnel)]);
    main_step(&mut t, P0, Step::PrecombatMain);
    let cards = t.hand_size(P0) as i32;
    t.resolve_all();
    assert_eq!(types(&mut t, tunnel), "Creature Land — Cave Island");
    t.advance_to(P0, Step::BeginningOfCombat);
    add_mana(&mut t, P1, "CCCCCCC");
    activate_containing(&mut t, P1, zhao, "conqueror counter").unwrap();
    t.resolve_all();
    assert_eq!(types(&mut t, tunnel), "Creature Land — Island Mountain");
    assert_eq!(taps_for(&mut t, tunnel), "RU");
    assert!(has(&mut t, tunnel, KeywordKind::Haste));
    assert_eq!(ability_count(&mut t, tunnel), 3);
    assert_eq!(t.pt(tunnel), (cards, cards));
}

#[test]
fn a_production_of_war_balloon_never_is_a_hero() {
    cr!("205.3d", "707.9b", "707.2", "208.3a");
    question!("name-the-rule", "tla-15");
    let mut t = game(&["War Balloon", "Ember Island Production"]);
    let balloon = t.battlefield(P0, "War Balloon");
    counters(&mut t, balloon, "fire", 3);
    assert_eq!(types(&mut t, balloon), "Artifact Creature — Vehicle");
    let production = t.hand(P0, "Ember Island Production");
    add_mana(&mut t, P0, "CCCUU");
    t.cast(P0, production).modes(&[0]).target(balloon).go();
    t.resolve_all();
    let token = tokens(&t, P0)[0];
    assert_eq!(types(&mut t, token), "Artifact — Vehicle");
    counters(&mut t, token, "fire", 3);
    assert_eq!(types(&mut t, token), "Artifact Creature — Vehicle");
    assert_eq!(t.pt(token), (4, 4));
}

#[test]
fn crashing_wave_puts_counters_on_a_creature_that_became_an_illegal_target() {
    cr!("608.2b", "608.2d", "601.2d", "702.11b");
    ruling!(
        "Crashing Wave",
        "you can put the counters on any tapped creatures your opponents control, not just creatures tapped by Crashing Wave"
    );
    question!("name-the-rule", "tla-16");
    for shares in [[0, 0, 3], [1, 0, 2], [3, 0, 0]] {
        let mut t = game(&["Cat-Owl", "Crashing Wave", "Enter the Avatar State"]);
        let owl = t.battlefield(P1, "Cat-Owl");
        tap(&mut t, owl);
        let tokens = [0, 1].map(|_| saproling(&mut t, P1));
        let all = [tokens[0], tokens[1], owl];
        let wave = t.hand(P0, "Crashing Wave");
        add_mana(&mut t, P0, "UUCCC");
        t.cast(P0, wave).x(3).targets(&all.map(o)).go();
        respond(&mut t, P1, "Enter the Avatar State", "W", &[o(owl)]);
        let given: Vec<_> = (all.iter().zip(shares)).filter(|(_, n)| *n > 0).collect();
        t.answer_choose(P0, &given.iter().map(|(c, _)| o(**c)).collect::<Vec<_>>());
        let numbers: Vec<i64> = given.iter().map(|(_, n)| *n).collect();
        t.answer(P0, DecisionKind::Divide, Answer::Numbers(numbers));
        t.resolve();
        assert!(all.iter().all(|c| tapped(&t, *c)));
        let stunned = all.map(|c| i64::from(t.counters(c, "stun")));
        assert_eq!(stunned, shares);
    }
}

#[test]
fn a_copy_made_after_aang_transformed_can_transform_him_again() {
    cr!("701.27g", "603.2d", "707.10", "608.2c");
    question!("name-the-rule", "tla-18");
    const VIRTUE: &str = "Virtue of Knowledge // Vantress Visions";
    let mut t = game(&[AANG, "Katara, the Fearless", VIRTUE]);
    let aang = t.battlefield(P0, AANG);
    mtg_engine::dfc::transform(&mut t.g, aang);
    t.battlefield(P0, "Katara, the Fearless");
    let top = stack_library(&mut t, P0, &[VIRTUE]);
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 2);
    let hand = t.hand_size(P0);
    let state = |t: &TestGame| (name_of(t, aang), t.life(P0), t.hand_size(P0) - hand);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(state(&t), ("Avatar Aang".into(), 24, 4));
    let original = *t.g.stack.last().unwrap();
    let virtue = t.g.current(top[0]);
    add_mana(&mut t, P0, "UC");
    let half = CastMethod::Half(1);
    t.cast(P0, virtue).method(half).target(original).go();
    t.resolve();
    assert_eq!(waiting(&t), 2);
    // The copy transforms him, with everything that goes with it.
    t.answer_yes(P0, true);
    t.resolve();
    let master = "Aang, Master of Elements";
    assert_eq!(state(&t), (master.into(), 28, 7));
    assert_eq!((t.counters(aang, "+1/+1"), t.life(P1)), (8, 12));
    assert_eq!(waiting(&t), 1);
    // The original doesn't.
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(name_of(&t, aang), master);
    assert_eq!(t.stack_len(), 0);
}
