//! Payments with a mana ability that costs mana, a filter: "{1}, {T}: Add {B}{G}." (Golgari
//! Signet), Loot's "Exhaust — {G}, {T}: Add three mana of any one color.", "{2}, {T}: Choose a
//! color. Add an amount of mana of that color equal to your devotion to that color." (Nykthos,
//! Shrine to Nyx). It may be activated while a cost is paid, its own mana cost paid first with
//! other mana (CR 605.3a, 601.2g).
//!
//! Planned only when the cost can't be paid without one, or not without paying life or
//! sacrificing or so where one spares that ([`plan_with_cheaper_filter`]), and with several
//! activations of such abilities only if one doesn't do ([`plan_with_several`]). With one, the
//! ability's cost and the cost being paid are planned together ([`FirstCost`]), so that each
//! source's mana goes where it's needed. The sources are activated in this order
//! ([`Planner::in_order`]):
//!
//! 1. those that pay nothing of the filter's cost and take no object (sacrifice, exile or
//!    discard one), so that they count what those after them take: Tolarian Academy is tapped
//!    before Chromatic Star, or a Lotus Petal paying for it, is sacrificed;
//! 2. those that pay the filter's cost, which may make more mana than it takes;
//! 3. the filter;
//! 4. the others.
//!
//! With several, one that can be activated again is planned up to once for each mana the payment
//! takes ([`filters_again`]).
//!
//! What pays the filter's cost may be what the filter counts (a creature sacrificed to
//! Ashnod's Altar for Nykthos's {2}, and devotion): a plan that may change that is tried on a
//! copy of the game up to the filter, and if it then makes less, the rest is planned anew with
//! what there is then. If that's too little, both are planned together again in other ways
//! ([`TooLittle::instead_of`]): without taking what the filter counts, or with the less it makes.
//!
//! A filter may also be sacrificed for the mana that pays its own cost
//! ([`paid_with_its_own_object`]).

use super::*;
use std::cmp::Reverse;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

/// The most mana abilities that cost mana tried for one payment, each with every way to pay its
/// cost and every way its mana can turn out.
pub(super) const MAX_FILTERS: usize = 8;

/// The most ways to pay with one filter that are tried ([`Try`]), when what pays its cost leaves
/// it too little to make.
const MAX_TRIES: usize = 24;

/// The payment of `reqs`, which the player's other mana abilities can't pay alone, with one that
/// costs mana. `sources_for`: those others, as often as could be of use for so much mana.
fn plan_with_filter(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources_for: &dyn Fn(usize) -> Vec<ManaSource>,
) -> Option<Plan> {
    let (filters, sources) = to_plan_with_one(g, p, reqs, spend, reserve, sources_for)?;
    let any = |_: &Plan| true;
    let limits = &g.special.payment_limits;
    let mut each = filters.iter().filter(|w| limits.may_stay(&w[0]));
    let planned = each.find_map(|w| with_ways(g, p, reqs, spend, reserve, &sources, w, &any));
    let own =
        |w: &Vec<ManaSource>| paid_with_its_own_object(g, p, reqs, spend, reserve, w, &sources);
    planned.or_else(|| filters.iter().find_map(own))
}

/// What a payment of `reqs` with one mana ability that costs mana is planned with: those abilities,
/// each with the ways its mana can turn out, and the player's others, as often as could be of use.
/// `None` if there's no such ability.
#[allow(clippy::type_complexity)]
fn to_plan_with_one(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources_for: &dyn Fn(usize) -> Vec<ManaSource>,
) -> Option<(Vec<Vec<ManaSource>>, Vec<ManaSource>)> {
    let needed = units_needed(reqs);
    let mut filters = filters_by_ability(g, p, spend, reserve, Some(needed));
    // (Each {X} in the cost of one ability isn't another.)
    let mut abilities: Vec<ManaSource> = Vec::new();
    filters.retain(|ways| {
        let same = |a: &ManaSource| same_ability(a, &ways[0]);
        let at = abilities.iter().position(same).unwrap_or_else(|| {
            abilities.push(ways[0].clone());
            abilities.len() - 1
        });
        at < MAX_FILTERS
    });
    // The others may pay for the filter's own cost too.
    let cost = |ways: &Vec<ManaSource>| {
        let cost = ways[0].mana.as_ref().and_then(|m| expand(m, None));
        cost.map_or(0, |reqs| units_needed(&reqs))
    };
    let sources = sources_for(needed + filters.iter().map(cost).max()?);
    Some((filters, sources))
}

/// A payment of `reqs` with a mana ability that costs mana, where the best one known has a
/// `price` beyond tapped permanents: the first that costs less. Not where life may pay for the
/// symbols of a color ("For each {B} in a cost, you may pay 2 life rather than pay that mana"); no
/// Phyrexian symbol is paid with life.
pub(super) fn plan_with_cheaper_filter(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources_for: &dyn Fn(usize) -> Vec<ManaSource>,
    price: Price,
) -> Option<Plan> {
    if !spend.pay_life_for.is_empty() {
        return None;
    }
    let (filters, sources) = to_plan_with_one(g, p, reqs, spend, reserve, sources_for)?;
    let with_mana = |r: &Req| match *r {
        Req::Phyrexian(c) => Req::Colored(c),
        Req::PhyrexianHybrid(a, b) => Req::Hybrid(a, b),
        Req::PhyrexianAny => Req::Generic,
        r => r,
    };
    let mut reqs: Vec<Req> = reqs.iter().map(with_mana).collect();
    // (Generic mana last, `expand`.)
    reqs.sort_by_key(|r| matches!(r, Req::Generic));
    let less = |plan: &Plan| Price::of(g, p, plan, spend) < price;
    let limits = &g.special.payment_limits;
    let mut filters = filters.iter().filter(|w| limits.may_stay(&w[0]));
    filters.find_map(|ways| with_ways(g, p, &reqs, spend, reserve, &sources, ways, &less))
}

/// The first `wanted` payment found of `reqs` with the mana ability of `ways`, which costs mana,
/// and `sources`.
#[allow(clippy::too_many_arguments)]
fn with_ways(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
    ways: &[ManaSource],
    wanted: &dyn Fn(&Plan) -> bool,
) -> Option<Plan> {
    let f = &ways[0];
    let others = sources.iter().filter(|s| !s.conflicts_with(f));
    let with = WithFilter {
        g,
        p,
        reqs,
        spend,
        reserve,
        f,
        ways,
        others: others.cloned().collect(),
        anyway: false,
    };
    with.plan(wanted)
}

/// The payment of `reqs` with the mana ability of `ways`, whose own mana cost is paid by
/// sacrificing (or exiling) its own permanent to another mana ability: Blood Celebrant's
/// "{B}, Pay 1 life: Add one mana of any color." with Phyrexian Tower's "{T}, Sacrifice a
/// creature: Add {B}{B}." An ability is activated while its source is there; the mana for its
/// cost is made afterwards (CR 602.2b, 601.2g), and the ability exists independently of its
/// source (CR 113.7a). So it's planned first, with nothing before it, and pays for itself as
/// it's activated. Not if its cost taps or sacrifices its permanent (CR 601.2h), nor if the
/// other parts of the cost being paid can't do without it.
fn paid_with_its_own_object(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    ways: &[ManaSource],
    sources: &[ManaSource],
) -> Option<Plan> {
    let f = &ways[0];
    // (A part that exiles cards from the graveyard might take its card: not planned.)
    if !f.can_be_taken_for_itself() || !spend.fed.needed.is_empty() {
        return None;
    }
    // One such ability per payment: what's paid now for a planned mana ability's own cost is
    // planned with ordinary sources only. (Ashnod's Altar can't make Blood Celebrant's {B}; the
    // Celebrant itself would, for another {B}, and so on without end.)
    if g.mana_planned.is_some() {
        return None;
    }
    // The mana abilities that could take it, each tried.
    let mut takers: Vec<Taken> = Vec::new();
    for s in sources {
        let taken = Taken {
            obj: f.obj,
            by: (s.obj, s.ability.uid),
            left: Vec::new(),
        };
        if s.obj != f.obj && s.sac_pool.contains(&f.obj) && !takers.contains(&taken) {
            takers.push(taken);
        }
    }
    let with = |taken: Taken, planned: &(ManaSource, Vec<ManaType>)| {
        let mut act = planned.clone();
        act.0.mana = f.mana.clone();
        act.0.planned.taken = Some(taken);
        let mut now = looking_ahead(g);
        let apart = now.player(p).mana_pool.mana.len();
        crate::costs_export::untracked(|| {
            activate_planned(&mut now, p, &act, Default::default(), apart, reserve)
        })?;
        if now.is_live(f.obj) {
            return None;
        }
        if now.dirty {
            now.recompute();
        }
        spare_whats_new(g, &mut now);
        // The rest of the payment, and the other parts of the cost, with what there is then.
        let mut spend = spend.clone();
        for need in &mut spend.cost_needs {
            let taps = need.taps;
            need.pool
                .retain(|o| now.is_live(*o) && !(taps && now.obj(*o).tapped));
        }
        if !needs_met(&spend.cost_needs) {
            return None;
        }
        let needed = Some(units_needed(reqs));
        let left = sources_to_pay(&now, p, &spend, reserve, false, needed);
        let rest = solve_payment(&now, p, reqs, &spend, &Means::of(&now, p, &left))?;
        Some(rest.after([act]))
    };
    takers.into_iter().find_map(|taken| {
        // What its mana is to be, as if its cost were paid.
        let mut free = once_paid(ways);
        free.extend(taken.sources(sources.to_vec()));
        let plan = solve_payment(g, p, reqs, spend, &Means::of(g, p, &free))?;
        let own = plan.iter().find(|(s, _)| same_ability(s, f))?;
        with(taken.clone(), own).or_else(|| {
            // Not with the sources the rest is planned with: with Nomadic Elf's "{1}{G}: Add one
            // mana of any color." and Ashnod's Altar, a Swamp makes the {B} of {W}{B}, not the
            // {1}.
            let others = plan.iter().filter(|(s, _)| !same_ability(s, f));
            let left = others.map(|(s, _)| s.obj).collect();
            with(Taken { left, ..taken }, own)
        })
    })
}

/// A permanent taken to pay the mana cost of its own mana ability, the mana ability that takes
/// it (its source and its uid), and the permanents whose mana is left for the rest of the
/// payment ([`paid_with_its_own_object`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Taken {
    obj: ObjectId,
    by: (ObjectId, u64),
    left: Vec<ObjectId>,
}

impl ManaSource {
    /// Whether its own permanent may be taken to pay its mana cost ([`Taken`]): not if that taps or
    /// sacrifices it too.
    pub(super) fn can_be_taken_for_itself(&self) -> bool {
        self.mana.is_some() && !self.taps() && !self.sacrifices()
    }
}

