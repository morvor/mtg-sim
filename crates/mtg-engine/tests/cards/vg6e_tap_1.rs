//! verified-gap-6 (chunk 3): triggered abilities that tap or untap, first part: at the beginning
//! of a step, when a chapter or an Attraction says so, when a card is cycled, and when a
//! permanent enters.

use super::vg6e_common::*;
use mtg_engine::designations;

/// The permanents that aren't lands.
fn nonland(t: &TestGame) -> Vec<Entity> {
    all(t, |o| !o.chars.is(CardType::Land))
}

#[test]
fn vg6e_tap_at_the_beginning_of_combat() {
    cases(&[
        // "At the beginning of combat on each opponent's turn, tap target creature that player
        // controls."
        ("Sentinel of the Eternal Watch", |_, n| {
            cr!("603.2b");
            let t = &mut three();
            let s = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            trigger_at(t, P0, Step::BeginningOfCombat, 0);
            trigger_at(t, P1, Step::BeginningOfCombat, 0);
            let theirs = ["Hill Giant", "Memnite", "Dryad Arbor"].map(|c| t.battlefield(P1, c));
            let last = t.battlefield(P2, "Craw Wurm");
            t.battlefield(P2, "Jace Beleren");
            t.answer_targets(P0, &[obj(last)]);
            trigger_at(t, P2, Step::BeginningOfCombat, 1);
            offered_n(t, (1, 1), &[obj(last)]);
            turns(t, &[last], true, &[]);
            t.answer_targets(P0, &[obj(theirs[0])]);
            trigger_at(t, P1, Step::BeginningOfCombat, 1);
            offered_n(t, (1, 1), &objs(&theirs));
            turns(t, &[theirs[0]], true, &[]);
            put_down(t, &[s], false);
        }),
        // "At the beginning of combat on your turn, choose up to one — • Tap target creature.
        // • Target creature doesn't untap during its controller's next untap step."
        ("Dreamshackle Geist", |t, n| {
            cr!("603.2b", "603.3c");
            let g = t.battlefield(P0, n);
            zoo(t, P0);
            let z = zoo(t, P1);
            let giant = t.battlefield(P1, "Hill Giant");
            let creatures = all(t, |o| o.chars.is_creature());
            let mode = |t: &mut TestGame, m: &[usize], at: ObjectId, k: usize| {
                t.clear_answers();
                t.answer(P0, DecisionKind::Modes, Answer::Indices(m.to_vec()));
                t.answer_targets(P0, &[obj(at)]);
                mine_only(t, Step::BeginningOfCombat, k);
                assert_eq!(last_modes(t), (vec![0, 1], 0, 1), "up to one");
            };
            // (Without a mode the ability leaves the stack.)
            mode(t, &[], giant, 0);
            t.clear_answers();
            mode(t, &[0], giant, 1);
            offered_n(t, (1, 1), &creatures);
            turns(t, &[giant], true, &[]);
            for at in [giant, z.bear, g] {
                mode(t, &[1], at, 1);
                offered_n(t, (1, 1), &creatures);
                res1(t, &[]);
                let other = if at == g {
                    t.battlefield(P0, "Memnite")
                } else {
                    z.ring
                };
                frozen(t, &[at], other);
                vanish(t, z.jace);
                if at == g {
                    vanish(t, other);
                }
            }
        }),
        // "At the beginning of combat on your turn, earthbend 8, then untap that land."
        ("Avatar Kyoshi, Earthbender", |t, n| {
            cr!("603.2b", "701.66a");
            ruling!(
                "Avatar Kyoshi, Earthbender",
                "Put N +1/+1 counters on it. When it dies or is exiled"
            );
            ruling!(
                "Avatar Kyoshi, Earthbender",
                "You may target a land that is already a creature"
            );
            ruling!("Avatar Kyoshi, Earthbender", "earthbend does nothing");
            t.battlefield(P0, n);
            let (z, _) = (zoo(t, P0), zoo(t, P1));
            let arbor = t.battlefield(P0, "Dryad Arbor");
            t.battlefield(P1, "Dryad Arbor");
            t.answer_targets(P0, &[obj(z.land)]);
            mine_only(t, Step::BeginningOfCombat, 1);
            offered_n(t, (1, 1), &objs(&[z.land, arbor]));
            {
                let f = &mut fork(t);
                vanish(f, z.land);
                res1(f, &[]);
            }
            let up = ["Forest@0 8/8", "Forest@0 +haste", "Forest@0 +1/+1=8"];
            {
                let f = &mut fork(t);
                put_down(f, &[z.land], false);
                res1(f, &up);
            }
            put_down(t, &[z.land], true);
            res1(t, &[&up[..], &["Forest@0 not tapped"]].concat());
            assert!(t.obj_now(z.land).chars.is(CardType::Land));
            die_n(t, z.land, 1);
            t.resolve();
            let back = t.g.current(z.land);
            assert!(
                t.on_battlefield(back) && tapped(t, back),
                "it returned tapped"
            );
            assert_eq!(whose(t, back), P0);
            assert!(!t.obj_now(back).chars.is_creature());
            t.answer_targets(P0, &[obj(arbor)]);
            mine_only(t, Step::BeginningOfCombat, 1);
            put_down(t, &[arbor], true);
            res1(
                t,
                &[
                    "Dryad Arbor@0 8/8",
                    "Dryad Arbor@0 +haste",
                    "Dryad Arbor@0 +1/+1=8",
                    "Dryad Arbor@0 not tapped",
                ],
            );
        }),
    ]);
}

