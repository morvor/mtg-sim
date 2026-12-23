//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that put
//! +1/+1 or -1/-1 counters on creatures — with keywords until end of turn, with damage,
//! draws, taps or a discard, a counted number of them, on creatures they return to the
//! battlefield, or as a condition — each alone keeping a round-trip card from being
//! verified. Each case casts its card and checks the counters, every rider, what may be
//! targeted, both sides of every condition and "up to one" declined.

use super::vg5_damage_common::has_act;
use super::vg5_p1p1_common::*;
use super::vg5_spell_tokens::{cast_for, flash_back};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use KeywordKind as K;

const FLASHBACK: CastMethod = CastMethod::Keyword(K::Flashback);

#[test]
fn counters_and_keywords_until_end_of_turn() {
    cr!(
        "115.1a", "122.1a", "608.2c", "611.2a", "613.1f", "613.4c", "701.71a", "702.10b",
        "702.11b", "702.12b", "702.15b"
    );
    cases(&[
        // "Put a +1/+1 counter on target creature you control. It gains reach, trample,
        // hexproof, and indestructible until end of turn."
        ("Gaea's Gift", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_mine(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            assert_eq!(pt(t, b.mine), (3, 3));
            until_eot(
                t,
                b.mine,
                b.other,
                &[K::Reach, K::Trample, K::Hexproof, K::Indestructible],
            );
        }),
        // "This spell costs {1} less to cast if you control a Turtle. / Put a +1/+1 counter
        // on target creature you control. It gains trample, hexproof, and indestructible
        // until end of turn."
        ("Saved by the Shell", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_mine(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            assert_eq!(pt(t, b.mine), (3, 3));
            assert!(!kw(t, b.mine, K::Reach));
            until_eot(
                t,
                b.mine,
                b.other,
                &[K::Trample, K::Hexproof, K::Indestructible],
            );
            // "This spell costs {1} less to cast if you control a Turtle."
            *t = TestGame::new(2);
            let b = board(t);
            t.battlefield(P1, "Horned Turtle");
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Normal, "1G", &[obj(b.mine)]);
            t.battlefield(P0, "Horned Turtle");
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Normal, "G", &[obj(b.mine)]);
        }),
        // "Put a +1/+1 counter on up to one target creature. It gains vigilance until end of
        // turn. / Empower Jace 4."
        ("Tam's Resistance", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.theirs)]]);
            b.offered_creatures(t);
            assert_eq!((slots(t, 1)[0].1, slots(t, 1)[0].2), (0, 1), "up to one");
            assert_eq!((plus(t, b.theirs), plus(t, b.mine)), (1, 0));
            let j = assert_tokens(
                t,
                P0,
                1,
                "Jace",
                None,
                &[Color::Blue],
                CardType::Planeswalker,
            );
            assert_eq!(t.counters(j[0], "loyalty"), 4);
            assert!(has_act(t, j[0], "surveil 1") && has_act(t, j[0], "draw a card"));
            until_eot(t, b.theirs, b.other, &[K::Vigilance]);
            // No target: the spell still resolves.
            *t = TestGame::new(2);
            let b = board(t);
            cast_slots(t, n, &[&[]]);
            for c in [b.mine, b.other, b.theirs] {
                assert_eq!(plus(t, c), 0);
                assert!(!kw(t, c, K::Vigilance));
            }
            assert_eq!(all_tokens(t, P0).len(), 1);
        }),
        // "Put two +1/+1 counters on target creature. It gains lifelink until end of turn."
        ("Essence Infusion", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_creatures(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (2, 0));
            assert_eq!(pt(t, b.mine), (4, 4));
            hit(t, b.other, pl(P1), 1);
            assert_eq!(t.life(P0), 20);
            hit(t, b.mine, pl(P1), 3);
            assert_eq!((t.life(P0), t.life(P1)), (23, 16), "lifelink");
            until_eot(t, b.mine, b.other, &[K::Lifelink]);
            hit(t, b.mine, pl(P1), 1);
            assert_eq!(t.life(P0), 23);
        }),
        // "Put two +1/+1 counters on target creature. It gains vigilance, trample, lifelink,
        // indestructible, and haste until end of turn. / Flashback {2}{R}{W}"
        ("Angelfire Ignition", |t, n| {
            let b = board(t);
            let sick = t.battlefield_sick(P0, "Grizzly Bears");
            t.g.recompute();
            assert!(!t.g.can_attack(sick), "summoning sick");
            cast_slots(t, n, &[&[obj(sick)]]);
            b.offered_creatures(t);
            assert_eq!((plus(t, sick), plus(t, b.mine)), (2, 0));
            assert_eq!(pt(t, sick), (4, 4));
            assert!(t.g.can_attack(sick), "haste");
            until_eot(
                t,
                sick,
                b.mine,
                &[
                    K::Vigilance,
                    K::Trample,
                    K::Lifelink,
                    K::Indestructible,
                    K::Haste,
                ],
            );
            // "Flashback {2}{R}{W}"
            cr!("702.34a");
            *t = TestGame::new(2);
            let b = board(t);
            flash_back(t, n, "2RW", &[obj(b.mine)]);
            assert_eq!((plus(t, b.mine), kw(t, b.mine, K::Haste)), (2, true));
        }),
        // "Put two +1/+1 counters on target creature. / Infusion — If you gained life this
        // turn, that creature also gains trample and indestructible until end of turn."
        ("Efflorescence", |t, n| {
            let b = board(t);
            t.g.gain_life(P0, 1);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_creatures(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (2, 0));
            until_eot(t, b.mine, b.other, &[K::Trample, K::Indestructible]);
            // Only an opponent gained life; P0 gained life last turn.
            for last_turn in [false, true] {
                *t = TestGame::new(2);
                let b = board(t);
                t.g.gain_life(if last_turn { P0 } else { P1 }, 1);
                if last_turn {
                    after_turn(t);
                }
                cast_slots(t, n, &[&[obj(b.mine)]]);
                assert_eq!(plus(t, b.mine), 2, "the counters anyway");
                assert!(!kw(t, b.mine, K::Trample) && !kw(t, b.mine, K::Indestructible));
            }
        }),
        // "Target creature gets +2/+2 and gains reach until end of turn. Put a +1/+1
        // counter on it."
        ("Big Play", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_creatures(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            assert_eq!((pt(t, b.mine), pt(t, b.other)), ((5, 5), (3, 3)));
            until_eot(t, b.mine, b.other, &[K::Reach]);
            assert_eq!(pt(t, b.mine), (3, 3), "+2/+2 until end of turn");
        }),
        // "Put X +1/+1 counters on target creature, where X is the number of noncreature,
        // nonland cards in your graveyard. It gains flying until end of turn. / Rebound"
        ("Flame On!", |t, n| {
            cr!("702.88a");
            let b = board(t);
            // P0's graveyard: a creature card (from the board), an artifact creature card, a
            // land card and three that count.
            for c in [
                "Memnite",
                "Forest",
                "Lightning Bolt",
                "Voltaic Key",
                "Propaganda",
            ] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Lightning Bolt");
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_creatures(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (3, 0));
            assert_eq!(pt(t, b.mine), (5, 5));
            until_eot(t, b.mine, b.other, &[K::Flying]);
            // Exiled, and cast again in P0's next upkeep (not P1's), from there: it's not one
            // of the cards.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(t.in_exile(n) && plus(t, b.other) == 0);
            t.advance_to(P0, Step::Upkeep);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(b.other)]);
            t.resolve_all();
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (3, 3));
            assert!(t.in_graveyard(P0, n), "it was cast from exile");
        }),
        // "Converge — Put X +1/+1 counters on target creature, where X is the number of
        // colors of mana spent to cast this spell. That creature gains trample until end of
        // turn."
        ("Infuse with the Elements", |t, n| {
            let b = board(t);
            for l in ["Forest", "Island", "Swamp", "Wastes"] {
                t.battlefield(P0, l);
            }
            let c = t.hand(P0, n);
            t.cast(P0, c).target(b.mine).go();
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            b.offered_creatures(t);
            ruling!("Infuse with the Elements", "Colorless is not a color.");
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (3, 0));
            until_eot(t, b.mine, b.other, &[K::Trample]);
            // One color.
            *t = TestGame::new(2);
            let b = board(t);
            t.lands(P0, "Forest", 4);
            let c = t.hand(P0, n);
            t.cast(P0, c).target(b.mine).go();
            t.resolve_all();
            assert_eq!(plus(t, b.mine), 1);
            // No mana at all.
            *t = TestGame::new(2);
            let b = board(t);
            t.battlefield(P0, "Omniscience");
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Free).target(b.mine).go();
            t.resolve_all();
            ruling!(
                "Infuse with the Elements",
                "then the number of colors spent to cast it will be zero"
            );
            assert_eq!(plus(t, b.mine), 0);
            assert!(kw(t, b.mine, K::Trample), "it gains trample anyway");
            // No mana was spent to cast a copy.
            ruling!(
                "Infuse with the Elements",
                "no mana was spent to cast the copy, so the number of colors of mana spent to cast the spell will be zero"
            );
            *t = TestGame::new(2);
            let b = board(t);
            t.lands(P0, "Forest", 4);
            let c = t.hand(P0, n);
            t.cast(P0, c).target(b.mine).go();
            let spell = t.g.current(c);
            let copier = pay(t, P0, "Twincast");
            t.cast(P0, copier).target(spell).go();
            t.resolve();
            assert_eq!((t.stack_len(), plus(t, b.mine)), (2, 0), "a copy");
            t.resolve();
            assert_eq!(
                (t.stack_len(), plus(t, b.mine)),
                (1, 0),
                "the copy's X is 0"
            );
            assert!(kw(t, b.mine, K::Trample));
            t.resolve();
            assert_eq!(plus(t, b.mine), 1, "the original's is 1");
        }),
    ]);
}

