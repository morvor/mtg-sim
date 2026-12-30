//! Which payment, where every payment of a mana cost costs more than tapping permanents for mana:
//! the player is asked, if there's more than one that differs in what it costs (register
//! `automatic-mana-payment`). "1 damage from Caves of Koilos" or "sacrifice Blood Pet" for
//! Disfigure's {B}.
//!
//! The planner finds one payment, the cheapest ([`super::price`]). If it only taps permanents for
//! mana, it's made, and nothing here is done. Otherwise others are looked for by planning again
//! with less of what a payment found so far costs ([`Limits`]), one part of it at a time, the
//! cheapest first: a payment that doesn't cost all that another one does uses less of some part
//! of it, so none is left out but for the bounds ([`MAX_PLANS`], [`MAX_OFFERED`]). What two
//! payments cost is compared part by part ([`Part`]), objects that are alike being the same
//! ([`Thing`]); one that costs all that another does and more isn't offered.
//!
//! The payment chosen is then carried out as planned. Not asked while a mana ability that's
//! activated for a payment is itself paid for: that was planned with it.

use super::price::{self, Price};
use super::*;
use crate::decision::{Answer, Decision, PaymentOption};
use crate::oracle::render::join_list;

/// How many more payments are planned for one cost, at most (register `payments-offered`).
const MAX_PLANS: usize = 40;

/// The most payments offered (register `payments-offered`).
pub const MAX_OFFERED: usize = 10;

/// An object as far as a payment that takes it is concerned: two with the same characteristics
/// and state are the same.
#[derive(Clone, Debug)]
pub struct Thing {
    key: String,
    id: ObjectId,
}

impl PartialEq for Thing {
    fn eq(&self, other: &Thing) -> bool {
        self.key == other.key
    }
}

/// What a payment does with an object.
#[derive(Clone, Debug, PartialEq)]
enum How {
    Sacrifice,
    Exile,
    Discard,
    Tap,
    Untap,
    Remove(CounterKind),
    Put(CounterKind),
}

/// A kind of thing a payment can cost.
#[derive(Clone, Debug, PartialEq)]
enum What {
    /// Damage dealt by the object (`damage`), or life lost to it.
    Harm {
        by: Thing,
        damage: bool,
    },
    /// Life paid.
    Life,
    Energy,
    Does {
        how: How,
        to: Thing,
    },
    /// Some of these, which the player then chooses.
    SomeOf {
        how: How,
        of: Vec<ObjectId>,
    },
}

/// One of the things a payment costs, and how much of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    what: What,
    n: u32,
}

/// What a payment may cost, where others are known ([`each_payment`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Limits {
    /// Nothing but permanents tapped for mana.
    only_tapping: bool,
    /// How many activations at most cost just that.
    uses: Vec<(Vec<Part>, usize)>,
    /// The most life paid for symbols.
    pub(super) symbol_life: Option<u32>,
}

impl Limits {
    pub(super) fn is_empty(&self) -> bool {
        !self.only_tapping && self.uses.is_empty()
    }

    /// Those of `sources` a payment within these limits can use: of those that cost what's
    /// limited, the first ones that make the same mana in the same way.
    pub(super) fn within(
        &self,
        g: &Game,
        p: PlayerId,
        mut sources: Vec<ManaSource>,
    ) -> Vec<ManaSource> {
        if self.only_tapping {
            sources.retain(|s| price::level(s) <= price::TAPS_CREATURE);
            return sources;
        }
        let mut things = Things::default();
        // By the limit, and what they do: the activations let through.
        type Act = (ObjectId, u64, u32, Option<u32>, Vec<ObjectId>);
        let mut through: Vec<(usize, String, Vec<Act>)> = Vec::new();
        sources.retain(|s| {
            if price::level(s) <= price::TAPS_CREATURE {
                return true;
            }
            let costs = things.cost_of(g, p, std::iter::once(s), 0);
            let Some(k) = self.uses.iter().position(|(of, _)| *of == costs) else {
                return true;
            };
            let most = self.uses[k].1;
            if most == 0 {
                return false;
            }
            let does = things.does(s);
            let taken = if s.exact { s.sac_pool.clone() } else { vec![] };
            let act: Act = (s.obj, s.ability.uid, s.repeat, s.x, taken);
            let at = through.iter().position(|(l, d, _)| *l == k && *d == does);
            let at = at.unwrap_or_else(|| {
                through.push((k, does, Vec::new()));
                through.len() - 1
            });
            let acts = &mut through[at].2;
            // (Uses of a special action are alike.)
            if s.offer.is_none() && acts.contains(&act) {
                return true;
            }
            let let_through = acts.len() < most;
            if let_through {
                acts.push(act);
            }
            let_through
        });
        sources
    }

