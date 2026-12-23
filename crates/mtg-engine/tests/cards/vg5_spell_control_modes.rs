//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that gain
//! control of permanents (with haste, untapping, a sacrifice or suspecting), and modal
//! spells with keyword, tapping and sacrifice modes — each alone keeping a round-trip card
//! from being verified. Each case casts its card and checks who controls what and until
//! when, every rider, and a decoy for every target restriction, filter and choice.

use super::vg5_keywords_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

/// The current controller of `id`.
fn ctl(t: &mut TestGame, id: ObjectId) -> PlayerId {
    t.g.recompute();
    t.obj_now(id).controller
}

/// Checks that the spell left `d` alone, which it doesn't target and which was tapped: it's
/// still `p`'s, tapped and without haste.
#[track_caller]
fn left_alone(t: &mut TestGame, d: ObjectId, p: PlayerId) {
    assert_eq!(ctl(t, d), p);
    assert!(tapped(t, d) && !kw(t, d, K::Haste), "not the target");
}

/// Checks "untap it, gain control of it until end of turn, it gains haste until end of
/// turn" for `c`, which was P1's, tapped and untouched by P0 before: it's P0's, untapped
/// and can attack, and all that ends with the turn.
fn threatened(t: &mut TestGame, c: ObjectId) {
    assert_eq!(ctl(t, c), P0);
    assert!(!tapped(t, c), "untapped");
    assert!(kw(t, c, K::Haste));
    declared(t, &[c]);
    assert!(t.g.is_attacking(c), "haste");
    after_turn(t);
    assert_eq!(ctl(t, c), P1, "until end of turn");
    assert!(!kw(t, c, K::Haste), "until end of turn");
}

