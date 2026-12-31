//! Release-note item rulings-notes-2 (Marvel Super Heroes) — characteristics (CR 604.3,
//! 613): base power and toughness set by effects, abilities that define power in every zone,
//! abilities lost and gained, doubling power and toughness, and hand size.

use crate::r_notes_2_common::abilities_of;
use crate::r_oct26_1_common::{cast_resolve, e};
use crate::r_oct26_3_common::gain;
use crate::r_s01_common::supported;
use crate::r_s04_common::add_mana;
use crate::r_s05_common::{colors, enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, give_control, has_kw};
use crate::r_s24_common::tapped;
use crate::r_s25_common::cast_new;
use crate::r_s29_common::put_counters;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const DUO: &str = "Moon Girl and Devil Dinosaur";

fn draw(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.draw_cards(p, n);
    t.g.flush_events();
    t.settle();
}

/// P1's Sorceress Queen: "{T}: Target creature other than this creature has base power and
/// toughness 0/2 until end of turn."
fn queen(t: &mut TestGame, on: ObjectId) {
    supported("Sorceress Queen");
    let q = t.battlefield(P1, "Sorceress Queen");
    t.activate(P1, q, 0, &[e(on)]).unwrap();
    t.resolve_all();
}

#[test]
fn only_the_second_draw_needs_the_permanent() {
    cr!("603.2", "121.2");
    release_note!("Moon Girl and Devil Dinosaur", "b09d0066");
    release_note!("Roxxon Brutes", "f3ed1321");
    for name in [DUO, "Roxxon Brutes"] {
        supported(name);
        // P1 controls it as P0 draws the first card, then P0 does; or it isn't there yet.
        for from_p1 in [true, false] {
            let mut t = TestGame::new(2);
            let theirs = from_p1.then(|| t.battlefield(P1, name));
            draw(&mut t, P0, 1);
            let c = match theirs {
                Some(c) => {
                    give_control(&mut t, c, P0);
                    c
                }
                None => t.battlefield(P0, name),
            };
            assert_eq!(t.stack_len(), 0);
            t.answer_targets(P0, &[e(c)]);
            draw(&mut t, P0, 1);
            assert_eq!(abilities_of(&t, c).len(), 1, "{name}");
            t.resolve_all();
            assert_eq!(t.pt(c), if name == DUO { (6, 6) } else { (5, 5) });
            // Not for the third card, and not for the player who no longer controls it.
            draw(&mut t, P0, 1);
            draw(&mut t, P1, 2);
            assert_eq!(t.stack_len(), 0, "{name}");
        }
        // Not there for the second card: too late for the third.
        let mut t = TestGame::new(2);
        draw(&mut t, P0, 2);
        t.battlefield(P0, name);
        draw(&mut t, P0, 1);
        assert_eq!(t.stack_len(), 0, "{name}");
    }
}

#[test]
fn moon_girl_and_devil_dinosaurs_base_power_and_toughness() {
    cr!("613.4b", "613.4c", "613.7a", "613.7b");
    release_note!("Moon Girl and Devil Dinosaur", "99906b2f");
    // What sets it before is overwritten; what modifies it, before or after, still applies.
    let mut t = TestGame::new(2);
    let duo = t.battlefield(P0, DUO);
    queen(&mut t, duo);
    assert_eq!(t.pt(duo), (0, 2));
    cast_resolve(&mut t, P0, "Giant Growth", &[e(duo)]);
    put_counters(&mut t, duo, "+1/+1", 1);
    attach_new(&mut t, P0, "Bonesplitter", duo);
    assert_eq!(t.pt(duo), (6, 6));
    draw(&mut t, P0, 2);
    t.resolve_all();
    assert_eq!(t.pt(duo), (12, 10));
    assert!(has_kw(&t, duo, KeywordKind::Trample));
    put_counters(&mut t, duo, "+1/+1", 1);
    assert_eq!(t.pt(duo), (13, 11));
    // Set again afterwards: the later effect wins. Trample stays.
    queen(&mut t, duo);
    assert_eq!(t.pt(duo), (7, 7));
    assert!(has_kw(&t, duo, KeywordKind::Trample));
    // Until end of turn: 2/2, two counters and Bonesplitter.
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(duo), (6, 4));
    assert!(!has_kw(&t, duo, KeywordKind::Trample));
}

