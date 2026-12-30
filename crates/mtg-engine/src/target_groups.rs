//! Requirements on the targets of one instance of the word "target" taken together
//! (`TargetSpec::together`): "up to two target cards from a single graveyard", "two target
//! cards from an opponent's graveyard" (one opponent's graveyard), "two target creature
//! cards that share a creature type", "any number of target tapped creatures with
//! different controllers", "any number of target creatures with equal toughness", "up to
//! two target creatures with total mana value 6 or less"; and requirements between the
//! targets of two instances ("another target creature with the same controller",
//! `TargetSpec::related_to`).
//!
//! The requirement is part of what makes the chosen targets legal: it's checked as
//! targets are chosen (CR 601.2c) — a spell or ability can't be put on the stack unless
//! a group of the required size exists — and again as the spell or ability resolves
//! (CR 608.2b), where targets that no longer have the relationship are all illegal. Which
//! targets are compared on resolution depends on the relationship (see
//! [`holds_on_resolution`]): of two cards that share a creature type, one that has left its
//! zone is compared using its last known information, so the one still in the graveyard
//! is returned as long as it has a creature type the other had as it left; targets that
//! must have equal toughness or a total mana value or power are compared among the
//! targets that are still legal.

use crate::ability::{Filter, TargetGroup, TargetSpec};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::{Characteristics, ChosenMode, GameObject};
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet};

fn creature_types(c: &Characteristics) -> impl Iterator<Item = &Subtype> {
    c.subtypes.iter().filter(|s| is_creature_type(s))
}

fn objects<'a>(g: &'a Game, targets: &[Entity]) -> Vec<&'a GameObject> {
    targets
        .iter()
        .filter_map(|e| e.object())
        .map(|o| g.obj(o))
        .collect()
}

/// Whether every two of them have the relationship `pair`.
fn pairwise(objs: &[&GameObject], pair: impl Fn(&GameObject, &GameObject) -> bool) -> bool {
    objs.iter()
        .enumerate()
        .all(|(i, a)| objs.iter().skip(i + 1).all(|b| pair(a, b)))
}

/// The value a "total ... N or less" relationship adds up, for one object (last known
/// information for one that left its zone).
fn stat(g: &Game, group: &TargetGroup, o: &GameObject) -> i64 {
    match group {
        TargetGroup::TotalAtMost(stat, _)
        | TargetGroup::TotalAtLeast(stat, _)
        | TargetGroup::TotalExactly(stat, _) => {
            crate::relational::total(g, *stat, &[Entity::Object(o.id)])
        }
        TargetGroup::ManaSymbolsAmong(c, _) => mana_symbols(o, *c),
        _ => 0,
    }
}

/// Whether each object can stand for a different card type it has.
fn one_per_card_type(objs: &[&GameObject]) -> bool {
    // The sets of types the objects so far can use up.
    let mut used = BTreeSet::from([0u16]);
    for o in objs {
        let types = || o.chars.card_types.iter().map(|t| CardTypeSet::single(t).0);
        used = used
            .iter()
            .flat_map(|u| types().filter(move |t| u & t == 0).map(move |t| u | t))
            .collect();
    }
    !used.is_empty()
}

/// The card types something can stand for, each with how much that's preferred.
type TypeChoices = Vec<(CardType, u32)>;

/// How much standing for the same type as before is preferred: over any number of others.
const KEPT: u32 = 100;

/// The card types `o` can stand for: `kept`, the one it stood for, is preferred, then those
/// printed on it (its controller would rather not rely on an effect that may end).
fn type_choices(o: &GameObject, kept: Option<CardType>) -> TypeChoices {
    let preferred = |t| match kept {
        Some(k) if k == t => KEPT,
        _ => u32::from(o.base.is(t)),
    };
    o.chars
        .card_types
        .iter()
        .map(|t| (t, preferred(t)))
        .collect()
}

/// A different card type for each, the most preferred ones in total (then for the earlier
/// ones), if there are such types.
fn different_types(choices: &[TypeChoices]) -> Option<Vec<CardType>> {
    // For each set of types the choices so far can use up: the best way to do it, by how
    // much it's preferred (in total, then each).
    type Way = ((u32, Vec<u32>), Vec<CardType>);
    let mut ways: BTreeMap<u16, Way> = BTreeMap::from([(0, Way::default())]);
    for types in choices {
        let mut next: BTreeMap<u16, Way> = BTreeMap::new();
        for (used, ((total, each), chosen)) in &ways {
            for (t, preferred) in types {
                let bit = CardTypeSet::single(*t).0;
                if used & bit != 0 {
                    continue;
                }
                let mut way = ((total + preferred, each.clone()), chosen.clone());
                way.0 .1.push(*preferred);
                way.1.push(*t);
                let best = next.entry(used | bit).or_insert_with(|| way.clone());
                if best.0 < way.0 {
                    *best = way;
                }
            }
        }
        ways = next;
    }
    ways.into_values()
        .reduce(|a, b| if a.0 < b.0 { b } else { a })
        .map(|(_, types)| types)
}

/// The card type each target was chosen for, per slot of `specs`, for slots with one
/// target for each card type (`ChosenMode::target_types`); empty if there's no such slot.
/// If the targets could stand for card types in several ways, the engine takes one with as
/// many types printed on the cards as possible (register
/// `card-type-target-judged-by-its-type`).
///
/// `before`: the targets these were changed from (CR 115.7). A target that stays also
/// stands for the type it stood for, even one it no longer has (it stays illegal), unless
/// the new targets need that type (CR 115.7e: only the final set of targets is evaluated).
/// A slot whose targets can't all stand for different types has none.
pub fn target_types(
    g: &Game,
    specs: &[TargetSpec],
    targets: &[Vec<Entity>],
    before: Option<&ChosenMode>,
) -> Vec<Vec<CardType>> {
    let per_type = |s: &TargetSpec| matches!(s.together, Some(TargetGroup::OnePerCardType));
    if !specs.iter().any(per_type) {
        return vec![];
    }
    // The type the target at `slot`, `pos` stood for, if it's the same one.
    let kept = |slot: usize, pos: usize| -> Option<CardType> {
        let b = before?;
        let same = b.targets.get(slot)?.get(pos)? == targets.get(slot)?.get(pos)?;
        same.then(|| b.target_types.get(slot)?.get(pos).copied())?
    };
    let types_of = |slot: usize, v: &[Entity]| -> Option<Vec<CardType>> {
        let mut choices = Vec::new();
        for (pos, e) in v.iter().enumerate() {
            let o = g.obj(e.object()?);
            let kept = kept(slot, pos);
            let mut types = type_choices(o, kept);
            types.extend(kept.filter(|t| !o.is(*t)).map(|t| (t, KEPT)));
            choices.push(types);
        }
        different_types(&choices)
    };
    targets
        .iter()
        .enumerate()
        .map(|(i, v)| match specs.get(i) {
            Some(s) if per_type(s) => types_of(i, v).unwrap_or_default(),
            _ => vec![],
        })
        .collect()
}

