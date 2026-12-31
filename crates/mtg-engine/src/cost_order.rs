//! CR 601.2h, 602.2b: the parts of a total cost may be paid in any order. Cards that
//! discarding or sacrificing for one part of a cost puts into the payer's graveyard can
//! then be exiled for an "exile ... from your graveyard" part of the same cost (Underworld
//! Breach's ruling: "If a spell you're casting with escape has an additional cost of
//! discarding cards or sacrificing permanents, you may exile cards discarded or sacrificed
//! this way to pay that part of its escape cost").
//!
//! CR 601.2g, 602.2b: mana abilities are activated before the total cost is paid, so a
//! permanent sacrificed for its own mana ("Sacrifice this creature: Add {R}{R}.") is in the
//! graveyard by then too, and can be exiled for such a part.
//!
//! Foraging ("exile three cards from your graveyard or sacrifice a Food", CR 701.61a) and
//! collecting evidence (CR 701.59a) take cards from the graveyard too.
//!
//! [`Takes`] is what the parts of such a cost take between them, one object for one part
//! (CR 118.3) but for the cards fed to the graveyard-exile parts. It says whether all the
//! parts can be paid ([`payable_together`]), how the mana is paid so that they can
//! ([`spend_with_fed_cards`]) and, as one part is paid, what may be chosen for it so that
//! the parts after it can be ([`choose`], [`payable_without`]): what's offered can be paid
//! for, whatever is chosen. The parts that take cards from the graveyard are paid after the
//! others ([`order_parts`]).

use crate::ability::*;
use crate::casting::cost_part_pays_last;
use crate::cost_needs::{cost_needs, need_of};
use crate::entry_actions::recording;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kwa::evidence_forage::{enough_evidence, foods};
use crate::mana::{CostNeed, FedToDelve, ManaCost, ManaSymbol, SpendContext};
use crate::mana_abilities::{cards_with_mana_abilities, needs_met, payable_by, plan_payment_by};
use crate::object::{Characteristics, FaceState, GameObject, Zone};
use crate::replacement::{EtbInfo, MoveEv, ReplEvent};
use crate::rule_statics::payment::CostOf;
use crate::target_groups::{choose_together, complete_group, entities, together_of};
use crate::types::*;
use crate::x_cost_filters::part_has_x_filter;
use crate::zones::changing_zones_with_entering;
use std::collections::{BTreeMap, BTreeSet};

/// A part that puts cards into a graveyard before the graveyard-exile parts are paid:
/// discarding or sacrificing, but not discarding at random, which is paid last (CR 601.2h).
fn feeds_graveyard(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Discard { random: false, .. }
            | CostPart::DiscardHand
            | CostPart::DiscardSelf
            | CostPart::Sacrifice { .. }
            | CostPart::SacrificeSelf
    )
}

/// An instruction of a cost: a part, or the parts that [`CostPart::And`] joins.
pub(crate) type Instruction<'a> = Vec<&'a CostPart>;

/// The instructions that the parts of a cost are, in the order they're written in.
pub(crate) fn instructions(parts: &[CostPart]) -> Vec<Instruction<'_>> {
    let mut out: Vec<Instruction<'_>> = Vec::new();
    let mut joined = false;
    for part in parts {
        if matches!(part, CostPart::And) {
            joined = true;
            continue;
        }
        match out.last_mut().filter(|_| joined) {
            Some(i) => i.push(part),
            None => out.push(vec![part]),
        }
        joined = false;
    }
    out
}

/// Whether the instruction is paid after the others that don't (CR 601.2h): it involves random
/// elements or moves cards from a library to a public zone.
pub(crate) fn pays_last(i: &Instruction<'_>) -> bool {
    i.iter().any(|c| cost_part_pays_last(c))
}

/// Orders the instructions about to be paid. Those that involve random elements or move cards
/// from a library to a public zone are last (CR 601.2h). Of the others, where the order
/// matters, those that take cards from the graveyard come after those that may put cards there
/// or need a Food: exiling a number of cards first, then collecting evidence, then foraging,
/// which can do with any cards left. Also those that tap permanents before those that may
/// sacrifice them, and those that remove counters of one kind before those that remove counters
/// of any kind.
pub(crate) fn order_parts(instructions: &mut [Instruction<'_>]) {
    instructions.sort_by_key(pays_last);
    let early = instructions.partition_point(|i| !pays_last(i));
    let early = &mut instructions[..early];
    let rank_of = |c: &CostPart| match c {
        CostPart::Exile {
            zone: ZoneKind::Graveyard,
            ..
        } => 1,
        CostPart::CollectEvidence(_) | CostPart::CollectEvidenceOf(_) => 2,
        CostPart::Forage => 3,
        _ => 0,
    };
    let rank = |i: &Instruction<'_>| i.iter().map(|c| rank_of(c)).max().unwrap_or(0);
    let has = |r: u8| early.iter().any(|i| rank(i) == r);
    let fed = has(1) && early.iter().flatten().any(|c| feeds_graveyard(c));
    if fed || has(3) || early.iter().filter(|i| rank(i) > 0).count() > 1 {
        early.sort_by_key(rank);
    }
    // What's tapped can still be sacrificed, exiled or returned for another part, but not the
    // other way around (CR 118.3): "tap two untapped creatures you control" and "sacrifice a
    // creature" can be paid with two creatures.
    // (After {T}, whose permanent may otherwise be among those tapped.)
    let taps = |i: &Instruction<'_>| i.iter().all(|c| matches!(c, CostPart::TapUntapped { .. }));
    if early.iter().any(taps) {
        let itself = |i: &Instruction<'_>| i.iter().all(|c| matches!(c, CostPart::Tap));
        early.sort_by_key(|i| if itself(i) { 0 } else { 2 - u8::from(taps(i)) });
    }
    // Counters of one kind before counters of any kind: removing "a counter" first could
    // take one that only the other part can use.
    let of_any_kind = |i: &Instruction<'_>| match i[..] {
        [CostPart::RemoveCountersFromAmong { kind, .. }
        | CostPart::RemoveCountersFromOne { kind, .. }] => Some(kind.is_none()),
        [CostPart::RemoveCounters { .. }] => Some(false),
        _ => None,
    };
    let at: Vec<usize> = (0..early.len())
        .filter(|i| of_any_kind(&early[*i]).is_some())
        .collect();
    let mut removals: Vec<Instruction<'_>> = at.iter().map(|i| early[*i].clone()).collect();
    removals.sort_by_key(of_any_kind);
    for (i, c) in at.into_iter().zip(removals) {
        early[i] = c;
    }
}

