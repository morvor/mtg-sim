//! CR 702.51 Convoke: "For each colored mana in this spell's total cost, you may tap an
//! untapped creature of that color you control rather than pay that mana. For each
//! generic mana in this spell's total cost, you may tap an untapped creature you control
//! rather than pay that mana." (CR 702.51a). It isn't an additional or alternative cost:
//! it applies once the total cost is determined (CR 702.51b). A creature tapped this way
//! "convoked" the spell (CR 702.51c). Several instances are redundant (CR 702.51d): the
//! payment is offered once per spell.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::Illegal;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{CostNeed, ManaCost, ManaSymbol, SpendContext};
use crate::mana_abilities::price::{at_the_least, those_not_for_mana_first, Price};
use crate::object::Zone;
use crate::rule_statics::payment::CostOf;
use crate::types::*;
use smallvec::SmallVec;
use std::collections::BTreeSet;

/// `Filter::Custom`: a creature that convoked the spell (or the permanent it became)
/// whose cast information the context refers to ("each creature that convoked it").
pub const CONVOKED_IT: &str = "convoke:convoked it";
/// `Value::Custom`: the number of creatures that convoked it.
pub const CONVOKED_COUNT: &str = "convoke:number of creatures that convoked it";
/// `Effect::Custom`: "Each creature that convoked it connives." Each creature tapped to
/// pay for the spell connives (CR 702.51c, 701.50a), even one that has since left the
/// battlefield (its last known information is used, CR 701.50b), one at a time in APNAP
/// order (CR 701.50c).
pub const CONVOKERS_CONNIVE: &str = "convoke:each creature that convoked it connives";

/// One mana of the total cost that tapping a creature could pay instead: a colored symbol
/// (payable by a creature sharing one of its colors) or one generic mana.
#[derive(Clone, Copy, Debug)]
struct Slot {
    colors: Option<ColorSet>,
    symbol: ManaSymbol,
}

/// Splits a mana cost into slots convoke could pay (colored symbols first, then one per
/// generic mana) and the symbols it can't pay ({C}, {S}, ...).
fn slots(m: &ManaCost) -> (Vec<Slot>, Vec<ManaSymbol>) {
    let mut colored = Vec::new();
    let mut generic = Vec::new();
    let mut other = Vec::new();
    for s in &m.symbols {
        match *s {
            ManaSymbol::Generic(n) => generic.extend(std::iter::repeat_n(
                Slot {
                    colors: None,
                    symbol: ManaSymbol::Generic(1),
                },
                n as usize,
            )),
            // Mana of any type may pay it, but it's still a colored symbol (CR 609.4b): a
            // creature of one of its colors may pay it (CR 702.51a).
            ManaSymbol::PhyrexianAny(..)
            | ManaSymbol::AnyType(..)
            | ManaSymbol::Colored(_)
            | ManaSymbol::Hybrid(..)
            | ManaSymbol::Phyrexian(_)
            | ManaSymbol::PhyrexianHybrid(..)
            | ManaSymbol::TwoHybrid(_)
            | ManaSymbol::ColorlessHybrid(_) => colored.push(Slot {
                colors: Some(s.colors()),
                symbol: *s,
            }),
            o => other.push(o),
        }
    }
    colored.extend(generic);
    (colored, other)
}

fn can_fill(slot: &Slot, colors: ColorSet) -> bool {
    slot.colors.is_none_or(|c| c.intersects(colors))
}

