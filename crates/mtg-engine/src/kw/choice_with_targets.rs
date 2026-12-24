//! A choice that the legality of a spell's or ability's targets depends on is made with
//! the targets, before them (CR 601.2c, 602.2b), not as it resolves: "Return X target
//! creatures of the creature type of your choice to their owner's hand." (Selective
//! Snare: "choosing 'Vampire' is enough to allow you to target a Vampire Knight"),
//! "Return up to three target creature cards of the creature type of your choice from your
//! graveyard to your hand." (Aphetto Dredging).
//!
//! The choice grammar (`oracle/patterns/choice_grammar_values.rs`) compiles "[quality] of
//! your choice" as `Effect::Choose` followed by the sentence about "the chosen
//! [quality]". When a target of the body refers to that choice, the choice is made here
//! (the `choose_with_targets` hook), recorded on the stack object, and the
//! `Effect::Choose` isn't repeated as it resolves ([`take_chosen_with_targets`]).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

/// The stack object's `chosen_values` key recording that its choice was made with its
/// targets.
pub const CHOSEN_WITH_TARGETS_KEY: u16 = 0x7c00;

/// The leading choice of a body whose targets depend on it.
fn leading_choice(body: &Body) -> Option<(&PlayerRef, &ChoiceKind)> {
    let Effect::Seq(v) = &body.effect else {
        return None;
    };
    let Some(Effect::Choose { who, kind }) = v.first() else {
        return None;
    };
    let refers = |s: &str| s.contains("\"ChosenType\"") || s.contains("\"ChosenColor\"");
    body.targets
        .iter()
        .any(|t| serde_json::to_string(&t.what).is_ok_and(|s| refers(&s)))
        .then_some((who, kind))
}

/// The body with the creature type `t` as the one its targets refer to.
fn with_type(body: &Body, t: &Subtype) -> Option<Body> {
    use serde_json::Value as J;
    fn put(v: &mut J, with: &J) {
        match v {
            J::String(s) if s == "ChosenType" => *v = with.clone(),
            J::Array(a) => a.iter_mut().for_each(|x| put(x, with)),
            J::Object(m) => m.values_mut().for_each(|x| put(x, with)),
            _ => {}
        }
    }
    let with = serde_json::to_value(Filter::Subtype(t.clone())).ok()?;
    let mut body = body.clone();
    for spec in &mut body.targets {
        let mut what = serde_json::to_value(&spec.what).ok()?;
        put(&mut what, &with);
        spec.what = serde_json::from_value(what).ok()?;
    }
    Some(body)
}

/// The body for each creature type that may still be chosen for the targets of the spell or
/// ability `id` and that some object has, with that type: X and the costs are announced before
/// the type (CR 601.2b, 601.2c), so what the targets could be is judged with each. Only `body`
/// if its targets don't wait for the choice of a creature type.
pub(crate) fn with_each_type(g: &Game, body: &Body) -> Vec<(Option<Subtype>, Body)> {
    let except: &[String] = match leading_choice(body) {
        Some((_, ChoiceKind::CreatureType)) => &[],
        Some((_, ChoiceKind::CreatureTypeOtherThan(except))) => except,
        _ => return vec![(None, body.clone())],
    };
    let objects = g.live_objects().into_iter();
    let had: std::collections::HashSet<Subtype> = objects
        .flat_map(|o| g.obj(o).chars.subtypes.clone())
        .collect();
    // In the order of the list, whatever objects have them (the default would tell of hidden
    // ones). The first of the list too: an object with every creature type may be the only one.
    let list = (subtype_lists().creature.iter()).filter(|t| !except.contains(t));
    let types: Vec<Subtype> = (list.map(Subtype::new).enumerate())
        .filter(|(i, t)| *i == 0 || had.contains(t))
        .map(|(_, t)| t)
        .collect();
    let bodies = types.into_iter();
    bodies
        .filter_map(|t| with_type(body, &t).map(|b| (Some(t), b)))
        .collect()
}

/// The creature type the most objects that could be targets have, of those with enough of
/// them, and with targets that the spell can be paid for with if there are any: the default of
/// the choice. `None` if no type has any (the types of hidden cards aren't told).
fn default_type(
    g: &mut Game,
    id: ObjectId,
    body: &Body,
    ctx: &Ctx,
    costs: crate::cost_choices::Costs<'_>,
) -> Option<Subtype> {
    let mut found: Vec<(usize, Subtype, Body)> = Vec::new();
    for (t, body) in with_each_type(g, body) {
        let of = |s: &TargetSpec| g.legal_target_candidates(s, ctx, id).len();
        let n = body.targets.iter().map(of).sum();
        if n > 0 && g.targets_possible(&body.targets, ctx, id) {
            found.push((n, t?, body));
        }
    }
    found.sort_by_key(|(n, ..)| std::cmp::Reverse(*n));
    let mut tries = crate::target_costs::TRIES;
    let paid_for = costs.and_then(|(announcing, extra)| {
        announcing.undecided(g, |g| {
            (found.iter())
                .position(|(.., b)| announcing.targets_payable(g, extra, b, ctx, &mut tries))
        })
    });
    let best = paid_for.unwrap_or(0);
    found.into_iter().nth(best).map(|(_, t, _)| t)
}

/// Whether the choice of the spell or ability being resolved (`ctx.source`) was already
/// made with its targets: its leading `Effect::Choose` does nothing now. The record is
/// consumed, so any later choice of the same instructions is still made as it resolves.
pub fn take_chosen_with_targets(g: &mut Game, ctx: &Ctx) -> bool {
    ctx.source
        .and_then(|s| g.objects.get_mut(s.0 as usize))
        .and_then(|o| o.stack.as_mut())
        .is_some_and(|si| si.chosen_values.remove(&CHOSEN_WITH_TARGETS_KEY).is_some())
}

struct ChoiceWithTargets;

impl KeywordRules for ChoiceWithTargets {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn choose_with_targets(
        &self,
        g: &mut Game,
        stack_obj: ObjectId,
        body: &Body,
        ctx: &mut Ctx,
        costs: crate::cost_choices::Costs<'_>,
    ) -> bool {
        let Some((who, kind)) = leading_choice(body) else {
            return true;
        };
        let (who, kind) = (who.clone(), kind.clone());
        let p = g.eval_player(&who, ctx).unwrap_or(ctx.controller);
        let mut c = ctx.clone();
        c.source = Some(stack_obj);
        let default = default_type(g, stack_obj, body, ctx, costs);
        crate::choices::make_choice_or(g, p, &kind, &mut c, default.as_deref());
        if let Some(si) = g.objects[stack_obj.0 as usize].stack.as_mut() {
            si.chosen_values.insert(CHOSEN_WITH_TARGETS_KEY, 1);
        }
        true
    }
}

inventory::submit! { KeywordRegistration(&ChoiceWithTargets) }
