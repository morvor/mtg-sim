//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that change power
//! and toughness until end of turn when a creature is exploited or turned face up, attacks
//! or becomes blocked, each alone keeping a round-trip card from being verified. Each case
//! counts what triggers for the event and for near misses differing in one quality, checks
//! every candidate's power and toughness, and the end of the effect.

use super::vg4h_common::*;

#[test]
fn pumps_when_it_exploits_a_creature() {
    cr!("702.110a", "702.110b", "603.2", "611.2a", "611.2c", "514.2");
    cases(&[
        // "Exploit"
        // "When this creature exploits a creature, creatures your opponents control get -1/-1
        // until end of turn."
        ("Minister of Pain", |t, n| {
            *t = TestGame::new(3);
            let m = t.battlefield(P0, "Memnite");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let g = t.battlefield(P2, "Hill Giant");
            t.battlefield(P1, "Memnite");
            let land = t.battlefield(P1, "Mishra's Factory");
            t.answer_choose(P0, &[]);
            let p = enters(t, P0, n, 1);
            assert!(exactly(&last_offered(t), &[obj(m), obj(b), obj(p)]));
            assert_eq!(pts(t, [ox, g, p]), [(2, 4), (3, 3), (2, 3)], "declined");
            t.answer_choose(P0, &[obj(m)]);
            let p2 = t.enter(P0, n);
            stacked(t, 1, "it entered");
            t.resolve();
            assert_eq!(t.zone(m), Zone::Graveyard(P0));
            stacked(t, 1, "it exploited a creature");
            t.resolve_all();
            assert_eq!(count_named(t, P1, "Memnite"), 0, "a 0/0");
            assert_eq!(pts(t, [b, p, p2]), [(2, 2), (2, 3), (2, 3)]);
            let late = t.battlefield(P1, "Pillarfield Ox");
            assert_eq!(t.pt(late), (2, 4));
            wakes_unchanged(t, land);
            wear_off(t, &[(ox, (1, 3), (2, 4), &[]), (g, (2, 2), (3, 3), &[])]);
            // Another creature's exploit ability: only that creature's own ability triggers.
            next_main(t, P0);
            t.answer_choose(P0, &[obj(b)]);
            aim(t, late);
            t.enter(P0, "Silumgar Butcher");
            stacked(t, 1, "it entered");
            t.resolve();
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            stacked(t, 1, "Silumgar Butcher exploited a creature");
            t.g.counter(*t.g.stack.last().unwrap(), None);
            // It can exploit itself.
            ruling!("Minister of Pain", "You can sacrifice the creature with exploit if it’s still on the battlefield. This will cause its other ability to trigger.");
            let p3 = t.enter(P0, n);
            t.answer_choose(P0, &[obj(p3)]);
            stacked(t, 1, "it entered");
            t.resolve();
            assert_eq!(t.zone(p3), Zone::Graveyard(P0));
            stacked(t, 1, "it exploited itself");
            t.resolve_all();
            assert_eq!(pts(t, [ox, g]), [(1, 3), (2, 2)]);
            // It isn't on the battlefield when the exploit ability resolves.
            ruling!("Minister of Pain", "Because the creature with exploit isn’t on the battlefield, its other triggered ability won’t trigger.");
            next_main(t, P0);
            let food = t.battlefield(P0, "Memnite");
            t.answer_choose(P0, &[obj(food)]);
            let p4 = t.enter(P0, n);
            stacked(t, 1, "it entered");
            t.g.move_object(p4, Zone::Exile, MoveCause::Effect, None);
            t.resolve();
            assert_eq!(t.zone(food), Zone::Graveyard(P0));
            stacked(t, 0, "it wasn't on the battlefield");
            assert_eq!(pts(t, [ox, g]), [(2, 4), (3, 3)]);
        }),
    ]);
}