/// Kuhn's augmenting-path matching of creatures (by their colors) to slots, first to the
/// colored ones: as many of them as possible are paid, and as many slots in all (a slot once
/// paid stays paid). Returns, for each creature, the slot it pays (if any).
fn matching(creatures: &[ColorSet], slots: &[Slot]) -> Vec<Option<usize>> {
    fn augment(
        k: usize,
        creatures: &[ColorSet],
        slots: &[Slot],
        seen: &mut [bool],
        slot_of: &mut [Option<usize>],
    ) -> bool {
        for j in 0..slots.len() {
            if seen[j] || !can_fill(&slots[j], creatures[k]) {
                continue;
            }
            seen[j] = true;
            if slot_of[j].is_none_or(|other| augment(other, creatures, slots, seen, slot_of)) {
                slot_of[j] = Some(k);
                return true;
            }
        }
        false
    }
    let mut slot_of: Vec<Option<usize>> = vec![None; slots.len()];
    let colored = slots.partition_point(|s| s.colors.is_some());
    for slots in [&slots[..colored], slots] {
        for k in 0..creatures.len() {
            if !slot_of.contains(&Some(k)) {
                let mut seen = vec![false; slots.len()];
                augment(k, creatures, slots, &mut seen, &mut slot_of);
            }
        }
    }
    let mut out = vec![None; creatures.len()];
    for (j, k) in slot_of.iter().enumerate() {
        if let Some(k) = k {
            out[*k] = Some(j);
        }
    }
    out
}

/// The mana cost made of the slots `sl` no creature pays in `assign`, and of `other`.
fn unpaid(sl: &[Slot], other: &[ManaSymbol], assign: &[Option<usize>]) -> ManaCost {
    let used: BTreeSet<usize> = assign.iter().flatten().copied().collect();
    let mut generic = 0u32;
    let mut symbols: SmallVec<[ManaSymbol; 6]> = SmallVec::new();
    for (j, s) in sl.iter().enumerate() {
        match (used.contains(&j), s.colors) {
            (true, _) => {}
            (false, None) => generic += 1,
            (false, Some(_)) => symbols.push(s.symbol),
        }
    }
    symbols.extend(other.iter().copied());
    if generic > 0 {
        symbols.insert(0, ManaSymbol::Generic(generic));
    }
    ManaCost {
        symbols,
        x_reduced: 0,
    }
}

/// The indices of `items`, those of alike ones together.
fn kinds<T>(items: &[T], alike: impl Fn(&T, &T) -> bool) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (j, x) in items.iter().enumerate() {
        match out.iter_mut().find(|v| alike(&items[v[0]], x)) {
            Some(v) => v.push(j),
            None => out.push(vec![j]),
        }
    }
    out
}

/// The ways to take `n` of the indices in `kinds`, those of a kind being alike: the first
/// `most` of them.
fn ways(kinds: &[Vec<usize>], n: usize, most: usize) -> Vec<Vec<usize>> {
    if kinds.iter().map(Vec::len).sum::<usize>() < n {
        return vec![];
    }
    let Some((kind, others)) = kinds.split_first() else {
        return vec![vec![]];
    };
    let mut out = Vec::new();
    for i in (0..=n.min(kind.len())).rev() {
        if out.len() == most {
            break;
        }
        for w in ways(others, n - i, most - out.len()) {
            out.push([&kind[..i], &w].concat());
        }
    }
    out
}

/// The mana costs that may be left after creatures with these colors pay what they can, each with
/// the slot each of them pays. Which mana a creature is tapped for is its controller's choice
/// ("For each colored mana in this spell's total cost, you may tap an untapped creature of that
/// color you control rather than pay that mana", CR 702.51a). Only ways that pay as many colored
/// symbols as possible are listed (mana that could pay one of those pays generic mana too), unless
/// `p` has mana that can't pay generic mana, or life may pay one of them: a black creature pays the
/// {1} of {1}{B/P}{B/P}, and 4 life the rest (CR 107.4f).
fn rests(
    g: &Game,
    p: PlayerId,
    m: &ManaCost,
    creatures: &[ColorSet],
) -> Vec<(ManaCost, Vec<Option<usize>>)> {
    let (sl, other) = slots(m);
    let assign = matching(creatures, &sl);
    let colored = |v: &[usize]| v.iter().filter(|j| sl[**j].colors.is_some()).count();
    let paid: Vec<usize> = assign.iter().flatten().copied().collect();
    let life_for = crate::payment_rules::life_for_mana(g, p);
    let life_pays = |s: &Slot| {
        s.symbol.is_phyrexian()
            || s.colors
                .is_some_and(|c| life_for.iter().any(|(l, _)| c.contains(*l)))
    };
    let least = if crate::mana_abilities::has_mana_not_for_generic(g, p) || sl.iter().any(life_pays)
    {
        0
    } else {
        colored(&paid)
    };
    let kinds = kinds(&sl, |a, b| a.symbol == b.symbol);
    let mut rests = vec![(unpaid(&sl, &other, &assign), assign)];
    for way in ways(&kinds, paid.len(), usize::MAX) {
        if colored(&way) < least {
            continue;
        }
        let taken: Vec<Slot> = way.iter().map(|j| sl[*j]).collect();
        let a = matching(creatures, &taken);
        if a.iter().flatten().count() < way.len() {
            continue;
        }
        let a: Vec<Option<usize>> = a.into_iter().map(|x| x.map(|x| way[x])).collect();
        let rest = unpaid(&sl, &other, &a);
        if rests.iter().all(|(r, _)| *r != rest) {
            rests.push((rest, a));
        }
    }
    rests
}