#[test]
fn spells_that_gain_control() {
    cr!(
        "107.3a", "110.1", "115.1a", "202.3", "205.4a", "603.7a", "608.2b", "608.2c", "611.2a",
        "611.2c", "613.1b", "701.21a", "701.60a", "701.60c", "702.10b", "903.3d"
    );
    cases(&[
        // "Untap target creature with power less than the number of cards in your graveyard
        // and gain control of it until end of turn. That creature gains haste until end of
        // turn."
        ("Temporary Insanity", |t, n| {
            gy_n(t, P0, "Forest", 3);
            gy_n(t, P1, "Forest", 6);
            let c = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let three = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Voltaic Key");
            // A 2/3 Vehicle that's no creature.
            let skiff = t.battlefield(P1, "Sky Skiff");
            for x in [c, mine, three] {
                t.g.tap(x);
            }
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(mine)], &[obj(three), obj(r), obj(skiff)]);
            left_alone(t, mine, P0);
            left_alone(t, three, P1);
            threatened(t, c);
            // Checked again on resolution: with two cards left, power 2 isn't less.
            *t = TestGame::new(2);
            gy_n(t, P0, "Forest", 3);
            let c = t.battlefield(P1, "Grizzly Bears");
            let s = pay(t, P0, n);
            t.cast(P0, s).target(c).go();
            let f = gy(t, P0)[0];
            t.g.move_object(f, Zone::Exile, events::MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(ctl(t, c), P1, "an illegal target");
            assert!(t.in_graveyard(P0, n));
        }),
        // "Untap target nonlegendary creature and gain control of it until end of turn.
        // That creature gains haste until end of turn."
        ("Blind with Anger", |t, n| {
            let c = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let legend = t.battlefield(P1, "Barktooth Warbeard");
            let r = t.battlefield(P1, "Voltaic Key");
            for x in [c, mine, legend] {
                t.g.tap(x);
            }
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(mine)], &[obj(legend), obj(r)]);
            left_alone(t, mine, P0);
            left_alone(t, legend, P1);
            threatened(t, c);
        }),
        // "Untap target permanent and gain control of it until end of turn. It gains haste
        // until end of turn."
        ("Word of Seizing", |t, n| {
            let c = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let l = t.battlefield(P1, "Forest");
            let a = t.battlefield(P1, "Voltaic Key");
            let e = t.battlefield(P1, "Glorious Anthem");
            let dead = t.graveyard(P1, "Grizzly Bears");
            for x in [c, mine, a] {
                t.g.tap(x);
            }
            cast_resolve(t, P0, n, &[obj(c)]);
            left_alone(t, mine, P0);
            left_alone(t, a, P1);
            offers(
                t,
                &[obj(mine), obj(l), obj(a), obj(e)],
                &[obj(dead), pl(P1)],
            );
            threatened(t, c);
            // A noncreature permanent.
            *t = TestGame::new(2);
            let l = t.battlefield(P1, "Forest");
            t.g.tap(l);
            cast_resolve(t, P0, n, &[obj(l)]);
            assert!(ctl(t, l) == P0 && !tapped(t, l) && kw(t, l, K::Haste));
            after_turn(t);
            assert!(ctl(t, l) == P1 && !kw(t, l, K::Haste));
        }),
        // "Gain control of target creature until end of turn. Untap that creature. It gains
        // haste until end of turn. Suspect it."
        ("Caught Red-Handed", |t, n| {
            let c = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Voltaic Key");
            let theirs = t.battlefield(P1, "Hill Giant");
            for x in [c, mine, theirs] {
                t.g.tap(x);
            }
            cast_resolve(t, P0, n, &[obj(c)]);
            left_alone(t, mine, P0);
            left_alone(t, theirs, P1);
            offers(t, &[obj(mine)], &[obj(r)]);
            works(t, c, &[K::Menace]);
            assert!(!kw(t, mine, K::Menace));
            threatened(t, c);
            ruling!("Caught Red-Handed", "It stays suspected until it leaves the battlefield or another effect causes it to no longer be suspected.");
            assert!(t.obj_now(c).suspected, "not only this turn");
            assert!(kw(t, c, K::Menace) && !t.g.can_block_at_all(c));
            t.g.untap(mine);
            assert!(t.g.can_block_at_all(mine));
        }),
        // "Gain control of target creature with mana value X or less."
        ("Dominate", |t, n| {
            let two = t.battlefield(P1, "Grizzly Bears");
            let one = t.battlefield(P1, "Llanowar Elves");
            let three = t.battlefield(P1, "Alaborn Trooper");
            let r = t.battlefield(P1, "Voltaic Key");
            t.g.tap(two);
            cast_x(t, n, 2, &[obj(two)]);
            assert_eq!(untapped_lands(t), 0, "{{2}}{{1}}{{U}}{{U}}");
            offers(t, &[obj(one)], &[obj(three), obj(r)]);
            assert_eq!(ctl(t, two), P0);
            assert!(ctl(t, one) == P1 && ctl(t, three) == P1);
            assert!(tapped(t, two) && !kw(t, two, K::Haste), "nothing else");
            p0_next_main(t);
            assert_eq!(ctl(t, two), P0, "no duration");
        }),
        // "Gain control of target artifact. Untap it. It gains haste. At the beginning of
        // the next end step, sacrifice it."
        ("Momo's Heist", |t, n| {
            let c = t.battlefield(P1, "Darksteel Gargoyle");
            let mine = t.battlefield(P0, "Voltaic Key");
            let b = t.battlefield(P1, "Grizzly Bears");
            let golem = t.battlefield(P1, "Stone Golem");
            let idle = t.battlefield(P0, "Hill Giant");
            for x in [c, mine, golem, idle] {
                t.g.tap(x);
            }
            cast_resolve(t, P0, n, &[obj(c)]);
            offers(t, &[obj(mine), obj(golem)], &[obj(b)]);
            left_alone(t, mine, P0);
            left_alone(t, idle, P0);
            left_alone(t, golem, P1);
            assert_eq!(ctl(t, c), P0);
            assert!(!tapped(t, c) && kw(t, c, K::Haste));
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 17, "a hasty 3/3");
            assert!(t.on_battlefield(c));
            p0_end(t);
            assert!(!t.on_battlefield(c), "sacrificed, though indestructible");
            assert!([mine, golem, idle].iter().all(|x| t.on_battlefield(*x)));
            // Cast in an end step or not, it's the next one: here P0 has lost the artifact
            // by then, so it can't be sacrificed.
            *t = TestGame::new(2);
            let c = t.battlefield(P1, "Stone Golem");
            cast_resolve(t, P0, n, &[obj(c)]);
            cast_resolve(t, P1, "Word of Seizing", &[obj(c)]);
            assert_eq!(ctl(t, c), P1);
            p0_end(t);
            assert!(t.on_battlefield(c), "P0 doesn't control it");
            after_turn(t);
            assert_eq!(ctl(t, c), P0, "gained for good");
            assert!(kw(t, c, K::Haste), "no duration");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(t.on_battlefield(c), "the next end step only");
        }),
        // "For each opponent, gain control of up to one target artifact that player
        // controls."
        ("Bilbo's Burglaring", |t, n| {
            *t = TestGame::new(3);
            let a1 = t.battlefield(P1, "Voltaic Key");
            let b1 = t.battlefield(P1, "Voltaic Key");
            let a2 = t.battlefield(P2, "Stone Golem");
            let mine = t.battlefield(P0, "Voltaic Key");
            let c = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(a1), obj(a2)]);
            let ch = target_choices(t, P0);
            assert_eq!(ch.len(), 2, "one choice for each opponent");
            assert!(ch[0].contains(&obj(a1)) && ch[0].contains(&obj(b1)));
            assert_eq!(ch[0].len(), 2, "P1's artifacts");
            assert_eq!(ch[1], vec![obj(a2)], "P2's artifact");
            assert_eq!(target_range(t), (0, 1), "up to one");
            assert!(ctl(t, a1) == P0 && ctl(t, a2) == P0);
            assert!(ctl(t, b1) == P1 && ctl(t, c) == P1 && ctl(t, mine) == P0);
            p0_next_main(t);
            assert!(ctl(t, a1) == P0 && ctl(t, a2) == P0, "no duration");
            // One opponent's artifact only.
            *t = TestGame::new(3);
            let a1 = t.battlefield(P1, "Voltaic Key");
            let a2 = t.battlefield(P2, "Voltaic Key");
            let s = pay(t, P0, n);
            t.cast(P0, s).targets(&[]).targets(&[obj(a2)]).go();
            t.resolve_all();
            assert!(ctl(t, a1) == P1 && ctl(t, a2) == P0);
        }),
        // "Gain control of each noncommander creature with mana value 3 or less."
        ("Subjugate the Hobbits", |t, n| {
            *t = TestGame::new(3);
            let three = t.battlefield(P1, "Alaborn Trooper");
            let one = t.battlefield(P2, "Llanowar Elves");
            let four = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Voltaic Key");
            let cmd = t.battlefield(P1, "Alaborn Trooper");
            t.g.objects[cmd.0 as usize].is_commander = true;
            cast_resolve(t, P0, n, &[]);
            assert!(ctl(t, three) == P0 && ctl(t, one) == P0);
            assert_eq!(ctl(t, four), P1, "mana value 4");
            assert_eq!(ctl(t, r), P1, "a creature");
            assert_eq!(ctl(t, cmd), P1, "noncommander");
            let late = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(ctl(t, late), P1, "the set is locked in");
            p0_next_main(t);
            assert!(ctl(t, three) == P0 && ctl(t, one) == P0, "no duration");
        }),
    ]);
}

