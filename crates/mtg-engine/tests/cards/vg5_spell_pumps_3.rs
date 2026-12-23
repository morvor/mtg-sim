//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that pump or
//! shrink one target creature by an amount they count ("for each ...", "where X is ...",
//! {X}), more if they were kicked or a clash is won, that target an attacking or a blocking
//! creature, or that have two targets — each alone keeping a round-trip card from being
//! verified. Each case checks the offered targets, what is counted against a decoy for
//! every qualifier, that the amount is fixed as the spell resolves, and that the effect
//! ends with the turn.

use super::vg5_common::*;
use super::vg5_spell_pumps::{cast_kicked, optional_costs, pts, untapped_lands};
use super::vg5_spell_pumps_2::kws;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

/// P0 casts `n` at P1's 16/14 creature (Craw Wurm with ten +1/+1 counters): it gets
/// `d`. Creatures of either player may be targeted, a noncreature permanent and players may
/// not; P0's Craw Wurm is unaffected. Then `after` changes what was counted, which changes
/// nothing (CR 608.2h), and the effect ends with the turn.
fn counted(t: &mut TestGame, n: &str, d: (i32, i32), after: fn(&mut TestGame)) {
    let mine = t.battlefield(P0, "Craw Wurm");
    let foe = with_p1p1(t, P1, "Craw Wurm", 10);
    let land = t.battlefield(P1, "Wastes");
    cast_resolve(t, P0, n, &[obj(foe)]);
    offers(t, &[obj(mine), obj(foe)], &[obj(land), pl(P0), pl(P1)]);
    let want = (16 + d.0, 14 + d.1);
    pts(t, &[(foe, want), (mine, (6, 4))], "the target");
    after(t);
    pts(t, &[(foe, want)], "fixed as the spell resolved");
    after_turn(t);
    pts(t, &[(foe, (16, 14))], "until end of turn");
}

