//! Structure-coverage tests (item `verified-gap-5`): spells that draw for several players
//! or for a target player, with a rider or an additional cost; spells that give a "draw a
//! card" trigger for a turn; optional costs paid as a spell resolves; and two Slivers
//! that share a card-drawing ability: each alone keeping a round-trip card from being
//! verified.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_spell_draw::*;
use super::vg5_spell_draw_2::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// Casts `name` from P0's hand, paid with the lands added for it, and leaves it on the
/// stack; `slots` are its target choices.
fn cast_only(t: &mut TestGame, name: &str, slots: &[&[Entity]]) -> ObjectId {
    let c = pay(t, P0, name);
    for s in slots {
        t.answer_targets(P0, s);
    }
    t.cast(P0, c).go()
}

/// Makes `id` one of its owner's commanders (CR 903.3).
fn commander(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].is_commander = true;
    t.g.recompute();
}

#[test]
fn each_player_draws_or_discards() {
    cr!("608.2e", "608.2f", "101.4", "121.2");
    cases(&[
        // "Each other player discards a card. You draw a card for each card discarded this
        // way."
        ("Syphon Mind", |t, n| {
            cr!("701.9b");
            *t = TestGame::new(4);
            let mine = t.hand(P0, "Shock");
            let a = [t.hand(P1, "Shock"), t.hand(P1, "Forest")];
            let b = t.hand(P3, "Shock");
            t.answer_choose(P1, &[obj(a[1])]);
            cast_resolve(t, P0, n, &[]);
            chose_among(t, P1, &a, (1, 1));
            assert_eq!(t.zone(a[0]), Zone::Hand(P1));
            assert_eq!(t.zone(a[1]), Zone::Graveyard(P1));
            assert_eq!(t.zone(b), Zone::Graveyard(P3));
            assert_eq!(t.zone(mine), Zone::Hand(P0));
            // P2 had no card to discard: two cards.
            assert_eq!(hl(t, P0), (3, 28));
            for p in [P1, P2, P3] {
                assert_eq!(t.library_size(p), 30);
            }
        }),
        // "Each player draws a card for each creature card in their graveyard."
        ("Nature's Resurgence", |t, n| {
            cr!("608.2h");
            *t = TestGame::new(3);
            for c in [
                "Grizzly Bears",
                "Ornithopter",
                "Shock",
                "Forest",
                "Hill Giant",
            ] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Grizzly Bears");
            t.graveyard(P1, "Sol Ring");
            t.graveyard(P2, "Shock");
            t.battlefield(P2, "Grizzly Bears");
            t.exile(P2, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (3, 27));
            assert_eq!((hl(t, P1), hl(t, P2)), ((1, 29), (0, 30)));
        }),
        // "Each player draws two cards, then discards three cards, then loses 4 life."
        ("Urza's Guilt", |t, n| {
            cr!("701.9b", "119.3");
            let h = ["Shock", "Forest", "Divination"].map(|c| t.hand(P1, c));
            t.answer_choose(P1, &objs(&h));
            cast_resolve(t, P0, n, &[]);
            let (ch, lo, hi) = choices_of(t, P1).pop().expect("a discard");
            assert_eq!((ch.len(), lo, hi), (5, 3, 3), "the drawn cards too");
            assert!(h.iter().all(|c| t.zone(*c) == Zone::Graveyard(P1)));
            assert_eq!((hl(t, P1), t.life(P1)), ((2, 28), 16));
            // P0 has only the two drawn cards to discard.
            assert_eq!((hl(t, P0), t.life(P0)), ((0, 28), 16));
            assert_eq!(t.graveyard_size(P0), 3);
        }),
        // "Each player may discard their hand and draw cards equal to the greatest mana value
        // of a commander they own on the battlefield or in the command zone."
        ("Imposing Grandeur", |t, n| {
            cr!("903.3", "202.3", "608.2d");
            *t = TestGame::new(4);
            // P0: 3 on the battlefield, 5 in the command zone; a noncommander with 6.
            let a = t.battlefield(P0, "Centaur Courser");
            let b = t.command(P0, "Yargle, Goliath of Otaria");
            t.battlefield(P0, "Craw Wurm");
            // P1: one with 6, which P0 controls.
            let c = owned_by(t, P1, "Craw Wurm", P0);
            // P2: one with 4, but declines. P3: only one in the graveyard.
            let d = t.battlefield(P2, "Hill Giant");
            let e = t.graveyard(P3, "Hill Giant");
            for id in [a, b, c, d, e] {
                commander(t, id);
            }
            let hands = [P0, P1, P2, P3].map(|p| [t.hand(p, "Shock"), t.hand(p, "Forest")]);
            for (p, yes) in [(P0, true), (P1, true), (P2, false), (P3, true)] {
                t.answer_yes(p, yes);
            }
            cast_resolve(t, P0, n, &[]);
            for p in [P0, P1, P2, P3] {
                assert_eq!(questions(t, p).len(), 1, "{p:?} may");
            }
            assert_eq!(hl(t, P0), (5, 25), "the greatest P0 owns");
            assert_eq!(hl(t, P1), (6, 24), "the one P1 owns");
            assert_eq!(hl(t, P2), (2, 30));
            assert_eq!(hl(t, P3), (0, 30), "not in the graveyard");
            for (i, h) in hands.iter().enumerate() {
                for id in h {
                    let p = PlayerId(i as u8);
                    let z = if p == P2 {
                        Zone::Hand(p)
                    } else {
                        Zone::Graveyard(p)
                    };
                    assert_eq!(t.zone(*id), z);
                }
            }
        }),
    ]);
}

