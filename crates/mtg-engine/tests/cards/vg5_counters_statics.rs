//! verified-gap-5: static abilities about counters: "enters with" a counter (of a kind the
//! controller chooses, or one for each creature), abilities and bonuses that count the
//! counters on a permanent or player, costs reduced by them, and replacement effects that
//! put or multiply counters.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_d::{costs, mana, tap_out};
use super::vg5_counters_spells::{lives, poison, poisons};
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Puts `n` `kind` counters on `id`.
fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(obj(id), kind, n, None);
    t.g.recompute();
}

/// Removes `n` `kind` counters from `id`.
fn take(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.remove_counters(obj(id), kind, n);
    t.g.recompute();
}

/// `id` leaves the battlefield.
fn gone(t: &mut TestGame, id: ObjectId) {
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    t.g.recompute();
}

/// Whether `id` has each of the keywords `ks`.
fn kws<const N: usize>(t: &mut TestGame, id: ObjectId, ks: [KeywordKind; N]) -> [bool; N] {
    ks.map(|k| kw(t, id, k))
}

/// The life P1 loses in a new game's turn when `set_up`'s creature of P0's attacks and `n`
/// Hill Giants of P1's block it.
fn unblocked_damage(set_up: impl Fn(&mut TestGame) -> ObjectId, n: usize) -> i32 {
    let mut t = TestGame::new(2);
    let c = set_up(&mut t);
    let c = t.g.current(c);
    t.g.objects[c.0 as usize].summoning_sick = false;
    let b = t.lands(P1, "Hill Giant", n);
    let blocks: Vec<_> = b.iter().map(|b| (*b, c)).collect();
    t.answer_yes(P0, false);
    t.attack(&[(c, pl(P1))], &blocks);
    20 - t.life(P1)
}

