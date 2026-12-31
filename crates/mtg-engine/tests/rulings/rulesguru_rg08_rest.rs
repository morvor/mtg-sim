//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-08, the twenty
//! fetched last), in our own words: triggers, abilities and resolving (CR 603-608).

use crate::r_p006_common::targets_of;
use crate::r_s01_common::{tokens, triggers_on_stack};
use crate::r_s02_common::{can_activate, can_cast, destroy, target_candidates};
use crate::r_s04_common::{crew, is_creature};
use crate::r_s06_common::{activate_containing, attached_to};
use crate::r_s24_common::{choose_creature_type, pool, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

#[test]
fn carths_plus_one_is_part_of_the_one_loyalty_cost() {
    cr!("606.4", "606.5", "603.2c");
    ruling!(
        "Carth the Lion",
        "If a planeswalker's loyalty ability normally has a cost of [+1], Carth's ability makes it cost [+2] instead."
    );
    rulesguru!(4420);
    let mut t = game(&[
        "Carth the Lion",
        "Bioessence Hydra",
        "Chandra, Legacy of Fire",
    ]);
    t.battlefield(P0, "Carth the Lion");
    let hydra = t.battlefield(P0, "Bioessence Hydra");
    let chandra = t.battlefield(P0, "Chandra, Legacy of Fire");
    let (loyalty, size) = (t.counters(chandra, "loyalty"), t.counters(hydra, "+1/+1"));
    activate_containing(&mut t, P0, chandra, "Add {R}").unwrap();
    t.settle();
    assert_eq!(waiting(&t), 1);
    assert_eq!(t.counters(chandra, "loyalty"), loyalty + 2);
    t.resolve_all();
    assert_eq!(t.counters(hydra, "+1/+1"), size + 2);
}

#[test]
fn necrotic_ooze_activates_grists_loyalty_abilities() {
    cr!("606.3", "606.6", "113.6b");
    ruling!(
        "Grist, the Hunger Tide",
        "Anywhere but on the battlefield, Grist is a Legendary Planeswalker Creature — Grist Insect."
    );
    ruling!(
        "Necrotic Ooze",
        "treat Necrotic Ooze's version of that ability as though it referenced Necrotic Ooze by name instead"
    );
    rulesguru!(4424);
    let mut t = game(&["Necrotic Ooze", "Grist, the Hunger Tide"]);
    let ooze = t.battlefield(P0, "Necrotic Ooze");
    assert_eq!(ability_count(&mut t, ooze), 1);
    t.graveyard(P0, "Grist, the Hunger Tide");
    assert_eq!(ability_count(&mut t, ooze), 4);
    t.library_top(P0, "Gray Ogre");
    // Without loyalty counters only the first can be paid for.
    assert!(activate_containing(&mut t, P0, ooze, "You may sacrifice a creature").is_err());
    activate_containing(&mut t, P0, ooze, "then mill a card").unwrap();
    assert_eq!(t.counters(ooze, "loyalty"), 1);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 1);
    // One loyalty ability of a permanent a turn, and only as a sorcery.
    assert!(!can_activate(&mut t, P0, ooze));
    assert!(activate_containing(&mut t, P0, ooze, "then mill a card").is_err());
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!can_activate(&mut t, P0, ooze));
}

#[test]
fn a_planeswalker_that_became_a_copy_has_had_its_loyalty_ability_this_turn() {
    cr!("606.3", "707.2", "704.5j", "704.5m");
    rulesguru!(4562);
    let mut t = game(&[
        "Gideon, Champion of Justice",
        "Sarkhan the Masterless",
        "Metamorphic Alteration",
    ]);
    let gideon = t.battlefield(P0, "Gideon, Champion of Justice");
    let sarkhan = t.battlefield(P0, "Sarkhan the Masterless");
    activate_containing(&mut t, P0, gideon, "becomes a Human Soldier").unwrap();
    t.resolve_all();
    activate_containing(&mut t, P0, sarkhan, "becomes a 4/4 red Dragon").unwrap();
    t.resolve_all();
    assert!(is_creature(&t, gideon) && is_creature(&t, sarkhan));
    // Two legendary Sarkhans: P0 keeps the one that was Gideon.
    t.answer_choose(P0, &[o(sarkhan)]);
    t.answer_choose(P0, &[o(gideon)]);
    let aura = cast_out(&mut t, P0, "Metamorphic Alteration", "UC", &[o(gideon)]);
    assert_eq!(t.obj_now(gideon).chars.name, "Sarkhan the Masterless");
    assert!(t.on_battlefield(gideon) && !t.on_battlefield(sarkhan));
    assert_eq!(attached_to(&t, aura), Some(o(gideon)));
    assert!(!can_activate(&mut t, P0, gideon));
    for ability in ["becomes a 4/4 red Dragon", "Create a 4/4 red Dragon"] {
        assert!(activate_containing(&mut t, P0, gideon, ability).is_err());
    }
}