    /// These with at most `n` activations that cost `costs`.
    fn with_uses(&self, costs: &[Part], n: usize) -> Limits {
        let mut out = self.clone();
        match out.uses.iter_mut().find(|(of, _)| of == costs) {
            Some((_, most)) => *most = n.min(*most),
            None => out.uses.push((costs.to_vec(), n)),
        }
        out
    }

    /// Whether they're the same limits, in whatever order.
    fn same(&self, other: &Limits) -> bool {
        self.symbol_life == other.symbol_life
            && self.uses.len() == other.uses.len()
            && self.uses.iter().all(|u| other.uses.contains(u))
    }

    /// Whether a payment whose activations cost `uses` is within them.
    fn hold(&self, uses: &[(Vec<Part>, usize)], symbol_life: u32) -> bool {
        self.symbol_life.is_none_or(|n| symbol_life <= n)
            && self.uses.iter().all(|(of, most)| {
                let used = uses.iter().find(|(costs, _)| costs == of);
                used.is_none_or(|(_, n)| n <= most)
            })
    }
}

/// The objects seen so far, as [`Thing`]s, and what mana abilities do in words.
#[derive(Default)]
struct Things {
    keys: HashMap<ObjectId, String>,
    words: HashMap<u64, String>,
}

impl Things {
    fn thing(&mut self, g: &Game, id: ObjectId) -> Thing {
        let key = self.keys.entry(id).or_insert_with(|| key_of(g, id));
        Thing {
            key: key.clone(),
            id,
        }
    }

    /// What the ability of `s` does and the mana it makes.
    fn does(&mut self, s: &ManaSource) -> String {
        let words = self.words.entry(s.ability.uid).or_insert_with(|| {
            crate::ability::without_ability_uids(|| format!("{:?}", s.ability.kind))
        });
        format!("{words}{:?}{:?}{:?}", s.units, s.one_type, s.color)
    }

