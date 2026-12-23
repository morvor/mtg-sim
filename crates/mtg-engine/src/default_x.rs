//! Which values of X a spell being cast could be cast with (CR 601.2b, 601.2c, 601.2h): X
//! is announced with the costs and targets it implies, and the spell must then have enough
//! legal targets for that X ("Tap X target creatures") and a total cost that could be paid
//! with it, the parts that use X included ("Discard X cards", "Sacrifice X Mountains",
//! "Remove X loyalty counters from among planeswalkers you control"). The default X (and
//! the greatest X a player is offered) is the greatest such value (CLAUDE.md: a default
//! answer falls back to a legal choice).

use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::*;
use crate::types::*;

/// Whether `n` could be announced as X for the spell `id` that `p` is casting with `opt`,
/// with the additional costs `extra` announced so far: an optimistic check (the cost could
/// be paid, the targets could be chosen), never ruling out a value that could work.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spell_x_feasible(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    extra: &Cost,
    cast: &CastInfo,
    n: i64,
) -> bool {
    spell_x_cost_payable(g, p, id, chars, opt, extra, cast, n)
        && spell_x_targets_possible(g, p, id, cast, n)
}

/// Whether the total cost of the spell `id` with `n` as its X could be paid (an optimistic
/// check): with mana, and with what convoke, improvise and delve could pay of it, which
/// help pay the total cost determined with X (CR 702.51a, 702.126a, 702.66a; Chord of
/// Calling's, Whir of Invention's and Logic Knot's rulings), as when checking whether a
/// spell can be cast (`Game::can_begin_cast_checking`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spell_x_cost_payable(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    extra: &Cost,
    cast: &CastInfo,
    n: i64,
) -> bool {
    let mut ctx = Ctx::new(Some(id), p);
    ctx.x = n as i32;
    ctx.cast = Some(cast.clone());
    let costs = g.total_costs_with(p, id, chars, opt, n.max(0) as u32, extra);
    let mut pay = ctx;
    pay.cost_of = Some(crate::rule_statics::payment::CostOf::Spell);
    costs.into_iter().any(|mut cost| {
        crate::kw::payable_otherwise(g, p, id, chars, &opt.method, &mut cost);
        g.can_pay_cost_optimistic_in(p, &cost, Some(id), chars, &pay)
    })
}

/// Whether the spell `id` with `n` as its X would have enough legal targets, and modes
/// with them, for that X ("Tap X target creatures", CR 601.2c, 700.2a), with the additional
/// costs announced (`cast`): those of an entwined spell's every mode, those required only if
/// the spell was kicked.
pub(crate) fn spell_x_targets_possible(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    cast: &CastInfo,
    n: i64,
) -> bool {
    let mut ctx = Ctx::new(Some(id), p);
    ctx.x = n as i32;
    ctx.cast = Some(cast.clone());
    // A face-down spell has no targets (CR 708.2).
    if g.obj(id).face_down {
        return true;
    }
    let body = crate::keyword_impls::adjust_spell_body(g, id, g.spell_body(id));
    let possible = |specs: &[TargetSpec]| {
        let mut specs = specs.to_vec();
        for s in &mut specs {
            if s.condition.take().is_some_and(|c| !g.eval_cond(&c, &ctx)) {
                s.min = Value::Const(0);
                s.per_player = None;
            }
        }
        g.targets_possible(&specs, &ctx, id)
    };
    match &body.modal {
        None => possible(&body.targets),
        // As many modes with legal targets as it must have (CR 700.2a).
        Some(modal) => {
            let min = g.eval_value(&modal.min, &ctx).max(0) as usize;
            let needed = if modal.allow_repeat { min.min(1) } else { min };
            modal.optional || modal.modes.iter().filter(|m| possible(&m.targets)).count() >= needed
        }
    }
}