#[test]
fn for_each_permanent_you_control() {
    cr!("608.2h", "115.1a", "514.2", "613.4c");
    cases(&[
        // "Target creature gets -1/-1 until end of turn for each artifact you control."
        ("Irradiate", |t, n| {
            for x in ["Sol Ring", "Ornithopter", "Mind Stone"] {
                t.battlefield(P0, x);
            }
            t.battlefield(P1, "Sol Ring");
            t.graveyard(P0, "Sol Ring");
            counted(t, n, (-3, -3), |t| {
                t.battlefield(P0, "Sol Ring");
            });
        }),
        // "Target creature gets +1/+0 until end of turn for each artifact you control."
        ("Hunger of the Nim", |t, n| {
            for x in ["Sol Ring", "Ornithopter", "Mind Stone"] {
                t.battlefield(P0, x);
            }
            t.battlefield(P1, "Sol Ring");
            t.graveyard(P0, "Sol Ring");
            counted(t, n, (3, 0), |t| {
                t.battlefield(P0, "Sol Ring");
            });
        }),
        // "Domain — Target creature gets -1/-1 until end of turn for each basic land type
        // among lands you control."
        ("Drag Down", |t, n| {
            cr!("305.6");
            ruling!(
                "Drag Down",
                "not how many lands you control or how many of any type"
            );
            ruling!(
                "Drag Down",
                "The basic land types are Plains, Island, Swamp, Mountain, and Forest."
            );
            // The Swamp that pays, Bayou (Swamp and Forest), two Plains, and a Desert:
            // three types.
            t.battlefield(P0, "Bayou");
            t.lands(P0, "Plains", 2);
            t.battlefield(P0, "Desert");
            t.battlefield(P1, "Island");
            counted(t, n, (-3, -3), |t| {
                t.battlefield(P0, "Island");
            });
        }),
        // "Target creature gets +1/+1 until end of turn for each Forest you control."
        ("Primal Bellow", |t, n| {
            // The Forest that pays, a nonbasic one, and a Forest creature.
            t.battlefield(P0, "Tropical Island");
            t.battlefield(P0, "Dryad Arbor");
            t.battlefield(P0, "Island");
            t.lands(P1, "Forest", 2);
            counted(t, n, (3, 3), |t| {
                t.battlefield(P0, "Forest");
            });
        }),
        // "Target creature gets -1/-1 until end of turn for each Swamp you control."
        ("Defile", |t, n| {
            t.battlefield(P0, "Bayou");
            t.battlefield(P0, "Snow-Covered Swamp");
            t.battlefield(P0, "Island");
            t.lands(P1, "Swamp", 2);
            counted(t, n, (-3, -3), |t| {
                t.battlefield(P0, "Swamp");
            });
        }),
        // "You may sacrifice a Mountain rather than pay this spell's mana cost. / Target
        // creature gets +X/+0 until end of turn, where X is the number of Mountains you
        // control."
        ("Downhill Charge", |t, n| {
            cr!("118.9", "701.21a");
            // The Mountain that pays and Volcanic Island.
            t.battlefield(P0, "Volcanic Island");
            t.battlefield(P0, "Island");
            t.lands(P1, "Mountain", 2);
            counted(t, n, (2, 0), |t| {
                t.battlefield(P0, "Mountain");
            });
            // Its alternative cost: of three Mountains, one is sacrificed, and two count.
            *t = TestGame::new(2);
            let foe = t.battlefield(P1, "Craw Wurm");
            let theirs = t.battlefield(P1, "Mountain");
            let island = t.battlefield(P0, "Island");
            let ms = t.lands(P0, "Mountain", 3);
            for id in ms.iter().chain([&island]) {
                t.g.tap(*id);
            }
            let c = t.hand(P0, n);
            let alt = |t: &TestGame, c: ObjectId| {
                t.g.cast_options(P0, c)
                    .into_iter()
                    .map(|o| o.method)
                    .find(|m| matches!(m, CastMethod::Alternative(_)))
            };
            let m = alt(t, c).expect("its alternative cost");
            t.answer_choose(P0, &[obj(ms[1])]);
            t.cast(P0, c).method(m).target(foe).go();
            let o = last_offered(t);
            assert!(ms.iter().all(|m| o.contains(&obj(*m))));
            assert!(!o.contains(&obj(island)) && !o.contains(&obj(theirs)));
            assert!(!t.on_battlefield(ms[1]), "sacrificed as a cost");
            t.resolve_all();
            pts(t, &[(foe, (8, 4))], "two Mountains left");
            // Without a Mountain of your own, it can't be cast that way.
            *t = TestGame::new(2);
            let foe = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Mountain");
            t.battlefield(P0, "Island");
            let c = t.hand(P0, n);
            if let Some(m) = alt(t, c) {
                assert!(t.cast(P0, c).method(m).target(foe).try_go().is_err());
            }
            assert!(t.in_hand(P0, n), "no Mountain to sacrifice");
        }),
        // "Target creature gets +X/+X until end of turn, where X is the greatest mana value
        // among permanents you control."
        ("Accelerated Mutation", |t, n| {
            cr!("202.3");
            // A noncreature permanent with mana value 7, a creature with 2; an opponent's 9.
            t.battlefield(P0, "Akroma's Memorial");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Bygone Colossus");
            t.graveyard(P0, "Bygone Colossus");
            t.hand(P0, "Bygone Colossus");
            // (`counted` puts a Craw Wurm, mana value 6, under each player's control. The
            // Memorial gives P0's creatures only keywords.)
            counted(t, n, (7, 7), |t| {
                t.battlefield(P0, "Bygone Colossus");
            });
        }),
    ]);
}