#[test]
fn ms_marvels_base_power_follows_your_hand() {
    cr!("604.3a", "613.4b", "613.4c", "613.7a", "611.3a");
    release_note!("Ms. Marvel, Kamala Khan", "aeb66dcb");
    supported("Ms. Marvel, Kamala Khan");
    let mut t = TestGame::new(2);
    let m = t.battlefield(P0, "Ms. Marvel, Kamala Khan");
    queen(&mut t, m);
    put_counters(&mut t, m, "+1/+1", 1);
    assert_eq!(t.pt(m), (1, 3));
    let bears = t.battlefield(P0, "Grizzly Bears");
    for _ in 0..3 {
        t.hand(P0, "Forest");
    }
    // The granted ability isn't one that defines her power in the sense of CR 604.3: it's
    // newer than the 0/2, so it overwrites the power, and only that.
    cast_resolve(&mut t, P0, "Giant Growth", &[e(bears)]);
    assert_eq!(t.hand_size(P0), 4);
    assert_eq!(t.pt(m), (5, 3));
    // It changes with the hand, both ways, down to none.
    t.hand(P0, "Forest");
    t.g.recompute();
    assert_eq!(t.pt(m), (6, 3));
    cast_resolve(&mut t, P0, "Giant Growth", &[e(m)]);
    assert_eq!(t.hand_size(P0), 6);
    assert_eq!(t.pt(m), (6 + 1 + 3, 3 + 3));
    for c in t.g.player(P0).hand.clone() {
        move_to(&mut t, c, Zone::Library(P0));
    }
    assert_eq!(t.pt(m), (1 + 3, 3 + 3));
    // P1's hand doesn't matter.
    t.hand(P1, "Forest");
    t.g.recompute();
    assert_eq!(t.pt(m), (4, 6));
    // A later effect that sets it wins again.
    draw(&mut t, P0, 5);
    assert_eq!(t.pt(m), (5 + 4, 6));
    queen(&mut t, m);
    assert_eq!(t.pt(m), (4, 6));
    // "Until end of turn".
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.pt(m), (2, 5));
}

#[test]
fn reptils_last_ability_to_resolve_sets_his_size() {
    cr!("613.1d", "613.1f", "613.4b", "613.4c", "613.7b", "205.1a");
    release_note!("Reptil, Dinomorpher", "2a2922a9");
    release_note!("Reptil, Dinomorpher", "be1039f5");
    supported("Reptil, Dinomorpher");
    let types = |t: &TestGame, id| {
        let mut v: Vec<String> = t
            .obj(id)
            .chars
            .subtypes
            .iter()
            .map(|s| s.to_string())
            .collect();
        v.sort();
        v
    };
    let both = [
        KeywordKind::Vigilance,
        KeywordKind::Reach,
        KeywordKind::Trample,
    ];
    // In the order they resolve: the 3/5 with reach and vigilance, the 6/6 with trample.
    for (first, second, size) in [("3/5", "6/6", (6, 6)), ("6/6", "3/5", (3, 5))] {
        for at_once in [false, true] {
            let mut t = TestGame::new(2);
            let r = t.battlefield(P0, "Reptil, Dinomorpher");
            add_mana(&mut t, P0, ManaType::C, 9);
            if at_once {
                // The ability activated last resolves first.
                activate_containing(&mut t, P0, r, second).unwrap();
                activate_containing(&mut t, P0, r, first).unwrap();
            } else {
                activate_containing(&mut t, P0, r, first).unwrap();
                t.resolve_all();
                activate_containing(&mut t, P0, r, second).unwrap();
            }
            t.resolve_all();
            assert_eq!(t.pt(r), size, "{first} first");
            assert_eq!(types(&t, r), ["Dinosaur", "Hero"]);
            assert!(both.iter().all(|k| has_kw(&t, r, *k)));
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.pt(r), (1, 2));
            assert_eq!(types(&t, r), ["Hero", "Human"]);
            assert!(!both.iter().any(|k| has_kw(&t, r, *k)));
        }
    }
    // Turn to Frog ("loses all abilities and becomes a blue Frog with base power and
    // toughness 1/1") in response is overwritten, except for the color; the +3/+3 and the
    // counter aren't. Cast afterwards, it overwrites his ability's effect.
    let mut t = TestGame::new(2);
    let r = t.battlefield(P0, "Reptil, Dinomorpher");
    put_counters(&mut t, r, "+1/+1", 1);
    cast_resolve(&mut t, P0, "Giant Growth", &[e(r)]);
    add_mana(&mut t, P0, ManaType::C, 3);
    activate_containing(&mut t, P0, r, "3/5").unwrap();
    cast_new(&mut t, P1, "Turn to Frog", &[e(r)]);
    t.resolve();
    assert_eq!(t.pt(r), (5, 5));
    assert_eq!(types(&t, r), ["Frog"]);
    t.resolve_all();
    assert_eq!(t.pt(r), (7, 9));
    assert_eq!(types(&t, r), ["Dinosaur", "Hero"]);
    assert_eq!(colors(&t, r), ColorSet::single(Color::Blue));
    assert!(has_kw(&t, r, KeywordKind::Reach) && has_kw(&t, r, KeywordKind::Vigilance));
    cast_resolve(&mut t, P1, "Turn to Frog", &[e(r)]);
    assert_eq!(t.pt(r), (5, 5));
    assert_eq!(types(&t, r), ["Frog"]);
    assert!(!has_kw(&t, r, KeywordKind::Reach));
    cast_resolve(&mut t, P0, "Giant Growth", &[e(r)]);
    assert_eq!(t.pt(r), (8, 8));
}

