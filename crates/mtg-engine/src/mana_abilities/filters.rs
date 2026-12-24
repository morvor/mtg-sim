//! Payments with a mana ability that costs mana, a filter: "{1}, {T}: Add {B}{G}." (Golgari
//! Signet), Loot's "Exhaust — {G}, {T}: Add three mana of any one color.", "{2}, {T}: Choose a
//! color. Add an amount of mana of that color equal to your devotion to that color." (Nykthos,
//! Shrine to Nyx). It may be activated while a cost is paid, its own mana cost paid first with
//! other mana (CR 605.3a, 601.2g).
//!
//! Planned only when the cost can't be paid without one, with several such abilities only if one
//! doesn't do ([`plan_with_several`]). With one, the ability's cost and the cost being paid are planned together ([`FirstCost`]), so that each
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
//! What pays the filter's cost may be what the filter counts (a creature sacrificed to
//! Ashnod's Altar for Nykthos's {2}, and devotion): a plan that may change that is tried on a
//! copy of the game up to the filter, and if it then makes less, the rest is planned anew with
//! what there is then.

use super::*;

/// The most mana abilities that cost mana tried for one payment.
const MAX_FILTERS: usize = 8;

/// How often the payment with one filter is planned anew, its cost paid without the objects that
/// left it too little to make.
const MAX_SPARING: usize = 8;

/// The payment of `reqs`, which `sources` can't pay alone, with a mana ability that costs mana.
fn plan_with_filter(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
) -> Option<Plan> {
    // Cheap test first: does the player control any mana ability with a mana cost?
    let any = g.permanents().any(|o| {
        o.controller == p
            && o.chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Activated(act)
                if act.is_mana_ability && act.cost.mana.as_ref().is_some_and(|m| !m.is_zero()))
            })
    });
    if !any {
        return None;
    }
    // Each such ability, with the ways its mana can turn out (one for each color, for
    // Nykthos).
    let mut filters: Vec<Vec<ManaSource>> = Vec::new();
    for s in filters_of(g, p, spend, reserve) {
        match filters.iter_mut().find(|ways| same_ability(&ways[0], &s)) {
            Some(ways) => ways.push(s),
            None => filters.push(vec![s]),
        }
    }
    filters.iter().take(MAX_FILTERS).find_map(|ways| {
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
        };
        with.plan()
    })
}

