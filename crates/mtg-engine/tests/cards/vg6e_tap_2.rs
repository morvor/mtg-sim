//! verified-gap-6 (chunk 3): triggered abilities that tap or untap, second part: when it enters
//! or is turned face up, when something enters, leaves, is cast, discarded or targeted, and in
//! combat.

use super::vg4g_common::{attack_n as attack_once, cast_n as cast_once, legal_attack};
use super::vg6e_common::*;
use mtg_engine::game::{GameConfig, Variant};

/// The creatures `p` doesn't control.
fn not_of(p: PlayerId) -> impl Fn(&TestGame) -> Vec<Entity> {
    move |t| {
        let mut v = creatures(t);
        v.retain(|e| matches!(e, Entity::Object(o) if whose(t, *o) != p));
        v
    }
}

fn creatures(t: &TestGame) -> Vec<Entity> {
    all(t, |o| o.chars.is_creature())
}

fn permanents(t: &TestGame) -> Vec<Entity> {
    all(t, |_| true)
}

/// `p` discards a new card (an effect has them do so); exactly `n` abilities trigger.
#[track_caller]
fn discards_one(t: &mut TestGame, p: PlayerId, n: usize) {
    let c = t.hand(p, ["Forest", "Hill Giant", "Memnite"][p.idx()]);
    t.g.discard(p, c, None);
    stacked(t, n, "a card was discarded");
}

#[test]
fn vg6e_tap_or_untap_when_it_enters_or_is_turned_face_up() {
    cases(&[
        // "When this creature enters, you may tap it. If you do, proliferate."
        ("Gitaxian Anatomist", |t, n| {
            cr!("603.6a", "608.2c", "701.34a");
            ruling!(
                "Gitaxian Anatomist",
                "including ones controlled by opponents"
            );
            ruling!(
                "Gitaxian Anatomist",
                "it must get one of each kind of counter it already has"
            );
            ruling!(
                "Gitaxian Anatomist",
                "you don't have to choose any permanents at all"
            );
            let (bear, giant) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Hill Giant"),
            );
            for (x, k) in [(giant, "charge"), (giant, "stun"), (bear, "+1/+1")] {
                add(t, x, k, 2);
            }
            t.g.player_mut(P1).counters.insert("poison".into(), 4);
            let g = came(t, n);
            {
                let f = &mut fork(t);
                put_down(f, &[g], true);
                let was = snap(f);
                f.answer_yes(P0, true);
                f.answer_choose(P0, &[obj(giant)]);
                f.resolve();
                was.diff(f, &[]);
            }
            res1_may(&mut fork(t), false, &[]);
            let down = format!("{n}@0 tapped");
            res1_may(&mut fork(t), true, &[&down]);
            t.answer_choose(P0, &[obj(giant), pl(P1)]);
            let more = [
                &down,
                "Hill Giant@1 charge=3",
                "Hill Giant@1 stun=3",
                "P1 poison=5",
            ];
            res1_may(t, true, &more);
            chose(t, P0, (0, 3), &[obj(bear), obj(giant), pl(P1)]);
            only_asked_p0(t);
        }),
        // "When this creature enters, you may tap or untap target creature."
        ("Bounding Krasis", |t, n| {
            cr!("603.6a", "115.1d");
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let arbor = t.battlefield(P1, "Dryad Arbor");
            aims(
                t,
                &[y.bear, z.bear, arbor],
                &creatures,
                &mut |t| _ = came(t, n),
                tap_or_untap,
            );
        }),
        // "When this creature is turned face up, untap it."
        ("Liege of the Axe", |t, n| {
            cr!("708.8", "708.9", "702.37e");
            ruling!("Liege of the Axe", "or when an effect turns it face up");
            ruling!(
                "Liege of the Axe",
                "It will not trigger on being revealed or on leaving the battlefield."
            );
            only_when_turned_up(n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let l = face_down(t, n, K::Morph, 0);
            put_down(t, &[l, bear], true);
            turn_up(t, P0, l, &["Plains", "Wastes"], 1);
            assert!(tapped(t, l), "turning it face up doesn't untap it");
            turns(t, &[l], false, &[]);
        }),
        // "When this creature is turned face up, you may tap or untap target creature." (Disguise)
        ("Granite Witness", |t, n| {
            cr!("708.8", "708.9", "702.168d", "115.1d");
            ruling!(
                "Granite Witness",
                "you may turn the face-down creature face up by revealing"
            );
            ruling!(
                "Granite Witness",
                "doesn't cause any enters-the-battlefield abilities to trigger"
            );
            ruling!(
                "Granite Witness",
                "doesn't change whether that permanent is tapped or untapped"
            );
            let z = zoo(t, P0);
            t.enter(P0, n);
            stacked(t, 0, "it entered face up");
            let y = zoo(t, P1);
            let other = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, other, &["Island"], 0);
            let w = face_down(t, n, K::Disguise, 0);
            die_n(t, w, 0);
            let mut w = w;
            aims(
                t,
                &[y.bear, z.bear],
                &creatures,
                &mut |t| {
                    w = face_down(t, n, K::Disguise, 0);
                    put_down(t, &[w], true);
                    turn_up(t, P0, w, &["Island", "Plains"], 1);
                    assert!(tapped(t, w));
                },
                tap_or_untap,
            );
            let w = face_down(t, n, K::Disguise, 0);
            t.answer_targets(P0, &[obj(w)]);
            turn_up(t, P0, w, &["Island", "Plains"], 1);
            tap_or_untap(t, w);
        }),
    ]);
}