/// Whether `part` takes cards from the graveyard and is judged with the cost's other parts
/// ([`Takes`]). A part whose cards must be related to each other ("two creature cards from a
/// single graveyard", Night Soil) or are described with X takes only cards that are in the
/// graveyard before the cost is paid, and is judged alone.
pub(crate) fn judged_together(part: &CostPart) -> bool {
    match part {
        CostPart::Exile {
            filter,
            zone: ZoneKind::Graveyard,
            ..
        } => !part_has_x_filter(part) && together_of(filter).is_empty(),
        CostPart::Forage | CostPart::CollectEvidence(_) | CostPart::CollectEvidenceOf(_) => true,
        _ => false,
    }
}

/// Whether `cost` takes cards from the graveyard or life, and may leave no mana to pay (a
/// Phyrexian symbol may be paid with life, CR 107.4f). Without mana to pay there's no chance to
/// activate mana abilities (CR 601.2g), so none of those cards can be a permanent's sacrificed
/// for its own mana, nor can a mana ability gain that life ("{T}: Add {C}. You gain 1 life."),
/// and a dearer way to cast the spell or activate the ability can be easier to pay for.
pub(crate) fn may_leave_no_mana(cost: &Cost) -> bool {
    let mana = || cost.mana.iter().flat_map(|m| m.symbols.iter());
    let takes = |c: &CostPart| judged_together(c) || matches!(c, CostPart::PayLife(_));
    (cost.parts.iter().any(takes) || mana().any(|s| s.is_phyrexian()))
        && mana().all(|s| s.is_phyrexian() || matches!(s, ManaSymbol::Generic(0)))
}

/// The cards a part takes from the graveyard if it exiles a number of them ("exile [cards]
/// from your graveyard", or foraging: any three, CR 701.61a).
fn exiled_filter(part: &CostPart) -> Option<&Filter> {
    match part {
        CostPart::Exile {
            filter,
            zone: ZoneKind::Graveyard,
            ..
        } => Some(filter),
        CostPart::Forage => Some(&Filter::Card),
        _ => None,
    }
}

/// N for a part that collects evidence N (CR 701.59a), otherwise 0.
pub(crate) fn evidence_of(g: &Game, part: &CostPart, ctx: &Ctx) -> u32 {
    match part {
        CostPart::CollectEvidence(n) => *n,
        CostPart::CollectEvidenceOf(v) => g.eval_value(v, ctx).max(0) as u32,
        _ => 0,
    }
}

/// What the parts of a cost take, for a cost that takes cards from the payer's graveyard.
#[derive(Clone, Default)]
struct Takes {
    /// The parts that discard or sacrifice.
    feeders: Vec<Feeder>,
    /// The parts that exile a number of cards from the graveyard ([`exiled_filter`]).
    exiles: Vec<Exiled>,
    /// N for each part that collects evidence N, and the cards in the graveyard before the
    /// cost is paid with their mana values, the greatest first.
    evidence: (Vec<u32>, Vec<(u32, ObjectId)>),
    /// What the other parts take.
    others: Vec<CostNeed>,
    /// What must still be there once the mana abilities are activated, though another part
    /// may take it: the source, and what's tapped or revealed.
    kept: Vec<CostNeed>,
}

/// A part that discards or sacrifices `count` of `pool`, or all that's left of it (`all`).
#[derive(Clone)]
struct Feeder {
    pool: Vec<ObjectId>,
    count: usize,
    all: bool,
    /// For each of [`Takes::exiles`], those of `pool` it could then exile ([`fed`]).
    feeds: Vec<Vec<Fed>>,
}

/// An object discarded or sacrificed, and the cards it then is that something can take: itself,
/// or cards that represent it if it's a melded or merged permanent.
type Fed = (ObjectId, Vec<ObjectId>);

/// A part that exiles `count` cards from the graveyard.
#[derive(Clone)]
struct Exiled {
    count: usize,
    /// The cards there that it could take.
    there: Vec<ObjectId>,
    /// The permanents whose card it could take once their own mana ability has sacrificed
    /// them ([`mana_permanents_for`]).
    permanents: Vec<Fed>,
    /// The Foods, one of which could be sacrificed instead, for a part that forages.
    foods: Vec<ObjectId>,
}

/// One way to share out what a cost's parts take ([`Takes::ways`]).
#[derive(Clone, Default)]
struct Way {
    needs: Vec<CostNeed>,
    /// For each graveyard-exile part, how many of its cards are those of permanents
    /// sacrificed for their own mana.
    permanents: Vec<usize>,
    /// The permanents sacrificed for their own mana for several of their cards.
    whole: Vec<ObjectId>,
}

impl Way {
    fn fed_by_mana(&self) -> usize {
        self.permanents.iter().sum::<usize>() + self.whole.len()
    }
}

