//! Additional costs a spell's own text lets its controller choose as it's cast
//! (CR 601.2b): "As an additional cost to cast this spell, you may [cost]" and
//! "As an additional cost to cast this spell, [cost] or [cost]" — and those other objects
//! offer for it ("As an additional cost to cast green permanent spells, you may pay 2
//! life.", `kw/offered_costs.rs`).
//!
//! The choice is announced before targets are chosen; the cost is added to the total cost
//! and paid with the rest of it (CR 601.2f–h). The name of what was chosen is recorded in
//! the spell's `CastInfo::paid`, which conditions such as "If a Dragon was beheld" check
//! (CR 701.4b).
//!
//! [`Announcing`] decides which of a spell's optional costs, those of its keywords (kicker,
//! replicate) included, and of its modes with costs (spree, tiered, escalate) are offered:
//! those that could be paid with the rest of its total cost.

use crate::ability::*;
use crate::casting::{add_cost, CastOption};
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::ManaCost;
use crate::object::{CastMethod, Characteristics, ChosenMode};
use crate::types::*;
use smol_str::SmolStr;

/// The spell's own optional additional costs and additional-cost choices.
pub(crate) fn own_choices(chars: &Characteristics) -> Vec<CostChange> {
    chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::CostModifier(CostModifier {
                    applies_to: CostTarget::ThisSpell,
                    change:
                        c @ (CostChange::OptionalAdditionalCost { .. }
                        | CostChange::AdditionalCostChoice(_)),
                    ..
                }) => Some(c.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Whether a spell can be paid for with some option of each of its own choices between
/// additional costs ("As an additional cost to cast this spell, discard a card or pay 3
/// life"), one of which must be paid (CR 118.8, 601.2b, 601.2h). `payable`: whether the total
/// cost could be paid with these additional costs.
pub(crate) fn some_choice_payable(
    chars: &Characteristics,
    payable: &dyn Fn(&Cost) -> bool,
) -> bool {
    fn with_each(left: &[CostChange], extra: &Cost, payable: &dyn Fn(&Cost) -> bool) -> bool {
        match left.split_first() {
            None => payable(extra),
            Some((CostChange::AdditionalCostChoice(options), left)) => {
                options.iter().any(|(_, cost)| {
                    let mut with = extra.clone();
                    add_cost(&mut with, cost);
                    with_each(left, &with, payable)
                })
            }
            Some((_, left)) => with_each(left, extra, payable),
        }
    }
    with_each(&own_choices(chars), &Cost::free(), payable)
}

/// The modes of a spell that could be paid for, the most of them that could together, and the
/// sets that could, if not all of those are ([`Announcing::payable_modes`]).
pub(crate) type PayableModes = (Vec<usize>, u32, Option<Vec<Vec<usize>>>);

/// The most times a repeatable cost is tried: one that could be paid this often is offered
/// without a limit.
const MANY_TIMES: u32 = 1000;

/// How many values of X are tried to see whether an additional cost must be paid.
const XS_TRIED: i64 = 40;

/// The most sets of modes that are looked at one by one.
const SETS_COMBINED: usize = 256;

/// The spell `id` that `p` is casting with `opt`, whose additional costs are being announced
/// (CR 601.2b).
pub struct Announcing<'a> {
    pub p: PlayerId,
    pub id: ObjectId,
    pub chars: &'a Characteristics,
    pub opt: &'a CastOption,
    /// The names of the optional costs that won't be paid ([`Self::declines`]).
    pub declined: std::cell::RefCell<Vec<SmolStr>>,
}

/// The spell whose cost depends on what's being chosen, with the additional costs announced for
/// it (none for an ability, or a spell whose cost isn't paid).
pub type Costs<'a> = Option<(&'a Announcing<'a>, &'a Cost)>;

impl<'a> Announcing<'a> {
    pub fn new(p: PlayerId, id: ObjectId, chars: &'a Characteristics, opt: &'a CastOption) -> Self {
        Announcing {
            p,
            id,
            chars,
            opt,
            declined: Default::default(),
        }
    }

    /// Notes that the optional cost recorded as `name` won't be paid: it was offered and
    /// declined, or it couldn't be paid. A cost change that depends on it doesn't apply as
    /// the costs offered after it are judged.
    pub fn declines(&self, name: &SmolStr) {
        self.declined.borrow_mut().push(name.clone());
    }

