//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-09), in our own
//! words: effects that change control, card types and land types (layers 1, 2 and 4), and
//! what they leave of a permanent's abilities.

use crate::r_residue_counters_common::{enter_together, obj, supported};
use crate::r_residue_misc_2b_common::{commander_game, make_commander};
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s17_common::enter_transformed;
use crate::r_s24_common::{choose_creature_type, tapped};
use crate::rulesguru_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Queues `p`'s "choose a basic land type".
fn choose_land_type(t: &mut TestGame, p: PlayerId, ty: &str) {
    let i = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .iter()
        .position(|x| *x == ty)
        .unwrap();
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

fn legendary(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id)
        .chars
        .supertypes
        .contains(Supertype::Legendary)
}

#[test]
fn control_of_an_aura_carries_control_of_what_it_enchants() {
    cr!("613.8a", "613.8b", "613.1b");
    rulesguru!(7);
    supported("Dominating Licid");
    // P0's Dominating Licid enchants P1's Scathe Zombies. P1's Confiscate then enchants the
    // Licid: its older effect ("You control enchanted creature") depends on Confiscate's.
    let mut t = main_phase(2);
    let zombies = t.battlefield(P1, "Scathe Zombies");
    let licid = t.battlefield(P0, "Dominating Licid");
    add_mana(&mut t, P0, "UUC");
    t.activate(P0, licid, 0, &[obj(zombies)]).unwrap();
    t.resolve_all();
    assert_eq!(attached_to(&t, licid), Some(obj(zombies)));
    assert_eq!(t.obj_now(zombies).controller, P0);
    attach_new(&mut t, P1, "Confiscate", licid);
    t.settle();
    assert_eq!(t.obj_now(licid).controller, P1);
    assert_eq!(t.obj_now(zombies).controller, P1);
}

#[test]
fn a_later_effect_makes_a_god_with_low_devotion_a_creature() {
    cr!("613.1d", "613.7a", "613.4b", "613.8a");
    interp!("subtypes-removed-with-a-card-type-stay-removed-once-it-returns");
    rulesguru!(87, 5800);
    // Heliod isn't a creature (devotion 2); a later Starfield of Nyx with five enchantments
    // makes it one, a 4/4.
    let mut t = main_phase(2);
    let heliod = t.battlefield(P0, "Heliod, God of the Sun");
    for n in ["Honden of Seeing Winds", "Muraganda Petroglyphs", "Recycle"] {
        t.battlefield(P0, n);
    }
    assert_eq!(types(&mut t, heliod), "Enchantment");
    let star = cast_out(&mut t, P0, "Starfield of Nyx", "WCCCC", &[]);
    // (A God no longer: its creature types went with the card type.)
    assert_eq!(types(&mut t, heliod), "Creature Enchantment");
    assert_eq!(t.pt(heliod), (4, 4));
    assert!(!t.obj_now(star).chars.is(CardType::Creature));
    // The other way around, Heliod's effect is the later one.
    let mut t = main_phase(2);
    for n in [
        "Starfield of Nyx",
        "Honden of Seeing Winds",
        "Muraganda Petroglyphs",
        "Recycle",
    ] {
        t.battlefield(P0, n);
    }
    let heliod = t.battlefield(P0, "Heliod, God of the Sun");
    assert_eq!(types(&mut t, heliod), "Enchantment");
    // Athreos and Opalescence are the same: a 3/3.
    let mut t = main_phase(2);
    let athreos = t.battlefield(P0, "Athreos, God of Passage");
    cast_out(&mut t, P0, "Opalescence", "WWCC", &[]);
    assert_eq!(types(&mut t, athreos), "Creature Enchantment");
    assert_eq!(t.pt(athreos), (3, 3));
}