/// Whether the target `e` still has the card type it was chosen for (`of`), if it was
/// chosen for one. Each such target has its own requirement, so one that no longer meets
/// it is illegal alone (CR 608.2b).
pub fn has_its_card_type(g: &Game, e: Entity, of: Option<CardType>) -> bool {
    match (of, e.object()) {
        (Some(t), Some(o)) => g.obj(o).is(t),
        _ => true,
    }
}

/// Whether these targets, taken together, have the relationship. Objects that left their
/// zone are compared using their last known information.
pub fn group_ok(g: &Game, group: &TargetGroup, targets: &[Entity], ctx: &Ctx) -> bool {
    let objs = objects(g, targets);
    let every = crate::kw::changeling::every_creature_type;
    match group {
        TargetGroup::SameOwner => objs.iter().all(|o| o.owner == objs[0].owner),
        TargetGroup::SameController => objs.iter().all(|o| o.controller == objs[0].controller),
        TargetGroup::DifferentControllers => pairwise(&objs, |a, b| a.controller != b.controller),
        // CR 201.2b: each has a name, and no two have a name in common.
        TargetGroup::DifferentNames => {
            objs.iter().all(|o| o.chars.has_a_name())
                && pairwise(&objs, |a, b| !a.chars.shares_name_with(&b.chars))
        }
        TargetGroup::DifferentManaValues => {
            pairwise(&objs, |a, b| g.mana_value_of(a.id) != g.mana_value_of(b.id))
        }
        TargetGroup::DifferentPowers => pairwise(&objs, |a, b| a.power() != b.power()),
        TargetGroup::EqualToughness => objs.iter().all(|o| o.toughness() == objs[0].toughness()),
        TargetGroup::OnePerCardType => one_per_card_type(&objs),
        // CR 601.2c: "with total mana value 6 or less" limits even a single object.
        TargetGroup::TotalAtMost(stat, n) => {
            crate::relational::total(g, *stat, targets) <= g.eval_value(n, ctx)
        }
        TargetGroup::TotalAtLeast(stat, n) => {
            crate::relational::total(g, *stat, targets) >= g.eval_value(n, ctx)
        }
        TargetGroup::TotalExactly(stat, n) => {
            crate::relational::total(g, *stat, targets) == g.eval_value(n, ctx)
        }
        // CR 107.4a, 107.4e: the mana symbols of the color among their mana costs.
        TargetGroup::ManaSymbolsAmong(c, n) => {
            objs.iter().map(|o| mana_symbols(o, *c)).sum::<i64>() >= g.eval_value(n, ctx)
        }
        // CR 201.2a: a name all of them have.
        TargetGroup::SameName => match objs.first() {
            None => true,
            Some(first) => {
                first
                    .chars
                    .names()
                    .any(|n| objs.iter().all(|o| o.chars.has_name(n)))
                    || (objs.len() == 1 && first.chars.has_a_name())
                    || objs.iter().all(|o| o.chars.all_creature_names)
            }
        },
        TargetGroup::ShareColor => {
            objs.len() < 2
                || objs[0]
                    .chars
                    .colors
                    .iter()
                    .any(|c| objs.iter().all(|o| o.chars.colors.contains(c)))
        }
        // CR 205.2a: the card types among them.
        TargetGroup::CardTypesAmong(n) => {
            let mut types = Vec::new();
            for o in &objs {
                for t in o.chars.card_types.iter() {
                    if !types.contains(&t) {
                        types.push(t);
                    }
                }
            }
            types.len() as i64 >= g.eval_value(n, ctx)
        }
        TargetGroup::ShareCreatureType => {
            if objs.len() < 2 {
                return true;
            }
            let fixed: Vec<&Characteristics> = objs
                .iter()
                .map(|o| &o.chars)
                .filter(|c| !every(c))
                .collect();
            match fixed.first() {
                // Each of them is every creature type.
                None => true,
                // The others are every creature type, so they have any type these have.
                Some(first) => {
                    creature_types(first).any(|t| fixed.iter().all(|c| c.has_subtype(t)))
                }
            }
        }
        TargetGroup::ShareNoCreatureType => pairwise(&objs, |a, b| {
            let (a, b) = (&a.chars, &b.chars);
            let a_any = every(a) || creature_types(a).next().is_some();
            let b_any = every(b) || creature_types(b).next().is_some();
            !((every(a) && b_any)
                || (every(b) && a_any)
                || creature_types(a).any(|t| b.has_subtype(t)))
        }),
        TargetGroup::ShareCardType => {
            objs.len() < 2
                || objs[0]
                    .chars
                    .card_types
                    .iter()
                    .any(|t| objs.iter().all(|o| o.chars.is(t)))
        }
        TargetGroup::ShareCardTypeAmong(types) => {
            objs.len() < 2 || types.iter().any(|t| objs.iter().all(|o| o.chars.is(*t)))
        }
        TargetGroup::ShareLandType => {
            let land_types = |c: &Characteristics| -> Vec<String> {
                c.subtypes
                    .iter()
                    .map(|t| t.to_string())
                    .filter(|t| crate::types::is_land_type(t))
                    .collect()
            };
            objs.len() < 2
                || land_types(&objs[0].chars)
                    .iter()
                    .any(|t| objs.iter().all(|o| land_types(&o.chars).contains(t)))
        }
        TargetGroup::SharePermanentType => {
            objs.len() < 2
                || objs[0]
                    .chars
                    .card_types
                    .iter()
                    .filter(|t| t.is_permanent_type())
                    .any(|t| objs.iter().all(|o| o.chars.is(t)))
        }
    }
}