    /// What the activations `sources`, all of one payment, and `symbol_life` paid for symbols
    /// cost, each kind of thing once.
    fn cost_of<'a>(
        &mut self,
        g: &Game,
        p: PlayerId,
        sources: impl Iterator<Item = &'a ManaSource>,
        symbol_life: u32,
    ) -> Vec<Part> {
        let mut out = Parts::default();
        out.add(What::Life, symbol_life);
        // Which objects something is done to for good, those only tapped, and those of which some
        // are taken.
        let mut done: Vec<(How, ObjectId)> = Vec::new();
        let mut some: Vec<(How, Vec<ObjectId>, usize)> = Vec::new();
        let mut taps: Vec<ObjectId> = Vec::new();
        for s in sources {
            out.add(What::Life, s.life);
            out.add(What::Energy, s.energy);
            for h in &s.harmed_by {
                let name = g.obj(h.by).chars.name.to_string();
                let by = Thing {
                    key: name,
                    id: h.by,
                };
                let damage = h.damage;
                out.add(What::Harm { by, damage }, h.amount);
            }
            let AbilityKind::Activated(act) = &s.ability.kind else {
                continue;
            };
            if s.taps() {
                taps.push(s.obj);
            }
            if s.sacrifices() {
                let how = if s.exiles() {
                    How::Exile
                } else {
                    How::Sacrifice
                };
                done.push((how, s.obj));
            }
            if let Some((o, by)) = s.planned.taken.as_ref().map(filters::Taken::what) {
                let by = g.obj(by.0).chars.abilities.iter().find(|a| a.uid == by.1);
                let how = by.map_or(How::Sacrifice, |a| takes(a, 1));
                done.push((how, o));
            }
            let mut ctx = Ctx::new(Some(s.obj), p);
            if let Some(x) = s.x {
                (ctx.x, ctx.x_defined) = (x as i32, true);
            }
            for part in &act.cost.parts {
                let (how, count) = match part {
                    CostPart::RemoveCounters { kind, count } => (How::Remove(kind.clone()), count),
                    CostPart::AddCounters { kind, count } => (How::Put(kind.clone()), count),
                    _ => continue,
                };
                let to = self.thing(g, s.obj);
                let n = g.eval_value(count, &ctx).max(0) as u32;
                out.add(What::Does { how, to }, n);
            }
            if s.sac_count > 0 {
                some.push((
                    takes(&s.ability, s.sac_count),
                    s.sac_pool.clone(),
                    s.sac_count,
                ));
            }
            if s.tap_count > 0 {
                some.push((How::Tap, s.tap_pool.clone(), s.tap_count));
            }
        }
        // Several activations that take some of the same objects.
        let mut joined: Vec<(How, Vec<ObjectId>, usize)> = Vec::new();
        for (how, mut of, n) in some {
            of.sort_unstable();
            match joined.iter_mut().find(|(h, x, _)| *h == how && *x == of) {
                Some((_, _, m)) => *m += n,
                None => joined.push((how, of, n)),
            }
        }
        // Where it's all of those left, which is known.
        loop {
            for (how, of, _) in &mut joined {
                let only_taps = *how == How::Tap;
                of.retain(|o| {
                    let gone = |(h, x): &(How, ObjectId)| x == o && (*h != How::Tap || only_taps);
                    !(done.iter().any(gone) || only_taps && taps.contains(o))
                });
            }
            let Some(k) = joined.iter().position(|(_, of, n)| of.len() <= *n) else {
                break;
            };
            let (how, of, _) = joined.swap_remove(k);
            done.extend(of.into_iter().map(|o| (how.clone(), o)));
        }
        for (how, o) in done {
            let to = self.thing(g, o);
            out.add(What::Does { how, to }, 1);
        }
        for (how, of, n) in joined {
            let first = self.thing(g, of[0]);
            let alike = of.iter().all(|o| self.thing(g, *o) == first);
            let what = match alike {
                true => What::Does { how, to: first },
                false => What::SomeOf { how, of },
            };
            out.add(what, n as u32);
        }
        out.0
    }
}

/// What an ability whose cost takes `n` other objects does with them.
fn takes(a: &Ability, n: usize) -> How {
    let AbilityKind::Activated(act) = &a.kind else {
        return How::Sacrifice;
    };
    let how = |c: &CostPart| match c {
        CostPart::Sacrifice { .. } => Some(How::Sacrifice),
        CostPart::Exile { .. } | CostPart::CollectEvidence(_) => Some(How::Exile),
        CostPart::Discard { .. } => Some(How::Discard),
        CostPart::UntapTapped { .. } => Some(How::Untap),
        // (A Food, or three cards from a graveyard: CR 701.61a.)
        CostPart::Forage if n == 1 => Some(How::Sacrifice),
        CostPart::Forage => Some(How::Exile),
        _ => None,
    };
    act.cost
        .parts
        .iter()
        .find_map(how)
        .unwrap_or(How::Sacrifice)
}

/// The parts of a cost, each kind of thing once.
#[derive(Default)]
struct Parts(Vec<Part>);

impl Parts {
    fn add(&mut self, what: What, n: u32) {
        if n == 0 {
            return;
        }
        match self.0.iter_mut().find(|x| x.what == what) {
            Some(x) => x.n += n,
            None => self.0.push(Part { what, n }),
        }
    }
}

/// Whether a payment that costs `a` costs nothing that one that costs `b` doesn't.
fn no_more(a: &[Part], b: &[Part]) -> bool {
    let within = |x: &Part| b.iter().any(|y| x.what == y.what && x.n <= y.n);
    a.iter().all(within)
}

/// The permanents attached to `id`.
fn attached(g: &Game, id: ObjectId) -> impl Iterator<Item = &GameObject> {
    g.permanents()
        .filter(move |o| o.attached_to == Some(Entity::Object(id)))
}

/// Whether the creature `id` is attacking (`true`) or blocking.
fn combat_role(g: &Game, id: ObjectId) -> Option<bool> {
    match g.is_attacking(id) {
        true => Some(true),
        false => g.is_blocking(id).then_some(false),
    }
}

