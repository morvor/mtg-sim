//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that deal a
//! counted or variable amount of damage (the sacrificed creature's power, the number of
//! something, X in the cost, colors of mana spent, a revealed card's mana value). Each case
//! counts with decoys that must not be counted (an opponent's, another kind, another zone)
//! and checks the exact damage on everything that could have been damaged.

use super::vg5_common::*;
use super::vg5_spell_damage::*;
use mtg_engine::ability::Duration;
use mtg_engine::casting::grant_play_permission;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn damage_equal_to_the_sacrificed_creatures_power() {
    cr!("118.8", "601.2h", "608.2h", "120.3a", "120.3c");
    cases(&[
        // "As an additional cost to cast this spell, sacrifice a creature. Rite of
        // Consumption deals damage equal to the sacrificed creature's power to target player
        // or planeswalker. You gain life equal to the damage dealt this way."
        ("Rite of Consumption", |t, n| {
            cr!("615.6");
            ruling!(
                "Rite of Consumption",
                "you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures"
            );
            let d = dummies(t);
            t.battlefield(P0, "Glorious Anthem");
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).target(pl(P1)).try_go().is_err(),
                "no creature"
            );
            t.clear_answers();
            let g = t.battlefield(P0, "Hill Giant");
            let e = t.battlefield(P0, "Llanowar Elves");
            t.answer_choose(P0, &[obj(g)]);
            t.cast(P0, c).target(pl(P1)).go();
            offers(
                t,
                &[pl(P0), pl(P1), obj(d.1)],
                &[obj(d.0), obj(d.2), obj(e)],
            );
            has(&last_offered(t), &[obj(g), obj(e)], &[obj(d.0)]);
            assert_eq!(last_range(t), (1, 1), "exactly one");
            assert!(!t.on_battlefield(g) && t.on_battlefield(e));
            t.resolve_all();
            assert_eq!(hurts(t, &[pl(P1), obj(d.0), obj(d.1)]), vec![4, 0, 0]);
            assert_eq!(t.life(P0), 24, "its power on the battlefield was 4");
            // Only the damage dealt counts: 4 of 7 are prevented.
            let w = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, "Mending Hands", &[obj(d.1)]);
            t.answer_choose(P0, &[obj(w)]);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurt(t, obj(d.1)), 3, "a planeswalker");
            assert_eq!(t.life(P0), 27, "3 damage dealt this way");
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Final Strike
        // deals damage to target opponent or planeswalker equal to the sacrificed creature's
        // power."
        ("Final Strike", |t, n| {
            ruling!(
                "Final Strike",
                "you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures"
            );
            *t = TestGame::new(3);
            let d = dummies(t);
            let mine = t.battlefield(P0, "Karn Liberated");
            t.battlefield(P0, "Glorious Anthem");
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).target(pl(P1)).try_go().is_err(),
                "no creature"
            );
            t.clear_answers();
            let g = t.battlefield(P0, "Hill Giant");
            let e = t.battlefield(P0, "Llanowar Elves");
            t.answer_choose(P0, &[obj(g)]);
            t.cast(P0, c).target(pl(P2)).go();
            offers(
                t,
                &[pl(P1), pl(P2), obj(d.1), obj(mine)],
                &[pl(P0), obj(d.0), obj(d.2), obj(e)],
            );
            has(&last_offered(t), &[obj(g), obj(e)], &[obj(d.0)]);
            assert_eq!(last_range(t), (1, 1), "exactly one");
            assert!(!t.on_battlefield(g) && t.on_battlefield(e));
            t.resolve_all();
            assert_eq!(hurts(t, &[pl(P0), pl(P1), pl(P2)]), vec![0, 0, 4]);
            t.answer_choose(P0, &[obj(e)]);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurts(t, &[obj(d.1), pl(P1)]), vec![2, 0], "a planeswalker");
        }),
    ]);
}

