//! The permanent a player chooses as they choose to cast a spell for its emerge cost
//! (CR 702.119c), with offering (CR 702.48b) or for its harmonize cost (CR 702.180b), and what
//! it takes off the total cost.
//!
//! It's chosen as the spell is proposed (CR 601.2b) and sacrificed, or tapped, as the total
//! cost is paid (CR 601.2h): it's still there while the total cost is determined and mana
//! abilities are activated, so one to be sacrificed can be tapped for mana first (CR 601.2g).
//! What it takes off is a cost reduction (CR 601.2f): it applies after every increase and
//! before the effects that directly affect the total cost, such as Trinisphere's minimum of
//! three mana.

use super::{distinct_kinds_cast_with, impls_for};
use crate::ability::*;
use crate::casting::{add_cost, CastOption, Illegal};
use crate::cost_choices::Announcing;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::{ManaCost, ManaSymbol};
use crate::object::{CastMethod, Characteristics};
use crate::types::*;
use smol_str::SmolStr;
use std::sync::Arc;

/// The variable of the spell's saved context holding the permanent chosen (empty: none was).
const CHOSEN: Var = vars::USER + 119;

/// The choice of a permanent a keyword asks for.
pub struct Choice {
    pub prompt: &'static str,
    /// The permanents that can be chosen.
    pub candidates: Vec<ObjectId>,
    /// Whether none can be, too ("up to one").
    pub or_none: bool,
    /// What's done with the chosen one as the total cost is paid.
    pub pay: fn(Filter, Value) -> CostPart,
    /// The mana it takes off the total cost.
    pub less: fn(&Game, ObjectId) -> ManaCost,
}

/// One of the answers to a [`Choice`].
struct Pick {
    permanent: Option<ObjectId>,
    /// What it adds to the total cost, and what it takes off it.
    cost: Cost,
    less: ManaCost,
    /// The first answer that's no different for paying the rest ([`alike`]): itself, mostly.
    kind: usize,
}

impl Choice {
    fn cost_of(&self, permanent: Option<ObjectId>) -> Cost {
        let part = |c| (self.pay)(Filter::Objects(vec![c]), Value::c(1));
        permanent.map_or_else(Cost::free, |c| Cost::free().with(part(c)))
    }

    /// Each answer, those that take the most off `cost`, what the spell is cast for, first ({9}
    /// leaves {W}{W} of {4}{W}{W}, and {3}{W}{W} leaves {1}; none, if it can be, before one that
    /// takes nothing off); of those that take as much, the ones that `p` couldn't tap or sacrifice
    /// for their own mana now first.
    fn picks(&self, g: &Game, p: PlayerId, cost: &ManaCost) -> Vec<Pick> {
        let for_mana = crate::mana_abilities::used_up_for_mana(g, p);
        let mut by_size: Vec<(ObjectId, ManaCost)> = self
            .candidates
            .iter()
            .rev()
            .map(|c| (*c, (self.less)(g, *c)))
            .collect();
        by_size.sort_by_cached_key(|(c, less)| {
            let mut left = cost.clone();
            take_off(&mut left, less);
            let size = std::cmp::Reverse(less.mana_value());
            let makes_mana = for_mana.iter().any(|s| s.obj == *c);
            (left.mana_value(), size, makes_mana)
        });
        let mut all: Vec<(Option<ObjectId>, ManaCost)> = by_size
            .into_iter()
            .map(|(c, less)| (Some(c), less))
            .collect();
        if self.or_none {
            let some = all.partition_point(|(_, less)| less.mana_value() > 0);
            all.insert(some, (None, ManaCost::default()));
        }
        let mut picks: Vec<Pick> = Vec::new();
        for (permanent, less) in all {
            let like = |p: &Pick| match (p.permanent, permanent) {
                (Some(a), Some(b)) => p.less == less && alike(g, a, b),
                _ => false,
            };
            picks.push(Pick {
                permanent,
                cost: self.cost_of(permanent),
                kind: picks.iter().position(like).unwrap_or(picks.len()),
                less,
            });
        }
        picks
    }