impl Taken {
    /// Those of `sources` that can pay for it: no other takes the permanent, nor is another
    /// ability of the one that does used, nor one left for the rest. (That one takes no other: the
    /// rest of the payment may need it.)
    pub(super) fn sources(&self, sources: Vec<ManaSource>) -> Vec<ManaSource> {
        let can = |mut s: ManaSource| {
            if (s.obj, s.ability.uid) == self.by {
                if s.sac_count == 1 {
                    s.sac_pool.retain(|o| *o == self.obj);
                }
                Some(s)
            } else if s.obj == self.by.0 || self.left.contains(&s.obj) {
                None
            } else {
                s.sparing(&[self.obj])
            }
        };
        sources.into_iter().filter_map(can).collect()
    }
}

/// The mana abilities that cost mana which `p` could activate for a payment that needs so much
/// mana (`needed`, if that's known).
fn filters_of(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    needed: Option<usize>,
) -> Vec<ManaSource> {
    sources_to_pay(g, p, spend, reserve, true, needed)
        .into_iter()
        .filter(|s| s.mana.is_some())
        .collect()
}

/// [`filters_of`], each ability with the ways its mana can turn out (one for each color, for
/// Nykthos).
fn filters_by_ability(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    needed: Option<usize>,
) -> Vec<Vec<ManaSource>> {
    // Cheap test first: does the player control any mana ability with a mana cost?
    let any = g
        .permanents()
        .chain(cards_with_mana_abilities(g, p))
        .any(|o| {
            o.controller == p
                && o.chars.abilities.iter().any(|a| {
                    matches!(&a.kind, AbilityKind::Activated(act)
                if act.is_mana_ability && act.cost.mana.as_ref().is_some_and(|m| !m.is_zero()))
                })
        });
    let mut filters: Vec<Vec<ManaSource>> = Vec::new();
    if !any {
        return filters;
    }
    for s in filters_of(g, p, spend, reserve, needed) {
        // (Each value of {X} in its own mana cost is a cost of its own.)
        let same =
            |ways: &&mut Vec<ManaSource>| same_ability(&ways[0], &s) && ways[0].mana == s.mana;
        match filters.iter_mut().find(same) {
            Some(ways) => ways.push(s),
            None => filters.push(vec![s]),
        }
    }
    filters
}

/// What a mana ability that costs mana adds to the mana there is.
pub(super) struct Yield {
    /// What of its cost only mana pays.
    pub cost: Vec<Req>,
    /// What its mana may be spent as ([`types_there`]).
    pub types: u8,
    /// It as a source of what it makes beyond its cost, if it makes more. ("{1}, {T}: Add one mana
    /// of any color." makes none, but may make the color another one's cost asks for.)
    pub source: Option<ManaSource>,
}

/// What the mana abilities that cost mana add, of those `p` could activate.
pub(super) fn yields(g: &Game, p: PlayerId, reserve: Option<ObjectId>) -> Vec<Yield> {
    let life_for = crate::payment_rules::life_for_mana(g, p);
    let yielded = |mut source: ManaSource| {
        let mut cost = expand(&source.mana.take()?, None)?;
        cost.retain(|r| r.life(&life_for).is_none());
        let types = types_there(g, p, std::slice::from_ref(&source));
        let beyond = source.units.len().saturating_sub(cost.len());
        source.units.truncate(beyond);
        let source = (beyond > 0).then_some(source);
        Some(Yield {
            cost,
            types,
            source,
        })
    };
    let filters = filters_of(g, p, &SpendContext::default(), reserve, None);
    filters.into_iter().filter_map(yielded).collect()
}

/// The payment of the mana cost of the mana ability `f` by `p`.
fn cost_spend(g: &Game, p: PlayerId, f: &ManaSource) -> SpendContext {
    let spend = match &f.ability.kind {
        AbilityKind::Activated(act) => g.mana_ability_spend(p, f.obj, act),
        _ => SpendContext::default(),
    };
    payer_spend(g, p, &spend)
}

/// The payment of `cost` ([`plan_payment_by`]) with a mana ability that taps `o` and leaves it
/// there, whether or not the mana it makes pays for anything: "return a tapped creature you
/// control to its owner's hand" may take a creature tapped for mana (CR 601.2g-h).
pub(crate) fn plan_tapping(
    g: &Game,
    p: PlayerId,
    o: ObjectId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Tapping> {
    let (cost, spend) = as_paid_by(g, p, cost, spend);
    let cost = &cost;
    let reqs = expand(cost, spend.x_spend)?;
    let needed = Some(units_needed(&reqs));
    let all = sources_to_pay(g, p, &spend, reserve, true, needed);
    // Each such ability, with the ways its mana can turn out. It's planned as one that costs
    // mana is, if none.
    let mut tapping: Vec<Vec<ManaSource>> = Vec::new();
    for s in all
        .iter()
        .filter(|s| s.repeat == 0 && taps_and_leaves(s, o))
    {
        let mut s = s.clone();
        s.mana.get_or_insert_default();
        // (Not by its own {T}: then it's the one permanent the rest of that cost taps.)
        if s.tap_count == 1 && !(s.obj == o && s.taps()) {
            s.tap_pool = vec![o];
        }
        match tapping.iter_mut().find(|ways| same_ability(&ways[0], &s)) {
            Some(ways) => ways.push(s),
            None => tapping.push(vec![s]),
        }
    }
    let each = crate::cost_needs::each_way_to_reach(&spend);
    let together = each.into_iter().find_map(|spend| {
        let plan = tapping.iter().take(MAX_FILTERS).find_map(|ways| {
            let f = &ways[0];
            let others = all.iter();
            let others = others.filter(|s| s.mana.is_none() && !s.conflicts_with(f));
            let with = WithFilter {
                g,
                p,
                reqs: &reqs,
                spend: &spend,
                reserve,
                f,
                ways,
                others: others.cloned().collect(),
                anyway: true,
            };
            with.plan(&|_| true)
        })?;
        let upto = plan.iter().position(|(s, _)| s.mana.is_some())? + 1;
        Some(Tapping {
            plan,
            upto,
            spend,
            reserve,
        })
    });
    together.or_else(|| {
        let free = tapping.into_iter().flatten();
        let free = free.filter(|s| s.mana.as_ref().is_some_and(ManaCost::is_zero));
        tapping_at_first(g, p, o, cost, &spend, reserve, free)
    })
}

/// [`plan_tapping`] where the rest of the payment isn't planned together with the mana ability
/// that taps `o`, one of `abilities`, which cost no mana: it takes a filter (Azorius Signet), or an
/// activation that changes what others make. That ability is activated first, for the mana it makes
/// in a payment found without looking at `o`, or any other, and the rest planned with that mana in
/// the pool.
fn tapping_at_first(
    g: &Game,
    p: PlayerId,
    o: ObjectId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    abilities: impl Iterator<Item = ManaSource>,
) -> Option<Tapping> {
    let abilities: Vec<ManaSource> = abilities.collect();
    if abilities.is_empty() {
        return None;
    }
    let (found, spend) = plan_keeping(g, p, cost, spend, reserve)?;
    let mut firsts: Vec<PlannedAct> = Vec::new();
    for (s, types) in found.acts.into_iter().filter(|(s, _)| s.mana.is_none()) {
        if let Some(of) = abilities.iter().find(|a| same_ability(a, &s)) {
            let tap_pool = of.tap_pool.clone();
            firsts.push((ManaSource { tap_pool, ..s }, types));
        }
    }
    for s in abilities {
        for types in each_choice(&s, MAX_FILTERS) {
            let mut s = s.clone();
            s.mana = None;
            s.planned = planned_mana(&s, &types);
            firsts.push((s, types.into_iter().map(|(_, t)| t).collect()));
        }
    }
    let first = firsts.into_iter().take(MAX_FILTERS).find(|first| {
        let mut then = looking_ahead(g);
        let plan = Plan::from(vec![first.clone()]);
        let done = crate::costs_export::untracked(|| {
            activate_plan(&mut then, p, &plan, &spend, reserve, |_, _| false)
        });
        if then.dirty {
            then.recompute();
        }
        done.is_some()
            && then.obj(o).tapped
            && plan_payment(&then, p, cost, &spend, reserve).is_some()
    })?;
    Some(Tapping {
        plan: vec![first].into(),
        upto: 1,
        spend: spend.into_owned(),
        reserve,
    })
}

/// The types the units of `s` could be made as together, by unit: at most `most` ways.
pub(super) fn each_choice(s: &ManaSource, most: usize) -> Vec<Vec<(usize, ManaType)>> {
    let mut out = vec![Vec::new()];
    for (start, len, _) in type_choices(&s.units, &s.one_type) {
        let with = |(way, t): (&Vec<(usize, ManaType)>, &ManaType)| {
            let made = (start..start + len).map(|u| (u, *t));
            way.iter().copied().chain(made).collect()
        };
        let types = &s.units[start];
        let ways = out
            .iter()
            .flat_map(|way| types.iter().map(move |t| (way, t)));
        out = ways.map(with).take(most).collect();
    }
    out
}

/// The mana ability of `ways` as a source once its cost is paid.
fn once_paid(ways: &[ManaSource]) -> Vec<ManaSource> {
    let mut ways = ways.to_vec();
    ways.iter_mut().for_each(|w| w.mana = None);
    ways
}

/// One way to look for a payment with a filter: the ways its mana can turn out that are planned
/// with, and the objects its cost may not take, in order.
struct Try {
    ways: Vec<ManaSource>,
    spared: Vec<ObjectId>,
}

impl Try {
    fn new(ways: Vec<ManaSource>, mut spared: Vec<ObjectId>) -> Try {
        spared.sort_by_key(|o| o.0);
        spared.dedup();
        Try { ways, spared }
    }

    /// Whether `other` looks for the same payments.
    fn same(&self, other: &Try) -> bool {
        let makes = |t: &Try| -> Vec<(Option<ManaType>, usize)> {
            t.ways.iter().map(|w| (w.color, w.units.len())).collect()
        };
        self.spared == other.spared && makes(self) == makes(other)
    }
}

/// A filter that would make less than planned: the ways its mana can turn out once its cost is
/// paid, and the objects taken to pay it that it counts.
struct TooLittle {
    ways: Vec<ManaSource>,
    counted: Vec<ObjectId>,
}

/// A payment planned with the mana ability `f`, which costs mana.
struct WithFilter<'a> {
    g: &'a Game,
    p: PlayerId,
    /// What's being paid.
    reqs: &'a [Req],
    spend: &'a SpendContext,
    reserve: Option<ObjectId>,
    f: &'a ManaSource,
    /// The ways its mana can turn out.
    ways: &'a [ManaSource],
    /// The sources it doesn't conflict with.
    others: Vec<ManaSource>,
    /// It's activated even if `reqs` need none of its mana.
    anyway: bool,
}

