//! Situations of RulesGuru's questions of batch rg-10 (docs/rulesguru/README.md), in our own
//! words: continuous effects on lands and types, their layers, timestamps and dependencies.

use crate::r_p073_common::can_target_with;
use crate::r_residue_counters_common::*;
use crate::r_s05_common::{colors, tokens_with_subtype};
use crate::r_s06_common::activate_containing;
use crate::r_s24_common::{choose_creature_type, pool};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color, ColorSet};
use mtg_engine::*;

const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];

fn game() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The basic land types the permanent has.
fn basic_types(t: &mut TestGame, id: ObjectId) -> Vec<&'static str> {
    t.g.recompute();
    BASICS
        .into_iter()
        .filter(|b| t.obj_now(id).chars.has_subtype(b))
        .collect()
}

#[test]
fn blood_moon_is_applied_before_life_and_limb_while_there_is_no_saproling() {
    cr!("613.8a", "613.8b", "305.7");
    rulesguru!(126, 127);
    supported("Life and Limb");
    supported("Blood Moon");
    // Blood Moon would take the Forest type from the nonbasic Forest, so Life and Limb depends
    // on it. Without a Saproling Blood Moon doesn't depend on Life and Limb: it's applied first
    // whichever is older, and the land is a Mountain and no creature.
    for (first, second, land) in [
        ("Life and Limb", "Blood Moon", "Sapseep Forest"),
        ("Blood Moon", "Life and Limb", "Tropical Island"),
    ] {
        let mut t = game();
        t.battlefield(P0, first);
        t.battlefield(P0, second);
        let land = t.battlefield(P0, land);
        assert_eq!(basic_types(&mut t, land), ["Mountain"], "{first} first");
        assert!(!t.obj_now(land).is_creature(), "{first} first");
    }
}

#[test]
fn a_saproling_becomes_a_forest_land_before_blood_moon_makes_it_a_mountain() {
    cr!("613.8a", "613.8b", "305.7");
    rulesguru!(128, 129);
    // The Saproling is a land only once Life and Limb is applied, so Blood Moon depends on Life
    // and Limb; Blood Moon alone changes nothing Life and Limb applies to. No loop, unlike with
    // a nonbasic Forest beside it (Nathan Long, NetRep, https://apps.magicjudges.org/forum/topic/11405/).
    for order in [
        ["Blood Moon", "Life and Limb"],
        ["Life and Limb", "Blood Moon"],
    ] {
        let mut t = game();
        for name in order {
            t.battlefield(P0, name);
        }
        cast_new(&mut t, P0, "Sprout", &[]);
        t.resolve_all();
        let saps: Vec<ObjectId> = tokens_with_subtype(&t, P0, "Saproling");
        assert_eq!(saps.len(), 1);
        let sap = saps[0];
        assert_eq!(basic_types(&mut t, sap), ["Mountain"], "{order:?}");
        assert!(t.obj_now(sap).is_creature() && t.obj_now(sap).chars.is_land());
        assert_eq!(t.pt(sap), (1, 1));
        assert_eq!(colors(&t, sap), ColorSet::single(Color::Green));
        // The Mountain's own ability is the only one it has.
        t.g.objects[sap.0 as usize].summoning_sick = false;
        t.activate(P0, sap, 0, &[]).unwrap();
        assert_eq!(pool(&t, P0, ManaType::R), 1, "{order:?}");
        assert_eq!(pool(&t, P0, ManaType::G), 0, "{order:?}");
    }
}

#[test]
fn dralnus_crusade_waits_for_the_conspiracy_that_makes_goblins() {
    cr!("613.8a", "613.8b", "205.1a");
    rulesguru!(365);
    supported("Dralnu's Crusade");
    let mut t = game();
    t.battlefield(P0, "Dralnu's Crusade");
    let devils = t.battlefield(P0, "Riot Devils");
    choose_creature_type(&mut t, P0, "Goblin");
    cast_new(&mut t, P0, "Conspiracy", &[]);
    t.resolve_all();
    let o = t.obj_now(devils);
    assert!(o.chars.has_subtype("Goblin") && o.chars.has_subtype("Zombie"));
    assert!(!o.chars.has_subtype("Devil"));
    assert_eq!(colors(&t, devils), ColorSet::single(Color::Black));
    // 2/3 and +1/+1.
    assert_eq!(t.pt(devils), (3, 4));
}

