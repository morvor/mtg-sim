//! verified-gap-5: spells that put +1/+1 (or -1/-1) counters on a target creature or on
//! each creature of a group, with riders (keywords until end of turn, untapping, life,
//! damage, venturing, doubling, a d20 table, kicker).

use super::vg5_damage_common::*;
use super::vg5_p1p1_spells_b::{boost, deathtouches, hexproof, holds, lifelinks, Board, Boost};
use super::vg5_spell_tokens::cast_for;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg5_counter_and_keywords_on_target() {
    cr!("115.1a", "122.1a", "608.2c", "611.2a", "514.2");
    cases(&[
        ("Maximum Overdrive", |t, n| {
            // "Put a +1/+1 counter on target creature. It gains deathtouch and indestructible
            // until end of turn."
            cr!("702.2b", "702.12b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: false,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Deathtouch, K::Indestructible],
                },
                |t, b| {
                    deathtouches(t, b);
                    holds(t, b);
                },
            );
        }),
        ("Lightfoot Technique", |t, n| {
            // "Put a +1/+1 counter on target creature. It gains flying and indestructible until
            // end of turn."
            cr!("702.12b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: false,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Flying, K::Indestructible],
                },
                holds,
            );
        }),
        ("Take Up the Shield", |t, n| {
            // "Put a +1/+1 counter on target creature. It gains lifelink and indestructible until
            // end of turn."
            cr!("702.12b", "702.15b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: false,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Lifelink, K::Indestructible],
                },
                |t, b| {
                    lifelinks(t, b);
                    holds(t, b);
                },
            );
        }),
        ("Snakeskin Veil", |t, n| {
            // "Put a +1/+1 counter on target creature you control. It gains hexproof until end of
            // turn."
            cr!("702.11b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: true,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Hexproof],
                },
                hexproof,
            );
        }),
        ("Biosynthic Burst", |t, n| {
            // "Put a +1/+1 counter on target creature you control. It gains reach, trample, and
            // indestructible until end of turn. Untap it."
            cr!("702.12b", "701.26b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: true,
                    counters: 1,
                    untaps: true,
                    keywords: &[K::Reach, K::Trample, K::Indestructible],
                },
                holds,
            );
        }),
        ("Arbor Armament", |t, n| {
            // "Put a +1/+1 counter on target creature. That creature gains reach until end of
            // turn."
            cr!("702.17b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: false,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Reach],
                },
                |_, _| {},
            );
            // It can block a creature with flying; another can't.
            let mut t = TestGame::new(2);
            let crow = t.battlefield(P0, "Storm Crow");
            let [a, b] = [0, 1].map(|_| t.battlefield(P1, "Hill Giant"));
            cast_resolve(&mut t, P0, n, &[obj(a)]);
            declared(&mut t, &[crow]);
            assert_eq!([a, b].map(|x| t.g.can_block(x, crow)), [true, false]);
        }),
        ("Fleeting Flight", |t, n| {
            // "Put a +1/+1 counter on target creature. It gains flying until end of turn. Prevent
            // all combat damage that would be dealt to it this turn."
            cr!("615.1", "615.6");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: false,
                    counters: 1,
                    untaps: false,
                    keywords: &[K::Flying],
                },
                |t, b| {
                    let src = t.battlefield(P0, "Craw Wurm");
                    assert_eq!(deal(t, src, obj(b.target), 6, true), 0);
                    assert_eq!(deal(t, src, obj(b.target), 2, true), 0, "all of it");
                    assert_eq!(deal(t, src, obj(b.target), 1, false), 1, "noncombat");
                    assert_eq!(deal(t, src, obj(b.mine), 1, true), 1, "only it");
                    assert_eq!(deal(t, b.target, obj(src), 3, true), 3, "dealt by it");
                },
            );
            let [src, target] = ["Craw Wurm", "Hill Giant"].map(|x| t.battlefield(P1, x));
            t.set_step(P0, Step::PrecombatMain);
            cast_resolve(t, P0, n, &[obj(target)]);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(deal(t, src, obj(target), 2, true), 2, "this turn");
        }),
        ("Gift of the Viper", |t, n| {
            // "Put a +1/+1 counter, a reach counter, and a deathtouch counter on target creature.
            // Untap it."
            cr!("122.1b", "701.26b", "702.2b");
            boost(
                t,
                n,
                Boost {
                    mode: None,
                    yours: false,
                    counters: 1,
                    untaps: true,
                    keywords: &[],
                },
                |t, b| {
                    for k in ["reach", "deathtouch"] {
                        assert_eq!(t.counters(b.target, k), 1, "{k}");
                        assert_eq!(t.counters(b.mine, k), 0, "{k}");
                    }
                    deathtouches(t, b);
                },
            );
            // The counters' keywords don't end with the turn.
            let theirs = t.named_on_battlefield("Hill Giant");
            let target = theirs.into_iter().find(|x| plus(t, *x) == 1).unwrap();
            works(t, target, &[K::Reach, K::Deathtouch]);
        }),
        ("Kick in the Door", |t, n| {
            // "Put a +1/+1 counter on target creature. That creature gains haste until end of turn
            // and can't be blocked by Walls this turn. Venture into the dungeon."
            cr!("702.10b", "509.1b", "701.49a");
            ruling!(
                "Kick in the Door",
                "Moving into a dungeon room will cause its room ability to trigger."
            );
            lost_mine(t);
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let wall = t.battlefield(P1, "Wall of Ice");
            let giant = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(sick)]);
            offers(t, &[obj(sick), obj(other), obj(giant)], &[obj(axe), pl(P1)]);
            assert_eq!([sick, other, giant].map(|x| plus(t, x)), [1, 0, 0]);
            assert!(kw(t, sick, K::Haste) && !kw(t, other, K::Haste));
            assert_eq!(
                marker(t),
                Some(("Lost Mine of Phandelver".to_string(), 0)),
                "ventured"
            );
            assert_eq!(scries(t), [1], "Cave Entrance");
            declared(t, &[sick, other]);
            assert!(t.g.is_attacking(sick), "haste");
            assert_eq!([sick, other].map(|a| t.g.can_block(wall, a)), [false, true]);
            assert_eq!([sick, other].map(|a| t.g.can_block(giant, a)), [true, true]);
            p0_next_main(t);
            assert!(!kw(t, sick, K::Haste) && plus(t, sick) == 1);
            declared(t, &[sick]);
            assert!(t.g.can_block(wall, sick), "this turn");
        }),
    ]);
}

