//! "Gain control of target nonland permanent an opponent controls. That opponent draws
//! three cards." (Rules of Acquisition): "that opponent" is the player the text has just
//! spoken of, who controlled the permanent before the instruction gave it to someone else
//! (CR 608.2c: the rules of English). Looked up once the instruction has been performed,
//! "its controller" would be the new one, so the player is determined first.

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};

/// The player who controlled the permanent an instruction gains control of.
pub(crate) const CONTROLLED_BEFORE: Var = vars::USER + 6607;

/// Whether an instruction of `e` gives the permanent in target slot `k` another controller.
fn changes_control_of(e: &Effect, k: u8) -> bool {
    let is = |s: &Sel| matches!(s, Sel::Target(n) if *n == k);
    match e {
        Effect::Seq(v) => v.iter().any(|x| changes_control_of(x, k)),
        Effect::May { effect, .. } => changes_control_of(effect, k),
        Effect::GainControl { what, .. } => is(what),
        Effect::ExchangeControl { a, b } => is(a) || is(b),
        _ => false,
    }
}

/// The target slot whose controller `l` calls "that opponent" or "that player".
fn that_player(l: &str, b: &Builder) -> Option<u8> {
    if !(l.contains("that opponent") || l.contains("that player")) {
        return None;
    }
    match &b.it_player {
        PlayerRef::ControllerOf(of) => match **of {
            Sel::Target(k) => Some(k),
            _ => None,
        },
        _ => None,
    }
}

/// Makes "that player" the player the returned instruction looks up.
fn look_up(b: &mut Builder) -> Effect {
    let before = Effect::Store {
        var: CONTROLLED_BEFORE,
        sel: Sel::Players(b.it_player.clone()),
    };
    b.it_player = PlayerRef::Var(CONTROLLED_BEFORE);
    before
}

/// Called before the sentence `l` is read, with the instructions of the sentences before it:
/// the change of control may be any of them ("Gain control of target creature an opponent
/// controls until end of turn. Untap that creature. That opponent draws a card.").
pub(crate) fn before_sentence(l: &str, effects: &mut [Effect], b: &mut Builder) {
    let Some(k) = that_player(&l.to_lowercase(), b) else {
        return;
    };
    if let Some(change) = effects.iter_mut().find(|e| changes_control_of(e, k)) {
        // (In its place: where the other instructions are is known by their number.)
        *change = Effect::seq(vec![look_up(b), std::mem::take(change)]);
    }
}

/// The same within a sentence: "Gain control of target nonland permanent an opponent
/// controls, then that opponent draws three cards."
fn that_player_after_a_control_change(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if !that_player(l, b).is_some_and(|k| changes_control_of(prev, k)) {
        return false;
    }
    let saved = (b.targets.len(), b.it.clone(), b.it_player.clone());
    let before = look_up(b);
    let mut with_store = Effect::seq(vec![before, prev.clone()]);
    if let Some(e) = parse_sentence(l, b) {
        *prev = Effect::seq(vec![with_store, e]);
        return true;
    }
    if crate::oracle_ext::apply_followup_ext(l, &mut with_store, b) {
        *prev = with_store;
        return true;
    }
    b.targets.truncate(saved.0);
    (b.it, b.it_player) = (saved.1, saved.2);
    false
}

inventory::submit! { FollowupPattern { name: "that opponent, after a change of control: who controlled it before", priority: 20, apply: that_player_after_a_control_change } }
