//! Which payment, where every payment of a mana cost costs more than tapping permanents for mana:
//! the player is asked, if there's more than one that differs in what it costs (register
//! `automatic-mana-payment`). "1 damage from Caves of Koilos" or "sacrifice Blood Pet" for
//! Disfigure's {B}.
//!
//! The planner finds one payment, the cheapest ([`super::price`]). If it only taps permanents for
//! mana, it's made, and nothing here is done. Otherwise others are looked for by planning again
//! with less of what a payment found so far uses ([`Limits`]), one kind of mana ability at a time,
//! the cheapest payment first: one that doesn't cost all that another does uses less of something
//! (or takes another object, which the player is asked about as it's taken), so none is left out but
//! for the bounds ([`MAX_PLANS`], [`MAX_STEPS`], [`MAX_OFFERED`]), and then the question says that
//! there may be others. What each costs is seen by making it on a copy
//! of the game ([`super::as_made`]), and one that can't be made isn't offered, nor one that costs
//! all that another does and more.
//!
//! The payment chosen is then made as it was on the copy. Not asked while a mana ability that's
//! activated for a payment is itself paid for: that was planned with it.

pub use super::as_made::Part;
use super::as_made::{no_more, Before, Kinds};
use super::in_words::options;
use super::price::{self, Price};
use super::*;
use crate::decision::{Answer, Decision, PaymentOption};
use std::sync::Arc;

/// How many more payments are planned for one cost, at most (register `payments-offered`), and how
/// many symbols are tried for all of them ([`StepsLeft`]).
const MAX_PLANS: usize = 40;
const MAX_STEPS: usize = 5000;

/// The most payments offered (register `payments-offered`).
pub const MAX_OFFERED: usize = 10;

/// What the question says where not every payment there may be is offered.
pub const MAY_BE_OTHERS: &str = " (there may be other ways)";

/// What a payment may use, where others are known ([`each_payment`]).
#[derive(Clone, Debug, Default)]
pub struct Limits {
    /// Nothing whose mana costs more than that ([`price::level`]).
    at_most: Option<u8>,
    /// How many activations at most cost just that ([`cost_alone`]).
    uses: Vec<(String, usize)>,
    /// The mana abilities whose cost is paid only by taking their own permanent
    /// ([`filters::Taken`]).
    taken: Vec<(ObjectId, u64)>,
    /// The most life paid for symbols.
    pub(super) symbol_life: Option<u32>,
    kinds: Kinds,
}

impl Limits {
    /// Those of a payment with nothing whose mana costs more than `level` ([`price::level`]).
    pub(super) fn up_to(level: u8) -> Limits {
        Limits {
            at_most: Some(level),
            symbol_life: (level < price::COSTS_LIFE).then_some(0),
            ..Default::default()
        }
    }

    /// Those of a payment with no life for a symbol.
    pub(super) fn symbols_with_mana() -> Limits {
        Limits {
            symbol_life: Some(0),
            ..Default::default()
        }
    }

    /// Whether any mana ability may be used.
    pub(super) fn is_empty(&self) -> bool {
        self.at_most.is_none() && self.uses.is_empty()
    }

    /// Whether any payment may be made.
    pub(super) fn allow_any(&self) -> bool {
        self.is_empty() && self.taken.is_empty() && self.symbol_life.is_none()
    }

    /// Whether the cost of the mana ability `f` may be paid without taking its own permanent.
    pub(super) fn may_stay(&self, f: &ManaSource) -> bool {
        !self.taken.contains(&(f.obj, f.ability.uid))
    }

    /// How many sources each of the limits lets a payment use ([`ManaSource::limited`]).
    pub(super) fn most_used(&self) -> Vec<usize> {
        self.uses.iter().map(|(_, most)| *most).collect()
    }

    /// One of the sources that limit `l` holds for is used, on a copy of the game: so many fewer
    /// are left for the rest of the payment.
    pub(super) fn use_one(&mut self, l: usize) {
        if let Some((_, most)) = self.uses.get_mut(l) {
            *most = most.saturating_sub(1);
        }
    }

    /// Those of `sources` a payment within these limits can use, each with the limit that holds for
    /// it ([`ManaSource::limited`]): how many of those that cost the same it may use between them.
    pub(super) fn within(
        &self,
        g: &Game,
        p: PlayerId,
        mut sources: Vec<ManaSource>,
    ) -> Vec<ManaSource> {
        if let Some(most) = self.at_most {
            sources.retain(|s| price::level(s) <= most);
            return sources;
        }
        sources.retain_mut(|s| {
            if self.uses.is_empty() || price::level(s) <= price::TAPS_CREATURE {
                return true;
            }
            let costs = cost_alone(g, p, &self.kinds, s);
            s.limited = self.uses.iter().position(|(of, _)| *of == costs);
            s.limited.is_none_or(|l| self.uses[l].1 > 0)
        });
        sources
    }