#[test]
fn life_and_limb_with_blood_moon_in_each_order() {
    cr!("613.8a", "613.8b", "305.7", "205.1b");
    rulesguru!(130, 131);
    // The two effects depend on each other, so the older one applies first (613.8b).
    let mut t = main_phase(2);
    for n in ["Life and Limb", "Blood Moon"] {
        t.battlefield(P0, n);
    }
    let savannah = t.battlefield(P0, "Savannah");
    let sap = saproling(&mut t, P0);
    for id in [savannah, sap] {
        assert_eq!(types(&mut t, id), "Creature Land — Mountain Saproling");
        assert_eq!(taps_for(&mut t, id), "R");
        assert_eq!(t.pt(id), (1, 1));
        assert_eq!(colors(&mut t, id), "G");
    }
    // Blood Moon first: the Bayou is only a Mountain, which Life and Limb leaves alone; the
    // Saproling becomes a Forest.
    let mut t = main_phase(2);
    for n in ["Blood Moon", "Life and Limb"] {
        t.battlefield(P0, n);
    }
    let bayou = t.battlefield(P0, "Bayou");
    let sap = saproling(&mut t, P0);
    assert_eq!(types(&mut t, bayou), "Land — Mountain");
    assert_eq!(taps_for(&mut t, bayou), "R");
    assert_eq!(colors(&mut t, bayou), "");
    assert_eq!(types(&mut t, sap), "Creature Land — Forest Saproling");
    assert_eq!(taps_for(&mut t, sap), "G");
    assert_eq!((t.pt(sap), colors(&mut t, sap)), ((1, 1), "G".into()));
}

#[test]
fn an_effect_that_changed_nothing_isnt_applied_again() {
    cr!("613.8a", "613.8b", "613.1d", "613.4b");
    rulesguru!(132, 1128);
    // Mouser Foundry, Life and Limb, March of the Machines, Arcane Adaptation (Saproling), in
    // that order: Life and Limb depends on nothing when it's applied and the Foundry isn't a
    // Saproling yet. March of the Machines makes it a creature, and Arcane Adaptation, which
    // depends on March, a Saproling.
    let mut t = main_phase(2);
    let foundry = t.battlefield(P0, "Mouser Foundry");
    t.battlefield(P0, "Life and Limb");
    t.battlefield(P0, "March of the Machines");
    choose_creature_type(&mut t, P0, "Saproling");
    t.enter(P0, "Arcane Adaptation");
    assert_eq!(types(&mut t, foundry), "Artifact Creature — Saproling");
    assert_eq!(t.pt(foundry), (2, 2));
    assert_eq!(colors(&mut t, foundry), "R");
    // Realmwright (Island), Arcane Adaptation (Saproling), Life and Limb: Realmwright becomes
    // a Forest land after its own effect ("Lands you control are Islands") was applied.
    let mut t = main_phase(2);
    choose_land_type(&mut t, P0, "Island");
    let wright = t.enter(P0, "Realmwright");
    choose_creature_type(&mut t, P0, "Saproling");
    t.enter(P0, "Arcane Adaptation");
    t.battlefield(P0, "Life and Limb");
    assert_eq!(
        types(&mut t, wright),
        "Creature Land — Forest Saproling Vedalken Wizard"
    );
    assert_eq!(t.pt(wright), (1, 1));
    assert_eq!(colors(&mut t, wright), "G");
}