    /// [`Self::picks`] for `spell`, whose additional costs are `extra`: none, if it can be, before
    /// those that leave its total cost as it is, one without generic mana.
    fn picks_for(&self, g: &mut Game, spell: &Announcing<'_>, extra: &Cost) -> Vec<Pick> {
        let cost = cast_for(spell.chars, spell.opt);
        let mut picks = self.picks(g, spell.p, &cost);
        // (An X still to be chosen can be greater by what they take off.)
        let none = picks.iter().position(|pick| pick.permanent.is_none());
        let Some(none) = none.filter(|_| !cost.has_x()) else {
            return picks;
        };
        let mut total = |permanent| {
            let opt = assuming(spell.opt, permanent);
            let spell = Announcing::new(spell.p, spell.id, spell.chars, &opt);
            spell.total_mana(g, extra).mana_value()
        };
        let all = total(None);
        let some = picks[..none].partition_point(|pick| total(pick.permanent) < all);
        picks[some..=none].rotate_right(1);
        picks
    }

    /// Asks the controller of `spell` for it, and adds what it costs to `extra`. What would leave
    /// a total cost that can't be paid isn't offered, though it's taken (register
    /// `unaffordable-choices-arent-offered`), nor chosen by default. (Of the rest, the default is
    /// the first of [`Self::picks_for`] with which it can be paid with mana that may be spent on the
    /// spell, or else with another player's help too: not always the one that takes the most off, as
    /// a creature tapped for harmonize can't be tapped for mana too.)
    fn ask(
        &self,
        g: &mut Game,
        spell: &Announcing<'_>,
        extra: &mut Cost,
        paid: &[SmolStr],
    ) -> Result<(), Illegal> {
        let picks = self.picks_for(g, spell, extra);
        let opts = |permanent| assuming(spell.opt, permanent);
        let good: Vec<Option<ObjectId>> = payable_picks(&picks, |permanent, cost| {
            let opt = opts(permanent);
            let spell = Announcing::new(spell.p, spell.id, spell.chars, &opt);
            spell.payable(g, &with(extra, cost), paid.to_vec())
        })
        .collect();
        let default = match good.len() {
            0 => picks.first().map(|p| p.permanent),
            1 => good.first().copied(),
            _ => {
                let mut first = |helped: bool| {
                    payable_picks(&picks, |permanent, cost| {
                        let opt = opts(permanent);
                        let spell = Announcing::new(spell.p, spell.id, spell.chars, &opt);
                        let (all, paid) = (with(extra, cost), paid.to_vec());
                        match helped {
                            true => spell.spendable_with_help(g, &all, paid),
                            false => spell.spendable(g, &all, paid),
                        }
                    })
                    .next()
                };
                let assist = spell.chars.has_keyword(KeywordKind::Assist);
                let found = match first(false) {
                    None if assist => first(true),
                    found => found,
                };
                found.or(good.first().copied())
            }
        };
        let Some(default) = default else {
            return Err(Illegal("no permanent to sacrifice".into()));
        };
        let offered = |c: &&ObjectId| good.is_empty() || good.contains(&Some(**c));
        let offered: Vec<ObjectId> = self.candidates.iter().filter(offered).copied().collect();
        let none_works = self.or_none && (good.is_empty() || good.contains(&None));
        let decision = Decision::ChooseEntities {
            source: Some(spell.id),
            prompt: self.prompt.into(),
            candidates: offered.iter().copied().map(Entity::Object).collect(),
            min: u32::from(!none_works),
            max: 1,
        };
        let picked = if offered.is_empty() {
            default
        } else if self.candidates.len() == 1 && !self.or_none {
            // (Only this one can be answered. One that's merely the only one offered is asked
            // for: another, or none, would be an illegal casting.)
            g.only_choice(spell.p, decision);
            default
        } else {
            match g.ask(spell.p, decision) {
                Answer::Entities(v) if v.is_empty() && self.or_none => None,
                Answer::Entities(v) => match v[..] {
                    [Entity::Object(c)] if self.candidates.contains(&c) => Some(c),
                    _ => default,
                },
                _ => default,
            }
        };
        g.saved_ctx
            .entry(spell.id)
            .or_insert_with(|| Ctx::new(Some(spell.id), spell.p))
            .vars
            .insert(CHOSEN, picked.into_iter().map(Entity::Object).collect());
        add_cost(extra, &self.cost_of(picked));
        if let (Some(c), CastMethod::Keyword(k)) = (picked, &spell.opt.method) {
            g.log(|g| format!("{} chooses {} ({})", spell.p, g.describe(c), k.name()));
        }
        Ok(())
    }
}

