//! Structure-coverage tests (item `verified-gap-5`): spells that return target creatures or
//! permanents to their owners' hands with a rider, and spells that return themselves to
//! their owner's hand if a condition holds (the Pulses, and clash), each alone keeping a
//! round-trip card from being verified. Each case checks the exact set of legal targets, an
//! object whose owner isn't its controller, each rider, and each condition on both sides of
//! its boundary.

use super::vg5_common::*;
use super::vg5_return::*;
use super::vg5_return_2::*;
use super::vg5_return_3::play_half;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn bounce_with_a_rider() {
    cr!("115.1a", "601.2c", "608.2c", "400.3", "400.7");
    cases(&[
        // "Return target creature and all Auras attached to it to their owners' hands."
        ("Hubris", |t, n| {
            cr!("303.4");
            let c = lent(t, P0, "Hill Giant", P1);
            let d = t.battlefield(P0, "Craw Wurm");
            let mine = t.battlefield(P0, "Pacifism");
            let theirs = t.battlefield(P1, "Holy Strength");
            let borrowed = lent(t, P1, "Unholy Strength", P0);
            for a in [mine, theirs, borrowed] {
                assert!(t.g.attach(a, obj(c)));
            }
            let eq = t.battlefield(P1, "Bonesplitter");
            assert!(t.g.attach(eq, obj(c)));
            let elsewhere = t.battlefield(P0, "Holy Strength");
            assert!(t.g.attach(elsewhere, obj(d)));
            play(t, n, &[&[obj(c)]]);
            legal(t, &[c, d]);
            went(t, &[c, mine], Zone::Hand(P0));
            went(t, &[theirs, borrowed], Zone::Hand(P1));
            unmoved(t, &[eq, elsewhere, d]);
            // No Auras: just the creature.
            let e = t.battlefield(P1, "Grizzly Bears");
            play(t, n, &[&[obj(e)]]);
            went(t, &[e], Zone::Hand(P1));
        }),
        // "Return target creature to its owner's hand. Its controller loses 1 life."
        ("Vapor Snag", |t, n| {
            cr!("119.3", "608.2h");
            let c = lent(t, P0, "Hill Giant", P1);
            let d = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            play(t, n, &[&[obj(c)]]);
            legal(t, &[c, d]);
            went(t, &[c], Zone::Hand(P0));
            unmoved(t, &[d, r]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 19), "not its owner");
            play(t, n, &[&[obj(d)]]);
            assert_eq!((t.life(P0), t.life(P1)), (19, 19));
        }),
        // "Return target creature to its owner's hand. If you've discarded a card this
        // turn, draw a card."
        ("Recalibrate", |t, n| {
            cr!("701.9a", "121.1");
            // P0 discarded a card, but last turn; P1 discards one this turn.
            let x = t.hand(P0, "Shock");
            t.g.discard(P0, x, None);
            t.advance_to(P1, Step::PrecombatMain);
            let y = t.hand(P1, "Shock");
            t.g.discard(P1, y, None);
            let a = lent(t, P0, "Hill Giant", P1);
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            let lib = t.library_size(P0);
            play(t, n, &[&[obj(a)]]);
            legal(t, &[a, b]);
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &[b, r]);
            assert_eq!(t.library_size(P0), lib, "no card is drawn");
            let z = t.hand(P0, "Shock");
            t.g.discard(P0, z, None);
            let hand = t.hand_size(P0);
            play(t, n, &[&[obj(b)]]);
            went(t, &[b], Zone::Hand(P1));
            assert_eq!((t.library_size(P0), t.hand_size(P0)), (lib - 1, hand + 1));
        }),
        // "Return target creature you control and target creature you don't control to their
        // owners' hands."
        ("Peel from Reality", |t, n| {
            *t = TestGame::new(3);
            let a = lent(t, P1, "Hill Giant", P0);
            let a2 = t.battlefield(P0, "Grizzly Bears");
            let b = lent(t, P0, "Craw Wurm", P1);
            let b2 = t.battlefield(P2, "Grizzly Bears");
            let r = [t.battlefield(P0, "Sol Ring"), t.battlefield(P1, "Sol Ring")];
            play(t, n, &[&[obj(a)], &[obj(b)]]);
            legal_from_end(t, 1, &ents(&[a, a2]), (1, 1));
            legal_from_end(t, 0, &ents(&[b, b2]), (1, 1));
            went(t, &[a], Zone::Hand(P1));
            went(t, &[b], Zone::Hand(P0));
            unmoved(t, &[a2, b2]);
            unmoved(t, &r);
        }),
        // "Return target creature you don't control to its owner's hand."
        ("Dead // Gone", |t, n| {
            cr!("709.3a");
            let a = lent(t, P0, "Hill Giant", P1);
            let b = t.battlefield(P1, "Grizzly Bears");
            let stay = [
                lent(t, P1, "Grizzly Bears", P0),
                t.battlefield(P1, "Sol Ring"),
            ];
            let lands = ["Mountain", "Wastes", "Wastes"];
            let s = play_half(t, n, 1, &lands, &[&[obj(a)]]);
            legal(t, &[a, b]);
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[b]);
            assert_eq!(t.zone(s), Zone::Graveyard(P0));
        }),
        // "Return target creature you don't control with mana value 3 or less to its
        // owner's hand." (Adventure)
        ("Beluna's Gatekeeper // Entry Denied", |t, n| {
            cr!("202.3", "716.3a", "716.3d");
            let a = lent(t, P0, "Centaur Courser", P1);
            let b = t.battlefield(P1, "Grizzly Bears");
            let stay = [
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P1, "Sol Ring"),
            ];
            let s = play_half(t, n, 1, &["Island", "Wastes"], &[&[obj(a)]]);
            legal(t, &[a, b]);
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &stay);
            unmoved(t, &[b]);
            super::vg5_return_3::then_cast_from_exile(t, s, n);
            assert_eq!(pt(t, s), (6, 5));
            ruling!(
                "Beluna's Gatekeeper // Entry Denied",
                "If an Adventure spell leaves the stack in any way other than resolving (most likely by being countered or by failing to resolve because its targets have all become illegal), that card won't be exiled"
            );
            t.lands(P0, "Island", 2);
            let c = t.hand(P0, n);
            let s = t
                .cast(P0, c)
                .method(mtg_engine::object::CastMethod::Half(1))
                .target(b)
                .go();
            t.g.destroy(b, None);
            t.resolve_all();
            assert_eq!(t.zone(s), Zone::Graveyard(P0));
        }),
        // "Kicker {W} / Return target creature to its owner's hand. Draw a card. If this
        // spell was kicked, you gain 3 life."
        ("Tolarian Geyser", |t, n| {
            cr!("702.33a", "702.33d", "121.1", "119.3");
            let a = lent(t, P0, "Hill Giant", P1);
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Plains");
            t.cast(P0, c).kicked(false).target(a).go();
            legal(t, &[a, b]);
            assert_eq!(open_lands(t, P0), 1);
            t.resolve_all();
            went(t, &[a], Zone::Hand(P0));
            unmoved(t, &[b, r]);
            assert_eq!((t.hand_size(P0), t.library_size(P0)), (2, 29));
            assert_eq!(t.life(P0), 20, "not kicked");
            let c = pay(t, P0, n);
            one_land_short(t, c, true, &[obj(b)]);
            t.cast(P0, c).kicked(true).target(b).go();
            assert_eq!(open_lands(t, P0), 0, "{{2}}{{U}}{{W}}");
            t.resolve_all();
            went(t, &[b], Zone::Hand(P1));
            assert_eq!((t.hand_size(P0), t.library_size(P0)), (3, 28));
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
        }),
        // "Kicker {2}{B} / Return target creature or planeswalker you don't control to its
        // owner's hand. If this spell was kicked, put that permanent on the bottom of its
        // owner's library instead."
        ("Rona's Vortex", |t, n| {
            cr!("702.33a", "702.33d");
            let a = lent(t, P0, "Hill Giant", P1);
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let b = t.battlefield(P1, "Grizzly Bears");
            let stay = [
                lent(t, P1, "Grizzly Bears", P0),
                t.battlefield(P0, "Ajani Goldmane"),
                t.battlefield(P1, "Sol Ring"),
            ];
            let c = pay(t, P0, n);
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).kicked(false).target(pw).go();
            legal(t, &[a, pw, b]);
            assert_eq!(open_lands(t, P0), 3);
            t.resolve_all();
            went(t, &[pw], Zone::Hand(P1));
            unmoved(t, &stay);
            unmoved(t, &[a, b]);
            let c = pay(t, P0, n);
            one_land_short(t, c, true, &[obj(a)]);
            t.cast(P0, c).kicked(true).target(a).go();
            legal(t, &[a, b]);
            assert_eq!(open_lands(t, P0), 0, "{{U}} and {{2}}{{B}}");
            t.resolve_all();
            went(t, &[a], Zone::Library(P0));
            assert_eq!(t.g.player(P0).library[0], t.g.current(a), "the bottom");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
            unmoved(t, &stay);
        }),
    ]);
}

