//! Which targets are offered for a spell being cast whose cost depends on them (CR 601.2c,
//! 601.2f): "This spell costs {2} less to cast if it targets a black permanent", strive's "for
//! each target beyond the first", Hinata, Dawn-Crowned's "Spells you cast cost {1} less to cast
//! for each target". The targets are chosen before the total cost is determined, and a spell
//! whose cost then can't be paid is an illegal casting that's reversed (CR 601.2h, 734.1): a
//! target, or a number of targets, that leaves the spell a cost its controller couldn't pay
//! whatever else they choose isn't offered, as an optional cost that couldn't be paid isn't
//! (`cost_choices::Announcing`). The same search says which values of X and which modes leave
//! the spell targets with which it can be paid for ([`TargetCosts::possible`]).
//!
//! A choice is left out only once every way of completing it was tried. Candidates that make
//! no difference to each other are tried as one ([`TargetCosts::classes`]), and when there are
//! too many ways left ([`TRIES`]), every legal target is offered. Targets that leave out an
//! object that must be among them (a Flagbearer, `must_target`) aren't a choice the player has.
//! (Targets chosen for each player, by another player or at random are taken to work.)

use crate::ability::*;
use crate::casting::CastOption;
use crate::cost_choices::Announcing;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::{Characteristics, ChosenMode};
use crate::types::*;
use std::cell::RefCell;
use std::collections::HashMap;

/// How many choices of targets are tried for one question.
pub(crate) const TRIES: u32 = 2000;

/// The spell being cast, whose modes are chosen, and what's announced of its cost.
pub(crate) struct TargetCosts<'a> {
    pub announcing: &'a Announcing<'a>,
    /// The additional costs announced, those of the modes chosen included.
    pub extra: Cost,
    /// The spell's modes chosen, in order, with their target slots (one, without a mode, for
    /// a spell that has none).
    pub modes: Vec<(Option<usize>, Vec<TargetSpec>)>,
    /// What cost changes ask of a target ("if it targets a black permanent"), and for whom.
    asked: Vec<(Filter, Ctx)>,
    /// What must be among the targets (`must_target`).
    required: crate::must_target::Required,
    /// The total costs looked at so far, with their X, and whether they could be paid.
    seen: RefCell<HashMap<String, bool>>,
    /// What the cost changes make of each candidate, as the only target, by X and slot.
    alone: RefCell<HashMap<(u32, usize, usize, Entity), Alone>>,
}

/// What `asked` of a candidate holds, then what's `required` of it, and the total cost with it
/// as the only target.
type Alone = (Vec<bool>, Vec<bool>, String);

/// The slot of `TargetCosts::modes` targets are chosen for, and what's chosen before it.
pub(crate) struct At<'a> {
    /// The targets of the modes before this one.
    pub earlier: &'a [ChosenMode],
    pub slot: usize,
    /// The slots of this mode whose targets are chosen after this one's.
    pub later: &'a [usize],
    /// The targets chosen for this mode's slots.
    pub chosen: &'a [Vec<Entity>],
}

/// What's offered for a slot.
pub(crate) struct Offer {
    /// The candidates, those of `first` before the others.
    pub cands: Vec<Entity>,
    /// The fewest and the most that can be chosen.
    pub min: u32,
    pub max: u32,
    /// The fewest targets, the first ones listed, with which the spell can be paid for.
    pub first: Vec<Entity>,
}

/// Whether a cost change may depend on the targets of the spell with the characteristics
/// `chars`, cast with `opt`: one of its own, one of the permission it's cast with, or another
/// object's.
pub(crate) fn depends_on_targets(g: &Game, chars: &Characteristics, opt: &CastOption) -> bool {
    let names =
        |j: serde_json::Result<String>| j.is_ok_and(|s| s.to_lowercase().contains("target"));
    chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s)
            if matches!(s.effect, StaticEffect::CostModifier(_)) && names(serde_json::to_string(s)))
    }) || unless_targets(opt).is_some()
        || g.statics
            .cost_modifiers
            .iter()
            .any(|(_, _, cm)| names(serde_json::to_string(cm)))
}

/// "If that spell doesn't target a creature you control, it costs {8} more to cast this way":
/// what it must target, and the object that says so.
fn unless_targets(opt: &CastOption) -> Option<(&Filter, Option<ObjectId>)> {
    let c = opt.permission.as_ref()?;
    let (_, f) = c.terms.cost_increase_unless_targets.as_ref()?;
    Some((f, c.source))
}

