//! Which targets are offered for a spell being cast, or an ability being activated, whose cost
//! depends on them (CR 601.2c, 601.2f, 602.2b): "This spell costs {2} less to cast if it targets a black permanent", strive's "for
//! each target beyond the first", Hinata, Dawn-Crowned's "Spells you cast cost {1} less to cast
//! for each target", Kopala, Warden of Waves's "Abilities your opponents activate that target a
//! Merfolk you control cost {2} more to activate", or whose cost has an amount they set (Urgent
//! Necropsy's evidence). The targets are chosen before the total cost is determined, and a spell
//! whose cost then can't be paid is an illegal casting that's reversed (CR 601.2h, 734.1): a
//! target, or a number of targets, that leaves the spell a cost its controller couldn't pay
//! whatever else they choose isn't offered, as an optional cost that couldn't be paid isn't
//! (`cost_choices::Announcing`). The same search says which values of X and which modes leave
//! the spell targets with which it can be paid for ([`TargetCosts::possible`]).
//!
//! A choice is left out only once every way of completing it was tried. Candidates that make
//! no difference to each other are tried as one ([`TargetCosts::classes`]), and when there are
//! too many ways left ([`TRIES`]), every legal target is offered. Targets that leave out an
//! object that must be among them (a Flagbearer, `must_target`), or too few to have one, aren't
//! a choice the player has.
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

/// An activated ability on the stack whose targets are being chosen, and what's announced of
/// its cost.
pub(crate) struct Activating<'a> {
    pub p: PlayerId,
    /// The ability on the stack, and its source.
    pub id: ObjectId,
    pub src: ObjectId,
    pub a: &'a Ability,
    pub act: &'a ActivatedAbility,
    /// The alternative cost to be paid rather than its activation cost.
    pub alt: Option<&'a Cost>,
    /// The source's characteristics as it was activated.
    pub chars: &'a Characteristics,
    /// What its cost is read in, its X included.
    pub ctx: Ctx,
}

/// What targets are chosen for whose cost will be paid.
#[derive(Clone, Copy)]
pub(crate) enum Paying<'a> {
    /// A spell, with the additional costs announced for it.
    Spell(&'a Announcing<'a>, &'a Cost),
    Ability(&'a Activating<'a>),
}

impl<'a> Paying<'a> {
    /// The spell, for what's only announced for spells.
    pub fn spell(self) -> crate::cost_choices::Costs<'a> {
        match self {
            Paying::Spell(a, extra) => Some((a, extra)),
            Paying::Ability(_) => None,
        }
    }

    /// Who pays, and the object on the stack.
    fn payer(self) -> (PlayerId, ObjectId) {
        match self {
            Paying::Spell(a, _) => (a.p, a.id),
            Paying::Ability(a) => (a.p, a.id),
        }
    }

    /// Whether what's to be paid may depend on the targets.
    fn depends_on_targets(self, g: &Game) -> bool {
        match self {
            Paying::Spell(a, _) => depends_on_targets(g, a.chars, a.opt),
            Paying::Ability(a) => {
                own_changes_look_at_targets(a.act)
                    || g.statics
                        .cost_modifiers
                        .iter()
                        .any(|(_, _, cm)| ability_change_looks_at_targets(cm))
            }
        }
    }

    /// The modes of `modal` among `available` with which what's to be paid could be, as
    /// [`Announcing::payable_modes`] says.
    pub fn payable_modes(
        self,
        g: &mut Game,
        modal: &Modal,
        available: &[usize],
        (min, most): (u32, u32),
        ctx: &Ctx,
    ) -> Option<crate::cost_choices::PayableModes> {
        if let Paying::Spell(a, extra) = self {
            return a.payable_modes(g, extra, modal, available, (min, most), ctx);
        }
        if !self.depends_on_targets(g) {
            return None;
        }
        let mut tries = TRIES;
        let mut sets = crate::cost_choices::sets_of_modes(modal, available, (min, most))?;
        let all = sets.len();
        sets.retain(|set| {
            let slots = |m: &usize| (Some(*m), modal.modes[*m].targets.clone());
            TargetCosts::new(g, self, Some(modal), set.iter().map(slots).collect())
                .is_none_or(|c| tries == 0 || c.possible(g, ctx, &mut tries).unwrap_or(true))
        });
        if sets.len() == all {
            return None;
        }
        let most = sets.iter().map(|s| s.len() as u32).max()?;
        let in_one = |m: &usize| sets.iter().any(|s| s.contains(m));
        let modes = available.iter().copied().filter(in_one).collect();
        Some((modes, most, Some(sets)))
    }
}

