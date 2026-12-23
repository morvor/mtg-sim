//! Structure-coverage tests (item `verified-gap-5`): tapping and untapping — abilities and
//! spells that tap or untap targets, permanents that don't untap during untap steps, and
//! costs that tap permanents — each alone keeping a round-trip card from being verified.
//! Each case checks what is tapped and untapped, the targets offered and how many may be
//! chosen, and a decoy for every filter and condition.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P1 casts Lightning Bolt at P0 (paid with a Mountain); it stays on the stack.
fn p1_bolts(t: &mut TestGame) -> ObjectId {
    let c = pay(t, P1, "Lightning Bolt");
    t.cast(P1, c).target(P0).go()
}

/// The minimum, maximum and available modes of P0's most recent choice of modes.
fn modes_asked(t: &TestGame) -> (u32, u32, Vec<usize>) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                ..
            } if p == P0 => Some((min, max, available)),
            _ => None,
        })
        .expect("no modes asked")
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds and `x` Wastes) choosing
/// `modes` (if any) and `targets` for its one target choice, and resolves it.
fn cast_at(t: &mut TestGame, name: &str, modes: &[usize], x: i64, targets: &[ObjectId]) {
    let c = pay(t, P0, name);
    if x > 0 {
        t.lands(P0, "Wastes", x as usize);
        t.answer(P0, DecisionKind::X, Answer::Number(x));
    }
    if !modes.is_empty() {
        t.answer(P0, DecisionKind::Modes, Answer::Indices(modes.to_vec()));
    }
    let ts: Vec<Entity> = targets.iter().map(|i| obj(*i)).collect();
    t.cast(P0, c).targets(&ts).go();
    t.resolve_all();
}

/// Taps permanents named `held` and `free` of both players and checks, in each player's
/// next untap step, that `src` (P0's) keeps the `held` ones tapped and only those; then
/// `src` leaves and the `held` ones untap too.
fn holds(t: &mut TestGame, src: ObjectId, held: &[&str], free: &[&str]) {
    let mut ids: Vec<(PlayerId, ObjectId, bool)> = vec![];
    for p in [P0, P1] {
        for (names, h) in [(held, true), (free, false)] {
            for n in names {
                ids.push((p, t.battlefield(p, n), h));
            }
        }
    }
    for (_, id, _) in &ids {
        assert!(t.g.tap(*id));
    }
    let check = |t: &TestGame, who: PlayerId| {
        for (p, id, h) in &ids {
            if *p == who {
                let n = &t.obj_now(*id).chars.name;
                assert_eq!(tapped(t, *id), *h, "{who:?}'s {n} after their untap step");
            }
        }
    };
    t.advance_to(P1, Step::Upkeep);
    check(t, P1);
    t.advance_to(P0, Step::Upkeep);
    check(t, P0);
    if t.on_battlefield(src) {
        t.g.destroy(src, None);
    }
    t.g.recompute();
    assert!(!t.on_battlefield(src));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    for (_, id, _) in &ids {
        assert!(!tapped(t, *id), "the source is gone");
    }
}