#[test]
fn magus_of_the_moon_without_its_abilities_still_makes_mountains() {
    cr!("613.1d", "613.1f", "613.6", "305.7", "205.1a");
    rulesguru!(182, 2855, 3228);
    // Under Humility.
    let mut t = main_phase(2);
    let bar = t.battlefield(P0, "Memorial to Genius");
    t.battlefield(P0, "Humility");
    let magus = t.battlefield(P0, "Magus of the Moon");
    let desert = t.battlefield(P0, "Sunscorched Desert");
    assert_eq!(ability_count(&mut t, magus), 0);
    for id in [bar, desert] {
        assert_eq!(types(&mut t, id), "Land — Mountain");
        assert_eq!(taps_for(&mut t, id), "R");
        assert_eq!(ability_count(&mut t, id), 1);
    }
    // Under an effect of Lizard, Connors's Curse.
    let mut t = main_phase(2);
    let magus = t.battlefield(P0, "Magus of the Moon");
    let memorial = t.battlefield(P0, "Memorial to Genius");
    t.answer_targets(P1, &[obj(magus)]);
    t.enter(P1, "Lizard, Connors's Curse");
    t.resolve_all();
    assert_eq!(types(&mut t, magus), "Creature — Lizard");
    assert_eq!((t.pt(magus), ability_count(&mut t, magus)), ((4, 4), 0));
    assert_eq!(types(&mut t, memorial), "Land — Mountain");
    assert_eq!(taps_for(&mut t, memorial), "R");
    assert_eq!(ability_count(&mut t, memorial), 1);
    assert_eq!(
        t.obj_now(memorial).chars.name.as_str(),
        "Memorial to Genius"
    );
    // Enchanted by Utter Insignificance.
    let mut t = main_phase(2);
    let magus = t.battlefield(P0, "Magus of the Moon");
    let takenuma = t.battlefield(P0, "Takenuma, Abandoned Mire");
    attach_new(&mut t, P1, "Utter Insignificance", magus);
    assert_eq!((t.pt(magus), ability_count(&mut t, magus)), ((1, 1), 0));
    assert_eq!(types(&mut t, takenuma), "Land — Mountain");
    assert!(legendary(&t, takenuma));
}

#[test]
fn conversion_waits_for_magus_of_the_moon_only_if_it_depends_on_it() {
    cr!("613.8a", "613.8b", "305.7");
    rulesguru!(633);
    // Sacred Peaks is a Mountain Plains. Conversion would make it a Plains, and Magus of the
    // Moon makes it a Mountain whether or not Conversion has applied. What Conversion applies
    // to depends on Magus only for lands that aren't Mountains; the later Magus wins for a
    // land that already is one.
    let mut t = main_phase(2);
    let peaks = t.battlefield(P0, "Sacred Peaks");
    t.battlefield(P0, "Conversion");
    assert_eq!(types(&mut t, peaks), "Land — Plains");
    t.battlefield(P0, "Magus of the Moon");
    assert_eq!(types(&mut t, peaks), "Land — Mountain");
    assert_eq!(taps_for(&mut t, peaks), "R");
    // With Command Tower there, Magus changes what Conversion applies to: Conversion waits for
    // it, and makes each Mountain a Plains.
    let tower = t.battlefield(P0, "Command Tower");
    for land in [peaks, tower] {
        assert_eq!(types(&mut t, land), "Land — Plains");
        assert_eq!(taps_for(&mut t, land), "W");
    }
}

#[test]
fn the_active_player_orders_permanents_entering_together() {
    cr!("613.7m", "101.4", "305.7");
    rulesguru!(845);
    supported("Roadside Reliquary");
    // Blood Moon, Prismatic Omen and Roadside Reliquary enter together under P0's control
    // (as from Karn Liberated's restart). P0 chooses the enchantments' relative timestamps:
    // the Reliquary is only a Mountain, or every basic land type.
    let mut seen = std::collections::BTreeSet::new();
    for first in 0..3 {
        for second in 0..2 {
            let mut t = main_phase(2);
            t.answer(
                P0,
                DecisionKind::Order,
                Answer::Indices(order(first, second)),
            );
            let ids = enter_together(
                &mut t,
                &[
                    (P0, "Blood Moon"),
                    (P0, "Prismatic Omen"),
                    (P0, "Roadside Reliquary"),
                ],
            );
            let ty = types(&mut t, ids[2]);
            let taps = taps_for(&mut t, ids[2]);
            seen.insert((ty, taps));
        }
    }
    let want: std::collections::BTreeSet<(String, String)> = [
        ("Land — Mountain", "R"),
        ("Land — Forest Island Mountain Plains Swamp", "BGRUW"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_string(), b.to_string()))
    .collect();
    assert_eq!(seen, want);
}

/// The permutation of three things that starts with `first`, then the `second`th of the rest.
fn order(first: usize, second: usize) -> Vec<usize> {
    let rest: Vec<usize> = (0..3).filter(|i| *i != first).collect();
    vec![first, rest[second], rest[1 - second]]
}

