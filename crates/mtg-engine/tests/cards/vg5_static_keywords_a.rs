//! Structure-coverage tests (item `verified-gap-5`): static abilities that say when a
//! creature can or can't attack, block or be blocked, and static abilities that give their
//! source a keyword as long as a condition holds — each alone keeping a round-trip card
//! from being verified. Each case checks the condition false (with a decoy for each of its
//! qualifiers, just short of its number) and true, and that it stops when the condition
//! does; attacks and blocks are declared, not only asked about.

use super::vg5_keywords_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

use KeywordKind as K;

/// Exiles `id`.
fn gone(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    t.g.recompute();
}

/// Whether P1's declared block of `a` by `b` is accepted. Stops in the declare blockers
/// step.
fn block_happens(t: &mut TestGame, b: ObjectId, a: ObjectId) -> bool {
    blocked(t, P1, &[(b, a)]);
    blockers_of(t, a) == vec![b]
}

#[test]
fn attack_and_block_restrictions() {
    cr!("502.3", "506.2", "508.1c", "509.1b", "604.2", "611.3a", "613.4c", "702.195a", "702.195b");
    cases(&[
        // "This creature can't attack if defending player controls an untapped creature
        // with power 2 or less."
        ("Mogg Jailer", |t, n| {
            // P1's permanent, whether it's tapped, and whether the Jailer may attack.
            for (name, tap, ok) in [
                ("Grizzly Bears", false, false),
                ("Grizzly Bears", true, true),
                ("Llanowar Elves", false, false),
                ("Hill Giant", false, true),
                ("Voltaic Key", false, true),
            ] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let other = t.battlefield(P0, "Grizzly Bears");
                let pw = t.battlefield(P1, "Ajani Goldmane");
                let x = t.battlefield(P1, name);
                if tap {
                    t.g.tap(x);
                }
                t.advance_to(P0, Step::BeginningOfCombat);
                assert!(may_attack(t, other, pl(P1)), "another creature");
                assert_eq!(may_attack(t, c, obj(pw)), ok, "its controller defends");
                assert_eq!(attacks(t, c, pl(P1)), ok, "{name}, tapped: {tap}");
            }
            // Two of them stop it as well.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Llanowar Elves");
            // A battle that P1 protects: P1 is the defending player there too.
            let siege = t.enter(P0, "Invasion of Segovia");
            t.resolve_all();
            assert!(!may_attack(t, c, obj(siege)));
            assert!(!attacks(t, c, pl(P1)));
        }),
        // "The Lion-Turtle can't attack or block unless there are three or more Lesson
        // cards in your graveyard."
        ("The Lion-Turtle", |t, n| {
            for lessons in [2, 3, 4] {
                let ok = lessons >= 3;
                for attacking in [true, false] {
                    *t = TestGame::new(2);
                    let c = t.battlefield(P0, n);
                    let x = t.battlefield(P1, "Hill Giant");
                    let other = t.battlefield(P0, "Hill Giant");
                    gy_n(t, P0, "Environmental Sciences", lessons);
                    gy_n(t, P0, "Lightning Bolt", 3);
                    gy_n(t, P1, "Environmental Sciences", 3);
                    if attacking {
                        assert!(may_attack(t, other, pl(P1)), "another creature");
                        assert_eq!(attacks(t, c, pl(P1)), ok, "{lessons} Lessons");
                    } else {
                        p1_declared(t, &[x]);
                        assert!(t.g.can_block(other, x), "another creature");
                        assert_eq!(t.g.can_block(c, x), ok, "{lessons} Lessons");
                        blocked(t, P0, &[(c, x)]);
                        assert_eq!(!blockers_of(t, x).is_empty(), ok);
                    }
                }
            }
        }),
        // "This creature can't attack or block unless you control seven or more lands."
        ("Topiary Stomper", |t, n| {
            for lands in [6, 7, 8] {
                let ok = lands >= 7;
                for attacking in [true, false] {
                    *t = TestGame::new(2);
                    let c = t.battlefield(P0, n);
                    let x = t.battlefield(P1, "Hill Giant");
                    let other = t.battlefield(P0, "Hill Giant");
                    t.lands(P0, "Forest", lands);
                    t.battlefield(P0, "Voltaic Key");
                    t.lands(P1, "Forest", 7);
                    if attacking {
                        assert!(may_attack(t, other, pl(P1)), "another creature");
                        assert_eq!(attacks(t, c, pl(P1)), ok, "{lands} lands");
                    } else {
                        p1_declared(t, &[x]);
                        assert!(t.g.can_block(other, x), "another creature");
                        assert_eq!(t.g.can_block(c, x), ok, "{lands} lands");
                        blocked(t, P0, &[(c, x)]);
                        assert_eq!(!blockers_of(t, x).is_empty(), ok);
                    }
                }
            }
        }),
        // "This creature can't attack unless defending player controls a blue permanent."
        ("Whimwader", |t, n| {
            *t = TestGame::new(3);
            // Whimwader itself is blue, and P0's.
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Island");
            let e = t.battlefield(P2, "Back to Basics");
            assert!(!may_attack(t, c, pl(P1)) && may_attack(t, other, pl(P1)));
            assert!(may_attack(t, c, pl(P2)), "a blue noncreature permanent");
            // The controller of a planeswalker and the protector of a battle defend too.
            for (p, ok) in [(P1, false), (P2, true)] {
                let ajani = t.battlefield(p, "Ajani Goldmane");
                assert_eq!(may_attack(t, c, obj(ajani)), ok, "{p:?}'s planeswalker");
                t.answer_choose(P0, &[pl(p)]);
                let siege = t.enter(P0, "Invasion of Segovia");
                t.resolve_all();
                assert_eq!(may_attack(t, c, obj(siege)), ok, "a battle {p:?} protects");
            }
            gone(t, e);
            assert!(!may_attack(t, c, pl(P2)));
            assert!(!attacks(t, c, pl(P1)));
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Fortress Crab");
            t.battlefield(P1, "Fortress Crab");
            assert!(attacks(t, c, pl(P1)), "two blue permanents");
        }),
        // "This creature can't block creatures with power greater than this creature's
        // power."
        ("Spitfire Handler", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Durkwood Boars");
            let weak = t.battlefield(P0, "Raging Goblin");
            let one = t.battlefield(P1, "Llanowar Elves");
            let two = t.battlefield(P1, "Grizzly Bears");
            let three = t.battlefield(P1, "Hill Giant");
            p1_declared(t, &[one, two, three]);
            assert!(t.g.can_block(c, one), "the same power");
            assert!(!t.g.can_block(c, two) && !t.g.can_block(c, three));
            assert!(t.g.can_block(other, three) && t.g.can_block(weak, three));
            // Its power as blocks are declared, not its printed power.
            t.lands(P0, "Mountain", 1);
            act(t, P0, c, "+1/+0", &[]).expect("{R}");
            t.resolve_all();
            assert_eq!(pt(t, c), (2, 1));
            assert!(t.g.can_block(c, two) && !t.g.can_block(c, three));
            blocked(t, P0, &[(c, two)]);
            assert_eq!(blockers_of(t, two), vec![c]);
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let two = t.battlefield(P1, "Grizzly Bears");
            p1_declared(t, &[two]);
            blocked(t, P0, &[(c, two)]);
            assert!(blockers_of(t, two).is_empty());
        }),
        // "This creature can't block white creatures with power 2 or greater."
        ("Orcish Veteran", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let w2 = t.battlefield(P1, "Alaborn Trooper");
            let w1 = t.battlefield(P1, "Border Guard");
            let g2 = t.battlefield(P1, "Grizzly Bears");
            let w3 = t.battlefield(P1, "Siege Mastodon");
            p1_declared(t, &[w2, w1, g2, w3]);
            assert!(!t.g.can_block(c, w2), "white with power 2");
            assert!(!t.g.can_block(c, w3), "white with power 3");
            assert!(t.g.can_block(other, w2) && t.g.can_block(other, w3));
            assert!(t.g.can_block(c, w1), "power 1");
            assert!(t.g.can_block(c, g2), "not white");
            blocked(t, P0, &[(c, w2)]);
            assert!(blockers_of(t, w2).is_empty());
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let w1 = t.battlefield(P1, "Border Guard");
            p1_declared(t, &[w1]);
            blocked(t, P0, &[(c, w1)]);
            assert_eq!(blockers_of(t, w1), vec![c]);
        }),
        // "Bombur doesn't untap during your untap step unless you have an enduring story."
        ("Bombur, Gentle Dreamer", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let key = t.battlefield(P0, "Voltaic Key");
            // P1 has an enduring story, which isn't P0's.
            t.battlefield(P1, "Ori, Keeper of Songs");
            t.lands(P1, "Voltaic Key", 2);
            t.settle();
            assert!(kw::storied::has_enduring_story(&t.g, P1));
            assert!(!kw::storied::has_enduring_story(&t.g, P0), "two");
            t.g.tap(c);
            t.g.tap(b);
            p0_next_main(t);
            assert!(tapped(t, c) && !tapped(t, b));
            // A third artifact or legendary permanent; the story outlasts it.
            let third = t.battlefield(P0, "Voltaic Key");
            t.settle();
            assert!(kw::storied::has_enduring_story(&t.g, P0));
            gone(t, third);
            gone(t, key);
            ruling!("Bombur, Gentle Dreamer", "Once you have an enduring story, you have it for the rest of the game, even if you lose control of some or all of your storied permanents.");
            assert!(tapped(t, c));
            p0_next_main(t);
            assert!(!tapped(t, c));
            // With no storied permanent left, and for another Bombur.
            gone(t, c);
            let c = t.battlefield(P0, n);
            t.g.tap(c);
            p0_next_main(t);
            assert!(!tapped(t, c));
        }),
    ]);
}