/// The mana costs that the creatures `p` could tap for convoke may leave of `m` ([`rests`]), each
/// with those tapped for it.
pub(super) fn may_leave(g: &Game, p: PlayerId, m: &ManaCost) -> Vec<(ManaCost, Vec<ObjectId>)> {
    let creatures = candidates(g, p);
    let rests = rests(g, p, m, &colors_of(g, &creatures)).into_iter();
    let tapped = |a: Vec<Option<usize>>| {
        let paying = creatures.iter().zip(a).filter(|(_, slot)| slot.is_some());
        paying.map(|(c, _)| *c).collect()
    };
    rests.map(|(rest, a)| (rest, tapped(a))).collect()
}

/// The mana cost left after creatures with these colors pay what they can, and the slot each of
/// them pays: of the [`rests`] there are, one that `payable` says can be paid, if there is one, so
/// that with a Plains and two Forests a white and green creature pays a {W} of {G/W}{G/W}{W}{W}.
/// `payable` is asked about each rest strictly first, then not ([`payable_once_tapped`]).
fn remaining(
    g: &Game,
    p: PlayerId,
    m: &ManaCost,
    creatures: &[ColorSet],
    payable: impl Fn(&ManaCost, &[Option<usize>], bool) -> bool,
) -> (ManaCost, Vec<Option<usize>>) {
    let mut rests = rests(g, p, m, creatures);
    // (With one rest there's nothing to choose, and no payment to plan.)
    let first = |strictly| rests.iter().position(|(r, a)| payable(r, a, strictly));
    let i = if rests.len() > 1 {
        first(true).or_else(|| first(false)).unwrap_or(0)
    } else {
        0
    };
    rests.swap_remove(i)
}

/// [`remaining`] for the creatures `ids`, tapped to pay part of the mana of `spell`'s total
/// cost `cost` ([`payable_once_tapped`]).
fn remaining_for(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    m: &ManaCost,
    ids: &[ObjectId],
) -> (ManaCost, Vec<Option<usize>>) {
    remaining(g, p, m, &colors_of(g, ids), |rest, assign, strictly| {
        let tapped: Vec<ObjectId> = ids
            .iter()
            .zip(assign)
            .filter(|(_, a)| a.is_some())
            .map(|(c, _)| *c)
            .collect();
        let mut c = cost.clone();
        c.mana = Some(rest.clone());
        payable_once_tapped(g, p, spell, &c, &tapped, KeywordKind::Convoke, strictly)
    })
}

/// Untapped creatures `p` controls, which could be tapped for convoke.
fn candidates(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    g.permanents()
        .filter(|o| o.controller == p && o.is_creature() && !o.tapped)
        .map(|o| o.id)
        .collect()
}

fn colors_of(g: &Game, ids: &[ObjectId]) -> Vec<ColorSet> {
    ids.iter().map(|c| g.obj(*c).chars.colors).collect()
}