#[test]
fn damage_equal_to_a_count() {
    cr!("608.2h", "115.1a", "120.3a", "120.3e");
    cases(&[
        // "Ire of Kaminari deals damage to any target equal to the number of Arcane cards in
        // your graveyard."
        ("Ire of Kaminari", |t, n| {
            let d = dummies(t);
            t.graveyard(P0, "Kodama's Reach");
            t.graveyard(P0, "Rend Flesh");
            t.graveyard(P0, "Shock");
            t.graveyard(P1, "Rend Flesh");
            t.exile(P0, "Rend Flesh");
            t.hand(P0, "Rend Flesh");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers_any(t, d);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![2, 0, 0]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurt(t, pl(P1)), 3, "the first Ire is there now");
        }),
        // "Spire Barrage deals damage to any target equal to the number of Mountains you
        // control."
        ("Spire Barrage", |t, n| {
            let d = dummies(t);
            t.battlefield(P0, "Stomping Ground");
            t.battlefield(P0, "Snow-Covered Mountain");
            t.battlefield(P0, "Forest");
            t.lands(P1, "Mountain", 4);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers_any(t, d);
            // The Stomping Ground (a Mountain Forest), the snow Mountain and the one that
            // paid {R}.
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![3, 0, 0]);
        }),
        // "Treacherous Terrain deals damage to each opponent equal to the number of lands
        // that player controls."
        ("Treacherous Terrain", |t, n| {
            *t = TestGame::new(3);
            let d = dummies(t);
            t.lands(P1, "Forest", 3);
            t.lands(P2, "Azorius Guildgate", 5);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                hurts(t, &[pl(P0), pl(P1), pl(P2), obj(d.0), obj(d.1)]),
                vec![0, 3, 5, 0, 0]
            );
        }),
        // "Armed Response deals damage to target attacking creature equal to the number of
        // Equipment you control."
        ("Armed Response", |t, n| {
            let a = t.battlefield(P1, "Craw Wurm");
            let home = t.battlefield(P1, "Craw Wurm");
            let bl = t.battlefield(P0, "Looming Altisaur");
            t.battlefield(P0, "Bonesplitter");
            t.battlefield(P0, "Leather Armor");
            t.battlefield(P0, "Sol Ring");
            for _ in 0..3 {
                t.battlefield(P1, "Bonesplitter");
            }
            next_turn(t);
            declare(t, &[(a, pl(P0))]);
            block(t, P0, &[(bl, a)]);
            t.advance_to(P1, Step::DeclareBlockers);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a)], &[obj(home), obj(bl), pl(P1)]);
            assert_eq!(hurts(t, &[obj(a), obj(home), obj(bl)]), vec![2, 0, 0]);
        }),
        // "Earth Tremor deals damage to target creature or planeswalker equal to the number
        // of lands you control."
        ("Earth Tremor", |t, n| {
            let d = dummies(t);
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P0, "Sol Ring");
            t.lands(P1, "Forest", 2);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0), obj(d.1)], &[pl(P1), obj(d.2)]);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![5, 0, 0]);
        }),
        // "Goblin War Strike deals damage to target player or planeswalker equal to the
        // number of Goblins you control."
        ("Goblin War Strike", |t, n| {
            let d = dummies(t);
            t.battlefield(P0, "Goblin Piker");
            t.battlefield(P0, "Swab Goblin");
            t.battlefield(P0, "Grizzly Bears");
            t.graveyard(P0, "Goblin Piker");
            for _ in 0..3 {
                t.battlefield(P1, "Goblin Piker");
            }
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1), obj(d.1)], &[obj(d.0), obj(d.2)]);
            assert_eq!(hurts(t, &[pl(P1), obj(d.0), obj(d.1)]), vec![2, 0, 0]);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurts(t, &[pl(P1), obj(d.1)]), vec![2, 2], "a planeswalker");
        }),
        // "Harsh Sustenance deals X damage to any target and you gain X life, where X is the
        // number of creatures you control."
        ("Harsh Sustenance", |t, n| {
            let d = dummies(t);
            t.battlefield(P1, "Grizzly Bears");
            for _ in 0..3 {
                t.battlefield(P0, "Grizzly Bears");
            }
            t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers_any(t, d);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![3, 0, 0]);
            assert_eq!(t.life(P0), 23);
            // X life, whatever damage was dealt.
            cast_resolve(t, P0, "Mending Hands", &[pl(P1)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 20));
        }),
        // "Jovial Evil deals X damage to target opponent, where X is twice the number of
        // white creatures that player controls."
        ("Jovial Evil", |t, n| {
            *t = TestGame::new(3);
            let d = dummies(t);
            t.battlefield(P1, "Looming Altisaur");
            t.battlefield(P1, "Woolly Thoctar");
            t.battlefield(P1, "Circle of Protection: Red");
            t.battlefield(P0, "Border Guard");
            for _ in 0..3 {
                t.battlefield(P2, "Border Guard");
            }
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(d.0), obj(d.1)]);
            assert_eq!(hurts(t, &[pl(P0), pl(P1), pl(P2)]), vec![0, 4, 0]);
        }),
        // "Domain — Artillery Blast deals X damage to target tapped creature, where X is 1
        // plus the number of basic land types among lands you control."
        ("Artillery Blast", |t, n| {
            cr!("205.3i");
            ruling!(
                "Artillery Blast",
                "not how many lands you control or how many of any type"
            );
            ruling!(
                "Artillery Blast",
                "Land types other than basic land types (such as Desert) don’t contribute to domain abilities."
            );
            let d = dummies(t);
            let untapped = t.battlefield(P1, "Craw Wurm");
            t.g.tap(d.0);
            t.g.tap(d.2);
            t.battlefield(P0, "Stomping Ground");
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Painted Bluffs");
            t.battlefield(P1, "Island");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0)], &[obj(untapped), obj(d.2), pl(P1)]);
            // Plains, Mountain and Forest: 1 + 3.
            assert_eq!(hurts(t, &[obj(d.0), obj(untapped), pl(P1)]), vec![4, 0, 0]);
        }),
    ]);
}