/// What matters of the object `id` to a player who would give it up: its characteristics and its
/// state.
fn key_of(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    let mut attached: Vec<&str> = attached(g, id).map(|a| a.chars.name.as_str()).collect();
    attached.sort_unstable();
    crate::ability::without_ability_uids(|| {
        format!(
            "{:?}",
            (
                (&o.chars, o.zone, o.is_token(), o.owner, o.controller),
                (&o.counters, o.tapped, o.face_down, o.damage, &attached),
                (
                    o.attached_to,
                    o.is_commander,
                    &o.choices,
                    combat_role(g, id)
                ),
                (o.is_creature() && o.summoning_sick, &o.goaded_by),
            )
        )
    })
}

/// A payment found, and what it costs.
#[derive(Clone)]
pub(crate) struct Found<T> {
    pub payment: T,
    costs: Vec<Part>,
    price: Price,
}

/// A payment not yet looked at for others beside it.
struct Next {
    price: Price,
    limits: Limits,
    /// What its activations cost, those that cost the same counted together, and the life paid for
    /// symbols.
    uses: Vec<(Vec<Part>, usize)>,
    symbol_life: u32,
}

/// The payments that differ in what they cost `p`, the default first: `first`, the cheapest that
/// was planned, and what `again` plans within limits. (The plan of one: `plan`.) Only `first` if it
/// only taps permanents for mana, or another that does.
pub(crate) fn each_payment<T>(
    g: &Game,
    p: PlayerId,
    first: T,
    plan: impl Fn(&T) -> &Plan,
    again: impl Fn(&Game) -> Option<T>,
) -> Vec<Found<T>> {
    let mut things = Things::default();
    let found = |things: &mut Things, payment: T| {
        let plan = plan(&payment);
        let sources = plan.iter().map(|(s, _)| s);
        Found {
            costs: things.cost_of(g, p, sources, plan.symbol_life),
            price: Price::of(g, p, plan),
            payment,
        }
    };
    if price::is_trivial(plan(&first)) || g.special.short_search {
        let costs = Vec::new();
        let price = Price::default();
        return vec![Found {
            payment: first,
            costs,
            price,
        }];
    }
    let mut then = g.clone();
    then.special.short_search = true;
    let mut again = |limits: Limits| {
        then.special.payment_limits = limits;
        again(&then)
    };
    let only_tapping = Limits {
        only_tapping: true,
        symbol_life: Some(0),
        ..Default::default()
    };
    if let Some(payment) = again(only_tapping) {
        return vec![found(&mut things, payment)];
    }
    let next = |things: &mut Things, plan: &Plan, price: Price, limits: Limits| {
        let mut uses: Vec<(Vec<Part>, usize)> = Vec::new();
        for (s, _) in plan.iter() {
            let costs = things.cost_of(g, p, std::iter::once(s), 0);
            match uses.iter_mut().find(|(of, _)| *of == costs) {
                _ if costs.is_empty() => {}
                Some((_, n)) => *n += 1,
                None => uses.push((costs, 1)),
            }
        }
        Next {
            price,
            limits,
            uses,
            symbol_life: plan.symbol_life,
        }
    };
    let first = found(&mut things, first);
    let begin = next(
        &mut things,
        plan(&first.payment),
        first.price,
        Limits::default(),
    );
    let mut all = vec![first];
    let mut left = vec![begin];
    let mut tried: Vec<Limits> = Vec::new();
    let mut plans = 0;
    while let Some(at) = (0..left.len()).min_by_key(|k| left[*k].price) {
        let from = left.remove(at);
        let mut less: Vec<Limits> = Vec::new();
        for (costs, n) in &from.uses {
            less.push(from.limits.with_uses(costs, n - 1));
        }
        if from.symbol_life > 0 {
            less.push(Limits {
                symbol_life: Some(from.symbol_life - 1),
                ..from.limits.clone()
            });
        }
        for limits in less {
            if plans == MAX_PLANS || tried.iter().any(|t| t.same(&limits)) {
                continue;
            }
            plans += 1;
            tried.push(limits.clone());
            let Some(payment) = again(limits.clone()) else {
                continue;
            };
            let payment = found(&mut things, payment);
            let plan = plan(&payment.payment);
            let after = next(&mut things, plan, payment.price, limits);
            if !after.limits.hold(&after.uses, after.symbol_life) {
                continue;
            }
            left.push(after);
            let same = |f: &Found<T>| {
                no_more(&f.costs, &payment.costs) && no_more(&payment.costs, &f.costs)
            };
            if !all.iter().any(same) {
                all.push(payment);
            }
        }
    }
    all.sort_by_key(|f| f.price);
    let more = |f: &Found<T>| {
        let less = |o: &Found<T>| no_more(&o.costs, &f.costs) && !no_more(&f.costs, &o.costs);
        all.iter().any(less)
    };
    let more: Vec<bool> = all.iter().map(more).collect();
    let mut more = more.into_iter();
    all.retain(|_| !more.next().unwrap_or(false));
    all.truncate(MAX_OFFERED);
    all
}

