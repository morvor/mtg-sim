//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-12), in our own
//! words: merged permanents and mutate (CR 702.140, 731), phasing (702.26), Auras without
//! an enchant ability (303.4), copies and effects that change what a permanent is.

use crate::r_s01_common::{stack_library, tokens};
use crate::r_s02_common::{can_activate, can_cast, target_candidates};
use crate::r_s04_common::{crew, graveyard_names, spell_targets};
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s12_common::morph;
use crate::r_s17_common::{name_of, put_onto_battlefield};
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::soulbond::partner;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

const MUTATE: CastMethod = CastMethod::Keyword(KeywordKind::Mutate);

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn phased_out(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).phased_out
}

/// The special action of turning `id` face up, and whether `p` could take it now.
fn turn_up(t: &mut TestGame, p: PlayerId, id: ObjectId) -> (Action, bool) {
    t.g.turn.priority = Some(p);
    t.g.recompute();
    let obj = t.g.current(id);
    let action = Action::Special(SpecialAction::TurnFaceUp { obj });
    let legal = t.g.legal_actions(p).contains(&action);
    (action, legal)
}

/// Casts `name` for its mutate cost over `target`, leaving it on the stack.
fn cast_mutating(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    mana: &str,
    target: ObjectId,
) -> ObjectId {
    let card = t.hand(p, name);
    add_mana(t, p, mana);
    t.cast(p, card).method(MUTATE).target(target).go()
}

#[test]
fn a_stage_that_became_an_island_still_owes_glacial_chasms_upkeep() {
    cr!("702.24a", "113.7a");
    rulesguru!(979);
    for pays in [true, false] {
        let mut t = game(&["Thespian's Stage", "Glacial Chasm", "Island"]);
        let stage = t.battlefield(P0, "Thespian's Stage");
        let chasm = t.battlefield(P1, "Glacial Chasm");
        let island = t.battlefield(P1, "Island");
        add_mana(&mut t, P0, "CC");
        let needle = "becomes a copy of target land";
        activate_containing_at(&mut t, P0, stage, needle, &[o(chasm)]).unwrap();
        t.resolve_all();
        assert_eq!(name_of(&t, stage), "Glacial Chasm");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(waiting(&t), 1);
        add_mana(&mut t, P0, "CC");
        activate_containing_at(&mut t, P0, stage, needle, &[o(island)]).unwrap();
        t.resolve();
        assert_eq!(name_of(&t, stage), "Island");
        assert_eq!(waiting(&t), 1, "the trigger is still there");
        let from = t.asked().len();
        t.answer_yes(P0, pays);
        t.resolve();
        assert_eq!(yes_no_since(&t, P0, from), 1);
        assert_eq!(t.life(P0), if pays { 18 } else { 20 });
        assert_eq!(t.on_battlefield(stage), pays);
        if pays {
            assert_eq!(t.counters(stage, "age"), 1);
        }
    }
}

#[test]
fn an_aura_without_an_enchant_ability_is_put_into_its_owners_graveyard() {
    cr!("303.4", "303.4c", "704.5m", "702.5a", "613.1f");
    interp!("aura-without-enchant-enchants-nothing");
    ruling!(
        "Immovable Rod",
        "it will lose its enchant ability and be put into its owner's graveyard because it can't legally enchant anything"
    );
    rulesguru!(1208, 2777);
    // RulesGuru has it stay: enchant would only restrict what an Aura can enchant.
    for (aura, creature) in [
        ("Gleam of Authority", "Coral Commando"),
        ("Cartouche of Ambition", "Onakke Ogre"),
    ] {
        let mut t = game(&[
            "Mycosynth Lattice",
            "Opportunistic Dragon",
            "Aura Graft",
            aura,
            creature,
        ]);
        t.battlefield(P1, "Mycosynth Lattice");
        let host = t.battlefield(P0, creature);
        let worn = attach_new(&mut t, P0, aura, host);
        t.settle();
        assert_eq!(attached_to(&t, worn), Some(o(host)));
        t.enter(P1, "Opportunistic Dragon");
        t.answer_targets(P1, &[o(worn)]);
        t.settle();
        assert_eq!(waiting(&t), 1);
        assert_eq!(spell_targets(&mut t, P1, "Aura Graft"), [o(worn)]);
        // The Dragon's controller gains control of it and it loses its abilities.
        t.resolve();
        assert_eq!(t.zone(worn), Zone::Graveyard(P0), "{aura}");
        assert!(t.on_battlefield(host));
        assert_eq!(spell_targets(&mut t, P1, "Aura Graft"), []);
    }
    // "{3}{W}, {T}: For as long as this artifact remains tapped, another target permanent loses
    // all abilities and can't attack or block."
    let mut t = game(&["Immovable Rod", "Gleam of Authority", "Coral Commando"]);
    let host = t.battlefield(P0, "Coral Commando");
    let worn = attach_new(&mut t, P0, "Gleam of Authority", host);
    let rod = t.battlefield(P1, "Immovable Rod");
    add_mana(&mut t, P1, "WCCC");
    activate_containing_at(&mut t, P1, rod, "loses all abilities", &[o(worn)]).unwrap();
    t.resolve_all();
    assert_eq!(t.zone(worn), Zone::Graveyard(P0));
}