#[test]
fn vg6e_tap_at_the_beginning_of_an_end_step_or_upkeep() {
    cases(&[
        // "Morbid — At the beginning of each end step, if a creature died this turn, untap this
        // creature." ("This creature doesn't untap during your untap step.")
        ("Slumbering Cerberus", |t, n| {
            cr!("603.2b", "603.4", "700.4", "502.3");
            let c = t.battlefield(P0, n);
            put_down(t, &[c], true);
            for p in [P0, P1] {
                trigger_at(t, p, Step::End, 0);
                let ring = t.battlefield(p, "Sol Ring");
                let bear = t.battlefield(p, "Grizzly Bears");
                next_main(t, p);
                die_n(t, ring, 0);
                goes(t, bear, Zone::Exile, 0);
                assert!(tapped(t, c), "it doesn't untap during the untap step");
                trigger_at(t, p, Step::End, 0);
            }
            let soldier = token(t, P1);
            for (p, dead) in [(P0, soldier), (P1, t.battlefield(P1, "Memnite"))] {
                next_main(t, p);
                die_n(t, dead, 0);
                trigger_at(t, p, Step::End, 1);
                turns(t, &[c], false, &[]);
                put_down(t, &[c], true);
            }
            let dead = t.battlefield(P0, "Hill Giant");
            next_main(t, P1);
            die_n(t, dead, 0);
            trigger_at(t, P0, Step::End, 0);
        }),
        // "At the beginning of your end step, untap all nonland permanents you control."
        ("Unstoppable Plan", |t, n| {
            cr!("603.2b");
            t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let arbor = t.battlefield(P0, "Dryad Arbor");
            let giant = lent(t, "Hill Giant");
            mine_only(t, Step::End, 1);
            put_down(t, &[z.land, arbor, y.bear, y.ring, y.seal, y.land], true);
            let me = t.named_on_battlefield(n)[0];
            turns(t, &[z.bear, z.ring, z.seal, z.jace, giant, me], false, &[]);
        }),
        // "Delirium — At the beginning of each opponent's upkeep, if there are four or more card
        // types among cards in your graveyard, tap target creature that player controls."
        ("Topplegeist", |_, n| {
            cr!("603.2b", "603.4", "205.2a");
            ruling!("Topplegeist", "otherwise they never trigger at all");
            ruling!(
                "Topplegeist",
                "The number of card types matters, not the number of cards."
            );
            let t = &mut three();
            t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            let theirs = ["Hill Giant", "Dryad Arbor"].map(|c| t.battlefield(P1, c));
            t.battlefield(P1, "Sol Ring");
            let last = t.battlefield(P2, "Craw Wurm");
            for c in ["Memnite", "Shock", "Giant Growth", "Grizzly Bears"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Divination");
            trigger_at(t, P1, Step::Upkeep, 0);
            let fourth = t.graveyard(P0, "Forest");
            t.answer_targets(P0, &[obj(last)]);
            trigger_at(t, P2, Step::Upkeep, 1);
            offered_n(t, (1, 1), &[obj(last)]);
            {
                let f = &mut fork(t);
                vanish(f, fourth);
                res1(f, &[]);
            }
            turns(t, &[last], true, &[]);
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P0, "Seal of Fire");
            trigger_at(t, P0, Step::Upkeep, 0);
            t.answer_targets(P0, &[obj(theirs[1])]);
            trigger_at(t, P1, Step::Upkeep, 1);
            offered_n(t, (1, 1), &objs(&theirs));
            turns(t, &[theirs[1]], true, &[]);
        }),
        // "At the beginning of each opponent's upkeep, untap a creature you control. If you've
        // completed a dungeon, untap all creatures you control instead."
        ("White Plume Adventurer", |_, n| {
            cr!("603.2b", "701.26b", "309.7", "608.2d");
            let t = &mut three();
            let w = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let giant = lent(t, "Hill Giant");
            t.g.player_mut(P1).dungeons_completed = 1;
            trigger_at(t, P0, Step::Upkeep, 0);
            for (p, x) in [(P1, giant), (P2, w), (P1, z.bear)] {
                trigger_at(t, p, Step::Upkeep, 1);
                put_down(t, &[z.bear, z.ring, z.land, giant, w, y.bear], true);
                t.answer_choose(P0, &[obj(x)]);
                let line = turned(t, x, false);
                if x == w {
                    res_here(t, &[&line]);
                } else {
                    res1(t, &[&line]);
                }
                chose(t, P0, (1, 1), &objs(&[z.bear, giant, w]));
                only_asked_p0(t);
            }
            t.g.player_mut(P0).dungeons_completed = 1;
            trigger_at(t, P2, Step::Upkeep, 1);
            put_down(t, &[z.ring, z.land, y.bear], true);
            turns_here(t, &[z.bear, giant, w], false);
            trigger_at(t, P1, Step::Upkeep, 1);
            put_down(t, &[w], false);
            turns(t, &[z.bear, giant], false, &[]);
        }),
        // "At the beginning of each upkeep, you may tap or untap target permanent."
        ("Tidal Force", |_, n| {
            cr!("603.2b");
            let t = &mut three();
            let f = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let every = all(t, |_| true);
            assert_eq!(every.len(), 11);
            for (p, x, down) in [
                (P1, y.jace, false),
                (P2, z.land, false),
                (P0, y.land, true),
                (P1, f, true),
                (P2, y.seal, true),
            ] {
                t.answer_targets(P0, &[obj(x)]);
                trigger_at(t, p, Step::Upkeep, 1);
                offered_n(t, (1, 1), &every);
                put_down(t, &[x], down);
                tap_or_untap(t, x);
            }
        }),
    ]);
}

