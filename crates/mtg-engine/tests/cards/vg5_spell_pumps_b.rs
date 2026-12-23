//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that change
//! power and toughness (often with a keyword) until end of turn — one target, "up to"
//! targets, overload, kicker, X, groups, base power and toughness — each alone keeping a
//! round-trip card from being verified. Each case checks the offered targets with a decoy
//! per restriction, every rider, an unaffected creature, and that the effect ends.

use super::vg5_common::*;
use super::vg5_costs_common::p1_steals;
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::ring::{ring_bearer, the_ring};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use super::structure_activated_2::act;
use KeywordKind as K;

const OVERLOAD: CastMethod = CastMethod::Keyword(K::Overload);

/// A board telling the target restrictions apart: Bears and a Hill Giant of P0's, Bears of
/// P1's and a noncreature permanent of P0's.
struct Board {
    me: ObjectId,
    other: ObjectId,
    theirs: ObjectId,
    relic: ObjectId,
}

fn board(t: &mut TestGame) -> Board {
    Board {
        me: t.battlefield(P0, "Grizzly Bears"),
        other: t.battlefield(P0, "Hill Giant"),
        theirs: t.battlefield(P1, "Grizzly Bears"),
        relic: t.battlefield(P0, "Darksteel Relic"),
    }
}

/// The last target choice offered exactly the creatures P0 controls.
fn offered_yours(t: &TestGame, b: &Board) {
    offers(
        t,
        &[obj(b.me), obj(b.other)],
        &[obj(b.theirs), obj(b.relic)],
    );
}

/// The last target choice offered every creature and no noncreature permanent.
fn offered_any_creature(t: &TestGame, b: &Board) {
    offers(
        t,
        &[obj(b.me), obj(b.other), obj(b.theirs)],
        &[obj(b.relic)],
    );
}

/// The other creatures of the board are as printed.
fn others_unchanged(t: &mut TestGame, b: &Board) {
    assert_eq!(pt(t, b.other), (3, 3), "another creature of yours");
    assert_eq!(pt(t, b.theirs), (2, 2), "an opponent's creature");
}

/// P0's last `n` target choices, in order.
fn slots(t: &TestGame, n: usize) -> Vec<Vec<Entity>> {
    let v = target_choices(t, P0);
    v[v.len() - n..].to_vec()
}

fn slot_is(slot: &[Entity], yes: &[Entity], no: &[Entity]) {
    for e in yes {
        assert!(slot.contains(e), "{e:?} is a legal target");
    }
    for e in no {
        assert!(!slot.contains(e), "{e:?} isn't a legal target");
    }
}

/// The least and most targets P0's last target choice allowed.
fn bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { min, max, .. } if p == P0 => Some((min, max)),
            _ => None,
        })
        .expect("no target choice")
}

/// Casts `name` for P0 (paid with the lands `pay` adds), with `targets` one list per slot.
fn cast_slots(t: &mut TestGame, name: &str, targets: &[&[Entity]]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, e);
    }
    t.cast(P0, c).go();
    t.resolve_all();
}

/// The targets P1 may choose for a Shock (which it then aims at P0).
fn p1_may_target(t: &mut TestGame) -> Vec<Entity> {
    t.battlefield(P1, "Mountain");
    let s = t.hand(P1, "Shock");
    t.answer_targets(P1, &[pl(P0)]);
    t.cast(P1, s).go();
    let o = target_choices(t, P1).pop().expect("P1 chose a target");
    t.resolve_all();
    o
}

/// `id` has hexproof that works: P1 can't target it, P1 can target `decoy`.
fn hexproof(t: &mut TestGame, id: ObjectId, decoy: ObjectId) {
    let o = p1_may_target(t);
    assert!(!o.contains(&obj(id)), "hexproof");
    assert!(o.contains(&obj(decoy)), "no hexproof");
}

/// `id` isn't destroyed by a destroy effect; `decoy` is.
fn indestructible(t: &mut TestGame, id: ObjectId, decoy: ObjectId) {
    kill(t, id);
    assert!(t.on_battlefield(id), "indestructible");
    kill(t, decoy);
    assert!(!t.on_battlefield(decoy), "not indestructible");
}

fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.chars.is_land() && !o.tapped)
        .count()
}

fn tap(t: &mut TestGame, id: ObjectId) {
    t.g.tap(id);
    assert!(tapped(t, id));
}

/// Every creature type (a sample).
fn every_creature_type(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    ["Goblin", "Sliver", "Wizard", "Time Lord", "Zubera"]
        .iter()
        .all(|s| t.obj_now(id).chars.has_subtype(s))
}

fn no_other_creature_type(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    ["Goblin", "Sliver", "Wizard", "Time Lord", "Zubera"]
        .iter()
        .all(|s| !t.obj_now(id).chars.has_subtype(s))
}

