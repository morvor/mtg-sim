//! Structure-coverage tests (item `verified-gap-6`): triggered abilities by which players
//! discard cards, each alone keeping a round-trip card from being verified. Each case counts
//! what triggers for the event and its near misses, checks who chose and exactly which cards
//! were offered, and lists everything that changes in the game as the ability resolves.

use super::vg6f_common::*;

#[test]
fn at_the_beginning_of_a_step_a_player_discards() {
    cr!("603.2b", "701.9a", "701.9b");
    cases(&[
        // "At the beginning of combat on your turn, you may discard a card. If you do, each
        // opponent discards a card."
        ("Green Goblin, Back for More", |_, n| {
            cr!("118.12", "101.4");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            let b = in_hand(t, P1, ["Forest", "Shock"]);
            let c = in_hand(t, P2, ["Forest", "Shock"]);
            jump(t, P1);
            quiet(t, P1, COMBAT);
            jump(t, P0);
            trigger_at(t, P0, COMBAT, 1);
            // With no card in hand P0 can't.
            res(&mut fork(t), &[]);
            let a = in_hand(t, P0, ["Forest", "Shock"]);
            res_may(&mut fork(t), false, &[]);
            may_edicts(
                t,
                &[(P0, &a, &[a[1]]), (P1, &b, &[b[0]]), (P2, &c, &[c[1]])],
                &[],
            );
        }),
        // "At the beginning of each end step, each player sacrifices a permanent of their choice
        // unless they discard a card."
        ("Possessed Portal", |_, n| {
            cr!("118.12a", "701.21a", "101.4");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let a = in_hand(t, P0, ["Forest", "Shock"]);
            let b = in_hand(t, P1, ["Forest", "Shock"]);
            in_hand(t, P2, ["Forest", "Shock"]);
            let z = zoo(t, P2);
            let all = [z.bear, z.ring, z.seal, z.land, z.jace];
            tap(t, z.ring);
            {
                let f = &mut fork(t);
                trigger_at(f, P0, Step::End, 1);
            }
            jump(t, P1);
            trigger_at(t, P1, Step::End, 1);
            {
                // P0's hand is empty: nothing to ask P0.
                let f = &mut fork(t);
                empty_hand(f, P0);
                let from = f.asked().len();
                f.answer_choose(P1, &[obj(b[1])]);
                f.answer_choose(P2, &[obj(z.jace)]);
                f.answer_choose(P0, &[obj(c)]);
                res_who(
                    f,
                    &[(P1, true), (P2, false)],
                    &[
                        "Shock@H1 -> G1",
                        "Jace Beleren@2 -> G2",
                        "Possessed Portal@0 -> G0",
                    ],
                );
                let mut v = choices_since(f, from);
                v.sort();
                let mut l = all.to_vec();
                l.sort();
                let who = [
                    (P0, (1, 1), vec![c]),
                    (P1, (1, 1), b.to_vec()),
                    (P2, (1, 1), l),
                ];
                assert_eq!(v, who);
            }
            t.answer_choose(P0, &[obj(a[0])]);
            t.answer_choose(P1, &[obj(b[0])]);
            t.answer_choose(P2, &[obj(z.land)]);
            res_who(
                t,
                &[(P0, true), (P1, true), (P2, false)],
                &["Forest@H0 -> G0", "Forest@H1 -> G1", "Forest@2 -> G2"],
            );
        }),
        // "Raid — At the beginning of your end step, if you attacked this turn, target opponent
        // discards a card." ("Whenever an opponent discards a card, that player loses 2 life.")
        ("Raiders' Wake", |_, n| {
            cr!("603.4", "603.3d", "508.1a");
            ruling!("Raiders' Wake", "even if the permanent with that raid ability wasn't on the battlefield when you attacked");
            ruling!(
                "Raiders' Wake",
                "That creature doesn't have to still be on the battlefield"
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            quiet(t, P0, Step::End);
            next_main(t, P1);
            attack_n(t, &[g], 0);
            end_combat(t);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            vanish(t, c);
            attack_as(t, &[(b, pl(P1))], 0);
            end_combat(t);
            t.battlefield(P0, n);
            vanish(t, b);
            {
                let f = &mut fork(t);
                f.set_step(P1, Step::PostcombatMain);
                quiet(f, P1, Step::End);
            }
            // (P2 has drawn a card.)
            empty_hand(t, P2);
            let h = in_hand(t, P2, ["Forest", "Shock"]);
            in_hand(t, P1, ["Forest", "Shock"]);
            t.answer_targets(P0, &[pl(P2)]);
            trigger_at(t, P0, Step::End, 1);
            offered(t, &[pl(P1), pl(P2)]);
            // (And the Wake's first ability.)
            edicts(t, &[(P2, &h, &[h[1]])], &["P2 life -2"]);
            quiet(t, P0, Step::End);
        }),
        // "At the beginning of your end step, if you discarded a card this turn, transform this
        // creature."
        ("Ragged Recluse // Odious Witch", |t, n| {
            cr!("603.4", "701.27a");
            let c = t.battlefield(P0, n);
            for k in ["Forest", "Shock", "Watchwolf"] {
                // One card, whatever it is.
                let f = &mut fork(t);
                discards(f, P0, &[k]);
                trigger_at(f, P0, Step::End, 1);
            }
            discards(t, P1, &["Shock"]);
            let r = t.battlefield(P0, "Sol Ring");
            goes(t, r, Zone::Graveyard(P0), 0);
            quiet(t, P0, Step::End);
            next_main(t, P1);
            discards(t, P0, &["Shock", "Forest"]);
            {
                let f = &mut fork(t);
                quiet(f, P1, Step::End);
                quiet(f, P0, Step::End);
            }
            jump(t, P0);
            trigger_at(t, P0, Step::End, 1);
            res(
                &mut fork(t),
                &["Ragged Recluse@0 3/3", "Ragged Recluse@0 back"],
            );
            t.resolve_all();
            assert_eq!(t.obj_now(c).chars.name, "Odious Witch");
        }),
        // "At the beginning of your end step, target opponent discards two cards."
        ("Armus, Skin of Evil", |_, n| {
            cr!("603.3d");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            let h = in_hand(t, P2, ["Forest", "Shock", "Memnite"]);
            in_hand(t, P1, ["Forest", "Shock", "Memnite"]);
            {
                let f = &mut fork(t);
                jump(f, P1);
                quiet(f, P1, Step::End);
            }
            t.answer_targets(P0, &[pl(P2)]);
            trigger_at(t, P0, Step::End, 1);
            offered(t, &[pl(P1), pl(P2)]);
            edicts(t, &[(P2, &h, &[h[0], h[2]])], &[]);
        }),
        // "At the beginning of your first main phase, you may discard a card. When you do, target
        // creature can't block this turn."
        ("Shriek, Treblemaker", |t, n| {
            cr!("603.12", "505.1a", "509.1b");
            let c = t.battlefield(P0, n);
            let [a, b] = have_all(t, P0, ["Grizzly Bears", "Hill Giant"]);
            let [x, y] = have_all(t, P1, ["Grizzly Bears", "Hill Giant"]);
            t.battlefield(P1, "Sol Ring");
            quiet(t, P0, Step::PostcombatMain);
            quiet(t, P1, Step::PrecombatMain);
            quiet(t, P1, Step::PostcombatMain);
            empty_hand(t, P0);
            t.set_step(P1, Step::End);
            stack_library(t, P0, &["Forest"]);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            {
                let f = &mut fork(t);
                empty_hand(f, P0);
                res(f, &[]);
            }
            let k = t.hand(P0, "Shock");
            let h = t.g.player(P0).hand.clone();
            {
                let f = &mut fork(t);
                f.answer_yes(P0, false);
                f.resolve();
                stacked(f, 0, "P0 discarded nothing");
            }
            let from = t.asked().len();
            t.answer_choose(P0, &[obj(k)]);
            t.answer_targets(P0, &[obj(x)]);
            {
                let mut f = fork_answered(t);
                may_edicts(&mut f, &[(P0, &h, &[k])], &[]);
            }
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(asked_yes(t, P0), 1);
            stacked(t, 1, "P0 discarded a card");
            offered(t, &objs(&[a, b, c, x, y]));
            assert_eq!(choices_since(t, from), [(P0, (1, 1), h)]);
            t.resolve_all();
            attack_n(t, &[a], 0);
            assert!(!legal_block(t, &[(x, a)]) && legal_block(t, &[(y, a)]));
            blocks_next_turn(t, a, x);
            // The whole turn, and no longer.
            another_combat(t, &[]);
            t.answer_yes(P0, false);
            attack_n(t, &[b], 0);
            assert!(!legal_block(t, &[(x, b)]));
            end_combat(t);
            t.clear_answers();
            next_main(t, P1);
            t.answer_yes(P0, false);
            next_main(t, P0);
            attack_n(t, &[a], 0);
            assert!(legal_block(t, &[(x, a)]));
        }),
        // "Trample. At the beginning of your upkeep, discard a card if you don't control an
        // Ogre."
        ("Gutwrencher Oni", |t, n| {
            cr!("608.2c", "608.2h");
            t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Gray Ogre");
            let h = in_hand(t, P0, ["Forest", "Shock"]);
            in_hand(t, P1, ["Forest", "Shock"]);
            only_mine(t, Step::Upkeep, 1);
            {
                let f = &mut fork(t);
                let o = f.battlefield(P0, "Gray Ogre");
                res(f, &[]);
                only_mine(f, Step::Upkeep, 1);
                vanish(f, o);
                edicts(f, &[(P0, &h, &[h[1]])], &[]);
            }
            edicts(t, &[(P0, &h, &[h[0]])], &[]);
        }),
        // "At the beginning of your upkeep, target opponent discards a card for each Shrine you
        // control."
        ("Honden of Night's Reach", |_, n| {
            cr!("603.3d", "608.2h");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            for p in [P1, P2] {
                t.battlefield(p, "Honden of Cleansing Fire");
                t.battlefield(p, "Honden of Life's Web");
            }
            t.battlefield(P0, "Intangible Virtue");
            t.battlefield(P0, "Go-Shintai of Shared Purpose");
            let h = in_hand(t, P2, ["Forest", "Shock", "Memnite", "Swamp"]);
            in_hand(t, P1, ["Forest", "Shock", "Memnite", "Swamp"]);
            for p in [P1, P2] {
                // (Their own Hondens trigger, and Night's Reach doesn't.)
                let f = &mut fork(t);
                trigger_at(f, p, Step::Upkeep, 2);
                f.resolve_all();
                assert_eq!(f.g.player(P2).hand.len(), 4);
            }
            jump_to(t, P0, Step::Upkeep);
            t.answer_targets(P0, &[pl(P2)]);
            trigger_at(t, P0, Step::Upkeep, 1);
            offered(t, &[pl(P1), pl(P2)]);
            {
                // Two of them: without it (as it resolves).
                let f = &mut fork(t);
                vanish(f, c);
                edicts(f, &[(P2, &h, &[h[1]])], &[]);
            }
            edicts_here(t, &[(P2, &h, &[h[1], h[2]])], &[]);
        }),
        // "At the beginning of your upkeep, you may discard a card. If you do, untap this
        // artifact." (It "doesn't untap during your untap step".)
        ("Elaborate Firecannon", |t, n| {
            cr!("118.12", "701.26b");
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            tap(t, c);
            only_mine(t, Step::Upkeep, 1);
            tap(t, r);
            assert!(tapped(t, c));
            {
                let f = &mut fork(t);
                empty_hand(f, P0);
                res(f, &[]);
            }
            empty_hand(t, P0);
            let h = in_hand(t, P0, ["Forest", "Shock"]);
            res_may(&mut fork(t), false, &[]);
            may_edicts(
                t,
                &[(P0, &h, &[h[1]])],
                &["Elaborate Firecannon@0 not tapped"],
            );
        }),
    ]);
}

#[test]
fn a_saga_enters_or_gets_a_lore_counter_and_a_player_discards() {
    cr!("715.2b", "701.9b");
    cases(&[
        // "I, II — Each opponent sacrifices a creature of their choice unless they discard a
        // card."
        (
            "The Long Reach of Night // Animus of Night's Reach",
            |_, n| {
                cr!("118.12a", "701.21a", "101.4");
                let t = &mut TestGame::new(3);
                zoo(t, P0);
                in_hand(t, P0, ["Forest", "Shock"]);
                let h = in_hand(t, P1, ["Forest", "Shock"]);
                in_hand(t, P2, ["Forest", "Shock"]);
                let (b, c) = (zoo(t, P1), zoo(t, P2));
                let (g, k) = (
                    t.battlefield(P2, "Hill Giant"),
                    t.battlefield(P1, "Memnite"),
                );
                came(t, n);
                let one = |t: &mut TestGame| {
                    {
                        // P1 has no hand, P2 no creature.
                        let f = &mut fork(t);
                        empty_hand(f, P1);
                        vanish(f, g);
                        vanish(f, c.bear);
                        let from = f.asked().len();
                        f.answer_choose(P1, &[obj(b.bear)]);
                        f.answer_yes(P2, false);
                        let s = snap(f);
                        f.resolve_all();
                        s.diff(f, &["Grizzly Bears@1 -> G1"]);
                        assert_eq!(asked_yes(f, P1) + asked_yes(f, P0), 0);
                        let v = choices_since(f, from);
                        assert_eq!(v, [(P1, (1, 1), vec![b.bear, k])]);
                    }
                    edicts_who(
                        t,
                        &[(P1, true), (P2, false)],
                        &[(P1, &h, &[h[1]]), (P2, &[c.bear, g], &[g])],
                        &[],
                    );
                };
                one(&mut fork(t));
                // II, instead.
                counter_top(t);
                jump_to(t, P0, Step::PrecombatMain);
                trigger_at(t, P0, Step::PrecombatMain, 1);
                assert_eq!(lore_of(t, n), 2);
                one(t);
            },
        ),
        // "I — Target opponent reveals their hand. You choose a creature or planeswalker card
        // from it. That player discards that card." "Read ahead"
        ("The Cruelty of Gix", |_, n| {
            cr!("702.155b", "603.3d", "701.20a");
            let t = &mut TestGame::new(3);
            let lib = ["Memnite", "Jace Beleren", "Sol Ring", "Forest", "Shock"];
            let h = in_hand(t, P2, lib);
            in_hand(t, P0, lib);
            in_hand(t, P1, lib);
            {
                // II is another ability, and I doesn't trigger.
                let f = &mut fork(t);
                f.answer(P0, DecisionKind::Number, Answer::Number(2));
                f.enter(P0, n);
                stacked(f, 1, "chapter II");
                f.resolve_all();
                let hands = [P1, P2].map(|p| f.g.player(p).hand.len());
                assert_eq!((hands, f.life(P0)), ([5, 5], 17));
            }
            t.answer(P0, DecisionKind::Number, Answer::Number(1));
            came_at(t, n, &[pl(P2)]);
            offered(t, &[pl(P1), pl(P2)]);
            {
                let f = &mut fork(t);
                vanish_card(f, h[0]);
                vanish_card(f, h[1]);
                res(f, &[]);
            }
            robs(t, P2, (&[h[0], h[1]], &[h[1]]), (1, 1), true, &[]);
        }),
    ]);
}

/// How many lore counters the Saga called `n` has.
fn lore_of(t: &TestGame, n: &str) -> u32 {
    let n = n.split(" // ").next().unwrap_or(n);
    let id = t.named_on_battlefield(n)[0];
    t.obj_now(id).counters.get("lore").copied().unwrap_or(0)
}

#[test]
fn it_dies_or_is_cycled_and_players_discard() {
    cr!("701.9a");
    cases(&[
        // "When Junji dies, choose one — • Each opponent discards two cards and loses 2 life. •
        // Put target non-Dragon creature card from a graveyard onto the battlefield under your
        // control. You lose 2 life."
        ("Junji, the Midnight Sky", |_, n| {
            cr!("700.4", "603.10a", "700.2b", "110.2a", "701.9b");
            let t = &mut TestGame::new(3);
            let b = in_hand(t, P1, ["Forest", "Shock", "Memnite"]);
            let c = in_hand(t, P2, ["Forest", "Shock", "Memnite"]);
            in_hand(t, P0, ["Forest", "Shock", "Memnite"]);
            for p in [P0, P2] {
                t.graveyard(p, "Shivan Dragon");
                t.graveyard(p, "Sol Ring");
                t.graveyard(p, "Jace Beleren");
            }
            {
                // Another legendary creature dies.
                let f = &mut fork(t);
                f.battlefield(P0, n);
                let j = f.battlefield(P0, "Jedit Ojanen");
                die_n(f, j, 0);
            }
            let k = t.graveyard(P2, "Woodland Changeling");
            let more = [t.graveyard(P0, "Watchwolf"), t.graveyard(P1, "Memnite")];
            let m = t.graveyard(P2, "Craw Wurm");
            {
                let f = &mut fork(t);
                mode(f, 0);
                stolen_dies(f, n);
                assert_eq!(last_modes(f), (vec![0, 1], 1, 1));
                edicts(
                    f,
                    &[(P1, &b, &[b[0], b[2]]), (P2, &c, &[c[1], c[2]])],
                    &["P1 life -2", "P2 life -2"],
                );
            }
            mode(t, 1);
            aim(t, m);
            stolen_dies(t, n);
            assert!(!t.on_battlefield(k));
            // The two Giants that died before.
            let giants = [P0, P1].map(|p| t.g.player(p).graveyard.clone());
            let mut want: Vec<ObjectId> = giants
                .into_iter()
                .flatten()
                .filter(|c| t.obj(*c).chars.name == "Hill Giant")
                .collect();
            assert_eq!(want.len(), 2);
            want.push(m);
            want.extend(more);
            offered(t, &objs(&want));
            res(t, &["Craw Wurm@G2 -> B0", "P0 life -2"]);
        }),
        // "Cycling {5}{U}{B}{R}. When you cycle this card, target player discards two cards at
        // random."
        ("Resounding Scream", |_, n| {
            cr!("702.29c", "603.3d", "701.9b");
            ruling!("Resounding Scream", "The triggered ability will resolve before you draw a card from the cycling ability.");
            let t = &mut TestGame::new(3);
            discards_n(t, P0, &[n], 0);
            casts(t, P0, n, &[pl(P1)], 0);
            let lands = |t: &mut TestGame| {
                t.lands(P0, "Wastes", 5);
                have_all(t, P0, ["Island", "Swamp", "Mountain"]);
            };
            lands(t);
            // Another card is cycled.
            let k = t.hand(P0, "Resounding Thunder");
            t.battlefield(P0, "Forest");
            t.answer_targets(P0, &[pl(P1)]);
            act(t, P0, k, "cycling", &[]).expect("cycling");
            stacked(t, 2, "the other card's own ability");
            t.resolve_all();
            for p in [P2, P0] {
                lands(t);
                t.answer_targets(P0, &[pl(p)]);
                let c = t.hand(P0, n);
                act(t, P0, c, "cycling", &[]).expect("cycling");
                stacked(t, 2, "P0 cycled it");
                offered(t, &[pl(P0), pl(P1), pl(P2)]);
                // The cycling ability is below.
                for _ in 0..3 {
                    t.hand(p, "Forest");
                }
                let k = t.hand_size(p);
                let yes = asked_yes(t, P0);
                let from = t.asked().len();
                let s = snap(t);
                t.resolve();
                // (At random.)
                let line = s.changes(t);
                let suffix = format!("@H{0} -> G{0}", p.0);
                assert!(line.iter().all(|l| l.ends_with(&suffix)), "{line:?}");
                assert_eq!(t.hand_size(p), k - 2);
                assert_eq!(asked_yes(t, P0), yes, "no choice");
                assert_eq!(choices_since(t, from), []);
                t.resolve_all();
                empty_hand(t, p);
            }
        }),
        // "When this creature dies, you may pay {1}{B}. If you do, target player discards a card
        // at random."
        ("Insidious Bookworms", |_, n| {
            cr!("700.4", "603.10a", "118.12", "603.3d", "701.9b");
            let t = &mut TestGame::new(3);
            for (p, lands) in [(P2, true), (P0, false)] {
                t.answer_targets(P0, &[pl(p)]);
                stolen_dies(t, n);
                offered(t, &[pl(P0), pl(P1), pl(P2)]);
                if !lands {
                    // (P0 can't pay with these.)
                    t.lands(P0, "Wastes", 2);
                    t.lands(P1, "Swamp", 2);
                    for _ in 0..2 {
                        t.hand(p, "Forest");
                    }
                    res(t, &[]);
                    continue;
                }
                let f = &mut fork(t);
                have_all(f, P0, ["Swamp", "Wastes"]);
                f.hand(p, "Forest");
                res_may(&mut fork(f), false, &[]);
                at_random(f, p, 1, &[true], &["Swamp@0 tapped", "Wastes@0 tapped"]);
                t.resolve_all();
            }
        }),
    ]);
}

#[test]
fn it_enters_and_players_discard() {
    cr!("603.6a", "701.9a");
    cases(&[
        // "Kicker {3}{B}. When this creature enters, if it was kicked, each opponent discards two
        // cards."
        ("Caligo Skin-Witch", |_, n| {
            cr!("702.33d", "603.4", "101.4", "701.9b");
            ruling!(
                "Caligo Skin-Witch",
                "If a spell's kicker cost was paid, the spell is \"kicked.\""
            );
            ruling!("Caligo Skin-Witch", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it.");
            let t = &mut TestGame::new(3);
            let b = in_hand(t, P1, ["Forest", "Shock", "Memnite"]);
            let c = in_hand(t, P2, ["Forest", "Shock", "Memnite"]);
            in_hand(t, P0, ["Forest", "Shock", "Memnite"]);
            enters(t, P0, n, 0);
            t.lands(P0, "Swamp", 6);
            for kicked in [false, true] {
                let f = &mut fork(t);
                let w = f.hand(P0, n);
                f.cast(P0, w).kicked(kicked).go();
                stacked(f, 1, "the spell");
                f.resolve();
                stacked(f, kicked as usize, "it entered");
                if kicked {
                    let m = f.enter(P0, "Grizzly Bears");
                    stacked(f, 1, "another creature");
                    vanish(f, m);
                    edicts(f, &[(P1, &b, &[b[0], b[2]]), (P2, &c, &[c[1], c[2]])], &[]);
                }
            }
        }),
        // "Flying. When this creature enters, if {B} was spent to cast it, target player discards
        // a card."
        ("Shrieking Grotesque", |_, n| {
            cr!("603.4", "603.3d", "701.9b");
            let t = &mut TestGame::new(3);
            enters(t, P0, n, 0);
            t.lands(P0, "Swamp", 1);
            let s = t.named_on_battlefield("Swamp")[0];
            tap(t, s);
            for (lands, k) in [
                (["Plains", "Plains", "Plains"], 0),
                (["Plains", "Mountain", "Wastes"], 0),
                (["Plains", "Swamp", "Wastes"], 1),
                (["Swamp", "Swamp", "Plains"], 1),
            ] {
                let f = &mut fork(t);
                have_all(f, P0, lands);
                let c = f.hand(P0, n);
                f.cast(P0, c).go();
                f.answer_targets(P0, &[pl(P2)]);
                f.resolve();
                stacked(f, k, "it entered");
                if k == 1 {
                    offered(f, &[pl(P0), pl(P1), pl(P2)]);
                    let h = in_hand(f, P2, ["Forest", "Shock"]);
                    in_hand(f, P1, ["Forest", "Shock"]);
                    edicts(f, &[(P2, &h, &[h[1]])], &[]);
                    enters(f, P0, "Grizzly Bears", 0);
                }
            }
        }),
        // "Enchant creature. When this Aura enters, look at target player's hand. You may choose
        // a nonland card from it. That player discards that card."
        ("Cracked Skull", |_, n| {
            cr!("603.3d", "701.9b", "608.2d");
            let t = &mut TestGame::new(3);
            let b = t.battlefield(P1, "Grizzly Bears");
            let h = in_hand(t, P2, ["Forest", "Shock", "Dryad Arbor", "Memnite"]);
            in_hand(t, P1, ["Forest", "Shock", "Dryad Arbor", "Memnite"]);
            {
                // Another Aura enters.
                let f = &mut fork(t);
                let e = f.battlefield(P0, n);
                attach(f, e, b);
                f.settle();
                cast_n(f, P0, "Holy Strength", &[obj(b)], 0);
                f.resolve();
                stacked(f, 0, "another Aura entered");
            }
            enters_with(t, n, b, &[pl(P2)]);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            {
                let f = &mut fork(t);
                robs(f, P2, (&[h[1], h[3]], &[]), (0, 1), false, &[]);
            }
            let log = t.g.log.len();
            robs(t, P2, (&[h[1], h[3]], &[h[3]]), (0, 1), false, &[]);
            assert_eq!(looks_since(t, log), ["P0 looks at P2's hand"]);
        }),
        // "When this creature enters, sacrifice it unless you discard a noncreature card."
        ("Drekavac", |t, n| {
            cr!("118.12a", "701.21a", "701.9b");
            in_hand(t, P1, ["Forest", "Shock"]);
            in_hand(t, P0, ["Grizzly Bears", "Dryad Arbor"]);
            came(t, n);
            res(&mut fork(t), &["Drekavac@0 -> G0"]);
            let h = in_hand(t, P0, ["Forest", "Shock", "Sol Ring"]);
            res_may(&mut fork(t), false, &["Drekavac@0 -> G0"]);
            may_edicts(t, &[(P0, &h, &[h[1]])], &[]);
        }),
        // "Flying. When this creature enters, sacrifice it unless you discard two cards."
        ("Avatar of Discord", |t, n| {
            cr!("118.12a", "701.21a", "701.9b");
            in_hand(t, P1, ["Forest", "Shock"]);
            let a = t.hand(P0, "Forest");
            came(t, n);
            res(&mut fork(t), &["Avatar of Discord@0 -> G0"]);
            let h = in_hand(t, P0, ["Shock", "Memnite"]);
            res_may(&mut fork(t), false, &["Avatar of Discord@0 -> G0"]);
            may_edicts(t, &[(P0, &[a, h[0], h[1]], &[a, h[1]])], &[]);
        }),
        // "Multikicker {B}. When this creature enters, target opponent discards a card for each
        // time it was kicked."
        ("Bloodhusk Ritualist", |_, n| {
            cr!("702.33c", "702.33d", "603.3d", "701.9b");
            ruling!("Bloodhusk Ritualist", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it.");
            let t = &mut TestGame::new(3);
            let h = in_hand(t, P2, ["Forest", "Shock", "Memnite", "Swamp"]);
            in_hand(t, P1, ["Forest", "Shock", "Memnite", "Swamp"]);
            {
                let f = &mut fork(t);
                came_at(f, n, &[pl(P2)]);
                res(f, &[]);
            }
            t.lands(P0, "Swamp", 6);
            for (k, pick) in [(0, &[][..]), (1, &[h[1]]), (3, &[h[0], h[2], h[3]])] {
                let f = &mut fork(t);
                f.answer(P0, DecisionKind::OptionalCost, Answer::Number(k));
                let c = f.hand(P0, n);
                f.cast(P0, c).go();
                f.answer_targets(P0, &[pl(P2)]);
                f.resolve();
                stacked(f, 1, "it entered");
                offered(f, &[pl(P1), pl(P2)]);
                if k == 0 {
                    res(f, &[]);
                } else {
                    edicts(f, &[(P2, &h, pick)], &[]);
                }
            }
        }),
        // "Menace. When this creature enters, target opponent reveals their hand. You choose a
        // nonland card from it. That player discards that card."
        ("Grief", |_, n| {
            cr!("603.3d", "701.20a", "701.9b");
            ruling!("Grief", "If you pay the evoke cost, you can have the creature's own triggered ability resolve before the evoke triggered ability.");
            let t = &mut TestGame::new(3);
            let h = in_hand(t, P2, ["Forest", "Shock", "Dryad Arbor", "Memnite"]);
            in_hand(t, P1, ["Forest", "Shock", "Dryad Arbor", "Memnite"]);
            {
                let f = &mut fork(t);
                let g = in_hand(f, P0, [n, "Dark Ritual"]);
                f.cast(P0, g[0]).method(CastMethod::Keyword(K::Evoke)).go();
                f.answer_targets(P0, &[pl(P2)]);
                f.resolve();
                stacked(f, 2, "evoke's ability, and its own");
            }
            came_at(t, n, &[pl(P2)]);
            offered(t, &[pl(P1), pl(P2)]);
            {
                let f = &mut fork(t);
                vanish_card(f, h[1]);
                vanish_card(f, h[3]);
                res(f, &[]);
            }
            robs(t, P2, (&[h[1], h[3]], &[h[3]]), (1, 1), true, &[]);
        }),
        // "When this artifact enters, target opponent reveals their hand. You choose an artifact
        // or creature card from it. That player discards that card."
        ("Visage of Dread // Dread Osseosaur", |_, n| {
            cr!("603.3d", "701.20a", "701.9b");
            let t = &mut TestGame::new(3);
            let cards = [
                "Forest",
                "Sol Ring",
                "Grizzly Bears",
                "Dryad Arbor",
                "Intangible Virtue",
                "Jace Beleren",
            ];
            let h = in_hand(t, P2, cards);
            in_hand(t, P1, cards);
            came_at(t, n, &[pl(P2)]);
            offered(t, &[pl(P1), pl(P2)]);
            robs(&mut fork(t), P2, (&h[1..4], &[h[1]]), (1, 1), true, &[]);
            robs(t, P2, (&h[1..4], &[h[3]]), (1, 1), true, &[]);
        }),
        // "Devour 2. When this creature enters, target player discards a card for each creature
        // it devoured."
        ("Tar Fiend", |_, n| {
            cr!("702.82a", "702.82b", "603.3d", "701.9b");
            ruling!(
                "Tar Fiend",
                "You may choose not to sacrifice any creatures for the Devour ability."
            );
            let t = &mut TestGame::new(3);
            {
                let f = &mut fork(t);
                f.battlefield(P0, n);
                enters(f, P0, "Craw Wurm", 0);
            }
            let v = have_all(t, P0, ["Grizzly Bears", "Memnite", "Hill Giant"]);
            let h = in_hand(t, P2, ["Forest", "Shock", "Memnite", "Swamp"]);
            in_hand(t, P1, ["Forest", "Shock", "Memnite", "Swamp"]);
            for (k, pick) in [(0, &[][..]), (1, &[h[1]]), (3, &[h[0], h[2], h[3]])] {
                let f = &mut fork(t);
                f.answer_choose(P0, &objs(&v[..k]));
                f.answer_targets(P0, &[pl(P2)]);
                let c = f.enter(P0, n);
                stacked(f, 1, "it entered");
                assert_eq!(n1(f, c), 2 * k as u32);
                offered(f, &[pl(P0), pl(P1), pl(P2)]);
                if k == 0 {
                    res(f, &[]);
                } else {
                    // (It has left.)
                    let g = &mut fork(f);
                    vanish(g, c);
                    edicts(g, &[(P2, &h, pick)], &[]);
                    edicts(f, &[(P2, &h, pick)], &[]);
                }
            }
        }),
        // "Sonic Attack — When Klaw enters, target player reveals a number of cards from their
        // hand equal to one plus the number of creature cards in your graveyard. You choose one
        // of them. That player discards that card."
        ("Klaw, Sonic Subjugator", |_, n| {
            cr!("603.3d", "701.20a", "701.9b", "608.2h");
            let t = &mut TestGame::new(3);
            for c in ["Watchwolf", "Memnite", "Shock"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Grizzly Bears");
            t.graveyard(P2, "Grizzly Bears");
            let h = in_hand(t, P2, ["Forest", "Shock", "Memnite", "Swamp", "Opt"]);
            in_hand(t, P1, ["Forest", "Shock", "Memnite", "Swamp", "Opt"]);
            came_at(t, n, &[pl(P2)]);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            {
                // None: one card is revealed.
                let f = &mut fork(t);
                for c in f.g.player(P0).graveyard.clone() {
                    vanish_card(f, c);
                }
                let (from, events) = (f.asked().len(), f.g.turn_events.len());
                f.answer_choose(P2, &[obj(h[4])]);
                f.answer_choose(P0, &[obj(h[4])]);
                res(f, &["Opt@H2 -> G2"]);
                let v = choices_since(f, from);
                assert_eq!(v[0], (P2, (1, 1), h.to_vec()));
                assert_eq!(shown_since(f, events), [(P2, h[4])]);
            }
            let (from, events) = (t.asked().len(), t.g.turn_events.len());
            t.answer_choose(P2, &objs(&[h[0], h[1], h[4]]));
            t.answer_choose(P0, &[obj(h[1])]);
            res(t, &["Shock@H2 -> G2"]);
            let three = vec![h[0], h[1], h[4]];
            let v = [(P2, (3, 3), h.to_vec()), (P0, (1, 1), three.clone())];
            assert_eq!(choices_since(t, from), v);
            let mut seen = shown_since(t, events);
            seen.sort();
            let want: Vec<_> = three.iter().map(|c| (P2, *c)).collect();
            assert_eq!(seen, want);
        }),
        // "Flying. When this creature enters, you may discard a card. If you do, investigate
        // twice."
        ("Resonance Technician", |t, n| {
            cr!("118.12", "701.16a", "701.9b");
            in_hand(t, P1, ["Forest", "Shock"]);
            came(t, n);
            res(&mut fork(t), &[]);
            let h = in_hand(t, P0, ["Forest", "Shock"]);
            res_may(&mut fork(t), false, &[]);
            may_edicts(t, &[(P0, &h, &[h[1]])], &["2x new Clue Token@0"]);
        }),
        // "Constellation — Whenever this creature or another enchantment you control enters, each
        // opponent discards a card."
        ("Thoughtrender Lamia", |_, n| {
            cr!("101.4", "701.9b");
            ruling!("Thoughtrender Lamia", "A constellation ability triggers whenever an enchantment enters the battlefield under your control for any reason.");
            let t = &mut TestGame::new(3);
            in_hand(t, P0, ["Forest", "Shock"]);
            jump(t, P1);
            for e in [n, "Intangible Virtue", "Leafcrown Dryad"] {
                enters_n(t, e, 1);
                let f = &mut fork(t);
                let b = in_hand(f, P1, ["Forest", "Shock"]);
                let c = in_hand(f, P2, ["Forest", "Shock"]);
                edicts(f, &[(P1, &b, &[b[0]]), (P2, &c, &[c[1]])], &[]);
                t.resolve_all();
            }
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Intangible Virtue", 0);
        }),
    ]);
}

#[test]
fn a_spell_is_cast_and_a_player_discards() {
    cr!("701.9a");
    cases(&[
        // "Whenever a player casts a green or white spell, that player discards a card."
        ("Putrefaction", |_, n| {
            cr!("105.2", "701.9b");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            for p in [P0, P1] {
                in_hand(t, p, ["Forest", "Shock"]);
            }
            for s in ["Divination", "Memnite", "Dark Ritual"] {
                casts(t, P0, s, &[], 0);
            }
            casts(t, P0, "Lava Spike", &[pl(P1)], 0);
            jump(t, P2);
            let c = in_hand(t, P2, ["Forest", "Shock"]);
            for s in [
                "Grizzly Bears",
                "Savannah Lions",
                "Watchwolf",
                "Shalai and Hallar",
            ] {
                let f = &mut fork(t);
                cast_n(f, P2, s, &[], 1);
                counter_below(f);
                edicts(f, &[(P2, &c, &[c[1]])], &[]);
            }
            jump(t, P0);
            let a = t.g.player(P0).hand.clone();
            cast_n(t, P0, "Savannah Lions", &[], 1);
            counter_below(t);
            edicts(t, &[(P0, &a, &[a[1]])], &[]);
            // Each time.
            cast_n(t, P0, "Grizzly Bears", &[], 1);
        }),
        // "Whenever a player casts a spell, that player discards X cards, where X is the number
        // of cards in all graveyards with the same name as that spell."
        ("Cabal Shrine", |_, n| {
            cr!("201.2a", "608.2h", "701.9b");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            for p in [P0, P1, P2] {
                t.graveyard(p, "Memnite");
                t.graveyard(p, "Ornithopter");
            }
            t.graveyard(P1, "Divination");
            let a = in_hand(t, P0, ["Forest", "Shock", "Opt", "Swamp", "Island"]);
            let c = in_hand(t, P2, ["Forest", "Shock", "Opt", "Swamp", "Island"]);
            in_hand(t, P1, ["Forest", "Shock"]);
            {
                // None.
                let f = &mut fork(t);
                cast_n(f, P0, "Sol Ring", &[], 1);
                res1(f, &[]);
            }
            {
                // P0's own spell; one.
                let f = &mut fork(t);
                cast_n(f, P0, "Divination", &[], 1);
                let from = f.asked().len();
                f.answer_choose(P0, &[obj(a[3])]);
                res1(f, &["Swamp@H0 -> G0"]);
                assert_eq!(choices_since(f, from), [(P0, (1, 1), a.to_vec())]);
            }
            jump(t, P2);
            cast_n(t, P2, "Memnite", &[], 1);
            {
                // Countered, the spell is a card in a graveyard too.
                let f = &mut fork(t);
                counter_below(f);
                edicts(f, &[(P2, &c, &c[..4])], &[]);
            }
            let from = t.asked().len();
            t.answer_choose(P2, &objs(&c[1..4]));
            res1(t, &["Shock@H2 -> G2", "Opt@H2 -> G2", "Swamp@H2 -> G2"]);
            assert_eq!(choices_since(t, from), [(P2, (3, 3), c.to_vec())]);
            // Each time.
            cast_n(t, P2, "Shock", &[pl(P1)], 1);
        }),
        // "Whenever an opponent casts a green spell, you may pay {B}{B}. If you do, look at that
        // player's hand and choose a card from it. The player discards that card."
        ("Leshrac's Sigil", |_, n| {
            cr!("105.2", "118.12", "701.9b");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            let hand = ["Forest", "Shock", "Memnite"];
            in_hand(t, P0, hand);
            in_hand(t, P1, hand);
            let c = in_hand(t, P2, hand);
            casts(t, P0, "Grizzly Bears", &[], 0);
            jump(t, P2);
            casts(t, P2, "Savannah Lions", &[], 0);
            casts(t, P2, "Memnite", &[], 0);
            cast_n(t, P2, "Watchwolf", &[], 1);
            counter_below(t);
            // (Without {B}{B} P0 isn't asked.)
            t.lands(P0, "Wastes", 2);
            t.lands(P0, "Swamp", 1);
            res(&mut fork(t), &[]);
            t.lands(P0, "Swamp", 1);
            res_may(&mut fork(t), false, &[]);
            let (from, events) = (t.asked().len(), t.g.turn_events.len());
            let log = t.g.log.len();
            t.answer_choose(P0, &[obj(c[0])]);
            res_may(t, true, &["Forest@H2 -> G2", "2x Swamp@0 tapped"]);
            assert_eq!(looks_since(t, log), ["P0 looks at P2's hand"]);
            assert_eq!(choices_since(t, from), [(P0, (1, 1), c.to_vec())]);
            assert_eq!(shown_since(t, events), [], "P0 looks at it");
            // Each time.
            cast_n(t, P2, "Watchwolf", &[], 1);
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, each opponent discards
        // a card."
        ("Ashiok's Adept", |_, n| {
            cr!("115.9b", "101.4", "701.9b");
            ruling!(
                "Ashiok's Adept",
                "Heroic abilities will resolve before the spell that caused them to trigger."
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            in_hand(t, P0, ["Forest", "Shock"]);
            let x = in_hand(t, P1, ["Forest", "Shock"]);
            let y = in_hand(t, P2, ["Forest", "Shock"]);
            {
                let f = &mut fork(t);
                let e = f.battlefield(P0, "Leonin Scimitar");
                attach(f, e, b);
                casts(f, P0, "Giant Growth", &[obj(b)], 0);
            }
            casts(t, P0, "Giant Growth", &[obj(b)], 0);
            jump(t, P1);
            casts(t, P1, "Giant Growth", &[obj(c)], 0);
            jump(t, P0);
            let e = t.battlefield(P0, "Leonin Scimitar");
            t.battlefield(P0, "Wastes");
            act(t, P0, e, "equip", &[obj(c)]).expect("equip");
            stacked(t, 1, "an ability isn't a spell");
            t.resolve_all();
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
            counter_below(t);
            edicts(t, &[(P1, &x, &[x[0]]), (P2, &y, &[y[1]])], &[]);
            cast_n(t, P0, "Holy Strength", &[obj(c)], 1);
        }),
        // "Flying. Whenever you cast a Spirit or Arcane spell, target player reveals their hand
        // and discards all cards with that spell's mana value."
        ("Infernal Kirin", |_, n| {
            cr!("202.3", "603.3d", "701.20a", "608.2h");
            ruling!("Infernal Kirin", "If the Spirit or Arcane spell has {X} in the mana cost, then you use the value of {X} on the stack.");
            no_spiritcraft(&mut {
                let mut t = TestGame::new(2);
                t.battlefield(P0, n);
                t
            });
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            let cards = [
                // Mana values 0, 1, 2, 1, 2, 3, 1 and 4.
                "Forest",
                "Shock",
                "Grizzly Bears",
                "Leonin Scimitar",
                "Watchwolf",
                "Divination",
                "Serra Ascendant",
                "Hill Giant",
            ];
            in_hand(t, P1, cards);
            let h = in_hand(t, P2, cards);
            // {1}{W}
            t.answer_targets(P0, &[pl(P2)]);
            cast_n(t, P0, "Kami of Ancient Law", &[], 1);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            let (from, events) = (t.asked().len(), t.g.turn_events.len());
            {
                // The spell has left the stack.
                let f = &mut fork(t);
                counter_below(f);
                res(f, &["Grizzly Bears@H2 -> G2", "Watchwolf@H2 -> G2"]);
            }
            res1(t, &["Grizzly Bears@H2 -> G2", "Watchwolf@H2 -> G2"]);
            assert_eq!(choices_since(t, from), []);
            let mut seen = shown_since(t, events);
            seen.sort();
            let all: Vec<_> = h.iter().map(|c| (P2, *c)).collect();
            assert_eq!(seen, all);
            t.resolve_all();
            // {X}{W}{W}, X being 2.
            t.lands(P0, "Plains", 4);
            let s = t.hand(P0, "Shining Shoal");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.cast(P0, s).x(2).go();
            stacked(t, 2, "an Arcane spell");
            res1(t, &["Hill Giant@H1 -> G1"]);
        }),
    ]);
}

#[test]
fn it_attacks_or_blocks_or_isnt_blocked_and_a_player_discards() {
    cr!("701.9a");
    cases(&[
        // "Whenever Bebop & Rocksteady attack or block, sacrifice a permanent unless you discard
        // a card."
        ("Bebop & Rocksteady", |t, n| {
            cr!("508.3a", "509.3a", "118.12a", "701.21a", "701.9b");
            let c = t.battlefield(P0, n);
            let z = zoo(t, P0);
            in_hand(t, P1, ["Forest", "Shock"]);
            attack_n(&mut fork(t), &[z.bear], 0);
            {
                // Another multicolored legendary creature attacks, and blocks.
                let f = &mut fork(t);
                let j = f.battlefield(P0, "Jedit Ojanen");
                attack_n(&mut fork(f), &[j], 0);
                let w = f.battlefield(P1, "Craw Wurm");
                jump(f, P1);
                attack_n(f, &[w], 0);
                block_n(f, &[(j, w)], 0);
            }
            {
                // They block, once.
                let f = &mut fork(t);
                next_main(f, P1);
                empty_hand(f, P0);
                let [w, v] = have_all(f, P1, ["Hill Giant", "Craw Wurm"]);
                attack_n(f, &[w, v], 0);
                block_n(&mut fork(f), &[(z.bear, w)], 0);
                block_n(f, &[(c, w)], 1);
                let all = [c, z.bear, z.ring, z.seal, z.land, z.jace];
                edicts(f, &[(P0, &all, &[z.seal])], &[]);
            }
            attack_n(t, &[c, z.bear], 1);
            let all = [c, z.bear, z.ring, z.seal, z.land, z.jace];
            // Without a hand P0 isn't asked.
            edicts(&mut fork(t), &[(P0, &all, &[z.land])], &[]);
            let h = in_hand(t, P0, ["Forest", "Shock"]);
            edicts_who(&mut fork(t), &[(P0, false)], &[(P0, &all, &[z.ring])], &[]);
            may_edicts(t, &[(P0, &h, &[h[1]])], &[]);
        }),
        // "Whenever this creature attacks and isn't blocked, defending player discards a card."
        ("Abyssal Nightstalker", |_, n| {
            cr!("509.3g", "508.5a", "701.9b");
            ruling!(
                "Abyssal Nightstalker",
                "It will trigger even if that creature was put onto the battlefield attacking"
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P2, "Hill Giant");
            in_hand(t, P1, ["Forest", "Shock"]);
            let h = in_hand(t, P2, ["Forest", "Shock"]);
            attack_as(t, &[(c, pl(P2)), (b, pl(P1))], 0);
            {
                // It's blocked, the Bears aren't.
                let f = &mut fork(t);
                block_n(f, &[(w, c)], 0);
            }
            {
                let f = &mut fork(t);
                enters_attacking(f, n, pl(P1));
                stacked(f, 0, "it entered attacking");
                f.advance_to(P0, Step::DeclareBlockers);
                stacked(f, 2, "neither was blocked");
            }
            t.advance_to(P0, Step::DeclareBlockers);
            stacked(t, 1, "it wasn't blocked");
            edicts(t, &[(P2, &h, &[h[1]])], &[]);
            // Each time.
            another_combat(t, &[c]);
            attack_as(t, &[(c, pl(P2))], 0);
            t.advance_to(P0, Step::DeclareBlockers);
            stacked(t, 1, "another attack");
        }),
        // "Whenever this creature attacks, you may sacrifice an artifact or discard a card. If
        // you do, this creature gets +2/+0 until end of turn."
        ("Contract Hero", |t, n| {
            cr!("508.3a", "118.12", "611.2a", "701.21a", "701.9b");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            in_hand(t, P1, ["Forest", "Shock"]);
            attack_n(&mut fork(t), &[b], 0);
            attack_n(t, &[c, b], 1);
            res(&mut fork(t), &[]);
            let r = have_all(t, P0, ["Sol Ring", "Memnite"]);
            let h = in_hand(t, P0, ["Forest", "Shock"]);
            res_may(&mut fork(t), false, &[]);
            let pays = |t: &mut TestGame, i: usize, among: &[ObjectId], what: ObjectId| {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                t.answer_choose(P0, &[obj(what)]);
                let from = t.asked().len();
                let card = t.obj_now(what).chars.name.clone();
                let at = if i == 0 { "0" } else { "H0" };
                let paid = format!("{card}@{at} -> G0");
                let s = res_may(t, true, &[&paid, "Contract Hero@0 4/3"]);
                let mut want = among.to_vec();
                want.sort();
                assert_eq!(choices_since(t, from), [(P0, (1, 1), want)]);
                s
            };
            pays(&mut fork(t), 1, &h, h[1]);
            {
                // Only a card to discard, and it's the last one.
                let f = &mut fork(t);
                for id in r {
                    vanish(f, id);
                }
                vanish_card(f, h[1]);
                res_may(f, true, &["Forest@H0 -> G0", "Contract Hero@0 4/3"]);
            }
            let s = pays(t, 0, &r, r[1]);
            s.fades(t, &[]);
        }),
        // "Whenever this creature becomes blocked, defending player discards a card at random."
        ("Corrupt Official", |_, n| {
            cr!("509.3c", "508.5a", "701.9b");
            ruling!(
                "Corrupt Official",
                "It triggers only once even if blocked by more than one creature."
            );
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let [x, y] = have_all(t, P2, ["Grizzly Bears", "Memnite"]);
            attack_as(t, &[(c, pl(P2)), (b, pl(P2))], 0);
            block_n(&mut fork(t), &[(x, b)], 0);
            block_n(t, &[(x, c), (y, c)], 1);
            in_hand(t, P0, ["Shock", "Shock"]);
            in_hand(t, P1, ["Shock", "Shock"]);
            at_random(t, P2, 1, &[], &[]);
            // Each time.
            jump(t, P0);
            untap(t, c);
            attack_as(t, &[(c, pl(P2))], 0);
            block_n(t, &[(y, c)], 1);
        }),
    ]);
}

#[test]
fn it_becomes_a_target_or_untapped_and_a_player_discards() {
    cr!("701.9a", "701.9b");
    cases(&[
        // "Flying. Whenever this creature becomes the target of a spell or ability, sacrifice it
        // unless you discard a land card."
        ("Cursed Monstrosity", |t, n| {
            cr!("601.2c", "118.12a", "701.21a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            in_hand(t, P1, ["Forest", "Dryad Arbor"]);
            casts(t, P0, "Giant Growth", &[obj(b)], 0);
            // An ability, and any player's spell.
            {
                let f = &mut fork(t);
                let e = f.battlefield(P0, "Leonin Scimitar");
                f.battlefield(P0, "Wastes");
                act(f, P0, e, "equip", &[obj(c)]).expect("equip");
                stacked(f, 2, "an ability");
            }
            {
                let f = &mut fork(t);
                cast_n(f, P1, "Giant Growth", &[obj(c)], 1);
                counter_below(f);
                res(f, &["Cursed Monstrosity@0 -> G0"]);
            }
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
            counter_below(t);
            in_hand(t, P0, ["Shock", "Memnite"]);
            res(&mut fork(t), &["Cursed Monstrosity@0 -> G0"]);
            let h = in_hand(t, P0, ["Forest", "Dryad Arbor"]);
            res_may(&mut fork(t), false, &["Cursed Monstrosity@0 -> G0"]);
            may_edicts(t, &[(P0, &h, &[h[1]])], &[]);
            // Each time.
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
        }),
        // "Inspired — Whenever this creature becomes untapped, each opponent discards a card,
        // then each opponent mills a card."
        ("Siren of the Silent Song", |_, n| {
            cr!("603.2e", "701.17a", "101.4");
            ruling!(
                "Siren of the Silent Song",
                "Inspired abilities don’t trigger when the creature enters the battlefield."
            );
            ruling!("Siren of the Silent Song", "Inspired abilities trigger no matter how the creature becomes untapped: by the turn-based action at the beginning of the untap step or by a spell or ability.");
            ruling!("Siren of the Silent Song", "If an inspired ability triggers during your untap step, the ability will be put on the stack at the beginning of your upkeep.");
            let t = &mut TestGame::new(3);
            let c = enters(t, P0, n, 0);
            let b = t.battlefield(P0, "Watchwolf");
            in_hand(t, P0, ["Forest", "Shock"]);
            {
                let f = &mut fork(t);
                tap(f, c);
                trigger_at(f, P0, Step::Upkeep, 1);
            }
            jump(t, P1);
            tap(t, b);
            t.g.untap(b);
            stacked(t, 0, "another creature became untapped");
            t.g.untap(c);
            stacked(t, 0, "it was untapped");
            taps_n(t, c, 0);
            t.g.untap(c);
            stacked(t, 1, "it became untapped");
            let x = in_hand(t, P1, ["Forest", "Shock"]);
            let y = in_hand(t, P2, ["Forest", "Shock"]);
            for p in [P0, P1, P2] {
                stack_library(t, p, &["Opt", "Swamp"]);
            }
            edicts(
                t,
                &[(P1, &x, &[x[0]]), (P2, &y, &[y[1]])],
                &["Opt@L1 -> G1", "Opt@L2 -> G2"],
            );
            // The discarded cards came first.
            for (p, d) in [(P1, "Forest"), (P2, "Shock")] {
                let g = t.g.player(p).graveyard.clone();
                assert_eq!(names(t, &objs(&g[..1])), [d]);
            }
            // Each time.
            taps_n(t, c, 0);
            t.g.untap(c);
            stacked(t, 1, "it became untapped again");
        }),
    ]);
}
