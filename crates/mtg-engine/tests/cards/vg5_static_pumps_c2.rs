//! Structure-coverage tests (item `verified-gap-5`): static abilities that change power and
//! toughness, part C, continued — Equipment that count or change types, max speed, lords
//! ("other ... you control"), characteristic-defining abilities and granted abilities — each
//! alone keeping a round-trip card from being verified. Each case checks the affected
//! objects, a decoy for every qualifier, and the end of the effect.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_static_pumps_c::{menace, to_blocks, ward};
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Answer;
use mtg_engine::designations::become_monarch;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use KeywordKind as K;

/// Whether `id` has every one of the subtypes `s` after recomputing characteristics.
fn subs(t: &mut TestGame, id: ObjectId, s: &[&str]) -> bool {
    t.g.recompute();
    s.iter().all(|s| t.obj_now(id).chars.has_subtype(s))
}

/// The colors of `id` after recomputing characteristics.
fn colors(t: &mut TestGame, id: ObjectId) -> Vec<Color> {
    t.g.recompute();
    t.obj_now(id).chars.colors.iter().collect()
}

fn attach(t: &mut TestGame, e: ObjectId, to: ObjectId) {
    assert!(t.g.attach(e, obj(to)));
    t.g.recompute();
}

fn speed(t: &mut TestGame, p: PlayerId, n: i32) {
    t.g.players[p.idx()].speed = Some(n as _);
    t.g.dirty = true;
}

#[test]
fn static_pumps_equipment_types() {
    cr!("301.5a", "604.2", "611.3b", "613.4c", "613.1d", "205.1b");
    cases(&[
        // "Equipped creature gets +2/+2 and is a Spider Hero in addition to its other types."
        ("Spider-Suit", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (2, 2)));
            assert!(subs(t, a, &["Spider", "Hero", "Bear"]));
            assert!(is_a(t, a, CardType::Creature));
            assert!(!subs(t, b, &["Spider"]) && !subs(t, b, &["Hero"]));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!subs(t, a, &["Spider"]) && !subs(t, a, &["Hero"]));
        }),
        // "Equipped creature gets +3/+2 and is a Warrior in addition to its other types."
        // (Job select)
        ("Warrior's Sword", |t, n| {
            let e = etb(t, P0, n);
            let hero = all_tokens(t, P0)[0];
            let a = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, hero), pt(t, a)), ((4, 3), (2, 2)));
            assert!(subs(t, hero, &["Hero", "Warrior"]) && !subs(t, a, &["Warrior"]));
            attach(t, e, a);
            assert_eq!((pt(t, hero), pt(t, a)), ((1, 1), (5, 4)));
            assert!(subs(t, a, &["Bear", "Warrior"]));
            assert!(subs(t, hero, &["Hero"]) && !subs(t, hero, &["Warrior"]));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!subs(t, a, &["Warrior"]));
        }),
        // "Equipped creature gets +2/+2 for each artifact you control and is an Artificer in
        // addition to its other types." (Job select)
        ("Machinist's Arsenal", |t, n| {
            t.battlefield(P1, "Sol Ring");
            let e = etb(t, P0, n);
            let hero = all_tokens(t, P0)[0];
            let a = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, hero), (3, 3), "the Equipment is the only artifact");
            t.battlefield(P0, "Sol Ring");
            assert_eq!(pt(t, hero), (5, 5));
            t.battlefield(P0, "Memnite");
            assert_eq!((pt(t, hero), pt(t, a)), ((7, 7), (2, 2)));
            assert!(subs(t, hero, &["Hero", "Artificer"]) && !subs(t, a, &["Artificer"]));
            attach(t, e, a);
            assert_eq!((pt(t, hero), pt(t, a)), ((1, 1), (8, 8)));
            assert!(subs(t, a, &["Bear", "Artificer"]));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!subs(t, a, &["Artificer"]));
        }),
        // "Equipped creature gets +1/+0, has flying, and is a Bird in addition to its other
        // types."
        ("Raven Wings", |t, n| {
            cr!("702.9b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let bat = t.battlefield(P1, "Dakmor Bat");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 2), (2, 2)));
            assert!(subs(t, a, &["Bird", "Bear"]) && !subs(t, b, &["Bird"]));
            declared(t, &[a, b]);
            assert!(!t.g.can_block(ground, a) && t.g.can_block(bat, a), "flying");
            assert!(t.g.can_block(ground, b));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!subs(t, a, &["Bird"]) && !kw(t, a, K::Flying));
        }),
        // "Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its
        // other colors and types."
        ("Angelic Armaments", |t, n| {
            cr!("702.9b", "105.3", "613.1e");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let bat = t.battlefield(P1, "Dakmor Bat");
            let e = on(t, n, a);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (2, 2)));
            assert_eq!(colors(t, a), [Color::White, Color::Green]);
            assert_eq!(colors(t, b), [Color::Green]);
            assert!(subs(t, a, &["Angel", "Bear"]) && !subs(t, b, &["Angel"]));
            declared(t, &[a, b]);
            assert!(!t.g.can_block(ground, a) && t.g.can_block(bat, a), "flying");
            assert!(t.g.can_block(ground, b));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
            assert_eq!(colors(t, a), [Color::Green]);
            assert!(!subs(t, a, &["Angel"]) && !kw(t, a, K::Flying));
        }),
        // "Equipped creature gets +2/+1, has ward {1}, and is a Knight in addition to its
        // other types." (Job select)
        ("Paladin's Arms", |t, n| {
            cr!("702.21a");
            let e = etb(t, P0, n);
            let hero = all_tokens(t, P0)[0];
            let a = t.battlefield(P0, "Hill Giant");
            assert_eq!((pt(t, hero), pt(t, a)), ((3, 2), (3, 3)));
            assert!(subs(t, hero, &["Hero", "Knight"]) && kw(t, hero, K::Ward));
            assert!(!subs(t, a, &["Knight"]) && !kw(t, a, K::Ward));
            attach(t, e, a);
            assert_eq!((pt(t, hero), pt(t, a)), ((1, 1), (5, 4)));
            assert!(subs(t, a, &["Giant", "Knight"]));
            assert!(!subs(t, hero, &["Knight"]) && !kw(t, hero, K::Ward));
            ward(t, a, 1);
            after_turn(t);
            kill(t, e);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!subs(t, a, &["Knight"]) && !kw(t, a, K::Ward));
        }),
        // "Equipped creature has base power and toughness 9/9 and has flying."
        ("Hulkbuster Armor", |t, n| {
            cr!("613.4b", "702.9b");
            let a = t.battlefield(P0, "Dwarven Trader");
            let b = t.battlefield(P0, "Dwarven Trader");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let bat = t.battlefield(P1, "Dakmor Bat");
            on(t, "Holy Strength", a);
            assert_eq!(pt(t, a), (2, 3));
            let e = on(t, n, a);
            assert_eq!(pt(t, a), (10, 11), "base 9/9, and Holy Strength's +1/+2");
            assert_eq!(pt(t, b), (1, 1));
            declared(t, &[a, b]);
            assert!(!t.g.can_block(ground, a) && t.g.can_block(bat, a), "flying");
            assert!(t.g.can_block(ground, b));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 3));
            assert!(!kw(t, a, K::Flying));
        }),
    ]);
}