#[test]
fn vg5_enters_with_counters() {
    cr!("614.1c", "614.12a", "122.1b", "122.6");
    cases(&[
        ("Biting-Palm Ninja", |t, n| {
            // "This creature enters with a menace counter on it."
            cr!("702.111b");
            let c = cast_resolve(t, P0, n, &[]);
            let c = t.g.current(c);
            assert_eq!(t.counters(c, "menace"), 1);
            assert!(kw(t, c, KeywordKind::Menace));
            // The menace is the counter's.
            take(t, c, "menace", 1);
            assert!(!kw(t, c, KeywordKind::Menace));
            // One creature can't block it, two can; without the counter one can.
            let with = |t: &mut TestGame| t.enter(P0, "Biting-Palm Ninja");
            let without = |t: &mut TestGame| {
                let c = t.enter(P0, "Biting-Palm Ninja");
                take(t, c, "menace", 1);
                c
            };
            assert_eq!(unblocked_damage(with, 1), 3);
            assert_eq!(unblocked_damage(with, 2), 0);
            assert_eq!(unblocked_damage(without, 1), 0);
        }),
        ("Boot Nipper", |_, n| {
            // "This creature enters with your choice of a deathtouch counter or a lifelink
            // counter on it."
            use KeywordKind::{Deathtouch, Lifelink};
            for (i, kind) in ["deathtouch", "lifelink"].into_iter().enumerate() {
                let (mut t, c) = chosen_counter(n, i, ["deathtouch", "lifelink"]);
                assert_eq!(
                    kws(&mut t, c, [Deathtouch, Lifelink]),
                    [kind == "deathtouch", kind == "lifelink"]
                );
                // It fights a Hill Giant: with deathtouch it kills it, with lifelink P0
                // gains 2 life.
                let giant = t.battlefield(P1, "Hill Giant");
                t.g.objects[c.0 as usize].summoning_sick = false;
                t.attack(&[(c, pl(P1))], &[(giant, c)]);
                t.resolve_all();
                assert_eq!(t.on_battlefield(giant), kind == "lifelink");
                assert_eq!(t.life(P0), if kind == "lifelink" { 22 } else { 20 });
                assert_eq!(t.life(P1), 20, "it was blocked");
            }
        }),
        ("Wingfold Pteron", |_, n| {
            // "This creature enters with your choice of a flying counter or a hexproof counter
            // on it."
            cr!("702.11b");
            use KeywordKind::{Flying, Hexproof};
            for (i, kind) in ["flying", "hexproof"].into_iter().enumerate() {
                let (mut t, c) = chosen_counter(n, i, ["flying", "hexproof"]);
                assert_eq!(
                    kws(&mut t, c, [Flying, Hexproof]),
                    [kind == "flying", kind == "hexproof"]
                );
                works(&mut t, c, &[[Flying, Hexproof][i]]);
                // With hexproof P1 can't target it; P0 can.
                for (p, may) in [(P0, true), (P1, kind == "flying")] {
                    let s = pay(&mut t, p, "Shock");
                    t.cast(p, s).target(P1).go();
                    let l = target_choices(&t, p).pop().unwrap();
                    assert_eq!(l.contains(&obj(c)), may, "{p:?}, {kind}");
                }
            }
        }),
        ("Ferocious Tigorilla", |_, n| {
            // "This creature enters with your choice of a trample counter or a menace counter
            // on it."
            use KeywordKind::{Menace, Trample};
            for (i, kind) in ["trample", "menace"].into_iter().enumerate() {
                let (mut t, c) = chosen_counter(n, i, ["trample", "menace"]);
                assert_eq!(
                    kws(&mut t, c, [Trample, Menace]),
                    [kind == "trample", kind == "menace"]
                );
                let with = |t: &mut TestGame| {
                    t.answer(P0, DecisionKind::Option, Answer::Index(i));
                    t.enter(P0, "Ferocious Tigorilla")
                };
                // Blocked by one 3/3, a 4/3 with trample deals 1 damage to P1; with menace it
                // can't be blocked by one creature.
                let expected = if kind == "trample" { 1 } else { 4 };
                assert_eq!(unblocked_damage(with, 1), expected, "{kind}");
                assert_eq!(unblocked_damage(with, 2), 0, "{kind}, two blockers");
            }
        }),
        ("Banner of Kinship", |t, n| {
            // "As this artifact enters, choose a creature type. This artifact enters with a
            // fellowship counter on it for each creature you control of the chosen type. /
            // Creatures you control of the chosen type get +1/+1 for each fellowship counter
            // on this artifact."
            cr!("614.12a", "613.4c");
            t.enter(P0, n);
            let types = last_options(t);
            let [elf, giants] = ["Elf", "Giant"].map(|k| {
                let i = types.iter().position(|o| o == k);
                i.expect("any creature type can be chosen")
            });
            let mut t = TestGame::new(2);
            let elves = [0; 2].map(|_| t.battlefield(P0, "Elvish Warrior"));
            // A changeling is an Elf; an Elf that's no creature, a Hill Giant and P1's Elves
            // aren't counted.
            t.battlefield(P0, "Prowess of the Fair");
            let shifter = t.battlefield(P0, "Woodland Changeling");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = [0; 2].map(|_| t.battlefield(P1, "Elvish Warrior"));
            let c = pay(&mut t, P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(elf));
            let banner = t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(t.counters(banner, "fellowship"), 3);
            assert_eq!(elves.map(|e| pt(&mut t, e)), [(5, 6); 2]);
            assert_eq!(pt(&mut t, shifter), (5, 5));
            assert_eq!(pt(&mut t, giant), (3, 3));
            assert_eq!(theirs.map(|e| pt(&mut t, e)), [(2, 3); 2]);
            // The number was counted as it entered: another Elf adds no counter.
            let late = t.battlefield(P0, "Elvish Warrior");
            assert_eq!(pt(&mut t, late), (5, 6));
            assert_eq!(t.counters(banner, "fellowship"), 3);
            // With Giant chosen, the Hill Giant's only.
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P0, "Hill Giant");
            let elf_ = t.battlefield(P0, "Elvish Warrior");
            t.answer(P0, DecisionKind::Option, Answer::Index(giants));
            let banner = t.enter(P0, n);
            assert_eq!(t.counters(banner, "fellowship"), 1);
            assert_eq!((pt(&mut t, giant), pt(&mut t, elf_)), ((4, 4), (2, 3)));
        }),
    ]);
}

