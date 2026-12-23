//! Helpers for the `vg4f_counters_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities about +1/+1 counters.

#![allow(dead_code)]

pub use super::vg4a_common::{
    face_down_then_up, last_modes, left_to, modes, modes_asked, offered_choice, special,
    target_bounds,
};
pub use super::vg4b_common::{crew, enter_together, exactly, wrath};
pub use super::vg4d_common::*;

pub const COMBAT: Step = Step::BeginningOfCombat;

/// The number of +1/+1 counters on `id`.
pub fn p1(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "+1/+1")
}

/// The +1/+1 counters on each of `ids`.
pub fn p1s(t: &TestGame, ids: &[ObjectId]) -> Vec<u32> {
    ids.iter().map(|i| p1(t, *i)).collect()
}

/// Puts `n` more +1/+1 counters on `id` (setup); what triggers resolves.
pub fn plus(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.add_counters(obj(id), "+1/+1", n, None);
    t.g.recompute();
    t.resolve_all();
}

/// The usual board: P0's Grizzly Bears, P1's Grizzly Bears and P0's Sol Ring.
pub fn board(t: &mut TestGame) -> (ObjectId, ObjectId, ObjectId) {
    (
        t.battlefield(P0, "Grizzly Bears"),
        t.battlefield(P1, "Grizzly Bears"),
        t.battlefield(P0, "Sol Ring"),
    )
}

/// `p` controls `id` from now on (setup); its owner doesn't change.
pub fn give(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    let o = &mut t.g.objects[id.0 as usize];
    o.controller = p;
    o.base_controller = p;
    t.g.recompute();
    assert_eq!(t.obj_now(id).controller, p);
}

/// Makes `id` its owner's commander (setup).
pub fn crown(t: &mut TestGame, id: ObjectId) {
    let o = &mut t.g.objects[id.0 as usize];
    o.is_commander = true;
    let (owner, name) = (o.owner, o.base.name.clone());
    t.g.players[owner.idx()].commander_names.push(name);
    t.g.recompute();
}

/// Checks that nothing triggers at the beginning of `step` of `p`'s turn.
pub fn quiet(t: &mut TestGame, p: PlayerId, step: Step) {
    trigger_at(t, p, step, 0);
}

/// Taps `id` (setup).
pub fn tap(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].tapped = true;
}

/// Untaps `id` (setup).
pub fn untap(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].tapped = false;
}

/// At the last block declaration, whether `blocker` could block `attacker`.
pub fn could_block(t: &TestGame, blocker: ObjectId, attacker: ObjectId) -> bool {
    let options = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::DeclareBlockers { options } => Some(options),
            _ => None,
        })
        .expect("a block declaration");
    options
        .iter()
        .any(|(b, a)| *b == blocker && a.contains(&attacker))
}

/// The number of times P0 was asked to choose among objects (not targets).
pub fn choices(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::ChooseEntities { .. }))
        .count()
}

/// Queues P0's division among the targets just chosen.
pub fn divide(t: &mut TestGame, n: &[i64]) {
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(n.to_vec()));
}

/// Queues `p`'s choice of the option `i` (from 0).
pub fn option(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// How many divisions P0 was asked for.
pub fn divisions(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::Divide { .. }))
        .count()
}

/// Has `id` die (destroyed) with what triggers left on the stack: how many abilities.
pub fn dies_to_stack(t: &mut TestGame, id: ObjectId) -> usize {
    let cur = t.g.current(id);
    t.g.destroy(cur, None);
    t.settle();
    t.stack_len()
}

/// Whether P1 could target `id` with a Lightning Bolt now.
pub fn boltable_by_p1(t: &mut TestGame, id: ObjectId) -> bool {
    let b = pay(t, P1, "Lightning Bolt");
    t.g.turn.priority = Some(P1);
    let n = target_choices(t, P1).len();
    t.cast(P1, b).target(P0).go();
    let c = target_choices(t, P1);
    assert_eq!(c.len(), n + 1);
    let top = *t.g.stack.last().expect("the Bolt");
    t.g.counter(top, None);
    c[n].contains(&obj(id))
}

/// Gives the Saga `id` `n` lore counters (setup): its earlier chapters don't trigger.
pub fn lore(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.objects[id.0 as usize].counters.insert("lore".into(), n);
    t.g.recompute();
}

/// The damage `src` dealt to `to` this turn.
pub fn dealt(t: &TestGame, src: ObjectId, to: Entity) -> u32 {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::Damage {
                source,
                target,
                amount,
                ..
            } if *source == src && *target == to => Some(*amount),
            _ => None,
        })
        .sum()
}

/// `p` casts `name` in their main phase (a jump), then it's P0's main phase again.
pub fn in_turn_of(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) {
    jump(t, p);
    cast_resolve(t, p, name, targets);
    jump(t, P0);
}

/// P0 rolls to visit their Attractions with the given result.
pub fn visit(t: &mut TestGame, result: u32) {
    t.g.dice.loaded.push_back(result);
    mtg_engine::variants::roll_to_visit(&mut t.g, P0);
    t.g.flush_events();
    t.resolve_all();
}

/// P0 unlocks the door `half` of their Room, paying with their lands.
pub fn unlock(t: &mut TestGame, room: ObjectId, half: usize) {
    let name = format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION);
    let obj = Some(room);
    special(t, SpecialAction::Other { name, obj });
    assert!(mtg_engine::rooms::unlocked(&t.g, room)[half]);
}

/// The (min, max) of each of P0's target choices.
pub fn bounds(t: &TestGame) -> Vec<(u32, u32)> {
    t.asked()
        .into_iter()
        .filter(|(p, _)| *p == P0)
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .collect()
}

/// Moves to `step` of `p`'s turn, where one ability triggers, and resolves it.
pub fn one_at(t: &mut TestGame, p: PlayerId, step: Step) {
    trigger_at(t, p, step, 1);
    t.resolve_all();
}

/// Another creature enters under P0's control: nothing triggers.
pub fn other_enters(t: &mut TestGame) {
    t.enter(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(t.stack_len(), 0, "another creature entered");
}

/// Whether `id` is on the battlefield as a permanent enters unless an effect says otherwise:
/// face up, untapped and not attacking.
pub fn plain(t: &TestGame, id: ObjectId) -> bool {
    let o = t.obj_now(id);
    let id = t.g.current(id);
    t.on_battlefield(id) && !o.face_down && !o.tapped && !t.g.is_attacking(id)
}

/// The (min, max) of the last choice among objects (not targets).
pub fn choice_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("a choice")
}

/// Whether nobody but P0 has scryed or surveilled.
pub fn only_p0_looks(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .all(|(p, d)| *p == P0 || !matches!(d, Decision::Scry { .. } | Decision::Surveil { .. }))
}