#[test]
fn tap_activated() {
    cr!("602.2", "701.26a", "701.26b", "115.1");
    cases(&[
        // "{T}: Tap target creature with mana value 3 or less."
        ("Sunstrike Legionnaire", |t, n| {
            cr!("602.5a");
            let s = t.battlefield(P0, n);
            let sick = t.battlefield_sick(P0, n);
            let three = t.battlefield(P1, "Trained Armodon");
            let four = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Ornithopter");
            let r = t.battlefield(P1, "Sol Ring");
            assert!(act(t, P0, sick, "tap target", &[obj(three)]).is_err());
            t.clear_answers();
            act(t, P0, s, "tap target", &[obj(three)]).unwrap();
            offers(
                t,
                &[obj(three), obj(mine), obj(s)],
                &[obj(four), obj(r), pl(P1)],
            );
            assert!(tapped(t, s) && !tapped(t, three), "not resolved yet");
            t.resolve_all();
            assert!(tapped(t, three) && !tapped(t, four) && !tapped(t, mine));
            assert!(act(t, P0, s, "tap target", &[obj(mine)]).is_err(), "tapped");
        }),
        // "{T}: Untap target permanent."
        ("Tidewater Minion", |t, n| {
            cr!("602.5a");
            let m = t.battlefield(P0, n);
            let sick = t.battlefield_sick(P0, n);
            let f = t.battlefield(P1, "Forest");
            let g = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P0, "Sol Ring");
            let e = t.battlefield(P1, "Glorious Anthem");
            for id in [f, g, r] {
                t.g.tap(id);
            }
            assert!(act(t, P0, sick, "untap target", &[obj(f)]).is_err());
            t.clear_answers();
            act(t, P0, m, "untap target", &[obj(f)]).unwrap();
            offers(
                t,
                &[obj(f), obj(g), obj(r), obj(e), obj(m)],
                &[pl(P0), pl(P1)],
            );
            assert!(tapped(t, m));
            t.resolve_all();
            assert!(!tapped(t, f), "an opponent's land");
            assert!(tapped(t, g) && tapped(t, r) && tapped(t, m));
            t.g.untap(m);
            act(t, P0, m, "untap target", &[obj(r)]).unwrap();
            t.resolve_all();
            assert!(!tapped(t, r) && tapped(t, g));
        }),
    ]);
}

#[test]
fn tap_modal_counterspells() {
    cr!("700.2a", "601.2c", "701.6a", "701.26a", "115.1");
    cases(&[
        // "Choose one — • Counter target spell. • Tap up to two target creatures."
        ("Urza's Rebuff", |t, n| {
            cr!("115.6");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_at(t, n, &[1], 0, &[a, b]);
            let (min, max, available) = modes_asked(t);
            assert_eq!((min, max), (1, 1));
            assert_eq!(available, vec![1], "no spell to counter");
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(r), pl(P1)]);
            assert_eq!(target_bounds(t), (0, 2));
            assert!(tapped(t, a) && tapped(t, b) && !tapped(t, c));
            t.g.untap(a);
            cast_at(t, n, &[1], 0, &[]);
            assert!(!tapped(t, a) && !tapped(t, c), "no targets");
            assert_eq!(count_in_yard(t, P0, n), 2);
            let s = p1_bolts(t);
            cast_at(t, n, &[0], 0, &[s]);
            offers(t, &[obj(s)], &[obj(a), obj(r)]);
            assert_eq!(modes_asked(t).2, vec![0, 1]);
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(t.life(P0), 20, "countered");
            assert!(
                !tapped(t, a) && !tapped(t, c),
                "the other mode wasn't chosen"
            );
        }),
        // "Choose one or both — • Counter target spell. • Tap one or two target creatures."
        ("Amazing Acrobatics", |t, n| {
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            let s = p1_bolts(t);
            t.answer_targets(P0, &[obj(s)]);
            cast_at(t, n, &[0, 1], 0, &[a, b]);
            let (min, max, available) = modes_asked(t);
            assert_eq!((min, max, available), (1, 2, vec![0, 1]));
            let ch = target_choices(t, P0);
            assert_eq!(ch.len(), 2);
            assert_eq!(ch[0], vec![obj(s)]);
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(r), pl(P1), obj(s)]);
            assert_eq!(target_bounds(t), (1, 2));
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(t.life(P0), 20, "countered");
            assert!(tapped(t, a) && tapped(t, b) && !tapped(t, c));
            // Only the second mode, with one target.
            let s = p1_bolts(t);
            let mine = pay(t, P0, n);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            t.cast(P0, mine).target(c).go();
            t.resolve_all();
            assert!(tapped(t, c));
            assert_eq!(t.life(P0), 17, "not countered");
            assert!(!t.on_battlefield(s));
            // Only the first.
            t.g.untap(a);
            let s = p1_bolts(t);
            cast_at(t, n, &[0], 0, &[s]);
            assert_eq!(t.life(P0), 17, "countered");
            assert!(!tapped(t, a));
        }),
    ]);
}