/// The parts `Targets(...)` of a cost change written as `json`.
fn asked_of_targets(json: &serde_json::Value, out: &mut Vec<Filter>) {
    use serde_json::Value as J;
    match json {
        J::Object(m) => {
            for (k, v) in m {
                if k == "Targets" || k == "StackTargets" {
                    let f = J::Object([(k.clone(), v.clone())].into_iter().collect());
                    out.extend(serde_json::from_value::<Filter>(f));
                }
                asked_of_targets(v, out);
            }
        }
        J::Array(v) => v.iter().for_each(|v| asked_of_targets(v, out)),
        _ => {}
    }
}

/// Whether what can be chosen for `spec` depends on the targets of other slots ("another
/// target creature with the same controller").
fn depends_on_other_slots(spec: &TargetSpec) -> bool {
    let names = |j: serde_json::Result<String>| j.map_or(true, |s| s.contains("\"Target"));
    spec.related_to.is_some()
        || names(serde_json::to_string(&spec.what))
        || names(serde_json::to_string(&spec.condition))
        || names(serde_json::to_string(&(&spec.min, &spec.max)))
}

/// Calls `f` with each choice of `n` candidates that differs in how many of each class it
/// has, the first of each class, the first classes first, until it says to stop.
fn each_choice(
    classes: &[Vec<Entity>],
    n: usize,
    picked: &mut Vec<Entity>,
    f: &mut dyn FnMut(&[Entity]) -> bool,
) -> bool {
    if n == 0 {
        return f(picked);
    }
    let Some((class, rest)) = classes.split_first() else {
        return false;
    };
    if n > classes.iter().map(Vec::len).sum() {
        return false;
    }
    let before = picked.len();
    for k in (0..=n.min(class.len())).rev() {
        picked.extend(&class[..k]);
        let stop = each_choice(rest, n - k, picked, f);
        picked.truncate(before);
        if stop {
            return true;
        }
    }
    false
}

/// The slots left to fill: `(index among the modes, slot)`.
type Left = Vec<(usize, usize)>;

/// The targets chosen for each slot of each mode.
pub(crate) type Targets = Vec<Vec<Vec<Entity>>>;

impl<'a> TargetCosts<'a> {
    /// `None` if the spell's cost doesn't depend on its targets.
    pub fn new(
        g: &Game,
        announcing: &'a Announcing<'a>,
        extra: &Cost,
        modal: Option<&Modal>,
        modes: Vec<(Option<usize>, Vec<TargetSpec>)>,
    ) -> Option<Self> {
        if !depends_on_targets(g, announcing.chars, announcing.opt) {
            return None;
        }
        let mut extra = extra.clone();
        for m in modes.iter().filter_map(|(m, _)| *m) {
            if let Some(c) = modal.and_then(|modal| modal.modes[m].cost.as_ref()) {
                crate::casting::add_cost(&mut extra, c);
            }
        }
        let mut asked = Vec::new();
        let mut ask = |cm: serde_json::Result<serde_json::Value>, ctx: Ctx| {
            let mut fs = Vec::new();
            if let Ok(j) = cm {
                asked_of_targets(&j, &mut fs);
            }
            asked.extend(fs.into_iter().map(|f| (f, ctx.clone())));
        };
        let (p, id) = (announcing.p, announcing.id);
        for a in &announcing.chars.abilities {
            if let AbilityKind::Static(s) = &a.kind {
                if matches!(s.effect, StaticEffect::CostModifier(_)) {
                    ask(serde_json::to_value(s), Ctx::new(Some(id), p));
                }
            }
        }
        for (src, ctl, cm) in &g.statics.cost_modifiers {
            let mut ctx = Ctx::new(Some(*src), *ctl);
            ctx.event = Some(crate::object::EventInfo {
                object: Some(id),
                spell: Some(id),
                player: Some(p),
                ..Default::default()
            });
            ask(serde_json::to_value(cm), ctx);
        }
        if let Some((f, source)) = unless_targets(announcing.opt) {
            asked.push((Filter::Targets(Box::new(f.clone())), Ctx::new(source, p)));
        }
        Some(TargetCosts {
            announcing,
            extra,
            modes,
            asked,
            required: crate::must_target::required(g, p, id),
            seen: Default::default(),
            alone: Default::default(),
        })
    }

