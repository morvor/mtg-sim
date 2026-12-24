//! Objects that must be chosen as targets (CR 601.2c): "If any effects say that an object or
//! player must be chosen as a target, the player chooses targets so that they obey the maximum
//! possible number of such effects without violating any rules or effects that say that an
//! object or player can't be chosen as a target." (Coalition Honor Guard: "While an opponent is
//! choosing targets as part of casting a spell they control or activating an ability they
//! control, that player must choose at least one Flagbearer on the battlefield if able.")
//!
//! It's asked once of all the targets of a spell or ability, those of all its modes together,
//! as they're all chosen: one Flagbearer among them is enough. How many targets there are is
//! announced before they're chosen and doesn't change (register
//! `flagbearer-among-the-announced-number`), so such an object takes the place of a target.
//! Targets another player chooses, or chosen at random, aren't that player's choice (Enroll in
//! the Coalition's ruling), nor are those chosen for each player looked at.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::StackKind;
use crate::target_costs::Targets;
use crate::types::*;

/// What must be chosen as a target, each in the context of the effect that says so.
pub(crate) type Required = Vec<(Filter, Ctx)>;

/// What `p` must choose as targets of the spell or ability `id`, as they cast or activate it.
pub(crate) fn required(g: &Game, p: PlayerId, id: ObjectId) -> Required {
    if !matches!(
        g.obj(id).stack.as_deref().map(|s| &s.kind),
        Some(StackKind::Spell | StackKind::Activated { .. })
    ) {
        return vec![];
    }
    let statics = g.statics.restrictions.iter();
    let effects = g.rule_effects.iter();
    statics
        .map(|(s, c, r)| (r, Some(*s), *c))
        .chain(effects.map(|e| (&e.restriction, e.source, e.controller)))
        .filter_map(|(r, source, controller)| {
            let Restriction::MustTarget { chooser, what } = r else {
                return None;
            };
            let ctx = Ctx::new(source, controller);
            g.player_filter_matches(chooser, p, &ctx)
                .then(|| (what.clone(), ctx))
        })
        .collect()
}

/// Targets that obey one more of the effects than those chosen.
pub(crate) struct Way {
    /// The targets, one of them replaced.
    pub targets: Targets,
    /// The mode and the slot it's in, and the object chosen in its place.
    pub at: (usize, usize),
    pub with: Entity,
    /// Other targets of these slots of the mode, which aren't legal together with it, were
    /// replaced too, by the first ones that are.
    pub others: Vec<usize>,
}

/// How many of the effects the targets obey.
fn obeyed(g: &Game, required: &Required, targets: &Targets) -> usize {
    let is = |f: &Filter, ctx: &Ctx, e: &Entity| e.object().is_some_and(|o| g.matches(o, f, ctx));
    let all = || targets.iter().flatten().flatten();
    let obeys = |(f, ctx): &&(Filter, Ctx)| all().any(|e| is(f, ctx, e));
    required.iter().filter(obeys).count()
}

/// Whether the player casting the spell or activating the ability chooses the targets of the
/// slot, among all of them.
fn chosen_freely(spec: &TargetSpec) -> bool {
    !spec.random
        && !spec.chosen_by_opponent
        && spec.chosen_by.is_none()
        && spec.per_player.is_none()
}

/// The legal choices for the slot `i` of a mode with the slots `specs`, given the targets
/// `mode` of the others.
pub(crate) fn legal_for(
    g: &Game,
    specs: &[TargetSpec],
    mode: &[Vec<Entity>],
    i: usize,
    ctx: &Ctx,
    id: ObjectId,
) -> Vec<Entity> {
    let mut ctx = ctx.clone();
    ctx.targets = mode.to_vec();
    let mut v = g.legal_target_candidates(&specs[i], &ctx, id);
    v.retain(|c| {
        (0..specs.len()).all(|j| {
            j == i || !crate::target_groups::must_differ(specs, i, j) || !mode[j].contains(c)
        }) && crate::target_groups::related_ok(g, &specs[i], &[*c], mode, &ctx)
    });
    v
}