/// Whether the total cost `cost` of `spell` could still be paid once the permanents
/// `tapped` are tapped for it with the keyword `by` (convoke, improvise): they're tapped as
/// the total cost is paid, after the mana abilities are activated (CR 601.2g–h), so no mana
/// ability taps, sacrifices or exiles them first (`Game::paid_otherwise`), and the cost's
/// other parts ("As an additional cost to cast this spell, sacrifice a creature.") must still
/// be paid. `strictly`: as the casting pays, with mana that may be spent on the spell, and
/// with what gives it `by` kept even if nothing is tapped ([`super::spend_context`]).
/// Otherwise restrictions on mana are ignored, as in the check whether the spell can be cast
/// (register `castability-is-optimistic`): the permission it's cast with may allow more. (With what
/// the keywords that pay after `by` could pay, if it counts on them:
/// [`super::left_by_those_after`].)
pub(crate) fn payable_once_tapped(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    tapped: &[ObjectId],
    by: KeywordKind,
    strictly: bool,
) -> bool {
    price_once_tapped(g, p, spell, cost, tapped, by, strictly, false).is_some()
}

/// [`payable_once_tapped`], and what the payment then planned costs, if it's `priced` (and judged
/// `strictly`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn price_once_tapped(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    tapped: &[ObjectId],
    by: KeywordKind,
    strictly: bool,
    priced: bool,
) -> Option<Price> {
    let chars = g.obj(spell).chars.clone();
    let mut h;
    let mut g = g;
    if !tapped.is_empty() {
        h = g.clone();
        for c in tapped {
            h.objects[c.0 as usize].tapped = true;
        }
        h.paid_otherwise.extend_from_slice(tapped);
        g = &h;
    }
    let mut ctx = Ctx::new(Some(spell), p);
    ctx.cost_of = Some(CostOf::Spell);
    let payable = |rest: &Cost, taken: &[CostNeed]| {
        // (What's tapped pays mana: mana abilities may be activated for their life alone.)
        let mana_paid_otherwise = !tapped.is_empty() || rest.mana != cost.mana;
        let terms = SpendContext {
            mana_paid_otherwise,
            ..Default::default()
        };
        if !g.can_pay_cost_optimistic_spending(p, rest, Some(spell), &chars, &ctx, terms, false) {
            return None;
        }
        let Some(m) = rest.mana.as_ref().filter(|_| strictly) else {
            return Some(Price::default());
        };
        let method = super::cast_method(g, spell);
        let spend = SpendContext {
            mana_paid_otherwise,
            any_payment: !priced,
            ..super::spend_context(g, p, spell, &chars, &method, cost, by)
        };
        let (plan, spend) = super::plan_leaving(g, p, spell, cost, m, &spend, by, taken.to_vec())?;
        Some(Price::of(g, p, &plan, &spend))
    };
    let rests = super::left_by_those_after(g, p, spell, cost);
    let mut prices = rests
        .iter()
        .filter_map(|(rest, taken)| payable(rest, taken));
    let price = match priced {
        true => prices.min(),
        false => prices.next(),
    };
    price.map(|price| price.with_tapped(g, tapped))
}

/// Whether the mana `p` has and the permanents `tapped`, which could be tapped rather than pay one
/// mana each, could be enough for `cost`, of `spell`, with what the keywords that pay after the one
/// choosing now could pay ([`super::left_by_those_after`]).
pub(crate) fn could_be_enough(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    tapped: &[ObjectId],
) -> bool {
    // (The first is what the most of them leaves.)
    let (rest, _) = super::left_by_those_after(g, p, spell, cost).swap_remove(0);
    let enough = |m| crate::mana_abilities::could_be_enough(g, p, m, tapped);
    rest.mana.as_ref().is_none_or(enough)
}

/// The most sets of permanents a default choice tries when its usual order doesn't leave a
/// payable rest ([`sets`]): all of them for up to seven permanents.
const MAX_SETS: usize = 200;