#[test]
fn counters_with_other_effects_and_up_to_one_target() {
    cr!(
        "115.1a", "115.6", "121.1", "122.1a", "122.1d", "502.3", "509.1b", "608.2b", "608.2c",
        "701.13a", "701.20a", "701.26a", "716.3d", "721.3d"
    );
    cases(&[
        // Omen {1}{B}: "Put a +1/+1 counter on up to one target creature. Draw a card.
        // (Then shuffle this card into its owner's library.)"
        ("Feral Deathgorger // Dusk Sight", |t, n| {
            let b = board(t);
            let top = t.library_top(P0, "Forest");
            let c = cast_half(t, n, &["Wastes", "Swamp"], &[&[obj(b.theirs)]]);
            b.offered_creatures(t);
            assert_eq!((slots(t, 1)[0].1, slots(t, 1)[0].2), (0, 1), "up to one");
            assert_eq!((plus(t, b.theirs), plus(t, b.mine)), (1, 0));
            assert_eq!(hand_ids(t, P0).len(), 1);
            assert!(is_in(t, top, Zone::Hand(P0)), "drew the top card");
            ruling!(
                "Feral Deathgorger // Dusk Sight",
                "its controller shuffles it into its owner’s library instead of putting it into its owner’s graveyard as it resolves"
            );
            assert!(is_in(t, c, Zone::Library(P0)) && shuffled(t, P0));
            // No target: it still draws.
            *t = TestGame::new(2);
            let b = board(t);
            cast_half(t, n, &["Wastes", "Swamp"], &[&[]]);
            assert!(plus(t, b.mine) == 0 && plus(t, b.other) == 0 && plus(t, b.theirs) == 0);
            assert_eq!(t.hand_size(P0), 1);
            // Its only target gone: none of it happens.
            *t = TestGame::new(2);
            let b = board(t);
            t.battlefield(P0, "Wastes");
            t.battlefield(P0, "Swamp");
            let c = t.hand(P0, n);
            t.cast(P0, c)
                .method(CastMethod::Half(1))
                .target(b.mine)
                .go();
            t.g.move_object(b.mine, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            ruling!(
                "Feral Deathgorger // Dusk Sight",
                "It won’t be shuffled into its owner’s library."
            );
            assert_eq!(t.hand_size(P0), 0);
            assert!(is_in(t, c, Zone::Graveyard(P0)));
        }),
        // Adventure {B}: "Put a +1/+1 counter on up to one target creature. Target player
        // gains 2 life. (Then exile this card. You may cast the creature later from exile.)"
        ("Gollum, Silent Slinker // Meager Meal", |t, n| {
            let b = board(t);
            let c = cast_half(t, n, &["Swamp"], &[&[obj(b.theirs)], &[pl(P1)]]);
            let s = slots(t, 2);
            slot_offers(&s[0], &[obj(b.mine), obj(b.theirs)], &b.not_creatures());
            assert_eq!((s[0].1, s[0].2, s[1].1), (0, 1, 1));
            slot_offers(&s[1], &[pl(P0), pl(P1)], &[obj(b.mine)]);
            assert_eq!((plus(t, b.theirs), plus(t, b.mine)), (1, 0));
            assert_eq!((t.life(P0), t.life(P1)), (20, 22));
            ruling!(
                "Gollum, Silent Slinker // Meager Meal",
                "its controller exiles it instead of putting it into its owner's graveyard as it resolves"
            );
            assert!(is_in(t, c, Zone::Exile));
            *t = TestGame::new(2);
            let b = board(t);
            cast_half(t, n, &["Swamp"], &[&[], &[pl(P0)]]);
            assert!(plus(t, b.mine) == 0 && plus(t, b.other) == 0 && plus(t, b.theirs) == 0);
            assert_eq!((t.life(P0), t.life(P1)), (22, 20));
        }),
        // "Put a +1/+1 counter on up to one target creature you control. Tap up to one
        // target creature you don't control, and that creature doesn't untap during its
        // controller's next untap step. / Flashback {1}{G}{U}"
        ("Winterthorn Blessing", |t, n| {
            let b = board(t);
            let decoy = t.battlefield(P1, "Hill Giant");
            t.g.tap(decoy);
            t.g.tap(b.mine);
            cast_slots(t, n, &[&[obj(b.mine)], &[obj(b.theirs)]]);
            let s = slots(t, 2);
            slot_offers(&s[0], &[obj(b.mine), obj(b.other)], &b.not_my_creatures());
            slot_offers(
                &s[1],
                &[obj(b.theirs), obj(decoy)],
                &[obj(b.mine), obj(b.other), obj(b.their_rock)],
            );
            assert_eq!((s[0].1, s[0].2, s[1].1, s[1].2), (0, 1, 0, 1));
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            assert!(tapped(t, b.theirs) && !tapped(t, b.other));
            next_main(t, P1);
            assert!(tapped(t, b.theirs), "it doesn't untap");
            assert!(!tapped(t, decoy));
            next_main(t, P0);
            assert!(!tapped(t, b.mine), "the first target does");
            next_main(t, P1);
            assert!(!tapped(t, b.theirs), "only the next untap step");
            // Only one target, then the other.
            *t = TestGame::new(2);
            let b = board(t);
            cast_slots(t, n, &[&[], &[obj(b.theirs)]]);
            assert!(plus(t, b.mine) == 0 && tapped(t, b.theirs));
            cast_slots(t, n, &[&[obj(b.other)], &[]]);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (0, 1));
            // "Flashback {1}{G}{U}"
            cr!("702.34a");
            *t = TestGame::new(2);
            let b = board(t);
            flash_back(t, n, "1GU", &[obj(b.mine), obj(b.theirs)]);
            assert!(plus(t, b.mine) == 1 && tapped(t, b.theirs));
        }),
        // "Put two +1/+1 counters on target creature you control. It deals damage equal to
        // its power to up to one other target creature."
        ("Venom Blast", |t, n| {
            let b = board(t);
            // A 2/2 with lifelink: it's the source of the damage.
            let cat = t.battlefield(P0, "Ajani's Sunstriker");
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            cast_slots(t, n, &[&[obj(cat)], &[obj(big)]]);
            let s = slots(t, 2);
            slot_offers(&s[0], &[obj(b.mine), obj(cat)], &b.not_my_creatures());
            slot_offers(
                &s[1],
                &[obj(b.mine), obj(b.theirs), obj(big)],
                &[obj(cat), obj(b.their_rock), pl(P1)],
            );
            assert_eq!((s[1].1, s[1].2), (0, 1), "up to one");
            assert_eq!((plus(t, cat), plus(t, b.mine)), (2, 0));
            assert_eq!(damage(t, big), 4, "its power with the counters");
            assert_eq!((damage(t, cat), damage(t, b.theirs)), (0, 0));
            assert_eq!(t.life(P0), 24, "it deals the damage");
            // Declined.
            cast_slots(t, n, &[&[obj(b.mine)], &[]]);
            assert_eq!(plus(t, b.mine), 2);
            assert_eq!((damage(t, big), damage(t, b.theirs)), (4, 0));
            // The first target gone: no damage (its power can't be determined).
            let c = pay(t, P0, n);
            t.cast(P0, c).target(b.other).target(b.theirs).go();
            t.g.move_object(b.other, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 0);
            assert!(t.on_battlefield(b.theirs));
        }),
        // "Put two +1/+1 counters on target creature you control. That creature can't be
        // blocked this turn."
        ("Stealth Mission", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_mine(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (2, 0));
            declared(t, &[b.mine, b.other]);
            assert!(!t.g.can_block(b.theirs, b.mine));
            assert!(t.g.can_block(b.theirs, b.other), "only that creature");
            block(t, P1, &[(b.theirs, b.mine)]);
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 20 - 4 - 3, "unblocked");
            t.clear_answers();
            next_main(t, P0);
            t.attack(&[(b.mine, pl(P1))], &[(b.theirs, b.mine)]);
            assert_eq!(t.life(P1), 13, "blocked: only this turn");
        }),
        // "Put two +1/+1 counters on up to one target creature you control. Tap up to one
        // target creature an opponent controls and put a stun counter on it."
        ("Stunning Shot", |t, n| {
            let b = board(t);
            let decoy = t.battlefield(P1, "Hill Giant");
            t.g.tap(decoy);
            cast_slots(t, n, &[&[obj(b.mine)], &[obj(b.theirs)]]);
            let s = slots(t, 2);
            slot_offers(&s[0], &[obj(b.mine), obj(b.other)], &b.not_my_creatures());
            slot_offers(
                &s[1],
                &[obj(b.theirs), obj(decoy)],
                &[obj(b.mine), obj(b.other), obj(b.their_rock)],
            );
            assert_eq!((s[0].1, s[0].2, s[1].1, s[1].2), (0, 1, 0, 1));
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (2, 0));
            assert!(tapped(t, b.theirs));
            assert_eq!(
                (t.counters(b.theirs, "stun"), t.counters(decoy, "stun")),
                (1, 0)
            );
            // Its stun counter is removed instead of untapping it.
            next_main(t, P1);
            assert!(tapped(t, b.theirs) && !tapped(t, decoy));
            assert_eq!(t.counters(b.theirs, "stun"), 0);
            next_main(t, P1);
            assert!(!tapped(t, b.theirs));
            // One target, then the other.
            *t = TestGame::new(2);
            let b = board(t);
            cast_slots(t, n, &[&[], &[obj(b.theirs)]]);
            assert!(plus(t, b.mine) == 0 && t.counters(b.theirs, "stun") == 1);
            *t = TestGame::new(2);
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.other)], &[]]);
            assert_eq!(plus(t, b.other), 2);
            assert!(!tapped(t, b.theirs) && t.counters(b.theirs, "stun") == 0);
        }),
        // "Target opponent reveals their hand. You choose a nonland card from it and exile
        // that card. Put a +1/+1 counter on up to one target creature you control."
        ("Aggressive Negotiations", |t, n| {
            let b = board(t);
            let land = t.hand(P1, "Forest");
            let bolt = t.hand(P1, "Lightning Bolt");
            let bear = t.hand(P1, "Grizzly Bears");
            let own = t.hand(P0, "Lightning Bolt");
            t.answer_choose(P0, &[obj(bear)]);
            cast_slots(t, n, &[&[pl(P1)], &[obj(b.mine)]]);
            let s = slots(t, 2);
            assert_eq!(s[0].0, vec![pl(P1)], "target opponent");
            slot_offers(&s[1], &[obj(b.mine), obj(b.other)], &b.not_my_creatures());
            assert_eq!((s[1].1, s[1].2), (0, 1), "up to one");
            for c in [land, bolt, bear] {
                assert!(revealed(t, c), "the whole hand is revealed");
            }
            assert!(!revealed(t, own));
            assert_eq!(p0_chose_among(t), vec![obj(bolt), obj(bear)], "nonland");
            assert_eq!(choice_range(t), (1, 1), "a card, not \"you may\"");
            assert!(is_in(t, bear, Zone::Exile));
            assert!(is_in(t, land, Zone::Hand(P1)) && is_in(t, bolt, Zone::Hand(P1)));
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            // Only lands, and no creature targeted.
            *t = TestGame::new(2);
            let b = board(t);
            let land = t.hand(P1, "Forest");
            cast_slots(t, n, &[&[pl(P1)], &[]]);
            assert!(revealed(t, land) && is_in(t, land, Zone::Hand(P1)));
            assert!(plus(t, b.mine) == 0 && plus(t, b.other) == 0);
        }),
        // "Target player draws two cards and loses 2 life. Put a +1/+1 counter on up to one
        // target creature."
        ("Cost of Brilliance", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[pl(P1)], &[obj(b.theirs)]]);
            let s = slots(t, 2);
            slot_offers(&s[0], &[pl(P0), pl(P1)], &[obj(b.mine)]);
            slot_offers(&s[1], &[obj(b.mine), obj(b.theirs)], &b.not_creatures());
            assert_eq!((s[1].1, s[1].2), (0, 1), "up to one");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 2));
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
            assert_eq!((plus(t, b.theirs), plus(t, b.mine)), (1, 0));
            cast_slots(t, n, &[&[pl(P0)], &[]]);
            assert_eq!((t.hand_size(P0), t.life(P0)), (2, 18));
            assert_eq!((plus(t, b.theirs), plus(t, b.mine)), (1, 0));
        }),
        // "Target player draws two cards. Put a +1/+1 counter on up to one target creature
        // you control."
        ("Combat Tutorial", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[pl(P1)], &[obj(b.mine)]]);
            let s = slots(t, 2);
            slot_offers(&s[0], &[pl(P0), pl(P1)], &[obj(b.mine)]);
            slot_offers(&s[1], &[obj(b.mine), obj(b.other)], &b.not_my_creatures());
            assert_eq!((s[1].1, s[1].2), (0, 1), "up to one");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 2));
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
            cast_slots(t, n, &[&[pl(P0)], &[]]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 2));
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (1, 0));
        }),
    ]);
}