/// Pays one cost: a payment the player chooses for it is this cost's own, asked about once
/// ([`crate::special_actions::SpecialState::payment_chosen`]).
pub(crate) fn of_one_cost<R>(g: &mut Game, pay: impl FnOnce(&mut Game) -> R) -> R {
    let outer = g.special.payment_chosen.take();
    let paid = pay(g);
    g.special.payment_chosen = outer;
    paid
}

/// The payment of the mana `cost` that `p` makes, of those there are beside `planned` (which is
/// planned with `spend`, [`plan_by_payer`]): the one they choose, if every one costs more than
/// permanents tapped for mana and they differ in what they cost; and whether that was so.
pub(super) fn choose(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    planned: Payment,
) -> (Payment, bool) {
    // (A mana ability's own cost is paid as it was planned with the rest.)
    if g.mana_planned.is_some() || price::is_trivial(&planned.0) {
        return (planned, false);
    }
    let again = |g: &Game| plan_by_payer(g, p, cost, spend, reserve);
    let (payment, chosen) = choose_of(g, p, cost, spend.source, planned, |(plan, _)| plan, again);
    let asked = chosen.is_some();
    if asked {
        g.special.payment_chosen = chosen;
    }
    (payment, asked)
}

/// [`choose`], of payments of any kind (their plan: `plan`), given `first` and how the others are
/// planned ([`each_payment`]), for the mana `cost` of `source`: the one chosen, and what it costs
/// if there were several.
pub(crate) fn choose_of<T>(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    source: Option<ObjectId>,
    first: T,
    plan: impl Fn(&T) -> &Plan,
    again: impl Fn(&Game) -> Option<T>,
) -> (T, Option<Vec<Part>>) {
    let mut found = each_payment(g, p, first, plan, again);
    let (k, _) = ask(g, p, cost, source, &found, false);
    let several = found.len() > 1;
    let chosen = found.swap_remove(k);
    (chosen.payment, several.then_some(chosen.costs))
}

/// A plan with what's paid and how ([`plan_by_payer`]).
type Payment = (Plan, (ManaCost, SpendContext));

