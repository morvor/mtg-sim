//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger when a permanent
//! enters or dies, or when something is discarded, cycled, tapped or cast, and that put or
//! remove counters other than +1/+1 counters, or look at them; each alone keeping a
//! round-trip card from being verified.

use super::vg6b_common::*;

#[test]
fn it_enters_and_counters_are_put_or_removed() {
    cr!("603.6a", "122.1");
    cases(&[
        // "When this creature enters, put two level counters on each creature you control with
        // level up."
        ("Venerated Teacher", |t, n| {
            cr!("711.2a", "702.87a");
            ruling!(
                "Venerated Teacher",
                "level is based on how many level counters it has on it"
            );
            let s = stray(t, "Student of Warfare");
            let e = t.battlefield(P0, "Joraga Treespeaker");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Student of Warfare");
            put(t, e, "level", 3);
            // ("Enchanted permanent is an enchantment and loses all other card types.")
            let star = t.battlefield(P0, "Student of Warfare");
            let aura = t.battlefield(P0, "One with the Stars");
            attach(t, aura, star);
            assert!(!t.obj_now(star).is_creature());
            let c = enters(t, P0, n, 1);
            let all = [s, e, bears, theirs, c];
            assert_eq!(cs(t, "level", all), [2, 5, 0, 0, 0]);
            assert_eq!(t.counters(star, "level"), 0, "no creature");
            assert_eq!(pts(t, all), [(3, 3), (1, 4), (2, 2), (1, 1), (2, 2)]);
            enters(t, P0, "Memnite", 0);
            their_turn(t, |t| {
                enters(t, P0, "Venerated Teacher", 1);
            });
            assert_eq!(cs(t, "level", all), [4, 7, 0, 0, 0]);
            unasked(t);
        }),
        // "When Mabel enters, remove up to three counters from another target creature or
        // planeswalker."
        ("Mabel, Bitter Recluse", |t, n| {
            cr!("107.1c", "603.3d");
            let mine = stray(t, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let jace = arrive_token(t, P1, "Jace Beleren");
            let ring = t.battlefield(P0, "Sol Ring");
            let kaito = t.battlefield(P0, "Kaito, Cunning Infiltrator");
            let plain = t.battlefield(P0, "Grizzly Bears");
            for x in [mine, theirs, jace, ring] {
                put(t, x, "charge", 2);
            }
            put(t, theirs, "stun", 4);
            aim(t, theirs);
            t.answer(P0, DecisionKind::Number, Answer::Number(3));
            // One counter at a time: charge, stun, stun.
            for i in [0, 1, 1] {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
            }
            let m = enters(t, P0, n, 1);
            only_targets(t, &[mine, theirs, jace, kaito, plain]);
            assert_eq!(number_asked(t), (P0, 0, 3), "up to three");
            assert_eq!(options_asked(t), 3);
            let all = [mine, theirs, jace, ring];
            assert_eq!(cs(t, "charge", all), [2, 1, 2, 2]);
            assert_eq!(cs(t, "stun", all), [0, 2, 0, 0]);
            // None, and fewer than three.
            vanish(t, m);
            aim(t, theirs);
            t.answer(P0, DecisionKind::Number, Answer::Number(0));
            let m = enters(t, P0, n, 1);
            assert_eq!(cs(t, "stun", all), [0, 2, 0, 0]);
            vanish(t, m);
            aim(t, jace);
            t.answer(P0, DecisionKind::Number, Answer::Number(3));
            enters(t, P0, n, 1);
            let left = t.obj(jace).counters.iter().map(|(_, n)| *n).sum::<u32>();
            assert_eq!(left, 2, "of three loyalty and two charge counters");
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "When this Aura enters, tap enchanted creature. If the gift wasn't promised, put three
        // stun counters on it. You control enchanted creature." (Gift a card)
        ("Kitnap", |t, n| {
            cr!("608.2c", "702.174a", "122.1d", "303.4f");
            ruling!(
                "Kitnap",
                "an ability triggers when that permanent enters if the gift was promised"
            );
            ruling!(
                "Kitnap",
                "If you copy a spell for which the gift was promised, the gift was also promised to the same opponent for the copy."
            );
            let bears = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let old = have_now(t);
            for (x, promised) in [(bears, false), (giant, true)] {
                let c = pay(t, P0, n);
                t.cast(P0, c).target(x).kicked(promised).go();
                t.resolve();
                stacked(t, if promised { 2 } else { 1 }, "it entered");
                assert!(!tapped(t, x));
                t.resolve_all();
                assert_eq!(whose(t, x), P0);
            }
            assert_eq!([bears, giant].map(|c| tapped(t, c)), [true, true]);
            assert_eq!(cs(t, "stun", [bears, giant]), [3, 0]);
            assert_eq!(change(t, &old), [[0, 0, 0, 0], [0, 1, -1, 0]]);
            untap(t, giant);
            cast_n(t, P0, "Holy Strength", &[obj(giant)], 0);
            t.resolve();
            stacked(t, 0, "another Aura entered");
            assert!(!tapped(t, giant));
            // A copy of the spell promises the gift too; what enters as a copy doesn't.
            let wurm = t.battlefield(P1, "Craw Wurm");
            let c = pay(t, P0, n);
            let s = t.cast(P0, c).target(wurm).kicked(true).go();
            let engine = t.battlefield(P0, "Lithoform Engine");
            t.lands(P0, "Wastes", 4);
            act(t, P0, engine, "Copy target permanent spell", &[obj(s)]).unwrap();
            t.resolve();
            t.resolve();
            stacked(t, 3, "the copy entered");
            assert_eq!(outcome(t), [[0; 4], [0, 2, -2, 0]]);
            assert_eq!((whose(t, wurm), tapped(t, wurm)), (P0, true));
            let bird = t.battlefield(P1, "Storm Crow");
            let c = t.hand(P0, "Copy Enchantment");
            t.lands(P0, "Island", 3);
            t.cast(P0, c).go();
            t.answer_choose(P0, &[obj(t.g.current(s))]);
            t.answer_choose(P0, &[obj(bird)]);
            t.resolve();
            stacked(t, 1, "a copy of the permanent entered");
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!((whose(t, bird), tapped(t, bird)), (P0, true));
            assert_eq!(cs(t, "stun", [bears, giant, wurm, bird]), [3, 0, 0, 3]);
            unasked(t);
        }),
        // "When Donatello enters, tap up to three target creatures your opponents control. Put a
        // stun counter on each of them."
        ("Donatello, Rad Scientist", |_, n| {
            cr!("115.1d", "122.1d", "502.3");
            let t = &mut TestGame::new(3);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = arrive_token(t, P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P2, "Grizzly Bears");
            let d = t.battlefield(P2, "Craw Wurm");
            t.battlefield(P1, "Sol Ring");
            tap(t, b);
            t.answer_targets(P0, &[obj(a), obj(b), obj(c)]);
            enters(t, P0, n, 1);
            only_targets_of(t, (0, 3), &[a, b, c, d]);
            let all = [mine, a, b, c, d];
            assert_eq!(all.map(|x| tapped(t, x)), [false, true, true, true, false]);
            assert_eq!(cs(t, "stun", all), [0, 1, 1, 1, 0]);
            // Up to: none.
            t.answer_targets(P0, &[]);
            enters(t, P0, n, 1);
            assert_eq!(cs(t, "stun", all), [0, 1, 1, 1, 0]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
        // "When Monstrosity of the Lake enters, you may pay {5}. If you do, tap all creatures
        // your opponents control, then put a stun counter on each of those creatures."
        ("Monstrosity of the Lake", |_, n| {
            cr!("118.12", "608.2c", "122.1d");
            let t = &mut TestGame::new(3);
            let mine = t.battlefield(P0, "Hill Giant");
            let a = arrive_token(t, P1, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P2, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            t.lands(P1, "Wastes", 5);
            tap(t, b);
            let all = [mine, a, b, c, ring];
            // {4} isn't enough.
            let w = t.lands(P0, "Wastes", 4);
            may(t, true);
            let m = enters(t, P0, n, 1);
            t.clear_answers();
            vanish(t, m);
            assert_eq!(
                all.map(|x| tapped(t, x)),
                [false, false, true, false, false]
            );
            assert!(!w.iter().any(|l| tapped(t, *l)));
            let w5 = t.battlefield(P0, "Wastes");
            may(t, false);
            let m = enters(t, P0, n, 1);
            vanish(t, m);
            assert_eq!(
                all.map(|x| tapped(t, x)),
                [false, false, true, false, false]
            );
            assert_eq!(cs(t, "stun", all), [0; 5]);
            may(t, true);
            let m = arrive(t, P0, n);
            stacked(t, 1, "it entered");
            // (An opponent controls it as the ability resolves, so it's one of those creatures.)
            resolve_lent(t, m);
            assert_eq!((tapped(t, m), t.counters(m, "stun")), (true, 1));
            assert!(tapped(t, w5) && w.iter().all(|l| tapped(t, *l)), "{{5}}");
            assert_eq!(all.map(|x| tapped(t, x)), [false, true, true, true, false]);
            assert_eq!(cs(t, "stun", all), [0, 1, 1, 1, 0]);
            enters(t, P0, "Memnite", 0);
            their_turn(t, |t| {
                t.lands(P0, "Wastes", 5);
                may(t, false);
                enters(t, P0, "Monstrosity of the Lake", 1);
            });
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [3, 0, 0]);
        }),
    ]);
}

#[test]
fn it_enters_and_looks_at_counters() {
    cr!("603.6a", "608.2c");
    cases(&[
        // "Corrupted — When this creature enters, sacrifice a creature unless an opponent has
        // three or more poison counters."
        ("Ravenous Necrotitan", |_, n| {
            cr!("122.1f", "701.21a", "608.2d");
            let t = &mut TestGame::new(3);
            for (p, k) in [(P0, 5), (P1, 2), (P2, 2)] {
                put_on_player(t, p, "poison", k);
            }
            let bears = stray(t, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.answer_choose(P0, &[obj(bears)]);
            let c = enters_lent(t, n, 1);
            offered_cards(t, (1, 1), &[bears, giant]);
            assert!(!t.on_battlefield(bears));
            assert!([giant, theirs, c].iter().all(|x| t.on_battlefield(*x)));
            assert_eq!(choices(t), 1);
            // The second opponent has three: nothing is sacrificed.
            put_on_player(t, P2, "poison", 1);
            enters(t, P0, n, 1);
            assert_eq!(choices(t), 1);
            assert_eq!(count_named(t, P0, n), 2);
            assert!(t.on_battlefield(giant));
            enters(t, P0, "Memnite", 0);
            // More than three; and in an opponent's turn.
            put_on_player(t, P2, "poison", 1);
            enters(t, P0, n, 1);
            assert_eq!(choices(t), 1);
            t.g.player_mut(P2).counters.clear();
            vanish(t, giant);
            let mut four = t.named_on_battlefield(n);
            four.extend(t.named_on_battlefield("Memnite"));
            jump(t, P1);
            four.push(enters(t, P0, n, 1));
            offered_cards(t, (1, 1), &four);
            assert_eq!((choices(t), count_named(t, P1, "Grizzly Bears")), (2, 1));
            unasked(t);
        }),
        // "When this creature enters, you gain 3 life. Then if you control a permanent with an
        // oil counter on it, draw a card."
        ("Oil-Gorger Troll", |t, n| {
            let mine = stray(t, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            put(t, theirs, "oil", 1);
            put(t, mine, "charge", 1);
            next_main(t, P0);
            tap(t, mine);
            let old = have_now(t);
            jump(t, P1);
            enters(t, P0, n, 1);
            jump(t, P0);
            assert_eq!(change(t, &old), [[3, 0, 0, 0], [0; 4]]);
            put(t, mine, "oil", 1);
            let c = arrive(t, P0, n);
            stacked(t, 1, "it entered");
            resolve_lent(t, c);
            assert_eq!(change(t, &old), [[6, 1, -1, 0], [0; 4]]);
            enters(t, P0, "Memnite", 0);
            their_turn(t, |t| {
                enters(t, P0, "Oil-Gorger Troll", 1);
            });
            assert_eq!(change(t, &old), [[9, 2, -2, 0], [0; 4]]);
            // An oil counter on the Troll itself will do.
            vanish(t, mine);
            let c = arrive(t, P0, n);
            stacked(t, 1, "it entered");
            put(t, c, "oil", 1);
            t.resolve_all();
            assert_eq!(change(t, &old), [[12, 3, -3, 0], [0; 4]]);
            unasked(t);
        }),
        // "Whenever Baxter enters or attacks, each creature you control with a counter on it
        // gains flying until end of turn."
        ("Baxter, Fly in the Ointment", |t, n| {
            cr!("603.2", "702.9b", "611.2c", "514.2");
            let a = stray(t, "Memnite");
            let ring = t.battlefield(P0, "Sol Ring");
            put(t, ring, "charge", 1);
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            put(t, a, "charge", 1);
            put(t, theirs, "charge", 1);
            let c = enters(t, P0, n, 1);
            let all = [a, b, theirs, c];
            assert_eq!(have(t, K::Flying, all), [true, false, false, false]);
            // Later in the turn: those creatures only.
            put(t, b, "charge", 1);
            assert!(!kw(t, b, K::Flying));
            enters(t, P0, "Memnite", 0);
            wears_off(t, a, (1, 1), (1, 1), &[K::Flying]);
            next_main(t, P0);
            // Baxter's own counters count too.
            put(t, c, "charge", 1);
            attacks(t, &[a, b], 0);
            assert_eq!(have(t, K::Flying, all), [false; 4]);
            end_combat(t);
            next_main(t, P0);
            // (The draw step gave Baxter +1/+1 counters.)
            attacks(t, &[c], 1);
            assert_eq!(have(t, K::Flying, all), [true, true, false, true]);
            assert!(!kw(t, ring, K::Flying), "each creature");
            // Again in the same turn, for a creature with a counter since then.
            let late = t.battlefield(P0, "Grizzly Bears");
            put(t, late, "stun", 1);
            again(t, c);
            attacks(t, &[c], 1);
            assert!(kw(t, late, K::Flying));
            end_combat(t);
            next_main(t, P1);
            enters(t, P0, n, 1);
            assert_eq!(have(t, K::Flying, all), [true, true, false, true]);
            unasked(t);
        }),
    ]);
}

#[test]
fn something_dies_and_counters_count() {
    cr!("603.6c", "603.10a", "122.1");
    cases(&[
        // "When this Aura is put into a graveyard from the battlefield, you lose 2 life for each
        // age counter on it."
        ("Krovikan Whispers", |t, n| {
            cr!("704.5m", "119.3", "608.2h");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let a = borrow(t, n);
            attach(t, a, bears);
            put(t, a, "age", 3);
            put(t, a, "charge", 1);
            put(t, bears, "age", 5);
            // The creature dies, and the Aura is put into the graveyard.
            dying(t, bears, 1);
            assert_eq!((t.zone(a), lives(t)), (Zone::Graveyard(P1), vec![14, 20]));
            let giant = t.battlefield(P1, "Hill Giant");
            let [b, c] = [n, "Holy Strength"].map(|x| t.battlefield(P0, x));
            for x in [b, c] {
                attach(t, x, giant);
                put(t, x, "age", 1);
            }
            dying(t, c, 0);
            goes(t, b, Zone::Exile, 0);
            assert_eq!(lives(t), [14, 20]);
            // The Aura alone, in an opponent's turn.
            let b = borrow(t, n);
            attach(t, b, giant);
            put(t, b, "age", 1);
            jump(t, P1);
            dying(t, b, 1);
            assert_eq!((lives(t), t.on_battlefield(giant)), (vec![12, 20], true));
            unasked(t);
        }),
        // "Whenever a creature dealt damage by Baron Sengir this turn dies, put a +2/+2 counter
        // on Baron Sengir."
        ("Baron Sengir", |t, n| {
            cr!("700.4", "122.1a");
            let b = borrow(t, n);
            let other = t.battlefield(P0, "Hill Giant");
            let v: Vec<_> = (0..6).map(|_| arrive_token(t, P1, "Craw Wurm")).collect();
            let mine = t.battlefield(P0, "Craw Wurm");
            for x in [v[0], v[1], v[2], mine] {
                t.g.deal_damage(b, obj(x), 1, false);
            }
            t.g.deal_damage(other, obj(v[3]), 1, false);
            dying(t, v[0], 1);
            assert_eq!((t.counters(b, "+2/+2"), t.pt(b)), (1, (7, 7)));
            dying(t, v[3], 0);
            dying(t, v[4], 0);
            goes(t, v[1], Zone::Hand(P1), 0);
            dying(t, mine, 1);
            assert_eq!((t.counters(b, "+2/+2"), t.pt(b)), (2, (9, 9)));
            assert_eq!(t.counters(other, "+2/+2"), 0);
            let jace = t.battlefield(P1, "Jace Beleren");
            t.g.deal_damage(b, obj(jace), 1, false);
            dying(t, jace, 0);
            // Dealt damage in an earlier turn.
            next_main(t, P0);
            dying(t, v[2], 0);
            // Combat damage counts.
            attack_n(t, &[b], 0);
            vanish(t, other);
            let bird = t.battlefield(P1, "Serra Angel");
            block_n(t, &[(bird, b)], 0);
            end_combat(t);
            assert!(!t.on_battlefield(bird));
            assert_eq!((t.counters(b, "+2/+2"), t.pt(b)), (3, (11, 11)));
            unasked(t);
        }),
        // "Whenever a creature you control dies, put a loyalty counter on each planeswalker you
        // control."
        ("Way of the Necromancer", |t, n| {
            cr!("306.5b", "700.4");
            borrow(t, n);
            let a = t.battlefield(P0, "Jace Beleren");
            let b = stray(t, "Kaito, Cunning Infiltrator");
            let theirs = t.battlefield(P1, "Jace Beleren");
            let [y, ring] = ["Hill Giant", "Sol Ring"].map(|c| t.battlefield(P0, c));
            let x = borrow(t, "Grizzly Bears");
            let foe = t.battlefield(P1, "Grizzly Bears");
            let all = [a, b, theirs];
            assert_eq!(cs(t, "loyalty", all), [3, 3, 3]);
            dying(t, x, 1);
            assert_eq!(cs(t, "loyalty", all), [4, 4, 3]);
            assert_eq!(cs(t, "loyalty", [y, ring]), [0, 0]);
            dying(t, foe, 0);
            dying(t, ring, 0);
            goes(t, y, Zone::Exile, 0);
            let s = soldiers(t, P0);
            jump(t, P1);
            dying(t, s[0], 1);
            assert_eq!(cs(t, "loyalty", all), [5, 5, 3]);
            unasked(t);
        }),
        // "Whenever a Villain you control dies, return it to the battlefield under its owner's
        // control with a finality counter on it. That creature is a Hero in addition to its
        // other types."
        ("Thunderbolts Conspiracy", |t, n| {
            cr!("122.1h", "205.1b", "400.7", "111.7");
            borrow(t, n);
            let v = t.battlefield(P0, "Glamorous Grapplers");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foe = t.battlefield(P1, "Glamorous Grapplers");
            tap(t, v);
            dying(t, bears, 0);
            dying(t, foe, 0);
            assert!(!t.on_battlefield(bears) && !t.on_battlefield(foe));
            dying(t, v, 1);
            assert!(t.on_battlefield(v) && !tapped(t, v));
            assert_eq!((whose(t, v), t.counters(v, "finality")), (P0, 1));
            assert_eq!(t.pt(v), (3, 3));
            let subs = ["Human", "Performer", "Villain", "Hero"];
            assert!(has_types(t, t.g.current(v), &[CardType::Creature], &subs));
            // It would die: it's exiled instead.
            let cur = t.g.current(v);
            t.g.destroy(cur, None);
            stacked(t, 0, "it was exiled");
            assert_eq!(t.zone(v), Zone::Exile);
            // An opponent's card returns under that player's control.
            let theirs = t.battlefield(P1, "Kraven's Cats");
            give(t, theirs, P0);
            dying(t, theirs, 1);
            assert!(t.on_battlefield(theirs));
            assert_eq!((whose(t, theirs), t.counters(theirs, "finality")), (P1, 1));
            assert!(t.obj_now(theirs).chars.has_subtype("Hero"));
            // In combat, on an opponent's turn: it isn't attacking.
            let x = t.battlefield(P1, "Kraven's Cats");
            give(t, x, P0);
            let foe = t.battlefield(P1, "Hill Giant");
            next_main(t, P1);
            attack_n(t, &[foe], 0);
            dying(t, x, 1);
            assert!(t.on_battlefield(x) && !t.g.is_attacking(t.g.current(x)));
            end_combat(t);
            // Gone from the graveyard, it stays there.
            let x = t.battlefield(P0, "Kraven's Cats");
            t.g.destroy(x, None);
            stacked(t, 1, "it died");
            moves(t, x, Zone::Exile);
            assert_eq!(t.zone(x), Zone::Exile);
            // A token doesn't come back.
            let x = arrive_token(t, P0, "Kraven's Cats");
            dying(t, x, 1);
            assert_eq!((t.on_battlefield(x), all_tokens(t, P0).len()), (false, 0));
            unasked(t);
        }),
        // "Whenever an artifact you control is put into a graveyard from the battlefield, if it
        // had counters on it, put those counters on up to one target artifact or creature you
        // control."
        ("Donatello, Mutant Mechanic", |t, n| {
            cr!("603.4", "122.8", "115.1d");
            let d = borrow(t, n);
            let bears = stray(t, "Grizzly Bears");
            let ring = stray(t, "Sol Ring");
            t.battlefield(P0, "Glorious Anthem");
            let mill = t.battlefield(P0, "Millstone");
            let foe = t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Hill Giant");
            let v: Vec<_> = (0..4).map(|_| stray(t, "Millstone")).collect();
            for x in [v[0], v[1], v[3], foe] {
                put(t, x, "charge", 2);
            }
            for x in [v[0], v[3], foe] {
                put(t, x, "+1/+1", 3);
            }
            aim(t, bears);
            dying(t, v[0], 1);
            only_targets_of(t, (0, 1), &[d, bears, ring, mill, v[1], v[2], v[3]]);
            let all = [bears, d, ring, v[1]];
            assert_eq!(cs(t, "charge", all), [2, 0, 0, 2]);
            assert_eq!(cs(t, "+1/+1", all), [3, 0, 0, 0]);
            // No counters, an opponent's, not into a graveyard, not an artifact.
            dying(t, v[2], 0);
            dying(t, foe, 0);
            goes(t, v[3], Zone::Exile, 0);
            // Up to one: none.
            t.answer_targets(P0, &[]);
            dying(t, v[1], 1);
            assert_eq!(cs(t, "charge", [bears, d, ring]), [2, 0, 0]);
            // Another in the same turn.
            let x = t.battlefield(P0, "Millstone");
            put(t, x, "stun", 1);
            aim(t, d);
            dying(t, x, 1);
            assert_eq!(cs(t, "stun", [bears, d, ring]), [0, 1, 0]);
            // In an opponent's turn.
            let x = t.battlefield(P0, "Millstone");
            put(t, x, "charge", 1);
            jump(t, P1);
            aim(t, ring);
            dying(t, x, 1);
            only_targets_of(t, (0, 1), &[d, bears, ring, mill]);
            assert_eq!(cs(t, "charge", [bears, d, ring]), [2, 0, 1]);
            dying(t, bears, 0);
            unasked(t);
        }),
        // "Flying. Whenever another permanent you control leaves the battlefield, if it had
        // counters on it, investigate."
        ("Angelic Sleuth", |t, n| {
            cr!("603.4", "701.16a", "111.10f");
            let s = borrow(t, n);
            let v = [stray(t, "Glorious Anthem"), t.battlefield(P0, "Sol Ring")];
            let bare = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foe = t.battlefield(P1, "Grizzly Bears");
            for x in [s, v[0], v[1], bears, foe] {
                put(t, x, "charge", 1);
            }
            next_main(t, P0);
            tap(t, v[0]);
            t.g.move_object(v[0], Zone::Hand(P1), MoveCause::Effect, None);
            stacked(t, 1, "a permanent with counters left");
            resolve_lent(t, s);
            let clue = "colorless Clue artifact +1";
            only(t, P0, 1, clue, &[]);
            goes(t, v[1], Zone::Exile, 1);
            jump(t, P1);
            dying(t, bears, 1);
            only(t, P0, 3, clue, &[]);
            goes(t, bare, Zone::Hand(P0), 0);
            dying(t, foe, 0);
            goes(t, s, Zone::Exile, 0);
            only(t, P0, 3, clue, &[]);
            unasked(t);
        }),
        // "This Equipment enters with a soul counter on it. Equipped creature gets +1/+1 for each
        // soul counter on this Equipment. Whenever equipped creature dies, put a soul counter on
        // this Equipment."
        ("Malefic Scythe", |t, n| {
            cr!("301.5", "613.4c");
            let e = enters(t, P0, n, 0);
            let other = borrow(t, n);
            let [a, b, c] = ["Grizzly Bears"; 3].map(|x| t.battlefield(P0, x));
            let foe = t.battlefield(P1, "Hill Giant");
            attach(t, e, a);
            dying(t, b, 0);
            dying(t, a, 1);
            assert_eq!(cs(t, "soul", [e, other]), [2, 0]);
            attach(t, e, c);
            assert_eq!(t.pt(c), (4, 4));
            goes(t, c, Zone::Exile, 0);
            attach(t, e, foe);
            dying(t, foe, 1);
            assert_eq!(cs(t, "soul", [e, other]), [3, 0]);
            unasked(t);
        }),
    ]);
}

#[test]
fn a_permanent_enters_and_a_counter_is_put() {
    cr!("603.6a", "603.2");
    cases(&[
        // "Whenever a creature you control enters, scry 1 and put a plan counter on this
        // enchantment."
        ("Political Triumph", |t, n| {
            cr!("701.22a");
            let e = borrow(t, n);
            let a = t.library_top(P0, "Forest");
            scry_away(t, &[a]);
            // (P1 controls the creature too as the ability resolves.)
            lent(t, e, 1, |t| {
                let m = arrive_token(t, P0, "Memnite");
                t.settle();
                give(t, m, P1);
            });
            assert!(at_bottom(t, a));
            assert_eq!((scries(t), t.counters(e, "plan")), (vec![1], 1));
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Forest", 0);
            enters(t, P0, "Memnite", 1);
            assert_eq!((scries(t), t.counters(e, "plan")), (vec![1, 1], 2));
            their_turn(t, |t| {
                enters(t, P0, "Memnite", 1);
            });
            assert_eq!((scries(t), t.counters(e, "plan")), (vec![1, 1, 1], 3));
            assert!(only_p0_looks(t));
            unasked(t);
        }),
        // "Landfall — Whenever a land you control enters, put a charge counter on this artifact."
        ("Weather Maker", |t, n| {
            let e = borrow(t, n);
            let other = t.battlefield(P0, "Sol Ring");
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).unwrap();
            stacked(t, 1, "a land was played");
            t.resolve_all();
            assert_eq!(cs(t, "charge", [e, other]), [1, 0]);
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            jump(t, P1);
            token_enters(t, P0, "Forest", 1);
            enters(t, P0, "Darksteel Citadel", 1);
            assert_eq!(cs(t, "charge", [e, other]), [3, 0]);
            unasked(t);
        }),
        // "Landfall — Whenever a land you control enters, put a quest counter on this enchantment.
        // Then exile cards from the top of your library until you exile a nonland card. You may
        // play that card this turn. If this enchantment has five or more quest counters on it, add
        // {R}{R}."
        ("Exploratory Mission", |t, n| {
            cr!("608.2h", "106.4", "701.18b", "603.6a");
            ruling!(
                "Exploratory Mission",
                "use the number of quest counters it had on it before it left the battlefield"
            );
            ruling!(
                "Exploratory Mission",
                "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control."
            );
            ruling!(
                "Exploratory Mission",
                "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land."
            );
            ruling!(
                "Exploratory Mission",
                "You pay all costs and follow all timing rules for cards played this way."
            );
            let e = borrow(t, n);
            put(t, e, "quest", 3);
            put(t, e, "charge", 5);
            let pool = |t: &TestGame, p| {
                let m = &t.g.player(p).mana_pool;
                (m.total(), m.count(ManaType::R))
            };
            // Whether P0, and P1, can cast it, in any way.
            let can = |t: &mut TestGame, c: ObjectId| {
                let c = t.g.current(c);
                [P0, P1].map(|p| {
                    t.g.turn.priority = Some(p);
                    let v = t.g.legal_actions(p);
                    v.iter()
                        .any(|a| matches!(a, Action::Cast { card, .. } if *card == c))
                })
            };
            // A land token enters.
            let [x, y, z] = ["Swamp", "Volcanic Hammer", "Forest"].map(|c| t.library_top(P0, c));
            let old = have_now(t);
            let plains = arrive_token(t, P0, "Plains");
            stacked(t, 1, "a land token entered");
            resolve_all_lent(t, &[e, plains]);
            assert_eq!(t.counters(e, "quest"), 4);
            assert_eq!(change(t, &old), [[0, 0, -2, 0], [0; 4]]);
            assert_eq!([y, z].map(|c| t.zone(c)), [Zone::Exile; 2]);
            assert!(![y, z].iter().any(|c| t.obj_now(*c).face_down));
            assert_eq!(t.zone(x), Zone::Library(P0));
            assert_eq!([P0, P1].map(|p| pool(t, p)), [(0, 0); 2], "four counters");
            // The sorcery is cast for {1}{R}, and in P0's own turn.
            let snow = t.battlefield(P0, "Snow-Covered Swamp");
            t.lands(P1, "Mountain", 2);
            assert_eq!(can(t, y), [false, false], "no red mana");
            vanish(t, snow);
            let red = t.battlefield(P0, "Mountain");
            jump(t, P1);
            assert_eq!(can(t, y), [false, false]);
            jump(t, P0);
            assert_eq!(can(t, y), [true, false]);
            let hammer = t.g.current(y);
            cast_card_as(t, P0, hammer, CastMethod::Normal, &[pl(P1)], 0);
            assert!(tapped(t, plains) && tapped(t, red));
            t.resolve_all();
            assert_eq!((t.zone(y), t.life(P1)), (GY, 17));
            let forest = t.g.current(z);
            assert!(t.play_land(P0, forest).is_err(), "only the nonland card");
            enters(t, P1, "Plains", 0);
            enters(t, P0, "Sol Ring", 0);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let ashaya = t.battlefield(P0, "Ashaya, Soul of the Wild");
            stacked(t, 0, "a creature became a land");
            assert!(t.obj_now(bears).chars.is_land());
            vanish(t, ashaya);
            // Five counters, in an opponent's turn.
            jump(t, P1);
            let shock = t.library_top(P0, "Shock");
            let old = have_now(t);
            let land = arrive(t, P0, "Plains");
            stacked(t, 1, "a land entered");
            resolve_all_lent(t, &[e, land]);
            assert_eq!(t.counters(e, "quest"), 5);
            assert_eq!(change(t, &old), [[0, 0, -1, 0], [0; 4]]);
            assert_eq!([P0, P1].map(|p| pool(t, p)), [(2, 2), (0, 0)]);
            assert_eq!(can(t, shock), [true, false]);
            t.g.player_mut(P0).mana_pool.empty();
            // Six; the nonland card's back face is a land, which P0 plays. That's a seventh.
            jump(t, P0);
            let pass = "Shatterskull Smashing // Shatterskull, the Hammer Pass";
            let [wolf, smash] = ["Watchwolf", pass].map(|c| t.library_top(P0, c));
            let old = have_now(t);
            enters(t, P0, "Plains", 1);
            assert_eq!((t.counters(e, "quest"), pool(t, P0)), (6, (2, 2)));
            assert_eq!([wolf, smash].map(|c| t.zone(c)), [LIB, Zone::Exile]);
            may(t, true);
            let land = t.g.current(smash);
            t.play_land(P0, land).expect("it may be played as a land");
            stacked(t, 1, "a land was played");
            assert!(t.on_battlefield(smash) && !tapped(t, smash));
            t.resolve_all();
            assert_eq!((t.counters(e, "quest"), pool(t, P0)), (7, (4, 4)));
            assert_eq!(t.zone(wolf), Zone::Exile);
            assert_eq!(change(t, &old), [[-3, 0, -2, 0], NO]);
            t.g.player_mut(P0).mana_pool.empty();
            // It left the battlefield with four counters, or with five.
            vanish(t, e);
            for (k, mana) in [(4, (0, 0)), (5, (2, 2))] {
                let e = borrow(t, n);
                put(t, e, "quest", k);
                t.library_top(P0, "Memnite");
                let old = have_now(t);
                arrive(t, P0, "Plains");
                stacked(t, 1, "a land entered");
                vanish(t, e);
                t.resolve_all();
                assert_eq!(change(t, &old)[0][2], -1, "the Memnite");
                assert_eq!(pool(t, P0), mana, "{k} counters");
                t.g.player_mut(P0).mana_pool.empty();
            }
            // Only that turn, to its end.
            t.battlefield(P0, "Mountain");
            t.advance_to(P0, Step::End);
            assert_eq!(can(t, shock), [true, false]);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(can(t, shock), [false, false]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [1, 0], "to pay 3 life");
        }),
        // "Whenever a nontoken creature you control enters, put a loyalty counter on enchanted
        // planeswalker."
        ("Vivien's Talent", |t, n| {
            cr!("303.4b", "111.1");
            let a = t.battlefield(P0, "Jace Beleren");
            let b = t.battlefield(P0, "Kaito, Cunning Infiltrator");
            let e = borrow(t, n);
            attach(t, e, a);
            enters(t, P0, "Memnite", 1);
            assert_eq!(cs(t, "loyalty", [a, b, e]), [4, 3, 0]);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Sol Ring", 0);
            cast_n(t, P0, "Raise the Alarm", &[], 0);
            t.resolve();
            stacked(t, 0, "two tokens entered");
            assert_eq!(all_tokens(t, P0).len(), 2);
            assert_eq!(cs(t, "loyalty", [a, b, e]), [4, 3, 0]);
            jump(t, P1);
            enters(t, P0, "Grizzly Bears", 1);
            assert_eq!(cs(t, "loyalty", [a, b, e]), [5, 3, 0]);
            unasked(t);
        }),
        // "Whenever a Vehicle you control enters, draw a card if it has flying. Otherwise, put a
        // flying counter on it."
        ("Miles \"Tails\" Prower", |t, n| {
            cr!("608.2c", "122.1b", "608.2h");
            let m = borrow(t, n);
            let old = have_now(t);
            // (P1 controls the Vehicle too as the ability resolves.)
            let a = lent(t, m, 1, |t| {
                let a = arrive_token(t, P0, "Sky Skiff");
                t.settle();
                give(t, a, P1);
                a
            });
            assert_eq!(change(t, &old), [[0, 1, -1, 0], [0; 4]]);
            let b = enters(t, P0, "Cultivator's Caravan", 1);
            assert_eq!(cs(t, "flying", [a, b, m]), [0, 1, 0]);
            assert!(kw(t, b, K::Flying));
            assert_eq!(change(t, &old), [[0, 1, -1, 0], [0; 4]]);
            enters(t, P1, "Sky Skiff", 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Memnite", 0);
            // It has flying as the ability resolves.
            let c = t.enter(P0, "Cultivator's Caravan");
            stacked(t, 1, "a Vehicle entered");
            put(t, c, "flying", 1);
            t.resolve_all();
            assert_eq!(change(t, &old), [[0, 2, -2, 0], [0; 4]]);
            assert_eq!(t.counters(c, "flying"), 1);
            jump(t, P1);
            enters(t, P0, "Sky Skiff", 1);
            assert_eq!(change(t, &old), [[0, 3, -3, 0], [0; 4]]);
            unasked(t);
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room,
        // put a possession counter on this creature."
        ("Unwilling Vessel", |t, n| {
            cr!("709.5i", "207.2c");
            ruling!(
                "Unwilling Vessel",
                "triggers when a door becomes unlocked and the other door of that Room is already unlocked"
            );
            ruling!(
                "Unwilling Vessel",
                "enters at the same time as one or more enchantments, its ability will trigger for each"
            );
            let v = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            enters(t, P0, "Glorious Anthem", 1);
            assert_eq!(cs(t, "possession", [v, bears]), [1, 0]);
            enters(t, P1, "Glorious Anthem", 0);
            enters(t, P0, "Sol Ring", 0);
            let room = t.battlefield(P0, "Painter's Studio // Defaced Gallery");
            unlock_n(t, P0, room, 1, "Mountain", 0);
            t.lands(P0, "Mountain", 3);
            // (The other door's own ability triggers too.)
            let a = SpecialAction::Other {
                name: format!("{}{}", mtg_engine::rooms::UNLOCK_ACTION, 0),
                obj: Some(room),
            };
            special_n(t, P0, a, 2);
            assert_eq!(on_stack_from(t, v), 1);
            t.resolve_all();
            assert_eq!(cs(t, "possession", [v, bears]), [2, 0]);
            // An opponent fully unlocks theirs.
            let room = t.battlefield(P1, "Painter's Studio // Defaced Gallery");
            jump(t, P1);
            unlock_n(t, P1, room, 0, "Mountain", 1);
            unlock_n(t, P1, room, 1, "Mountain", 0);
            assert_eq!(t.counters(v, "possession"), 2);
            token_enters(t, P0, "Intangible Virtue", 1);
            jump(t, P0);
            vanish(t, v);
            let c = together(t, &[n, "Glorious Anthem", "Intangible Virtue"], 2);
            assert_eq!(t.counters(c[0], "possession"), 2);
            unasked(t);
        }),
    ]);
}

#[test]
fn a_permanent_is_tapped_or_a_card_discarded_cycled_or_sacrificed() {
    cr!("603.2", "122.1");
    cases(&[
        // "Whenever a creature or land becomes tapped, put an hourglass counter on it."
        ("Temporal Distortion", |t, n| {
            cr!("603.2e", "701.26a");
            let e = borrow(t, n);
            let l = arrive_token(t, P1, "Forest");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = arrive_token(t, P1, "Grizzly Bears");
            let bot = t.battlefield(P0, "Memnite");
            let ring = t.battlefield(P0, "Sol Ring");
            let forest = t.battlefield(P0, "Forest");
            let all = [l, mine, theirs, bot, ring, e];
            act(t, P1, l, "add {g}", &[]).unwrap();
            stacked(t, 1, "a land was tapped for mana");
            t.resolve_all();
            assert_eq!(cs(t, "hourglass", all), [1, 0, 0, 0, 0, 0]);
            for (x, k) in [
                (mine, 1),
                (theirs, 1),
                (bot, 1),
                (ring, 0),
                (mine, 0),
                (forest, 1),
            ] {
                t.g.tap(x);
                stacked(t, k, "something was tapped");
                t.resolve_all();
            }
            assert_eq!(cs(t, "hourglass", all), [1, 1, 1, 1, 0, 0]);
            assert_eq!(t.counters(forest, "hourglass"), 1);
            // It enters tapped.
            let v = enters(t, P0, "Bottomless Vault", 0);
            assert!(tapped(t, v));
            t.g.untap(mine);
            stacked(t, 0, "untapped");
            unasked(t);
        }),
        // "Enchant creature. Whenever a player cycles a card, put a plague counter on this Aura.
        // Enchanted creature gets -1/-1 for each plague counter on this Aura."
        ("Withering Hex", |t, n| {
            cr!("702.29c", "702.29f", "613.4c");
            let w = t.battlefield(P1, "Craw Wurm");
            let e = borrow(t, n);
            attach(t, e, w);
            cycle(t, "Barren Moor", &["Swamp"]);
            stacked(t, 2, "P0 cycled a card");
            t.resolve_all();
            assert_eq!((cs(t, "plague", [e, w]), t.pt(w)), ([1, 0], (5, 3)));
            t.lands(P1, "Island", 2);
            let c = t.hand(P1, "Shoreline Ranger");
            act(t, P1, c, "cycling", &[]).unwrap();
            stacked(t, 2, "P1 cycled a card");
            t.resolve_all();
            assert_eq!((cs(t, "plague", [e, w]), t.pt(w)), ([2, 0], (4, 2)));
            discards_plainly(t, "Barren Moor");
            cycle(t, "Miscalculation", &["Island", "Island"]);
            stacked(t, 2, "P0 cycled an instant card");
            t.resolve_all();
            assert_eq!(t.counters(e, "plague"), 3);
            unasked(t);
        }),
        // "Whenever an opponent discards a card, you may put a quest counter on this enchantment."
        ("Quest for the Nihil Stone", |t, n| {
            cr!("603.5", "701.9a");
            let e = borrow(t, n);
            let [a, b, c, d] = ["Forest", "Shock", "Memnite", "Divination"].map(|x| t.hand(P1, x));
            let mine = t.hand(P0, "Forest");
            may(t, true);
            discards_n(t, P1, &[a], 1);
            assert_eq!(t.counters(e, "quest"), 1);
            may(t, false);
            t.g.discard(P1, b, None);
            stacked(t, 1, "P1 discarded a card");
            resolve_lent(t, e);
            assert_eq!(t.counters(e, "quest"), 1);
            may(t, true);
            may(t, true);
            discards_n(t, P1, &[c, d], 2);
            assert_eq!(t.counters(e, "quest"), 3);
            discards_n(t, P0, &[mine], 0);
            let x = t.hand(P1, "Forest");
            jump(t, P1);
            may(t, true);
            discards_n(t, P1, &[x], 1);
            assert_eq!(t.counters(e, "quest"), 4);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [5, 0]);
        }),
        // "Whenever an opponent sacrifices a noncreature token, that player gets two poison
        // counters."
        ("Bloodroot Apothecary", |_, n| {
            cr!("122.1f", "701.21a", "111.1");
            let t = &mut TestGame::new(3);
            borrow(t, n);
            for p in [P0, P1, P2] {
                // "Create a Treasure token."
                jump(t, p);
                cast_resolve(t, p, "Strike It Rich", &[]);
                soldiers(t, p);
            }
            jump(t, P0);
            let of = |t: &TestGame, p, creature: bool| {
                let v = all_tokens(t, p).into_iter();
                let mut v = v.filter(|x| t.obj_now(*x).is_creature() == creature);
                v.next().unwrap()
            };
            let ring = t.battlefield(P2, "Sol Ring");
            sacs(t, P2, ring, 0);
            let s = of(t, P2, true);
            sacs(t, P2, s, 0);
            let mine = of(t, P0, false);
            sacs(t, P0, mine, 0);
            let k = of(t, P1, false);
            dying(t, k, 0);
            assert_eq!([P0, P1, P2].map(|p| poison(t, p)), [0; 3]);
            let k = of(t, P2, false);
            sacs(t, P2, k, 1);
            assert_eq!([P0, P1, P2].map(|p| poison(t, p)), [0, 0, 2]);
            jump(t, P1);
            cast_resolve(t, P1, "Strike It Rich", &[]);
            let k = of(t, P1, false);
            sacs(t, P1, k, 1);
            assert_eq!([P0, P1, P2].map(|p| poison(t, p)), [0, 2, 2]);
            unasked(t);
        }),
        // "Whenever one or more permanent cards are put into your graveyard from anywhere while
        // this creature has a -1/-1 counter on it, remove a -1/-1 counter from this creature."
        ("Moonshadow", |t, n| {
            cr!("603.2c", "110.4a", "111.7");
            let m = enters(t, P0, n, 0);
            assert_eq!((t.counters(m, "-1/-1"), t.pt(m)), (6, (1, 1)));
            // (Those stay with it: they aren't +1/+1 counters.)
            put(t, m, "+2/+2", 1);
            let bears = t.battlefield(P0, "Grizzly Bears");
            put(t, bears, "-1/-1", 1);
            put(t, m, "charge", 1);
            jump(t, P1);
            dying(t, bears, 1);
            jump(t, P0);
            assert_eq!(t.counters(m, "charge"), 1);
            assert_eq!(cs(t, "+2/+2", [m, bears]), [1, 0]);
            assert_eq!((t.counters(m, "-1/-1"), t.pt(m)), (5, (4, 4)));
            // From a hand and a library; several at once.
            let [a, b, s] = ["Forest", "Sol Ring", "Shock"].map(|c| t.hand(P0, c));
            discards_n(t, P0, &[a, b], 1);
            assert_eq!(t.counters(m, "-1/-1"), 4);
            discards_n(t, P0, &[s], 0);
            t.library_top(P0, "Glorious Anthem");
            t.library_top(P0, "Shock");
            t.g.mill(P0, 1);
            stacked(t, 0, "an instant card");
            t.g.mill(P0, 1);
            stacked(t, 1, "an enchantment card");
            t.resolve_all();
            assert_eq!(t.counters(m, "-1/-1"), 3);
            // Permanent cards that go elsewhere.
            let [x, y, z] = ["Forest"; 3].map(|c| t.library_top(P0, c));
            for (x, to) in [
                (z, Zone::Exile),
                (y, HAND),
                (x, Zone::Battlefield),
                (y, LIB),
            ] {
                goes(t, x, to, 0);
            }
            // A token isn't a card; an opponent's graveyard.
            let k = soldiers(t, P0)[0];
            dying(t, k, 0);
            let f = t.hand(P1, "Forest");
            discards_n(t, P1, &[f], 0);
            assert_eq!(t.counters(m, "-1/-1"), 3);
            // Without a -1/-1 counter.
            t.g.objects[m.0 as usize].counters.clear();
            t.g.recompute();
            put(t, m, "charge", 1);
            let [f, g] = ["Forest"; 2].map(|c| t.hand(P0, c));
            discards_n(t, P0, &[f], 0);
            put(t, m, "-1/-1", 1);
            discards_n(t, P0, &[g], 1);
            assert_eq!((t.counters(m, "-1/-1"), t.counters(m, "charge")), (0, 1));
            unasked(t);
        }),
    ]);
}

#[test]
fn creatures_deal_combat_damage_and_counters_are_put() {
    cr!("603.2", "510.2", "122.1");
    cases(&[
        // "Whenever a creature you control deals combat damage to a player, put a loyalty counter
        // on Kaito."
        ("Kaito, Cunning Infiltrator", |t, n| {
            cr!("306.5b", "120.3c");
            let k = borrow(t, n);
            let jace = t.battlefield(P0, "Jace Beleren");
            let theirs = t.battlefield(P1, "Jace Beleren");
            let [b, c] = ["Grizzly Bears"; 2].map(|x| t.battlefield(P0, x));
            let a = stray(t, "Grizzly Bears");
            untap(t, a);
            let wall = t.battlefield(P1, "Kraken Hatchling");
            let foe = t.battlefield(P1, "Hill Giant");
            strikes(t, P1, &[a, b], 2);
            t.resolve_all();
            end_combat(t);
            assert_eq!(cs(t, "loyalty", [k, jace, theirs]), [5, 3, 3]);
            pings_n(t, a, pl(P1), 0);
            next_main(t, P0);
            blocked_quietly(t, a, wall);
            attack_as(t, &[(c, obj(theirs))], 0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 0, "combat damage to a planeswalker");
            end_combat(t);
            assert_eq!(t.counters(theirs, "loyalty"), 1);
            p1_strikes_quietly(t, foe);
            assert_eq!(t.counters(k, "loyalty"), 5);
            hits_you(t, a, 1);
            t.resolve_all();
            assert_eq!(t.counters(k, "loyalty"), 6);
            // "Equip planeswalker {1}. Equipped permanent isn't a planeswalker and is a creature in
            // addition to its other types.": it's a creature you control itself.
            let gift = t.battlefield(P0, "Luxior, Giada's Gift");
            t.battlefield(P0, "Wastes");
            next_main(t, P0);
            t.activate(P0, gift, 0, &[obj(k)]).unwrap();
            t.resolve_all();
            strikes(t, P1, &[k], 1);
            t.resolve_all();
            assert_eq!(t.counters(k, "loyalty"), 7);
            unasked(t);
        }),
        // "Whenever one or more creatures deal combat damage to you while you're the monarch, tap
        // those creatures and put a stun counter on each of them."
        ("Tamiyo, Upriser Crowned", |_, n| {
            cr!("603.2c", "726.2", "122.1d");
            let t = &mut TestGame::new(3);
            let tam = borrow(t, n);
            let [b, c, d, idle] = ["Alpine Watchdog"; 4].map(|x| t.battlefield(P1, x));
            let a = arrive_token(t, P1, "Alpine Watchdog");
            t.g.objects[a.0 as usize].summoning_sick = false;
            let wall = t.battlefield(P0, "Kraken Hatchling");
            // Nobody is the monarch.
            jump(t, P1);
            attack_as(t, &[(a, pl(P0))], 0);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 0, "you aren't the monarch");
            end_combat(t);
            mtg_engine::designations::become_monarch(&mut t.g, P0);
            next_main(t, P1);
            attack_as(t, &[(a, pl(P0)), (b, pl(P0)), (c, pl(P2)), (d, pl(P0))], 0);
            block_n(t, &[(wall, d)], 0);
            t.advance_to(P1, Step::CombatDamage);
            // (And the monarch's own ability, once for each of the two.)
            stacked(t, 3, "two creatures dealt combat damage");
            assert_eq!(on_stack_from(t, tam), 1);
            t.resolve_all();
            let all = [a, b, c, d, idle, wall, tam];
            let two = [true, true, false, false, false, false, false];
            assert_eq!(all.map(|x| tapped(t, x)), two);
            assert_eq!(cs(t, "stun", all), [1, 1, 0, 0, 0, 0, 0]);
            assert_eq!(t.g.monarch, Some(P1));
            // Again in the same turn.
            mtg_engine::designations::become_monarch(&mut t.g, P0);
            again(t, idle);
            attack_as(t, &[(idle, pl(P0))], 0);
            t.advance_to(P1, Step::CombatDamage);
            stacked(t, 2, "a creature dealt combat damage");
            t.resolve_all();
            assert_eq!(t.counters(idle, "stun"), 1);
            // Noncombat damage; and an opponent is the monarch.
            next_main(t, P2);
            let foe = t.battlefield(P2, "Alpine Watchdog");
            attack_as(t, &[(foe, pl(P0))], 0);
            t.advance_to(P2, Step::CombatDamage);
            stacked(t, 0, "you aren't the monarch");
            end_combat(t);
            mtg_engine::designations::become_monarch(&mut t.g, P0);
            pings_n(t, foe, pl(P0), 0);
            assert_eq!(t.counters(foe, "stun"), 0);
            // It's one of those creatures itself. (And the monarch's own ability triggers.)
            hits_you(t, tam, 2);
            assert_eq!(on_stack_from(t, tam), 1);
            t.resolve_all();
            assert_eq!((tapped(t, tam), t.counters(tam, "stun")), (true, 1));
            unasked(t);
        }),
    ]);
}

#[test]
fn a_spell_is_cast_and_a_counter_is_put() {
    cr!("601.2i", "603.2", "122.1");
    cases(&[
        // "Whenever you cast a noncreature spell, put a quest counter on this enchantment. Draw a
        // card. Then discard a card unless this enchantment has three or more quest counters on
        // it."
        ("Anthropological Mission", |t, n| {
            cr!("608.2c", "608.2h", "701.9b");
            ruling!(
                "Anthropological Mission",
                "Anthropological Mission's ability resolves before the spell that caused it to trigger"
            );
            ruling!(
                "Anthropological Mission",
                "use the number of quest counters it had on it before it left the battlefield"
            );
            let e = borrow(t, n);
            put(t, e, "quest", 1);
            let kept = t.hand(P0, "Divination");
            t.hand(P1, "Shock");
            let drawn = t.library_top(P0, "Forest");
            // (The spell is P1's card.)
            let s = cast_theirs(t, "Sol Ring", &[], 1);
            let old = have_now(t);
            t.answer_choose_moved(P0, &[obj(kept)]);
            // (P1 controls both as the ability resolves.)
            [s, e].iter().for_each(|x| hand_over(t, *x, P1));
            t.resolve();
            [s, e].iter().for_each(|x| hand_over(t, *x, P0));
            assert_eq!(t.stack_len(), 1, "before the spell");
            assert_eq!(t.counters(e, "quest"), 2);
            assert_eq!(change(t, &old), [[0, 0, -1, 1], [0; 4]]);
            assert!(exactly(
                &last_offered(t),
                &[obj(kept), obj(t.g.current(drawn))]
            ));
            assert_eq!(t.zone(kept), Zone::Graveyard(P0));
            t.resolve_all();
            casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Sol Ring", &[], 0);
            // It left the battlefield with two counters.
            let mut f = fork(t);
            cast_n(&mut f, P0, "Sol Ring", &[], 1);
            vanish(&mut f, e);
            let old = have_now(&f);
            f.resolve();
            assert_eq!(change(&f, &old), [[0, 0, -1, 1], [0; 4]]);
            // The third counter.
            cast_n(t, P0, "Sol Ring", &[], 1);
            let old = have_now(t);
            t.resolve();
            assert_eq!(t.counters(e, "quest"), 3);
            assert_eq!(change(t, &old), [[0, 1, -1, 0], [0; 4]]);
            // The fourth; other counters don't count; in an opponent's turn.
            t.resolve_all();
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            let old = have_now(t);
            t.resolve();
            assert_eq!(change(t, &old), [[0, 1, -1, 0], [0; 4]]);
            t.resolve_all();
            let c = &mut t.g.objects[e.0 as usize].counters;
            c.insert("quest".into(), 0);
            c.insert("charge".into(), 5);
            jump(t, P1);
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            let old = have_now(t);
            t.resolve();
            assert_eq!(change(t, &old), [[0, 0, -1, 1], [0; 4]]);
            assert_eq!(last_asked(t), P0);
            unasked(t);
        }),
    ]);
}
