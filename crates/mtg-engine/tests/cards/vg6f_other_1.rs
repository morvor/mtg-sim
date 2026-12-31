//! Structure-coverage tests (item `verified-gap-6`): triggered abilities about costs (spells
//! that cost less, "you may pay ...", "unless that player pays ..."), each alone keeping a
//! round-trip card from being verified. Each case counts what triggers for the event and its
//! near misses, checks who was asked and exactly which targets were offered, and lists
//! everything that changes in the game as the ability resolves.

use super::vg6f_common::*;

/// `p` pays {1} for each of `n` new Wastes of theirs, `n - 1` of which don't suffice: the lines
/// for them.
fn wastes(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.battlefield(p, "Wastes");
    }
}

#[test]
fn a_player_pays_as_a_permanent_enters_or_a_step_begins() {
    cr!("118.12");
    cases(&[
        // "At the beginning of your upkeep, you may pay {2}{B}{B}. If you do, transform this
        // creature."
        // (The back face's ability is the same.)
        ("Screeching Bat // Stalking Vampire", |t, n| {
            cr!("603.2b", "701.27a");
            t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            for side in [
                [
                    "Screeching Bat@0 -flying",
                    "Screeching Bat@0 5/5",
                    "Screeching Bat@0 back",
                ],
                [
                    "Stalking Vampire@0 +flying",
                    "Stalking Vampire@0 2/2",
                    "Stalking Vampire@0 not back",
                ],
            ] {
                only_mine(t, Step::Upkeep, 1);
                {
                    // Three mana; {B} once only; P0 can't pay.
                    let f = &mut fork(t);
                    f.lands(P0, "Wastes", 1);
                    f.lands(P0, "Swamp", 2);
                    res(f, &[]);
                    let f = &mut fork(t);
                    f.lands(P0, "Wastes", 3);
                    f.lands(P0, "Swamp", 1);
                    res(f, &[]);
                }
                t.lands(P0, "Wastes", 2);
                t.lands(P0, "Swamp", 2);
                res_may(&mut fork(t), false, &[]);
                let paid = ["2x Swamp@0 tapped", "2x Wastes@0 tapped"];
                res_may(t, true, &[&side[..], &paid[..]].concat());
                for l in ["Swamp", "Wastes"] {
                    for l in t.named_on_battlefield(l) {
                        vanish(t, l);
                    }
                }
                next_main(t, P1);
            }
        }),
        // "When this creature enters, you may pay {1}{G}. If you do, proliferate."
        ("Venomous Brutalizer", |t, n| {
            cr!("603.6a", "701.34a");
            ruling!("Venomous Brutalizer", "To proliferate, you can choose any permanent that has a counter, including ones controlled by opponents. You can choose any player who has a counter, including opponents.");
            let [r, m] = have_all(t, P1, ["Sol Ring", "Memnite"]);
            let [b, _g] = have_all(t, P0, ["Grizzly Bears", "Hill Giant"]);
            add(t, r, "charge", 2);
            add(t, m, "+1/+1", 1);
            add(t, b, "+1/+1", 3);
            let e = t.exile(P0, "Sol Ring");
            add(t, e, "charge", 2);
            t.g.players[1].counters.insert("poison".into(), 3);
            came(t, n);
            t.lands(P0, "Wastes", 3);
            res(&mut fork(t), &[]);
            t.battlefield(P0, "Forest");
            res_may(&mut fork(t), false, &[]);
            t.answer_choose(P0, &[obj(r), pl(P1), obj(b)]);
            res_may(
                t,
                true,
                &[
                    "Forest@0 tapped",
                    "Wastes@0 tapped",
                    "Sol Ring@1 charge=3",
                    "P1 poison=4",
                    "Grizzly Bears@0 +1/+1=4",
                    "Grizzly Bears@0 6/6",
                ],
            );
            chose(t, P0, (0, 4), &[obj(r), obj(m), obj(b), pl(P1)]);
            only_asked_p0(t);
        }),
        // "When this creature enters, you may pay {2}. If you don't, blight 2."
        ("Chaos Spewer", |t, n| {
            cr!("603.6a", "701.68a");
            ruling!("Chaos Spewer", "If you can't place -1/-1 counters on any creatures you control (probably because you control no creatures), you can't choose to blight.");
            ruling!("Chaos Spewer", "The creature you choose to put -1/-1 counters on doesn't have to have enough toughness to survive the process.");
            let [b, m] = have_all(t, P0, ["Colossal Dreadmaw", "Memnite"]);
            t.battlefield(P0, "Sol Ring");
            for r in t.named_on_battlefield("Sol Ring") {
                tap(t, r);
            }
            t.battlefield(P1, "Craw Wurm");
            wastes(t, P1, 2);
            wastes(t, P0, 1);
            let c = came(t, n);
            let blighted = ["Colossal Dreadmaw@0 -1/-1=2", "Colossal Dreadmaw@0 4/4"];
            {
                // One mana: P0 can't pay.
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(b)]);
                res(f, &blighted);
                chose(f, P0, (1, 1), &objs(&[b, c, m]));
            }
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(m)]);
                res(f, &["Memnite@0 -> G0"]);
            }
            {
                // No creature.
                let f = &mut fork(t);
                for x in [b, c, m] {
                    vanish(f, x);
                }
                res(f, &[]);
            }
            wastes(t, P0, 1);
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(b)]);
                res_may(f, false, &blighted);
            }
            res_may(t, true, &["2x Wastes@0 tapped"]);
        }),
        // "Enchant creature you control. Enchanted creature has flying and hexproof. Whenever a
        // creature you control enters, you may pay {1}. If you do, attach this Aura to that
        // creature."
        ("Brilliant Wings", |t, n| {
            cr!("603.6a", "701.3a");
            let [b, _g] = have_all(t, P0, ["Grizzly Bears", "Hill Giant"]);
            let e = t.battlefield(P0, n);
            attach(t, e, b);
            t.settle();
            wastes(t, P1, 1);
            enters(t, P0, "Sol Ring", 0);
            for r in t.named_on_battlefield("Sol Ring") {
                vanish(t, r);
            }
            enters(t, P1, "Memnite", 0);
            jump(t, P1);
            let m = enters_n(t, "Memnite", 1);
            res_here(&mut fork(t), &[]);
            wastes(t, P0, 1);
            res_may_here(&mut fork(t), false, &[]);
            {
                // The Memnite has left: the Aura stays where it is.
                let f = &mut fork(t);
                vanish(f, m);
                f.answer_yes(P0, true);
                f.resolve_all();
                assert!(attached(f, e, b));
            }
            res_may_here(
                t,
                true,
                &[
                    "Brilliant Wings@0 on Memnite@0",
                    "Grizzly Bears@0 -flying",
                    "Grizzly Bears@0 -hexproof",
                    "Memnite@0 +flying",
                    "Memnite@0 +hexproof",
                    "Wastes@0 tapped",
                ],
            );
            // Each time.
            enters_n(t, "Watchwolf", 1);
        }),
        // "Whenever another creature you control enters, you may pay {2}. If you do,
        // proliferate."
        ("Tainted Observer", |t, n| {
            cr!("603.6a", "701.34a");
            ruling!("Tainted Observer", "Since \"any number\" includes zero, you don't have to choose any permanents at all, and you don't have to choose any players at all.");
            enters(t, P0, n, 0);
            enters(t, P0, "Leonin Scimitar", 0);
            enters(t, P1, "Memnite", 0);
            let r = t.battlefield(P1, "Leonin Scimitar");
            add(t, r, "charge", 2);
            t.g.players[1].counters.insert("poison".into(), 3);
            wastes(t, P1, 2);
            jump(t, P1);
            enters_n(t, "Grizzly Bears", 1);
            wastes(t, P0, 1);
            res(&mut fork(t), &[]);
            wastes(t, P0, 1);
            res_may(&mut fork(t), false, &[]);
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[]);
                res_may(f, true, &["2x Wastes@0 tapped"]);
            }
            t.answer_choose(P0, &[obj(r), pl(P1)]);
            res_may(
                t,
                true,
                &[
                    "2x Wastes@0 tapped",
                    "Leonin Scimitar@1 charge=3",
                    "P1 poison=4",
                ],
            );
            chose(t, P0, (0, 2), &[obj(r), pl(P1)]);
            only_asked_p0(t);
            // Each time.
            enters_n(t, "Watchwolf", 1);
        }),
        // "Whenever you discard a card, you may pay {1}. If you do, amass Zombies 2."
        ("Lazotep Chancellor", |t, n| {
            cr!("701.9a", "701.47a");
            ruling!("Lazotep Chancellor", "If that Army isn't already a Zombie, it becomes a Zombie in addition to its other types.");
            t.battlefield(P0, n);
            t.battlefield(P1, "Woodland Changeling");
            discards_n(t, P1, &["Shock"], 0);
            let k = t.hand(P0, "Shock");
            goes(t, k, Zone::Graveyard(P0), 0);
            jump(t, P1);
            wastes(t, P1, 1);
            let v = in_hand(t, P0, ["Forest", "Shock"]);
            let both: Vec<_> = v.iter().map(|c| (P0, *c)).collect();
            t.g.discard_together(&both, None);
            stacked(t, 2, "P0 discarded two cards");
            counter_top(t);
            res(&mut fork(t), &[]);
            wastes(t, P0, 1);
            res_may(&mut fork(t), false, &[]);
            {
                // An Army that's no Zombie.
                let f = &mut fork(t);
                cast_resolve_top(f, P0, "Shock", pl(P1));
                let a = f.battlefield(P0, "Hill Giant");
                f.g.obj_mut(a).base.subtypes.push("Army".into());
                f.g.dirty = true;
                f.g.recompute();
                res_may(
                    f,
                    true,
                    &[
                        "Hill Giant@0 +1/+1=2",
                        "Hill Giant@0 5/5",
                        "Wastes@0 tapped",
                    ],
                );
                assert!(has_types(
                    f,
                    a,
                    &[CardType::Creature],
                    &["Giant", "Army", "Zombie"]
                ));
            }
            res_may(t, true, &["Wastes@0 tapped", "new Zombie Army Token@0 2/2"]);
            let k = only(t, P0, 1, "2/2 black Zombie Army creature", &[])[0];
            assert_eq!(n1(t, k), 2);
        }),
    ]);
}