#[test]
fn spells_giving_x_or_base_power_and_toughness() {
    cr!("608.2h", "611.2a", "514.2", "613.4b", "613.4c", "704.5f", "115.1a");
    cases(&[
        // "Target creature gets +X/+X until end of turn, where X is the number of lands you
        // control."
        ("Strength of Cedars", |t, n| {
            let b = board(t);
            t.lands(P1, "Forest", 3);
            let c = pay(t, P0, n);
            t.cast(P0, c).target(obj(b.me)).go();
            offered_any_creature(t, &b);
            t.battlefield(P0, "Forest");
            t.resolve_all();
            assert_eq!(pt(t, b.me), (8, 8), "six lands of yours as it resolves");
            t.battlefield(P0, "Forest");
            assert_eq!(pt(t, b.me), (8, 8), "X is determined once");
            others_unchanged(t, &b);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
        }),
        // "Target creature gets -X/-X until end of turn, where X is the number of Zombies on
        // the battlefield."
        ("Feeding Frenzy", |t, n| {
            let b = board(t);
            let w = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Walking Corpse");
            t.battlefield(P1, "Walking Corpse");
            t.graveyard(P0, "Walking Corpse");
            t.graveyard(P1, "Walking Corpse");
            cast_resolve(t, P0, n, &[obj(w)]);
            offered_any_creature(t, &b);
            assert_eq!(pt(t, w), (4, 2), "two Zombies, any controller");
            t.battlefield(P0, "Walking Corpse");
            assert_eq!(pt(t, w), (4, 2), "X is determined once");
            others_unchanged(t, &b);
            after_turn(t);
            assert_eq!(pt(t, w), (6, 4));
        }),
        // "Target creature has base power and toughness 0/0 until end of turn."
        ("Multiply by Zero", |t, n| {
            let b = board(t);
            let w = with_p1p1(t, P1, "Craw Wurm", 2);
            cast_resolve(t, P0, n, &[obj(w)]);
            offered_any_creature(t, &b);
            assert_eq!(pt(t, w), (2, 2), "0/0 and two +1/+1 counters");
            others_unchanged(t, &b);
            assert_eq!(pt(t, b.me), (2, 2));
            cast_resolve(t, P0, n, &[obj(b.theirs)]);
            assert!(t.in_graveyard(P1, "Grizzly Bears"), "toughness 0");
            after_turn(t);
            assert_eq!(pt(t, w), (8, 6));
        }),
        // "Target creature has base power and toughness 5/5 until end of turn. The Ring
        // tempts you."
        ("Dreadful as the Storm", |t, n| {
            cr!("701.54a", "701.54c", "608.2b");
            let b = board(t);
            t.g.add_counters(obj(b.me), "+1/+1", 1, None);
            t.answer_choose(P0, &[obj(b.other)]);
            cast_resolve(t, P0, n, &[obj(b.me)]);
            offered_any_creature(t, &b);
            assert_eq!(pt(t, b.me), (6, 6), "5/5 and a +1/+1 counter");
            others_unchanged(t, &b);
            assert_eq!(ring_bearer(&t.g, P0), Some(b.other), "the Ring tempts you");
            assert_eq!(last_offered(t), vec![obj(b.me), obj(b.other)]);
            assert!(t.obj_now(b.other).chars.is_legendary());
            assert!(!t.obj_now(b.me).chars.is_legendary());
            assert!(the_ring(&t.g, P1).is_none(), "you, not the opponent");
            after_turn(t);
            assert_eq!(pt(t, b.me), (3, 3));
            assert_eq!(
                ring_bearer(&t.g, P0),
                Some(b.other),
                "still the Ring-bearer"
            );
            // Its only target gone, it doesn't resolve.
            ruling!(
                "Dreadful as the Storm",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Ring won't tempt you."
            );
            *t = TestGame::new(2);
            t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P1, "Grizzly Bears");
            cast_losing_target(t, n, x);
            assert!(the_ring(&t.g, P0).is_none(), "the Ring doesn't tempt you");
            // Without a creature of your own.
            ruling!(
                "Dreadful as the Storm",
                "The Ring can tempt you even if you don't control a creature."
            );
            *t = TestGame::new(2);
            let x = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(x)]);
            assert_eq!(pt(t, x), (5, 5));
            assert!(the_ring(&t.g, P0).is_some());
            assert_eq!(ring_bearer(&t.g, P0), None);
        }),
        // "Target creature you control gets +X/+0 until end of turn, where X is the number of
        // creature cards in your graveyard. Sacrifice that creature at the beginning of the
        // next end step."
        ("Soulshriek", |t, n| {
            cr!("603.7b", "701.21a");
            let b = board(t);
            let m = t.battlefield(P0, "Darksteel Myr");
            for x in [
                "Grizzly Bears",
                "Hill Giant",
                "Craw Wurm",
                "Forest",
                "Shock",
            ] {
                t.graveyard(P0, x);
            }
            t.graveyard(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(m)]);
            offered_yours(t, &b);
            assert_eq!(pt(t, m), (3, 1), "three creature cards in your graveyard");
            t.graveyard(P0, "Grizzly Bears");
            assert_eq!(pt(t, m), (3, 1), "X is determined once");
            others_unchanged(t, &b);
            t.advance_to(P0, Step::PostcombatMain);
            t.resolve_all();
            assert!(t.on_battlefield(m), "not before the end step");
            p0_end(t);
            assert!(
                t.in_graveyard(P0, "Darksteel Myr"),
                "sacrificed, though indestructible"
            );
            assert!(t.on_battlefield(b.me) && t.on_battlefield(b.other));
            // The pump ends with the turn (cast in the end step, the sacrifice waits for the
            // next one).
            *t = TestGame::new(2);
            let g = t.battlefield(P0, "Hill Giant");
            t.graveyard(P0, "Grizzly Bears");
            t.set_step(P0, Step::End);
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(pt(t, g), (4, 3));
            after_turn(t);
            assert_eq!(pt(t, g), (3, 3));
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(g), "the next end step is P1's");
            // P0 can't sacrifice what another player controls by then.
            *t = TestGame::new(2);
            let g = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(g)]);
            p1_steals(t, g);
            p0_end(t);
            assert!(t.on_battlefield(g));
        }),
        // "Target creature you control gets +X/+X and gains hexproof and indestructible until
        // end of turn."
        ("Tyvar's Stand", |t, n| {
            let b = board(t);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 4);
            t.cast(P0, c).x(3).target(obj(b.me)).go();
            assert_eq!(untapped_lands(t, P0), 1, "{{3}}{{G}} was paid");
            t.resolve_all();
            offered_yours(t, &b);
            assert_eq!(pt(t, b.me), (5, 5));
            others_unchanged(t, &b);
            hexproof(t, b.me, b.other);
            indestructible(t, b.me, b.other);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::Hexproof) && !kw(t, b.me, K::Indestructible));
        }),
    ]);
}