#[test]
fn energy_tap_without_its_creature_adds_no_mana() {
    cr!("608.2b");
    rulesguru!(4628);
    for dies in [true, false] {
        let mut t = game(&["Energy Tap", "Guild Thief"]);
        let thief = t.battlefield(P0, "Guild Thief");
        let tap = t.hand(P0, "Energy Tap");
        cast_for(&mut t, P0, tap, "U", &[o(thief)]);
        if dies {
            respond(&mut t, P1, "Shock", "R", &[o(thief)]);
        }
        t.resolve_all();
        assert_eq!(pool(&t, P0, ManaType::C), if dies { 0 } else { 2 });
        assert_eq!(t.zone(tap), Zone::Graveyard(P0));
    }
}

#[test]
fn packs_betrayal_counts_the_changeling_it_took() {
    cr!("608.2c", "702.73a");
    rulesguru!(4665);
    for (creature, scries) in [("Feisty Spikeling", 1), ("Gray Ogre", 0)] {
        let mut t = game(&["Pack's Betrayal", "Feisty Spikeling"]);
        let taken = t.battlefield(P1, creature);
        let from = t.asked().len();
        sorcery(&mut t, P0, "Pack's Betrayal", "RCC", &[o(taken)]);
        assert_eq!(t.obj_now(taken).controller, P0);
        let two = |d: &Decision| matches!(d, Decision::Scry { cards } if cards.len() == 2);
        assert_eq!(asked_of(&t, P0, from, two), scries, "{creature}");
    }
}

#[test]
fn the_ozolith_keeps_a_dead_gideons_loyalty_counters() {
    cr!("603.10a", "603.6c", "122.8");
    ruling!(
        "The Ozolith",
        "you put the same number of each kind of counter the creature had onto The Ozoloith"
    );
    rulesguru!(4809);
    let mut t = game(&["The Ozolith", "Gideon Jura"]);
    let ozolith = t.battlefield(P0, "The Ozolith");
    let ogre = t.battlefield(P0, "Gray Ogre");
    let gideon = t.battlefield(P0, "Gideon Jura");
    let loyalty = t.counters(gideon, "loyalty");
    activate_containing(&mut t, P0, gideon, "becomes a 6/6").unwrap();
    t.resolve_all();
    destroy(&mut t, gideon);
    assert_eq!(t.zone(gideon), Zone::Graveyard(P0));
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(loyalty, 6);
    assert_eq!(t.counters(ozolith, "loyalty"), loyalty);
    // They can go on to a creature like any others.
    t.answer_targets(P0, &[o(ogre)]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.counters(ogre, "loyalty"), loyalty);
    assert_eq!(t.counters(ozolith, "loyalty"), 0);
}

#[test]
fn a_copy_of_unlicensed_hearse_has_exiled_nothing() {
    cr!("607.2a", "607.5", "707.2", "208.2a");
    ruling!(
        "Unlicensed Hearse",
        "If you activated the crew ability of Unlicensed Hearse before exiling any cards with its first ability, its power and toughness will be 0/0."
    );
    rulesguru!(5033);
    let mut t = game(&["Sakashima the Impostor", "Unlicensed Hearse"]);
    let hearse = t.battlefield(P0, "Unlicensed Hearse");
    let ogres = [0, 1].map(|_| t.battlefield(P0, "Gray Ogre"));
    for _ in 0..2 {
        let cards = [0, 1].map(|_| o(t.graveyard(P1, "Forest")));
        fresh(&mut t);
        activate_containing_at(&mut t, P0, hearse, "Exile up to two", &cards).unwrap();
        t.resolve_all();
    }
    assert!(crew(&mut t, P0, hearse, &ogres[..1]));
    t.resolve_all();
    assert_eq!(t.pt(hearse), (4, 4));
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(hearse)]);
    let copy = cast_out(&mut t, P0, "Sakashima the Impostor", "UUCC", &[]);
    assert_eq!(types(&mut t, copy), "Artifact — Vehicle");
    assert!(t.on_battlefield(copy));
    assert_eq!(t.pt(copy), (0, 0));
    // Crewed, it dies as a 0/0.
    assert!(crew(&mut t, P0, copy, &ogres[1..]));
    t.resolve_all();
    assert!(!t.on_battlefield(copy));
}