#[test]
fn an_artifact_titanias_song_animates_isnt_equipment_for_bludgeon_brawl() {
    cr!("613.8a", "613.8b", "613.1f", "613.4b");
    rulesguru!(783);
    supported("Bludgeon Brawl");
    // Bludgeon Brawl, the older, applies to noncreature artifacts, so it depends on Titania's
    // Song, which leaves it none.
    let mut t = game();
    t.battlefield(P0, "Bludgeon Brawl");
    let glass = t.battlefield(P0, "Scrying Glass");
    t.g.recompute();
    assert!(t.obj_now(glass).chars.has_subtype("Equipment"));
    cast_new(&mut t, P0, "Titania's Song", &[]);
    t.resolve_all();
    let o = t.obj_now(glass);
    assert!(o.is(CardType::Artifact) && o.is_creature());
    assert!(!o.chars.has_subtype("Equipment"));
    assert!(o.chars.abilities.is_empty(), "{:?}", o.chars.abilities);
    assert_eq!(t.pt(glass), (2, 2));
}

#[test]
fn conspiracy_waits_only_until_the_swamp_is_a_creature() {
    cr!("613.8a", "613.8b", "613.8c", "205.1b", "613.7");
    rulesguru!(813);
    supported("Kormus Bell");
    supported("Wind Zendikon");
    // Conspiracy (what's a creature) depends on Kormus Bell and Wind Zendikon, Kormus Bell
    // (what's a Swamp) on Urborg. Once Urborg and then the Bell are applied, the land is a
    // creature whether or not the Zendikon is: Conspiracy depends on nothing any more and is
    // older than the Zendikon. That one is last, and "It's still a land" keeps the types the
    // land had, so it's a Ferret Elemental.
    let mut t = game();
    choose_creature_type(&mut t, P0, "Ferret");
    t.enter(P0, "Conspiracy");
    t.battlefield(P0, "Kormus Bell");
    let urborg = t.battlefield(P0, "Urborg, Tomb of Yawgmoth");
    cast_new(&mut t, P0, "Wind Zendikon", &[obj(urborg)]);
    t.resolve_all();
    let o = t.obj_now(urborg);
    assert!(o.is_creature() && o.chars.is_land());
    assert!(o.chars.has_subtype("Ferret") && o.chars.has_subtype("Elemental"));
    assert!(o.chars.has_subtype("Swamp"));
    assert!(o.has_keyword(KeywordKind::Flying));
    assert_eq!(t.pt(urborg), (2, 2));
    assert_eq!(colors(&t, urborg), ColorSet::single(Color::Blue));
}

#[test]
fn blood_moon_and_prismatic_omen_apply_in_timestamp_order() {
    cr!("613.7", "613.8a", "305.7");
    rulesguru!(814, 815);
    supported("Prismatic Omen");
    // Neither changes what the other applies to or does.
    let mut t = game();
    let campus = t.battlefield(P0, "Lorehold Campus");
    t.battlefield(P0, "Prismatic Omen");
    assert_eq!(basic_types(&mut t, campus), BASICS);
    t.set_step(P1, Step::PrecombatMain);
    cast_new(&mut t, P1, "Blood Moon", &[]);
    t.resolve_all();
    assert_eq!(basic_types(&mut t, campus), ["Mountain"]);

    let mut t = game();
    let gate = t.battlefield(P0, "The Black Gate");
    t.battlefield(P0, "Blood Moon");
    assert_eq!(basic_types(&mut t, gate), ["Mountain"]);
    assert!(!t.obj_now(gate).chars.has_subtype("Gate"));
    cast_new(&mut t, P0, "Prismatic Omen", &[]);
    t.resolve_all();
    assert_eq!(basic_types(&mut t, gate), BASICS);
    assert!(!t.obj_now(gate).chars.has_subtype("Gate"));
}

