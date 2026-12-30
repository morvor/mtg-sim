//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger at the beginning
//! of a step or phase, as a Saga reaches a chapter, as a door is unlocked, or as this permanent
//! enters, dies or exploits a creature, and that draw cards; each alone keeping a round-trip
//! card from being verified.

use super::structure_activated_2::shuffled;
use super::vg6b_common::*;

#[test]
fn an_end_step_begins() {
    cr!("603.2", "513.1", "121.1");
    cases(&[
        // "At the beginning of each end step, if three or more cards were put into your graveyard
        // from anywhere other than the battlefield this turn, draw a card."
        ("Dimir Strandcatcher", |t, n| {
            cr!("603.4", "608.2i");
            t.battlefield(P0, n);
            let cards = |t: &mut TestGame, p| {
                let hand = t.hand(p, "Forest");
                [t.library_top(p, "Shock"), hand, t.exile(p, "Memnite")]
            };
            let [a, b, c] = cards(t, P0);
            goes(t, a, GY, 0);
            goes(t, b, GY, 0);
            quiet(t, P0, Step::End);
            // A third; a fourth.
            jump(t, P0);
            goes(t, c, GY, 0);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO]);
            jump(t, P0);
            let x = t.hand(P0, "Forest");
            goes(t, x, GY, 0);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO], "four");
            // The next turn, an opponent's: a resolved spell and a card from the command zone;
            // other cards go elsewhere, one comes from the battlefield, and an opponent's spell
            // resolves.
            quiet(t, P1, Step::End);
            with_flash_in_their_turn(t);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            let x = t.command(P0, "Memnite");
            goes(t, x, GY, 0);
            for (x, z) in cards(t, P0).into_iter().zip([Zone::Exile, LIB, HAND]) {
                goes(t, x, z, 0);
            }
            let x = t.command(P0, "Memnite");
            goes(t, x, HAND, 0);
            casts(t, P0, "Memnite", &[], 0);
            let bears = t.battlefield(P0, "Grizzly Bears");
            dying(t, bears, 0);
            for x in cards(t, P1) {
                goes(t, x, Zone::Graveyard(P1), 0);
            }
            casts(t, P1, "Shock", &[pl(P0)], 0);
            let x = t.command(P1, "Memnite");
            goes(t, x, Zone::Graveyard(P1), 0);
            quiet(t, P1, Step::End);
            // The next: a resolved spell, one from the command zone and one from exile.
            next_main(t, P1);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            let [x, y] = [t.command(P0, "Memnite"), t.exile(P0, "Shock")];
            goes(t, x, GY, 0);
            goes(t, y, GY, 0);
            assert_eq!(step_does(t, P1, Step::End, 1), [D1, NO]);
            unasked(t);
        }),
        // "At the beginning of each end step, if you attacked with a Hero this turn or a Hero
        // entered the battlefield under your control this turn, draw a card."
        ("Avengers Assemble!", |t, n| {
            cr!("603.4", "608.2i", "508.1a");
            t.battlefield(P0, n);
            let hero = "Black Widow, Natasha Romanoff";
            let h = t.battlefield(P0, hero);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, hero);
            enters(t, P1, "Mister Fantastic", 0);
            enters(t, P0, "Memnite", 0);
            attacks(t, &[bears], 0);
            quiet(t, P0, Step::End);
            next_main(t, P1);
            attack_n(t, &[theirs], 0);
            quiet(t, P1, Step::End);
            // It attacks, and is no longer there.
            next_main(t, P0);
            attacks(t, &[h], 0);
            vanish(t, h);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO]);
            quiet(t, P1, Step::End);
            // One enters in an opponent's turn, and is no longer there.
            jump(t, P1);
            let h = enters(t, P0, hero, 0);
            vanish(t, h);
            assert_eq!(step_does(t, P1, Step::End, 1), [D1, NO]);
            // Both: one ability.
            next_main(t, P0);
            let h = t.battlefield(P0, hero);
            enters(t, P0, "Mister Fantastic", 0);
            attacks(t, &[h], 0);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO]);
            unasked(t);
        }),
        // "At the beginning of your end step, draw a card if you control a creature with the
        // greatest power among creatures on the battlefield."
        ("High Score", |t, n| {
            cr!("608.2h");
            t.battlefield(P0, n);
            // Nobody has a creature.
            assert_eq!(step_does(t, P0, Step::End, 1), [NO, NO]);
            quiet(t, P1, Step::End);
            let big = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO]);
            // Tied.
            jump(t, P0);
            let tie = t.battlefield(P1, "Hill Giant");
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO]);
            // An opponent has the greatest; it's checked as the ability resolves.
            jump(t, P0);
            let wurm = t.battlefield(P1, "Craw Wurm");
            assert_eq!(step_does(t, P0, Step::End, 1), [NO, NO]);
            jump(t, P0);
            trigger_at(t, P0, Step::End, 1);
            vanish(t, wurm);
            assert_eq!(outcome(t), [D1, NO]);
            jump(t, P0);
            trigger_at(t, P0, Step::End, 1);
            vanish(t, big);
            assert_eq!(outcome(t), [NO, NO]);
            let _ = (tie, theirs);
            unasked(t);
        }),
        // "At the beginning of your end step, draw a card. If you control a Demon, each opponent
        // loses 2 life and you gain 2 life. Otherwise, you lose 2 life."
        ("Unholy Annex // Ritual Chamber", |_, n| {
            cr!("709.5c", "608.2c", "608.2h");
            ruling!(
                "Unholy Annex // Ritual Chamber",
                "If a Room enters from any zone other than the stack, it will enter with both halves locked."
            );
            let t = &mut TestGame::new(3);
            let r = enters(t, P0, n, 0);
            quiet(t, P0, Step::End);
            jump(t, P0);
            unlock_n(t, P0, r, 0, "Swamp", 0);
            t.battlefield(P1, "Renegade Demon");
            t.battlefield(P0, "Grizzly Bears");
            assert_eq!(step_does(t, P0, Step::End, 1), [[-2, 1, -1, 0], NO, NO]);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            let d = t.battlefield(P0, "Renegade Demon");
            let drain = [[2, 1, -1, 0], [-2, 0, 0, 0], [-2, 0, 0, 0]];
            assert_eq!(step_does(t, P0, Step::End, 1), drain);
            // It's checked as the ability resolves.
            jump(t, P0);
            trigger_at(t, P0, Step::End, 1);
            vanish(t, d);
            assert_eq!(outcome(t), [[-2, 1, -1, 0], NO, NO]);
            unasked(t);
        }),
        // "The Seven-fold Chant — At the beginning of your end step, if a creature died this turn,
        // you draw a card and you lose 1 life. If seven or more creatures died this turn, instead
        // you draw seven cards and you lose 7 life."
        ("Tallyman of Nurgle", |t, n| {
            cr!("603.4", "207.2c", "608.2c", "608.2i");
            t.battlefield(P0, n);
            let die = |t: &mut TestGame, k: usize| {
                for i in 0..k {
                    let p = if i % 2 == 0 { P1 } else { P0 };
                    let b = t.battlefield(p, "Grizzly Bears");
                    dying(t, b, 0);
                }
            };
            let ring = t.battlefield(P0, "Sol Ring");
            dying(t, ring, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            goes(t, b, Zone::Exile, 0);
            quiet(t, P0, Step::End);
            next_main(t, P1);
            die(t, 1);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            die(t, 1);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO]);
            jump(t, P0);
            die(t, 5);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO], "six died");
            // The seventh dies in response.
            jump(t, P0);
            trigger_at(t, P0, Step::End, 1);
            die_quietly(t);
            assert_eq!(outcome(t), [[-7, 7, -7, 0], NO]);
            jump(t, P0);
            die(t, 1);
            assert_eq!(step_does(t, P0, Step::End, 1), [[-7, 7, -7, 0], NO]);
            // It's a new turn.
            quiet(t, P0, Step::End);
            unasked(t);
        }),
        // "Void — At the beginning of your end step, if a nonland permanent left the battlefield
        // this turn or a spell was warped this turn, you draw a card and lose 1 life."
        ("Voidforged Titan", |t, n| {
            cr!("603.4", "702.185c", "207.2c", "608.2i");
            t.battlefield(P0, n);
            let land = t.battlefield(P0, "Forest");
            goes(t, land, HAND, 0);
            casts(t, P0, "Red Tiger Mechan", &[], 0);
            quiet(t, P0, Step::End);
            // An opponent's permanent, and only in its own turn.
            next_main(t, P1);
            let ring = t.battlefield(P1, "Sol Ring");
            goes(t, ring, Zone::Hand(P1), 0);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            let ring = t.battlefield(P1, "Sol Ring");
            goes(t, ring, Zone::Hand(P1), 0);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO]);
            // A token.
            next_main(t, P0);
            let k = token(t, P0, "Treasure");
            sacs(t, P0, k, 0);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO]);
            // An opponent warped a spell (and it's still there).
            next_main(t, P0);
            jump(t, P1);
            let c = t.hand(P1, "Red Tiger Mechan");
            t.lands(P1, "Mountain", 2);
            let c = cast_card_as(t, P1, c, CastMethod::Keyword(K::Warp), &[], 0);
            t.resolve_all();
            assert!(t.on_battlefield(c));
            jump(t, P0);
            t.advance_to(P0, Step::End);
            t.settle();
            let mine = t.named_on_battlefield("Voidforged Titan")[0];
            assert_eq!((on_stack_from(t, mine), t.stack_len()), (1, 2));
            assert_eq!(outcome(t), [D1L1, NO]);
            unasked(t);
        }),
        // "At the beginning of your end step, if you control three or more Attractions, you draw a
        // card and you lose 1 life."
        ("Discourtesy Clerk", |t, n| {
            cr!("603.4", "608.2a", "718.1");
            t.battlefield(P0, n);
            let coaster = "Kiddie Coaster";
            for _ in 0..2 {
                t.battlefield(P0, coaster);
                t.battlefield(P1, coaster);
                t.battlefield(P0, "Sol Ring");
            }
            quiet(t, P0, Step::End);
            jump(t, P0);
            let c = t.battlefield(P0, coaster);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO]);
            quiet(t, P1, Step::End);
            next_main(t, P0);
            // Not any more as it resolves.
            trigger_at(t, P0, Step::End, 1);
            let mut f = fork(t);
            t.battlefield(P0, coaster);
            assert_eq!(outcome(t), [D1L1, NO], "four");
            vanish(&mut f, c);
            assert_eq!(outcome(&mut f), [NO, NO]);
            jump(t, P0);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO], "four");
            unasked(t);
        }),
        // "At the beginning of your end step, if you haven't cast a spell from your hand this turn,
        // draw a card, then discard a card."
        ("Canyon Crab", |t, n| {
            cr!("603.4", "608.2a", "701.9b");
            ruling!(
                "Canyon Crab",
                "If you have, the ability won't trigger at all. If the ability does trigger, it will check again"
            );
            t.battlefield(P0, n);
            // Cast, but not from the hand; and by an opponent from its hand.
            p1_casts(t, "Divination", &[], 0);
            let ls = ["Island", "Island", "Island"];
            flashback_n(t, P0, "Think Twice", &ls, &[], 0);
            t.resolve_all();
            let shock = pay(t, P0, "Shock");
            let c = t.library_top(P0, "Forest");
            t.answer_choose_moved(P0, &[obj(c)]);
            assert_eq!(step_does(t, P0, Step::End, 1), [LOOT, NO]);
            assert!(last_offered(t).len() == 3 && t.zone(c) == GY);
            assert_eq!(last_asked(t), P0);
            quiet(t, P1, Step::End);
            // One is cast with the ability on the stack.
            trigger_at(t, P0, Step::End, 1);
            cast_card_as(t, P0, shock, CastMethod::Normal, &[pl(P1)], 0);
            t.resolve();
            assert_eq!(outcome(t), [NO, NO]);
            jump(t, P0);
            quiet(t, P0, Step::End);
            unasked(t);
        }),
        // "At the beginning of your end step, you draw X cards and lose X life, where X is your
        // speed."
        ("The Speed Demon", |t, n| {
            cr!("702.179a", "702.179f", "608.2h");
            use mtg_engine::kw::start_your_engines::increase_speed;
            t.battlefield(P0, n);
            t.settle();
            increase_speed(&mut t.g, P1, 4);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1L1, NO]);
            quiet(t, P1, Step::End);
            trigger_at(t, P0, Step::End, 1);
            increase_speed(&mut t.g, P0, 2);
            assert_eq!(outcome(t), [[-3, 3, -3, 0], NO]);
            unasked(t);
        }),
        // "At the beginning of your end step, you may tap two untapped creatures and/or Treasures
        // you control. If you do, draw a card. Otherwise, sacrifice this enchantment."
        ("Rent Is Due", |t, n| {
            cr!("608.2c", "608.2d", "701.21a");
            let e = t.battlefield(P0, n);
            let new = t.battlefield_sick(P0, "Grizzly Bears");
            let gold = token(t, P0, "Treasure");
            let more = t.battlefield(P0, "Hill Giant");
            let done = t.battlefield(P0, "Memnite");
            tap(t, done);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            token(t, P1, "Treasure");
            may(t, true);
            t.answer_choose(P0, &[obj(new), obj(gold)]);
            assert_eq!(step_does(t, P0, Step::End, 1), [D1, NO]);
            offered_cards(t, (2, 2), &[new, gold, more]);
            assert_eq!([new, gold, more].map(|x| tapped(t, x)), [true, true, false]);
            assert!(t.on_battlefield(e));
            // Only one is untapped.
            let mut f = fork(t);
            jump(&mut f, P0);
            may(&mut f, true);
            assert_eq!(step_does(&mut f, P0, Step::End, 1), [[0, 0, 0, 1], NO]);
            assert!(f.zone(e) == GY && !tapped(&f, more));
            quiet(t, P1, Step::End);
            // They could be tapped.
            next_main(t, P0);
            may(t, false);
            assert_eq!(step_does(t, P0, Step::End, 1), [[0, 0, 0, 1], NO]);
            assert!(t.zone(e) == GY && !tapped(t, new));
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
    ]);
}