/// Whether the targets of one instance of the word "target" still have the relationship
/// as the spell or ability resolves (CR 608.2b). `all` are the targets chosen and
/// `legal` those of them that are still legal on their own. Targets that must share a
/// type, be in one graveyard or be controlled by the same or by different players are
/// compared including the ones that are now illegal, by their last known information if
/// they left their zone (Raise the Draugr; Run Away Together: "can still determine its
/// controller only to check whether the other creature is a legal target"; register
/// `dependent-target-checked-against-an-illegal-target`); the others are compared among
/// the legal targets only ("the legal targets no longer all have equal toughness",
/// V.A.T.S.).
pub fn holds_on_resolution(
    g: &Game,
    group: &TargetGroup,
    all: &[Entity],
    legal: &[Entity],
    ctx: &Ctx,
) -> bool {
    match group {
        TargetGroup::SameOwner
        | TargetGroup::SameController
        | TargetGroup::ShareCreatureType
        | TargetGroup::ShareNoCreatureType
        | TargetGroup::ShareCardType
        | TargetGroup::ShareCardTypeAmong(_)
        | TargetGroup::SharePermanentType
        | TargetGroup::SameName
        | TargetGroup::ShareColor
        | TargetGroup::ShareLandType
        | TargetGroup::DifferentControllers => group_ok(g, group, all, ctx),
        TargetGroup::DifferentNames
        | TargetGroup::DifferentManaValues
        | TargetGroup::DifferentPowers
        | TargetGroup::EqualToughness
        | TargetGroup::TotalAtMost(..)
        | TargetGroup::TotalAtLeast(..)
        | TargetGroup::TotalExactly(..)
        | TargetGroup::ManaSymbolsAmong(..)
        | TargetGroup::CardTypesAmong(_) => group_ok(g, group, legal, ctx),
        // Each target was chosen for its own card type (see [`has_its_card_type`]).
        TargetGroup::OnePerCardType => true,
    }
}

/// A group of `n` of the candidates that has the relationship, if there is one.
pub fn find_group(
    g: &Game,
    group: &TargetGroup,
    cands: &[Entity],
    n: usize,
    ctx: &Ctx,
) -> Option<Vec<Entity>> {
    if n == 0 {
        return group_ok(g, group, &[], ctx).then(Vec::new);
    }
    if cands.len() < n {
        return None;
    }
    // A total is largest with the largest values.
    if matches!(
        group,
        TargetGroup::TotalAtLeast(..) | TargetGroup::ManaSymbolsAmong(..)
    ) {
        let mut v: Vec<Entity> = cands.to_vec();
        v.sort_by_key(|e| -e.object().map_or(0, |o| stat(g, group, g.obj(o))));
        v.truncate(n);
        return group_ok(g, group, &v, ctx).then_some(v);
    }
    // A total is smallest with the smallest values (a value may be negative, so partial
    // totals don't rule anything out).
    if matches!(group, TargetGroup::TotalAtMost(..)) {
        let mut v: Vec<Entity> = cands.to_vec();
        v.sort_by_key(|e| e.object().map_or(0, |o| stat(g, group, g.obj(o))));
        v.truncate(n);
        return group_ok(g, group, &v, ctx).then_some(v);
    }
    if let TargetGroup::CardTypesAmong(types) = group {
        return with_card_types(g, g.eval_value(types, ctx), &[], cands, n);
    }
    // The other relationships hold for every part of a group that has them.
    let mut chosen = Vec::new();
    let mut budget = 10_000u32;
    let whole = is_whole_only(group);
    search(
        &|v: &[Entity]| (whole && v.len() < n) || group_ok(g, group, v, ctx),
        cands,
        n,
        &mut chosen,
        &mut budget,
    )
    .then_some(chosen)
}

/// Whether only a whole group needs to have the relationship (a total that must be
/// reached, card types among them), not each part of it.
fn is_whole_only(group: &TargetGroup) -> bool {
    matches!(
        group,
        TargetGroup::TotalAtLeast(..)
            | TargetGroup::CardTypesAmong(_)
            | TargetGroup::ManaSymbolsAmong(..)
            | TargetGroup::TotalExactly(..)
    )
}

/// `n` objects that begin with `prefix`, the others taken from the candidates, with `types` or
/// more card types among them, if there are: the fewest that have so many (each a set of card
/// types the others leave to it, the first candidate with that set), then the first others.
fn with_card_types(
    g: &Game,
    types: i64,
    prefix: &[Entity],
    cands: &[Entity],
    n: usize,
) -> Option<Vec<Entity>> {
    let of = |e: &Entity| e.object().map_or(0, |o| g.obj(o).chars.card_types.0);
    let rest: Vec<Entity> = cands
        .iter()
        .copied()
        .filter(|c| !prefix.contains(c))
        .collect();
    let more = n.checked_sub(prefix.len())?;
    if rest.len() < more {
        return None;
    }
    // The first candidate with each set of card types.
    let mut sets: Vec<(u16, usize)> = Vec::new();
    for (i, e) in rest.iter().enumerate() {
        if sets.iter().all(|(s, _)| *s != of(e)) {
            sets.push((of(e), i));
        }
    }
    let enough = |s: u16| i64::from(s.count_ones()) >= types;
    let start = prefix.iter().fold(0, |s, e| s | of(e));
    let mut seen = BTreeSet::from([start]);
    // The sets of card types that `k` candidates add up to, with the candidates.
    let mut ways: Vec<(u16, Vec<usize>)> = vec![(start, vec![])];
    let mut picked = loop {
        if let Some((_, way)) = ways.iter().find(|(s, _)| enough(*s)) {
            break way.clone();
        }
        let mut next = Vec::new();
        for (s, way) in &ways {
            for (t, i) in &sets {
                if way.len() < more && seen.insert(s | t) {
                    next.push((s | t, [&way[..], &[*i]].concat()));
                }
            }
        }
        if next.is_empty() {
            return None;
        }
        ways = next;
    };
    let others = (0..rest.len()).filter(|i| !picked.contains(i));
    let others: Vec<usize> = others.take(more - picked.len()).collect();
    picked.extend(others);
    picked.sort_unstable();
    let picked = picked.iter().map(|i| rest[*i]);
    Some(prefix.iter().copied().chain(picked).collect())
}

/// The mana symbols of color `c` in an object's mana cost (CR 107.4a: a hybrid or
/// Phyrexian symbol of the color is one, CR 107.4e).
fn mana_symbols(o: &GameObject, c: Color) -> i64 {
    o.chars.mana_cost.as_ref().map_or(0, |m| {
        m.symbols.iter().filter(|s| s.colors().contains(c)).count() as i64
    })
}

