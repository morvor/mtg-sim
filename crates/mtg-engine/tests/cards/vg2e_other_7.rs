//! verified-gap-2 (chunk E): activated abilities that transform their permanent, copy a
//! spell or ability, or make creatures fight. Each row checks the face that's up and its
//! characteristics after transforming (CR 701.27a, 712), the copy's effect (CR 707.10) and
//! the original's, the fight damage both ways (CR 701.14a), the decoys of each target
//! restriction, and each cost, cost reduction and activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Asserts `id` is transformed (its back face up) and named `name`.
fn transformed_to(t: &TestGame, id: ObjectId, name: &str) {
    assert!(
        mtg_engine::transform_rules::is_transformed(&t.g, id),
        "{} transformed",
        t.obj_now(id).chars.name
    );
    assert_eq!(t.obj_now(id).chars.name, name);
}

/// Asserts `id` is still transformed into `name` on the next turn: transforming has no
/// duration (CR 701.27a).
fn stays_transformed(t: &mut TestGame, id: ObjectId, name: &str) {
    next_turn(t);
    transformed_to(t, id, name);
}

#[test]
fn vg2e_transform_self() {
    cr!("602.2", "701.27a", "712.6d");
    let rows: &[Row] = &[
        (
            "Balamb Garden, SeeD Academy // Balamb Garden, Airborne",
            || {
                // "{5}{G}{U}, {T}: Transform this land. This ability costs {1} less to activate
                // for each other Town you control." With another Town (tapped): {4}{G}{U}; with
                // none (P1's doesn't count), six mana isn't enough.
                let mut t = TestGame::new(2);
                let s = t.battlefield(P0, "Balamb Garden, SeeD Academy // Balamb Garden, Airborne");
                pay(&mut t, P0, "4GU");
                t.battlefield(P1, "Balamb Garden, SeeD Academy // Balamb Garden, Airborne");
                assert!(
                    refused(&mut t, P0, s, "transform", &[]),
                    "no other Town of P0's"
                );
                let other =
                    t.battlefield(P0, "Balamb Garden, SeeD Academy // Balamb Garden, Airborne");
                tap1(&mut t, other);
                run(&mut t, P0, s, "transform", &[]);
                transformed_to(&t, s, "Balamb Garden, Airborne");
                assert!(t.obj_now(s).chars.is(CardType::Artifact));
                assert!(t.obj_now(s).has_keyword(K::Flying));
                stays_transformed(&mut t, s, "Balamb Garden, Airborne");
            },
        ),
        ("Pious Evangel // Wayward Disciple", || {
            // "{2}, {T}, Sacrifice another permanent: Transform this creature." The Evangel
            // itself and P1's permanent can't be sacrificed.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Pious Evangel // Wayward Disciple");
            pay(&mut t, P0, "2");
            let f = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[f]);
            run(&mut t, P0, s, "transform", &[]);
            chose_among_moved(&t, f, &[f], &[s, theirs]);
            transformed_to(&t, s, "Wayward Disciple");
            assert_eq!(t.pt(s), (2, 4));
            stays_transformed(&mut t, s, "Wayward Disciple");
        }),
        ("Ravenous Demon // Archdemon of Greed", || {
            // "Sacrifice a Human: Transform this creature. Activate only as a sorcery." A
            // non-Human can't be sacrificed; refused on P1's turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ravenous Demon // Archdemon of Greed");
            let h = t.battlefield(P0, "Soul Warden");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "sacrifice a human", &[]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            choose(&mut t, P0, &[h]);
            run(&mut t, P0, s, "sacrifice a human", &[]);
            chose_among_moved(&t, h, &[h], &[b, s]);
            transformed_to(&t, s, "Archdemon of Greed");
            assert_eq!(t.pt(s), (9, 9));
            stays_transformed(&mut t, s, "Archdemon of Greed");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Ravenous Demon // Archdemon of Greed");
            t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "sacrifice a human", &[]), "no Human");
        }),
        ("Mystic Skull // Mystic Monstrosity", || {
            // "{5}, {T}: Transform this artifact." A 5/6 artifact creature.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mystic Skull // Mystic Monstrosity");
            pay(&mut t, P0, "5");
            run(&mut t, P0, s, "{5}, {t}: transform", &[]);
            transformed_to(&t, s, "Mystic Monstrosity");
            assert_eq!(t.pt(s), (5, 6));
            stays_transformed(&mut t, s, "Mystic Monstrosity");
        }),
        (
            "Ojer Kaslem, Deepest Growth // Temple of Cultivation",
            || {
                // Temple of Cultivation: "{2}{G}, {T}: Transform this land. Activate only if you
                // control ten or more permanents and only as a sorcery." Nine (and P1's): refused;
                // ten (the Temple counts): it transforms; refused on P1's turn.
                let mut t = TestGame::new(2);
                let s = back_face(
                    &mut t,
                    P0,
                    "Ojer Kaslem, Deepest Growth // Temple of Cultivation",
                );
                pay(&mut t, P0, "2G");
                for _ in 0..5 {
                    t.battlefield(P0, "Mind Stone");
                }
                for _ in 0..3 {
                    t.battlefield(P1, "Mind Stone");
                }
                assert!(refused(&mut t, P0, s, "transform", &[]), "nine permanents");
                t.battlefield(P0, "Mind Stone");
                t.set_step(P1, Step::PrecombatMain);
                assert!(
                    refused(&mut t, P0, s, "transform", &[]),
                    "only as a sorcery"
                );
                t.set_step(P0, Step::PrecombatMain);
                run(&mut t, P0, s, "transform", &[]);
                assert_eq!(t.obj_now(s).chars.name, "Ojer Kaslem, Deepest Growth");
                assert_eq!(t.pt(s), (6, 5));
                next_turn(&mut t);
                assert_eq!(
                    t.obj_now(s).chars.name,
                    "Ojer Kaslem, Deepest Growth",
                    "still"
                );
            },
        ),
        ("Bloodline Keeper // Lord of Lineage", || {
            // "{B}: Transform this creature. Activate only if you control five or more
            // Vampires." Four (the Keeper counts; P1's don't): refused; five: it transforms.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Bloodline Keeper // Lord of Lineage");
            pay(&mut t, P0, "B");
            for _ in 0..3 {
                t.battlefield(P0, "Vampire Nighthawk");
            }
            t.battlefield(P1, "Vampire Nighthawk");
            t.battlefield(P0, "Grizzly Bears");
            assert!(refused(&mut t, P0, s, "transform", &[]), "four Vampires");
            t.battlefield(P0, "Blood Artist");
            run(&mut t, P0, s, "transform", &[]);
            transformed_to(&t, s, "Lord of Lineage");
            assert_eq!(t.pt(s), (5, 5));
            stays_transformed(&mut t, s, "Lord of Lineage");
        }),
        ("Restless Bloodseeker // Bloodsoaked Reveler", || {
            // "Sacrifice two Blood tokens: Transform this creature. Activate only as a
            // sorcery." One Blood and a Food can't pay.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Restless Bloodseeker // Bloodsoaked Reveler");
            let b1 = predef(&mut t, P0, "Blood");
            let food = predef(&mut t, P0, "Food");
            assert!(refused(&mut t, P0, s, "two blood tokens", &[]), "one Blood");
            let b2 = predef(&mut t, P0, "Blood");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "two blood tokens", &[]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            run(&mut t, P0, s, "two blood tokens", &[]);
            transformed_to(&t, s, "Bloodsoaked Reveler");
            assert_eq!(t.pt(s), (3, 3));
            token_gone(&t, b1);
            token_gone(&t, b2);
            assert!(t.on_battlefield(food));
            stays_transformed(&mut t, s, "Bloodsoaked Reveler");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_copy_spell_or_ability() {
    cr!("602.2", "707.10", "707.10c", "115.1c");
    let rows: &[Row] = &[
        ("Slick Imitator", || {
            // "Max speed — {1}, Sacrifice this creature: Copy target spell you control. You
            // may choose new targets for the copy." Without max speed it has no such
            // ability; with it, P0's Shock is copied (new target declined): P1 takes 4. P1's
            // spell isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Slick Imitator");
            pay(&mut t, P0, "1");
            let shock = super::vg1b_common::pay(&mut t, P0, "Shock");
            let sp = t.cast(P0, shock).target(P1).go();
            t.g.players[0].speed = Some(3);
            assert!(
                super::structure_activated_2::lacks(&mut t, s, "copy target spell"),
                "speed 3"
            );
            t.g.players[0].speed = Some(4);
            t.g.recompute();
            let theirs = super::vg1b_common::pay(&mut t, P1, "Lightning Bolt");
            let bolt = t.cast(P1, theirs).target(P1).go();
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "copy target spell", &[ob(sp)]).unwrap();
            offers(&t, P0, &[sp], &[bolt]);
            t.resolve_all();
            assert_eq!(t.life(P1), 13, "two Shocks and P1's own Bolt");
            assert!(t.in_graveyard(P0, "Slick Imitator"), "sacrificed");
        }),
        ("Izzet Guildmage", || {
            // "{2}{R}: Copy target sorcery spell you control with mana value 2 or less. You
            // may choose new targets for the copy." Flame Slash (mana value 1) is copied with
            // a new target, or with the same one (new targets declined); an instant isn't
            // offered; Divination (mana value 3) and P1's sorcery aren't either.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Izzet Guildmage");
            pay(&mut t, P0, "2R");
            let a = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P1, "Craw Wurm");
            let slash = super::vg1b_common::pay(&mut t, P0, "Flame Slash");
            let sp = t.cast(P0, slash).target(a).go();
            let shock = super::vg1b_common::pay(&mut t, P0, "Shock");
            let sh = t.cast(P0, shock).target(P1).go();
            act(&mut t, P0, s, "sorcery spell", &[ob(sp)]).unwrap();
            offers(&t, P0, &[sp], &[sh]);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[ob(b)]);
            t.resolve_all();
            assert!(
                t.in_graveyard(P1, "Craw Wurm"),
                "the copy's 4 to the new target"
            );
            assert_eq!(marked(&t, a), 4, "the original's 4");
            // New targets declined: the copy's 4 to the same creature.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Izzet Guildmage");
            pay(&mut t, P0, "2R");
            let a = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P1, "Craw Wurm");
            let slash = super::vg1b_common::pay(&mut t, P0, "Flame Slash");
            let sp = t.cast(P0, slash).target(a).go();
            act(&mut t, P0, s, "sorcery spell", &[ob(sp)]).unwrap();
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(marked(&t, a), 8, "the copy's 4 and the original's 4");
            assert_eq!(marked(&t, b), 0);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Izzet Guildmage");
            pay(&mut t, P0, "2R");
            let div = super::vg1b_common::pay(&mut t, P0, "Divination");
            let d = t.cast(P0, div).go();
            assert!(
                refused(&mut t, P0, s, "sorcery spell", &[ob(d)]),
                "mana value 3"
            );
            // P1's sorcery (on P1's turn) isn't P0's.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Izzet Guildmage");
            pay(&mut t, P0, "2R");
            let a = t.battlefield(P0, "Ancient Brontodon");
            let sp = p1_casts(&mut t, "Flame Slash", &[ob(a)]);
            assert!(
                refused(&mut t, P0, s, "sorcery spell", &[ob(sp)]),
                "P1's spell"
            );
        }),
        ("Echo, Perceptive Prodigy", || {
            // "{1}, {T}: Copy target activated or triggered ability you control from a
            // creature source. You may choose new targets for the copy." The Sorcerer's
            // ability is copied (same target): P1 takes 2. A noncreature's ability and P1's
            // creature's aren't offered. The triggered half: Elvish Visionary's "draw a card"
            // is copied; an artifact's trigger (Prophetic Prism's) isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Echo, Perceptive Prodigy");
            pay(&mut t, P0, "1");
            let sorc = t.battlefield(P0, "Prodigal Sorcerer");
            let rod = t.battlefield(P0, "Rod of Ruin");
            pay(&mut t, P0, "3");
            let theirs = t.battlefield(P1, "Prodigal Sorcerer");
            let a1 = act(&mut t, P0, sorc, "1 damage", &[pl(P1)])
                .unwrap()
                .unwrap();
            let a2 = act(&mut t, P0, rod, "1 damage", &[pl(P1)])
                .unwrap()
                .unwrap();
            let a3 = act(&mut t, P1, theirs, "1 damage", &[pl(P1)])
                .unwrap()
                .unwrap();
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "copy target activated", &[ob(a1)]).unwrap();
            offers(&t, P0, &[a1], &[a2, a3]);
            t.resolve_all();
            assert_eq!(
                t.life(P1),
                16,
                "the copy, the Sorcerer, the Rod and P1's Sorcerer"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Echo, Perceptive Prodigy");
            pay(&mut t, P0, "1");
            let v = super::vg1b_common::pay(&mut t, P0, "Elvish Visionary");
            t.cast(P0, v).go();
            t.resolve();
            let trig = *t.g.stack.last().expect("the Visionary's trigger");
            t.enter(P0, "Prophetic Prism");
            t.settle();
            let prism_trig = *t.g.stack.last().expect("the Prism's trigger");
            assert_ne!(trig, prism_trig);
            let hand = t.hand_size(P0);
            t.answer_yes(P0, false);
            act(&mut t, P0, s, "copy target activated", &[ob(trig)]).unwrap();
            offers(&t, P0, &[trig], &[prism_trig]);
            t.resolve_all();
            assert_eq!(
                t.hand_size(P0),
                hand + 3,
                "the copy, the Visionary and the Prism"
            );
        }),
        ("Loki Laufeyson", || {
            // "{1}, {T}: When you next cast an instant or sorcery spell with mana value less
            // than or equal to Loki's power this turn, copy that spell. You may choose new
            // targets for the copy." Loki is 2/1: Divination (3) isn't copied; the next
            // Shock is; the Shock after that isn't. Another game: a creature spell (Grizzly
            // Bears, 2) isn't copied; Night's Whisper (a sorcery, 2: Loki's power, not his
            // toughness) is.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Loki Laufeyson");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "when you next cast", &[]);
            let div = super::vg1b_common::pay(&mut t, P0, "Divination");
            t.cast(P0, div).go();
            t.resolve_all();
            hands(&t, &[2, 0]);
            let shock = super::vg1b_common::pay(&mut t, P0, "Shock");
            t.answer_yes(P0, false);
            t.cast(P0, shock).target(P1).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 16, "copied");
            let shock = super::vg1b_common::pay(&mut t, P0, "Shock");
            t.cast(P0, shock).target(P1).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 14, "only the next one");
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Loki Laufeyson");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "when you next cast", &[]);
            let bears = super::vg1b_common::pay(&mut t, P0, "Grizzly Bears");
            t.cast(P0, bears).go();
            t.resolve_all();
            assert_eq!(
                t.named_on_battlefield("Grizzly Bears").len(),
                1,
                "not copied"
            );
            let w = super::vg1b_common::pay(&mut t, P0, "Night's Whisper");
            t.answer_yes(P0, false);
            t.cast(P0, w).go();
            t.resolve_all();
            hands(&t, &[4, 0]);
            assert_eq!(t.life(P0), 16, "copied: four cards, 4 life");
            // Activated on one turn, it doesn't copy a spell cast on the next.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Loki Laufeyson");
            pay(&mut t, P0, "1");
            run(&mut t, P0, s, "when you next cast", &[]);
            p0_next_main(&mut t);
            let shock = super::vg1b_common::pay(&mut t, P0, "Shock");
            t.answer_yes(P0, false);
            t.cast(P0, shock).target(P1).go();
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "this turn only");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_fight() {
    cr!("602.2", "701.14a", "115.1c");
    let rows: &[Row] = &[
        ("Daybreak Ranger // Nightfall Predator", || {
            // Nightfall Predator: "{R}, {T}: This creature fights target creature." The 4/4
            // and P1's 3/3 deal each other damage; a noncreature isn't offered.
            let mut t = TestGame::new(2);
            let s = back_face(&mut t, P0, "Daybreak Ranger // Nightfall Predator");
            pay(&mut t, P0, "R");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "fights target creature", &[ob(g)]).unwrap();
            offers(&t, P0, &[g], &[stone]);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Hill Giant"), "4 damage");
            assert_eq!(marked(&t, s), 3, "3 damage back");
        }),
        ("Wayta, Trainer Prodigy", || {
            // "{2}{G}, {T}: Target creature you control fights another target creature. This
            // ability costs {2} less to activate if it targets two creatures you control."
            // Against P1's creature: {2}{G}; against P0's own: {G}. The first target must be
            // P0's; the second can't be the first; noncreatures aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wayta, Trainer Prodigy");
            pay(&mut t, P0, "2G");
            let w = t.battlefield(P0, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Mind Stone");
            let theirs = t.battlefield(P1, "Mind Stone");
            act(&mut t, P0, s, "fights another target", &[ob(w), ob(g)]).unwrap();
            let asks = target_choices(&t, P0);
            assert!(
                asks[0].contains(&ob(w)) && !asks[0].contains(&ob(g)),
                "you control"
            );
            assert!(
                asks[1].contains(&ob(g)) && !asks[1].contains(&ob(w)),
                "another"
            );
            assert!(
                !asks[0].contains(&ob(mine)) && !asks[1].contains(&ob(theirs)),
                "creatures"
            );
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Hill Giant"));
            assert_eq!(marked(&t, w), 3);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Wayta, Trainer Prodigy");
            let l = pay(&mut t, P0, "G");
            let w = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "fights another", &[ob(w), ob(g)]),
                "{{2}}{{G}}"
            );
            run(&mut t, P0, s, "fights another", &[ob(w), ob(b)]);
            assert!(all_tapped(&t, &l), "{{G}} for two of P0's");
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            assert_eq!(marked(&t, w), 2);
        }),
        ("Tovolar's Huntmaster // Tovolar's Packleader", || {
            // Packleader: "{2}{G}{G}: Another target Wolf or Werewolf you control fights
            // target creature you don't control." Each of Wolf and Werewolf; not itself, not
            // a non-Wolf, not P1's Wolf; the second target isn't P0's or a noncreature.
            for werewolf in [false, true] {
                let mut t = TestGame::new(2);
                let s = back_face(&mut t, P0, "Tovolar's Huntmaster // Tovolar's Packleader");
                pay(&mut t, P0, "2GG");
                let wolf = t.battlefield(P0, "Wolfir Avenger");
                let ww = t.battlefield(P0, "Tovolar's Huntmaster // Tovolar's Packleader");
                let b = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Wolfir Avenger");
                let g = t.battlefield(P1, "Savannah Lions");
                let stone = t.battlefield(P1, "Mind Stone");
                let f = if werewolf { ww } else { wolf };
                act(&mut t, P0, s, "wolf or werewolf", &[ob(f), ob(g)]).unwrap();
                let asks = target_choices(&t, P0);
                assert!(asks[0].contains(&ob(wolf)) && asks[0].contains(&ob(ww)));
                for n in [s, b, theirs] {
                    assert!(!asks[0].contains(&ob(n)), "first target");
                }
                assert!(asks[1].contains(&ob(g)) && asks[1].contains(&ob(theirs)));
                assert!(!asks[1].contains(&ob(b)), "you don't control");
                assert!(!asks[1].contains(&ob(stone)), "a creature");
                t.resolve_all();
                assert!(t.in_graveyard(P1, "Savannah Lions"));
                assert_eq!(marked(&t, f), 2, "2 back");
            }
        }),
    ];
    run_rows(rows);
}