#[test]
fn a_spell_is_countered_unless_a_player_pays() {
    cr!("118.12a", "701.6a");
    cases(&[
        // "Cycling {2}{U}. When you cycle this card, you may counter target spell unless its
        // controller pays {1}."
        ("Complicate", |t, n| {
            cr!("702.29c", "603.3d");
            ruling!("Complicate", "You can cycle this card even if there are no legal targets for the triggered ability.");
            ruling!("Complicate", "The triggered ability will resolve before you draw a card from the cycling ability.");
            let cycles = |t: &mut TestGame, name: &str| {
                have_all(t, P0, ["Island", "Wastes", "Wastes"]);
                let c = t.hand(P0, name);
                act(t, P0, c, "cycling", &[]).expect("cycling");
                t.settle();
            };
            {
                // No spell to target.
                let f = &mut fork(t);
                cycles(f, n);
                stacked(f, 1, "cycling");
            }
            discards(t, P0, &[n]);
            jump(t, P1);
            let a = cast_n(t, P1, "Divination", &[], 0);
            {
                let f = &mut fork(t);
                cycles(f, "Barkhide Mauler");
                stacked(f, 2, "another card was cycled");
                discards(f, P0, &[n]);
            }
            let b = cast_n(t, P0, "Lightning Helix", &[pl(P1)], 0);
            aim(t, a);
            cycles(t, n);
            stacked(t, 4, "P0 cycled it");
            offered(t, &objs(&[a, b]));
            // P1 can't pay.
            top_who(&mut fork(t), &[(P0, true)], &["Divination@S -> G1"]);
            wastes(t, P1, 1);
            {
                // Its controller, not its owner.
                let f = &mut fork(t);
                f.g.obj_mut(a).owner = P0;
                top_who(f, &[(P0, true), (P1, false)], &["Divination@S -> G0"]);
            }
            top_who(&mut fork(t), &[(P0, false)], &[]);
            top_who(
                &mut fork(t),
                &[(P0, true), (P1, false)],
                &["Divination@S -> G1"],
            );
            top_who(t, &[(P0, true), (P1, true)], &["Wastes@1 tapped"]);
        }),
        // "Megamorph {4}{U}. When this creature is turned face up, counter target spell unless
        // its controller pays {3}."
        ("Silumgar Spell-Eater", |t, n| {
            cr!("708.8", "603.3d");
            enters(t, P0, n, 0);
            let c = face_down(t, n, K::Morph, 0);
            let o = face_down(t, "Scornful Egotist", K::Morph, 0);
            jump(t, P1);
            let a = cast_n(t, P1, "Divination", &[], 0);
            turn_up(t, P0, o, &["Island"], 1);
            let b = cast_n(t, P0, "Lightning Helix", &[pl(P1)], 0);
            wastes(t, P0, 3);
            aim(t, a);
            turn_up(
                t,
                P0,
                c,
                &["Island", "Wastes", "Wastes", "Wastes", "Wastes"],
                3,
            );
            offered(t, &objs(&[a, b]));
            wastes(t, P1, 2);
            top_who(&mut fork(t), &[], &["Divination@S -> G1"]);
            wastes(t, P1, 1);
            {
                // Its controller, not its owner.
                let f = &mut fork(t);
                f.g.obj_mut(a).owner = P0;
                top_who(f, &[(P1, false)], &["Divination@S -> G0"]);
            }
            top_who(&mut fork(t), &[(P1, false)], &["Divination@S -> G1"]);
            top_who(t, &[(P1, true)], &["3x Wastes@1 tapped"]);
        }),
        // "Whenever a player casts a spell, counter that spell unless that player pays {X}, where
        // X is the number of cards in all graveyards with the same name as the spell."
        ("Cephalid Shrine", |_, n| {
            cr!("201.2a", "608.2h");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            for p in [P0, P1, P2] {
                t.graveyard(p, "Memnite");
                t.graveyard(p, "Ornithopter");
            }
            t.graveyard(P1, "Divination");
            wastes(t, P1, 3);
            {
                // P0's own; one.
                let f = &mut fork(t);
                cast_n(f, P0, "Divination", &[], 1);
                top_who(&mut fork(f), &[], &["Divination@S -> G0"]);
                wastes(f, P0, 1);
                top_who(f, &[(P0, true)], &["Wastes@0 tapped"]);
            }
            wastes(t, P0, 3);
            jump(t, P2);
            {
                // None: {0}.
                let f = &mut fork(t);
                cast_n(f, P2, "Grizzly Bears", &[], 1);
                f.answer_yes(P2, true);
                f.resolve();
                stacked(f, 1, "it isn't countered");
            }
            cast_n(t, P2, "Memnite", &[], 1);
            wastes(t, P2, 2);
            top_who(&mut fork(t), &[], &["Memnite@S -> G2"]);
            wastes(t, P2, 1);
            top_who(&mut fork(t), &[(P2, false)], &["Memnite@S -> G2"]);
            top_who(t, &[(P2, true)], &["3x Wastes@2 tapped"]);
            // Each time.
            cast_n(t, P2, "Shock", &[pl(P1)], 1);
        }),
        // "Whenever an opponent casts a spell, counter it unless that player pays {1}."
        ("Chancellor of the Annex", |_, n| {
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            wastes(t, P0, 2);
            wastes(t, P1, 2);
            casts(t, P0, "Memnite", &[], 0);
            jump(t, P2);
            for s in ["Memnite", "Divination"] {
                let f = &mut fork(t);
                cast_n(f, P2, s, &[], 1);
                let gone = format!("{s}@S -> G2");
                top_who(&mut fork(f), &[], &[&gone]);
                wastes(f, P2, 1);
                top_who(&mut fork(f), &[(P2, false)], &[&gone]);
                top_who(f, &[(P2, true)], &["Wastes@2 tapped"]);
                // (Each of them, not the first only.)
                f.resolve_all();
                cast_n(f, P2, s, &[], 1);
            }
        }),
    ]);
}