#[test]
fn illuna_over_a_face_down_creature_is_a_face_up_illuna() {
    cr!("731.2e", "702.140e", "708.2", "731.2a");
    interp!("a-face-down-component-gives-a-face-up-permanent-no-abilities");
    rulesguru!(1899);
    let mut t = game(&["Illuna, Apex of Wishes", "Daru Healer"]);
    let healer = morph(&mut t, P0, "Daru Healer");
    stack_library(&mut t, P0, &["Golden Bear"]);
    mutate_onto(&mut t, P0, "Illuna, Apex of Wishes", "CCCRUU", healer, true);
    let up = t.obj_now(healer);
    assert!(!up.face_down && t.on_battlefield(healer));
    assert_eq!(name_of(&t, healer), "Illuna, Apex of Wishes");
    assert_eq!(types(&mut t, healer), "Creature — Beast Dinosaur Elemental");
    assert_eq!(colors(&mut t, healer), "URG");
    assert_eq!(t.pt(healer), (6, 6));
    assert!(has(&mut t, healer, KeywordKind::Flying));
    assert!(has(&mut t, healer, KeywordKind::Trample));
    // The card under it is still face down: no ability of its own.
    assert!(!has_text(&mut t, healer, "Prevent the next 1 damage"));
    assert!(!has(&mut t, healer, KeywordKind::Morph));
    add_mana(&mut t, P0, "W");
    assert!(!turn_up(&mut t, P0, healer).1);
}

#[test]
fn a_merged_quanar_turns_face_down_and_up_as_a_whole() {
    cr!("731.2f", "708.2a", "702.37e");
    rulesguru!(1938);
    let mut t = game(&["Mischievous Quanar", "Chittering Harvester"]);
    let quanar = t.battlefield(P0, "Mischievous Quanar");
    mutate_onto(&mut t, P0, "Chittering Harvester", "CCCCB", quanar, false);
    assert_eq!(name_of(&t, quanar), "Mischievous Quanar");
    assert!(has_text(&mut t, quanar, "mutates"));
    add_mana(&mut t, P0, "CCCUU");
    activate_containing(&mut t, P0, quanar, "face down").unwrap();
    t.resolve_all();
    assert!(t.obj_now(quanar).face_down);
    assert_eq!(name_of(&t, quanar), "");
    assert_eq!(types(&mut t, quanar), "Creature");
    assert_eq!(colors(&mut t, quanar), "");
    assert_eq!(t.pt(quanar), (2, 2));
    assert_eq!(t.obj_now(quanar).chars.mana_value(), 0);
    assert!(!has_text(&mut t, quanar, "mutates"));
    assert!(!has_text(&mut t, quanar, "face down"));
    // Turned face up for the Quanar's morph cost, and no less.
    add_mana(&mut t, P0, "CU");
    assert!(!turn_up(&mut t, P0, quanar).1);
    add_mana(&mut t, P0, "U");
    let (action, legal) = turn_up(&mut t, P0, quanar);
    assert!(legal);
    t.g.perform_action(P0, action).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    assert!(!t.obj_now(quanar).face_down);
    assert_eq!(name_of(&t, quanar), "Mischievous Quanar");
    assert_eq!(t.pt(quanar), (3, 3));
    assert!(has_text(&mut t, quanar, "mutates"));
}