/// The number of cards named `name` in `p`'s graveyard.
fn count_in_yard(t: &TestGame, p: PlayerId, name: &str) -> usize {
    gy(t, p)
        .into_iter()
        .filter(|c| t.obj_now(*c).chars.name == name)
        .count()
}

#[test]
fn tap_spells() {
    cr!("608.2c", "701.26a", "115.1");
    cases(&[
        // "Tap all creatures your opponents control and untap all creatures you control."
        ("Thoughtweft Gambit", |t, n| {
            cr!("701.26b");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P2, "Hill Giant");
            let r1 = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Hill Giant");
            let up = t.battlefield(P0, "Grizzly Bears");
            let r0 = t.battlefield(P0, "Sol Ring");
            t.g.tap(mine);
            t.g.tap(r0);
            cast_resolve(t, P0, n, &[]);
            assert!(tapped(t, a) && tapped(t, b), "each opponent's");
            assert!(!tapped(t, mine) && !tapped(t, up));
            assert!(!tapped(t, r1) && tapped(t, r0), "only creatures");
        }),
        // "Tap one or two target creatures without horsemanship."
        ("Broken Dam", |t, n| {
            cr!("601.2c");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Craw Wurm");
            let h = t.battlefield(P1, "Wu Elite Cavalry");
            let r = t.battlefield(P1, "Sol Ring");
            cast_at(t, n, &[], 0, &[a, b]);
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(h), obj(r), pl(P1)]);
            assert_eq!(target_bounds(t), (1, 2));
            assert!(tapped(t, a) && tapped(t, b) && !tapped(t, c) && !tapped(t, h));
            cast_at(t, n, &[], 0, &[c]);
            assert!(tapped(t, c) && !tapped(t, h), "one target");
        }),
        // "Tap target untapped creature you control. If you do, add an amount of {C} equal
        // to that creature's mana value."
        ("Energy Tap", |t, n| {
            cr!("106.3", "202.3", "608.2b");
            let a = t.battlefield(P0, "Serra Angel");
            let down = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(down);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a)], &[obj(down), obj(theirs), obj(r)]);
            assert!(tapped(t, a));
            let pool = &t.g.player(P0).mana_pool;
            assert_eq!(pool.count(ManaType::C), 5, "mana value 5 (it's 4/4)");
            assert_eq!(pool.total(), 5);
            // It becomes tapped in response: an illegal target, and no mana.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Serra Angel");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(a).go();
            t.g.tap(a);
            t.resolve_all();
            assert!(t.g.player(P0).mana_pool.is_empty());
        }),
        // "Tap X target creatures."
        ("Word of Binding", |t, n| {
            cr!("107.3", "601.2c");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            cast_at(t, n, &[], 2, &[a, b]);
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(r), pl(P1)]);
            assert_eq!(target_bounds(t), (2, 2), "exactly X");
            assert!(tapped(t, a) && tapped(t, b) && !tapped(t, c));
            for id in [a, b] {
                t.g.untap(id);
            }
            cast_at(t, n, &[], 3, &[a, b, c]);
            assert_eq!(target_bounds(t), (3, 3));
            assert!(tapped(t, a) && tapped(t, b) && tapped(t, c));
        }),
        // "Tap X target nonland permanents."
        ("Gridlock", |t, n| {
            cr!("107.3", "601.2c");
            let a = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            let e = t.battlefield(P0, "Glorious Anthem");
            let other = t.battlefield(P1, "Mind Stone");
            let f = t.battlefield(P1, "Forest");
            cast_at(t, n, &[], 3, &[a, r, e]);
            offers(t, &[obj(a), obj(r), obj(e), obj(other)], &[obj(f), pl(P1)]);
            assert_eq!(target_bounds(t), (3, 3), "exactly X");
            assert!(tapped(t, a) && tapped(t, r) && tapped(t, e));
            assert!(!tapped(t, other) && !tapped(t, f));
        }),
        // "You may tap or untap target permanent."
        ("Psychic Puppetry", |t, n| {
            cr!("608.2d", "701.26b");
            let f = t.battlefield(P1, "Forest");
            let r = t.battlefield(P0, "Sol Ring");
            let g = t.battlefield(P1, "Hill Giant");
            let e = t.battlefield(P1, "Glorious Anthem");
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            cast_resolve(t, P0, n, &[obj(f)]);
            offers(t, &[obj(f), obj(r), obj(g), obj(e)], &[pl(P0), pl(P1)]);
            assert!(tapped(t, f) && !tapped(t, r) && !tapped(t, g));
            // Neither: the tapped Forest stays tapped, the untapped Giant untapped.
            for id in [f, g] {
                t.answer_yes(P0, false);
                cast_resolve(t, P0, n, &[obj(id)]);
                assert!(tapped(t, f) && !tapped(t, g));
            }
            assert_eq!(yes_no_asked(t, P0), 3);
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!tapped(t, f));
            // Tapping, on another permanent (one that could only be tapped).
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(tapped(t, r) && !tapped(t, f));
        }),
        // "Up to three target lands don't untap during their controller's next untap step."
        // (Aftermath)
        ("Reduce // Rubble", |t, n| {
            cr!("702.127a", "502.3", "115.6", "514.2");
            let a = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Forest");
            let free = t.battlefield(P1, "Forest");
            let r = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Forest");
            for id in [a, b, free, r, mine] {
                t.g.tap(id);
            }
            t.lands(P0, "Wastes", 2);
            t.battlefield(P0, "Mountain");
            let aftermath = CastMethod::Keyword(KeywordKind::Aftermath);
            let h = t.hand(P0, n);
            let ts = [obj(a), obj(b), obj(mine)];
            t.answer_targets(P0, &ts);
            assert!(t.cast(P0, h).method(aftermath.clone()).try_go().is_err());
            t.clear_answers();
            let c = t.graveyard(P0, n);
            t.cast(P0, c).method(aftermath).targets(&ts).go();
            offers(
                t,
                &[obj(a), obj(b), obj(free), obj(mine)],
                &[obj(r), pl(P1)],
            );
            assert_eq!(target_bounds(t), (0, 3));
            t.resolve_all();
            assert!(is_in(t, c, Zone::Exile), "aftermath");
            t.advance_to(P1, Step::Upkeep);
            assert!(tapped(t, a) && tapped(t, b), "P1's next untap step");
            assert!(!tapped(t, free) && !tapped(t, r));
            t.advance_to(P0, Step::Upkeep);
            assert!(tapped(t, mine), "P0's next untap step");
            t.advance_to(P1, Step::Upkeep);
            assert!(!tapped(t, a) && !tapped(t, b), "only the next one");
            t.advance_to(P0, Step::Upkeep);
            assert!(!tapped(t, mine));
        }),
    ]);
}