    /// These with at most `n` activations that cost `costs`.
    fn with_uses(&self, costs: &str, n: usize) -> Limits {
        let mut out = self.clone();
        match out.uses.iter_mut().find(|(of, _)| of == costs) {
            Some((_, most)) => *most = n.min(*most),
            None => out.uses.push((costs.to_string(), n)),
        }
        out
    }

    /// These with one use fewer of something `plan` does, for each; and with the permanent of a mana
    /// ability that costs mana taken for that, where another is: a Memnite sacrificed to Ashnod's
    /// Altar for Nomadic Elf's "{1}{G}: Add one mana of any color.", or the Elf. (Otherwise the
    /// player is asked which as it's taken; but then it's activated first, and the mana made after.)
    fn for_others(&self, g: &Game, p: PlayerId, plan: &Plan) -> Vec<Limits> {
        let mut uses: Vec<(String, usize)> = Vec::new();
        let mut out: Vec<Limits> = Vec::new();
        let takes = plan.iter().any(|(s, _)| s.sac_count > 0);
        for (s, _) in plan.iter() {
            if takes && s.can_be_taken_for_itself() && self.may_stay(s) {
                let mut with = self.clone();
                with.taken.push((s.obj, s.ability.uid));
                out.push(with);
            }
            if price::level(s) <= price::TAPS_CREATURE {
                continue;
            }
            let costs = cost_alone(g, p, &self.kinds, s);
            match uses.iter_mut().find(|(of, _)| *of == costs) {
                Some((_, n)) => *n += 1,
                None => uses.push((costs, 1)),
            }
        }
        out.extend(uses.iter().map(|(costs, n)| self.with_uses(costs, n - 1)));
        out.extend((plan.symbol_life > 0).then(|| Limits {
            symbol_life: Some(plan.symbol_life - 1),
            ..self.clone()
        }));
        out
    }

    /// Whether they're the same limits, in whatever order.
    fn same(&self, other: &Limits) -> bool {
        self.symbol_life == other.symbol_life
            && self.taken.len() == other.taken.len()
            && self.taken.iter().all(|f| other.taken.contains(f))
            && self.uses.len() == other.uses.len()
            && self.uses.iter().all(|u| other.uses.contains(u))
    }
}

/// What activating `s` costs by itself, to tell which sources cost the same: Caves of Koilos and
/// City of Brass don't, nor does a Blood Pet with a counter and one without.
fn cost_alone(g: &Game, p: PlayerId, kinds: &Kinds, s: &ManaSource) -> String {
    let among = |pool: &[ObjectId]| {
        let mut each: Vec<Arc<str>> = pool.iter().map(|o| kinds.of(g, *o)).collect();
        each.sort_unstable();
        each.dedup();
        each
    };
    let harms = s.harmed_by.iter().map(|h| {
        let by = g.obj(h.by).chars.name.to_string();
        (by, h.amount, h.damage)
    });
    let own = (s.sacrifices() || !s.later.is_empty()).then(|| kinds.of(g, s.obj));
    let mut ctx = Ctx::new(Some(s.obj), p);
    if let Some(x) = s.x {
        (ctx.x, ctx.x_defined) = (x as i32, true);
    }
    let counters = |c: &CostPart| match c {
        CostPart::RemoveCounters { kind, count } | CostPart::AddCounters { kind, count } => {
            let n = g.eval_value(count, &ctx);
            let puts = matches!(c, CostPart::AddCounters { .. });
            Some((puts, kind.clone(), n, kinds.of(g, s.obj)))
        }
        _ => None,
    };
    // (What it does with the objects it takes: a card discarded isn't one exiled.)
    let others = |c: &CostPart| match c {
        CostPart::Sacrifice { .. } => Some("sacrifice"),
        CostPart::Exile { .. } | CostPart::CollectEvidence(_) => Some("exile"),
        CostPart::Discard { .. } => Some("discard"),
        CostPart::UntapTapped { .. } => Some("untap"),
        CostPart::Forage => Some("forage"),
        _ => None,
    };
    let parts: &[CostPart] = match &s.ability.kind {
        AbilityKind::Activated(act) => &act.cost.parts,
        _ => &[],
    };
    let counters: Vec<_> = parts.iter().filter_map(counters).collect();
    let others: Vec<_> = parts.iter().filter_map(others).collect();
    let takes = (
        others,
        s.sac_count,
        among(&s.sac_pool),
        s.tap_count,
        among(&s.tap_pool),
    );
    let harms: Vec<_> = harms.collect();
    format!(
        "{:?}",
        ((s.life, s.energy, harms), (own, &s.later, counters), takes)
    )
}