#[test]
fn where_x_is_counted_elsewhere() {
    cr!("608.2h", "115.1a", "514.2", "613.4c");
    cases(&[
        // "Target creature gets +0/+X until end of turn, where X is its mana value."
        ("Great Defender", |t, n| {
            cr!("202.3");
            t.battlefield(P0, "Bygone Colossus");
            counted(t, n, (0, 6), |_| {});
            // A token with no mana cost: mana value 0.
            *t = TestGame::new(2);
            cast_resolve(t, P0, "Elephant Ambush", &[]);
            let e = tokens(t, P0, "Elephant")[0];
            cast_resolve(t, P0, n, &[obj(e)]);
            pts(t, &[(e, (3, 3))], "mana value 0");
        }),
        // "Target creature gets +X/+0 until end of turn, where X is the number of creature
        // cards in your graveyard."
        ("Ghoul's Feast", |t, n| {
            for x in [
                "Grizzly Bears",
                "Ornithopter",
                "Shock",
                "Forest",
                "Sol Ring",
            ] {
                t.graveyard(P0, x);
            }
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Grizzly Bears");
            counted(t, n, (3, 0), |t| {
                t.graveyard(P0, "Grizzly Bears");
            });
        }),
        // "Target creature gets +X/+X until end of turn, where X is the number of cards in
        // your hand."
        ("Inner Calm, Outer Strength", |t, n| {
            t.hand(P0, "Shock");
            t.hand(P0, "Forest");
            for _ in 0..3 {
                t.hand(P1, "Shock");
            }
            // The spell itself has left the hand.
            counted(t, n, (2, 2), |t| {
                t.hand(P0, "Shock");
            });
            *t = TestGame::new(2);
            t.hand(P1, "Shock");
            counted(t, n, (0, 0), |_| {});
        }),
        // "Target creature gets +X/+X until end of turn, where X is the number of Elves on the
        // battlefield."
        ("Wirewood Pride", |t, n| {
            t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P1, "Elvish Warrior");
            t.battlefield(P1, "Elvish Mystic");
            t.battlefield(P0, "Grizzly Bears");
            t.graveyard(P0, "Llanowar Elves");
            t.hand(P0, "Llanowar Elves");
            counted(t, n, (3, 3), |t| {
                t.battlefield(P0, "Llanowar Elves");
            });
        }),
        // "As an additional cost to cast this spell, sacrifice any number of creatures. /
        // Target creature gets +2/+2 until end of turn for each creature sacrificed this
        // way."
        ("Vicious Betrayal", |t, n| {
            cr!("118.8", "701.21a");
            // Three creatures could be sacrificed.
            for k in [0, 1, 2] {
                *t = TestGame::new(2);
                let foe = t.battlefield(P1, "Craw Wurm");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                let rock = t.battlefield(P0, "Mind Stone");
                let mine: Vec<ObjectId> = ["Grizzly Bears", "Hill Giant", "Elite Vanguard"]
                    .iter()
                    .map(|x| t.battlefield(P0, x))
                    .collect();
                let c = pay(t, P0, n);
                let sac: Vec<Entity> = mine[..k].iter().map(|c| obj(*c)).collect();
                t.answer(P0, DecisionKind::OptionalCost, Answer::Number(k as i64));
                t.answer_choose(P0, &sac);
                t.cast(P0, c).target(foe).go();
                offers(
                    t,
                    &[obj(foe), obj(theirs), obj(mine[0])],
                    &[obj(rock), pl(P1)],
                );
                for (i, id) in mine.iter().enumerate() {
                    assert_eq!(t.on_battlefield(*id), i >= k, "{k} sacrificed as a cost");
                }
                if k > 0 {
                    let o = last_offered(t);
                    assert_eq!(o.len(), 3, "creatures you control: {o:?}");
                    assert!(!o.contains(&obj(theirs)) && !o.contains(&obj(rock)));
                }
                t.clear_answers();
                t.resolve_all();
                let d = 2 * k as i32;
                pts(
                    t,
                    &[(foe, (6 + d, 4 + d)), (theirs, (2, 2))],
                    "+2/+2 for each",
                );
                after_turn(t);
                pts(t, &[(foe, (6, 4))], "until end of turn");
            }
        }),
        // "{X}{R}: Target creature gets +X/+0 and gains first strike until end of turn."
        ("Pedal to the Metal", |t, n| {
            cr!("107.3a");
            let mine = t.battlefield(P0, "Hill Giant");
            let foe = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_x(t, n, 4, &[obj(foe)]);
            assert_eq!(untapped_lands(t, P0), 0, "{{4}}{{R}} paid");
            offers(t, &[obj(mine), obj(foe)], &[obj(ring), pl(P0), pl(P1)]);
            pts(t, &[(foe, (10, 4)), (mine, (3, 3))], "X = 4");
            kws(t, foe, &[K::FirstStrike]);
            kws(t, mine, &[]);
            works(t, foe, &[K::FirstStrike]);
            after_turn(t);
            pts(t, &[(foe, (6, 4))], "until end of turn");
            kws(t, foe, &[]);
        }),
    ]);
}

