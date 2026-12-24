//! "Choose one or more. Each mode must target a different player." (Vindictive Lich,
//! Balor, Shadrix Silverquill): `Modal::different_players`.
//!
//! The modes are chosen as the spell or ability is put on the stack (CR 601.2b, 700.2),
//! and only a set of modes whose targets can all be legal can be chosen (CR 700.2a,
//! 601.2c): with this instruction, that's a set of modes for which there are different
//! players to target, one per mode — "You can't choose more modes ... than you have
//! opponents" with "target opponent" modes. The player targets are then chosen mode by
//! mode, each different from those of the other modes, and a target can't be changed to
//! a player another mode targets (CR 115.7).

use crate::ability::{Body, Modal, TargetKind, TargetSpec};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::ChosenMode;
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet};

/// The players a mode could target, or `None` if it targets no player (the instruction
/// doesn't restrict it).
pub fn mode_players(
    g: &Game,
    specs: &[TargetSpec],
    ctx: &Ctx,
    stack_obj: ObjectId,
) -> Option<Vec<PlayerId>> {
    let player_slots: Vec<&TargetSpec> = specs
        .iter()
        .filter(|s| matches!(s.what, TargetKind::Player(_)))
        .collect();
    if player_slots.is_empty() {
        return None;
    }
    let mut out: Vec<PlayerId> = Vec::new();
    for s in player_slots {
        for e in g.legal_target_candidates(s, ctx, stack_obj) {
            if let Some(p) = e.player() {
                if !out.contains(&p) {
                    out.push(p);
                }
            }
        }
    }
    Some(out)
}

/// Whether each mode can be given a different player from its set, none of `used`
/// (bipartite matching by augmenting paths; there are only a few modes).
pub fn matchable(sets: &[Option<Vec<PlayerId>>], used: &[PlayerId]) -> bool {
    fn assign(
        k: usize,
        sets: &[Option<Vec<PlayerId>>],
        used: &[PlayerId],
        owner: &mut BTreeMap<PlayerId, usize>,
        seen: &mut BTreeSet<PlayerId>,
    ) -> bool {
        let Some(set) = &sets[k] else {
            return true;
        };
        for p in set {
            if used.contains(p) || !seen.insert(*p) {
                continue;
            }
            let free = match owner.get(p).copied() {
                None => true,
                Some(m) => assign(m, sets, used, owner, seen),
            };
            if free {
                owner.insert(*p, k);
                return true;
            }
        }
        false
    }
    let mut owner = BTreeMap::new();
    (0..sets.len()).all(|k| assign(k, sets, used, &mut owner, &mut BTreeSet::new()))
}

/// The most modes, up to `max`, that can be chosen together from the `available` ones:
/// each once unless the same mode may be chosen again (CR 700.2d), and, if each must
/// target a different player, no more than there are players for.
pub fn most_together(
    g: &Game,
    modal: &Modal,
    available: &[usize],
    max: u32,
    ctx: &Ctx,
    stack_obj: ObjectId,
) -> u32 {
    if !modal.different_players {
        return match (modal.allow_repeat, available.is_empty()) {
            (true, false) => max,
            _ => max.min(available.len() as u32),
        };
    }
    // (Once for each player at most.)
    let max = max.min((available.len() * g.players.len()) as u32);
    let mut v: Vec<usize> = Vec::new();
    for m in available {
        while (v.len() as u32) < max {
            v.push(*m);
            if !matchable(&sets_for(g, modal, &v, ctx, stack_obj), &[]) {
                v.pop();
                break;
            }
            if !modal.allow_repeat {
                break;
            }
        }
    }
    v.len() as u32
}

/// CR 700.2a-b: the modes of `modal` that can be chosen, those with legal targets (and, for
/// "choose one that hasn't been chosen", not chosen before: `history` names the ability, see
/// `modal_history::may_choose`), and the most of them that can be chosen together (CR
/// 700.2d). `None` if none or too few can be, so that the spell can't be cast, the ability
/// can't be activated, or the triggered ability is removed from the stack.
pub fn choosable(
    g: &Game,
    modal: &Modal,
    ctx: &Ctx,
    obj: ObjectId,
    history: (ObjectId, Option<u64>),
) -> Option<(Vec<usize>, u32)> {
    let min = g.eval_value(&modal.min, ctx).max(0) as u32;
    let max = g.eval_value(&modal.max, ctx).max(min as i64) as u32;
    let available: Vec<usize> = (0..modal.modes.len())
        .filter(|i| g.targets_possible(&modal.modes[*i].targets, ctx, obj))
        .filter(|i| crate::modal_history::may_choose(g, history, &modal.chooser, *i))
        .collect();
    let most = most_together(g, modal, &available, max, ctx, obj);
    let too_few = available.is_empty() || most < min && !modal.optional;
    (min == 0 || !too_few).then_some((available, most))
}

/// Whether the targets of an ability of `src` (its uid `uid`) could be chosen: those of its
/// body, or of enough of its modes ([`choosable`]).
pub fn ability_targets_possible(g: &Game, body: &Body, ctx: &Ctx, src: ObjectId, uid: u64) -> bool {
    match &body.modal {
        None => g.targets_possible(&body.targets, ctx, src),
        Some(modal) => {
            g.targets_possible(&body.targets, ctx, src)
                && choosable(g, modal, ctx, src, (src, Some(uid))).is_some()
        }
    }
}

/// The modes' player sets, for the chosen modes `picks` (in order).
pub fn sets_for(
    g: &Game,
    modal: &Modal,
    picks: &[usize],
    ctx: &Ctx,
    stack_obj: ObjectId,
) -> Vec<Option<Vec<PlayerId>>> {
    picks
        .iter()
        .map(|m| mode_players(g, &modal.modes[*m].targets, ctx, stack_obj))
        .collect()
}

/// The players the `k`th chosen mode may target: ones not targeted by earlier modes
/// (`used`) that leave a different player for each later mode.
pub fn allowed_for(sets: &[Option<Vec<PlayerId>>], k: usize, used: &[PlayerId]) -> Vec<PlayerId> {
    let Some(set) = &sets[k] else {
        return vec![];
    };
    set.iter()
        .copied()
        .filter(|p| !used.contains(p))
        .filter(|p| {
            let mut u = used.to_vec();
            u.push(*p);
            matchable(&sets[k + 1..], &u)
        })
        .collect()
}

/// The players the chosen modes target, in order.
pub fn targeted_players(chosen: &[ChosenMode]) -> Vec<PlayerId> {
    chosen
        .iter()
        .flat_map(|cm| cm.targets.iter().flatten().filter_map(|e| e.player()))
        .collect()
}

/// Whether no player is the target of two different chosen modes.
pub fn players_distinct(chosen: &[ChosenMode]) -> bool {
    let per_mode: Vec<Vec<PlayerId>> = chosen
        .iter()
        .map(|cm| {
            cm.targets
                .iter()
                .flatten()
                .filter_map(|e| e.player())
                .collect()
        })
        .collect();
    per_mode.iter().enumerate().all(|(i, a)| {
        per_mode
            .iter()
            .skip(i + 1)
            .all(|b| a.iter().all(|p| !b.contains(p)))
    })
}