impl Takes {
    /// What `parts` take (for the source `src`, of characteristics `chars`; without them no
    /// permanent is sacrificed for mana).
    fn of(
        g: &Game,
        p: PlayerId,
        parts: &[&CostPart],
        src: Option<ObjectId>,
        chars: Option<&Characteristics>,
        ctx: &Ctx,
    ) -> Self {
        let free = |o: &ObjectId| Some(*o) != g.mana_reserve && !g.mana_keep.contains(o);
        // What's paid as a permanent enters doesn't move what enters or leaves along with it.
        let movable = |o: &ObjectId| free(o) && !changing_zones_with_entering(g, *o);
        let mut out = Takes::default();
        let mut filters = Vec::new();
        let cards = |filter: &Filter| {
            let gone = |c: &ObjectId| {
                Some(*c) == src && parts.iter().any(|x| matches!(x, CostPart::ExileSelf))
            };
            let mut there = g.exile_cost_cards(p, ZoneKind::Graveyard, filter, ctx);
            there.retain(|c| {
                crate::casting::cost_may_use_source(*c, src, ctx)
                    && !gone(c)
                    && movable(c)
                    && crate::draw_rules::usable_for_cost(g, *c, filter, ctx)
            });
            there
        };
        for part in parts.iter().filter(|c| judged_together(c)) {
            let Some(filter) = exiled_filter(part) else {
                out.evidence.0.push(evidence_of(g, part, ctx));
                continue;
            };
            let (count, foods) = match part {
                CostPart::Exile { count, .. } => (g.eval_value(count, ctx).max(0), Vec::new()),
                _ => (3, foods(g, p, ctx)),
            };
            let permanents = chars.map_or(Vec::new(), |c| mana_permanents_for(g, p, part, c, ctx));
            let there = anywhere(filter);
            let fed = |o: ObjectId| (o, matching_as_cards(g, g.obj(o), &there, ctx));
            out.exiles.push(Exiled {
                count: count as usize,
                there: cards(filter),
                permanents: permanents.into_iter().filter(movable).map(fed).collect(),
                foods: foods.into_iter().filter(movable).collect(),
            });
            filters.push(there);
        }
        if !out.evidence.0.is_empty() {
            let of_value = |c: ObjectId| (g.mana_value_of(c), c);
            out.evidence.1 = cards(&Filter::Card).into_iter().map(of_value).collect();
            // (Of two alike, not one that could make mana, Jack-o'-Lantern.)
            let makes_mana = |c: &ObjectId| cards_with_mana_abilities(g, p).any(|o| o.id == *c);
            let order = |(n, c): &(u32, ObjectId)| (std::cmp::Reverse(*n), makes_mana(c));
            out.evidence.1.sort_by_cached_key(order);
        }
        let own_card = out
            .exiles
            .iter()
            .any(|e| src.is_some_and(|s| e.there.contains(&s)));
        if !own_card {
            out.kept = cost_needs(g, p, [], src, ctx);
        }
        for part in parts.iter().filter(|c| !judged_together(c)) {
            if part_has_x_filter(part) && !ctx.x_defined {
                continue;
            }
            if let Some(mut f) = Feeder::of(g, p, part, src, &filters, ctx) {
                f.pool.retain(movable);
                f.feeds
                    .iter_mut()
                    .for_each(|v| v.retain(|(o, _)| movable(o)));
                out.feeders.push(f);
                continue;
            }
            let Some(mut n) = need_of(g, p, part, src, ctx).filter(|n| n.count > 0) else {
                continue;
            };
            if n.taps || matches!(part, CostPart::RevealFromHand { .. }) {
                n.pool.retain(free);
                out.kept.push(n);
            } else {
                n.pool.retain(movable);
                out.others.push(n);
            }
        }
        out
    }

    /// The same, with the parts that exile the same cards made one ("Squad—Exile four cards
    /// from your graveyard." paid three times exiles twelve): each part multiplies the number
    /// of [`Takes::ways`].
    fn with_alike_exiles_joined(mut self) -> Self {
        let mut i = 0;
        while i < self.exiles.len() {
            let e = &self.exiles[i];
            let alike = |j: &usize| {
                let o = &self.exiles[*j];
                e.foods.is_empty()
                    && o.foods.is_empty()
                    && (&e.there, &e.permanents) == (&o.there, &o.permanents)
                    && self.feeders.iter().all(|f| f.feeds[i] == f.feeds[*j])
            };
            let Some(j) = (i + 1..self.exiles.len()).find(alike) else {
                i += 1;
                continue;
            };
            self.exiles[i].count += self.exiles.remove(j).count;
            for f in &mut self.feeders {
                f.feeds.remove(j);
            }
        }
        self
    }

    /// The ways to share out what the parts take: how many of each graveyard-exile part's
    /// cards are there already, how many each discard and sacrifice adds, and how many are
    /// permanents sacrificed for their own mana (the ways with the fewest of those first),
    /// or that a Food is sacrificed instead. Only the numbers: whether there are objects for
    /// a way is [`Takes::met`]'s to say.
    fn ways(&self) -> Vec<Way> {
        // What's left of each feeder's number, and the way so far.
        let counts: Vec<usize> = self.feeders.iter().map(|f| f.count).collect();
        let mut ways = vec![(counts, Way::default())];
        let with = |w: &Way, pool: &[ObjectId], count: usize| {
            let mut w = w.clone();
            w.needs.extend((count > 0).then(|| removed(pool, count)));
            w
        };
        for (i, e) in self.exiles.iter().enumerate() {
            let mut open: Vec<(usize, Vec<usize>, Way)> = ways
                .iter()
                .map(|(l, w)| (e.count, l.clone(), w.clone()))
                .collect();
            for (j, f) in self.feeders.iter().enumerate() {
                let feeds: Vec<ObjectId> = f.feeds[i].iter().map(|(o, _)| *o).collect();
                let fed = |(need, left, w): &(usize, Vec<usize>, Way)| {
                    let most = (*need).min(left[j]).min(feeds.len());
                    let out: Vec<_> = (0..=most)
                        .map(|n| {
                            let mut left = left.clone();
                            left[j] -= n;
                            (need - n, left, with(w, &feeds, n))
                        })
                        .collect();
                    out
                };
                open = open.iter().flat_map(fed).collect();
            }
            let ate = |(left, w): (Vec<usize>, Way)| {
                let mut w = with(&w, &e.foods, 1);
                w.permanents.push(0);
                (left, w)
            };
            ways = match e.foods.len() {
                0 => Vec::new(),
                _ => ways.into_iter().map(ate).collect(),
            };
            for (need, left, w) in &open {
                let least = need.saturating_sub(e.there.len());
                for k in least..=(*need).min(e.permanents.len()) {
                    let mut w = with(w, &e.there, need - k);
                    w.permanents.push(k);
                    ways.push((left.clone(), w));
                }
            }
        }
        let rest = |(left, w): (Vec<usize>, Way)| {
            let own = self.feeders.iter().zip(left).filter(|(f, _)| !f.all);
            own.fold(w, |w, (f, n)| with(&w, &f.pool, n))
        };
        let mut ways: Vec<Way> = ways.into_iter().map(rest).collect();
        ways.extend(self.ways_with_several_cards_of_one());
        ways.sort_by_key(Way::fed_by_mana);
        ways
    }