#[test]
fn attacking_or_blocking_target() {
    cr!("115.1a", "514.2");
    cases(&[
        // "Target attacking creature gets +X/+0 until end of turn. / Draw a card at the
        // beginning of the next turn's upkeep."
        ("Balduvian Rage", |t, n| {
            cr!("107.3a", "603.7a", "603.7b");
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Craw Wurm");
            declared(t, &[a, b]);
            cast_x(t, n, 3, &[obj(a)]);
            assert_eq!(untapped_lands(t, P0), 0, "{{3}}{{R}} paid");
            offers(t, &[obj(a), obj(b)], &[obj(home), obj(theirs), pl(P1)]);
            pts(t, &[(a, (6, 3)), (b, (3, 3))], "X = 3");
            assert_eq!(t.hand_size(P0), 0, "not yet");
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0, "not in this turn's end step");
            after_turn(t);
            pts(t, &[(a, (3, 3))], "until end of turn");
            t.resolve_all();
            assert_eq!(
                (t.hand_size(P0), t.hand_size(P1)),
                (1, 0),
                "at the beginning of the next turn's upkeep"
            );
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "once");
            ruling!(
                "Balduvian Rage",
                "the spell won't resolve. You won't draw a card next turn."
            );
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            declared(t, &[a]);
            cast_losing_target(t, n, a);
            after_turn(t);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0);
        }),
        // "Target blocking creature gets +3/+0 and gains first strike until end of turn."
        ("Furious Resistance", |t, n| {
            cr!("702.7b");
            t.set_step(P1, Step::PrecombatMain);
            let x = t.battlefield(P1, "Hill Giant");
            let y = t.battlefield(P1, "Elite Vanguard");
            let b = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P0, "Steel Wall");
            let idle = t.battlefield(P0, "Grizzly Bears");
            declare(t, &[(x, pl(P0)), (y, pl(P0))]);
            block(t, P0, &[(b, x), (wall, y)]);
            t.advance_to(P1, Step::DeclareBlockers);
            assert!(t.g.is_blocking(b) && t.g.is_blocking(wall));
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(
                t,
                &[obj(b), obj(wall)],
                &[obj(x), obj(y), obj(idle), pl(P0)],
            );
            pts(t, &[(b, (5, 2)), (wall, (0, 4)), (idle, (2, 2))], "+3/+0");
            kws(t, b, &[K::FirstStrike]);
            kws(t, wall, &[]);
            // Its first-strike damage kills the Hill Giant before it deals damage.
            t.advance_to(P1, Step::EndOfCombat);
            t.resolve_all();
            assert!(!t.on_battlefield(x) && t.on_battlefield(b));
            assert_eq!(damage(t, b), 0);
            after_turn(t);
            pts(t, &[(b, (2, 2))], "until end of turn");
            kws(t, b, &[]);
        }),
    ]);
}