/// A group of `n` of the candidates for which `ok` holds of every part (in candidate
/// order), searched depth first. Bounded: large candidate sets give up rather than search
/// exponentially.
fn search(
    ok: &dyn Fn(&[Entity]) -> bool,
    cands: &[Entity],
    n: usize,
    chosen: &mut Vec<Entity>,
    budget: &mut u32,
) -> bool {
    if chosen.len() == n {
        return true;
    }
    for (i, c) in cands.iter().enumerate() {
        if *budget == 0 {
            return false;
        }
        *budget -= 1;
        chosen.push(*c);
        if ok(chosen) && search(ok, &cands[i + 1..], n, chosen, budget) {
            return true;
        }
        chosen.pop();
    }
    false
}

/// Keeps the candidates that some choice of `min` to `max` of them with the relationship
/// includes. The others can't be chosen whatever else is, so they aren't offered: with
/// "up to three target creature cards with total mana value 3 or less", a card with mana
/// value 4 isn't an appropriate target (CR 601.2c).
pub fn retain_choosable(
    g: &Game,
    group: &TargetGroup,
    cands: &mut Vec<Entity>,
    min: usize,
    max: usize,
    ctx: &Ctx,
) {
    let all = cands.clone();
    cands.retain(|c| can_include(g, group, &[*c], &all, (min, max), ctx));
}

/// Keeps the candidates that some choice of `min` to `max` of them with the relationship
/// includes together with one of `needed`, if there is such a choice: an effect says that one of
/// those must be chosen as a target if able (CR 601.2c, `must_target`), so with "two target
/// creatures controlled by the same player" and a Flagbearer that isn't alone, another player's
/// creature can't be chosen.
pub fn retain_choosable_with(
    g: &Game,
    group: &TargetGroup,
    cands: &mut Vec<Entity>,
    needed: &[Entity],
    (min, max): (usize, usize),
    ctx: &Ctx,
) {
    let goes = |c: &&Entity| {
        needed.iter().any(|n| {
            let both = [*n, **c];
            let both = if n == *c { &both[..1] } else { &both[..] };
            can_include(g, group, both, cands, (min, max), ctx)
        })
    };
    let kept: Vec<Entity> = cands.iter().filter(goes).copied().collect();
    if !kept.is_empty() {
        *cands = kept;
    }
}

/// Whether some `min` to `max` of the candidates, all of `with` among them, have the
/// relationship (yes if there are too many choices to tell).
fn can_include(
    g: &Game,
    group: &TargetGroup,
    with: &[Entity],
    cands: &[Entity],
    (min, max): (usize, usize),
    ctx: &Ctx,
) -> bool {
    let (least, most) = (min.max(with.len()), max.min(cands.len()));
    if least > most {
        return false;
    }
    let others = cands.iter().copied().filter(|x| !with.contains(x));
    let others: Vec<Entity> = others.collect();
    let value = |e: &Entity| e.object().map_or(0, |o| stat(g, group, g.obj(o)));
    let own: i64 = with.iter().map(value).sum();
    // The lowest total with them (`sign` 1): the lowest values, past `least` only those that
    // lower it (a power can be negative, CR 107.1b). The highest, with the signs changed
    // (`sign` -1).
    let extreme = |sign: i64| {
        let mut v: Vec<i64> = others.iter().map(|e| sign * value(e)).collect();
        v.sort_unstable();
        let (needed, more) = v[..most - with.len()].split_at(least - with.len());
        let more = more.iter().filter(|x| **x < 0);
        own + sign * needed.iter().chain(more).sum::<i64>()
    };
    match group {
        TargetGroup::TotalAtMost(_, n) => extreme(1) <= g.eval_value(n, ctx),
        TargetGroup::TotalAtLeast(_, n) | TargetGroup::ManaSymbolsAmong(_, n) => {
            extreme(-1) >= g.eval_value(n, ctx)
        }
        TargetGroup::TotalExactly(_, n) => {
            // How many others can be chosen, and their total.
            let mut sums = std::collections::BTreeSet::from([(0usize, 0i64)]);
            for v in others.iter().map(value) {
                let more: Vec<(usize, i64)> = sums
                    .iter()
                    .filter(|(k, _)| k + with.len() < most)
                    .map(|(k, s)| (k + 1, s + v))
                    .collect();
                sums.extend(more);
                if sums.len() > 10_000 {
                    return true;
                }
            }
            let rest = g.eval_value(n, ctx) - own;
            sums.iter()
                .any(|(k, s)| k + with.len() >= least && *s == rest)
        }
        _ => {
            // A relationship only a whole group needs (card types among them) is likeliest
            // with the most cards; the others hold for every part of a group that has them.
            let n = if is_whole_only(group) { most } else { least };
            can_complete(g, group, with, &others, n, ctx)
        }
    }
}

/// Whether some of the candidates complete `chosen` to a group of `n` with the relationship
/// (yes if there are too many choices to tell).
pub fn can_complete(
    g: &Game,
    group: &TargetGroup,
    chosen: &[Entity],
    cands: &[Entity],
    n: usize,
    ctx: &Ctx,
) -> bool {
    if chosen.len() >= n {
        return chosen.len() == n && group_ok(g, group, chosen, ctx);
    }
    if let TargetGroup::CardTypesAmong(types) = group {
        return with_card_types(g, g.eval_value(types, ctx), chosen, cands, n).is_some();
    }
    // A total of at most a value is met by a whole group too: a negative power added to a
    // part of it can lower the total.
    let whole = is_whole_only(group) || matches!(group, TargetGroup::TotalAtMost(..));
    let ok = |v: &[Entity]| (whole && v.len() < n) || group_ok(g, group, v, ctx);
    if !ok(chosen) {
        return false;
    }
    let more: Vec<Entity> = cands
        .iter()
        .copied()
        .filter(|x| !chosen.contains(x))
        .collect();
    let mut v = chosen.to_vec();
    let mut budget = 10_000u32;
    search(&ok, &more, n, &mut v, &mut budget) || budget == 0
}

/// A group of `n` with the relationship, `e` and others of the candidates, if there is one.
pub(crate) fn group_with(
    g: &Game,
    group: &TargetGroup,
    e: Entity,
    cands: &[Entity],
    n: usize,
    ctx: &Ctx,
) -> Option<Vec<Entity>> {
    find_all_from(g, std::slice::from_ref(group), &[e], cands, n, ctx)
}