#[test]
fn vg6e_tap_when_something_enters_or_leaves() {
    cases(&[
        // "Landfall — Whenever a land you control enters, choose one — • Tap target creature an
        // opponent controls. • Untap target creature you control."
        ("Elven Raft-Steerer", |_, n| {
            cr!("603.6a", "603.3c");
            ruling!(
                "Elven Raft-Steerer",
                "It triggers whenever you play a land, as well as"
            );
            ruling!(
                "Elven Raft-Steerer",
                "doesn't trigger if a permanent already on the battlefield becomes a land"
            );
            ruling!(
                "Elven Raft-Steerer",
                "each landfall ability of permanents you control will trigger"
            );
            let t = &mut three();
            let s = t.battlefield(P0, n);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let giant = lent(t, "Hill Giant");
            enters_n(t, "Sol Ring", 0);
            enters(t, P1, "Forest", 0);
            jump(t, P1);
            enters(t, P1, "Forest", 0);
            jump(t, P0);
            cast_n(t, P0, "Imprisoned in the Moon", &[obj(y.bear)], 0);
            t.resolve();
            stacked(t, 0, "a creature became a land");
            assert!(t.obj_now(y.bear).chars.is(CardType::Land));
            let bear = t.battlefield(P1, "Grizzly Bears");
            let mode = |t: &mut TestGame, m: usize, at: ObjectId| {
                t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![m]));
                t.answer_targets(P0, &[obj(at)]);
            };
            for (m, at) in [(0, bear), (1, giant), (0, x.bear), (1, s), (1, z.bear)] {
                mode(t, m, at);
                next_main(t, P0);
                if at == s {
                    let l = t.hand(P0, "Swamp");
                    t.play_land(P0, l).unwrap();
                    stacked(t, 1, "a land was played");
                } else {
                    enters_n(t, "Dryad Arbor", 1);
                }
                assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
                if m == 0 {
                    offered_n(t, (1, 1), &objs(&[bear, x.bear]));
                } else {
                    let mine = all(t, |o| o.chars.is_creature() && o.controller == P0);
                    offered_n(t, (1, 1), &mine);
                }
                turns_here(t, &[at], m == 0);
                t.clear_answers();
            }
            t.battlefield(P0, n);
            enters_n(t, "Forest", 2);
        }),
        // "Landfall — Whenever a land you control enters, tap target creature an opponent controls."
        ("Makindi Ox", |_, n| {
            cr!("603.6a", "115.1d");
            ruling!(
                "Makindi Ox",
                "It triggers whenever you play a land, as well as"
            );
            ruling!(
                "Makindi Ox",
                "doesn't trigger if a permanent already on the battlefield becomes a land"
            );
            ruling!(
                "Makindi Ox",
                "each landfall ability of the permanents you control will trigger"
            );
            let t = &mut three();
            t.battlefield(P0, n);
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            enters_n(t, "Sol Ring", 0);
            enters(t, P1, "Forest", 0);
            jump(t, P1);
            enters(t, P1, "Forest", 0);
            jump(t, P0);
            cast_n(t, P0, "Imprisoned in the Moon", &[obj(y.bear)], 0);
            t.resolve();
            stacked(t, 0, "a creature became a land");
            let giant = t.battlefield(P1, "Hill Giant");
            let mut played = false;
            aims(
                t,
                &[giant, x.bear, giant],
                &not_of(P0),
                &mut |t| {
                    if played {
                        enters_n(t, "Dryad Arbor", 1);
                    } else {
                        let l = t.hand(P0, "Swamp");
                        t.play_land(P0, l).unwrap();
                        stacked(t, 1, "a land was played");
                    }
                    played = true;
                },
                taps,
            );
            t.battlefield(P0, n);
            enters_n(t, "Forest", 2);
        }),
        // "Whenever an artifact is put into a graveyard from the battlefield, you may untap this
        // artifact."
        ("Summoning Station", |t, n| {
            cr!("603.6c", "603.10a");
            let s = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            let bear = t.battlefield(P1, "Grizzly Bears");
            die_n(t, bear, 0);
            let ring = t.battlefield(P1, "Sol Ring");
            goes(t, ring, Zone::Exile, 0);
            let ring = t.battlefield(P0, "Sol Ring");
            goes(t, ring, Zone::Hand(P0), 0);
            let ring = t.hand(P0, "Sol Ring");
            t.g.discard(P0, ring, None);
            stacked(t, 0, "it was put there from a hand");
            for (p, x) in [(P0, "Sol Ring"), (P1, "Memnite"), (P1, "Bonesplitter")] {
                let x = t.battlefield(p, x);
                die_n(t, x, 1);
                may_turn(t, s, false);
            }
            let clue = copy_token(t, P1, "Sol Ring");
            die_n(t, clue, 1);
            {
                let f = &mut fork(t);
                vanish(f, s);
                let was = snap(f);
                f.answer_yes(P0, true);
                f.resolve();
                was.diff(f, &[]);
            }
            may_turn(t, s, false);
            die_n(t, s, 1);
        }),
        // "Whenever an artifact you control enters, you may tap target permanent."
        ("Lumengrid Sentinel", |t, n| {
            cr!("603.6a", "115.1d");
            let s = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            enters_n(t, "Grizzly Bears", 0);
            enters(t, P1, "Sol Ring", 0);
            jump(t, P1);
            enters(t, P1, "Sol Ring", 0);
            jump(t, P0);
            let kinds = [
                "Sol Ring",
                "Memnite",
                "Bonesplitter",
                "Darksteel Citadel",
                "Sol Ring",
            ];
            let mut i = 0;
            let act = |t: &mut TestGame, x: ObjectId| may_turn(t, x, true);
            aims(
                t,
                &[y.land, z.jace, y.seal, s, y.bear],
                &permanents,
                &mut |t| {
                    enters_n(t, kinds[i], 1);
                    i += 1;
                },
                act,
            );
        }),
        // "Whenever another Zombie you control enters, you may tap target artifact or creature."
        ("Binding Mummy", |t, n| {
            cr!("603.6a", "115.1d");
            let m = enters(t, P0, n, 0);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P1, "Sol Ring");
            enters_n(t, "Hill Giant", 0);
            enters(t, P1, "Walking Corpse", 0);
            jump(t, P1);
            enters(t, P1, "Walking Corpse", 0);
            jump(t, P0);
            let kinds = ["Walking Corpse", "Changeling Outcast", "Drowned", n];
            let mut i = 0;
            let act = |t: &mut TestGame, x: ObjectId| may_turn(t, x, true);
            aims(
                t,
                &[y.ring, z.bear, m],
                &|t| {
                    all(t, |o| {
                        o.chars.is(CardType::Artifact) || o.chars.is_creature()
                    })
                },
                &mut |t| {
                    enters_n(t, kinds[i], 1);
                    i += 1;
                },
                act,
            );
        }),
        // "Whenever an enchantment you control enters, tap up to one target creature and goad it."
        ("Killian, Decisive Mentor", |_, n| {
            cr!("603.6a", "701.15a", "115.1d");
            ruling!(
                "Killian, Decisive Mentor",
                "Being goaded isn't an ability the creature has."
            );
            ruling!(
                "Killian, Decisive Mentor",
                "that's been goaded is tapped, is affected by"
            );
            let t = &mut three();
            let k = t.battlefield(P0, n);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            enters_n(t, "Sol Ring", 0);
            enters(t, P1, "Seal of Fire", 0);
            jump(t, P1);
            enters(t, P1, "Seal of Fire", 0);
            jump(t, P0);
            let every = objs(&[k, z.bear, y.bear, x.bear]);
            for (at, e) in [
                (Some(y.bear), "Seal of Fire"),
                (Some(z.bear), "Glorious Anthem"),
                (Some(x.bear), "Seal of Fire"),
                (None, "Seal of Fire"),
            ] {
                t.answer_targets(P0, &objs(&at.into_iter().collect::<Vec<_>>()));
                enters_n(t, e, 1);
                offered_n(t, (0, 1), &every);
                let Some(at) = at else {
                    res1(t, &[]);
                    continue;
                };
                turns(t, &[at], true, &[]);
                assert_eq!(goaders(t, at), [P0]);
            }
            assert!(goaders(t, k).is_empty());
            // It's goaded until P0's next turn, by P0: in P1's turn it attacks P2.
            for (p, own, other) in [(P1, y.bear, P2), (P2, x.bear, P1)] {
                let f = &mut fork(t);
                f.advance_to(p, Step::PrecombatMain);
                assert!(!tapped(f, own));
                assert!(legal_attack(f, &[(own, pl(other))]));
                assert!(!legal_attack(f, &[(own, pl(P0))]));
                assert!(!legal_attack(f, &[]));
                put_down(f, &[own], true);
                assert!(legal_attack(f, &[]), "tapped");
            }
            next_main(t, P0);
            assert!([z.bear, y.bear, x.bear]
                .iter()
                .all(|i| goaders(t, *i).is_empty()));
        }),
        // "Whenever this creature or another artifact creature dies, you may untap target
        // artifact."
        ("Dross Scorpion", |t, n| {
            cr!("603.6c", "603.10a", "700.4");
            let s = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            for x in [z.bear, y.ring] {
                die_n(t, x, 0);
            }
            let m = t.battlefield(P0, "Memnite");
            goes(t, m, Zone::Exile, 0);
            let ring = t.battlefield(P1, "Sol Ring");
            let artifacts = |t: &TestGame| all(t, |o| o.chars.is(CardType::Artifact));
            let act = |t: &mut TestGame, x: ObjectId| may_turn(t, x, false);
            let dies = [
                (P1, "Memnite"),
                (P0, "Yotian Soldier"),
                (P1, "Yotian Soldier"),
            ];
            let mut i = 0;
            aims(
                t,
                &[z.ring, ring, s],
                &artifacts,
                &mut |t| {
                    let x = t.battlefield(dies[i].0, dies[i].1);
                    die_n(t, x, 1);
                    i += 1;
                },
                act,
            );
            aims(t, &[ring], &artifacts, &mut |t| die_n(t, s, 1), act);
        }),
    ]);
}