#[test]
fn vg6e_tap_or_sacrifice_unless() {
    cases(&[
        // "At the beginning of your first main phase, tap this creature unless you pay {E}."
        ("Electrozoa", |t, n| {
            cr!("505.1a", "118.12a", "107.14");
            ruling!("Electrozoa", "Energy counters aren't mana.");
            ruling!(
                "Electrozoa",
                "You can't pay more energy counters than you have."
            );
            let e = t.battlefield(P0, n);
            tempt_p1(t);
            t.lands(P0, "Island", 2);
            mine_only(t, Step::PrecombatMain, 1);
            turns(t, &[e], true, &[]);
            trigger_at(t, P0, Step::PostcombatMain, 0);
            trigger_at(t, P1, Step::PrecombatMain, 0);
            t.g.player_mut(P0).counters.insert("energy".into(), 3);
            for (yes, want) in [(true, "P0 energy=2"), (false, "Electrozoa@0 tapped")] {
                mine_only(t, Step::PrecombatMain, 1);
                res1_may(t, yes, &[want]);
            }
            p1_unasked(t);
        }),
        // "At the beginning of your first main phase, you may tap five untapped artifacts and/or
        // creatures you control. If you do, transform Thousand Moons Smithy."
        (
            "Thousand Moons Smithy // Barracks of the Thousand",
            |t, n| {
                cr!("505.1a", "118.12", "118.3", "701.27a");
                let s = t.battlefield(P0, n);
                let theirs = zoo(t, P1);
                t.lands(P0, "Plains", 2);
                t.battlefield(P0, "Glorious Anthem");
                let v = ["Sol Ring", "Memnite", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
                mine_only(t, Step::PrecombatMain, 1);
                res1(t, &[]);
                let (giant, copter) = (
                    lent(t, "Hill Giant"),
                    t.battlefield(P0, "Smuggler's Copter"),
                );
                mine_only(t, Step::PrecombatMain, 1);
                put_down(t, &[giant, copter], true);
                res1(t, &[]);
                mine_only(t, Step::PrecombatMain, 1);
                res1_may(&mut fork(t), false, &[]);
                let five = [s, v[0], v[1], v[2], giant];
                t.answer_yes(P0, true);
                t.answer_choose(P0, &objs(&five));
                let want: Vec<String> = five.iter().map(|x| turned(t, *x, true)).collect();
                let was = snap(t);
                let asked = |t: &TestGame| {
                    let all = t.offered().into_iter();
                    all.filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
                        .count()
                };
                let before = asked(t);
                t.resolve();
                assert_eq!(asked(t), before + 1);
                was.diff(t, &want.iter().map(|l| l.as_str()).collect::<Vec<_>>());
                chose(t, P0, (5, 5), &objs(&[s, v[0], v[1], v[2], giant, copter]));
                assert_eq!(t.obj_now(s).chars.name, "Barracks of the Thousand");
                assert!(five.iter().all(|x| tapped(t, *x)) && !tapped(t, copter));
                assert!(!tapped(t, theirs.bear) && !tapped(t, theirs.ring));
                assert!(t.g.current(s) == s, "it's the same permanent");
                only_asked_p0(t);
            },
        ),
        // "At the beginning of your upkeep, sacrifice this enchantment unless you tap an untapped
        // creature you control."
        ("Koskun Falls", |t, n| {
            cr!("603.2b", "118.12a", "118.3", "608.2d");
            let k = t.battlefield(P0, n);
            let (z, _) = (zoo(t, P0), zoo(t, P1));
            let giant = lent(t, "Hill Giant");
            mine_only(t, Step::Upkeep, 1);
            let gone = ["Koskun Falls@0 -> G0"];
            res1_may(&mut fork(t), false, &gone);
            {
                let f = &mut fork(t);
                put_down(f, &[z.bear, giant], true);
                res1(f, &gone);
            }
            {
                let f = &mut fork(t);
                vanish(f, k);
                let from = snap(f);
                f.answer_yes(P0, false);
                f.resolve();
                from.diff(f, &[]);
            }
            t.answer_choose(P0, &[obj(giant)]);
            res1_may(t, true, &["Hill Giant@0 tapped"]);
            chose(t, P0, (1, 1), &objs(&[z.bear, giant]));
            only_asked_p0(t);
        }),
        // "At the beginning of your upkeep, tap this creature unless you pay {3}."
        ("Heavyweight Demolisher", |t, n| {
            cr!("603.2b", "118.12a", "118.3");
            let d = t.battlefield(P0, n);
            t.lands(P1, "Wastes", 4);
            t.lands(P0, "Wastes", 2);
            mine_only(t, Step::Upkeep, 1);
            turns(t, &[d], true, &[]);
            t.lands(P0, "Forest", 2);
            mine_only(t, Step::Upkeep, 1);
            res1_may(&mut fork(t), false, &["Heavyweight Demolisher@0 tapped"]);
            t.answer_yes(P0, true);
            t.resolve();
            assert!(!tapped(t, d));
            let all = t.g.battlefield.clone();
            let lands: Vec<ObjectId> = all.into_iter().filter(|i| tapped(t, *i)).collect();
            assert_eq!(lands.len(), 3, "three mana");
            assert!(lands.iter().all(|l| whose(t, *l) == P0));
            only_asked_p0(t);
        }),
        // "At the beginning of your upkeep, tap this creature unless you sacrifice another
        // creature."
        ("Apocalypse Demon", |t, n| {
            cr!("603.2b", "118.12a", "701.21a", "604.3");
            ruling!(
                "Apocalypse Demon",
                "works in all zones, not just the battlefield"
            );
            let d = t.battlefield(P0, n);
            t.battlefield(P0, "Sol Ring");
            zoo(t, P1);
            for _ in 0..3 {
                t.graveyard(P0, "Forest");
            }
            mine_only(t, Step::Upkeep, 1);
            turns(t, &[d], true, &[]);
            let (bear, giant) = (t.battlefield(P0, "Grizzly Bears"), lent(t, "Hill Giant"));
            mine_only(t, Step::Upkeep, 1);
            res1_may(&mut fork(t), false, &["Apocalypse Demon@0 tapped"]);
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(giant)]);
                f.answer_yes(P0, true);
                f.resolve();
                assert_eq!(f.zone(giant), Zone::Graveyard(P1));
                assert!(!tapped(f, d));
                chose(f, P0, (1, 1), &objs(&[bear, giant]));
            }
            let k = gy(t, P0).len() as i32 + 1;
            t.answer_choose(P0, &[obj(bear)]);
            let up = format!("Apocalypse Demon@0 {k}/{k}");
            res1_may(t, true, &["Grizzly Bears@0 -> G0", &up]);
            only_asked_p0(t);
        }),
        // "When this land enters, sacrifice it unless you tap an untapped permanent you control."
        ("Command Bridge", |t, n| {
            cr!("603.6a", "118.12a", "118.3", "608.2d");
            zoo(t, P1);
            let gone = format!("{n}@0 -> G0");
            let b = came(t, n);
            assert!(tapped(t, b), "it enters tapped");
            res1(t, &[&gone]);
            let z = zoo(t, P0);
            let b = came(t, n);
            let giant = lent(t, "Hill Giant");
            put_down(t, &[z.ring], true);
            res1_may(&mut fork(t), false, &[&gone]);
            for (x, name) in [
                (z.jace, "Jace Beleren"),
                (z.land, "Forest"),
                (z.bear, "Grizzly Bears"),
                (giant, "Hill Giant"),
            ] {
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(x)]);
                res1_may(f, true, &[&format!("{name}@0 tapped")]);
                chose(
                    f,
                    P0,
                    (1, 1),
                    &objs(&[z.bear, z.seal, z.land, z.jace, giant]),
                );
                assert!(f.on_battlefield(b));
                only_asked_p0(f);
            }
        }),
    ]);
}