    /// `f` with the choices still to be made for the spell, those of its optional costs that
    /// weren't declined included, taken to be the ones that make it cheapest
    /// (`spell_costs::undecided`).
    pub fn undecided<R>(&self, g: &mut Game, f: impl FnOnce(&mut Game) -> R) -> R {
        let id = g.special.undecided.replace(self.id);
        let declined = std::mem::replace(&mut g.special.declined, self.declined.borrow().clone());
        let r = f(g);
        g.special.undecided = id;
        g.special.declined = declined;
        r
    }

    /// Whether the spell could be paid for with the additional costs `extra` and those
    /// recorded as `paid`, with choices still to be made that make it cheapest.
    fn payable(&self, g: &mut Game, extra: &Cost, paid: Vec<SmolStr>) -> bool {
        let id = self.id;
        // (How many times it's kicked is how many targets some spells have.)
        let set = |g: &mut Game, (kicked, names): (u32, Vec<SmolStr>)| {
            let cast = g.objects[id.0 as usize]
                .stack
                .as_mut()
                .map(|si| &mut si.cast)?;
            Some((
                std::mem::replace(&mut cast.times_kicked, kicked),
                std::mem::replace(&mut cast.paid, names),
            ))
        };
        let before = set(g, (times_kicked(&paid), paid));
        // (Its X, if that has been announced already: as its modes are chosen.)
        let x = g.obj(id).stack.as_deref().and_then(|si| si.x);
        let ok = self.undecided(g, |g| match x {
            Some(x) if x > 0 => g.payable_with_x(self.p, id, self.chars, self.opt, extra, x as u32),
            _ => g.total_cost_payable(self.p, id, self.chars, self.opt, extra),
        });
        if let Some(before) = before {
            set(g, before);
        }
        ok
    }

    /// [`Self::payable`] with `cost`, recorded as `name`, paid `n` times on top of them, and
    /// the spell left with the targets it requires.
    fn payable_with(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
        cost: &Cost,
        n: u32,
    ) -> bool {
        let mut with = extra.clone();
        add_cost(&mut with, &self.times(g, cost, n));
        self.payable(g, &with, recorded(paid, name, n))
            && leaves_targets(g, self.p, self.id, paid, name, n)
    }

    /// `cost` paid `n` times.
    fn times(&self, g: &Game, cost: &Cost, n: u32) -> Cost {
        let part = CostPart::Repeated {
            cost: Box::new(cost.clone()),
            times: Value::c(n as i32),
        };
        let ctx = Ctx::new(Some(self.id), self.p);
        crate::kw::cumulative_upkeep::expand_repeated(g, &Cost::free().with(part), &ctx)
    }

    /// Whether the additional cost `cost`, recorded as `name`, can be chosen on top of those
    /// announced so far (`extra`, `paid`): only if it could be paid with the rest of the
    /// total cost ("A player can't pay a cost without having the necessary resources to pay
    /// it fully", CR 118.3, 601.2h). (If the spell couldn't be paid for without it either,
    /// this check misses a way to pay: only the cost itself is looked at.)
    pub fn may_pay(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
        cost: &Cost,
    ) -> bool {
        let without = |g: &mut Game| {
            // (Declined, it doesn't make the spell cheaper.)
            self.declines(name);
            let ok = self.payable(g, extra, paid.to_vec());
            self.declined.borrow_mut().pop();
            ok
        };
        self.payable_with(g, extra, paid, name, cost, 1)
            || (!without(g)
                && g.can_pay_cost_optimistic(self.p, cost, Some(self.id), self.chars)
                && leaves_targets(g, self.p, self.id, paid, name, 1))
    }

    /// Which of the additional costs `options`, one of which must be paid ("discard a card or
    /// pay 3 life"), can be chosen on top of those announced so far: those the total cost can
    /// be paid with (CR 118.3, 601.2h). If there are none, those that could be paid
    /// themselves (as [`Self::may_pay`]), and if there are none of those either, all of them:
    /// paying the one chosen will fail. `recorded_as`: the name one is recorded by.
    pub fn choosable(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        options: &[(SmolStr, Cost)],
        recorded_as: &dyn Fn(&SmolStr) -> SmolStr,
    ) -> Vec<(SmolStr, Cost)> {
        let mut out = options.to_vec();
        out.retain(|(n, c)| self.payable_with(g, extra, paid, &recorded_as(n), c, 1));
        if out.is_empty() {
            out = options.to_vec();
            out.retain(|(n, c)| self.may_pay(g, extra, paid, &recorded_as(n), c));
        }
        if out.is_empty() {
            options.to_vec()
        } else {
            out
        }
    }

