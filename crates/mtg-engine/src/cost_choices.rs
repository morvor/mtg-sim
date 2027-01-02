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
use crate::casting::{add_cost, CastOption, PayableWithX};
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::ManaCost;
use crate::object::{CastInfo, Characteristics, ChosenMode};
use crate::target_costs::TRIES;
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

/// What the optional additional cost recorded as `name` may be for `card`, considered for
/// casting as a spell with the characteristics `chars` (CR 118.8a). Empty if it's not known, or
/// it's no cost to pay (a gift).
pub(crate) fn optional_costs_named(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    name: &str,
) -> Vec<Cost> {
    let own = own_choices(chars).into_iter().filter_map(|c| match c {
        CostChange::OptionalAdditionalCost { name, cost } => Some((name, cost)),
        _ => None,
    });
    // (A foretold card has no keywords in exile, face down; the spell does: CR 702.143a.)
    let face_up = g.obj(card).face_down.then(|| {
        let mut g = g.clone();
        g.objects[card.0 as usize].chars = chars.clone();
        g
    });
    crate::keyword_impls::optional_additional_costs(face_up.as_ref().unwrap_or(g), card)
        .into_iter()
        .map(|(name, cost, _)| (name, cost))
        .chain(own)
        .filter_map(|(n, cost)| (n == name).then_some(cost))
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

/// The additional costs that would have to be paid for `card`, considered for casting, to have
/// the targets `specs`: none, or some of the optional costs those depend on ("Destroy target
/// creature or planeswalker with mana value 2 or less. If this spell was kicked, instead
/// destroy target creature or planeswalker.", CR 601.2b, 601.2c). Each set of them that would
/// do; empty if it has no legal targets whatever is paid.
pub(crate) fn costs_for_targets(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    specs: &[TargetSpec],
    ctx: &Ctx,
) -> Vec<Cost> {
    fn paid_in(c: &Condition, names: &mut Vec<SmolStr>) -> bool {
        match c {
            Condition::CostPaid(name) => {
                if !names.contains(name) {
                    names.push(name.clone());
                }
                true
            }
            Condition::Not(c) => paid_in(c, names),
            Condition::And(v) | Condition::Or(v) => v.iter().all(|c| paid_in(c, names)),
            _ => false,
        }
    }
    let mut names = Vec::new();
    let known = specs
        .iter()
        .filter_map(|s| s.condition.as_ref())
        .all(|c| paid_in(c, &mut names));
    // (Targets that depend on anything else are taken not to be required.)
    if !known || names.is_empty() || names.len() > 4 {
        let possible = g.targets_possible(specs, ctx, card);
        return Vec::from_iter(possible.then(Cost::free));
    }
    let costs = |name: &SmolStr| {
        let mut costs = optional_costs_named(g, card, chars, name);
        if costs.is_empty() {
            costs.push(Cost::free());
        }
        costs
    };
    let mut out = Vec::new();
    for set in 0..1u32 << names.len() {
        let paid = names.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1);
        let paid: Vec<SmolStr> = paid.map(|(_, name)| name.clone()).collect();
        let mut ctx = ctx.clone();
        ctx.cast = Some(CastInfo {
            paid: paid.clone(),
            ..ctx.cast.take().unwrap_or_default()
        });
        let specs = crate::default_x::with_conditions(g, specs, &ctx);
        if !g.targets_possible(&specs, &ctx, card) {
            continue;
        }
        let with = |all: Vec<Cost>, name: &SmolStr| with_each(&all, &costs(name));
        out.extend(paid.iter().fold(vec![Cost::free()], with));
        if set == 0 {
            break;
        }
    }
    out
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
    pub(crate) fn payable(&self, g: &mut Game, extra: &Cost, paid: Vec<SmolStr>) -> bool {
        self.judged(g, extra, paid, Game::payable_with_x)
    }

    /// [`Self::payable`] with mana that may be spent on the spell (CR 106.6), which that doesn't
    /// look at (register `castability-is-optimistic`): for what's chosen by default.
    pub(crate) fn spendable(&self, g: &mut Game, extra: &Cost, paid: Vec<SmolStr>) -> bool {
        self.judged(g, extra, paid, Game::spendable_with_x)
    }

    /// [`Self::spendable`] with as much help as another player could give a spell with assist (CR
    /// 702.132a).
    pub(crate) fn spendable_with_help(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: Vec<SmolStr>,
    ) -> bool {
        crate::kw::assist::counting_on_help(g, |g| self.spendable(g, extra, paid))
    }

    /// The mana of the spell's total cost with the additional costs `extra` (of the first of the
    /// ways to pay its hybrid symbols, if they differ).
    pub(crate) fn total_mana(&self, g: &mut Game, extra: &Cost) -> ManaCost {
        let x = g.obj(self.id).stack.as_deref().and_then(|si| si.x);
        let x = x.unwrap_or(0).max(0) as u32;
        let ways = self.undecided(g, |g| {
            g.total_cost_ways(self.p, self.id, self.chars, self.opt, x, extra)
        });
        let first = ways.into_iter().next();
        first.and_then(|way| way.cost.mana).unwrap_or_default()
    }

    /// Whether the spell could be paid for with one of the total costs with the additional costs
    /// `extra` (each with one of its modes, if it must have one) and those recorded as `paid`, as
    /// `with_x` says for each X.
    fn judged(&self, g: &mut Game, extra: &Cost, paid: Vec<SmolStr>, with_x: PayableWithX) -> bool {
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
        let (p, chars, opt) = (self.p, self.chars, self.opt);
        let ok = self.undecided(g, |g| {
            let mut extras = self.with_a_mode(g, extra).into_iter();
            extras.any(|extra| match x {
                Some(x) if x > 0 => with_x(g, p, id, chars, opt, &extra, x as u32),
                _ => {
                    g.payable_by(p, id, chars, opt, &extra, with_x)
                        || x.is_none() && self.payable_with_some_x(g, &extra, with_x)
                }
            })
        });
        if let Some(before) = before {
            set(g, before);
        }
        ok
    }

    /// [`with_a_mode`] for the spell as announced so far.
    fn with_a_mode(&self, g: &Game, extra: &Cost) -> Vec<Cost> {
        let mut ctx = Ctx::new(Some(self.id), self.p);
        if let Some(si) = g.obj(self.id).stack.as_deref() {
            ctx.x = si.x.unwrap_or(0);
            ctx.cast = Some(si.cast.clone());
        }
        with_a_mode(g, self.id, self.chars, extra, &ctx, true)
    }

    /// Whether the spell, whose X is still to be announced, could be paid for with an X that
    /// makes it cheaper ("Spells you cast with mana value 4 or greater cost {2} less to cast.").
    fn payable_with_some_x(&self, g: &mut Game, extra: &Cost, with_x: PayableWithX) -> bool {
        let (p, id) = (self.p, self.id);
        if !crate::spell_costs::depends_on_mana_value(g, self.chars) {
            return false;
        }
        let xs: Vec<u32> = crate::default_x::announceable(g, p, id, self.chars, self.opt).collect();
        let set = |g: &mut Game, x: Option<i32>| {
            if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
                si.x = x;
            }
        };
        let ok = xs.into_iter().any(|x| {
            set(g, Some(x as i32));
            with_x(g, p, id, self.chars, self.opt, extra, x)
        });
        set(g, None);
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

    /// Which of the additional costs `options` that can be chosen ([`Self::choosable`]) is paid by
    /// default: the first with which the total cost can be paid with mana that may be spent on
    /// the spell, if there's one.
    pub fn default_of(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        options: &[(SmolStr, Cost)],
        recorded_as: &dyn Fn(&SmolStr) -> SmolStr,
    ) -> usize {
        if options.len() < 2 {
            return 0;
        }
        let mut options = options.iter();
        let spendable =
            |(n, c): &(SmolStr, Cost)| self.spendable_with(g, extra, paid, &recorded_as(n), c, 1);
        options.position(spendable).unwrap_or(0)
    }

    /// [`Self::spendable`] with `cost`, recorded as `name`, paid `n` times too.
    fn spendable_with(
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
        self.spendable(g, &with, recorded(paid, name, n))
    }

    /// [`Self::spendable`] without the additional cost recorded as `name`.
    fn spendable_declining(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: &[SmolStr],
        name: &SmolStr,
    ) -> bool {
        self.declines(name);
        let ok = self.spendable(g, extra, paid.to_vec());
        self.declined.borrow_mut().pop();
        ok
    }

    /// Whether the spell couldn't be paid for, or would have no legal targets, without the
    /// additional cost recorded as `name` ("This spell costs {2} less to cast if it's
    /// bargained"), as far as is known.
    fn needs(&self, g: &mut Game, extra: &Cost, paid: &[SmolStr], name: &SmolStr) -> bool {
        self.declines(name);
        // (`payable` judges the cost with X = 0, `completable` with each X.)
        let known = self.completable(g, extra, paid.to_vec(), &mut TRIES.clone());
        let ok = known.unwrap_or_else(|| {
            self.payable(g, extra, paid.to_vec())
                && (self.more_to_announce(g, paid)
                    || enough_targets(g, self.p, self.id, paid.to_vec()))
        });
        self.declined.borrow_mut().pop();
        !ok
    }

    /// Whether the spell could be paid for with the additional costs `extra`, recorded as
    /// `paid`, and no other, with some X and some modes and targets that are legal together.
    /// `None` if that isn't known: another additional cost that could matter is still to be
    /// announced, or there are more values of X than are tried. (`tries`: how many choices of
    /// targets may still be tried; if there are more, it's taken to be castable.)
    pub(crate) fn completable(
        &self,
        g: &mut Game,
        extra: &Cost,
        paid: Vec<SmolStr>,
        tries: &mut u32,
    ) -> Option<bool> {
        let (p, id) = (self.p, self.id);
        // (Which cards are spliced onto it is chosen after all of those: `splice::offer_splices`.)
        if g.special.splices_decided != Some(id) {
            if self.more_to_announce(g, &paid)
                || !crate::kw::offered_costs::offers_for(g, p, id).is_empty()
            {
                return None;
            }
            let with_some = crate::splice::completable_with_some(g, self, extra, &paid, tries);
            if with_some.is_some() {
                return with_some;
            }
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
        let most = *xs.end();
        let ok = self.undecided(g, |g| {
            let mut last_payable = false;
            for n in xs {
                if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
                    si.x = Some(n as i32);
                }
                ctx.x = n as i32;
                let mut extras = self.with_a_mode(g, extra).into_iter();
                last_payable = extras.any(|extra| match n {
                    0 => g.total_cost_payable(p, id, self.chars, self.opt, &extra),
                    _ => g.payable_with_x(p, id, self.chars, self.opt, &extra, n as u32),
                });
                // (Though one can't be paid for, a greater X may cost less: "Spells you cast
                // with mana value 4 or greater cost {2} less to cast.")
                if !last_payable {
                    continue;
                }
                if crate::default_x::spell_x_targets_possible(g, p, id, &cast, n)
                    && self.targets_payable(g, extra, &body, &ctx, tries)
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

    /// Whether one of the spell's own additional costs that's neither among `paid` nor
    /// declined could still make a difference to the rest of its cost or to its targets.
    /// (Paying for replicate, conspire or casualty only copies the spell: one another object
    /// gives it, Djinn Illuminatus's replicate, can be declined.)
    fn more_to_announce(&self, g: &Game, paid: &[SmolStr]) -> bool {
        let declined = self.declined.borrow();
        let open = |n: &SmolStr| !paid.contains(n) && !declined.contains(n);
        let copies = ["replicate#", "conspire#", "casualty#"];
        let gift = self.chars.has_keyword(KeywordKind::Gift);
        let gift = gift.then(|| SmolStr::new_static(crate::kw::gift::GIFT));
        crate::keyword_impls::optional_additional_costs(g, self.id)
            .iter()
            .map(|(n, ..)| n)
            .chain(&gift)
            .any(|n| open(n) && !copies.iter().any(|c| n.starts_with(c)))
            || own_choices(self.chars).iter().any(|c| match c {
                CostChange::OptionalAdditionalCost { name, .. } => open(name),
                CostChange::AdditionalCostChoice(v) => v.iter().all(|(n, _)| !paid.contains(n)),
                _ => false,
            })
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
        self.completable(g, &with, recorded(paid, name, n), &mut TRIES.clone())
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
        // (Not one that no targets it could have leave payable: "Spells your opponents cast that
        // target this creature cost {1} more".)
        if !self.may_pay(g, extra, paid, name, cost) {
            return false;
        }
        let completable = self.completable_with(g, extra, paid, name, cost, 1);
        if !completable && self.payable(g, extra, paid.to_vec()) {
            return false;
        }
        let needed = completable
            && (self.needs(g, extra, paid, name)
                && self.payable_with(g, extra, paid, name, cost, 1)
                || !self.spendable_declining(g, extra, paid, name)
                    && self.spendable_with(g, extra, paid, name, cost, 1));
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
        let Some(max) = max else {
            return 0;
        };
        let mut least = 0;
        if self.needs(g, extra, paid, name) {
            let enough = |n: &u32| {
                self.payable_with(g, extra, paid, name, cost, *n)
                    && self.completable_with(g, extra, paid, name, cost, *n)
            };
            least = (1..=max).find(enough).unwrap_or(0);
        }
        // (With mana that may be spent on the spell, if some number of times allows that.)
        if least == 0 && self.spendable_declining(g, extra, paid, name) {
            return 0;
        }
        let spendable = |n: &u32| self.spendable_with(g, extra, paid, name, cost, *n);
        (least.max(1)..=max).find(spendable).unwrap_or(least)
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
        // The targets it could have may cost more, or need an X that does.
        if crate::target_costs::depends_on_targets(g, self.chars, self.opt)
            || crate::default_x::cost_has_x(self.chars, self.opt, extra)
        {
            while most > 0 && !self.completable_with(g, extra, paid, name, cost, most) {
                most -= 1;
            }
            if most == 0 {
                return Some(0);
            }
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
        let mut tries = TRIES;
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

/// Each of the costs `all` with each of `costs` added to it.
pub(crate) fn with_each(all: &[Cost], costs: &[Cost]) -> Vec<Cost> {
    let each = |extra: &Cost| {
        let mut out = Vec::new();
        for c in costs {
            let mut with = extra.clone();
            add_cost(&mut with, c);
            out.push(with);
        }
        out
    };
    all.iter().flat_map(each).collect()
}

/// The costs of the modes of `card` (a spell with `modal`) that are possible, if it must have
/// one of its modes and each of them has a cost (CR 700.2h: spree, tiered); otherwise `None`.
/// The modes' targets are judged only with `targets`.
fn mode_costs(
    g: &Game,
    card: ObjectId,
    modal: &Modal,
    ctx: &Ctx,
    targets: bool,
) -> Option<Vec<Cost>> {
    if modal.optional
        || modal.modes.iter().any(|m| m.cost.is_none())
        || g.eval_value(&modal.min, ctx) <= 0
    {
        return None;
    }
    let possible = |m: &&Mode| !targets || g.targets_possible(&m.targets, ctx, card);
    let modes = modal.modes.iter().filter(possible);
    Some(modes.filter_map(|m| m.cost.clone()).collect())
}

/// The additional costs `extra` of casting `card`, a spell with the characteristics `chars`,
/// with the cost of each mode it could have, if it must have one that costs something and none
/// is chosen yet ([`mode_costs`]); otherwise just `extra`.
pub(crate) fn with_a_mode(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    extra: &Cost,
    ctx: &Ctx,
    targets: bool,
) -> Vec<Cost> {
    let mut out = vec![extra.clone()];
    let stack = g.obj(card).stack.as_deref();
    if stack.is_some_and(|si| !si.chosen.is_empty()) {
        return out;
    }
    for a in &chars.abilities {
        let AbilityKind::Spell(s) = &a.kind else {
            continue;
        };
        let modal = s.body.modal.as_ref();
        if let Some(costs) = modal.and_then(|m| mode_costs(g, card, m, ctx, targets)) {
            out = with_each(&out, &costs);
        }
    }
    out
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
pub(crate) fn enough_targets(g: &mut Game, p: PlayerId, id: ObjectId, paid: Vec<SmolStr>) -> bool {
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
                let default = a.default_of(g, extra, paid, &pool, &|n| n.clone());
                let i = g.ask_option_or(
                    p,
                    Some(spell),
                    "Choose an additional cost to pay",
                    pool.iter().map(|(n, _)| n.to_string()).collect(),
                    default,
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
