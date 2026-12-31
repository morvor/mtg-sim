//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger at the beginning
//! of a step or phase and make players gain or lose life, each alone keeping a round-trip
//! card from being verified. Each case checks in whose turns the ability triggers, both
//! sides of its condition, and every player's life total.

use super::vg6c_common::*;

#[test]
fn at_the_beginning_of_combat() {
    cr!("603.2b", "603.4", "611.2c", "514.2");
    cases(&[
        // "At the beginning of each combat, if you have at least 10 life more than your
        // starting life total, creatures you control get +2/+2 and gain vigilance until end
        // of turn."
        ("Doctor Strange, Surgeon", |t, n| {
            cr!("103.4");
            let c = lent(t, n);
            let b = board(t);
            // Strange itself, a creature of P1's that P0 controls, and a token.
            let bear = lent(t, "Grizzly Bears");
            let token = soldiers(t, P0)[0];
            set_life(t, P0, 29);
            set_life(t, P1, 40);
            combat_n(t, P0, 0);
            // An opponent's combat too, at exactly 10 more.
            set_life(t, P0, 30);
            set_life(t, P1, 20);
            trigger_at(t, P1, COMBAT, 1);
            resolves_lost(t, c);
            is(t, b.mine, (4, 4), &[K::Vigilance]);
            is(t, bear, (4, 4), &[K::Vigilance]);
            is(t, token, (3, 3), &[K::Vigilance]);
            is(t, b.theirs, (3, 3), &[]);
            is(t, c, (2, 5), &[K::Lifelink]);
            assert!(!t.obj_now(b.ring).has_keyword(K::Vigilance));
            let late = t.battlefield(P0, "Hill Giant");
            t.g.recompute();
            is(t, late, (3, 3), &[]);
            wears_off(t, b.mine, (4, 4), (2, 2), &[K::Vigilance]);
            // Yours, at more than 10 more.
            set_life(t, P0, 37);
            combat_n(t, P0, 1);
            is(t, b.theirs, (3, 3), &[]);
            is(t, c, (4, 7), &[K::Lifelink, K::Vigilance]);
            // The turn's other combat too.
            let turn = t.g.turn.number;
            t.advance_to(P0, Step::PostcombatMain);
            cast_resolve(t, P0, "Relentless Assault", &[]);
            combat_n(t, P0, 1);
            assert_eq!(t.g.turn.number, turn);
            is(t, c, (6, 9), &[K::Lifelink, K::Vigilance]);
            wears_off(t, b.mine, (6, 6), (2, 2), &[K::Vigilance]);
            // It triggers, but the condition is false as it would resolve.
            trigger_at(t, P0, COMBAT, 1);
            set_life(t, P0, 29);
            t.resolve_all();
            is(t, b.mine, (2, 2), &[]);
            unasked(t);
            // A starting life total of 40.
            for (life, n1) in [(49, 0), (50, 1)] {
                let config = GameConfig {
                    starting_life: 40,
                    ..Default::default()
                };
                let mut t = TestGame::with_config(2, config);
                t.battlefield(P0, n);
                set_life(&mut t, P0, life);
                trigger_at(&mut t, P0, COMBAT, n1);
            }
        }),
    ]);
}