#[test]
fn vg6e_tap_when_day_changes_or_a_card_is_discarded() {
    cases(&[
        // "Whenever a player discards a card, you may pay {1}{U}. If you do, you may tap or untap
        // target permanent."
        ("Telekinetic Bonds", |_, n| {
            cr!("701.9a", "118.12", "118.3");
            let t = &mut three();
            t.battlefield(P0, n);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let c = t.hand(P1, "Forest");
            t.g.move_object(c, Zone::Graveyard(P1), MoveCause::Effect, None);
            stacked(t, 0, "it wasn't discarded");
            for (p, at) in [(P0, y.land), (P1, z.seal), (P2, x.jace)] {
                t.answer_targets(P0, &[obj(at)]);
                discards_one(t, p, 1);
                offered_n(t, (1, 1), &permanents(t));
                for from in [false, true] {
                    // (No blue mana: P0 can't pay.)
                    let f = &mut fork(t);
                    put_down(f, &[at], from);
                    f.lands(P0, "Wastes", 2);
                    f.lands(P1, "Island", 2);
                    put_down(f, &[z.land], false);
                    res1(&mut fork(f), &[]);
                    let island = f.battlefield(P0, "Island");
                    put_down(f, &[z.land], true);
                    let mana = |f: &TestGame| {
                        let all = f.g.battlefield.iter();
                        all.filter(|i| tapped(f, **i) && whose(f, **i) == P0 && **i != at)
                            .count()
                    };
                    let before = mana(f);
                    for (pay, act) in [(false, true), (true, false), (true, true)] {
                        let g = &mut fork(f);
                        g.clear_answers();
                        g.answer_yes(P0, pay);
                        g.answer_yes(P0, act);
                        g.answer(P0, DecisionKind::Option, Answer::Index(from as usize));
                        g.resolve();
                        assert_eq!(tapped(g, at), from != (pay && act));
                        assert_eq!(mana(g) - before, if pay { 2 } else { 0 });
                        assert_eq!(tapped(g, island), pay);
                        only_asked_p0(g);
                    }
                }
                counter_top(t);
            }
        }),
        // "Whenever day becomes night or night becomes day, you may tap or untap target nonland
        // permanent."
        ("Component Collector", |t, n| {
            cr!("732.1a", "732.2");
            ruling!(
                "Component Collector",
                "only triggers if it was already either day/night"
            );
            ruling!(
                "Component Collector",
                "of the previous turn cast no spells during their turn"
            );
            ruling!(
                "Component Collector",
                "cast two or more spells during their turn, it becomes day"
            );
            let c = enters(t, P0, n, 0);
            assert_eq!(t.g.day, Some(true));
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.g.day, Some(false), "P0 cast nothing");
            counter_top(t);
            next_main(t, P0);
            for _ in 0..2 {
                cast_resolve(t, P0, "Reach Through Mists", &[]);
            }
            trigger_at(t, P1, Step::Upkeep, 1);
            assert_eq!(t.g.day, Some(true), "P0 cast two spells");
            counter_top(t);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P1, "Dryad Arbor");
            aims(
                t,
                &[y.bear, z.seal, y.jace, z.ring, c],
                &|t| all(t, |o| !o.chars.is(CardType::Land)),
                &mut |t| {
                    let day = t.g.day == Some(true);
                    t.g.set_day(day);
                    stacked(t, 0, "it stayed as it was");
                    t.g.set_day(!day);
                    stacked(t, 1, "day and night changed");
                },
                tap_or_untap,
            );
        }),
    ]);
}

