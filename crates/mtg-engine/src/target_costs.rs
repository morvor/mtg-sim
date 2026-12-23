//! Which targets are offered for a spell being cast whose cost depends on them (CR 601.2c,
//! 601.2f): "This spell costs {2} less to cast if it targets a black permanent", strive's "for
//! each target beyond the first", Hinata, Dawn-Crowned's "Spells you cast cost {1} less to cast
//! for each target". The targets are chosen before the total cost is determined, and a spell
//! whose cost then can't be paid is an illegal casting that's reversed (CR 601.2h, 734.1): a
//! target, or a number of targets, that leaves the spell a cost its controller couldn't pay
//! whatever else they choose isn't offered, as an optional cost that couldn't be paid isn't
//! (`cost_choices::Announcing`).
//!
//! The check is optimistic: with later targets still to be chosen, some choice of those must
//! make the spell payable, and when there are too many to try (`TRIES`) every target is offered.
//! (Targets chosen for each player, by another player or at random aren't checked.)

use crate::ability::*;
use crate::cost_choices::Announcing;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::{Characteristics, ChosenMode};
use crate::types::*;

/// How many choices of targets are tried for one target slot.
const TRIES: u32 = 1500;

/// The spell being cast, whose modes are chosen, and what's announced of its cost.
pub(crate) struct TargetCosts<'a> {
    pub announcing: &'a Announcing<'a>,
    /// The additional costs announced, those of the modes chosen included.
    pub extra: Cost,
    /// The spell's modes chosen, in order, with their target slots (one, without a mode, for
    /// a spell that has none).
    pub modes: Vec<(Option<usize>, Vec<TargetSpec>)>,
}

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

/// What's offered for a slot: `(candidates, min, max)`.
type Offer = (Vec<Entity>, u32, u32);

/// Whether a cost change may depend on the targets of the spell with the characteristics
/// `chars`: one of its own, or another object's.
fn depends_on_targets(g: &Game, chars: &Characteristics) -> bool {
    let names =
        |j: serde_json::Result<String>| j.is_ok_and(|s| s.to_lowercase().contains("target"));
    chars.abilities.iter().any(|a| {
        matches!(&a.kind, AbilityKind::Static(s)
            if matches!(s.effect, StaticEffect::CostModifier(_)) && names(serde_json::to_string(s)))
    }) || g
        .statics
        .cost_modifiers
        .iter()
        .any(|(_, _, cm)| names(serde_json::to_string(cm)))
}

/// The slots left to fill: `(index among the modes, slot)`.
type Left = Vec<(usize, usize)>;

impl<'a> TargetCosts<'a> {
    /// `None` if the spell's cost doesn't depend on its targets.
    pub fn new(
        g: &Game,
        announcing: &'a Announcing<'a>,
        extra: &Cost,
        modal: Option<&Modal>,
        modes: Vec<(Option<usize>, Vec<TargetSpec>)>,
    ) -> Option<Self> {
        if modes.iter().all(|(_, s)| s.is_empty()) || !depends_on_targets(g, announcing.chars) {
            return None;
        }
        let mut extra = extra.clone();
        for m in modes.iter().filter_map(|(m, _)| *m) {
            if let Some(c) = modal.and_then(|modal| modal.modes[m].cost.as_ref()) {
                crate::casting::add_cost(&mut extra, c);
            }
        }
        Some(TargetCosts {
            announcing,
            extra,
            modes,
        })
    }

    /// `f` with the spell having the targets `chosen` for its modes, and its X.
    fn with<R>(&self, g: &mut Game, chosen: &[Vec<Vec<Entity>>], f: impl Fn(&Game, u32) -> R) -> R {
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
        let x = g.objects[id].stack.as_ref().and_then(|si| si.x);
        let r = f(g, x.unwrap_or(0).max(0) as u32);
        if let (Some(si), Some(before)) = (g.objects[id].stack.as_mut(), before) {
            si.chosen = before;
        }
        r
    }

    /// Whether the spell's total cost could be paid with the targets `chosen` for its modes.
    fn payable(&self, g: &mut Game, chosen: &[Vec<Vec<Entity>>]) -> bool {
        let a = self.announcing;
        self.with(g, chosen, |g, x| {
            g.payable_with_x(a.p, a.id, a.chars, a.opt, &self.extra, x)
        })
    }