impl WithFilter<'_> {
    fn plan(&self, wanted: &dyn Fn(&Plan) -> bool) -> Option<Plan> {
        let (g, p) = (self.g, self.p);
        let with = |ways: &[ManaSource]| {
            let mut sources = once_paid(ways);
            sources.extend(self.others.iter().cloned());
            sources
        };
        // If there's no payment as if its cost were paid, there's none with it.
        let sources = with(self.ways);
        solve_payment(g, p, self.reqs, self.spend, &Means::of(g, p, &sources))?;
        let cost = expand(self.f.mana.as_ref()?, None)?;
        let spend = cost_spend(g, p, self.f);
        // Its cost is paid without taking any object if possible; then with any source.
        let taken: Vec<ObjectId> = self.others.iter().flat_map(|s| s.could_take()).collect();
        let mut tries = vec![Try::new(self.ways.to_vec(), taken)];
        if !tries[0].spared.is_empty() {
            tries.push(Try::new(self.ways.to_vec(), Vec::new()));
        }
        let mut next = 0;
        while next < tries.len().min(MAX_TRIES) {
            let this = &tries[next];
            next += 1;
            let sources = with(&this.ways);
            let first = FirstCost {
                of: self.f,
                reqs: &cost,
                spend: &spend,
                spared: &this.spared,
                anyway: self.anyway,
            };
            let means = Means {
                first: Some(&first),
                ..Means::of(g, p, &sources)
            };
            let Some(plan) = solve_payment(g, p, self.reqs, self.spend, &means) else {
                continue;
            };
            let color = plan.iter().find(|(s, _)| s.mana.is_some());
            let color = color.and_then(|(f, _)| f.color);
            match self.as_it_turns_out(plan) {
                Ok(plan) if wanted(&plan) => return Some(plan),
                Err(Some(less)) => {
                    for t in less.instead_of(this, color) {
                        if !tries.iter().any(|tried| tried.same(&t)) {
                            tries.push(t);
                        }
                    }
                }
                Ok(_) | Err(None) => {}
            }
        }
        None
    }

    /// `plan` if the filter makes what's planned once its cost is paid; otherwise with the rest
    /// planned anew with what there is then. If there's no such plan, what the filter makes
    /// then; or if it's what comes after the filter that doesn't work ([`as_it_works`]), all the
    /// objects taken to pay its cost.
    fn as_it_turns_out(&self, mut plan: Plan) -> Result<Plan, Option<TooLittle>> {
        let at = |plan: &Plan| plan.iter().position(|(s, _)| s.mana.is_some());
        let f = plan[at(&plan).ok_or(None)?].0.clone();
        // What pays its cost, the activations just before it.
        let paying = |plan: &Plan| at(plan).map(|at| at.saturating_sub(f.cost_sources)..at);
        let paid = plan[paying(&plan).ok_or(None)?].to_vec();
        for _ in 0..3 {
            let end = at(&plan).ok_or(None)?;
            let works = !plan[..end].iter().any(|(s, _)| s.changes_what_counts()) || {
                let then = self.looking_ahead(&plan, 0).ok_or(None)?;
                as_planned(&plan, &then.ways)
            };
            if works {
                let plan = as_it_works(self.g, self.p, plan, self.spend, self.reserve);
                return plan.ok_or_else(|| {
                    Some(TooLittle {
                        ways: Vec::new(),
                        counted: paid.iter().flat_map(|(s, _)| s.could_take()).collect(),
                    })
                });
            }
            // Once only what pays its cost has been activated.
            let from = paying(&plan).ok_or(None)?.start;
            let then = self.looking_ahead(&plan, from).ok_or(None)?;
            let Some(next) = self.with_the_rest(&paid, &f, &then) else {
                let taken = paid.iter().flat_map(|(s, _)| s.could_take());
                let taken = taken.filter(|o| !then.now.is_live(*o)).collect();
                return Err(Some(TooLittle {
                    counted: self.those_counted(taken, f.color),
                    ways: then.ways,
                }));
            };
            plan = next;
        }
        Err(None)
    }

    /// How things are once the cost of `plan`'s filter is paid, of the activations before it
    /// only those `from` there on carried out.
    fn looking_ahead(&self, plan: &Plan, from: usize) -> Option<CostPaid> {
        let infos = planned_infos(self.g, plan, self.spend);
        let (g, p) = (self.g, self.p);
        once_cost_paid(g, p, plan, &infos, from, None, self.spend, self.reserve)
    }

    /// The plan with the filter's cost paid by the activations `paid`, as `f` says, and the rest
    /// paid with what there is `then`: the filter's mana, the pool's, and the sources not used
    /// yet.
    fn with_the_rest(&self, paid: &[PlannedAct], f: &ManaSource, then: &CostPaid) -> Option<Plan> {
        // Those that change nothing the filter counts, nor cost life others need, come before
        // it, and the rest after: with what's left then.
        let later = |s: &ManaSource| s.changes_what_counts() || s.tap_count > 0 || s.damage > 0;
        let gone = paid.iter().flat_map(|(s, _)| s.could_take());
        let gone: Vec<ObjectId> = gone.filter(|o| !then.now.is_live(*o)).collect();
        let left = |s: &ManaSource| {
            if paid.iter().any(|(a, _)| a.used_up_with(s)) || later(s) && gone.contains(&s.obj) {
                None
            } else if later(s) {
                s.sparing(&gone)
            } else {
                Some(s.clone())
            }
        };
        let mut sources: Vec<ManaSource> = self.others.iter().filter_map(left).collect();
        sources.extend(once_paid(&then.ways));
        // Mana left of what paid the cost is of the type it was made as here only if its player
        // has no choice of it: it's planned, or all of one type with mana that is.
        let open = |o: ObjectId| {
            paid.iter().any(|(s, _)| {
                let own = s.units.len() - s.triggered.len();
                let (of, known) = if s.obj == o {
                    (0..own, s.planned.made.len())
                } else {
                    (own..s.units.len(), s.planned.triggered.len())
                };
                known < of.len()
                    && of
                        .into_iter()
                        .any(|u| s.maker(u) == o && s.units[u].len() > 1)
            })
        };
        let pool = &then.now.player(self.p).mana_pool.mana;
        let open = (then.apart..pool.len()).filter(|&i| pool[i].source.is_none_or(open));
        let skip_pool: Vec<usize> = then.spent.iter().copied().chain(open).collect();
        let means = Means {
            skip_pool: &skip_pool,
            ..Means::of(&then.now, self.p, &sources)
        };
        let (paid, rest) = begun_and_rest(self.reqs, self.spend, paid, |reqs, spend| {
            solve_payment(&then.now, self.p, reqs, spend, &means)
        })?;
        // The activations of the whole payment, in order.
        let symbol_life = rest.symbol_life;
        let (with_f, rest): (Vec<_>, Vec<_>) = rest
            .acts
            .into_iter()
            .partition(|(s, _)| same_ability(s, self.f));
        let unused = || {
            let f = once_paid(&then.ways).into_iter().next();
            f.filter(|_| self.anyway).map(|f| (f, Vec::new()))
        };
        let (mut now_f, types) = with_f.into_iter().next().or_else(unused)?;
        now_f.mana = f.mana.clone();
        now_f.cost_pool = f.cost_pool.clone();
        now_f.cost_sources = f.cost_sources;
        now_f.cost_mana = f.cost_mana.clone();
        let (later, mut plan): (Vec<_>, Vec<_>) = rest.into_iter().partition(|(s, _)| later(s));
        plan.extend(paid);
        plan.push((now_f, types));
        plan.extend(later);
        let plan = Plan {
            acts: plan,
            symbol_life,
        };
        // The two parts were planned apart: what all their activations take must be distinct
        // objects in that order, and their life there.
        if !sacrifices_fit(&planned_infos(self.g, &plan, self.spend), None) {
            return None;
        }
        let life = payable_life(self.g, self.p);
        let sources = plan.iter().map(|(s, _)| s);
        life_lasts(sources, life, self.spend.life_needed).then_some(plan)
    }

    /// Of the objects `taken` to pay the filter's cost, those whose loss alone leaves it less
    /// mana to make (with `color` chosen); all of them if none's does.
    fn those_counted(&self, taken: Vec<ObjectId>, color: Option<ManaType>) -> Vec<ObjectId> {
        let makes = |g: &Game| -> usize {
            let x = self.f.x.map(|x| x as usize);
            let ways = filters_of(g, self.p, self.spend, self.reserve, x);
            let same = |s: &&ManaSource| same_ability(s, self.f) && s.color == color;
            ways.iter().filter(same).map(|s| s.units.len()).sum()
        };
        let all = makes(self.g);
        let less_without = |o: &ObjectId| makes(&without(self.g, self.p, *o)) < all;
        let counted: Vec<ObjectId> = taken.iter().copied().filter(less_without).collect();
        if counted.is_empty() {
            taken
        } else {
            counted
        }
    }
}

impl TooLittle {
    /// What to try next when the filter would make too little with the payment `tried` found,
    /// `color` chosen: sparing what it counts, all of that or one of it; with only what it
    /// makes then; and with the other ways its mana can turn out.
    fn instead_of(self, tried: &Try, color: Option<ManaType>) -> Vec<Try> {
        let of_color = |ways: &[ManaSource], yes: bool| -> Vec<ManaSource> {
            let of = |s: &&ManaSource| (s.color == color) == yes;
            ways.iter().filter(of).cloned().collect()
        };
        let sparing = |more: &[ObjectId]| {
            let spared = [&tried.spared, more].concat();
            Try::new(of_color(&tried.ways, true), spared)
        };
        let with = |ways: Vec<ManaSource>| Try::new(ways, tried.spared.clone());
        let mut out = vec![
            sparing(&self.counted),
            with(of_color(&self.ways, true)),
            with(of_color(&tried.ways, false)),
        ];
        out.extend(self.counted.iter().map(|o| sparing(&[*o])));
        out.retain(|t| !t.ways.is_empty());
        out
    }
}

/// What's left to pay of `reqs` with `spend` once the planned activations `begun` are done: not
/// what the cards of those that sacrifice their own permanent for one pay
/// ([`ManaSource::delved`]), which are in the graveyard then. (A card that several parts of the
/// cost accept is for the one with the fewest others.) `None` if there's nothing for one of them
/// to pay, or they sacrifice more permanents than the payment may ([`FedToDelve::most`]).
fn once_fed(
    reqs: &[Req],
    spend: &SpendContext,
    begun: &[(ManaSource, Vec<ManaType>)],
) -> Option<(Vec<Req>, SpendContext)> {
    let (mut reqs, mut spend) = (reqs.to_vec(), spend.clone());
    for (s, _) in begun.iter().filter(|(s, _)| s.delved) {
        let card = card_use(s, &spend.fed)?;
        let left = card.parts.iter().filter(|i| reqs.contains(&Req::Card(**i)));
        let paid = match left.min_by_key(|i| spend.fed.accepted_by(**i).len()) {
            Some(part) => Req::Card(*part),
            None if card.delve => {
                spend.fed.generic = spend.fed.generic.checked_sub(1)?;
                Req::Generic
            }
            None => return None,
        };
        reqs.remove(reqs.iter().position(|r| *r == paid)?);
    }
    let sacrificed = begun.iter().filter(|(s, _)| s.sacrifices()).count();
    if let Some(most) = &mut spend.fed.most {
        *most = most.checked_sub(sacrificed)?;
    }
    Some((reqs, spend))
}