#[test]
fn targets_and_a_card() {
    cr!("601.2c", "608.2c", "121.1");
    cases(&[
        // "Return target creature to its owner's hand. / Ferocious — If you control a creature
        // with power 4 or greater, you may draw a card. If you do, discard a card."
        ("Force Away", |t, n| {
            cr!("207.2c", "118.12", "701.9b");
            ruling!(
                "Force Away",
                "will provide an additional effect if you control a creature with power 4 or greater as they resolve."
            );
            let g = t.battlefield(P0, "Hill Giant");
            let wurm = t.battlefield(P0, "Craw Wurm");
            let theirs = owned_by(t, P0, "Craw Wurm", P1);
            let other = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            // An 8/6 Vehicle isn't a creature until it's crewed.
            t.battlefield(P0, "Aradara Express");
            // P0's only creature with power 4 or greater is returned first.
            cast_resolve(t, P0, n, &[obj(wurm)]);
            targets_were(t, 0, &objs(&[g, wurm, theirs, other]), (1, 1));
            assert_eq!(t.zone(wurm), Zone::Hand(P0));
            assert_eq!(questions(t, P0).len(), 0, "power 3, and an opponent's");
            t.g.add_counters(obj(g), "+1/+1", 1, None);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, n, &[obj(theirs)]);
            assert_eq!(t.zone(theirs), Zone::Hand(P0), "its owner's hand");
            assert_eq!(questions(t, P0).len(), 1);
            assert_eq!(hl(t, P0), (2, 30));
            t.answer_yes(P0, true);
            t.answer_choose_moved(P0, &[obj(wurm)]);
            cast_resolve(t, P0, n, &[obj(other)]);
            assert_eq!(t.zone(other), Zone::Hand(P1));
            let (ch, lo, hi) = choices_of(t, P0).pop().expect("a discard");
            assert_eq!((ch.len(), lo, hi), (3, 1, 1), "the drawn card too");
            assert_eq!(t.zone(wurm), Zone::Graveyard(P0));
            assert_eq!(hl(t, P0), (2, 29));
            assert!(t.on_battlefield(r));
        }),
        // "Teamwork 3 / One or two target creatures each get +2/+1 until end of turn. If this
        // spell was cast using teamwork, draw a card."
        ("Heroic Teamwork", |t, n| {
            cr!("702.194a", "702.194b", "611.2a");
            for (team, both) in [(false, true), (true, false)] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Hill Giant");
                let b = t.battlefield(P1, "Grizzly Bears");
                let other = t.battlefield(P1, "Craw Wurm");
                let piker = t.battlefield(P0, "Goblin Piker");
                let r = t.battlefield(P1, "Sol Ring");
                let all = objs(&[a, b]);
                let c = pay(t, P0, n);
                if team {
                    // Its power is 2: that isn't enough, and the Giant is tapped instead.
                    t.answer_choose(P0, &[obj(piker)]);
                }
                t.cast(P0, c)
                    .kicked(team)
                    .targets(if both { &all } else { &all[1..] })
                    .go();
                assert_eq!(costs_offered(t).len(), 1);
                assert_eq!((tapped(t, a), tapped(t, piker)), (team, false));
                if team {
                    chose_among(t, P0, &[a, piker], (1, 2));
                }
                targets_were(t, 0, &objs(&[a, b, other, piker]), (1, 2));
                t.resolve_all();
                assert_eq!(pt(t, other), (6, 4), "not a target");
                assert_eq!(pt(t, a), if both { (5, 4) } else { (3, 3) });
                assert_eq!(pt(t, b), (4, 3));
                assert!(t.on_battlefield(r));
                let drawn = usize::from(team);
                assert_eq!((hl(t, P0), hl(t, P1)), ((drawn, 30 - drawn), (0, 30)));
                after_turn(t);
                assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (2, 2)));
            }
            // Total power 2: teamwork 3 can't be paid.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert_eq!(costs_offered(t).len(), 0);
            assert_eq!((pt(t, a), hl(t, P0)), ((4, 3), (0, 30)));
        }),
        // "Tap up to two target creatures. Up to two target players each draw a card."
        ("Donatello's Science Lesson", |t, n| {
            cr!("701.26a", "115.1a");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let d = t.battlefield(P2, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_only(t, n, &[&objs(&[a, d]), &[pl(P0), pl(P2)]]);
            targets_were(t, 1, &objs(&[a, b, d]), (0, 2));
            targets_were(t, 0, &[pl(P0), pl(P1), pl(P2)], (0, 2));
            t.resolve_all();
            assert!(tapped(t, a) && tapped(t, d));
            assert!(!tapped(t, b) && !tapped(t, r));
            assert_eq!(
                (hl(t, P0), hl(t, P1), hl(t, P2)),
                ((1, 29), (0, 30), (1, 29))
            );
            // No creature, one player.
            cast_only(t, n, &[&[], &[pl(P1)]]);
            t.resolve_all();
            assert!(!tapped(t, b));
            assert_eq!(
                (hl(t, P0), hl(t, P1), hl(t, P2)),
                ((1, 29), (1, 29), (1, 29))
            );
            // One creature, no player.
            cast_only(t, n, &[&[obj(b)], &[]]);
            t.resolve_all();
            assert!(tapped(t, b));
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (1, 29)));
        }),
        // "Target player draws a card, then up to one target creature you control connives."
        ("Unstable Experiment", |t, n| {
            cr!("701.50a", "115.1a");
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let h = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
            // P1 draws; P0's creature connives, a nonland card discarded.
            t.answer_choose(P0, &[obj(h[0])]);
            cast_only(t, n, &[&[pl(P1)], &[obj(a)]]);
            targets_were(t, 1, &[pl(P0), pl(P1)], (1, 1));
            targets_were(t, 0, &objs(&[a, b]), (0, 1));
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 29), (1, 29)));
            assert_eq!(t.zone(h[0]), Zone::Graveyard(P0));
            assert_eq!((pt(t, a), t.counters(a, "+1/+1")), ((4, 4), 1));
            // A land card discarded: no counter.
            t.answer_choose(P0, &[obj(h[1])]);
            cast_only(t, n, &[&[pl(P0)], &[obj(a)]]);
            t.resolve_all();
            assert_eq!(t.zone(h[1]), Zone::Graveyard(P0));
            assert_eq!((hl(t, P0), hl(t, P1)), ((3, 27), (1, 29)));
            assert_eq!(t.counters(a, "+1/+1"), 1);
            // No creature.
            cast_only(t, n, &[&[pl(P0)], &[]]);
            t.resolve_all();
            assert_eq!(hl(t, P0), (4, 26));
            for id in [b, theirs, r] {
                assert_eq!(t.counters(id, "+1/+1"), 0);
            }
            // The creature is an illegal target by then: it doesn't connive, and P1 draws.
            cr!("608.2b");
            cast_only(t, n, &[&[pl(P1)], &[obj(b)]]);
            t.g.move_object(b, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((4, 26), (2, 28)));
        }),
        // "Gift a tapped Fish / As an additional cost to cast this spell, discard a card. /
        // Target player draws two cards. If the gift was promised, target creature you
        // control gets +2/+0 until end of turn."
        ("Sazacap's Brew", |t, n| {
            cr!("702.174a", "601.2h", "701.9a");
            ruling!(
                "Sazacap's Brew",
                "\"Gift a tapped Fish\" causes them to create a tapped 1/1 blue Fish creature token."
            );
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).target(P0).try_go().is_err(),
                "no card to discard"
            );
            for promised in [true, false] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Hill Giant");
                let theirs = t.battlefield(P1, "Grizzly Bears");
                let h = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
                let c = pay(t, P0, n);
                t.answer_choose(P0, &[obj(h[1])]);
                t.answer_targets(P0, &[pl(P1)]);
                if promised {
                    t.answer_targets(P0, &[obj(a)]);
                }
                t.cast(P0, c).kicked(promised).go();
                chose_among(t, P0, &h, (1, 1));
                assert_eq!(t.zone(h[1]), Zone::Graveyard(P0), "discarded as a cost");
                assert_eq!(t.zone(h[0]), Zone::Hand(P0));
                let players = [pl(P0), pl(P1)];
                if promised {
                    targets_were(t, 1, &players, (1, 1));
                    targets_were(t, 0, &objs(&[a, b]), (1, 1));
                } else {
                    assert_eq!(target_questions(t), 1);
                    targets_were(t, 0, &players, (1, 1));
                }
                t.resolve_all();
                assert_eq!((hl(t, P0), hl(t, P1)), ((1, 30), (2, 28)));
                assert_eq!(pt(t, a), (if promised { 4 } else { 2 }, 2));
                assert_eq!((pt(t, b), pt(t, theirs)), ((3, 3), (2, 2)));
                assert!(all_tokens(t, P0).is_empty());
                let blue = [Color::Blue];
                let (k, ty) = (usize::from(promised), CardType::Creature);
                for f in assert_tokens(t, P1, k, "Fish", Some((1, 1)), &blue, ty) {
                    assert!(tapped(t, f));
                }
                after_turn(t);
                assert_eq!(pt(t, a), (2, 2));
            }
        }),
        // "Target player draws X cards and loses X life, where X is the number of artifacts
        // you control."
        ("Monumental Corruption", |t, n| {
            cr!("119.3", "608.2h");
            for a in ["Sol Ring", "Ornithopter", "Bonesplitter"] {
                t.battlefield(P0, a);
            }
            t.battlefield(P0, "Grizzly Bears");
            t.lands(P1, "Sol Ring", 5);
            cast_resolve(t, P0, n, &[pl(P1)]);
            targets_were(t, 0, &[pl(P0), pl(P1)], (1, 1));
            assert_eq!((hl(t, P1), t.life(P1)), ((3, 27), 17));
            assert_eq!((hl(t, P0), t.life(P0)), ((0, 30), 20));
        }),
        // "Target player mills two cards, draws two cards, and loses 2 life."
        ("Atrocious Experiment", |t, n| {
            cr!("701.17a", "119.3");
            for (p, other) in [(P1, P0), (P0, P1)] {
                *t = TestGame::new(2);
                let ids =
                    ["Shock", "Forest", "Divination", "Hill Giant"].map(|c| t.library_top(p, c));
                cast_resolve(t, P0, n, &[pl(p)]);
                targets_were(t, 0, &[pl(P0), pl(P1)], (1, 1));
                assert_eq!(t.zone(ids[3]), Zone::Graveyard(p));
                assert_eq!(t.zone(ids[2]), Zone::Graveyard(p));
                assert_eq!(t.zone(ids[1]), Zone::Hand(p));
                assert_eq!(t.zone(ids[0]), Zone::Hand(p));
                assert_eq!((hl(t, p), t.life(p)), ((2, 30), 18));
                assert_eq!((hl(t, other), t.life(other)), ((0, 30), 20));
            }
        }),
        // "Target player sacrifices a creature of their choice. You draw cards equal to that
        // creature's power."
        ("Twisted Justice", |t, n| {
            cr!("701.21a", "608.2h");
            let a = with_p1p1(t, P1, "Grizzly Bears", 3);
            let b = t.battlefield(P1, "Craw Wurm");
            let rest = [
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P1, "Sol Ring"),
                owned_by(t, P1, "Hill Giant", P0),
            ];
            t.answer_choose(P1, &[obj(a)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            targets_were(t, 0, &[pl(P0), pl(P1)], (1, 1));
            chose_among(t, P1, &[a, b], (1, 1));
            assert_eq!(t.zone(a), Zone::Graveyard(P1));
            assert_eq!((hl(t, P0), hl(t, P1)), ((5, 25), (0, 30)));
            assert!(t.on_battlefield(b));
            assert!(rest.iter().all(|id| t.on_battlefield(*id)));
            kill(t, b);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hl(t, P0), (5, 25), "no creature to sacrifice");
        }),
    ]);
}

