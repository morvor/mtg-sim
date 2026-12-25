//! Which values of X a spell being cast could be cast with (CR 601.2b, 601.2c, 601.2h): X
//! is announced with the costs and targets it implies, and the spell must then have enough
//! legal targets for that X ("Tap X target creatures") and a total cost that could be paid
//! with it, the parts that use X included ("Discard X cards", "Sacrifice X Mountains",
//! "Remove X loyalty counters from among planeswalkers you control"). The default X (and
//! the greatest X a player is offered) is the greatest such value (CLAUDE.md: a default
//! answer falls back to a legal choice).

use crate::ability::*;
use crate::casting::{cost_part_has_x, CastOption, MAX_PROPOSED_X};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::*;
use crate::types::*;

/// Whether a cost of a spell with the characteristics `chars`, cast with `opt`, has an X for
/// its controller to announce (CR 107.3a, 601.2b): its mana cost, the alternative cost paid
/// instead, or an additional cost, `extra` (those announced so far) included.
pub(crate) fn cost_has_x(chars: &Characteristics, opt: &CastOption, extra: &Cost) -> bool {
    let mana_x = |c: &Cost| c.mana.as_ref().is_some_and(|m| m.has_x());
    let any_x = |c: &Cost| mana_x(c) || c.parts.iter().any(cost_part_has_x);
    let instead = match &opt.alt_cost {
        // An X in any part of an alternative cost ("Flashback—{1}{U}, Exile X blue cards
        // from your graveyard").
        Some(c) => any_x(c),
        None => chars.mana_cost.as_ref().is_some_and(|m| m.has_x()),
    };
    instead
        || any_x(extra)
        // A variable additional cost ("As an additional cost to cast this spell, pay X
        // life", CR 607.2j).
        || chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(StaticAbility {
                effect:
                    StaticEffect::CostModifier(CostModifier {
                        applies_to: CostTarget::ThisSpell,
                        change: CostChange::AdditionalCost(c),
                        ..
                    }),
                ..
            }) if any_x(c))
        })
        || opt.extra_cost.as_ref().is_some_and(mana_x)
}

/// Whether a spell with the characteristics `chars` has an {X} in its mana cost and is cast
/// paying neither that nor an alternative cost that includes X ("without paying its mana
/// cost"): unless its text defines X, only 0 can be announced (CR 107.3b).
pub(crate) fn unpaid_x(chars: &Characteristics, opt: &CastOption) -> bool {
    chars.mana_cost.as_ref().is_some_and(|m| m.has_x())
        && opt.alt_cost.as_ref().is_some_and(|c| {
            !c.mana.as_ref().is_some_and(|m| m.has_x()) && !c.parts.iter().any(cost_part_has_x)
        })
}

/// Whether 0 is a value the X of `card` could have as `p` casts it with `opt`, as a spell with
/// the characteristics `chars`: its text doesn't rule it out ("X can't be 0", CR 107.3a) or
/// define X as something else (CR 107.3c). True for a spell that has no X.
pub(crate) fn zero_announceable(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
) -> bool {
    if !cost_has_x(chars, opt, &Cost::free()) && !unpaid_x(chars, opt) {
        return true;
    }
    let rules = crate::payment_rules::spell_rules_for(chars, &opt.method);
    crate::payment_rules::x_minimum(&rules) <= 0
        && crate::payment_rules::x_allowed(g, &rules, &Ctx::new(Some(card), p))
            .is_none_or(|v| v.contains(&0))
}

/// The values other than 0 that the X of `card` could have as `p` casts it with `opt`, as a
/// spell with the characteristics `chars`: those its text allows ("X can't be greater than
/// ...", CR 107.3a), up to the mana `p` could have, or [`MAX_PROPOSED_X`] if that's more (X may
/// be reduced, or paid some other way), or those its text defines (CR 107.3c). Whether they
/// could be paid for isn't checked.
pub(crate) fn announceable(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
) -> impl Iterator<Item = u32> {
    let rules = crate::payment_rules::spell_rules_for(chars, &opt.method);
    let ctx = Ctx::new(Some(card), p);
    let allowed = crate::payment_rules::x_allowed(g, &rules, &ctx);
    let max = match &allowed {
        Some(values) => values.iter().copied().max().unwrap_or(0),
        // Without an X to pay for, or with one that can only be 0 (CR 107.3b), no others.
        None if unpaid_x(chars, opt) || !cost_has_x(chars, opt, &Cost::free()) => 0,
        None => (g.max_mana_available(p) as i64).max(MAX_PROPOSED_X as i64),
    };
    let cap = crate::payment_rules::x_maximum(g, &rules, &ctx).unwrap_or(max);
    let min = crate::payment_rules::x_minimum(&rules).max(1);
    (min..=max.min(cap))
        .filter(move |n| allowed.as_ref().is_none_or(|v| v.contains(n)))
        .map(|n| n as u32)
}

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
/// check): with mana (only what may be spent on X on that; mana of any type where a permission
/// says so, CR 609.4b, 118.14), and with what convoke, improvise and delve could pay of it,
/// which help pay the total cost determined with X (CR 702.51a, 702.126a, 702.66a; Chord of
/// Calling's, Whir of Invention's and Logic Knot's rulings), as when checking whether a spell can
/// be cast (`Game::can_begin_cast_checking`).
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
    let pay = paying_with_x(p, id, cast, n);
    some_total_cost(g, p, id, chars, opt, extra, n, |cost, x_left| {
        let before = generic(&cost);
        let cost = g.with_other_ways_of_paying(p, id, chars, opt, cost);
        let x_left = crate::payment_rules::x_left(x_left, before, generic(&cost));
        // ("Spend only black mana on X.")
        let on_x = g.spend_on_x(p, id, chars, opt, x_left);
        let terms = opt.permission.as_ref();
        g.can_pay_spell_cost_in(p, &cost, id, chars, terms, &pay, on_x)
    })
}