#[test]
fn spells_pumping_target_creature_you_control() {
    cr!("611.2a", "514.2", "613.4c", "702.11b", "702.12b", "115.1a", "702.33d");
    cases(&[
        // "Target creature you control gets +1/+1 and gains first strike until end of turn.
        // Creatures target opponent controls lose first strike and double strike until end
        // of turn."
        ("Quick Draw", |t, n| {
            ruling!(
                "Quick Draw",
                "unless you control a creature that’s a legal target for Quick Draw"
            );
            *t = TestGame::new(3);
            t.battlefield(P1, "Youthful Knight");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[pl(P1)]);
            assert!(t.cast(P0, c).try_go().is_err(), "no creature of yours");
            *t = TestGame::new(3);
            let b = board(t);
            let first = t.battlefield(P1, "Youthful Knight");
            let double = t.battlefield(P1, "Fencing Ace");
            let mine = t.battlefield(P0, "Youthful Knight");
            let third = t.battlefield(P2, "Fencing Ace");
            cast_resolve(t, P0, n, &[obj(b.me), pl(P1)]);
            let s = slots(t, 2);
            slot_is(
                &s[0],
                &[obj(b.me), obj(b.other)],
                &[obj(b.theirs), obj(b.relic)],
            );
            slot_is(&s[1], &[pl(P1), pl(P2)], &[pl(P0)]);
            assert_eq!(pt(t, b.me), (3, 3));
            works(t, b.me, &[K::FirstStrike]);
            assert!(!kw(t, b.other, K::FirstStrike));
            others_unchanged(t, &b);
            assert!(!kw(t, first, K::FirstStrike), "loses first strike");
            assert!(!kw(t, double, K::DoubleStrike), "loses double strike");
            assert_eq!(pt(t, first), (2, 1));
            assert!(kw(t, mine, K::FirstStrike), "your creature keeps it");
            assert!(kw(t, third, K::DoubleStrike), "another opponent's keeps it");
            let later = t.battlefield(P1, "Youthful Knight");
            assert!(kw(t, later, K::FirstStrike), "not there as it resolved");
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::FirstStrike));
            assert!(kw(t, first, K::FirstStrike) && kw(t, double, K::DoubleStrike));
        }),
        // "Target creature you control gets +1/+1 and gains hexproof until end of turn. The
        // Ring tempts you."
        ("Bombadil's Song", |t, n| {
            cr!("701.54a", "608.2b");
            let b = board(t);
            t.answer_choose(P0, &[obj(b.other)]);
            cast_resolve(t, P0, n, &[obj(b.me)]);
            offered_yours(t, &b);
            assert_eq!(pt(t, b.me), (3, 3));
            others_unchanged(t, &b);
            assert_eq!(last_offered(t), vec![obj(b.me), obj(b.other)]);
            assert_eq!(ring_bearer(&t.g, P0), Some(b.other), "the Ring tempts you");
            assert!(the_ring(&t.g, P1).is_none(), "you, not the opponent");
            hexproof(t, b.me, b.other);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::Hexproof));
            ruling!(
                "Bombadil's Song",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. The Ring won't tempt you."
            );
            *t = TestGame::new(2);
            t.battlefield(P0, "Hill Giant");
            let x = t.battlefield(P0, "Grizzly Bears");
            cast_losing_target(t, n, x);
            assert!(the_ring(&t.g, P0).is_none());
        }),
        // "Target creature you control gets +1/+0 and gains indestructible until end of turn."
        ("Masterful Flourish", |t, n| {
            let b = board(t);
            cast_resolve(t, P0, n, &[obj(b.me)]);
            offered_yours(t, &b);
            assert_eq!(pt(t, b.me), (3, 2));
            others_unchanged(t, &b);
            indestructible(t, b.me, b.other);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            kill(t, b.me);
            assert!(!t.on_battlefield(b.me), "until end of turn");
        }),
        // "Target creature you control gets +3/+3 and gains trample, hexproof, and
        // indestructible until end of turn."
        ("Overprotect", |t, n| {
            let b = board(t);
            cast_resolve(t, P0, n, &[obj(b.me)]);
            offered_yours(t, &b);
            assert_eq!(pt(t, b.me), (5, 5));
            others_unchanged(t, &b);
            assert!(!kw(t, b.other, K::Trample));
            works(t, b.me, &[K::Trample]);
            hexproof(t, b.me, b.other);
            indestructible(t, b.me, b.other);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            for k in [K::Trample, K::Hexproof, K::Indestructible] {
                assert!(!kw(t, b.me, k));
            }
        }),
        // "Kicker {1}. Target creature you control gets +0/+3 until end of turn. If this
        // spell was kicked, that creature also gains hexproof until end of turn."
        ("Shell Shield", |t, n| {
            let b = board(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).target(obj(b.me)).kicked(false).go();
            assert_eq!(untapped_lands(t, P0), 1, "only {{U}} was paid");
            t.resolve_all();
            offered_yours(t, &b);
            assert_eq!(pt(t, b.me), (2, 5));
            others_unchanged(t, &b);
            assert!(p1_may_target(t).contains(&obj(b.me)), "not kicked");
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            *t = TestGame::new(2);
            let b = board(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).target(obj(b.me)).kicked(true).go();
            assert_eq!(untapped_lands(t, P0), 0, "{{U}} and {{1}} were paid");
            t.resolve_all();
            assert_eq!(pt(t, b.me), (2, 5));
            others_unchanged(t, &b);
            hexproof(t, b.me, b.other);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::Hexproof));
        }),
    ]);
}