#[test]
fn numbers_of_counters() {
    cr!(
        "107.3a", "115.1a", "120.3e", "122.1a", "208.1", "601.2c", "608.2b", "608.2c", "608.2h",
        "702.34a"
    );
    cases(&[
        // "Put five +1/+1 counters on target creature. If this spell was cast from a
        // graveyard, put ten +1/+1 counters on that creature instead. / Flashback {5}{G}{G}"
        ("Increasing Savagery", |t, n| {
            let b = board(t);
            let c = cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_creatures(t);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (5, 0));
            assert_eq!(pt(t, b.mine), (7, 7));
            let c = t.g.current(c);
            assert!(is_in(t, c, Zone::Graveyard(P0)));
            t.lands(P0, "Forest", 7);
            t.cast(P0, c).method(FLASHBACK).target(b.theirs).go();
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            assert_eq!(plus(t, b.theirs), 10, "ten instead, not ten more");
            assert_eq!(plus(t, b.mine), 5);
            assert!(is_in(t, c, Zone::Exile));
        }),
        // "Put two +1/+1 counters on target creature and two +1/+1 counters on another
        // target creature."
        ("Stand Together", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)], &[obj(b.theirs)]]);
            let s = slots(t, 2);
            slot_offers(
                &s[0],
                &[obj(b.mine), obj(b.other), obj(b.theirs)],
                &b.not_creatures(),
            );
            slot_offers(&s[1], &[obj(b.other), obj(b.theirs)], &b.not_creatures());
            slot_offers(&s[1], &[], &[obj(b.mine)]);
            assert_eq!(
                (plus(t, b.mine), plus(t, b.theirs), plus(t, b.other)),
                (2, 2, 0)
            );
            // One target gone: the other still gets its counters.
            let c = pay(t, P0, n);
            t.cast(P0, c).target(b.mine).target(b.other).go();
            t.g.move_object(b.mine, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!((plus(t, b.other), plus(t, b.theirs)), (2, 2));
            // Two different creatures are needed.
            *t = TestGame::new(2);
            let only = t.battlefield(P0, "Grizzly Bears");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).target(only).target(only).try_go().is_err());
        }),
        // "Put X +1/+1 counters on target creature, where X is that creature's power."
        ("Soul's Might", |t, n| {
            let b = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            put(t, wurm, "+1/+1", 1);
            cast_slots(t, n, &[&[obj(wurm)]]);
            b.offered_creatures(t);
            assert_eq!(plus(t, wurm), 1 + 7, "its power: 7, counters included");
            assert_eq!(pt(t, wurm), (14, 12));
            assert_eq!((plus(t, b.mine), plus(t, b.theirs)), (0, 0));
            // Power 0.
            let wall = t.battlefield(P0, "Wall of Stone");
            cast_slots(t, n, &[&[obj(wall)]]);
            assert_eq!(plus(t, wall), 0);
        }),
        // "Put X +1/+1 counters on target creature you control. It deals damage equal to its
        // power to each other creature."
        ("Nova Flame", |t, n| {
            let b = board(t);
            // A 2/2 with lifelink: it's the source of the damage.
            let cat = t.battlefield(P0, "Ajani's Sunstriker");
            let big = t.battlefield(P0, "Colossal Dreadmaw");
            let their_big = t.battlefield(P1, "Colossal Dreadmaw");
            cast_x(t, n, 3, &[obj(cat)]);
            offers(t, &[obj(b.mine), obj(big)], &b.not_my_creatures());
            assert_eq!((plus(t, cat), plus(t, big)), (3, 0));
            assert_eq!(pt(t, cat), (5, 5));
            assert_eq!((damage(t, big), damage(t, their_big)), (5, 5));
            assert_eq!(damage(t, cat), 0, "each other creature");
            for c in [b.mine, b.other, b.theirs] {
                assert!(!t.on_battlefield(c));
            }
            assert_eq!(
                t.life(P0),
                20 + 5 * 5,
                "it deals 5 damage to five creatures"
            );
            assert_eq!(t.life(P1), 20);
        }),
        // "Return each creature without a +1/+1 counter on it to its owner's hand."
        ("Wave Goodbye", |t, n| {
            let b = board(t);
            put(t, b.other, "+1/+1", 1);
            let kept = t.battlefield(P1, "Craw Wurm");
            put(t, kept, "+1/+1", 2);
            // Another kind of counter doesn't save a creature.
            let charged = t.battlefield(P1, "Pillarfield Ox");
            put(t, charged, "-1/-1", 1);
            // P0's creature, controlled by P1.
            let stolen = t.battlefield(P0, "Craw Wurm");
            let mc = t.battlefield(P1, "Mind Control");
            t.g.attach(mc, obj(stolen));
            t.g.recompute();
            assert_eq!(t.obj_now(stolen).controller, P1);
            cast_resolve(t, P0, n, &[]);
            assert!(is_in(t, b.mine, Zone::Hand(P0)));
            assert!(is_in(t, b.theirs, Zone::Hand(P1)));
            assert!(is_in(t, charged, Zone::Hand(P1)));
            assert!(is_in(t, stolen, Zone::Hand(P0)), "its owner's hand");
            for c in [b.other, kept, b.rock, b.their_rock] {
                assert!(t.on_battlefield(c));
            }
        }),
    ]);
}