    /// The [`Takes::ways`] in which several cards of a melded or merged permanent are exiled: one
    /// that a part of the cost sacrifices, or its own mana ability does.
    fn ways_with_several_cards_of_one(&self) -> Vec<Way> {
        let mut ways = Vec::new();
        for (j, f) in self.feeders.iter().enumerate().filter(|(_, f)| f.count > 0) {
            for o in of_several_cards(f.feeds.iter().flatten()) {
                let mut rest = self.clone();
                let now = rest.feeders.remove(j);
                for mut w in rest.once_chosen(&now, &[o]).ways() {
                    w.needs.push(removed(&[o], 1));
                    ways.push(w);
                }
            }
        }
        for o in of_several_cards(self.exiles.iter().flat_map(|e| &e.permanents)) {
            let cards = |e: &Exiled| {
                let fed = e.permanents.iter().filter(|(m, _)| *m == o);
                fed.flat_map(|(_, cards)| cards).copied().collect()
            };
            let cards = self.exiles.iter().map(cards).collect();
            for mut w in self.once_fed(o, cards).ways() {
                w.whole.push(o);
                ways.push(w);
            }
        }
        ways
    }

    /// Whether there are different objects for all that the parts take in the way `w`, but
    /// for the permanents sacrificed for their own mana.
    fn met(&self, w: &Way) -> bool {
        self.exiled_as_evidence(w).is_some()
    }

    /// The fewest cards that can be exiled as evidence in the way `w`, if there are different
    /// objects for all that the parts take ([`Takes::met`]).
    fn exiled_as_evidence(&self, w: &Way) -> Option<Vec<ObjectId>> {
        let mut needs: Vec<CostNeed> = w.needs.iter().chain(&self.others).cloned().collect();
        let (parts, cards) = &self.evidence;
        let (mut values, mut out) = (Vec::new(), Vec::new());
        let mut cards = cards.iter();
        // Each card that the other parts can do without, from the greatest mana value on.
        while !enough_evidence(&values, parts) {
            let (value, c) = cards.next()?;
            let mut rest = needs.clone();
            rest.iter_mut().for_each(|n| n.pool.retain(|o| o != c));
            if needs_met(&rest) {
                needs = rest;
                values.push(*value);
                out.push(*c);
            }
        }
        needs_met(&needs).then_some(out)
    }

    /// Sets of cards that can be exiled as evidence in the way `w`
    /// ([`Takes::exiled_as_evidence`]): the fewest, and some with little mana value, which leave
    /// more for the mana abilities that take evidence too (Cryptex). None if there aren't enough.
    fn sets_of_evidence(&self, w: &Way) -> Vec<Vec<ObjectId>> {
        let mut out: Vec<Vec<ObjectId>> = self.exiled_as_evidence(w).into_iter().collect();
        let mut from_least = self.clone();
        from_least.evidence.1.reverse();
        if let Some(mut set) = from_least.exiled_as_evidence(w).filter(|_| !out.is_empty()) {
            // (But none that needn't be there, the greatest first.)
            let (parts, cards) = &self.evidence;
            for (_, c) in cards {
                let without = cards.iter().filter(|(_, o)| o != c && set.contains(o));
                let values: Vec<u32> = without.map(|(n, _)| *n).collect();
                if enough_evidence(&values, parts) {
                    set.retain(|o| o != c);
                }
            }
            out.push(set);
        }
        out.iter_mut().for_each(|set| set.sort());
        out.dedup();
        out
    }

    /// Whether there are different objects for all that the parts take but one of the cards that
    /// the `i`th of [`Takes::exiles`] does.
    fn met_but_for_one(&self, i: usize) -> bool {
        let mut takes = self.clone();
        let Some(fewer) = takes.exiles[i].count.checked_sub(1) else {
            return false;
        };
        takes.exiles[i].count = fewer;
        let takes = takes.with_alike_exiles_joined();
        takes.ways().iter().any(|w| takes.met(w))
    }

    /// Whether the parts can all be paid with what's there now.
    fn payable(&self) -> bool {
        let mut ways = self.ways().into_iter();
        ways.any(|w| w.fed_by_mana() == 0 && self.met(&w))
    }

    /// Whether a part that doesn't take cards from the graveyard could take one of `objs`.
    fn could_take(&self, objs: &[ObjectId]) -> bool {
        let feeders = self.feeders.iter().map(|f| &f.pool);
        let mut pools = feeders.chain(self.others.iter().map(|n| &n.pool)).flatten();
        pools.any(|o| objs.contains(o))
    }

    /// What's left to take once `chosen` have been taken for the part `now`.
    fn once_chosen(&self, now: &Feeder, chosen: &[ObjectId]) -> Self {
        let mut out = self.clone();
        out.feeders.push(Feeder {
            count: now.count.saturating_sub(chosen.len()),
            ..now.clone()
        });
        out.lose(chosen);
        for (e, feeds) in out.exiles.iter_mut().zip(&now.feeds) {
            let fed = feeds.iter().filter(|(o, _)| chosen.contains(o));
            e.there.extend(fed.flat_map(|(_, cards)| cards));
        }
        out
    }