#[test]
fn path_of_ancestry_sees_the_commanders_types_now() {
    cr!("613.1d", "608.2h", "903.3");
    rulesguru!(1094);
    supported("Path of Ancestry");
    // Xenograft makes P0's commander Bello an Elf too; Fauna Shaman is an Elf.
    for (xenograft, scry) in [(true, true), (false, false)] {
        let mut t = commander_game(2);
        t.set_step(P0, Step::PrecombatMain);
        let bello = t.battlefield(P0, "Bello, Bard of the Brambles");
        make_commander(&mut t, bello);
        if xenograft {
            choose_creature_type(&mut t, P0, "Elf");
            t.enter(P0, "Xenograft");
        }
        let path = t.battlefield(P0, "Path of Ancestry");
        t.lands(P0, "Forest", 1);
        t.g.recompute();
        let shaman = t.hand(P0, "Fauna Shaman");
        let from = t.asked().len();
        t.cast(P0, shaman).go();
        assert!(tapped(&t, path));
        t.resolve_all();
        let scried = t.asked()[from..]
            .iter()
            .any(|(_, d)| format!("{d:?}").to_lowercase().contains("scry"));
        assert_eq!(scried, scry, "Xenograft: {xenograft}");
    }
}

#[test]
fn a_land_that_enters_as_a_swamp_was_put_onto_the_battlefield_as_one() {
    cr!("603.6a", "603.6d", "611.3c");
    rulesguru!(1360);
    let mut t = main_phase(2);
    t.battlefield(P1, "Thelon's Chant");
    let dryad = t.battlefield(P0, "Dryad of the Ilysian Grove");
    let island = t.hand(P0, "Island");
    t.play_land(P0, island).unwrap();
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert_eq!(t.counters(dryad, "-1/-1"), 0);
}

#[test]
fn a_copy_isnt_changed_by_what_alpine_moon_did_to_the_copied_land() {
    cr!("707.2", "707.9a", "613.1a", "613.1f", "305.7");
    rulesguru!(1643);
    supported("Grasping Shadows // Shadows' Lair");
    supported("Alpine Moon");
    // P0's Thespian's Stage is a copy of Shadows' Lair. P1's Alpine Moon names Shadows' Lair.
    let mut t = main_phase(2);
    let lair = enter_transformed(&mut t, P1, "Grasping Shadows // Shadows' Lair");
    let stage = t.battlefield(P0, "Thespian's Stage");
    add_mana(&mut t, P0, "CC");
    activate_containing_at(&mut t, P0, stage, "becomes a copy", lair);
    t.resolve_all();
    let name = |t: &TestGame, id| t.obj_now(id).chars.name.to_string();
    assert_eq!(name(&t, stage), "Shadows' Lair");
    t.answer(P1, DecisionKind::Name, Answer::Text("Shadows' Lair".into()));
    t.enter(P1, "Alpine Moon");
    // P0's is a land with no land types and only "{T}: Add one mana of any color."
    assert_eq!(types(&mut t, stage), "Land");
    assert_eq!(ability_count(&mut t, stage), 1);
    assert_eq!(taps_for(&mut t, stage), "BGRUW");
    // P1's own Stage copies it: Alpine Moon doesn't affect P1's lands, and what it does to
    // P0's isn't copied. It has Shadows' Lair's abilities and Stage's.
    let mine = t.battlefield(P1, "Thespian's Stage");
    add_mana(&mut t, P1, "CC");
    activate_containing_at(&mut t, P1, mine, "becomes a copy", stage);
    t.resolve_all();
    assert_eq!(name(&t, mine), "Shadows' Lair");
    assert_eq!(types(&mut t, mine), "Land — Cave");
    assert_eq!(taps_for(&mut t, mine), "B");
    assert!(has_text(&mut t, mine, "dread counter"));
    assert!(has_text(&mut t, mine, "becomes a copy"));
}

/// Activates the ability of `source` whose text contains `needle` with one target.
fn activate_containing_at(
    t: &mut TestGame,
    p: PlayerId,
    source: ObjectId,
    needle: &str,
    target: ObjectId,
) {
    t.answer_targets(p, &[obj(target)]);
    activate_containing(t, p, source, needle).expect("activation");
}

