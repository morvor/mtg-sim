//! Replacement effects on a permanent untapping during its controller's untap step
//! (CR 502.3, 614.1a): "If a permanent with a wind counter on it would untap during its
//! controller's untap step, remove all wind counters from it instead." (Freyalise's Winds).
//! `ReplacementEvent::UntapDuringUntapStep` with `ReplacementAction::Instead`: the
//! permanent doesn't untap, and the effect is performed with the permanent as the event's
//! object ("it"). An effect may untap it after all ("If you do, untap it", Bewitching
//! Leechcraft): it then untaps with the others, unless another effect replaces that. Only the
//! static abilities' effects of permanents apply.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::EventInfo;
use crate::types::*;

struct UntapReplacement;

impl KeywordRules for UntapReplacement {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn untap_step(&self, g: &mut Game, active: PlayerId, to_untap: &mut Vec<ObjectId>) {
        let effects: Vec<UntapEffect> = g
            .statics
            .replacements
            .iter()
            .filter_map(|(s, c, _, a, d)| match (&d.event, &d.action) {
                (ReplacementEvent::UntapDuringUntapStep(f), ReplacementAction::Instead(e)) => {
                    Some(UntapEffect {
                        source: *s,
                        controller: *c,
                        filter: f.clone(),
                        instead: untap_noted((**e).clone()),
                        ability: a.clone(),
                    })
                }
                _ => None,
            })
            .collect();
        if effects.is_empty() {
            return;
        }
        // Both wordings speak of the untap step of the permanent's controller: one that untaps
        // in another player's (Seedborn Muse) isn't affected.
        let mut candidates = to_untap.clone();
        candidates.retain(|id| g.obj(*id).controller == active);
        for id in candidates {
            if !would_untap(g, id, &effects) {
                to_untap.retain(|x| *x != id);
            }
        }
    }
}

/// An active effect that replaces permanents untapping during the untap step.
struct UntapEffect {
    source: ObjectId,
    controller: PlayerId,
    filter: Filter,
    /// The instructions, with an untapping noted in [`UNTAPS`] rather than performed.
    instead: Effect,
    ability: Ability,
}

/// What an effect's instructions untap: the permanent then untaps after all ("If you do,
/// untap it"), which the other effects may replace in turn.
const UNTAPS: Var = 7_390;

/// The effect of a stun counter, as an option.
const STUN_TEXT: &str =
    "If this permanent would become untapped, remove a stun counter from it instead.";

fn untap_noted(e: Effect) -> Effect {
    match e {
        Effect::Untap { what } => Effect::Store {
            var: UNTAPS,
            sel: what,
        },
        Effect::Seq(v) => Effect::Seq(v.into_iter().map(untap_noted).collect()),
        Effect::If {
            cond,
            then,
            otherwise,
        } => Effect::If {
            cond,
            then: Box::new(untap_noted(*then)),
            otherwise: Box::new(untap_noted(*otherwise)),
        },
        e => e,
    }
}

/// Applies the effects that replace `id` untapping during the untap step: whether it untaps
/// after that. Its controller chooses which applies first (CR 616.1); one that untaps it if
/// something else was done leaves it to the others, each of which gets one opportunity (CR
/// 614.5, 616.1f): enchanted by two Bewitching Leechcrafts, a creature untaps only if two
/// counters are removed. A stun counter's effect (CR 122.1d) is one of those to choose from;
/// when it's the only one left, it applies as the permanent would untap ([`Game::untap`]).
fn would_untap(g: &mut Game, id: ObjectId, effects: &[UntapEffect]) -> bool {
    let mut left: Vec<&UntapEffect> = effects.iter().collect();
    loop {
        let applicable: Vec<usize> = (0..left.len())
            .filter(|i| {
                let e = left[*i];
                g.is_live(id) && g.matches(id, &e.filter, &Ctx::new(Some(e.source), e.controller))
            })
            .collect();
        let Some(&first) = applicable.first() else {
            return true;
        };
        let mut texts: Vec<_> = applicable
            .iter()
            .map(|i| {
                (
                    &*left[*i].ability.text,
                    Some(left[*i].source),
                    left[*i].controller,
                )
            })
            .collect();
        let chooser = g.obj(id).controller;
        let stunned = g.obj(id).counter(counters::STUN) > 0;
        if stunned {
            texts.push((STUN_TEXT, None, chooser));
        }
        let picked = if texts.iter().all(|t| *t == texts[0]) {
            first
        } else {
            let options = crate::prompts::told_apart(&texts);
            match g.ask(chooser, Decision::ChooseReplacement { options }) {
                Answer::Index(i) if i < applicable.len() => applicable[i],
                Answer::Index(i) if stunned && i == applicable.len() => {
                    crate::counter_rules::stun_instead_of_untap(g, id);
                    return false;
                }
                _ => first,
            }
        };
        let e = left.remove(picked);
        crate::structure::record_replacement(g, e.source, e.ability.uid);
        let mut ctx = Ctx::new(Some(e.source), e.controller);
        ctx.event = Some(EventInfo {
            object: Some(id),
            player: Some(g.obj(id).controller),
            ..Default::default()
        });
        g.exec(&e.instead, &mut ctx);
        let untaps = ctx.vars.get(&UNTAPS);
        if !untaps.is_some_and(|v| v.contains(&Entity::Object(id))) {
            return false;
        }
    }
}

inventory::submit! { KeywordRegistration(&UntapReplacement) }
