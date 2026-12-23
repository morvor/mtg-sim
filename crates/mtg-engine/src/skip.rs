//! Skipping steps, phases, and turns (CR 614.1b, 614.10): "skip" effects are replacement
//! effects that replace a step, phase, or turn with nothing.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;

/// A "skip" effect that applies to a step about to begin: (the player whose step it skips,
/// source, controller, effect, uid of the static ability it comes from, id of the one-shot
/// effect, description).
type SkipCand = (
    PlayerId,
    Option<ObjectId>,
    PlayerId,
    ReplacementDef,
    Option<u64>,
    Option<u32>,
    String,
);

/// The static and one-shot "skip" effects that apply to `active`'s step of this kind: with
/// shared team turns, those that make any player on the team skip it (CR 805.8), each once.
fn skip_candidates(g: &Game, kind: StepKind, active: PlayerId) -> Vec<SkipCand> {
    let holders = skip_holders(g, active);
    fn applies_to(
        g: &Game,
        e: &ReplacementEvent,
        kind: StepKind,
        active: PlayerId,
        ctx: &Ctx,
    ) -> bool {
        match e {
            ReplacementEvent::SkipStep { step, whose } => {
                *step == kind && g.player_rel_matches(*whose, active, ctx)
            }
            // "If you would begin your turn while ~ is tapped" (CR 614.1b): the condition
            // as the step or turn would begin.
            ReplacementEvent::Where { event, cond } => {
                applies_to(g, event, kind, active, ctx) && g.eval_cond(cond, ctx)
            }
            _ => false,
        }
    }
    let applies = |d: &ReplacementDef, s: Option<ObjectId>, c: PlayerId| {
        let ctx = Ctx::new(s, c);
        let mut holders = holders.iter().copied();
        holders.find(|p| applies_to(g, &d.event, kind, *p, &ctx))
    };
    let name = |s: Option<ObjectId>| s.map_or(String::new(), |s| g.obj(s).chars.name.to_string());
    let mut cands: Vec<SkipCand> = g
        .statics
        .replacements
        .iter()
        .filter_map(|(s, c, _, a, d)| {
            let who = applies(d, Some(*s), *c)?;
            let text = format!("{}: {}", name(Some(*s)), a.text);
            Some((who, Some(*s), *c, d.clone(), Some(a.uid), None, text))
        })
        .collect();
    // One-shot effects ("you skip your draw step this turn"): several of them still skip
    // the step only once.
    cands.extend(
        g.replacements
            .iter()
            .filter(|r| r.uses != Some(0))
            .filter_map(|r| {
                let who = applies(&r.def, r.source, r.controller)?;
                let text = format!("{} (effect #{})", name(r.source), r.id);
                Some((
                    who,
                    r.source,
                    r.controller,
                    r.def.clone(),
                    None,
                    Some(r.id),
                    text,
                ))
            }),
    );
    cands
}

/// Descriptions of the "skip" effects [`static_skip`] would apply, for a choice among
/// them and other effects that would skip the same step (CR 616.1).
pub fn static_skip_options(g: &Game, kind: StepKind, active: PlayerId) -> Vec<String> {
    skip_candidates(g, kind, active)
        .into_iter()
        .map(|c| c.6)
        .collect()
}

/// Applies static "skip" replacement effects ("Skip your draw step", "Players skip their
/// upkeep steps", "If you would begin your draw step, you may skip that step instead")
/// to a step that is about to begin. Returns true if the step is skipped. An effect that
/// also has the player take another action queues it as the first thing that happens in
/// the next step that actually occurs (CR 614.10b).
pub fn static_skip(g: &mut Game, kind: StepKind, active: PlayerId) -> bool {
    let cands = skip_candidates(g, kind, active);
    for (who, src, ctl, d, uid, one_shot, _) in cands {
        let prompt = format!("Skip your {}?", crate::prompts::step(kind));
        if d.optional && !g.ask_yes_no(who, src, &prompt, false) {
            continue;
        }
        // A limited one-shot effect ("skips their next combat phase this turn") is used
        // up.
        if let Some(r) = one_shot.and_then(|id| g.replacements.iter_mut().find(|r| r.id == id)) {
            if let Some(u) = r.uses.as_mut() {
                *u = u.saturating_sub(1);
            }
        }
        if let (Some(src), Some(uid)) = (src, uid) {
            crate::structure::record_replacement(g, src, uid);
        }
        match &d.action {
            ReplacementAction::Instead(e) | ReplacementAction::Also(e) => {
                g.step_start_actions
                    .push((Ctx::new(src, ctl), (**e).clone()));
            }
            _ => {}
        }
        return true;
    }
    false
}

/// Whether a turn `p` would begin is skipped instead by a replacement effect ("If you
/// would begin your turn while ~ is tapped, you may skip that turn instead. If you do,
/// untap ~.", CR 614.10): a static ability's, applied as the turn would begin; what the
/// effect has its controller do happens as the next turn that actually occurs begins
/// (CR 614.10b).
pub fn turn_begin_replaced(g: &mut Game, p: PlayerId) -> bool {
    if g.dirty {
        g.recompute();
    }
    static_skip(g, StepKind::Turn, p)
}