#[test]
fn static_pumps_equipment_counts() {
    cr!("301.5a", "604.2", "611.3a", "613.4c");
    cases(&[
        // "Equipped creature gets +3/+0 as long as it's legendary." (Toralf's Hammer)
        ("Toralf, God of Fury", |t, n| {
            cr!("205.4a", "611.3b");
            t.lands(P0, "Mountain", 1);
            t.lands(P0, "Wastes", 1);
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Half(1)).go();
            t.resolve_all();
            let e = t.named_on_battlefield("Toralf's Hammer")[0];
            let isa = t.battlefield(P0, "Isamaru, Hound of Konda");
            let a = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, isa), (2, 2), "legendary, but not equipped");
            attach(t, e, a);
            assert_eq!(pt(t, a), (2, 2), "not legendary");
            let l = t.battlefield(P0, "Leyline of Singularity");
            assert_eq!((pt(t, a), pt(t, isa)), ((5, 2), (2, 2)), "legendary now");
            t.g.move_object(l, Zone::Exile, MoveCause::Effect, None);
            assert_eq!(pt(t, a), (2, 2));
            attach(t, e, isa);
            assert_eq!((pt(t, isa), pt(t, a)), ((5, 2), (2, 2)));
            kill(t, e);
            assert_eq!(pt(t, isa), (2, 2));
        }),
        // "Equipped creature gets +1/+1 for each Aura and Equipment attached to it and has
        // ward {2}."
        ("Thran Power Suit", |t, n| {
            cr!("702.21a", "611.3b");
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Cobbled Wings");
            on(t, "Cobbled Wings", b);
            on(t, "Flight", b);
            let e = on(t, n, a);
            assert_eq!(pt(t, a), (4, 4), "only itself is attached to it");
            on(t, "Cobbled Wings", a);
            assert_eq!(pt(t, a), (5, 5));
            let f = t.battlefield(P1, "Flight");
            attach(t, f, a);
            assert_eq!(pt(t, a), (6, 6), "an Aura, whoever controls it");
            assert_eq!(pt(t, b), (3, 3), "not the equipped creature");
            assert!(!kw(t, b, K::Ward));
            ward(t, a, 2);
            after_turn(t);
            kill(t, e);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, K::Ward));
        }),
        // "Equipped creature gets +1/+0 for each creature in your party and has menace."
        ("Ravager's Mace", |t, n| {
            cr!("700.8", "700.8a", "700.8b", "702.111b", "611.3b");
            ruling!("Ravager's Mace", "if you control a Cleric and a Cleric Wizard, the number of creatures in your party is two");
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Horned Turtle");
            let y = t.battlefield(P1, "Horned Turtle");
            t.battlefield(P1, "Canyon Minotaur");
            let e = on(t, n, a);
            assert_eq!(
                pt(t, a),
                (2, 2),
                "an opponent's Warrior isn't in your party"
            );
            let cleric = t.battlefield(P0, "Shrine Keeper");
            assert_eq!((pt(t, a), pt(t, cleric)), ((3, 2), (2, 2)));
            t.battlefield(P0, "Shrine Keeper");
            assert_eq!(pt(t, a), (3, 2), "one Cleric");
            t.battlefield(P0, "Shieldmage Elder");
            assert_eq!(pt(t, a), (4, 2), "a Cleric and a Cleric Wizard");
            let w = t.battlefield(P0, "Canyon Minotaur");
            assert_eq!(pt(t, a), (5, 2));
            t.battlefield(P0, "Triton Shorethief");
            assert_eq!(pt(t, a), (6, 2), "a full party");
            t.battlefield(P0, "Fugitive Wizard");
            assert_eq!(pt(t, a), (6, 2), "four at most");
            attach(t, e, w);
            assert_eq!(
                (pt(t, w), pt(t, a)),
                ((7, 3), (2, 2)),
                "the Warrior itself counts"
            );
            assert!(!kw(t, a, K::Menace));
            menace(t, w, x, y);
            kill(t, e);
            assert_eq!(pt(t, w), (3, 3));
            assert!(!kw(t, w, K::Menace));
        }),
        // "Equipped creature gets +1/+1 for each Swamp you control."
        ("Nightmare Lash", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, a);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Swamp");
            assert_eq!(pt(t, a), (2, 2), "a Forest; an opponent's Swamp");
            t.lands(P0, "Swamp", 2);
            t.battlefield(P0, "Badlands");
            assert_eq!(
                (pt(t, a), pt(t, b)),
                ((5, 5), (2, 2)),
                "any land that's a Swamp"
            );
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Equipped creature gets +X/+1, where X is the number of artifacts you control."
        // (Living weapon)
        ("Cranial Ram", |t, n| {
            t.lands(P1, "Sol Ring", 3);
            let e = etb(t, P0, n);
            let germ = all_tokens(t, P0)[0];
            assert_eq!(pt(t, germ), (1, 1), "a 0/0 with one artifact");
            t.battlefield(P0, "Sol Ring");
            let a = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, germ), pt(t, a)), ((2, 1), (2, 2)));
            t.battlefield(P0, "Memnite");
            attach(t, e, a);
            assert_eq!((pt(t, a), pt(t, germ)), ((5, 3), (0, 0)));
            kill(t, e);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Equipped creature has "Whenever this creature attacks or blocks, it gets +1/+1
        // until end of turn for each attacking creature.""
        ("Veteran's Armaments", |t, n| {
            cr!("508.3a", "509.3a", "608.2h", "514.2", "613.1f");
            let a = t.battlefield(P0, "Kami of Old Stone");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Dwarven Trader");
            let y = t.battlefield(P1, "Dwarven Trader");
            t.battlefield(P1, "Dwarven Trader");
            on(t, n, a);
            assert_eq!(pt(t, a), (1, 7));
            declared(t, &[a, b, c]);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 10), (2, 2)), "three attack");
            kill(t, c);
            assert_eq!(pt(t, a), (4, 10), "counted once, as the ability resolved");
            after_turn(t);
            assert_eq!(pt(t, a), (1, 7), "until end of turn");
            t.g.untap(a);
            t.g.untap(b);
            declare(t, &[(x, pl(P0)), (y, pl(P0))]);
            block(t, P0, &[(a, x), (b, y)]);
            t.advance_to(P1, Step::DeclareBlockers);
            t.resolve_all();
            assert!(t.g.is_blocking(a) && t.g.is_blocking(b));
            assert_eq!((pt(t, a), pt(t, b)), ((3, 9), (2, 2)), "two attack");
        }),
    ]);
}