/// The targets of the slots of a mode, that of the slot `i` just changed, with those of others
/// that aren't legal any more replaced, and the slots they're in. `None` if they can't be.
pub(crate) fn made_legal(
    g: &Game,
    specs: &[TargetSpec],
    mut mode: Vec<Vec<Entity>>,
    i: usize,
    ctx: &Ctx,
    id: ObjectId,
) -> Option<(Vec<Vec<Entity>>, Vec<usize>)> {
    let mut changed = Vec::new();
    // (Those chosen later depend on those chosen before them.)
    for j in (0..specs.len()).filter(|j| *j != i) {
        if mode[j].is_empty() || !chosen_freely(&specs[j]) {
            continue;
        }
        let legal = legal_for(g, specs, &mode, j, ctx, id);
        if mode[j].iter().all(|e| legal.contains(e)) {
            continue;
        }
        let n = mode[j].len();
        let mut v: Vec<Entity> = mode[j].clone();
        v.retain(|e| legal.contains(e));
        let more: Vec<Entity> = legal.into_iter().filter(|e| !v.contains(e)).collect();
        v.extend(more.into_iter().take(n - v.len()));
        if v.len() < n {
            return None;
        }
        mode[j] = v;
        changed.push(j);
    }
    // The changed ones leave the first one legal, and go together.
    let ok = (0..specs.len()).all(|j| {
        mode[j].is_empty() || !chosen_freely(&specs[j]) || {
            let legal = legal_for(g, specs, &mode, j, ctx, id);
            mode[j].iter().all(|e| legal.contains(e))
                && (j == i || goes_together(g, &specs[j], &mode[j], &mode, ctx))
        }
    });
    ok.then_some((mode, changed))
}

pub(crate) fn goes_together(
    g: &Game,
    spec: &TargetSpec,
    v: &[Entity],
    mode: &[Vec<Entity>],
    ctx: &Ctx,
) -> bool {
    let mut ctx = ctx.clone();
    ctx.targets = mode.to_vec();
    (spec.together.as_ref()).is_none_or(|grp| crate::target_groups::group_ok(g, grp, v, &ctx))
}

/// Each way of obeying more of the effects by putting an object that must be chosen in the
/// place of one of the `targets` of the `modes`; none if the targets are already ones the
/// player may choose. `ctx`: of the spell or ability, no defending player chosen with its
/// targets.
pub(crate) fn ways(
    g: &Game,
    required: &Required,
    modes: &[&[TargetSpec]],
    targets: &Targets,
    ctx: &Ctx,
    id: ObjectId,
) -> Vec<Way> {
    let mut out: Vec<Way> = Vec::new();
    if required.is_empty() {
        return out;
    }
    let now = obeyed(g, required, targets);
    if now == required.len() {
        return out;
    }
    for (k, specs) in modes.iter().enumerate() {
        for i in 0..specs.len() {
            let chosen = &targets[k][i];
            if chosen.is_empty() || !chosen_freely(&specs[i]) {
                continue;
            }
            // (Not judged with this mode's later targets: those can change with it.)
            let mut before = targets[k].clone();
            before[i..].iter_mut().for_each(Vec::clear);
            let cands = legal_for(g, specs, &before, i, ctx, id);
            for e in &cands {
                let must = |(f, c): &(Filter, Ctx)| e.object().is_some_and(|o| g.matches(o, f, c));
                if chosen.contains(e) || !required.iter().any(must) {
                    continue;
                }
                let with = |v: Vec<Entity>| {
                    let mut mode = targets[k].clone();
                    mode[i] = v;
                    let (mode, others) = made_legal(g, specs, mode, i, ctx, id)?;
                    let mut all = targets.clone();
                    all[k] = mode;
                    (obeyed(g, required, &all) > now).then_some(Way {
                        targets: all,
                        at: (k, i),
                        with: *e,
                        others,
                    })
                };
                let mut found: Vec<Way> = Vec::new();
                for j in 0..chosen.len() {
                    let mut v = chosen.clone();
                    v[j] = *e;
                    if goes_together(g, &specs[i], &v, &before, ctx) {
                        found.extend(with(v));
                    }
                }
                // Targets that must go together: others for those that can't go with it.
                if let (true, Some(grp)) = (found.is_empty(), &specs[i].together) {
                    let mut ctx = ctx.clone();
                    ctx.targets = before.clone();
                    let group =
                        crate::target_groups::group_with(g, grp, *e, &cands, chosen.len(), &ctx);
                    found.extend(group.and_then(with).map(|mut w| {
                        w.others.push(i);
                        w
                    }));
                }
                out.extend(found);
            }
        }
    }
    out
}