#[test]
fn draw_triggers_for_a_turn_and_counts() {
    cr!("608.2h", "121.2");
    cases(&[
        // "Until end of turn, any number of target creatures you control each get +1/+0 and
        // gain "When this creature dies, draw a card.""
        ("Rabid Attack", |t, n| {
            cr!("601.2c", "603.6c", "603.10a", "611.2a");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P0, "Craw Wurm");
            let d = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_only(t, n, &[&objs(&[a, b, c])]);
            targets_were(t, 0, &objs(&[a, b, c, d]), (0, 4));
            t.resolve_all();
            assert_eq!((pt(t, a), pt(t, b), pt(t, c)), ((3, 2), (4, 3), (7, 4)));
            assert_eq!((pt(t, d), pt(t, theirs)), ((2, 2), (2, 2)));
            for id in [d, theirs, r] {
                kill(t, id);
            }
            assert_eq!(hl(t, P0), (0, 30));
            kill(t, a);
            assert_eq!(hl(t, P0), (1, 29));
            kill(t, b);
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 28), (0, 30)));
            after_turn(t);
            assert_eq!(pt(t, c), (6, 4));
            kill(t, c);
            assert_eq!(hl(t, P0), (2, 28), "until end of turn");
            // Any number includes none.
            cast_only(t, n, &[&[]]);
            t.resolve_all();
            assert!(t.in_graveyard(P0, n));
        }),
        // "Whenever a creature or enchantment you control enters this turn, draw a card. /
        // Flashback {2}{G}{W}"
        ("Rite of Harmony", |t, n| {
            cr!("603.7a", "603.7b", "603.6a", "702.34a");
            ruling!(
                "Rite of Harmony",
                "A spell cast using flashback will always be exiled afterward"
            );
            etb(t, P0, "Grizzly Bears");
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(hl(t, P0), (0, 30));
            etb(t, P0, "Sol Ring");
            etb(t, P0, "Forest");
            etb(t, P1, "Grizzly Bears");
            etb(t, P1, "Glorious Anthem");
            assert_eq!((hl(t, P0), hl(t, P1)), ((0, 30), (0, 30)));
            etb(t, P0, "Grizzly Bears");
            assert_eq!(hl(t, P0), (1, 29));
            etb(t, P0, "Glorious Anthem");
            assert_eq!(hl(t, P0), (2, 28));
            etb(t, P0, "Nyxborn Marauder");
            assert_eq!(hl(t, P0), (3, 27), "both types, one trigger");
            cast_resolve(t, P0, "Sprout", &[]);
            assert_eq!(hl(t, P0), (4, 26), "a token");
            // Flashed back: two cards for each now.
            let c = t.g.current(c);
            for l in ["Forest", "Sol Ring"] {
                for id in t.named_on_battlefield(l) {
                    t.g.tap(id);
                }
            }
            for l in ["Forest", "Plains", "Wastes", "Wastes"] {
                t.battlefield(P0, l);
            }
            one_short(t, c, FLASHBACK, "Wastes");
            cast_by(t, c, FLASHBACK, &[]);
            assert_eq!(t.zone(c), Zone::Exile);
            etb(t, P0, "Grizzly Bears");
            assert_eq!((hl(t, P0), hl(t, P1)), ((6, 24), (0, 30)));
            after_turn(t);
            etb(t, P0, "Grizzly Bears");
            assert_eq!(hl(t, P0), (6, 24), "this turn only");
        }),
        // "You draw X cards and you lose X life, where X is the number of creatures you
        // control."
        ("Minions' Murmurs", |t, n| {
            cr!("119.3");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), t.life(P0)), ((0, 30), 20));
            for c in ["Grizzly Bears", "Ornithopter", "Hill Giant"] {
                t.battlefield(P0, c);
            }
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), t.life(P0)), ((3, 27), 17));
            assert_eq!((hl(t, P1), t.life(P1)), ((0, 30), 20));
        }),
        // "You draw X cards and you lose X life, where X is your devotion to black."
        ("Sanguimancy", |t, n| {
            cr!("700.5", "119.3");
            ruling!(
                "Sanguimancy",
                "Hybrid mana symbols, monocolored hybrid mana symbols, and Phyrexian mana symbols do count toward your devotion to their color(s)."
            );
            ruling!(
                "Sanguimancy",
                "Mana symbols in the text boxes of permanents you control don’t count toward your devotion to any color."
            );
            ruling!("Sanguimancy", "Numeric mana symbols ({0}, {1}, and so on)");
            t.battlefield(P1, "Phyrexian Arena");
            t.battlefield(P0, "Grizzly Bears");
            t.hand(P0, "Phyrexian Arena");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (1, 30), "not the spell itself");
            t.battlefield(P0, "Phyrexian Arena");
            t.battlefield(P0, "Nightveil Specter");
            // "All Slivers have "Sacrifice this permanent: Add {B}{B}.""
            t.battlefield(P0, "Basal Sliver");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((hl(t, P0), t.life(P0)), ((7, 24), 14));
            assert_eq!((hl(t, P1), t.life(P1)), ((0, 30), 20));
        }),
    ]);
}