#[test]
fn static_pumps_max_speed() {
    cr!("702.178a", "702.179e", "613.4c", "613.1f");
    cases(&[
        // "Max speed — This creature gets +1/+0."
        ("Nesting Bot", |t, n| {
            ruling!(
                "Nesting Bot",
                "A player “has max speed” if their speed is 4."
            );
            ruling!(
                "Nesting Bot",
                "Each player tracks their speed (or lack thereof) separately."
            );
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Memnite");
            speed(t, P1, 4);
            speed(t, P0, 3);
            assert_eq!(pt(t, c), (1, 1), "speed 3; an opponent has max speed");
            speed(t, P0, 4);
            assert_eq!((pt(t, c), pt(t, other)), ((2, 1), (1, 1)));
        }),
        // "Max speed — This creature gets +0/+1 and has vigilance."
        ("Swiftwing Assailant", |t, n| {
            cr!("702.20b");
            let c = t.battlefield(P0, n);
            let d = t.battlefield(P1, n);
            speed(t, P1, 4);
            speed(t, P0, 3);
            assert_eq!((pt(t, c), pt(t, d)), ((3, 3), (3, 4)));
            assert!(!kw(t, c, K::Vigilance) && kw(t, d, K::Vigilance));
            speed(t, P0, 4);
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, c), pt(t, b)), ((3, 4), (2, 2)));
            declared(t, &[c, b]);
            assert!(!tapped(t, c) && tapped(t, b), "vigilance");
        }),
    ]);
}

