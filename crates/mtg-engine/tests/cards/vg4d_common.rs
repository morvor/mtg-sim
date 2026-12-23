//! Helpers for the `vg4d_damage_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities about damage (dealing it, preventing it, or triggering on it).

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::structure_activated_6::entity_choices;
pub use super::vg3_common::*;
pub use mtg_engine::decision::{Action, Answer, Decision, SpecialAction};
pub use mtg_engine::events::{Event, MoveCause};
pub use mtg_engine::keywords::KeywordKind as K;
pub use mtg_engine::mana::ManaType;
pub use mtg_engine::object::{CastMethod, FaceState, Zone};
pub use mtg_engine::testing::*;
pub use mtg_engine::turn::Step;
pub use mtg_engine::types::{CardType, Color};
pub use mtg_engine::*;

pub fn kw(t: &TestGame, id: ObjectId, k: K) -> bool {
    t.obj_now(id).has_keyword(k)
}

pub fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

/// Every player's life total, in turn order.
pub fn lives(t: &TestGame) -> Vec<i32> {
    t.g.players.iter().map(|p| p.life).collect()
}

/// Sets `p`'s life total (setup).
pub fn set_life(t: &mut TestGame, p: PlayerId, n: i32) {
    t.g.players[p.idx()].life = n;
}

/// Asserts that P0's last target choice was of exactly one target, and offered all of `yes`
/// and none of `no`.
pub fn offers(t: &TestGame, yes: &[Entity], no: &[Entity]) {
    offers_n(t, (1, 1), yes, no);
}

/// `offers` for a choice of `n.0` to `n.1` targets ("up to").
pub fn offers_n(t: &TestGame, n: (u32, u32), yes: &[Entity], no: &[Entity]) {
    let c = target_choices(t, P0).pop().expect("a target choice");
    among(t, &c, yes, no);
    assert_eq!(bounds(t).last(), Some(&n), "how many targets");
}

/// The (min, max) of each target choice so far.
pub fn bounds(t: &TestGame) -> Vec<(u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .collect()
}

/// Another creature of P0's enters: nothing triggers ("when this enters"). It's exiled.
pub fn another_enters(t: &mut TestGame) {
    let c = t.enter(P0, "Memnite");
    t.settle();
    assert_eq!(t.stack_len(), 0, "another creature entered");
    t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
}

/// Another creature of P0's dies: nothing triggers ("when this leaves" or "dies").
pub fn another_dies(t: &mut TestGame) {
    let c = t.battlefield(P0, "Memnite");
    t.g.destroy(c, None);
    t.settle();
    assert!(!t.on_battlefield(c));
    assert_eq!(t.stack_len(), 0, "another creature died");
}

/// Asserts that `c` holds all of `yes` and none of `no`.
pub fn among(t: &TestGame, c: &[Entity], yes: &[Entity], no: &[Entity]) {
    let name = |e: &Entity| match e {
        Entity::Object(o) => t.obj_now(*o).chars.name.to_string(),
        e => format!("{e:?}"),
    };
    for y in yes {
        assert!(c.contains(y), "{} is offered", name(y));
    }
    for n in no {
        assert!(!c.contains(n), "{} isn't offered", name(n));
    }
}

/// How many times P0 has chosen targets.
pub fn aimed(t: &TestGame) -> usize {
    target_choices(t, P0).len()
}