    /// The spell's total cost with the targets `chosen` for its modes: its mana value, and all
    /// of it, to compare.
    fn cost(&self, g: &mut Game, chosen: &[Vec<Vec<Entity>>]) -> (u32, String) {
        let a = self.announcing;
        self.with(g, chosen, |g, x| {
            let costs = g.total_costs_with(a.p, a.id, a.chars, a.opt, x, &self.extra);
            let mana = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.mana_value());
            let least = costs.iter().map(mana).min().unwrap_or(0);
            (least, format!("{costs:?}"))
        })
    }

    /// The sets of `n` of the candidates that are tried: each candidate, with those that
    /// come first among the others.
    fn sets(cands: &[Entity], n: usize) -> Vec<Vec<Entity>> {
        if n == 0 {
            return vec![vec![]];
        }
        if n >= cands.len() {
            return vec![cands.to_vec()];
        }
        let with = |c: &Entity| {
            let others = cands.iter().filter(|o| *o != c).take(n - 1);
            std::iter::once(c).chain(others).copied().collect()
        };
        cands.iter().map(with).collect()
    }

    /// Whether the spell could be paid for with the targets `chosen` and some choice of those
    /// for the slots `left`.
    fn completable(
        &self,
        g: &mut Game,
        ctx: &Ctx,
        chosen: &mut Vec<Vec<Vec<Entity>>>,
        left: &[(usize, usize)],
        tries: &mut u32,
    ) -> bool {
        let Some((&(k, i), rest)) = left.split_first() else {
            *tries = tries.saturating_sub(1);
            return *tries > 0 && self.payable(g, chosen);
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
        let min = g.target_min(spec, &ctx);
        let max = (g.eval_value(&spec.max, &ctx).max(0) as usize).min(cands.len());
        for n in min..=max {
            for set in Self::sets(&cands, n) {
                if *tries == 0 {
                    return false;
                }
                chosen[k][i] = set;
                let ok = self.completable(g, &ctx, chosen, rest, tries);
                chosen[k][i] = vec![];
                if ok {
                    return true;
                }
            }
        }
        false
    }

    /// Of the `cands` for the slot `at`, of which `min` to `max` are chosen: those that could
    /// be among the targets of a spell that can be paid for, and how many of them could be.
    /// `None` if none of them is known to work, or there are too many to try.
    pub fn payable_targets(
        &self,
        g: &mut Game,
        ctx: &Ctx,
        at: &At<'_>,
        cands: &[Entity],
        min: u32,
        max: u32,
    ) -> Option<Offer> {
        let k = at.earlier.len();
        let mut chosen: Vec<Vec<Vec<Entity>>> =
            at.earlier.iter().map(|m| m.targets.clone()).collect();
        chosen.push(at.chosen.to_vec());
        for (_, specs) in &self.modes[k + 1..] {
            chosen.push(vec![vec![]; specs.len()]);
        }
        let mut left: Left = at.later.iter().map(|i| (k, *i)).collect();
        for (m, (_, specs)) in self.modes.iter().enumerate().skip(k + 1) {
            left.extend((0..specs.len()).map(|i| (m, i)));
        }
        let mut tries = TRIES;
        // Candidates with which the spell costs the same are tried as one. Those that make it
        // cheapest come first, so that a set of several is tried with the most helpful others.
        let mut classes: Vec<((u32, String), Vec<Entity>)> = Vec::new();
        for c in cands {
            chosen[k][at.slot] = vec![*c];
            let cost = self.cost(g, &chosen);
            match classes.iter_mut().find(|(k, _)| *k == cost) {
                Some((_, v)) => v.push(*c),
                None => classes.push((cost, vec![*c])),
            }
        }
        classes.sort_by_key(|((mana, _), _)| *mana);
        let sorted: Vec<Entity> = classes.iter().flat_map(|(_, v)| v.clone()).collect();
        let max = max.min(cands.len() as u32);
        let mut kept: Vec<Entity> = Vec::new();
        let mut numbers: Option<(u32, u32)> = None;
        let mut first: Option<Vec<Entity>> = None;
        for n in min..=max {
            for (_, class) in &classes {
                // (Each alone, with later targets to choose: which those can be may depend
                // on it.)
                let alike = if left.is_empty() { 1 } else { class.len() };
                for (j, c) in class.iter().take(alike).enumerate() {
                    if n == 0 && j > 0 {
                        break;
                    }
                    let others = sorted.iter().filter(|o| *o != c);
                    let set: Vec<Entity> = std::iter::once(c)
                        .chain(others)
                        .take(n as usize)
                        .copied()
                        .collect();
                    chosen[k][at.slot] = set.clone();
                    let ok = self.completable(g, ctx, &mut chosen, &left, &mut tries);
                    if tries == 0 {
                        return None;
                    }
                    if !ok {
                        continue;
                    }
                    numbers = Some((numbers.map_or(n, |(lo, _)| lo), n));
                    let like = if left.is_empty() && n > 0 {
                        &class[..]
                    } else {
                        &[]
                    };
                    for e in set.iter().chain(like) {
                        if !kept.contains(e) {
                            kept.push(*e);
                        }
                    }
                    first.get_or_insert(set);
                }
            }
        }
        let (lo, hi) = numbers?;
        let first = first?;
        // The first ones listed are the default answer: some that can be paid for.
        chosen[k][at.slot] = cands[..lo as usize].to_vec();
        let in_order = self.completable(g, ctx, &mut chosen, &left, &mut tries);
        let mut offered = if in_order { Vec::new() } else { first };
        for c in cands {
            if kept.contains(c) && !offered.contains(c) {
                offered.push(*c);
            }
        }
        Some((offered, lo, hi))
    }
}
