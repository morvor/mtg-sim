//! verified-gap-1 (half A): mana-ability structures no other test exercised, one row per
//! real card. Each row activates the card's mana ability (CR 605.1a, 605.3a), pays its
//! cost (CR 118.3, 602.2b) and checks the mana it adds (CR 106.1, 106.4) and anything else
//! the ability says: its activation restriction (CR 602.5b), its spending restriction
//! (CR 106.6), and the other effects of the ability.

use super::structure_activated_2::act;
use super::vg1a_common::*;
use mtg_engine::mana::ManaType::{B, C, G, R, U, W};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Activates `src`'s mana ability containing `text`, expecting it to be legal.
fn tap_for(t: &mut TestGame, src: ObjectId, text: &str) {
    act(t, P0, src, text, &[]).expect("activating the mana ability");
}

/// Activates and expects the pool to be exactly `expected` (WUBRGC order).
fn adds(t: &mut TestGame, src: ObjectId, text: &str, expected: &str) {
    tap_for(t, src, text);
    assert_eq!(pool_str(t, P0), expected, "the mana added");
}

fn any_color_land_that_damages(card: &str, dmg: i32) {
    let mut t = TestGame::new(2);
    let l = t.battlefield(P0, card);
    color(&mut t, P0, B);
    adds(&mut t, l, "any color", "B");
    assert!(t.obj_now(l).tapped);
    assert_eq!(t.life(P0), 20 - dmg, "it deals {dmg} damage to you");
    assert_eq!(t.life(P1), 20);
}

/// "{T}: Add {X}. Activate only if you control a <A> or a <B>." (the Verge cycle).
fn verge(card: &str, adds_ty: &str, first: &str, second: &str) {
    for land in [first, second] {
        let mut t = TestGame::new(2);
        let v = t.battlefield(P0, card);
        t.battlefield(P1, first);
        t.battlefield(P1, second);
        t.battlefield(P0, "Wastes");
        assert!(
            act(&mut t, P0, v, "activate only", &[]).is_err(),
            "without a {first} or a {second} (the opponent's don't count)"
        );
        t.clear_answers();
        t.battlefield(P0, land);
        adds(&mut t, v, "activate only", adds_ty);
    }
}

/// The mana can be spent on `ok` (cast with `ok_targets`) but not on `bad`.
fn spend_only(t: &mut TestGame, bad: &str, ok: &str, ok_targets: &[Entity]) {
    let before = pool_total(t, P0);
    assert!(!try_cast(t, P0, bad, &[]), "can't be spent on {bad}");
    assert_eq!(pool_total(t, P0), before);
    assert!(try_cast(t, P0, ok, ok_targets), "can be spent on {ok}");
}