#[test]
fn soulbond_doesnt_wait_for_answered_prayers_to_become_a_creature() {
    cr!("702.95a", "603.4");
    rulesguru!(5257);
    let mut t = game(&["Answered Prayers", "Diregraf Escort"]);
    let prayers = t.battlefield(P0, "Answered Prayers");
    let escort = t.hand(P0, "Diregraf Escort");
    cast_for(&mut t, P0, escort, "G", &[]);
    t.resolve();
    // Only the Prayers' own ability triggered.
    assert_eq!(waiting(&t), 1);
    assert_eq!(top_source(&t), prayers);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(is_creature(&t, prayers));
    assert_eq!(t.obj_now(escort).paired_with, None);
    assert!(!has(&mut t, escort, KeywordKind::Protection));
}

#[test]
fn a_witch_engine_that_is_a_land_stays_tapped_with_tsabos_web() {
    cr!("605.1a", "605.5a", "502.3");
    ruling!(
        "Tsabo's Web",
        "A mana ability is an ability that (1) isn't a loyalty ability, (2) doesn't target, and (3) could add mana when it resolves."
    );
    rulesguru!(5607);
    // P0's creatures are Saprolings and so Forests: the Engine's own ability targets, and
    // so isn't a mana ability; the Elves have mana abilities only.
    let mut t = game(&["Tsabo's Web", "Witch Engine", "Xenograft", "Life and Limb"]);
    t.battlefield(P1, "Tsabo's Web");
    choose_creature_type(&mut t, P0, "Saproling");
    t.enter(P0, "Xenograft");
    t.battlefield(P0, "Life and Limb");
    let engine = t.battlefield(P0, "Witch Engine");
    let elves = t.battlefield(P0, "Llanowar Elves");
    assert!(types(&mut t, engine).starts_with("Creature Land"));
    assert!(types(&mut t, elves).starts_with("Creature Land"));
    t.set_step(P1, Step::End);
    t.g.tap(engine);
    t.g.tap(elves);
    t.advance_to(P0, Step::Upkeep);
    assert!(tapped(&t, engine));
    assert!(!tapped(&t, elves));
}

#[test]
fn rekindling_phoenixs_token_stays_when_the_card_is_exiled() {
    cr!("608.2b");
    ruling!(
        "Rekindling Phoenix",
        "If that target becomes illegal after the ability has triggered but before it resolves, you also won't sacrifice the Elemental token."
    );
    rulesguru!(5682);
    let mut t = game(&["Rekindling Phoenix", "Surgical Extraction"]);
    let phoenix = t.battlefield(P0, "Rekindling Phoenix");
    destroy(&mut t, phoenix);
    t.resolve_all();
    let elemental = tokens(&t, P0)[0];
    t.set_step(P1, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(waiting(&t), 1);
    t.answer_choose_moved(P1, &[o(t.g.current(phoenix))]);
    let card = t.g.current(phoenix);
    t.answer_choose(P1, &[o(card)]);
    respond(&mut t, P1, "Surgical Extraction", "B", &[o(card)]);
    assert_eq!(t.zone(phoenix), Zone::Exile);
    t.resolve_all();
    assert!(t.on_battlefield(elemental));
    assert!(t.named_on_battlefield("Rekindling Phoenix").is_empty());
}

#[test]
fn stern_scolding_sees_tarmogoyfs_power_on_the_stack() {
    cr!("604.3", "113.6a", "208.2a", "608.2n");
    ruling!(
        "Tarmogoyf",
        "The ability that defines Tarmogoyf's power and toughness works in all zones, not just the battlefield."
    );
    rulesguru!(5727, 7071);
    // 3/4 with a land, a sorcery and a creature card in the graveyard; 2/3 without the
    // creature, and Stern Scolding isn't in the graveyard before it has countered.
    for (cards, legal) in [
        (&["Forest", "Divination", "Gray Ogre"][..], false),
        (&["Forest", "Divination"], true),
    ] {
        let mut t = game(&["Tarmogoyf", "Stern Scolding"]);
        for c in cards {
            t.graveyard(P0, c);
        }
        let goyf = t.hand(P0, "Tarmogoyf");
        let spell = cast_for(&mut t, P0, goyf, "GC", &[]);
        let scolding = t.hand(P1, "Stern Scolding");
        add_mana(&mut t, P1, "U");
        assert_eq!(can_cast(&mut t, P1, scolding, CastMethod::Normal), legal);
        if legal {
            t.cast(P1, scolding).target(spell).go();
        }
        t.resolve_all();
        assert_eq!(t.on_battlefield(goyf), !legal);
        assert_eq!(t.in_graveyard(P0, "Tarmogoyf"), legal);
    }
}

#[test]
fn dictate_of_kruphix_can_draw_before_the_miracle_is_cast() {
    cr!("702.94a", "504.1", "603.3b");
    ruling!(
        "Devastation Tide",
        "You cast the card with miracle during the resolution of the triggered ability."
    );
    rulesguru!(6451);
    let mut firsts = Vec::new();
    for by in [[0, 1], [1, 0]] {
        let mut t = game(&["Dictate of Kruphix", "Devastation Tide"]);
        t.set_step(P1, Step::End);
        t.battlefield(P0, "Dictate of Kruphix");
        let ogre = t.library_top(P0, "Gray Ogre");
        let tide = t.library_top(P0, "Devastation Tide");
        t.advance_to(P0, Step::Upkeep);
        t.answer_yes(P0, true);
        order(&mut t, P0, &by);
        t.advance_to(P0, Step::Draw);
        t.settle();
        assert_eq!(waiting(&t), 2);
        assert_eq!(t.hand_size(P0), 1, "only the Tide so far");
        let miracle_first = top_source(&t) == t.g.current(tide);
        firsts.push(miracle_first);
        if miracle_first {
            continue;
        }
        t.resolve();
        assert_eq!(t.zone(ogre), Zone::Hand(P0));
        assert_eq!(triggers_on_stack(&t, "Miracle"), 1);
        add_mana(&mut t, P0, "UC");
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.zone(tide), Zone::Stack);
        t.resolve_all();
        assert!(t.in_hand(P0, "Dictate of Kruphix"));
    }
    firsts.sort();
    assert_eq!(firsts, [false, true], "P0 orders the two triggers");
}