#[test]
fn x_damage_to_a_target() {
    cr!("107.3a", "601.2f", "115.1a", "120.3e");
    cases(&[
        // "Traumatic Critique deals X damage to any target. Draw two cards, then discard a
        // card."
        ("Traumatic Critique", |t, n| {
            cr!("608.2b", "608.2c", "701.9b");
            ruling!("Traumatic Critique", "You won't draw or discard.");
            let d = dummies(t);
            let shock = t.hand(P0, "Shock");
            let deep = t.library_top(P0, "Divination");
            let second = t.library_top(P0, "Forest");
            let first = t.library_top(P0, "Island");
            t.answer_choose_moved(P0, &[obj(second)]);
            cast_x(t, n, 4, &[obj(d.0)]);
            offers_any(t, d);
            assert_eq!(open_lands(t, P0), 0, "{{X}} paid");
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![4, 0, 0]);
            assert_eq!(last_offered(t).len(), 3, "drew two before discarding");
            assert!(
                is_in(t, second, Zone::Graveyard(P0)),
                "discarded a drawn card"
            );
            assert!(is_in(t, first, Zone::Hand(P0)) && is_in(t, shock, Zone::Hand(P0)));
            assert!(is_in(t, deep, Zone::Library(P0)));
            cast_losing_target(t, n, d.0);
            assert_eq!(t.hand_size(P0), 2, "didn't resolve");
            assert!(is_in(t, deep, Zone::Library(P0)));
        }),
        // "Converge — Kaleidoscorch deals X damage to any target, where X is the number of
        // colors of mana spent to cast this spell. Flashback {4}{R}"
        ("Kaleidoscorch", |t, n| {
            cr!("107.3c", "702.34a");
            ruling!(
                "Kaleidoscorch",
                "If there are any alternative or additional costs to cast a spell with a converge ability, the colors of mana spent to pay those costs will count."
            );
            ruling!("Kaleidoscorch", "Colorless is not a color.");
            let d = dummies(t);
            let mut before = 0;
            for (lands, x) in [
                (&["Mountain", "Wastes"][..], 1),
                (&["Mountain", "Mountain"][..], 1),
                (&["Mountain", "Island"][..], 2),
            ] {
                for l in lands {
                    t.battlefield(P0, l);
                }
                let c = t.hand(P0, n);
                t.cast(P0, c).target(obj(d.0)).go();
                offers_any(t, d);
                t.resolve_all();
                assert_eq!(damage(t, d.0) - before, x, "{lands:?}");
                before += x;
            }
            assert_eq!(hurts(t, &[obj(d.1), pl(P1)]), vec![0, 0]);
            // Flashback paid with five colors.
            for l in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
                t.battlefield(P0, l);
            }
            let c = t.g.find_in_zone(Zone::Graveyard(P0), n)[0];
            t.cast(P0, c)
                .method(CastMethod::Keyword(K::Flashback))
                .target(pl(P1))
                .go();
            t.resolve_all();
            assert_eq!(hurt(t, pl(P1)), 5);
            assert!(t.in_exile(n), "exiled instead");
            // No mana was spent to cast a copy, or a spell cast without paying its cost.
            ruling!(
                "Kaleidoscorch",
                "no mana was spent to cast the copy, so the number of colors of mana spent to cast the spell will be zero"
            );
            ruling!(
                "Kaleidoscorch",
                "If you cast a spell with converge without spending any mana to cast it"
            );
            *t = TestGame::new(2);
            for l in ["Mountain", "Island"] {
                t.battlefield(P0, l);
            }
            let c = t.hand(P0, n);
            t.cast(P0, c).target(pl(P1)).go();
            let spell = t.g.current(c);
            let copier = pay(t, P0, "Twincast");
            t.cast(P0, copier).target(spell).go();
            t.resolve();
            assert_eq!((t.stack_len(), hurt(t, pl(P1))), (2, 0), "a copy");
            t.resolve();
            assert_eq!(
                (t.stack_len(), hurt(t, pl(P1))),
                (1, 0),
                "the copy's X is 0"
            );
            t.resolve();
            assert_eq!(
                (t.stack_len(), hurt(t, pl(P1))),
                (0, 2),
                "the original's is 2"
            );
            let c = t.exile(P0, n);
            grant_play_permission(&mut t.g, P0, vec![c], Duration::EndOfTurn, true, None);
            t.cast(P0, c).method(CastMethod::Free).target(pl(P1)).go();
            t.resolve_all();
            assert!(t.g.find_in_zone(Zone::Graveyard(P0), n).len() == 2);
            assert_eq!(hurt(t, pl(P1)), 2, "cast for free: X is 0");
        }),
        // "Roku's Mastery deals X damage to target creature. If X is 4 or more, scry 2."
        ("Roku's Mastery", |t, n| {
            cr!("701.22a");
            let d = dummies(t);
            cast_x(t, n, 3, &[obj(d.0)]);
            offers(t, &[obj(d.0)], &[pl(P1), obj(d.1), obj(d.2)]);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![3, 0, 0]);
            assert_eq!(scries(t), Vec::<usize>::new(), "X is 3");
            cast_x(t, n, 4, &[obj(d.0)]);
            assert_eq!(open_lands(t, P0), 0);
            assert_eq!(damage(t, d.0), 3 + 4);
            assert_eq!(scries(t), vec![2], "X is 4");
        }),
    ]);
}