#[test]
fn vg1a_mana_abilities() {
    cr!("605.1a", "605.3a", "106.1a", "106.1b", "106.4", "106.7", "118.3", "602.1b", "106.6");
    let rows: &[Row] = &[
        ("Grand Coliseum", || {
            any_color_land_that_damages("Grand Coliseum", 1)
        }),
        ("Tarnished Citadel", || {
            any_color_land_that_damages("Tarnished Citadel", 3)
        }),
        ("Tolarian Academy", || {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Tolarian Academy");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Mind Stone");
            t.battlefield(P1, "Memnite");
            t.battlefield(P0, "Grizzly Bears");
            adds(&mut t, a, "for each artifact", "UU");
        }),
        ("Storm the Vault // Vault of Catlacan", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Storm the Vault");
            assert!(mtg_engine::dfc::transform(&mut t.g, s));
            t.g.recompute();
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            adds(&mut t, s, "for each artifact", "UUU");
        }),
        ("Barbed Sextant", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Barbed Sextant");
            let w = pay(&mut t, P0, "1");
            color(&mut t, P0, R);
            adds(&mut t, s, "any color", "R");
            assert!(all_tapped(&t, &w));
            assert!(t.in_graveyard(P0, "Barbed Sextant"), "sacrificed");
            assert_eq!(t.hand_size(P0), 0, "not yet");
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "draws at the next turn's upkeep");
        }),
        ("Astrolabe", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Astrolabe");
            let w = pay(&mut t, P0, "1");
            color(&mut t, P0, G);
            adds(&mut t, s, "two mana", "GG");
            assert!(all_tapped(&t, &w));
            assert!(t.in_graveyard(P0, "Astrolabe"));
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
        }),
        ("Ore-Rich Stalactite // Cosmium Catalyst", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ore-Rich Stalactite");
            adds(&mut t, s, "add {r}", "R");
            spend_only(
                &mut t,
                "Raging Goblin",
                "Lightning Bolt",
                &[Entity::Player(P1)],
            );
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
        }),
        ("Glittering Stockpile", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Glittering Stockpile");
            adds(&mut t, s, "stash counter", "R");
            assert_eq!(t.counters(s, "stash"), 1);
            assert!(t.on_battlefield(s));
        }),
        ("Flywheel Racer", || {
            let mut t = TestGame::new(2);
            let f = t.battlefield(P0, "Flywheel Racer");
            assert!(
                act(&mut t, P0, f, "any color", &[]).is_err(),
                "not a creature"
            );
            t.clear_answers();
            t.battlefield(P0, "March of the Machines");
            color(&mut t, P0, U);
            adds(&mut t, f, "any color", "U");
        }),
        (
            "The Emperor of Palamecia // The Lord Master of Hell",
            || {
                let mut t = TestGame::new(2);
                let e = t.battlefield(P0, "The Emperor of Palamecia");
                option(&mut t, P0, 1);
                adds(&mut t, e, "noncreature", "R");
                assert_eq!(options_asked(&t, P0)[0].len(), 2, "{{U}} or {{R}}");
                spend_only(
                    &mut t,
                    "Raging Goblin",
                    "Lightning Bolt",
                    &[Entity::Player(P1)],
                );
                t.resolve_all();
                assert_eq!(t.life(P1), 17);
            },
        ),
        ("Cabal Stronghold", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cabal Stronghold");
            let w = pay(&mut t, P0, "3");
            t.lands(P0, "Swamp", 2);
            t.battlefield(P0, "Watery Grave");
            t.battlefield(P1, "Swamp");
            tap_for(&mut t, s, "basic swamp");
            assert_eq!(pool_str(&t, P0), "BB", "two basic Swamps you control");
            let tapped =
                t.g.battlefield
                    .iter()
                    .filter(|id| {
                        **id != s && t.obj_now(**id).controller == P0 && t.obj_now(**id).tapped
                    })
                    .count();
            assert_eq!(tapped, w.len(), "three lands tapped for {{3}}");
        }),
        ("Lazotep Quarry", || {
            let mut t = TestGame::new(2);
            let q = t.battlefield(P0, "Lazotep Quarry");
            assert!(act(&mut t, P0, q, "sacrifice a creature: add", &[]).is_err());
            t.clear_answers();
            let b = t.battlefield(P0, "Grizzly Bears");
            color(&mut t, P0, W);
            adds(&mut t, q, "sacrifice a creature: add", "W");
            assert!(!t.on_battlefield(b) && t.in_graveyard(P0, "Grizzly Bears"));
        }),
        ("Phyrexian Tower", || {
            let mut t = TestGame::new(2);
            let q = t.battlefield(P0, "Phyrexian Tower");
            let b = t.battlefield(P0, "Grizzly Bears");
            adds(&mut t, q, "sacrifice", "BB");
            assert!(!t.on_battlefield(b));
        }),
        ("Tablet of Discovery", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Tablet of Discovery");
            adds(&mut t, s, "{r}{r}", "RR");
            spend_only(
                &mut t,
                "Goblin Piker",
                "Searing Spear",
                &[Entity::Player(P1)],
            );
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
            assert_eq!(pool_total(&t, P0), 0);
        }),
        ("Omen Hawker", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Omen Hawker");
            let stone = t.battlefield(P0, "Mind Stone");
            adds(&mut t, h, "activate abilities", "UC");
            assert!(!try_cast(&mut t, P0, "Merfolk of the Pearl Trident", &[]));
            act(&mut t, P0, stone, "draw", &[]).unwrap();
            t.resolve_all();
            assert_eq!(
                t.hand_size(P0),
                2,
                "drew (and the Merfolk is still in hand)"
            );
        }),
        ("Bleachbone Verge", || {
            verge("Bleachbone Verge", "W", "Plains", "Swamp")
        }),
        ("Blazemire Verge", || {
            verge("Blazemire Verge", "R", "Swamp", "Mountain")
        }),
        ("Riverpyre Verge", || {
            verge("Riverpyre Verge", "U", "Island", "Mountain")
        }),
        ("Gloomlake Verge", || {
            verge("Gloomlake Verge", "B", "Island", "Swamp")
        }),
        ("Hushwood Verge", || {
            verge("Hushwood Verge", "W", "Forest", "Plains")
        }),
        ("Thornspire Verge", || {
            verge("Thornspire Verge", "G", "Mountain", "Forest")
        }),
        ("Willowrush Verge", || {
            verge("Willowrush Verge", "G", "Forest", "Island")
        }),
        ("Floodfarm Verge", || {
            verge("Floodfarm Verge", "U", "Plains", "Island")
        }),
        ("Standing Stones", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Standing Stones");
            let w = pay(&mut t, P0, "1");
            color(&mut t, P0, U);
            adds(&mut t, s, "any color", "U");
            assert!(all_tapped(&t, &w) && t.obj_now(s).tapped);
            assert_eq!(t.life(P0), 19);
        }),
        ("Rofellos, Llanowar Emissary", || {
            let mut t = TestGame::new(2);
            let r = t.battlefield(P0, "Rofellos, Llanowar Emissary");
            t.lands(P0, "Forest", 3);
            t.battlefield(P1, "Forest");
            adds(&mut t, r, "for each forest", "GGG");
        }),
        ("Serra's Sanctum", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Serra's Sanctum");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P0, "March of the Machines");
            t.battlefield(P1, "Glorious Anthem");
            adds(&mut t, s, "enchantment", "WW");
        }),
        ("Untaidake, the Cloud Keeper", || {
            let mut t = TestGame::new(2);
            let u = t.battlefield(P0, "Untaidake, the Cloud Keeper");
            adds(&mut t, u, "legendary", "CC");
            assert_eq!(t.life(P0), 18);
            spend_only(&mut t, "Mind Stone", "Umezawa's Jitte", &[]);
            assert_eq!(pool_total(&t, P0), 0);
        }),
        ("Manaforge Cinder", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Manaforge Cinder");
            t.lands(P0, "Wastes", 4);
            for i in 0..3 {
                option(&mut t, P0, 1);
                assert!(act(&mut t, P0, m, "add", &[]).is_ok(), "activation {i}");
            }
            assert!(
                act(&mut t, P0, m, "add", &[]).is_err(),
                "no more than three times"
            );
            assert!(pool(&t, P0, R) >= 1 && pool(&t, P0, B) + pool(&t, P0, C) == 0);
        }),
        ("Overeager Apprentice", || {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Overeager Apprentice");
            assert!(
                act(&mut t, P0, a, "add", &[]).is_err(),
                "no card to discard"
            );
            t.clear_answers();
            t.hand(P0, "Grizzly Bears");
            adds(&mut t, a, "add", "BBB");
            assert!(
                t.in_graveyard(P0, "Grizzly Bears") && t.in_graveyard(P0, "Overeager Apprentice")
            );
        }),
        ("Ramos, Dragon Engine", || {
            let mut t = TestGame::new(2);
            let r = t.battlefield(P0, "Ramos, Dragon Engine");
            add_counters(&mut t, r, "+1/+1", 10);
            adds(&mut t, r, "add", "WWUUBBRRGG");
            assert_eq!(t.counters(r, "+1/+1"), 5);
            assert!(
                act(&mut t, P0, r, "add", &[]).is_err(),
                "only once each turn"
            );
        }),
        ("Gond Gate", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "Gond Gate");
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Gruul Guildgate");
            option(&mut t, P0, 1);
            adds(&mut t, g, "gate you control", "U");
            assert_eq!(
                options_asked(&t, P0)[0],
                vec!["W".to_string(), "U".to_string()]
            );
        }),
        ("Utopia Mycon", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Utopia Mycon");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, m, "sacrifice a saproling", &[]).is_err(),
                "no Saproling"
            );
            t.clear_answers();
            t.lands(P0, "Forest", 2);
            let s = t.hand(P0, "Saproling Migration");
            t.answer(
                P0,
                DecisionKind::OptionalCost,
                mtg_engine::decision::Answer::Bool(false),
            );
            t.cast(P0, s).go();
            t.resolve_all();
            assert_eq!(
                super::structure_seed_common::count_subtype(&t, P0, "Saproling"),
                2
            );
            color(&mut t, P0, B);
            adds(&mut t, m, "sacrifice a saproling", "B");
            assert_eq!(
                super::structure_seed_common::count_subtype(&t, P0, "Saproling"),
                1
            );
        }),
        ("Kaleidostone", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Kaleidostone");
            let w = pay(&mut t, P0, "5");
            adds(&mut t, k, "add", "WUBRG");
            assert!(all_tapped(&t, &w) && t.in_graveyard(P0, "Kaleidostone"));
        }),
        ("Haunted Screen", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Haunted Screen");
            option(&mut t, P0, 2);
            adds(&mut t, s, "pay 1 life", "R");
            assert_eq!(t.life(P0), 19);
            assert_eq!(options_asked(&t, P0)[0].len(), 3, "{{G}}, {{U}}, or {{R}}");
        }),
        ("Crypt of Agadeem", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Crypt of Agadeem");
            let w = pay(&mut t, P0, "2");
            t.graveyard(P0, "Vampire Nighthawk");
            t.graveyard(P0, "Gravedigger");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Doom Blade");
            t.graveyard(P1, "Gravedigger");
            tap_for(&mut t, c, "black creature card");
            assert!(all_tapped(&t, &w));
            assert_eq!(pool_str(&t, P0), "BB");
        }),
        ("Hydraulic Helper", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Hydraulic Helper");
            adds(&mut t, h, "nonartifact", "U");
            spend_only(
                &mut t,
                "Merfolk of the Pearl Trident",
                "Moonsnare Prototype",
                &[],
            );
        }),
        ("Spire of Industry", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Spire of Industry");
            t.battlefield(P1, "Ornithopter");
            assert!(
                act(&mut t, P0, s, "any color", &[]).is_err(),
                "you control no artifact"
            );
            t.clear_answers();
            t.battlefield(P0, "Ornithopter");
            color(&mut t, P0, G);
            adds(&mut t, s, "any color", "G");
            assert_eq!(t.life(P0), 19);
        }),
        ("Horizon of Progress", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Horizon of Progress");
            t.battlefield(P0, "Island");
            t.battlefield(P1, "Mountain");
            adds(&mut t, h, "any type", "U");
            assert_eq!(t.life(P0), 19);
            assert!(
                options_asked(&t, P0).is_empty(),
                "only {{U}}: the opponent's Mountain doesn't count"
            );
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Horizon of Progress");
            t.battlefield(P0, "Island");
            t.battlefield(P0, "Mountain");
            option(&mut t, P0, 1);
            adds(&mut t, h, "any type", "R");
            assert_eq!(
                options_asked(&t, P0),
                vec![vec!["U".to_string(), "R".to_string()]]
            );
        }),
        ("Raucous Audience", || {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Raucous Audience");
            t.battlefield(P1, "Craw Wurm");
            adds(&mut t, a, "add", "G");
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Raucous Audience");
            t.battlefield(P0, "Craw Wurm");
            adds(&mut t, a, "add", "GG");
        }),
        ("Knotvine Mystic", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Knotvine Mystic");
            let w = pay(&mut t, P0, "1");
            adds(&mut t, k, "add", "WRG");
            assert!(all_tapped(&t, &w));
        }),
        ("Crystalline Crawler", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Crystalline Crawler");
            assert!(act(&mut t, P0, c, "any color", &[]).is_err(), "no counter");
            t.clear_answers();
            add_counters(&mut t, c, "+1/+1", 2);
            color(&mut t, P0, W);
            adds(&mut t, c, "any color", "W");
            assert_eq!(t.counters(c, "+1/+1"), 1);
        }),
        ("Shrine of Boundless Growth", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shrine of Boundless Growth");
            add_counters(&mut t, s, "charge", 3);
            adds(&mut t, s, "for each charge", "CCC");
            assert!(t.in_graveyard(P0, "Shrine of Boundless Growth"));
        }),
        ("Kozilek's Translator", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Kozilek's Translator");
            adds(&mut t, k, "add", "C");
            assert_eq!(t.life(P0), 19);
            assert!(
                act(&mut t, P0, k, "add", &[]).is_err(),
                "only once each turn"
            );
        }),
        ("Crystal Quarry", || {
            let mut t = TestGame::new(2);
            let q = t.battlefield(P0, "Crystal Quarry");
            let w = pay(&mut t, P0, "5");
            adds(&mut t, q, "{w}{u}{b}{r}{g}", "WUBRG");
            assert!(all_tapped(&t, &w));
        }),
        ("Blood Celebrant", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Blood Celebrant");
            let s = pay(&mut t, P0, "B");
            color(&mut t, P0, G);
            adds(&mut t, c, "any color", "G");
            assert!(all_tapped(&t, &s));
            assert_eq!(t.life(P0), 19);
        }),
        ("Scorched Ruins", || {
            let mut t = TestGame::new(2);
            let r = t.battlefield(P0, "Scorched Ruins");
            adds(&mut t, r, "add", "CCCC");
        }),
        ("Shang-Chi, Master of Kung Fu", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shang-Chi, Master of Kung Fu");
            let w = t.battlefield(P0, "Parapet Watchers");
            let stone = t.battlefield(P0, "Mind Stone");
            color(&mut t, P0, U);
            adds(&mut t, s, "two mana", "UU");
            assert!(
                !try_cast(&mut t, P0, "Merfolk of the Pearl Trident", &[]),
                "not to cast spells"
            );
            assert!(
                act(&mut t, P0, stone, "draw", &[]).is_err(),
                "not on an artifact's ability"
            );
            t.clear_answers();
            assert_eq!(pool_total(&t, P0), 2);
            act(&mut t, P0, w, "+0/+1", &[]).unwrap();
            act(&mut t, P0, w, "+0/+1", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.pt(w), (2, 4), "spent on a creature's abilities");
            assert_eq!(pool_total(&t, P0), 0);
        }),
        ("Urza's Workshop", || {
            let mut t = TestGame::new(2);
            let w = t.battlefield(P0, "Urza's Workshop");
            t.battlefield(P0, "Urza's Mine");
            t.battlefield(P0, "Urza's Tower");
            t.battlefield(P1, "Urza's Mine");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P0, "Memnite");
            assert!(
                act(&mut t, P0, w, "for each urza", &[]).is_err(),
                "two artifacts"
            );
            t.clear_answers();
            t.battlefield(P0, "Sol Ring");
            adds(&mut t, w, "for each urza", "CCC");
        }),
        ("Slobad, Iron Goblin", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slobad, Iron Goblin");
            let stone = t.battlefield(P0, "Mind Stone");
            adds(&mut t, s, "sacrificed artifact", "RR");
            assert!(!t.on_battlefield(stone));
            spend_only(&mut t, "Goblin Piker", "Umezawa's Jitte", &[]);
        }),
        ("Vhal, Candlekeep Researcher", || {
            let mut t = TestGame::new(2);
            let v = t.battlefield(P0, "Vhal, Candlekeep Researcher");
            adds(&mut t, v, "toughness", "CCC");
            assert!(
                !try_cast(&mut t, P0, "Bottle Gnomes", &[]),
                "not on spells from your hand"
            );
            assert_eq!(pool_total(&t, P0), 3);
            // (Mind Stone's own mana can't pay this: its {T} is part of the cost.)
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, stone, "draw", &[]).unwrap();
            t.resolve_all();
            assert_eq!(pool_total(&t, P0), 2, "spent on an ability");
            assert_eq!(t.hand_size(P0), 2, "drew (the Gnomes are still in hand)");
        }),
        ("Moonsnare Prototype", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Moonsnare Prototype");
            t.battlefield(P1, "Grizzly Bears");
            assert!(
                act(&mut t, P0, m, "add", &[]).is_err(),
                "nothing else to tap"
            );
            t.clear_answers();
            let b = t.battlefield(P0, "Grizzly Bears");
            adds(&mut t, m, "add", "C");
            assert!(t.obj_now(b).tapped && t.obj_now(m).tapped);
        }),
        ("Krark-Clan Stoker", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Krark-Clan Stoker");
            let o = t.battlefield(P0, "Ornithopter");
            adds(&mut t, k, "sacrifice an artifact", "RR");
            assert!(!t.on_battlefield(o));
        }),
        ("Steelswarm Operator", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steelswarm Operator");
            adds(&mut t, s, "artifact spell", "U");
            spend_only(
                &mut t,
                "Merfolk of the Pearl Trident",
                "Moonsnare Prototype",
                &[],
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Steelswarm Operator");
            let stone = t.battlefield(P0, "Mind Stone");
            adds(&mut t, s, "artifact sources", "UU");
            assert!(
                !try_cast(&mut t, P0, "Moonsnare Prototype", &[]),
                "not to cast spells"
            );
            act(&mut t, P0, stone, "draw", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 2);
        }),
        ("The Great Henge", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "The Great Henge");
            adds(&mut t, h, "gain 2 life", "GG");
            assert_eq!(t.life(P0), 22);
        }),
        ("Composite Golem", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "Composite Golem");
            adds(&mut t, g, "add", "WUBRG");
            assert!(t.in_graveyard(P0, "Composite Golem"));
        }),
        ("Fanatic of Rhonas", || {
            let mut t = TestGame::new(2);
            // A 1/4: only with another creature of power 4 or greater you control.
            let f = t.battlefield(P0, "Fanatic of Rhonas");
            t.battlefield(P1, "Craw Wurm");
            assert!(act(&mut t, P0, f, "{g}{g}{g}{g}", &[]).is_err());
            t.clear_answers();
            t.battlefield(P0, "Craw Wurm");
            adds(&mut t, f, "{g}{g}{g}{g}", "GGGG");
        }),
        ("Gwenna, Eyes of Gaea", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "Gwenna, Eyes of Gaea");
            color(&mut t, P0, G);
            color(&mut t, P0, G);
            adds(&mut t, g, "creature spells", "GG");
            spend_only(&mut t, "Giant Growth", "Grizzly Bears", &[]);
        }),
        ("Nardole, Resourceful Cyborg", || {
            let mut t = TestGame::new(2);
            let n = t.battlefield(P0, "Nardole, Resourceful Cyborg");
            add_counters(&mut t, n, "+1/+1", 1);
            add_counters(&mut t, n, "charge", 1);
            adds(&mut t, n, "for each counter", "UU");
            spend_only(&mut t, "Merfolk Looter", "Think Twice", &[]);
        }),
        ("Séance Board", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Séance Board");
            add_counters(&mut t, s, "soul", 3);
            color(&mut t, P0, R);
            adds(&mut t, s, "soul counters", "RRR");
            spend_only(&mut t, "Gray Ogre", "Lightning Bolt", &[Entity::Player(P1)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 17);
        }),
        ("Skyshroud Elf", || {
            let mut t = TestGame::new(2);
            let e = t.battlefield(P0, "Skyshroud Elf");
            let w = pay(&mut t, P0, "1");
            option(&mut t, P0, 1);
            adds(&mut t, e, "{r} or {w}", "W");
            assert!(all_tapped(&t, &w) && !t.obj_now(e).tapped);
        }),
        ("Wirewood Channeler", || {
            let mut t = TestGame::new(2);
            let w = t.battlefield(P0, "Wirewood Channeler");
            t.battlefield(P0, "Elvish Mystic");
            t.battlefield(P1, "Elvish Mystic");
            t.battlefield(P0, "Grizzly Bears");
            color(&mut t, P0, U);
            adds(&mut t, w, "elves on the battlefield", "UUU");
        }),
        ("Shrine of the Forsaken Gods", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Shrine of the Forsaken Gods");
            t.lands(P0, "Forest", 5);
            assert!(
                act(&mut t, P0, s, "colorless spells", &[]).is_err(),
                "six lands"
            );
            t.clear_answers();
            t.battlefield(P0, "Forest");
            adds(&mut t, s, "colorless spells", "CC");
            for f in t.named_on_battlefield("Forest") {
                t.g.tap(f);
            }
            t.battlefield(P0, "Mountain");
            spend_only(&mut t, "Gray Ogre", "Mind Stone", &[]);
        }),
        ("Morselhoarder", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Morselhoarder");
            add_counters(&mut t, m, "-1/-1", 2);
            color(&mut t, P0, R);
            adds(&mut t, m, "any color", "R");
            assert_eq!(t.counters(m, "-1/-1"), 1);
            assert_eq!(t.pt(m), (5, 3));
        }),
        ("Conversion Apparatus", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Conversion Apparatus");
            t.g.players[0].counters.insert("energy".into(), 2);
            assert!(act(&mut t, P0, c, "three mana", &[]).is_err(), "two energy");
            t.clear_answers();
            t.g.players[0].counters.insert("energy".into(), 4);
            for ty in [W, U, U] {
                color(&mut t, P0, ty);
            }
            adds(&mut t, c, "three mana", "WUU");
            assert_eq!(
                t.g.player(P0).counters.get("energy").copied().unwrap_or(0),
                1
            );
        }),
        ("Cargo Ship", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Cargo Ship");
            adds(&mut t, s, "artifact spell", "C");
            t.answer(P0, DecisionKind::X, mtg_engine::decision::Answer::Number(1));
            assert!(
                !try_cast(&mut t, P0, "Endless One", &[]),
                "a nonartifact spell"
            );
            assert!(try_cast(&mut t, P0, "Wayfarer's Bauble", &[]));
            assert_eq!(pool_total(&t, P0), 0);
        }),
        ("Chromatic Orrery", || {
            let mut t = TestGame::new(2);
            let o = t.battlefield(P0, "Chromatic Orrery");
            adds(&mut t, o, "{c}{c}{c}{c}{c}", "CCCCC");
        }),
        ("Arbor Adherent", || {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Arbor Adherent");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Craw Wurm");
            color(&mut t, P0, B);
            adds(&mut t, a, "greatest toughness", "BBB");
        }),
        ("Hermitic Herbalist", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Hermitic Herbalist");
            color(&mut t, P0, U);
            color(&mut t, P0, U);
            adds(&mut t, h, "lesson", "UU");
            t.library_top(P0, "Forest");
            spend_only(&mut t, "Think Twice", "Environmental Sciences", &[]);
            assert_eq!(pool_total(&t, P0), 0);
            t.resolve_all();
            assert_eq!(t.life(P0), 22, "the Lesson resolved");
        }),
        ("The Grey Havens", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "The Grey Havens");
            t.graveyard(P0, "Isamaru, Hound of Konda");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Ragnar");
            adds(&mut t, h, "legendary creature cards", "W");
            assert!(
                options_asked(&t, P0).is_empty(),
                "only white: not the Bears, not the opponent's Ragnar"
            );
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "The Grey Havens");
            t.graveyard(P0, "Isamaru, Hound of Konda");
            t.graveyard(P0, "Ragnar");
            option(&mut t, P0, 2);
            adds(&mut t, h, "legendary creature cards", "G");
            assert_eq!(options_asked(&t, P0)[0], vec!["W", "U", "G"]);
        }),
        ("Verdant Eidolon", || {
            let mut t = TestGame::new(2);
            let e = t.battlefield(P0, "Verdant Eidolon");
            let f = pay(&mut t, P0, "G");
            color(&mut t, P0, U);
            adds(&mut t, e, "three mana", "UUU");
            assert!(all_tapped(&t, &f) && t.in_graveyard(P0, "Verdant Eidolon"));
        }),
        ("The Golden Throne", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "The Golden Throne");
            let b = t.battlefield(P0, "Grizzly Bears");
            for ty in [R, G, R] {
                color(&mut t, P0, ty);
            }
            adds(&mut t, g, "three mana", "RRG");
            assert!(!t.on_battlefield(b));
        }),
        ("Channeler Initiate", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Channeler Initiate");
            assert!(
                act(&mut t, P0, c, "any color", &[]).is_err(),
                "no -1/-1 counter"
            );
            t.clear_answers();
            add_counters(&mut t, c, "-1/-1", 3);
            color(&mut t, P0, B);
            adds(&mut t, c, "any color", "B");
            assert_eq!(t.counters(c, "-1/-1"), 2);
            assert_eq!(t.pt(c), (1, 2));
        }),
        ("Guildmages' Forum", || {
            let mut t = TestGame::new(2);
            let f = t.battlefield(P0, "Guildmages' Forum");
            pay(&mut t, P0, "1");
            color(&mut t, P0, W);
            adds(&mut t, f, "multicolored", "W");
            t.battlefield(P0, "Forest");
            let w = t.hand(P0, "Watchwolf");
            t.cast(P0, w).go();
            t.resolve_all();
            let wolf = t.named_on_battlefield("Watchwolf")[0];
            assert_eq!(
                t.counters(wolf, "+1/+1"),
                1,
                "enters with an additional counter"
            );
            assert_eq!(t.pt(wolf), (4, 4));
        }),
        ("Great Hall of the Citadel", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Great Hall of the Citadel");
            pay(&mut t, P0, "1");
            color(&mut t, P0, W);
            color(&mut t, P0, B);
            adds(&mut t, h, "legendary spells", "WB");
            assert!(
                !try_cast(&mut t, P0, "Savannah Lions", &[]),
                "not legendary"
            );
            assert!(try_cast(&mut t, P0, "Isamaru, Hound of Konda", &[]));
        }),
        ("Deathbloom Ritualist", || {
            let mut t = TestGame::new(2);
            let d = t.battlefield(P0, "Deathbloom Ritualist");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Doom Blade");
            t.graveyard(P1, "Gravedigger");
            color(&mut t, P0, G);
            adds(&mut t, d, "creature cards in your graveyard", "GG");
        }),
        ("Lavinia, Foil to Conspiracy", || {
            let mut t = TestGame::new(2);
            let l = t.battlefield(P0, "Lavinia, Foil to Conspiracy");
            assert!(
                act(&mut t, P0, l, "opponent's turn", &[]).is_err(),
                "your turn"
            );
            t.clear_answers();
            t.set_step(P1, Step::PrecombatMain);
            adds(&mut t, l, "opponent's turn", "CC");
        }),
        ("Black Tom Cassidy", || {
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Black Tom Cassidy");
            adds(&mut t, b, "mutant", "G");
            assert_eq!(t.life(P0), 20, "no other Mutant");
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Black Tom Cassidy");
            t.battlefield(P0, "Squirrelanoids");
            adds(&mut t, b, "mutant", "G");
            assert_eq!(t.life(P0), 21);
        }),
        ("Whisperer of the Wilds", || {
            let mut t = TestGame::new(2);
            let w = t.battlefield(P0, "Whisperer of the Wilds");
            t.battlefield(P1, "Craw Wurm");
            assert!(act(&mut t, P0, w, "{g}{g}", &[]).is_err());
            t.clear_answers();
            t.battlefield(P0, "Craw Wurm");
            adds(&mut t, w, "{g}{g}", "GG");
        }),
        ("Harvester Druid", || {
            let mut t = TestGame::new(2);
            let d = t.battlefield(P0, "Harvester Druid");
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Mountain");
            option(&mut t, P0, 1);
            adds(&mut t, d, "land you control could produce", "U");
            assert_eq!(options_asked(&t, P0)[0].len(), 2);
        }),
        ("Vessel of Volatility", || {
            let mut t = TestGame::new(2);
            let v = t.battlefield(P0, "Vessel of Volatility");
            let l = pay(&mut t, P0, "1R");
            adds(&mut t, v, "add", "RRRR");
            assert!(all_tapped(&t, &l) && t.in_graveyard(P0, "Vessel of Volatility"));
        }),
        ("Heartwood Crafter // Soul Tether", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "Heartwood Crafter");
            adds(&mut t, h, "from your hand", "C");
            assert!(!try_cast(&mut t, P0, "Wayfarer's Bauble", &[]));
            assert_eq!(pool_total(&t, P0), 1, "not spent on a spell from your hand");
            // (Mind Stone's own mana can't pay this: its {T} is part of the cost.)
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, stone, "draw", &[]).unwrap();
            t.resolve_all();
            assert_eq!(pool_total(&t, P0), 0, "spent on an ability");
            assert_eq!(t.hand_size(P0), 2);
        }),
        ("Priest of Yawgmoth", || {
            let mut t = TestGame::new(2);
            let p = t.battlefield(P0, "Priest of Yawgmoth");
            t.battlefield(P0, "Bottle Gnomes");
            adds(&mut t, p, "sacrificed artifact", "BBB");
            assert!(t.in_graveyard(P0, "Bottle Gnomes"));
        }),
        ("Crypt of the Eternals", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Crypt of the Eternals");
            pay(&mut t, P0, "1");
            option(&mut t, P0, 2);
            adds(&mut t, c, "{u}, {b}, or {r}", "R");
            assert_eq!(options_asked(&t, P0)[0].len(), 3);
        }),
        ("Sceptre of Eternal Glory", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Sceptre of Eternal Glory");
            t.lands(P0, "Forest", 2);
            t.battlefield(P0, "Island");
            t.battlefield(P1, "Forest");
            assert!(
                act(&mut t, P0, s, "three mana", &[]).is_err(),
                "two Forests"
            );
            t.clear_answers();
            t.battlefield(P0, "Forest");
            color(&mut t, P0, B);
            adds(&mut t, s, "three mana", "BBB");
        }),
        ("Pelargir Survivor", || {
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pelargir Survivor");
            color(&mut t, P0, R);
            adds(&mut t, s, "any color", "R");
            spend_only(&mut t, "Raging Goblin", "Lava Spike", &[Entity::Player(P1)]);
        }),
        ("Lys Alana Dignitary", || {
            let mut t = TestGame::new(2);
            let d = t.battlefield(P0, "Lys Alana Dignitary");
            t.graveyard(P1, "Elvish Mystic");
            t.graveyard(P0, "Grizzly Bears");
            assert!(act(&mut t, P0, d, "elf card", &[]).is_err());
            t.clear_answers();
            t.graveyard(P0, "Elvish Mystic");
            adds(&mut t, d, "elf card", "GG");
        }),
        ("Temple of the False God", || {
            let mut t = TestGame::new(2);
            let tm = t.battlefield(P0, "Temple of the False God");
            t.lands(P0, "Wastes", 3);
            assert!(act(&mut t, P0, tm, "add", &[]).is_err(), "four lands");
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            adds(&mut t, tm, "add", "CC");
        }),
        ("Iceberg", || {
            let mut t = TestGame::new(2);
            let i = t.battlefield(P0, "Iceberg");
            assert!(act(&mut t, P0, i, "add", &[]).is_err());
            t.clear_answers();
            add_counters(&mut t, i, "ice", 2);
            adds(&mut t, i, "add", "C");
            assert_eq!(t.counters(i, "ice"), 1);
        }),
        ("Apprentice Wizard", || {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Apprentice Wizard");
            let l = pay(&mut t, P0, "U");
            adds(&mut t, a, "add", "CCC");
            assert!(all_tapped(&t, &l));
        }),
        ("Grove of the Burnwillows", || {
            let mut t = TestGame::new(2);
            let g = t.battlefield(P0, "Grove of the Burnwillows");
            option(&mut t, P0, 1);
            adds(&mut t, g, "opponent gains", "G");
            assert_eq!((t.life(P0), t.life(P1)), (20, 21));
        }),
        ("Mox Jasper", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Mox Jasper");
            t.battlefield(P1, "Shivan Dragon");
            assert!(act(&mut t, P0, m, "any color", &[]).is_err());
            t.clear_answers();
            t.battlefield(P0, "Shivan Dragon");
            color(&mut t, P0, W);
            adds(&mut t, m, "any color", "W");
        }),
        ("Baldur's Gate", || {
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Baldur's Gate");
            pay(&mut t, P0, "2");
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P0, "Gruul Guildgate");
            t.battlefield(P1, "Gruul Guildgate");
            color(&mut t, P0, R);
            adds(&mut t, b, "other gates", "RR");
        }),
        ("The Notary Hobbits", || {
            let mut t = TestGame::new(2);
            let h = t.battlefield(P0, "The Notary Hobbits");
            t.battlefield(P1, "The Notary Hobbits");
            adds(&mut t, h, "halfling", "C");
        }),
        ("Mox Opal", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Mox Opal");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P1, "Memnite");
            assert!(
                act(&mut t, P0, m, "any color", &[]).is_err(),
                "two artifacts"
            );
            t.clear_answers();
            t.battlefield(P0, "Memnite");
            color(&mut t, P0, U);
            adds(&mut t, m, "any color", "U");
        }),
        ("Oasis Ritualist", || {
            let mut t = TestGame::new(2);
            let o = t.battlefield(P0, "Oasis Ritualist");
            color(&mut t, P0, W);
            adds(&mut t, o, "exert", "WW");
            assert!(t.obj_now(o).exerted && t.obj_now(o).tapped);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            assert!(t.obj_now(o).tapped, "an exerted creature doesn't untap");
        }),
        ("Turtle Lair", || {
            let mut t = TestGame::new(2);
            let l = t.battlefield(P0, "Turtle Lair");
            color(&mut t, P0, U);
            adds(&mut t, l, "ninja or turtle", "U");
            spend_only(&mut t, "Merfolk of the Pearl Trident", "Aegis Turtle", &[]);
            assert_eq!(pool_total(&t, P0), 0);
        }),
        ("Runaway Steam-Kin", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Runaway Steam-Kin");
            add_counters(&mut t, k, "+1/+1", 2);
            assert!(act(&mut t, P0, k, "add", &[]).is_err(), "two counters");
            t.clear_answers();
            add_counters(&mut t, k, "+1/+1", 1);
            adds(&mut t, k, "add", "RRR");
            assert_eq!(t.counters(k, "+1/+1"), 0);
        }),
        ("Tomb of Urami", || {
            let mut t = TestGame::new(2);
            let u = t.battlefield(P0, "Tomb of Urami");
            adds(&mut t, u, "ogre", "B");
            assert_eq!(t.life(P0), 19);
            let mut t = TestGame::new(2);
            let u = t.battlefield(P0, "Tomb of Urami");
            t.battlefield(P0, "Gray Ogre");
            adds(&mut t, u, "ogre", "B");
            assert_eq!(t.life(P0), 20, "you control an Ogre");
        }),
        ("Kyren Toy", || {
            let mut t = TestGame::new(2);
            let k = t.battlefield(P0, "Kyren Toy");
            add_counters(&mut t, k, "charge", 3);
            t.answer(P0, DecisionKind::X, mtg_engine::decision::Answer::Number(2));
            adds(&mut t, k, "plus one", "CCC");
            assert_eq!(t.counters(k, "charge"), 1);
        }),
        ("Cloudpost", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Cloudpost");
            t.battlefield(P0, "Glimmerpost");
            t.battlefield(P1, "Cloudpost");
            t.battlefield(P0, "Wastes");
            adds(&mut t, c, "locus", "CCC");
        }),
        ("Circle of Elders", || {
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Circle of Elders");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Craw Wurm");
            assert!(
                act(&mut t, P0, c, "total power", &[]).is_err(),
                "total power 5"
            );
            t.clear_answers();
            t.battlefield(P0, "Craw Wurm");
            adds(&mut t, c, "total power", "CCC");
        }),
        ("Petalmane Baku", || {
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Petalmane Baku");
            add_counters(&mut t, b, "ki", 3);
            pay(&mut t, P0, "1");
            t.answer(P0, DecisionKind::X, mtg_engine::decision::Answer::Number(2));
            color(&mut t, P0, U);
            adds(&mut t, b, "ki counters", "UU");
            assert_eq!(t.counters(b, "ki"), 1);
        }),
        ("Bolg's Company", || {
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Bolg's Company");
            t.battlefield(P0, "Grizzly Bears");
            assert!(
                act(&mut t, P0, b, "another goblin", &[]).is_err(),
                "no other Goblin"
            );
            t.clear_answers();
            let g = t.battlefield(P0, "Raging Goblin");
            adds(&mut t, b, "another goblin", "BR");
            assert!(!t.on_battlefield(g) && t.on_battlefield(b));
        }),
        ("Timeless Lotus", || {
            let mut t = TestGame::new(2);
            let l = t.battlefield(P0, "Timeless Lotus");
            adds(&mut t, l, "add", "WUBRG");
        }),
        ("Mage-Ring Network", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Mage-Ring Network");
            add_counters(&mut t, m, "storage", 3);
            t.answer(P0, DecisionKind::X, mtg_engine::decision::Answer::Number(2));
            adds(&mut t, m, "for each storage counter", "CC");
            assert_eq!(t.counters(m, "storage"), 1);
        }),
        ("Undermountain Adventurer", || {
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Undermountain Adventurer");
            adds(&mut t, a, "dungeon", "GG");
            let mut t = TestGame::new(2);
            let a = t.battlefield(P0, "Undermountain Adventurer");
            t.g.players[0].dungeons_completed = 1;
            t.g.players[0]
                .completed_dungeons
                .push("Lost Mine of Phandelver".into());
            adds(&mut t, a, "dungeon", "GGGGGG");
        }),
        ("Throne of Makindi", || {
            let mut t = TestGame::new(2);
            let m = t.battlefield(P0, "Throne of Makindi");
            assert!(act(&mut t, P0, m, "kicked", &[]).is_err());
            t.clear_answers();
            add_counters(&mut t, m, "charge", 1);
            color(&mut t, P0, G);
            adds(&mut t, m, "kicked", "GG");
            assert_eq!(t.counters(m, "charge"), 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let v = t.hand(P0, "Vines of Vastwood");
            assert!(
                t.cast(P0, v).kicked(false).target(b).try_go().is_err(),
                "not on an unkicked spell"
            );
            t.clear_answers();
            assert_eq!(pool_total(&t, P0), 2);
            t.cast(P0, v).kicked(true).target(b).go();
            assert_eq!(pool_total(&t, P0), 0);
            t.resolve_all();
            assert_eq!(t.pt(b), (6, 6), "kicked: +4/+4");
        }),
        ("Ugin's Labyrinth", || {
            let mut t = TestGame::new(2);
            let u = t.battlefield(P0, "Ugin's Labyrinth");
            adds(&mut t, u, "exiled with", "C");
            let mut t = TestGame::new(2);
            let crusher = t.hand(P0, "Ulamog's Crusher");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(crusher)]);
            let u = t.enter(P0, "Ugin's Labyrinth");
            t.resolve_all();
            assert!(t.in_exile("Ulamog's Crusher"), "imprinted");
            adds(&mut t, u, "exiled with", "CC");
        }),
    ];
    run_rows(rows);
}