#[test]
fn glowstone_recluse_mutates_in_the_upkeep_with_teferi() {
    cr!("702.8a", "702.140a", "117.1a");
    rulesguru!(1937);
    for teferi in [true, false] {
        let mut t = game(&[
            "Teferi, Mage of Zhalfir",
            "Panther Warriors",
            "Glowstone Recluse",
        ]);
        if teferi {
            t.battlefield(P0, "Teferi, Mage of Zhalfir");
        }
        let warriors = t.battlefield(P0, "Panther Warriors");
        let recluse = t.hand(P0, "Glowstone Recluse");
        t.set_step(P0, Step::Upkeep);
        t.lands(P0, "Forest", 4);
        assert_eq!(can_cast(&mut t, P0, recluse, MUTATE), teferi);
        if teferi {
            t.cast(P0, recluse).method(MUTATE).target(warriors).go();
            t.resolve_all();
            assert_eq!(t.g.turn.step, Step::Upkeep);
            assert_eq!(t.counters(warriors, "+1/+1"), 2);
            assert!(has_text(&mut t, warriors, "mutates"));
        }
    }
}

#[test]
fn a_mutating_gemrazer_is_a_creature_spell_to_counter() {
    cr!("702.140a", "112.1", "115.1a");
    rulesguru!(1943);
    let mut t = game(&["Gemrazer", "Walking Corpse", "False Summoning"]);
    let corpse = t.battlefield(P0, "Walking Corpse");
    let spell = cast_mutating(&mut t, P0, "Gemrazer", "CGG", corpse);
    assert_eq!(spell_targets(&mut t, P1, "False Summoning"), [o(spell)]);
    respond(&mut t, P1, "False Summoning", "CU", &[o(spell)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Gemrazer"));
    assert_eq!(name_of(&t, corpse), "Walking Corpse");
    assert_eq!(t.pt(corpse), (2, 2));
}

#[test]
fn a_merged_archipelagore_phases_in_as_it_was_having_mutated_once() {
    cr!("702.26d", "731.2", "702.140d");
    rulesguru!(1944);
    let mut t = game(&["Archipelagore", "Durkwood Boars", "Teferi's Protection"]);
    let boars = t.battlefield(P0, "Durkwood Boars");
    mutate_onto(&mut t, P0, "Archipelagore", "CCCCCU", boars, true);
    respond(&mut t, P0, "Teferi's Protection", "CCW", &[]);
    assert!(phased_out(&t, boars));
    t.advance_to(P1, Step::Upkeep);
    let bears = [
        t.battlefield(P1, "Golden Bear"),
        t.battlefield(P1, "Golden Bear"),
    ];
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert!(!phased_out(&t, boars));
    assert_eq!(waiting(&t), 0, "it neither entered nor mutated");
    assert_eq!(t.g.current(boars), boars);
    assert_eq!(name_of(&t, boars), "Archipelagore");
    assert_eq!(t.pt(boars), (7, 7));
    assert_eq!(t.named_on_battlefield("Archipelagore"), [boars]);
    // The next time it mutates is its second: two creatures are tapped.
    t.advance_to(P0, Step::PrecombatMain);
    cast_mutating(&mut t, P0, "Archipelagore", "CCCCCU", boars);
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.answer_targets(P0, &[o(bears[0]), o(bears[1])]);
    t.resolve_all();
    assert!(bears.iter().all(|b| tapped(&t, *b)));
}

#[test]
fn a_looter_under_boneyard_lurker_isnt_named_dragonborn_looter() {
    cr!("731.2a", "702.140e", "602.5");
    rulesguru!(2008);
    for on_top in [true, false] {
        let mut t = game(&["Voidstone Gargoyle", "Dragonborn Looter", "Boneyard Lurker"]);
        let name = Answer::Text("Dragonborn Looter".into());
        t.answer(P1, DecisionKind::Name, name);
        t.enter(P1, "Voidstone Gargoyle");
        let looter = t.battlefield(P0, "Dragonborn Looter");
        t.lands(P0, "Island", 1);
        assert!(!can_activate(&mut t, P0, looter));
        mutate_onto(&mut t, P0, "Boneyard Lurker", "CCBB", looter, on_top);
        assert!(has_text(&mut t, looter, "Draw a card, then discard a card"));
        assert_eq!(can_activate(&mut t, P0, looter), on_top);
    }
}

#[test]
fn clements_mana_pays_for_a_mutating_creature_spell() {
    cr!("106.6", "702.140a");
    rulesguru!(2066);
    let mut t = game(&[
        "Clement, the Worrywort",
        "Huntmaster Liger",
        "Shambling Remains",
        "Banishing Light",
    ]);
    let remains = t.battlefield(P0, "Shambling Remains");
    t.lands(P0, "Plains", 1);
    t.lands(P0, "Wastes", 1);
    let liger = t.hand(P0, "Huntmaster Liger");
    let light = t.hand(P0, "Banishing Light");
    assert!(
        !can_cast(&mut t, P0, liger, MUTATE),
        "two lands aren't enough"
    );
    let clement = t.battlefield(P0, "Clement, the Worrywort");
    assert!(can_cast(&mut t, P0, liger, MUTATE));
    assert!(t.cast(P0, light).try_go().is_err(), "no creature spell");
    assert!(t.in_hand(P0, "Banishing Light"));
    assert!(!tapped(&t, clement));
    t.cast(P0, liger).method(MUTATE).target(remains).go();
    assert!(tapped(&t, clement));
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.resolve_all();
    assert_eq!(name_of(&t, remains), "Huntmaster Liger");
    assert!(has(&mut t, remains, KeywordKind::Unearth));
}

#[test]
fn a_copy_of_a_mutated_creature_hasnt_mutated() {
    cr!("702.140d", "707.2", "731.2a", "702.140e");
    rulesguru!(2081);
    let mut t = game(&[
        "Grizzled Outrider",
        "Pouncing Shoreshark",
        "Undercover Operative",
    ]);
    let outrider = t.battlefield(P0, "Grizzled Outrider");
    mutate_onto(&mut t, P0, "Pouncing Shoreshark", "CCCU", outrider, true);
    // A creature the Shoreshark's trigger could return.
    let bear = t.battlefield(P1, "Golden Bear");
    let operative = t.hand(P0, "Undercover Operative");
    cast_for(&mut t, P0, operative, "UUCC", &[]);
    t.answer_choose(P0, &[o(outrider)]);
    t.resolve();
    assert_eq!(name_of(&t, operative), "Pouncing Shoreshark");
    assert!(has_text(&mut t, operative, "mutates"));
    assert_eq!(t.pt(operative), (4, 3));
    assert_eq!(t.counters(operative, "shield"), 1);
    assert_eq!(waiting(&t), 0);
    assert!(t.on_battlefield(bear));
}

#[test]
fn lore_drakkis_under_a_crewed_rambler_leaves_a_noncreature_vehicle_with_both_abilities() {
    cr!("702.140e", "731.2a", "731.2c", "702.122a");
    rulesguru!(4502);
    let mut t = game(&["Broadcast Rambler", "Lore Drakkis"]);
    let rambler = t.battlefield(P0, "Broadcast Rambler");
    let bear = t.battlefield(P0, "Golden Bear");
    assert!(crew(&mut t, P0, rambler, &[bear]));
    t.resolve_all();
    assert_eq!(types(&mut t, rambler), "Artifact Creature — Vehicle");
    mutate_onto(&mut t, P0, "Lore Drakkis", "UR", rambler, false);
    assert_eq!(types(&mut t, rambler), "Artifact Creature — Vehicle");
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(types(&mut t, rambler), "Artifact — Vehicle");
    assert_eq!(name_of(&t, rambler), "Broadcast Rambler");
    assert!(has(&mut t, rambler, KeywordKind::Crew));
    assert!(has(&mut t, rambler, KeywordKind::Mutate));
    assert!(has_text(&mut t, rambler, "enters, create"));
    assert!(has_text(&mut t, rambler, "mutates"));
    assert!(t.named_on_battlefield("Lore Drakkis").is_empty());
}

#[test]
fn gemrazer_over_an_animated_inkmoth_nexus() {
    cr!("731.2a", "731.2c", "205.1b", "702.140e", "613.1d");
    interp!("typed-artifact-creature-replaces-creature-types-though-still-a-land");
    rulesguru!(7715);
    let mut t = game(&["Inkmoth Nexus", "Gemrazer"]);
    let nexus = t.battlefield(P0, "Inkmoth Nexus");
    add_mana(&mut t, P0, "C");
    activate_containing(&mut t, P0, nexus, "becomes a 1/1").unwrap();
    t.resolve_all();
    mutate_onto(&mut t, P0, "Gemrazer", "CGG", nexus, true);
    assert_eq!(name_of(&t, nexus), "Gemrazer");
    assert_eq!(colors(&mut t, nexus), "G");
    // The land's effect still applies, to what it is now: a Gemrazer, not a land.
    let now = types(&mut t, nexus);
    assert_eq!(now, "Artifact Creature — Blinkmoth Phyrexian");
    assert_eq!(t.pt(nexus), (1, 1));
    for k in [
        KeywordKind::Flying,
        KeywordKind::Infect,
        KeywordKind::Reach,
        KeywordKind::Trample,
    ] {
        assert!(has(&mut t, nexus, k), "{k:?}");
    }
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(types(&mut t, nexus), "Creature — Beast");
    assert_eq!(t.pt(nexus), (4, 4));
    assert!(!has(&mut t, nexus, KeywordKind::Infect));
    assert!(has(&mut t, nexus, KeywordKind::Reach));
    assert_eq!(taps_for(&mut t, nexus), "C");
    assert!(has_text(&mut t, nexus, "becomes a 1/1"));
}

#[test]
fn an_animated_factory_loses_the_creature_types_it_had() {
    cr!("205.1b");
    interp!("typed-artifact-creature-replaces-creature-types-though-still-a-land");
    // Hydroform: "Target land becomes a 3/3 Elemental creature with flying until end of
    // turn. It's still a land." It keeps the types the land had; the Factory's doesn't.
    let mut t = game(&["Mishra's Factory", "Hydroform"]);
    let factory = t.battlefield(P0, "Mishra's Factory");
    let animate = |t: &mut TestGame| {
        add_mana(t, P0, "C");
        activate_containing(t, P0, factory, "becomes a 2/2").unwrap();
        t.resolve_all();
    };
    animate(&mut t);
    respond(&mut t, P0, "Hydroform", "GU", &[o(factory)]);
    let both = "Artifact Creature Land — Assembly-Worker Elemental";
    assert_eq!(types(&mut t, factory), both);
    animate(&mut t);
    let worker = "Artifact Creature Land — Assembly-Worker";
    assert_eq!(types(&mut t, factory), worker);
}

#[test]
fn a_dinosaur_artifact_creature_in_addition_to_its_other_types_keeps_its_creature_types() {
    cr!("205.1b");
    interp!("typed-artifact-creature-replaces-creature-types-though-still-a-land");
    // Relic's Roar: "Until end of turn, target artifact or creature becomes a Dinosaur artifact
    // creature with base power and toughness 4/3 in addition to its other types." The words say
    // that the other types stay, which the Factory's "It's still a land." says only of its own.
    let mut t = game(&["Mishra's Factory", "Relic's Roar"]);
    let factory = t.battlefield(P0, "Mishra's Factory");
    let animate = |t: &mut TestGame| {
        add_mana(t, P0, "C");
        activate_containing(t, P0, factory, "becomes a 2/2").unwrap();
        t.resolve_all();
    };
    animate(&mut t);
    respond(&mut t, P0, "Relic's Roar", "U", &[o(factory)]);
    let both = "Artifact Creature Land — Assembly-Worker Dinosaur";
    assert_eq!(types(&mut t, factory), both);
    assert_eq!(t.pt(factory), (4, 3));
    animate(&mut t);
    let worker = "Artifact Creature Land — Assembly-Worker";
    assert_eq!(types(&mut t, factory), worker);
    assert_eq!(t.pt(factory), (2, 2));
}

#[test]
fn stalking_stones_lose_the_creature_types_they_had_but_not_to_a_groundbreaker() {
    cr!("205.1b");
    interp!("typed-artifact-creature-replaces-creature-types-though-still-a-land");
    // Crusher Zendikon: "Enchanted land is a 4/2 red Beast creature with trample. It's still a
    // land."
    let mut t = game(&[
        "Stalking Stones",
        "Reliquary Tower",
        "Crusher Zendikon",
        "Wind Zendikon",
        "Mishra's Groundbreaker",
    ]);
    let stones = t.battlefield(P0, "Stalking Stones");
    let tower = t.battlefield(P0, "Reliquary Tower");
    for land in [stones, tower] {
        attach_new(&mut t, P0, "Crusher Zendikon", land);
        assert_eq!(types(&mut t, land), "Creature Land — Beast");
    }
    // "{6}: This land becomes a 3/3 Elemental artifact creature that's still a land."
    add_mana(&mut t, P0, "CCCCCC");
    activate_containing(&mut t, P0, stones, "becomes a 3/3").unwrap();
    t.resolve_all();
    assert_eq!(types(&mut t, stones), "Artifact Creature Land — Elemental");
    // Wind Zendikon: "Enchanted land is a 2/2 blue Elemental creature with flying. It's still a
    // land." A creature, no artifact creature: the land keeps what it had.
    attach_new(&mut t, P0, "Wind Zendikon", tower);
    assert_eq!(types(&mut t, tower), "Creature Land — Beast Elemental");
    // "Target land becomes a 3/3 artifact creature that's still a land." No creature type.
    let breaker = t.battlefield(P0, "Mishra's Groundbreaker");
    activate_containing_at(&mut t, P0, breaker, "becomes a 3/3", &[o(tower)]).unwrap();
    t.resolve_all();
    let both = "Artifact Creature Land — Beast Elemental";
    assert_eq!(types(&mut t, tower), both);
    assert_eq!((t.pt(stones), t.pt(tower)), ((3, 3), (3, 3)));
}

#[test]
fn a_face_down_component_gives_a_face_up_permanent_what_it_has_face_down() {
    cr!("731.2e", "702.140e", "708.2", "702.168a");
    interp!("a-disguised-or-cloaked-component-gives-ward");
    // Cast for its disguise cost, Dog Walker is a face-down 2/2 with ward {2}.
    let mut t = game(&["Dog Walker", "Gemrazer"]);
    let card = t.hand(P0, "Dog Walker");
    t.lands(P0, "Wastes", 3);
    let disguise = CastMethod::FaceDown(KeywordKind::Disguise);
    let spell = t.cast(P0, card).method(disguise).go();
    t.resolve_all();
    let walker = t.g.current(spell);
    assert!(t.obj_now(walker).face_down);
    assert!(has(&mut t, walker, KeywordKind::Ward));
    mutate_onto(&mut t, P0, "Gemrazer", "CGG", walker, true);
    assert!(!t.obj_now(walker).face_down);
    assert!(has(&mut t, walker, KeywordKind::Ward));
    assert!(!has(&mut t, walker, KeywordKind::Vigilance));
    assert!(!has(&mut t, walker, KeywordKind::Disguise));
}

#[test]
fn ascendant_spirits_ability_resolving_while_its_phased_out_doesnt_change_it() {
    cr!("702.26e", "702.26d");
    rulesguru!(5162);
    let mut t = game(&["Ascendant Spirit", "Slip Out the Back"]);
    let spirit = t.battlefield(P0, "Ascendant Spirit");
    t.lands(P0, "Snow-Covered Island", 2);
    activate_containing(&mut t, P0, spirit, "base power and toughness 2/3").unwrap();
    respond(&mut t, P0, "Slip Out the Back", "U", &[o(spirit)]);
    assert!(phased_out(&t, spirit));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_out(&t, spirit));
    assert_eq!(types(&mut t, spirit), "Creature — Spirit");
    assert_eq!(t.pt(spirit), (2, 2));
}

#[test]
fn rakdos_keyrune_stays_unpaired_once_it_stopped_being_a_creature() {
    cr!("702.95e");
    rulesguru!(5639);
    let mut t = game(&["Stonewright", "Rakdos Keyrune"]);
    let keyrune = t.battlefield(P0, "Rakdos Keyrune");
    let animate = |t: &mut TestGame| {
        add_mana(t, P0, "BR");
        activate_containing(t, P0, keyrune, "becomes a 3/1").unwrap();
        t.resolve_all();
    };
    animate(&mut t);
    let wright = t.enter(P0, "Stonewright");
    t.settle();
    t.answer_choose(P0, &[o(keyrune)]);
    t.resolve_all();
    assert_eq!(partner(&t.g, wright), Some(keyrune));
    assert!(has_text(&mut t, keyrune, "gets +1/+0"));
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.obj_now(keyrune).is(CardType::Creature));
    assert_eq!(partner(&t.g, wright), None);
    t.advance_to(P0, Step::PrecombatMain);
    animate(&mut t);
    assert_eq!(partner(&t.g, wright), None);
    assert!(!has_text(&mut t, keyrune, "gets +1/+0"));
}