#[test]
fn thespians_stage_doesnt_copy_dark_depths_destroyed_in_response() {
    cr!("608.2b");
    rulesguru!(6532);
    let mut t = game(&["Thespian's Stage", "Dark Depths", "Fulminator Mage"]);
    let stage = t.battlefield(P0, "Thespian's Stage");
    let depths = t.enter(P0, "Dark Depths");
    let mage = t.battlefield(P1, "Fulminator Mage");
    add_mana(&mut t, P0, "CC");
    activate_containing_at(&mut t, P0, stage, "becomes a copy", &[o(depths)]).unwrap();
    t.activate(P1, mage, 0, &[o(depths)]).unwrap();
    t.resolve_all();
    assert_eq!(t.zone(depths), Zone::Graveyard(P0));
    assert_eq!(t.obj_now(stage).chars.name, "Thespian's Stage");
    assert!(t.on_battlefield(stage));
    assert!(tokens(&t, P0).is_empty());
}

#[test]
fn the_wandering_emperor_gains_no_life_for_a_sacrificed_target() {
    cr!("608.2b");
    rulesguru!(6548);
    for sacrificed in [true, false] {
        let mut t = game(&["The Wandering Emperor", "Bloodthrone Vampire"]);
        let emperor = t.battlefield(P0, "The Wandering Emperor");
        let vampire = t.battlefield(P1, "Bloodthrone Vampire");
        t.g.tap(vampire);
        let at = [o(vampire)];
        activate_containing_at(&mut t, P0, emperor, "Exile target tapped", &at).unwrap();
        if sacrificed {
            t.answer_choose(P1, &at);
            t.activate(P1, vampire, 0, &[]).unwrap();
        }
        t.resolve_all();
        assert_eq!(t.life(P0), if sacrificed { 20 } else { 22 });
        let zone = match sacrificed {
            true => Zone::Graveyard(P1),
            false => Zone::Exile,
        };
        assert_eq!(t.zone(vampire), zone);
    }
}

#[test]
fn shaman_of_the_pack_counts_the_warmasters_token_if_it_comes_first() {
    cr!("603.3b", "608.2h");
    ruling!(
        "Shaman of the Pack",
        "Count the number of Elves you control as Shaman of the Pack’s ability resolves"
    );
    rulesguru!(6731);
    let mut lost = Vec::new();
    for by in [[0, 1], [1, 0]] {
        let mut t = game(&["Elvish Warmaster", "Shaman of the Pack"]);
        t.battlefield(P0, "Elvish Warmaster");
        order(&mut t, P0, &by);
        cast_out(&mut t, P0, "Shaman of the Pack", "BGC", &[]);
        assert_eq!(tokens(&t, P0).len(), 1);
        lost.push(20 - t.life(P1));
    }
    lost.sort();
    assert_eq!(lost, [2, 3]);
}