#[test]
fn evasion_statics() {
    cr!("509.1b", "604.2", "608.2i", "611.3a", "702.122a", "702.167a");
    cases(&[
        // "This creature can't be blocked as long as defending player controls an
        // enchantment."
        ("Bubbling Beebles", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Voltaic Key");
            declared(t, &[c, other]);
            assert!(t.g.can_block(b, c), "your enchantment; their artifact");
            let e = t.battlefield(P1, "Glorious Anthem");
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            gone(t, e);
            assert!(t.g.can_block(b, c));
            t.battlefield(P1, "Glorious Anthem");
            assert!(!block_happens(t, b, c));
            // The player it attacks is the defending player, not another opponent.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P2, "Glorious Anthem");
            declared(t, &[c]);
            assert!(t.g.can_block(b, c), "P2 has it, P1 defends");
        }),
        // "This creature can't be blocked as long as defending player controls an untapped
        // land."
        ("Hazy Homunculus", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Voltaic Key");
            let l = t.battlefield(P1, "Forest");
            t.g.tap(l);
            declared(t, &[c, other]);
            assert!(t.g.can_block(b, c), "tapped; yours; an artifact");
            t.g.untap(l);
            t.g.recompute();
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            assert!(!block_happens(t, b, c));
            // The player it attacks is the defending player, not another opponent.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P2, "Forest");
            declared(t, &[c]);
            assert!(t.g.can_block(b, c), "P2 has it, P1 defends");
        }),
        // "Ayesha Tanaka can't be blocked as long as defending player controls three or
        // more artifacts."
        ("Ayesha Tanaka, Armorer", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.lands(P0, "Voltaic Key", 3);
            t.lands(P1, "Voltaic Key", 2);
            declared(t, &[c, other]);
            assert!(t.g.can_block(b, c), "two artifacts");
            let third = t.battlefield(P1, "Voltaic Key");
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            gone(t, third);
            assert!(t.g.can_block(b, c));
            t.lands(P1, "Voltaic Key", 2);
            assert!(!block_happens(t, b, c), "four artifacts");
            // The player she attacks is the defending player, not another opponent.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.lands(P2, "Voltaic Key", 3);
            declared(t, &[c]);
            assert!(t.g.can_block(b, c), "P2 has them, P1 defends");
        }),
        // Watertight Gondola: "Descend 8 — This Vehicle can't be blocked as long as there
        // are eight or more permanent cards in your graveyard."
        ("Waterlogged Hulk // Watertight Gondola", |t, n| {
            let hulk = t.battlefield(P0, n);
            let island = t.graveyard(P0, "Island");
            t.lands(P0, "Wastes", 3);
            t.battlefield(P0, "Island");
            t.answer_choose(P0, &[obj(island)]);
            act(t, P0, hulk, "craft", &[]).expect("{3}{U}");
            t.resolve_all();
            let c = t.g.current(hulk);
            assert_eq!(t.obj_now(c).chars.name, "Watertight Gondola");
            assert_eq!(t.zone(island), Zone::Exile);
            p0_next_main(t);
            let crew = t.battlefield(P0, "Llanowar Elves");
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_choose(P0, &[obj(crew)]);
            act(t, P0, c, "crew", &[]).expect("crew 1");
            t.resolve_all();
            gy_n(t, P0, "Grizzly Bears", 3);
            gy_n(t, P0, "Forest", 4);
            gy_n(t, P0, "Lightning Bolt", 5);
            gy_n(t, P1, "Forest", 8);
            declared(t, &[c, other]);
            assert!(t.g.can_block(b, c), "seven permanent cards");
            t.graveyard(P0, "Voltaic Key");
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            t.graveyard(P0, "Forest");
            assert!(!t.g.can_block(b, c), "nine");
            assert!(!block_happens(t, b, c));
        }),
        // "This creature can't be blocked by creatures with power 2 or greater as long as
        // defending player controls a snow land."
        ("Arctic Foxes", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let two = t.battlefield(P1, "Grizzly Bears");
            let one = t.battlefield(P1, "Llanowar Elves");
            let three = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Snow-Covered Forest");
            t.battlefield(P1, "Forest");
            t.battlefield(P1, "Icehide Golem");
            declared(t, &[c, other]);
            assert!(t.g.can_block(two, c), "your snow land; a snow creature");
            let l = t.battlefield(P1, "Snow-Covered Forest");
            assert!(!t.g.can_block(two, c), "power 2");
            assert!(!t.g.can_block(three, c), "power 3");
            assert!(t.g.can_block(one, c), "power 1");
            assert!(t.g.can_block(two, other));
            gone(t, l);
            assert!(t.g.can_block(two, c));
            t.battlefield(P1, "Snow-Covered Forest");
            assert!(!block_happens(t, two, c));
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let one = t.battlefield(P1, "Llanowar Elves");
            t.battlefield(P1, "Snow-Covered Forest");
            declared(t, &[c]);
            assert!(block_happens(t, one, c));
            // The player it attacks is the defending player, not another opponent.
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P2, "Snow-Covered Forest");
            declared(t, &[c]);
            assert!(t.g.can_block(b, c), "P2 has it, P1 defends");
        }),
        // "This creature can't be blocked by Knights or Walls."
        ("Rampart Smasher", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let k = t.battlefield(P1, "Knight of New Benalia");
            let w = t.battlefield(P1, "Fortified Rampart");
            let b = t.battlefield(P1, "Alaborn Trooper");
            declared(t, &[c, other]);
            assert!(!t.g.can_block(k, c) && !t.g.can_block(w, c));
            assert!(t.g.can_block(b, c));
            assert!(t.g.can_block(k, other) && t.g.can_block(w, other));
            assert!(!block_happens(t, w, c));
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Alaborn Trooper");
            declared(t, &[c]);
            assert!(block_happens(t, b, c));
        }),
        // "This creature can't be blocked if an artifact entered the battlefield under your
        // control this turn."
        ("Fugitive Droid", |t, n| {
            let c = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P1, "Grizzly Bears");
            // A turn later: the Droid itself is an artifact that entered.
            p0_next_main(t);
            etb(t, P1, "Voltaic Key");
            etb(t, P0, "Glorious Anthem");
            declared(t, &[c, other]);
            assert!(t.g.can_block(b, c), "an opponent's; an enchantment");
            let k = etb(t, P0, "Voltaic Key");
            assert!(!t.g.can_block(b, c) && t.g.can_block(b, other));
            gone(t, k);
            assert!(!t.g.can_block(b, c), "it entered this turn, though gone");
            etb(t, P0, "Voltaic Key");
            assert!(!t.g.can_block(b, c), "two of them");
            assert!(!block_happens(t, b, c));
            etb(t, P0, "Voltaic Key");
            p0_next_main(t);
            declared(t, &[c]);
            assert!(t.g.can_block(b, c), "this turn");
            assert!(block_happens(t, b, c));
        }),
    ]);
}

