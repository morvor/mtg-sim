//! Payments with a mana ability that costs mana, a filter: "{1}, {T}: Add {B}{G}." (Golgari
//! Signet), Loot's "Exhaust — {G}, {T}: Add three mana of any one color.", "{2}, {T}: Choose a
//! color. Add an amount of mana of that color equal to your devotion to that color." (Nykthos,
//! Shrine to Nyx). It may be activated while a cost is paid, its own mana cost paid first with
//! other mana (CR 605.3a, 601.2g).
//!
//! Planned only when the cost can't be paid without one, or not without paying life or
//! sacrificing or so where one spares that ([`plan_with_cheaper_filter`]), and with one such
//! ability per payment. The ability's cost and the cost being paid are planned together
//! ([`FirstCost`]), so that each source's mana goes where it's needed. The sources are activated
//! in this order ([`Planner::in_order`]):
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
//! what there is then. If that's too little, both are planned together again in other ways
//! ([`TooLittle::instead_of`]): without taking what the filter counts, or with the less it makes.
//!
//! A filter may also be sacrificed for the mana that pays its own cost
//! ([`paid_with_its_own_object`]).

use super::*;

/// The most mana abilities that cost mana tried for one payment.
pub(super) const MAX_FILTERS: usize = 8;

/// The most ways to pay with one filter that are tried ([`Try`]), when what pays its cost leaves
/// it too little to make.
const MAX_TRIES: usize = 24;

/// The payment of `reqs`, which `sources` can't pay alone, with a mana ability that costs mana.
pub(super) fn plan_with_filter(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
) -> Option<Plan> {
    let filters = ways_of_filters(g, p, spend, reserve);
    let mut first = filters.iter().take(MAX_FILTERS);
    let any = |_: &Plan| true;
    let planned = first.find_map(|w| with_ways(g, p, reqs, spend, reserve, sources, w, &any));
    planned.or_else(|| {
        let mut filters = filters.iter().take(MAX_FILTERS);
        filters.find_map(|ways| paid_with_its_own_object(g, p, reqs, spend, reserve, ways, sources))
    })
}

/// A payment of `reqs` with a mana ability that costs mana, where the best one known has a
/// `price` ([`price_of`]) beyond tapped permanents: the first that costs less, and in no way
/// more. Not where life may pay for the symbols of a color ("For each {B} in a cost, you may pay
/// 2 life rather than pay that mana"); no Phyrexian symbol is paid with life.
pub(super) fn plan_with_cheaper_filter(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
    price: (u32, [usize; 5]),
) -> Option<Plan> {
    let filters = ways_of_filters(g, p, spend, reserve);
    if filters.is_empty()
        || !spend.fed.needed.is_empty()
        || !spend.fed.permanents.is_empty()
        || !crate::payment_rules::life_for_mana(g, p).is_empty()
    {
        return None;
    }
    let with_mana = |r: &Req| match *r {
        Req::Phyrexian(c) => Req::Colored(c),
        Req::PhyrexianHybrid(a, b) => Req::Hybrid(a, b),
        Req::PhyrexianAny => Req::Generic,
        r => r,
    };
    let mut reqs: Vec<Req> = reqs.iter().map(with_mana).collect();
    // (Generic mana last, `expand`.)
    reqs.sort_by_key(|r| matches!(r, Req::Generic));
    let less = |plan: &Plan| {
        let (life, ranks) = price_of(plan, 0);
        life <= price.0 && ranks <= price.1 && (life, ranks) != price
    };
    let mut filters = filters.iter().take(MAX_FILTERS);
    filters.find_map(|ways| with_ways(g, p, &reqs, spend, reserve, sources, ways, &less))
}

/// The most mana that one of `p`'s mana abilities that cost mana takes, 0 if they have none: what
/// pays for it is activated for that as well as for the cost being paid.
pub(super) fn most_mana_for_one(g: &Game, p: PlayerId) -> usize {
    let takes = |a: &Ability| match &a.kind {
        AbilityKind::Activated(act) if act.is_mana_ability => {
            let cost = act.cost.mana.as_ref().filter(|m| !m.is_zero())?;
            Some(units_needed(&expand(cost, None)?))
        }
        _ => None,
    };
    let mine = g.permanents().filter(|o| o.controller == p);
    let abilities = mine.flat_map(|o| o.chars.abilities.iter());
    abilities.filter_map(takes).max().unwrap_or(0)
}