/// A payment found, and what it costs.
pub(crate) struct Found<T> {
    pub payment: T,
    costs: Vec<Part>,
    price: Price,
}

/// The payments a player may choose among for a cost, the default first.
pub(crate) struct Offered<T> {
    pub payments: Vec<Found<T>>,
    /// There may be others, not looked for or not offered.
    more: bool,
}

/// How the payments of a mana cost are planned and made, each a `T`.
pub(crate) struct Ways<'a, T> {
    /// The mana abilities one activates.
    pub plan: &'a dyn Fn(&T) -> &Plan,
    /// Others that are known besides the first.
    pub others: &'a dyn Fn(&Game) -> Vec<T>,
    /// Plans another like it, for what the game's [`Limits`] allow.
    pub again: &'a dyn Fn(&Game, &T) -> Option<T>,
    /// Makes one, up to the mana being spent.
    pub make: &'a dyn Fn(&mut Game, &T) -> Option<()>,
    /// The life the rest of the cost takes.
    pub life_needed: u32,
    /// Each sacrifices something first, besides what's planned ([`FedToDelve::first`]).
    pub fed: bool,
}

/// A payment not yet looked at for others beside it.
struct Next<T> {
    payment: T,
    price: Price,
    limits: Limits,
    /// Which of the payments given it was found from.
    from: usize,
}

/// The payments that differ in what they cost `p`, the default first: `first`, the cheapest that
/// was planned, the others that are known, and what's planned beside them (`ways`). Only `first` if
/// it only taps permanents for mana, or another that does.
pub(crate) fn each_payment<T: Clone>(
    g: &Game,
    p: PlayerId,
    first: T,
    ways: &Ways<T>,
) -> Offered<T> {
    let free = |payment: T| {
        let (costs, price) = (Vec::new(), Price::default());
        let payments = vec![Found {
            payment,
            costs,
            price,
        }];
        Offered {
            payments,
            more: false,
        }
    };
    let trivial = !ways.fed && price::is_trivial((ways.plan)(&first));
    if trivial || g.special.short_search {
        return free(first);
    }
    let kinds = Kinds::default();
    let mut then = g.clone();
    then.special.short_search = true;
    let unlimited = Limits {
        kinds: kinds.clone(),
        ..Default::default()
    };
    if !ways.fed {
        then.special.payment_limits = Limits::up_to(price::TAPS_CREATURE);
        if let Some(payment) = (ways.again)(&then, &first) {
            return free(payment);
        }
    }
    let before = Before::new(g, p, kinds.clone());
    let made = |payment: &T| before.cost_of(ways.life_needed, |g| (ways.make)(g, payment));
    if g.special.tried_out && made(&first).is_some() {
        return free(first);
    }
    let mut all: Vec<Found<T>> = Vec::new();
    // Makes a payment to see what it costs, for the player to choose if there's none like it. (One
    // that can't be made may have others beside it.)
    let mut found = |payment: &T| {
        let Some((costs, price)) = made(payment) else {
            return Price::default();
        };
        let same = |f: &Found<T>| no_more(&f.costs, &costs) && no_more(&costs, &f.costs);
        if !all.iter().any(same) {
            all.push(Found {
                payment: payment.clone(),
                costs,
                price,
            });
        }
        price
    };
    let mut left: Vec<Next<T>> = Vec::new();
    let known = std::iter::once(first.clone()).chain((ways.others)(g));
    for (from, payment) in known.enumerate() {
        left.push(Next {
            price: found(&payment),
            payment,
            limits: unlimited.clone(),
            from,
        });
    }
    let steps = StepsLeft::new(g, p, MAX_STEPS);
    then.special.steps_left = Some(steps.clone());
    let mut tried: Vec<(usize, Limits)> = Vec::new();
    let mut more = false;
    while let Some(at) = (0..left.len()).min_by_key(|k| left[*k].price) {
        let next = left.remove(at);
        for limits in next.limits.for_others(g, p, (ways.plan)(&next.payment)) {
            let known = |(from, t): &(usize, Limits)| *from == next.from && t.same(&limits);
            if tried.iter().any(known) {
                continue;
            }
            if tried.len() == MAX_PLANS || steps.left() == 0 {
                more = true;
                break;
            }
            tried.push((next.from, limits.clone()));
            then.special.payment_limits = limits.clone();
            match (ways.again)(&then, &next.payment) {
                Some(payment) => left.push(Next {
                    price: found(&payment),
                    payment,
                    limits,
                    from: next.from,
                }),
                None => more |= steps.was_cut_short(),
            }
            steps.was_cut_short();
        }
    }
    if all.is_empty() {
        return free(first);
    }
    all.sort_by_key(|f| f.price);
    let dearer = |f: &Found<T>| {
        let less = |o: &Found<T>| no_more(&o.costs, &f.costs) && !no_more(&f.costs, &o.costs);
        all.iter().any(less)
    };
    let dearer: Vec<bool> = all.iter().map(dearer).collect();
    let mut dearer = dearer.into_iter();
    all.retain(|_| !dearer.next().unwrap_or(false));
    more |= all.len() > MAX_OFFERED;
    all.truncate(MAX_OFFERED);
    Offered {
        payments: all,
        more,
    }
}