#[test]
fn you_may_pay_and_a_creature_cant_block_or_be_blocked() {
    cr!("118.12", "509.1b");
    cases(&[
        // "Whenever a player casts a red spell, you may pay {1}. If you do, target creature can't
        // block this turn."
        ("Intimidator Initiate", |t, n| {
            cr!("105.2", "603.3d");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let [x, y] = have_all(t, P1, ["Hill Giant", "Craw Wurm"]);
            t.battlefield(P1, "Leonin Scimitar");
            casts(t, P0, "Divination", &[], 0);
            casts(t, P0, "Leonin Scimitar", &[], 0);
            jump(t, P1);
            casts(t, P1, "Savannah Lions", &[], 0);
            for l in t.named_on_battlefield("Savannah Lions") {
                vanish(t, l);
            }
            for (p, s) in [
                (P1, "Raging Goblin"),
                (P1, "Shalai and Hallar"),
                (P0, "Raging Goblin"),
            ] {
                let f = &mut fork(t);
                jump(f, p);
                aim(f, x);
                cast_n(f, p, s, &[], 1);
                offered(f, &objs(&[c, g, x, y]));
                counter_below(f);
                res(&mut fork(f), &[]);
                wastes(f, P0, 1);
                {
                    let f = &mut fork(f);
                    res_may(f, false, &[]);
                    jump(f, P0);
                    attack_n(f, &[g], 0);
                    assert!(legal_block(f, &[(x, g)]));
                }
                res_may(f, true, &["Wastes@0 tapped"]);
                {
                    // It was that turn.
                    let f = &mut fork(f);
                    let to = if p == P1 { P0 } else { P1 };
                    next_main(f, to);
                    next_main(f, P0);
                    attack_n(f, &[g], 0);
                    assert!(legal_block(f, &[(x, g)]));
                }
                jump(f, P0);
                attack_n(f, &[g], 0);
                assert!(!legal_block(f, &[(x, g)]) && legal_block(f, &[(y, g)]));
                blocks_next_turn(f, g, x);
                another_combat(f, &[g]);
                attack_n(f, &[g], 0);
                assert!(!legal_block(f, &[(x, g)]), "the whole turn");
                end_combat(f);
                // Each time.
                cast_n(f, P0, "Shock", &[pl(P1)], 1);
            }
        }),
        // "Haste. Whenever you cast a noncreature spell, you may pay {1}. When you do, target
        // creature with haste can't be blocked this turn except by creatures with haste."
        ("Speed, Young Avenger", |t, n| {
            cr!("603.12");
            let c = t.battlefield(P0, n);
            let [a, b] = have_all(t, P0, ["Raging Goblin", "Hill Giant"]);
            let [x, y] = have_all(t, P1, ["Raging Goblin", "Hill Giant"]);
            casts(t, P0, "Memnite", &[], 0);
            jump(t, P1);
            casts(t, P1, "Divination", &[], 0);
            jump(t, P0);
            cast_n(t, P0, "Divination", &[], 1);
            counter_below(t);
            res(&mut fork(t), &[]);
            wastes(t, P0, 1);
            pays_when(t, &["Wastes@0 tapped"], a, &[a, c, x]);
            res(t, &[]);
            // Each time.
            cast_n(&mut fork(t), P0, "Leonin Scimitar", &[], 1);
            attack_n(t, &[a, b], 0);
            let can =
                |t: &mut TestGame| [(x, a), (y, a), (y, b)].map(|(d, a)| legal_block(t, &[(d, a)]));
            assert_eq!(can(t), [true, false, true]);
            blocks_next_turn(t, a, y);
            another_combat(t, &[a, b]);
            attack_n(t, &[a, b], 0);
            assert_eq!(can(t), [true, false, true], "the whole turn");
            end_combat(t);
            next_main(t, P0);
            attack_n(t, &[a, b], 0);
            assert_eq!(can(t), [true, true, true], "it's over");
        }),
        // "Whenever this creature attacks, defending player may pay {4}. If that player doesn't,
        // this creature can't be blocked this turn."
        ("Shrouded Serpent", |_, n| {
            cr!("508.3a", "508.5a");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            wastes(t, P0, 4);
            wastes(t, P2, 4);
            wastes(t, P1, 3);
            attack_n(&mut fork(t), &[g], 0);
            {
                let f = &mut fork(t);
                attack_as(f, &[(c, pl(P2)), (g, pl(P1))], 1);
                res_who(f, &[(P2, true)], &["4x Wastes@2 tapped"]);
            }
            attack_as(t, &[(c, pl(P1)), (g, pl(P1))], 1);
            let can = |t: &mut TestGame| [c, g].map(|a| legal_block(t, &[(w, a)]));
            {
                // P1 can't pay.
                let f = &mut fork(t);
                res(f, &[]);
                assert_eq!(can(f), [false, true]);
            }
            wastes(t, P1, 1);
            {
                let f = &mut fork(t);
                res_who(f, &[(P1, false)], &[]);
                assert_eq!(can(f), [false, true]);
                blocks_next_turn(f, c, w);
                another_combat(f, &[c, g]);
                {
                    // Another combat in which P1 pays.
                    let f = &mut fork(f);
                    attack_as(f, &[(c, pl(P1)), (g, pl(P1))], 1);
                    res_who(f, &[(P1, true)], &["4x Wastes@1 tapped"]);
                    assert_eq!(can(f), [false, true], "the whole turn");
                }
                next_main(f, P0);
                attack_as(f, &[(c, pl(P1)), (g, pl(P1))], 1);
                res_who(f, &[(P1, true)], &["4x Wastes@1 tapped"]);
                assert_eq!(can(f), [true, true], "it was that turn");
            }
            res_who(t, &[(P1, true)], &["4x Wastes@1 tapped"]);
            assert_eq!(can(t), [true, true]);
        }),
        // "Whenever Ty Lee attacks, you may pay {1}. When you do, target creature can't block
        // this turn."
        ("Ty Lee, Artful Acrobat", |t, n| {
            cr!("508.3a", "603.12");
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let [x, y] = have_all(t, P1, ["Hill Giant", "Craw Wurm"]);
            t.battlefield(P1, "Leonin Scimitar");
            attack_n(&mut fork(t), &[g], 0);
            {
                let f = &mut fork(t);
                let j = f.battlefield(P0, "Jedit Ojanen");
                attack_n(f, &[j], 0);
            }
            attack_n(t, &[c, g], 1);
            res(&mut fork(t), &[]);
            wastes(t, P0, 1);
            pays_when(t, &["Wastes@0 tapped"], x, &[c, g, x, y]);
            res(t, &[]);
            let can = |t: &mut TestGame| [x, y].map(|b| legal_block(t, &[(b, g)]));
            assert_eq!(can(t), [false, true]);
            blocks_next_turn(t, g, x);
            another_combat(t, &[g]);
            attack_n(t, &[g], 0);
            assert_eq!(can(t), [false, true], "the whole turn");
            end_combat(t);
            next_main(t, P0);
            attack_n(t, &[g], 0);
            assert_eq!(can(t), [true, true], "it's over");
        }),
        // "Whenever this Vehicle attacks, you may pay {U}. When you do, another target attacking
        // creature can't be blocked this turn." "Crew 2"
        ("Passenger Ferry", |t, n| {
            cr!("508.3a", "603.12");
            let c = t.battlefield(P0, n);
            let [a, b, h, j, v] = have_all(
                t,
                P0,
                [
                    "Grizzly Bears",
                    "Hill Giant",
                    "Craw Wurm",
                    "Jedit Ojanen",
                    "Serra Angel",
                ],
            );
            let w = t.battlefield(P1, "Craw Wurm");
            {
                let f = &mut fork(t);
                let m = f.battlefield(P0, "Memnite");
                attack_n(f, &[a, m, j, v], 0);
            }
            crew(t, c, &[h]);
            t.g.player_mut(P1).life = 90;
            attack_n(t, &[c, a, b, j, v], 1);
            wastes(t, P0, 1);
            res(&mut fork(t), &[]);
            t.battlefield(P0, "Island");
            pays_when(t, &["Island@0 tapped"], a, &[a, b, j, v]);
            res(t, &[]);
            let can = |t: &mut TestGame| [a, b].map(|x| legal_block(t, &[(w, x)]));
            assert_eq!(can(t), [false, true]);
            blocks_next_turn(t, a, w);
            another_combat(t, &[a, b]);
            attack_n(t, &[a, b], 0);
            assert_eq!(can(t), [false, true], "the whole turn");
            end_combat(t);
            next_main(t, P0);
            attack_n(t, &[a, b], 0);
            assert_eq!(can(t), [true, true], "it's over");
        }),
    ]);
}