#[test]
fn sacrifice_or_discard_to_draw() {
    cr!("701.21a", "121.2", "608.2c");
    cases(&[
        // "As an additional cost to cast this spell, sacrifice an artifact or creature. / You
        // gain life equal to the sacrificed permanent's mana value. Draw two cards."
        ("Reckoner's Bargain", |t, n| {
            cr!("601.2h", "608.2h", "119.3", "202.3");
            let stay = [
                t.battlefield(P1, "Sol Ring"),
                t.battlefield(P1, "Grizzly Bears"),
                t.battlefield(P0, "Glorious Anthem"),
            ];
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "nothing to sacrifice");
            t.clear_answers();
            let a = t.battlefield(P0, "Dragon Engine");
            let b = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_choose(P0, &[obj(b)]);
            t.cast(P0, c).go();
            chose_among(t, P0, &[a, b, r], (1, 1));
            assert_eq!(t.zone(b), Zone::Graveyard(P0), "sacrificed as a cost");
            assert_eq!((hl(t, P0), t.life(P0)), ((0, 30), 20));
            t.resolve_all();
            assert_eq!((hl(t, P0), t.life(P0)), ((2, 28), 24));
            t.answer_choose(P0, &[obj(r)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.zone(r), Zone::Graveyard(P0));
            assert_eq!((hl(t, P0), t.life(P0)), ((4, 26), 25));
            assert_eq!((hl(t, P1), t.life(P1)), ((0, 30), 20));
            assert!(stay.iter().all(|id| t.on_battlefield(*id)));
        }),
        // "You may sacrifice an artifact or creature. If you do, draw two cards."
        // (Adventure)
        ("Midgar, City of Mako // Reactor Raid", |t, n| {
            cr!("118.12", "716.3a", "716.3d");
            let lands = ["Swamp", "Wastes", "Wastes"];
            let a = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            let stay = [
                t.battlefield(P0, "Glorious Anthem"),
                t.battlefield(P1, "Sol Ring"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            let c = t.hand(P0, n);
            t.answer_yes(P0, false);
            cast_by(t, c, SECOND, &lands);
            assert_eq!((questions(t, P0).len(), choices_of(t, P0).len()), (1, 0));
            assert!(t.on_battlefield(a) && t.on_battlefield(b));
            assert_eq!(hl(t, P0), (0, 30), "declined");
            for s in [a, b] {
                let c = t.hand(P0, n);
                t.answer_yes(P0, true);
                if s == a {
                    t.answer_choose(P0, &[obj(s)]);
                }
                cast_by(t, c, SECOND, &lands);
                if s == a {
                    chose_among(t, P0, &[a, b], (1, 1));
                }
                assert_eq!(t.zone(s), Zone::Graveyard(P0));
            }
            assert_eq!((hl(t, P0), hl(t, P1)), ((4, 26), (0, 30)));
            assert!(stay.iter().all(|id| t.on_battlefield(*id)));
            // On an adventure: the land can be played from exile, tapped.
            ruling!(
                "Midgar, City of Mako // Reactor Raid",
                "For as long as it remains exiled, that player may play it using its primary characteristics."
            );
            assert_eq!(t.zone(c), Zone::Exile);
            let c = t.g.current(c);
            t.play_land(P0, c).expect("it may be played");
            assert!(t.on_battlefield(c) && tapped(t, c));
            // A player with neither can't choose to sacrifice one, so isn't asked.
            cr!("608.2d");
            interp!("questions-only-for-a-choice");
            *t = TestGame::new(2);
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Sol Ring");
            let c = t.hand(P0, n);
            cast_by(t, c, SECOND, &lands);
            assert_eq!(questions(t, P0), Vec::<String>::new());
            assert_eq!((hl(t, P0), t.zone(c)), ((0, 30), Zone::Exile));
        }),
        // "You may sacrifice an artifact or discard a card. If you do, draw two cards."
        ("Vision of Love", |t, n| {
            cr!("118.12", "701.9b", "608.2d");
            // Neither can be done: an opponent's artifact, a creature, an empty hand.
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.hand(P1, "Shock");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hl(t, P0), (0, 30));
            assert_eq!(questions(t, P0).len(), 0);
            // Declined, though either could be done.
            let a = t.battlefield(P0, "Bonesplitter");
            let b = t.battlefield(P0, "Ornithopter");
            let h = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
            t.answer_yes(P0, false);
            cast_resolve(t, P0, n, &[]);
            assert_eq!((questions(t, P0).len(), hl(t, P0)), (1, (2, 30)));
            assert!(t.on_battlefield(a) && t.on_battlefield(b));
            // An artifact sacrificed.
            let how = |t: &mut TestGame, i: usize, what: ObjectId| {
                t.answer_yes(P0, true);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                t.answer_choose(P0, &[obj(what)]);
                cast_resolve(t, P0, "Vision of Love", &[]);
                assert_eq!(last_options(t).len(), 2, "one of the two");
            };
            how(t, 0, b);
            chose_among(t, P0, &[a, b], (1, 1));
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            assert!(t.on_battlefield(a));
            assert_eq!(hl(t, P0), (4, 28));
            // A card discarded.
            how(t, 1, h[1]);
            let (ch, lo, hi) = choices_of(t, P0).pop().expect("a discard");
            assert_eq!((ch.len(), lo, hi), (4, 1, 1));
            assert_eq!(t.zone(h[1]), Zone::Graveyard(P0));
            assert_eq!(t.zone(h[0]), Zone::Hand(P0));
            assert!(t.on_battlefield(a) && t.on_battlefield(bears));
            assert!(t.on_battlefield(theirs));
            assert_eq!((hl(t, P0), hl(t, P1)), ((5, 26), (1, 30)));
        }),
    ]);
}

#[test]
fn slivers_that_draw() {
    cr!("604.2", "611.3a", "613.1f", "121.1");
    cases(&[
        // "All Slivers have "{2}, Sacrifice this permanent: Draw a card.""
        ("Mnemonic Sliver", |t, n| {
            cr!("602.2b", "701.21a");
            let text = "Sacrifice";
            let abilities = |t: &mut TestGame, id: ObjectId| {
                t.g.recompute();
                t.obj_now(id)
                    .chars
                    .abilities
                    .iter()
                    .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
                    .count()
            };
            let m = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let elf = t.battlefield(P0, "Woodland Changeling");
            let bears = t.battlefield(P0, "Grizzly Bears");
            // "Slivers", not "Sliver creatures".
            let relic = sliver_relic(t, P0);
            for id in [m, mine, theirs, elf, relic] {
                assert_eq!(abilities(t, id), 1);
            }
            assert_eq!(abilities(t, bears), 0);
            assert!(act(t, P0, relic, text, &[]).is_err(), "{{2}}");
            t.lands(P0, "Wastes", 4);
            t.lands(P1, "Wastes", 2);
            act(t, P0, relic, text, &[]).expect("a Sliver");
            assert_eq!(t.zone(relic), Zone::Graveyard(P0), "sacrificed as a cost");
            assert_eq!((open_lands(t, P0), hl(t, P0)), (2, (0, 30)));
            t.resolve_all();
            assert_eq!(hl(t, P0), (1, 29));
            // P1's Sliver draws for P1.
            assert!(act(t, P0, theirs, text, &[]).is_err());
            act(t, P1, theirs, text, &[]).expect("all Slivers");
            t.resolve_all();
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (1, 29)));
            // Mnemonic Sliver has it too; once it's gone, no Sliver does.
            act(t, P0, m, text, &[]).expect("itself");
            t.resolve_all();
            assert_eq!(t.zone(m), Zone::Graveyard(P0));
            assert_eq!(hl(t, P0), (2, 28));
            assert_eq!((abilities(t, mine), abilities(t, elf)), (0, 0));
        }),
        // "All Slivers have "Whenever this permanent becomes the target of a spell an opponent
        // controls, you may draw a card.""
        ("Opaline Sliver", |t, n| {
            cr!("603.2", "603.5", "115.1");
            let o = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let relic = sliver_relic(t, P0);
            let pinger = t.battlefield(P1, "Prodigal Sorcerer");
            let grow = |t: &mut TestGame, p: PlayerId, at: ObjectId| {
                t.lands(p, "Forest", 1);
                let c = t.hand(p, "Giant Growth");
                t.cast(p, c).target(at).go();
                t.settle();
            };
            // P1's spell targets P0's Sliver: P0 may draw, before it resolves.
            grow(t, P1, mine);
            assert_eq!(t.stack_len(), 2);
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (0, 30)));
            t.resolve_all();
            assert_eq!(pt(t, mine), (4, 4));
            // Declined, for Opaline Sliver itself.
            grow(t, P1, o);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(questions(t, P0).len(), 2);
            assert_eq!(hl(t, P0), (1, 29));
            // A Sliver that isn't a creature has it too.
            t.lands(P1, "Island", 1);
            let twiddle = t.hand(P1, "Twiddle");
            t.cast(P1, twiddle).target(relic).go();
            t.settle();
            assert_eq!(t.stack_len(), 2, "all Slivers");
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(hl(t, P0), (1, 29));
            // P0's spell targets P1's Sliver: P1 may draw.
            grow(t, P0, theirs);
            assert_eq!(t.stack_len(), 2);
            t.answer_yes(P1, true);
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (1, 29)));
            // Its controller's spell, an opponent's ability, and another creature.
            grow(t, P0, mine);
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            act(t, P1, pinger, "deals 1 damage", &[obj(mine)]).unwrap();
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            assert_eq!(damage(t, mine), 1);
            grow(t, P1, bears);
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            // Two Opaline Slivers: each Sliver has the ability twice.
            ruling!(
                "Opaline Sliver",
                "Abilities that Slivers grant, as well as power/toughness boosts, are cumulative."
            );
            let o2 = t.battlefield(P0, n);
            grow(t, P1, mine);
            assert_eq!(t.stack_len(), 3);
            t.answer_yes(P0, true);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(hl(t, P0), (3, 27));
            // Without one, no Sliver has it.
            kill(t, o);
            kill(t, o2);
            grow(t, P1, mine);
            assert_eq!(t.stack_len(), 1);
        }),
    ]);
}