/// How many yes/no questions `p` was asked.
pub fn asked_yes(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Moves to `step` of `p`'s turn and resolves what triggers there.
pub fn at(t: &mut TestGame, p: PlayerId, step: Step) {
    t.advance_to(p, step);
    t.resolve_all();
}

/// Moves to `step` of `p`'s turn and puts what triggers there on the stack (`n` abilities)
/// without resolving it.
pub fn trigger_at(t: &mut TestGame, p: PlayerId, step: Step, n: usize) {
    t.advance_to(p, step);
    t.settle();
    assert_eq!(t.stack_len(), n, "abilities triggered in {p:?}'s {step:?}");
}

/// It becomes `p`'s first main phase now (a jump: "this turn" isn't over).
pub fn jump(t: &mut TestGame, p: PlayerId) {
    t.set_step(p, Step::PrecombatMain);
}

/// It becomes the first main phase of `p`'s next turn (each player just passes).
pub fn next_main(t: &mut TestGame, p: PlayerId) {
    let n = t.g.players.len() as u8;
    let after = PlayerId((t.g.turn.active.0 + 1) % n);
    at(t, after, Step::Upkeep);
    at(t, p, Step::PrecombatMain);
}

/// `p` casts Lightning Bolt at `to`; everything resolves.
pub fn bolt(t: &mut TestGame, p: PlayerId, to: Entity) {
    cast_resolve(t, p, "Lightning Bolt", &[to]);
}

/// A source `src` deals `n` noncombat damage to `to`; what triggers resolves.
pub fn hits(t: &mut TestGame, src: ObjectId, to: Entity, n: u32) {
    t.g.deal_damage(src, to, n, false);
    t.resolve_all();
}

/// Combat damage that `src` deals to its controller, P0 (redirected, say): "a player" is you
/// too. What triggers resolves.
pub fn combat_hits_you(t: &mut TestGame, src: ObjectId, n: u32) {
    t.g.deal_damage(src, pl(P0), n, true);
    t.resolve_all();
}

/// The active player attacks as told; combat ends, everything resolved. A block that is
/// asked for must happen.
pub fn combat(t: &mut TestGame, attackers: &[(ObjectId, Entity)], blocks: &[(ObjectId, ObjectId)]) {
    let ap = t.g.turn.active;
    let decl: Vec<_> = attackers.to_vec();
    declare(t, &decl);
    let mut dps: Vec<PlayerId> = blocks.iter().map(|b| t.obj_now(b.0).controller).collect();
    dps.dedup();
    for dp in dps {
        let v: Vec<_> = blocks
            .iter()
            .copied()
            .filter(|b| t.obj_now(b.0).controller == dp)
            .collect();
        block(t, dp, &v);
    }
    if !t.g.turn.step.is_combat() {
        t.advance_to(ap, Step::BeginningOfCombat);
    }
    t.advance_to(ap, Step::DeclareAttackers);
    for (a, _) in attackers {
        assert!(t.g.is_attacking(*a), "{} attacks", t.obj_now(*a).chars.name);
    }
    if !blocks.is_empty() {
        t.advance_to(ap, Step::DeclareBlockers);
        for (b, _) in blocks {
            assert!(t.g.is_blocking(*b), "{} blocks", t.obj_now(*b).chars.name);
        }
    }
    t.advance_to(ap, Step::EndOfCombat);
    t.resolve_all();
}

/// Each of `attackers` attacks player `p` unblocked.
pub fn swing(t: &mut TestGame, p: PlayerId, attackers: &[ObjectId]) {
    let v: Vec<_> = attackers.iter().map(|a| (*a, pl(p))).collect();
    combat(t, &v, &[]);
}

/// In a new turn of P0's, each of `attackers` attacks `p` unblocked.
pub fn swing_next_turn(t: &mut TestGame, p: PlayerId, attackers: &[ObjectId]) {
    next_main(t, P0);
    swing(t, p, attackers);
}

/// Moves `id` to `z` (an effect); what triggers resolves.
pub fn moves(t: &mut TestGame, id: ObjectId, z: Zone) {
    let cur = t.g.current(id);
    t.g.move_object(cur, z, MoveCause::Effect, None);
    t.resolve_all();
}

/// Attaches the Equipment or Aura `e` to `to` (setup).
pub fn attach(t: &mut TestGame, e: ObjectId, to: ObjectId) {
    assert!(t.g.attach(e, obj(to)));
    t.g.recompute();
}

/// Puts the double-faced card `name` onto the battlefield with its back face up (setup).
pub fn back_face(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.face = FaceState::Back;
    let back = o.card.clone().expect("a card");
    o.base = back.characteristics(FaceState::Back);
    t.g.recompute();
    id
}

/// P0 cycles a new `name` in hand, paying with one of each of `lands`; the card is put into
/// the graveyard. What triggered is on the stack above the cycling ability.
pub fn cycle(t: &mut TestGame, name: &str, lands: &[&str]) -> ObjectId {
    let ls: Vec<ObjectId> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
    let c = t.hand(P0, name);
    act(t, P0, c, "cycling", &[]).expect("cycling");
    t.settle();
    assert!(ls.iter().all(|l| tapped(t, *l)), "the cost was paid");
    assert!(t.in_graveyard(P0, name));
    c
}

/// P0 discards a new `name` (not to cycle it); nothing triggers.
pub fn discards_plainly(t: &mut TestGame, name: &str) {
    let c = t.hand(P0, name);
    t.g.discard(P0, c, None);
    t.settle();
    assert_eq!(t.stack_len(), 0, "discarded, not cycled");
}

/// Creates tokens under `p`'s control by casting `name`.
pub fn makes_tokens(t: &mut TestGame, p: PlayerId, name: &str) -> Vec<ObjectId> {
    cast_resolve(t, p, name, &[]);
    all_tokens(t, p)
}

/// P0 casts `name` with X = `x` (paid with `x` extra Wastes) and it resolves with its
/// triggers.
pub fn cast_x(t: &mut TestGame, name: &str, x: i64) -> ObjectId {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    t.cast(P0, c).x(x).go();
    t.resolve_all();
    t.g.current(c)
}

/// `p`'s poison counters.
pub fn poison(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counters.get("poison").copied().unwrap_or(0)
}

/// `p` casts `name` at `target` with something on the stack, and only that spell resolves.
pub fn cast_resolve_top(t: &mut TestGame, p: PlayerId, name: &str, target: Entity) {
    let c = pay(t, p, name);
    let n = t.stack_len();
    t.cast(p, c).target(target).go();
    t.resolve();
    assert_eq!(t.stack_len(), n, "{name} resolved");
}

/// Whether the card that was `id` was revealed this turn.
pub fn revealed(t: &TestGame, id: ObjectId) -> bool {
    let name = t.obj_now(id).chars.name.clone();
    t.g.turn_events.iter().any(|e| {
        matches!(e, Event::Custom { name: n, obj: Some(o), .. }
            if n == mtg_engine::reveal::REVEALED && t.g.obj(*o).chars.name == name)
    })
}