/// The targets `picked`, changed so that `e` is one of them (CR 601.2c: an effect says that
/// it must be chosen as a target): `e` and those of them that can go with it, in the order
/// chosen; while they're fewer than `min`, the player chooses the rest (`ask`) among the
/// candidates that can complete them, as in [`fit`]. `None` if no `min` to `max` targets
/// with the relationship include `e`.
#[allow(clippy::too_many_arguments)]
pub fn including(
    g: &mut Game,
    group: &TargetGroup,
    e: Entity,
    picked: &[Entity],
    cands: &[Entity],
    (min, max): (usize, usize),
    ctx: &Ctx,
    ask: &mut AskEntities<'_>,
) -> Option<Vec<Entity>> {
    let groups = std::slice::from_ref(group);
    let size =
        (min.max(1)..=max).find(|n| find_all_from(g, groups, &[e], cands, *n, ctx).is_some())?;
    let others = picked.iter().copied().filter(|x| *x != e);
    let first = std::iter::once(e).chain(others).collect();
    // (Every part of the result with `size` targets or more has the relationship.)
    let fits = |g: &Game, v: &[Entity]| find_all_from(g, groups, v, cands, size, ctx).is_some();
    let mut out = complete_group(g, &fits, first, cands, size, ask);
    out.truncate(max);
    Some(out)
}

/// The chosen targets if they have the relationship; otherwise those of them that can be
/// part of a group of `min` that does, kept in the order chosen, completed to `min` targets
/// by the player (`ask`) among the candidates that can complete it, as a choice of objects
/// that aren't targets is ([`fit_together`]; register
/// `together-targets-replaced-by-the-first-group`). `None` if the candidates have no group
/// of `min`.
pub fn fit(
    g: &mut Game,
    group: &TargetGroup,
    picked: Vec<Entity>,
    cands: &[Entity],
    min: usize,
    ctx: &Ctx,
    ask: &mut AskEntities<'_>,
) -> Option<Vec<Entity>> {
    if group_ok(g, group, &picked, ctx) {
        return Some(picked);
    }
    let mut ordered = cands.to_vec();
    g.sort_apnap(&mut ordered);
    let groups = std::slice::from_ref(group);
    find_all(g, groups, &ordered, min, ctx)?;
    let fits = |g: &Game, v: &[Entity]| find_all_from(g, groups, v, &ordered, min, ctx).is_some();
    Some(complete_group(g, &fits, picked, &ordered, min, ask))
}

/// Whether the targets chosen for `spec` have the relationship it requires with the
/// targets of the slot it's related to (`TargetSpec::related_to`), given every slot's
/// targets. With no targets in either slot there's nothing to compare.
pub fn related_ok(
    g: &Game,
    spec: &TargetSpec,
    mine: &[Entity],
    slots: &[Vec<Entity>],
    ctx: &Ctx,
) -> bool {
    let Some((other, group)) = &spec.related_to else {
        return true;
    };
    let Some(theirs) = slots.get(*other as usize) else {
        return true;
    };
    mine.iter().all(|m| {
        theirs.iter().all(|t| {
            let pair = [*t, *m];
            group_ok(g, group, &pair, ctx)
        })
    })
}

// ---------------------------------------------------------------------------
// Different instances of the word "target" that must be different objects
// ---------------------------------------------------------------------------

/// Whether slots `i` and `j` must have different targets ("another target creature", "a
/// third target creature", `TargetSpec::distinct_from`).
pub(crate) fn must_differ(specs: &[TargetSpec], i: usize, j: usize) -> bool {
    specs[i].distinct_from.contains(&(j as u8)) || specs[j].distinct_from.contains(&(i as u8))
}

/// Whether targets can be chosen for every slot in `slots`, `mins[i]` of `cands[i]` for
/// slot `i`, with no object or player chosen for two slots that must have different
/// targets ("put a +1/+1 counter on target creature, two +1/+1 counters on another
/// target creature, and three +1/+1 counters on a third target creature" needs three
/// different creatures, CR 115.3, 601.2c). `chosen` are the targets already chosen for
/// other slots. The search gives up (answering yes) after a bounded number of steps.
pub fn distinct_targets_possible(
    specs: &[TargetSpec],
    slots: &[usize],
    cands: &[Vec<Entity>],
    mins: &[usize],
    chosen: &[Vec<Entity>],
) -> bool {
    let parts: Vec<TargetPart> = slots
        .iter()
        .map(|i| TargetPart {
            slot: *i,
            cands: cands[*i].clone(),
            min: mins[*i],
        })
        .collect();
    distinct_parts_possible(specs, &parts, chosen)
}

/// The targets a required slot needs, or one part of them: a slot chosen for each player
/// ("for each opponent, destroy another target creature that player controls",
/// `TargetSpec::per_player`) has a part for each player, with that player's candidates.
#[derive(Clone, Debug)]
pub struct TargetPart {
    pub slot: usize,
    pub cands: Vec<Entity>,
    pub min: usize,
}

/// [`distinct_targets_possible`] over parts of slots: the parts of one slot are one
/// instance of "target", so they get different targets too (CR 115.3).
pub fn distinct_parts_possible(
    specs: &[TargetSpec],
    parts: &[TargetPart],
    chosen: &[Vec<Entity>],
) -> bool {
    let several = |s: usize| parts.iter().filter(|p| p.slot == s).count() > 1;
    if !parts.iter().any(|p| {
        several(p.slot) || (0..specs.len()).any(|j| j != p.slot && must_differ(specs, p.slot, j))
    }) {
        return true;
    }
    let mut assigned: Vec<Vec<Entity>> = vec![vec![]; parts.len()];
    let mut budget = 10_000u32;
    assign(specs, parts, 0, chosen, &mut assigned, &mut budget)
}