#[test]
fn vg6e_tap_when_a_chapter_visit_or_cycling_says_so() {
    cases(&[
        // "III — Tap all creatures your opponents control."
        ("Crystal Fragments // Summon: Alexander", |_, n| {
            cr!("715.2b", "715.4");
            let t = &mut three();
            let s = back_face(t, P0, n);
            lore(t, s, 2);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let mine = lent(t, "Hill Giant");
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            stacked(t, 1, "the third chapter");
            let gone = format!("{}@0 -> G0", t.obj_now(s).chars.name);
            put_down(t, &[z.bear, mine], false);
            turns(t, &[y.bear, x.bear], true, &[&gone]);
        }),
        // "Visit — Tap target creature an opponent controls."
        ("Spinny Ride", |_, n| {
            cr!("702.159a", "701.52a");
            let t = &mut three();
            t.battlefield(P0, n);
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let roll = |t: &mut TestGame, p: PlayerId, r: u32, k: usize| {
                t.g.dice.loaded.push_back(r);
                mtg_engine::variants::roll_to_visit(&mut t.g, p);
                t.g.flush_events();
                stacked(t, k, "a roll to visit");
            };
            roll(t, P0, 1, 0);
            roll(t, P1, 6, 0);
            for (at, p) in [(y.bear, P0), (x.bear, P1)] {
                jump(t, p);
                t.answer_targets(P0, &[obj(at)]);
                roll(t, P0, 6, 1);
                offered_n(t, (1, 1), &objs(&[y.bear, x.bear]));
                turns(t, &[at], true, &[]);
            }
        }),
        // "When you cycle this card and when this creature dies, you may tap or untap target
        // permanent."
        ("Esper Sojourners", |t, n| {
            cr!("702.29c", "603.6c", "700.4");
            ruling!(
                "Esper Sojourners",
                "will resolve before you draw a card from the cycling ability"
            );
            ruling!(
                "Esper Sojourners",
                "the cycling ability will still resolve and you'll draw a card"
            );
            ruling!(
                "Esper Sojourners",
                "the player who last controlled the Sojourner on the battlefield"
            );
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let every = |t: &TestGame| all(t, |_| true);
            for (x, down) in [(y.land, false), (z.seal, true)] {
                next_main(t, P1);
                t.lands(P0, "Island", 3);
                t.answer_targets(P0, &[obj(x)]);
                cycles_again(t, n);
                stacked(t, 2, "it was cycled");
                offered_n(t, (1, 1), &every(t));
                {
                    let f = &mut fork(t);
                    vanish(f, x);
                    f.resolve();
                    stacked(f, 1, "the cycling ability");
                    let hand = hand_ids(f, P0).len();
                    f.resolve();
                    assert_eq!(hand_ids(f, P0).len(), hand + 1);
                }
                put_down(t, &[x], down);
                tap_or_untap(t, x);
                stacked(t, 1, "the cycling ability");
                t.resolve();
            }
            for (x, down) in [(z.jace, false), (y.bear, true)] {
                let s = lent(t, n);
                goes(t, s, Zone::Exile, 0);
                let s = lent(t, n);
                t.answer_targets(P0, &[obj(x)]);
                die_n(t, s, 1);
                offered_n(t, (1, 1), &every(t));
                put_down(t, &[x], down);
                tap_or_untap(t, x);
            }
            let theirs = t.battlefield(P0, "Vizier of Tumbling Sands");
            die_n(t, theirs, 0);
            cycle_other(t, 0);
        }),
        // "When you cycle this card, untap target permanent."
        ("Vizier of Tumbling Sands", |t, n| {
            cr!("702.29c", "603.6c");
            ruling!(
                "Vizier of Tumbling Sands",
                "The triggered ability will resolve before you draw"
            );
            ruling!(
                "Vizier of Tumbling Sands",
                "the cycling ability will still resolve, and you'll draw a card"
            );
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let v = t.battlefield(P0, n);
            die_n(t, v, 0);
            cycle_other(t, 0);
            let c = t.hand(P0, n);
            t.g.discard(P0, c, None);
            stacked(t, 0, "it was discarded");
            for x in [y.land, z.jace, y.bear] {
                t.lands(P0, "Island", 2);
                t.answer_targets(P0, &[obj(x)]);
                cycles_again(t, n);
                stacked(t, 2, "it was cycled");
                offered_n(t, (1, 1), &all(t, |_| true));
                {
                    let f = &mut fork(t);
                    vanish(f, x);
                    f.resolve();
                    stacked(f, 1, "the cycling ability");
                    let hand = hand_ids(f, P0).len();
                    f.resolve();
                    assert_eq!(hand_ids(f, P0).len(), hand + 1);
                }
                turns(t, &[x], false, &[]);
                stacked(t, 1, "the cycling ability");
                t.resolve();
            }
        }),
    ]);
}