#[test]
fn an_aura_falls_off_a_creature_that_stops_being_one() {
    cr!("613.7e", "704.5m", "704.3", "613.6");
    rulesguru!(1756);
    supported("Amphibian Downpour");
    supported("One with the Stars");
    let mut t = main_phase(2);
    let raptor = t.battlefield(P0, "Raptor Companion");
    let downpour = attach_new(&mut t, P1, "Amphibian Downpour", raptor);
    assert_eq!(types(&mut t, raptor), "Creature — Frog");
    assert_eq!((t.pt(raptor), colors(&mut t, raptor)), ((1, 1), "U".into()));
    let stars = attach_new(&mut t, P1, "One with the Stars", raptor);
    // Until state-based actions are checked, it's an enchantment without abilities or
    // creature types, and Amphibian Downpour still colors it.
    assert_eq!(types(&mut t, raptor), "Enchantment");
    assert_eq!(colors(&mut t, raptor), "U");
    t.settle();
    assert!(t.in_graveyard(P1, "Amphibian Downpour") && !t.on_battlefield(downpour));
    assert!(t.on_battlefield(stars));
    assert_eq!(types(&mut t, raptor), "Enchantment");
    assert_eq!(colors(&mut t, raptor), "W");
}

#[test]
fn hunting_wilds_untaps_only_lands_that_are_forests_on_the_battlefield() {
    cr!("608.2h", "608.2c", "305.7");
    rulesguru!(1958);
    supported("Hunting Wilds");
    for (magus, animated) in [(true, false), (false, true)] {
        let mut t = main_phase(2);
        if magus {
            t.battlefield(P0, "Magus of the Moon");
        }
        let taigas: Vec<ObjectId> = (0..2).map(|_| t.library_top(P0, "Taiga")).collect();
        let c = t.hand(P0, "Hunting Wilds");
        add_mana(&mut t, P0, "GGCCCCCC");
        t.cast(P0, c).kicked(true).go();
        t.answer_choose(P0, &[obj(taigas[0]), obj(taigas[1])]);
        t.resolve_all();
        for id in &taigas {
            assert!(t.on_battlefield(*id));
            assert_eq!(tapped(&t, *id), !animated);
            let ty = types(&mut t, *id);
            assert_eq!(ty.starts_with("Creature"), animated, "{ty}");
            assert_eq!(ty.ends_with("Forest Mountain"), !magus, "{ty}");
        }
    }
}

#[test]
fn urzas_saga_as_another_land_keeps_the_abilities_its_chapters_gave_it() {
    cr!("305.7", "205.1a", "613.1f", "715.4", "715.3c", "611.2c");
    rulesguru!(4023, 6634);
    supported("Dreamwinder");
    supported("Zhao, the Moon Slayer");
    // Chapters I and II have resolved.
    let saga = |t: &mut TestGame| {
        let s = t.enter(P0, "Urza's Saga");
        t.resolve_all();
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Draw);
        t.advance_to(P0, Step::PrecombatMain);
        t.resolve_all();
        assert_eq!(t.counters(s, "lore"), 2);
        s
    };
    let mut t = main_phase(2);
    let s = saga(&mut t);
    let winder = t.battlefield(P1, "Dreamwinder");
    let island = t.battlefield(P1, "Island");
    add_mana(&mut t, P1, "U");
    t.answer_choose(P1, &[obj(island)]);
    activate_containing_at(&mut t, P1, winder, "becomes an Island", s);
    t.resolve_all();
    assert_eq!(types(&mut t, s), "Enchantment Land — Island Saga");
    assert_eq!(taps_for(&mut t, s), "CU");
    assert!(has_text(&mut t, s, "Construct"));
    // The land's own mana ability and the two it gained; no chapter abilities.
    assert_eq!(ability_count(&mut t, s), 3);
    t.settle();
    assert!(t.on_battlefield(s));
    // Zhao makes nonbasic lands Mountains only once it has a conqueror counter: until then
    // nothing happens to the Saga.
    let mut t = main_phase(2);
    let s = saga(&mut t);
    let zhao = t.battlefield(P1, "Zhao, the Moon Slayer");
    assert_eq!(types(&mut t, s), "Enchantment Land — Saga Urza's");
    let before = ability_count(&mut t, s);
    add_mana(&mut t, P1, "CCCCCCC");
    t.activate(P1, zhao, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(types(&mut t, s), "Enchantment Land — Mountain Saga");
    assert_eq!(taps_for(&mut t, s), "CR");
    assert_eq!(ability_count(&mut t, s), 3);
    assert!(before > 3);
    // It stays at two lore counters and isn't sacrificed.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PostcombatMain);
    assert!(t.on_battlefield(s));
    assert_eq!(t.counters(s, "lore"), 2);
}