#[test]
fn protection_an_untapped_pristine_angel_has_is_older_than_its_loss() {
    cr!("613.7a", "613.7b", "613.1f", "702.16b", "702.16h");
    rulesguru!(625, 1286);
    supported("Pristine Angel");
    supported("Cephalid Snitch");
    // "As long as this creature is untapped, it has protection ..." has the Angel's timestamp,
    // whenever it starts to apply; the loss of protection from black, one of the abilities
    // "protection from each color" stands for, is later.
    for snitched in [true, false] {
        let mut t = game();
        let angel = t.battlefield(P0, "Pristine Angel");
        t.g.tap(angel);
        if snitched {
            let snitch = t.battlefield(P1, "Cephalid Snitch");
            t.activate(P1, snitch, 0, &[obj(angel)]).unwrap();
            t.resolve_all();
        }
        t.answer_yes(P0, true);
        cast_new(&mut t, P0, "Divination", &[]);
        t.resolve_all();
        assert!(!t.obj_now(angel).tapped);
        // A red, a white and a blue spell still can't target it; now a black one can.
        for (name, ok) in [
            ("Bilbo's Deadly Slice", snitched),
            ("Lightning Bolt", false),
            ("Swords to Plowshares", false),
            ("Unsummon", false),
        ] {
            assert_eq!(can_target_with(&mut t, P1, name, obj(angel)), ok, "{name}");
        }
        if snitched {
            cast_new(&mut t, P1, "Bilbo's Deadly Slice", &[obj(angel)]);
        }
        t.clear_answers();
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Pristine Angel"), snitched);
    }
}

#[test]
fn a_vehicle_made_an_enchantment_is_an_artifact_creature_once_crewed_again() {
    cr!("613.7b", "205.1b", "702.122a", "301.7b");
    rulesguru!(4854);
    interp!("subtypes-removed-with-a-card-type-stay-removed-once-it-returns");
    ruling!(
        "One with the Stars",
        "The enchanted permanent loses any subtypes associated with the card types it lost."
    );
    supported("Dodgy Jalopy");
    supported("One with the Stars");
    // Crewed once, the Jalopy is a creature One with the Stars can enchant; its crew ability,
    // activated again before that, resolves later, so its effect is the last one.
    let mut t = game();
    let jalopy = t.battlefield(P0, "Dodgy Jalopy");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let giant = t.battlefield(P0, "Hill Giant");
    t.battlefield(P1, "Vedalken Orrery");
    t.answer_choose(P0, &[obj(wurm)]);
    activate_containing(&mut t, P0, jalopy, "").expect("crew");
    t.resolve_all();
    t.answer_choose(P0, &[obj(giant)]);
    activate_containing(&mut t, P0, jalopy, "").expect("crew again");
    cast_new(&mut t, P1, "One with the Stars", &[obj(jalopy)]);
    t.resolve();
    let o = t.obj_now(jalopy);
    assert!(o.is(CardType::Enchantment) && !o.is(CardType::Artifact) && !o.is_creature());
    assert!(!o.chars.has_subtype("Vehicle"));
    t.resolve_all();
    let o = t.obj_now(jalopy);
    assert!(o.is(CardType::Enchantment) && o.is(CardType::Artifact) && o.is_creature());
    // Crewing gives back the artifact card type, not the Vehicle subtype that went with it.
    assert!(!o.chars.has_subtype("Vehicle"));
    assert!(o.has_keyword(KeywordKind::Trample));
    // Its power is the greatest mana value among P0's creatures: Craw Wurm's 6.
    assert_eq!(t.pt(jalopy), (6, 5));
}

#[test]
fn tokens_given_haste_after_dress_down_have_it() {
    cr!("613.7b", "613.1f", "611.2c");
    rulesguru!(6594);
    supported("Dress Down");
    supported("Sokenzan, Crucible of Defiance");
    let mut t = game();
    let sokenzan = t.hand(P0, "Sokenzan, Crucible of Defiance");
    t.lands(P0, "Mountain", 4);
    activate_containing(&mut t, P0, sokenzan, "Discard").expect("channel");
    cast_new(&mut t, P1, "Dress Down", &[]);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Dress Down").len(), 1);
    let spirits = tokens_with_subtype(&t, P0, "Spirit");
    assert_eq!(spirits.len(), 2);
    for s in &spirits {
        assert_eq!(t.pt(*s), (1, 1));
        assert!(t.obj_now(*s).has_keyword(KeywordKind::Haste));
    }
    // They can attack.
    attack_with(
        &mut t,
        &[
            (spirits[0], Entity::Player(P1)),
            (spirits[1], Entity::Player(P1)),
        ],
    );
    block_and_finish(&mut t, P1, &[]);
    assert_eq!(t.life(P1), 18);
}