#[test]
fn tap_doesnt_untap() {
    cr!("502.3", "604.2", "611.3a");
    cases(&[
        // "This creature doesn't untap during your untap step if an opponent controls two
        // or more creatures."
        ("Walking Dream", |t, n| {
            *t = TestGame::new(3);
            let w = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            t.battlefield(P2, "Hill Giant");
            t.g.tap(w);
            t.g.tap(b);
            upkeep(t, P0);
            assert!(!tapped(t, w), "no one opponent controls two creatures");
            let g = t.battlefield(P2, "Hill Giant");
            t.g.tap(w);
            t.g.tap(b);
            upkeep(t, P0);
            assert!(tapped(t, w) && !tapped(t, b));
            kill(t, g);
            upkeep(t, P0);
            assert!(!tapped(t, w));
        }),
        // "As this enchantment enters, choose a creature type. Creatures of the chosen type
        // don't untap during their controllers' untap steps."
        ("An-Zerrin Ruins", |t, n| {
            cr!("607.2d");
            let i = mtg_engine::types::subtype_lists()
                .creature
                .iter()
                .position(|x| x == "Warrior")
                .expect("a creature type");
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
            let src = t.enter(P0, n);
            t.resolve_all();
            assert_eq!(last_options(t)[i], "Warrior");
            // (Obsidian Battle-Axe is a Warrior but not a creature.)
            holds(
                t,
                src,
                &["Canyon Minotaur"],
                &["Hill Giant", "Obsidian Battle-Axe", "Sol Ring", "Forest"],
            );
        }),
        // "Creatures with power 1 or less don't untap during their controllers' untap
        // steps."
        ("Juntu Stakes", |t, n| {
            let src = t.battlefield(P0, n);
            // (The Vehicle's power is 1; it isn't a creature.)
            holds(
                t,
                src,
                &["Bog Imp", "Ornithopter"],
                &[
                    "Grizzly Bears",
                    "Royal Talon Fighter Jet",
                    "Sol Ring",
                    "Forest",
                ],
            );
        }),
        // "Mercenaries don't untap during their controllers' untap steps."
        ("Root Cage", |t, n| {
            let src = t.battlefield(P0, n);
            holds(t, src, &["Misshapen Fiend"], &["Bog Imp", "Forest"]);
        }),
        // "Nonland permanents don't untap during their controllers' untap steps."
        ("Embargo", |t, n| {
            let src = t.battlefield(P0, n);
            holds(
                t,
                src,
                &["Hill Giant", "Sol Ring", "Glorious Anthem"],
                &["Forest", "Azorius Guildgate"],
            );
            lives(t, &[18, 20]); // its other ability, once
        }),
        // "Nonwhite creatures with power 3 or greater don't untap during their controllers'
        // untap steps."
        ("Crackdown", |t, n| {
            let src = t.battlefield(P0, n);
            // (The Vehicle's power is 3; it isn't a creature.)
            holds(
                t,
                src,
                &["Hill Giant", "Chardalyn Dragon"],
                &[
                    "Grizzly Bears",
                    "Serra Angel",
                    "Smuggler's Copter",
                    "Sol Ring",
                    "Forest",
                ],
            );
        }),
        // "Snow permanents don't untap during their controllers' untap steps."
        ("Freyalise's Radiance", |t, n| {
            cr!("205.4g");
            let src = t.battlefield(P0, n);
            holds(
                t,
                src,
                &["Snow-Covered Forest", "Rime Tender", "Icebind Pillar"],
                &["Forest", "Grizzly Bears", "Sol Ring"],
            );
        }),
    ]);
}