#[test]
fn a_granted_mana_ability_stays_on_a_land_that_became_a_mountain() {
    cr!("305.7", "613.1d", "613.1f");
    rulesguru!(6821, 7357);
    for (moon, land, aura) in [
        ("Blood Moon", "Hall of Oracles", "Abundant Growth"),
        ("Magus of the Moon", "Mosswort Bridge", "Unbridled Growth"),
    ] {
        supported(land);
        supported(aura);
        for moon_first in [true, false] {
            let mut t = main_phase(2);
            if moon_first {
                t.battlefield(P0, moon);
            }
            let l = t.battlefield(P0, land);
            attach_new(&mut t, P0, aura, l);
            if !moon_first {
                t.battlefield(P0, moon);
            }
            assert_eq!(types(&mut t, l), "Land — Mountain");
            assert_eq!(ability_count(&mut t, l), 2, "{land}");
            assert_eq!(taps_for(&mut t, l), "BGRUW");
        }
    }
}

#[test]
fn tide_shaper_gone_before_its_trigger_resolves_changes_nothing() {
    cr!("611.2b", "608.2h");
    rulesguru!(7404);
    supported("Tide Shaper");
    let mut t = main_phase(2);
    let saga = t.battlefield(P1, "Urza's Saga");
    let shaper = t.hand(P0, "Tide Shaper");
    add_mana(&mut t, P0, "UC");
    t.answer_targets(P0, &[obj(saga)]);
    t.cast(P0, shaper).kicked(true).go();
    t.resolve();
    t.settle();
    assert_eq!(t.stack_len(), 1);
    cast_for_top(&mut t, P1, "Sacred Fire", "RW", shaper);
    assert!(t.in_graveyard(P0, "Tide Shaper"));
    let abilities = ability_count(&mut t, saga);
    t.resolve_all();
    assert_eq!(types(&mut t, saga), "Enchantment Land — Saga Urza's");
    assert_eq!(ability_count(&mut t, saga), abilities);
}

/// `p` casts `name` at `target` in response, and only it resolves.
fn cast_for_top(t: &mut TestGame, p: PlayerId, name: &str, mana: &str, target: ObjectId) {
    let c = t.hand(p, name);
    let target = t.g.current(target);
    cast_for(t, p, c, mana, &[obj(target)]);
    t.resolve();
    t.settle();
}