    /// What's left to take once a mana ability has sacrificed `o`, with `cards` in the graveyard
    /// for each of [`Takes::exiles`].
    fn once_fed(&self, o: ObjectId, cards: Vec<Vec<ObjectId>>) -> Self {
        let mut out = self.clone();
        for (e, cards) in out.exiles.iter_mut().zip(cards) {
            e.there.extend(cards);
        }
        out.lose(&[o]);
        out
    }

    /// Takes `gone` out of what the parts can take.
    fn lose(&mut self, gone: &[ObjectId]) {
        let left = |o: &ObjectId| !gone.contains(o);
        for e in &mut self.exiles {
            e.there.retain(left);
            e.permanents.retain(|(o, _)| left(o));
            e.foods.retain(left);
        }
        self.evidence.1.retain(|(_, c)| left(c));
        for f in &mut self.feeders {
            f.pool.retain(left);
            f.feeds.iter_mut().for_each(|v| v.retain(|(o, _)| left(o)));
        }
        for n in &mut self.others {
            n.pool.retain(left);
        }
    }
}

impl Feeder {
    /// `part`, if it discards or sacrifices ([`feeds_graveyard`]), for graveyard-exile parts
    /// with `filters`.
    fn of(
        g: &Game,
        p: PlayerId,
        part: &CostPart,
        src: Option<ObjectId>,
        filters: &[Filter],
        ctx: &Ctx,
    ) -> Option<Self> {
        if !feeds_graveyard(part) {
            return None;
        }
        let source_in = |z: Zone| src.filter(|s| g.obj(*s).zone == z).into_iter().collect();
        let (pool, count) = match part {
            CostPart::DiscardSelf => (source_in(Zone::Hand(p)), 1),
            CostPart::SacrificeSelf => (source_in(Zone::Battlefield), 1),
            CostPart::DiscardHand => {
                let hand = g.player(p).hand.iter().copied();
                let cards: Vec<ObjectId> = hand.filter(|c| Some(*c) != src).collect();
                let n = cards.len();
                (cards, n)
            }
            _ => need_of(g, p, part, src, ctx).map(|n| (n.pool, n.count))?,
        };
        Some(Feeder {
            feeds: filters
                .iter()
                .map(|f| fed(g, p, part, &pool, f, ctx))
                .collect(),
            pool,
            count,
            all: matches!(part, CostPart::DiscardHand),
        })
    }
}

/// Those that are several cards, each of which something could take: melded and merged permanents
/// (CR 713.8, 731.3).
fn of_several_cards<'a>(fed: impl Iterator<Item = &'a Fed>) -> Vec<ObjectId> {
    let mut cards: BTreeMap<ObjectId, BTreeSet<ObjectId>> = BTreeMap::new();
    for (o, of) in fed {
        cards.entry(*o).or_default().extend(of);
    }
    cards.retain(|_, of| of.len() > 1);
    cards.into_keys().collect()
}

/// `count` objects of `pool`, removed from where they are.
fn removed(pool: &[ObjectId], count: usize) -> CostNeed {
    CostNeed {
        pool: pool.to_vec(),
        count,
        taps: false,
    }
}

/// Those of `pool` that a graveyard-exile part with `filter` (without its zone,
/// [`anywhere`]) could exile once `part` has discarded or sacrificed them, each with the cards
/// it could then exile: the cards that go to `p`'s own graveyard (another player's card goes to
/// that player's, CR 400.3) and aren't put somewhere else instead ([`put_elsewhere`]). None
/// for a cost paid as a permanent enters: what it discards or sacrifices leaves along with
/// the permanent's entering, so it can't be exiled for that too (CR 614.13a).
fn fed(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    pool: &[ObjectId],
    filter: &Filter,
    ctx: &Ctx,
) -> Vec<Fed> {
    if !feeds_graveyard(part) || recording(g) {
        return Vec::new();
    }
    let going_there = |c: &ObjectId| {
        let o = g.obj(*c);
        if matches!(o.zone, Zone::Hand(_)) {
            let there = crate::draw_rules::usable_for_cost(g, *c, filter, ctx)
                && !put_elsewhere(g, p, *c, MoveCause::Discard);
            return there.then(|| (*c, vec![*c]));
        }
        if o.owner != p {
            return None;
        }
        let cards = matching_as_cards(g, o, filter, ctx);
        (!cards.is_empty() && !put_elsewhere(g, p, *c, MoveCause::Sacrifice)).then_some((*c, cards))
    };
    pool.iter().filter_map(going_there).collect()
}

/// Whether `parts`, some of which take cards from the graveyard ([`judged_together`]), can
/// all be paid by `p` with what's there now, as far as the objects they take go: once the
/// mana abilities have been activated, or for a cost without mana to pay.
pub(crate) fn payable_together(
    g: &Game,
    p: PlayerId,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    payable_without(g, p, parts, src, ctx, &[])
}

/// [`payable_together`] without the objects `gone`, which something else takes.
pub(crate) fn payable_without(
    g: &Game,
    p: PlayerId,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    ctx: &Ctx,
    gone: &[ObjectId],
) -> bool {
    let mut takes = Takes::of(g, p, parts, src, None, ctx);
    takes.lose(gone);
    takes.payable()
}

/// Whether something would put `o` somewhere other than into its owner's graveyard if `p`
/// discarded or sacrificed it now (Rest in Peace, madness, CR 614.6): no part of a cost can
/// then exile it from there. (Or change that move some other way: any replacement effect
/// that could apply counts.)
pub(crate) fn put_elsewhere(g: &Game, p: PlayerId, o: ObjectId, cause: MoveCause) -> bool {
    g.has_replacement_for(&ReplEvent::Move(MoveEv {
        obj: o,
        to: Zone::Graveyard(g.obj(o).owner),
        pos: LibraryPosition::Top,
        cause,
        by: Some(p),
        etb: EtbInfo::default(),
        source: None,
    }))
}