#[test]
fn overloaded_pumps() {
    cr!("702.96a", "702.96b", "118.9", "611.2c", "514.2", "613.4c");
    cases(&[
        // "Target creature you control gets +1/+0 and gains first strike until end of turn.
        // Overload {1}{R}"
        ("Weapon Surge", |t, n| {
            let b = board(t);
            let pro = t.battlefield(P0, "Galina's Knight");
            cast_resolve(t, P0, n, &[obj(b.me)]);
            offered_yours(t, &b);
            offers(t, &[], &[obj(pro)]);
            assert_eq!(pt(t, b.me), (3, 2));
            works(t, b.me, &[K::FirstStrike]);
            assert!(!kw(t, b.other, K::FirstStrike));
            others_unchanged(t, &b);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::FirstStrike));
            // Overloaded.
            ruling!(
                "Weapon Surge",
                "it may affect permanents with hexproof or with protection from the appropriate color"
            );
            *t = TestGame::new(2);
            let b = board(t);
            let pro = t.battlefield(P0, "Galina's Knight");
            let c = pay(t, P0, n);
            assert!(
                t.cast(P0, c).method(OVERLOAD).try_go().is_err(),
                "{{R}} doesn't pay {{1}}{{R}}"
            );
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).method(OVERLOAD).go();
            assert!(target_choices(t, P0).is_empty(), "no targets");
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            for (c, want) in [(b.me, (3, 2)), (b.other, (4, 3)), (pro, (3, 2))] {
                assert_eq!(pt(t, c), want);
                assert!(kw(t, c, K::FirstStrike));
            }
            assert_eq!(pt(t, b.theirs), (2, 2), "you control");
            assert!(!kw(t, b.theirs, K::FirstStrike) && !kw(t, b.relic, K::FirstStrike));
            let later = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, later), (2, 2), "not there as it resolved");
            assert!(!kw(t, later, K::FirstStrike));
            after_turn(t);
            assert_eq!(pt(t, b.other), (3, 3));
            assert!(!kw(t, b.other, K::FirstStrike));
        }),
        // "Target creature you control gets +1/+0 until end of turn and can't be blocked this
        // turn. Overload {3}{U}{R}"
        ("Teleportal", |t, n| {
            let b = board(t);
            cast_resolve(t, P0, n, &[obj(b.me)]);
            offered_yours(t, &b);
            assert_eq!(pt(t, b.me), (3, 2));
            others_unchanged(t, &b);
            declared(t, &[b.me, b.other]);
            assert!(!t.g.can_block(b.theirs, b.me), "can't be blocked");
            assert!(t.g.can_block(b.theirs, b.other), "not the target");
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            t.advance_to(P0, Step::PrecombatMain);
            declared(t, &[b.me]);
            assert!(t.g.can_block(b.theirs, b.me), "this turn only");
            // Overloaded.
            ruling!(
                "Teleportal",
                "the set of creatures that can’t be blocked is constantly updated"
            );
            *t = TestGame::new(2);
            let b = board(t);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            assert!(
                t.cast(P0, c).method(OVERLOAD).try_go().is_err(),
                "four lands don't pay {{3}}{{U}}{{R}}"
            );
            t.battlefield(P0, "Wastes");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            t.cast(P0, c).method(OVERLOAD).go();
            assert!(target_choices(t, P0).is_empty(), "no targets");
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            assert_eq!(pt(t, b.me), (3, 2));
            assert_eq!(pt(t, b.other), (4, 3));
            assert_eq!(pt(t, b.theirs), (2, 2), "you control");
            crewed_later(t, copter);
            let later = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, later), (2, 2), "not there as it resolved");
            declared(t, &[b.me, b.other, later]);
            for a in [b.me, b.other, later] {
                assert!(!t.g.can_block(b.theirs, a), "can't be blocked");
            }
            after_turn(t);
            assert_eq!(pt(t, b.other), (3, 3));
        }),
        // "Target creature you don't control gets -4/-0 until end of turn. Overload {2}{U}"
        ("Downsize", |t, n| {
            let b = board(t);
            let w = t.battlefield(P1, "Craw Wurm");
            let hex = t.battlefield(P1, "Plated Crusher");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w)]);
            offers(
                t,
                &[obj(w), obj(b.theirs)],
                &[obj(b.me), obj(b.other), obj(ring), obj(hex)],
            );
            assert_eq!(pt(t, w), (2, 4));
            others_unchanged(t, &b);
            after_turn(t);
            assert_eq!(pt(t, w), (6, 4));
            // Overloaded.
            ruling!(
                "Downsize",
                "it may affect permanents with hexproof or with protection from the appropriate color"
            );
            *t = TestGame::new(3);
            let b = board(t);
            let w = t.battlefield(P2, "Craw Wurm");
            let hex = t.battlefield(P1, "Plated Crusher");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            assert!(
                t.cast(P0, c).method(OVERLOAD).try_go().is_err(),
                "two lands don't pay {{2}}{{U}}"
            );
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).method(OVERLOAD).go();
            assert!(target_choices(t, P0).is_empty(), "no targets");
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            crewed_later(t, copter);
            assert_eq!(pt(t, hex), (3, 6), "hexproof doesn't matter");
            assert_eq!(pt(t, w), (2, 4), "each opponent's");
            assert_eq!(pt(t, b.theirs), (-2, 2));
            assert_eq!(pt(t, b.me), (2, 2), "you don't control");
            assert_eq!(pt(t, b.other), (3, 3));
            let later = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(pt(t, later), (2, 2), "not there as it resolved");
            after_turn(t);
            assert_eq!(pt(t, hex), (7, 6));
            assert_eq!(pt(t, w), (6, 4));
        }),
    ]);
}