/// The activations `begun` of a payment of `reqs` with `spend`, and those `rest` plans for what's
/// left to pay once they're done ([`once_fed`]): with the cards of what they sacrifice as planned,
/// or else with as many of those as can pay for something, since they're in the graveyard anyway.
fn begun_and_rest(
    reqs: &[Req],
    spend: &SpendContext,
    begun: &[(ManaSource, Vec<ManaType>)],
    mut rest: impl FnMut(&[Req], &SpendContext) -> Option<Plan>,
) -> Option<(Vec<PlannedAct>, Plan)> {
    let mut with_all = begun.to_vec();
    let mut more = false;
    for k in 0..with_all.len() {
        // (Not the card of a filter: register `default-cost-helpers`.)
        if !with_all[k].0.delved && with_all[k].0.mana.is_none() {
            with_all[k].0.delved = true;
            let pays = once_fed(reqs, spend, &with_all).is_some();
            with_all[k].0.delved = pays;
            more |= pays;
        }
    }
    let mut each = std::iter::once(begun.to_vec()).chain(more.then_some(with_all));
    each.find_map(|begun| {
        let (reqs, spend) = once_fed(reqs, spend, &begun)?;
        let rest = rest(&reqs, &spend)?;
        Some((begun, rest))
    })
}

/// What each of the planned activations `plan` takes, then what the other parts of the cost
/// being paid take, once the mana abilities are activated. The player chooses the evidence that one
/// collects ([`SacInfo::or_others`]), unless one that costs mana comes later: that may count the
/// cards in the graveyard (Crypt of Agadeem).
pub(super) fn planned_infos(g: &Game, plan: &Plan, spend: &SpendContext) -> Vec<SacInfo> {
    let info = |k: usize| {
        let costs_mana = |(s, _): &(ManaSource, _)| s.mana.is_some();
        let s = &plan[k].0;
        SacInfo {
            or_others: s.collects_evidence() && !plan[k..].iter().any(costs_mana),
            ..s.sac_info()
        }
    };
    let mut infos: Vec<SacInfo> = (0..plan.len()).map(info).collect();
    infos.extend(need_infos(g, spend));
    infos
}

/// How things are once the cost of a planned filter is paid, on a copy of the game.
struct CostPaid {
    now: Game,
    /// The ways the filter's mana can turn out.
    ways: Vec<ManaSource>,
    /// The units of the pool that paid its cost (on the copy, they're still there).
    spent: Vec<usize>,
    /// How many units the pool had before the activations that make mana for that cost.
    apart: usize,
}

/// Sees to it that what's planned on `now`, a copy of `g` on which mana abilities have been
/// activated, counts on nothing that came to be meanwhile: the card of a creature sacrificed for
/// mana, as evidence, or a permanent that Hostage Taker gives back as it's sacrificed. As the
/// payment begins it isn't there, and what's sacrificed is the player's choice then (CR 601.2g).
fn spare_whats_new(g: &Game, now: &mut Game) {
    now.special
        .planned_among
        .get_or_insert_with(|| g.objects.len());
}