/// "This creature can't attack if defending player controls ...": with several opponents it
/// may attack those who don't control such a creature (CR 802.2a).
#[test]
fn a_creature_cant_attack_just_the_players_who_control_what_stops_it() {
    cr!("506.2", "508.1c", "508.5a", "802.2a", "802.3a");
    ruling!(
        "Orgg",
        "Whether or not the creatures could attack or block is not important, just whether or not the defending player controls such a creature."
    );
    let mut wrong = vec![];
    // (card, a creature that stops it, one that doesn't.) Mogg Jailer: "an untapped
    // creature with power 2 or less". Orgg and Goblin Mutant: "... with power 3 or greater".
    for (n, stops, fine) in [
        ("Mogg Jailer", "Grizzly Bears", "Hill Giant"),
        ("Orgg", "Hill Giant", "Grizzly Bears"),
        ("Goblin Mutant", "Hill Giant", "Grizzly Bears"),
    ] {
        supported(n);
        for (with, without) in [(P1, P2), (P2, P1)] {
            for (target, ok) in [(without, true), (with, false)] {
                let mut t = TestGame::new(3);
                let c = t.battlefield(P0, n);
                t.battlefield(with, stops);
                t.battlefield(without, fine);
                if attacks(&mut t, c, pl(target)) != ok {
                    wrong.push(format!(
                        "{n}: {with:?}'s {stops}; attacks {target:?}: {}",
                        !ok
                    ));
                }
            }
            // Tapped, the creature stops nothing.
            let mut t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let x = t.battlefield(with, stops);
            t.g.tap(x);
            if !attacks(&mut t, c, pl(with)) {
                wrong.push(format!("{n}: a tapped {stops}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Checks that `c` has `k` exactly when `want`: then the keyword works, and another creature
/// of its controller's doesn't have it.
#[track_caller]
fn has(t: &mut TestGame, c: ObjectId, k: K, want: bool, why: &str) {
    assert_eq!(kw(t, c, k), want, "{why}");
    if want {
        trial(t, |t| {
            let other = t.battlefield(P0, "Hill Giant");
            assert!(!kw(t, other, k), "{why}: only this creature");
        });
        // (Persist is shown by the cases themselves.)
        if k != K::Persist {
            works(t, c, &[k]);
        }
    }
}

#[test]
fn conditional_keywords_from_what_is_controlled() {
    cr!(
        "109.5", "603.10a", "604.2", "611.3a", "613.1f", "702.2b", "702.9b", "702.10b", "702.15b",
        "702.18a", "702.20b", "702.79a", "702.184a", "722.2b"
    );
    cases(&[
        // "This creature has deathtouch as long as you control a Liliana planeswalker."
        ("Arisen Gorgon", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Ajani Goldmane");
            t.battlefield(
                P0,
                "Liliana, Heretical Healer // Liliana, Defiant Necromancer",
            );
            t.battlefield(P1, "Liliana, Untouched by Death");
            has(
                t,
                c,
                K::Deathtouch,
                false,
                "Ajani; a creature; an opponent's",
            );
            let l = t.battlefield(P0, "Liliana, Untouched by Death");
            has(t, c, K::Deathtouch, true, "a Liliana planeswalker");
            gone(t, l);
            has(t, c, K::Deathtouch, false, "gone");
            t.battlefield(P0, "Liliana, Untouched by Death");
            let w = t.battlefield(P1, "Canopy Gorger");
            t.attack(&[(c, pl(P1))], &[(w, c)]);
            t.resolve_all();
            assert!(!t.on_battlefield(w), "3 damage to a 6/5");
        }),
        // "This creature has deathtouch as long as you control at least three other snow
        // permanents."
        ("Ice-Fang Coatl", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Snow-Covered Forest");
            t.battlefield(P0, "Icehide Golem");
            t.lands(P0, "Forest", 2);
            t.lands(P1, "Snow-Covered Forest", 3);
            has(t, c, K::Deathtouch, false, "two others");
            let third = t.battlefield(P0, "Snow-Covered Forest");
            has(t, c, K::Deathtouch, true, "three others");
            gone(t, third);
            has(t, c, K::Deathtouch, false, "two others");
            t.battlefield(P0, "Icebind Pillar");
            t.battlefield(P0, "Snow-Covered Forest");
            has(t, c, K::Deathtouch, true, "four others");
            let w = t.battlefield(P1, "Canopy Gorger");
            p1_declared(t, &[w]);
            blocked(t, P0, &[(c, w)]);
            t.advance_to(P1, Step::EndOfCombat);
            t.resolve_all();
            assert!(!t.on_battlefield(w), "1 damage to a 6/5");
        }),
        // "This creature has haste as long as no opponent controls a white or blue
        // creature."
        ("Kavu Runner", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield_sick(P0, n);
            t.battlefield(P0, "Alaborn Trooper");
            t.battlefield(P0, "Fortress Crab");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P2, "Back to Basics");
            has(t, c, K::Haste, true, "yours; green; noncreatures");
            for (p, name) in [(P1, "Alaborn Trooper"), (P2, "Fortress Crab")] {
                let x = t.battlefield(p, name);
                has(t, c, K::Haste, false, name);
                assert!(!may_attack(t, c, pl(P1)));
                gone(t, x);
                has(t, c, K::Haste, true, "gone");
            }
            assert!(attacks(t, c, pl(P1)));
        }),
        // "This creature has lifelink as long as you control a Desert or there is a Desert
        // card in your graveyard."
        ("Solitary Camel", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            t.graveyard(P0, "Forest");
            t.battlefield(P1, "Desert of the Glorified");
            t.graveyard(P1, "Desert of the Glorified");
            has(t, c, K::Lifelink, false, "an opponent's Deserts");
            let d = t.battlefield(P0, "Desert of the Glorified");
            has(t, c, K::Lifelink, true, "you control one");
            gone(t, d);
            has(t, c, K::Lifelink, false, "gone");
            t.graveyard(P0, "Desert of the Glorified");
            has(t, c, K::Lifelink, true, "one in your graveyard");
            t.graveyard(P0, "Desert of the Glorified");
            has(t, c, K::Lifelink, true, "two in your graveyard");
            ruling!("Solitary Camel", "There is also no extra bonus for both controlling one and having one in your graveyard.");
            t.battlefield(P0, "Desert of the Glorified");
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
        }),
        // "This creature has lifelink as long as you control a white or black permanent."
        ("Abzan Kin-Guard", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Stone Golem");
            t.battlefield(P0, "Swamp");
            t.battlefield(P1, "Alaborn Trooper");
            t.battlefield(P1, "Felhide Minotaur");
            has(t, c, K::Lifelink, false, "red, colorless; an opponent's");
            for name in ["Stony Silence", "Felhide Minotaur"] {
                let x = t.battlefield(P0, name);
                has(t, c, K::Lifelink, true, name);
                gone(t, x);
                has(t, c, K::Lifelink, false, "gone");
            }
            t.battlefield(P0, "Greed");
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
        }),
        // "This creature has persist as long as you control a black creature."
        ("Rattleblaze Scarecrow", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Greed");
            t.battlefield(P1, "Hill Giant");
            has(t, c, K::Haste, false, "an opponent's red creature");
            t.battlefield(P0, "Hill Giant");
            has(t, c, K::Haste, true, "a red creature");
            t.battlefield(P1, "Felhide Minotaur");
            has(
                t,
                c,
                K::Persist,
                false,
                "a black noncreature; an opponent's",
            );
            kill(t, c);
            assert!(!t.on_battlefield(c));
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Felhide Minotaur");
            has(t, c, K::Persist, true, "a black creature");
            kill(t, c);
            assert!(t.on_battlefield(c), "persist");
            assert_eq!(t.counters(c, "-1/-1"), 1);
            assert_eq!(pt(t, c), (4, 2));
            kill(t, c);
            assert!(!t.on_battlefield(c), "it had a -1/-1 counter");
            // Dying together with the black creature, it had persist as it left.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Felhide Minotaur");
            cast_resolve(t, P0, "Day of Judgment", &[]);
            assert!(t.on_battlefield(c));
            assert_eq!(t.counters(c, "-1/-1"), 1);
        }),
        // "This creature has shroud as long as you control another artifact creature."
        ("Drill-Skimmer", |t, n| {
            let c = t.battlefield(P0, n);
            let dummy = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Voltaic Key");
            t.battlefield(P1, "Stone Golem");
            has(t, c, K::Shroud, false, "itself; not both; an opponent's");
            assert!(can_target(t, P0, "Giant Growth", obj(c), obj(dummy)));
            let g = t.battlefield(P0, "Stone Golem");
            has(t, c, K::Shroud, true, "another artifact creature");
            for p in [P0, P1] {
                assert!(!can_target(t, p, "Giant Growth", obj(c), obj(dummy)));
            }
            gone(t, g);
            has(t, c, K::Shroud, false, "gone");
        }),
        // "This creature has vigilance as long as you control a white creature."
        ("Thornwatch Scarecrow", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Alaborn Trooper");
            has(
                t,
                c,
                K::Vigilance,
                false,
                "a white noncreature; an opponent's",
            );
            let w = t.battlefield(P0, "Alaborn Trooper");
            has(t, c, K::Vigilance, true, "a white creature");
            gone(t, w);
            has(t, c, K::Vigilance, false, "gone");
            t.battlefield(P0, "Alaborn Trooper");
            declared(t, &[c]);
            assert!(t.g.is_attacking(c) && !tapped(t, c));
        }),
        // "3+ | Flying, haste" (6/5)
        ("Galvanizing Sawship", |t, n| {
            let c = t.battlefield_sick(P0, n);
            let two = t.battlefield(P0, "Grizzly Bears");
            let one = t.battlefield(P0, "Llanowar Elves");
            let b = t.battlefield(P1, "Grizzly Bears");
            for (crew, counters) in [(two, 2), (one, 3)] {
                t.answer_choose(P0, &[obj(crew)]);
                act(t, P0, c, "station", &[]).expect("station");
                assert!(tapped(t, crew));
                t.resolve_all();
                assert_eq!(t.counters(c, "charge"), counters);
                let on = counters == 3;
                assert_eq!(is_a(t, c, types::CardType::Creature), on);
                assert!(is_a(t, c, types::CardType::Artifact));
                has(t, c, K::Flying, on, "3+");
                has(t, c, K::Haste, on, "3+");
            }
            assert_eq!(pt(t, c), (6, 5));
            assert!(t.obj_now(c).chars.has_subtype("Spacecraft"));
            declared(t, &[c]);
            assert!(t.g.is_attacking(c), "haste");
            assert!(!t.g.can_block(b, c), "flying");
            t.g.add_counters(obj(c), "charge", 1, None);
            has(t, c, K::Flying, true, "four counters");
            t.g.remove_counters(obj(c), "charge", 2);
            has(t, c, K::Flying, false, "two counters");
            assert!(!is_a(t, c, types::CardType::Creature));
        }),
    ]);
}