/// Pays one cost: a payment the player chooses for it is this cost's own, asked about once
/// ([`crate::special_actions::SpecialState::payment_chosen`]).
pub(crate) fn of_one_cost<R>(g: &mut Game, pay: impl FnOnce(&mut Game) -> R) -> R {
    let outer = g.special.payment_chosen.take();
    let paid = pay(g);
    g.special.payment_chosen = outer;
    paid
}

/// The payment `p` makes of the mana `cost` of `source`, of `first` and those there are beside it
/// ([`each_payment`]): the one they choose, if they differ in what they cost; and what it costs
/// then.
pub(crate) fn choose<T: Clone>(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    source: Option<ObjectId>,
    first: T,
    ways: &Ways<T>,
) -> (T, Option<Vec<Part>>) {
    let mut offered = each_payment(g, p, first, ways);
    let (k, _) = ask(g, p, cost, source, &offered, false);
    let several = offered.payments.len() > 1;
    let chosen = offered.payments.swap_remove(k);
    (chosen.payment, several.then_some(chosen.costs))
}

/// Asks `p` which of the payments `offered` they make, if there are several, for the mana `cost` of
/// `source`; the first by default. With `order`, also whether they pay the mana after the other
/// parts of the cost (`true`): one question for both. Asked once for a cost whose parts are then
/// tried in another order ([`crate::special_actions::SpecialState::payment_chosen`]).
pub(super) fn ask<T>(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    source: Option<ObjectId>,
    offered: &Offered<T>,
    order: bool,
) -> (usize, bool) {
    let found = &offered.payments;
    if found.len() < 2 {
        return (0, false);
    }
    let chosen = g.special.payment_chosen.as_ref().filter(|_| !order);
    let same = |f: &Found<T>, of: &[Part]| no_more(&f.costs, of) && no_more(of, &f.costs);
    if let Some(k) = chosen.and_then(|of| found.iter().position(|f| same(f, of))) {
        return (k, false);
    }
    let costs: Vec<&[Part]> = found.iter().map(|f| f.costs.as_slice()).collect();
    let mut options = options(g, p, &costs);
    if order {
        let with = |o: &PaymentOption| {
            ["first", "last"].map(|when| PaymentOption {
                text: format!("{}; pay the mana {when}", o.text),
                ..o.clone()
            })
        };
        options = options.iter().flat_map(with).collect();
    }
    let what = source.and_then(|s| crate::prompts::payment_for(g, p, s));
    let mut prompt = match what {
        Some(what) => format!("Choose how to pay {cost} for {what}"),
        None => format!("Choose how to pay {cost}"),
    };
    if offered.more {
        prompt += MAY_BE_OTHERS;
    }
    let n = options.len();
    let decision = Decision::ChoosePayment {
        source,
        prompt,
        options,
    };
    let k = match g.ask(p, decision) {
        Answer::Index(k) if k < n => k,
        _ => 0,
    };
    if order {
        (k / 2, k % 2 == 1)
    } else {
        (k, false)
    }
}

/// Whether mana abilities are activated for a cost whose mana the pool pays: for the life or the
/// cards that its other parts take ([`pay_mana`]).
pub(crate) fn activates_for_the_rest(g: &Game, p: PlayerId, spend: &SpendContext) -> bool {
    let fed = &spend.fed;
    !fed.needed.is_empty() || fed.first.is_some() || spend.life_needed > payable_life(g, p)
}