/// Whether a change of an activated ability's cost ("Equip abilities you activate that target
/// this creature cost {3} less to activate") looks at the ability's targets.
fn ability_change_looks_at_targets(cm: &CostModifier) -> bool {
    use crate::activation_costs::mentions_targets;
    match &cm.applies_to {
        CostTarget::Spells(_) | CostTarget::ThisSpell => false,
        CostTarget::ActivatedAbilities(s) if s.targeting.is_some() => true,
        _ => mentions_targets(&cm.change),
    }
}

/// Whether what an ability says of its own cost ("This ability costs {1} less to activate if
/// it targets a creature with power 3 or less") looks at its targets.
fn own_changes_look_at_targets(act: &ActivatedAbility) -> bool {
    use crate::activation_costs::mentions_targets;
    act.own_cost_changes
        .iter()
        .any(|c| mentions_targets(&c.change) || c.condition.as_ref().is_some_and(mentions_targets))
}

/// The spell being cast or ability being activated, whose modes are chosen, and what's
/// announced of its cost.
pub(crate) struct TargetCosts<'a> {
    paying: Paying<'a>,
    /// The object on the stack.
    id: ObjectId,
    /// The additional costs announced, those of the modes chosen included.
    extra: Cost,
    /// The spell's modes chosen, in order, with their target slots (one, without a mode, for
    /// a spell that has none).
    pub modes: Vec<(Option<usize>, Vec<TargetSpec>)>,
    /// What cost changes ask of a target ("if it targets a black permanent"), and for whom.
    asked: Vec<(Filter, Ctx)>,
    /// Whether candidates that cost as much alone may not with other targets ("if it targets
    /// two creatures you control"): each is tried.
    apart: bool,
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
        paying: Paying<'a>,
        modal: Option<&Modal>,
        modes: Vec<(Option<usize>, Vec<TargetSpec>)>,
    ) -> Option<Self> {
        if !paying.depends_on_targets(g) {
            return None;
        }
        let mut extra = match paying {
            Paying::Spell(_, extra) => extra.clone(),
            Paying::Ability(_) => Cost::free(),
        };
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
        let (p, id) = paying.payer();
        if let Paying::Spell(a, _) = paying {
            for a in &a.chars.abilities {
                if let AbilityKind::Static(s) = &a.kind {
                    if matches!(s.effect, StaticEffect::CostModifier(_)) {
                        ask(serde_json::to_value(s), Ctx::new(Some(id), p));
                    }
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
        let targets = |f: &Filter| Filter::Targets(Box::new(f.clone()));
        match paying {
            Paying::Spell(a, _) => {
                if let Some((f, source)) = unless_targets(a.opt) {
                    asked.push((targets(f), Ctx::new(source, p)));
                }
            }
            Paying::Ability(_) => {
                for (src, ctl, cm) in &g.statics.cost_modifiers {
                    if let CostTarget::ActivatedAbilities(s) = &cm.applies_to {
                        let f = s.targeting.as_ref().map(targets);
                        asked.extend(f.map(|f| (f, Ctx::new(Some(*src), *ctl))));
                    }
                }
            }
        }
        let slots = modes.iter().map(|(_, s)| s.len()).sum::<usize>();
        let several = slots > 1
            || modes
                .iter()
                .flat_map(|(_, s)| s)
                .any(|s| !matches!(s.max, Value::Const(..=1)));
        let apart = matches!(paying, Paying::Ability(a) if own_changes_look_at_targets(a.act));
        Some(TargetCosts {
            paying,
            id,
            extra,
            modes,
            asked,
            apart: apart && several,
            required: crate::must_target::required(g, p, id),
            seen: Default::default(),
            alone: Default::default(),
        })
    }

    /// `f` with the spell having the targets `chosen` for its modes, and its X.
    fn with<R>(&self, g: &mut Game, chosen: &Targets, f: impl Fn(&Game, u32) -> R) -> R {
        let id = self.id.0 as usize;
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

    /// The total costs with the targets the object now has, with `plus` added to what's paid.
    fn totals(&self, g: &Game, x: u32, plus: Option<&Cost>) -> Vec<Cost> {
        let with = |c: &Cost| {
            let mut c = c.clone();
            if let Some(plus) = plus {
                crate::casting::add_cost(&mut c, plus);
            }
            c
        };
        match self.paying {
            Paying::Spell(a, _) => {
                g.total_costs_with(a.p, a.id, a.chars, a.opt, x, &with(&self.extra))
            }
            Paying::Ability(a) => {
                let mut act = a.act.clone();
                act.cost = with(&act.cost);
                let alt = a.alt.map(with);
                g.ability_total_costs_with(a.p, a.src, a.a, &act, Some(a.id), x, alt.as_ref())
            }
        }
    }

    /// Whether the total cost could be paid with the targets `chosen` for the modes.
    pub fn payable(&self, g: &mut Game, chosen: &Targets) -> bool {
        self.with(g, chosen, |g, x| {
            let costs = self.totals(g, x, None);
            let key = format!("{x} {costs:?}");
            if let Some(ok) = self.seen.borrow().get(&key) {
                return *ok;
            }
            let ok = match self.paying {
                Paying::Spell(a, _) => g.payable_with_x(a.p, a.id, a.chars, a.opt, &self.extra, x),
                Paying::Ability(a) => {
                    let ctx =
                        crate::activation_costs::with_ability_targets(g, a.ctx.clone(), Some(a.id));
                    let announced = |c| crate::cost_rules::as_announced(g, a.id, c);
                    let costs = costs.into_iter().map(announced).collect();
                    g.activation_payable(a.p, a.src, a.a, a.chars, costs, &ctx)
                }
            };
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
        self.with(g, &chosen, |g, x| {
            if let Some(seen) = self.alone.borrow().get(&(x, k, i, c)) {
                return seen.clone();
            }
            // Enough of every kind of mana that each reduction shows in the total cost.
            let mana = "{99}{W}{W}{W}{U}{U}{U}{B}{B}{B}{R}{R}{R}{G}{G}{G}{C}{C}{C}";
            let plenty = crate::mana::ManaCost::parse(mana).map(Cost::mana);
            let asked = self.asked.iter().map(|(f, ctx)| g.matches(self.id, f, ctx));
            let is = |(f, ctx): &(Filter, Ctx)| c.object().is_some_and(|o| g.matches(o, f, ctx));
            let required = self.required.iter().map(is);
            let cost = self.totals(g, x, plenty.as_ref());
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
            || self.apart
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
                g.legal_target_candidates(&self.modes[*m].1[*j], &ctx, self.id)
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
    /// could be one in the place of another, or one more (`must_target`).
    fn obeys(&self, g: &Game, ctx: &Ctx, chosen: &Targets) -> bool {
        self.required.is_empty() || {
            let modes: Vec<&[TargetSpec]> = self.modes.iter().map(|(_, s)| &s[..]).collect();
            crate::must_target::ways(g, &self.required, &modes, chosen, ctx, self.id).is_empty()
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
            if let Paying::Spell(a, _) = self.paying {
                if crate::costs_export::recording_targets() && self.obeys(g, ctx, chosen) {
                    let (p, id, extra) = (a.p, a.id, &self.extra);
                    self.with(g, chosen, |g, x| {
                        crate::costs_export::targets_tried(g, p, id, a.chars, a.opt, x, extra)
                    });
                }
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
        let mut cands = g.legal_target_candidates(spec, &ctx, self.id);
        for d in &spec.distinct_from {
            if let Some(v) = chosen[k].get(*d as usize) {
                cands.retain(|c| !v.contains(c));
            }
        }
        cands.retain(|c| crate::target_groups::related_ok(g, spec, &[*c], &chosen[k], &ctx));
        let min = g.target_min(spec, &ctx);
        let max = g.target_most(spec, &ctx).min(cands.len());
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
