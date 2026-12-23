//! Structure-coverage tests (item `verified-gap-5`): instants that prevent damage — all
//! combat damage by or to some creatures, all damage to some recipients, the next N damage,
//! or the next damage a chosen source would deal. Each case checks what is prevented with
//! real combat or with damage of each kind (combat and not, by a creature and not), what
//! isn't (another recipient, another source, the other kind), the riders, and that the
//! effect ends with the turn.

use super::vg5_common::*;
use super::vg5_spell_damage::*;
use super::vg5_spell_damage_3::{deal, deal_as, next_n};
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P1's turn: P1 attacks P0 with `attackers` (blocked as `blocks` says); stops in the
/// declare blockers step with P0 able to act.
fn p1_attacks(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    next_turn(t);
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &a);
    block(t, P0, blocks);
    t.advance_to(P1, Step::DeclareBlockers);
}

/// The rest of P1's combat: damage is dealt.
fn finish_combat(t: &mut TestGame) {
    t.advance_to(P1, Step::EndOfCombat);
    t.resolve_all();
}

#[test]
fn prevents_combat_damage_by_target_creatures() {
    cr!("615.1a", "615.6", "115.1a", "120.2a", "514.2");
    cases(&[
        // "Kicker—Sacrifice a land. Prevent all combat damage target creature would deal this
        // turn. If this spell was kicked, prevent all combat damage another target creature
        // would deal this turn."
        ("Falling Timber", |t, n| {
            cr!("702.33a", "702.33d", "601.2c", "701.21a");
            ruling!(
                "Falling Timber",
                "You pick a second target only if you choose to kick Falling Timber."
            );
            let setup = |t: &mut TestGame| {
                let a = t.battlefield(P1, "Ancient Brontodon");
                let b = t.battlefield(P1, "Hill Giant");
                let c = t.battlefield(P1, "Grizzly Bears");
                let bl = t.battlefield(P0, "Looming Altisaur");
                let pw = t.battlefield(P1, "Karn Liberated");
                p1_attacks(t, &[a, b, c], &[(bl, a)]);
                (a, b, c, bl, pw)
            };
            let (a, b, c, bl, pw) = setup(t);
            let s = pay(t, P0, n);
            t.cast(P0, s).kicked(false).target(obj(b)).go();
            assert_eq!(target_choices(t, P0).len(), 1, "one target");
            offers(t, &[obj(a), obj(b), obj(c), obj(bl)], &[obj(pw), pl(P1)]);
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Forest"), 1, "no land sacrificed");
            finish_combat(t);
            assert_eq!(t.life(P0), 18, "only the Bears' damage");
            assert!(!t.on_battlefield(bl), "the Brontodon's too");
            assert_eq!(damage(t, a), 1);
            assert_eq!(deal(t, b, pl(P0), 2), 2, "noncombat damage");
            assert_eq!(deal_as(t, a, obj(b), 2, true), 2, "damage dealt to it");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(deal_as(t, b, pl(P0), 3, true), 3, "this turn");
            // Kicked: a land is sacrificed, and another creature's damage is prevented too.
            *t = TestGame::new(2);
            let (a, b, _, bl, _) = setup(t);
            let s = pay(t, P0, n);
            let land = t.battlefield(P0, "Azorius Guildgate");
            let ring = t.battlefield(P0, "Sol Ring");
            t.answer_choose(P0, &[obj(land)]);
            t.cast(P0, s)
                .kicked(true)
                .target(obj(a))
                .target(obj(b))
                .go();
            has(&last_offered(t), &[obj(land)], &[obj(ring), obj(bl)]);
            assert!(is_in(t, land, Zone::Graveyard(P0)), "the kicker cost");
            assert_eq!(count_named(t, P0, "Forest"), 1);
            offers(t, &[obj(b), obj(bl)], &[obj(a), pl(P1)]);
            t.resolve_all();
            finish_combat(t);
            assert_eq!(t.life(P0), 18, "only the Bears' damage");
            assert_eq!(hurts(t, &[obj(bl), obj(a)]), vec![0, 1]);
        }),
        // "Prevent all combat damage that would be dealt by target creature this turn. That
        // creature gets +0/+X until end of turn, where X is its mana value."
        ("Subdue", |t, n| {
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let bl = t.battlefield(P0, "Looming Altisaur");
            let rock = t.battlefield(P1, "Sol Ring");
            p1_attacks(t, &[a, b], &[(bl, a)]);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b), obj(bl)], &[obj(rock), pl(P1)]);
            assert_eq!((pt(t, a), pt(t, b)), ((6, 10), (3, 3)), "mana value 6");
            finish_combat(t);
            assert_eq!(hurts(t, &[obj(bl), obj(a), pl(P0)]), vec![0, 1, 3]);
            assert_eq!(deal(t, a, pl(P0), 2), 2, "noncombat damage");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(pt(t, a), (6, 4), "until end of turn");
            assert_eq!(deal_as(t, a, pl(P0), 2, true), 2, "this turn");
        }),
        // "Prevent all combat damage X target creatures would deal this turn."
        ("Serene Sunset", |t, n| {
            cr!("107.3a", "601.2c", "601.2f");
            let a = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P1, "Grizzly Bears");
            let rock = t.battlefield(P1, "Sol Ring");
            p1_attacks(t, &[a, b, c], &[]);
            let s = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, s).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(open_lands(t, P0), 0, "{{X}}");
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(rock), pl(P1)]);
            let (min, max) = t
                .asked()
                .into_iter()
                .rev()
                .find_map(|(_, d)| match d {
                    mtg_engine::decision::Decision::ChooseTargets { min, max, .. } => {
                        Some((min, max))
                    }
                    _ => None,
                })
                .expect("targets");
            assert_eq!((min, max), (2, 2), "X targets");
            t.resolve_all();
            finish_combat(t);
            assert_eq!(t.life(P0), 18, "only the Bears' damage");
            assert_eq!(deal(t, a, pl(P0), 1), 1, "noncombat damage");
            assert_eq!(deal_as(t, c, obj(a), 1, true), 1, "damage dealt to it");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(deal_as(t, a, pl(P0), 3, true), 3, "this turn");
        }),
        // "Untap target attacking creature. Prevent all combat damage that would be dealt to
        // and dealt by that creature this turn. Draw a card at the beginning of the next
        // turn's upkeep."
        ("Foxfire", |t, n| {
            cr!("701.26a", "603.7a");
            let a = t.battlefield(P1, "Ancient Brontodon");
            let b = t.battlefield(P1, "Ancient Brontodon");
            let home = t.battlefield(P1, "Hill Giant");
            t.g.tap(home);
            let bl = t.battlefield(P0, "Looming Altisaur");
            let bl2 = t.battlefield(P0, "Fusion Elemental");
            p1_attacks(t, &[a, b], &[(bl, a), (bl2, b)]);
            assert!(tapped(t, a) && tapped(t, b));
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(home), obj(bl), pl(P1)]);
            assert!(!tapped(t, a) && tapped(t, b), "untapped");
            finish_combat(t);
            assert_eq!(hurts(t, &[obj(a), obj(bl)]), vec![0, 0], "to and by it");
            assert_eq!(damage(t, b), 8, "the other combat");
            assert!(!t.on_battlefield(bl2));
            assert_eq!(deal(t, a, pl(P0), 2), 2, "noncombat damage by it");
            assert_eq!(deal(t, b, obj(a), 2), 2, "noncombat damage to it");
            assert_eq!(t.hand_size(P0), 0, "not yet");
            let theirs = t.hand_size(P1);
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "the next turn's upkeep");
            assert_eq!(t.hand_size(P1), theirs, "you draw");
            assert_eq!(deal_as(t, a, pl(P0), 3, true), 3, "this turn");
            assert_eq!(deal_as(t, b, obj(a), 3, true), 3);
        }),
    ]);
}

