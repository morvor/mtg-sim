//! What a player may choose to do to an object (CR 608.2d): "you may transform ~", "you may have
//! ~ become a copy of that creature", "you may put a counter on it" are no options when that
//! can't happen (it has left the battlefield, it isn't double-faced, it can't have counters put
//! on it), so what follows "if you do" doesn't either (CR 118.3, 118.12).
//! [`crate::draw_rules::can_choose`] judges the other instructions.

use crate::ability::{Effect, Sel};
use crate::eval::Ctx;
use crate::events::CounterOrigin;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::ReplEvent;
use crate::transform_rules::{ability_may_transform, can_transform};
use crate::types::*;

/// Whether the instruction `e`, offered on its own, can be followed; `None` if this module
/// doesn't judge it.
pub fn possible(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    // (What's done to a permanent as it enters is how it enters, CR 614.1c.)
    if ctx.entering.is_some() {
        return None;
    }
    let there = |o: ObjectId| g.is_live(o) && !g.obj(o).phased_out;
    let in_play = |o: ObjectId| there(o) && g.obj(o).zone == Zone::Battlefield;
    match e {
        Effect::Transform { what } => can_turn_over(g, what, ctx),
        // (Gogo, Mysterious Mime; Magitek Scythe.)
        Effect::BecomeCopy { what, .. }
        | Effect::BecomeCopyExcept { what, .. }
        | Effect::Attach { what, .. } => one(g, what, ctx, &in_play),
        Effect::Modify { what, .. } => one(g, what, ctx, &there),
        // "You may reveal a creature card from among them. You may put it onto the battlefield":
        // not without such a card (Whiskervale Forerunner).
        Effect::Move {
            what: what @ Sel::Var(_),
            ..
        } => Some(!g.eval_sel(what, ctx).is_empty()),
        // Tapped (CR 701.26b), and not one that can't become untapped.
        Effect::Untap { what } => one(g, what, ctx, &|o| {
            in_play(o) && crate::draw_rules::could_untap(g, o)
        }),
        // "If a resolving spell or ability says that a player may put counters on one of those
        // objects, that player can't choose to do so." (Solemnity's rulings)
        Effect::AddCounters { what, kind, .. } => one(g, what, ctx, &|o| {
            there(o) && !crate::counter_rules::counters_prevented(g, o, kind)
        }),
        // "Players can't get counters."
        Effect::AddPlayerCounters { who, kind, .. } => {
            let players = g.eval_players(who, ctx);
            Some(players.into_iter().any(|p| can_get(g, p, kind)))
        }
        // "Other players can't gain control of them." (Guardian Beast)
        Effect::GainControl { what, who, .. } => {
            let p = g.eval_player(who, ctx)?;
            one(g, what, ctx, &|o| {
                in_play(o) && !crate::control_change::cant_gain(g, o, p)
            })
        }
        _ => None,
    }
}

/// Whether one that `what` refers to can transform or convert: a double-faced permanent that
/// hasn't since the ability was put onto the stack (CR 701.27d, 701.27g, 701.28d, 701.28f;
/// Aang, Master of Elements, Megatron, Tyrant).
pub fn can_turn_over(g: &Game, what: &Sel, ctx: &Ctx) -> Option<bool> {
    one(g, what, ctx, &|o| {
        can_transform(g, o) && ability_may_transform(g, o, ctx)
    })
}

/// Whether an object `what` refers to is `fit`, if it names what's meant one by one. (This
/// module doesn't judge what's done to a player.)
fn one(g: &Game, what: &Sel, ctx: &Ctx, fit: &dyn Fn(ObjectId) -> bool) -> Option<bool> {
    let named = matches!(
        what,
        Sel::This | Sel::TriggerObject | Sel::TriggerOtherObject | Sel::AttachedTo | Sel::Target(_)
    );
    let ok = |e: Entity| e.object().is_none_or(fit);
    named.then(|| g.eval_sel(what, ctx).into_iter().any(ok))
}

/// Whether the player can get counters of the kind.
fn can_get(g: &Game, p: PlayerId, kind: &str) -> bool {
    let target = Entity::Player(p);
    !crate::multiplayer::two_headed::cant_get_counters(g, target, kind)
        && !g.would_be_prevented(&ReplEvent::AddCounters {
            target,
            kind: kind.into(),
            n: 1,
            source: None,
            by: Some(p),
            origin: CounterOrigin::Effect,
        })
}
