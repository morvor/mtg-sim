//! "Counter target spell if it would destroy a land you control." (Equinox's granted
//! ability): as the ability resolves, the spell is checked for whether it would destroy a
//! permanent matching the filter if it resolved right then (Equinox's rulings: "determine
//! whether the targeted spell would destroy a land if it resolved right then"): an
//! instruction that destroys a target, all permanents of a kind, the permanent it's
//! attached to, or the spell's own source — not a random destruction, not one that
//! depends on a choice made as it resolves ("Will not counter a spell which would destroy
//! a land only if a choice is made"), not damage (lethal damage destroys by a game rule)
//! and not a sacrifice (rulings).
//!
//! Compiled as: note the permanents the spell would destroy ([`WOULD_DESTROY`], into
//! [`DESTROYED`]), then counter it if one of them matches.

use super::EffectPattern;
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase};
use crate::types::{Entity, ObjectId};

/// [`Effect::Custom`] prefix: `would destroy:<slot>` — notes in [`DESTROYED`] the
/// permanents the spell in target slot `<slot>` would destroy if it resolved now.
pub const WOULD_DESTROY: &str = "would destroy:";

/// The permanents the spell would destroy.
pub const DESTROYED: Var = vars::USER + 9764;

/// The condition "it would destroy a [filter]".
pub fn would_destroy(f: Filter) -> Condition {
    Condition::Exists(Filter::and(vec![
        Filter::In(Box::new(Sel::Var(DESTROYED))),
        f,
    ]))
}

fn counter_if_it_would_destroy(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("counter target spell if it would destroy ")?;
    let noun = r.strip_prefix("a ").or_else(|| r.strip_prefix("an "))?;
    let (f, false, tail) = parse_object_phrase(noun)? else {
        return None;
    };
    if !tail.trim().is_empty() {
        return None;
    }
    let slot = b.targets.len() as u8;
    b.targets
        .push(TargetSpec::object(Filter::SpellOnStack, "target spell"));
    Some(Effect::Seq(vec![
        Effect::Custom(format!("{WOULD_DESTROY}{slot}").into()),
        Effect::If {
            cond: would_destroy(Filter::and(vec![f, Filter::Permanent])),
            then: Box::new(Effect::CounterSpell {
                what: Sel::Target(slot),
            }),
            otherwise: Box::new(Effect::Noop),
        },
    ]))
}

inventory::submit! { EffectPattern { name: "counter target spell if it would destroy a [permanent]", priority: 100, parse: counter_if_it_would_destroy } }

/// The permanents `e` would destroy, resolving now with the spell's context.
fn destroyed_by(g: &Game, e: &Effect, sctx: &Ctx, out: &mut Vec<ObjectId>) {
    match e {
        Effect::Destroy { what, .. } => match what {
            Sel::Target(_) | Sel::AllTargets | Sel::All(_) | Sel::This | Sel::AttachedTo => {
                for o in g
                    .eval_sel(what, sctx)
                    .into_iter()
                    .filter_map(Entity::object)
                {
                    if g.is_live(o) && !out.contains(&o) {
                        out.push(o);
                    }
                }
            }
            // A choice made as it resolves, or at random: not known now.
            _ => {}
        },
        Effect::Seq(v) => v.iter().for_each(|e| destroyed_by(g, e, sctx, out)),
        Effect::If {
            cond,
            then,
            otherwise,
        } => {
            if g.eval_cond(cond, sctx) {
                destroyed_by(g, then, sctx, out)
            } else {
                destroyed_by(g, otherwise, sctx, out)
            }
        }
        Effect::AsPlayer { effect, .. } => destroyed_by(g, effect, sctx, out),
        _ => {}
    }
}

/// The permanents the spell `spell` would destroy if it resolved now.
fn would_be_destroyed(g: &Game, spell: ObjectId) -> Vec<ObjectId> {
    if !g.is_live(spell) || g.obj(spell).stack.is_none() {
        return vec![];
    }
    let body = g.spell_body(spell);
    let mut sctx = g.stack_ctx(spell);
    let chosen = g
        .obj(spell)
        .stack
        .as_deref()
        .map(|s| s.chosen.clone())
        .unwrap_or_default();
    // As the spell would resolve (`Game::exec_chosen`): each chosen mode's instructions with
    // that mode's own targets, then a modal spell's other instructions.
    let mut out = Vec::new();
    for cm in &chosen {
        sctx.targets = cm.targets.clone();
        let effect = match (cm.mode, &body.modal) {
            (Some(m), Some(modal)) => modal.modes.get(m).map(|mode| &mode.effect),
            _ => Some(&body.effect),
        };
        if let Some(e) = effect {
            destroyed_by(g, e, &sctx, &mut out);
        }
    }
    if body.modal.is_some() || chosen.is_empty() {
        destroyed_by(g, &body.effect, &sctx, &mut out);
    }
    out
}

struct WouldDestroy;

impl KeywordRules for WouldDestroy {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(slot) = name.strip_prefix(WOULD_DESTROY) else {
            return false;
        };
        let spell = slot
            .parse::<usize>()
            .ok()
            .and_then(|i| ctx.targets.get(i))
            .and_then(|v| v.first())
            .and_then(|e| e.object());
        let found = spell.map(|s| would_be_destroyed(g, s)).unwrap_or_default();
        ctx.set_var(DESTROYED, found.into_iter().map(Entity::Object).collect());
        true
    }
}

inventory::submit! { KeywordRegistration(&WouldDestroy) }