    /// Whether the spell couldn't be paid for, or would have no legal targets, without the
    /// additional cost recorded as `name` ("This spell costs {2} less to cast if it's
    /// bargained"), as far as is known.
    fn needs(&self, g: &mut Game, extra: &Cost, paid: &[SmolStr], name: &SmolStr) -> bool {
        self.declines(name);
        // (`payable` judges the cost with X = 0, `completable` with each X.)
        let known = self.completable(g, extra, paid.to_vec());
        let ok = known.unwrap_or_else(|| self.payable(g, extra, paid.to_vec()));
        self.declined.borrow_mut().pop();
        !ok
    }

    /// Whether the spell could be paid for with the additional costs `extra`, recorded as
    /// `paid`, and no other, with some X and some modes and targets that are legal together.
    /// `None` if that isn't known: there's more to choose than one additional cost, or there
    /// are more values of X than are tried.
    fn completable(&self, g: &mut Game, extra: &Cost, paid: Vec<SmolStr>) -> Option<bool> {
        let (p, id) = (self.p, self.id);
        let own = crate::keyword_impls::optional_additional_costs(g, id).len();
        if own + own_choices(self.chars).len() != 1
            || !crate::kw::offered_costs::offers_for(g, p, id).is_empty()
            || self.chars.has_keyword(KeywordKind::Gift)
            || self.chars.has_subtype("Arcane")
            || matches!(self.opt.method, CastMethod::Keyword(KeywordKind::Emerge))
        {
            return None;
        }
        let before = g.obj(id).stack.clone()?;
        let mut cast = before.cast.clone();
        cast.times_kicked = times_kicked(&paid);
        cast.paid = paid;
        if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
            si.cast = cast.clone();
        }
        let body = g.proposed_body(id, self.chars, self.opt);
        let mut ctx = Ctx::new(Some(id), p);
        ctx.cast = Some(cast.clone());
        let rules = crate::payment_rules::spell_rules_for(self.chars, &self.opt.method);
        let least = crate::payment_rules::x_minimum(&rules);
        let has_x = crate::default_x::cost_has_x(self.chars, self.opt, extra)
            && !crate::default_x::unpaid_x(self.chars, self.opt);
        let xs = if has_x {
            least..=least + XS_TRIED
        } else {
            0..=0
        };
        let mut tries = crate::target_costs::TRIES;
        let most = *xs.end();
        let ok = self.undecided(g, |g| {
            let mut last_payable = false;
            for n in xs {
                if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
                    si.x = Some(n as i32);
                }
                ctx.x = n as i32;
                last_payable = match n {
                    0 => g.total_cost_payable(p, id, self.chars, self.opt, extra),
                    _ => g.payable_with_x(p, id, self.chars, self.opt, extra, n as u32),
                };
                // (Though one can't be paid for, a greater X may cost less: "Spells you cast
                // with mana value 4 or greater cost {2} less to cast.")
                if !last_payable {
                    continue;
                }
                if crate::default_x::spell_x_targets_possible(g, p, id, &cast, n)
                    && self.targets_payable(g, extra, &body, &ctx, &mut tries)
                {
                    return Some(true);
                }
            }
            // (There may be greater values that could be paid for.)
            (most == 0 || !last_payable).then_some(false)
        });
        g.objects[id.0 as usize].stack = Some(before);
        ok
    }

    /// [`Self::completable`] with `cost`, recorded as `name`, paid `n` times too, as far as is
    /// known.
    fn completable_with(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
        cost: &Cost,
        n: u32,
    ) -> bool {
        let mut with = extra.clone();
        add_cost(&mut with, &self.times(g, cost, n));
        self.completable(g, &with, recorded(paid, name, n))
            .unwrap_or(true)
    }

    /// Offers the additional cost `cost`, recorded as `name`, if it can be paid
    /// ([`Self::may_pay`]): whether its controller chose to pay it. (`shown`: its name in the
    /// question. By default it's paid only if the spell couldn't be cast otherwise.)
    pub fn offer(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
        cost: &Cost,
        shown: &str,
    ) -> bool {
        if !self.may_pay(g, extra, paid, name, cost) {
            return false;
        }
        let needed = self.needs(g, extra, paid, name)
            && self.payable_with(g, extra, paid, name, cost, 1)
            && self.completable_with(g, extra, paid, name, cost, 1);
        let answer = g.ask(
            self.p,
            Decision::OptionalCost {
                source: self.id,
                name: shown.to_string(),
                repeatable: false,
                min: u32::from(needed),
                max: None,
            },
        );
        match answer {
            Answer::Bool(yes) => yes,
            Answer::Default => needed,
            _ => false,
        }
    }

    /// Which of `from`, in order of preference, is sacrificed or tapped for the way the spell is
    /// cast (emerge, offering, harmonize) if the player doesn't say: the first with which the
    /// spell could be paid for, or if there's none, the first. (The one that reduces the cost
    /// most may be the only one that makes a mana the rest of the cost needs.) `take` chooses
    /// one and gives the cost that adds to `extra`.
    pub(crate) fn first_payable<T: Copy>(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        from: &[T],
        take: &dyn Fn(&mut Game, T) -> Cost,
    ) -> Option<T> {
        let payable = from.iter().find(|x| {
            let mut with = extra.clone();
            add_cost(&mut with, &take(g, **x));
            self.payable(g, &with, paid.to_vec())
        });
        payable.or(from.first()).copied()
    }

    /// The fewest times the additional cost `cost`, recorded as `name`, must be paid for the
    /// spell to be paid for: 0 unless paying it makes the spell cheaper ("costs {2} less to
    /// cast for each creature sacrificed this way") or adds the only mana there is to pay
    /// (`cost_order::may_leave_no_mana`; Everflowing Chalice). `max`: the most
    /// ([`Self::most_times`]).
    pub fn least_times(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
        cost: &Cost,
        max: Option<u32>,
    ) -> u32 {
        let Some(max) = max.filter(|_| self.needs(g, extra, paid, name)) else {
            return 0;
        };
        (1..=max)
            .find(|n| {
                self.payable_with(g, extra, paid, name, cost, *n)
                    && self.completable_with(g, extra, paid, name, cost, *n)
            })
            .unwrap_or(0)
    }

    /// The most times the additional cost `cost`, recorded as `name`, can be paid on top of
    /// those announced so far (as [`Self::may_pay`]). `None` if there's no limit (a cost of
    /// {0}) or none is known.
    pub fn most_times(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
        cost: &Cost,
    ) -> Option<u32> {
        // "You may sacrifice any number of creatures": the cost is one of the spell's own
        // additional costs, repeated as often as its name is recorded.
        let own = crate::kw::spell_cost_grammar::repeated_cost(self.chars, name);
        let mut most = 0;
        if let Some(one) = &own {
            // Paying it more often can make the spell cheaper ("costs {2} less to cast for
            // each creature sacrificed this way"): each number is looked at. (With mana to
            // pay, the cards it exiles from the graveyard can be those of permanents
            // sacrificed for that mana, `cost_order.rs`.)
            for n in 1..=MANY_TIMES {
                if self.payable_with(g, extra, paid, name, cost, n) {
                    most = n;
                } else if most > 0 || {
                    let alone = self.times(g, one, n);
                    let with_mana = Cost {
                        mana: Some(ManaCost::generic(1)),
                        ..alone.clone()
                    };
                    let can = |c| g.can_pay_cost_optimistic(self.p, c, Some(self.id), self.chars);
                    !can(&alone) && !can(&with_mana)
                } {
                    break;
                }
            }
        } else if cost.is_free() {
            return None;
        } else {
            // One that can be paid a number of times can be paid fewer times.
            let mut too_many = 1;
            while too_many <= MANY_TIMES && self.payable_with(g, extra, paid, name, cost, too_many)
            {
                most = too_many;
                too_many *= 2;
            }
            while most + 1 < too_many && most < MANY_TIMES {
                let n = (most + too_many) / 2;
                if self.payable_with(g, extra, paid, name, cost, n) {
                    most = n;
                } else {
                    too_many = n;
                }
            }
        }
        if most >= MANY_TIMES {
            return None;
        }
        if most == 0 && !self.payable(g, extra, paid.to_vec()) {
            let one = own.as_ref().unwrap_or(cost);
            if g.can_pay_cost_optimistic(self.p, one, Some(self.id), self.chars)
                && leaves_targets(g, self.p, self.id, paid, name, 1)
            {
                return None;
            }
        }
        Some(most)
    }

    /// The modes among `available` whose own costs (CR 700.2h: spree, tiered) could be paid
    /// with the rest of the total cost, and the most of them, up to `most`, that could be
    /// chosen together, escalate's cost for each mode beyond the first (CR 702.120a)
    /// included; and, if not every set of up to that many could be paid for, the sets that
    /// could, with some of the targets they could have (`ctx`: what those are read in). `None`
    /// if neither the modes cost anything nor the cost depends on the targets, or if too few
    /// (`min`) could be paid for (this check could miss a way to pay).
    pub(crate) fn payable_modes(
        &self,
        g: &mut Game,
        extra: &Cost,
        modal: &Modal,
        available: &[usize],
        (min, most): (u32, u32),
        ctx: &Ctx,
    ) -> Option<PayableModes> {
        if modal.modes.iter().all(|m| m.cost.is_none())
            && !self.chars.has_keyword(KeywordKind::Escalate)
            && !crate::target_costs::depends_on_targets(g, self.chars, self.opt)
        {
            return None;
        }
        let mut modes = available.to_vec();
        modes.retain(|m| self.payable_with_modes(g, extra, modal, &[*m]));
        let mut tries = crate::target_costs::TRIES;
        let most = self.most_modes(g, extra, modal, &modes, &mut Vec::new(), most);
        if most < min.max(1) {
            return None;
        }
        let mut sets = Vec::new();
        let mut all = true;
        let looked_at = sets_of_modes(modal, &modes, (min, most));
        for set in looked_at.into_iter().flatten() {
            if self.payable_with_modes(g, extra, modal, &set)
                && self.mode_targets_payable(g, extra, modal, &set, ctx, &mut tries)
            {
                sets.push(set);
            } else {
                all = false;
            }
        }
        if all {
            return Some((modes, most, None));
        }
        modes.retain(|m| sets.iter().any(|s| s.contains(m)));
        let most = sets.iter().map(|s| s.len() as u32).max()?;
        Some((modes, most, Some(sets)))
    }

    /// Whether the spell with its modes `modes` could be paid for with some of the targets it
    /// could have, for a cost that depends on them (`target_costs`), as far as is known.
    fn mode_targets_payable(
        &self,
        g: &mut Game,
        extra: &Cost,
        modal: &Modal,
        modes: &[usize],
        ctx: &Ctx,
        tries: &mut u32,
    ) -> bool {
        let slots = |m: &usize| (Some(*m), modal.modes[*m].targets.clone());
        let modes = modes.iter().map(slots).collect();
        let paying = crate::target_costs::Paying::Spell(self, extra);
        crate::target_costs::TargetCosts::new(g, paying, Some(modal), modes)
            .is_none_or(|c| *tries == 0 || c.possible(g, ctx, tries).unwrap_or(true))
    }

    /// Whether the spell, whose text is `body`, could be paid for with some of the modes and
    /// targets it could have, for a cost that depends on its targets, as far as is known.
    pub(crate) fn targets_payable(
        &self,
        g: &mut Game,
        extra: &Cost,
        body: &Body,
        ctx: &Ctx,
        tries: &mut u32,
    ) -> bool {
        if *tries == 0 || !crate::target_costs::depends_on_targets(g, self.chars, self.opt) {
            return true;
        }
        let Some(modal) = &body.modal else {
            let bodies = crate::kw::choice_with_targets::with_each_type(g, body);
            return bodies.into_iter().any(|(_, body)| {
                let modes = vec![(None, body.targets)];
                let paying = crate::target_costs::Paying::Spell(self, extra);
                crate::target_costs::TargetCosts::new(g, paying, None, modes)
                    .is_none_or(|c| c.possible(g, ctx, tries).unwrap_or(true))
            });
        };
        let available: Vec<usize> = (0..modal.modes.len())
            .filter(|i| g.targets_possible(&modal.modes[*i].targets, ctx, self.id))
            .collect();
        if modal.optional || matches!(modal.chooser, ModeChooser::Opponent) {
            return true;
        }
        let min = g.eval_value(&modal.min, ctx).max(0) as u32;
        let max = g.eval_value(&modal.max, ctx).max(min as i64) as u32;
        sets_of_modes(modal, &available, (min, max)).is_none_or(|sets| {
            sets.iter()
                .any(|set| self.mode_targets_payable(g, extra, modal, set, ctx, tries))
        })
    }

    /// [`Self::targets_payable`] with `x` as the spell's X.
    pub(crate) fn targets_payable_with_x(
        &self,
        g: &mut Game,
        extra: &Cost,
        body: &Body,
        ctx: &Ctx,
        x: i64,
        tries: &mut u32,
    ) -> bool {
        let id = self.id.0 as usize;
        let mut ctx = ctx.clone();
        ctx.x = x as i32;
        let si = g.objects[id].stack.as_mut();
        let before = si.map(|si| si.x.replace(x as i32));
        let ok = self.targets_payable(g, extra, body, &ctx, tries);
        if let (Some(si), Some(x)) = (g.objects[id].stack.as_mut(), before) {
            si.x = x;
        }
        ok
    }

    /// The most modes, up to `most`, that could be paid for together: `picked` and others
    /// `from` those left to pick.
    fn most_modes(
        &self,
        g: &mut Game,
        extra: &Cost,
        modal: &Modal,
        from: &[usize],
        picked: &mut Vec<usize>,
        most: u32,
    ) -> u32 {
        let mut best = picked.len() as u32;
        for (i, m) in from.iter().enumerate() {
            if best >= most {
                break;
            }
            picked.push(*m);
            if self.payable_with_modes(g, extra, modal, picked) {
                let left = &from[i + usize::from(!modal.allow_repeat)..];
                best = best.max(self.most_modes(g, extra, modal, left, picked, most));
            }
            picked.pop();
        }
        best
    }

    /// [`Self::payable`] with the modes `modes` chosen, and the optional costs recorded so
    /// far.
    fn payable_with_modes(
        &self,
        g: &mut Game,
        extra: &Cost,
        modal: &Modal,
        modes: &[usize],
    ) -> bool {
        let mut with = extra.clone();
        for c in modes.iter().filter_map(|m| modal.modes[*m].cost.as_ref()) {
            add_cost(&mut with, c);
        }
        // (Escalate counts the modes chosen.)
        let chosen = modes
            .iter()
            .map(|m| ChosenMode {
                mode: Some(*m),
                ..Default::default()
            })
            .collect();
        let Some(si) = g.objects[self.id.0 as usize].stack.as_mut() else {
            return true;
        };
        let paid = si.cast.paid.clone();
        let before = std::mem::replace(&mut si.chosen, chosen);
        let ok = self.payable(g, &with, paid);
        if let Some(si) = g.objects[self.id.0 as usize].stack.as_mut() {
            si.chosen = before;
        }
        ok
    }
}