#[test]
fn x_damage_to_each() {
    cr!("608.2c", "115.10", "120.3a", "120.3e");
    cases(&[
        // "Calamitous Cave-In deals X damage to each creature and each planeswalker, where X
        // is the number of Caves you control plus the number of Cave cards in your
        // graveyard."
        ("Calamitous Cave-In", |t, n| {
            cr!("608.2h", "120.3c");
            let d = dummies(t);
            let mine = t.battlefield(P0, "Craw Wurm");
            let my_pw = t.battlefield(P0, "Karn Liberated");
            t.battlefield(P0, "Captivating Cave");
            t.battlefield(P0, "Secret Tunnel");
            t.graveyard(P0, "Hidden Nursery");
            t.graveyard(P0, "Forest");
            t.lands(P1, "Captivating Cave", 2);
            t.graveyard(P1, "Hidden Nursery");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                hurts(
                    t,
                    &[obj(d.0), obj(d.1), obj(mine), obj(my_pw), pl(P0), pl(P1)]
                ),
                vec![3, 3, 3, 3, 0, 0],
                "two Caves you control and one in your graveyard"
            );
        }),
        // "As an additional cost to cast this spell, discard X cards. Sickening Dreams deals
        // X damage to each creature and each player."
        ("Sickening Dreams", |t, n| {
            cr!("118.8", "107.3a", "601.2h");
            let d = dummies(t);
            let mine = t.battlefield(P0, "Craw Wurm");
            let hand: Vec<_> = ["Shock", "Forest", "Divination", "Grizzly Bears"]
                .iter()
                .map(|c| t.hand(P0, c))
                .collect();
            t.hand(P1, "Shock");
            let c = pay(t, P0, n);
            t.answer_choose(P0, &[obj(hand[0]), obj(hand[1]), obj(hand[3])]);
            t.cast(P0, c).x(3).go();
            has(
                &last_offered(t),
                &hand.iter().map(|h| obj(*h)).collect::<Vec<_>>(),
                &[obj(c)],
            );
            let max = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                Decision::ChooseX { max, .. } => Some(max),
                _ => None,
            });
            assert_eq!(max, Some(4), "no more than the other cards in hand");
            assert_eq!(hand_ids(t, P0), vec![hand[2]], "three discarded as a cost");
            assert_eq!(t.graveyard_size(P0), 3);
            t.resolve_all();
            assert_eq!(
                hurts(t, &[obj(d.0), obj(mine), obj(d.1), pl(P0), pl(P1)]),
                vec![3, 3, 0, 3, 3]
            );
            assert_eq!(t.hand_size(P1), 1);
        }),
        // "Borrowing the East Wind deals X damage to each creature with horsemanship and
        // each player."
        ("Borrowing the East Wind", |t, n| {
            cr!("107.3a");
            let theirs = t.battlefield(P1, "Lu Meng, Wu General");
            let mine = t.battlefield(P0, "Wei Elite Companions");
            let w = t.battlefield(P1, "Craw Wurm");
            let f = t.battlefield(P1, "Sky Ruin Drake");
            let pw = t.battlefield(P1, "Karn Liberated");
            cast_x(t, n, 2, &[]);
            assert_eq!(open_lands(t, P0), 0);
            assert_eq!(
                hurts(
                    t,
                    &[
                        obj(theirs),
                        obj(mine),
                        obj(w),
                        obj(f),
                        obj(pw),
                        pl(P0),
                        pl(P1)
                    ]
                ),
                vec![2, 2, 0, 0, 0, 2, 2]
            );
        }),
        // "Thunder of Hooves deals X damage to each creature without flying and each player,
        // where X is the number of Beasts on the battlefield."
        ("Thunder of Hooves", |t, n| {
            cr!("107.3c", "608.2h");
            let theirs = t.battlefield(P1, "Leatherback Baloth");
            let mine = t.battlefield(P0, "Enormous Baloth");
            let also = t.battlefield(P1, "Rumbling Baloth");
            let w = t.battlefield(P1, "Craw Wurm");
            let f = t.battlefield(P1, "Sky Ruin Drake");
            let pw = t.battlefield(P1, "Karn Liberated");
            t.graveyard(P0, "Rumbling Baloth");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                hurts(
                    t,
                    &[obj(theirs), obj(mine), obj(also), obj(w), obj(f), obj(pw)]
                ),
                vec![3, 3, 3, 3, 0, 0],
                "three Beasts, yours and theirs"
            );
            assert_eq!((t.life(P0), t.life(P1)), (17, 17));
        }),
        // "As an additional cost to cast this spell, reveal a creature card from your hand.
        // Disaster Radius deals X damage to each creature your opponents control, where X is
        // the revealed card's mana value."
        ("Disaster Radius", |t, n| {
            cr!("118.8", "701.20a", "107.3c");
            *t = TestGame::new(3);
            let d = dummies(t);
            let other = t.battlefield(P2, "Looming Altisaur");
            let mine = t.battlefield(P0, "Looming Altisaur");
            let shock = t.hand(P0, "Shock");
            t.hand(P1, "Craw Wurm");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "no creature card in hand");
            t.clear_answers();
            let bears = t.hand(P0, "Grizzly Bears");
            let wurm = t.hand(P0, "Craw Wurm");
            t.answer_choose(P0, &[obj(wurm)]);
            t.cast(P0, c).go();
            has(&last_offered(t), &[obj(bears), obj(wurm)], &[obj(shock)]);
            assert!(mtg_engine::reveal::is_revealed(&t.g, wurm), "revealed");
            assert!(!mtg_engine::reveal::is_revealed(&t.g, bears));
            t.resolve_all();
            assert_eq!(
                hurts(t, &[obj(d.0), obj(other), obj(mine), obj(d.1)]),
                vec![6, 6, 0, 0],
                "the revealed card's mana value"
            );
            assert_eq!(hurts(t, &[pl(P0), pl(P1), pl(P2)]), vec![0, 0, 0]);
            assert!(is_in(t, wurm, Zone::Hand(P0)), "it stays in hand");
            assert!(!mtg_engine::reveal::is_revealed(&t.g, wurm));
        }),
        // "Delete deals X damage to each nonartifact creature and each player."
        ("Delete", |t, n| {
            cr!("107.3a");
            let d = dummies(t);
            let mine = t.battlefield(P0, "Craw Wurm");
            let golem = t.battlefield(P1, "Hexplate Golem");
            cast_x(t, n, 3, &[]);
            assert_eq!(open_lands(t, P0), 0);
            assert_eq!(
                hurts(
                    t,
                    &[obj(d.0), obj(mine), obj(golem), obj(d.1), pl(P0), pl(P1)]
                ),
                vec![3, 3, 0, 0, 3, 3]
            );
        }),
    ]);
}