#[test]
fn a_land_phased_out_as_a_creature_phases_in_with_the_phased_out_creatures() {
    cr!("702.26b", "702.26e", "702.26f", "611.2c");
    interp!("effects-go-on-applying-to-a-phased-out-permanent");
    rulesguru!(5954);
    // A Snow-Covered Plains, a creature or not, has no phasing: Time and Tide leaves it.
    let mut t = game(&[
        "Hydroform",
        "Snow-Covered Plains",
        "Teferi's Isle",
        "Time and Tide",
    ]);
    let plains = t.battlefield(P0, "Snow-Covered Plains");
    let isle = t.battlefield(P0, "Teferi's Isle");
    let other = t.battlefield(P1, "Teferi's Isle");
    respond(&mut t, P0, "Hydroform", "GU", &[o(plains)]);
    respond(&mut t, P0, "Hydroform", "GU", &[o(isle)]);
    respond(&mut t, P0, "Time and Tide", "UU", &[]);
    assert!(!phased_out(&t, plains));
    assert!(!phased_out(&t, other), "no creature");
    assert!(phased_out(&t, isle));
    // Hydroform still applies to the phased-out Isle, so it's a phased-out creature.
    // (RulesGuru has it phased out for the turn, as no effect could apply to it.)
    respond(&mut t, P0, "Time and Tide", "UU", &[]);
    assert!(!phased_out(&t, isle));
    assert_eq!(types(&mut t, isle), "Creature Land — Elemental");
    assert_eq!(t.pt(isle), (3, 3));
    assert!(has(&mut t, isle, KeywordKind::Flying));
    // Phased out in the turn before, it's only a land now and isn't phased in.
    respond(&mut t, P0, "Time and Tide", "UU", &[]);
    assert!(phased_out(&t, isle));
    t.advance_to(P1, Step::Upkeep);
    respond(&mut t, P1, "Time and Tide", "UU", &[]);
    assert!(phased_out(&t, isle));
}

