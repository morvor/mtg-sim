//! Replacement and prevention effects that apply once to all the damage that would be dealt
//! at the same time (CR 615.10, 616.1; register
//! `effects-on-damage-that-would-be-dealt-apply-once-for-all-of-it`).
//!
//! "If damage would be dealt to you, ... instead" (Force Bubble) and "All damage that would be
//! dealt to you is dealt to enchanted creature instead" (Pariah) wait for damage being dealt,
//! whatever deals it: combat damage from three creatures is one event to them, "one choice, not
//! one per source" (Force Bubble's ruling), and it isn't divided among several of them
//! (Pariah's). Effects about what a source would deal ("If a source would deal damage to you",
//! Nine Lives; "If a creature would deal combat damage to you", Undead Alchemist) and those
//! that change an amount apply to each source's damage on its own.
//!
//! The pipeline carries one source's damage to one recipient in each event, so that each keeps
//! its source, and whether it's combat damage (CR 614.9). [`Game::replace_damage`] takes the
//! events of a batch through it in rounds, a round for the parts whose recipients one player
//! chooses for (CR 616.1). Each part meets the effects on its own source's damage by itself,
//! until the player picks an effect for all of the damage, which is then applied to every part
//! of the round it applies to, before any part meets another such effect. What it makes of
//! them goes on in a later round (CR 616.1f).

use crate::ability::{ReplacementAction, ReplacementDef};
use crate::game::Game;
use crate::multiplayer::range::replacement_in_range;
use crate::replacement::{CandScope, Candidate, PartsOf, ReplEvent, ReplKey};
use crate::types::*;
use crate::zones::Instead;
use std::collections::VecDeque;

/// Whether `d`, an effect on damage, applies once to all the damage dealt at the same time
/// ("If damage would be dealt to ..."), not to each source's damage ("If a source would deal
/// damage to ...").
pub(crate) fn once_for_all(d: &ReplacementDef) -> bool {
    let about_a_source = crate::prevention::about_a_source(&d.event);
    match &d.action {
        // ("... by unblocked creatures is dealt to this creature instead", Veteran
        // Bodyguard; not "it deals that damage to its controller instead", Harsh Judgment.)
        ReplacementAction::Redirect(to) => !names_the_source(to),
        ReplacementAction::Instead(e) => {
            !about_a_source && !crate::prevention::followup_about_source(e)
        }
        // ("Prevent all damage that would be dealt to you by sources you don't control",
        // Energy Field.)
        ReplacementAction::Prevent => true,
        // (Not "prevent that damage. The source's controller draws cards equal to the damage
        // prevented this way", Swans of Bryn Argoll.)
        ReplacementAction::PreventAndThen(None, e) => {
            !about_a_source && !crate::prevention::followup_each_event(e) && !names_the_source(e)
        }
        _ => false,
    }
}

/// Whether where damage is dealt instead, or what else happens, depends on what deals it.
fn names_the_source(to: &impl serde::Serialize) -> bool {
    serde_json::to_string(to).is_ok_and(|s| s.contains("TriggerOther"))
}

/// One source's damage to one recipient, on its way through the pipeline.
#[derive(Clone, Debug)]
struct Part {
    /// Its position among the events of the batch.
    at: usize,
    ev: ReplEvent,
    applied: Vec<ReplKey>,
    depth: u32,
    parts_of: Option<PartsOf>,
    /// Its record in the replacement log, if it was begun.
    log: Option<crate::replace_log::Suspended>,
}

/// A round of [`Game::replace_damage`], while one of its parts is being replaced.
#[derive(Clone, Debug)]
pub struct Round {
    /// Who chooses for every part of it.
    player: PlayerId,
    /// The effect chosen for all of the damage: its key, and its source and text (the parts one
    /// ability was compiled into are one effect).
    chosen: Option<(ReplKey, Option<ObjectId>, String)>,
    /// The parts of the round not begun yet.
    others: Vec<(ReplEvent, Vec<ReplKey>)>,
    /// Whether the effects that apply only to those are offered too.
    offer_others: bool,
    /// The recipients for whose damage a "you may" was answered.
    answers: Vec<(Entity, bool)>,
    /// What's done instead of a recipient's damage: its position in
    /// `ZoneState::instead_waiting`.
    instead: Vec<(Entity, usize)>,
    /// The parts that go on in a later round.
    parked: Vec<Part>,
}

fn target_of(ev: &ReplEvent) -> Option<Entity> {
    match ev {
        ReplEvent::Damage { target, .. } => Some(*target),
        _ => None,
    }
}

/// [`once_for_all`], and not a keyword's prevention of a source's damage (protection, CR
/// 702.16e).
fn for_all(g: &Game, c: &Candidate, ev: &ReplEvent) -> bool {
    once_for_all(&c.def) && !g.is_keyword_prevention(c.key, ev)
}