/// Asserts that no optional cost was offered when `name` is cast with `lands` and that it
/// is cast without one, even by a player who would pay it.
fn not_offered(name: &str, lands: &[&str], modes: &[usize]) {
    let mut t = TestGame::new(2);
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, name);
    let b = t.cast(P0, c).kicked(true);
    let r = if modes.is_empty() { b } else { b.modes(modes) }.try_go();
    assert_eq!(
        costs_offered(&t),
        Vec::<String>::new(),
        "{name}: can't be paid"
    );
    assert!(r.is_ok(), "{name} is cast without it");
    assert_eq!(open_lands(&t, P0), 0);
}

#[test]
fn a_kicker_or_entwine_cost_that_cant_be_paid_too_isnt_offered() {
    // The lands pay the mana cost, or the kicker or entwine cost, but not both: "Unpayable
    // costs can't be paid".
    cr!("601.2f", "601.2h", "118.3", "702.33a");
    let seven = [
        "Island", "Island", "Wastes", "Wastes", "Wastes", "Wastes", "Wastes",
    ];
    let rows: [(&str, &[&str], &[usize]); 4] = [
        ("Probe", &["Island", "Swamp", "Wastes"], &[]),
        ("Phyrexian Espionage", &["Island", "Swamp", "Wastes"], &[]),
        ("Warhost's Frenzy", &["Mountain", "Swamp", "Wastes"], &[]),
        ("Temporal Cascade", &seven, &[1]),
    ];
    super::vg1b_common::rows(&rows, |r| r.0, |r| not_offered(r.0, r.1, r.2));
}