#[test]
fn pumps_with_other_instructions() {
    cr!("608.2c", "611.2a", "514.2", "613.4c", "701.14a", "701.16a", "701.26b");
    cases(&[
        // "Target creature you control gets +0/+10 until end of turn. Then it fights up to
        // one target creature an opponent controls."
        ("Chelonian Tackle", |t, n| {
            let b = board(t);
            let w = t.battlefield(P1, "Craw Wurm");
            let p1_relic = t.battlefield(P1, "Darksteel Relic");
            cast_resolve(t, P0, n, &[obj(b.me), obj(w)]);
            let s = slots(t, 2);
            slot_is(
                &s[0],
                &[obj(b.me), obj(b.other)],
                &[obj(b.theirs), obj(b.relic)],
            );
            slot_is(
                &s[1],
                &[obj(b.theirs), obj(w)],
                &[obj(b.me), obj(b.other), obj(p1_relic)],
            );
            assert_eq!(bounds(t), (0, 1), "up to one");
            assert_eq!(pt(t, b.me), (2, 12));
            assert_eq!(damage(t, b.me), 6, "survives thanks to +0/+10");
            assert_eq!(damage(t, w), 2);
            others_unchanged(t, &b);
            assert_eq!(damage(t, b.other), 0);
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            // No fight.
            cast_after(t);
            cast_slots(t, n, &[&[obj(b.me)], &[]]);
            assert_eq!(pt(t, b.me), (2, 12));
            for c in [b.me, b.theirs, w] {
                assert_eq!(damage(t, c), 0, "no second target: no fight");
            }
        }),
        // "Target player investigates. Target creature gets +1/+0 and gains flying until end
        // of turn. Untap it."
        ("Panther Pounce", |t, n| {
            let b = board(t);
            tap(t, b.me);
            tap(t, b.other);
            cast_resolve(t, P0, n, &[pl(P1), obj(b.me)]);
            let s = slots(t, 2);
            slot_is(&s[0], &[pl(P0), pl(P1)], &[obj(b.me)]);
            slot_is(&s[1], &[obj(b.me), obj(b.theirs)], &[obj(b.relic), pl(P1)]);
            assert_eq!(pt(t, b.me), (3, 2));
            works(t, b.me, &[K::Flying]);
            assert!(!kw(t, b.other, K::Flying));
            others_unchanged(t, &b);
            assert!(!tapped(t, b.me), "untap it");
            assert!(tapped(t, b.other), "not another creature");
            assert!(all_tokens(t, P0).is_empty(), "the target player's Clue");
            let clue = assert_tokens(t, P1, 1, "Clue", None, &[], CardType::Artifact)[0];
            // "{2}, Sacrifice this token: Draw a card."
            t.lands(P1, "Wastes", 1);
            assert!(act(t, P1, clue, "draw", &[]).is_err(), "{{2}}");
            t.lands(P1, "Wastes", 1);
            act(t, P1, clue, "draw", &[]).expect("the Clue's ability");
            assert!(!t.on_battlefield(clue), "sacrificed");
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 1));
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::Flying));
        }),
        // "Untap all creatures you control. Samurai creatures you control get +1/+1 until end
        // of turn."
        ("Call to Glory", |t, n| {
            let b = board(t);
            let s = t.battlefield(P0, "Devoted Retainer");
            let up = t.battlefield(P0, "Devoted Retainer");
            let theirs = t.battlefield(P1, "Devoted Retainer");
            for c in [b.me, b.theirs, b.relic, s, theirs] {
                tap(t, c);
            }
            cast_resolve(t, P0, n, &[]);
            assert!(!tapped(t, b.me) && !tapped(t, s), "creatures you control");
            assert!(tapped(t, b.theirs) && tapped(t, theirs), "an opponent's");
            assert!(tapped(t, b.relic), "not a creature");
            assert_eq!(pt(t, s), (2, 2));
            assert_eq!(pt(t, up), (2, 2), "tapped or not");
            assert_eq!(pt(t, b.me), (2, 2), "not a Samurai");
            assert_eq!(pt(t, theirs), (1, 1), "an opponent's Samurai");
            others_unchanged(t, &b);
            let later = t.battlefield(P0, "Devoted Retainer");
            assert_eq!(pt(t, later), (1, 1), "not there as it resolved");
            after_turn(t);
            assert_eq!(pt(t, s), (1, 1));
        }),
        // "Untap target creature you control. It gets +2/+2 until end of turn. If it's a
        // Dwarf, you may attach an Equipment you control to it."
        ("Vow to Erebor", |t, n| {
            for attach in [true, false] {
                *t = TestGame::new(2);
                let b = board(t);
                let d = t.battlefield(P0, "Dwarven Trader");
                let axe = on(t, "Bonesplitter", b.other);
                let sword = t.battlefield(P0, "Leonin Scimitar");
                let theirs = t.battlefield(P1, "Bonesplitter");
                tap(t, d);
                tap(t, b.me);
                t.answer_yes(P0, attach);
                t.answer_choose(P0, &[obj(axe)]);
                cast_resolve(t, P0, n, &[obj(d)]);
                offers(
                    t,
                    &[obj(d), obj(b.me), obj(b.other)],
                    &[obj(b.theirs), obj(b.relic)],
                );
                assert!(!tapped(t, d) && tapped(t, b.me), "untap it");
                assert_eq!(yes_no_count(t), 1, "you may");
                if attach {
                    assert_eq!(last_offered(t), vec![obj(axe), obj(sword)]);
                    assert_eq!(t.obj_now(axe).attached_to, Some(obj(d)));
                    assert_eq!(pt(t, d), (5, 3), "+2/+2 and Bonesplitter's +2/+0");
                    assert_eq!(pt(t, b.other), (3, 3), "Bonesplitter moved");
                } else {
                    assert_eq!(t.obj_now(axe).attached_to, Some(obj(b.other)));
                    assert_eq!(pt(t, d), (3, 3));
                }
                assert_eq!(t.obj_now(theirs).attached_to, None);
                assert_eq!(pt(t, b.me), (2, 2));
                after_turn(t);
                assert_eq!(pt(t, d), if attach { (3, 1) } else { (1, 1) });
            }
            // Not a Dwarf.
            *t = TestGame::new(2);
            let b = board(t);
            let axe = t.battlefield(P0, "Bonesplitter");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(axe)]);
            cast_resolve(t, P0, n, &[obj(b.me)]);
            assert_eq!(pt(t, b.me), (4, 4));
            assert_eq!(yes_no_count(t), 0, "not a Dwarf");
            assert_eq!(t.obj_now(axe).attached_to, None);
        }),
        // "Untap target nonattacking creature. It gets +1/+3 until end of turn."
        ("Alarum", |t, n| {
            let b = board(t);
            let a = t.battlefield(P0, "Hill Giant");
            tap(t, b.other);
            tap(t, b.theirs);
            declared(t, &[a]);
            cast_resolve(t, P0, n, &[obj(b.other)]);
            offers(
                t,
                &[obj(b.other), obj(b.me), obj(b.theirs)],
                &[obj(a), obj(b.relic)],
            );
            assert!(!tapped(t, b.other), "untapped");
            assert!(
                tapped(t, b.theirs) && tapped(t, a),
                "the others stay tapped"
            );
            assert_eq!(pt(t, b.other), (4, 6));
            assert_eq!(pt(t, a), (3, 3));
            assert_eq!(pt(t, b.theirs), (2, 2));
            after_turn(t);
            assert_eq!(pt(t, b.other), (3, 3));
        }),
        // "Target opponent loses 1 life and you gain 1 life. / Up to one target creature gets
        // +1/+1 until end of turn. / Up to one target creature gets -1/-1 until end of turn."
        ("Dissection Practice", |t, n| {
            let b = board(t);
            cast_resolve(t, P0, n, &[pl(P1), obj(b.me), obj(b.other)]);
            let s = slots(t, 3);
            slot_is(&s[0], &[pl(P1)], &[pl(P0)]);
            for i in [1, 2] {
                slot_is(
                    &s[i],
                    &[obj(b.me), obj(b.other), obj(b.theirs)],
                    &[obj(b.relic), pl(P1)],
                );
            }
            assert_eq!(bounds(t), (0, 1), "up to one");
            assert_eq!((t.life(P0), t.life(P1)), (21, 19));
            assert_eq!(pt(t, b.me), (3, 3));
            assert_eq!(pt(t, b.other), (2, 2));
            assert_eq!(pt(t, b.theirs), (2, 2));
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert_eq!(pt(t, b.other), (3, 3));
            // Only the first creature, then only the second.
            cast_after(t);
            cast_slots(t, n, &[&[pl(P1)], &[obj(b.me)], &[]]);
            assert_eq!(pt(t, b.me), (3, 3));
            assert_eq!(pt(t, b.other), (3, 3), "no creature gets -1/-1");
            assert_eq!(pt(t, b.theirs), (2, 2));
            cast_slots(t, n, &[&[pl(P1)], &[], &[obj(b.theirs)]]);
            assert_eq!(pt(t, b.theirs), (1, 1));
            assert_eq!(pt(t, b.me), (3, 3));
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
        }),
    ]);
}