/// The copy of its prepare spell `id` has in exile while it's prepared.
fn prepared(t: &TestGame, id: ObjectId) -> Option<ObjectId> {
    t.obj_now(id).prepared
}

/// P0 casts the prepared copy of Vicious Verse ({B/R}: "Vicious Verse deals 1 damage to
/// target opponent.") of `id` at P2 in a three-player game, paid with one `land`.
fn vicious_verse(t: &mut TestGame, id: ObjectId, land: &str) {
    let d = dummies(t);
    let copy = prepared(t, id).expect("prepared");
    assert_eq!(t.zone(copy), Zone::Exile);
    assert!(
        t.cast(P0, copy).target(pl(P2)).try_go().is_err(),
        "{{B/R}} must be paid"
    );
    t.clear_answers();
    t.battlefield(P0, land);
    t.cast(P0, copy).target(pl(P2)).go();
    offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(d.0), obj(d.1), obj(id)]);
    assert_eq!(prepared(t, id), None, "casting it unprepares the creature");
    t.resolve_all();
    assert_eq!(
        hurts(t, &[pl(P0), pl(P1), pl(P2), obj(d.0), obj(d.1)]),
        vec![0, 0, 1, 0, 0]
    );
}

#[test]
fn damage_to_a_target_opponent() {
    cr!("115.1a", "120.3a", "601.2h");
    cases(&[
        // "This creature enters prepared." // Vicious Verse
        ("Hallway Heckler // Vicious Verse", |t, n| {
            cr!("723.3a", "723.3c", "107.4e");
            *t = TestGame::new(3);
            let h = etb(t, P0, n);
            vicious_verse(t, h, "Swamp");
        }),
        // "At the beginning of your upkeep, if this creature isn't prepared, it becomes
        // prepared." // Vicious Verse
        ("Stingerquill Voxmancer // Vicious Verse", |t, n| {
            cr!("723.3a", "723.3c", "107.4e");
            *t = TestGame::new(3);
            let h = etb(t, P0, n);
            assert_eq!(prepared(t, h), None, "it doesn't enter prepared");
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!(prepared(t, h), None, "your upkeep");
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            t.advance_to(P0, Step::PrecombatMain);
            vicious_verse(t, h, "Mountain");
        }),
        // "Carnage deals 3 damage to target opponent. That player discards two cards."
        ("Carnival // Carnage", |t, n| {
            cr!("709.3", "701.9b", "608.2b");
            ruling!(
                "Carnival // Carnage",
                "If the target player is an illegal target by the time Carnage tries to resolve"
            );
            let ready = |t: &mut TestGame| {
                t.lands(P0, "Wastes", 2);
                t.battlefield(P0, "Swamp");
                t.battlefield(P0, "Mountain");
                t.hand(P0, n)
            };
            *t = TestGame::new(3);
            let d = dummies(t);
            let hand = [
                t.hand(P1, "Shock"),
                t.hand(P1, "Divination"),
                t.hand(P1, "Forest"),
            ];
            t.hand(P2, "Shock");
            t.hand(P0, "Shock");
            let c = ready(t);
            t.answer_choose(P1, &[obj(hand[0]), obj(hand[2])]);
            t.cast(P0, c)
                .method(CastMethod::Half(1))
                .target(pl(P1))
                .go();
            offers(t, &[pl(P1), pl(P2)], &[pl(P0), obj(d.0), obj(d.1)]);
            t.resolve_all();
            assert_eq!(hurts(t, &[pl(P0), pl(P1), pl(P2)]), vec![0, 3, 0]);
            assert!(is_in(t, hand[0], Zone::Graveyard(P1)));
            assert!(is_in(t, hand[1], Zone::Hand(P1)), "P1 chose");
            assert!(is_in(t, hand[2], Zone::Graveyard(P1)));
            assert_eq!((t.hand_size(P0), t.hand_size(P2)), (1, 1));
            // The target gains hexproof in response: nothing happens.
            *t = TestGame::new(2);
            t.hand(P1, "Shock");
            t.hand(P1, "Shock");
            let c = ready(t);
            t.cast(P0, c)
                .method(CastMethod::Half(1))
                .target(pl(P1))
                .go();
            t.battlefield(P1, "Leyline of Sanctity");
            t.resolve_all();
            assert_eq!((t.life(P1), t.hand_size(P1)), (20, 2));
        }),
    ]);
}