#[test]
fn vg5_counters_on_target_with_a_count() {
    cr!("115.1a", "122.1a", "608.2c");
    cases(&[
        ("That's Rough Buddy", |t, n| {
            // "Put a +1/+1 counter on target creature. Put two +1/+1 counters on that creature
            // instead if a creature left the battlefield under your control this turn. / Draw a
            // card."
            cr!("608.2i", "121.1", "614.15");
            // `leave` makes something leave the battlefield before the spell is cast.
            let run = |leave: fn(&mut TestGame)| {
                let mut t = TestGame::new(2);
                let theirs = t.battlefield(P1, "Hill Giant");
                let mine = t.battlefield(P0, "Hill Giant");
                let axe = t.battlefield(P1, "Bonesplitter");
                leave(&mut t);
                let hand = t.hand_size(P0);
                cast_resolve(&mut t, P0, n, &[obj(theirs)]);
                offers(&t, &[obj(theirs), obj(mine)], &[obj(axe), pl(P1)]);
                assert_eq!(t.hand_size(P0), hand + 1, "a card");
                assert_eq!(t.hand_size(P1), 0);
                assert_eq!(plus(&t, mine), 0);
                plus(&t, theirs)
            };
            let bounce = |t: &mut TestGame, p: PlayerId, name: &str| {
                let c = t.battlefield(p, name);
                t.g.move_object(c, Zone::Hand(p), events::MoveCause::Effect, None);
                t.settle();
            };
            assert_eq!(run(|_| {}), 1);
            assert_eq!(
                run(|t| {
                    let c = t.battlefield(P0, "Grizzly Bears");
                    kill(t, c);
                }),
                2
            );
            // Any way of leaving, and any owner: under your control.
            assert_eq!(
                run(|t| {
                    let c = owned_by(t, P1, P0, "Grizzly Bears");
                    t.g.move_object(c, Zone::Exile, events::MoveCause::Effect, None);
                    t.settle();
                }),
                2
            );
            assert_eq!(
                run(|t| {
                    let c = owned_by(t, P0, P1, "Grizzly Bears");
                    kill(t, c);
                }),
                1,
                "under P1's control"
            );
            assert_eq!(
                run(|t| {
                    let c = t.battlefield(P0, "Sol Ring");
                    kill(t, c);
                }),
                1,
                "not a creature"
            );
            assert_eq!(
                run(|t| {
                    let c = t.battlefield(P0, "Grizzly Bears");
                    kill(t, c);
                    after_turn(t);
                }),
                1,
                "last turn"
            );
            bounce(t, P0, "Grizzly Bears");
            let c = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(c)]);
            assert_eq!(plus(t, c), 2, "returned to hand");
        }),
        ("Bring Low", |t, n| {
            // "Bring Low deals 3 damage to target creature. If that creature has a +1/+1 counter
            // on it, Bring Low deals 5 damage to it instead."
            cr!("120.3e", "614.15");
            let run = |counter: Option<&str>| {
                let mut t = TestGame::new(2);
                let target = t.battlefield(P1, "Ancient Brontodon");
                let other = with_p1p1(&mut t, P1, "Ancient Brontodon", 1);
                let mine = t.battlefield(P0, "Hill Giant");
                let jace = t.battlefield(P1, "Jace Beleren");
                if let Some(k) = counter {
                    t.g.add_counters(obj(target), k, 1, None);
                }
                cast_resolve(&mut t, P0, n, &[obj(target)]);
                offers(
                    &t,
                    &[obj(target), obj(other), obj(mine)],
                    &[obj(jace), pl(P1)],
                );
                assert_eq!(damage(&t, other), 0);
                damage(&t, target)
            };
            assert_eq!(run(None), 3, "another creature has one");
            assert_eq!(run(Some("+1/+1")), 5);
            assert_eq!(run(Some("-1/-1")), 3, "another kind of counter");
            // As the spell resolves: a counter put on it in response counts.
            let target = t.battlefield(P1, "Ancient Brontodon");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(target).go();
            t.g.add_counters(obj(target), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!(damage(t, target), 5);
        }),
        ("Awaken the Inferno", |t, n| {
            // "Awaken the Inferno deals 6 damage to target creature or planeswalker an opponent
            // controls. Put a +1/+1 counter on up to one target creature you control."
            cr!("115.6", "608.2b");
            *t = TestGame::new(3);
            let [a, b] = [P1, P2].map(|p| t.battlefield(p, "Ancient Brontodon"));
            let bolas = t.battlefield(P2, "Karn Liberated");
            let own_walker = t.battlefield(P0, "Karn Liberated");
            let mine = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P0, x));
            let axe = t.battlefield(P1, "Bonesplitter");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_targets(P0, &[obj(mine[0])]);
            t.cast(P0, c).go();
            let slots = target_choices(t, P0);
            assert_eq!(slots.len(), 2);
            assert!([a, b, bolas].iter().all(|x| slots[0].contains(&obj(*x))));
            assert!(![mine[0], own_walker, axe]
                .iter()
                .any(|x| slots[0].contains(&obj(*x))));
            assert!(!slots[0].contains(&pl(P1)));
            offers(
                t,
                &[obj(mine[0]), obj(mine[1])],
                &[obj(a), obj(b), obj(own_walker)],
            );
            assert_eq!(target_range(t), (0, 1));
            t.resolve_all();
            assert_eq!([a, b].map(|x| damage(t, x)), [0, 6]);
            assert_eq!(mine.map(|x| plus(t, x)), [1, 0]);
            // A planeswalker, and no creature of P0's.
            let mut t = TestGame::new(2);
            let bolas = t.battlefield(P1, "Karn Liberated");
            t.g.add_counters(obj(bolas), "loyalty", 2, None);
            let giant = t.battlefield(P0, "Hill Giant");
            let c = pay(&mut t, P0, n);
            t.answer_targets(P0, &[obj(bolas)]);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(t.counters(bolas, "loyalty"), 2);
            assert_eq!(plus(&t, giant), 0);
            // The first target gone, the counter is still put.
            let mut t = TestGame::new(2);
            let theirs = t.battlefield(P1, "Craw Wurm");
            let giant = t.battlefield(P0, "Hill Giant");
            let c = pay(&mut t, P0, n);
            t.answer_targets(P0, &[obj(theirs)]);
            t.answer_targets(P0, &[obj(giant)]);
            t.cast(P0, c).go();
            t.g.move_object(theirs, Zone::Exile, events::MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(plus(&t, giant), 1);
        }),
        ("Grave Strength", |t, n| {
            // "Choose target creature. Mill three cards, then put a +1/+1 counter on that creature
            // for each creature card in your graveyard."
            cr!("701.17a", "608.2h");
            let deeper = t.library_top(P0, "Grizzly Bears");
            let milled = ["Hill Giant", "Opt", "Grizzly Bears"].map(|x| t.library_top(P0, x));
            t.graveyard(P0, "Craw Wurm");
            t.graveyard(P0, "Bonesplitter");
            t.graveyard(P1, "Grizzly Bears");
            let target = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            let p1 = t.library_size(P1);
            cast_resolve(t, P0, n, &[obj(target)]);
            offers(t, &[obj(target), obj(mine)], &[obj(axe), pl(P0)]);
            assert!(milled.iter().all(|c| t.zone(*c) == Zone::Graveyard(P0)));
            assert_eq!(top(t, P0), deeper, "three cards");
            assert_eq!(t.library_size(P1), p1);
            assert_eq!((plus(t, target), plus(t, mine)), (3, 0));
        }),
        ("Strength of Solidarity", |t, n| {
            // "Choose target creature you control. Put a +1/+1 counter on it for each creature in
            // your party."
            cr!("700.8", "700.8a", "700.8b");
            ruling!(
                "Strength of Solidarity",
                "if you control a Cleric and a Cleric Wizard, the number of creatures in your party is two."
            );
            let run = |creatures: &[&str]| {
                let mut t = TestGame::new(2);
                let target = t.battlefield(P0, "Hill Giant");
                let theirs = t.battlefield(P1, "Oreskos Swiftclaw");
                let axe = t.battlefield(P0, "Bonesplitter");
                for c in creatures {
                    t.battlefield(P0, c);
                }
                t.graveyard(P0, "Oreskos Swiftclaw");
                cast_resolve(&mut t, P0, n, &[obj(target)]);
                offers(&t, &[obj(target)], &[obj(theirs), obj(axe), pl(P0)]);
                assert_eq!(plus(&t, theirs), 0);
                plus(&t, target)
            };
            assert_eq!(run(&[]), 0, "P1's Warrior doesn't count");
            let rogue = "Bane Alley Blackguard";
            assert_eq!(run(&[rogue, rogue, "Fugitive Wizard"]), 2, "one Rogue");
            assert_eq!(run(&["Soulmender", "Shieldmage Elder"]), 2);
            assert_eq!(run(&["Shieldmage Elder"]), 1, "counted once");
            let party = [rogue, "Fugitive Wizard", "Soulmender", "Oreskos Swiftclaw"];
            assert_eq!(run(&party), 4);
            assert_eq!(run(&[&party[..], &party[..]].concat()), 4, "up to four");
            // The target is in the party itself.
            let warrior = t.battlefield(P0, "Oreskos Swiftclaw");
            cast_resolve(t, P0, n, &[obj(warrior)]);
            assert_eq!(plus(t, warrior), 1);
        }),
        ("Visions of Dominance", |t, n| {
            // "Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on
            // it."
            cr!("701.10e");
            ruling!(
                "Visions of Dominance",
                "Other cards that interact with putting counters on it will interact with this effect accordingly."
            );
            let theirs = with_p1p1(t, P1, "Hill Giant", 2);
            t.g.add_counters(obj(theirs), "charge", 3, None);
            let mine = with_p1p1(t, P0, "Hill Giant", 2);
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(theirs)]);
            offers(t, &[obj(theirs), obj(mine)], &[obj(axe), pl(P0)]);
            assert_eq!([theirs, mine].map(|x| plus(t, x)), [6, 2]);
            assert_eq!(t.counters(theirs, "charge"), 3, "only +1/+1 counters");
            assert_eq!(pt(t, theirs), (9, 9));
            // Hardened Scales adds one each time counters are put on it: 2 + (1 + 1), then
            // doubling puts 4 + 1.
            t.battlefield(P0, "Hardened Scales");
            cast_resolve(t, P0, n, &[obj(mine)]);
            assert_eq!(plus(t, mine), 9);
            // "Flashback {8}{G}{G}. This spell costs {X} less to cast this way, where X is
            // the greatest mana value of a commander you own on the battlefield or in the
            // command zone."
            cr!("702.34a", "118.7a");
            ruling!(
                "Visions of Dominance",
                "If your commander is under the control of another player"
            );
            ruling!(
                "Visions of Dominance",
                "It can't reduce any colored mana required to cast the spell."
            );
            let commander = |t: &mut TestGame, id: ObjectId| {
                t.g.objects[id.0 as usize].is_commander = true;
                t.g.recompute();
            };
            // P0's commander (a Hill Giant under P1's control, or a card in the command
            // zone), then the lands: one too few, then just enough.
            let table: &[(&str, bool, &[&str], &str)] = &[
                (
                    "Hill Giant",
                    true,
                    &["Forest", "Forest", "Wastes", "Wastes", "Wastes"],
                    "Wastes",
                ),
                (
                    "Craw Wurm",
                    false,
                    &["Forest", "Forest", "Wastes"],
                    "Wastes",
                ),
                (
                    "Autochthon Wurm",
                    false,
                    &["Forest", "Wastes", "Wastes"],
                    "Forest",
                ),
            ];
            for (name, lent, lands, last) in table {
                let mut t = TestGame::new(2);
                let target = t.battlefield(P1, "Grizzly Bears");
                // Not counted: another card, P1's commander, one in P0's graveyard.
                t.battlefield(P0, "Colossus of Sardia");
                for id in [
                    t.battlefield(P1, "Colossus of Sardia"),
                    t.graveyard(P0, "Colossus of Sardia"),
                ] {
                    commander(&mut t, id);
                }
                let mine = if *lent {
                    owned_by(&mut t, P0, P1, name)
                } else {
                    place_card(&mut t.g, P0, mtg_engine::card::card(name), Zone::Command)
                };
                commander(&mut t, mine);
                for l in *lands {
                    t.battlefield(P0, l);
                }
                let c = t.graveyard(P0, n);
                let r = t.cast(P0, c).method(flashback()).target(target).try_go();
                assert!(r.is_err(), "{name}: one short");
                t.clear_answers();
                t.battlefield(P0, last);
                t.cast(P0, c).method(flashback()).target(target).go();
                let left = if *name == "Autochthon Wurm" { 2 } else { 0 };
                assert_eq!(open_mana(&t, P0), left, "{name}");
                t.resolve_all();
                assert_eq!(plus(&t, target), 2);
                assert!(t.in_exile(n));
            }
            // "To cast this way": from your hand it costs {2}{G}.
            *t = TestGame::new(2);
            let target = t.battlefield(P1, "Grizzly Bears");
            let big = t.battlefield(P0, "Colossus of Sardia");
            commander(t, big);
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Normal, "2G", &[obj(target)]);
            assert_eq!(plus(t, target), 2);
        }),
        ("Study the Classics", |t, n| {
            // "Put a +1/+1 counter on target creature, then double the number of +1/+1 counters on
            // it. You gain life equal to the number of +1/+1 counters on that creature."
            cr!("701.10e", "119.3");
            ruling!(
                "Study the Classics",
                "To double the number of +1/+1 counters on a creature, put a number of +1/+1 counters on it equal to the number it already has."
            );
            let theirs = with_p1p1(t, P1, "Hill Giant", 2);
            let mine = with_p1p1(t, P0, "Hill Giant", 1);
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(theirs)]);
            offers(t, &[obj(theirs), obj(mine)], &[obj(axe), pl(P0)]);
            assert_eq!([theirs, mine].map(|x| plus(t, x)), [6, 1]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 20));
            // No counters before: 1, then 2.
            let bears = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(bears)]);
            assert_eq!((plus(t, bears), t.life(P0)), (2, 28));
        }),
        ("Leo's Guidance", |_, n| {
            // "Put a +1/+1 counter on each of up to three target creatures. Untap them."
            cr!("601.2c", "115.6", "701.26b");
            for k in 0..=3 {
                let mut t = TestGame::new(2);
                let cs = [P0, P1, P1, P0].map(|p| t.battlefield(p, "Hill Giant"));
                for c in cs {
                    t.g.tap(c);
                }
                let axe = t.battlefield(P0, "Bonesplitter");
                let s = pay(&mut t, P0, n);
                t.answer_targets(P0, &cs.map(obj)[..k]);
                t.cast(P0, s).go();
                assert_eq!(target_range(&t), (0, 3));
                offers(&t, &cs.map(obj), &[obj(axe), pl(P0)]);
                t.resolve_all();
                assert!(t.in_graveyard(P0, n));
                for (i, c) in cs.into_iter().enumerate() {
                    assert_eq!(plus(&t, c), u32::from(i < k), "{k} targets: {i}");
                    assert_eq!(tapped(&t, c), i >= k, "{k} targets: {i}");
                }
            }
        }),
    ]);
}