/// Whether the total cost of casting `card`, a spell with the characteristics `chars`, is
/// `payable` with the cost of a mode it must have, if each of its modes has a cost (CR
/// 700.2h: spree, tiered), as `card` is considered for casting. Its modes' targets are judged
/// only with `targets`.
pub(crate) fn some_mode_payable(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    ctx: &Ctx,
    targets: bool,
    payable: &dyn Fn(&Cost) -> bool,
) -> bool {
    chars.abilities.iter().all(|a| {
        let AbilityKind::Spell(s) = &a.kind else {
            return true;
        };
        let Some(modal) = &s.body.modal else {
            return true;
        };
        modal.optional
            || modal.modes.iter().any(|m| m.cost.is_none())
            || g.eval_value(&modal.min, ctx) <= 0
            || modal.modes.iter().any(|m| {
                (!targets || g.targets_possible(&m.targets, ctx, card))
                    && m.cost.as_ref().is_some_and(payable)
            })
    })
}

/// Every set of `min` to `max` of the modes `from` (CR 700.2d; a mode more than once if it can
/// be chosen again, within the pawprints there are, CR 700.2i), the smallest first; `None` if
/// there are too many.
pub(crate) fn sets_of_modes(
    modal: &Modal,
    from: &[usize],
    (min, max): (u32, u32),
) -> Option<Vec<Vec<usize>>> {
    let mut from = from.to_vec();
    from.sort_unstable();
    let within = |set: &[usize]| match modal.chooser {
        ModeChooser::Pawprints(n) => {
            set.iter().map(|m| modal.modes[*m].pawprints()).sum::<u32>() <= n
        }
        _ => true,
    };
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut sized: Vec<Vec<usize>> = vec![vec![]];
    for n in 0..=max {
        if n >= min {
            out.extend(sized.iter().cloned());
        }
        if out.len() + sized.len() > SETS_COMBINED {
            return None;
        }
        let more = |set: &Vec<usize>| {
            let last = set.last().copied();
            let next = from.iter().filter(|m| match last {
                Some(l) if modal.allow_repeat => **m >= l,
                Some(l) => **m > l,
                None => true,
            });
            let sets = next.map(|m| [&set[..], &[*m]].concat());
            sets.filter(|s| within(s)).collect::<Vec<_>>()
        };
        sized = sized.iter().flat_map(more).collect();
        if sized.is_empty() {
            break;
        }
    }
    Some(out)
}