#[test]
fn what_a_static_ability_makes_a_creature_isnt_one_while_its_phased_out() {
    cr!("702.26b", "611.3a", "702.26f", "611.2c");
    interp!("effects-go-on-applying-to-a-phased-out-permanent");
    // March of the Machines: "Each noncreature artifact is an artifact creature with power and
    // toughness each equal to its mana value. ..." Karn: "{1}: Target noncreature artifact
    // becomes an artifact creature with power and toughness each equal to its mana value until
    // end of turn." Only Karn's effect goes on applying to the Stone.
    for march in [true, false] {
        let mut t = game(&[
            "March of the Machines",
            "Karn, Silver Golem",
            "Mind Stone",
            "Reality Ripple",
            "Time and Tide",
        ]);
        let stone = t.battlefield(P1, "Mind Stone");
        if march {
            t.battlefield(P0, "March of the Machines");
        } else {
            let karn = t.battlefield(P0, "Karn, Silver Golem");
            add_mana(&mut t, P0, "C");
            let needle = "becomes an artifact creature";
            activate_containing_at(&mut t, P0, karn, needle, &[o(stone)]).unwrap();
            t.resolve_all();
        }
        assert_eq!(types(&mut t, stone), "Artifact Creature");
        assert_eq!(t.pt(stone), (2, 2));
        respond(&mut t, P0, "Reality Ripple", "UC", &[o(stone)]);
        assert!(phased_out(&t, stone));
        respond(&mut t, P0, "Time and Tide", "UU", &[]);
        assert_eq!(phased_out(&t, stone), march);
        // Phased in during its controller's untap step, March's is a creature again.
        t.advance_to(P1, Step::Upkeep);
        assert!(!phased_out(&t, stone));
        let now = if march {
            "Artifact Creature"
        } else {
            "Artifact"
        };
        assert_eq!(types(&mut t, stone), now);
    }
}