#[test]
fn a_land_without_abilities_enters_untapped_and_triggers_nothing() {
    cr!("614.12", "613.1f", "603.6a", "611.3c");
    rulesguru!(71, 75);
    supported("Mortuary Mire");
    supported("Gruul Turf");
    // Alpine Moon naming P1's Mortuary Mire.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.answer(
        P0,
        DecisionKind::Name,
        mtg_engine::decision::Answer::Text("Mortuary Mire".into()),
    );
    t.enter(P0, "Alpine Moon");
    let bears = t.graveyard(P1, "Grizzly Bears");
    let mire = t.hand(P1, "Mortuary Mire");
    t.play_land(P1, mire).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let mire = t.g.current(mire);
    assert!(!tapped(&t, mire));
    assert_eq!(t.g.current(bears), bears);
    assert_eq!(
        ability_texts(&mut t, mire),
        ["{T}: Add one mana of any color."]
    );
    // Blood Sun and one's own Gruul Turf.
    let mut t = game();
    t.battlefield(P0, "Blood Sun");
    let turf = t.hand(P0, "Gruul Turf");
    t.play_land(P0, turf).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let turf = t.g.current(turf);
    assert!(t.on_battlefield(turf) && !tapped(&t, turf));
    t.activate(P0, turf, 0, &[]).unwrap();
    assert_eq!(pool(&t, P0, ManaType::R), 1);
    assert_eq!(pool(&t, P0, ManaType::G), 1);
}

#[test]
fn dark_depths_that_entered_under_blood_moon_makes_marit_lage_once_it_leaves() {
    cr!("614.12", "603.8", "305.7");
    rulesguru!(157);
    supported("Dark Depths");
    supported("Crushing Canopy");
    let mut t = game();
    let moon = t.battlefield(P1, "Blood Moon");
    let depths = t.hand(P0, "Dark Depths");
    t.play_land(P0, depths).unwrap();
    t.settle();
    assert_eq!(t.counters(t.g.current(depths), "ice"), 0);
    assert_eq!(t.stack_len(), 0);
    lands_for_cost(&mut t, P0, "Crushing Canopy");
    let canopy = t.hand(P0, "Crushing Canopy");
    t.cast(P0, canopy).modes(&[1]).target(moon).go();
    t.resolve_all();
    assert!(!t.on_battlefield(moon));
    assert!(t.in_graveyard(P0, "Dark Depths"));
    let lage = tokens_with_subtype(&t, P0, "Avatar");
    assert_eq!(lage.len(), 1);
    assert_eq!(t.pt(lage[0]), (20, 20));
}

#[test]
fn a_vesuva_named_for_alpine_moon_copies_nothing() {
    cr!("614.12", "613.1f");
    rulesguru!(1058);
    ruling!(
        "Magus of the Moon",
        "The same is also true of any other abilities that modify how a land enters the battlefield or apply \"as\" a land enters the battlefield, such as that of Vesuva"
    );
    // As it would exist on the battlefield, a land named Vesuva has only the ability Alpine
    // Moon gives it, so it doesn't enter as a copy, nor tapped.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    let basin = t.battlefield(P0, "Jungle Basin");
    t.answer(
        P0,
        DecisionKind::Name,
        mtg_engine::decision::Answer::Text("Vesuva".into()),
    );
    t.enter(P0, "Alpine Moon");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[obj(basin)]);
    let vesuva = t.hand(P1, "Vesuva");
    t.play_land(P1, vesuva).unwrap();
    t.settle();
    assert_eq!(t.stack_len(), 0);
    let vesuva = t.g.current(vesuva);
    assert_eq!(t.obj_now(vesuva).chars.name, "Vesuva");
    assert!(!tapped(&t, vesuva));
    assert_eq!(
        ability_texts(&mut t, vesuva),
        ["{T}: Add one mana of any color."]
    );
}

#[test]
fn a_three_tree_city_that_entered_as_a_mountain_has_no_chosen_type() {
    cr!("614.12", "305.7", "607.2d");
    rulesguru!(3787);
    supported("Three Tree City");
    let mut t = game();
    let magus = t.battlefield(P0, "Magus of the Moon");
    let from = t.asked().len();
    let city = t.hand(P0, "Three Tree City");
    t.play_land(P0, city).unwrap();
    t.settle();
    assert_eq!(asked_since(&t, from).len(), 0, "nothing was chosen");
    destroy(&mut t, magus);
    let city = t.g.current(city);
    assert!(basic_types(&mut t, city).is_empty());
    // P0 controls creatures, but none is of "the chosen type": no mana.
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Wastes", 2);
    activate_containing(&mut t, P0, city, "Choose a color").expect("activated");
    t.resolve_all();
    for m in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        assert_eq!(pool(&t, P0, m), 0, "{m:?}");
    }
    assert!(tapped(&t, city));
}
