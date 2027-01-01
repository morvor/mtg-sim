//! Control-changing effects of resolving spells and abilities (CR 108.4, 613.1b):
//! [`Effect::GainControl`] and [`Effect::ExchangeControl`] (CR 701.12).
//!
//! A control change is planned first (the objects determined and the choices made) and
//! applied afterwards, so that "each player gains control of ..." can make every
//! player's choices before any control changes and change control of all of them at the
//! same time (CR 101.4, 608.2f; see `simultaneous.rs`).
//!
//! An exchange of control (CR 701.12) is between two sides: two permanents, or a spell and
//! a permanent ("exchange control of ~ and that spell"), or two groups of permanents each
//! controlled by one player ("those players exchange control of those creatures"). If
//! the whole exchange can't be done — an object is gone, the groups differ in size or one
//! side has several controllers — none of it is (CR 701.12a); if both sides have the same
//! controller it does nothing (CR 701.12b). Otherwise each side's controller gains
//! control of the other side at the same time. A spell whose control changes stays on
//! the stack; if it becomes a permanent, its new controller controls that permanent
//! (CR 608.3).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::{Affected, ContinuousEffect, Game};
use crate::object::Zone;
use crate::types::*;

/// A planned control change: who gains control of what, for how long.
#[derive(Clone, Debug)]
pub struct Grant {
    pub objs: Vec<ObjectId>,
    pub to: PlayerId,
    pub duration: Duration,
    /// How many of them `to` didn't control yet ("for each one they gained control of
    /// this way").
    pub changed: usize,
}

/// Determines what [`Effect::GainControl`] would do (making its choices), without
/// changing control. `None` if it does nothing.
pub fn plan_gain_control(
    g: &mut Game,
    what: &Sel,
    who: &PlayerRef,
    duration: &Duration,
    ctx: &mut Ctx,
) -> Option<Grant> {
    // CR 611.2b (Master Thief): a duration that ended, also while the ability waited (as in
    // `Game::exec`, which a simultaneous control change doesn't go through). A condition
    // about the affected objects ("for as long as that creature is enchanted") is checked
    // for them below.
    let about_affected = matches!(duration, Duration::WhileCondition(_));
    if (!about_affected && g.effect_expired(duration, ctx.source, ctx.controller))
        || crate::duration_windows::ended(g, duration, ctx)
    {
        return None;
    }
    // CR 702.26e: a phased-out permanent isn't among the objects it affects, even one it
    // names specifically.
    let objs: Vec<ObjectId> = g
        .resolve_objects(what, ctx)
        .into_iter()
        .filter(|o| g.is_live(*o) && !crate::kw::phasing::is_phased_out(g, *o))
        .collect();
    let p = g.eval_player(who, ctx)?;
    // "Other players can't gain control of them" (Guardian Beast): one the player can't gain
    // control of as the effect begins isn't among the objects it affects (CR 101.2, 611.2c),
    // so it doesn't change hands later, once the prohibition is gone (register
    // `stopped-control-gain-isnt-retried`).
    let objs: Vec<ObjectId> = objs.into_iter().filter(|o| !cant_gain(g, *o, p)).collect();
    if objs.is_empty() {
        return None;
    }
    if let Duration::WhileCondition(c) = duration {
        let mut c2 = ctx.clone();
        c2.set_var(
            vars::AFFECTED,
            objs.iter().map(|o| Entity::Object(*o)).collect(),
        );
        if !g.eval_cond(c, &c2) {
            return None;
        }
    }
    let changed = objs.iter().filter(|o| g.obj(**o).controller != p).count();
    Some(Grant {
        objs,
        to: p,
        // "for as long as they're the monarch": the player as the effect begins.
        duration: {
            let d = bind_duration_players(g, duration, ctx);
            crate::duration_refs::bind_duration_objects(g, &d, ctx)
        },
        changed,
    })
}

/// Whether `p` can't gain control of `o`, which someone else controls now.
fn cant_gain(g: &Game, o: ObjectId, p: PlayerId) -> bool {
    crate::prohibitions::control_gain_prohibited(g, o, g.obj(o).controller, p)
}

/// A "for as long as [player condition]" duration with the players it names fixed as the
/// effect begins ("for as long as they're the monarch": that player, CR 611.2b).
fn bind_duration_players(g: &Game, d: &Duration, ctx: &Ctx) -> Duration {
    let Duration::WhileCondition(Condition::PlayerMatches(r, f)) = d else {
        return d.clone();
    };
    if !matches!(
        r,
        PlayerRef::TriggerPlayer
            | PlayerRef::TriggerMover
            | PlayerRef::ControllerAsTriggered(_)
            | PlayerRef::Target(_)
            | PlayerRef::Iterated
    ) {
        return d.clone();
    }
    match g.eval_player(r, ctx) {
        Some(p) => {
            Duration::WhileCondition(Condition::PlayerMatches(PlayerRef::Player(p), f.clone()))
        }
        None => d.clone(),
    }
}