#[test]
fn at_the_beginning_of_an_upkeep_that_player() {
    cr!("503.1a", "119.3");
    cases(&[
        // "At the beginning of each opponent's upkeep, that player loses X life, where X is
        // the number of cards in that player's hand minus the number of cards in your hand."
        ("Dark Suspicions", |_, n| {
            cr!("107.1b", "608.2h");
            let mut t = three();
            let c = lent(&mut t, n);
            hand_of(&mut t, P0, 2);
            hand_of(&mut t, P1, 0);
            // Fewer cards than you: they don't gain life.
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 20, 20]);
            hand_of(&mut t, P1, 1);
            hand_of(&mut t, P2, 6);
            trigger_at(&mut t, P2, Step::Upkeep, 1);
            // Counted as it resolves. P1, whose card it is, has a card.
            hand_of(&mut t, P2, 5);
            hand_of(&mut t, P1, 1);
            resolves_lost(&mut t, c);
            life_is(&t, &[20, 20, 17]);
            step_n(&mut t, P0, Step::Upkeep, 0);
            unasked(&t);
        }),
        // "At the beginning of each player's upkeep, if that player controls a Plains, they
        // gain 1 life."
        ("Spiritual Sanctuary", |_, n| {
            cr!("603.4", "119.3");
            let mut t = three();
            t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            let sav = t.battlefield(P1, "Savannah");
            t.battlefield(P2, "Forest");
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 21, 20]);
            step_n(&mut t, P2, Step::Upkeep, 0);
            step_n(&mut t, P0, Step::Upkeep, 0);
            t.lands(P0, "Plains", 2);
            next_main(&mut t, P2);
            step_n(&mut t, P0, Step::Upkeep, 1);
            life_is(&t, &[21, 22, 20]);
            // The Plains is gone as it would resolve.
            trigger_at(&mut t, P1, Step::Upkeep, 1);
            moves(&mut t, sav, Zone::Exile);
            life_is(&t, &[21, 22, 20]);
            unasked(&t);
        }),
        // "At the beginning of each player's upkeep, that player loses 1 life."
        ("Forsaken Wastes", |_, n| {
            let mut t = three();
            t.battlefield(P0, n);
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 19, 20]);
            step_n(&mut t, P2, Step::Upkeep, 1);
            life_is(&t, &[20, 19, 19]);
            step_n(&mut t, P0, Step::Upkeep, 1);
            life_is(&t, &[19, 19, 19]);
            unasked(&t);
        }),
        // "At the beginning of each player's upkeep, that player may sacrifice a creature of
        // their choice. If that player doesn't, they lose 5 life and you sacrifice this
        // enchantment."
        ("Pillar Tombs of Aku", |_, n| {
            cr!("118.12", "701.21a");
            let game = |bears: &[PlayerId]| {
                let mut t = three();
                let e = lent(&mut t, n);
                t.battlefield(P1, "Sol Ring");
                for p in bears {
                    t.battlefield(*p, "Grizzly Bears");
                }
                (t, e)
            };
            // They sacrifice one of their creatures.
            let (mut t, e) = game(&[P0, P1, P1, P2]);
            let giant = t.battlefield(P1, "Hill Giant");
            // One of them is P0's card, two are tokens.
            let lion = t.battlefield(P0, "Savannah Lions");
            give(&mut t, lion, P1);
            let tokens = soldiers(&mut t, P1);
            let theirs = [
                t.named_on_battlefield("Grizzly Bears")[1],
                t.named_on_battlefield("Grizzly Bears")[2],
                giant,
                lion,
                tokens[0],
                tokens[1],
            ];
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[obj(giant)]);
            step_n(&mut t, P1, Step::Upkeep, 1);
            only_may(&t, P1, 1);
            assert!(exactly(&last_offered(&t), &theirs.map(obj)), "a creature");
            assert_eq!(choice_bounds(&t), (1, 1));
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
            life_is(&t, &[20, 20, 20]);
            assert!(t.on_battlefield(e));
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 4);
            // The next player declines.
            t.answer_yes(P2, false);
            step_n(&mut t, P2, Step::Upkeep, 1);
            life_is(&t, &[20, 20, 15]);
            assert_eq!(t.zone(e), Zone::Graveyard(P1), "you sacrifice it");
            assert_eq!([P0, P1, P2].map(|p| asked_yes(&t, p)), [0, 1, 1]);
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 4);
            // A player without a creature can't sacrifice one.
            let (mut t, e) = game(&[P0]);
            t.answer_yes(P1, true);
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 15, 20]);
            assert!(!t.on_battlefield(e) && t.g.permanents().count() == 2);
            // In your own upkeep, you.
            for yes in [false, true] {
                let (mut t, e) = game(&[P0, P1, P2]);
                for p in [P1, P2] {
                    t.answer_yes(p, true);
                }
                t.answer_yes(P0, yes);
                next_main(&mut t, P2);
                life_is(&t, &[20, 20, 20]);
                step_n(&mut t, P0, Step::Upkeep, 1);
                life_is(&t, &[if yes { 20 } else { 15 }, 20, 20]);
                assert_eq!(t.on_battlefield(e), yes);
                assert_eq!(t.graveyard_size(P0), usize::from(yes));
            }
            // P1 has it back: you can't sacrifice it.
            let (mut t, e) = game(&[P1]);
            t.answer_yes(P1, false);
            step_lost(&mut t, e, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 15, 20]);
            assert!(t.on_battlefield(e));
        }),
        // "At the beginning of the upkeep of enchanted enchantment's controller, that player
        // loses 2 life unless they pay {2}."
        ("Power Taint", |_, n| {
            cr!("118.12a", "303.4a");
            let mut t = three();
            // P2's enchantment, controlled by P1.
            let host = t.battlefield(P2, "Intangible Virtue");
            give(&mut t, host, P1);
            t.battlefield(P2, "Intangible Virtue");
            let aura = t.battlefield(P0, n);
            attach(&mut t, aura, host);
            for p in [P0, P1, P2] {
                t.lands(p, "Wastes", 2);
            }
            t.answer_yes(P1, true);
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 20, 20]);
            let paid = |t: &TestGame| [P0, P1, P2].map(|p| tapped_named(t, p, "Wastes"));
            assert_eq!(paid(&t), [0, 2, 0], "they pay {{2}}");
            step_n(&mut t, P2, Step::Upkeep, 0);
            step_n(&mut t, P0, Step::Upkeep, 0);
            t.answer_yes(P1, false);
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 18, 20]);
            assert_eq!(paid(&t), [0, 0, 0]);
            only_may(&t, P1, 2);
            // {1} isn't enough.
            next_main(&mut t, P0);
            let w = t.named_on_battlefield("Wastes");
            let w = w.into_iter().find(|w| whose(&t, *w) == P1).unwrap();
            vanish(&mut t, w);
            t.answer_yes(P1, true);
            step_n(&mut t, P1, Step::Upkeep, 1);
            life_is(&t, &[20, 16, 20]);
            assert_eq!(paid(&t), [0, 0, 0]);
            // On your own enchantment: you.
            let host = t.battlefield(P0, "Intangible Virtue");
            attach(&mut t, aura, host);
            t.answer_yes(P0, false);
            step_n(&mut t, P0, Step::Upkeep, 1);
            life_is(&t, &[18, 16, 20]);
            step_n(&mut t, P1, Step::Upkeep, 0);
        }),
    ]);
}