#[test]
fn if_kicked() {
    cr!("702.33a", "702.33d", "608.2c", "115.1a", "514.2");
    cases(&[
        // "Kicker {R}. Target creature gets +3/+3 until end of turn. If this spell was kicked,
        // instead that creature gets +4/+4 and gains trample and haste until end of turn."
        ("Colossal Growth", |t, n| {
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let mine = t.battlefield(P0, "Hill Giant");
                let foe = t.battlefield(P1, "Craw Wurm");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_kicked(t, n, &["Mountain"], kicked, &[], &[obj(foe)]);
                offers(t, &[obj(mine), obj(foe)], &[obj(ring), pl(P0)]);
                assert_eq!(optional_costs(t, P0), 1, "asked whether to kick it");
                let (d, ks) = if kicked {
                    (4, &[K::Trample, K::Haste][..])
                } else {
                    (3, &[][..])
                };
                pts(t, &[(foe, (6 + d, 4 + d)), (mine, (3, 3))], "kicked or not");
                kws(t, foe, ks);
                kws(t, mine, &[]);
                works(t, foe, ks);
                after_turn(t);
                pts(t, &[(foe, (6, 4))], "until end of turn");
                kws(t, foe, &[]);
            }
            // Without a red mana, kicking it isn't a choice.
            *t = TestGame::new(2);
            let foe = t.battlefield(P1, "Craw Wurm");
            cast_kicked(t, n, &["Forest"], false, &[], &[obj(foe)]);
            assert_eq!(optional_costs(t, P0), 0, "the kicker is {{R}}");
            pts(t, &[(foe, (9, 7))], "not kicked");
        }),
        // "Kicker {1}{R}. Target creature gets -1/-0 until end of turn. If this spell was
        // kicked, that creature blocks this turn if able. / Draw a card."
        ("Timely Interference", |t, n| {
            cr!("509.1c");
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Kraken Hatchling");
                let foe = t.battlefield(P1, "Craw Wurm");
                let other = t.battlefield(P1, "Craw Wurm");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_kicked(t, n, &["Mountain", "Wastes"], kicked, &[], &[obj(foe)]);
                offers(t, &[obj(a), obj(foe)], &[obj(ring), pl(P1)]);
                pts(t, &[(foe, (5, 4)), (other, (6, 4))], "-1/-0");
                assert_eq!(t.hand_size(P0), 1, "draws a card");
                // P1 declares no blockers.
                declared(t, &[a]);
                t.advance_to(P0, Step::DeclareBlockers);
                assert!(t.g.is_attacking(a));
                assert_eq!(t.g.is_blocking(foe), kicked, "blocks if able");
                assert!(!t.g.is_blocking(other), "not the target");
                after_turn(t);
                pts(t, &[(foe, (6, 4))], "until end of turn");
            }
            // This turn only: P0's next turn.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Ornithopter");
            let foe = t.battlefield(P1, "Serra Angel");
            cast_kicked(t, n, &["Mountain", "Wastes"], true, &[], &[obj(foe)]);
            after_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            declared(t, &[a]);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(t.g.can_block(foe, a) && !t.g.is_blocking(foe));
        }),
        // "Kicker {2}{B}. Target creature gets +3/+0 until end of turn. If this spell was
        // kicked, that creature gains lifelink until end of turn."
        ("Vampire's Bite", |t, n| {
            cr!("702.15b");
            for kicked in [false, true] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Hill Giant");
                let foe = t.battlefield(P1, "Craw Wurm");
                let ring = t.battlefield(P1, "Sol Ring");
                cast_kicked(t, n, &["Swamp", "Wastes", "Wastes"], kicked, &[], &[obj(a)]);
                offers(t, &[obj(a), obj(foe)], &[obj(ring), pl(P0)]);
                pts(t, &[(a, (6, 3)), (foe, (6, 4))], "+3/+0");
                kws(t, a, if kicked { &[K::Lifelink] } else { &[] });
                kws(t, foe, &[]);
                attack_p1(t, &[a]);
                let life = if kicked { 26 } else { 20 };
                assert_eq!((t.life(P0), t.life(P1)), (life, 14));
                after_turn(t);
                pts(t, &[(a, (3, 3))], "until end of turn");
                kws(t, a, &[]);
            }
        }),
    ]);
}