#[test]
fn an_aura_that_was_an_animate_dead_can_enchant_only_the_creature_it_put_there() {
    cr!("702.5c", "701.3b", "303.4j", "613.1f");
    rulesguru!(5625);
    supported("Aura Finesse");
    // The question reaches it with a chain of copies; the end of the chain: Phyrexian
    // Metamorph enters as a copy of Animate Dead (an artifact, with Mycosynth Lattice) and
    // returns a creature: it gains "enchant creature put onto the battlefield with [it]".
    // Then it becomes a copy of Shimmering Wings.
    let mut t = main_phase(2);
    t.battlefield(P0, "Mycosynth Lattice");
    let wurm = t.battlefield(P0, "Ruination Wurm");
    let wings = attach_new(&mut t, P0, "Shimmering Wings", wurm);
    let vampire = t.graveyard(P0, "Barony Vampire");
    let dead = cast_out(&mut t, P0, "Animate Dead", "BC", &[obj(vampire)]);
    assert_eq!(attached_to(&t, dead), Some(obj(t.g.current(vampire))));
    let monk = t.graveyard(P0, "Order of the Sacred Bell");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(dead)]);
    t.answer_choose(P0, &[obj(monk)]);
    let meta = t.enter(P0, "Phyrexian Metamorph");
    t.resolve_all();
    let monk = t.g.current(monk);
    assert!(t.on_battlefield(monk));
    assert_eq!(attached_to(&t, meta), Some(obj(monk)));
    let mut ctx = mtg_engine::eval::Ctx::new(Some(meta), P0);
    ctx.targets = vec![vec![obj(wings)]];
    t.g.exec(
        &mtg_engine::ability::Effect::BecomeCopy {
            what: mtg_engine::ability::Sel::This,
            of: mtg_engine::ability::Sel::Target(0),
            duration: mtg_engine::ability::Duration::Permanent,
        },
        &mut ctx,
    );
    t.g.recompute();
    t.settle();
    assert_eq!(t.obj_now(meta).chars.name.as_str(), "Shimmering Wings");
    // It enchants the Order (a creature it put onto the battlefield).
    assert_eq!(attached_to(&t, meta), Some(obj(monk)));
    assert!(has(&mut t, monk, KeywordKind::Flying));
    // Aura Finesse can't move it to the Wurm.
    let hand = t.hand_size(P0);
    cast_out(&mut t, P0, "Aura Finesse", "U", &[obj(meta), obj(wurm)]);
    assert_eq!(attached_to(&t, meta), Some(obj(monk)));
    assert_eq!(t.hand_size(P0), hand + 1);
    assert!(has(&mut t, monk, KeywordKind::Flying));
}

#[test]
fn a_copy_of_animate_dead_keeps_the_creature_it_put_onto_the_battlefield() {
    cr!("607.5", "707.2", "303.4f", "704.5m");
    supported("Copy Enchantment");
    for name in ["Animate Dead", "Dance of the Dead", "Necromancy"] {
        let mut t = main_phase(2);
        // Necromancy is no Aura until its ability, which targets the card, resolves.
        let necromancy = name == "Necromancy";
        let vampire = t.graveyard(P1, "Barony Vampire");
        let first = if necromancy {
            t.answer_targets(P0, &[obj(vampire)]);
            cast_out(&mut t, P0, name, "BCC", &[])
        } else {
            cast_out(&mut t, P0, name, "BC", &[obj(vampire)])
        };
        let monk = t.graveyard(P1, "Order of the Sacred Bell");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(first)]);
        if necromancy {
            t.answer_targets(P0, &[obj(monk)]);
        } else {
            t.answer_choose(P0, &[obj(monk)]);
        }
        let copy = t.enter(P0, "Copy Enchantment");
        t.settle();
        t.resolve_all();
        let (vampire, monk) = (t.g.current(vampire), t.g.current(monk));
        assert_eq!(t.obj_now(monk).controller, P0, "{name}");
        assert_eq!(attached_to(&t, copy), Some(obj(monk)), "{name}");
        assert_eq!(attached_to(&t, first), Some(obj(vampire)), "{name}");
        // Each can enchant only the creature it put there.
        assert!(!mtg_engine::attach::can_attach(&t.g, copy, obj(vampire)));
        assert!(!mtg_engine::attach::can_attach(&t.g, first, obj(monk)));
    }
}

#[test]
fn restriction_effects_wait_for_all_the_layers() {
    cr!("613.11", "613.1f", "101.2");
    rulesguru!(7752);
    // Grand Abolisher's ability changes no characteristics: it applies in no layer, and not
    // at all once the creature has lost it in layer 6.
    for (humility, castable) in [(false, false), (true, true)] {
        let mut t = main_phase(2);
        t.battlefield(P0, "Grand Abolisher");
        if humility {
            t.battlefield(P0, "Humility");
        }
        t.g.recompute();
        let bolt = t.hand(P1, "Lightning Bolt");
        add_mana(&mut t, P1, "R");
        t.g.turn.priority = Some(P1);
        assert_eq!(t.cast(P1, bolt).target(P0).try_go().is_ok(), castable);
    }
}