/// The mana cost, or the alternative cost, that a spell with the characteristics `chars` is cast
/// for with `opt`.
fn cast_for(chars: &Characteristics, opt: &CastOption) -> ManaCost {
    let cost = match &opt.alt_cost {
        Some(c) => c.mana.clone(),
        None => chars.mana_cost.clone(),
    };
    cost.unwrap_or_default()
}

/// Takes `by` off `cost`: generic mana reduces generic mana; colored and colorless mana reduce
/// mana of the same type, any excess reducing generic mana (CR 702.48c, 118.7).
fn take_off(cost: &mut ManaCost, by: &ManaCost) {
    crate::cost_rules::reduce_by(cost, &by.with_x(0), false, |_, cur, s| {
        crate::cost_rules::default_half(cur, s)
    });
}

/// `extra` with `cost` added.
fn with(extra: &Cost, cost: &Cost) -> Cost {
    let mut all = extra.clone();
    add_cost(&mut all, cost);
    all
}

/// `opt` with `permanent` taken to be the one chosen.
fn assuming(opt: &CastOption, permanent: Option<ObjectId>) -> CastOption {
    CastOption {
        assumed_permanent: Some(permanent),
        ..opt.clone()
    }
}

/// Whether two permanents are as good as each other for paying the rest of a total cost: they
/// have the same mana abilities, and could be sacrificed or tapped for the same costs.
fn alike(g: &Game, a: ObjectId, b: ObjectId) -> bool {
    let (a, b) = (g.obj(a), g.obj(b));
    let (x, y) = (&a.chars, &b.chars);
    let mut abilities = x.abilities.iter().zip(&y.abilities);
    x.name == y.name
        && x.colors == y.colors
        && x.card_types == y.card_types
        && x.subtypes == y.subtypes
        && x.power == y.power
        && x.abilities.len() == y.abilities.len()
        && abilities.all(|(x, y)| Arc::ptr_eq(x, y))
        && (a.is_token(), a.owner, a.tapped) == (b.is_token(), b.owner, b.tapped)
        && a.summoning_sick == b.summoning_sick
        && a.counters == b.counters
}

/// Those of `picks` with which the spell could be paid for. `payable`: whether it could be with
/// this permanent chosen and this added to its total cost.
fn payable_picks<'a>(
    picks: &'a [Pick],
    mut payable: impl FnMut(Option<ObjectId>, &Cost) -> bool + 'a,
) -> impl Iterator<Item = Option<ObjectId>> + 'a {
    // What doesn't take enough off the total cost, and whether each kind judged works.
    let mut too_little: Vec<&ManaCost> = Vec::new();
    let mut judged: Vec<(usize, bool)> = Vec::new();
    let works = move |pick: &&'a Pick| {
        if let Some((_, works)) = judged.iter().find(|(kind, _)| *kind == pick.kind) {
            return *works;
        }
        let short = |by: &&ManaCost| {
            let mut symbols = pick.less.symbols.iter();
            let generic = symbols.all(|s| matches!(s, ManaSymbol::Generic(_)));
            pick.less == **by || generic && pick.less.mana_value() <= by.mana_value()
        };
        // (Without what's done with the permanent first: that's the same for all that take as
        // much off.)
        let works = if too_little.iter().any(short) {
            false
        } else if !payable(pick.permanent, &Cost::free()) {
            too_little.push(&pick.less);
            false
        } else {
            pick.permanent.is_none() || payable(pick.permanent, &pick.cost)
        };
        judged.push((pick.kind, works));
        works
    };
    picks.iter().filter(works).map(|pick| pick.permanent)
}