/// Performs actions that a skip effect scheduled as the first thing that happens during
/// the next step, phase, or turn to actually occur (CR 614.10b).
pub fn run_step_start_actions(g: &mut Game) {
    let actions = std::mem::take(&mut g.step_start_actions);
    for (mut ctx, e) in actions {
        g.exec(&e, &mut ctx);
    }
}

/// Whether a player's turn that's about to begin is skipped ("skip your next turn"). A
/// skipped turn uses up one skip effect (CR 614.10a).
pub fn consume_turn_skip(g: &mut Game, p: PlayerId) -> bool {
    consume_skip(g, p, StepKind::Turn)
}

/// The players whose "skip your next [step/turn]" effects skip `p`'s: `p`, and with shared
/// team turns, the players on `p`'s team still in the game (CR 805.8; one who has left has
/// no step to skip).
fn skip_holders(g: &Game, p: PlayerId) -> Vec<PlayerId> {
    if g.uses_shared_team_turns() {
        let mut v = vec![p];
        let mates = g.team_members(p).into_iter();
        v.extend(mates.filter(|q| *q != p && g.player(*q).in_game()));
        v
    } else {
        vec![p]
    }
}

/// Whether a "skip your next [step]" effect of this kind is waiting to skip `p`'s next one.
pub fn has_pending_skip(g: &Game, p: PlayerId, kind: StepKind) -> bool {
    skip_holders(g, p)
        .into_iter()
        .any(|q| g.player(q).skips.contains(&kind))
}

/// Uses up one "skip your next [step/turn]" of `p` — with shared team turns, of any player
/// on `p`'s team: if an effect causes a player to skip a step, phase or turn, that
/// player's team does so (CR 805.8). Returns true if one was used up.
pub fn consume_skip(g: &mut Game, p: PlayerId, kind: StepKind) -> bool {
    for q in skip_holders(g, p) {
        if let Some(i) = g.player(q).skips.iter().position(|k| *k == kind) {
            g.players[q.idx()].skips.remove(i);
            return true;
        }
    }
    false
}

/// `StaticEffect::Custom` name of "If a player would begin an extra turn, that player
/// skips that turn instead." (Ugin's Nexus, Gerrard's Hourglass Pendant).
pub const SKIP_EXTRA_TURNS: &str = "skip extra turns";
/// `StaticEffect::Custom` name of "If an opponent would begin an extra turn, that player
/// skips that turn instead." (Stranglehold).
pub const OPPONENTS_SKIP_EXTRA_TURNS: &str = "opponents skip extra turns";

/// Whether an extra turn `p` would begin is skipped instead (CR 614.10): a replacement
/// effect of a permanent on the battlefield as the turn would begin, not when the turn was
/// created.
pub fn extra_turn_skipped(g: &Game, p: PlayerId) -> bool {
    g.statics
        .customs
        .iter()
        .any(|(_, ctl, name)| match name.as_str() {
            SKIP_EXTRA_TURNS => true,
            OPPONENTS_SKIP_EXTRA_TURNS => g.are_opponents(*ctl, p),
            _ => false,
        })
}

/// Queues an extra turn for `p` (CR 500.7) and what happens as that turn begins (see
/// `Effect::ExtraTurnWith`): queued turns are a stack, so the entry keeps its index until
/// it's taken or skipped.
pub fn queue_extra_turn(g: &mut Game, p: PlayerId, ctx: &Ctx, at_start: &Effect) {
    g.extra_turns.push(p);
    let i = g.extra_turns.len() - 1;
    g.extra_turn_actions
        .insert(i, (p, vec![(ctx.clone(), at_start.clone())]));
}

/// What happens as the extra turn of `p` just taken off the queue begins (it was at index
/// `g.extra_turns.len()`); forgotten if the turn doesn't begin. An entry recorded for
/// another player's turn at that index (the queue was rearranged, as in Grand Melee) is
/// dropped rather than given to the wrong turn.
pub fn take_extra_turn_actions(g: &mut Game, p: PlayerId) -> Vec<(Ctx, Effect)> {
    let i = g.extra_turns.len();
    match g.extra_turn_actions.remove(&i) {
        Some((q, actions)) if q == p => actions,
        _ => vec![],
    }
}

/// The players an effect that makes players skip something or take an extra turn applies
/// to: with shared team turns, a single effect causing more than one player on the same
/// team to add or skip the same step, phase or turn makes that team add or skip it only
/// once (CR 805.8).
pub fn once_per_team(g: &Game, players: Vec<PlayerId>) -> Vec<PlayerId> {
    if !g.uses_shared_team_turns() {
        return players;
    }
    let mut teams: Vec<u8> = Vec::new();
    players
        .into_iter()
        .filter(|p| {
            let t = g.player(*p).team;
            let first = !teams.contains(&t);
            teams.push(t);
            first
        })
        .collect()
}