/// What's recorded in `CastInfo::paid` with the cost named `name` paid `n` more times.
fn recorded(paid: &[SmolStr], name: &SmolStr, n: u32) -> Vec<SmolStr> {
    let mut names = paid.to_vec();
    names.extend(std::iter::repeat_n(name.clone(), n as usize));
    // CR 702.33c: a multikicker cost is a kicker cost.
    if n > 0 && name == "multikicker" {
        names.push("kicker".into());
    }
    names
}

/// How many times a spell is kicked with the costs recorded as `paid` ([`recorded`]).
fn times_kicked(paid: &[SmolStr]) -> u32 {
    let times = |name: &str| paid.iter().filter(|x| *x == name).count() as u32;
    let multi = times("multikicker");
    multi + times("kicker").saturating_sub(u32::from(multi > 0))
}

/// Whether the spell `id` that `p` is casting would still have the modes and targets it
/// requires (CR 700.2a, 601.2c) with the additional cost named `name` paid `n` times on top
/// of those recorded as `paid`: with one creature card in their graveyard, a player can't
/// kick "Return target creature card from your graveyard to your hand. If this spell was
/// kicked, instead return two target creature cards". (If it wouldn't have them without the
/// cost either, they depend on something still to be announced, such as X.)
pub fn leaves_targets(
    g: &mut Game,
    p: PlayerId,
    id: ObjectId,
    paid: &[SmolStr],
    name: &SmolStr,
    n: u32,
) -> bool {
    enough_targets(g, p, id, recorded(paid, name, n)) || !enough_targets(g, p, id, paid.to_vec())
}