#[test]
fn static_pumps_lords() {
    cr!("604.2", "611.3a", "611.3b", "613.4c");
    cases(&[
        // "Mounts and Vehicles you control get +1/+1."
        ("Cloudspire Captain", |t, n| {
            cr!("301.7");
            let c = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Brightfield Mustang");
            let v = t.battlefield(P0, "Smuggler's Copter");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Brightfield Mustang");
            t.answer_choose(P0, &[obj(b)]);
            act(t, P0, v, "crew", &[]).unwrap();
            t.resolve_all();
            assert!(is_a(t, v, CardType::Creature));
            assert_eq!((pt(t, m), pt(t, v)), ((4, 4), (4, 4)));
            assert_eq!((pt(t, c), pt(t, b)), ((2, 3), (3, 3)), "neither");
            assert_eq!(pt(t, theirs), (3, 3), "an opponent's Mount");
            kill(t, c);
            assert_eq!((pt(t, m), pt(t, v)), ((3, 3), (3, 3)));
        }),
        // "Command Protocols — Other artifact creatures you control get +1/+0 and have
        // menace."
        ("Skorpekh Lord", |t, n| {
            cr!("702.111b", "613.1f");
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Hexplate Golem");
            let ring = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Memnite");
            let x = t.battlefield(P1, "Horned Turtle");
            let y = t.battlefield(P1, "Horned Turtle");
            assert_eq!((pt(t, a), pt(t, c)), ((6, 7), (3, 2)), "other");
            assert_eq!((pt(t, b), pt(t, theirs)), ((2, 2), (1, 1)));
            for id in [ring, b, theirs] {
                assert!(!kw(t, id, K::Menace));
            }
            menace(t, a, x, y);
            kill(t, c);
            assert_eq!(pt(t, a), (5, 7));
            assert!(!kw(t, a, K::Menace));
        }),
        // "Other creatures you control get +1/+1 and have trample and haste." (Ulvenwald
        // Behemoth)
        ("Ulvenwald Oddity", |t, n| {
            cr!("702.10b", "702.19b", "613.1f");
            let c = t.battlefield(P0, n);
            let a = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield_sick(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let x = t.battlefield(P1, "Muck Rats");
            assert_eq!(pt(t, a), (2, 2), "the front face doesn't");
            t.lands(P0, "Forest", 2);
            t.lands(P0, "Wastes", 5);
            act(t, P0, c, "transform", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.obj_now(c).chars.name, "Ulvenwald Behemoth");
            assert_eq!((pt(t, a), pt(t, c)), ((3, 3), (8, 8)), "other creatures");
            assert_eq!(pt(t, theirs), (2, 2));
            for id in [theirs, ring] {
                assert!(!kw(t, id, K::Trample) && !kw(t, id, K::Haste));
            }
            assert!(t.g.can_attack(a), "haste");
            to_blocks(t, &[a], &[(x, a)]);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 2]));
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "trample");
            kill(t, c);
            assert_eq!(pt(t, a), (2, 2));
            assert!(!kw(t, a, K::Trample) && !kw(t, a, K::Haste));
        }),
        // "Other creatures you control get +1/+0 for each Aura and Equipment attached to
        // Kellan."
        ("Kellan, the Fae-Blooded", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            on(t, "Cobbled Wings", a);
            on(t, "Flight", a);
            t.battlefield(P0, "Cobbled Wings");
            assert_eq!(pt(t, a), (2, 2), "none is attached to Kellan");
            on(t, "Cobbled Wings", c);
            assert_eq!(pt(t, a), (3, 2), "an Equipment");
            let f = t.battlefield(P1, "Flight");
            attach(t, f, c);
            assert_eq!(pt(t, a), (4, 2), "an Aura, whoever controls it");
            on(t, "Cobbled Wings", c);
            assert_eq!(pt(t, a), (5, 2));
            assert_eq!((pt(t, c), pt(t, theirs)), ((2, 2), (2, 2)));
            kill(t, c);
            assert_eq!(pt(t, a), (2, 2));
        }),
        // "Other Dinosaurs you control get +1/+1 and have vigilance and trample."
        ("Dinosaurs on a Spaceship", |t, n| {
            cr!("702.20b", "702.19b", "613.1f");
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Frenzied Raptor");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Frenzied Raptor");
            let x = t.battlefield(P1, "Muck Rats");
            assert_eq!((pt(t, a), pt(t, c)), ((5, 3), (7, 7)), "other");
            assert_eq!((pt(t, b), pt(t, theirs)), ((2, 2), (4, 2)));
            for id in [b, theirs] {
                assert!(!kw(t, id, K::Vigilance) && !kw(t, id, K::Trample));
            }
            to_blocks(t, &[a], &[(x, a)]);
            assert!(!tapped(t, a), "vigilance");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 4]));
            t.advance_to(P0, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.life(P1), 16, "trample");
            kill(t, c);
            assert_eq!(pt(t, a), (4, 2));
            assert!(!kw(t, a, K::Vigilance) && !kw(t, a, K::Trample));
        }),
        // "Other Dwarves you control get +1/+0 for each artifact token you control."
        ("Thorin, King of Durin's Folk", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Staunch Shieldmate");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Staunch Shieldmate");
            t.battlefield(P0, "Sol Ring");
            etb(t, P0, "Attended Knight");
            etb(t, P1, "Prosperous Pirates");
            assert_eq!(tokens(t, P1, "Treasure").len(), 2);
            assert_eq!(
                pt(t, a),
                (1, 3),
                "a nontoken artifact; a nonartifact token; an opponent's artifact tokens"
            );
            etb(t, P0, "Prosperous Pirates");
            assert_eq!(tokens(t, P0, "Treasure").len(), 2);
            assert_eq!((pt(t, a), pt(t, c)), ((3, 3), (4, 4)), "other Dwarves");
            assert_eq!((pt(t, b), pt(t, theirs)), ((2, 2), (1, 3)));
            kill(t, c);
            assert_eq!(pt(t, a), (1, 3));
        }),
        // "Other Kor creatures you control get +2/+2 for each Equipment attached to this
        // creature."
        ("Armament Master", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Cliffhaven Sell-Sword");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Cliffhaven Sell-Sword");
            on(t, "Flight", c);
            on(t, "Cobbled Wings", b);
            t.battlefield(P0, "Cobbled Wings");
            assert_eq!(pt(t, a), (3, 1), "an Aura; Equipment attached elsewhere");
            on(t, "Cobbled Wings", c);
            assert_eq!(pt(t, a), (5, 3));
            on(t, "Cobbled Wings", c);
            assert_eq!((pt(t, a), pt(t, c)), ((7, 5), (2, 2)), "other Kor");
            assert_eq!((pt(t, b), pt(t, theirs)), ((2, 2), (3, 1)));
            kill(t, c);
            assert_eq!(pt(t, a), (3, 1));
        }),
        // "Animal May-Ham — Other Spiders, Boars, Bats, Bears, Birds, Cats, Dogs, Frogs,
        // Jackals, Lizards, Mice, Otters, Rabbits, Raccoons, Rats, Squirrels, Turtles, and
        // Wolves you control get +1/+1."
        ("Spider-Ham, Peter Porker", |t, n| {
            let animals = [
                ("Spider", "Hitchclaw Recluse", (1, 4)),
                ("Boar", "Durkwood Boars", (4, 4)),
                ("Bat", "Dakmor Bat", (1, 1)),
                ("Bear", "Grizzly Bears", (2, 2)),
                ("Bird", "Royal Falcon", (1, 1)),
                ("Cat", "Sanctuary Cat", (1, 2)),
                ("Dog", "Thraben Purebloods", (3, 5)),
                ("Frog", "Witch's Familiar", (2, 3)),
                ("Jackal", "Trained Jackal", (1, 2)),
                ("Lizard", "Lagac Lizard", (3, 3)),
                ("Mouse", "Canyon Jerboa", (1, 2)),
                ("Otter", "Thieving Otter", (2, 2)),
                ("Rabbit", "Vizzerdrix", (6, 6)),
                ("Raccoon", "Cabaretti Initiate", (1, 2)),
                ("Rat", "Muck Rats", (1, 1)),
                ("Squirrel", "Scurrid Colony", (2, 2)),
                ("Turtle", "Horned Turtle", (1, 4)),
                ("Wolf", "Russet Wolves", (3, 3)),
            ];
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let mut mine = vec![];
            for (s, name, base) in animals {
                let a = t.battlefield(P0, name);
                let x = t.battlefield(P1, name);
                assert!(subs(t, a, &[s]), "{name} is a {s}");
                assert_eq!(pt(t, a), (base.0 + 1, base.1 + 1), "{s}");
                assert_eq!(pt(t, x), base, "an opponent's {s}");
                mine.push((a, base));
            }
            assert_eq!((pt(t, c), pt(t, other)), ((2, 2), (3, 3)));
            t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            for (a, base) in mine {
                assert_eq!(pt(t, a), base);
            }
        }),
        // "Other Spirit creatures you control get +1/+1 and have hexproof."
        ("Drogskol Captain", |t, n| {
            cr!("702.11b", "613.1f");
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Gnarled Mass");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Gnarled Mass");
            // (A Spirit, as it's every creature type, that isn't a creature.)
            let core = t.battlefield(P0, "Firdoch Core");
            assert_eq!((pt(t, a), pt(t, c)), ((4, 4), (2, 2)), "other");
            assert_eq!((pt(t, b), pt(t, theirs)), ((3, 3), (3, 3)));
            assert!(!kw(t, core, K::Hexproof));
            cast_resolve(t, P1, "Shock", &[obj(b)]);
            let o = target_choices(t, P1).pop().unwrap();
            assert!(!o.contains(&obj(a)), "hexproof");
            assert!([b, c, theirs].iter().all(|i| o.contains(&obj(*i))));
            cast_resolve(t, P0, "Giant Growth", &[obj(a)]);
            assert_eq!(pt(t, a), (7, 7), "you can target it");
            after_turn(t);
            kill(t, c);
            assert_eq!(pt(t, a), (3, 3));
            assert!(!kw(t, a, K::Hexproof));
        }),
        // "Other Villains you control get +2/+2 and have flying and haste."
        ("The Squadron Sinister", |t, n| {
            cr!("702.9b", "702.10b", "613.1f");
            let c = t.battlefield(P0, n);
            let a = t.battlefield_sick(P0, "Kingpin's Enforcers");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield_sick(P1, "Kingpin's Enforcers");
            let ground = t.battlefield(P1, "Hill Giant");
            let bat = t.battlefield(P1, "Dakmor Bat");
            assert_eq!((pt(t, a), pt(t, c)), ((4, 5), (5, 5)), "other");
            assert_eq!((pt(t, b), pt(t, theirs)), ((2, 2), (2, 3)));
            for id in [b, theirs] {
                assert!(!kw(t, id, K::Flying) && !kw(t, id, K::Haste));
            }
            assert!(t.g.can_attack(a) && !t.g.can_attack(b), "haste");
            declared(t, &[a]);
            assert!(!t.g.can_block(ground, a) && t.g.can_block(bat, a), "flying");
            kill(t, c);
            assert_eq!(pt(t, a), (2, 3));
            assert!(!kw(t, a, K::Flying) && !kw(t, a, K::Haste));
        }),
    ]);
}