#[test]
fn power_is_defined_in_every_zone() {
    cr!("604.3", "208.2a", "109.5");
    release_note!("Namor the Sub-Mariner", "6a55e076");
    release_note!("Super-Adaptoid", "118d3b96");
    // "the number of Merfolk you control", "the number of legendary creatures you control":
    // the owner's, except on the battlefield and the stack; each counts itself there.
    for (name, counted, toughness) in [
        ("Namor the Sub-Mariner", "Lord of Atlantis", 4),
        ("Super-Adaptoid", "Isamaru, Hound of Konda", 2),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        t.battlefield(P0, counted);
        let other = if name == "Super-Adaptoid" {
            "Thor, God of Thunder"
        } else {
            "Merfolk of the Pearl Trident"
        };
        t.battlefield(P0, other);
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P1, counted);
        for zone in [
            Zone::Hand(P0),
            Zone::Graveyard(P0),
            Zone::Library(P0),
            Zone::Exile,
            Zone::Command,
        ] {
            let c = t.place_def(P0, mtg_engine::card::card(name), zone);
            assert_eq!(t.pt(c), (2, toughness), "{name} in {zone:?}");
        }
        let theirs = t.hand(P1, name);
        assert_eq!(t.pt(theirs).0, 1);
        let s = cast_new(&mut t, P0, name, &[]);
        assert_eq!(t.zone(s), Zone::Stack);
        assert_eq!(t.pt(s), (2, toughness), "{name} on the stack");
        t.resolve();
        t.clear_answers();
        // Lord of Atlantis gives another Merfolk +1/+1.
        let lord = i32::from(name != "Super-Adaptoid") * 2;
        assert_eq!(t.pt(s).0, 3 + lord, "{name}");
        // A change of controller changes what is counted.
        give_control(&mut t, s, P1);
        assert_eq!(t.pt(s).0, 2 + lord, "{name}");
    }
}

#[test]
fn the_wondrous_wasps_sting_and_abilities_gained_later() {
    cr!("611.2b", "613.1f", "613.7", "608.2c");
    release_note!("The Wondrous Wasp", "146ca188");
    release_note!("The Wondrous Wasp", "491e1416");
    supported("The Wondrous Wasp");
    let sting = |t: &mut TestGame, on: ObjectId| {
        t.answer_targets(P0, &[e(on)]);
        enter(t, P0, "The Wondrous Wasp")
    };
    // Gone before the ability resolves: tapped, with its abilities.
    let mut t = TestGame::new(2);
    let air = t.battlefield(P1, "Serra Angel");
    let wasp = sting(&mut t, air);
    move_to(&mut t, wasp, Zone::Hand(P0));
    t.resolve_all();
    assert!(tapped(&t, air));
    assert!(has_kw(&t, air, KeywordKind::Flying) && has_kw(&t, air, KeywordKind::Vigilance));

    // An ability the Angel gained before is lost, one it gains afterwards stays; all come
    // back when the Wasp leaves, and the new one is still there.
    let mut t = TestGame::new(2);
    let air = t.battlefield(P1, "Serra Angel");
    cast_resolve(&mut t, P0, "Accelerate", &[e(air)]); // haste
    assert!(has_kw(&t, air, KeywordKind::Haste));
    let wasp = sting(&mut t, air);
    t.resolve_all();
    assert!(tapped(&t, air));
    for k in [
        KeywordKind::Flying,
        KeywordKind::Vigilance,
        KeywordKind::Haste,
    ] {
        assert!(!has_kw(&t, air, k), "{k:?}");
    }
    attach_new(&mut t, P1, "Rancor", air); // trample, from a static ability
    cast_resolve(&mut t, P1, "Jump", &[e(air)]); // flying until end of turn
    assert!(has_kw(&t, air, KeywordKind::Trample) && has_kw(&t, air, KeywordKind::Flying));
    assert!(!has_kw(&t, air, KeywordKind::Vigilance));
    // The effect isn't tied to who controls the Wasp ("for as long as The Wondrous Wasp
    // remains on the battlefield").
    give_control(&mut t, wasp, P1);
    assert!(!has_kw(&t, air, KeywordKind::Vigilance));
    move_to(&mut t, wasp, Zone::Hand(P0));
    for k in [
        KeywordKind::Flying,
        KeywordKind::Vigilance,
        KeywordKind::Haste,
        KeywordKind::Trample,
    ] {
        assert!(has_kw(&t, air, k), "{k:?}");
    }
}