#[test]
fn modal_spells() {
    cr!(
        "601.2b", "608.2c", "608.2d", "700.2a", "700.2c", "700.2h", "701.21a", "701.26a", "702.4b",
        "702.11b", "702.172a"
    );
    cases(&[
        // "Spree. + {1} — Untap all creatures target player controls. + {1} — Target
        // creature gains double strike until end of turn."
        ("Rustler Rampage", |t, n| {
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Voltaic Key");
            let x = t.battlefield(P1, "Hill Giant");
            for id in [a, b, r, x] {
                t.g.tap(id);
            }
            let c = t.hand(P0, n);
            t.lands(P0, "Plains", 1);
            ruling!("Rustler Rampage", "You must choose at least one of the listed modes and pay its associated additional cost");
            assert!(t.cast(P0, c).modes(&[]).try_go().is_err(), "only {{W}}");
            t.clear_answers();
            t.lands(P0, "Wastes", 1);
            let both = t.cast(P0, c).modes(&[0, 1]).target(pl(P0)).target(a);
            assert!(both.try_go().is_err(), "both modes cost {{2}}{{W}}");
            t.clear_answers();
            // The first mode alone.
            t.cast(P0, c).modes(&[0]).target(pl(P0)).go();
            offers(t, &[pl(P0), pl(P1)], &[obj(a)]);
            assert_eq!(untapped_lands(t), 0, "{{1}}{{W}}");
            t.resolve_all();
            assert!(!tapped(t, a) && !tapped(t, b));
            assert!(tapped(t, r), "creatures");
            assert!(tapped(t, x), "that player controls");
            assert!(!kw(t, a, K::DoubleStrike));
            // The second alone.
            t.lands(P0, "Plains", 1);
            t.lands(P0, "Wastes", 1);
            let c = t.hand(P0, n);
            t.cast(P0, c).modes(&[1]).target(a).go();
            t.resolve_all();
            offers(t, &[obj(b), obj(x)], &[obj(r), pl(P0)]);
            assert!(tapped(t, x));
            attack_p1(t, &[a, b]);
            assert_eq!(t.life(P1), 20 - 2 * 3 - 2, "only the target strikes twice");
            after_turn(t);
            assert!(!kw(t, a, K::DoubleStrike));
            // Both.
            *t = TestGame::new(2);
            let x = t.battlefield(P1, "Hill Giant");
            let a = t.battlefield(P0, "Hill Giant");
            t.g.tap(x);
            t.lands(P0, "Plains", 1);
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, n);
            t.cast(P0, c).modes(&[0, 1]).target(pl(P1)).target(a).go();
            assert_eq!(untapped_lands(t), 0, "{{2}}{{W}}");
            assert_eq!(mode_range(t), (1, 2, false));
            t.resolve_all();
            assert!(!tapped(t, x) && kw(t, a, K::DoubleStrike));
        }),
        // "Choose one — • Distract the Guard — Tap target creature. • Hide — Target
        // creature you control gains hexproof until end of turn."
        ("You See a Guard Approach", |t, n| {
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Voltaic Key");
            let mine = t.battlefield(P0, "Voltaic Key");
            cast_modes(t, n, &[0], &[obj(x)]);
            offers(t, &[obj(a)], &[obj(r)]);
            assert_eq!(mode_range(t), (1, 1, false));
            assert!(tapped(t, x) && !tapped(t, a));
            assert!(!kw(t, x, K::Hexproof), "choose one");
            cast_modes(t, n, &[1], &[obj(a)]);
            offers(t, &[obj(b)], &[obj(x), obj(r), obj(mine)]);
            assert!(!tapped(t, a) && !kw(t, b, K::Hexproof));
            assert!(!can_target(t, P1, "Unsummon", obj(a), obj(x)));
            let x = t.battlefield(P1, "Hill Giant");
            assert!(
                can_target(t, P0, "Unsummon", obj(a), obj(x)),
                "your own spell"
            );
            after_turn(t);
            assert!(!kw(t, a, K::Hexproof), "until end of turn");
        }),
        // "Choose one — • Each opponent sacrifices an artifact of their choice. • Each
        // opponent sacrifices an enchantment of their choice. • Each opponent sacrifices a
        // creature with flying of their choice."
        ("Pick Your Poison", |t, n| {
            // Two of each kind for each opponent; each chooses the second.
            let kinds = ["Voltaic Key", "Glorious Anthem", "Dusk Imp"];
            for mode in 0..3 {
                *t = TestGame::new(3);
                let mut ids = vec![];
                for p in [P0, P1, P2] {
                    t.battlefield(p, "Grizzly Bears");
                    t.battlefield(p, "Roc Hunter");
                    for k in kinds {
                        ids.push((p, k, t.battlefield(p, k), t.battlefield(p, k)));
                    }
                    if mode == 2 {
                        // A Vehicle with flying that's no creature.
                        t.battlefield(p, "Sky Skiff");
                    }
                }
                let pick: Vec<_> = ids.iter().filter(|x| x.1 == kinds[mode]).collect();
                t.answer_choose(P1, &[obj(pick[1].3)]);
                t.answer_choose(P2, &[obj(pick[2].3)]);
                let left = t.g.battlefield.len();
                let c = t.hand(P0, n);
                t.battlefield(P0, "Forest");
                t.cast(P0, c).modes(&[mode]).go();
                assert_eq!(mode_range(t), (1, 1, false));
                t.resolve_all();
                for p in [P1, P2] {
                    let x = pick[p.idx()];
                    let mut o = chosen_among(t, p);
                    o.sort_by_key(|e| e.object());
                    assert_eq!(o, vec![obj(x.2), obj(x.3)], "{p:?}'s {}", x.1);
                    assert!(t.on_battlefield(x.2) && t.zone(x.3) == Zone::Graveyard(p));
                }
                // Nothing else: the Forest came, two permanents went.
                assert_eq!(t.g.battlefield.len(), left + 1 - 2);
            }
        }),
    ]);
}