/// Whether the total cost of the spell `id` with `n` as its X is paid if its controller makes
/// no choice about that: [`spell_x_cost_payable`] judged as the casting pays it, with mana that
/// may be spent on the spell (CR 106.6), and with what its keywords pay by default
/// ([`crate::kw::payable_by_default`]), so nothing is tapped both for mana and for convoke or
/// improvise (CR 118.3), and no opponent helps (assist, CR 702.132a). The default X is the
/// greatest that is.
#[allow(clippy::too_many_arguments)]
pub(crate) fn spell_x_paid_by_default(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    extra: &Cost,
    cast: &CastInfo,
    n: i64,
) -> bool {
    let pay = paying_with_x(p, id, cast, n);
    let has_x = cost_has_x(chars, opt, extra);
    some_total_cost(g, p, id, chars, opt, extra, n, |cost, x_left| {
        let before = generic(&cost);
        let cost = g.with_other_ways_of_spending(p, id, chars, opt, cost);
        crate::kw::payable_by_default(g, p, id, &cost, |g, rest, by, strictly| {
            let spend = strictly.then(|| {
                let x_left = crate::payment_rules::x_left(x_left, before, generic(rest));
                g.spell_spend(p, id, chars, opt, extra, has_x, x_left)
            });
            g.rest_payable(p, id, chars, opt, n.max(0) as u32, rest, by, spend, &pay)
        })
    })
}

/// The most permanents that convoke or improvise could tap for a spell with which each value of
/// X is judged with every choice they'd make by default.
const FEW: usize = 5;

/// The greatest of the `values` of X that `legal` allows for the spell `id` and `paid` holds for
/// ([`spell_x_paid_by_default`]). With more than [`FEW`] permanents to tap for it, a value takes
/// long to judge: only the usual choices are tried then, and it's looked for by halving, as if a
/// smaller X always cost less (so too where there are many values).
pub(crate) fn greatest_paid(
    g: &mut Game,
    p: PlayerId,
    id: ObjectId,
    values: std::ops::RangeInclusive<i64>,
    paid: impl Fn(&mut Game, i64) -> bool,
    mut legal: impl FnMut(&mut Game, i64) -> bool,
) -> Option<i64> {
    let (min, max) = (*values.start(), *values.end());
    let crowded = crate::kw::could_be_tapped_for(g, p, id) > FEW;
    if !crowded && max - min < 16 {
        return values.rev().find(|n| paid(g, *n) && legal(g, *n));
    }
    let before = std::mem::replace(&mut g.special.short_search, crowded);
    // Every value less than `known` is paid for, and `too_much` isn't. (First the likeliest.)
    let (mut known, mut too_much, mut next) = (min, max + 1, max);
    while known < too_much {
        match paid(g, next) {
            true => known = next + 1,
            false => too_much = next,
        }
        next = (known + too_much) / 2;
    }
    let mut less = (min..known).rev();
    let found = less.find(|n| legal(g, *n) && (n + 1 == known || paid(g, *n)));
    g.special.short_search = before;
    // (If none is, other choices are the likeliest to pay for the least.)
    found.or_else(|| values.into_iter().find(|n| legal(g, *n)))
}

fn generic(c: &Cost) -> u32 {
    c.mana.as_ref().map_or(0, |m| m.generic_amount())
}

/// The context the parts of the total cost of the spell `id` with `n` as its X are paid in.
fn paying_with_x(p: PlayerId, id: ObjectId, cast: &CastInfo, n: i64) -> Ctx {
    let mut ctx = Ctx::new(Some(id), p);
    ctx.x = n as i32;
    ctx.cast = Some(cast.clone());
    ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Spell);
    ctx
}

/// Whether `f` holds for one of the total costs the spell `id` could have with `n` as its X,
/// given with how much of its generic mana X still stands for.
#[allow(clippy::too_many_arguments)]
fn some_total_cost(
    g: &Game,
    p: PlayerId,
    id: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    extra: &Cost,
    n: i64,
    f: impl Fn(Cost, u32) -> bool,
) -> bool {
    let x = n.max(0) as u32;
    let ways = g.total_cost_ways(p, id, chars, opt, x, extra);
    ways.into_iter().any(|w| {
        let costs = g.raised_to_minimum_total(p, id, chars, opt, x, &w.cost);
        costs.into_iter().any(|c| f(c, w.x_left))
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
        None => crate::kw::choice_with_targets::with_each_type(g, &body)
            .iter()
            .any(|(_, body)| possible(&body.targets)),
        // As many modes with legal targets as it must have (CR 700.2a).
        Some(modal) => {
            let min = g.eval_value(&modal.min, &ctx).max(0) as usize;
            let needed = if modal.allow_repeat { min.min(1) } else { min };
            modal.optional || modal.modes.iter().filter(|m| possible(&m.targets)).count() >= needed
        }
    }
}