/// Whether the permanent `o` matches `f` (without zone conditions, [`anywhere`]) as the card
/// it will be in the graveyard: with its card's own characteristics, those of its front face
/// (CR 712.6a), not what effects make of it on the battlefield (a land that's a creature
/// this turn isn't a creature card, a copy isn't a card like what it copies, CR 400.7). What
/// effects do to cards in graveyards isn't looked for. A melded or merged permanent does if one
/// of the cards it will be does ([`cards_it_will_be`]).
pub(crate) fn matches_as_card(g: &Game, o: &GameObject, f: &Filter, ctx: &Ctx) -> bool {
    !matching_as_cards(g, o, f, ctx).is_empty()
}

/// The cards that the permanent `o` will be in the graveyard that match `f`
/// ([`matches_as_card`]).
fn matching_as_cards(g: &Game, o: &GameObject, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
    let matching = |c: &&GameObject| {
        let Some(card) = &c.card else {
            return g.matches(c.id, f, ctx);
        };
        let chars = card.characteristics(FaceState::Front);
        crate::casting::matches_with_chars_as(g, c.id, &chars, false, f, ctx)
    };
    cards_it_will_be(g, o)
        .filter(matching)
        .map(|c| c.id)
        .collect()
}

/// The cards the permanent `o` will be in the graveyard: each that represents it if it's a melded
/// or merged one (CR 713.8, 731.3), even one with a token on top. A token is none (CR 111.7).
fn cards_it_will_be<'a>(g: &'a Game, o: &GameObject) -> impl Iterator<Item = &'a GameObject> {
    let parts = crate::merge::represented_by(g, o.id).into_iter();
    parts.map(|c| g.obj(c)).filter(|c| !c.is_token())
}

/// The permanents whose card their own mana ability would put into `p`'s graveyard
/// ("Sacrifice this creature: Add {B}{B}."), where another way of paying the same cost can
/// exile it (delve, or an "exile [cards] from your graveyard" part): permanents `p` owns (a
/// card goes to its owner's graveyard, CR 400.3) that will be a card there
/// ([`cards_it_will_be`]) and that nothing would put somewhere else instead ([`put_elsewhere`]).
/// Left out, so that a payment that needs them isn't offered (register
/// `default-cost-helpers`): an ability that costs mana itself (Chromatic Star), and, for
/// delve, a permanent chosen for an ability that sacrifices any of a kind (Phyrexian Altar;
/// [`fed_by_choice`] for the other parts). For delve, a merged permanent counts as one card,
/// though it becomes several.
pub(crate) fn sacrificed_for_own_mana(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    let sacrifices_itself = |a: &Ability| {
        matches!(&a.kind, AbilityKind::Activated(act) if act.is_mana_ability
            && act.cost.mana.as_ref().is_none_or(|m| m.is_zero())
            && act.cost.parts.iter().any(|c| matches!(c, CostPart::SacrificeSelf)))
    };
    g.permanents()
        .filter(|o| {
            o.controller == p
                && o.owner == p
                && o.chars.abilities.iter().any(sacrifices_itself)
                && cards_it_will_be(g, o).next().is_some()
        })
        .map(|o| o.id)
        .filter(|o| !g.cant_be_sacrificed(*o) && !put_elsewhere(g, p, *o, MoveCause::Sacrifice))
        .collect()
}

/// Keywords by which something other than mana may help pay for a spell: no payment that
/// feeds the graveyard with a mana ability's permanent is planned for one (register
/// `default-cost-helpers`).
pub(crate) const PAY_TOO: [KeywordKind; 5] = [
    KeywordKind::Assist,
    KeywordKind::Convoke,
    KeywordKind::Harmonize,
    KeywordKind::Improvise,
    KeywordKind::Offering,
];

/// Whether a payment may be planned that puts cards into the graveyard with mana abilities for
/// the graveyard-exile part `part` of a cost ([`mana_permanents_for`]).
fn may_feed(g: &Game, p: PlayerId, part: &CostPart, chars: &Characteristics, ctx: &Ctx) -> bool {
    !(crate::x_cost_filters::part_has_x_filter(part)
        || recording(g)
        || g.special.casting_if_able == Some(p)
        || ctx.cost_of == Some(CostOf::Spell)
            && PAY_TOO
                .iter()
                .chain(&[KeywordKind::Delve])
                .any(|k| chars.has_keyword(*k)))
}

/// The permanents of [`sacrificed_for_own_mana`] that the graveyard-exile part `part` of a
/// cost could take once their mana ability has sacrificed them, the one whose ability is being
/// activated included (CR 113.7a; the payment keeps it if the cost uses it otherwise). None for
/// the cost of a spell that something other than mana may help pay for (delve included, which has
/// its own plan: `kw/delve.rs`), nor for a spell cast "if able" as something resolves, whose
/// caster is asked about mana abilities later, nor for a cost paid as a permanent enters
/// ([`fed`]).
pub(crate) fn mana_permanents_for(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    chars: &Characteristics,
    ctx: &Ctx,
) -> Vec<ObjectId> {
    let Some(filter) = exiled_filter(part).filter(|_| may_feed(g, p, part, chars, ctx)) else {
        return Vec::new();
    };
    let mut out = sacrificed_for_own_mana(g, p);
    if out.is_empty() {
        return out;
    }
    let f = anywhere(filter);
    out.retain(|o| matches_as_card(g, g.obj(*o), &f, ctx));
    out
}

/// Those of `cards`, in `p`'s graveyard, that something other than `parts` of the cost of the
/// spell `spell` can take (delve) with the parts still payable: in order, each that can go
/// with those before it, but if evidence is collected those of the least mana value first, so
/// that as many as possible can go. No card pays for both (CR 118.3): Treasure Cruise
/// escaping with Underworld Breach leaves three cards for the escape cost.
pub(crate) fn spared(
    g: &Game,
    p: PlayerId,
    parts: &[CostPart],
    spell: ObjectId,
    mut cards: Vec<ObjectId>,
) -> Vec<ObjectId> {
    let parts: Vec<&CostPart> = parts.iter().collect();
    if !parts.iter().any(|c| judged_together(c)) {
        return cards;
    }
    let mut ctx = Ctx::new(Some(spell), p);
    ctx.cost_of = Some(CostOf::Spell);
    let mut takes = Takes::of(g, p, &parts, Some(spell), None, &ctx);
    if !takes.evidence.0.is_empty() {
        cards.sort_by_key(|c| g.mana_value_of(*c));
    }
    let mut out = Vec::new();
    for c in cards {
        let mut rest = takes.clone();
        rest.lose(&[c]);
        if rest.payable() {
            takes = rest;
            out.push(c);
        }
    }
    out
}