#[test]
fn conditional_keywords_from_a_count_or_history() {
    cr!(
        "109.5", "110.4a", "205.2a", "604.2", "608.2i", "611.3a", "613.1f", "702.4b", "702.9b",
        "702.16f", "702.16g"
    );
    cases(&[
        // "Delirium — This creature has double strike as long as there are four or more
        // card types among cards in your graveyard."
        ("Scourge Wolf", |t, n| {
            let c = t.battlefield(P0, n);
            // Legendary, basic and subtypes aren't card types; nor do numbers count.
            for x in [
                "Barktooth Warbeard",
                "Forest",
                "Lightning Bolt",
                "Giant Growth",
            ] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Voltaic Key");
            has(t, c, K::DoubleStrike, false, "three card types");
            let k = t.graveyard(P0, "Voltaic Key");
            has(t, c, K::DoubleStrike, true, "four");
            gone(t, k);
            has(t, c, K::DoubleStrike, false, "three again");
            *t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            ruling!(
                "Scourge Wolf",
                "The number of card types matters, not the number of cards."
            );
            for x in ["Stone Golem", "Lightning Bolt"] {
                t.graveyard(P0, x);
            }
            has(t, c, K::DoubleStrike, false, "three types on two cards");
            t.graveyard(P0, "Day of Judgment");
            has(t, c, K::DoubleStrike, true, "four types on three cards");
            t.graveyard(P0, "Forest");
            has(t, c, K::DoubleStrike, true, "five types");
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 20 - 2 * 2);
        }),
        // "Celebration — This creature has double strike as long as two or more nonland
        // permanents entered the battlefield under your control this turn."
        ("Gallant Pie-Wielder", |t, n| {
            let c = t.battlefield(P0, n);
            p0_next_main(t);
            etb(t, P0, "Grizzly Bears");
            etb(t, P0, "Forest");
            etb(t, P0, "Forest");
            etb(t, P1, "Grizzly Bears");
            has(t, c, K::DoubleStrike, false, "one; lands; an opponent's");
            let k = etb(t, P0, "Voltaic Key");
            has(t, c, K::DoubleStrike, true, "two nonland permanents");
            ruling!("Gallant Pie-Wielder", "The permanents that entered the battlefield don't need to remain on the battlefield or under your control.");
            gone(t, k);
            has(t, c, K::DoubleStrike, true, "one has left");
            etb(t, P0, "Grizzly Bears");
            has(t, c, K::DoubleStrike, true, "three");
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 20 - 2 * 2);
            after_turn(t);
            has(t, c, K::DoubleStrike, false, "this turn");
        }),
        // "Descend 4 — This creature has flying as long as there are four or more permanent
        // cards in your graveyard."
        ("Didact Echo", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            for x in ["Grizzly Bears", "Forest", "Voltaic Key"] {
                t.graveyard(P0, x);
            }
            gy_n(t, P0, "Lightning Bolt", 4);
            gy_n(t, P1, "Forest", 4);
            has(t, c, K::Flying, false, "three permanent cards");
            let e = t.graveyard(P0, "Glorious Anthem");
            has(t, c, K::Flying, true, "four");
            gone(t, e);
            has(t, c, K::Flying, false, "three again");
            t.graveyard(P0, "Ajani Goldmane");
            t.graveyard(P0, "Forest");
            has(t, c, K::Flying, true, "five");
            declared(t, &[c]);
            assert!(!t.g.can_block(b, c), "flying");
        }),
        // "Threshold — This creature has flying as long as there are seven or more cards in
        // your graveyard."
        ("Mystic Visionary", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            gy_n(t, P0, "Lightning Bolt", 6);
            gy_n(t, P1, "Lightning Bolt", 7);
            has(t, c, K::Flying, false, "six cards");
            let x = t.graveyard(P0, "Forest");
            has(t, c, K::Flying, true, "seven");
            gone(t, x);
            has(t, c, K::Flying, false, "six again");
            gy_n(t, P0, "Forest", 2);
            has(t, c, K::Flying, true, "eight");
            declared(t, &[c]);
            assert!(!t.g.can_block(b, c), "flying");
        }),
        // "Threshold — This creature has protection from green and from white as long as
        // there are seven or more cards in your graveyard."
        ("Masked Gorgon", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Grizzly Bears");
            let w = t.battlefield(P1, "Alaborn Trooper");
            let r = t.battlefield(P1, "Hill Giant");
            gy_n(t, P0, "Lightning Bolt", 6);
            gy_n(t, P1, "Lightning Bolt", 7);
            has(t, c, K::Protection, false, "six cards");
            let x = t.graveyard(P0, "Forest");
            assert_eq!(protected_from(t, c), vec![Color::White, Color::Green]);
            // The probing spells went to P0's graveyard too: back to six cards.
            assert!(kw(t, c, K::Protection));
            let extra = gy(t, P0);
            for id in extra.iter().skip(6) {
                gone(t, *id);
            }
            assert_eq!((t.graveyard_size(P0), t.zone(x)), (6, Zone::Exile));
            declared(t, &[c]);
            assert!([g, w, r].iter().all(|b| t.g.can_block(*b, c)), "six cards");
            t.graveyard(P0, "Forest");
            assert!(!t.g.can_block(g, c) && !t.g.can_block(w, c));
            assert!(t.g.can_block(r, c), "red");
            assert!(!block_happens(t, g, c));
        }),
    ]);
}