/// The mana abilities that cost mana which `p` could activate for a payment, each with the ways
/// its mana can turn out (one for each color, for Nykthos).
fn ways_of_filters(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Vec<Vec<ManaSource>> {
    let mut filters: Vec<Vec<ManaSource>> = Vec::new();
    // (Cheap test first.)
    if most_mana_for_one(g, p) > 0 {
        for s in filters_of(g, p, spend, reserve) {
            match filters.iter_mut().find(|ways| same_ability(&ways[0], &s)) {
                Some(ways) => ways.push(s),
                None => filters.push(vec![s]),
            }
        }
    }
    filters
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
    if f.taps() || f.sacrifices() || !spend.fed.needed.is_empty() {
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
            activate_planned(&mut now, p, &act, Vec::new(), apart, reserve)
        })?;
        if now.is_live(f.obj) {
            return None;
        }
        if now.dirty {
            now.recompute();
        }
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
        let may_tap = spend.reserve_may_tap;
        let repeats = units_needed(reqs);
        let (beginning, casting) = (spend.beginning, spend.casting);
        let left = sources_inner(
            &now, p, reserve, may_tap, false, beginning, casting, repeats,
        );
        let rest = solve_payment(&now, p, reqs, &spend, &Means::of(&now, p, &left))?;
        Some([vec![act], rest].concat())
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

impl Taken {
    /// Those of `sources` that can pay for it: no other takes the permanent, nor is another
    /// ability of the one that does used, nor one left for the rest.
    pub(super) fn sources(&self, sources: Vec<ManaSource>) -> Vec<ManaSource> {
        let can = |s: ManaSource| {
            if (s.obj, s.ability.uid) == self.by {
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

/// The mana abilities that cost mana which `p` could activate for a payment.
fn filters_of(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Vec<ManaSource> {
    let may_tap = spend.reserve_may_tap;
    let (beginning, casting) = (spend.beginning, spend.casting);
    sources_inner(g, p, reserve, may_tap, true, beginning, casting, 1)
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
        let spend = payer_spend(g, p, &cost_spend(self.f));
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
    /// then.
    fn as_it_turns_out(&self, mut plan: Plan) -> Result<Plan, Option<TooLittle>> {
        let at = |plan: &Plan| plan.iter().position(|(s, _)| s.mana.is_some());
        let f = plan[at(&plan).ok_or(None)?].0.clone();
        // What pays its cost, the activations just before it.
        let paying = |plan: &Plan| at(plan).map(|at| at.saturating_sub(f.cost_sources)..at);
        let paid = plan[paying(&plan).ok_or(None)?].to_vec();
        for _ in 0..3 {
            let end = at(&plan).ok_or(None)?;
            if !plan[..end].iter().any(|(s, _)| s.changes_what_counts()) {
                return Ok(plan);
            }
            let then = self.looking_ahead(&plan, 0).ok_or(None)?;
            if as_planned(&plan, &then.ways) {
                return Ok(plan);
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
            ..Means::of(&then.now, self.p, &sources)
        };
        // Those sacrificed to pay the cost are among the most the payment may sacrifice.
        let mut spend = self.spend.clone();
        let sacrificed = paid.iter().filter(|(s, _)| s.sacrifices()).count();
        spend.fed.most = spend.fed.most.map(|most| most.saturating_sub(sacrificed));
        let rest = solve_payment(&then.now, self.p, self.reqs, &spend, &means)?;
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
        life_lasts(&plan, payable_life(self.g, self.p)).then_some(plan)
    }

    /// Of the objects `taken` to pay the filter's cost, those whose loss alone leaves it less
    /// mana to make (with `color` chosen); all of them if none's does.
    fn those_counted(&self, taken: Vec<ObjectId>, color: Option<ManaType>) -> Vec<ObjectId> {
        let makes = |g: &Game| -> usize {
            let ways = filters_of(g, self.p, self.spend, self.reserve);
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