/// Moves to P0's next precombat main phase.
fn cast_after(t: &mut TestGame) {
    t.advance_to(P0, Step::PrecombatMain);
    t.g.recompute();
}

/// The yes/no questions P0 was asked.
fn yes_no_count(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count()
}

#[test]
fn group_and_up_to_two_pumps() {
    cr!("611.2c", "514.2", "613.4c", "115.6", "702.73a", "702.10b", "702.15b", "205.1b");
    cases(&[
        // "Until end of turn, creatures you control get +2/+0 and gain all creature types."
        ("Volatile Claws", |t, n| {
            let b = board(t);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(pt(t, b.me), (4, 2));
            assert_eq!(pt(t, b.other), (5, 3));
            crewed_later(t, copter);
            assert!(every_creature_type(t, b.me) && every_creature_type(t, b.other));
            assert!(t.obj_now(b.me).chars.has_subtype("Bear"));
            assert_eq!(pt(t, b.theirs), (2, 2), "you control");
            assert!(no_other_creature_type(t, b.theirs));
            assert!(no_other_creature_type(t, b.relic), "not a creature");
            let later = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, later), (2, 2), "not there as it resolved");
            assert!(no_other_creature_type(t, later));
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(no_other_creature_type(t, b.me));
            assert!(t.obj_now(b.me).chars.has_subtype("Bear"));
        }),
        // "Until end of turn, creatures you control get +1/+1 and gain trample and infect."
        ("Triumph of the Hordes", |t, n| {
            cr!("702.90b", "702.90c", "702.90f", "702.19b");
            ruling!(
                "Triumph of the Hordes",
                "Multiple instances of infect are redundant."
            );
            let b = board(t);
            let snake = t.battlefield(P0, "Blight Mamba");
            let wall = t.battlefield(P1, "Wall of Stone");
            cast_resolve(t, P0, n, &[]);
            for (c, want) in [(b.me, (3, 3)), (b.other, (4, 4)), (snake, (2, 2))] {
                assert_eq!(pt(t, c), want);
                assert!(kw(t, c, K::Trample) && kw(t, c, K::Infect));
            }
            assert_eq!(pt(t, b.theirs), (2, 2), "you control");
            for c in [b.theirs, b.relic] {
                assert!(!kw(t, c, K::Trample) && !kw(t, c, K::Infect));
            }
            let later = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, later), (2, 2), "not there as it resolved");
            assert!(!kw(t, later, K::Infect));
            // The 3/3 tramples over the Bears for 1, the Giant hits the Wall, the Snake (with
            // infect twice) is unblocked: 3 poison counters.
            t.answer(
                P0,
                DecisionKind::Damage,
                mtg_engine::decision::Answer::Numbers(vec![2, 1]),
            );
            t.attack(
                &[(b.me, pl(P1)), (b.other, pl(P1)), (snake, pl(P1))],
                &[(b.theirs, b.me), (wall, b.other)],
            );
            assert_eq!(t.life(P1), 20, "no life lost");
            let poison = t.g.player(P1).counters.get("poison").copied();
            assert_eq!(poison, Some(3));
            assert_eq!(t.counters(wall, "-1/-1"), 4);
            assert_eq!(pt(t, wall), (-4, 4));
            assert_eq!(damage(t, wall), 0);
            after_turn(t);
            assert_eq!(pt(t, b.other), (3, 3));
            assert!(!kw(t, b.other, K::Trample) && !kw(t, b.other, K::Infect));
            assert!(kw(t, snake, K::Infect), "its own");
        }),
        // "Until end of turn, target artifact or creature becomes an artifact creature with
        // base power and toughness 4/4 and gains flying. / Draw a card."
        ("I Am Iron Man", |t, n| {
            let b = board(t);
            let land = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Telepathy");
            t.g.add_counters(obj(b.theirs), "+1/+1", 1, None);
            cast_resolve(t, P0, n, &[obj(b.relic)]);
            offers(
                t,
                &[obj(b.relic), obj(b.me), obj(b.theirs)],
                &[obj(land), obj(e)],
            );
            assert!(is_a(t, b.relic, CardType::Creature) && is_a(t, b.relic, CardType::Artifact));
            assert_eq!(pt(t, b.relic), (4, 4));
            works(t, b.relic, &[K::Flying]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0), "draw a card");
            cast_resolve(t, P0, n, &[obj(b.theirs)]);
            assert!(is_a(t, b.theirs, CardType::Creature) && is_a(t, b.theirs, CardType::Artifact));
            assert_eq!(pt(t, b.theirs), (5, 5), "4/4 and a +1/+1 counter");
            assert!(kw(t, b.theirs, K::Flying));
            assert!(
                t.obj_now(b.theirs).chars.has_subtype("Bear"),
                "keeps its types"
            );
            assert!(t.obj_now(b.theirs).chars.colors.contains(Color::Green));
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!is_a(t, b.me, CardType::Artifact) && !kw(t, b.me, K::Flying));
            after_turn(t);
            assert!(!is_a(t, b.relic, CardType::Creature) && !kw(t, b.relic, K::Flying));
            assert!(is_a(t, b.relic, CardType::Artifact));
            assert!(!is_a(t, b.theirs, CardType::Artifact) && !kw(t, b.theirs, K::Flying));
            assert_eq!(pt(t, b.theirs), (3, 3));
        }),
        // "Up to two target creatures each get +2/+0 and gain all creature types until end of
        // turn."
        ("Blades of Velis Vel", |t, n| {
            let b = board(t);
            cast_slots(t, n, &[&[obj(b.me), obj(b.theirs)]]);
            offered_any_creature(t, &b);
            assert_eq!(bounds(t), (0, 2), "up to two");
            for c in [b.me, b.theirs] {
                assert_eq!(pt(t, c), (4, 2));
                assert!(every_creature_type(t, c) && t.obj_now(c).chars.has_subtype("Bear"));
            }
            assert_eq!(pt(t, b.other), (3, 3), "not a target");
            assert!(no_other_creature_type(t, b.other));
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(no_other_creature_type(t, b.me));
            cast_slots(t, n, &[&[obj(b.other)]]);
            assert_eq!(pt(t, b.other), (5, 3), "only one target");
            assert_eq!(pt(t, b.me), (2, 2));
            assert_eq!(pt(t, b.theirs), (2, 2));
            t.advance_to(P0, Step::Upkeep);
            cast_slots(t, n, &[&[]]);
            others_unchanged(t, &b);
            assert_eq!(pt(t, b.me), (2, 2), "no target");
        }),
        // "Convoke. Up to two target creatures each get +2/+0 and gain haste until end of
        // turn."
        ("Burning Sun's Fury", |t, n| {
            let b = board(t);
            let sick = t.battlefield_sick(P0, "Craw Wurm");
            let sick2 = t.battlefield_sick(P0, "Craw Wurm");
            assert!(!t.g.can_attack(sick), "summoning sick");
            cast_slots(t, n, &[&[obj(sick), obj(b.theirs)]]);
            offered_any_creature(t, &b);
            assert_eq!(bounds(t), (0, 2), "up to two");
            assert_eq!(pt(t, sick), (8, 4));
            assert_eq!(pt(t, b.theirs), (4, 2));
            assert!(kw(t, sick, K::Haste) && kw(t, b.theirs, K::Haste));
            assert!(t.g.can_attack(sick), "haste");
            assert!(!t.g.can_attack(sick2), "not a target");
            assert_eq!(pt(t, sick2), (6, 4));
            assert_eq!(pt(t, b.me), (2, 2));
            after_turn(t);
            assert_eq!(pt(t, sick), (6, 4));
            assert!(!kw(t, sick, K::Haste) && !kw(t, b.theirs, K::Haste));
            cast_slots(t, n, &[&[obj(b.me)]]);
            assert_eq!(pt(t, b.me), (4, 2), "only one target");
            assert_eq!(pt(t, b.other), (3, 3));
            t.advance_to(P0, Step::Upkeep);
            cast_slots(t, n, &[&[]]);
            others_unchanged(t, &b);
            assert_eq!(pt(t, b.me), (2, 2), "no target");
        }),
        // "Up to two target creatures each get +1/+1 and gain lifelink until end of turn."
        ("Cutthroat Maneuver", |t, n| {
            let b = board(t);
            let c = t.battlefield(P0, "Craw Wurm");
            cast_slots(t, n, &[&[obj(b.me), obj(b.other)]]);
            offered_any_creature(t, &b);
            assert_eq!(bounds(t), (0, 2), "up to two");
            assert_eq!(pt(t, b.me), (3, 3));
            assert_eq!(pt(t, b.other), (4, 4));
            assert!(kw(t, b.me, K::Lifelink) && kw(t, b.other, K::Lifelink));
            assert_eq!(pt(t, c), (6, 4), "not a target");
            attack_p1(t, &[b.me, b.other, c]);
            assert_eq!(t.life(P1), 7);
            assert_eq!(t.life(P0), 27, "the two lifelinkers' damage only");
            after_turn(t);
            assert_eq!(pt(t, b.me), (2, 2));
            assert!(!kw(t, b.me, K::Lifelink) && !kw(t, b.other, K::Lifelink));
            cast_slots(t, n, &[&[obj(b.theirs)]]);
            assert_eq!(pt(t, b.theirs), (3, 3), "only one target");
            assert!(kw(t, b.theirs, K::Lifelink));
            assert_eq!(pt(t, b.other), (3, 3));
            t.advance_to(P0, Step::Upkeep);
            cast_slots(t, n, &[&[]]);
            others_unchanged(t, &b);
            assert_eq!(pt(t, b.me), (2, 2), "no target");
        }),
    ]);
}