/// P0 casts `n`, choosing the `i`th of the two `kinds` of counters it may enter with, and it
/// resolves: checks the choice offered both and it has one counter of that kind, none of
/// the other.
fn chosen_counter(n: &str, i: usize, kinds: [&str; 2]) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let c = pay(&mut t, P0, n);
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
    let s = t.cast(P0, c).go();
    t.resolve_all();
    let o = last_options(&t);
    assert_eq!(o.len(), 2, "{o:?}");
    for (o, k) in o.iter().zip(kinds) {
        assert!(o.contains(k), "{o} is the {k} counter");
    }
    let c = t.g.current(s);
    assert!(t.on_battlefield(c));
    assert_eq!(t.counters(c, kinds[i]), 1);
    assert_eq!(t.counters(c, kinds[1 - i]), 0);
    (t, c)
}

/// The creatures the most recent declaration of attackers could have included.
fn could_attack(t: &TestGame) -> Vec<ObjectId> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::DeclareAttackers { options } => Some(options),
            _ => None,
        })
        .expect("no declaration of attackers")
        .into_iter()
        .map(|(c, _)| c)
        .collect()
}

#[test]
fn vg5_abilities_with_enough_counters() {
    cr!("604.2", "611.3a");
    cases(&[
        ("Demon Wall", |t, n| {
            // "As long as this creature has a counter on it, it can attack as though it didn't
            // have defender."
            cr!("702.3b", "609.4");
            let wall = t.battlefield(P0, n);
            // A counter on another creature isn't on it.
            let giant = with_p1p1(t, P0, "Hill Giant", 1);
            t.attack(&[], &[]);
            assert_eq!(could_attack(t), [giant], "not the Wall");
            assert!(kw(t, wall, KeywordKind::Defender));
            // With a counter of any kind (or two) it can, though it still has defender.
            for k in [1, 2] {
                let mut t = TestGame::new(2);
                let wall = t.battlefield(P0, n);
                t.battlefield(P0, n);
                put(&mut t, wall, "charge", k);
                attack_p1(&mut t, &[wall]);
                assert_eq!(could_attack(&t), [wall], "not the one with no counter");
                assert_eq!(t.life(P1), 17);
                assert!(kw(&mut t, wall, KeywordKind::Defender));
            }
        }),
        ("Roc Hatchling", |t, n| {
            // "This creature enters with four shell counters on it. / As long as this creature
            // has no shell counters on it, it gets +3/+2 and has flying."
            let roc = t.enter(P0, n);
            assert_eq!(t.counters(roc, "shell"), 4);
            assert_eq!(pt(t, roc), (0, 1));
            take(t, roc, "shell", 3);
            assert_eq!(pt(t, roc), (0, 1), "one left");
            assert!(!kw(t, roc, KeywordKind::Flying));
            // (Another one's counters are its own.)
            let egg = t.enter(P0, n);
            take(t, roc, "shell", 1);
            assert_eq!(pt(t, roc), (3, 3));
            works(t, roc, &[KeywordKind::Flying]);
            assert_eq!(pt(t, egg), (0, 1));
            assert!(!kw(t, egg, KeywordKind::Flying));
            // Another kind of counter isn't a shell counter; a shell counter ends it.
            put(t, roc, "charge", 1);
            assert_eq!(pt(t, roc), (3, 3));
            put(t, roc, "shell", 1);
            assert_eq!(pt(t, roc), (0, 1));
            assert!(!kw(t, roc, KeywordKind::Flying));
        }),
        ("Warden of the Inner Sky", |t, n| {
            // "As long as this creature has three or more counters on it, it has flying and
            // vigilance."
            use KeywordKind::{Flying, Vigilance};
            let w = t.battlefield(P0, n);
            let other = with_p1p1(t, P0, "Hill Giant", 3);
            put(t, w, "+1/+1", 2);
            assert_eq!(kws(t, w, [Flying, Vigilance]), [false; 2], "two counters");
            // Counters of any kinds are counted together.
            put(t, w, "charge", 1);
            works(t, w, &[Flying, Vigilance]);
            assert_eq!(kws(t, other, [Flying, Vigilance]), [false; 2]);
            assert_eq!(pt(t, w), (3, 4));
            put(t, w, "charge", 1);
            assert_eq!(kws(t, w, [Flying, Vigilance]), [true; 2], "four");
            take(t, w, "+1/+1", 2);
            assert_eq!(kws(t, w, [Flying, Vigilance]), [false; 2], "two again");
        }),
        ("Bonepicker Skirge", |t, n| {
            // "Corrupted — As long as an opponent has three or more poison counters, this
            // creature has deathtouch and lifelink."
            use KeywordKind::{Deathtouch, Lifelink};
            *t = TestGame::new(3);
            let s = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, n);
            let other = t.battlefield(P0, "Hill Giant");
            // P0's own counters don't count for P0, nor two each of two opponents'.
            poison(t, P1, 2);
            poison(t, P2, 2);
            poison(t, P0, 3);
            assert_eq!(kws(t, s, [Deathtouch, Lifelink]), [false; 2]);
            assert_eq!(kws(t, theirs, [Deathtouch, Lifelink]), [true; 2], "P1's");
            poison(t, P2, 1);
            works(t, s, &[Deathtouch, Lifelink]);
            assert_eq!(kws(t, other, [Deathtouch, Lifelink]), [false; 2]);
            poison(t, P2, 1);
            assert_eq!(kws(t, s, [Deathtouch, Lifelink]), [true; 2], "four");
            t.g.remove_counters(pl(P2), "poison", 2);
            assert_eq!(kws(t, s, [Deathtouch, Lifelink]), [false; 2]);
        }),
        ("Zealot's Conviction", |t, n| {
            // "Enchanted creature gets +1/+1. / Corrupted — As long as an opponent has three or
            // more poison counters, enchanted creature gets an additional +1/+0 and has first
            // strike."
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let aura = on(t, n, c);
            poison(t, P1, 2);
            poison(t, P0, 3);
            assert_eq!(pt(t, c), (4, 4));
            assert!(!kw(t, c, KeywordKind::FirstStrike));
            poison(t, P1, 1);
            assert_eq!(pt(t, c), (5, 4));
            works(t, c, &[KeywordKind::FirstStrike]);
            assert_eq!(pt(t, other), (3, 3));
            assert!(!kw(t, other, KeywordKind::FirstStrike));
            poison(t, P1, 1);
            assert_eq!(pt(t, c), (5, 4), "four counters");
            assert!(kw(t, c, KeywordKind::FirstStrike));
            gone(t, aura);
            assert_eq!(pt(t, c), (3, 3));
            assert!(!kw(t, c, KeywordKind::FirstStrike));
        }),
        ("Obscura Ascendancy", |t, n| {
            // "As long as there are five or more soul counters on this enchantment, Spirits you
            // control get +3/+3."
            let o = t.battlefield(P0, n);
            let spirit = t.battlefield(P0, "Kami of Ancient Law");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Kami of Ancient Law");
            put(t, o, "soul", 4);
            put(t, o, "charge", 1);
            assert_eq!(pt(t, spirit), (2, 2), "four soul counters");
            for _ in 0..2 {
                // Five, then six: always +3/+3.
                put(t, o, "soul", 1);
                assert_eq!(pt(t, spirit), (5, 5));
            }
            assert_eq!((pt(t, giant), pt(t, theirs)), ((3, 3), (2, 2)));
            let late = t.battlefield(P0, "Kami of Ancient Law");
            assert_eq!(pt(t, late), (5, 5));
            gone(t, o);
            assert_eq!(pt(t, spirit), (2, 2));
        }),
        ("Formation Breaker", |t, n| {
            // "As long as you control a creature with a counter on it, this creature gets
            // +1/+2."
            let b = t.battlefield(P0, n);
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            // P1's creature and an artifact that isn't a creature.
            put(t, theirs, "charge", 1);
            put(t, axe, "charge", 1);
            assert_eq!(pt(t, b), (2, 1));
            // Any kind, on any number of creatures.
            put(t, giant, "charge", 1);
            assert_eq!((pt(t, b), pt(t, giant)), ((3, 3), (3, 3)));
            let more = t.battlefield(P0, "Hill Giant");
            put(t, more, "charge", 2);
            assert_eq!(pt(t, b), (3, 3));
            gone(t, giant);
            gone(t, more);
            assert_eq!(pt(t, b), (2, 1));
            // One on itself counts.
            put(t, b, "charge", 1);
            assert_eq!(pt(t, b), (3, 3));
        }),
    ]);
}