fn assign(
    specs: &[TargetSpec],
    parts: &[TargetPart],
    k: usize,
    chosen: &[Vec<Entity>],
    assigned: &mut Vec<Vec<Entity>>,
    budget: &mut u32,
) -> bool {
    let Some(part) = parts.get(k) else {
        return true;
    };
    let i = part.slot;
    let differs = |j: usize| j != i && must_differ(specs, i, j);
    let banned: Vec<Entity> = (0..specs.len())
        .filter(|j| differs(*j))
        .flat_map(|j| chosen.get(j).into_iter().flatten().copied())
        .chain(
            parts
                .iter()
                .enumerate()
                .filter(|(q, p)| *q != k && (p.slot == i || differs(p.slot)))
                .flat_map(|(q, _)| assigned[q].iter().copied()),
        )
        .collect();
    let avail: Vec<Entity> = part
        .cands
        .iter()
        .copied()
        .filter(|c| !banned.contains(c))
        .collect();
    let n = part.min;
    if avail.len() < n {
        return false;
    }
    // Each combination of `n` of the available candidates, in order.
    let mut idx: Vec<usize> = (0..n).collect();
    loop {
        if *budget == 0 {
            return true;
        }
        *budget -= 1;
        assigned[k] = idx.iter().map(|x| avail[*x]).collect();
        if assign(specs, parts, k + 1, chosen, assigned, budget) {
            return true;
        }
        // The next combination.
        let Some(x) = (0..n).rev().find(|x| idx[*x] < avail.len() - n + x) else {
            break;
        };
        idx[x] += 1;
        for m in x + 1..n {
            idx[m] = idx[m - 1] + 1;
        }
    }
    assigned[k].clear();
    false
}

// ---------------------------------------------------------------------------
// Choices of several objects that aren't targets (`Filter::Together`)
// ---------------------------------------------------------------------------

/// The relationships a choice of several objects described by `f` must have ("artifact
/// cards with different names"): its `Filter::Together` parts (see `relational.rs`).
pub fn together_of(f: &Filter) -> Vec<TargetGroup> {
    crate::relational::groups_of(f)
}

pub(crate) fn entities(objs: &[ObjectId]) -> Vec<Entity> {
    objs.iter().map(|o| Entity::Object(*o)).collect()
}

/// Whether the chosen objects have all the relationships.
pub(crate) fn all_ok(g: &Game, groups: &[TargetGroup], chosen: &[Entity], ctx: &Ctx) -> bool {
    groups.iter().all(|grp| group_ok(g, grp, chosen, ctx))
}

/// A group of `n` of the candidates that has all the relationships, if there is one.
fn find_all(
    g: &Game,
    groups: &[TargetGroup],
    cands: &[Entity],
    n: usize,
    ctx: &Ctx,
) -> Option<Vec<Entity>> {
    find_all_from(g, groups, &[], cands, n, ctx)
}

/// A group of `n` objects that has all the relationships and begins with `prefix`, the
/// others taken from the candidates, if there is one (`prefix` itself if it has `n` or
/// more objects and the relationships).
fn find_all_from(
    g: &Game,
    groups: &[TargetGroup],
    prefix: &[Entity],
    cands: &[Entity],
    n: usize,
    ctx: &Ctx,
) -> Option<Vec<Entity>> {
    if prefix.len() >= n {
        return all_ok(g, groups, prefix, ctx).then(|| prefix.to_vec());
    }
    let mut rest: Vec<Entity> = cands
        .iter()
        .copied()
        .filter(|c| !prefix.contains(c))
        .collect();
    let k = n - prefix.len();
    if rest.len() < k {
        return None;
    }
    let with = |v: &[Entity]| -> Vec<Entity> { prefix.iter().chain(v).copied().collect() };
    match groups {
        [] => Some(with(&rest[..k])),
        // A total is largest with the largest values.
        [one @ (TargetGroup::TotalAtLeast(..) | TargetGroup::ManaSymbolsAmong(..))] => {
            rest.sort_by_key(|e| -e.object().map_or(0, |o| stat(g, one, g.obj(o))));
            let v = with(&rest[..k]);
            all_ok(g, groups, &v, ctx).then_some(v)
        }
        // A total is smallest with the smallest values (a value may be negative, so
        // partial totals don't rule anything out).
        [one @ TargetGroup::TotalAtMost(..)] => {
            rest.sort_by_key(|e| e.object().map_or(0, |o| stat(g, one, g.obj(o))));
            let v = with(&rest[..k]);
            all_ok(g, groups, &v, ctx).then_some(v)
        }
        [TargetGroup::CardTypesAmong(types)] => {
            with_card_types(g, g.eval_value(types, ctx), prefix, cands, n)
        }
        _ => {
            // Smallest totals first, so a total limit is met whenever a group meets it.
            if let Some(t) = groups
                .iter()
                .find(|x| matches!(x, TargetGroup::TotalAtMost(..)))
            {
                rest.sort_by_key(|e| e.object().map_or(0, |o| stat(g, t, g.obj(o))));
            }
            // The other relationships hold for every part of a group that has them.
            let whole = groups.iter().any(is_whole_only);
            if !whole && !all_ok(g, groups, prefix, ctx) {
                return None;
            }
            let mut chosen = prefix.to_vec();
            let mut budget = 10_000u32;
            search(
                &|v: &[Entity]| (whole && v.len() < n) || all_ok(g, groups, v, ctx),
                &rest,
                n,
                &mut chosen,
                &mut budget,
            )
            .then_some(chosen)
        }
    }
}

/// Whether `n` of the candidates can be chosen together as `f` requires (a cost such as
/// "sacrifice three artifact tokens with different names" can be paid only then).
pub fn can_choose_together(g: &Game, f: &Filter, cands: &[ObjectId], n: usize, ctx: &Ctx) -> bool {
    if cands.len() < n {
        return false;
    }
    let groups = together_of(f);
    groups.is_empty() || find_all(g, &groups, &entities(cands), n, ctx).is_some()
}

/// `n` of the candidates that can be chosen together as `f` requires, if there are.
pub fn find_together(
    g: &Game,
    f: &Filter,
    cands: &[ObjectId],
    n: usize,
    ctx: &Ctx,
) -> Option<Vec<ObjectId>> {
    if cands.len() < n {
        return None;
    }
    let groups = together_of(f);
    let found = find_all(g, &groups, &entities(cands), n, ctx)?;
    Some(found.into_iter().filter_map(|e| e.object()).collect())
}

/// The most of the candidates, up to `n`, that can be chosen together as `f` requires: what
/// a choice of "up to `n`" or "any number" of them can have ("with different names" among
/// four cards with two names: 2).
pub fn most_together(g: &Game, f: &Filter, cands: &[ObjectId], n: usize, ctx: &Ctx) -> usize {
    most_of(g, &together_of(f), &entities(cands), n, ctx)
}