/// Whether the spell `id` that `p` is casting has the modes and targets it requires with
/// the additional costs recorded as `paid`.
fn enough_targets(g: &mut Game, p: PlayerId, id: ObjectId, paid: Vec<SmolStr>) -> bool {
    let Some(si) = g.objects[id.0 as usize].stack.as_mut() else {
        return true;
    };
    let mut cast = si.cast.clone();
    cast.times_kicked = times_kicked(&paid);
    cast.paid = paid;
    let before = std::mem::replace(&mut si.cast, cast.clone());
    let ok = crate::default_x::spell_x_targets_possible(g, p, id, &cast, 0);
    if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
        si.cast = before;
    }
    ok
}

/// Announces the spell's own optional additional costs and choices between additional
/// costs (CR 601.2b), adding what was chosen to `extra` and recording its name in `paid`.
/// A cost that can't be paid can't be chosen. An amount announced that no game could pay
/// is an illegal announcement: the casting is reversed (CR 601.2h, 734.1).
pub fn announce(
    g: &mut Game,
    a: &Announcing<'_>,
    extra: &mut Cost,
    paid: &mut Vec<SmolStr>,
) -> Result<(), crate::casting::Illegal> {
    let (p, spell) = (a.p, a.id);
    for change in own_choices(a.chars) {
        match change {
            CostChange::OptionalAdditionalCost { name, cost } => {
                if a.offer(g, extra, paid, &name, &cost, &name) {
                    add_cost(extra, &cost);
                    paid.push(name);
                } else {
                    a.declines(&name);
                }
            }
            CostChange::AdditionalCostChoice(options) => {
                let pool = a.choosable(g, extra, paid, &options, &|n| n.clone());
                let i = g.ask_option(
                    p,
                    Some(spell),
                    "Choose an additional cost to pay",
                    pool.iter().map(|(n, _)| n.to_string()).collect(),
                );
                let others = options.iter().map(|(n, _)| n);
                if let Some((name, cost)) = pool.into_iter().nth(i) {
                    add_cost(extra, &cost);
                    others.filter(|n| **n != name).for_each(|n| a.declines(n));
                    paid.push(name);
                }
            }
            _ => {}
        }
    }
    // Then those other objects offer for spells like it ("As an additional cost to cast
    // green permanent spells, you may pay 2 life.", see `kw/offered_costs.rs`).
    crate::kw::offered_costs::announce(g, a, extra, paid)
}