/// CR 601.2g-h, 602.2b: how `p` pays the mana `need` of a cost with `parts`, some of which
/// take cards from the graveyard ([`judged_together`]), so that the parts can be paid
/// after it: the context to plan the payment in ([`plan_payment_by`], `pay_mana`), or `None`
/// if there's no such payment. Whether a cost can be paid and how it's paid are both decided
/// with this. `spend` is the payment's context without what the cost's own parts need.
///
/// The mana is paid as for any other cost if the parts can then be paid. Otherwise the
/// payment also exiles cards that its own mana abilities put into the graveyard first
/// ([`mana_permanents_for`]; Reckless Barbarian sacrificed for Vault Robber's {1}, then
/// exiled), and as few permanents as it can do with are sacrificed for their own mana, even
/// if other mana could pay (register `default-cost-helpers`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn spend_with_fed_cards(
    g: &Game,
    p: PlayerId,
    need: &ManaCost,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    chars: &Characteristics,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    ctx: &Ctx,
) -> Option<SpendContext> {
    spend_with_own_cards(g, p, need, parts, src, chars, spend, reserve, ctx)
        .or_else(|| fed_by_choice(g, p, need, parts, src, chars, spend, reserve, ctx))
}

/// The most ways to choose a permanent for a mana ability that sacrifices one that are tried
/// ([`fed_by_choice`]).
const MAX_FED_WAYS: usize = 60;

/// [`spend_with_fed_cards`] with a permanent chosen for a mana ability that sacrifices any of a
/// kind first, its card exiled for the cost: with an empty graveyard, Molten-Tail Masticore
/// sacrificed to Phyrexian Altar for its own "{4}, Exile a creature card from your graveyard".
/// (Or the permanent with that ability: Skirk Prospector's "Sacrifice a Goblin: Add {R}.", or
/// Gemstone Mine's, which sacrifices it with the last counter.) It's tapped for mana of its own
/// before that if the rest of the cost needs it. Tried only when there's no other payment, with
/// one such permanent, where its card is the last one the cost lacks (its cards the last ones, if
/// it's a melded or merged permanent): each try plays out the sacrifice on a copy of the game. (An
/// ability exists independently of its source once it's been activated, CR 113.7a.)
#[allow(clippy::too_many_arguments)]
fn fed_by_choice(
    g: &Game,
    p: PlayerId,
    need: &ManaCost,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    chars: &Characteristics,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    ctx: &Ctx,
) -> Option<SpendContext> {
    let takes = Takes::of(g, p, parts, src, Some(chars), ctx);
    let exiling = parts.iter().filter(|c| judged_together(c));
    let exiling = exiling.filter_map(|c| Some((c, exiled_filter(c)?)));
    let exiling = exiling.map(|(c, f)| may_feed(g, p, c, chars, ctx).then(|| anywhere(f)));
    let exiling: Vec<Option<Filter>> = exiling.collect();
    let own = || g.permanents().filter(|o| o.controller == p && o.owner == p);
    let mut objects: Vec<ObjectId> = Vec::new();
    for (i, f) in exiling.iter().enumerate() {
        let Some(f) = f.as_ref().filter(|_| takes.met_but_for_one(i)) else {
            continue;
        };
        let cards = own().filter(|o| matches_as_card(g, o, f, ctx));
        objects.extend(cards.map(|o| o.id));
    }
    for o in own().filter(|o| cards_it_will_be(g, o).nth(1).is_some()) {
        let cards = |f: &Option<Filter>| {
            let f = f.as_ref();
            f.map_or(Vec::new(), |f| matching_as_cards(g, o, f, ctx))
        };
        let takes = takes.once_fed(o.id, exiling.iter().map(cards).collect());
        if !objects.contains(&o.id) && takes.ways().iter().any(|w| takes.met(w)) {
            objects.push(o.id);
        }
    }
    if objects.is_empty() {
        return None;
    }
    let ways = crate::mana_abilities::ways_to_feed(g, p, spend, reserve, &objects);
    // Whether the mana could be paid at all, before trying them.
    if ways.is_empty() || !payable_by(g, p, need, spend, reserve) {
        return None;
    }
    ways.into_iter().take(MAX_FED_WAYS).find_map(|first| {
        if put_elsewhere(g, p, first.object, MoveCause::Sacrifice) {
            return None;
        }
        let mut now = crate::mana_abilities::looking_ahead(g);
        crate::costs_export::untracked(|| {
            crate::mana_abilities::feed_first(&mut now, p, &first, reserve)
        })?;
        // What the cost taps or reveals must still be there.
        if !needs_met(&Takes::of(&now, p, parts, src, None, ctx).kept) {
            return None;
        }
        let mut spend = spend.clone();
        spend.fed.first = Some(first);
        spend_with_own_cards(&now, p, need, parts, src, chars, &spend, reserve, ctx)
    })
}