/// [`most_together`] for these relationships. (A total to reach, or card types among the
/// objects chosen, is no limit on how many they are.)
pub fn most_of(g: &Game, groups: &[TargetGroup], cands: &[Entity], n: usize, ctx: &Ctx) -> usize {
    let n = n.min(cands.len());
    if groups.is_empty() || groups.iter().any(is_whole_only) {
        return n;
    }
    let alone: Vec<(usize, bool)> = groups
        .iter()
        .map(|grp| most_alone(g, grp, cands, ctx))
        .collect();
    let bound = alone.iter().map(|(k, _)| *k).min().unwrap_or(n).min(n);
    if matches!(alone[..], [(_, true)]) {
        return bound;
    }
    // Taken one by one, then as long as a larger group is found.
    let mut kept: Vec<Entity> = Vec::new();
    for e in cands {
        if kept.len() < bound {
            kept.push(*e);
            if !all_ok(g, groups, &kept, ctx) {
                kept.pop();
            }
        }
    }
    let mut most = kept.len();
    let mut budget = 10_000u32;
    while most < bound {
        let ok = |v: &[Entity]| all_ok(g, groups, v, ctx);
        let found = search(&ok, cands, most + 1, &mut Vec::new(), &mut budget);
        // Too many to try them all: a choice that's too large is fitted (`fit_together`).
        if budget == 0 {
            return bound;
        }
        if !found {
            break;
        }
        most += 1;
    }
    most
}

/// The most of the candidates that have the relationship together, and whether that's
/// exact: otherwise no more than that many have it.
fn most_alone(g: &Game, group: &TargetGroup, cands: &[Entity], ctx: &Ctx) -> (usize, bool) {
    let objs = objects(g, cands);
    if objs.len() < cands.len() {
        return (cands.len(), false);
    }
    // The most objects with one value in common (one object alone always has the
    // relationship).
    fn shared<T: PartialEq>(objs: &[&GameObject], values: impl Fn(&GameObject) -> Vec<T>) -> usize {
        let of: Vec<Vec<T>> = objs.iter().map(|o| values(o)).collect();
        let most = of
            .iter()
            .flatten()
            .map(|v| of.iter().filter(|w| w.contains(v)).count())
            .max();
        most.unwrap_or(0).max(objs.len().min(1))
    }
    let types = |keep: &dyn Fn(CardType) -> bool| {
        shared(&objs, |o| {
            o.chars.card_types.iter().filter(|t| keep(*t)).collect()
        })
    };
    let every = crate::kw::changeling::every_creature_type;
    let exactly = match group {
        TargetGroup::SameOwner => shared(&objs, |o| vec![o.owner]),
        TargetGroup::SameController => shared(&objs, |o| vec![o.controller]),
        TargetGroup::EqualToughness => shared(&objs, |o| vec![o.toughness()]),
        TargetGroup::ShareColor => shared(&objs, |o| o.chars.colors.iter().collect()),
        TargetGroup::ShareCardType => types(&|_| true),
        TargetGroup::ShareCardTypeAmong(v) => types(&|t| v.contains(&t)),
        TargetGroup::SharePermanentType => types(&|t| t.is_permanent_type()),
        TargetGroup::ShareLandType => shared(&objs, |o| {
            let names = o.chars.subtypes.iter().map(|t| t.to_string());
            names.filter(|t| is_land_type(t)).collect()
        }),
        // Those that are every creature type go with any others.
        TargetGroup::ShareCreatureType => {
            let (any, fixed): (Vec<_>, Vec<_>) =
                objs.iter().copied().partition(|o| every(&o.chars));
            any.len() + shared(&fixed, |o| creature_types(&o.chars).cloned().collect())
        }
        // Taking them one by one finds the most: each takes a value (a card type) that
        // the others leave.
        TargetGroup::DifferentControllers
        | TargetGroup::DifferentManaValues
        | TargetGroup::DifferentPowers
        | TargetGroup::OnePerCardType => {
            let mut kept: Vec<Entity> = Vec::new();
            for e in cands {
                kept.push(*e);
                if !group_ok(g, group, &kept, ctx) {
                    kept.pop();
                }
            }
            kept.len()
        }
        // The smallest ones (which may be negative).
        TargetGroup::TotalAtMost(..) => {
            let mut v: Vec<Entity> = cands.to_vec();
            v.sort_by_key(|e| e.object().map_or(0, |o| stat(g, group, g.obj(o))));
            (0..=v.len())
                .rev()
                .find(|k| group_ok(g, group, &v[..*k], ctx))
                .unwrap_or(0)
        }
        // (A card with two names can share one with each of two cards that share none.)
        TargetGroup::DifferentNames => {
            let mut names: Vec<Vec<String>> = Vec::new();
            for o in objs.iter().filter(|o| o.chars.has_a_name()) {
                let of: Vec<String> = o.chars.names().map(|n| n.to_string()).collect();
                if !names.contains(&of) {
                    names.push(of);
                }
            }
            return (names.len(), false);
        }
        TargetGroup::SameName
        | TargetGroup::ShareNoCreatureType
        | TargetGroup::TotalAtLeast(..)
        | TargetGroup::TotalExactly(..)
        | TargetGroup::ManaSymbolsAmong(..)
        | TargetGroup::CardTypesAmong(_) => return (cands.len(), false),
    };
    (exactly, true)
}

/// Whether these objects, taken together, have the relationships `f` requires.
pub fn together_ok(g: &Game, f: &Filter, objs: &[ObjectId], ctx: &Ctx) -> bool {
    all_ok(g, &together_of(f), &entities(objs), ctx)
}

/// How the player making a choice of objects is asked to choose `min` to `max` of the
/// candidates given (an answer that isn't a choice of that many of them is replaced by a
/// default one, as `Game::ask_objects` does).
pub type AskObjects<'a> = dyn FnMut(&mut Game, Vec<ObjectId>, u32, u32) -> Vec<ObjectId> + 'a;

/// [`AskObjects`] for a choice of objects and/or players.
pub type AskEntities<'a> = dyn FnMut(&mut Game, Vec<Entity>, u32, u32) -> Vec<Entity> + 'a;