#[test]
fn rivers_grasp() {
    cr!("601.2c", "608.2c", "701.9a", "701.20a");
    // "If {U} was spent to cast this spell, return up to one target creature to its owner's
    // hand. If {B} was spent to cast this spell, target player reveals their hand, you
    // choose a nonland card from it, then that player discards that card."
    let n = "River's Grasp";
    supported(n);
    ruling!(
        "River's Grasp",
        "This spell cares about what mana was spent to pay its total cost, not just what mana was spent to pay the hybrid mana symbol in its cost."
    );
    ruling!(
        "River's Grasp",
        "It doesn’t matter how much mana of that color was spent; the effect isn’t multiplied."
    );
    for (lands, blue, black) in [
        (["Island", "Wastes", "Wastes", "Wastes"], true, false),
        (["Swamp", "Swamp", "Swamp", "Wastes"], false, true),
        (["Island", "Swamp", "Island", "Swamp"], true, true),
    ] {
        let mut t = TestGame::new(2);
        let a = lent(&mut t, P0, "Hill Giant", P1);
        let b = t.battlefield(P1, "Grizzly Bears");
        let r = t.battlefield(P1, "Sol Ring");
        let hand = ["Shock", "Forest", "Divination"].map(|c| t.hand(P1, c));
        for l in lands {
            t.battlefield(P0, l);
        }
        let c = t.hand(P0, n);
        t.answer_choose(P0, &[obj(hand[2])]);
        t.cast(P0, c).target(a).target(P1).go();
        legal_from_end(&t, 1, &ents(&[a, b]), (0, 1));
        legal_from_end(&t, 0, &[pl(P0), pl(P1)], (1, 1));
        t.resolve_all();
        unmoved(&t, &[b, r, hand[0], hand[1]]);
        if blue {
            went(&t, &[a], Zone::Hand(P0));
        } else {
            unmoved(&t, &[a]);
        }
        if black {
            chose_among(&t, P0, &[hand[0], hand[2]], (1, 1));
            went(&t, &[hand[2]], Zone::Graveyard(P1));
        } else {
            assert!(choices_of(&t, P0).is_empty());
            unmoved(&t, &[hand[2]]);
        }
    }
    // "Up to one": no creature.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    let h = t.hand(P1, "Shock");
    for l in ["Island", "Swamp", "Wastes", "Wastes"] {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, n);
    t.cast(P0, c).targets(&[]).target(P1).go();
    t.resolve_all();
    unmoved(&t, &[a]);
    went(&t, &[h], Zone::Graveyard(P1));
    // A copy wasn't cast: no mana was spent on it.
    ruling!(
        "River's Grasp",
        "If this spell is copied, the copy will not have had any colors of mana paid for it, no matter what colors were spent on the original spell."
    );
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    let h = [t.hand(P1, "Shock"), t.hand(P1, "Divination")];
    for l in ["Island", "Swamp", "Wastes", "Wastes"] {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, n);
    let s = t.cast(P0, c).target(a).target(P1).go();
    let twin = pay(&mut t, P0, "Twincast");
    t.cast(P0, twin).target(s).go();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[obj(b)])
        .answer_targets(P0, &[pl(P1)]);
    t.resolve();
    assert_eq!(t.stack_len(), 2, "the copy above the spell");
    t.resolve();
    unmoved(&t, &[a, b, h[0], h[1]]);
    t.clear_answers();
    t.resolve_all();
    went(&t, &[a], Zone::Hand(P1));
    unmoved(&t, &[b]);
    assert_eq!(t.graveyard_size(P1), 1, "one card discarded");
}