#[test]
fn a_demonstrated_copy_may_keep_a_target_that_is_illegal_for_it() {
    cr!("702.144a", "707.10c", "608.2b");
    rulesguru!(6752);
    let mut t = game(&["Replication Technique", "Patron of the Valiant"]);
    let patron = t.battlefield(P0, "Patron of the Valiant");
    t.battlefield(P1, "Gray Ogre");
    let technique = t.hand(P0, "Replication Technique");
    cast_for(&mut t, P0, technique, "UCCCC", &[o(patron)]);
    // P0 copies it, and nobody chooses a new target.
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.answer_yes(P1, false);
    t.resolve();
    let theirs = *t.g.stack.last().unwrap();
    assert_eq!(t.g.obj(theirs).kind, ObjKind::SpellCopy);
    assert_eq!(t.g.obj(theirs).controller, P1);
    assert_eq!(targets_of(&t, theirs), vec![o(patron)]);
    assert_eq!(t.stack_len(), 3);
    t.resolve();
    assert!(tokens(&t, P1).is_empty());
    assert!(tokens(&t, P0).is_empty());
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 2);
}

#[test]
fn delver_and_mishras_bauble_in_either_order() {
    cr!("603.3b", "603.7e");
    rulesguru!(6782);
    let delver_name = "Delver of Secrets // Insectile Aberration";
    let mut transformed = Vec::new();
    for by in [[0, 1], [1, 0]] {
        let mut t = game(&[delver_name, "Mishra's Bauble"]);
        let delver = t.battlefield(P0, delver_name);
        let bauble = t.battlefield(P0, "Mishra's Bauble");
        t.library_top(P0, "Gray Ogre");
        t.library_top(P0, "Shock");
        t.set_step(P1, Step::End);
        t.activate(P0, bauble, 0, &[Entity::Player(P1)]).unwrap();
        t.resolve_all();
        order(&mut t, P0, &by);
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(waiting(&t), 2);
        t.resolve_all();
        assert!(t.in_hand(P0, "Shock"));
        // Drawn first, the Shock isn't there for the Delver, which sees the Ogre.
        transformed.push(t.obj_now(delver).chars.name == "Insectile Aberration");
    }
    transformed.sort();
    assert_eq!(transformed, [false, true]);
}

#[test]
fn clash_of_titans_needs_two_different_creatures() {
    cr!("601.2c", "115.3");
    rulesguru!(7400);
    let mut t = game(&["Clash of Titans", "Aven Skirmisher"]);
    let bird = t.battlefield(P1, "Aven Skirmisher");
    let clash = t.hand(P0, "Clash of Titans");
    add_mana(&mut t, P0, "RRCCC");
    assert!(!can_cast(&mut t, P0, clash, CastMethod::Normal));
    let ogre = t.battlefield(P1, "Gray Ogre");
    let giant = t.battlefield(P1, "Hill Giant");
    let from = t.asked().len();
    t.cast(P0, clash).target(bird).target(ogre).go();
    let offered = target_candidates(&t, P0, from);
    assert_eq!(offered[0], vec![o(bird), o(ogre), o(giant)]);
    assert_eq!(offered[1], vec![o(ogre), o(giant)]);
}

#[test]
fn lions_eye_diamond_leaves_no_time_to_exile_the_card_it_pays_for() {
    cr!("605.3b", "117.1a", "117.3c");
    ruling!(
        "Lion's Eye Diamond",
        "The ability is a mana ability, so it is activated and resolves as a mana ability"
    );
    rulesguru!(7701);
    let mut t = game(&["Traitor's Clutch", "Lion's Eye Diamond"]);
    let clutch = t.graveyard(P0, "Traitor's Clutch");
    let diamond = t.battlefield(P0, "Lion's Eye Diamond");
    let ogre = t.battlefield(P0, "Gray Ogre");
    t.hand(P1, "Surgical Extraction");
    add_mana(&mut t, P1, "B");
    let flashback = CastMethod::Keyword(KeywordKind::Flashback);
    assert!(!can_cast(&mut t, P0, clutch, flashback.clone()));
    let from = t.asked().len();
    t.g.turn.priority = Some(P0);
    // Black: the third of the five colors.
    t.answer(
        P0,
        DecisionKind::Option,
        mtg_engine::decision::Answer::Index(2),
    );
    activate_containing(&mut t, P0, diamond, "Add three mana").unwrap();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.turn.priority, Some(P0));
    assert_eq!(pool(&t, P0, ManaType::B), 3);
    t.cast(P0, clutch).method(flashback).target(ogre).go();
    assert_eq!(t.zone(clutch), Zone::Stack);
    assert_eq!(asked_of(&t, P1, from, |_| true), 0);
}