#[test]
fn static_pumps_characteristic_defining() {
    cr!("604.3", "208.2a", "613.4a");
    cases(&[
        // "Cantivore's power and toughness are each equal to the number of enchantment cards
        // in all graveyards."
        ("Cantivore", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.hand(P0, n);
            t.graveyard(P0, "Glorious Anthem");
            t.battlefield(P0, "Flight");
            t.exile(P0, "Flight");
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Lightning Bolt");
            assert_eq!(
                pt(t, c),
                (1, 1),
                "one enchantment card; one in play, one in exile"
            );
            t.graveyard(P1, "Flight");
            t.graveyard(P1, "Nyxborn Brute");
            assert_eq!(
                pt(t, c),
                (3, 3),
                "every graveyard; an enchantment creature card"
            );
            assert_eq!(pt(t, h), (3, 3), "in every zone");
        }),
        // "Cognivore's power and toughness are each equal to the number of instant cards in
        // all graveyards."
        ("Cognivore", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.hand(P0, n);
            t.exile(P0, "Lightning Bolt");
            t.graveyard(P0, "Divination");
            t.graveyard(P1, "Flight");
            assert_eq!(pt(t, c), (0, 0), "a sorcery, an enchantment, one in exile");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P1, "Lightning Bolt");
            t.graveyard(P1, "Giant Growth");
            assert_eq!((pt(t, c), pt(t, h)), ((3, 3), (3, 3)));
        }),
        // "Drift of the Dead's power and toughness are each equal to the number of snow lands
        // you control."
        ("Drift of the Dead", |t, n| {
            cr!("205.4g");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Swamp");
            t.battlefield(P0, "Boreal Druid");
            t.battlefield(P1, "Snow-Covered Swamp");
            assert_eq!(
                pt(t, c),
                (0, 0),
                "a nonsnow land, a snow creature, an opponent's"
            );
            t.lands(P0, "Snow-Covered Swamp", 2);
            let f = t.battlefield(P0, "Snow-Covered Forest");
            assert_eq!(pt(t, c), (3, 3));
            alone(t, c);
            t.g.move_object(f, Zone::Graveyard(P0), MoveCause::Effect, None);
            assert_eq!(pt(t, c), (2, 2));
        }),
        // "Magnivore's power and toughness are each equal to the number of sorcery cards in
        // all graveyards."
        ("Magnivore", |t, n| {
            let c = t.battlefield(P0, n);
            let h = t.hand(P0, n);
            t.exile(P0, "Divination");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P1, "Flight");
            assert_eq!(pt(t, c), (0, 0), "an instant, an enchantment, one in exile");
            t.graveyard(P0, "Divination");
            t.graveyard(P0, "Lava Axe");
            t.graveyard(P1, "Divination");
            assert_eq!((pt(t, c), pt(t, h)), ((3, 3), (3, 3)));
        }),
        // "Soulless One's power and toughness are each equal to the number of Zombies on the
        // battlefield plus the number of Zombie cards in all graveyards."
        ("Soulless One", |t, n| {
            cr!("702.73a");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.graveyard(P0, "Grizzly Bears");
            t.exile(P0, "Scathe Zombies");
            assert_eq!(pt(t, c), (1, 1), "itself");
            t.battlefield(P0, "Scathe Zombies");
            t.battlefield(P1, "Scathe Zombies");
            assert_eq!(pt(t, c), (3, 3), "Zombies any player controls");
            alone(t, c);
            t.graveyard(P0, "Scathe Zombies");
            t.graveyard(P1, "Scathe Zombies");
            t.graveyard(P1, "Nameless Inversion");
            assert_eq!(pt(t, c), (6, 6), "and Zombie cards, a noncreature one too");
            let h = t.hand(P0, n);
            assert_eq!(pt(t, h), (6, 6), "in every zone");
        }),
        // "Domain — Territorial Maro's power and toughness are each equal to twice the number
        // of basic land types among lands you control."
        ("Territorial Maro", |t, n| {
            cr!("305.6");
            ruling!("Territorial Maro", "Domain abilities count the number of basic land types among lands you control, not how many lands you control or how many of any type.");
            ruling!(
                "Territorial Maro",
                "Land types other than basic land types (such as Desert)"
            );
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Desert");
            t.battlefield(P1, "Island");
            assert_eq!(pt(t, c), (0, 0), "a Desert; an opponent's Island");
            t.lands(P0, "Forest", 3);
            assert_eq!(pt(t, c), (2, 2), "one type");
            t.battlefield(P0, "Badlands");
            assert_eq!(pt(t, c), (6, 6), "Forest, Swamp and Mountain");
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Island");
            assert_eq!(pt(t, c), (10, 10));
        }),
    ]);
}