/// The sets of 1 to `n` of the permanents `ids`, the largest first and alike ones (with the same
/// name, colors, power, counters and number of abilities) taken as the same, the first of them
/// first: the first [`MAX_SETS`] sets.
pub(crate) fn sets<'a>(
    g: &Game,
    ids: &'a [ObjectId],
    n: usize,
) -> impl Iterator<Item = Vec<ObjectId>> + 'a {
    let kinds = kinds(ids, |a, b| {
        let (x, y) = (g.obj(*a), g.obj(*b));
        x.chars.name == y.chars.name
            && x.chars.colors == y.chars.colors
            && x.chars.abilities.len() == y.chars.abilities.len()
            && x.power() == y.power()
            && x.counters == y.counters
    });
    let sizes = (1..=n).rev();
    sizes
        .flat_map(move |n| ways(&kinds, n, MAX_SETS))
        .take(MAX_SETS)
        .map(|way| way.iter().map(|i| ids[*i]).collect())
}

/// The default choice: no creatures if permanents tapped for mana pay all of it; else creatures
/// (first those that couldn't be tapped for mana now, as one that came under its controller's
/// control this turn can't), as many as have the rest of the total cost `cost` paid at the lowest
/// price ([`at_the_least`], [`price_once_tapped`], `strictly` or not), or as many as leave one that
/// can be paid. `Err` if there's none: all the creatures that pay something.
fn default_choice(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    cands: &[ObjectId],
    strictly: bool,
) -> Result<Vec<ObjectId>, Vec<ObjectId>> {
    let Some(m) = cost.mana.as_ref() else {
        return Ok(vec![]);
    };
    let payable = |g: &Game, rest: &ManaCost, tapped: &[ObjectId]| {
        let mut c = cost.clone();
        c.mana = Some(rest.clone());
        price_once_tapped(
            g,
            p,
            spell,
            &c,
            tapped,
            KeywordKind::Convoke,
            strictly,
            true,
        )
    };
    let none = payable(g, m, &[]);
    if none.is_some_and(|price| price.only_taps()) {
        return Ok(vec![]);
    }
    let mut order = cands.to_vec();
    those_not_for_mana_first(g, p, &mut order);
    // Without enough of them for any choice, none is tried.
    if !could_be_enough(g, p, spell, cost, cands) {
        let assign = matching(&colors_of(g, &order), &slots(m).0);
        let paying = order.iter().zip(assign).filter(|(_, a)| a.is_some());
        return Err(paying.map(|(c, _)| *c).collect());
    }
    // One creature more each time, and what's left to pay with them tapped.
    let most = slots(m).0.len();
    let mut chosen: Vec<ObjectId> = Vec::new();
    let mut ways = vec![(m.clone(), Vec::new())];
    for c in &order {
        if chosen.len() == most {
            break;
        }
        chosen.push(*c);
        let (rest, assign) = remaining_for(g, p, spell, cost, m, &chosen);
        // Only creatures that pay something are worth tapping.
        match assign.iter().all(|a| a.is_some()) {
            true => ways.push((rest, chosen.clone())),
            false => drop(chosen.pop()),
        }
    }
    let tapping = |g: &Game, i: usize| {
        let (rest, chosen) = &ways[i];
        let price = if i == 0 {
            none
        } else {
            payable(g, rest, chosen)
        };
        Some((chosen.clone(), price?))
    };
    if let Some(set) = at_the_least(g, p, ways.len(), tapping) {
        return Ok(set);
    }
    if g.special.short_search {
        return Err(chosen);
    }
    // Tapping all of these doesn't leave a payable rest: mana abilities need some of them
    // (Ashnod's Altar sacrificing a white creature for {2} while two red ones convoke
    // {R}{R}). Leave out as few as possible, or tap others in their place (Llanowar Elves for
    // {G}, and Utopia Tree makes the {W}).
    let most = order.len().min(most);
    let fewer = sets(g, &chosen, chosen.len().saturating_sub(1));
    let sets: Vec<Vec<ObjectId>> = fewer.chain(sets(g, &order, most)).collect();
    let each = |g: &Game, i: usize| {
        let (rest, assign) = remaining_for(g, p, spell, cost, m, &sets[i]);
        match assign.iter().all(|a| a.is_some()) {
            true => Some((sets[i].clone(), payable(g, &rest, &sets[i])?)),
            false => None,
        }
    };
    at_the_least(g, p, sets.len(), each).ok_or(chosen)
}