    /// `f` with the spell having the targets `chosen` for its modes, and its X.
    fn with<R>(&self, g: &mut Game, chosen: &Targets, f: impl Fn(&Game, u32) -> R) -> R {
        let id = self.announcing.id.0 as usize;
        let modes = self.modes.iter().enumerate();
        let chosen = modes
            .map(|(k, (mode, _))| ChosenMode {
                mode: *mode,
                targets: chosen.get(k).cloned().unwrap_or_default(),
                ..Default::default()
            })
            .collect();
        let si = g.objects[id].stack.as_mut();
        let before = si.map(|si| std::mem::replace(&mut si.chosen, chosen));
        // (With these targets chosen, nothing is left to assume.)
        let undecided = g.special.undecided.take();
        let x = g.objects[id].stack.as_ref().and_then(|si| si.x);
        let r = f(g, x.unwrap_or(0).max(0) as u32);
        g.special.undecided = undecided;
        if let (Some(si), Some(before)) = (g.objects[id].stack.as_mut(), before) {
            si.chosen = before;
        }
        r
    }

    /// Whether the spell's total cost could be paid with the targets `chosen` for its modes.
    pub fn payable(&self, g: &mut Game, chosen: &Targets) -> bool {
        let a = self.announcing;
        self.with(g, chosen, |g, x| {
            let costs = g.total_costs_with(a.p, a.id, a.chars, a.opt, x, &self.extra);
            let key = format!("{x} {costs:?}");
            if let Some(ok) = self.seen.borrow().get(&key) {
                return *ok;
            }
            let ok = g.payable_with_x(a.p, a.id, a.chars, a.opt, &self.extra, x);
            self.seen.borrow_mut().insert(key, ok);
            ok
        })
    }

    /// What the cost changes make of the candidate `c` for the slot `(k, i)` as the spell's
    /// only target.
    fn alone(&self, g: &mut Game, (k, i): (usize, usize), c: Entity) -> Alone {
        let modes = self.modes.iter();
        let mut chosen: Targets = modes.map(|(_, s)| vec![vec![]; s.len()]).collect();
        chosen[k][i] = vec![c];
        let a = self.announcing;
        self.with(g, &chosen, |g, x| {
            if let Some(seen) = self.alone.borrow().get(&(x, k, i, c)) {
                return seen.clone();
            }
            // Enough of every kind of mana that each reduction shows in the total cost.
            let mut plenty = self.extra.clone();
            let mana = "{99}{W}{W}{W}{U}{U}{U}{B}{B}{B}{R}{R}{R}{G}{G}{G}{C}{C}{C}";
            if let Some(m) = crate::mana::ManaCost::parse(mana) {
                crate::casting::add_cost(&mut plenty, &Cost::mana(m));
            }
            let asked = self.asked.iter().map(|(f, ctx)| g.matches(a.id, f, ctx));
            let is = |(f, ctx): &(Filter, Ctx)| c.object().is_some_and(|o| g.matches(o, f, ctx));
            let required = self.required.iter().map(is);
            let cost = g.total_costs_with(a.p, a.id, a.chars, a.opt, x, &plenty);
            let seen: Alone = (asked.collect(), required.collect(), format!("{cost:?}"));
            self.alone.borrow_mut().insert((x, k, i, c), seen.clone());
            seen
        })
    }