/// The permanent chosen for the spell `card`, or the one taken to be while `card` is only
/// considered for casting with `opt` (`Some(None)`: none is); `None` if it's still to be
/// chosen.
fn chosen(g: &Game, card: ObjectId, opt: &CastOption) -> Option<Option<ObjectId>> {
    let noted = || {
        let v = g.saved_ctx.get(&card)?.vars.get(&CHOSEN)?;
        Some(v.first().and_then(|e| e.object()))
    };
    opt.assumed_permanent.or_else(noted)
}

/// The choice the keyword `card` is cast with (`opt`) asks for, if any.
fn choice(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
) -> Option<Choice> {
    let CastMethod::Keyword(kind) = opt.method else {
        return None;
    };
    let kws = distinct_kinds_cast_with(chars, opt);
    let kw = kws.iter().find(|k| k.kind == kind)?;
    impls_for(kind).find_map(|r| r.permanent_to_choose(g, p, card, kw))
}

/// Has the controller of `spell` choose the permanent the keyword it's cast with asks for, once
/// its additional costs are announced (`extra`, recorded as `paid`).
pub(super) fn announce(
    g: &mut Game,
    spell: &Announcing<'_>,
    extra: &mut Cost,
    paid: &[SmolStr],
) -> Result<(), Illegal> {
    match choice(g, spell.p, spell.id, spell.chars, spell.opt) {
        Some(choice) => choice.ask(g, spell, extra, paid),
        None => Ok(()),
    }
}

/// While the permanent is still to be chosen for `card`, considered for casting with `opt` as
/// a spell with the characteristics `chars`: whether its total cost could be paid with one of
/// those that could be. `payable`: whether it could with this way of casting it and these
/// additional costs, `extra` among them. `None` if there's nothing to choose, or it has been.
pub(crate) fn payable_with_one(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    extra: &Cost,
    payable: impl Fn(&CastOption, &Cost) -> bool,
) -> Option<bool> {
    if chosen(g, card, opt).is_some() {
        return None;
    }
    let picks = choice(g, p, card, chars, opt)?.picks(g, p, &cast_for(chars, opt));
    let good = payable_picks(&picks, |permanent, cost| {
        payable(&assuming(opt, permanent), &with(extra, cost))
    })
    .next();
    Some(good.is_some())
}

/// `opt`, with each of the answers there are to the choice it asks for, if any, taken to be made.
pub(crate) fn with_each(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
) -> Vec<CastOption> {
    let Some(choice) = choice(g, p, card, chars, opt) else {
        return vec![opt.clone()];
    };
    let some = choice.candidates.iter().map(|c| Some(*c));
    let all = some.chain(choice.or_none.then_some(None));
    all.map(|permanent| assuming(opt, permanent)).collect()
}

/// Takes what the chosen permanent takes off the total cost `cost` of `card`, cast with `opt`,
/// out of it (CR 601.2f): the one that takes the most off, if it's still to be chosen.
pub(super) fn reduce(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    opt: &CastOption,
    cost: &mut Cost,
) {
    let (Some(choice), Some(m)) = (choice(g, p, card, chars, opt), cost.mana.as_mut()) else {
        return;
    };
    let less = |c: ObjectId| (choice.less)(g, c);
    let by = match chosen(g, card, opt) {
        Some(c) => c.map(less),
        None => {
            let each = choice.candidates.iter().map(|c| less(*c));
            each.max_by_key(|by| by.mana_value())
        }
    };
    if let Some(by) = by {
        take_off(m, &by);
    }
}
