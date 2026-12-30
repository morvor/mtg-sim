//! Helpers for the `vg6b_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that put or remove counters other than +1/+1 counters, and that draw cards.

#![allow(dead_code)]

pub use super::vg4a_common::{fork, last_modes, modes, modes_asked};
pub use super::vg4b_common::{die_rolls, mutate, only, only_of, roll, saddle, treasures};
pub use super::vg4f_common::choices;
pub use super::vg6_common::*;

use mtg_engine::object::StackKind;

/// Each player's life total and number of cards in hand, library and graveyard.
pub fn have_now(t: &TestGame) -> Vec<[i32; 4]> {
    let zones = |p: &mtg_engine::game::Player| [p.hand.len(), p.library.len(), p.graveyard.len()];
    let one = |p: &mtg_engine::game::Player| {
        let [h, l, g] = zones(p).map(|n| n as i32);
        [p.life, h, l, g]
    };
    t.g.players.iter().map(one).collect()
}

/// How each player's life total, hand, library and graveyard have changed since `old`.
pub fn change(t: &TestGame, old: &[[i32; 4]]) -> Vec<[i32; 4]> {
    let now = have_now(t);
    let diff = |(a, b): (&[i32; 4], &[i32; 4])| [0, 1, 2, 3].map(|i| a[i] - b[i]);
    now.iter().zip(old).map(diff).collect()
}

/// The `kind` counters on each of `ids`.
pub fn cs<const N: usize>(t: &TestGame, kind: &str, ids: [ObjectId; N]) -> [u32; N] {
    ids.map(|i| t.counters(i, kind))
}

/// Puts `n` more `kind` counters on `id` (setup); what that triggers waits.
pub fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(obj(id), kind, n, None);
    t.g.recompute();
}

/// Gives player `p` `n` more `kind` counters (setup).
pub fn put_on_player(t: &mut TestGame, p: PlayerId, kind: &str, n: u32) {
    t.g.add_counters(pl(p), kind, n, None);
}

/// Asserts that no player was asked a yes/no question.
#[track_caller]
pub fn unasked(t: &TestGame) {
    assert_eq!(super::vg4b_common::yn(t), 0, "nobody is asked");
}

/// How many triggered abilities of `src` are on the stack.
pub fn on_stack_from(t: &TestGame, src: ObjectId) -> usize {
    let theirs = |id: &&ObjectId| {
        let info = t.g.obj(**id).stack.as_ref();
        matches!(info.map(|s| &s.kind), Some(StackKind::Triggered { source, .. }) if *source == src)
    };
    t.g.stack.iter().filter(theirs).count()
}

/// `p` discards `id`; exactly `n` abilities trigger and resolve.
pub fn discards_n(t: &mut TestGame, p: PlayerId, ids: &[ObjectId], n: usize) {
    let v: Vec<_> = ids.iter().map(|i| (p, *i)).collect();
    t.g.discard_together(&v, None);
    stacked(t, n, &format!("{p:?} discarded {}", ids.len()));
    t.resolve_all();
}

/// `step` of `p`'s turn begins; exactly one ability triggers and resolves.
#[track_caller]
pub fn one_at(t: &mut TestGame, p: PlayerId, step: Step) {
    trigger_at(t, p, step, 1);
    t.resolve_all();
}

/// Everything that is asked, for a failing case's message.
pub fn log(t: &TestGame) -> String {
    let asked = t.offered().into_iter();
    let choices = asked.filter(|(_, d)| !matches!(d, Decision::Priority { .. }));
    let v: Vec<String> = choices.map(|x| format!("{x:?}")).collect();
    v.join("\n")
}

/// The last "choose a number": who was asked, the least and the most.
pub fn number_asked(t: &TestGame) -> (PlayerId, i64, i64) {
    let asked = t.asked().into_iter().rev();
    let mut n = asked.filter_map(|(p, d)| match d {
        Decision::ChooseNumber { min, max, .. } => Some((p, min, max)),
        _ => None,
    });
    n.next().expect("no number was asked")
}

/// Combat ends, and it's the first main phase of the same turn again with `id` untapped: it
/// can attack once more this turn.
pub fn again(t: &mut TestGame, id: ObjectId) {
    end_combat(t);
    untap(t, id);
    let ap = t.g.turn.active;
    jump(t, ap);
}

/// It's P1's main phase (a jump) for what `f` does, then P0's again: "you" isn't the active
/// player.
pub fn their_turn(t: &mut TestGame, f: impl Fn(&mut TestGame)) {
    jump(t, P1);
    f(t);
    jump(t, P0);
}

/// `src` deals 1 combat damage to P0, its controller (redirected, say), in P1's turn: "a
/// player" is you too. Exactly `n` abilities trigger; they stay on the stack.
pub fn hits_you(t: &mut TestGame, src: ObjectId, n: usize) {
    jump(t, P1);
    t.g.deal_damage(src, pl(P0), 1, true);
    stacked(t, n, "combat damage was dealt to its controller");
}