#[test]
fn tap_costs_to_cast() {
    cr!("601.2b", "601.2h", "118.3");
    cases(&[
        // "As an additional cost to cast this spell, tap an untapped artifact you control or
        // pay {1}. Counter target spell."
        ("Disruption Protocol", |t, n| {
            cr!("118.8", "701.6a");
            let theirs = t.battlefield(P1, "Mind Stone");
            let down = t.battlefield(P0, "Mind Stone");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(down);
            let s = p1_bolts(t);
            let c = pay(t, P0, n);
            refused(t, c, &[obj(s)]); // no untapped artifact, only {U}{U}
            let relic = t.battlefield(P0, "Darksteel Relic");
            let relic2 = t.battlefield(P0, "Ornithopter");
            t.answer_choose(P0, &[obj(relic2)]);
            t.cast(P0, c).target(s).go();
            offers(t, &[obj(s)], &[obj(theirs)]);
            chose_from(t, &[relic, relic2]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(tapped(t, relic2) && !tapped(t, relic));
            assert!(!tapped(t, theirs) && !tapped(t, b));
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(t.life(P0), 20, "countered");
            // Paying {1} instead: a choice of the two.
            let s = p1_bolts(t);
            let w = t.battlefield(P0, "Wastes");
            let c = pay(t, P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.cast(P0, c).target(s).go();
            assert_eq!(last_options(t).len(), 2);
            assert!(tapped(t, w) && !tapped(t, relic));
            assert_eq!(untapped(t, P0, "Island"), 0);
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "countered");
        }),
        // "As an additional cost to cast this spell, tap two untapped creatures and/or lands
        // you control."
        ("Fear of Exposure", |t, n| {
            cr!("118.8");
            let l = t.lands(P0, "Forest", 3);
            t.battlefield(P0, "Sol Ring");
            let down = t.battlefield(P0, "Hill Giant");
            let r = t.named_on_battlefield("Sol Ring")[0];
            t.g.tap(r);
            t.g.tap(down);
            t.battlefield(P0, "Darksteel Relic");
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Wastes");
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            let c = t.hand(P0, n);
            refused(t, c, &[]); // three lands for its mana and one creature
            let gate = t.battlefield(P0, "Wastes");
            t.answer_choose(P0, &[obj(sick), obj(gate)]);
            t.cast(P0, c).go();
            let o = last_offered(t);
            assert!(o.contains(&obj(sick)) && o.contains(&obj(gate)));
            for id in t.g.battlefield.clone() {
                let x = t.obj_now(id);
                let ok = x.controller == P0
                    && id != down
                    && (x.is(types::CardType::Creature) || x.is(types::CardType::Land));
                assert!(ok || !o.contains(&obj(id)), "{}", x.chars.name);
            }
            assert_eq!(last_bounds(t), (2, 2));
            assert!(tapped(t, sick) && tapped(t, gate));
            assert_eq!(tapped_n(t, &l), 3, "its mana cost");
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 1);
            // Two creatures, or two lands.
            for name in ["Grizzly Bears", "Wastes"] {
                *t = TestGame::new(2);
                let l = t.lands(P0, "Forest", 3);
                let two = t.lands(P0, name, 2);
                let c = t.hand(P0, n);
                t.answer_choose(P0, &[obj(two[0]), obj(two[1])]);
                t.cast(P0, c).go();
                assert_eq!((tapped_n(t, &two), tapped_n(t, &l)), (2, 3), "{name}");
            }
        }),
        // "You may pay {3}{U} and tap an untapped artifact you control rather than pay this
        // spell's mana cost."
        ("Zahid, Djinn of the Lamp", |t, n| {
            cr!("118.9");
            let z = t.hand(P0, n);
            t.lands(P0, "Island", 3);
            t.battlefield(P1, "Mind Stone");
            t.battlefield(P0, "Grizzly Bears");
            let down = t.battlefield(P0, "Darksteel Relic");
            t.g.tap(down);
            let last = t.battlefield(P0, "Island");
            alt_refused(t, z, &[]); // no untapped artifact of yours
            refused(t, z, &[]); // {4}{U}{U}
            let a = t.battlefield(P0, "Darksteel Relic");
            let b = t.battlefield_sick(P0, "Ornithopter");
            t.g.tap(last);
            alt_refused(t, z, &[]); // three lands
            t.g.untap(last);
            let m = alt(t, z).expect("the alternative cost");
            t.answer_choose(P0, &[obj(b)]);
            t.cast(P0, z).method(m).go();
            chose_from(t, &[a, b]);
            assert_eq!(last_bounds(t), (1, 1));
            assert!(tapped(t, b) && !tapped(t, a));
            assert_eq!(untapped(t, P0, "Island"), 0, "{{3}}{{U}}");
            t.resolve_all();
            assert!(t.on_battlefield(z));
            // For its mana cost, no artifact is tapped.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Darksteel Relic");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(count_named(t, P0, n), 1);
            assert_eq!(untapped(t, P0, "Wastes") + untapped(t, P0, "Island"), 0);
            assert!(!tapped(t, a));
        }),
    ]);
}