/// The chosen objects if they have the relationships `f` requires. Otherwise the player's
/// choice is fitted to the relationships, following the player's answers rather than the
/// order the engine lists objects in (which follows seats): the chosen objects that can
/// be part of a group of `min` with the relationships (past `min`, those that keep them),
/// kept in the order chosen, are kept, and the player (`ask`) chooses the rest of the
/// group among the candidates that can complete it, until there are `min` (register
/// `together-choice-completed-by-the-player`).
/// If no group of `min` has the relationships, the largest size a group can have takes the
/// place of `min`.
pub fn fit_together(
    g: &mut Game,
    f: &Filter,
    picked: Vec<ObjectId>,
    cands: &[ObjectId],
    min: usize,
    ctx: &Ctx,
    ask: &mut AskObjects<'_>,
) -> Vec<ObjectId> {
    let groups = together_of(f);
    if groups.is_empty() {
        return picked;
    }
    if picked.len() >= min && all_ok(g, &groups, &entities(&picked), ctx) {
        return picked;
    }
    // The candidates in an order that doesn't depend on seats, for the searches below
    // (bounded, so the order could otherwise decide what's found) and the questions.
    let mut ordered = cands.to_vec();
    g.sort_objects_apnap(&mut ordered);
    let all = entities(&ordered);
    // The size to reach: `min` if a group of that many exists, otherwise the largest one
    // there is.
    let Some(size) = (0..=min)
        .rev()
        .find(|k| find_all(g, &groups, &all, *k, ctx).is_some())
    else {
        return Vec::new();
    };
    let fits = |g: &Game, v: &[Entity]| find_all_from(g, &groups, v, &all, size, ctx).is_some();
    complete_group(
        g,
        &fits,
        entities(&picked),
        &all,
        size,
        &mut |g, c, lo, hi| {
            let objs = c.iter().filter_map(|e| e.object()).collect();
            entities(&ask(g, objs, lo, hi))
        },
    )
    .into_iter()
    .filter_map(|e| e.object())
    .collect()
}

/// A group of `size` that `fits`, which exists among the candidates `all`: the members of
/// `picked` that can be part of one (past `size`, those that keep fitting), in order, and
/// the rest chosen by the player (`ask`) among the candidates that can complete it. `fits`
/// says whether some objects can be (part of) a group of that size.
pub(crate) fn complete_group(
    g: &mut Game,
    fits: &dyn Fn(&Game, &[Entity]) -> bool,
    picked: Vec<Entity>,
    all: &[Entity],
    size: usize,
    ask: &mut AskEntities<'_>,
) -> Vec<Entity> {
    let mut kept: Vec<Entity> = Vec::new();
    for e in picked {
        kept.push(e);
        if !fits(g, &kept) {
            kept.pop();
            g.special.choices_changed += 1;
        }
    }
    while kept.len() < size {
        let need = size - kept.len();
        let fitting: Vec<Entity> = all
            .iter()
            .copied()
            .filter(|e| !kept.contains(e) && fits(g, &[kept.as_slice(), &[*e]].concat()))
            .collect();
        let Some(first) = fitting.first().copied() else {
            break;
        };
        // With no more of them than are needed, there's nothing to choose.
        let answer = if fitting.len() <= need {
            fitting.clone()
        } else {
            ask(g, fitting.clone(), need as u32, need as u32)
        };
        let before = kept.len();
        for e in answer {
            if kept.len() < size && fitting.contains(&e) && !kept.contains(&e) {
                kept.push(e);
                if !fits(g, &kept) {
                    kept.pop();
                }
            }
        }
        // An answer that adds nothing: the first that fits (each that fits does).
        if kept.len() == before {
            kept.push(first);
        }
    }
    kept
}

/// Puts the candidates of a choice of objects that must have the relationships `f`
/// requires in the order [`fit_together`] lists them (by owner in APNAP order, then
/// creation order), so that a default answer to the first question, which takes the first
/// candidates listed, doesn't depend on seats (register
/// `together-choice-completed-by-the-player`). Other choices keep the caller's order.
pub fn order_together_candidates(g: &Game, f: &Filter, cands: &mut [ObjectId]) {
    if !together_of(f).is_empty() {
        g.sort_objects_apnap(cands);
    }
}

/// Keeps the candidates that a choice of `min` to `max` objects with the relationships `f`
/// requires can include, as [`retain_choosable`] does for targets: no other is offered. If
/// no such choice has as many as `min`, fewer are chosen ([`fit_together`]). Other choices
/// keep the caller's candidates.
pub fn retain_together(
    g: &Game,
    f: &Filter,
    cands: &mut Vec<ObjectId>,
    min: usize,
    max: usize,
    ctx: &Ctx,
) {
    let groups = together_of(f);
    if groups.is_empty() {
        return;
    }
    let all = entities(cands);
    let kept = (0..=min.min(all.len())).rev().find_map(|least| {
        let mut v = all.clone();
        for grp in &groups {
            retain_choosable(g, grp, &mut v, least, max, ctx);
        }
        (!v.is_empty()).then_some(v)
    });
    let kept = kept.unwrap_or_default();
    cands.retain(|c| kept.contains(&Entity::Object(*c)));
}

/// Asks `p` to choose `min` to `max` of the candidates, which `f` describes, or as many as
/// can be chosen together; if `f` requires a relationship among the chosen objects, an
/// answer without it is fitted to one that has it, `p` choosing again what completes it
/// ([`fit_together`]; CR 601.2c-like legality for choices that aren't targets).
#[allow(clippy::too_many_arguments)]
pub fn choose_together(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    prompt: &str,
    f: &Filter,
    cands: Vec<ObjectId>,
    min: u32,
    max: u32,
    ctx: &Ctx,
) -> Vec<ObjectId> {
    choose_most_together(g, p, source, prompt, f, cands, min, (max, max), ctx)
}

/// [`choose_together`] where no more than `most` can be chosen for another reason, which
/// the caller sees to (`Game::ask_entities_together`).
#[allow(clippy::too_many_arguments)]
pub fn choose_most_together(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    prompt: &str,
    f: &Filter,
    cands: Vec<ObjectId>,
    min: u32,
    (most, max): (u32, u32),
    ctx: &Ctx,
) -> Vec<ObjectId> {
    let mut cands = cands;
    order_together_candidates(g, f, &mut cands);
    retain_together(g, f, &mut cands, min as usize, max as usize, ctx);
    let most = most_together(g, f, &cands, most as usize, ctx) as u32;
    let min = min.min(most);
    let picked = g.ask_objects_together(p, source, prompt, cands.clone(), min, (most, max));
    fit_together(
        g,
        f,
        picked,
        &cands,
        min as usize,
        ctx,
        &mut |g, c, lo, hi| g.ask_objects(p, source, prompt, c, lo, hi),
    )
}