#[test]
fn two_targets_and_more() {
    cr!("115.1a", "601.2c", "514.2");
    cases(&[
        // "Target creature gets +4/+0 until end of turn. Another target creature gets -4/-0
        // until end of turn."
        ("Schismotivate", |t, n| {
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Craw Wurm");
            let c = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a), obj(b)]);
            let ch = target_choices(t, P0);
            assert_eq!(ch.len(), 2);
            for x in [a, b, c] {
                assert!(ch[0].contains(&obj(x)));
            }
            assert!(ch[1].contains(&obj(b)) && ch[1].contains(&obj(c)));
            assert!(!ch[1].contains(&obj(a)), "another target creature");
            assert!(ch.iter().all(|o| !o.contains(&obj(ring))));
            pts(
                t,
                &[(a, (7, 3)), (b, (2, 4)), (c, (3, 3))],
                "+4/+0 and -4/-0",
            );
            after_turn(t);
            pts(t, &[(a, (3, 3)), (b, (6, 4))], "until end of turn");
            // Only one creature: it can't be cast.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(a)]);
            t.answer_targets(P0, &[obj(a)]);
            assert!(t.cast(P0, c).try_go().is_err(), "two different targets");
        }),
        // "Target creature gets +2/+2 until end of turn. Up to one other target creature gets
        // +1/+1 until end of turn."
        ("Mabel's Mettle", |t, n| {
            for both in [true, false] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Hill Giant");
                let b = t.battlefield(P1, "Craw Wurm");
                let c = t.battlefield(P1, "Hill Giant");
                let ring = t.battlefield(P1, "Sol Ring");
                let s = pay(t, P0, n);
                t.answer_targets(P0, &[obj(a)]);
                let second: Vec<Entity> = both.then(|| obj(b)).into_iter().collect();
                t.answer_targets(P0, &second);
                t.cast(P0, s).go();
                t.resolve_all();
                let ch = target_choices(t, P0);
                assert_eq!(ch.len(), 2);
                for x in [a, b, c] {
                    assert!(ch[0].contains(&obj(x)));
                }
                assert!(ch[1].contains(&obj(b)) && ch[1].contains(&obj(c)));
                assert!(!ch[1].contains(&obj(a)), "other");
                assert!(ch.iter().all(|o| !o.contains(&obj(ring))));
                let max = t.asked().into_iter().filter_map(|(_, d)| match d {
                    Decision::ChooseTargets { min, max, .. } => Some((min, max)),
                    _ => None,
                });
                assert_eq!(max.collect::<Vec<_>>(), vec![(1, 1), (0, 1)]);
                let want = if both { (7, 5) } else { (6, 4) };
                pts(t, &[(a, (5, 5)), (b, want), (c, (3, 3))], "both or one");
                after_turn(t);
                pts(t, &[(a, (3, 3)), (b, (6, 4))], "until end of turn");
            }
        }),
        // "Target creature gets +2/+2 until end of turn. Clash with an opponent. If you win,
        // that creature gets an additional +2/+2 and gains trample until end of turn."
        ("Fistful of Force", |t, n| {
            cr!("701.30b", "701.30d");
            for (mine, theirs, win) in [
                ("Hill Giant", "Grizzly Bears", true),
                ("Grizzly Bears", "Silvercoat Lion", false),
                ("Grizzly Bears", "Hill Giant", false),
            ] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Craw Wurm");
                let b = t.battlefield(P1, "Craw Wurm");
                let ring = t.battlefield(P1, "Sol Ring");
                let m = t.library_top(P0, mine);
                let o = t.library_top(P1, theirs);
                // Each player's choice: P0 puts the card on the bottom, P1 leaves it.
                t.answer_yes(P0, true);
                t.answer_yes(P1, false);
                cast_resolve(t, P0, n, &[obj(b)]);
                offers(t, &[obj(a), obj(b)], &[obj(ring), pl(P1)]);
                assert_eq!(t.g.player(P0).library[0], t.g.current(m), "on the bottom");
                assert_eq!(top(t, P1), t.g.current(o), "on top");
                let d = if win { 4 } else { 2 };
                pts(t, &[(b, (6 + d, 4 + d)), (a, (6, 4))], mine);
                let ks: &[K] = if win { &[K::Trample] } else { &[] };
                kws(t, b, ks);
                kws(t, a, &[]);
                works(t, b, ks);
                after_turn(t);
                pts(t, &[(b, (6, 4))], "until end of turn");
                kws(t, b, &[]);
            }
        }),
        // "Target creature gets +3/+0 until end of turn. When it dies this turn, manifest
        // dread."
        ("Turn Inside Out", |t, n| {
            cr!("603.7a", "603.7b", "701.62a");
            ruling!(
                "Turn Inside Out",
                "Manifest one (by putting it onto the battlefield face down) and put the other into your graveyard."
            );
            let foe = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            let low = t.library_top(P0, "Craw Wurm");
            let second = t.library_top(P0, "Forest");
            let first = t.library_top(P0, "Serra Angel");
            cast_resolve(t, P0, n, &[obj(foe)]);
            offers(t, &[obj(foe), obj(other)], &[obj(ring), pl(P1)]);
            pts(t, &[(foe, (6, 3)), (other, (3, 3))], "+3/+0");
            kill(t, other);
            assert_eq!(top(t, P0), first, "another creature died");
            t.answer_choose(P0, &[obj(second)]);
            kill(t, foe);
            assert_eq!(last_offered(t), vec![obj(first), obj(second)]);
            let m = t.g.current(second);
            assert!(t.on_battlefield(m) && t.obj_now(m).face_down);
            assert_eq!(t.obj_now(m).controller, P0, "you manifest dread");
            pts(t, &[(m, (2, 2))], "a face-down 2/2");
            assert_eq!(t.zone(first), Zone::Graveyard(P0));
            assert_eq!(top(t, P0), low, "only the top two");
            // It ends with the turn: dying in a later turn does nothing.
            *t = TestGame::new(2);
            let foe = t.battlefield(P1, "Hill Giant");
            let lib = t.library_size(P0);
            cast_resolve(t, P0, n, &[obj(foe)]);
            after_turn(t);
            pts(t, &[(foe, (3, 3))], "until end of turn");
            kill(t, foe);
            assert!(!t.on_battlefield(foe));
            assert_eq!(t.library_size(P0), lib, "no manifest dread");
        }),
    ]);
}