#[test]
fn spells_cost_less_this_turn() {
    cr!("601.2f");
    cases(&[
        // "IV — Historic spells you cast this turn cost {2} less to cast." (Artifacts,
        // legendaries, and Sagas are historic.)
        ("Ballad of the Black Flag", |t, n| {
            cr!("715.2b", "700.6");
            ruling!("Ballad of the Black Flag", "A card, spell, or permanent is historic if it has the legendary supertype, the artifact card type, or the Saga subtype.");
            let c = t.battlefield(P0, n);
            lore(t, c, 3);
            t.set_step(P1, Step::End);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            let historic = [
                ("Jedit Ojanen", "CCCCWWU"),
                ("Sphinx Summoner", "CCCUB"),
                ("The Eldest Reborn", "CCCCB"),
            ];
            // (It's sacrificed: its last chapter.)
            res(t, &["Ballad of the Black Flag@0 -> G0"]);
            for _ in 0..2 {
                for (s, m) in historic {
                    price(t, P0, s, &m[2..]);
                }
                // (Only generic mana.)
                price(t, P0, "History of Benalia", "WW");
                price(t, P0, "Hill Giant", "CCCR");
                price(t, P0, "Intangible Virtue", "CW");
                casts(t, P0, "Memnite", &[], 0);
            }
            {
                // The whole turn.
                let f = &mut fork(t);
                f.advance_to(P0, Step::PostcombatMain);
                price(f, P0, "Jedit Ojanen", "CCWWU");
            }
            {
                let f = &mut fork(t);
                jump(f, P1);
                price(f, P1, "Jedit Ojanen", "CCCCWWU");
                f.battlefield(P0, "Vedalken Orrery");
                price(f, P0, "Jedit Ojanen", "CCWWU");
            }
            next_main(t, P1);
            t.battlefield(P0, "Vedalken Orrery");
            price(t, P0, "Jedit Ojanen", "CCCCWWU");
            next_main(t, P0);
            price(t, P0, "Jedit Ojanen", "CCCCWWU");
        }),
        // "Whenever a Samurai or Warrior you control attacks alone, the next spell you cast this
        // turn costs {1} less to cast."
        ("Peerless Samurai", |t, n| {
            cr!("506.5", "508.3a");
            let c = t.battlefield(P0, n);
            let [a, b] = have_all(t, P0, ["Ogre Warrior", "Grizzly Bears"]);
            attack_n(&mut fork(t), &[b], 0);
            attack_n(&mut fork(t), &[c, a], 0);
            {
                let f = &mut fork(t);
                let w = f.battlefield(P1, "Ogre Warrior");
                next_main(f, P1);
                attack_n(f, &[w], 0);
            }
            for w in [c, a] {
                let f = &mut fork(t);
                attack_n(f, &[w], 1);
                res(f, &[]);
                f.battlefield(P1, "Vedalken Orrery");
                price(f, P1, "Hill Giant", "CCCR");
                casts(f, P1, "Memnite", &[], 0);
                end_combat(f);
                f.advance_to(P0, Step::PostcombatMain);
                {
                    let f = &mut fork(f);
                    f.battlefield(P0, "Vedalken Orrery");
                    next_main(f, P1);
                    price(f, P0, "Hill Giant", "CCCR");
                }
                price(f, P0, "Hill Giant", "CCR");
                price(f, P0, "Divination", "CU");
                // The next spell only, whatever it is.
                casts(f, P0, "Memnite", &[], 0);
                price(f, P0, "Hill Giant", "CCCR");
            }
        }),
        // "Whenever this creature attacks, face-down spells you cast this turn cost {1} less to
        // cast."
        ("Goblin Maskmaker", |t, n| {
            cr!("508.3a", "708.4");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            // Whether a face-down spell can be cast for one, two and three mana.
            let face_down_for = |t: &TestGame, p: PlayerId| {
                [1, 2, 3].map(|n| {
                    let mut f = fork(t);
                    let e = f.hand(p, "Scornful Egotist");
                    f.g.player_mut(p).mana_pool.add_type(ManaType::C, n);
                    castable(&mut f, p, e, CastMethod::FaceDown(K::Morph))
                })
            };
            attack_n(&mut fork(t), &[b], 0);
            attack_n(t, &[c, b], 1);
            res(t, &[]);
            end_combat(t);
            t.advance_to(P0, Step::PostcombatMain);
            for _ in 0..2 {
                assert_eq!(face_down_for(t, P0), [false, true, true]);
                wastes(t, P0, 2);
                let e = t.hand(P0, "Scornful Egotist");
                cast_card_as(t, P0, e, CastMethod::FaceDown(K::Morph), &[], 0);
                t.resolve_all();
            }
            // Face up it costs what it did.
            price(t, P0, "Hill Giant", "CCCR");
            {
                let f = &mut fork(t);
                for w in f.named_on_battlefield("Wastes") {
                    vanish(f, w);
                }
                let m = f.hand(P0, "Alpha Myr");
                f.g.player_mut(P0).mana_pool.add_type(ManaType::C, 1);
                assert!(!playable_as_is(f, P0, m), "a colorless spell");
            }
            {
                let f = &mut fork(t);
                f.battlefield(P1, "Vedalken Orrery");
                assert_eq!(face_down_for(f, P1), [false, false, true]);
            }
            t.battlefield(P0, "Vedalken Orrery");
            next_main(t, P1);
            for w in t.named_on_battlefield("Wastes") {
                vanish(t, w);
            }
            assert_eq!(face_down_for(t, P0), [false, false, true]);
        }),
        // "Whenever this creature attacks, instant and sorcery spells you cast this turn cost {1}
        // less to cast."
        ("Spellbinding Soprano", |t, n| {
            cr!("508.3a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            attack_n(&mut fork(t), &[b], 0);
            attack_n(t, &[c, b], 1);
            price(t, P0, "Fact or Fiction", "CCCU");
            res(t, &[]);
            end_combat(t);
            t.advance_to(P0, Step::PostcombatMain);
            for _ in 0..2 {
                price(t, P0, "Fact or Fiction", "CCU");
                price(t, P0, "Divination", "CU");
                price(t, P0, "Hill Giant", "CCCR");
                price(t, P0, "Intangible Virtue", "CW");
                casts(t, P0, "Shock", &[pl(P1)], 0);
            }
            price(t, P1, "Fact or Fiction", "CCCU");
            next_main(t, P1);
            price(t, P0, "Fact or Fiction", "CCCU");
        }),
    ]);
}

#[test]
fn you_may_pay_and_copy_a_spell() {
    cr!("118.12");
    cases(&[
        // "Whenever you cast an instant or sorcery spell that targets only this creature, you may
        // pay {2}. If you do, copy that spell. You may choose new targets for the copy."
        ("Reflective Golem", |t, n| {
            cr!("115.9c", "707.10", "707.10c");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            for other in ["Memnite", "Jedit Ojanen"] {
                let f = &mut fork(t);
                let o = f.battlefield(P0, other);
                casts(f, P0, "Giant Growth", &[obj(o)], 0);
            }
            casts(&mut fork(t), P0, "Giant Growth", &[obj(b)], 0);
            // A player too.
            let both = [pl(P0), obj(c)];
            casts(&mut fork(t), P0, "Searing Blaze", &both, 0);
            casts(&mut fork(t), P0, "Holy Strength", &[obj(c)], 0);
            casts(&mut fork(t), P0, "Divination", &[], 0);
            // It and another creature.
            casts(&mut fork(t), P0, "Prey Upon", &[obj(c), obj(g)], 0);
            jump(t, P1);
            casts(&mut fork(t), P1, "Giant Growth", &[obj(c)], 0);
            jump(t, P0);
            cast_n(&mut fork(t), P0, "Slip Through Space", &[obj(c)], 1);
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
            wastes(t, P0, 1);
            res1(&mut fork(t), &[]);
            wastes(t, P0, 1);
            res1_may(&mut fork(t), false, &[]);
            {
                // The same target.
                let f = &mut fork(t);
                f.answer_yes(P0, true);
                f.resolve();
                stacked(f, 2, "the spell and its copy");
                f.resolve();
                assert_eq!(f.pt(c), (5, 6));
                f.resolve();
                assert_eq!((f.pt(c), f.pt(b)), ((8, 9), (2, 2)));
            }
            // Pay, and choose a new target.
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(b)]);
            let s = snap(t);
            t.resolve();
            s.diff(t, &["2x Wastes@0 tapped", "new Giant Growth@S"]);
            stacked(t, 2, "the spell and its copy");
            t.resolve();
            assert_eq!((t.pt(c), t.pt(b)), ((2, 3), (5, 5)));
            t.resolve();
            assert_eq!((t.pt(c), t.pt(b)), ((5, 6), (5, 5)));
            // Each time.
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
        }),
    ]);
}