#[test]
fn vg6e_tap_when_a_spell_is_cast_or_a_land_is_played() {
    cases(&[
        // "Whenever you cast a creature spell during an opponent's turn, tap up to one target
        // creature."
        ("Breath of the Sleepless", |_, n| {
            cr!("603.2", "601.2i", "102.2");
            let t = &mut three();
            t.battlefield(P0, n);
            t.battlefield(P0, "Vedalken Orrery");
            t.battlefield(P1, "Vedalken Orrery");
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            cast_once(t, P0, "Grizzly Bears", &[], 0);
            t.resolve_all();
            for (p, at) in [(P1, Some(y.bear)), (P2, Some(z.bear)), (P1, None)] {
                next_main(t, p);
                cast_once(t, P0, "Shock", &[pl(P1)], 0);
                cast_once(t, P0, "Sol Ring", &[], 0);
                cast_once(t, P1, "Memnite", &[], 0);
                t.resolve_all();
                enters_n(t, "Memnite", 0);
                t.answer_targets(P0, &objs(&at.into_iter().collect::<Vec<_>>()));
                cast_once(t, P0, "Yotian Soldier", &[], 1);
                offered_n(t, (0, 1), &creatures(t));
                turns_here(t, &at.into_iter().collect::<Vec<_>>(), true);
                t.resolve_all();
            }
        }),
        // "Whenever you cast a Merfolk spell, you may tap or untap target permanent."
        ("Merrow Reejerey", |t, n| {
            cr!("603.2", "601.2i");
            let m = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            cast_n(t, P0, "Hill Giant", &[], 0);
            next_main(t, P1);
            cast_n(t, P1, "Coral Commando", &[], 0);
            t.resolve_all();
            next_main(t, P0);
            enters_n(t, "Coral Commando", 0);
            let kinds = [
                "Coral Commando",
                "Merrow Commerce",
                "Woodland Changeling",
                n,
            ];
            let mut i = 0;
            aims(
                t,
                &[y.land, z.jace, y.seal, m],
                &permanents,
                &mut |t| {
                    cast_n(t, P0, kinds[i], &[], 1);
                    i += 1;
                },
                tap_or_untap,
            );
        }),
        // "Whenever you cast a spell from your graveyard, tap target creature you don't control."
        ("Devoted Grafkeeper // Departed Soulkeeper", |_, n| {
            cr!("603.2", "601.2i", "702.146a");
            ruling!(
                "Devoted Grafkeeper",
                "You may cast this card transformed from your graveyard by paying"
            );
            let t = &mut three();
            t.battlefield(P0, n);
            zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            cast_n(t, P0, "Think Twice", &[], 0);
            t.resolve_all();
            flashback_n(t, P1, "Think Twice", &["Island"; 3], &[], 0);
            t.resolve_all();
            let c = t.graveyard(P0, "Hill Giant");
            goes(t, c, Zone::Battlefield, 0);
            // P0 casts one from another player's graveyard.
            let c = t.graveyard(P1, "Shock");
            cast_once(t, P0, "Memory Plunder", &[obj(c)], 0);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve();
            stacked(t, 1, "P0 cast Shock");
            t.resolve();
            assert_eq!(t.life(P1), 18);
            let mut i = 0;
            aims(
                t,
                &[y.bear, x.bear],
                &not_of(P0),
                &mut |t| {
                    i += 1;
                    if i == 1 {
                        flashback_n(t, P0, "Think Twice", &["Island"; 3], &[], 1);
                    } else {
                        let c = t.graveyard(P0, n);
                        for l in ["Island", "Plains", "Wastes"] {
                            t.battlefield(P0, l);
                        }
                        t.cast(P0, c).method(CastMethod::Keyword(K::Disturb)).go();
                        stacked(t, 2, "it was cast from the graveyard");
                    }
                },
                taps,
            );
            assert_eq!(t.named_on_battlefield("Departed Soulkeeper").len(), 1);
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, you may tap target
        // creature."
        ("Elite Skirmisher", |t, n| {
            cr!("603.2", "601.2i");
            ruling!(
                "Elite Skirmisher",
                "only once per spell, even if that spell targets"
            );
            ruling!(
                "Elite Skirmisher",
                "won't trigger when a copy of a spell is created on the stack"
            );
            ruling!(
                "Elite Skirmisher",
                "will resolve before the spell that caused them to trigger"
            );
            let s = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            cast_n(t, P0, "Giant Growth", &[obj(z.bear)], 0);
            cast_n(t, P1, "Giant Growth", &[obj(s)], 0);
            t.resolve_all();
            let act = |t: &mut TestGame, x: ObjectId| {
                may_turn(t, x, true);
                stacked(t, 1, "the spell is still to resolve");
                assert_eq!(t.pt(t.named_on_battlefield("Elite Skirmisher")[0]), (3, 1));
                if x == t.named_on_battlefield("Elite Skirmisher")[0] {
                    // A copy with it as a target.
                    let spell = t.g.stack[0];
                    cast_once(t, P0, "Twincast", &[obj(spell)], 0);
                    t.resolve();
                    stacked(t, 2, "the spell and its copy");
                }
            };
            let mut i = 0;
            aims(
                t,
                &[y.bear, z.bear, s],
                &creatures,
                &mut |t| {
                    i += 1;
                    next_main(t, P0);
                    if i == 2 {
                        t.clear_answers();
                        for _ in 0..3 {
                            t.answer_targets(P0, &[obj(s)]);
                        }
                        t.answer_targets(P0, &[obj(z.bear)]);
                        for l in ["Forest", "Plains"] {
                            t.battlefield(P0, l);
                        }
                        let c = t.hand(P0, "Seeds of Strength");
                        t.cast(P0, c).go();
                        stacked(t, 2, "once for three targets");
                    } else {
                        cast_once(t, P0, "Giant Growth", &[obj(s)], 1);
                    }
                },
                act,
            );
        }),
        // "Whenever you cast your second spell each turn, untap target creature, then
        // investigate."
        ("Elmar, Ulvenwald Informant", |t, n| {
            cr!("603.2", "601.2i", "701.16a");
            t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            for (p, at) in [(P0, y.bear), (P1, z.bear), (P0, z.bear)] {
                next_main(t, p);
                cast_once(t, P1, "Reach Through Mists", &[], 0);
                cast_once(t, P1, "Reach Through Mists", &[], 0);
                cast_once(t, P0, "Reach Through Mists", &[], 0);
                t.resolve_all();
                t.answer_targets(P0, &[obj(at)]);
                cast_once(t, P0, "Reach Through Mists", &[], 1);
                offered_n(t, (1, 1), &creatures(t));
                {
                    let f = &mut fork(t);
                    vanish(f, at);
                    res1_here(f, &[]);
                }
                put_down(t, &[at], true);
                let up = turned(t, at, false);
                res1_here(t, &[&up, "new Clue Token@0"]);
                t.resolve_all();
                cast_once(t, P0, "Reach Through Mists", &[], 0);
                t.resolve_all();
            }
        }),
        // "Valiant — Whenever this creature becomes the target of a spell or ability you control
        // for the first time each turn, tap target creature an opponent controls."
        ("Mouse Trapper", |_, n| {
            cr!("603.2", "115.1");
            ruling!(
                "Mouse Trapper",
                "will resolve before the spell or ability that caused them"
            );
            ruling!(
                "Mouse Trapper",
                "If you create a copy of a spell on the stack and target a creature"
            );
            let t = &mut three();
            let m = t.battlefield(P0, n);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let e = t.battlefield(P0, "Bonesplitter");
            t.lands(P0, "Wastes", 1);
            cast_once(t, P0, "Giant Growth", &[obj(z.bear)], 0);
            cast_once(t, P1, "Giant Growth", &[obj(m)], 0);
            t.resolve_all();
            let mut i = 0;
            aims(
                t,
                &[y.bear, x.bear, y.bear],
                &not_of(P0),
                &mut |t| {
                    i += 1;
                    match i {
                        1 => {
                            t.clear_answers();
                            act(t, P0, e, "equip", &[obj(m)]).unwrap();
                            t.answer_targets(P0, &[obj(y.bear)]);
                            stacked(t, 2, "the target of an ability");
                        }
                        2 => {
                            cast_once(t, P0, "Giant Growth", &[obj(m)], 0);
                            t.resolve_all();
                            next_main(t, P1);
                            cast_once(t, P0, "Giant Growth", &[obj(m)], 1);
                        }
                        _ => {
                            next_main(t, P0);
                            let g = cast_once(t, P0, "Giant Growth", &[obj(z.bear)], 0);
                            cast_once(t, P0, "Twincast", &[obj(g)], 0);
                            t.clear_answers();
                            t.answer_yes(P0, true);
                            t.answer_targets(P0, &[obj(m)]);
                            t.answer_targets(P0, &[obj(y.bear)]);
                            t.resolve();
                            stacked(t, 3, "the target of a copy");
                        }
                    }
                },
                |t, x| {
                    let k = t.stack_len();
                    turns_here(t, &[x], true);
                    assert_eq!(t.stack_len(), k - 1);
                    assert!(k > 1, "what targeted it is still to resolve");
                },
            );
        }),
        // "Whenever you play an Island, you may untap this creature."
        ("Jokulmorder", |t, n| {
            cr!("603.2", "305.1", "502.3");
            let j = t.battlefield(P0, n);
            put_down(t, &[j], true);
            enters_n(t, "Island", 0);
            for (l, k) in [
                ("Forest", 0),
                ("Island", 1),
                ("Volcanic Island", 1),
                ("Snow-Covered Island", 1),
            ] {
                next_main(t, P0);
                assert!(tapped(t, j), "it doesn't untap during the untap step");
                let c = t.hand(P0, l);
                t.play_land(P0, c).unwrap();
                stacked(t, k, l);
                if k == 1 {
                    may_turn(t, j, false);
                    put_down(t, &[j], true);
                }
            }
            next_main(t, P1);
            let c = t.hand(P1, "Island");
            t.play_land(P1, c).unwrap();
            stacked(t, 0, "P1 played an Island");
        }),
    ]);
}

#[test]
fn vg6e_tap_when_creatures_are_blocked() {
    cases(&[
        // "Whenever a creature you control becomes blocked, you may untap that creature and remove
        // it from combat."
        ("Gustcloak Savior", |_, n| {
            cr!("509.3c", "506.4", "506.4c");
            let t = &mut three();
            let s = t.battlefield(P0, n);
            let [a, b, c] = ["Hill Giant", "Craw Wurm", "Watchwolf"].map(|c| t.battlefield(P0, c));
            let v = ["Grizzly Bears", "Savannah Lions", "Memnite"].map(|c| t.battlefield(P1, c));
            attack_once(t, &[a, b, c], 0);
            super::vg4h_common::block_n(t, &[(v[0], a), (v[1], a), (v[2], b)], 2);
            let top = *t.g.stack.last().unwrap();
            let first = if t.g.stack_ctx(top).event.and_then(|e| e.object) == Some(a) {
                a
            } else {
                b
            };
            let second = if first == a { b } else { a };
            res1_may(t, false, &[]);
            assert!(t.g.is_attacking(first) && tapped(t, first));
            let up = turned(t, second, false);
            res1_may(
                t,
                true,
                &[
                    &up,
                    &format!("{} not attacking", up.trim_end_matches(" not tapped")),
                ],
            );
            assert!(!t.g.is_attacking(second) && t.g.is_attacking(first) && t.g.is_attacking(c));
            only_asked_p0(t);
            t.advance_to(P0, Step::EndOfCombat);
            let hit = |i: usize| t.obj_now(v[i]).damage > 0 || !t.on_battlefield(v[i]);
            assert_eq!(hit(2), second != b, "the one removed dealt no damage");
            // Another player's creature that becomes blocked.
            next_main(t, P1);
            super::vg4h_common::attack_as(t, &[(v[0], pl(P0))], 0);
            super::vg4h_common::block_n(t, &[(s, v[0])], 0);
        }),
        // "Whenever enchanted creature becomes blocked, tap all lands defending player controls."
        ("Pretender's Claim", |_, n| {
            cr!("509.3c", "508.5");
            let t = &mut three();
            let bear = t.battlefield(P0, "Craw Wurm");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.lands(P0, "Swamp", 2);
            t.lands(P2, "Forest", 1);
            let lands = [
                t.battlefield(P1, "Island"),
                t.battlefield(P1, "Dryad Arbor"),
            ];
            t.battlefield(P1, "Sol Ring");
            let v = [
                t.battlefield(P1, "Wall of Stone"),
                t.battlefield(P1, "Kraken Hatchling"),
            ];
            let mine = t.battlefield(P0, "Wall of Stone");
            for i in [bear, theirs] {
                let e = t.battlefield(P0, n);
                attach(t, e, i);
            }
            attack_once(t, &[bear, giant], 0);
            super::vg4h_common::block_n(&mut fork(t), &[(v[0], giant)], 0);
            super::vg4h_common::block_n(t, &[(v[0], bear), (v[1], bear)], 1);
            turns(t, &lands, true, &[]);
            // P1's enchanted creature attacks P0, then P2.
            next_main(t, P1);
            super::vg4h_common::attack_as(t, &[(theirs, pl(P0))], 0);
            super::vg4h_common::block_n(t, &[(mine, theirs)], 1);
            let own: Vec<ObjectId> =
                t.g.battlefield
                    .iter()
                    .copied()
                    .filter(|i| whose(t, *i) == P0 && t.obj_now(*i).chars.is(CardType::Land))
                    .collect();
            assert_eq!(own.len(), 2);
            turns_here(t, &own, true);
        }),
        // "Whenever this creature becomes blocked, untap up to three lands you control."
        ("Azusa's Many Journeys // Likeness of the Seeker", |t, n| {
            cr!("509.3c", "608.2d");
            let s = back_face(t, P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let v = [
                t.battlefield(P1, "Wall of Stone"),
                t.battlefield(P1, "Kraken Hatchling"),
            ];
            t.lands(P1, "Forest", 2);
            let mut lands = vec![];
            for l in ["Forest", "Island", "Dryad Arbor", "Swamp", "Plains"] {
                lands.push(t.battlefield(P0, l));
            }
            t.battlefield(P0, "Sol Ring");
            attack_once(t, &[s, bear], 0);
            super::vg4h_common::block_n(&mut fork(t), &[(v[0], bear)], 0);
            super::vg4h_common::block_n(t, &[(v[0], s), (v[1], s)], 1);
            for picks in [&lands[1..4], &lands[..1], &[]] {
                let f = &mut fork(t);
                put_down(f, &lands, true);
                f.answer_choose(P0, &objs(picks));
                let up: Vec<String> = picks.iter().map(|x| turned(f, *x, false)).collect();
                res1(f, &up.iter().map(|l| l.as_str()).collect::<Vec<_>>());
                chose(f, P0, (0, 3), &objs(&lands));
                only_asked_p0(f);
            }
        }),
    ]);
}

#[test]
fn vg6e_tap_when_creatures_attack() {
    cases(&[
        // "Whenever a Samurai or Warrior you control attacks alone, tap target creature you don't
        // control."
        ("Imperial Subduer", |_, n| {
            cr!("508.3e", "506.5");
            let t = &mut three();
            let s = t.battlefield(P0, n);
            let v = ["Coral Commando", "Woodland Changeling", "Hill Giant"]
                .map(|c| t.battlefield(P0, c));
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let theirs = t.battlefield(P1, "Coral Commando");
            attack_once(t, &[v[2]], 0);
            new_turn(t, &v);
            attack_once(t, &[s, v[0]], 0);
            new_turn(t, &[s, v[0], v[1]]);
            next_main(t, P1);
            super::vg4h_common::attack_as(t, &[(theirs, pl(P2))], 0);
            let mut who = [s, v[0], v[1]].into_iter();
            aims(
                t,
                &[y.bear, x.bear, theirs],
                &not_of(P0),
                &mut |t| {
                    new_turn(t, &[]);
                    attack_n(t, &[who.next().unwrap()], 1);
                },
                taps,
            );
        }),
        // "Whenever equipped creature attacks, if it's the first combat phase of the turn, untap
        // it. After this phase, there is an additional combat phase."
        ("Genji Glove", |t, n| {
            cr!("508.3a", "603.4", "500.8");
            let g = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Craw Wurm");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            attack_once(&mut fork(t), &[bear, giant], 0);
            attach(t, g, bear);
            attack_once(&mut fork(t), &[giant], 0);
            attack_once(t, &[bear, giant], 1);
            assert_eq!(combats_left(t), 0);
            {
                let f = &mut fork(t);
                vanish(f, bear);
                res1(f, &[]);
                assert_eq!(
                    combats_left(f),
                    1,
                    "it's gone, but the combat phase is added"
                );
            }
            turns(t, &[bear], false, &[]);
            assert_eq!(combats_left(t), 1);
            t.advance_to(P0, Step::EndOfCombat);
            life_is(t, P1, 20);
            attacks_next(t, bear, 0);
            assert_eq!(combats_left(t), 0);
            // P1's equipped creature, in P1's turn.
            attach(t, g, theirs);
            next_main(t, P1);
            super::vg4h_common::attack_as(t, &[(theirs, pl(P0))], 1);
            turns_here(t, &[theirs], false);
            assert_eq!(combats_left(t), 1);
        }),
        // "Whenever Raph & Leo attack, if it's the first combat phase of the turn, untap one or
        // two target attacking creatures. After this phase, there is an additional combat phase."
        ("Raph & Leo, Sibling Rivals", |t, n| {
            cr!("508.3a", "603.4", "500.8", "115.1d");
            let r = t.battlefield(P0, n);
            let v = ["Hill Giant", "Yotian Soldier", "Craw Wurm"].map(|c| t.battlefield(P0, c));
            t.battlefield(P1, "Grizzly Bears");
            attack_once(&mut fork(t), &[v[0]], 0);
            for picks in [vec![r, v[0]], vec![v[1]], vec![r]] {
                new_turn(t, &[r, v[0], v[1]]);
                put_down(t, &[v[2]], true);
                t.clear_answers();
                t.answer_targets(P0, &objs(&picks));
                attack_once(t, &[r, v[0], v[1]], 1);
                offered_n(t, (1, 2), &objs(&[r, v[0], v[1]]));
                assert_eq!(combats_left(t), 0);
                turns(t, &picks, false, &[]);
                assert_eq!(combats_left(t), 1);
                t.advance_to(P0, Step::EndOfCombat);
                untap(t, r);
                attacks_next(t, r, 0);
                assert_eq!(combats_left(t), 0);
            }
        }),
        // "Whenever one or more creatures attack you, if this creature is untapped, you may untap
        // all creatures you control."
        ("Reveille Squad", |_, n| {
            cr!("508.3b", "603.4");
            let t = &mut three();
            let r = t.battlefield(P0, n);
            let (z, y) = (zoo(t, P0), zoo(t, P1));
            let giant = lent(t, "Hill Giant");
            let wolf = t.battlefield(P1, "Watchwolf");
            let two = |to: Entity| [(y.bear, to), (wolf, to)];
            attack_once(&mut fork(t), &[z.bear], 0);
            next_main(t, P1);
            for to in [pl(P2), obj(z.jace)] {
                super::vg4h_common::attack_as(&mut fork(t), &two(to), 0);
            }
            {
                let f = &mut fork(t);
                put_down(f, &[r], true);
                super::vg4h_common::attack_as(f, &two(pl(P0)), 0);
            }
            super::vg4h_common::attack_as(t, &two(pl(P0)), 1);
            put_down(t, &[z.bear, giant, z.ring, z.land], true);
            {
                let f = &mut fork(t);
                put_down(f, &[r], true);
                let was = snap(f);
                f.answer_yes(P0, true);
                f.resolve();
                was.diff(f, &[]);
            }
            res_may_here(&mut fork(t), false, &[]);
            let up = [turned(t, z.bear, false), turned(t, giant, false)];
            res_may_here(t, true, &[&up[0], &up[1]]);
            only_asked_p0(t);
        }),
        // "Whenever you exert a creature, tap target creature an opponent controls."
        ("Vizier of the True", |_, n| {
            cr!("701.43a", "701.43d", "508.1g");
            ruling!(
                "Vizier of the True",
                "when you exert that creature or any other creature you control"
            );
            ruling!(
                "Vizier of the True",
                "you can exert it even if there isn’t a legal target"
            );
            ruling!(
                "Vizier of the True",
                "will resolve before blockers are declared"
            );
            let t = &mut three();
            let v = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Glory-Bound Initiate");
            let theirs = t.battlefield(P1, "Glory-Bound Initiate");
            {
                let f = &mut fork(t);
                vanish(f, theirs);
                f.answer_yes(P0, true);
                attack_once(f, &[v], 0);
                assert!(
                    f.obj_now(v).exerted,
                    "exerted without a target for the ability"
                );
            }
            let x = t.battlefield(P2, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            next_main(t, P1);
            t.answer_yes(P1, true);
            super::vg4h_common::attack_as(t, &[(theirs, pl(P2))], 1);
            assert!(t.obj_now(theirs).exerted, "(only its own ability)");
            t.resolve_all();
            new_turn(t, &[]);
            t.answer_yes(P0, false);
            attack_once(t, &[v], 0);
            for (a, at, own) in [(v, x, 0), (g, theirs, 1)] {
                new_turn(t, &[v, g, theirs]);
                t.answer_yes(P0, true);
                t.answer_targets(P0, &[obj(at)]);
                attack_once(t, &[a], 1 + own);
                offered_n(t, (1, 1), &objs(&[theirs, x]));
                if own == 1 {
                    // (The Initiate's own ability resolves first or last.)
                    t.resolve_all();
                    assert!(tapped(t, at) && !tapped(t, x));
                } else {
                    turns_here(t, &[at], true);
                }
                assert_eq!(t.g.turn.step, Step::DeclareAttackers);
            }
        }),
        // "Whenever Reverend Mother Jessica attacks, for each opponent, tap up to one target
        // creature that player controls with lesser power and goad it."
        ("Reverend Mother Jessica", |_, n| {
            cr!("508.3a", "115.1d", "608.2b", "701.15a");
            let t = &mut three();
            let j = t.battlefield(P0, n);
            t.battlefield(P0, "Memnite");
            let other = t.battlefield(P0, "Craw Wurm");
            let a = ["Memnite", "Kraken Hatchling", "Grizzly Bears"].map(|c| t.battlefield(P1, c));
            let b = ["Memnite", "Merfolk of the Pearl Trident", "Hill Giant"]
                .map(|c| t.battlefield(P2, c));
            attack_once(&mut fork(t), &[other], 0);
            for picks in [vec![a[0], b[1]], vec![a[1]], vec![b[0]], vec![]] {
                new_turn(t, &[j]);
                life_is(t, P2, 20);
                t.clear_answers();
                for own in [&a, &b] {
                    let v: Vec<ObjectId> =
                        picks.iter().copied().filter(|i| own.contains(i)).collect();
                    t.answer_targets(P0, &objs(&v));
                }
                attack_once(t, &[j], 1);
                nth_offer(t, 1, (0, 1), &objs(&a[..2]));
                nth_offer(t, 0, (0, 1), &objs(&b[..2]));
                if let [x, y] = picks[..] {
                    // (With 0 power, Jessica's is no longer greater than that of either.)
                    let f = &mut fork(t);
                    cast_once(f, P1, "Turn to Frog", &[obj(j)], 0);
                    f.resolve();
                    let was = snap(f);
                    f.resolve();
                    was.diff(f, &[]);
                    assert!(goaders(f, x).is_empty() && goaders(f, y).is_empty());
                }
                turns(t, &picks, true, &[]);
                for i in a.iter().chain(&b) {
                    let who: &[PlayerId] = if picks.contains(i) { &[P0] } else { &[] };
                    assert_eq!(goaders(t, *i), who);
                }
            }
            // Jessica's power counts as the targets are chosen and as the ability resolves.
            new_turn(t, &[j]);
            life_is(t, P2, 20);
            cast_once(t, P0, "Giant Growth", &[obj(j)], 2);
            t.resolve_all();
            assert_eq!(t.pt(j), (7, 7));
            t.clear_answers();
            t.answer_targets(P0, &[obj(a[2])]);
            t.answer_targets(P0, &[obj(b[2])]);
            attack_once(t, &[j], 1);
            nth_offer(t, 1, (0, 1), &objs(&a));
            nth_offer(t, 0, (0, 1), &objs(&b));
            turns_here(t, &[a[2], b[2]], true);
        }),
        // "Whenever this creature attacks, for each opponent, tap up to one target creature that
        // player controls." (Myriad)
        ("Hammers of Moradin", |_, n| {
            cr!("508.3a", "115.1d", "702.116a");
            ruling!(
                "Hammers of Moradin",
                "they were never declared as attackers"
            );
            let t = &mut three();
            let h = t.battlefield(P0, n);
            zoo(t, P0);
            let other = t.battlefield(P0, "Craw Wurm");
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            let (g1, g2) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P2, "Watchwolf"),
            );
            attack_once(&mut fork(t), &[other], 0);
            for picks in [vec![g1, x.bear], vec![y.bear], vec![g2], vec![]] {
                new_turn(t, &[h]);
                life_is(t, P2, 20);
                t.clear_answers();
                for own in [[y.bear, g1], [x.bear, g2]] {
                    let v: Vec<ObjectId> =
                        picks.iter().copied().filter(|i| own.contains(i)).collect();
                    t.answer_targets(P0, &objs(&v));
                }
                // (Myriad triggers too: it's below, or above and its token isn't made.)
                attack_once(t, &[h], 2);
                nth_offer(t, 1, (0, 1), &objs(&[y.bear, g1]));
                nth_offer(t, 0, (0, 1), &objs(&[x.bear, g2]));
                let top = *t.g.stack.last().unwrap();
                if t.g.stack_body(top).targets.is_empty() {
                    t.answer_yes(P0, false);
                    t.resolve();
                    turns(t, &picks, true, &[]);
                } else {
                    turns(t, &picks, true, &[]);
                    t.answer_yes(P0, true);
                    t.resolve();
                    stacked(t, 0, "the token didn't attack");
                    assert_eq!(t.named_on_battlefield(n).len(), 2);
                }
                t.advance_to(P0, Step::PostcombatMain);
            }
        }),
        // "Whenever this creature attacks, if your team controls another Warrior, tap target
        // creature."
        ("Aurora Champion", |_, n| {
            cr!("508.3a", "603.4", "102.3");
            let t = &mut three();
            let c = t.battlefield(P0, n);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            t.battlefield(P1, "Coral Commando");
            attack_once(&mut fork(t), &[c], 0);
            for w in ["Coral Commando", "Woodland Changeling", n] {
                let w = t.battlefield(P0, w);
                attack_once(&mut fork(t), &[z.bear], 0);
                for at in [y.bear, x.bear, z.bear] {
                    let f = &mut fork(t);
                    f.answer_targets(P0, &[obj(at)]);
                    attack_n(f, &[c], 1);
                    offered_n(f, (1, 1), &creatures(f));
                    {
                        let g = &mut fork(f);
                        vanish(g, w);
                        res1(g, &[]);
                    }
                    turns(f, &[at], true, &[]);
                }
                vanish(t, w);
            }
            // A teammate's Warrior.
            let config = GameConfig {
                variant: Variant::TwoHeadedGiant,
                teams: Some(vec![0, 0, 1, 1]),
                ..Default::default()
            };
            let t = &mut TestGame::with_config(4, config);
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P2, "Coral Commando");
            let to = [(c, pl(P2))];
            super::vg4h_common::attack_as(&mut fork(t), &to, 0);
            for w in ["Coral Commando", "Woodland Changeling", n] {
                let w = t.battlefield(P1, w);
                let f = &mut fork(t);
                f.answer_targets(P0, &[obj(theirs)]);
                super::vg4h_common::attack_as(f, &to, 1);
                {
                    let g = &mut fork(f);
                    vanish(g, w);
                    res1(g, &[]);
                }
                turns(f, &[theirs], true, &[]);
                vanish(t, w);
            }
        }),
        // "Whenever this creature or enchanted creature attacks, tap target creature an opponent
        // controls." (Bestow {6}{W})
        ("Heliod's Emissary", |_, n| {
            cr!("508.3a", "702.103a", "115.1d");
            ruling!(
                "Heliod's Emissary",
                "don't become tapped when the creature becomes tapped"
            );
            let t = &mut three();
            let e = t.battlefield(P0, n);
            let z = zoo(t, P0);
            let (y, x) = (zoo(t, P1), zoo(t, P2));
            attack_once(&mut fork(t), &[z.bear], 0);
            aims(
                t,
                &[y.bear, x.bear],
                &not_of(P0),
                &mut |t| {
                    new_turn(t, &[e]);
                    attack_n(t, &[e], 1)
                },
                taps,
            );
            vanish(t, e);
            // Bestowed on P0's creature, then on P1's.
            for (on, p) in [(z.bear, P0), (y.bear, P1)] {
                new_turn(t, &[z.bear]);
                let c = t.hand(P0, n);
                t.battlefield(P0, "Plains");
                t.lands(P0, "Wastes", 6);
                let s = t
                    .cast(P0, c)
                    .method(CastMethod::Keyword(K::Bestow))
                    .target(on)
                    .go();
                t.resolve();
                let s = t.g.current(s);
                assert!(!t.obj_now(s).chars.is_creature());
                if p == P1 {
                    next_main(t, P1);
                }
                t.answer_targets(P0, &[obj(x.bear)]);
                let to = if p == P0 { P1 } else { P2 };
                super::vg4h_common::attack_as(t, &[(on, pl(to))], 1);
                offered_n(t, (1, 1), &not_of(P0)(t));
                turns_here(t, &[x.bear], true);
                assert!(!tapped(t, s), "the Aura isn't tapped");
                vanish(t, s);
            }
        }),
        // "Whenever this Equipment becomes attached to a creature, tap that creature."
        ("Enormous Energy Blade", |t, n| {
            cr!("701.3a", "701.3b", "603.2");
            let e = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Bonesplitter");
            t.lands(P0, "Wastes", 5);
            act(t, P0, ring, "equip", &[obj(bear)]).unwrap();
            t.resolve();
            stacked(t, 0, "another Equipment became attached");
            act(t, P0, e, "equip", &[obj(bear)]).unwrap();
            t.resolve();
            stacked(t, 1, "it became attached");
            turns(t, &[bear], true, &[]);
            act(t, P0, e, "equip", &[obj(bear)]).unwrap();
            t.resolve();
            stacked(t, 0, "it was already attached to that creature");
            t.g.attach(e, Entity::Object(theirs));
            stacked(t, 1, "an effect attached it");
            let other = t.battlefield(P0, "Memnite");
            {
                // (It moves on before the ability resolves: still "that creature".)
                let f = &mut fork(t);
                f.g.attach(e, Entity::Object(other));
                stacked(f, 2, "it moved again");
                turns(f, &[other], true, &[]);
                turns(f, &[theirs], true, &[]);
            }
            turns(t, &[theirs], true, &[]);
        }),
    ]);
}