#[test]
fn pumps_a_group_when_it_is_turned_face_up() {
    cr!("702.37e", "708.8", "603.2", "611.2a", "611.2c", "514.2");
    cases(&[
        // "When this creature is turned face up, Beast creatures you control get +3/+0 until
        // end of turn."
        ("Bloodstoke Howler", |t, n| {
            ruling!("Bloodstoke Howler", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_itself_turned_up(n);
            let a = t.battlefield(P0, "Leatherback Baloth");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Rumbling Baloth");
            // It has every creature type, but isn't a creature.
            let core = t.battlefield(P0, "Firdoch Core");
            let h = face_down(t, n, K::Morph, 0);
            let up = [
                "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Mountain",
            ];
            turn_up(t, P0, h, &up, 1);
            assert_eq!(t.pt(h), (3, 4));
            t.resolve_all();
            let late = t.battlefield(P0, "Leatherback Baloth");
            assert_eq!(pts(t, [b, theirs, late]), [(2, 2), (4, 4), (4, 5)]);
            wakes_unchanged(t, core);
            wear_off(t, &[(h, (6, 4), (3, 4), &[]), (a, (7, 5), (4, 5), &[])]);
        }),
        // "Morph {X}{B}{B}"
        // "When this creature is turned face up, all creatures get -X/-X until end of turn."
        ("Bane of the Living", |t, n| {
            cr!("702.37f", "704.5f");
            ruling!(
                "Bane of the Living",
                "The X in the ability has the same value as the X paid in the Morph ability."
            );
            ruling!("Bane of the Living", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            let (game, bane) = only_when_itself_turned_up(n);
            assert_eq!(game.pt(bane), (4, 3), "no X was paid: X is 0");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let land = t.battlefield(P1, "Mishra's Factory");
            let f = face_down(t, n, K::Morph, 0);
            t.answer(P0, DecisionKind::X, Answer::Number(2));
            turn_up(t, P0, f, &["Wastes", "Wastes", "Swamp", "Swamp"], 1);
            assert_eq!(t.pt(f), (4, 3));
            t.resolve_all();
            assert!(!t.on_battlefield(b), "a 0/0");
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!(t.pt(late), (3, 3));
            wakes_unchanged(t, land);
            wear_off(
                t,
                &[
                    (f, (2, 1), (4, 3), &[]),
                    (g, (1, 1), (3, 3), &[]),
                    (w, (4, 2), (6, 4), &[]),
                ],
            );
        }),
        // "When this creature is turned face up, creatures of the creature type of your choice
        // get +2/+2 and gain trample until end of turn."
        ("Tribal Forcemage", |t, n| {
            cr!("205.3m", "702.19b");
            ruling!("Tribal Forcemage", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_itself_turned_up(n);
            let g = t.battlefield(P0, "Goblin Piker");
            let elf = t.battlefield(P0, "Elvish Ranger");
            let theirs = t.battlefield(P1, "Goblin Assailant");
            // It has every creature type, but isn't a creature.
            let core = t.battlefield(P0, "Firdoch Core");
            let f = face_down(t, n, K::Morph, 0);
            turn_up(t, P0, f, &["Wastes", "Forest"], 1);
            t.answer(
                P0,
                DecisionKind::Option,
                Answer::Index(creature_type("Goblin")),
            );
            t.resolve_all();
            let opts = last_options(t);
            assert_eq!(opts[creature_type("Goblin")], "Goblin");
            assert_eq!(pts(t, [f, elf]), [(1, 1), (4, 1)]);
            assert!(!kw(t, f, K::Trample) && !kw(t, elf, K::Trample));
            let late = t.battlefield(P0, "Goblin Piker");
            assert_eq!(t.pt(late), (2, 1));
            wakes_unchanged(t, core);
            let ape = t.battlefield(P1, "Grizzly Bears");
            combat(t, &[(g, pl(P1))], &[(ape, g)]);
            assert_eq!(lives(t), [20, 18], "4 damage to a 2/2 with trample");
            wear_off(
                t,
                &[
                    (g, (4, 3), (2, 1), &[K::Trample]),
                    (theirs, (4, 4), (2, 2), &[K::Trample]),
                ],
            );
        }),
        // "When this creature is turned face up, creatures you control get +0/+2 until end of
        // turn."
        ("Defender of the Order", |t, n| {
            ruling!("Defender of the Order", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_itself_turned_up(n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Mishra's Factory");
            let f = face_down(t, n, K::Morph, 0);
            turn_up(t, P0, f, &["Plains", "Plains"], 1);
            t.resolve_all();
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [theirs, late]), [(2, 2), (2, 2)]);
            wakes_unchanged(t, land);
            wear_off(t, &[(f, (2, 6), (2, 4), &[]), (b, (2, 4), (2, 2), &[])]);
        }),
        // "When this creature is turned face up, creatures you control get +2/+2 until end of
        // turn."
        ("Master of Pearls", |t, n| {
            only_when_itself_turned_up(n);
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Mishra's Factory");
            let f = face_down(t, n, K::Morph, 0);
            turn_up(
                t,
                P0,
                f,
                &["Wastes", "Wastes", "Wastes", "Plains", "Plains"],
                1,
            );
            t.resolve_all();
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [theirs, late]), [(2, 2), (2, 2)]);
            wakes_unchanged(t, land);
            wear_off(t, &[(f, (4, 4), (2, 2), &[]), (g, (5, 5), (3, 3), &[])]);
        }),
    ]);
}

#[test]
fn pumps_one_creature_when_it_is_turned_face_up() {
    cr!("702.37e", "708.8", "603.2", "611.2a", "514.2");
    cases(&[
        // "When this creature is turned face up, it gets +6/+6 and gains trample until end of
        // turn. You skip your next turn."
        ("Unstable Hulk", |t, n| {
            cr!("614.10", "614.10a", "702.19b");
            ruling!("Unstable Hulk", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_itself_turned_up(n);
            let f = face_down(t, n, K::Morph, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            next_main(t, P0);
            attack_as(t, &[(f, pl(P1))], 0);
            block_n(t, &[(g, f)], 0);
            let up = ["Wastes", "Wastes", "Wastes", "Mountain", "Mountain"];
            turn_up(t, P0, f, &up, 1);
            assert_eq!(t.pt(f), (2, 2));
            t.resolve_all();
            assert_eq!(t.pt(b), (2, 2));
            end_combat(t);
            assert_eq!(lives(t), [20, 15], "8 damage to a 3/3 with trample");
            wears_off(t, f, (8, 8), (2, 2), &[K::Trample]);
            // P0's next turn is skipped, and only that one.
            let mut order = vec![];
            for _ in 0..4 {
                t.advance_to_step(Step::PrecombatMain);
                order.push(t.g.turn.active);
                t.advance_to_step(Step::End);
            }
            assert_eq!(order, [P1, P1, P0, P1]);
        }),
        // "When this creature is turned face up, target creature gets +3/+3 until end of
        // turn."
        ("Patron of the Wild", |t, n| {
            cr!("115.1d", "603.3d");
            ruling!("Patron of the Wild", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_itself_turned_up(n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            let f = face_down(t, n, K::Morph, 0);
            aim(t, theirs);
            turn_up(t, P0, f, &["Wastes", "Wastes", "Forest"], 1);
            only_targets(t, &[b, theirs, f]);
            t.resolve_all();
            assert_eq!(pts(t, [b, f]), [(2, 2), (1, 1)]);
            wears_off(t, theirs, (5, 5), (2, 2), &[]);
        }),
        // "When this creature is turned face up, target creature gets -3/-3 until end of
        // turn."
        ("Aphetto Exterminator", |t, n| {
            cr!("115.1d", "603.3d");
            ruling!("Aphetto Exterminator", "The trigger occurs when you use the Morph ability to turn the card face up, or when an effect turns it face up. It will not trigger on being revealed or on leaving the battlefield.");
            only_when_itself_turned_up(n);
            let w = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Sol Ring");
            let f = face_down(t, n, K::Morph, 0);
            aim(t, theirs);
            turn_up(t, P0, f, &["Wastes", "Wastes", "Wastes", "Swamp"], 1);
            only_targets(t, &[w, theirs, f]);
            t.resolve_all();
            assert_eq!(pts(t, [w, f]), [(6, 4), (3, 1)]);
            wears_off(t, theirs, (3, 1), (6, 4), &[]);
        }),
    ]);
}

#[test]
fn pumps_a_creature_that_becomes_blocked() {
    cr!("509.3c", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever a Beast becomes blocked, it gets +1/+1 until end of turn for each creature
        // blocking it."
        ("Berserk Murlodont", |t, n| {
            cr!("608.2h");
            // An unblocked Beast, one blocked by two creatures, and a blocked Bear.
            let m = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Leatherback Baloth");
            let b = t.battlefield(P0, "Grizzly Bears");
            let (x, y, z) = (
                t.battlefield(P1, "Yoked Ox"),
                t.battlefield(P1, "Yoked Ox"),
                t.battlefield(P1, "Yoked Ox"),
            );
            attack_as(t, &[(m, pl(P1)), (a, pl(P1)), (b, pl(P1))], 0);
            block_n(t, &[(x, a), (y, a), (z, b)], 1);
            t.resolve_all();
            assert_eq!(pts(t, [m, b]), [(3, 3), (2, 2)]);
            wears_off(t, a, (6, 7), (4, 5), &[]);
            // An opponent's Beast; one of its two blockers is gone as the ability resolves.
            let theirs = t.battlefield(P1, "Rumbling Baloth");
            let (p, q) = (t.battlefield(P0, "Yoked Ox"), t.battlefield(P0, "Yoked Ox"));
            t.advance_to(P1, Step::PrecombatMain);
            attack_as(t, &[(theirs, pl(P0))], 0);
            block_n(t, &[(p, theirs), (q, theirs)], 1);
            moves(t, q, Zone::Exile);
            assert_eq!(t.pt(m), (3, 3));
            wears_off(t, theirs, (5, 5), (4, 4), &[]);
        }),
        // "Whenever a Rat you control becomes blocked, it gets +2/+0 until end of turn."
        ("Tattered Ratter", |t, n| {
            let r = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Gutter Skulk");
            let free = t.battlefield(P0, "Muck Rats");
            let theirs = t.battlefield(P1, "Gutter Skulk");
            let (x, y, z) = (
                t.battlefield(P1, "Yoked Ox"),
                t.battlefield(P1, "Yoked Ox"),
                t.battlefield(P1, "Yoked Ox"),
            );
            attack_as(t, &[(r, pl(P1)), (a, pl(P1)), (free, pl(P1))], 0);
            block_n(t, &[(x, a), (y, a), (z, r)], 1);
            t.resolve_all();
            assert_eq!(pts(t, [r, free]), [(2, 2), (1, 1)]);
            wears_off(t, a, (4, 2), (2, 2), &[]);
            let ox = t.battlefield(P0, "Yoked Ox");
            t.advance_to(P1, Step::PrecombatMain);
            attack_as(t, &[(theirs, pl(P0))], 0);
            block_n(t, &[(ox, theirs)], 0);
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "Whenever a creature you control becomes blocked, it gets +0/+5 until end of turn."
        ("Unstoppable Ash", |t, n| {
            let ash = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Hill Giant");
            let free = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let (x, y, z) = (
                t.battlefield(P1, "Yoked Ox"),
                t.battlefield(P1, "Yoked Ox"),
                t.battlefield(P1, "Yoked Ox"),
            );
            attack_as(t, &[(ash, pl(P1)), (a, pl(P1)), (free, pl(P1))], 0);
            block_n(t, &[(x, a), (y, a), (z, ash)], 2);
            t.resolve_all();
            assert_eq!(pts(t, [free, x]), [(3, 3), (0, 4)]);
            wear_off(t, &[(ash, (5, 10), (5, 5), &[]), (a, (3, 8), (3, 3), &[])]);
            let ox = t.battlefield(P0, "Yoked Ox");
            t.advance_to(P1, Step::PrecombatMain);
            attack_as(t, &[(theirs, pl(P0))], 0);
            block_n(t, &[(ox, theirs)], 0);
            assert_eq!(pts(t, [theirs, ox]), [(3, 3), (0, 4)]);
        }),
    ]);
}

#[test]
fn pumps_an_attacking_creature() {
    cr!("508.3a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever a Dragon you control attacks, creatures you control get +1/+0 until end of
        // turn."
        ("Kolaghan, the Storm's Fury", |t, n| {
            cr!("611.2c");
            let k = t.battlefield(P0, n);
            let d = t.battlefield(P0, "Chardalyn Dragon");
            let home = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Chardalyn Dragon");
            let land = t.battlefield(P0, "Mishra's Factory");
            set_life(t, P1, 100);
            attacks(t, &[b], 0);
            assert_eq!(pts(t, [k, b]), [(4, 5), (2, 2)]);
            next_main(t, P0);
            attacks(t, &[k, b], 1);
            assert_eq!(pts(t, [k, b, home]), [(5, 5), (3, 2), (4, 3)]);
            next_main(t, P0);
            attacks(t, &[k, d], 2);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [late, theirs]), [(2, 2), (4, 4)]);
            wakes_unchanged(t, land);
            wear_off(
                t,
                &[
                    (k, (6, 5), (4, 5), &[]),
                    (d, (6, 4), (4, 4), &[]),
                    (home, (5, 3), (3, 3), &[]),
                    (b, (4, 2), (2, 2), &[]),
                ],
            );
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(pts(t, [k, theirs]), [(4, 5), (4, 4)]);
        }),
        // "Whenever a Minotaur you control attacks, it gets +2/+0 until end of turn."
        ("Kragma Warcaller", |t, n| {
            let w = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Canyon Minotaur");
            let home = t.battlefield(P0, "Felhide Minotaur");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Canyon Minotaur");
            attacks(t, &[w, m, b], 2);
            assert_eq!(pts(t, [home, b]), [(2, 3), (2, 2)]);
            wear_off(t, &[(w, (4, 3), (2, 3), &[]), (m, (5, 3), (3, 3), &[])]);
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(t.pt(theirs), (3, 3));
        }),
        // "Whenever a Samurai or Warrior you control attacks alone, it gets +1/+1 until end of
        // turn."
        ("Eiganjo Exemplar", |t, n| {
            cr!("506.5");
            set_life(t, P1, 100);
            let e = t.battlefield(P0, n);
            let sam = t.battlefield(P0, "Jade Avenger");
            let war = t.battlefield(P0, "Grizzled Outrider");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Jade Avenger");
            attacks(t, &[b], 0);
            next_main(t, P0);
            attacks(t, &[sam, b], 0);
            next_main(t, P0);
            attacks(t, &[sam, war], 0);
            assert_eq!(pts(t, [e, sam, war, b]), [(2, 1), (2, 2), (5, 5), (2, 2)]);
            for (x, now, after) in [
                (sam, (3, 3), (2, 2)),
                (war, (6, 6), (5, 5)),
                (e, (3, 2), (2, 1)),
            ] {
                next_main(t, P0);
                attacks(t, &[x], 1);
                wears_off(t, x, now, after, &[]);
            }
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "Neurotraumal Rod — Whenever a creature attacks you, it gets -1/-0 until end of
        // turn."
        // "Whenever a creature attacks one of your opponents, it gets +0/+1 until end of
        // turn."
        ("Genestealer Locus", |t, n| {
            *t = TestGame::new(3);
            let l = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let walk = t.battlefield(P1, "Ajani Goldmane");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let theirs = t.battlefield(P1, "Hill Giant");
            attack_as(t, &[(b, obj(walk))], 0);
            next_main(t, P0);
            attack_as(t, &[(b, pl(P1)), (g, pl(P2)), (l, obj(walk))], 2);
            t.resolve_all();
            assert_eq!(t.pt(l), (3, 3), "a planeswalker isn't an opponent");
            wear_off(t, &[(b, (2, 3), (2, 2), &[]), (g, (3, 4), (3, 3), &[])]);
            // An opponent's creatures: attacking another opponent, and attacking you.
            t.advance_to(P1, Step::PrecombatMain);
            attack_as(t, &[(ox, pl(P2)), (theirs, pl(P0))], 2);
            t.resolve_all();
            wear_off(
                t,
                &[(ox, (2, 5), (2, 4), &[]), (theirs, (2, 3), (3, 3), &[])],
            );
        }),
        // "Whenever a creature you control with trample attacks, it gets +2/+2 until end of
        // turn."
        ("Stonebrow, Krosan Hero", |t, n| {
            let s = t.battlefield(P0, n);
            let e = t.battlefield(P0, "Wild Elephant");
            let home = t.battlefield(P0, "Wild Elephant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Wild Elephant");
            attacks(t, &[s, e, b], 2);
            assert_eq!(pts(t, [home, b]), [(3, 3), (2, 2)]);
            wear_off(t, &[(s, (6, 6), (4, 4), &[]), (e, (5, 5), (3, 3), &[])]);
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(t.pt(theirs), (3, 3));
        }),
        // "Whenever an enchanted creature attacks one of your opponents, it gets +2/+0 and
        // gains trample until end of turn."
        ("Mazzy, Truesword Paladin", |t, n| {
            cr!("303.4b", "702.19b");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let plain = t.battlefield(P0, "Grizzly Bears");
            let armed = t.battlefield(P0, "Grizzly Bears");
            let walk = t.battlefield(P1, "Ajani Goldmane");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Hill Giant");
            for c in [b, x, y] {
                let a = t.battlefield(P0, "Holy Strength");
                attach(t, a, c);
            }
            let e = t.battlefield(P0, "Bonesplitter");
            attach(t, e, armed);
            attack_as(t, &[(b, obj(walk)), (plain, pl(P1)), (armed, pl(P2))], 0);
            next_main(t, P0);
            attack_as(t, &[(b, pl(P1)), (plain, pl(P1)), (armed, pl(P2))], 1);
            t.resolve_all();
            assert_eq!(pts(t, [plain, armed]), [(2, 2), (4, 2)]);
            assert!(!kw(t, plain, K::Trample) && !kw(t, armed, K::Trample));
            let life = t.life(P1);
            block_n(t, &[(ox, b)], 0);
            end_combat(t);
            assert_eq!(t.life(P1), life - 3, "1 trampling over a 2/4, and 2");
            wears_off(t, b, (5, 4), (3, 4), &[K::Trample]);
            // Creatures an opponent controls, attacking another opponent and attacking you.
            t.advance_to(P1, Step::PrecombatMain);
            attack_as(t, &[(x, pl(P2)), (y, pl(P0))], 1);
            t.resolve_all();
            assert_eq!(t.pt(y), (4, 5));
            assert!(!kw(t, y, K::Trample));
            wears_off(t, x, (6, 5), (4, 5), &[K::Trample]);
        }),
        // "Toxic 2"
        // "Whenever another creature you control with toxic attacks, it gets +1/+1 until end
        // of turn."
        ("Slaughter Singer", |t, n| {
            let s = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Branchblight Stalker");
            let home = t.battlefield(P0, "Branchblight Stalker");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Branchblight Stalker");
            attacks(t, &[s, a, b], 1);
            assert_eq!(pts(t, [s, home, b]), [(2, 2), (3, 1), (2, 2)]);
            wears_off(t, a, (4, 2), (3, 1), &[]);
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(t.pt(theirs), (3, 1));
        }),
    ]);
}

#[test]
fn pumps_when_the_enchanted_creature_is_in_combat() {
    cr!("303.4b", "603.2", "611.2a", "514.2");
    cases(&[
        // "Enchanted creature gets +1/+1 and is goaded."
        // "Whenever enchanted creature attacks, each other creature that's attacking one of
        // your opponents gets +1/+1 until end of turn."
        ("Martial Impetus", |t, n| {
            cr!("508.3a", "701.15b", "611.2c");
            *t = TestGame::new(3);
            let b = t.battlefield(P0, "Grizzly Bears");
            let aura = t.battlefield(P0, n);
            attach(t, aura, b);
            assert_eq!(t.pt(b), (3, 3));
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P0, "Craw Wurm");
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let home = t.battlefield(P0, "Memnite");
            let walk = t.battlefield(P1, "Ajani Goldmane");
            attack_as(
                t,
                &[(b, pl(P1)), (g, pl(P1)), (w, pl(P2)), (ox, obj(walk))],
                1,
            );
            t.resolve_all();
            assert_eq!(pts(t, [b, ox, home]), [(3, 3), (2, 4), (1, 1)]);
            // They keep it when they don't attack any more.
            end_combat(t);
            assert_eq!(lives(t), [20, 13, 13]);
            wear_off(t, &[(g, (4, 4), (3, 3), &[]), (w, (7, 5), (6, 4), &[])]);
            // Not when only another creature attacks.
            moves(t, aura, Zone::Exile);
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Hill Giant");
            let z = t.battlefield(P1, "Craw Wurm");
            let aura = t.battlefield(P0, n);
            attach(t, aura, x);
            t.advance_to(P1, Step::PrecombatMain);
            assert!(legal_attack(t, &[(x, pl(P2))]));
            assert!(!legal_attack(t, &[(y, pl(P2))]), "goaded: it attacks");
            ruling!("Martial Impetus", "it must attack a player other than the controller of the spell or ability that goaded it if able.");
            assert!(!legal_attack(t, &[(x, pl(P0))]), "and not you");
            // The Aura's controller isn't one of their own opponents.
            attack_as(t, &[(x, pl(P2)), (y, pl(P2)), (z, pl(P0))], 1);
            t.resolve_all();
            assert_eq!(pts(t, [x, z]), [(3, 3), (6, 4)]);
            wears_off(t, y, (4, 4), (3, 3), &[]);
            next_main(t, P0);
            attack_as(t, &[(g, pl(P1)), (w, pl(P1))], 0);
        }),
        // "Whenever enchanted creature attacks, it gets +X/+0 until end of turn, where X is
        // your devotion to red."
        ("Thunderous Might", |t, n| {
            cr!("508.3a", "700.5", "608.2h");
            ruling!("Thunderous Might", "Hybrid mana symbols, monocolored hybrid mana symbols, and Phyrexian mana symbols do count toward your devotion to their color(s).");
            ruling!("Thunderous Might", "you count the number of mana symbols of that color among the mana costs of permanents you control as the ability resolves. The permanent with that ability will be counted if it’s still on the battlefield at that time.");
            // {1}{R} of the Aura itself and {R/W}: 2; and {3}{R} in response.
            let b = t.battlefield(P0, "Grizzly Bears");
            let aura = t.battlefield(P0, n);
            attach(t, aura, b);
            let other = t.battlefield(P0, "Boros Recruit");
            // {W} doesn't count.
            t.battlefield(P0, "Elite Vanguard");
            t.battlefield(P1, "Hill Giant");
            attacks(t, &[other], 0);
            next_main(t, P0);
            attack_n(t, &[b, other], 1);
            let g = t.battlefield(P0, "Hill Giant");
            t.resolve_all();
            assert_eq!(t.pt(other), (1, 1));
            // Determined once.
            let g2 = t.battlefield(P0, "Hill Giant");
            wears_off(t, b, (5, 2), (2, 2), &[]);
            // Without the Aura as the ability resolves: {R/W}, {3}{R} and {3}{R}.
            next_main(t, P0);
            attack_n(t, &[b], 1);
            moves(t, aura, Zone::Exile);
            assert_eq!(t.pt(b), (5, 2));
            next_main(t, P0);
            attacks(t, &[b], 0);
            // No red mana symbol is left: X is 0.
            next_main(t, P0);
            let aura = t.battlefield(P0, n);
            attach(t, aura, b);
            attack_n(t, &[b], 1);
            for x in [aura, other, g, g2] {
                vanish(t, x);
            }
            t.resolve_all();
            assert_eq!(t.pt(b), (2, 2));
        }),
        // "When this Aura enters, draw a card at the beginning of the next turn's upkeep."
        // "Whenever enchanted creature becomes blocked, it gets +4/+0 and gains trample until
        // end of turn."
        ("Bestial Fury", |t, n| {
            cr!("509.3c", "702.19b", "603.7b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let (x, y) = (t.battlefield(P1, "Yoked Ox"), t.battlefield(P1, "Memnite"));
            casts(t, P0, n, &[obj(b)], 0);
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.hand_size(P0), 0);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "drew a card");
            trigger_at(t, P0, Step::Upkeep, 0);
            // Unblocked, with another creature blocked.
            attack_as(t, &[(b, pl(P1)), (other, pl(P1))], 0);
            block_n(t, &[(x, other)], 0);
            end_combat(t);
            assert_eq!((lives(t), t.pt(b)), (vec![20, 18], (2, 2)));
            next_main(t, P0);
            attack_as(t, &[(b, pl(P1))], 0);
            block_n(t, &[(giant, b)], 1);
            t.resolve_all();
            let hit = (t.pt(b), t.pt(other), kw(t, other, K::Trample));
            assert_eq!(hit, ((6, 2), (2, 2), false));
            end_combat(t);
            assert_eq!(lives(t), [20, 15], "6 damage to a 3/3 with trample");
            // Blocked by two creatures: once.
            let aura = t.battlefield(P0, n);
            attach(t, aura, other);
            next_main(t, P0);
            attack_as(t, &[(other, pl(P1))], 0);
            block_n(t, &[(x, other), (y, other)], 1);
            // The creature isn't in combat any more: it survives, and the effect ends.
            t.resolve_all();
            moves(t, y, Zone::Exile);
            wears_off(t, other, (6, 2), (2, 2), &[K::Trample]);
        }),
    ]);
}