#[test]
fn static_pumps_granted_to_a_type() {
    cr!("604.2", "613.1f", "514.2");
    cases(&[
        // "Sliver creatures you control have "When this creature enters, Slivers you control
        // get +1/+1 until end of turn if you're the monarch. Otherwise, you become the
        // monarch.""
        ("Regal Sliver", |t, n| {
            cr!("603.6a", "611.2c", "726.1", "726.3");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            assert_eq!(t.g.monarch, None);
            let r = etb(t, P0, n);
            assert_eq!(t.g.monarch, Some(P0), "you become the monarch");
            assert_eq!(pt(t, r), (3, 3), "and nothing else");
            let m = etb(t, P0, "Metallic Sliver");
            assert_eq!((pt(t, r), pt(t, m)), ((4, 4), (2, 2)));
            assert_eq!((pt(t, b), pt(t, theirs)), ((2, 2), (1, 1)));
            let late = t.battlefield(P0, "Metallic Sliver");
            assert_eq!(
                pt(t, late),
                (1, 1),
                "it wasn't there as the ability resolved"
            );
            // A creature that isn't a Sliver, or isn't yours, doesn't have the ability.
            etb(t, P0, "Grizzly Bears");
            let x = etb(t, P1, "Metallic Sliver");
            assert_eq!(t.g.monarch, Some(P0));
            assert_eq!((pt(t, r), pt(t, x)), ((4, 4), (1, 1)));
            after_turn(t);
            assert_eq!((pt(t, r), pt(t, m)), ((3, 3), (1, 1)), "until end of turn");
            // Another player is the monarch.
            become_monarch(&mut t.g, P1);
            etb(t, P0, "Firdoch Core");
            assert_eq!(t.g.monarch, Some(P1), "a Sliver that isn't a creature");
            etb(t, P0, "Metallic Sliver");
            assert_eq!(t.g.monarch, Some(P0));
            assert_eq!(pt(t, r), (3, 3));
            // Without Regal Sliver.
            kill(t, r);
            become_monarch(&mut t.g, P1);
            etb(t, P0, "Metallic Sliver");
            assert_eq!(t.g.monarch, Some(P1));
        }),
        // "Squirrels you control have "{T}: Target Squirrel gets +2/+2 and gains trample until
        // end of turn. Activate only as a sorcery.""
        ("The Odd Acorn Gang", |t, n| {
            cr!("602.5d", "115.1");
            let activated = |t: &mut TestGame, id: ObjectId| {
                t.g.recompute();
                let o = t.obj_now(id);
                o.chars
                    .abilities
                    .iter()
                    .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
                    .count()
            };
            let g = t.battlefield(P0, n);
            let s = t.battlefield(P0, "Squirrelanoids");
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Squirrelanoids");
            assert_eq!(activated(t, g), 1, "itself a Squirrel you control");
            assert_eq!(activated(t, s), 1);
            assert_eq!((activated(t, b), activated(t, x)), (0, 0));
            act(t, P0, s, "target squirrel", &[obj(x)]).unwrap();
            assert!(tapped(t, s), "{{T}}");
            offers(t, &[obj(x), obj(s), obj(g)], &[obj(b)]);
            assert!(
                act(t, P0, g, "target squirrel", &[obj(s)]).is_err(),
                "only as a sorcery: the stack isn't empty"
            );
            t.clear_answers();
            t.resolve_all();
            assert_eq!((pt(t, x), pt(t, s)), ((3, 3), (1, 1)));
            assert!(!kw(t, s, K::Trample));
            works(t, x, &[K::Trample]);
            act(t, P0, g, "target squirrel", &[obj(s)]).unwrap();
            t.resolve_all();
            assert_eq!(pt(t, s), (3, 3));
            after_turn(t);
            assert_eq!(pt(t, x), (1, 1), "until end of turn");
            assert!(!kw(t, x, K::Trample));
            t.set_step(P1, Step::PrecombatMain);
            t.g.untap(s);
            assert!(
                act(t, P0, s, "target squirrel", &[obj(s)]).is_err(),
                "an opponent's turn"
            );
            t.clear_answers();
            kill(t, g);
            assert_eq!(activated(t, s), 0);
        }),
    ]);
}