#[test]
fn vg5_counters_on_each_creature() {
    cr!("122.1a", "613.4c", "608.2c");
    cases(&[
        ("Duty Beyond Death", |t, n| {
            // "As an additional cost to cast this spell, sacrifice a creature. / Creatures you
            // control gain indestructible until end of turn. Put a +1/+1 counter on each creature
            // you control."
            cr!("601.2h", "701.21a", "702.12b", "611.2c", "514.2");
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "no creature to sacrifice");
            t.clear_answers();
            let [a, b, fodder] =
                ["Hill Giant", "Craw Wurm", "Grizzly Bears"].map(|x| t.battlefield(P0, x));
            t.answer_choose(P0, &[obj(fodder)]);
            t.cast(P0, c).go();
            let offered = last_offered(t);
            assert!([a, b, fodder].iter().all(|x| offered.contains(&obj(*x))));
            assert!(!offered.contains(&obj(theirs)) && !offered.contains(&obj(axe)));
            assert_eq!(t.zone(fodder), Zone::Graveyard(P0), "a cost");
            t.resolve_all();
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(
                [a, b, theirs, late, axe].map(|x| plus(t, x)),
                [1, 1, 0, 0, 0]
            );
            assert_eq!(
                [a, b, theirs, late, axe].map(|x| kw(t, x, K::Indestructible)),
                [true, true, false, false, false]
            );
            holds(
                t,
                &Board {
                    target: a,
                    mine: a,
                    theirs,
                },
            );
            after_turn(t);
            assert!(!kw(t, a, K::Indestructible) && plus(t, a) == 1);
        }),
        ("Overwhelming Encounter", |_, n| {
            // "Creatures you control gain vigilance and trample until end of turn. Roll a d20. /
            // 1—9 | Creatures you control get +2/+2 until end of turn. / 10—19 | Put two +1/+1
            // counters on each creature you control. / 20 | Put four +1/+1 counters on each
            // creature you control."
            cr!("706.3a", "611.2c", "514.2", "702.20b");
            // The counters and the power this turn and the next.
            let run = |roll: u32| {
                let mut t = TestGame::new(2);
                let mine = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P0, x));
                let theirs = t.battlefield(P1, "Hill Giant");
                let copter = t.battlefield(P0, "Smuggler's Copter");
                t.g.dice.loaded.push_back(roll);
                cast_resolve(&mut t, P0, n, &[]);
                assert!(t.g.dice.loaded.is_empty(), "one d20");
                for k in [K::Vigilance, K::Trample] {
                    assert_eq!(mine.map(|x| kw(&mut t, x, k)), [true, true]);
                    assert!(!kw(&mut t, theirs, k) && !kw(&mut t, copter, k));
                }
                assert_eq!(plus(&t, copter), 0, "creatures only");
                crewed_later(&mut t, copter);
                works(&mut t, mine[1], &[K::Vigilance, K::Trample]);
                assert_eq!((pt(&mut t, theirs), plus(&t, theirs)), ((3, 3), 0));
                let now = pt(&mut t, mine[0]);
                assert_eq!(pt(&mut t, mine[1]), (now.0 + 3, now.1 + 1));
                assert_eq!(plus(&t, mine[1]), plus(&t, mine[0]));
                declared(&mut t, &[mine[0]]);
                assert!(
                    t.g.is_attacking(mine[0]) && !tapped(&t, mine[0]),
                    "vigilance"
                );
                after_turn(&mut t);
                for k in [K::Vigilance, K::Trample] {
                    assert!(!kw(&mut t, mine[0], k));
                }
                (plus(&t, mine[0]), now, pt(&mut t, mine[0]))
            };
            assert_eq!(run(1), (0, (5, 5), (3, 3)));
            assert_eq!(run(9), (0, (5, 5), (3, 3)));
            assert_eq!(run(10), (2, (5, 5), (5, 5)));
            assert_eq!(run(19), (2, (5, 5), (5, 5)));
            assert_eq!(run(20), (4, (7, 7), (7, 7)));
        }),
        ("Twisted Fates", |t, n| {
            // "Destroy target nonland permanent. Put a +1/+1 counter on each creature target
            // player controls."
            cr!("701.8a", "115.1a");
            let ring = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P1, "Forest");
            let theirs = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P1, x));
            let mine = t.battlefield(P0, "Hill Giant");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(ring)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.cast(P0, c).go();
            let slots = target_choices(t, P0);
            assert_eq!(slots.len(), 2);
            assert!([ring, theirs[0], mine]
                .iter()
                .all(|x| slots[0].contains(&obj(*x))));
            assert!(!slots[0].contains(&obj(land)) && !slots[0].contains(&pl(P1)));
            offers(t, &[pl(P0), pl(P1)], &[obj(mine), obj(ring)]);
            t.resolve_all();
            assert!(!t.on_battlefield(ring));
            assert_eq!(theirs.map(|x| plus(t, x)), [1, 1]);
            assert_eq!([mine, land].map(|x| plus(t, x)), [0, 0]);
            // P0 and one of P1's creatures.
            cast_resolve(t, P0, n, &[obj(theirs[0]), pl(P0)]);
            assert_eq!(theirs.map(|x| t.on_battlefield(x)), [false, true]);
            assert_eq!([theirs[1], mine].map(|x| plus(t, x)), [1, 1]);
        }),
        ("Choking Miasma", |t, n| {
            // {1}{B}{B} "Kicker {G} / If this spell was kicked, put a +1/+1 counter on a creature
            // you control. / All creatures get -2/-2 until end of turn."
            cr!("702.33a", "702.33d", "608.2d", "704.5f", "514.2");
            ruling!(
                "Choking Miasma",
                "If a spell's kicker cost was paid, the spell is \"kicked.\""
            );
            let run = |kicked: bool| {
                let mut t = TestGame::new(2);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let wurm = t.battlefield(P0, "Craw Wurm");
                let theirs = ["Grizzly Bears", "Hill Giant"].map(|x| t.battlefield(P1, x));
                let copter = t.battlefield(P0, "Smuggler's Copter");
                let c = pay(&mut t, P0, n);
                t.battlefield(P0, "Forest");
                t.answer_choose(P0, &[obj(bears)]);
                t.cast(P0, c).kicked(kicked).go();
                assert_eq!(open_mana(&t, P0), usize::from(!kicked), "{{G}}");
                assert!(target_choices(&t, P0).is_empty(), "no targets");
                t.resolve_all();
                assert!(!t.on_battlefield(theirs[0]));
                assert_eq!(pt(&mut t, theirs[1]), (1, 1));
                assert_eq!((pt(&mut t, wurm), plus(&t, wurm)), ((4, 2), 0));
                crewed_later(&mut t, copter);
                let chosen = t
                    .asked()
                    .iter()
                    .any(|(_, d)| matches!(d, decision::Decision::ChooseEntities { .. }));
                assert_eq!(chosen, kicked);
                if kicked {
                    let o = last_offered(&t);
                    assert!(o.contains(&obj(bears)) && o.contains(&obj(wurm)));
                    assert!(!o.contains(&obj(theirs[1])) && !o.contains(&obj(copter)));
                    assert_eq!(choice_range(&t), (1, 1), "a creature");
                    assert_eq!((pt(&mut t, bears), plus(&t, bears)), ((1, 1), 1));
                }
                let alive = t.on_battlefield(bears);
                after_turn(&mut t);
                assert_eq!(pt(&mut t, wurm), (6, 4), "until end of turn");
                alive
            };
            assert!(run(true), "the counter comes first");
            assert!(!run(false));
            // Without {G} it can't be kicked.
            let bears = t.battlefield(P0, "Grizzly Bears");
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(true).go();
            t.resolve_all();
            assert!(!t.on_battlefield(bears));
        }),
        ("Choking Fumes", |t, n| {
            // "Put a -1/-1 counter on each attacking creature."
            cr!("508.1k", "704.5f");
            let [a, b, one] =
                ["Hill Giant", "Craw Wurm", "Eager Cadet"].map(|x| t.battlefield(P1, x));
            let home = t.battlefield(P1, "Hill Giant");
            let blocker = t.battlefield(P0, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            blocked(t, &[a, b, one].map(|x| (x, pl(P0))), P0, &[(blocker, b)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                [a, b, home, blocker].map(|x| t.counters(x, "-1/-1")),
                [1, 1, 0, 0]
            );
            assert_eq!([a, b].map(|x| pt(t, x)), [(2, 2), (5, 3)]);
            assert!(!t.on_battlefield(one), "a 1/1");
            go_to(t, Step::EndOfCombat);
            assert_eq!(t.life(P0), 18);
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(pt(t, a), (2, 2), "the counters stay");
            // Its caster's attacking creatures too.
            let mut t = TestGame::new(2);
            let mine = t.battlefield(P0, "Hill Giant");
            declared(&mut t, &[mine]);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(pt(&mut t, mine), (2, 2));
        }),
        ("Practiced Offense", |_, n| {
            // "Put a +1/+1 counter on each creature target player controls. Target creature gains
            // your choice of double strike or lifelink until end of turn."
            cr!("115.1a", "608.2d", "514.2");
            for (i, k) in [K::DoubleStrike, K::Lifelink].into_iter().enumerate() {
                let mut t = TestGame::new(2);
                let theirs = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P1, x));
                let mine = t.battlefield(P0, "Hill Giant");
                let axe = t.battlefield(P0, "Bonesplitter");
                let ring = t.battlefield(P1, "Sol Ring");
                let c = pay(&mut t, P0, n);
                t.answer_targets(P0, &[pl(P1)]);
                t.answer_targets(P0, &[obj(mine)]);
                t.answer(P0, DecisionKind::Option, decision::Answer::Index(i));
                t.cast(P0, c).go();
                let slots = target_choices(&t, P0);
                assert_eq!(slots, [vec![pl(P0), pl(P1)], slots[1].clone()]);
                offers(
                    &t,
                    &[obj(mine), obj(theirs[0]), obj(theirs[1])],
                    &[obj(axe), pl(P0)],
                );
                t.resolve_all();
                assert_eq!(last_options(&t).len(), 2);
                assert_eq!(theirs.map(|x| plus(&t, x)), [1, 1]);
                assert_eq!([mine, ring].map(|x| plus(&t, x)), [0, 0]);
                for x in [K::DoubleStrike, K::Lifelink] {
                    assert_eq!(kw(&mut t, mine, x), x == k, "{x:?}");
                    assert!(!kw(&mut t, theirs[0], x));
                }
                attack_p1(&mut t, &[mine]);
                let (p0, p1) = if k == K::Lifelink { (23, 17) } else { (20, 14) };
                assert_eq!((t.life(P0), t.life(P1)), (p0, p1), "{k:?}");
                after_turn(&mut t);
                assert!(!kw(&mut t, mine, k));
                assert_eq!(theirs.map(|x| plus(&t, x)), [1, 1]);
            }
            // "Flashback {1}{W}"
            cr!("702.34a");
            let mut t = TestGame::new(2);
            let mine = t.battlefield(P0, "Hill Giant");
            let c = t.graveyard(P0, n);
            t.battlefield(P0, "Plains");
            for enough in [false, true] {
                t.answer_targets(P0, &[pl(P0)]);
                t.answer_targets(P0, &[obj(mine)]);
                let r = t.cast(P0, c).method(flashback()).try_go();
                assert_eq!(r.is_ok(), enough, "{{1}}{{W}}");
                if !enough {
                    t.clear_answers();
                    t.battlefield(P0, "Wastes");
                }
            }
            assert_eq!(open_mana(&t, P0), 0);
            t.resolve_all();
            assert_eq!(plus(&t, mine), 1);
            assert!(t.in_exile(n) && !t.in_graveyard(P0, n), "exiled afterward");
        }),
        ("Wild Onslaught", |_, n| {
            // {3}{G} "Kicker {4} / Put a +1/+1 counter on each creature you control. If this spell
            // was kicked, put two +1/+1 counters on each creature you control instead."
            cr!("702.33a", "702.33d", "614.15");
            ruling!(
                "Wild Onslaught",
                "If a spell's kicker cost was paid, the spell is \"kicked.\""
            );
            for (kicked, k) in [(false, 1), (true, 2)] {
                let mut t = TestGame::new(2);
                let mine = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P0, x));
                let theirs = t.battlefield(P1, "Hill Giant");
                let axe = t.battlefield(P0, "Bonesplitter");
                let c = pay(&mut t, P0, n);
                t.lands(P0, "Wastes", 4);
                t.cast(P0, c).kicked(kicked).go();
                assert_eq!(open_mana(&t, P0), if kicked { 0 } else { 4 }, "{{4}}");
                t.resolve_all();
                assert_eq!(mine.map(|x| plus(&t, x)), [k, k]);
                assert_eq!([theirs, axe].map(|x| plus(&t, x)), [0, 0]);
            }
        }),
        ("Pledge of Unity", |t, n| {
            // "Put a +1/+1 counter on each creature you control. You gain 1 life for each creature
            // you control."
            cr!("119.3");
            let mine = ["Hill Giant", "Craw Wurm", "Grizzly Bears"].map(|x| t.battlefield(P0, x));
            let theirs = [0, 1].map(|_| t.battlefield(P1, "Hill Giant"));
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(mine.map(|x| plus(t, x)), [1, 1, 1]);
            assert_eq!(theirs.map(|x| plus(t, x)), [0, 0]);
            assert_eq!(plus(t, axe), 0, "creatures only");
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
        }),
    ]);
}