#[test]
fn prevents_all_combat_damage() {
    cr!("615.1a", "615.6", "120.2a", "514.2", "608.2h");
    cases(&[
        // "Prevent all combat damage that would be dealt this turn. You gain 1 life for each
        // attacking creature."
        ("Respite", |t, n| {
            let a = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            let bl = t.battlefield(P0, "Looming Altisaur");
            p1_attacks(t, &[a, b, c], &[(bl, a)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20), "three attackers");
            finish_combat(t);
            assert_eq!(t.life(P0), 23);
            assert_eq!(hurts(t, &[obj(bl), obj(a)]), vec![0, 0]);
            assert_eq!(deal(t, a, pl(P0), 2), 2, "noncombat damage");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(deal_as(t, a, pl(P0), 3, true), 3, "this turn");
        }),
    ]);
}

#[test]
fn prevents_all_damage_to_some_recipients() {
    cr!("615.1a", "615.6", "514.2");
    cases(&[
        // "Prevent all damage that would be dealt this turn to up to two target creatures."
        ("Redeem", |t, n| {
            cr!("115.6", "115.1a");
            let d = dummies(t);
            let a = t.battlefield(P0, "Ancient Brontodon");
            let b = t.battlefield(P0, "Craw Wurm");
            let cast = |t: &mut TestGame, n: &str, es: &[Entity]| {
                let s = pay(t, P0, n);
                t.cast(P0, s).targets(es).go();
                t.resolve_all();
            };
            cast(t, n, &[obj(a), obj(d.0)]);
            offers(
                t,
                &[obj(a), obj(b), obj(d.0)],
                &[pl(P0), pl(P1), obj(d.1), obj(d.2)],
            );
            assert_eq!(target_range(t), (0, 2), "up to two");
            for combat in [false, true] {
                for (e, k) in [(obj(a), 0), (obj(d.0), 0), (obj(b), 1), (pl(P0), 1)] {
                    assert_eq!(deal_as(t, d.2, e, 1, combat), k, "{e:?}, {combat}");
                }
            }
            assert_eq!(deal(t, a, pl(P1), 3), 3, "damage dealt by it");
            next_turn(t);
            assert_eq!(deal(t, d.2, obj(a), 1), 1, "this turn");
            // Only one, or none.
            cast(t, n, &[obj(b)]);
            assert_eq!(deal(t, d.2, obj(b), 1), 0);
            assert_eq!(deal(t, d.2, obj(a), 1), 1);
            t.advance_to(P0, Step::Upkeep);
            cast(t, n, &[]);
            assert_eq!(deal(t, d.2, obj(b), 1), 1, "up to two: none");
        }),
        // "Prevent all damage that would be dealt to you and creatures you control this turn
        // by creatures."
        ("Eerie Interference", |t, n| {
            cr!("609.7b", "611.2c");
            let giant = t.battlefield(P1, "Hill Giant");
            let rock = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let my_pw = t.battlefield(P0, "Karn Liberated");
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            // A creature that comes under your control later is protected too.
            let late = t.battlefield(P0, "Looming Altisaur");
            for combat in [false, true] {
                for (e, k) in [
                    (pl(P0), 0),
                    (obj(mine), 0),
                    (obj(late), 0),
                    (obj(my_pw), 1),
                    (pl(P1), 1),
                    (obj(w), 1),
                ] {
                    assert_eq!(deal_as(t, giant, e, 1, combat), k, "{e:?}, {combat}");
                }
            }
            assert_eq!(deal(t, mine, pl(P0), 2), 0, "your own creatures too");
            for e in [pl(P0), obj(mine)] {
                assert_eq!(deal(t, rock, e, 1), 1, "not by a creature");
            }
            next_turn(t);
            assert_eq!(deal(t, giant, pl(P0), 3), 3, "this turn");
            assert_eq!(deal(t, giant, obj(mine), 3), 3);
        }),
        // "Prevent all damage that would be dealt to you and permanents you control this
        // turn."
        ("Endure", |t, n| {
            cr!("611.2c");
            let giant = t.battlefield(P1, "Hill Giant");
            let rock = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let my_pw = t.battlefield(P0, "Karn Liberated");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Karn Liberated");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Looming Altisaur");
            for (src, combat) in [(giant, false), (giant, true), (rock, false)] {
                for (e, k) in [
                    (pl(P0), 0),
                    (obj(mine), 0),
                    (obj(late), 0),
                    (obj(my_pw), 0),
                    (pl(P1), 1),
                    (obj(w), 1),
                    (obj(pw), 1),
                ] {
                    assert_eq!(deal_as(t, src, e, 1, combat), k, "{e:?}, {combat}");
                }
            }
            next_turn(t);
            for e in [pl(P0), obj(mine), obj(my_pw)] {
                assert_eq!(deal(t, giant, e, 2), 2, "this turn");
            }
        }),
        // "Target creature gains flying until end of turn. Prevent all damage that would be
        // dealt to that creature this turn."
        ("Leap of Faith", |t, n| {
            cr!("115.1a", "702.9b");
            let d = dummies(t);
            let a = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(
                t,
                &[obj(a), obj(b), obj(d.0)],
                &[pl(P0), obj(d.1), obj(d.2)],
            );
            assert!(kw(t, a, K::Flying) && !kw(t, b, K::Flying));
            assert_eq!(deal(t, d.2, obj(a), 5), 0);
            assert_eq!(deal_as(t, d.0, obj(a), 5, true), 0);
            assert_eq!(deal(t, d.2, obj(b), 1), 1);
            assert_eq!(deal(t, d.2, pl(P0), 1), 1);
            // The ground Brontodon can't block it, but can block the other one.
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(d.0, a)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 14, "both unblocked; its damage isn't prevented");
            next_turn(t);
            assert!(!kw(t, a, K::Flying), "until end of turn");
            assert_eq!(deal(t, d.2, obj(a), 1), 1, "this turn");
        }),
    ]);
}