#[test]
fn doubling_adds_the_power_and_toughness_it_has_as_the_ability_resolves() {
    cr!("701.10a", "701.10b", "701.10c", "608.2h", "613.4c");
    release_note!("World War Hulk", "f7834923");
    release_note!("Unnatural Growth", "c209ee97");
    for saga in [true, false] {
        // Grizzly Bears with a +1/+1 counter; +3/+3 in response: 6/6 become 12/12.
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        put_counters(&mut t, bears, "+1/+1", 1);
        if saga {
            supported("World War Hulk");
            let hulk = t.battlefield(P0, "World War Hulk");
            t.g.objects[hulk.0 as usize]
                .counters
                .insert("lore".into(), 2);
            t.answer_targets(P0, &[e(bears)]);
            put_counters(&mut t, hulk, "lore", 1);
        } else {
            supported("Unnatural Growth");
            t.battlefield(P0, "Unnatural Growth");
            t.advance_to(P0, Step::BeginningOfCombat);
            t.settle();
        }
        assert_eq!(t.stack_len(), 1);
        cast_new(&mut t, P1, "Giant Growth", &[e(bears)]);
        t.resolve();
        assert_eq!(t.pt(bears), (6, 6));
        t.resolve();
        assert_eq!(t.pt(bears), (12, 12), "{saga}");
        assert_eq!(has_kw(&t, bears, KeywordKind::Trample), saga);
        // It was +6/+6: what comes later isn't doubled, and what sets the base is under it.
        put_counters(&mut t, bears, "+1/+1", 1);
        assert_eq!(t.pt(bears), (13, 13));
        queen(&mut t, bears);
        assert_eq!(t.pt(bears), (11, 13));
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.pt(bears), (4, 4));
    }
    // Each doubled by itself, and a negative power gets twice as low: Wall of Stone (0/8)
    // with -1/-1.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Unnatural Growth");
    let wall = t.battlefield(P0, "Wall of Stone");
    cast_resolve(&mut t, P1, "Cower in Fear", &[]);
    assert_eq!(t.pt(wall), (-1, 7));
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.pt(wall), (-2, 14));
}

// ---------------------------------------------------------------------------------------
// The Ten Rings: "Your maximum hand size is ten."
// ---------------------------------------------------------------------------------------

#[test]
fn hand_size_effects_apply_in_timestamp_order() {
    cr!("402.2", "613.11", "613.7", "514.1");
    release_note!("The Ten Rings", "03fab9d4");
    supported("The Ten Rings");
    supported("Spellbook");
    for (first, second, kept) in [
        ("Spellbook", "The Ten Rings", 10),
        ("The Ten Rings", "Spellbook", 12),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, first);
        t.battlefield(P0, second);
        for _ in 0..12 {
            t.hand(P0, "Forest");
        }
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.hand_size(P0), kept, "{first}, then {second}");
    }
    // It's not "ten more", nor for the opponent.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Ten Rings");
    for _ in 0..12 {
        t.hand(P1, "Forest");
    }
    t.set_step(P1, Step::PostcombatMain);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(t.hand_size(P1), 7);
}