/// A creature of P0's dies while something is on the stack.
fn die_quietly(t: &mut TestGame) {
    let b = t.battlefield(P0, "Grizzly Bears");
    t.g.destroy(b, None);
    stacked(t, 1, "a creature died");
}

#[test]
fn a_combat_or_main_phase_begins() {
    cr!("603.2", "121.1");
    cases(&[
        // "At the beginning of combat on your turn, choose one that hasn't been chosen — / • Each
        // player sacrifices a creature of their choice. / • You draw a card and you lose 1 life. /
        // • Transform Henrika."
        ("Henrika Domnathi // Henrika, Infernal Seer", |_, n| {
            cr!("507.1", "700.2b", "701.21a", "701.27a");
            let t = &mut TestGame::new(3);
            let h = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P1, c));
            let c = t.battlefield(P2, "Hill Giant");
            modes(t, &[1]);
            let d = step_does(t, P0, Step::BeginningOfCombat, 1);
            assert_eq!(d, [D1L1, NO, NO]);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            quiet(t, P1, Step::BeginningOfCombat);
            modes(t, &[0]);
            t.answer_choose(P0, &[obj(mine)]);
            t.answer_choose(P1, &[obj(b)]);
            let d = step_does(t, P0, Step::BeginningOfCombat, 1);
            assert_eq!(d, [[0, 0, 0, 1]; 3]);
            assert_eq!(last_modes(t), (vec![0, 2], 1, 1));
            let left = [h, mine, a, b, c].map(|x| t.on_battlefield(x));
            assert_eq!(left, [true, false, true, false, false]);
            // A new Henrika can choose any of them again.
            let mut f = fork(t);
            vanish(&mut f, h);
            f.battlefield(P0, n);
            modes(&mut f, &[1]);
            let d = step_does(&mut f, P0, Step::BeginningOfCombat, 1);
            assert_eq!((d, last_modes(&f).0), (vec![D1L1, NO, NO], vec![0, 1, 2]));
            modes(t, &[2]);
            assert_eq!(step_does(t, P0, Step::BeginningOfCombat, 1), [NO; 3]);
            assert_eq!(last_modes(t), (vec![2], 1, 1));
            assert_eq!((t.on_battlefield(h), t.pt(h)), (true, (3, 4)));
            assert!(kw(t, h, K::Lifelink));
            quiet(t, P0, Step::BeginningOfCombat);
            unasked(t);
        }),
        // "At the beginning of combat on your turn, if you've cast a noncreature spell this turn,
        // draw a card."
        ("Mister Fantastic", |t, n| {
            cr!("507.1", "603.4", "608.2i");
            t.battlefield(P0, n);
            casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Divination", &[], 0);
            quiet(t, P0, Step::BeginningOfCombat);
            jump(t, P0);
            casts(t, P0, "Sol Ring", &[], 0);
            assert_eq!(step_does(t, P0, Step::BeginningOfCombat, 1), [D1, NO]);
            // In an opponent's turn; and that was last turn.
            next_main(t, P1);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            quiet(t, P1, Step::BeginningOfCombat);
            quiet(t, P0, Step::BeginningOfCombat);
            // Two, one of them countered.
            jump(t, P0);
            let s = cast_n(t, P0, "Shock", &[pl(P1)], 0);
            t.g.counter(s, None);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            assert_eq!(step_does(t, P0, Step::BeginningOfCombat, 1), [D1, NO]);
            unasked(t);
        }),
        // "Unreliable Visions — At the beginning of your first main phase, discard a card. If you
        // do, draw a card."
        ("Shadow of the Goblin", |t, n| {
            cr!("505.1", "608.2c", "701.9b");
            t.battlefield(P0, n);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            quiet(t, P1, Step::PrecombatMain);
            t.advance_to(P0, Step::Draw);
            let drawn = hand_now(t, P0)[2];
            t.answer_choose(P0, &[obj(a)]);
            assert_eq!(step_does(t, P0, Step::PrecombatMain, 1), [LOOT, NO]);
            offered_cards(t, (1, 1), &[a, b, drawn]);
            assert_eq!([a, b].map(|x| t.zone(x)), [GY, HAND]);
            quiet(t, P0, Step::PostcombatMain);
            // The hand is empty.
            trigger_at(t, P0, Step::PrecombatMain, 1);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            assert_eq!(outcome(t), [NO, NO]);
            unasked(t);
        }),
        // "At the beginning of your first main phase, draw a card."
        ("Four Knocks", |t, n| {
            cr!("505.1", "505.1b");
            let e = t.battlefield(P0, n);
            put(t, e, "time", 4);
            quiet(t, P1, Step::PrecombatMain);
            assert_eq!(step_does(t, P0, Step::PrecombatMain, 1), [D1, NO]);
            quiet(t, P0, Step::PostcombatMain);
            unasked(t);
        }),
    ]);
}