/// The mana abilities that cost mana which `p` could activate for a payment.
fn filters_of(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Vec<ManaSource> {
    let may_tap = spend.reserve_may_tap;
    sources_inner(g, p, reserve, may_tap, true, spend.beginning, 1)
        .into_iter()
        .filter(|s| s.mana.is_some())
        .collect()
}

/// The payment of the mana cost of the mana ability `f`.
fn cost_spend(f: &ManaSource) -> SpendContext {
    SpendContext {
        is_ability: true,
        source: Some(f.obj),
        cost_of: Some(crate::rule_statics::payment::CostOf::ManaAbility),
        ..Default::default()
    }
}

/// The mana ability of `ways` as a source once its cost is paid.
fn once_paid(ways: &[ManaSource]) -> Vec<ManaSource> {
    let mut ways = ways.to_vec();
    ways.iter_mut().for_each(|w| w.mana = None);
    ways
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
}

impl WithFilter<'_> {
    fn plan(&self) -> Option<Plan> {
        let (g, p) = (self.g, self.p);
        let mut sources = once_paid(self.ways);
        sources.extend(self.others.iter().cloned());
        let means = Means::of(g, p, self.spend, &sources);
        // If there's no payment as if its cost were paid, there's none with it.
        solve_payment(g, p, self.reqs, self.spend, &means)?;
        let cost = expand(self.f.mana.as_ref()?, None)?;
        let spend = payer_spend(g, p, &cost_spend(self.f));
        // Its cost is paid without taking any object if possible; then with any source; then
        // sparing the objects that left it too little to make.
        let mut spared: Vec<ObjectId> = self.others.iter().flat_map(|s| s.could_take()).collect();
        for round in 0..=MAX_SPARING {
            let first = FirstCost {
                of: self.f,
                reqs: &cost,
                spend: &spend,
                spared: &spared,
            };
            let first = Some(&first);
            let plan = solve_payment(g, p, self.reqs, self.spend, &Means { first, ..means });
            let counted = match plan.map(|plan| self.as_it_turns_out(plan)) {
                Some(Ok(plan)) => return Some(plan),
                Some(Err(counted)) => counted,
                None => Vec::new(),
            };
            if round == 0 && !spared.is_empty() {
                spared.clear();
            } else if counted.is_empty() {
                break;
            } else {
                spared.extend(counted);
            }
        }
        None
    }

    /// `plan` if the filter makes what's planned once its cost is paid; otherwise with the rest
    /// planned anew with what there is then. If there's no such plan, the objects taken to pay
    /// its cost that the filter counts.
    fn as_it_turns_out(&self, mut plan: Plan) -> Result<Plan, Vec<ObjectId>> {
        let at = |plan: &Plan| plan.iter().position(|(s, _)| s.mana.is_some());
        let f = plan[at(&plan).ok_or_else(Vec::new)?].0.clone();
        // What pays its cost, the activations just before it.
        let paying = |plan: &Plan| at(plan).map(|at| at.saturating_sub(f.cost_sources)..at);
        let paid = plan[paying(&plan).ok_or_else(Vec::new)?].to_vec();
        for _ in 0..3 {
            let end = at(&plan).ok_or_else(Vec::new)?;
            if !plan[..end].iter().any(|(s, _)| s.changes_what_counts()) {
                return Ok(plan);
            }
            let then = self.looking_ahead(&plan, 0).ok_or_else(Vec::new)?;
            if as_planned(&plan, &then.ways) {
                return Ok(plan);
            }
            // Once only what pays its cost has been activated.
            let from = paying(&plan).ok_or_else(Vec::new)?.start;
            let then = self.looking_ahead(&plan, from).ok_or_else(Vec::new)?;
            let Some(next) = self.with_the_rest(&paid, &f, &then) else {
                let taken = paid.iter().flat_map(|(s, _)| s.could_take());
                return Err(self.those_counted(taken.filter(|o| !then.now.is_live(*o)).collect()));
            };
            plan = next;
        }
        Err(Vec::new())
    }

    /// How things are once the cost of `plan`'s filter is paid, of the activations before it
    /// only those `from` there on carried out.
    fn looking_ahead(&self, plan: &Plan, from: usize) -> Option<CostPaid> {
        let infos = planned_infos(plan, self.spend);
        let (g, p) = (self.g, self.p);
        once_cost_paid(g, p, plan, &infos, from, None, self.spend, self.reserve)
    }

    /// The plan with the filter's cost paid by the activations `paid`, as `f` says, and the rest
    /// paid with what there is `then`: the filter's mana, the pool's, and the sources not used
    /// yet.
    fn with_the_rest(&self, paid: &Plan, f: &ManaSource, then: &CostPaid) -> Option<Plan> {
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
            ..Means::of(&then.now, self.p, self.spend, &sources)
        };
        let rest = solve_payment(&then.now, self.p, self.reqs, self.spend, &means)?;
        // The activations of the whole payment, in order.
        let (with_f, rest): (Plan, Plan) =
            rest.into_iter().partition(|(s, _)| same_ability(s, self.f));
        let (mut now_f, types) = with_f.into_iter().next()?;
        now_f.mana = f.mana.clone();
        now_f.cost_pool = f.cost_pool.clone();
        now_f.cost_sources = f.cost_sources;
        now_f.cost_mana = f.cost_mana.clone();
        let (later, mut plan): (Plan, Plan) = rest.into_iter().partition(|(s, _)| later(s));
        // (The rest is planned without the cards of what paid the cost: none is exiled for
        // delve.)
        plan.extend(paid.iter().cloned().map(|(mut s, types)| {
            s.delved = false;
            (s, types)
        }));
        plan.push((now_f, types));
        plan.extend(later);
        // The two parts were planned apart: what all their activations take must be distinct
        // objects in that order, and their life there.
        match_sacrifices(&planned_infos(&plan, self.spend), None)?;
        life_lasts(&plan, means_life(self.g, self.p, self.spend), self.spend).then_some(plan)
    }

    /// Of the objects `taken` to pay the filter's cost, those whose loss alone leaves it less
    /// mana to make; all of them if none's does.
    fn those_counted(&self, taken: Vec<ObjectId>) -> Vec<ObjectId> {
        let makes = |g: &Game| -> usize {
            let ways = filters_of(g, self.p, self.spend, self.reserve);
            let ways = ways.iter().filter(|s| same_ability(s, self.f));
            ways.map(|s| s.units.len()).sum()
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

/// What each of the planned activations `plan` takes, then what the other parts of the cost
/// being paid take, once the mana abilities are activated.
pub(super) fn planned_infos(plan: &Plan, spend: &SpendContext) -> Vec<SacInfo> {
    let mut infos: Vec<SacInfo> = plan.iter().map(|(s, _)| s.sac_info()).collect();
    infos.extend(need_infos(spend));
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
            let keep = kept_for_later(&now, &infos[k..]);
            activate_planned(&mut now, p, &plan[k], keep, before, reserve)
        })
    })?;
    if now.dirty {
        now.recompute();
    }
    if paying == at && apart.is_none() {
        before = pool(&now);
    }
    let spent = units_for_cost(&now, p, f, before)?;
    let mut ways = filters_of(&now, p, spend, reserve);
    ways.retain(|s| same_ability(s, f));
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
    let spend = payer_spend(g, p, &cost_spend(f));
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