#[test]
fn the_ten_rings_draws_the_difference_whatever_that_becomes() {
    cr!("121.2", "614.11", "608.2h", "603.4");
    release_note!("The Ten Rings", "58bc2ee5");
    supported("Thought Reflection");
    // (cards in hand, Thought Reflections, cards drawn)
    for (hand, reflections, drawn) in [(5, 0, 5), (5, 1, 10), (9, 1, 2), (5, 2, 20)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Ten Rings");
        for _ in 0..reflections {
            t.battlefield(P0, "Thought Reflection");
        }
        for _ in 0..hand {
            t.hand(P0, "Forest");
        }
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + drawn, "{hand} {reflections}");
        assert_eq!(t.library_size(P0), 30 - drawn);
    }
    // Fewer than ten as the end step begins, and cards drawn in response: the difference is
    // what it is as the ability resolves, or nothing with ten or more by then.
    for (hand, in_response, drawn) in [(8, 1, 1), (8, 2, 0), (8, 3, 0)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "The Ten Rings");
        for _ in 0..hand {
            t.hand(P0, "Forest");
        }
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        draw(&mut t, P0, in_response);
        t.resolve_all();
        let all = (in_response + drawn) as usize;
        assert_eq!(t.hand_size(P0), hand + all, "{hand} {in_response}");
        assert_eq!(t.library_size(P0), 30 - all);
    }
    // Ten or more as the end step begins: it doesn't trigger.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Ten Rings");
    for _ in 0..10 {
        t.hand(P0, "Forest");
    }
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 0);
}

// ---------------------------------------------------------------------------------------
// "Whenever you gain life" (CR 119.9).
// ---------------------------------------------------------------------------------------

#[test]
fn a_life_gain_ability_triggers_once_for_each_event() {
    cr!("119.9", "603.2c", "510.2");
    release_note!("Tigra, Feline Fury", "5fef4364");
    release_note!("Archangel of Thune", "8e23ca3e");
    release_note!("Light of Promise", "155dfca4");
    // What the creature gets for one event of 5 life: one counter, or that many.
    for (card, per_event) in [
        ("Tigra, Feline Fury", 1),
        ("Archangel of Thune", 1),
        ("Light of Promise", 5),
    ] {
        supported(card);
        let mut t = TestGame::new(2);
        let c = if card == "Light of Promise" {
            let c = t.battlefield(P0, "Hill Giant");
            attach_new(&mut t, P0, card, c);
            c
        } else {
            t.battlefield(P0, card)
        };
        gain(&mut t, P0, 5);
        assert_eq!(abilities_of(&t, c).len(), 1, "{card}");
        t.resolve_all();
        assert_eq!(t.counters(c, "+1/+1"), per_event, "{card}");
        // Not for the opponent's.
        gain(&mut t, P1, 5);
        assert_eq!(t.stack_len(), 0);
        // Two creatures with lifelink dealing damage at the same time are two events.
        let a = ["Ajani's Sunstriker", "Child of Night"].map(|n| t.battlefield(P0, n));
        for id in a {
            supported(&t.obj(id).chars.name.to_string());
        }
        t.set_step(P0, Step::BeginningOfCombat);
        crate::r_s01_common::attack_with(
            &mut t,
            &[(a[0], Entity::Player(P1)), (a[1], Entity::Player(P1))],
        );
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(abilities_of(&t, c).len(), 2, "{card}");
    }
}

#[test]
fn tigra_cant_be_saved_by_life_gained_as_she_is_dealt_lethal_damage() {
    cr!("704.3", "704.5g", "603.3", "120.3f");
    release_note!("Tigra, Feline Fury", "2a5456d2");
    // Tigra (2/1) and a creature with lifelink are blocked: P0 gains life at the same time
    // that she's dealt damage. With life gained before, she'd have the counter.
    for before in [false, true] {
        let mut t = TestGame::new(2);
        let tigra = t.battlefield(P0, "Tigra, Feline Fury");
        let linker = t.battlefield(P0, "Child of Night");
        let blocker = t.battlefield(P1, "Llanowar Elves");
        if before {
            gain(&mut t, P0, 1);
            t.resolve_all();
        }
        t.set_step(P0, Step::BeginningOfCombat);
        t.attack(
            &[(tigra, Entity::Player(P1)), (linker, Entity::Player(P1))],
            &[(blocker, tigra)],
        );
        t.resolve_all();
        assert!(t.life(P0) > 20);
        assert_eq!(t.on_battlefield(tigra), before);
    }
}