#[test]
fn returned_creatures_with_counters() {
    cr!(
        "115.1a", "115.6", "122.1a", "122.6", "202.3", "202.3e", "205.4a", "601.2c", "608.2c",
        "614.1c"
    );
    cases(&[
        // "This spell costs {2} less to cast if a creature is attacking you. / Return target
        // creature card from your graveyard to the battlefield. If a Hero enters this way,
        // it enters with two additional +1/+1 counters on it."
        ("Heroic Return", |t, n| {
            let b = board(t);
            // A 2/2 Hero.
            let hero = t.graveyard(P0, "Black Widow, Natasha Romanoff");
            let spell = t.graveyard(P0, "Lightning Bolt");
            cast_slots(t, n, &[&[obj(hero)]]);
            offers(
                t,
                &[obj(b.dead)],
                &[obj(b.their_dead), obj(spell), obj(b.mine), obj(b.theirs)],
            );
            assert!(t.on_battlefield(hero));
            assert_eq!(t.obj_now(hero).controller, P0);
            assert_eq!((plus(t, hero), pt(t, hero)), (2, (4, 4)));
            // Not a Hero: no counters.
            cast_slots(t, n, &[&[obj(b.dead)]]);
            assert!(t.on_battlefield(b.dead));
            assert_eq!((plus(t, b.dead), pt(t, b.dead)), (0, (2, 1)));
            // A Hero that enters with a counter anyway: two additional ones.
            let hulk = t.graveyard(P0, "Hulk, Strongest There Is");
            cast_slots(t, n, &[&[obj(hulk)]]);
            assert_eq!(plus(t, hulk), 3);
            // "This spell costs {2} less to cast if a creature is attacking you."
            for (at_you, cost) in [(false, "5W"), (true, "3W")] {
                let mut t = TestGame::new(2);
                let karn = t.battlefield(P0, "Karn Liberated");
                let a = t.battlefield(P1, "Hill Giant");
                let dead = t.graveyard(P0, "Savannah Lions");
                let c = t.hand(P0, n);
                next_main(&mut t, P1);
                declare(&mut t, &[(a, if at_you { pl(P0) } else { obj(karn) })]);
                t.advance_to(P1, Step::DeclareAttackers);
                cast_for(&mut t, c, CastMethod::Normal, cost, &[obj(dead)]);
            }
        }),
        // "Return target creature card from your graveyard to your hand. Put a +1/+1 counter
        // on up to one target Zombie you control. / Flashback {3}{B}"
        ("Crawl from the Cellar", |t, n| {
            let b = board(t);
            let z = t.battlefield(P0, "Walking Corpse");
            let z2 = t.battlefield(P0, "Scathe Zombies");
            let their_z = t.battlefield(P1, "Walking Corpse");
            let spell = t.graveyard(P0, "Lightning Bolt");
            cast_slots(t, n, &[&[obj(b.dead)], &[obj(z)]]);
            let s = slots(t, 2);
            slot_offers(
                &s[0],
                &[obj(b.dead)],
                &[obj(b.their_dead), obj(spell), obj(b.mine)],
            );
            slot_offers(
                &s[1],
                &[obj(z), obj(z2)],
                &[obj(their_z), obj(b.mine), obj(b.dead)],
            );
            assert_eq!((s[1].1, s[1].2), (0, 1), "up to one");
            assert!(is_in(t, b.dead, Zone::Hand(P0)));
            assert!(is_in(t, b.their_dead, Zone::Graveyard(P1)));
            assert_eq!((plus(t, z), plus(t, z2)), (1, 0));
            let dead = t.graveyard(P0, "Grizzly Bears");
            cast_slots(t, n, &[&[obj(dead)], &[]]);
            assert!(is_in(t, dead, Zone::Hand(P0)));
            assert_eq!((plus(t, z), plus(t, z2)), (1, 0));
        }),
        // "Return target creature card with mana value 3 or less from your graveyard to the
        // battlefield with an additional +1/+1 counter on it. / Flashback {4}{W}"
        ("Generous Revival", |t, n| {
            let b = board(t);
            let three = t.graveyard(P0, "Centaur Courser");
            let four = t.graveyard(P0, "Hill Giant");
            let spell = t.graveyard(P0, "Lightning Bolt");
            cast_slots(t, n, &[&[obj(three)]]);
            offers(
                t,
                &[obj(b.dead)],
                &[obj(four), obj(spell), obj(b.their_dead), obj(b.mine)],
            );
            assert!(t.on_battlefield(three));
            assert_eq!(t.obj_now(three).controller, P0);
            assert_eq!((plus(t, three), pt(t, three)), (1, (4, 4)));
            // One that enters with a counter anyway gets an additional one.
            let servant = t.graveyard(P0, "Servant of the Scale");
            cast_slots(t, n, &[&[obj(servant)]]);
            assert_eq!((plus(t, servant), pt(t, servant)), (2, (2, 2)));
            // "Flashback {4}{W}"
            cr!("702.34a");
            *t = TestGame::new(2);
            let three = t.graveyard(P0, "Centaur Courser");
            flash_back(t, n, "4W", &[obj(three)]);
            assert!(t.on_battlefield(three) && plus(t, three) == 1);
        }),
        // "Return target creature or Vehicle card from your graveyard to the battlefield.
        // Then put two +1/+1 counters on that permanent if you control an artifact and an
        // enchantment."
        ("Okiba Salvage", |t, n| {
            // P0's other permanents, P1's, and the counters.
            type Row = (
                &'static [&'static str],
                &'static [&'static str],
                &'static str,
                u32,
            );
            let table: &[Row] = &[
                (&["Voltaic Key", "Propaganda"], &[], "Grizzly Bears", 2),
                (&["Voltaic Key"], &["Propaganda"], "Grizzly Bears", 0),
                (&["Propaganda"], &["Voltaic Key"], "Grizzly Bears", 0),
                // The returned Vehicle is the artifact.
                (&["Propaganda"], &[], "Smuggler's Copter", 2),
                (&["Voltaic Key"], &[], "Smuggler's Copter", 0),
                // One permanent that is both.
                (&["Whip of Erebos"], &[], "Grizzly Bears", 2),
            ];
            for (mine, theirs, back, want) in table {
                *t = TestGame::new(2);
                for c in *mine {
                    t.battlefield(P0, c);
                }
                for c in *theirs {
                    t.battlefield(P1, c);
                }
                let bears = t.graveyard(P0, "Grizzly Bears");
                let copter = t.graveyard(P0, "Smuggler's Copter");
                let key = t.graveyard(P0, "Voltaic Key");
                let their = t.graveyard(P1, "Grizzly Bears");
                let c = if *back == "Grizzly Bears" {
                    bears
                } else {
                    copter
                };
                cast_slots(t, n, &[&[obj(c)]]);
                offers(t, &[obj(bears), obj(copter)], &[obj(key), obj(their)]);
                assert!(t.on_battlefield(c), "{back}");
                assert_eq!(plus(t, c), *want, "{mine:?} {theirs:?} {back}");
            }
        }),
        // "Return target nonlegendary creature card from your graveyard to the battlefield
        // with a -1/-1 counter on it."
        ("Persist", |t, n| {
            let b = board(t);
            let back = t.graveyard(P0, "Centaur Courser");
            let legend = t.graveyard(P0, "Isamaru, Hound of Konda");
            let spell = t.graveyard(P0, "Lightning Bolt");
            cast_slots(t, n, &[&[obj(back)]]);
            offers(
                t,
                &[obj(b.dead)],
                &[obj(legend), obj(spell), obj(b.their_dead), obj(b.mine)],
            );
            assert!(t.on_battlefield(back));
            assert_eq!(t.obj_now(back).controller, P0);
            assert_eq!((minus(t, back), plus(t, back), pt(t, back)), (1, 0, (2, 2)));
        }),
        // "Return up to three target creature cards with total mana value 3 or less from
        // your graveyard to the battlefield. Put a +1/+1 counter on each of them."
        ("Scout for Survivors", |t, n| {
            let mine = t.battlefield(P0, "Hill Giant");
            let elves = t.graveyard(P0, "Llanowar Elves");
            let bears = t.graveyard(P0, "Grizzly Bears");
            let ballista = t.graveyard(P0, "Walking Ballista");
            let fourth = t.graveyard(P0, "Memnite");
            let spell = t.graveyard(P0, "Lightning Bolt");
            let their = t.graveyard(P1, "Memnite");
            cast_slots(t, n, &[&[obj(elves), obj(bears), obj(ballista)]]);
            let s = slots(t, 1);
            slot_offers(
                &s[0],
                &[obj(elves), obj(bears), obj(ballista), obj(fourth)],
                &[obj(spell), obj(their), obj(mine)],
            );
            assert_eq!((s[0].1, s[0].2), (0, 3), "up to three");
            ruling!(
                "Scout for Survivors",
                "X is 0 for the purpose of determining its mana value"
            );
            assert_eq!((plus(t, elves), pt(t, elves)), (1, (2, 2)));
            assert_eq!((plus(t, bears), pt(t, bears)), (1, (3, 3)));
            // A 0/0 until it gets its counter: the spell is still resolving.
            assert!(t.on_battlefield(ballista));
            assert_eq!((plus(t, ballista), pt(t, ballista)), (1, (1, 1)));
            assert!(plus(t, mine) == 0 && is_in(t, fourth, Zone::Graveyard(P0)));
            // A card with mana value 4 can't be a target, whatever else is. Two cards with
            // mana value 1 and 3 can't both be: the second isn't kept.
            for (two, back) in [(true, false), (false, true)] {
                *t = TestGame::new(2);
                let elves = t.graveyard(P0, "Llanowar Elves");
                let courser = t.graveyard(P0, "Centaur Courser");
                let giant = t.graveyard(P0, "Hill Giant");
                let first = [obj(elves), obj(courser)];
                cast_slots(t, n, &[if two { &first } else { &first[1..] }]);
                offers(t, &first, &[obj(giant)]);
                assert_eq!(t.on_battlefield(elves), two);
                assert_eq!(t.on_battlefield(courser), back, "a total of 3, not 4");
                assert_eq!(plus(t, if two { elves } else { courser }), 1);
            }
        }),
    ]);
}