/// Asks `p` which of the payments `found` they make, if there are several, for the mana `cost` of
/// `source`; the first by default. With `order`, also whether they pay the mana after the other
/// parts of the cost (`true`): one question for both. Asked once for a cost whose parts are then
/// tried in another order ([`crate::special_actions::SpecialState::payment_chosen`]).
fn ask<T>(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    source: Option<ObjectId>,
    found: &[Found<T>],
    order: bool,
) -> (usize, bool) {
    if found.len() < 2 {
        return (0, false);
    }
    let chosen = g.special.payment_chosen.as_ref().filter(|_| !order);
    let same = |f: &Found<T>, of: &[Part]| no_more(&f.costs, of) && no_more(of, &f.costs);
    if let Some(k) = chosen.and_then(|of| found.iter().position(|f| same(f, of))) {
        return (k, false);
    }
    let mut options = options(g, p, found);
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
    let prompt = match what {
        Some(what) => format!("Choose how to pay {cost} for {what}"),
        None => format!("Choose how to pay {cost}"),
    };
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

/// The mana `cost` can be paid from the pool, but its other parts can't be paid before mana
/// abilities are activated (one puts a card into the graveyard that another part exiles, or gains
/// life). Activates them, and returns whether the mana is then paid last: which payment is made
/// and that order are one question. `None` if they can't be activated.
pub(crate) fn activate_and_order(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    ask_order: impl FnOnce(&mut Game) -> bool,
) -> Option<bool> {
    if let Some(first) = &spend.fed.first {
        feed_first(g, p, first, reserve)?;
    }
    let planned = plan_by_payer(g, p, cost, spend, reserve)?;
    let again = |g: &Game| plan_by_payer(g, p, cost, spend, reserve);
    let mut found = each_payment(g, p, planned, |(plan, _)| plan, again);
    let (k, last) = match found.len() {
        1 => (0, ask_order(g)),
        _ => ask(g, p, cost, spend.source, &found, true),
    };
    let (plan, (_, spend)) = found.swap_remove(k).payment;
    activate_plan(g, p, &plan, &spend, reserve, |_, _| false)?;
    if g.dirty {
        g.recompute();
    }
    Some(last)
}

/// The payments `found` as options: what each costs in words, the life and damage, and the objects
/// taken.
fn options<T>(g: &Game, p: PlayerId, found: &[Found<T>]) -> Vec<PaymentOption> {
    let names = names(g, found.iter().flat_map(|f| &f.costs));
    let option = |f: &Found<T>| {
        let mut parts: Vec<&Part> = f.costs.iter().collect();
        parts.sort_by_key(|x| !matches!(x.what, What::Harm { .. } | What::Life));
        let text: Vec<String> = parts.iter().map(|x| in_words(g, p, x, &names)).collect();
        let life = parts.iter().map(|x| match x.what {
            What::Harm { .. } | What::Life => x.n,
            _ => 0,
        });
        let takes = parts.iter().filter_map(|x| match &x.what {
            What::Does { to, .. } => Some(to.id),
            _ => None,
        });
        PaymentOption {
            text: join_list(&text, "and"),
            life: life.sum(),
            takes: takes.collect(),
        }
    };
    found.iter().map(option).collect()
}

/// How the objects of `parts` are named: with what tells those of one name apart.
fn names<'a>(g: &Game, parts: impl Iterator<Item = &'a Part>) -> Vec<(String, String)> {
    let mut things: Vec<Thing> = Vec::new();
    let mut seen = Things::default();
    for x in parts {
        let of = match &x.what {
            What::Does { to, .. } => vec![to.clone()],
            What::SomeOf { of, .. } => of.iter().map(|o| seen.thing(g, *o)).collect(),
            _ => continue,
        };
        for t in of {
            if !things.contains(&t) {
                things.push(t);
            }
        }
    }
    let name = |t: &Thing| plain_name(g, t.id);
    let named = |t: &Thing| {
        let own = name(t);
        let alike: Vec<&Thing> = things.iter().filter(|x| name(x) == own).collect();
        if alike.len() < 2 {
            return own;
        }
        let traits: Vec<Vec<String>> = alike.iter().map(|x| traits(g, x.id)).collect();
        let apart = |of: &[String]| {
            let each = of.iter().filter(|w| !traits.iter().all(|v| v.contains(w)));
            each.cloned().collect::<Vec<String>>()
        };
        let mine = apart(&self::traits(g, t.id));
        let same = traits.iter().filter(|v| apart(v) == mine).count();
        match (mine.is_empty(), same) {
            (true, 1) => own,
            (_, 1) => format!("{own} ({})", mine.join(", ")),
            _ => format!("{own} (object {})", t.id.0),
        }
    };
    things.iter().map(|t| (t.key.clone(), named(t))).collect()
}

fn plain_name(g: &Game, id: ObjectId) -> String {
    let o = g.obj(id);
    match (o.face_down, o.chars.name.is_empty()) {
        (false, false) => o.chars.name.to_string(),
        _ if o.is_creature() => "a face-down creature".into(),
        _ => "a face-down permanent".into(),
    }
}