#[test]
fn an_upkeep_or_a_draw_step_begins() {
    cr!("603.2", "121.1");
    cases(&[
        // "At the beginning of the draw step of enchanted creature's controller, that player draws
        // an additional card."
        ("Righteous Authority", |_, n| {
            cr!("504.1", "504.2", "303.4");
            ruling!(
                "Righteous Authority",
                "The triggered ability is put onto the stack after you have already drawn your card for the turn."
            );
            let t = &mut TestGame::new(3);
            let theirs = t.battlefield(P2, "Hill Giant");
            give(t, theirs, P1);
            let mine = t.battlefield(P0, "Hill Giant");
            t.battlefield(P2, "Hill Giant");
            let e = t.battlefield(P0, n);
            attach(t, e, theirs);
            let old = have_now(t);
            trigger_at(t, P1, Step::Draw, 1);
            assert_eq!(change(t, &old), [NO, D1, NO], "the turn's card is drawn");
            assert_eq!(outcome(t), [NO, D1, NO]);
            quiet(t, P2, Step::Draw);
            quiet(t, P0, Step::Draw);
            attach(t, e, mine);
            quiet(t, P1, Step::Draw);
            assert_eq!(step_does(t, P0, Step::Draw, 1), [D1, NO, NO]);
            unasked(t);
        }),
        // "At the beginning of your upkeep, you may discard a card. If you don't, sacrifice this
        // creature and draw a card."
        ("Lim-Dûl's Paladin", |t, n| {
            cr!("503.1", "608.2c", "608.2d");
            let l = t.battlefield(P0, n);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            quiet(t, P1, Step::Upkeep);
            may(t, true);
            t.answer_choose(P0, &[obj(a)]);
            let d = step_does(t, P0, Step::Upkeep, 1);
            assert_eq!(d, [[0, -1, 0, 1], NO]);
            offered_cards(t, (1, 1), &[a, b]);
            assert!(t.on_battlefield(l) && t.zone(a) == GY);
            t.advance_to(P1, Step::Draw);
            let mut f = fork(t);
            may(t, false);
            let d = step_does(t, P0, Step::Upkeep, 1);
            assert_eq!(d, [[0, 1, -1, 1], NO]);
            assert!(!t.on_battlefield(l) && t.zone(b) == HAND);
            // The hand is empty.
            trigger_at(&mut f, P0, Step::Upkeep, 1);
            for c in hand_now(&f, P0) {
                vanish(&mut f, c);
            }
            may(&mut f, true);
            assert_eq!(outcome(&mut f), [[0, 1, -1, 1], NO]);
            assert!(!f.on_battlefield(l));
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "At the beginning of your upkeep, you may pay {E}{E}. If you do, you draw a card and you
        // lose 1 life."
        ("Glint-Sleeve Siphoner", |t, n| {
            cr!("503.1", "107.14", "608.2c");
            ruling!(
                "Glint-Sleeve Siphoner",
                "You can't pay that amount multiple times to multiply the effect."
            );
            t.battlefield(P0, n);
            put_on_player(t, P0, "energy", 5);
            put_on_player(t, P1, "energy", 5);
            quiet(t, P1, Step::Upkeep);
            may(t, false);
            assert_eq!(step_does(t, P0, Step::Upkeep, 1), [NO, NO]);
            assert_eq!(energy(t, P0), 5);
            for left in [3, 1] {
                may(t, true);
                assert_eq!(step_does(t, P0, Step::Upkeep, 1), [D1L1, NO]);
                assert_eq!([P0, P1].map(|p| energy(t, p)), [left, 5]);
            }
            may(t, true);
            assert_eq!(step_does(t, P0, Step::Upkeep, 1), [NO, NO], "{{E}} is left");
            assert_eq!(energy(t, P0), 1);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
        }),
    ]);
}

#[test]
fn a_saga_reaches_a_chapter_or_a_door_is_unlocked() {
    cr!("603.2", "121.1");
    cases(&[
        // "III — Diamond Dust — Draw a card for each tapped creature your opponents control."
        ("Summon: Shiva", |_, n| {
            cr!("715.2b", "715.4", "608.2h");
            ruling!(
                "Summon: Shiva",
                "Once a chapter ability has triggered, the ability on the stack won't be affected if the Saga gains or loses counters, or if it leaves the battlefield."
            );
            let t = &mut TestGame::new(3);
            for p in [P0, P1, P2] {
                let x = [
                    "Grizzly Bears",
                    "Hill Giant",
                    "Memnite",
                    "Forest",
                    "Sol Ring",
                ]
                .map(|c| t.battlefield(p, c));
                let some = if p == P1 { &x[1..] } else { &x[2..] };
                some.iter().for_each(|c| tap(t, *c));
            }
            let s = t.battlefield(P0, n);
            jump(t, P1);
            chapter(t, s, 3);
            let mut f = fork(t);
            assert_eq!(outcome(t), [[0, 3, -3, 1], NO, NO]);
            assert_eq!(t.zone(s), GY);
            vanish(&mut f, s);
            assert_eq!(outcome(&mut f), [[0, 3, -3, 0], NO, NO]);
            // None is tapped.
            let t = &mut TestGame::new(2);
            t.battlefield(P1, "Grizzly Bears");
            let s = t.battlefield(P0, n);
            chapter(t, s, 3);
            assert_eq!(outcome(t), [[0, 0, 0, 1], NO]);
            unasked(t);
        }),
        // "II — If you have one or fewer cards in hand, draw four cards. Otherwise, scry 2, then
        // draw two cards."
        (
            "Behold the Unspeakable // Vision of the Unspeakable",
            |_, n| {
                cr!("715.2b", "608.2c", "608.2h", "701.22a");
                for hand in 0..4 {
                    let t = &mut TestGame::new(2);
                    let s = t.battlefield(P0, n);
                    for _ in 0..4 {
                        t.hand(P1, "Forest");
                    }
                    t.hand(P0, "Forest");
                    jump(t, P1);
                    chapter(t, s, 2);
                    // It's counted as the ability resolves.
                    let c = hand_now(t, P0)[0];
                    vanish(t, c);
                    for _ in 0..hand {
                        t.hand(P0, "Forest");
                    }
                    let [b, a] = ["Shock", "Memnite"].map(|c| t.library_top(P0, c));
                    if hand < 2 {
                        assert_eq!(outcome(t), [[0, 4, -4, 0], NO], "{hand} in hand");
                        assert!(scries(t).is_empty() && t.zone(a) == HAND);
                    } else {
                        scry_away(t, &[a, b]);
                        assert_eq!(outcome(t), [[0, 2, -2, 0], NO], "{hand} in hand");
                        assert_eq!((scries(t), at_bottom(t, a)), (vec![2], true));
                        assert_eq!([a, b].map(|c| t.zone(c)), [LIB; 2]);
                    }
                    assert!(t.on_battlefield(s) && only_p0_looks(t));
                    unasked(t);
                }
            },
        ),
        // "III — Until end of turn, target creature you control gains "When this creature dies, draw
        // two cards." Then that creature fights up to one other target creature."
        ("Fall of Gil-galad", |t, n| {
            cr!("715.2b", "701.14a", "115.1d", "603.6c", "613.1f");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Wall of Stone");
            t.battlefield(P1, "Jace Beleren");
            jump(t, P1);
            let s = t.battlefield(P0, n);
            t.answer_targets(P0, &[obj(mine)]);
            t.answer_targets(P0, &[obj(theirs)]);
            chapter(t, s, 3);
            let c = target_choices(t, P0);
            assert_eq!(c.len(), 2);
            assert!(exactly(&c[0], &[obj(mine), obj(other)]));
            let want = [obj(other), obj(theirs)];
            assert!(exactly(&c[1], &want), "{:?}", c[1]);
            assert_eq!(all_bounds(t), [(1, 1), (0, 1)]);
            assert_eq!(outcome(t), [[0, 0, 0, 1], NO]);
            assert_eq!([mine, theirs].map(|x| damage(t, x)), [0, 2]);
            // It dies later this turn, in an opponent's hands.
            dying(t, other, 0);
            dying(t, theirs, 0);
            t.advance_to(P1, Step::End);
            assert_eq!(
                doing(t, |t| dying(t, mine, 1)),
                [[0, 2, -2, 1], NO],
                "it had the ability"
            );
            // The fight kills it.
            // No fight; and the turn ends.
            let t = &mut TestGame::new(2);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let s = t.battlefield(P0, n);
            t.answer_targets(P0, &[obj(mine)]);
            t.answer_targets(P0, &[]);
            chapter(t, s, 3);
            t.resolve_all();
            assert_eq!([mine, theirs].map(|x| damage(t, x)), [0, 0]);
            let mut f = fork(t);
            assert_eq!(doing(&mut f, |t| dying(t, mine, 1)), [[0, 2, -2, 1], NO]);
            next_main(t, P1);
            dying(t, mine, 0);
            unasked(t);
        }),
        // "When you unlock this door, you draw two cards and you lose 2 life."
        ("Derelict Attic // Widow's Walk", |t, n| {
            cr!("709.5h", "709.5d", "709.5e");
            ruling!(
                "Derelict Attic // Widow's Walk",
                "This can happen one of two ways: (1) the door becomes unlocked on the battlefield or (2) the door becomes unlocked as the Room enters the battlefield because you cast the corresponding half."
            );
            let two = [-2, 2, -2, 0];
            let r = enters(t, P0, n, 0);
            assert_eq!(doing(t, |t| unlock_n(t, P0, r, 1, "Swamp", 0)), [NO, NO]);
            assert_eq!(doing(t, |t| unlock_n(t, P0, r, 0, "Swamp", 1)), [two, NO]);
            with_flash_in_their_turn(t);
            for (half, k) in [(0, 1), (1, 0)] {
                let c = t.hand(P0, n);
                t.lands(P0, "Swamp", 4);
                cast_card_as(t, P0, c, CastMethod::Half(half), &[], 0);
                t.resolve();
                stacked(t, k, "a half was cast");
                assert_eq!(outcome(t), [if k == 1 { two } else { NO }, NO]);
            }
            unasked(t);
        }),
    ]);
}

#[test]
fn it_enters_and_cards_are_drawn() {
    cr!("603.6a", "121.1");
    cases(&[
        // "When Karn enters, draw a card for each color among other artifacts you control."
        ("Karn, Gilded Guardian", |t, n| {
            cr!("105.2", "608.2h");
            jump(t, P1);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Steelclaw Lance");
            let k = t.enter(P0, n);
            stacked(t, 1, "it entered");
            assert_eq!(outcome(t), [NO, NO]);
            vanish(t, k);
            for c in ["Baleful Strix", "Marble Chalice", "Scepter of Insight"] {
                t.battlefield(P0, c);
            }
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [[0, 3, -3, 0], NO]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "When Plagon enters, draw a card for each creature you control with toughness greater
        // than its power."
        ("Plagon, Lord of the Beach", |t, n| {
            cr!("608.2h");
            jump(t, P1);
            for c in [
                "Wall of Stone",
                "Fell Stinger",
                "Grizzly Bears",
                "Sky Skiff",
            ] {
                t.battlefield(P0, c);
            }
            t.battlefield(P1, "Wall of Stone");
            let p = t.enter(P0, n);
            stacked(t, 1, "it entered");
            let mut f = fork(t);
            assert_eq!(outcome(t), [[0, 2, -2, 0], NO], "it and the Wall");
            enters(t, P0, "Memnite", 0);
            vanish(&mut f, p);
            f.battlefield(P0, "Giant Spider");
            f.battlefield(P0, "Wall of Stone");
            assert_eq!(outcome(&mut f), [[0, 3, -3, 0], NO]);
            unasked(t);
        }),
        // "When Casey Jones enters, draw three cards. At the beginning of your next upkeep, discard
        // three cards at random."
        ("Casey Jones, Vigilante", |_, n| {
            cr!("603.7a", "603.7b", "701.9b");
            let t = &mut TestGame::new(3);
            jump(t, P1);
            t.hand(P0, "Shock");
            t.hand(P0, "Forest");
            let c = t.enter(P0, n);
            stacked(t, 1, "it entered");
            assert_eq!(outcome(t), [[0, 3, -3, 0], NO, NO]);
            enters(t, P0, "Memnite", 0);
            vanish(t, c);
            quiet(t, P1, Step::End);
            quiet(t, P2, Step::Upkeep);
            trigger_at(t, P0, Step::Upkeep, 1);
            let mut f = fork(t);
            assert_eq!(outcome(t), [[0, -3, 0, 3], NO, NO]);
            assert_eq!(choices(t), 0, "at random");
            quiet(t, P0, Step::Upkeep);
            // Only two are left.
            for c in &hand_now(&f, P0)[2..] {
                vanish(&mut f, *c);
            }
            assert_eq!(outcome(&mut f), [[0, -2, 0, 2], NO, NO]);
            unasked(t);
        }),
        // "When Lt. Arex enters, draw three cards. You may put up to three land cards from your hand
        // onto the battlefield tapped."
        ("Lt. Arex, Ever-Adapting", |t, n| {
            cr!("608.2c", "608.2d", "305.4");
            jump(t, P1);
            t.battlefield(P0, "Plains");
            let kept = t.hand(P0, "Island");
            t.hand(P0, "Island");
            t.hand(P0, "Shock");
            t.hand(P1, "Forest");
            t.graveyard(P0, "Forest");
            let [a, b, c] = ["Swamp", "Memnite", "Forest"].map(|c| t.library_top(P0, c));
            may(t, true);
            t.answer_choose_moved(P0, &[obj(a), obj(kept)]);
            let d = doing(t, |t| enters(t, P0, n, 1));
            assert_eq!(d, [[0, 1, -3, 0], NO]);
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (4, (0, 3)));
            assert_eq!(last_asked(t), P0);
            assert_eq!([a, kept].map(|x| t.zone(x)), [Zone::Battlefield; 2]);
            assert_eq!([a, kept].map(|x| tapped(t, x)), [true; 2]);
            assert_eq!([b, c].map(|x| t.zone(x)), [HAND; 2]);
            assert_eq!([a, kept].map(|x| whose(t, x)), [P0; 2]);
            enters(t, P0, "Memnite", 0);
            let lt = t.named_on_battlefield(n)[0];
            vanish(t, lt);
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [[0, 3, -3, 0], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "When this creature enters, each opponent discards a card and loses 2 life. You draw a card
        // and gain 2 life."
        ("Arbiter of Woe", |_, n| {
            cr!("608.2e", "701.9b");
            let t = &mut TestGame::new(3);
            jump(t, P1);
            t.hand(P0, "Forest");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P1, c));
            t.answer_choose(P1, &[obj(b)]);
            let d = doing(t, |t| enters(t, P0, n, 1));
            assert_eq!(d, [[2, 1, -1, 0], [-2, -1, 0, 1], [-2, 0, 0, 0]]);
            assert_eq!(
                [a, b].map(|x| t.zone(x)),
                [Zone::Hand(P1), Zone::Graveyard(P1)]
            );
            assert_eq!(last_asked(t), P1);
            offered_cards(t, (1, 1), &[a, b]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "Revolt — When this creature enters, if a permanent left the battlefield under your
        // control this turn, draw a card."
        ("Silkweaver Elite", |t, n| {
            cr!("603.4", "207.2c", "608.2i");
            ruling!(
                "Silkweaver Elite",
                "Tokens that leave the battlefield will satisfy a revolt ability."
            );
            ruling!(
                "Silkweaver Elite",
                "They don't apply multiple times if more than one permanent you controlled left the battlefield."
            );
            let [theirs, stolen] = ["Sol Ring", "Forest"].map(|c| t.battlefield(P1, c));
            let mine = t.battlefield(P0, "Sol Ring");
            goes(t, theirs, Zone::Graveyard(P1), 0);
            give(t, mine, P1);
            goes(t, mine, HAND, 0);
            enters(t, P0, n, 0);
            // An opponent's land, under your control.
            give(t, stolen, P0);
            goes(t, stolen, Zone::Hand(P1), 0);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [D1, NO]);
            next_main(t, P1);
            enters(t, P0, n, 0);
            let k = token(t, P0, "Treasure");
            let l = t.battlefield(P0, "Forest");
            sacs(t, P0, k, 0);
            goes(t, l, Zone::Exile, 0);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [D1, NO]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "When this creature enters, if it was kicked, discard your hand, then draw two cards."
        ("Battlewing Mystic", |t, n| {
            cr!("702.33a", "702.33d", "603.4", "608.2c");
            ruling!(
                "Battlewing Mystic",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            let [a, b, d] = ["Forest", "Shock", "Memnite"].map(|c| t.hand(P0, c));
            t.hand(P1, "Forest");
            enters(t, P0, n, 0);
            with_flash_in_their_turn(t);
            for (kick, k) in [(false, 0), (true, 1)] {
                let c = t.hand(P0, n);
                for l in ["Island", "Island", "Mountain"] {
                    t.battlefield(P0, l);
                }
                t.cast(P0, c).kicked(kick).go();
                t.resolve();
                stacked(t, k, "it was cast");
                let want = [[0, -1, -2, 3], NO];
                assert_eq!(outcome(t), if kick { want } else { [NO, NO] });
            }
            assert_eq!([a, b, d].map(|x| t.zone(x)), [GY; 3]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "When this enchantment enters, if you cast it, shuffle your hand and graveyard into your
        // library, then draw seven cards."
        ("Weftwalking", |t, n| {
            cr!("603.4", "701.24a", "608.2c");
            let hand = [t.hand(P0, "Forest"), t.hand(P0, "Shock")];
            let yard = t.graveyard(P0, "Memnite");
            t.hand(P1, "Forest");
            t.graveyard(P1, "Forest");
            let [e, mine] = ["Sol Ring", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let x = t.exile(P0, "Shock");
            enters(t, P0, n, 0);
            assert!(!shuffled(t, P0));
            with_flash_in_their_turn(t);
            cast_n(t, P0, n, &[], 0);
            t.resolve();
            stacked(t, 1, "it was cast");
            assert_eq!(outcome(t), [[0, 5, -4, -1], NO]);
            assert_eq!([P0, P1].map(|p| shuffled(t, p)), [true, false]);
            assert!(t.on_battlefield(e) && t.on_battlefield(mine));
            assert_eq!(t.zone(x), Zone::Exile);
            let moved = [hand[0], hand[1], yard].map(|c| t.zone(c));
            assert!(moved.iter().all(|z| [LIB, HAND].contains(z)));
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "When this creature enters, if you revealed a Dragon card or controlled a Dragon as you
        // cast this spell, draw a card."
        ("Orator of Ojutai", |t, n| {
            cr!("603.4", "601.2b", "607.2i");
            ruling!(
                "Orator of Ojutai",
                "There is also no additional benefit for both revealing a Dragon card as an additional cost and controlling a Dragon as you cast the spell."
            );
            let dragon = "Young Blue Dragon";
            let cast = |t: &mut TestGame, reveal: bool| {
                t.clear_answers();
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(reveal).go();
            };
            // No Dragon; one in the opponent's hands; one that is there too late.
            t.battlefield(P1, dragon);
            t.hand(P0, "Grizzly Bears");
            with_flash_in_their_turn(t);
            cast(t, true);
            let late = t.battlefield(P0, dragon);
            t.resolve();
            stacked(t, 0, "no Dragon as it was cast");
            // Under your control, but it wasn't cast.
            enters(t, P0, n, 0);
            cast(t, false);
            vanish(t, late);
            t.resolve();
            stacked(t, 1, "a Dragon as it was cast");
            assert_eq!(outcome(t), [D1, NO]);
            // In hand, not revealed; revealed; and both.
            let c = t.hand(P0, dragon);
            for (reveal, k) in [(false, 0), (true, 1), (true, 1)] {
                cast(t, reveal);
                assert_eq!(revealed(t, c), k == 1);
                t.resolve();
                stacked(t, k, "a Dragon in hand");
                assert_eq!(outcome(t), [if k == 1 { D1 } else { NO }, NO]);
                if k == 1 {
                    t.battlefield(P0, dragon);
                }
            }
            assert_eq!(t.zone(c), HAND);
            unasked(t);
        }),
        // "When this creature enters, look at target player's hand. You may choose a card from it.
        // If you do, that player discards that card, then draws a card."
        ("Oildeep Gearhulk", |_, n| {
            cr!("115.1d", "608.2d", "701.9b");
            let t = &mut TestGame::new(3);
            jump(t, P1);
            t.hand(P0, "Shock");
            t.hand(P2, "Shock");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P1, c));
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_choose(P0, &[obj(a)]);
            let d = doing(t, |t| enters(t, P0, n, 1));
            let c = target_choices(t, P0);
            assert!(exactly(&c[0], &[pl(P0), pl(P1), pl(P2)]));
            assert_eq!(d, [NO, LOOT, NO]);
            assert_eq!(all_bounds(t), [(1, 1)]);
            assert_eq!(
                [P0, P1, P2].map(|p| looked_at_hand(t, p)),
                [false, true, false]
            );
            assert_eq!(choice_bounds(t).1, 1);
            assert_eq!(
                [a, b].map(|x| t.zone(x)),
                [Zone::Graveyard(P1), Zone::Hand(P1)]
            );
            assert!(exactly(&last_offered(t), &[obj(a), obj(b)]));
            assert_eq!(last_asked(t), P0);
            enters(t, P0, "Memnite", 0);
            // None is chosen.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_choose(P0, &[]);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO, NO]);
            unasked(t);
        }),
        // "When this Class enters, mill two cards, draw two cards, then discard two cards."
        ("Does Machines", |t, n| {
            cr!("701.17a", "608.2c", "701.9b");
            jump(t, P1);
            t.hand(P1, "Forest");
            let k = t.hand(P0, "Forest");
            let [d, c, b, a] =
                ["Shock", "Memnite", "Hill Giant", "Plains"].map(|c| t.library_top(P0, c));
            t.answer_choose_moved(P0, &[obj(c), obj(k)]);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [[0, 0, -4, 4], NO]);
            assert_eq!(last_offered(t).len(), 3);
            assert_eq!(choice_bounds(t), (2, 2));
            assert_eq!([a, b, c, k].map(|x| t.zone(x)), [GY; 4]);
            assert_eq!(t.zone(d), HAND);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_enters_and_a_permanent_may_be_sacrificed() {
    cr!("603.6a", "701.21a", "608.2c", "608.2d");
    cases(&[
        // "When this artifact enters, you may sacrifice a nontoken creature. If you do, draw X cards,
        // then mill X cards, where X is that creature's power."
        ("Altar of the Wretched // Wretched Bonemass", |t, n| {
            cr!("608.2h", "701.17a");
            enters(t, P0, "Memnite", 0);
            t.hand(P1, "Forest");
            jump(t, P1);
            let [big, bears] = ["Craw Wurm", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let old = t.named_on_battlefield("Memnite")[0];
            let token = soldiers(t, P0);
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Hill Giant");
            may(t, true);
            t.answer_choose(P0, &[obj(big)]);
            let d = doing(t, |t| enters(t, P0, n, 1));
            assert_eq!(d, [[0, 6, -12, 7], NO]);
            offered_cards(t, (1, 1), &[big, bears, old]);
            assert_eq!(t.zone(big), GY);
            assert_eq!(token.len(), 2);
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "When this creature enters, you may sacrifice an artifact or creature. If you do, draw a
        // card."
        ("Buzzard-Wasp Colony", |t, n| {
            jump(t, P1);
            let ring = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Memnite");
            may(t, true);
            t.answer_choose(P0, &[obj(ring)]);
            let b = t.enter(P0, n);
            stacked(t, 1, "it entered");
            assert_eq!(outcome(t), [[0, 1, -1, 1], NO]);
            offered_cards(t, (1, 1), &[ring, bears, b]);
            assert!(t.on_battlefield(b) && !t.on_battlefield(ring));
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO]);
            enters(t, P0, "Memnite", 0);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "When Khan enters, you may sacrifice another creature or artifact. If you do, draw two
        // cards."
        ("Khan, Vengeful Heart", |t, n| {
            jump(t, P1);
            let ring = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Memnite");
            may(t, true);
            t.answer_choose(P0, &[obj(bears)]);
            let k = t.enter(P0, n);
            stacked(t, 1, "it entered");
            assert_eq!(outcome(t), [[0, 2, -2, 1], NO]);
            offered_cards(t, (1, 1), &[ring, bears]);
            assert!(t.on_battlefield(k) && !t.on_battlefield(bears));
            enters(t, P0, "Memnite", 0);
            vanish(t, k);
            may(t, false);
            let k = t.enter(P0, n);
            stacked(t, 1, "it entered");
            assert_eq!(outcome(t), [NO, NO]);
            vanish(t, k);
            enters(t, P0, "Memnite", 0);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "When this creature exploits a creature, scry 1, then draw a card."
        ("Stitched Assistant", |t, n| {
            cr!("702.110a", "702.110b", "701.22a");
            jump(t, P1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let [b, a] = ["Shock", "Memnite"].map(|c| t.library_top(P0, c));
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO]);
            for x in [bears, bears] {
                may(t, true);
                let s = t.enter(P0, n);
                let x = if t.on_battlefield(x) { x } else { s };
                t.answer_choose(P0, &[obj(x)]);
                stacked(t, 1, "it entered");
                t.resolve();
                assert!(!t.on_battlefield(x));
                stacked(t, 1, "it exploited a creature");
                if x == bears {
                    scry_away(t, &[a]);
                }
                assert_eq!(outcome(t), [D1, NO]);
                t.clear_answers();
            }
            assert_eq!((scries(t), at_bottom(t, a)), (vec![1, 1], true));
            assert!(only_p0_looks(t));
            assert_eq!(t.zone(b), HAND);
            // Another creature exploits; and one is sacrificed otherwise.
            let x = t.battlefield(P0, "Grizzly Bears");
            may(t, true);
            t.answer_choose(P0, &[obj(x)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.battlefield(P0, n);
            t.enter(P0, "Fell Stinger");
            stacked(t, 1, "it entered");
            t.resolve();
            stacked(t, 1, "another creature exploited one");
            assert_eq!(outcome(t), [NO, [-2, 2, -2, 0]]);
            let x = t.battlefield(P0, "Grizzly Bears");
            sacs(t, P0, x, 0);
        }),
        // "When this creature exploits a creature, target player draws two cards and loses 2 life."
        ("Fell Stinger", |_, n| {
            cr!("702.110a", "702.110b", "115.1d");
            let t = &mut TestGame::new(3);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Jace Beleren");
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO, NO]);
            for (x, p) in [(Some(bears), P1), (None, P0)] {
                may(t, true);
                t.answer_targets(P0, &[pl(p)]);
                let s = t.enter(P0, n);
                t.answer_choose(P0, &[obj(x.unwrap_or(s))]);
                stacked(t, 1, "it entered");
                t.resolve();
                assert_eq!(t.on_battlefield(s), x.is_some());
                stacked(t, 1, "it exploited a creature");
                let c = target_choices(t, P0);
                assert!(exactly(c.last().unwrap(), &[pl(P0), pl(P1), pl(P2)]));
                let mut want = [NO; 3];
                want[p.idx()] = [-2, 2, -2, 0];
                assert_eq!(outcome(t), want);
            }
            assert_eq!(all_bounds(t), [(1, 1); 2]);
            let x = t.battlefield(P0, "Grizzly Bears");
            sacs(t, P0, x, 0);
        }),
        // "When this creature enters and whenever you cast a spell with mana value 4 or greater, you
        // may discard a card. If you do, draw a card."
        ("Flaring Cinder", |t, n| {
            cr!("603.2", "202.3e", "601.2i");
            ruling!(
                "Flaring Cinder",
                "If a spell has {X} in its mana cost, use the value chosen for that X"
            );
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            may(t, true);
            t.answer_choose(P0, &[obj(a)]);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [LOOT, NO]);
            offered_cards(t, (1, 1), &[a, b]);
            assert_eq!(asked_yes(t, P0), 1);
            enters(t, P0, "Air Elemental", 0);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Air Elemental", &[], 0);
            may(t, false);
            cast_n(t, P0, "Grizzly Bears", &[], 0);
            t.resolve_all();
            for (name, k) in [("Hill Giant", 1), ("Air Elemental", 1), ("Gray Ogre", 0)] {
                t.clear_answers();
                may(t, true);
                t.answer_choose(P0, &[obj(b)]);
                cast_n(t, P0, name, &[], k);
                down_to(t, 1);
                t.resolve_all();
                t.answer_choose(P0, &[obj(b)]);
            }
            // {X}{R}{R}, with X 1 and 2; in an opponent's turn.
            jump(t, P1);
            for (x, k) in [(1, 0), (2, 1)] {
                t.clear_answers();
                may(t, true);
                let c = pay(t, P0, "Volcanic Geyser");
                t.lands(P0, "Wastes", x);
                t.answer_targets(P0, &[pl(P1)]);
                t.cast(P0, c).x(x as i64).go();
                stacked(t, 1 + k, "X");
                let old = have_now(t);
                down_to(t, 1);
                assert_eq!(change(t, &old)[0], if k == 1 { LOOT } else { NO });
                t.resolve_all();
            }
            // The hand is empty; the choice is no.
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO]);
            t.hand(P0, "Forest");
            t.clear_answers();
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, n, 1)), [NO, NO]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
    ]);
}

#[test]
fn it_dies_and_cards_are_drawn() {
    cr!("603.6c", "603.10a", "121.1");
    cases(&[
        // "When this creature enters or dies, choose one — / • Draw a card, then discard a card. / •
        // Shuffle up to four target cards with mana value 3 or greater from your graveyard into your
        // library."
        ("Oracle of Tragedy", |t, n| {
            cr!("700.2b", "603.6a", "115.1d", "701.24a");
            let [giant, div, wurm] =
                ["Hill Giant", "Divination", "Craw Wurm"].map(|c| t.graveyard(P0, c));
            let [x, y] = ["Air Elemental", "Opportunity"].map(|c| t.graveyard(P0, c));
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Forest");
            t.graveyard(P1, "Hill Giant");
            t.exile(P0, "Hill Giant");
            jump(t, P1);
            t.hand(P1, "Shock");
            modes(t, &[0]);
            let kept = t.hand(P0, "Forest");
            let drawn = t.library_top(P0, "Shock");
            t.answer_choose_moved(P0, &[obj(drawn)]);
            let o = t.enter(P0, n);
            stacked(t, 1, "it entered");
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            assert_eq!(aimed(t), 0);
            assert_eq!(outcome(t), [LOOT, NO], "it draws before it discards");
            assert_eq!([kept, drawn].map(|x| t.zone(x)), [HAND, GY]);
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (2, (1, 1)));
            let m = enters(t, P0, "Memnite", 0);
            dying(t, m, 0);
            modes(t, &[1]);
            t.answer_targets(P0, &[obj(giant), obj(div)]);
            assert_eq!(doing(t, |t| dying(t, o, 1)), [[0, 0, 2, -1], NO]);
            only_targets_of(t, (0, 4), &[giant, div, wurm, x, y]);
            let now = [giant, div, wurm].map(|x| t.zone(x));
            assert_eq!(now, [LIB, LIB, GY]);
            assert_eq!([P0, P1].map(|p| shuffled(t, p)), [true, false]);
            let o = t.battlefield(P0, n);
            goes(t, o, Zone::Exile, 0);
            unasked(t);
        }),
        // "Weird Insight — When this creature dies, roll a d20. / 1—9 | You draw a card and you lose
        // 1 life. / 10—19 | You draw two cards and you lose 2 life. / 20 | You draw seven cards and
        // you lose 7 life."
        ("Nothic", |t, n| {
            cr!("706.2", "706.3a", "207.2c");
            jump(t, P1);
            for (roll, k) in [(1, 1), (9, 1), (10, 2), (19, 2), (20, 7)] {
                set_life(t, P0, 20);
                let c = t.battlefield(P0, n);
                t.g.dice.loaded.push_back(roll);
                assert_eq!(doing(t, |t| dying(t, c, 1)), [[-k, k, -k, 1], NO], "{roll}");
            }
            assert_eq!(die_rolls(t), [(P0, 20); 5]);
            let c = t.battlefield(P0, n);
            goes(t, c, Zone::Exile, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, n);
            dying(t, b, 0);
            unasked(t);
        }),
    ]);
}
