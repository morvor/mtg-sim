//! Objects that must be chosen as targets (CR 601.2c): "If any effects say that an object or
//! player must be chosen as a target, the player chooses targets so that they obey the maximum
//! possible number of such effects without violating any rules or effects that say that an
//! object or player can't be chosen as a target." (Coalition Honor Guard: "While an opponent is
//! choosing targets as part of casting a spell they control or activating an ability they
//! control, that player must choose at least one Flagbearer on the battlefield if able.")
//!
//! It's asked once of all the targets of a spell or ability, those of all its modes together,
//! as they're all chosen: one Flagbearer among them is enough. That goes for the number of
//! targets too, where the player announces it ("up to two target creatures", strive): it can't
//! be one that leaves no legal choice with such an object, if another number does (register
//! `flagbearer-must-be-chosen-whatever-the-number`). Such an object takes the place of a target
//! where it can, and is one more otherwise. What's announced before the targets (X, modes,
//! additional costs, CR 601.2b) is the player's to choose freely.
//! Targets another player chooses, or chosen at random, aren't that player's choice (Enroll in
//! the Coalition's ruling).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::{ChosenMode, StackKind};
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
    /// The targets, one of them replaced, or with one more.
    pub targets: Targets,
    /// Whether there are more or fewer targets than were chosen.
    pub renumbered: bool,
    /// The mode and the slot it's in, and the object chosen in its place.
    pub at: (usize, usize),
    pub with: Entity,
    /// Other targets of these slots of the mode, which aren't legal together with it, were
    /// replaced too, by the first ones that are.
    pub others: Vec<usize>,
}

/// Whether the effect says that `e` must be chosen.
fn must_be(g: &Game, (what, ctx): &(Filter, Ctx), e: &Entity) -> bool {
    e.object().is_some_and(|o| g.matches(o, what, ctx))
}

/// How many of the effects the targets obey.
fn obeyed(g: &Game, required: &Required, targets: &Targets) -> usize {
    let all = || targets.iter().flatten().flatten();
    let obey = |r: &&(Filter, Ctx)| all().any(|e| must_be(g, r, e));
    required.iter().filter(obey).count()
}

/// Whether the player casting the spell or activating the ability chooses the targets of the
/// slot.
fn chosen_freely(spec: &TargetSpec) -> bool {
    !spec.random && !spec.chosen_by_opponent && spec.chosen_by.is_none()
}

/// The most targets the slot `i` of a mode may have (CR 601.2c, 601.2d), given the targets
/// `mode` of the others: none if they aren't required at all (an unkicked spell's).
fn room(g: &Game, specs: &[TargetSpec], mode: &[Vec<Entity>], i: usize, ctx: &Ctx) -> usize {
    let mut ctx = ctx.clone();
    ctx.targets = mode.to_vec();
    let spec = &specs[i];
    if (spec.condition.as_ref()).is_some_and(|c| !g.eval_cond(c, &ctx)) {
        return 0;
    }
    match &spec.per_player {
        Some(_) => crate::per_player_targets::most(g, spec, &ctx),
        None => g.target_most(spec, &ctx),
    }
}

/// The targets a spell or ability is given, as they're chosen: what must be among them, the
/// slots of its modes, and the targets of the modes before the one they're chosen for.
pub(crate) struct Choosing<'a> {
    pub required: &'a Required,
    pub modes: &'a [&'a [TargetSpec]],
    pub earlier: &'a [ChosenMode],
}