#[test]
fn prevents_the_next_damage() {
    cr!("615.7", "115.4", "702.33a", "702.33d", "514.2");
    cases(&[
        // "Kicker {1}. Prevent the next 2 damage that would be dealt to any target this turn.
        // If this spell was kicked, prevent the next 4 damage that would be dealt to that
        // permanent or player this turn instead."
        ("Orim's Touch", |t, n| {
            let d = dummies(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).kicked(false).target(pl(P0)).go();
            offers_any(t, d);
            assert_eq!(open_lands(t, P0), 1, "not kicked");
            t.resolve_all();
            next_n(t, d.2, pl(P0), 2, &[obj(d.0), obj(d.1), pl(P1)]);
            cast_kicked(t, n, 0, &[obj(d.0)]);
            assert_eq!(open_lands(t, P0), 0, "kicked: {{1}} more");
            next_n(t, d.2, obj(d.0), 4, &[pl(P0), pl(P1), obj(d.1)]);
            cast_kicked(t, n, 1, &[pl(P0)]);
            next_turn(t);
            assert_eq!(deal(t, d.2, pl(P0), 2), 2, "this turn");
        }),
    ]);
}

#[test]
fn prevents_the_next_damage_of_a_chosen_source() {
    cr!("609.7a", "615.8", "615.6", "514.2");
    cases(&[
        // "The next time a source of your choice would deal damage to any target this turn,
        // prevent that damage. If damage from a red source is prevented this way, Honorable
        // Passage deals that much damage to the source's controller."
        ("Honorable Passage", |t, n| {
            cr!("115.4", "615.5", "120.3a");
            let d = dummies(t);
            let red = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Craw Wurm");
            let yard = t.graveyard(P1, "Shock");
            t.answer_choose(P0, &[obj(red)]);
            cast_resolve(t, P0, n, &[obj(mine)]);
            has(
                &slot_from_end(t, 0),
                &[pl(P0), pl(P1), obj(mine), obj(d.0), obj(d.1)],
                &[obj(d.2)],
            );
            has(
                &last_offered(t),
                &[obj(red), obj(mine), obj(d.0), obj(d.1), obj(d.2)],
                &[obj(yard), pl(P1)],
            );
            assert_eq!(deal(t, d.0, obj(mine), 1), 1, "another source");
            assert_eq!(deal(t, red, pl(P0), 1), 1, "another recipient");
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![1, 0]);
            assert_eq!(deal(t, red, obj(mine), 3), 0, "prevented");
            t.resolve_all();
            assert_eq!(
                hurts(t, &[pl(P0), pl(P1)]),
                vec![1, 3],
                "that much to the red source's controller"
            );
            assert_eq!(deal(t, red, obj(mine), 2), 2, "only the next time");
            assert_eq!(hurt(t, pl(P1)), 3);
            // A source that isn't red, dealing damage to a player.
            t.answer_choose(P0, &[obj(d.0)]);
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert_eq!(deal(t, d.0, pl(P0), 4), 0);
            t.resolve_all();
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![1, 3], "not red");
            // A red spell on the stack.
            let c = pay(t, P1, "Shock");
            let s = t.cast(P1, c).target(pl(P0)).go();
            t.answer_choose(P0, &[obj(s)]);
            let p = pay(t, P0, n);
            t.cast(P0, p).target(pl(P0)).go();
            t.resolve_all();
            assert_eq!(hurts(t, &[pl(P0), pl(P1)]), vec![1, 5]);
            // Only this turn.
            t.answer_choose(P0, &[obj(red)]);
            cast_resolve(t, P0, n, &[pl(P0)]);
            next_turn(t);
            assert_eq!(deal(t, red, pl(P0), 2), 2);
            assert_eq!(hurt(t, pl(P1)), 5);
        }),
        // "Buyback {3}. The next time a source of your choice would deal damage to you this
        // turn, prevent that damage."
        ("Invulnerability", |t, n| {
            cr!("702.27a");
            let d = dummies(t);
            let giant = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Craw Wurm");
            let yard = t.graveyard(P1, "Shock");
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 3);
            t.answer_choose(P0, &[obj(giant)]);
            t.cast(P0, c).kicked(false).go();
            assert_eq!(open_lands(t, P0), 3);
            assert!(target_choices(t, P0).is_empty(), "no target");
            t.resolve_all();
            assert!(t.in_graveyard(P0, n), "no buyback");
            has(
                &last_offered(t),
                &[obj(giant), obj(mine), obj(d.0), obj(d.2)],
                &[obj(yard), pl(P1)],
            );
            assert_eq!(deal(t, d.0, pl(P0), 1), 1, "another source");
            assert_eq!(deal(t, giant, obj(mine), 1), 1, "to you");
            assert_eq!(deal(t, giant, pl(P0), 4), 0, "prevented");
            assert_eq!(deal(t, giant, pl(P0), 4), 4, "only the next time");
            // Bought back, and a shield that ends with the turn.
            let c = t.g.find_in_zone(Zone::Graveyard(P0), n)[0];
            t.g.move_object(c, Zone::Hand(P0), events::MoveCause::Effect, None);
            let c = t.g.current(c);
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Wastes");
            t.answer_choose(P0, &[obj(giant)]);
            t.cast(P0, c).kicked(true).go();
            assert_eq!(open_lands(t, P0), 0, "{{3}} more");
            t.resolve_all();
            assert!(t.in_hand(P0, n) && !t.in_graveyard(P0, n), "bought back");
            next_turn(t);
            assert_eq!(deal(t, giant, pl(P0), 2), 2, "this turn");
        }),
    ]);
}
