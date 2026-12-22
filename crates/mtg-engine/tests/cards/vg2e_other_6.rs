//! verified-gap-2 (chunk E): activated abilities that perform keyword actions (CR 701):
//! earthbend, connive, explore, support, bolster, amass, adapt, monstrosity, populate, learn,
//! incubate, empower, time travel, manifest. Each row checks the action's exact result (the
//! counters on the right object, the token's characteristics, the card moved), the
//! decoys of each target restriction and cost filter, and each activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::types::CardType as T;
use mtg_engine::*;

#[test]
fn vg2e_earthbend() {
    cr!("602.2", "701.66a", "115.1c");
    let rows: &[Row] = &[
        ("Earthen Ally", || {
            // "{2}{W}{U}{B}{R}{G}: Earthbend 5." P0's Forest becomes a 0/0 land creature with
            // haste and five +1/+1 counters: a colorless 5/5 Forest that still taps for {G};
            // P1's land and a nonland aren't offered. Earthbent again, it has ten counters
            // (base 0/0). When it dies, it returns tapped.
            ruling!(
                "Earthen Ally",
                "Earthbend doesn't give the land you control a color."
            );
            ruling!(
                "Earthen Ally",
                "It will also retain any mana abilities it had as a result of those subtypes."
            );
            ruling!(
                "Earthen Ally",
                "You may target a land that is already a creature, perhaps because of a previous earthbend ability."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Earthen Ally");
            pay(&mut t, P0, "2WUBRG2WUBRG");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Forest");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "earthbend 5", &[ob(f)]).unwrap();
            offers(&t, P0, &[f], &[theirs, stone, s]);
            t.resolve_all();
            chars_are(
                &t,
                f,
                Some((5, 5)),
                &[],
                &[T::Land, T::Creature],
                &["Forest"],
                &[K::Haste],
            );
            assert!(
                ability_texts(&t, f).iter().any(|a| a.contains("add {g}")),
                "still {{G}}"
            );
            run(&mut t, P0, s, "earthbend 5", &[ob(f)]);
            assert_eq!(t.pt(f), (10, 10), "0/0 with ten counters");
            assert!(destroy(&mut t, f, false), "dies");
            t.resolve_all();
            let back = t.g.current(f);
            assert_eq!(t.zone(back), Zone::Battlefield, "returned");
            assert!(t.obj_now(back).tapped, "tapped");
            assert!(
                !t.obj_now(back).chars.is_creature(),
                "a new object: just a land"
            );
        }),
        ("Ba Sing Se", || {
            // "{2}{G}, {T}: Earthbend 2. Activate only as a sorcery." P1's land and P0's
            // nonland aren't offered. Exiled, the land returns tapped ("When it dies or is
            // exiled"); returned to its owner's hand, it doesn't.
            ruling!(
                "Ba Sing Se",
                "If a land was animated by earthbend and would go to any zone other than the graveyard or exile, it will not be returned"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ba Sing Se");
            pay(&mut t, P0, "2G");
            let f = t.battlefield(P0, "Island");
            let theirs = t.battlefield(P1, "Island");
            let stone = t.battlefield(P0, "Mind Stone");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "earthbend 2", &[ob(f)]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            act(&mut t, P0, s, "earthbend 2", &[ob(f)]).unwrap();
            offers(&t, P0, &[f], &[theirs, stone]);
            t.resolve_all();
            chars_are(
                &t,
                f,
                Some((2, 2)),
                &[],
                &[T::Land, T::Creature],
                &["Island"],
                &[K::Haste],
            );
            assert_eq!(t.counters(f, "+1/+1"), 2);
            use mtg_engine::events::MoveCause;
            t.g.move_object(f, Zone::Exile, MoveCause::Effect, None);
            t.g.flush_events();
            t.resolve_all();
            let back = t.g.current(f);
            assert_eq!(t.zone(back), Zone::Battlefield, "exiled: returned");
            assert!(t.obj_now(back).tapped, "tapped");
            assert!(
                !t.obj_now(back).chars.is_creature(),
                "a new object: just a land"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ba Sing Se");
            pay(&mut t, P0, "2G");
            let f = t.battlefield(P0, "Island");
            run(&mut t, P0, s, "earthbend 2", &[ob(f)]);
            t.g.move_object(f, Zone::Hand(P0), MoveCause::Effect, None);
            t.g.flush_events();
            t.resolve_all();
            assert_eq!(t.zone(f), Zone::Hand(P0), "to hand: not returned");
        }),
        ("Bitter Work", || {
            // "Exhaust — {4}: Earthbend 4. Activate only during your turn." Refused on P1's
            // turn; once only (refused again, on a later turn too).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bitter Work");
            pay(&mut t, P0, "4");
            let f = t.battlefield(P0, "Plains");
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "earthbend 4", &[ob(f)]), "P1's turn");
            t.set_step(P0, Step::PrecombatMain);
            let theirs = t.battlefield(P1, "Plains");
            let stone = t.battlefield(P0, "Mind Stone");
            act(&mut t, P0, s, "earthbend 4", &[ob(f)]).unwrap();
            offers(&t, P0, &[f], &[theirs, stone]);
            t.resolve_all();
            chars_are(
                &t,
                f,
                Some((4, 4)),
                &[],
                &[T::Land, T::Creature],
                &["Plains"],
                &[K::Haste],
            );
            assert!(
                refused(&mut t, P0, s, "earthbend 4", &[ob(f)]),
                "exhaust: once"
            );
            p0_next_main(&mut t);
            pay(&mut t, P0, "4");
            assert!(
                refused(&mut t, P0, s, "earthbend 4", &[ob(f)]),
                "not on a later turn"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_connive_and_explore() {
    cr!("602.2", "701.50a", "701.44a", "115.1c");
    let rows: &[Row] = &[
        ("Hypnotic Grifter", || {
            // "{3}: This creature connives." Discarding a nonland card: a +1/+1 counter;
            // discarding a land: none.
            for (keep, toss, counter) in [("Forest", "Shock", 1), ("Shock", "Forest", 0)] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Hypnotic Grifter");
                pay(&mut t, P0, "3");
                let k = t.hand(P0, keep);
                let d = t.hand(P0, toss);
                choose(&mut t, P0, &[d]);
                run(&mut t, P0, s, "connives", &[]);
                assert_eq!(t.zone(d), Zone::Graveyard(P0), "discarded");
                assert_eq!(t.zone(k), Zone::Hand(P0));
                hands(&t, &[2, 0]);
                assert_eq!(p1(&t, s), counter, "discarded {toss}");
            }
        }),
        ("Villainous Hideout", || {
            // "{3}, {T}: Target Villain you control connives. Activate only as a sorcery." A
            // non-Villain and P1's Villain aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Villainous Hideout");
            pay(&mut t, P0, "3");
            let v = t.battlefield(P0, "Loki Laufeyson");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Loki Laufeyson");
            let d = t.hand(P0, "Shock");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "villain you control", &[ob(v)]),
                "sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            choose(&mut t, P0, &[d]);
            act(&mut t, P0, s, "villain you control", &[ob(v)]).unwrap();
            offers(&t, P0, &[v], &[b, theirs]);
            t.resolve_all();
            assert_eq!(t.zone(d), Zone::Graveyard(P0));
            assert_eq!(p1(&t, v), 1, "a nonland card: a counter");
            assert_eq!(p1(&t, b), 0);
        }),
        ("Lodestone Needle // Guidestone Compass", || {
            // Guidestone Compass: "{1}, {T}: Target creature you control explores. Activate
            // only as a sorcery." A land revealed goes to hand; a nonland: a +1/+1 counter and
            // the card stays on top or goes to the graveyard (P0's choice).
            ruling!(
                "Lodestone Needle // Guidestone Compass",
                "If an ability instructs a creature to explore, its controller reveals the top card of their library."
            );
            for top in ["Forest", "Shock"] {
                let mut t = TestGame::new(2);
                let s = back_face(&mut t, P0, "Lodestone Needle // Guidestone Compass");
                pay(&mut t, P0, "1");
                let b = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                let c = stack(&mut t, P0, &[top])[0];
                t.set_step(P1, Step::PrecombatMain);
                assert!(
                    refused(&mut t, P0, s, "explores", &[ob(b)]),
                    "only as a sorcery"
                );
                t.set_step(P0, Step::PrecombatMain);
                t.answer_yes(P0, true);
                act(&mut t, P0, s, "explores", &[ob(b)]).unwrap();
                offers(&t, P0, &[b], &[theirs, s]);
                t.resolve_all();
                assert!(revealed(&t, top), "P0, its controller, reveals it");
                if top == "Forest" {
                    assert_eq!(t.zone(c), Zone::Hand(P0), "the land to hand");
                    assert_eq!(p1(&t, b), 0);
                } else {
                    assert_eq!(p1(&t, b), 1, "a counter");
                    assert_eq!(t.zone(c), Zone::Graveyard(P0), "chosen: the graveyard");
                }
                assert_eq!(p1(&t, theirs), 0);
            }
        }),
        ("Legion Vanguard", || {
            // "{1}, Sacrifice another creature: This creature explores." The Vanguard itself
            // and a noncreature can't be sacrificed. The nonland card stays on top (P0's
            // choice).
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Legion Vanguard");
            pay(&mut t, P0, "1");
            let f = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let c = stack(&mut t, P0, &["Shock"])[0];
            choose(&mut t, P0, &[f]);
            t.answer_yes(P0, false);
            run(&mut t, P0, s, "explores", &[]);
            chose_among_moved(&t, f, &[f], &[s, stone]);
            assert_eq!(p1(&t, s), 1, "a counter");
            assert_eq!(top_n(&t, P0, 1), vec![c], "left on top");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Legion Vanguard");
            pay(&mut t, P0, "1");
            t.battlefield(P0, "Mind Stone");
            assert!(refused(&mut t, P0, s, "explores", &[]), "no other creature");
        }),
        ("Seeker of Sunlight", || {
            // "{2}{G}: This creature explores. Activate only as a sorcery."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Seeker of Sunlight");
            pay(&mut t, P0, "2G");
            let c = stack(&mut t, P0, &["Island"])[0];
            t.set_step(P1, Step::PrecombatMain);
            assert!(refused(&mut t, P0, s, "explores", &[]), "only as a sorcery");
            t.set_step(P0, Step::PrecombatMain);
            run(&mut t, P0, s, "explores", &[]);
            assert_eq!(t.zone(c), Zone::Hand(P0), "a land: to hand");
            assert_eq!(p1(&t, s), 0, "no counter");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_counter_keyword_actions() {
    cr!("602.2", "701.41a", "701.39a", "701.46a", "701.37a", "115.1c");
    let rows: &[Row] = &[
        ("Joraga Auxiliary", || {
            // "{4}{G}{W}: Support 2. (Put a +1/+1 counter on each of up to two other target
            // creatures.)" Not itself; P1's creature can be one; one target is fine.
            ruling!(
                "Joraga Auxiliary",
                "Support can target a creature you don\u{2019}t control."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Joraga Auxiliary");
            pay(&mut t, P0, "4GW4GW");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P0, "Mind Stone");
            t.answer_targets(P0, &[ob(b), ob(theirs)]);
            act(&mut t, P0, s, "support 2", &[]).unwrap();
            let (c, min, max) = target_asks(&t, P0).pop().unwrap();
            assert!(c.contains(&ob(b)) && c.contains(&ob(theirs)));
            assert!(!c.contains(&ob(s)) && !c.contains(&ob(stone)));
            assert_eq!((min, max), (0, 2), "up to two");
            t.resolve_all();
            assert_eq!((p1(&t, b), p1(&t, theirs), p1(&t, s)), (1, 1, 0));
            t.answer_targets(P0, &[ob(b)]);
            run(&mut t, P0, s, "support 2", &[]);
            assert_eq!((p1(&t, b), p1(&t, theirs)), (2, 1), "one target");
        }),
        ("Echoes of the Kin Tree", || {
            // "{2}{W}: Bolster 1." The creature with the least toughness among P0's (a Black
            // Knight with protection from white: bolster doesn't target) gets the counter;
            // P1's weaker creature doesn't.
            ruling!(
                "Echoes of the Kin Tree",
                "Bolster itself doesn\u{2019}t target any creature"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Echoes of the Kin Tree");
            pay(&mut t, P0, "2W");
            let k = t.battlefield(P0, "Black Knight");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Memnite");
            run(&mut t, P0, s, "bolster 1", &[]);
            assert_eq!((p1(&t, k), p1(&t, g), p1(&t, theirs)), (1, 0, 0));
        }),
        ("Scuttlegator", || {
            // "{6}{G/U}{G/U}: Adapt 3." Three counters; activated again with a counter on
            // it, none.
            ruling!(
                "Scuttlegator",
                "You can always activate an ability that will cause a creature to adapt."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Scuttlegator");
            pay(&mut t, P0, "6GU6UU");
            run(&mut t, P0, s, "adapt 3", &[]);
            assert_eq!(p1(&t, s), 3);
            run(&mut t, P0, s, "adapt 3", &[]);
            assert_eq!(p1(&t, s), 3, "already has a counter");
        }),
        ("Etherium Pteramander", || {
            // "{6}{B}: Adapt 4. This ability costs {1} less to activate for each other
            // artifact you control." Two other artifacts: {4}{B}; P1's artifact doesn't count.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Etherium Pteramander");
            pay(&mut t, P0, "4B");
            t.battlefield(P0, "Bottle Gnomes");
            t.battlefield(P1, "Mind Stone");
            t.battlefield(P1, "Sol Ring");
            assert!(
                refused(&mut t, P0, s, "adapt 4", &[]),
                "one other artifact: {{5}}{{B}}"
            );
            t.battlefield(P0, "Darksteel Relic");
            run(&mut t, P0, s, "adapt 4", &[]);
            assert_eq!(p1(&t, s), 4);
        }),
        ("Maester Seymour", || {
            // "{3}{G}{G}: Monstrosity X, where X is the number of counters among creatures you
            // control." Two +1/+1 counters and a -1/-1 counter on P0's creatures (P1's five
            // don't count): X = 3, and it's monstrous; again, nothing.
            ruling!(
                "Maester Seymour",
                "Once a creature becomes monstrous, it can't become monstrous again."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Maester Seymour");
            pay(&mut t, P0, "3GG3GG");
            with_counters(&mut t, P0, "Grizzly Bears", "+1/+1", 2);
            with_counters(&mut t, P0, "Craw Wurm", "-1/-1", 1);
            with_counters(&mut t, P1, "Hill Giant", "+1/+1", 5);
            with_counters(&mut t, P0, "Mind Stone", "charge", 4);
            run(&mut t, P0, s, "monstrosity x", &[]);
            assert_eq!(p1(&t, s), 3, "X = 3");
            assert!(t.obj_now(s).monstrous, "monstrous");
            run(&mut t, P0, s, "monstrosity x", &[]);
            assert_eq!(p1(&t, s), 3, "already monstrous");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_token_keyword_actions() {
    cr!("602.2", "701.47a", "701.36a", "701.53a", "701.71a", "111.1");
    let rows: &[Row] = &[
        ("Angrath, Captain of Chaos", || {
            // "−2: Amass Zombies 2." No Army: a 0/0 black Zombie Army token with two +1/+1
            // counters (with menace from Angrath's first ability).
            ruling!(
                "Angrath, Captain of Chaos",
                "To amass Zombies N, if you don't control an Army creature, create a 0/0 black Zombie Army creature token."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Angrath, Captain of Chaos");
            run(&mut t, P0, s, "amass zombies 2", &[]);
            let a = made1(
                &t,
                P0,
                &creature(
                    "Zombie Army Token",
                    (2, 2),
                    &[Color::Black],
                    &["Zombie", "Army"],
                    &[K::Menace],
                ),
            );
            assert_eq!(p1(&t, a), 2);
            assert_eq!(t.counters(s, "loyalty"), 3, "5 − 2");
        }),
        ("Barad-dûr", || {
            // "{X}{X}{B}, {T}: Amass Orcs X. Activate only if a creature died this turn." No
            // death: refused; P1's creature died: X = 2 makes a 2/2 Orc Army. The next turn:
            // refused.
            ruling!(
                "Barad-dûr",
                "To amass Orcs N, if you don't control an Army creature, create a 0/0 black Orc Army creature token."
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Barad-dûr");
            pay(&mut t, P0, "4B");
            let b = t.battlefield(P1, "Grizzly Bears");
            x_is(&mut t, P0, 2);
            assert!(
                refused(&mut t, P0, s, "amass orcs", &[]),
                "no creature died"
            );
            destroy(&mut t, b, false);
            x_is(&mut t, P0, 2);
            run(&mut t, P0, s, "amass orcs", &[]);
            let a = made1(
                &t,
                P0,
                &creature(
                    "Orc Army Token",
                    (2, 2),
                    &[Color::Black],
                    &["Orc", "Army"],
                    &[],
                ),
            );
            assert_eq!(p1(&t, a), 2);
            p0_next_main(&mut t);
            pay(&mut t, P0, "4B");
            x_is(&mut t, P0, 2);
            assert!(refused(&mut t, P0, s, "amass orcs", &[]), "this turn only");
        }),
        ("Vitu-Ghazi Guildmage", || {
            // "{2}{G}{W}: Populate." A copy of P0's creature token, untapped and without its
            // counters; P1's token and P0's nontoken creature aren't offered.
            ruling!(
                "Vitu-Ghazi Guildmage",
                "The new token doesn't copy whether the original token is tapped or untapped, whether it has any counters"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Vitu-Ghazi Guildmage");
            pay(&mut t, P0, "2GW");
            let tok = token(&mut t, P0, "Hill Giant");
            add_counters(&mut t, tok, "+1/+1", 1);
            tap1(&mut t, tok);
            let theirs = token(&mut t, P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            choose(&mut t, P0, &[tok]);
            run(&mut t, P0, s, "populate", &[]);
            chose_among(&t, tok, &[tok], &[theirs, b, s]);
            let new: Vec<ObjectId> = toks(&t, P0).into_iter().filter(|x| *x != tok).collect();
            assert_eq!(new.len(), 1, "one copy");
            assert_eq!(t.obj_now(new[0]).chars.name, "Hill Giant");
            assert_eq!(t.pt(new[0]), (3, 3), "no counter");
            assert!(!t.obj_now(new[0]).tapped, "untapped");
        }),
        ("Compleated Huntmaster", || {
            // "{1}, {T}, Sacrifice another creature or artifact: Incubate 3." Each kind can
            // be sacrificed; a land and the Huntmaster itself can't. An Incubator token with
            // three +1/+1 counters.
            for art in [false, true] {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Compleated Huntmaster");
                pay(&mut t, P0, "1");
                let f = if art {
                    t.battlefield(P0, "Mind Stone")
                } else {
                    t.battlefield(P0, "Grizzly Bears")
                };
                let land = t.battlefield(P0, "Forest");
                choose(&mut t, P0, &[f]);
                run(&mut t, P0, s, "incubate 3", &[]);
                chose_among_moved(&t, f, &[f], &[land, s]);
                let inc = toks(&t, P0);
                assert_eq!(inc.len(), 1);
                assert!(t
                    .obj_now(inc[0])
                    .chars
                    .subtypes
                    .iter()
                    .any(|x| x == "Incubator"));
                assert!(!t.obj_now(inc[0]).chars.is_creature(), "an artifact");
                assert_eq!(p1(&t, inc[0]), 3);
            }
        }),
        ("Theorist's Sanctum", || {
            // "{2}{U}, {T}: Empower Jace 2." No Jace token: a blue Jace planeswalker token
            // with two loyalty counters; the next time, two more on it.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Theorist's Sanctum");
            pay(&mut t, P0, "2U2U");
            run(&mut t, P0, s, "empower jace 2", &[]);
            let j = toks(&t, P0);
            assert_eq!(j.len(), 1, "a Jace token");
            assert!(t.obj_now(j[0]).chars.is(CardType::Planeswalker));
            assert_eq!(colors_of(&t, j[0]), vec![Color::Blue]);
            assert_eq!(t.counters(j[0], "loyalty"), 2);
            t.g.untap(s);
            run(&mut t, P0, s, "empower jace 2", &[]);
            assert_eq!(toks(&t, P0).len(), 1, "no second token");
            assert_eq!(t.counters(j[0], "loyalty"), 4);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_other_keyword_actions() {
    cr!("602.2", "701.48a", "701.56a", "701.40a");
    let rows: &[Row] = &[
        ("Overgrown Arch", || {
            // "{2}, Sacrifice this creature: Learn." Discard a card and draw; or reveal a
            // Lesson from outside the game into hand; or nothing.
            ruling!(
                "Overgrown Arch",
                "If instructed to learn, you may do nothing."
            );
            for pick in 0..3 {
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Overgrown Arch");
                pay(&mut t, P0, "2");
                let d = t.hand(P0, "Shock");
                let lesson = t.place_def(P0, card("Environmental Sciences"), Zone::Outside(P0));
                option(&mut t, P0, pick);
                if pick == 1 {
                    choose(&mut t, P0, &[d]);
                }
                if pick == 2 {
                    choose(&mut t, P0, &[lesson]);
                }
                run(&mut t, P0, s, "learn", &[]);
                assert!(t.in_graveyard(P0, "Overgrown Arch"), "sacrificed");
                match pick {
                    0 => {
                        hands(&t, &[1, 0]);
                        assert_eq!(t.zone(d), Zone::Hand(P0), "nothing");
                    }
                    1 => {
                        assert_eq!(t.zone(d), Zone::Graveyard(P0), "discarded");
                        hands(&t, &[1, 0]);
                        assert_eq!(t.library_size(P0), 29, "drew");
                    }
                    _ => {
                        assert_eq!(t.zone(lesson), Zone::Hand(P0), "the Lesson");
                        hands(&t, &[2, 0]);
                    }
                }
            }
        }),
        ("The Tenth Doctor", || {
            // "Timey-Wimey — {7}: Time travel three times. Activate only as a sorcery." A
            // permanent of P0's with time counters gets three more; P1's doesn't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Tenth Doctor");
            pay(&mut t, P0, "7");
            let m = with_counters(&mut t, P0, "Mind Stone", "time", 1);
            let theirs = with_counters(&mut t, P1, "Mind Stone", "time", 1);
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "time travel", &[]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            for _ in 0..3 {
                option(&mut t, P0, 0);
            }
            run(&mut t, P0, s, "time travel", &[]);
            assert_eq!(t.counters(m, "time"), 4, "three times");
            assert_eq!(t.counters(theirs, "time"), 1);
            // "Put a time counter on it or remove a time counter from it", or neither:
            // removed, left alone, removed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "The Tenth Doctor");
            pay(&mut t, P0, "7");
            let m = with_counters(&mut t, P0, "Mind Stone", "time", 3);
            for i in [1, 2, 1] {
                option(&mut t, P0, i);
            }
            run(&mut t, P0, s, "time travel", &[]);
            assert_eq!(options_asked(&t, P0).len(), 3, "asked each time");
            assert_eq!(t.counters(m, "time"), 1, "3 - 1 - 0 - 1");
        }),
        ("Qarsi High Priest", || {
            // "{1}{B}, {T}, Sacrifice another creature: Manifest the top card of your
            // library." A face-down 2/2; the Priest itself and a noncreature can't be
            // sacrificed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Qarsi High Priest");
            pay(&mut t, P0, "1B");
            let f = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P0, "Mind Stone");
            let top = stack(&mut t, P0, &["Shock"])[0];
            choose(&mut t, P0, &[f]);
            run(&mut t, P0, s, "manifest", &[]);
            chose_among_moved(&t, f, &[f], &[s, stone]);
            let m = t.g.current(top);
            assert_eq!(t.zone(m), Zone::Battlefield, "manifested");
            assert!(t.obj_now(m).face_down);
            assert_eq!(t.pt(m), (2, 2));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Qarsi High Priest");
            pay(&mut t, P0, "1B");
            t.battlefield(P0, "Mind Stone");
            assert!(refused(&mut t, P0, s, "manifest", &[]), "no other creature");
        }),
    ];
    run_rows(rows);
}