    /// The candidates `cands` for the slot `(k, i)` in classes that make no difference to
    /// what the spell costs or to the targets left for the slots `left`, given the targets
    /// `chosen` for others.
    fn classes(
        &self,
        g: &mut Game,
        ctx: &Ctx,
        chosen: &Targets,
        (k, i): (usize, usize),
        cands: &[Entity],
        left: &[(usize, usize)],
    ) -> Vec<Vec<Entity>> {
        // (The differential harness is told what each choice costs, not what's taken for the same
        // here.)
        if crate::costs_export::recording_targets()
            || self.modes[k].1[i].together.is_some()
            || left
                .iter()
                .any(|(m, j)| *m == k && depends_on_other_slots(&self.modes[*m].1[*j]))
        {
            return cands.iter().map(|c| vec![*c]).collect();
        }
        // The targets of the slots left.
        let later: Vec<Vec<Entity>> = left
            .iter()
            .map(|(m, j)| {
                let mut ctx = ctx.clone();
                ctx.targets = chosen[*m].clone();
                g.legal_target_candidates(&self.modes[*m].1[*j], &ctx, self.announcing.id)
            })
            .collect();
        let taken: Vec<Entity> = chosen.iter().flatten().flatten().copied().collect();
        let seen: Vec<Alone> = cands.iter().map(|c| self.alone(g, (k, i), *c)).collect();
        // (What only one possible target is asked for, "spells that target this creature cost
        // {2} more", makes no difference but to the cost. With another that could be chosen for
        // any slot, or is, it does: the two cost less together than apart.)
        let mut asked_of: Vec<(Entity, Vec<bool>)> = Vec::new();
        let mut note = |e: Entity, v: Vec<bool>| match asked_of.iter_mut().find(|(o, _)| *o == e) {
            Some((_, w)) => w.iter_mut().zip(v).for_each(|(a, b)| *a |= b),
            None => asked_of.push((e, v)),
        };
        cands
            .iter()
            .zip(&seen)
            .for_each(|(c, (v, ..))| note(*c, v.clone()));
        if !self.asked.is_empty() {
            for (at, v) in left.iter().zip(&later) {
                v.iter().for_each(|c| note(*c, self.alone(g, *at, *c).0));
            }
            for (m, slots) in chosen.iter().enumerate() {
                for (j, v) in slots.iter().enumerate() {
                    v.iter().for_each(|c| note(*c, self.alone(g, (m, j), *c).0));
                }
            }
        }
        let shared: Vec<bool> = (0..self.asked.len())
            .map(|f| asked_of.iter().filter(|(_, v)| v[f]).count() > 1)
            .collect();
        let mut out: Vec<((Vec<bool>, String), Vec<Entity>)> = Vec::new();
        for (c, (asked, required, cost)) in cands.iter().zip(seen) {
            let mut bits: Vec<bool> = asked.iter().zip(&shared).map(|(a, s)| *a && *s).collect();
            bits.extend(later.iter().map(|v| v.contains(c)));
            bits.push(taken.contains(c));
            bits.extend(required);
            let key = (bits, cost);
            match out.iter_mut().find(|(k, _)| *k == key) {
                Some((_, v)) => v.push(*c),
                None => out.push((key, vec![*c])),
            }
        }
        out.into_iter().map(|(_, v)| v).collect()
    }

    /// Whether the player may choose the targets `chosen`: no object that must be a target
    /// could be one in the place of another (`must_target`).
    fn obeys(&self, g: &Game, ctx: &Ctx, chosen: &Targets) -> bool {
        self.required.is_empty() || {
            let modes: Vec<&[TargetSpec]> = self.modes.iter().map(|(_, s)| &s[..]).collect();
            let id = self.announcing.id;
            crate::must_target::ways(g, &self.required, &modes, chosen, ctx, id).is_empty()
        }
    }

    /// Whether the spell could be paid for with the targets `chosen` and some choice of those
    /// for the slots `left`. (Not known once `tries` is 0.)
    fn completable(
        &self,
        g: &mut Game,
        ctx: &Ctx,
        chosen: &mut Targets,
        left: &[(usize, usize)],
        tries: &mut u32,
    ) -> bool {
        let Some((&(k, i), rest)) = left.split_first() else {
            *tries = tries.saturating_sub(1);
            // (The differential harness's record; off unless enabled.)
            if crate::costs_export::recording_targets() && self.obeys(g, ctx, chosen) {
                let a = self.announcing;
                self.with(g, chosen, |g, x| {
                    crate::costs_export::targets_tried(g, a.p, a.id, a.chars, a.opt, x, &self.extra)
                });
            }
            return *tries > 0 && self.payable(g, chosen) && self.obeys(g, ctx, chosen);
        };
        let spec = &self.modes[k].1[i];
        let mut ctx = ctx.clone();
        ctx.targets = chosen[k].clone();
        let skipped = spec
            .condition
            .as_ref()
            .is_some_and(|c| !g.eval_cond(c, &ctx));
        if skipped {
            return self.completable(g, &ctx, chosen, rest, tries);
        }
        if spec.per_player.is_some() || spec.chosen_by_opponent || spec.chosen_by.is_some() {
            return true;
        }
        let mut cands = g.legal_target_candidates(spec, &ctx, self.announcing.id);
        for d in &spec.distinct_from {
            if let Some(v) = chosen[k].get(*d as usize) {
                cands.retain(|c| !v.contains(c));
            }
        }
        cands.retain(|c| crate::target_groups::related_ok(g, spec, &[*c], &chosen[k], &ctx));
        let min = g.target_min(spec, &ctx);
        let mut max = (g.eval_value(&spec.max, &ctx).max(0) as usize).min(cands.len());
        // (At least 1 of what's divided for each of them, CR 601.2d.)
        if let Some(d) = &spec.divide {
            if !crate::stack::amount_awaits_costs(d, &ctx) {
                max = max.min(g.eval_value(d, &ctx).max(0) as usize);
            }
        }
        if max < min {
            return false;
        }
        let classes = self.classes(g, &ctx, chosen, (k, i), &cands, rest);
        for n in min..=max {
            let mut picked = Vec::new();
            let found = each_choice(&classes, n, &mut picked, &mut |set| {
                if !crate::must_target::goes_together(g, spec, set, &chosen[k], &ctx) {
                    *tries = tries.saturating_sub(1);
                    return *tries == 0;
                }
                chosen[k][i] = set.to_vec();
                *tries == 0 || self.completable(g, &ctx, chosen, rest, tries)
            });
            chosen[k][i] = vec![];
            if found || *tries == 0 {
                return found && *tries > 0;
            }
        }
        false
    }