/// Looks ahead, on a copy of the game, to when the cost of `plan`'s filter is paid: its
/// activations `from` there on up to the filter are carried out, and the filter's cost is paid
/// with the mana of those planned for it, and that planned for it of what the pool has before
/// them (its first units, `apart` of them if some of those planned for it have already been
/// activated; [`units_for_cost`]).
#[allow(clippy::too_many_arguments)]
fn once_cost_paid(
    g: &Game,
    p: PlayerId,
    plan: &[(ManaSource, Vec<ManaType>)],
    infos: &[SacInfo],
    from: usize,
    apart: Option<usize>,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<CostPaid> {
    let at = plan.iter().position(|(s, _)| s.mana.is_some())?;
    let f = &plan[at].0;
    let paying = at.saturating_sub(f.cost_sources);
    let mut now = looking_ahead(g);
    let pool = |g: &Game| g.player(p).mana_pool.mana.len();
    let mut before = apart.unwrap_or_else(|| pool(&now));
    crate::costs_export::untracked(|| {
        (from..at).try_for_each(|k| {
            if k == paying && apart.is_none() {
                before = pool(&now);
            }
            let rest = Rest::of(&now, &plan[k..], &infos[k..]);
            activate_planned(&mut now, p, &plan[k], rest, before, reserve)
        })
    })?;
    if now.dirty {
        now.recompute();
    }
    if paying == at && apart.is_none() {
        before = pool(&now);
    }
    spare_whats_new(g, &mut now);
    let spent = units_for_cost(&now, p, f, before)?;
    let mut ways = filters_of(&now, p, spend, reserve, f.x.map(|x| x as usize));
    ways.retain(|s| same_ability(s, f) && s.x == f.x);
    Some(CostPaid {
        now,
        ways,
        spent,
        apart: before,
    })
}

/// Whether the filter of `plan` makes all it's planned to make, its mana turning out in one of
/// `ways`.
fn as_planned(plan: &[(ManaSource, Vec<ManaType>)], ways: &[ManaSource]) -> bool {
    let Some((f, _)) = plan.iter().find(|(s, _)| s.mana.is_some()) else {
        return false;
    };
    let count = |s: &ManaSource, u: &Vec<ManaType>| s.units.iter().filter(|v| *v == u).count();
    ways.iter()
        .any(|w| w.color == f.color && f.units.iter().all(|u| count(w, u) >= count(f, u)))
}

/// The units of `p`'s pool that pay the mana cost of the planned mana ability `f` as it's
/// activated: of the first `apart`, those planned for it ([`ManaSource::cost_pool`]), and the
/// mana made for it since ([`ManaSource::cost_mana`]); any of that mana if that doesn't do.
pub(super) fn units_for_cost(
    g: &Game,
    p: PlayerId,
    f: &ManaSource,
    apart: usize,
) -> Option<Vec<usize>> {
    let spend = cost_spend(g, p, f);
    let pool = &g.player(p).mana_pool.mana;
    let can = usable_pool(g, p, &spend);
    let mut made = f.cost_mana.clone();
    let planned = pool.iter().enumerate().map(|(i, m)| {
        if i < apart {
            return can[i] && f.cost_pool.contains(&i);
        }
        let of = |&(o, t): &(ObjectId, ManaType)| can[i] && t == m.ty && m.source == Some(o);
        made.iter()
            .position(of)
            .map(|k| made.swap_remove(k))
            .is_some()
    });
    let planned: Vec<bool> = planned.collect();
    let any = (0..pool.len()).map(|i| can[i] && (i >= apart || f.cost_pool.contains(&i)));
    [planned, any.collect()].iter().find_map(|usable| {
        let paid = find_payment_with(pool, f.mana.as_ref()?, &spend, 0, usable);
        paid.map(|plan| plan.pool_indices)
    })
}

/// Of the objects the first of the planned activations `plan` could take for its cost, but for
/// `keep`, those the plan's filter counts, so that without them it wouldn't make what it's
/// planned to make: the creatures whose devotion Nykthos's planned mana needs, as Ashnod's
/// Altar pays its {2}. (Which it takes is the player's choice, CR 601.2g.)
#[allow(clippy::too_many_arguments)]
pub(super) fn counted_later(
    g: &Game,
    p: PlayerId,
    plan: &[(ManaSource, Vec<ManaType>)],
    infos: &[SacInfo],
    keep: &[ObjectId],
    apart: usize,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Vec<ObjectId> {
    let src = &plan[0].0;
    if src.sac_count != 1 || !plan[1..].iter().any(|(s, _)| s.mana.is_some()) {
        return Vec::new();
    }
    let could = src.sac_pool.iter().copied();
    let could: Vec<ObjectId> = could
        .filter(|o| g.is_live(*o) && !keep.contains(o))
        .collect();
    if could.len() < 2 {
        return Vec::new();
    }
    let (enough, counted): (Vec<_>, Vec<_>) = could.into_iter().partition(|o| {
        let mut infos = infos.to_vec();
        infos[0].pool = vec![*o];
        once_cost_paid(g, p, plan, &infos, 0, Some(apart), spend, reserve)
            .is_some_and(|then| as_planned(plan, &then.ways))
    });
    if enough.is_empty() {
        Vec::new()
    } else {
        counted
    }
}

/// How many ways to begin a payment with several filters are tried, each on a copy of the game.
const MAX_BEGUN: usize = 12;

/// The most activations of filters planned for one payment; and how many of one of them that can
/// be activated again are, or as many as the mana it takes if that's more.
const MAX_SEVERAL: usize = 8;
const AGAIN: usize = 3;

/// How many assignments of mana are looked for in one payment, and for one order of its filters
/// ([`Outline::settle`]).
const MAX_ASSIGNMENTS: usize = 600;
const MAX_FOR_ORDER: usize = 60;

/// The payment of `reqs`, which `sources` can't pay alone, with mana abilities that cost mana:
/// one of them if that does, otherwise several.
pub(super) fn plan_with_filters(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources_for: &dyn Fn(usize) -> Vec<ManaSource>,
) -> Option<Plan> {
    plan_with_filter(g, p, reqs, spend, reserve, sources_for).or_else(|| {
        let mut tries = MAX_BEGUN;
        let plan = plan_with_several(g, p, reqs, spend, reserve, sources_for, &mut tries)?;
        as_it_works(g, p, plan, spend, reserve)
    })
}

/// How many activations of mana abilities that cost mana `p` might make for one payment, by what
/// they control: no fewer than they could.
pub(super) fn could_activate(g: &Game, p: PlayerId) -> usize {
    let could = |o: &GameObject| -> usize {
        let of = o.chars.abilities.iter().map(|a| match &a.kind {
            AbilityKind::Activated(act)
                if act.is_mana_ability && act.cost.mana.as_ref().is_some_and(|m| !m.is_zero()) =>
            {
                if act.cost.has_tap() {
                    usize::from(!o.tapped)
                } else {
                    AGAIN
                }
            }
            _ => 0,
        });
        of.sum()
    };
    let theirs = g.permanents().chain(cards_with_mana_abilities(g, p));
    let theirs = theirs.filter(|o| o.controller == p);
    theirs.map(could).sum()
}

/// The payment of `reqs` with several activations of mana abilities that cost mana: "{1}, {T}:
/// Add {U}{R}." and "{1}, {T}: Add {B}{G}." (Izzet and Golgari Signet) for {U}{R}{B}{G} with two
/// lands, or one whose mana pays for another (Cascade Bluffs for Mystic Gate, for {W} with a
/// Mountain). Orders to activate them in for which there's enough mana of the right types are
/// looked for ([`Outline`]). The first of them is then activated on a copy of the game, with
/// what makes the mana for its cost, and the rest is planned with what there is then, its mana
/// included: at most `tries` times in all. No mana whose ability takes another object
/// (sacrifices, exiles, discards or taps it) is planned if that does; otherwise only for the
/// cost being paid, not for theirs (which object is taken could matter to the rest); and only
/// then for any (Phyrexian Tower sacrificing a creature for {B}{B}, for two Signets).
fn plan_with_several(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources_for: &dyn Fn(usize) -> Vec<ManaSource>,
    tries: &mut usize,
) -> Option<Plan> {
    // Cheap test first, as for one of them.
    if could_activate(g, p) < 2 {
        return None;
    }
    let symbols = units_needed(reqs);
    let again = |needed: usize| {
        let mut filters = filters_of(g, p, spend, reserve, Some(needed));
        filters.retain(|f| g.special.payment_limits.may_stay(f));
        filters_again(filters, symbols.clamp(AGAIN, MAX_SEVERAL))
    };
    let mut filters = again(symbols);
    // (Theirs and the others' mana may pay for their costs too.)
    let needed = symbols + more_for_costs(&filters);
    if needed > symbols && filters.iter().any(|f| f.x.is_some()) {
        filters = again(needed);
    }
    let sources = &sources_for(needed)[..];
    // If there's no payment as if their costs were paid, there's none with them.
    let mut all = sources.to_vec();
    all.extend(once_paid(&filters));
    let as_if_free = |reqs: &[Req]| solve_payment(g, p, reqs, spend, &Means::of(g, p, &all));
    let ways = two_hybrid_ways(reqs).into_iter();
    let ways: Vec<(Vec<Req>, Plan)> = ways
        .filter_map(|way| as_if_free(&way).map(|plan| (way, plan)))
        .collect();
    let as_if_free = &ways.first()?.1;
    // Those that such a payment needs are tried first.
    let needed = |f: &ManaSource| as_if_free.iter().any(|(s, _)| same_ability(s, f));
    filters.sort_by_key(|f| !needed(f));
    let mut tried: Vec<Vec<(ObjectId, u64, Vec<ObjectId>, Vec<ManaType>, bool)>> = Vec::new();
    let mut alone = sources.to_vec();
    alone.retain(|s| !s.takes_others());
    let passes: &[(&[ManaSource], bool)] = if alone.len() == sources.len() {
        &[(sources, false)]
    } else {
        &[(&alone, false), (sources, false), (sources, true)]
    };
    for &(sources, taking) in passes {
        let mut left = MAX_ASSIGNMENTS;
        for (way, _) in &ways {
            let mut outline = Outline::new(g, p, way, spend, sources, &filters, taking);
            outline.left = left;
            let mut begin = |outline: &Outline, order: &[usize], paid: &[Paid]| {
                let (plan, first) = outline.plan(order, paid);
                let act = |(s, types): &(ManaSource, Vec<ManaType>)| {
                    let pool = s.sac_pool.clone();
                    (s.obj, s.ability.uid, pool, types.clone(), s.delved)
                };
                let acts: Vec<_> = plan.iter().map(act).collect();
                if tried.contains(&acts) {
                    return None;
                }
                tried.push(acts);
                if *tries == 0 {
                    return Some(None);
                }
                *tries -= 1;
                let plan = after_first(g, p, reqs, spend, reserve, &plan, first, tries)?;
                // The two parts were planned apart: what all their activations take must be
                // distinct objects in that order, and their life there.
                if !sacrifices_fit(&planned_infos(g, &plan, spend), None) {
                    return None;
                }
                let sources = plan.iter().map(|(s, _)| s);
                life_lasts(sources, payable_life(g, p), spend.life_needed).then_some(Some(plan))
            };
            loop {
                if let Some(plan) = outline.orders(&mut begin) {
                    return plan;
                }
                if !outline.with_less_for_life() {
                    break;
                }
            }
            left = outline.left;
        }
    }
    None
}

/// The mana abilities `filters` that cost mana, each once per activation planned for one payment:
/// `most` of one that can be activated again. (One that adds X mana in any combination of colors
/// isn't: rather once with a greater X.)
fn filters_again(filters: Vec<ManaSource>, most: usize) -> Vec<ManaSource> {
    let times = |f: &ManaSource| {
        let mut ways = filters.iter().filter(|s| same_ability(s, f));
        let once =
            f.taps() || f.sacrifices() || f.x.is_some() && ways.all(|s| s.one_type.is_empty());
        match f.mana.as_ref().and_then(|m| expand(m, None)) {
            Some(cost) if !cost.is_empty() => [most, 1][usize::from(once)],
            _ => 0,
        }
    };
    let again = |f: &ManaSource| {
        let f = f.clone();
        let each = 0..times(&f) as u32;
        each.map(move |repeat| ManaSource {
            repeat,
            ..f.clone()
        })
    };
    filters.iter().flat_map(again).collect()
}

/// How much more mana than the cost being paid takes may be needed with `filters`, at most: what
/// they cost, less one mana that each of them adds and that's needed.
fn more_for_costs(filters: &[ManaSource]) -> usize {
    let more = |(i, f): (usize, &ManaSource)| {
        // (Once for each activation, whatever its mana.)
        let same = |s: &ManaSource| same_ability(s, f) && s.repeat == f.repeat;
        // ("{X}, {T}, Sacrifice this artifact: Add X mana" takes no more than it adds.)
        let adds_x = matches!(&f.ability.kind, AbilityKind::Activated(a)
            if a.cost.mana.as_ref().is_some_and(|m| m.has_x()));
        if adds_x || filters[..i].iter().any(same) {
            return 0;
        }
        let cost = f.mana.as_ref().and_then(|m| expand(m, None));
        cost.map_or(0, |c| units_needed(&c) - 1)
    };
    let mut each: Vec<usize> = filters.iter().enumerate().map(more).collect();
    each.sort_unstable_by_key(|n| Reverse(*n));
    each.iter().take(MAX_SEVERAL).sum()
}

/// `reqs` with each {2/C} as {C} or as {2} (CR 107.4e), in each way that can be done, with the
/// least mana first: an [`Outline`] needs to know how many units of mana pay for a symbol.
fn two_hybrid_ways(reqs: &[Req]) -> Vec<Vec<Req>> {
    let is_two = |r: &&Req| matches!(r, Req::TwoHybrid(_));
    let mut ways: Vec<Vec<Req>> = vec![reqs.iter().filter(|r| !is_two(r)).copied().collect()];
    for c in Color::ALL {
        let n = reqs.iter().filter(|r| **r == Req::TwoHybrid(c)).count();
        // (In the order `expand` gives: colored first, generic last.)
        let with = |way: &Vec<Req>, two: usize| {
            let colored = std::iter::repeat_n(Req::Colored(c), n - two);
            let generic = std::iter::repeat_n(Req::Generic, 2 * two);
            let way = colored.chain(way.iter().copied()).chain(generic);
            way.collect::<Vec<Req>>()
        };
        ways = (0..=n)
            .flat_map(|two| ways.iter().map(move |way| (way, two)))
            .map(|(way, two)| with(way, two))
            .collect();
    }
    ways.sort_by_key(Vec::len);
    ways
}

/// Which mana could pay for several filters and for the cost being paid, by its types and by the
/// objects their activations take: what that changes is seen as they're activated on a copy of
/// the game ([`plan_with_several`]).
struct Outline {
    /// The sources, then the filters as if their costs were paid.
    all: Vec<ManaSource>,
    /// How many of them are no filters.
    plain: usize,
    /// The first of the units of each of `all`.
    starts: Vec<usize>,
    /// The cost of each filter, then the one being paid.
    parts: Vec<Part>,
    /// The symbols of the cost being paid, and those of them that life pays.
    cost: Vec<Req>,
    by_life: ByLife,
    /// The mana costs of the filters.
    costs: Vec<Option<ManaCost>>,
    /// The counters each filter's cost removes from its permanent: which of `counters`, the
    /// numbers there are of a kind on a permanent, and how many.
    removed: Vec<Option<(usize, u32)>>,
    counters: Vec<u32>,
    /// For each filter, the first of those it's interchangeable with.
    alike: Vec<usize>,
    /// Whether mana whose ability takes other objects pays for the filters too.
    taking: bool,
    /// What the other parts of the cost being paid take.
    needs: Vec<SacInfo>,
    /// Whether anything takes objects, energy or life.
    takes: bool,
    /// The life there is, with all that `all` gain.
    life: u32,
    /// The energy there is but for what the rest of that cost takes.
    energy: u32,
    /// The most permanents that may be sacrificed for their own mana ([`FedToDelve::most`]).
    most: Option<usize>,
    /// The most mana there could be without the filters.
    without_filters: usize,
    /// How much more the cost being paid takes ([`Outline::missing`]).
    missing: isize,
    /// How many more assignments may be looked for.
    left: usize,
}

/// For each symbol to pay, the units of mana that could pay it and the types they pay it as.
type Slots = Vec<Vec<(usize, u8)>>;

/// A mana cost to pay: its symbols, as the types of mana that pay them (of those life could pay,
/// only as many as it doesn't, each as any of those types), with the cards other parts of the cost
/// being paid take ([`Req::Card`]), and the units of mana as that payment sees them (CR 106.6),
/// with the cards fed for it ([`CardUse`]).
struct Part {
    symbols: Vec<(Req, u8)>,
    units: Rc<Vec<Unit>>,
    /// How many of its generic mana symbols, the first ones, a card exiled for delve may pay.
    delve: usize,
}

/// The symbols of a cost that life pays for instead of mana (CR 107.4f).
#[derive(Default)]
struct ByLife {
    /// The life each takes.
    each: Vec<u32>,
    /// The colors of the symbols it may pay besides Phyrexian ones, with the life each takes.
    colors: Vec<(Color, u32)>,
    /// The life the other parts of the cost take, and whether the player pays something else
    /// instead of any ([`crate::kw::replaces_paying_life`]).
    others: u32,
    replaced: bool,
}

impl ByLife {
    /// The life that must be there for all of it (as `Planner::paid_after`).
    fn needed(&self) -> u32 {
        let symbols = self.each.iter().sum();
        match self.replaced {
            true => self.others.max(symbols),
            false => self.others.saturating_add(symbols),
        }
    }
}

/// Any type of mana.
const ANY: u8 = u8::MAX;

/// A unit of mana (by index) and the type it's made as.
type Paid = (usize, ManaType);

impl Part {
    fn new(reqs: &[Req], units: Rc<Vec<Unit>>, life: &ByLife, delve: usize) -> Self {
        let color = |c: Color| type_bit(ManaType::from_color(c));
        let mask = |r: &Req| match *r {
            Req::Phyrexian(a) => color(a),
            Req::PhyrexianHybrid(a, b) => color(a) | color(b),
            r => r.type_mask(&[]).unwrap_or(ANY),
        };
        let or_life = |r: &&Req| !r.needs_one_unit(&life.colors);
        let any_of_those = reqs.iter().filter(or_life).fold(0, |m, r| m | mask(r));
        let mut by_life = life.each.len();
        let none = by_life == 0;
        let symbol = |r: &Req| {
            if none || !or_life(&r) {
                return Some((*r, mask(r)));
            }
            let left = by_life.checked_sub(1);
            by_life = left.unwrap_or(0);
            left.is_none().then_some((*r, any_of_those))
        };
        Part {
            symbols: reqs.iter().filter_map(symbol).collect(),
            units,
            delve,
        }
    }

    /// The types unit `u` pays symbol `i` as.
    fn pays(&self, i: usize, u: usize) -> u8 {
        let (req, mask) = self.symbols[i];
        let unit = &self.units[u];
        let ok = unit.restriction_ok
            && match (req, &unit.card) {
                (Req::Card(part), Some(card)) => card.parts.contains(&part),
                (Req::Generic, Some(card)) => {
                    let before = self.symbols[..i].iter();
                    let before = before.filter(|(r, _)| *r == Req::Generic).count();
                    card.delve && before < self.delve
                }
                (_, Some(_)) | (Req::Card(_), None) => false,
                (Req::Generic, None) => unit.generic_ok,
                (Req::Snow, None) => unit.generic_ok && unit.snow,
                _ => true,
            };
        let types = unit.types.iter().fold(0, |m, t| m | type_bit(*t));
        match ok {
            true if mask == ANY => ANY,
            true => mask & types,
            false => 0,
        }
    }
}

impl Outline {
    fn new(
        g: &Game,
        p: PlayerId,
        reqs: &[Req],
        spend: &SpendContext,
        sources: &[ManaSource],
        filters: &[ManaSource],
        taking: bool,
    ) -> Self {
        let mut all = sources.to_vec();
        all.extend(once_paid(filters));
        let fed = &spend.fed;
        // (Not the card of a filter: register `default-cost-helpers`.)
        let units_for = |spend: &SpendContext| {
            let mut units = units_for(g, p, spend, &all, &[], fed);
            let of_filter = |u: &Unit| u.card.is_some() && u.source >= Some(sources.len());
            let cards = units.iter_mut().filter(|u| of_filter(u));
            cards.for_each(|u| u.restriction_ok = false);
            Rc::new(units)
        };
        let mut parts: Vec<Part> = Vec::new();
        for (i, f) in filters.iter().enumerate() {
            let cost = f.mana.as_ref().and_then(|m| expand(m, None));
            // (The same mana may pay for each activation of an ability.)
            let units = match (0..i).find(|&j| same_ability(&filters[j], f)) {
                Some(j) => parts[j].units.clone(),
                None => units_for(&cost_spend(g, p, f)),
            };
            // (No life is planned for it.)
            let cost = cost.unwrap_or_default();
            parts.push(Part::new(&cost, units, &ByLife::default(), 0));
        }
        let units = units_for(spend);
        let first = |s: usize| units.iter().position(|u| u.source == Some(s));
        let starts = (0..all.len()).map(|s| first(s).unwrap_or(0)).collect();
        let needs = need_infos(g, spend);
        let mut plain = units.to_vec();
        plain.retain(|u| u.source.is_none_or(|s| s < sources.len()));
        plain.iter_mut().for_each(|u| u.restriction_ok = true);
        let life = payable_life(g, p);
        let energy = energy_for_mana(g, p, spend);
        let objects = Objects::default();
        let planner = Planner::new(&[], &plain, sources, &objects, life, needs.clone());
        let without_filters = planner.capacity(&|_| true);
        let with_gains = all.iter().fold(life, |n, s| n.saturating_add(s.gains));
        // As many symbols as it could be enough for.
        let mut each: Vec<u32> = reqs
            .iter()
            .filter_map(|r| r.life(&spend.pay_life_for))
            .collect();
        each.sort_unstable();
        let mut by_life = ByLife {
            each,
            colors: spend.pay_life_for.clone(),
            others: spend.life_needed,
            replaced: crate::kw::replaces_paying_life(g, p, 2 * reqs.len() as u32),
        };
        while !by_life.each.is_empty() && by_life.needed() > with_gains {
            by_life.each.pop();
        }
        parts.push(Part::new(reqs, units, &by_life, fed.generic));
        let mut there: Vec<((ObjectId, &CounterKind), u32)> = Vec::new();
        let mut removed = Vec::new();
        for f in filters {
            removed.push(f.removes_counters(g, p).map(|(kind, n)| {
                let of = (f.obj, kind);
                let at = there.iter().position(|(x, _)| *x == of);
                let at = at.unwrap_or_else(|| {
                    let have = crate::counter_rules::removable_from(g, f.obj, Some(kind));
                    there.push((of, have));
                    there.len() - 1
                });
                (at, n)
            }));
        }
        // Two are interchangeable that make and cost the same mana, if nothing else sets them apart
        // here: the same costs could take the one and the other (the evidence Cryptex collects may
        // take one Jack-o'-Lantern of two).
        let taken_by = |f: &ManaSource| -> Vec<bool> {
            let pools = all.iter().flat_map(|s| [&s.sac_pool, &s.tap_pool]);
            let pools = pools.chain(needs.iter().flat_map(|n| [&n.pool, &n.tap_pool]));
            pools.map(|pool| pool.contains(&f.obj)).collect()
        };
        let taken: Vec<Vec<bool>> = filters.iter().map(taken_by).collect();
        let same = |i: usize, j: usize| {
            let (a, b) = (&filters[i], &filters[j]);
            a.mana == b.mana
                && removed[i] == removed[j]
                && a.units == b.units
                && a.one_type == b.one_type
                && taken[i] == taken[j]
                && same_words(&a.ability, &b.ability)
        };
        let first_alike = |i: usize| (0..i).find(|&j| same(i, j)).unwrap_or(i);
        let alike = (0..filters.len()).map(first_alike).collect();
        let mut outline = Outline {
            plain: sources.len(),
            costs: filters.iter().map(|f| f.mana.clone()).collect(),
            alike,
            removed,
            counters: there.into_iter().map(|(_, n)| n).collect(),
            taking,
            takes: !needs.is_empty()
                || fed.most.is_some()
                || all
                    .iter()
                    .any(|s| s.takes_others() || s.takes_from_player()),
            life: with_gains,
            cost: reqs.to_vec(),
            by_life,
            energy,
            most: fed.most,
            needs,
            without_filters,
            missing: 0,
            all,
            starts,
            parts,
            left: MAX_ASSIGNMENTS,
        };
        outline.missing = outline.missing();
        outline
    }

    /// How much more mana the cost being paid takes than there could be without the filters, if
    /// that leaves the life the cost takes.
    fn missing(&self) -> isize {
        let cost = &self.parts[self.parts.len() - 1];
        let kept = self.by_life.needed();
        let mut there = self.without_filters;
        if kept > 0 {
            // (With the cards that pay for generic mana.)
            let mut of: Vec<usize> = vec![0; self.all.len()];
            let mut pool = 0;
            for u in cost.units.iter() {
                *u.source.map_or(&mut pool, |s| &mut of[s]) += 1;
            }
            let life = self.life.saturating_sub(kept);
            there = there.min(pool + most_within(&self.all[..self.plain], &of, life));
        }
        cost.symbols.len() as isize - there as isize
    }

    /// With mana for one more of the symbols that life pays for so far, if there's one: life that
    /// the mana takes may not be there for it.
    fn with_less_for_life(&mut self) -> bool {
        if self.by_life.each.pop().is_none() {
            return false;
        }
        if let Some(last) = self.parts.pop() {
            let part = Part::new(&self.cost, last.units, &self.by_life, last.delve);
            self.parts.push(part);
        }
        self.missing = self.missing();
        true
    }

    /// Each order of at least two filters for which there's mana, fewer first, and which mana
    /// pays for them and then for the rest, until `f` returns something for one.
    fn orders<T>(&mut self, mut f: impl FnMut(&Self, &[usize], &[Paid]) -> Option<T>) -> Option<T> {
        let mut gains: Vec<isize> = (0..self.costs.len()).map(|i| self.gain(i)).collect();
        gains.sort_unstable_by_key(|x| -x);
        let most = MAX_SEVERAL.min(gains.len());
        (2..=most).find_map(|n| self.sets(&mut Vec::new(), &gains[..n], &mut f))
    }

    /// How much more mana filter `i` makes than it costs.
    fn gain(&self, i: usize) -> isize {
        self.all[self.plain + i].units.len() as isize - self.parts[i].symbols.len() as isize
    }

    /// [`Outline::orders`] of as many filters as there are `gains` (the most that many can make
    /// more than they cost), `set` and others after them.
    fn sets<T>(
        &mut self,
        set: &mut Vec<usize>,
        gains: &[isize],
        f: &mut impl FnMut(&Self, &[usize], &[Paid]) -> Option<T>,
    ) -> Option<T> {
        let others = gains.len() - set.len();
        let gain = set.iter().map(|&i| self.gain(i)).sum::<isize>();
        if gain + gains[..others].iter().sum::<isize>() < self.missing || self.left == 0 {
            return None;
        }
        if others == 0 {
            // (In no order yet: each could pay for the others.)
            self.assign(set, false, true)?;
            return self.permutations(&mut Vec::new(), set, f);
        }
        let from = set.last().map_or(0, |i| i + 1);
        (from..self.costs.len()).find_map(|next| {
            // One of two alike is used first.
            let twin = (0..next).rev().find(|&i| self.alike(i, next));
            let conflicts = |&i: &usize| self.conflict(i, next);
            if twin.is_some_and(|i| !set.contains(&i)) || set.iter().any(conflicts) {
                return None;
            }
            set.push(next);
            let out = match self.counters_last(set) {
                true => self.sets(set, gains, f),
                false => None,
            };
            set.pop();
            out
        })
    }

    /// Whether filters `i` and `j` can't both be activated. (One ability can be with two values of
    /// X, if it can be activated again: [`Outline::counters_last`].)
    fn conflict(&self, i: usize, j: usize) -> bool {
        let filter = |i: usize| &self.all[self.plain + i];
        let (a, b) = (filter(i), filter(j));
        let again = || {
            self.all[self.plain..]
                .iter()
                .any(|s| same_ability(s, a) && s.repeat > 0)
        };
        a.conflicts_with(b) && !(same_ability(a, b) && again())
    }

    /// Whether there are enough counters for the costs of all the filters `set`.
    fn counters_last(&self, set: &[usize]) -> bool {
        let removed = |of: usize| {
            let each = set.iter().filter_map(|&i| self.removed[i]);
            each.filter(|(at, _)| *at == of)
                .map(|(_, n)| n)
                .sum::<u32>()
        };
        (0..self.counters.len()).all(|at| removed(at) <= self.counters[at])
    }

    /// [`Outline::orders`] that begin with `order` and go on with the rest of `set`.
    fn permutations<T>(
        &mut self,
        order: &mut Vec<usize>,
        set: &[usize],
        f: &mut impl FnMut(&Self, &[usize], &[Paid]) -> Option<T>,
    ) -> Option<T> {
        if order.len() == set.len() {
            let paid = self.assign(order, true, true)?;
            return f(self, order, &paid);
        }
        for (k, &next) in set.iter().enumerate() {
            let twin = |i: &usize| self.alike(*i, next) && !order.contains(i);
            if order.contains(&next) || set[..k].iter().any(twin) {
                continue;
            }
            order.push(next);
            if self.assign(order, true, false).is_some() {
                if let Some(out) = self.permutations(order, set, f) {
                    return Some(out);
                }
            }
            order.pop();
        }
        None
    }

    /// Whether filters `i` and `j` are interchangeable.
    fn alike(&self, i: usize, j: usize) -> bool {
        self.alike[i] == self.alike[j]
    }

    /// Mana that pays the costs of the filters `order`, each with mana of the pool, of what
    /// isn't a filter, and of those before it (if they're `ordered`; otherwise of any other of
    /// them), and then, if `whole`, the cost being paid.
    fn assign(&mut self, order: &[usize], ordered: bool, whole: bool) -> Option<Vec<Paid>> {
        let last = self.parts.len() - 1;
        let mut of: Vec<usize> = order.to_vec();
        if whole {
            of.push(last);
        }
        let mut slots: Slots = Vec::new();
        for (at, &part) in of.iter().enumerate() {
            let part_of = &self.parts[part];
            let may = |u: &usize| match part_of.units[*u].source {
                None => true,
                Some(s) if s < self.plain => {
                    let src = &self.all[s];
                    let blocks = |f: &usize| self.all[self.plain + f].conflicts_with(src);
                    (self.taking || part == last || !src.takes_others())
                        && !order.iter().any(blocks)
                }
                Some(s) => {
                    let place = order.iter().position(|f| self.plain + f == s);
                    place.is_some_and(|i| i < at || !ordered && i != at)
                }
            };
            let mut units: Vec<usize> = (0..part_of.units.len()).filter(may).collect();
            // (Rather mana than a card.)
            units.sort_by_key(|&u| part_of.units[u].card.is_some());
            for i in 0..part_of.symbols.len() {
                let each = units.iter().map(|&u| (u, part_of.pays(i, u)));
                slots.push(each.filter(|(_, types)| *types != 0).collect());
            }
        }
        let steps = if ordered { order } else { &[] };
        let paid = self.settle(slots.clone(), steps)?;
        // (Otherwise all that matters is that there is some.)
        if ordered && whole {
            return Some(self.for_less_life(slots, paid, order));
        }
        Some(paid)
    }

    /// `paid`, the mana for `slots` ([`Outline::settle`]), or rather such mana that takes less
    /// life, which the rest may need: of no source that takes as much as one of those does, and
    /// then without each that the others do without.
    fn for_less_life(
        &mut self,
        mut slots: Slots,
        mut paid: Vec<Paid>,
        order: &[usize],
    ) -> Vec<Paid> {
        let units = self.parts[self.parts.len() - 1].units.clone();
        let takes = |s: usize| self.all[s].life + self.all[s].damage;
        let of = |u: &Unit| u.source.map_or(0, takes);
        let life: Vec<u32> = units.iter().map(of).collect();
        let most = paid.iter().map(|(u, _)| life[*u]).max().unwrap_or(0);
        let mut less: Vec<u32> = slots.iter().flatten().map(|(u, _)| life[*u]).collect();
        less.retain(|n| *n < most);
        less.sort_unstable();
        less.dedup();
        let better = less.into_iter().find_map(|n| {
            let less = self.only(&slots, |_, u| life[u] <= n);
            let paid = self.settle(less.clone(), order)?;
            Some((less, paid))
        });
        (slots, paid) = better.unwrap_or((slots, paid));
        // (Those that take most first.)
        let taking = |paid: &[Paid]| {
            let of = paid.iter().filter(|(u, _)| life[*u] > 0);
            let mut of: Vec<(Reverse<u32>, Option<usize>)> = of
                .map(|(u, _)| (Reverse(life[*u]), units[*u].source))
                .collect();
            of.sort_unstable();
            of.dedup();
            of
        };
        let total = |paid: &[Paid]| taking(paid).iter().map(|(n, _)| n.0).sum::<u32>();
        for (_, source) in taking(&paid) {
            let without = self.only(&slots, |_, u| units[u].source != source);
            match self.settle(without.clone(), order) {
                Some(other) if total(&other) < total(&paid) => (slots, paid) = (without, other),
                _ => {}
            }
        }
        paid
    }

    /// A unit of mana for each of `slots`, the units that could pay it and the types they pay it
    /// as: none twice, no two of sources that conflict, each run of units of one type as one type
    /// ([`ManaSource::one_type`]), and with the filters activated in this `order` (if any), enough
    /// objects, energy and life for what all of them take. Each assignment that fails says which
    /// slots to try instead ([`Outline::settled`]): the first of them first, others the later the
    /// more often they aren't the first.
    fn settle(&mut self, slots: Slots, order: &[usize]) -> Option<Vec<Paid>> {
        let mut seen: HashSet<Slots> = HashSet::new();
        let mut next = BTreeMap::from([((0, Reverse(0)), slots)]);
        let mut count = 0;
        while let Some(((off, _), slots)) = next.pop_first() {
            if !seen.insert(slots.clone()) {
                continue;
            }
            self.left = self.left.checked_sub(1)?;
            let instead = match self.settled(&slots, order) {
                Ok(paid) => return Some(paid),
                Err(_) if seen.len() == MAX_FOR_ORDER => return None,
                Err(instead) => instead,
            };
            for (i, slots) in instead.into_iter().enumerate() {
                count += 1;
                next.insert((off + i, Reverse(count)), slots);
            }
        }
        None
    }

    /// The assignment [`Outline::settle`] looks for if any units that could pay for the slots do;
    /// otherwise the slots with less in them that don't lead to what's wrong with it.
    fn settled(&self, slots: &Slots, order: &[usize]) -> Result<Vec<Paid>, Vec<Slots>> {
        let units = &self.parts[self.parts.len() - 1].units;
        let by = matched(slots, units.len()).ok_or_else(Vec::new)?;
        let types = |i: usize| {
            let of = slots[i].iter().find(|(u, _)| *u == by[i]);
            of.map_or(0, |(_, types)| *types)
        };
        let source = |i: usize| units[by[i]].source;
        // Two sources that can't both be activated: without one of them.
        for i in 0..by.len() {
            for j in 0..i {
                let (Some(a), Some(b)) = (source(i), source(j)) else {
                    continue;
                };
                // (The filters don't: [`Outline::conflict`].)
                let filters = a.min(b) >= self.plain;
                if a != b && !filters && self.all[a].conflicts_with(&self.all[b]) {
                    let without = |s| self.only(slots, |_, u| units[u].source != Some(s));
                    return Err(vec![without(a), without(b)]);
                }
            }
        }
        // A run that would be of two types: as each type it could be.
        let run = |i: usize| units[by[i]].run.map(|r| r.id);
        let as_one = |i: usize| match run(i) {
            Some(r) => {
                let of = (0..by.len()).filter(|&j| run(j) == Some(r));
                of.fold(ANY, |m, j| m & types(j))
            }
            None => types(i),
        };
        if let Some(i) = (0..by.len()).find(|&i| as_one(i) == 0) {
            let r = run(i);
            let could = units[by[i]].types.iter().map(|t| type_bit(*t));
            let each = could.map(|t| {
                let one = |&(u, types): &(usize, u8)| {
                    let of_it = units[u].run.map(|x| x.id) == r;
                    (u, if of_it { types & t } else { types })
                };
                let one = |slot: &Vec<(usize, u8)>| {
                    slot.iter().map(one).filter(|(_, m)| *m != 0).collect()
                };
                slots.iter().map(one).collect()
            });
            return Err(each.collect());
        }
        // Too few objects for what all of them take.
        if self.takes && !order.is_empty() {
            let used = self.in_order(order, &by);
            let infos = used.iter().map(|&s| self.all[s].sac_info());
            let infos: Vec<SacInfo> = infos.chain(self.needs.iter().cloned()).collect();
            if !sacrifices_fit(&infos, None) {
                return Err(self.taking_less(slots, order, &by, &used));
            }
            // Too little energy or life, or too many sacrificed: without one of those that take
            // some. (What others gain counts from the beginning: they may pay for what isn't looked
            // at yet, or be activated for the life alone, `Planner::enough_life`.)
            let sources = || used.iter().map(|&s| &self.all[s]);
            let too_much_energy = sources().map(|s| s.energy).sum::<u32>() > self.energy;
            let sacrificed = sources().filter(|s| s.sacrifices()).count();
            let too_many = self.most.is_some_and(|most| sacrificed > most);
            let gained: u32 = sources().map(|s| s.gains).sum();
            let life = self.life.saturating_sub(gained);
            let kept = self.by_life.needed();
            if too_much_energy || too_many || !life_lasts(sources(), life, kept) {
                let one = |s: &ManaSource| match (too_much_energy, too_many) {
                    (true, _) => s.energy > 0,
                    (_, true) => s.sacrifices(),
                    _ => s.life + s.damage > 0,
                };
                let some = used
                    .iter()
                    .filter(|&&s| s < self.plain && one(&self.all[s]));
                let without = |s| self.only(slots, |_, u| units[u].source != Some(s));
                return Err(some.map(|&s| without(s)).collect());
            }
        }
        let paid = (0..by.len()).map(|i| {
            let (unit, types) = (&units[by[i]], as_one(i));
            let t = unit.types.iter().find(|t| types & type_bit(**t) != 0);
            (by[i], unit.made_as(t.copied().unwrap_or(ManaType::C)))
        });
        Ok(paid.collect())
    }

    /// Those of `slots`' units that `keep` (the slot, the unit) says.
    fn only(&self, slots: &[Vec<(usize, u8)>], keep: impl Fn(usize, usize) -> bool) -> Slots {
        let of = |(i, slot): (usize, &Vec<(usize, u8)>)| {
            let kept = slot.iter().filter(|(u, _)| keep(i, *u));
            kept.copied().collect()
        };
        slots.iter().enumerate().map(of).collect()
    }

    /// The slots of each cost: of the filters `order`, then of the one being paid.
    fn costs_of(&self, order: &[usize]) -> Vec<std::ops::Range<usize>> {
        let mut at = 0;
        let parts = order.iter().copied().chain([self.parts.len() - 1]);
        let slots = parts.map(|part| {
            let from = at;
            at += self.parts[part].symbols.len();
            from..at
        });
        slots.collect()
    }

    /// `slots` with more objects left for what's `used` to take, each way to: without the mana of
    /// one that could be taken, with an activation less of an ability that takes some, or with
    /// none of its mana for one of the costs it pays (`by`: the unit for each slot).
    fn taking_less(
        &self,
        slots: &[Vec<(usize, u8)>],
        order: &[usize],
        by: &[usize],
        used: &[usize],
    ) -> Vec<Slots> {
        let units = &self.parts[self.parts.len() - 1].units;
        // (An activation planned with one object stands for itself.)
        let same = |a: usize, b: usize| {
            let (x, y) = (&self.all[a], &self.all[b]);
            a == b || !x.exact && b < self.plain && same_ability(x, y)
        };
        let mut out = Vec::new();
        let infos = used.iter().map(|&s| self.all[s].sac_info());
        let infos: Vec<SacInfo> = infos.chain(self.needs.iter().cloned()).collect();
        for &a in used.iter().filter(|&&a| a < self.plain) {
            // (One that only taps itself does that before it's taken for good.)
            let src = &self.all[a];
            let another = infos.iter().any(|i| {
                i.tap_pool.contains(&src.obj) && (src.taps() || src.sacrifices())
                    || i.pool.contains(&src.obj) && src.sacrifices()
            });
            if another {
                out.push(self.only(slots, |_, u| units[u].source != Some(a)));
            }
        }
        for (k, &a) in used.iter().enumerate() {
            let one_before = used[..k].iter().any(|&b| same(a, b));
            if a >= self.plain || !self.all[a].takes_others() || one_before {
                continue;
            }
            let of_it = |u: usize| units[u].source.is_some_and(|s| same(a, s));
            let times = used.iter().filter(|&&b| same(a, b)).count();
            let repeat = |u: usize| units[u].source.map_or(0, |s| self.all[s].repeat as usize);
            out.push(self.only(slots, |_, u| !of_it(u) || repeat(u) + 1 < times));
            for cost in self.costs_of(order) {
                if by
                    .iter()
                    .enumerate()
                    .any(|(i, u)| cost.contains(&i) && of_it(*u))
                {
                    out.push(self.only(slots, |i, u| !cost.contains(&i) || !of_it(u)));
                }
            }
        }
        out.retain(|less| less != slots);
        out
    }

    /// What's activated for a payment with the filters `order`, each of them after what makes
    /// the mana for its cost, given the unit `by` which each symbol is paid. What an ability
    /// could take for good makes its own mana before that, if that takes nothing another needs,
    /// and so does what taps others (Llanowar Elves, then sacrificed to Ashnod's Altar); what
    /// costs life comes before any damage (Mana Confluence, then Ancient Tomb: CR 119.4), and what
    /// gains some before that (Pristine Talisman).
    fn in_order(&self, order: &[usize], by: &[usize]) -> Vec<usize> {
        let units = &self.parts[self.parts.len() - 1].units;
        let paying = |cost: &std::ops::Range<usize>| {
            let of = by.iter().enumerate().filter(|(i, _)| cost.contains(i));
            let mut of: Vec<usize> = of.filter_map(|(_, u)| units[*u].source).collect();
            of.sort_unstable();
            of.dedup();
            of
        };
        let used = paying(&(0..by.len()));
        let any = |of: fn(&ManaSource) -> u32| used.iter().any(|&s| of(&self.all[s]) > 0);
        let (life, damage) = (any(|s| s.life), any(|s| s.damage));
        // 0 for what comes first, 1 for what comes before the rest.
        let early = |s: &usize| {
            let src = &self.all[*s];
            let taken = || {
                used.iter()
                    .any(|t| self.all[*t].sac_pool.contains(&src.obj))
            };
            let needed = |o: &ObjectId| used.iter().any(|t| self.all[*t].obj == *o);
            let takes = src.sacrifices() || src.sac_pool.iter().any(needed);
            let first = src.tap_count > 0 || src.life > 0 && damage || taken();
            match *s < self.plain && !takes {
                true if life && src.gains > 0 => 0,
                true if first => 1,
                _ => 2,
            }
        };
        let mut out: Vec<usize> = Vec::new();
        for (k, cost) in self.costs_of(order).iter().enumerate() {
            let mut payers = paying(cost);
            if k == 0 {
                let others = used.iter().filter(|s| early(s) < 2 && !payers.contains(s));
                out.extend(others);
                out.sort_by_key(early);
                payers.sort_by_key(early);
            }
            payers.retain(|s| !out.contains(s));
            out.extend(payers);
            // (A filter whose own mana isn't needed is activated too.)
            out.extend(order.get(k).map(|part| self.plain + part));
        }
        out
    }

    /// The activations of the payment `paid` with the filters `order`, and how many of them there
    /// are up to the first filter.
    fn plan(&self, order: &[usize], paid: &[Paid]) -> (Plan, usize) {
        let units = &self.parts[self.parts.len() - 1].units;
        let act = |s: usize| {
            let mut src = self.all[s].clone();
            let of = paid.iter().filter(|(u, _)| units[*u].source == Some(s));
            let (cards, of): (Vec<&Paid>, Vec<&Paid>) =
                of.partition(|(u, _)| units[*u].card.is_some());
            src.delved = !cards.is_empty();
            let of = of.into_iter();
            let mut types: Vec<Paid> = of.map(|&(u, t)| (u - self.starts[s], t)).collect();
            types.sort_by_key(|(k, _)| *k);
            src.planned = planned_mana(&src, &types);
            (src, types.into_iter().map(|(_, t)| t).collect())
        };
        let by: Vec<usize> = paid.iter().map(|(u, _)| *u).collect();
        let used = self.in_order(order, &by);
        let mut plan: Vec<PlannedAct> = used.iter().map(|s| act(*s)).collect();
        let at = |part: usize| used.iter().position(|s| *s == self.plain + part);
        for (&part, cost) in order.iter().zip(self.costs_of(order)) {
            let (by, Some(k)) = (&paid[cost], at(part)) else {
                continue;
            };
            // (What's activated for it, just before it.)
            let pays = |s: &&usize| {
                **s < self.plain && by.iter().any(|(u, _)| units[*u].source == Some(**s))
            };
            let f = &mut plan[k].0;
            f.mana = self.costs[part].clone();
            let pool = by.iter().filter_map(|(u, _)| units[*u].pool_index);
            f.cost_pool = pool.collect();
            f.cost_sources = used[..k].iter().rev().take_while(pays).count();
            let made = |&(u, t): &Paid| {
                let s = units[u].source?;
                Some((self.all[s].maker(u - self.starts[s]), t))
            };
            f.cost_mana = by.iter().filter_map(made).collect();
        }
        let first = order.first().and_then(|part| at(*part));
        (plan.into(), first.map_or(0, |k| k + 1))
    }
}

/// The most mana that `sources` could make, each as much as `units` says, for no more than `life`
/// life, in costs and in damage. (Nothing else counts that keeps some from being activated
/// together, but for a permanent's abilities of which only one can be.)
fn most_within(sources: &[ManaSource], units: &[usize], life: u32) -> usize {
    let takes = |s: &ManaSource| s.life + s.damage;
    let life = life.min(sources.iter().map(takes).sum()) as usize;
    // By the life they take.
    let mut most = vec![0; life + 1];
    let mut permanents: Vec<ObjectId> = sources.iter().map(|s| s.obj).collect();
    permanents.sort_unstable();
    permanents.dedup();
    for obj in permanents {
        let own = sources.iter().zip(units).filter(|(s, _)| s.obj == obj);
        let own: Vec<(&ManaSource, &usize)> = own.collect();
        let one = own
            .iter()
            .enumerate()
            .all(|(i, (a, _))| own[..i].iter().all(|(b, _)| a.conflicts_with(b)));
        for ways in own.chunks(if one { own.len() } else { 1 }) {
            let with = |n: usize| {
                let more = ways.iter().filter_map(|(s, units)| {
                    let before = n.checked_sub(takes(s) as usize)?;
                    Some(most[before] + **units)
                });
                more.fold(most[n], usize::max)
            };
            most = (0..=life).map(with).collect();
        }
    }
    most[life]
}

/// A different one of `n` units for each of `slots` (Kuhn's augmenting paths).
fn matched(slots: &[Vec<(usize, u8)>], n: usize) -> Option<Vec<usize>> {
    fn augment(
        i: usize,
        slots: &[Vec<(usize, u8)>],
        owner: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        slots[i].iter().any(|&(u, _)| {
            if std::mem::replace(&mut seen[u], true) {
                return false;
            }
            let free = owner[u].is_none_or(|j| augment(j, slots, owner, seen));
            if free {
                owner[u] = Some(i);
            }
            free
        })
    }
    let mut owner = vec![None; n];
    for i in 0..slots.len() {
        if !augment(i, slots, &mut owner, &mut vec![false; n]) {
            return None;
        }
    }
    let mut by = vec![0; slots.len()];
    for (u, i) in owner.into_iter().enumerate() {
        if let Some(i) = i {
            by[i] = u;
        }
    }
    Some(by)
}

/// The `first` activations of `plan` (taking nothing that the others need), and the rest of the
/// payment of `reqs` once they're done.
#[allow(clippy::too_many_arguments)]
fn after_first(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    plan: &Plan,
    first: usize,
    tries: &mut usize,
) -> Option<Plan> {
    let mut now = looking_ahead(g);
    let mut begun = plan.clone();
    begun[first..]
        .iter_mut()
        .for_each(|(s, _)| s.delved = false);
    crate::costs_export::untracked(|| {
        activate_plan(&mut now, p, &begun, spend, reserve, |_, k| k == first)
    })?;
    if now.dirty {
        now.recompute();
    }
    spare_whats_new(g, &mut now);
    let left = |needed| sources_to_pay(&now, p, spend, reserve, false, Some(needed));
    let (begun, rest) = begun_and_rest(reqs, spend, &plan[..first], |reqs, spend| {
        let sources = left(units_needed(reqs));
        solve_payment(&now, p, reqs, spend, &Means::of(&now, p, &sources))
            .or_else(|| plan_with_filter(&now, p, reqs, spend, reserve, &left))
            .or_else(|| plan_with_several(&now, p, reqs, spend, reserve, &left, tries))
    })?;
    Some(rest.after(begun))
}