/// While a round is under way: makes `cands`, the effects that would be applied to `ev`, those
/// its player may choose among now, followed by those that apply only to the other parts of the
/// round. Returns how many the latter are; `None` if the part waits for a later round.
pub(crate) fn offer(g: &Game, ev: &ReplEvent, cands: &mut Vec<Candidate>) -> Option<usize> {
    let Some(round) = g.zones.damage_together.as_ref() else {
        return Some(0);
    };
    if target_of(ev).is_none() {
        return Some(0);
    }
    if g.affected_player(ev) != round.player {
        return None;
    }
    if let Some((key, source, text)) = &round.chosen {
        let is_it = |c: &Candidate| {
            c.key == *key || source.is_some() && c.source == *source && c.text == *text
        };
        if !cands.iter().any(is_it) {
            return None;
        }
        cands.retain(|c| is_it(c) || !for_all(g, c, ev));
        return Some(0);
    }
    if !round.offer_others || !cands.iter().any(|c| for_all(g, c, ev)) {
        return Some(0);
    }
    let own = cands.len();
    for (other, applied) in &round.others {
        for c in g.damage_candidates(other, applied) {
            if for_all(g, &c, other)
                && c.class == cands[0].class
                && !cands
                    .iter()
                    .any(|d| d.key == c.key || d.source == c.source && d.text == c.text)
            {
                cands.push(c);
            }
        }
    }
    Some(cands.len() - own)
}

/// While a round is under way: `c` was picked for `ev`. If it's for all of the damage, no other
/// such effect is chosen in the round.
pub(crate) fn picked(g: &mut Game, c: &Candidate, ev: &ReplEvent, only_others: bool) {
    if g.zones.damage_together.is_none() || target_of(ev).is_none() {
        return;
    }
    if only_others || for_all(g, c, ev) {
        if let Some(round) = &mut g.zones.damage_together {
            round
                .chosen
                .get_or_insert_with(|| (c.key, c.source, c.text.clone()));
        }
    }
}

/// `ev` goes on in a later round.
pub(crate) fn park(
    g: &mut Game,
    ev: ReplEvent,
    applied: Vec<ReplKey>,
    depth: u32,
    parts_of: Option<PartsOf>,
) {
    if let Some(round) = &mut g.zones.damage_together {
        round.parked.push(Part {
            at: 0,
            ev,
            applied,
            depth,
            parts_of,
            log: None,
        });
    }
}

/// Whether the player who may apply `c` ("you may have that damage dealt to you instead")
/// already decided to, for the damage to the recipient of `ev`.
pub(crate) fn answered(g: &Game, c: &Candidate, ev: &ReplEvent) -> Option<bool> {
    let round = g.zones.damage_together.as_ref()?;
    let to = target_of(ev)?;
    let (_, yes) = round.answers.iter().find(|(t, _)| *t == to)?;
    once_for_all(&c.def).then_some(*yes)
}

/// Notes the answer for [`answered`].
pub(crate) fn note_answer(g: &mut Game, c: &Candidate, ev: &ReplEvent, yes: bool) {
    if let (Some(round), Some(to)) = (&mut g.zones.damage_together, target_of(ev)) {
        if once_for_all(&c.def) {
            round.answers.push((to, yes));
        }
    }
}

/// Whether `instead`, which `d` has happen instead of `ev`, is part of what waits to be done
/// instead of the other damage to that recipient: once, for the total.
pub(crate) fn joins_waiting(
    g: &mut Game,
    d: &ReplacementDef,
    ev: &ReplEvent,
    instead: &Instead,
) -> bool {
    let zones = &mut g.zones;
    let (Some(round), Some(waiting), Some(to)) = (
        &mut zones.damage_together,
        &mut zones.instead_waiting,
        target_of(ev),
    ) else {
        return false;
    };
    if !once_for_all(d) {
        return false;
    }
    let first = round.instead.iter().find(|(t, _)| *t == to);
    let Some(first) = first.and_then(|(_, i)| waiting.get_mut(*i)) else {
        if instead.effect.is_some() {
            round.instead.push((to, waiting.len()));
        }
        return false;
    };
    if let (Some(e), Some(more)) = (&mut first.ctx.event, &instead.ctx.event) {
        e.amount = e.amount.saturating_add(more.amount);
    }
    for k in &instead.applied {
        if !first.applied.contains(k) {
            first.applied.push(*k);
        }
    }
    true
}

impl Game {
    /// What becomes of damage events that would happen at the same time (CR 614–616), in the
    /// order they're given.
    pub(crate) fn replace_damage(&mut self, events: Vec<ReplEvent>) -> Vec<ReplEvent> {
        // (An event of its own, also while another batch's is being replaced.)
        let outer = self.zones.damage_together.take();
        let statics = self.statics.replacements.iter().map(|r| &r.4);
        let lasting = self.replacements.iter().map(|r| &r.def);
        let one_by_one = events.len() < 2 || !statics.chain(lasting).any(once_for_all);
        let out = if one_by_one {
            events.into_iter().flat_map(|e| self.replace(e)).collect()
        } else {
            self.replace_in_rounds(events)
        };
        self.zones.damage_together = outer;
        out
    }