#[test]
fn at_the_beginning_of_your_upkeep() {
    cr!("503.1a", "119.3");
    cases(&[
        // Strangling Grasp: "Enchant creature or planeswalker an opponent controls. At the
        // beginning of your upkeep, enchanted permanent's controller sacrifices a nonland
        // permanent of their choice, then that player loses 1 life."
        ("Vengeful Strangler // Strangling Grasp", |_, n| {
            cr!("701.21a", "608.2c", "608.2d");
            let mut t = three();
            // P2's creature, controlled by P1.
            let host = t.battlefield(P2, "Hill Giant");
            give(&mut t, host, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            let soldier = soldiers(&mut t, P1);
            vanish(&mut t, soldier[1]);
            t.battlefield(P1, "Forest");
            t.battlefield(P1, "Dryad Arbor");
            t.battlefield(P0, "Memnite");
            t.battlefield(P2, "Memnite");
            // The Aura is P1's card.
            let aura = back_face(&mut t, P1, n);
            give(&mut t, aura, P0);
            attach(&mut t, aura, host);
            t.answer_choose(P1, &[obj(ring)]);
            step_n(&mut t, P1, Step::Upkeep, 0);
            step_n(&mut t, P2, Step::Upkeep, 0);
            tap(&mut t, ring);
            step_n(&mut t, P0, Step::Upkeep, 1);
            assert!(exactly(
                &last_offered(&t),
                &[host, ring, soldier[0]].map(obj)
            ));
            assert_eq!(choice_bounds(&t), (1, 1));
            assert_eq!(t.zone(ring), Zone::Graveyard(P1));
            life_is(&t, &[20, 19, 20]);
            assert_eq!(count_named(&t, P1, "Forest"), 1);
            assert!(t.on_battlefield(host) && t.on_battlefield(aura));
            // The enchanted creature itself is all that's left.
            vanish(&mut t, soldier[0]);
            step_n(&mut t, P1, Step::Upkeep, 0);
            step_n(&mut t, P0, Step::Upkeep, 1);
            assert_eq!(t.zone(host), Zone::Graveyard(P2));
            life_is(&t, &[20, 18, 20]);
            assert_eq!(t.named_on_battlefield("Memnite").len(), 2);
            assert_eq!(count_named(&t, P1, "Forest"), 1, "not a land");
            assert_eq!(count_named(&t, P1, "Dryad Arbor"), 1, "nor this one");
            unasked(&t);
        }),
        // "At the beginning of your upkeep, if you have seven or more cards in hand, you gain
        // 4 life."
        ("Ivory Crane Netsuke", |t, n| {
            cr!("603.4");
            let c = lent(t, n);
            hand_of(t, P0, 7);
            hand_of(t, P1, 7);
            step_n(t, P1, Step::Upkeep, 0);
            hand_of(t, P1, 2);
            step_lost(t, c, P0, Step::Upkeep, 1);
            life_is(t, &[24, 20]);
            next_main(t, P1);
            hand_of(t, P0, 6);
            step_n(t, P0, Step::Upkeep, 0);
            next_main(t, P1);
            hand_of(t, P0, 8);
            trigger_at(t, P0, Step::Upkeep, 1);
            hand_of(t, P0, 6);
            t.resolve_all();
            life_is(t, &[24, 20]);
            unasked(t);
        }),
        // "At the beginning of your upkeep, you gain 1 life for each card in your hand."
        ("Venser's Journal", |t, n| {
            cr!("608.2h");
            let c = lent(t, n);
            hand_of(t, P0, 3);
            hand_of(t, P1, 5);
            step_n(t, P1, Step::Upkeep, 0);
            trigger_at(t, P0, Step::Upkeep, 1);
            hand_of(t, P0, 4);
            t.resolve_all();
            life_is(t, &[24, 20]);
            next_main(t, P1);
            hand_of(t, P0, 2);
            step_lost(t, c, P0, Step::Upkeep, 1);
            life_is(t, &[26, 20]);
            unasked(t);
        }),
        // "At the beginning of your upkeep, you lose 2 life if you don't control an Ogre."
        ("Scourge of Numai", |t, n| {
            cr!("608.2c");
            let c = lent(t, n);
            t.battlefield(P1, "Gray Ogre");
            step_n(t, P1, Step::Upkeep, 0);
            step_lost(t, c, P0, Step::Upkeep, 1);
            life_is(t, &[18, 20]);
            // The "if" comes last: it triggers whatever you control, and only looks as it
            // resolves.
            next_main(t, P1);
            let ogre = lent(t, "Gray Ogre");
            step_n(t, P0, Step::Upkeep, 1);
            life_is(t, &[18, 20]);
            next_main(t, P1);
            trigger_at(t, P0, Step::Upkeep, 1);
            moves(t, ogre, Zone::Exile);
            life_is(t, &[16, 20]);
            // A token.
            next_main(t, P1);
            token_enters(t, P0, "Gray Ogre", 0);
            step_n(t, P0, Step::Upkeep, 1);
            life_is(t, &[16, 20]);
            unasked(t);
        }),
    ]);
}

#[test]
fn at_the_beginning_of_a_main_phase() {
    cr!("119.3");
    cases(&[
        // "At the beginning of your first main phase, you may blight 2. If you don't, you lose
        // 3 life. (To blight 2, put two -1/-1 counters on a creature you control.)"
        ("Gutsplitter Gang", |t, n| {
            cr!("505.1", "118.12", "701.68a");
            ruling!(
                "Gutsplitter Gang",
                "All of the -1/-1 counters must be put on a single creature"
            );
            ruling!(
                "Gutsplitter Gang",
                "you can choose to put the counters on a 1/1 creature you control"
            );
            ruling!("Gutsplitter Gang", "you can't choose to blight");
            let gang = lent(t, n);
            let b = board(t);
            let small = t.battlefield(P0, "Memnite");
            step_n(t, P0, Step::PostcombatMain, 0);
            step_n(t, P1, Step::PrecombatMain, 0);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(small)]);
            step_n(t, P0, Step::PrecombatMain, 1);
            only_may(t, P0, 1);
            assert!(exactly(&last_offered(t), &[gang, b.mine, small].map(obj)));
            assert_eq!(choice_bounds(t), (1, 1));
            assert_eq!(t.zone(small), Zone::Graveyard(P0));
            life_is(t, &[20, 20]);
            step_n(t, P1, Step::PrecombatMain, 0);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(gang)]);
            step_n(t, P0, Step::PrecombatMain, 1);
            assert_eq!(t.counters(gang, "-1/-1"), 2);
            assert_eq!(pts(t, [gang, b.mine, b.theirs]), [(4, 4), (2, 2), (3, 3)]);
            life_is(t, &[20, 20]);
            step_n(t, P1, Step::PrecombatMain, 0);
            t.answer_yes(P0, false);
            step_lost(t, gang, P0, Step::PrecombatMain, 1);
            life_is(t, &[17, 20]);
            assert_eq!(pts(t, [gang, b.mine, b.theirs]), [(4, 4), (2, 2), (3, 3)]);
            // P1 has it back: the counters go on another creature of P0's.
            step_n(t, P1, Step::PrecombatMain, 0);
            t.answer_yes(P0, true);
            step_lost(t, gang, P0, Step::PrecombatMain, 1);
            assert_eq!(t.zone(b.mine), Zone::Graveyard(P0));
            assert_eq!(pts(t, [gang, b.theirs]), [(4, 4), (3, 3)]);
            life_is(t, &[17, 20]);
            // Without a creature, you can't.
            step_n(t, P1, Step::PrecombatMain, 0);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            vanish(t, gang);
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(t, &[14, 20]);
            only_may(t, P0, 4);
        }),
        // "Survival — At the beginning of your second main phase, if this creature is tapped,
        // you gain 2 life."
        ("Cautious Survivor", |t, n| {
            cr!("603.4", "608.2h");
            ruling!(
                "Cautious Survivor",
                "isn't tapped when your second main phase begins, the ability won't trigger at all"
            );
            ruling!("Cautious Survivor", "that creature is untapped when the ability begins to resolve, that ability won't do anything");
            ruling!(
                "Cautious Survivor",
                "use its tapped or untapped status as it last existed on the battlefield"
            );
            let c = lent(t, n);
            let main2 = Step::PostcombatMain;
            t.battlefield(P0, "Grizzly Bears");
            step_n(t, P0, main2, 0);
            tap(t, c);
            step_n(t, P1, main2, 0);
            next_main(t, P0);
            tap(t, c);
            step_lost(t, c, P0, main2, 1);
            life_is(t, &[22, 20]);
            next_main(t, P0);
            tap(t, c);
            trigger_at(t, P0, main2, 1);
            untap(t, c);
            t.resolve_all();
            life_is(t, &[22, 20]);
            next_main(t, P0);
            tap(t, c);
            trigger_at(t, P0, main2, 1);
            moves(t, c, Zone::Exile);
            life_is(t, &[24, 20]);
            unasked(t);
        }),
    ]);
}