/// P0 cycles another card, a Drannith Healer: `n` abilities trigger.
#[track_caller]
fn cycle_other(t: &mut TestGame, n: usize) {
    t.lands(P0, "Wastes", 1);
    cycles_again(t, "Drannith Healer");
    stacked(t, 1 + n, "another card was cycled");
    t.resolve();
}

#[test]
fn vg6e_tap_modes_when_it_enters() {
    cases(&[
        // "When this creature enters, choose one — • Tap target nonland permanent. • Untap target
        // nonland permanent."
        ("Giant-Sized Flying Ant", |t, n| {
            cr!("603.6a", "603.3c");
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            for p in [P0, P1] {
                t.battlefield(p, "Dryad Arbor");
            }
            for (m, x) in [(0, y.jace), (1, z.seal), (1, y.ring), (0, z.bear)] {
                came_mode(t, n, m, &[obj(x)], &[0, 1]);
                offered_n(t, (1, 1), &nonland(t));
                turns(t, &[x], m == 0, &[]);
            }
        }),
        // "When this creature enters, choose one — • Untap target permanent you control. • Tap
        // target permanent an opponent controls."
        ("Deceiver Exarch", |_, n| {
            cr!("603.6a", "603.3c");
            let t = &mut three();
            let a = came_mode(t, n, 0, &[], &[0]);
            turns(t, &[a], false, &[]);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let giant = lent(t, "Hill Giant");
            for at in [z.land, giant, z.jace] {
                let e = came_mode(t, n, 0, &[obj(at)], &[0, 1]);
                let mine = [z.bear, z.ring, z.seal, z.land, z.jace, giant, a, e];
                offered_n(t, (1, 1), &objs(&mine));
                turns(t, &[at], false, &[]);
                vanish(t, e);
            }
            for at in [y.land, x.jace, y.seal] {
                came_mode(t, n, 1, &[obj(at)], &[0, 1]);
                let theirs = [y.bear, y.ring, y.seal, y.land, y.jace, x.bear, x.ring];
                let theirs = [&theirs[..], &[x.seal, x.land, x.jace]].concat();
                offered_n(t, (1, 1), &objs(&theirs));
                turns(t, &[at], true, &[]);
            }
        }),
    ]);
}

