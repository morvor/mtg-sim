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

/// One thing that would skip the step or turn about to begin.
enum Skip {
    /// A static ability or one-shot effect ([`skip_candidates`]).
    Effect(Box<SkipCand>),
    /// "If a player would begin an extra turn, that player skips that turn instead."
    ExtraTurn(String),
    /// A "skip your next [step/turn]" effect waiting to apply.
    Next,
}

/// Whether a "skip" effect does nothing but skip, any number of times and without a choice:
/// several of these for one step do the same thing.
fn plain(c: &SkipCand) -> bool {
    let (d, one_shot) = (&c.3, &c.5);
    !d.optional
        && one_shot.is_none()
        && !matches!(
            d.action,
            ReplacementAction::Instead(_) | ReplacementAction::Also(_)
        )
}

/// Whether the step or turn (`extra`: an extra turn) that `active` would begin is skipped by
/// a replacement effect (CR 614.1b, 614.10): a static "skip" effect ("Skip your draw step",
/// "If you would begin your turn while ~ is tapped, you may skip that turn instead"), one
/// that skips extra turns, or a "skip your next [step/turn]" effect. When several apply, the
/// player chooses which does (CR 616.1, 616.1f): a "next" one that doesn't waits for the next
/// occurrence it can skip (CR 614.10a), and one that does is used up (the others then have
/// nothing to replace, CR 614.7). An effect that also has the player take another action
/// queues it as the first thing that happens in the next step that actually occurs
/// (CR 614.10b).
fn skipped(g: &mut Game, kind: StepKind, active: PlayerId, extra: bool) -> bool {
    let mut options: Vec<(Skip, String)> = Vec::new();
    let mut plain_found = false;
    for c in skip_candidates(g, kind, active) {
        if plain(&c) && std::mem::replace(&mut plain_found, true) {
            continue;
        }
        let text = c.6.clone();
        options.push((Skip::Effect(Box::new(c)), text));
    }
    if let Some(text) = extra
        .then(|| extra_turn_skip_effect(g, active))
        .flatten()
        .filter(|_| !plain_found)
    {
        options.push((Skip::ExtraTurn(text.clone()), text));
    }
    if has_pending_skip(g, active, kind) {
        let what = crate::prompts::step(kind);
        options.push((
            Skip::Next,
            format!("Skip your next {what} (waiting to apply)"),
        ));
    }
    while !options.is_empty() {
        let i = if options.len() > 1 {
            let texts = options.iter().map(|(_, t)| t.clone()).collect();
            match g.ask(
                active,
                crate::decision::Decision::ChooseReplacement { options: texts },
            ) {
                crate::decision::Answer::Index(i) if i < options.len() => i,
                _ => 0,
            }
        } else {
            0
        };
        let done = match options.remove(i).0 {
            // Declining a "may" leaves the other effects.
            Skip::Effect(c) => apply_skip(g, kind, *c),
            Skip::ExtraTurn(text) => {
                g.log(|_| format!("An extra turn is skipped: {text}"));
                true
            }
            // With shared team turns, a skip of any player on the team (CR 805.8).
            Skip::Next => consume_skip(g, active, kind),
        };
        if done {
            return true;
        }
    }
    false
}

/// Applies one static or one-shot "skip" effect, if it isn't declined.
fn apply_skip(g: &mut Game, kind: StepKind, cand: SkipCand) -> bool {
    let (who, src, ctl, d, uid, one_shot, _) = cand;
    let prompt = format!("Skip your {}?", crate::prompts::step(kind));
    if d.optional && !g.ask_yes_no(who, src, &prompt, false) {
        return false;
    }
    // A limited one-shot effect ("skips their next combat phase this turn") is used up.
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
    true
}

/// Whether the step `active` would begin is skipped instead (see [`skipped`]).
pub fn step_skipped(g: &mut Game, kind: StepKind, active: PlayerId) -> bool {
    skipped(g, kind, active, false)
}

/// Whether the turn (`extra`: an extra turn) `p` would begin is skipped instead (see
/// [`skipped`]).
pub fn turn_skipped(g: &mut Game, p: PlayerId, extra: bool) -> bool {
    if g.dirty {
        g.recompute();
    }
    skipped(g, StepKind::Turn, p, extra)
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

/// The text of an effect that skips the extra turn `p` would begin instead (CR 614.10), if
/// one does: a replacement effect of a permanent on the battlefield as the turn would begin,
/// not when the turn was created.
fn extra_turn_skip_effect(g: &Game, p: PlayerId) -> Option<String> {
    let (src, _, _) = g
        .statics
        .customs
        .iter()
        .find(|(_, ctl, name)| match name.as_str() {
            SKIP_EXTRA_TURNS => true,
            OPPONENTS_SKIP_EXTRA_TURNS => g.are_opponents(*ctl, p),
            _ => false,
        })?;
    Some(format!("{}: skip that extra turn", g.obj(*src).chars.name))
}

/// Whether an effect skips the extra turn `p` would begin (see [`extra_turn_skip_effect`]).
pub fn extra_turn_skipped(g: &Game, p: PlayerId) -> bool {
    extra_turn_skip_effect(g, p).is_some()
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