#[test]
fn vg5_as_many_as_the_counters() {
    cr!("604.2", "611.3a", "613.4c");
    cases(&[
        ("Infinite Hourglass", |t, n| {
            // "All creatures get +1/+0 for each time counter on this artifact."
            let h = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Bonesplitter");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            put(t, other, "time", 1);
            put(t, h, "charge", 1);
            assert_eq!((pt(t, mine), pt(t, theirs)), ((3, 3), (6, 4)), "none");
            put(t, h, "time", 2);
            assert_eq!((pt(t, mine), pt(t, theirs)), ((5, 3), (8, 4)));
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!(pt(t, late), (5, 3));
            take(t, h, "time", 1);
            assert_eq!((pt(t, mine), pt(t, theirs)), ((4, 3), (7, 4)));
            gone(t, h);
            assert_eq!((pt(t, mine), pt(t, theirs)), ((3, 3), (6, 4)));
        }),
        ("Chainsaw", |t, n| {
            // "Whenever one or more creatures die, put a rev counter on this Equipment. /
            // Equipped creature gets +X/+0, where X is the number of rev counters on this
            // Equipment."
            cr!("301.5a");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let saw = on(t, n, c);
            assert_eq!(pt(t, c), (3, 3), "no rev counters");
            for p in [P0, P1] {
                let b = t.battlefield(p, "Grizzly Bears");
                kill(t, b);
            }
            assert_eq!(t.counters(saw, "rev"), 2);
            put(t, saw, "charge", 1);
            assert_eq!((pt(t, c), pt(t, other)), ((5, 3), (3, 3)));
            // It moves with the Equipment.
            assert!(t.g.attach(saw, obj(other)));
            assert_eq!((pt(t, c), pt(t, other)), ((3, 3), (5, 3)));
        }),
        ("Opaline Bracers", |t, n| {
            // "Sunburst / Equipped creature gets +X/+X, where X is the number of charge
            // counters on this Equipment. / Equip {2}"
            cr!("702.44a", "301.5a");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let card = t.hand(P0, n);
            // Three colors of mana (and a colorless one).
            mana(t, P0, "UGRC");
            let b = t.cast(P0, card).go();
            t.resolve_all();
            let b = t.g.current(b);
            assert_eq!(t.counters(b, "charge"), 3);
            assert_eq!(pt(t, c), (3, 3), "not attached yet");
            mana(t, P0, "CC");
            act(t, P0, b, "equip", &[obj(c)]).unwrap();
            t.resolve_all();
            assert_eq!((pt(t, c), pt(t, other)), ((6, 6), (3, 3)));
            put(t, b, "charge", 1);
            put(t, b, "time", 1);
            assert_eq!(pt(t, c), (7, 7));
            take(t, b, "charge", 4);
            assert_eq!(pt(t, c), (3, 3));
        }),
        ("The Eternity Elevator", |t, n| {
            // "20+ | {T}: Add X mana of any one color, where X is the number of charge
            // counters on The Eternity Elevator."
            cr!("722.2a", "106.1b", "605.1a");
            let e = t.battlefield(P0, n);
            let color_ability = |t: &mut TestGame| {
                t.g.recompute();
                t.obj_now(e).chars.abilities.iter().any(|a| {
                    matches!(a.kind, AbilityKind::Activated(_)) && a.text.contains("X mana")
                })
            };
            put(t, e, "charge", 19);
            put(t, e, "time", 5);
            assert!(!color_ability(t), "nineteen charge counters");
            put(t, e, "charge", 1);
            assert!(color_ability(t), "twenty");
            assert!(!is_a(t, e, CardType::Creature));
            put(t, e, "charge", 2);
            assert!(act(t, P1, e, "x mana", &[]).is_err(), "P0's");
            // White, blue, black, red or green (in P1's turn).
            t.set_step(P1, Step::Upkeep);
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            act(t, P0, e, "x mana", &[]).unwrap();
            assert_eq!(last_options(t).len(), 5, "a color, not colorless");
            assert_eq!(t.stack_len(), 0, "a mana ability");
            let pool = &t.g.player(P0).mana_pool;
            assert_eq!(pool.count(ManaType::R), 22);
            assert_eq!(pool.total(), 22, "of one color");
            assert_eq!(t.g.player(P1).mana_pool.total(), 0);
            assert!(tapped(t, e));
            assert!(act(t, P0, e, "x mana", &[]).is_err(), "it's tapped");
            take(t, e, "charge", 3);
            assert!(!color_ability(t), "nineteen again");
        }),
        ("Cinderslash Ravager", |t, n| {
            // {4}{R}{G} "This spell costs {1} less to cast for each permanent you control with
            // oil counters on it."
            cr!("601.2f", "118.7a");
            let a = t.battlefield(P0, "Bonesplitter");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let c = t.battlefield(P0, "Hill Giant");
            // Each permanent once, whatever the number; not P1's, nor other counters.
            put(t, a, "oil", 3);
            put(t, b, "oil", 1);
            put(t, theirs, "oil", 1);
            put(t, c, "charge", 1);
            let r = costs(t, P0, n, "RGCC", &[]);
            assert!(t.on_battlefield(r));
            take(t, a, "oil", 3);
            costs(t, P0, n, "RGCCC", &[]);
            // Generic mana only.
            for _ in 0..5 {
                let x = t.battlefield(P0, "Bonesplitter");
                put(t, x, "oil", 1);
            }
            costs(t, P0, n, "RG", &[]);
        }),
        ("Distorted Curiosity", |t, n| {
            // {2}{U} "Corrupted — This spell costs {2} less to cast if an opponent has three
            // or more poison counters. / Draw two cards."
            cr!("601.2f", "118.7a");
            *t = TestGame::new(3);
            for (p, k) in [(P0, 3), (P1, 2), (P2, 2)] {
                poison(t, p, k);
            }
            costs(t, P0, n, "UCC", &[]);
            poison(t, P2, 1);
            costs(t, P0, n, "U", &[]);
            poison(t, P2, 1);
            costs(t, P0, n, "U", &[]);
            // Once, not for each opponent (and never the blue mana).
            poison(t, P1, 1);
            costs(t, P0, n, "U", &[]);
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [8, 0, 0]);
        }),
    ]);
}