#[test]
fn vg6e_tap_when_an_aura_enters() {
    cases(&[
        // "When this Aura enters, if enchanted creature is a Wolf or Werewolf, untap that
        // creature."
        ("Howl of the Hunt", |t, n| {
            cr!("603.4", "205.3m");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let mut other = t.battlefield(P0, "Darkthicket Wolf");
            enchants(t, n, bear, 0);
            for c in [
                "Darkthicket Wolf",
                "Village Ironsmith",
                "Woodland Changeling",
            ] {
                for p in [P0, P1] {
                    let w = t.battlefield(p, c);
                    enchants(t, n, w, 1);
                    put_down(t, &[w, other, bear], true);
                    turns(t, &[w], false, &[]);
                    let f = &mut fork(t);
                    enchants(f, n, w, 1);
                    put_down(f, &[w], true);
                    cast_n(f, P1, "Turn to Frog", &[obj(w)], 0);
                    f.resolve();
                    res1(f, &[]);
                    other = w;
                }
            }
        }),
        // "When this Aura enters, if it was kicked, tap enchanted creature." (Kicker {2}{U})
        ("Bubble Snare", |t, n| {
            cr!("702.33d", "603.4");
            ruling!(
                "Bubble Snare",
                "onto the battlefield without casting it, you can't kick it"
            );
            let (bear, giant) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Hill Giant"),
            );
            let extra = ["Island", "Wastes", "Wastes"];
            for x in [bear, giant] {
                cast_kicked(t, n, &extra, &[obj(x)], false, 0);
                cast_kicked(t, n, &extra, &[obj(x)], true, 1);
                turns(t, &[x], true, &[]);
            }
            let c = t.hand(P0, n);
            put_in(t, c, 0);
        }),
        // "When this Aura enters, if there are five or more cards in your graveyard, tap enchanted
        // creature."
        ("Locked in the Cemetery", |t, n| {
            cr!("603.4");
            ruling!(
                "Locked in the Cemetery",
                "can still be untapped in other ways"
            );
            let (bear, giant) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Hill Giant"),
            );
            for c in ["Memnite", "Shock", "Forest", "Forest"] {
                t.graveyard(P0, c);
                t.graveyard(P1, c);
            }
            t.graveyard(P1, "Shock");
            enchants(t, n, giant, 0);
            let fifth = t.graveyard(P0, "Island");
            for x in [bear, giant] {
                enchants(t, n, x, 1);
                {
                    let f = &mut fork(t);
                    vanish(f, fifth);
                    res1(f, &[]);
                }
                turns(t, &[x], true, &[]);
            }
            t.graveyard(P0, "Shock");
            enchants(t, n, giant, 1);
            turns(t, &[giant], true, &[]);
            t.advance_to(P1, Step::Upkeep);
            assert!(tapped(t, giant));
            t.g.untap(giant);
            assert!(!tapped(t, giant));
        }),
        // "When this Aura enters, tap enchanted creature, then proliferate."
        ("Mesmerizing Dose", |t, n| {
            cr!("701.34a");
            ruling!(
                "Mesmerizing Dose",
                "Since \"any number\" includes zero, you don't have to"
            );
            ruling!("Mesmerizing Dose", "including ones controlled by opponents");
            ruling!(
                "Mesmerizing Dose",
                "it must get one of each kind of counter it already has"
            );
            let (bear, giant) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Hill Giant"),
            );
            let jace = t.battlefield(P1, "Jace Beleren");
            let loyalty = t.counters(jace, "loyalty");
            for (x, k) in [(giant, "+1/+1"), (giant, "stun"), (bear, "charge")] {
                add(t, x, k, 1);
            }
            t.g.player_mut(P1).counters.insert("poison".into(), 3);
            let some = [obj(giant), pl(P1)];
            for (x, picks) in [(giant, &some[..]), (bear, &[])] {
                enchants(t, n, x, 1);
                t.answer_choose(P0, picks);
                let up = [
                    "Hill Giant@1 5/5",
                    "Hill Giant@1 +1/+1=2",
                    "Hill Giant@1 stun=2",
                    "P1 poison=4",
                ];
                turns_choosing(t, x, if picks.is_empty() { &[] } else { &up });
                chose(t, P0, (0, 4), &[obj(giant), obj(bear), obj(jace), pl(P1)]);
            }
            assert_eq!(t.counters(jace, "loyalty"), loyalty);
        }),
        // "When this Aura enters, tap enchanted creature. It becomes unprepared."
        ("Infinite Coursework", |t, n| {
            cr!("723.3b");
            let g = ["Goblin Glasswright", "Goblin Glasswright"];
            let (mine, theirs) = (t.battlefield(P0, g[0]), t.battlefield(P1, g[1]));
            for x in [mine, theirs] {
                designations::become_prepared(&mut t.g, x);
            }
            t.settle();
            assert!(t.obj(mine).prepared.is_some() && t.obj(theirs).prepared.is_some());
            enchants(t, n, theirs, 1);
            t.resolve();
            assert!(tapped(t, theirs) && t.obj_now(theirs).prepared.is_none());
            assert!(!tapped(t, mine) && t.obj_now(mine).prepared.is_some());
            let bear = t.battlefield(P0, "Grizzly Bears");
            enchants(t, n, bear, 1);
            turns(t, &[bear], true, &[]);
        }),
        // "When this Aura enters, untap each creature you control. If it's your main phase, there
        // is an additional combat phase after this phase."
        ("Grim Reaper's Sprint", |t, n| {
            cr!("500.8", "505.1");
            ruling!(
                "Grim Reaper's Sprint",
                "won't untap your creatures or get an additional combat phase"
            );
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let giant = lent(t, "Hill Giant");
            assert_eq!(combats_left(t), 1);
            {
                let f = &mut fork(t);
                let s = cast_n(f, P0, n, &[obj(z.bear)], 0);
                vanish(f, z.bear);
                put_down(f, &[giant], true);
                f.resolve();
                stacked(f, 0, "it didn't resolve");
                assert_eq!(f.zone(s), Zone::Graveyard(P0));
                assert_eq!(combats_left(f), 1);
                assert!(tapped(f, giant));
            }
            enchants(t, n, y.bear, 1);
            put_down(t, &[z.ring, z.land, y.bear, y.ring], true);
            turns_here(t, &[z.bear, giant], false);
            assert_eq!(combats_left(t), 2);
            // In the second main phase.
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(combats_left(t), 0);
            enchants(t, n, z.bear, 1);
            turns_here(t, &[z.bear, giant], false);
            assert_eq!(combats_left(t), 1);
            // It wasn't cast: in P0's main phase, in combat, and in P1's main phase.
            for (p, step, k) in [
                (P0, Step::PrecombatMain, 2),
                (P0, Step::BeginningOfCombat, 1),
                (P1, Step::PrecombatMain, 1),
            ] {
                my_next(t);
                t.advance_to(p, step);
                let c = t.hand(P0, n);
                t.answer_choose(P0, &[obj(giant)]);
                put_in(t, c, 1);
                turns_here(t, &[z.bear, giant], false);
                assert_eq!(combats_left(t), k, "{p:?}'s {step:?}");
            }
        }),
    ]);
}