#[test]
fn at_the_beginning_of_your_end_step() {
    cr!("603.2b", "119.3");
    cases(&[
        // "At the beginning of your end step, choose one — • Feed — Target opponent loses life
        // equal to the amount of life they lost this turn. • Friends — You gain life equal to
        // the amount of life you gained this turn."
        ("Astarion, the Decadent", |_, n| {
            cr!("603.3c", "700.2b", "608.2i");
            for m in [0, 1] {
                let mut t = three();
                let c = lent(&mut t, n);
                t.g.lose_life(P1, 2);
                t.g.lose_life(P1, 1);
                t.g.gain_life(P1, 9);
                t.g.lose_life(P2, 5);
                t.g.lose_life(P0, 7);
                t.g.gain_life(P0, 3);
                t.g.gain_life(P0, 1);
                life_is(&t, &[17, 26, 15]);
                mode(&mut t, m);
                aim_at(&mut t, P1);
                step_lost(&mut t, c, P0, Step::End, 1);
                one_of_two(&t);
                if m == 0 {
                    only_players(&t, &[P1, P2]);
                    life_is(&t, &[17, 23, 15]);
                } else {
                    assert_eq!(aimed(&t), 0);
                    life_is(&t, &[21, 26, 15]);
                }
                t.clear_answers();
                // Only your end step, and what happened in earlier turns doesn't count.
                let before = lives(&t);
                step_n(&mut t, P1, Step::End, 0);
                step_n(&mut t, P2, Step::End, 0);
                mode(&mut t, m);
                aim_at(&mut t, P1);
                step_n(&mut t, P0, Step::End, 1);
                assert_eq!(lives(&t), before);
                unasked(&t);
            }
        }),
        // "At the beginning of your end step, each opponent loses 1 life and you gain 1 life."
        ("Dogged Pursuit", |_, n| {
            let mut t = three();
            let c = lent(&mut t, n);
            step_n(&mut t, P0, Step::End, 1);
            life_is(&t, &[21, 19, 19]);
            step_n(&mut t, P1, Step::End, 0);
            step_n(&mut t, P2, Step::End, 0);
            step_lost(&mut t, c, P0, Step::End, 1);
            life_is(&t, &[22, 18, 18]);
            unasked(&t);
        }),
        // "At the beginning of your end step, each opponent loses life equal to the number of
        // tapped Cats and/or Zombies you control."
        ("Olag and Miau, New Friends", |_, n| {
            cr!("608.2h");
            let mut t = three();
            // A Cat and a Zombie of P1's, a token of each, and a Zombie Cat, counted once.
            let mut tapped = vec![
                lent(&mut t, "Prowling Caracal"),
                lent(&mut t, "Warpath Ghoul"),
                token_enters(&mut t, P0, "Warpath Ghoul", 0),
                token_enters(&mut t, P0, "Savannah Lions", 0),
            ];
            let olag = lent(&mut t, n);
            tapped.extend((0..3).map(|_| t.battlefield(P0, "Grizzly Bears")));
            for c in &tapped {
                tap(&mut t, *c);
            }
            tap(&mut t, olag);
            t.battlefield(P0, "Savannah Lions");
            t.battlefield(P0, "Warpath Ghoul");
            for c in ["Savannah Lions", "Warpath Ghoul"] {
                let c = t.battlefield(P1, c);
                tap(&mut t, c);
            }
            step_n(&mut t, P0, Step::End, 1);
            life_is(&t, &[20, 15, 15]);
            step_n(&mut t, P1, Step::End, 0);
            // Without Olag and Miau, which P1 has back.
            next_main(&mut t, P0);
            tap(&mut t, olag);
            for c in &tapped[1..] {
                tap(&mut t, *c);
            }
            step_lost(&mut t, olag, P0, Step::End, 1);
            life_is(&t, &[20, 12, 12]);
            unasked(&t);
        }),
        // "Toxic Spores — At the beginning of your end step, if a permanent you controlled left
        // the battlefield this turn, each opponent loses 3 life."
        ("Vrock", |_, n| {
            cr!("603.4");
            let mut t = three();
            let c0 = lent(&mut t, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P1, "Forest");
            give(&mut t, mine, P0);
            moves(&mut t, theirs, Zone::Exile);
            let c = t.hand(P0, "Memnite");
            moves(&mut t, c, Zone::Exile);
            step_n(&mut t, P0, Step::End, 0);
            step_n(&mut t, P1, Step::End, 0);
            next_main(&mut t, P0);
            // Any permanent, any zone, whoever owns it.
            moves(&mut t, mine, Zone::Hand(P1));
            step_n(&mut t, P0, Step::End, 1);
            life_is(&t, &[20, 17, 17]);
            let x = t.battlefield(P0, "Memnite");
            next_main(&mut t, P1);
            moves(&mut t, x, Zone::Exile);
            step_n(&mut t, P1, Step::End, 0);
            step_n(&mut t, P0, Step::End, 0);
            // A token; and P1 has Vrock back as the ability resolves.
            next_main(&mut t, P0);
            let token = soldiers(&mut t, P0)[0];
            moves(&mut t, token, Zone::Exile);
            step_lost(&mut t, c0, P0, Step::End, 1);
            life_is(&t, &[20, 14, 14]);
            unasked(&t);
        }),
        // "At the beginning of your end step, if you control a creature with power 5 or
        // greater, you may gain 2 life."
        ("Sunseed Nurturer", |t, n| {
            cr!("603.4", "603.5");
            ruling!("Sunseed Nurturer", "won’t trigger at all unless you control a creature with power 5 or greater as your end step begins");
            ruling!(
                "Sunseed Nurturer",
                "It doesn’t have to be the same creature"
            );
            ruling!(
                "Sunseed Nurturer",
                "will trigger a maximum of once per turn"
            );
            let c = lent(t, n);
            t.battlefield(P0, "Leatherback Baloth");
            t.battlefield(P0, "Colossal Plow");
            t.battlefield(P1, "Spined Wurm");
            step_n(t, P0, Step::End, 0);
            let w = lent(t, "Spined Wurm");
            let w2 = t.battlefield(P0, "Craw Wurm");
            step_n(t, P1, Step::End, 0);
            t.answer_yes(P0, true);
            step_lost(t, c, P0, Step::End, 1);
            life_is(t, &[22, 20]);
            next_main(t, P0);
            t.answer_yes(P0, false);
            step_n(t, P0, Step::End, 1);
            life_is(t, &[22, 20]);
            next_main(t, P0);
            vanish(t, w2);
            trigger_at(t, P0, Step::End, 1);
            vanish(t, w);
            t.battlefield(P0, "Craw Wurm");
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(t, &[24, 20]);
            next_main(t, P0);
            trigger_at(t, P0, Step::End, 1);
            let w = t.named_on_battlefield("Craw Wurm")[0];
            vanish(t, w);
            t.answer_yes(P0, true);
            t.resolve_all();
            life_is(t, &[24, 20]);
            only_may(t, P0, 3);
            // The creature is a token.
            next_main(t, P0);
            let token = token_enters(t, P0, "Craw Wurm", 0);
            t.answer_yes(P0, true);
            step_n(t, P0, Step::End, 1);
            life_is(t, &[26, 20]);
            // It's the Nurturer itself.
            vanish(t, token);
            next_main(t, P0);
            step_n(t, P0, Step::End, 0);
            t.g.add_counters(obj(c), "+1/+1", 4, None);
            t.answer_yes(P0, true);
            next_main(t, P0);
            step_n(t, P0, Step::End, 1);
            life_is(t, &[28, 20]);
        }),
        // "At the beginning of your end step, if you control no untapped lands, you gain 2
        // life."
        ("Well of Life", |t, n| {
            cr!("603.4");
            let c = lent(t, n);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Forest");
            // No lands at all.
            step_lost(t, c, P0, Step::End, 1);
            life_is(t, &[22, 20]);
            step_n(t, P1, Step::End, 0);
            next_main(t, P0);
            let f = [t.battlefield(P0, "Forest"), t.battlefield(P0, "Forest")];
            tap(t, f[0]);
            step_n(t, P0, Step::End, 0);
            next_main(t, P0);
            tap(t, f[0]);
            tap(t, f[1]);
            step_n(t, P0, Step::End, 1);
            life_is(t, &[24, 20]);
            next_main(t, P0);
            tap(t, f[0]);
            tap(t, f[1]);
            trigger_at(t, P0, Step::End, 1);
            untap(t, f[0]);
            t.resolve_all();
            life_is(t, &[24, 20]);
            // An untapped land that's P1's card, or a token.
            for i in [0, 1] {
                next_main(t, P0);
                let land = [
                    |t: &mut TestGame| lent(t, "Plains"),
                    |t: &mut TestGame| token_enters(t, P0, "Dryad Arbor", 0),
                ][i](t);
                for l in t.g.battlefield.clone() {
                    if l != land {
                        tap(t, l);
                    }
                }
                step_n(t, P0, Step::End, 0);
                vanish(t, land);
            }
            unasked(t);
        }),
        // "At the beginning of your end step, if this creature is untapped, you lose 3 life."
        ("Nim Abomination", |t, n| {
            cr!("603.4", "608.2h");
            let c = lent(t, n);
            t.battlefield(P0, "Grizzly Bears");
            step_lost(t, c, P0, Step::End, 1);
            life_is(t, &[17, 20]);
            step_n(t, P1, Step::End, 0);
            next_main(t, P0);
            tap(t, c);
            step_n(t, P0, Step::End, 0);
            next_main(t, P0);
            trigger_at(t, P0, Step::End, 1);
            tap(t, c);
            t.resolve_all();
            life_is(t, &[17, 20]);
            // As it last existed on the battlefield.
            next_main(t, P0);
            trigger_at(t, P0, Step::End, 1);
            moves(t, c, Zone::Exile);
            life_is(t, &[14, 20]);
            unasked(t);
        }),
        // "At the beginning of your end step, you lose 2 life for each card in your hand."
        ("Demonic Lore", |t, n| {
            cr!("608.2h");
            let c = lent(t, n);
            hand_of(t, P0, 3);
            hand_of(t, P1, 1);
            step_n(t, P0, Step::End, 1);
            life_is(t, &[14, 20]);
            step_n(t, P1, Step::End, 0);
            next_main(t, P0);
            hand_of(t, P0, 2);
            step_lost(t, c, P0, Step::End, 1);
            life_is(t, &[10, 20]);
            unasked(t);
        }),
    ]);
}