/// The questions asked so far, in words: who was asked, and what.
fn texts_asked(t: &TestGame) -> Vec<(PlayerId, String)> {
    let text = |d| match d {
        Decision::YesNo { prompt, .. }
        | Decision::ChooseEntities { prompt, .. }
        | Decision::ChooseNumber { prompt, .. }
        | Decision::ChooseOption { prompt, .. } => Some(prompt),
        Decision::ChooseTargets { text, .. } => Some(text),
        Decision::OptionalCost {
            source,
            name,
            repeatable,
            ..
        } => Some(prompts::optional_cost(&t.g, source, &name, repeatable)),
        _ => None,
    };
    let asked = t.offered().into_iter();
    asked.filter_map(|(p, d)| Some((p, text(d)?))).collect()
}

/// A question says what its answer decides, as the card says it, and names what it's about
/// (docs/AGENT_PROTOCOL.md: "Prompts and option texts ... say what the answer decides in the
/// words of the cards"). That no question asked in any test has text in the engine's own
/// notation, or is a bare "Choose", is checked by `ScriptedAgent`.
#[test]
fn a_question_says_what_it_decides() {
    type Play = fn(&mut TestGame, &str);
    const RESOLVE: Play = |t, n| {
        cast_resolve(t, P0, n, &[]);
    };
    const AT_P1: Play = |t, n| {
        cast_resolve(t, P0, n, &[pl(P1)]);
    };
    // The card, how it's played, who is asked, and one of the questions they're asked.
    let rows: [(&str, Play, PlayerId, &str); 43] = [
        // "... untap up to five lands, ..."
        (
            "Finale of Revelation",
            |t, n| cast_x(t, n, 10, &[]),
            P0,
            "Untap up to five lands",
        ),
        // "... you may cast a Hero spell from your hand without paying its mana cost."
        (
            "West Coast Expansion",
            |t, n| cast_x(t, n, 5, &[]),
            P0,
            "You may cast a Hero spell in your hand without paying its mana cost",
        ),
        // "Discard any number of cards, then draw that many cards."
        (
            "Leave // Chance",
            |t, n| {
                let c = t.graveyard(P0, n);
                let aftermath = CastMethod::Keyword(KeywordKind::Aftermath);
                cast_by(t, c, aftermath, &["Mountain", "Wastes", "Wastes", "Wastes"]);
            },
            P0,
            "Discard up to three cards",
        ),
        // "Each player may discard their hand and draw cards equal to the greatest mana value
        // of a commander they own on the battlefield or in the command zone."
        ("Imposing Grandeur", RESOLVE, P0, "You may discard your hand, then draw X cards, where X is the greatest mana value of a commander you own on the battlefield or in the command zone."),
        // "... Then discard a card unless you waterbend {2}."
        ("Waterbending Lesson", RESOLVE, P0, "Waterbend {2}? If you don't, discard a card"),
        // "... Then discard two cards unless you discard a basic land card."
        ("Thirst for Discovery", RESOLVE, P0, "Discard a basic land card? If you don't, discard two cards"),
        // "... Then discard a card at random unless you pay {E}{E}."
        ("Rush of Inspiration // Crackling Falls", RESOLVE, P0, "Pay {E}{E}? If you don't, discard a card at random"),
        // "... Ferocious — If you control a creature with power 4 or greater, you may draw a
        // card. If you do, discard a card."
        (
            "Force Away",
            |t, n| {
                let b = t.battlefield(P1, "Wind Drake");
                cast_resolve(t, P0, n, &[obj(b)]);
            },
            P0,
            "You may draw a card. If you do, discard a card.",
        ),
        // "You may sacrifice an artifact or creature. If you do, draw two cards."
        (
            "Midgar, City of Mako // Reactor Raid",
            |t, n| {
                let c = t.hand(P0, n);
                cast_by(t, c, SECOND, &["Swamp", "Wastes", "Wastes"]);
            },
            P0,
            "You may sacrifice an artifact or creature. If you do, draw two cards.",
        ),
        // "You may sacrifice an artifact or discard a card. If you do, draw two cards."
        ("Vision of Love", RESOLVE, P0, "Sacrifice an artifact or discard a card? If you do, draw two cards"),
        // "All Slivers have 'Whenever this permanent becomes the target of a spell an opponent
        // controls, you may draw a card.'"
        (
            "Opaline Sliver",
            |t, n| {
                let o = t.battlefield(P0, n);
                t.lands(P1, "Forest", 1);
                let c = t.hand(P1, "Giant Growth");
                t.cast(P1, c).target(o).go();
                t.resolve_all();
            },
            P0,
            "You may draw a card.",
        ),
        // "... You untap up to six lands."
        ("Time Spiral", RESOLVE, P0, "Untap up to six lands"),
        // "... At the beginning of the next end step, exile seven cards from your graveyard."
        (
            "False Memories",
            |t, n| {
                t.graveyard(P0, "Shock");
                cast_resolve(t, P0, n, &[]);
                t.advance_to(P0, Step::End);
                t.resolve_all();
            },
            P0,
            "Exile seven cards in your graveyard",
        ),
        // "... 'At the beginning of your end step, exile two cards from your graveyard.'"
        (
            "Bloodcurdler",
            |t, n| {
                t.battlefield(P0, n);
                for _ in 0..7 {
                    t.graveyard(P0, "Shock");
                }
                t.advance_to(P0, Step::End);
                t.resolve_all();
            },
            P0,
            "Exile two cards in your graveyard",
        ),
        // "Target opponent exiles a card from their hand."
        ("Ruthless Negotiation", AT_P1, P1, "Exile a card in your hand"),
        // "Target opponent reveals their hand. You choose an artifact or creature card from
        // it. Exile that card."
        ("Intimidation Tactics", AT_P1, P0, "Choose an artifact or creature card in P1's hand. Exile it"),
        // "Target player reveals their hand. You choose a card from it with mana value 3 or
        // greater and exile that card."
        ("Transgress the Mind", AT_P1, P0, "Choose a card with mana value 3 or greater in P1's hand. Exile it"),
        // "Target opponent reveals their hand. You choose a nonland card from it. That player
        // discards that card. If you don't control a Faerie, exile a card from your hand."
        ("Ego Drain", AT_P1, P0, "Choose a nonland card in P1's hand. P1 discards it"),
        ("Ego Drain", AT_P1, P0, "Exile a card in your hand"),
        // "Target opponent reveals their hand. You choose a creature card from it. That player
        // discards that card."
        ("Ostracize", AT_P1, P0, "Choose a creature card in P1's hand. P1 discards it"),
        // "Target opponent reveals their hand. You may choose a creature or battle card from
        // it. If you do, that player discards that card."
        ("Traumatic Revelation", AT_P1, P0, "Choose up to one creature or battle card in P1's hand. If you do, P1 discards it"),
        // "Discard any number of cards."
        ("Sacred Rites", RESOLVE, P0, "Discard up to three cards"),
        // "Target player chooses three cards from their hand and puts them on top of their
        // library in any order."
        ("Stunted Growth", AT_P1, P1, "Choose three cards in your hand. Put them on top of their owners' libraries in any order"),
        // "Target player reveals the top four cards of their library. You choose two of those
        // cards and put them into that player's graveyard."
        ("Bamboozle", AT_P1, P0, "Choose two of those four cards. Put them into their owners' graveyards"),
        // "As this Aura enters, choose a creature."
        (
            "Metamorphic Alteration",
            |t, n| {
                let b = t.battlefield(P1, "Wind Drake");
                cast_resolve(t, P0, n, &[obj(b)]);
            },
            P0,
            "Choose a creature on the battlefield",
        ),
        // "Target opponent exiles an enchantment they control."
        (
            "Early Winter",
            |t, n| {
                t.battlefield(P1, "Glorious Anthem");
                t.battlefield(P1, "Rhystic Study");
                let c = pay(t, P0, n);
                t.cast(P0, c).modes(&[1]).target(P1).go();
                t.resolve_all();
            },
            P1,
            "Exile an enchantment you control",
        ),
        // "As an additional cost to cast this spell, you may reveal a Dragon card from your
        // hand."
        (
            "Dragonlord's Prerogative",
            |t, n| {
                t.hand(P0, "Shivan Dragon");
                cast_resolve(t, P0, n, &[]);
            },
            P0,
            "Reveal a Dragon card from your hand as an additional cost?",
        ),
        // "The owner of target spell or creature puts it on their choice of the top or bottom
        // of their library."
        (
            "Swat Away",
            |t, n| {
                let b = t.battlefield(P1, "Wind Drake");
                cast_resolve(t, P0, n, &[obj(b)]);
            },
            P1,
            "Put Wind Drake on your choice of the top or bottom of its owner's library",
        ),
        // "Strike a Deal — You and target opponent each draw two cards."
        (
            "Your Temple Is Under Attack",
            |t, n| {
                let c = pay(t, P0, n);
                t.cast(P0, c).modes(&[1]).target(P1).go();
            },
            P0,
            "target opponent",
        ),
        // "When this creature enters, you may pay {1}{U} any number of times. ..."
        (
            "Spectral Adversary",
            |t, n| {
                t.lands(P0, "Island", 2);
                t.enter(P0, n);
                t.resolve_all();
            },
            P0,
            "Pay {1}{U} how many times?",
        ),
        // "For each land, destroy that land unless any player pays 1 life."
        (
            "Cleansing",
            |t, n| {
                t.battlefield(P1, "Dryad Arbor");
                cast_resolve(t, P0, n, &[]);
            },
            P0,
            "Pay 1 life? If you don't, destroy Dryad Arbor",
        ),
        // "Kicker {1}{B}"
        (
            "Probe",
            |t, n| {
                t.lands(P0, "Swamp", 2);
                cast_resolve(t, P0, n, &[]);
            },
            P0,
            "Pay the optional kicker cost ({1}{B})?",
        ),
        // "As an additional cost to cast this spell, discard a card or pay 3 life."
        (
            "Bitter Triumph",
            |t, n| {
                let b = t.battlefield(P1, "Wind Drake");
                cast_resolve(t, P0, n, &[obj(b)]);
            },
            P0,
            "Choose an additional cost to pay",
        ),
        // "Look at the top three cards of your library. Put one of them into your hand and
        // the rest on the bottom of your library in any order."
        ("Experimental Augury", RESOLVE, P0, "Put a card from among them into your hand"),
        // "Look at the top three cards of your library. Put one of those cards into your hand,
        // one into your graveyard, and one on the bottom of your library.": each of the three
        // choices says where that card goes.
        ("Moment of Truth", RESOLVE, P0, "Choose one of those three cards. Return it to its owner's hand"),
        ("Moment of Truth", RESOLVE, P0, "Choose one of those three cards. Put it into its owner's graveyard"),
        // "Put one of those cards into your hand, one on top of your library, and one on the
        // bottom of your library."
        ("Telling Time", RESOLVE, P0, "Choose one of those three cards. Put it on top of its owner's library"),
        ("Telling Time", RESOLVE, P0, "Choose one of those three cards. Put it on the bottom of its owner's library"),
        // "Look at the top six cards of your library. Put up to two creature cards with mana
        // value 3 or less from among them onto the battlefield."
        (
            "Collected Company",
            |t, n| {
                t.library_top(P0, "Grizzly Bears");
                cast_resolve(t, P0, n, &[]);
            },
            P0,
            "You may put up to two creature cards with mana value 3 or less from among them onto the battlefield",
        ),
        // "Look at the top three cards of that player's library, exile one of them face down,
        // then put the rest into their graveyard."
        (
            "Thief of Sanity",
            |t, n| {
                let thief = t.battlefield(P0, n);
                t.attack(&[(thief, pl(P1))], &[]);
                t.resolve_all();
            },
            P0,
            "Exile a card from among them face down",
        ),
        // "... you may remove a hit counter from a card that player owns in exile. If you do,
        // draw a card and create two Treasure tokens.": both only if they do.
        (
            "Mari, the Killing Quill",
            |t, n| {
                let mari = t.battlefield(P0, n);
                let card = t.exile(P1, "Shock");
                t.g.add_counters(Entity::Object(card), "hit", 1, None);
                t.attack(&[(mari, pl(P1))], &[]);
                t.resolve_all();
            },
            P0,
            "You may remove a hit counter from a card P1 owns with a hit counter on it in \
             exile. If you do, draw a card, then create two Treasure tokens.",
        ),
        // "... An opponent chooses one of them. Put the chosen card into your hand and the
        // other into your graveyard, then shuffle."
        (
            "Burning-Rune Demon",
            |t, n| {
                let two = [t.library_top(P0, "Shock"), t.library_top(P0, "Forest")];
                t.answer_choose(P0, &objs(&two));
                t.enter(P0, n);
                t.resolve_all();
            },
            P1,
            "Choose a card from among them",
        ),
        // "Search your library for up to two basic land cards, reveal those cards, put one
        // onto the battlefield tapped and the other into your hand, then shuffle."
        (
            "Cultivate",
            |t, n| {
                let lands = [t.library_top(P0, "Forest"), t.library_top(P0, "Island")];
                t.answer_choose(P0, &objs(&lands));
                cast_resolve(t, P0, n, &[]);
            },
            P0,
            "Put a card from among them onto the battlefield tapped",
        ),
    ];
    super::vg1b_common::rows(
        &rows,
        |r| r.0,
        |(n, play, who, text)| {
            let mut t = TestGame::new(2);
            // What each of the questions needs to be asked.
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Sol Ring");
            t.g.add_counters(pl(P0), "energy", 2, None);
            for c in ["Forest", "Shock", "Black Widow, Natasha Romanoff"] {
                t.hand(P0, c);
            }
            for c in ["Shock", "Bonesplitter", "Craw Wurm", "Serra Angel"] {
                t.hand(P1, c);
            }
            t.lands(P0, "Wastes", 2);
            t.answer_yes(P0, true);
            play(&mut t, n);
            let asked = texts_asked(&t);
            let found = asked.iter().any(|(p, q)| p == who && q == text);
            assert!(found, "{who:?} isn't asked {text:?} but {asked:#?}");
        },
    );
}
