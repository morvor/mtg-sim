//! "Gain control of target nonland permanent an opponent controls. That opponent draws
//! three cards." (Rules of Acquisition): the player who controlled the permanent before
//! the instruction gave it to someone else. Looked up once the instruction has been
//! performed, "its controller" would be the new one, so the player is determined first
//! (CR 608.2h: an answer the effect needs, here one that a later instruction asks about).

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_sentence, Builder};

/// The player who controlled the permanent an instruction gains control of.
pub(crate) const CONTROLLED_BEFORE: Var = vars::USER + 6607;

/// The target slot whose permanent the last instruction of `e` gives another controller.
fn changes_control_of(e: &Effect) -> Option<u8> {
    match e {
        Effect::Seq(v) => v.last().and_then(changes_control_of),
        Effect::GainControl {
            what: Sel::Target(k),
            ..
        } => Some(*k),
        _ => None,
    }
}

fn that_player_after_a_control_change(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if !(l.contains("that opponent") || l.contains("that player")) {
        return false;
    }
    let Some(k) = changes_control_of(prev) else {
        return false;
    };
    let PlayerRef::ControllerOf(of) = &b.it_player else {
        return false;
    };
    if !matches!(**of, Sel::Target(n) if n == k) {
        return false;
    }
    let saved = (b.targets.len(), b.it.clone(), b.it_player.clone());
    let before = Effect::Store {
        var: CONTROLLED_BEFORE,
        sel: Sel::Players(b.it_player.clone()),
    };
    b.it_player = PlayerRef::Var(CONTROLLED_BEFORE);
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