/// Where a spell of P0's went: whether it returned to P0's hand (else it's in the
/// graveyard).
fn came_back(t: &TestGame, spell: ObjectId) -> bool {
    match t.zone(spell) {
        Zone::Hand(P0) => true,
        Zone::Graveyard(P0) => false,
        z => panic!("the spell is in {z:?}"),
    }
}

#[test]
fn return_itself_to_hand_if_you_are_behind() {
    cr!("608.2c", "400.7", "120.3a", "120.3c");
    cases(&[
        // "Pulse of the Forge deals 4 damage to target player or planeswalker. Then if that
        // player or that planeswalker's controller has more life than you, return Pulse of
        // the Forge to its owner's hand."
        ("Pulse of the Forge", |t, n| {
            // P1 is at 16 after the damage.
            for (life, back) in [(15, true), (16, false), (17, false)] {
                *t = TestGame::new(3);
                t.g.players[0].life = life;
                let pw = t.battlefield(P1, "Ajani Goldmane");
                t.battlefield(P1, "Grizzly Bears");
                let s = play(t, n, &[&[pl(P1)]]);
                legal_from_end(t, 0, &[pl(P0), pl(P1), pl(P2), obj(pw)], (1, 1));
                assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (life, 16, 20));
                assert_eq!(came_back(t, s), back, "P0 at {life}");
            }
            // A planeswalker: its controller's life, even as it dies. P2 (at 30) has
            // more life than P0, but isn't its controller.
            for (life, back) in [(19, true), (20, false)] {
                *t = TestGame::new(3);
                t.g.players[0].life = life;
                t.g.players[2].life = 30;
                let pw = lent(t, P2, "Karn, Scion of Urza", P1);
                let s = play(t, n, &[&[obj(pw)]]);
                assert_eq!(t.counters(pw, "loyalty"), 1);
                assert_eq!(t.life(P1), 20);
                assert_eq!(came_back(t, s), back, "P0 at {life}");
            }
            *t = TestGame::new(2);
            t.g.players[0].life = 19;
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let s = play(t, n, &[&[obj(pw)]]);
            went(t, &[pw], Zone::Graveyard(P1));
            assert!(came_back(t, s));
        }),
        // "Draw two cards, then discard a card. Then if an opponent has more cards in hand
        // than you, return Pulse of the Grid to its owner's hand."
        ("Pulse of the Grid", |t, n| {
            cr!("121.1", "701.9a");
            // P0 keeps one other card, and has two after drawing two and discarding one.
            for (p1, p2, back) in [(2, 2, false), (0, 3, true), (3, 0, true), (0, 0, false)] {
                *t = TestGame::new(3);
                let held = t.hand(P0, "Hill Giant");
                for (p, k) in [(P1, p1), (P2, p2)] {
                    for _ in 0..k {
                        t.hand(p, "Shock");
                    }
                }
                let lib = stack_library(t, P0, &["Forest", "Swamp", "Shock"]);
                t.answer_choose_moved(P0, &[obj(lib[1])]);
                let s = play(t, n, &[]);
                assert!(asked_targets(t).is_empty(), "no targets");
                went(t, &lib[..1], Zone::Hand(P0));
                went(t, &lib[1..2], Zone::Graveyard(P0));
                unmoved(t, &[lib[2], held]);
                let (offer, min, max) = choices_of(t, P0).pop().unwrap();
                assert_eq!((offer.len(), min, max), (3, 1, 1), "any card in hand");
                assert_eq!(came_back(t, s), back, "opponents with {p1} and {p2} cards");
            }
        }),
    ]);
}