    fn replace_in_rounds(&mut self, events: Vec<ReplEvent>) -> Vec<ReplEvent> {
        let context: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        let parts = events.into_iter().enumerate().map(|(at, ev)| Part {
            at,
            ev,
            applied: context.clone(),
            depth: 0,
            parts_of: None,
            log: None,
        });
        let mut open: Vec<Part> = parts.collect();
        let mut done: Vec<(usize, ReplEvent)> = Vec::new();
        let mut offer_others = true;
        while !open.is_empty() {
            // CR 101.4, 616.1: in APNAP order.
            let apnap = self.apnap();
            let place = |g: &Game, p: &Part| {
                let q = g.affected_player(&p.ev);
                (apnap.iter().position(|x| *x == q).unwrap_or(usize::MAX), q)
            };
            let Some((_, player)) = open.iter().map(|p| place(self, p)).min() else {
                break;
            };
            let (now, later): (Vec<Part>, Vec<Part>) =
                (open.into_iter()).partition(|p| place(self, p).1 == player);
            open = later;
            let now = VecDeque::from(now);
            let steps = |v: &[Part]| v.iter().map(|p| p.depth as usize).sum::<usize>();
            let (parts, before) = (now.len(), now.iter().map(|p| p.depth as usize).sum());
            let mut parked = Vec::new();
            let finished = done.len();
            self.replace_round(player, now, offer_others, &mut done, &mut parked);
            // (An effect only other parts could have, chosen for all of them, may no longer
            // apply once they're reached: it isn't offered so again.)
            offer_others =
                done.len() > finished || parked.len() != parts || steps(&parked) > before;
            open.extend(parked);
            open.sort_by_key(|p| p.at);
        }
        done.sort_by_key(|(at, _)| *at);
        done.into_iter().map(|(_, e)| e).collect()
    }

    fn replace_round(
        &mut self,
        player: PlayerId,
        mut parts: VecDeque<Part>,
        offer_others: bool,
        done: &mut Vec<(usize, ReplEvent)>,
        parked: &mut Vec<Part>,
    ) {
        let mut round = Round {
            player,
            chosen: None,
            others: Vec::new(),
            offer_others,
            answers: Vec::new(),
            instead: Vec::new(),
            parked: Vec::new(),
        };
        while let Some(part) = parts.pop_front() {
            let others = parts.iter().map(|p| (p.ev.clone(), p.applied.clone()));
            round.others = others.collect();
            let log = match part.log {
                Some(log) => crate::replace_log::resume(log),
                None => crate::replace_log::begin(self, &part.ev, "replace"),
            };
            self.zones.damage_together = Some(round);
            let out = self.atomically(|g| {
                g.replace_damage_part(part.ev, part.applied, part.depth, part.parts_of)
            });
            round = match self.zones.damage_together.take() {
                Some(r) => r,
                None => return,
            };
            let waiting = std::mem::take(&mut round.parked);
            done.extend(out.iter().map(|e| (part.at, e.clone())));
            if waiting.is_empty() {
                crate::replace_log::end(self, log, &out);
                continue;
            }
            // (The parts one part was split into, RedirectNext's, go on in one record.)
            let mut log = Some(crate::replace_log::suspend(log));
            parked.extend(waiting.into_iter().map(|p| Part {
                at: part.at,
                log: log.take(),
                ..p
            }));
        }
    }

    /// The replacement and prevention effects that could be applied next to `ev`, damage to
    /// which `applied` have been applied (CR 616.1).
    fn damage_candidates(&self, ev: &ReplEvent, applied: &[ReplKey]) -> Vec<Candidate> {
        let mut cands = self.replacement_candidates(ev, applied, CandScope::All);
        self.retain_applicable(&mut cands, ev);
        let first = cands.iter().map(|c| c.class).min();
        cands.retain(|c| Some(c.class) == first);
        cands
    }

    /// Drops the effects among `cands` that can't be applied to `ev` because of a player's
    /// range of influence or of what the damage is.
    pub(crate) fn retain_applicable(&self, cands: &mut Vec<Candidate>, ev: &ReplEvent) {
        // CR 801.13: not effects that would affect objects or players outside their
        // controller's range of influence.
        cands.retain(|c| replacement_in_range(self, c.controller, c.source, &c.def, ev));
        // "... can't be dealt instead to another permanent or player": redirections don't
        // apply to that damage (Whippoorwill, Lava Burst; CR 614.9).
        if let ReplEvent::Damage { source, target, .. } = ev {
            if crate::prevention::damage_cant_be_prevented_or_redirected(self, *source, *target) {
                cands.retain(|c| {
                    !matches!(
                        c.def.action,
                        ReplacementAction::Redirect(_) | ReplacementAction::RedirectNext(..)
                    )
                });
            }
        }
    }
}

/// (For the check that every card's wording gives the kind of effect it should.)
pub fn applies_once_for_all(d: &ReplacementDef) -> bool {
    once_for_all(d)
}