/// The player who made the last choice (a yes/no question, or a choice among objects).
pub fn last_asked(t: &TestGame) -> PlayerId {
    let choice = |d: &Decision| {
        matches!(
            d,
            Decision::YesNo { .. }
                | Decision::ChooseEntities { .. }
                | Decision::ChooseOption { .. }
        )
    };
    let v = t.offered();
    v.iter().rev().find(|(_, d)| choice(d)).expect("a choice").0
}

/// Nothing changes for a player (`change`).
pub const NO: [i32; 4] = [0; 4];
/// A player draws a card, and nothing else (`change`).
pub const D1: [i32; 4] = [0, 1, -1, 0];
/// A player draws a card and loses 1 life (`change`).
pub const D1L1: [i32; 4] = [-1, 1, -1, 0];
/// A player discards a card and draws one (`change`).
pub const LOOT: [i32; 4] = [0, 0, -1, 1];

/// How `f` changes each player's life total, hand, library and graveyard.
pub fn doing<R>(t: &mut TestGame, f: impl FnOnce(&mut TestGame) -> R) -> Vec<[i32; 4]> {
    let old = have_now(t);
    f(t);
    change(t, &old)
}

/// `step` of `p`'s turn begins, the next one if it's that step now; exactly `n` abilities
/// trigger and stay on the stack.
#[track_caller]
pub fn trigger_at(t: &mut TestGame, p: PlayerId, step: Step, n: usize) {
    if (t.g.turn.active, t.g.turn.step) == (p, step) {
        t.resolve_all();
        let next = (p.0 + 1) % t.g.players.len() as u8;
        t.advance_to(PlayerId(next), Step::Upkeep);
    }
    t.advance_to(p, step);
    t.settle();
    assert_eq!(t.stack_len(), n, "abilities triggered in {p:?}'s {step:?}");
}

/// Nothing triggers as `step` of `p`'s turn begins.
#[track_caller]
pub fn quiet(t: &mut TestGame, p: PlayerId, step: Step) {
    trigger_at(t, p, step, 0);
}

/// What resolving everything on the stack changes.
pub fn outcome(t: &mut TestGame) -> Vec<[i32; 4]> {
    doing(t, |t| t.resolve_all())
}

/// Exactly `n` abilities trigger as `step` of `p`'s turn begins; what resolving them changes.
#[track_caller]
pub fn step_does(t: &mut TestGame, p: PlayerId, step: Step, n: usize) -> Vec<[i32; 4]> {
    trigger_at(t, p, step, n);
    outcome(t)
}

/// The Saga `id` gets its lore counter number `k`: exactly chapter `k` triggers (its targets
/// may be queued) and stays on the stack.
pub fn chapter(t: &mut TestGame, id: ObjectId, k: u32) {
    let c = &mut t.g.objects[id.0 as usize].counters;
    c.insert("lore".into(), k - 1);
    put(t, id, "lore", 1);
    stacked(t, 1, "a chapter ability");
}

/// Every card in each of `p`'s hand.
pub fn hand_now(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.player(p).hand.clone()
}

/// Whether the cards last offered as a choice are exactly `ids`, from `min` to `max` of them.
#[track_caller]
pub fn offered_cards(t: &TestGame, (min, max): (u32, u32), ids: &[ObjectId]) {
    let want: Vec<Entity> = ids.iter().map(|i| obj(*i)).collect();
    let c = last_offered(t);
    assert!(exactly(&c, &want), "offered {c:?}, not {want:?}");
    assert_eq!(choice_bounds(t), (min, max));
}

/// P0's graveyard, hand and library.
pub const GY: Zone = Zone::Graveyard(P0);
pub const HAND: Zone = Zone::Hand(P0);
pub const LIB: Zone = Zone::Library(P0);

/// Creates a predefined token ("Treasure", "Clue", ...) under `p`'s control; what that
/// triggers waits.
pub fn token(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    use mtg_engine::ability::{Effect, PlayerRef, Value};
    let before = all_tokens(t, p);
    let effect = Effect::CreateToken {
        spec: mtg_engine::tokens_predefined::predefined(name).expect("a predefined token"),
        count: Value::c(1),
        controller: PlayerRef::You,
        tapped: false,
        attacking: false,
    };
    t.g.exec(&effect, &mut mtg_engine::eval::Ctx::new(None, p));
    t.g.recompute();
    let new = |i: &ObjectId| !before.contains(i);
    all_tokens(t, p).into_iter().find(new).expect("a token")
}

/// The (min, max) of every target choice so far, in order.
pub use super::vg4d_common::bounds as all_bounds;

/// Whether P0 has looked at `p`'s hand.
pub fn looked_at_hand(t: &TestGame, p: PlayerId) -> bool {
    t.dump_log().contains(&format!("{P0} looks at {p}'s hand"))
}

/// It's P1's main phase, and P0 may cast spells as though they had flash.
pub fn with_flash_in_their_turn(t: &mut TestGame) {
    t.battlefield(P0, "Vedalken Orrery");
    jump(t, P1);
}