#[test]
fn vg5_counters_put_instead() {
    cr!("614.1a", "122.6");
    cases(&[
        ("Innkeeper's Talent", |t, n| {
            // "{G}: Level 2 / ... / {3}{G}: Level 3 / If you would put one or more counters on
            // a permanent or player, put twice that many of each of those kinds of counters on
            // that permanent or player instead."
            cr!("717.2a");
            ruling!(
                "Innkeeper's Talent",
                "If the effect doesn't specify a player, the object's controller puts those counters on it"
            );
            let class = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            mana(t, P0, "G");
            act(t, P0, class, "level 2", &[]).unwrap();
            t.resolve_all();
            cast_resolve(t, P0, "Battlegrowth", &[obj(mine)]);
            assert_eq!(t.counters(mine, "+1/+1"), 1, "at level 2");
            mana(t, P0, "GCC");
            assert!(act(t, P0, class, "level 3", &[]).is_err(), "{{3}}{{G}}");
            mana(t, P0, "C");
            act(t, P0, class, "level 3", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.obj_now(class).class_level, 3);
            tap_out(t, P0);
            // Each kind is doubled, on any permanent and on players.
            cast_resolve(t, P0, "Unexpected Fangs", &[obj(mine)]);
            assert_eq!(t.counters(mine, "+1/+1"), 3, "one more, doubled");
            assert_eq!(t.counters(mine, "lifelink"), 2);
            let theirs = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, "Free from Flesh", &[obj(theirs)]);
            assert_eq!(t.counters(theirs, "oil"), 4, "twice two");
            let ward = [mine, theirs, class].map(|x| kw(t, x, KeywordKind::Ward));
            assert_eq!(ward, [true, false, false], "yours with counters");
            cast_resolve(t, P0, "Infectious Inquiry", &[]);
            assert_eq!(poisons(t, 2), [0, 2]);
            // Not those P1 puts, even on P0 or P0's permanent (P1 pays for its ward).
            t.set_step(P1, Step::PrecombatMain);
            let wastes = t.battlefield(P1, "Wastes");
            t.answer_yes(P1, true);
            cast_resolve(t, P1, "Battlegrowth", &[obj(mine)]);
            assert_eq!(t.counters(mine, "+1/+1"), 4, "one more");
            assert!(tapped(t, wastes), "ward {{1}}");
            cast_resolve(t, P1, "Infectious Inquiry", &[]);
            assert_eq!(poisons(t, 2), [1, 2]);
            // A permanent entering with counters: its controller puts them.
            let [a, b] = [P0, P1].map(|p| t.enter(p, "Roc Hatchling"));
            assert_eq!((t.counters(a, "shell"), t.counters(b, "shell")), (8, 4));
            gone(t, class);
            cast_resolve(t, P0, "Battlegrowth", &[obj(mine)]);
            assert_eq!(t.counters(mine, "+1/+1"), 5, "without it");
        }),
        ("Doc Samson, Super Psychiatrist", |t, n| {
            // "If you would put one or more counters on a permanent you control, put that many
            // plus one of each of those kinds of counters on that permanent instead."
            let doc = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, "Unexpected Fangs", &[obj(mine)]);
            assert_eq!(t.counters(mine, "+1/+1"), 2);
            assert_eq!(t.counters(mine, "lifelink"), 2);
            cast_resolve(t, P0, "Free from Flesh", &[obj(mine)]);
            assert_eq!(t.counters(mine, "oil"), 3, "two plus one");
            // Not on P1's permanent or on a player, nor those P1 puts.
            cast_resolve(t, P0, "Free from Flesh", &[obj(theirs)]);
            assert_eq!(t.counters(theirs, "oil"), 2);
            cast_resolve(t, P0, "Infectious Inquiry", &[]);
            assert_eq!(poisons(t, 2), [0, 1]);
            cast_resolve(t, P1, "Free from Flesh", &[obj(mine)]);
            assert_eq!(t.counters(mine, "oil"), 5, "two more");
            // On a permanent that isn't a creature, and one entering with counters.
            let axe = t.battlefield(P0, "Wurmwall Sweeper");
            cast_modes(t, "Drill Too Deep", &[0], &[obj(axe)]);
            assert_eq!(t.counters(axe, "charge"), 6);
            let [a, b] = [P0, P1].map(|p| t.enter(p, "Roc Hatchling"));
            assert_eq!((t.counters(a, "shell"), t.counters(b, "shell")), (5, 4));
            gone(t, doc);
            cast_resolve(t, P0, "Free from Flesh", &[obj(mine)]);
            assert_eq!(t.counters(mine, "oil"), 7, "without him");
        }),
        ("Pursuit of Knowledge", |t, n| {
            // "If you would draw a card, you may put a study counter on this enchantment
            // instead."
            cr!("121.2", "121.6", "614.11");
            let p = t.battlefield(P0, n);
            // Each of two draws is a choice of its own.
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            let library = t.library_size(P0);
            cast_resolve(t, P0, "Divination", &[]);
            assert_eq!(t.counters(p, "study"), 1);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.library_size(P0), library - 1);
            for _ in 0..2 {
                t.answer_yes(P0, true);
            }
            cast_resolve(t, P0, "Divination", &[]);
            assert_eq!((t.counters(p, "study"), t.hand_size(P0)), (3, 1));
            // P1's draws aren't P0's.
            t.set_step(P1, Step::PrecombatMain);
            t.answer_yes(P0, true);
            t.answer_yes(P1, true);
            cast_resolve(t, P1, "Divination", &[]);
            assert_eq!((t.counters(p, "study"), t.hand_size(P1)), (3, 2));
            t.clear_answers();
            // Even with no card to draw.
            t.g.mill(P0, 30);
            assert_eq!(t.library_size(P0), 0);
            t.answer_yes(P0, true);
            t.g.draw_cards(P0, 1);
            t.settle();
            assert_eq!(t.counters(p, "study"), 4);
            assert!(!t.has_lost(P0), "P0 didn't draw from an empty library");
            assert_eq!(lives(t, 2), [20, 20]);
        }),
    ]);
}