/// As [`turns`] for one creature, `x`, tapped by an ability with a choice after that.
#[track_caller]
fn turns_choosing(t: &mut TestGame, x: ObjectId, also: &[&str]) {
    cr!("701.26a");
    put_down(t, &[x], false);
    let line = turned(t, x, true);
    res1(t, &[&[line.as_str()], also].concat());
}

#[test]
fn vg6e_tap_target_when_it_enters() {
    cases(&[
        // "When this artifact enters or leaves the battlefield, you may tap or untap target
        // creature."
        ("Sewer-veillance Cam", |t, n| {
            cr!("603.6a", "603.6c", "603.10a");
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let arbor = t.battlefield(P1, "Dryad Arbor");
            let creatures = objs(&[z.bear, y.bear, arbor]);
            let mut cam = z.ring;
            for (x, down) in [(y.bear, false), (z.bear, true), (arbor, false)] {
                cam = came_at(t, n, &[obj(x)]);
                offered_n(t, (1, 1), &creatures);
                put_down(t, &[x], down);
                tap_or_untap(t, x);
            }
            die_n(t, z.ring, 0);
            for (to, x) in [
                (Zone::Exile, z.bear),
                (Zone::Hand(P1), y.bear),
                (Zone::Graveyard(P1), arbor),
            ] {
                let c = lent(t, n);
                t.answer_targets(P0, &[obj(x)]);
                t.g.move_object(c, to, MoveCause::Effect, None);
                stacked(t, 1, "it left");
                offered_n(t, (1, 1), &creatures);
                tap_or_untap(t, x);
            }
            assert!(t.on_battlefield(cam));
        }),
        // "Confounding Clouds — When this creature enters, for each opponent, tap up to one target
        // creature that player controls. Each of those creatures doesn't untap during its
        // controller's next untap step."
        ("Juvenile Mist Dragon", |_, n| {
            cr!("603.6a", "115.1", "502.3");
            let t = &mut three();
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let (g1, g2) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P2, "Craw Wurm"),
            );
            let slots = [objs(&[y.bear, g1]), objs(&[x.bear, g2])];
            for picks in [vec![g1, g2], vec![g1], vec![x.bear], vec![]] {
                for (p, own) in [(P1, [y.bear, g1]), (P2, [x.bear, g2])] {
                    let v: Vec<ObjectId> =
                        picks.iter().copied().filter(|i| own.contains(i)).collect();
                    assert!(v.iter().all(|i| whose(t, *i) == p));
                    t.answer_targets(P0, &objs(&v));
                }
                came(t, n);
                nth_offer(t, 1, (0, 1), &slots[0]);
                nth_offer(t, 0, (0, 1), &slots[1]);
                turns(t, &picks, true, &[]);
                for i in &picks {
                    frozen(t, &[*i], if whose(t, *i) == P1 { y.ring } else { x.ring });
                }
                for i in [y.bear, x.bear, g1, g2] {
                    let f = &mut fork(t);
                    put_down(f, &[i], true);
                    f.advance_to(whose(t, i), Step::Upkeep);
                    assert_eq!(tapped(f, i), picks.contains(&i));
                }
                next_main(t, P0);
                next_main(t, P0);
            }
        }),
        // "When this creature enters, if it was kicked, tap up to two target creatures." (Kicker
        // {2}{W})
        ("Kitesail Cleric", |t, n| {
            cr!("702.33d", "603.4");
            ruling!("Kitesail Cleric", "without casting it, you can't kick it");
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let giant = t.battlefield(P1, "Hill Giant");
            let extra = ["Plains", "Wastes", "Wastes"];
            cast_kicked(t, n, &extra, &[], false, 0);
            let c = t.hand(P0, n);
            put_in(t, c, 0);
            for picks in [vec![z.bear, giant], vec![y.bear], vec![]] {
                t.answer_targets(P0, &objs(&picks));
                cast_kicked(t, n, &extra, &[], true, 1);
                offered_n(t, (0, 2), &all(t, |o| o.chars.is_creature()));
                turns(t, &picks, true, &[]);
            }
        }),
        // "When Spider-Woman enters, tap target creature an opponent controls. That creature can't
        // become untapped for as long as you control Spider-Woman."
        ("Spider-Woman, Secret Agent", |_, n| {
            cr!("603.6a", "611.2b", "701.26b");
            let t = &mut three();
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            for (at, how) in [(y.bear, 0), (x.bear, 1), (y.bear, 2)] {
                let s = came_at(t, n, &[obj(at)]);
                offered_n(t, (1, 1), &objs(&[y.bear, x.bear]));
                {
                    // (P0 no longer controls it as the ability resolves.)
                    let f = &mut fork(t);
                    vanish(f, s);
                    turns(f, &[at], true, &[]);
                    f.g.untap(at);
                    assert!(!tapped(f, at));
                }
                turns_here(t, &[at], true);
                let stays = |t: &mut TestGame| {
                    t.g.untap(at);
                    tapped(t, at)
                };
                assert!(stays(t));
                let p = whose(t, at);
                for _ in 0..2 {
                    next_main(t, p);
                    assert!(stays(t), "through its controller's untap steps");
                }
                match how {
                    0 => vanish(t, s),
                    1 => give(t, s, P1),
                    _ => dying(t, s, 0),
                }
                assert!(!stays(t));
                if how == 1 {
                    vanish(t, s);
                }
            }
        }),
        // "When this creature enters, tap target land an opponent controls. That land doesn't untap
        // during its controller's next untap step."
        ("Stensia Innkeeper", |_, n| {
            cr!("603.6a", "502.3");
            let t = &mut three();
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let arbor = t.battlefield(P2, "Dryad Arbor");
            for (at, other) in [(y.land, y.ring), (arbor, x.land)] {
                came_at(t, n, &[obj(at)]);
                offered_n(t, (1, 1), &objs(&[y.land, x.land, arbor]));
                turns(t, &[at], true, &[]);
                frozen(t, &[at], other);
            }
        }),
        // "When this creature enters, tap up to two target creatures your opponents control."
        ("Intrusive Packbeast", |_, n| {
            cr!("603.6a", "115.1");
            let t = &mut three();
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let giant = t.battlefield(P1, "Hill Giant");
            for picks in [
                vec![y.bear, x.bear],
                vec![y.bear, giant],
                vec![x.bear],
                vec![],
            ] {
                t.answer_targets(P0, &objs(&picks));
                came(t, n);
                offered_n(t, (0, 2), &objs(&[y.bear, x.bear, giant]));
                turns(t, &picks, true, &[]);
            }
        }),
    ]);
}
