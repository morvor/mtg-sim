//! Helpers for the `vg4k_keywords_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities that grant keywords (or change control, or base power and
//! toughness), second half. Most cases count the abilities that trigger for an event exactly
//! (a near miss: none), check exactly which targets were offered, look at the power,
//! toughness and combat keywords of what is affected and of what isn't, show in play what
//! the granted keyword does, and run the effect to its end.

#![allow(dead_code)]

pub use super::vg4a_common::{castable, use_predefined};
pub use super::vg4i_common::{are, blocks_n, board, is, my_next, over, Board};
pub use super::vg4j_common::*;

/// The options of the last "choose an option" decision, in lower case.
pub fn options(t: &TestGame) -> Vec<String> {
    last_options(t).iter().map(|s| s.to_lowercase()).collect()
}

/// P0's attackers having been declared (and nothing on the stack): whether P1's `b` could
/// block `a` alone, and whether `b` and `c` together could.
pub fn one_or_two(t: &mut TestGame, a: ObjectId, b: ObjectId, c: ObjectId) -> (bool, bool) {
    (legal_block(t, &[(b, a)]), legal_block(t, &[(b, a), (c, a)]))
}

/// `a` has menace in play: `b` or `c` alone can't block it, both together can.
#[track_caller]
pub fn menacing(t: &mut TestGame, a: ObjectId, b: ObjectId, c: ObjectId) {
    assert_eq!(one_or_two(t, a, b, c), (false, true), "menace");
    assert!(!legal_block(t, &[(c, a)]), "menace");
}

/// P1's `ground` can't block P0's attacking `a`, but P1's `flyer` can: flying.
#[track_caller]
pub fn airborne(t: &mut TestGame, a: ObjectId, ground: ObjectId, flyer: ObjectId) {
    assert!(!legal_block(t, &[(ground, a)]), "flying");
    assert!(legal_block(t, &[(flyer, a)]), "a flyer can block it");
}

/// The cards `names` enter from P0's graveyard at the same time (Eerie Ultimatum: "Return
/// any number of permanent cards with different names from your graveyard to the
/// battlefield"); exactly `n` abilities trigger and resolve. Returns the permanents.
#[track_caller]
pub fn together(t: &mut TestGame, names: &[&str], n: usize) -> Vec<ObjectId> {
    let cs: Vec<ObjectId> = names.iter().map(|c| t.graveyard(P0, c)).collect();
    let es: Vec<Entity> = cs.iter().map(|c| obj(*c)).collect();
    t.answer_choose(P0, &es);
    cast_n(t, P0, "Eerie Ultimatum", &[], 0);
    t.resolve();
    assert_eq!(t.stack_len(), n, "abilities triggered: {names:?} entered");
    t.resolve_all();
    let v: Vec<ObjectId> = cs.iter().map(|c| t.g.current(*c)).collect();
    assert!(v.iter().all(|c| t.on_battlefield(*c)), "{names:?} entered");
    v
}

/// Runs the rest of the current combat, whose blocks `b` are declared, from the declare
/// attackers step with nothing on the stack; no ability triggers for the blocks. Stops when
/// all combat damage has been dealt and combat ends.
#[track_caller]
pub fn fight(t: &mut TestGame, b: &[(ObjectId, ObjectId)]) {
    if !b.is_empty() {
        block_n(t, b, 0);
    }
    end_combat(t);
}

/// Everything on the stack resolves but for the bottom `n` objects.
pub fn down_to(t: &mut TestGame, n: usize) {
    t.settle();
    while t.stack_len() > n {
        t.resolve();
    }
}

/// Queues P0's answer to "you may pay ...".
pub fn may(t: &mut TestGame, yes: bool) {
    t.answer_yes(P0, yes);
}

/// The types that make `id` what it is, sorted: card types and subtypes.
pub fn has_types(t: &TestGame, id: ObjectId, types: &[CardType], subs: &[&str]) -> bool {
    let c = &t.obj_now(id).chars;
    types.iter().all(|x| c.is(*x))
        && c.subtypes.len() == subs.len()
        && subs.iter().all(|s| c.has_subtype(s))
}

/// Whether `p` could choose `id` as the target of a new `spell` ("target creature ..." or
/// "any target") now; `other` is a legal target, and the spell then leaves the stack.
pub fn aimable(
    t: &mut TestGame,
    p: PlayerId,
    spell: &str,
    id: ObjectId,
    other: impl Into<Entity>,
) -> bool {
    let s = pay(t, p, spell);
    let n = target_choices(t, p).len();
    t.cast(p, s).target(other).go();
    let c = target_choices(t, p);
    assert_eq!(c.len(), n + 1);
    let top = *t.g.stack.last().expect("the spell");
    t.g.counter(top, None);
    t.g.turn.priority = Some(t.g.turn.active);
    c[n].contains(&obj(id))
}

/// The near misses of "Whenever you cast a Spirit or Arcane spell": P0's non-Spirit
/// creature spell and non-Arcane sorcery, an opponent's Arcane and Spirit spells, and a
/// Spirit that enters without having been cast.
pub fn no_spiritcraft(t: &mut TestGame) {
    casts(t, P0, "Memnite", &[], 0);
    casts(t, P0, "Divination", &[], 0);
    p1_casts(t, "Reach Through Mists", &[], 0);
    p1_casts(t, "Wandering Ones", &[], 0);
    enters(t, P0, "Wandering Ones", 0);
}

/// The near misses of "Whenever you cast a noncreature spell": P0's creature spells (one
/// of them an artifact too) and an opponent's noncreature spell.
pub fn no_noncreature(t: &mut TestGame) {
    casts(t, P0, "Memnite", &[], 0);
    casts(t, P0, "Savannah Lions", &[], 0);
    p1_casts(t, "Divination", &[], 0);
}

/// The near misses of "Whenever you cast or copy an instant or sorcery spell": P0's
/// creature and artifact spells and an opponent's sorcery.
pub fn no_magecraft(t: &mut TestGame) {
    casts(t, P0, "Memnite", &[], 0);
    casts(t, P0, "Sol Ring", &[], 0);
    p1_casts(t, "Divination", &[], 0);
}

/// Whether 1 damage from a red source (a Hill Giant of P1's) to `to` is prevented.
pub fn undamaged_by_red(t: &mut TestGame, to: ObjectId) -> bool {
    let src = t.battlefield(P1, "Hill Giant");
    let before = damage(t, to);
    t.g.deal_damage(src, obj(to), 1, false);
    t.g.recompute();
    let r = damage(t, to) == before;
    vanish(t, src);
    r
}

/// In P0's declare attackers step, nothing on the stack: P1's `b` blocks `a`, and P0 would
/// assign it `lethal` damage and the rest to P1. Combat ends. The damage P1 was dealt.
pub fn trampled(t: &mut TestGame, a: ObjectId, b: ObjectId, lethal: i64) -> i32 {
    let life = t.life(P1);
    let rest = t.pt(a).0 as i64 - lethal;
    let n = Answer::Numbers(vec![lethal, rest]);
    t.answer(P0, DecisionKind::Damage, n);
    fight(t, &[(b, a)]);
    t.clear_answers();
    life - t.life(P1)
}

/// Whether each of `ids` has the keyword `k`.
pub fn have<const N: usize>(t: &TestGame, k: K, ids: [ObjectId; N]) -> [bool; N] {
    ids.map(|i| kw(t, i, k))
}

/// The coins flipped this turn: who flipped each.
pub fn coin_flippers(t: &TestGame) -> Vec<PlayerId> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::CoinFlipped { player, .. } => Some(*player),
            _ => None,
        })
        .collect()
}