/// What may tell an object from another of the same name.
fn traits(g: &Game, id: ObjectId) -> Vec<String> {
    let o = g.obj(id);
    let mut out: Vec<String> = Vec::new();
    let mut say = |when: bool, what: &str| out.extend(when.then(|| what.to_string()));
    say(o.is_token(), "a token");
    say(o.is_commander, "your commander");
    say(o.tapped, "tapped");
    let role = combat_role(g, id);
    say(role == Some(true), "attacking");
    say(role == Some(false), "blocking");
    say(o.damage > 0, "damaged");
    say(o.is_creature() && o.summoning_sick, "new this turn");
    match o.zone {
        Zone::Hand(_) => say(true, "in your hand"),
        Zone::Graveyard(_) => say(true, "in your graveyard"),
        _ => {}
    }
    let counters = o.counters.iter().filter(|(_, n)| **n > 0);
    out.extend(counters.map(|(kind, n)| match n {
        1 => format!("with a {kind} counter"),
        n => format!("with {n} {kind} counters"),
    }));
    let with = attached(g, id).map(|a| format!("with {} attached", a.chars.name));
    out.extend(with);
    if let (Some(n), Some(t)) = (o.chars.power, o.chars.toughness) {
        out.push(format!("{n}/{t}"));
    }
    out
}

/// A part of what a payment costs, for `p`: "1 damage from Caves of Koilos".
fn in_words(g: &Game, p: PlayerId, x: &Part, names: &[(String, String)]) -> String {
    let n = x.n;
    let named = |t: &Thing| {
        let known = names.iter().find(|(key, _)| *key == t.key);
        known.map_or_else(|| plain_name(g, t.id), |(_, name)| name.clone())
    };
    let of = |t: &Thing| {
        let o = g.obj(t.id);
        match o.zone == Zone::Battlefield && o.controller != p {
            true => format!("{}'s {}", o.controller, named(t)),
            false => named(t),
        }
    };
    let counters = |kind: &CounterKind| match n {
        1 => format!("a {kind} counter"),
        n => format!("{n} {kind} counters"),
    };
    let verb = |how: &How| match how {
        How::Sacrifice => "sacrifice",
        How::Exile => "exile",
        How::Discard => "discard",
        How::Tap => "tap",
        How::Untap => "untap",
        How::Remove(_) => "remove",
        How::Put(_) => "put",
    };
    match &x.what {
        What::Life => format!("pay {n} life"),
        What::Energy => format!("pay {n} energy"),
        What::Harm { by, damage: true } => format!("{n} damage from {}", of(by)),
        What::Harm { by, .. } => format!("lose {n} life to {}", of(by)),
        What::Does {
            how: How::Remove(kind),
            to,
        } => format!("remove {} from {}", counters(kind), of(to)),
        What::Does {
            how: How::Put(kind),
            to,
        } => format!("put {} on {}", counters(kind), of(to)),
        What::Does { how, to } => {
            let from = match (g.obj(to.id).zone, how) {
                (Zone::Hand(_), How::Exile) => " from your hand",
                (Zone::Graveyard(_), _) => " from your graveyard",
                _ => "",
            };
            match n {
                1 => format!("{} {}{from}", verb(how), of(to)),
                n => format!("{} {n} of {}{from}", verb(how), of(to)),
            }
        }
        What::SomeOf { how, of: some } => {
            let cards = match n {
                1 => "a card".to_string(),
                n => format!("{n} cards"),
            };
            let zone = g.obj(some[0]).zone;
            match (zone, how) {
                (Zone::Hand(_), How::Discard) => return format!("discard {cards}"),
                (Zone::Hand(_), _) => return format!("{} {cards} from your hand", verb(how)),
                (Zone::Graveyard(_), _) => {
                    return format!("{} {cards} from your graveyard", verb(how))
                }
                _ => {}
            }
            let mut each: Vec<String> = Vec::new();
            for o in some {
                let t = Thing {
                    key: key_of(g, *o),
                    id: *o,
                };
                let name = of(&t);
                if !each.contains(&name) {
                    each.push(name);
                }
            }
            let few = match n {
                1 => "one".to_string(),
                n => n.to_string(),
            };
            match each.len() > MAX_NAMED {
                true => format!("{} {few} of {} permanents", verb(how), some.len()),
                false => format!("{} {few} of {}", verb(how), join_list(&each, "and")),
            }
        }
    }
}

/// The most permanents named where some of them are taken.
const MAX_NAMED: usize = 5;