/// Puts `mine` and `theirs` on top of P0's and P1's libraries; P0 will put theirs on the
/// bottom, and P1 leave theirs on top.
fn clash_setup(t: &mut TestGame, mine: &str, theirs: &str) -> [ObjectId; 2] {
    let c = [t.library_top(P0, mine), t.library_top(P1, theirs)];
    t.answer_yes(P0, true).answer_yes(P1, false);
    c
}

/// Asserts that the clash of [`clash_setup`] revealed `c` and put them where it said.
fn clashed(t: &TestGame, c: [ObjectId; 2]) {
    let asked: Vec<_> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| matches!(d, Decision::YesNo { .. }).then_some(p))
        .collect();
    assert_eq!(asked, vec![P0, P1], "both clash, in APNAP order");
    assert_eq!(t.g.player(P0).library[0], t.g.current(c[0]), "the bottom");
    assert_eq!(top(t, P1), t.g.current(c[1]), "the top");
}

#[test]
fn clash_and_return_itself_to_hand() {
    cr!("701.30a", "701.30b", "701.30c", "701.30d", "608.2c", "400.7");
    // (P0's card, P1's card, whether P0 wins)
    const CLASHES: [(&str, &str, bool); 3] = [
        ("Hill Giant", "Centaur Courser", true),
        ("Hill Giant", "Hill Giant", false),
        ("Forest", "Centaur Courser", false),
    ];
    cases(&[
        // "Titan's Revenge deals X damage to any target. Clash with an opponent. If you
        // win, return Titan's Revenge to its owner's hand."
        ("Titan's Revenge", |t, n| {
            cr!("115.4", "608.2b");
            for (mine, theirs, won) in CLASHES {
                *t = TestGame::new(2);
                let w = t.battlefield(P1, "Craw Wurm");
                let pw = t.battlefield(P0, "Ajani Goldmane");
                t.battlefield(P1, "Sol Ring");
                let c = clash_setup(t, mine, theirs);
                let k = pay(t, P0, n);
                t.lands(P0, "Wastes", 3);
                let s = t.cast(P0, k).x(3).target(w).go();
                legal_from_end(t, 0, &[pl(P0), pl(P1), obj(w), obj(pw)], (1, 1));
                assert_eq!(open_lands(t, P0), 0, "{{3}}{{R}}{{R}}");
                assert_eq!(x_bounds(t), (0, 3), "what five lands can pay");
                t.resolve_all();
                assert_eq!(damage(t, w), 3);
                clashed(t, c);
                ruling!(
                    "Titan's Revenge",
                    "If you win the clash, the spell moves from the stack to your hand as part of its resolution."
                );
                assert_eq!(came_back(t, s), won, "{mine} against {theirs}");
            }
            // To a player.
            t.lands(P0, "Wastes", 5);
            let k = pay(t, P0, n);
            t.cast(P0, k).x(5).target(P1).go();
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 15));
            ruling!(
                "Titan's Revenge",
                "There is no clash, and the spell card won't be returned to your hand."
            );
            let mut t2 = TestGame::new(2);
            let w = t2.battlefield(P1, "Craw Wurm");
            clash_setup(&mut t2, "Hill Giant", "Forest");
            cast_losing_target(&mut t2, n, w);
            assert!(!t2
                .asked()
                .iter()
                .any(|(_, d)| matches!(d, Decision::YesNo { .. })));
        }),
        // "Draw a card. Clash with an opponent. If you win, return Research the Deep to its
        // owner's hand."
        ("Research the Deep", |t, n| {
            cr!("121.1");
            for (mine, theirs, won) in CLASHES {
                *t = TestGame::new(2);
                let c = clash_setup(t, mine, theirs);
                // Drawn before the clash (it would win or tie each of them).
                let first = t.library_top(P0, "Craw Wurm");
                let s = play(t, n, &[]);
                went(t, &[first], Zone::Hand(P0));
                clashed(t, c);
                assert_eq!(came_back(t, s), won, "{mine} against {theirs}");
                assert_eq!(t.hand_size(P0), 1 + won as usize);
                assert_eq!(t.library_size(P0), 31);
            }
            // With two opponents, P0 chooses one to clash with: only that one's card
            // matters.
            for (foe, won) in [(P1, false), (P2, true)] {
                *t = TestGame::new(3);
                stack_library(t, P0, &["Shock", "Hill Giant"]);
                t.library_top(P1, "Craw Wurm");
                t.library_top(P2, "Forest");
                t.answer_choose(P0, &[pl(foe)]);
                let s = play(t, n, &[]);
                let (offer, min, max) = choices_of(t, P0).pop().unwrap();
                same(&offer, &[pl(P1), pl(P2)], "an opponent");
                assert_eq!((min, max), (1, 1));
                assert_eq!(came_back(t, s), won);
            }
        }),
    ]);
}