/// How many ways to pay the cost of one of several filters are tried for one payment.
const MAX_FIRST_COSTS: usize = 12;

/// The payment of `reqs`, which `sources` can't pay alone, with mana abilities that cost mana:
/// one of them if that does, otherwise several.
pub(super) fn plan_with_filters(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
) -> Option<Plan> {
    plan_with_filter(g, p, reqs, spend, reserve, sources).or_else(|| {
        let mut budget = MAX_FIRST_COSTS;
        plan_with_several(g, p, reqs, spend, reserve, sources, &mut budget)
    })
}

/// The payment of `reqs` with several mana abilities that cost mana ("{1}, {T}: Add {U}{R}." and
/// "{1}, {T}: Add {B}{G}.", Izzet and Golgari Signet, for {U}{R}{B}{G} with two lands): one of
/// them is activated first, on a copy of the game, and the rest is planned with what there is
/// then, its mana included. The ways to pay its cost are tried in turn ([`ways_to_pay_first`]),
/// at most `budget` of them in all. (An ability whose cost takes objects other than its own
/// permanent isn't activated first: which it takes could matter to the rest.)
fn plan_with_several(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
    budget: &mut usize,
) -> Option<Plan> {
    // Cheap test first, as for one of them: does the player control two?
    let costs_mana = |a: &&Ability| {
        matches!(&a.kind, AbilityKind::Activated(act)
            if act.is_mana_ability && act.cost.mana.as_ref().is_some_and(|m| !m.is_zero()))
    };
    let theirs = g.permanents().filter(|o| o.controller == p && !o.tapped);
    if theirs
        .flat_map(|o| o.chars.abilities.iter().filter(costs_mana))
        .count()
        < 2
    {
        return None;
    }
    // If there's no payment as if their costs were paid, there's none with them.
    let filters = filters_of(g, p, spend, reserve);
    let mut free = once_paid(&filters);
    free.extend(sources.iter().cloned());
    let as_if_free = solve_payment(g, p, reqs, spend, &Means::of(g, p, spend, &free))?;
    for (now_free, types) in &as_if_free {
        let simple = |s: &ManaSource| s.sac_count == 0 && s.tap_count == 0;
        let is_it = |f: &&ManaSource| same_ability(f, now_free) && f.color == now_free.color;
        let Some(f) = filters.iter().find(is_it).filter(|f| simple(f)) else {
            continue;
        };
        for (payer, mut f) in ways_to_pay_first(g, p, f, sources, &as_if_free) {
            if *budget == 0 {
                return None;
            }
            *budget -= 1;
            f.planned = now_free.planned.clone();
            f.cost_sources = usize::from(payer.is_some());
            let mut plan: Plan = payer.into_iter().collect();
            plan.push((f, types.clone()));
            let Some(rest) = after_first(g, p, reqs, spend, reserve, &plan, budget) else {
                continue;
            };
            plan.extend(rest);
            // The two parts were planned apart: what all their activations take must be
            // distinct objects in that order, and their life there.
            if match_sacrifices(&planned_infos(&plan, spend), None).is_some()
                && life_lasts(&plan, means_life(g, p, spend), spend)
            {
                return Some(plan);
            }
        }
    }
    None
}