#[test]
fn counters_as_conditions_and_delayed_counters() {
    cr!(
        "115.1a", "121.1", "122.1a", "603.7a", "603.7b", "608.2b", "608.2c", "608.2d", "611.2a",
        "702.4b", "702.10b", "702.12b"
    );
    cases(&[
        // "Target creature gets +2/+2 until end of turn. You may remove a -1/-1 counter
        // from it."
        ("Shed Weakness", |t, n| {
            for yes in [true, false] {
                *t = TestGame::new(2);
                let b = board(t);
                put(t, b.other, "-1/-1", 2);
                t.answer_yes(P0, yes);
                cast_slots(t, n, &[&[obj(b.other)]]);
                b.offered_creatures(t);
                let left = if yes { 1 } else { 2 };
                assert_eq!(minus(t, b.other), left, "a counter, if you like");
                let l = left as i32;
                assert_eq!(pt(t, b.other), (5 - l, 5 - l));
                assert_eq!(pt(t, b.mine), (2, 2));
                after_turn(t);
                assert_eq!(pt(t, b.other), (3 - l, 3 - l), "until end of turn");
            }
            // Only a -1/-1 counter.
            let b = board(t);
            put(t, b.mine, "+1/+1", 1);
            t.clear_answers();
            t.answer_yes(P0, true);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            assert_eq!((plus(t, b.mine), pt(t, b.mine)), (1, (5, 5)));
        }),
        // "Target creature you control gains double strike until end of turn. If it has a
        // +1/+1 counter on it, draw a card."
        ("Dual-Sun Technique", |t, n| {
            let b = board(t);
            put(t, b.mine, "+1/+1", 1);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_mine(t);
            assert_eq!(t.hand_size(P0), 1);
            // Its own counters, and +1/+1 counters only.
            put(t, b.other, "-1/-1", 1);
            cast_slots(t, n, &[&[obj(b.other)]]);
            assert_eq!(t.hand_size(P0), 1, "no +1/+1 counter on it");
            assert!(kw(t, b.other, K::DoubleStrike));
            *t = TestGame::new(2);
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            until_eot(t, b.mine, b.other, &[K::DoubleStrike]);
            next_main(t, P0);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            t.attack(&[(b.mine, pl(P1)), (b.other, pl(P1))], &[]);
            assert_eq!(t.life(P1), 20 - 2 - 2 - 3, "damage twice");
        }),
        // "Target creature you control gains indestructible until end of turn. Draw a card
        // if that creature has a +1/+1 counter on it."
        ("Oblivion's Hunger", |t, n| {
            let b = board(t);
            put(t, b.mine, "+1/+1", 1);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_mine(t);
            assert_eq!(t.hand_size(P0), 1);
            put(t, b.other, "-1/-1", 1);
            cast_slots(t, n, &[&[obj(b.other)]]);
            assert_eq!(t.hand_size(P0), 1, "no +1/+1 counter on it");
            assert!(kw(t, b.other, K::Indestructible));
            let decoy = t.battlefield(P0, "Grizzly Bears");
            until_eot(t, b.mine, decoy, &[K::Indestructible]);
            *t = TestGame::new(2);
            let b = board(t);
            put(t, b.mine, "+1/+1", 1);
            cast_losing_target(t, n, b.mine);
            ruling!(
                "Oblivion's Hunger",
                "You don't draw a card if the target has or had a +1/+1 counter on it."
            );
            assert_eq!(t.hand_size(P0), 0);
        }),
        // "Until end of turn, target creature you control gains indestructible and "Whenever
        // this creature is dealt damage, put that many +1/+1 counters on it.""
        ("Strength of Will", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.mine)]]);
            b.offered_mine(t);
            assert_eq!(plus(t, b.mine), 0);
            hit(t, b.theirs, obj(b.mine), 3);
            assert!(t.on_battlefield(b.mine), "indestructible");
            assert_eq!(plus(t, b.mine), 3, "that many");
            hit(t, b.theirs, obj(b.mine), 1);
            assert_eq!(plus(t, b.mine), 4);
            hit(t, b.theirs, obj(b.other), 1);
            assert_eq!((plus(t, b.mine), plus(t, b.other)), (4, 0));
            after_turn(t);
            hit(t, b.theirs, obj(b.mine), 1);
            assert_eq!(plus(t, b.mine), 4, "until end of turn");
            assert!(!kw(t, b.mine, K::Indestructible));
        }),
        // "Whenever a creature you control enters this turn, put a +1/+1 counter on it and
        // it gains haste until end of turn. / Learn."
        ("First Day of Class", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[]);
            // Whenever: each of them, not only the next.
            for _ in 0..2 {
                let c = t.enter(P0, "Grizzly Bears");
                t.resolve_all();
                assert_eq!(plus(t, c), 1);
                assert!(kw(t, c, K::Haste) && t.g.can_attack(c));
            }
            let theirs = etb(t, P1, "Grizzly Bears");
            let key = etb(t, P0, "Voltaic Key");
            for c in [b.mine, theirs, key] {
                assert_eq!(plus(t, c), 0);
                assert!(!kw(t, c, K::Haste));
            }
            let c = etb(t, P0, "Grizzly Bears");
            until_eot(t, c, b.mine, &[K::Haste]);
            let later = etb(t, P0, "Grizzly Bears");
            assert_eq!(plus(t, later), 0, "this turn");
            // Learn: discard a card, then draw a card (option 1).
            cr!("701.48a");
            *t = TestGame::new(2);
            t.hand(P0, "Forest");
            t.library_top(P0, "Lightning Bolt");
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            cast_slots(t, n, &[]);
            assert!(t.in_graveyard(P0, "Forest") && t.in_hand(P0, "Lightning Bolt"));
        }),
    ]);
}