/// Creates the control-changing effect of a planned change (CR 613.1b). The caller
/// recomputes characteristics.
pub fn apply(g: &mut Game, grant: &Grant, ctx: &Ctx) {
    let objs: Vec<ObjectId> = grant
        .objs
        .iter()
        .copied()
        .filter(|o| g.is_live(*o))
        .collect();
    if objs.is_empty() {
        return;
    }
    let id = g.new_effect_id();
    let ts = g.new_timestamp();
    g.effects.push(ContinuousEffect {
        id,
        source: ctx.source,
        controller: ctx.controller,
        timestamp: ts,
        duration: grant.duration.clone(),
        affected: Affected::Objects(objs),
        mods: vec![Modification::SetController(PlayerRef::Player(grant.to))],
        layer1: None,
        created_turn: g.turn.number,
    });
    g.dirty = true;
}

/// Records a performed control change for "if they do" and "for each one they gained
/// control of this way".
pub fn record(grant: Option<&Grant>, ctx: &mut Ctx) {
    let changed = grant.map_or(0, |g| g.changed);
    ctx.prev_happened = changed > 0;
    if grant.is_some() {
        ctx.set_prev_value(changed as i64);
    }
}

/// [`Effect::GainControl`].
pub fn gain_control(g: &mut Game, what: &Sel, who: &PlayerRef, duration: &Duration, ctx: &mut Ctx) {
    // "If they do, ...": whether a player gained control of something.
    ctx.prev_happened = false;
    let Some(grant) = plan_gain_control(g, what, who, duration, ctx) else {
        return;
    };
    record(Some(&grant), ctx);
    apply(g, &grant, ctx);
    g.recompute();
}

/// Whether an object can have its control exchanged: a permanent or a spell. A phased-out
/// permanent can't be affected by it (CR 702.26b, 702.26e), so then no part of the
/// exchange happens (701.12a).
fn exchangeable(g: &Game, o: ObjectId) -> bool {
    g.is_live(o)
        && matches!(g.obj(o).zone, Zone::Battlefield | Zone::Stack)
        && !crate::kw::phasing::is_phased_out(g, o)
}

fn distinct(v: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = Vec::new();
    for o in v {
        if !out.contains(&o) {
            out.push(o);
        }
    }
    out
}

/// The one player controlling all of `objs`, if there is one.
fn sole_controller(g: &Game, objs: &[ObjectId]) -> Option<PlayerId> {
    let c = g.obj(*objs.first()?).controller;
    objs.iter().all(|o| g.obj(*o).controller == c).then_some(c)
}

/// The two sides of an exchange of what `a` and `b` name, as `objects` finds them: two equal
/// selections name two objects chosen together ("two target creatures controlled by different
/// players"). `None` if `objects` can't say what one of them names.
fn sides(
    a: &Sel,
    b: &Sel,
    mut objects: impl FnMut(&Sel) -> Option<Vec<ObjectId>>,
) -> Option<(Vec<ObjectId>, Vec<ObjectId>)> {
    let mut xs = distinct(objects(a)?);
    if serde_json::to_string(a).ok() == serde_json::to_string(b).ok() {
        let ys = xs.split_off(xs.len().min(1));
        return Some((xs, ys));
    }
    let mut ys = distinct(objects(b)?);
    ys.retain(|o| !xs.contains(o));
    Some((xs, ys))
}

/// The players who control each side, if the whole exchange can be made (CR 701.12a): as many
/// objects on one side as on the other, all of them there, and neither player unable to gain
/// control of the other's (Guardian Beast).
fn exchangers(g: &Game, xs: &[ObjectId], ys: &[ObjectId]) -> Option<(PlayerId, PlayerId)> {
    let (x, y) = (sole_controller(g, xs)?, sole_controller(g, ys)?);
    let stopped =
        |objs: &[ObjectId], p: PlayerId| x != y && objs.iter().any(|o| cant_gain(g, *o, p));
    let whole = xs.len() == ys.len() && xs.iter().chain(ys).all(|o| exchangeable(g, *o));
    (whole && !stopped(xs, y) && !stopped(ys, x)).then_some((x, y))
}

/// Whether control of what `a` and `b` name, as `objects` finds them, can be exchanged now, so
/// that a player may choose to (CR 608.2d): also if one player controls all of it, though then
/// the exchange does nothing (CR 701.12b; Perplexing Chimera ruling). `None` if `objects` can't say
/// what one of them names.
pub(crate) fn can_exchange(
    g: &Game,
    a: &Sel,
    b: &Sel,
    objects: impl FnMut(&Sel) -> Option<Vec<ObjectId>>,
) -> Option<bool> {
    sides(a, b, objects).map(|(xs, ys)| exchangers(g, &xs, &ys).is_some())
}

/// [`Effect::ExchangeControl`] (CR 701.12a, 701.12b).
pub fn exchange(g: &mut Game, a: &Sel, b: &Sel, ctx: &mut Ctx) {
    // Whether it happened is what "If you do" / "If you don't or can't make an exchange"
    // ask about.
    ctx.prev_happened = false;
    let Some((xs, ys)) = sides(a, b, |what| Some(g.resolve_objects(what, ctx))) else {
        return;
    };
    let Some((ca, cb)) = exchangers(g, &xs, &ys).filter(|(x, y)| x != y) else {
        return;
    };
    for (objs, to) in [(xs, cb), (ys, ca)] {
        let grant = Grant {
            changed: objs.len(),
            objs,
            to,
            duration: Duration::Permanent,
        };
        apply(g, &grant, ctx);
    }
    g.recompute();
    ctx.prev_happened = true;
}