/// The ways to pay the mana cost of the mana ability `f`, one mana (every Signet and filter
/// land), with a unit of the pool's mana or of what one of `sources` makes: that source's
/// activation, and `f` with what pays its cost. First with what the payment `as_if_free` of the
/// whole, as if no mana ability cost mana, leaves over.
fn ways_to_pay_first(
    g: &Game,
    p: PlayerId,
    f: &ManaSource,
    sources: &[ManaSource],
    as_if_free: &Plan,
) -> Vec<(Option<(ManaSource, Vec<ManaType>)>, ManaSource)> {
    let Some(cost) = f.mana.as_ref().and_then(|m| expand(m, None)) else {
        return Vec::new();
    };
    let [req] = cost[..] else {
        return Vec::new();
    };
    let spend = payer_spend(g, p, &cost_spend(f));
    let takes_none = |s: &&ManaSource| s.sac_count == 0 && s.tap_count == 0;
    let sources = sources.iter().filter(takes_none);
    let sources: Vec<ManaSource> = sources.filter(|s| !s.conflicts_with(f)).cloned().collect();
    let units = units_for(g, p, &spend, &sources, &[], &[]);
    let mut ways: Vec<(bool, String, _)> = Vec::new();
    let mut at = (usize::MAX, 0);
    for u in &units {
        let k = match u.source {
            Some(s) if s == at.0 => at.1 + 1,
            _ => 0,
        };
        at = (u.source.unwrap_or(usize::MAX), k);
        let Some(t) = pays_as(req, u).into_iter().flatten().next() else {
            continue;
        };
        if !u.restriction_ok || u.card {
            continue;
        }
        let t = u.made_as(t);
        let mut f = f.clone();
        let (used, alike, payer) = match u.source {
            None => {
                f.cost_pool = u.pool_index.into_iter().collect();
                (false, format!("the pool's {t:?}"), None)
            }
            Some(s) => {
                let mut s = sources[s].clone();
                let of_it = |(a, _): &&(ManaSource, Vec<ManaType>)| same_ability(a, &s);
                let spent = as_if_free.iter().find(of_it).map_or(0, |(_, t)| t.len());
                s.planned = planned_mana(&s, &[(k, t)]);
                f.cost_mana = vec![(s.maker(k), t)];
                let alike = format!("{} {:?} {t:?}", g.obj(s.obj).chars.name, s.units);
                (spent == s.units.len(), alike, Some((s, vec![t])))
            }
        };
        if !ways.iter().any(|(b, a, _)| *b == used && *a == alike) {
            ways.push((used, alike, (payer, f)));
        }
    }
    ways.sort_by_key(|(used, ..)| *used);
    ways.into_iter().map(|(_, _, way)| way).collect()
}

/// The rest of the payment of `reqs`, once the activations of `plan` are done.
fn after_first(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    plan: &Plan,
    budget: &mut usize,
) -> Option<Plan> {
    let mut now = looking_ahead(g);
    crate::costs_export::untracked(|| {
        activate_plan(&mut now, p, plan, spend, reserve, |_, _| false)
    })?;
    if now.dirty {
        now.recompute();
    }
    let (may_tap, beginning) = (spend.reserve_may_tap, spend.beginning);
    let repeats = units_needed(reqs);
    let left = sources_inner(&now, p, reserve, may_tap, false, beginning, repeats);
    solve_payment(&now, p, reqs, spend, &Means::of(&now, p, spend, &left))
        .or_else(|| plan_with_filter(&now, p, reqs, spend, reserve, &left))
        .or_else(|| plan_with_several(&now, p, reqs, spend, reserve, &left, budget))
}