pub struct Convoke;

impl KeywordRules for Convoke {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Convoke]
    }

    fn pays_as_cost_is_paid(&self) -> bool {
        true
    }

    fn pay_mana_otherwise(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        _kw: &Keyword,
        cost: &mut Cost,
    ) -> Result<(), Illegal> {
        let Some(m) = cost.mana.clone() else {
            return Ok(());
        };
        let (sl, other) = slots(&m);
        let cands = candidates(g, p);
        if sl.is_empty() || cands.is_empty() {
            return Ok(());
        }
        let entities: Vec<Entity> = cands.iter().map(|c| Entity::Object(*c)).collect();
        let max = sl.len().min(cands.len()) as u32;
        let chosen: Vec<ObjectId> = match g.ask(
            p,
            Decision::ChooseEntities {
                source: Some(spell),
                prompt: "Tap creatures to convoke".into(),
                candidates: entities.clone(),
                min: 0,
                max,
            },
        ) {
            Answer::Entities(v)
                if v.len() as u32 <= max
                    && v.iter().all(|e| entities.contains(e))
                    && v.iter().collect::<BTreeSet<_>>().len() == v.len() =>
            {
                v.iter().filter_map(|e| e.object()).collect()
            }
            _ => {
                let choice = |strictly| default_choice(g, p, spell, cost, &cands, strictly);
                choice(true)
                    .or_else(|all| match g.special.short_search {
                        true => Err(all),
                        false => choice(false),
                    })
                    .unwrap_or_else(|all| all)
            }
        };
        if chosen.is_empty() {
            return Ok(());
        }
        // Tap each chosen creature that pays part of the cost (CR 601.2h).
        let (_, mut assign) = remaining_for(g, p, spell, cost, &m, &chosen);
        let mut convoked = Vec::new();
        for (c, slot) in chosen.iter().zip(&mut assign) {
            if slot.is_some() && g.obj(*c).zone == Zone::Battlefield && g.tap(*c) {
                convoked.push(*c);
            } else {
                *slot = None;
            }
        }
        cost.mana = Some(unpaid(&sl, &other, &assign));
        g.log(|g| {
            format!(
                "{p} taps {} creature(s) to convoke {}",
                convoked.len(),
                g.describe(spell)
            )
        });
        if let Some(si) = g.objects[spell.0 as usize].stack.as_mut() {
            si.cast.convoked.extend(convoked);
        }
        Ok(())
    }

    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        chars: &crate::object::Characteristics,
        _kw: &Keyword,
        _method: &crate::object::CastMethod,
        cost: &mut Cost,
    ) {
        let Some(m) = cost.mana.clone() else {
            return;
        };
        let cands = candidates(g, p);
        if !cands.is_empty() {
            let payable = |rest: &ManaCost, _: &[Option<usize>], strictly: bool| {
                let mut c = cost.clone();
                c.mana = Some(rest.clone());
                !strictly && g.can_pay_cost_optimistic(p, &c, Some(card), chars)
            };
            cost.mana = Some(remaining(g, p, &m, &colors_of(g, &cands), payable).0);
        }
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != CONVOKERS_CONNIVE {
            return false;
        }
        let mut remaining: Vec<ObjectId> = g
            .cast_info(ctx)
            .map(|c| c.convoked.iter().copied().collect())
            .unwrap_or_default();
        while let Some(obj) = crate::kwa::next_in_apnap_order(
            g,
            &mut remaining,
            ctx.source,
            "Choose which connives next",
        ) {
            crate::kwa::connive::connive(g, obj, 1, ctx.source);
        }
        true
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        (name == CONVOKED_IT).then(|| g.cast_info(ctx).is_some_and(|c| c.convoked.contains(&id)))
    }

    fn custom_value(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<i64> {
        (name == CONVOKED_COUNT).then(|| g.cast_info(ctx).map_or(0, |c| c.convoked.len() as i64))
    }
}

inventory::submit! { KeywordRegistration(&Convoke) }