impl Choosing<'_> {
    /// Of the candidates `cands` for the slot `i` of the mode after the `earlier` ones, those with
    /// which the most of the effects can be obeyed: the objects that must be chosen, first, and
    /// targets with which one can be for a slot chosen later (a creature whose controller has
    /// one, for "another target creature that player controls"). And whether fewer can be with
    /// no target for this slot. `mode`: the targets of this mode chosen so far; `later`: its
    /// slots whose targets are chosen later.
    pub fn best(
        &self,
        g: &Game,
        cands: &[Entity],
        (mode, i, later): (&[Vec<Entity>], usize, &[usize]),
        ctx: &Ctx,
        id: ObjectId,
    ) -> (Vec<Entity>, bool) {
        let spec = &self.modes[self.earlier.len()][i];
        if self.required.is_empty() || !chosen_freely(spec) {
            return (cands.to_vec(), false);
        }
        let with = |v: Vec<Entity>| {
            let mut mode = mode.to_vec();
            mode[i] = v;
            self.can_be_obeyed(g, &mode, later, ctx, id)
        };
        let none = with(vec![]);
        let alone = cands
            .iter()
            .filter(|e| goes_together(g, spec, &[**e], mode, ctx));
        let mut v: Vec<(Entity, usize)> = alone.map(|e| (*e, with(vec![*e]))).collect();
        let most = v.iter().map(|(_, n)| *n).max().unwrap_or(0);
        v.retain(|(_, n)| *n == most);
        let mut best: Vec<Entity> = v.into_iter().map(|(e, _)| e).collect();
        best.sort_by_key(|e| !self.required.iter().any(|r| must_be(g, r, e)));
        (best, most > none)
    }

    /// How many of the effects the targets chosen so far obey, or those for the slots left can.
    fn can_be_obeyed(
        &self,
        g: &Game,
        mode: &[Vec<Entity>],
        later: &[usize],
        ctx: &Ctx,
        id: ObjectId,
    ) -> usize {
        let k = self.earlier.len();
        let chosen = self.earlier.iter().flat_map(|m| &m.targets).chain(mode);
        let mut all: Vec<Entity> = chosen.flatten().copied().collect();
        let mut look = |specs: &[TargetSpec], mode: &[Vec<Entity>], j: usize| {
            if chosen_freely(&specs[j]) && room(g, specs, mode, j, ctx) > 0 {
                all.extend(legal_for(g, specs, mode, j, ctx, id));
            }
        };
        later.iter().for_each(|j| look(self.modes[k], mode, *j));
        for specs in &self.modes[k + 1..] {
            let none = vec![vec![]; specs.len()];
            (0..specs.len()).for_each(|j| look(specs, &none, j));
        }
        let can = |r: &&(Filter, Ctx)| all.iter().any(|e| must_be(g, r, e));
        self.required.iter().filter(can).count()
    }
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
    let mut v = match &specs[i].per_player {
        Some(_) => crate::per_player_targets::candidates(g, &specs[i], &ctx, id),
        None => g.legal_target_candidates(&specs[i], &ctx, id),
    };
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
                && for_players(g, &specs[j], &mode[j], &mode, ctx, id)
        }
    });
    ok.then_some((mode, changed))
}

/// Whether the targets `v` can be those of the slot `spec`, if they're chosen for each player.
fn for_players(
    g: &Game,
    spec: &TargetSpec,
    v: &[Entity],
    mode: &[Vec<Entity>],
    ctx: &Ctx,
    id: ObjectId,
) -> bool {
    spec.per_player.is_none() || {
        let mut ctx = ctx.clone();
        ctx.targets = mode.to_vec();
        crate::per_player_targets::players_of(g, spec, v, &ctx, id).is_some()
    }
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
/// place of one of the `targets` of the `modes`, or by choosing it too where there can be more
/// targets; none if the targets are already ones the player may choose. `ctx`: of the spell or
/// ability, no defending player chosen with its targets.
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
            if !chosen_freely(&specs[i]) {
                continue;
            }
            // (Not judged with this mode's later targets: those can change with it.)
            let mut before = targets[k].clone();
            before[i..].iter_mut().for_each(Vec::clear);
            let most = room(g, specs, &before, i, ctx);
            if most == 0 {
                continue;
            }
            let cands = legal_for(g, specs, &before, i, ctx, id);
            for e in &cands {
                if chosen.contains(e) || !required.iter().any(|r| must_be(g, r, e)) {
                    continue;
                }
                let with = |v: Vec<Entity>| {
                    let mut mode = targets[k].clone();
                    let renumbered = v.len() != chosen.len();
                    mode[i] = v;
                    let (mode, others) = made_legal(g, specs, mode, i, ctx, id)?;
                    let mut all = targets.clone();
                    all[k] = mode;
                    (obeyed(g, required, &all) > now).then_some(Way {
                        targets: all,
                        renumbered,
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
                if chosen.len() < most {
                    let v = [chosen.as_slice(), &[*e]].concat();
                    if goes_together(g, &specs[i], &v, &before, ctx) {
                        found.extend(with(v));
                    }
                }
                // Targets that must go together: others for those that can't go with it, as
                // many if possible.
                if let (true, Some(grp)) = (found.is_empty(), &specs[i].together) {
                    let mut ctx = ctx.clone();
                    ctx.targets = before.clone();
                    let fewest = g.target_min(&specs[i], &ctx).max(1);
                    let numbers = (fewest..=chosen.len()).rev();
                    let group = numbers.into_iter().find_map(|n| {
                        crate::target_groups::group_with(g, grp, *e, &cands, n, &ctx)
                    });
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