    /// Whether the spell could be paid for with some targets for all its slots. `None` if
    /// there are too many to try.
    pub fn possible(&self, g: &mut Game, ctx: &Ctx, tries: &mut u32) -> Option<bool> {
        let modes = self.modes.iter();
        let mut chosen: Targets = modes.map(|(_, s)| vec![vec![]; s.len()]).collect();
        let modes = self.modes.iter().enumerate();
        let left: Left = modes
            .flat_map(|(k, (_, s))| (0..s.len()).map(move |i| (k, i)))
            .collect();
        let ok = self.completable(g, ctx, &mut chosen, &left, tries);
        (ok || *tries > 0).then_some(ok)
    }

    /// Of the `cands` for the slot `at`, of which `min` to `max` are chosen: those that could
    /// be among the targets of a spell that can be paid for, and how many of them could be.
    /// `None` if none of them is known to work. All of them if there are too many ways to try.
    pub fn payable_targets(
        &self,
        g: &mut Game,
        ctx: &Ctx,
        at: &At<'_>,
        cands: &[Entity],
        min: u32,
        max: u32,
    ) -> Option<Offer> {
        let (k, i) = (at.earlier.len(), at.slot);
        let mut chosen: Targets = at.earlier.iter().map(|m| m.targets.clone()).collect();
        chosen.push(at.chosen.to_vec());
        for (_, specs) in &self.modes[k + 1..] {
            chosen.push(vec![vec![]; specs.len()]);
        }
        let mut left: Left = at.later.iter().map(|i| (k, *i)).collect();
        for (m, (_, specs)) in self.modes.iter().enumerate().skip(k + 1) {
            left.extend((0..specs.len()).map(|i| (m, i)));
        }
        let mut tries = TRIES;
        let max = max.min(cands.len() as u32);
        let classes = self.classes(g, ctx, &chosen, (k, i), cands, &left);
        let class_of = |e: &Entity| classes.iter().position(|v| v.contains(e));
        let mut kept = vec![false; classes.len()];
        let mut numbers: Option<(u32, u32)> = None;
        let mut first: Option<Vec<Entity>> = None;
        let spec = &self.modes[k].1[i];
        for n in min..=max {
            // (The first ones listed, if they work, for a default answer.)
            let listed = &cands[..n as usize];
            if first.is_none()
                && crate::must_target::goes_together(g, spec, listed, &chosen[k], ctx)
            {
                chosen[k][i] = cands[..n as usize].to_vec();
                if self.completable(g, ctx, &mut chosen, &left, &mut tries) {
                    first = Some(cands[..n as usize].to_vec());
                }
            }
            each_choice(&classes, n as usize, &mut Vec::new(), &mut |set| {
                if !crate::must_target::goes_together(g, spec, set, &chosen[k], ctx) {
                    tries = tries.saturating_sub(1);
                    return tries == 0;
                }
                let known = numbers.is_some_and(|(_, hi)| hi == n);
                if known && set.iter().all(|e| class_of(e).is_some_and(|c| kept[c])) {
                    return known && kept.iter().all(|k| *k);
                }
                chosen[k][i] = set.to_vec();
                if self.completable(g, ctx, &mut chosen, &left, &mut tries) {
                    numbers = Some((numbers.map_or(n, |(lo, _)| lo), n));
                    set.iter().filter_map(class_of).for_each(|c| kept[c] = true);
                    first.get_or_insert_with(|| set.to_vec());
                }
                tries == 0
            });
            if tries == 0 {
                break;
            }
        }
        let first = first?;
        let (min, max) = if tries == 0 { (min, max) } else { numbers? };
        let works = |c: &Entity| tries == 0 || class_of(c).is_some_and(|c| kept[c]);
        let mut offered = first.clone();
        for c in cands {
            if works(c) && !offered.contains(c) {
                offered.push(*c);
            }
        }
        Some(Offer {
            cands: offered,
            min,
            max,
            first,
        })
    }
}