#[test]
fn a_phased_out_wormfang_crab_leaving_the_game_with_its_owner_returns_nothing() {
    cr!("702.26k", "800.4a", "603.6c");
    rulesguru!(1154);
    for out in [true, false] {
        let mut t = game_of(3, &["Wormfang Crab"]);
        let bear = t.battlefield(P0, "Golden Bear");
        // P1's card, under P0's control; the Bear is the only other permanent.
        let card = t.graveyard(P1, "Wormfang Crab");
        let crab = put_onto_battlefield(&mut t, P0, card, false).expect("the Crab");
        t.resolve_all();
        assert_eq!(t.zone(bear), Zone::Exile);
        if out {
            mtg_engine::keyword_impls::phase_out(&mut t.g, vec![crab]);
        }
        assert_eq!(phased_out(&t, crab), out);
        t.g.lose_game(P1);
        t.settle();
        assert!(t.named_on_battlefield("Wormfang Crab").is_empty());
        assert!(!t.on_battlefield(crab));
        // Phased in, it would be a permanent leaving the battlefield.
        assert_eq!(waiting(&t), usize::from(!out));
        t.resolve_all();
        assert_eq!(t.on_battlefield(bear), !out);
    }
}

#[test]
fn a_ledger_shredder_phased_out_in_response_to_its_connive_trigger() {
    cr!("701.50b", "702.26b");
    rulesguru!(6258);
    let mut t = game(&["Ledger Shredder", "Slip Out the Back"]);
    let shredder = t.battlefield(P0, "Ledger Shredder");
    for _ in 0..2 {
        let memnite = t.hand(P0, "Memnite");
        cast_for(&mut t, P0, memnite, "", &[]);
        t.settle();
        if waiting(&t) == 0 {
            t.resolve();
        }
    }
    assert_eq!(waiting(&t), 1);
    stack_library(&mut t, P0, &["Forest"]);
    let discarded = t.hand(P0, "Golden Bear");
    respond(&mut t, P1, "Slip Out the Back", "U", &[o(shredder)]);
    assert!(phased_out(&t, shredder));
    t.answer_choose(P0, &[o(discarded)]);
    t.resolve();
    // It connived: a card was drawn and one discarded.
    assert!(t.in_hand(P0, "Forest"));
    assert_eq!(graveyard_names(&t, P0), ["Golden Bear"]);
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    assert!(!phased_out(&t, shredder));
    assert_eq!(t.counters(shredder, "+1/+1"), 1, "Slip Out the Back's");
    assert_eq!(t.pt(shredder), (2, 4));
}

#[test]
fn tidebinder_counters_sporeweb_weavers_trigger_and_takes_its_abilities() {
    cr!("702.11d", "115.1");
    rulesguru!(7413);
    let mut t = game(&[
        "Sporeweb Weaver",
        "Spelltithe Enforcer",
        "Tishana's Tidebinder",
    ]);
    let weaver = t.battlefield(P0, "Sporeweb Weaver");
    let enforcer = t.battlefield(P1, "Spelltithe Enforcer");
    fight(
        &mut t,
        &[(weaver, Entity::Player(P1))],
        P1,
        &[(enforcer, weaver)],
    );
    t.settle();
    assert_eq!(waiting(&t), 1);
    let trigger = *t.g.stack.last().unwrap();
    let tidebinder = t.hand(P1, "Tishana's Tidebinder");
    cast_for(&mut t, P1, tidebinder, "UCC", &[]);
    let from = t.asked().len();
    t.answer_targets(P1, &[o(trigger)]);
    t.resolve();
    assert_eq!(target_candidates(&t, P1, from), [vec![o(trigger)]]);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(tokens(&t, P0).is_empty());
    assert!(t.on_battlefield(weaver));
    assert_eq!(ability_count(&mut t, weaver), 0);
}