/// [`spend_with_fed_cards`] with permanents sacrificed only for their own mana.
#[allow(clippy::too_many_arguments)]
fn spend_with_own_cards(
    g: &Game,
    p: PlayerId,
    need: &ManaCost,
    parts: &[&CostPart],
    src: Option<ObjectId>,
    chars: &Characteristics,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    ctx: &Ctx,
) -> Option<SpendContext> {
    let takes = Takes::of(g, p, parts, src, Some(chars), ctx).with_alike_exiles_joined();
    // The context for the way `w` and how many permanents its payment sacrifices for their
    // own mana, `most` at most.
    let plan_exiling = |w: &Way, most: Option<usize>, evidence: &[ObjectId]| {
        let mut s = spend.clone();
        let needs = w.needs.iter().chain(&takes.others).chain(&takes.kept);
        s.cost_needs.extend(needs.cloned());
        if !evidence.is_empty() {
            s.cost_needs.push(removed(evidence, evidence.len()));
        }
        let fed = takes.exiles.iter().zip(&w.permanents);
        let fed = fed
            .filter(|(_, k)| **k > 0)
            .map(|(e, k)| (e.permanents.iter().map(|(o, _)| *o).collect(), *k));
        s.fed = FedToDelve {
            needed: fed.chain(w.whole.iter().map(|o| (vec![*o], 1))).collect(),
            most,
            ..spend.fed.clone()
        };
        let plan = plan_payment_by(g, p, need, &s, reserve)?;
        let sacrificed = plan.iter().filter(|(x, _)| x.sacrifices()).count();
        // (A plan with a mana ability that costs mana may not keep to `most`.)
        most.is_none_or(|m| sacrificed <= m)
            .then_some((sacrificed, s))
    };
    let plan = |w: &Way, most: Option<usize>| {
        let evidence = takes.sets_of_evidence(w);
        evidence.iter().find_map(|set| plan_exiling(w, most, set))
    };
    let ways = takes.ways().into_iter().filter(|w| takes.met(w));
    let (usual, feeding): (Vec<Way>, Vec<Way>) = ways.partition(|w| w.fed_by_mana() == 0);
    let mut usual = usual.iter();
    if let Some((_, s)) = usual.next().and_then(|w| plan(w, None)) {
        return Some(s);
    }
    // Whether the mana could be paid at all, before trying the other ways.
    if !payable_by(g, p, need, spend, reserve) {
        return None;
    }
    if let Some((_, s)) = usual.find_map(|w| plan(w, None)) {
        return Some(s);
    }
    let mut found = feeding.iter().find_map(|w| plan(w, None))?;
    while !spend.check_only && found.0 > 1 {
        let most = found.0 - 1;
        let mut ways = feeding.iter().filter(|w| w.fed_by_mana() <= most);
        let Some(fewer) = ways.find_map(|w| plan(w, Some(most))) else {
            break;
        };
        found = fewer;
    }
    Some(found.1)
}

/// `p`'s choice of the `n` objects `part` of a cost takes among `cands` as it's paid, the
/// parts `later` after it. Where some of those take cards from the graveyard
/// ([`judged_together`]) or could take one of `cands`, only what leaves them payable is
/// offered, and an answer that doesn't is completed by `p` among what does, as for objects
/// that must be chosen together (`target_groups::fit_together`): with Underworld Breach and
/// two other cards in the graveyard, the card discarded for Tormenting Voice is one that goes
/// there; for "Sacrifice a Swamp and a Forest" (Jarad, Golgari Lich Lord) with a Swamp and an
/// Overgrown Tomb, the Swamp is the Swamp.
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose(
    g: &mut Game,
    p: PlayerId,
    src: Option<ObjectId>,
    prompt: &str,
    part: &CostPart,
    filter: &Filter,
    cands: Vec<ObjectId>,
    n: u32,
    later: &[&CostPart],
    ctx: &Ctx,
) -> Vec<ObjectId> {
    if later.is_empty() {
        return choose_together(g, p, src, prompt, filter, cands, n, n, ctx);
    }
    let rest = Takes::of(g, p, later, src, None, ctx);
    if !later.iter().any(|c| judged_together(c)) && !rest.could_take(&cands) {
        return choose_together(g, p, src, prompt, filter, cands, n, n, ctx);
    }
    let exiling = later.iter().filter(|c| judged_together(c));
    let now = Feeder {
        pool: cands.clone(),
        count: n as usize,
        all: false,
        feeds: exiling
            .filter_map(|c| exiled_filter(c))
            .map(|f| fed(g, p, part, &cands, &anywhere(f), ctx))
            .collect(),
    };
    let payable = |v: &[ObjectId]| rest.once_chosen(&now, v).payable();
    choose_leaving(g, p, src, prompt, filter, cands, n, ctx, &payable)
}

/// `p`'s choice of the `n` objects a part of a cost takes among `cands`, which match `filter`:
/// what leaves the cost's other parts `payable`, as [`choose`] says.
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_leaving(
    g: &mut Game,
    p: PlayerId,
    src: Option<ObjectId>,
    prompt: &str,
    filter: &Filter,
    cands: Vec<ObjectId>,
    n: u32,
    ctx: &Ctx,
    payable: &dyn Fn(&[ObjectId]) -> bool,
) -> Vec<ObjectId> {
    let any = |g: &mut Game, cands: Vec<ObjectId>| {
        choose_together(g, p, src, prompt, filter, cands, n, n, ctx)
    };
    if !together_of(filter).is_empty() {
        return any(g, cands);
    }
    let fitting: Vec<ObjectId> = cands.iter().copied().filter(|c| payable(&[*c])).collect();
    if fitting.len() < n as usize {
        return any(g, cands);
    }
    let picked = any(g, fitting.clone());
    let fits =
        |_: &Game, v: &[Entity]| payable(&v.iter().filter_map(|e| e.object()).collect::<Vec<_>>());
    let ask = &mut |g: &mut Game, c: Vec<Entity>, lo: u32, hi: u32| {
        let objs = c.iter().filter_map(|e| e.object()).collect();
        entities(&g.ask_objects(p, src, prompt, objs, lo, hi))
    };
    complete_group(
        g,
        &fits,
        entities(&picked),
        &entities(&fitting),
        n as usize,
        ask,
    )
    .into_iter()
    .filter_map(|e| e.object())
    .collect()
}

/// `f` without its zone conditions ("... from your graveyard" names the zone the cards
/// will be in).
pub(crate) fn anywhere(f: &Filter) -> Filter {
    match f {
        Filter::And(v) => Filter::And(
            v.iter()
                .filter(|x| !matches!(x, Filter::InZone(_)))
                .map(anywhere)
                .collect(),
        ),
        f => f.clone(),
    }
}
