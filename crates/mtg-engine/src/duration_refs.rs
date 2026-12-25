//! "For as long as" durations about objects the resolving spell or ability names (CR
//! 611.2b): "~ becomes a copy of that creature for as long as that creature remains
//! tapped" (Zygon Infiltrator), "gain control of target creature ... for as long as ~
//! remains tapped and that creature's power remains less than or equal to ~'s power" (Old
//! Man of the Sea).
//!
//! A continuous effect keeps no targets of its own, so the objects a duration's condition
//! names (a target, the triggering object, an object chosen or affected earlier in the
//! resolution) are fixed as the effect begins: each reference becomes the set of those
//! objects. An object that later leaves its zone is a new object (CR 400.7), which the
//! condition no longer sees ("remains tapped" is then false). A permanent it names that
//! phases out ends the duration ([`tracks_phased_out`], CR 702.26f).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::ObjectId;

/// Whether `s` is a reference to objects the resolution names (and so needs fixing).
fn is_referent(s: &Sel) -> bool {
    match s {
        Sel::Target(_) | Sel::TriggerObject | Sel::TriggerOtherObject | Sel::TriggerObjects => true,
        Sel::Var(v) => *v != vars::AFFECTED,
        _ => false,
    }
}

fn bind_sel(g: &mut Game, s: &Sel, ctx: &mut Ctx) -> Sel {
    if is_referent(s) {
        Sel::All(Filter::Objects(g.resolve_objects(s, ctx)))
    } else {
        s.clone()
    }
}

fn bind_value(g: &mut Game, v: &Value, ctx: &mut Ctx) -> Value {
    match v {
        Value::PowerOf(s) => Value::PowerOf(Box::new(bind_sel(g, s, ctx))),
        Value::ToughnessOf(s) => Value::ToughnessOf(Box::new(bind_sel(g, s, ctx))),
        Value::ManaValueOf(s) => Value::ManaValueOf(Box::new(bind_sel(g, s, ctx))),
        v => v.clone(),
    }
}

/// A filter naming such objects ("attached to that creature").
fn bind_filter(g: &mut Game, f: &Filter, ctx: &mut Ctx) -> Filter {
    match f {
        Filter::AttachedTo(s) => Filter::AttachedTo(Box::new(bind_sel(g, s, ctx))),
        Filter::And(v) => Filter::And(v.iter().map(|f| bind_filter(g, f, ctx)).collect()),
        f => f.clone(),
    }
}

/// Whether a filter asks what an object is attached to.
fn is_about_attachment(f: &Filter) -> bool {
    match f {
        Filter::AttachedTo(_) => true,
        Filter::And(v) => v.iter().any(is_about_attachment),
        _ => false,
    }
}

fn bind_cond(g: &mut Game, c: &Condition, ctx: &mut Ctx) -> Condition {
    match c {
        Condition::And(v) => Condition::And(v.iter().map(|c| bind_cond(g, c, ctx)).collect()),
        Condition::Or(v) => Condition::Or(v.iter().map(|c| bind_cond(g, c, ctx)).collect()),
        Condition::Not(c) => Condition::Not(Box::new(bind_cond(g, c, ctx))),
        Condition::SelMatches(s, f) => {
            let s = match s {
                // "for as long as this Equipment remains attached to it" (Assimilation Aegis,
                // Blade of Shared Souls): the Equipment is fixed like the others, since what's
                // known of it once it has left is still attached (CR 400.7).
                Sel::This if is_about_attachment(f) => {
                    Sel::All(Filter::Objects(ctx.source.into_iter().collect()))
                }
                s => bind_sel(g, s, ctx),
            };
            Condition::SelMatches(s, bind_filter(g, f, ctx))
        }
        Condition::SelNonEmpty(s) => Condition::SelNonEmpty(bind_sel(g, s, ctx)),
        Condition::Compare(a, cmp, b) => {
            Condition::Compare(bind_value(g, a, ctx), *cmp, bind_value(g, b, ctx))
        }
        c => c.clone(),
    }
}

/// The duration `d` with the objects its condition names fixed as the effect begins. Other
/// durations are returned unchanged.
pub fn bind_duration_objects(g: &mut Game, d: &Duration, ctx: &mut Ctx) -> Duration {
    match d {
        Duration::WhileCondition(c) => Duration::WhileCondition(bind_cond(g, c, ctx)),
        d => d.clone(),
    }
}

/// The objects a reference fixed as the effect began names ([`bind_sel`]; a rule effect's
/// "for as long as that creature has a duty counter on it" is fixed the same way, by
/// `Game::exec`'s `Effect::AddRestriction`).
fn tracked_by_sel(s: &Sel, out: &mut Vec<ObjectId>) {
    if let Sel::All(Filter::Objects(v)) = s {
        out.extend(v.iter().copied());
    }
}

fn tracked_by_value(v: &Value, out: &mut Vec<ObjectId>) {
    if let Value::PowerOf(s) | Value::ToughnessOf(s) | Value::ManaValueOf(s) = v {
        tracked_by_sel(s, out);
    }
}

fn tracked_by_filter(f: &Filter, out: &mut Vec<ObjectId>) {
    match f {
        Filter::AttachedTo(s) => tracked_by_sel(s, out),
        Filter::And(v) => v.iter().for_each(|f| tracked_by_filter(f, out)),
        _ => {}
    }
}

fn tracked_by_cond(c: &Condition, out: &mut Vec<ObjectId>) {
    match c {
        Condition::And(v) | Condition::Or(v) => v.iter().for_each(|c| tracked_by_cond(c, out)),
        Condition::Not(c) => tracked_by_cond(c, out),
        Condition::SelMatches(s, f) => {
            tracked_by_sel(s, out);
            tracked_by_filter(f, out);
        }
        Condition::SelNonEmpty(s) => tracked_by_sel(s, out),
        Condition::Compare(a, _, b) => {
            tracked_by_value(a, out);
            tracked_by_value(b, out);
        }
        _ => {}
    }
}

/// Whether the condition of a "for as long as" duration names, as fixed when the effect
/// began, a permanent that is phased out: the duration has ended (CR 702.26f: such
/// durations "end when that permanent phases out because they can no longer see it"; the
/// phasing cards' rulings: they "ignore phased-out objects", and expire if their conditions
/// are no longer met then). These are the objects the resolution named ("that creature's
/// power remains less than or equal to ~'s power", Old Man of the Sea; "for as long as that
/// creature remains tapped", Zygon Infiltrator; "for as long as it has a vow counter on
/// it", Promise of Loyalty). The affected objects (`vars::AFFECTED`) are left out where the
/// condition is checked (`Game::seen_by_duration`), and the source by the conditions about
/// it ("~ remains tapped", `untap_choice.rs`). A condition naming several objects (none in
/// the card pool does) ends as any of them phases out.
pub fn tracks_phased_out(g: &Game, c: &Condition) -> bool {
    let mut v = Vec::new();
    tracked_by_cond(c, &mut v);
    v.iter().any(|o| g.is_live(*o) && g.obj(*o).phased_out)
}
