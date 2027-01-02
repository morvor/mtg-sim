//! CR 702.126 Improvise: "For each generic mana in this spell's total cost, you may tap an
//! untapped artifact you control rather than pay that mana." (CR 702.126a). It isn't an
//! additional or alternative cost and applies only once the total cost of the spell is
//! determined (CR 702.126b): the artifacts are tapped as the total cost is paid
//! (CR 601.2h). Several instances are redundant (CR 702.126c): the payment is offered once
//! per spell.

use super::convoke::{could_be_enough, price_once_tapped, sets};
use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::Illegal;
use crate::decision::{Answer, Decision};
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{CostNeed, SpendContext};
use crate::mana_abilities::left_for_needs;
use crate::mana_abilities::price::{at_the_least, those_not_for_mana_first, Price};
use crate::object::Zone;
use crate::types::*;
use std::collections::BTreeSet;

pub struct Improvise;

/// Untapped artifacts `p` controls, which could be tapped for improvise.
fn candidates(g: &Game, p: PlayerId) -> Vec<ObjectId> {
    g.permanents()
        .filter(|o| o.controller == p && o.chars.is(CardType::Artifact) && !o.tapped)
        .map(|o| o.id)
        .collect()
}

/// The one of `cands` that gives `spell` improvise, if only they do, or the first of several: the
/// spell needs one of them until its total cost is paid, so tapping it takes no mana away.
fn granter(g: &Game, p: PlayerId, spell: ObjectId, cands: &[ObjectId]) -> Option<ObjectId> {
    let chars = &g.obj(spell).chars;
    let by = [KeywordKind::Improvise];
    let needs = crate::next_spell::cast_grant_needs(g, p, spell, chars, &by);
    let pool = &needs.first()?.pool;
    let all = pool.iter().all(|o| cands.contains(o));
    cands.iter().copied().find(|c| all && pool.contains(c))
}

/// The `n` of `artifacts` that the payment planned for the rest of `cost` leaves to tap, and what it
/// costs: Memnite isn't one of them if Springleaf Drum taps it. `None` if there's none.
fn left_to_tap(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    artifacts: &[ObjectId],
    n: usize,
) -> Option<(Vec<ObjectId>, Price)> {
    let mut cost = cost.clone();
    cost.mana.as_mut()?.reduce_generic(n as u32);
    let (chars, method) = (&g.obj(spell).chars, super::cast_method(g, spell));
    let by = KeywordKind::Improvise;
    let to_tap = CostNeed {
        pool: artifacts.to_vec(),
        count: n,
        taps: true,
    };
    let planned = |(rest, taken): (Cost, Vec<CostNeed>)| {
        let spend = SpendContext {
            mana_paid_otherwise: n > 0 || rest.mana != cost.mana,
            ..super::spend_context(g, p, spell, chars, &method, &cost, by)
        };
        let taken = std::iter::once(to_tap.clone()).chain(taken).collect();
        let m = rest.mana.as_ref()?;
        let (plan, spend) = super::plan_leaving(g, p, spell, &cost, m, &spend, by, taken)?;
        let left = left_for_needs(g, &plan, &spend).into_iter().next()?;
        Some((left, Price::of(g, p, &plan, &spend)))
    };
    let rests = super::left_by_those_after(g, p, spell, &cost).into_iter();
    rests.filter_map(planned).min_by_key(|(_, price)| *price)
}

/// The default choice: no artifacts if permanents tapped for mana pay all of it; else artifacts
/// (preferring ones that can't pay for the spell another way: one that gives it improvise,
/// [`granter`], then those that couldn't be tapped or sacrificed for their own mana now), as many as
/// have the rest paid at the lowest price ([`at_the_least`], [`price_once_tapped`], `strictly` or
/// not), or others if that has it paid at a lower one ([`left_to_tap`]), or as many of them as leave
/// one that can be paid. `Err` if there's none: as many as may be tapped.
fn default_choice(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    cands: &[ObjectId],
    strictly: bool,
) -> Result<Vec<ObjectId>, Vec<ObjectId>> {
    let generic = cost.mana.as_ref().map_or(0, |m| m.generic_amount());
    let mut order = cands.to_vec();
    those_not_for_mana_first(g, p, &mut order);
    let granter = granter(g, p, spell, &order);
    order.sort_by_key(|c| Some(*c) != granter);
    // The artifacts in `set` tapped: no mana ability may then tap, sacrifice or exile them
    // (CR 601.2g–h, `convoke::price_once_tapped`).
    let payable = |g: &Game, set: &[ObjectId]| {
        let mut c = cost.clone();
        if let Some(m) = c.mana.as_mut() {
            m.reduce_generic(set.len() as u32);
        }
        price_once_tapped(g, p, spell, &c, set, KeywordKind::Improvise, strictly, true)
    };
    let max = (generic as usize).min(order.len());
    // Without enough of them for any choice, none is tried.
    if !could_be_enough(g, p, spell, cost, cands) {
        return Err(order[..max].to_vec());
    }
    let first = |g: &Game, n: usize| {
        let price = payable(g, &order[..n])?;
        Some(((order[..n].to_vec(), price), price))
    };
    let first = at_the_least(g, p, max + 1, first);
    let only_taps = first.as_ref().is_some_and(|(_, price)| price.only_taps());
    if strictly && !only_taps && !g.special.short_search {
        // A mana ability may need one of the first artifacts (a Mox pays the {U}, and the
        // Powerstone after it, whose mana can't be spent on the spell, should be tapped).
        let others = |g: &Game, n: usize| {
            let (left, _) = left_to_tap(g, p, spell, cost, &order, n)?;
            let price = payable(g, &left)?;
            Some(((left, price), price))
        };
        let cheaper = |price: Price| first.as_ref().is_none_or(|(_, first)| price < *first);
        let others = at_the_least(g, p, max + 1, others);
        if let Some((set, _)) = others.filter(|(_, price)| cheaper(*price)) {
            return Ok(set);
        }
    }
    if let Some((set, _)) = first {
        return Ok(set);
    }
    if g.special.short_search {
        return Err(order[..max].to_vec());
    }
    let sets: Vec<Vec<ObjectId>> = sets(g, &order, max).collect();
    let each = |g: &Game, i: usize| Some((sets[i].clone(), payable(g, &sets[i])?));
    at_the_least(g, p, sets.len(), each).ok_or_else(|| order[..max].to_vec())
}

impl KeywordRules for Improvise {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Improvise]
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
        let generic = cost.mana.as_ref().map_or(0, |m| m.generic_amount());
        let cands = candidates(g, p);
        if generic == 0 || cands.is_empty() {
            return Ok(());
        }
        let entities: Vec<Entity> = cands.iter().map(|c| Entity::Object(*c)).collect();
        let max = (generic as usize).min(cands.len()) as u32;
        let chosen: Vec<ObjectId> = match g.ask(
            p,
            Decision::ChooseEntities {
                source: Some(spell),
                prompt: "Tap artifacts to improvise".into(),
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
        let mut tapped = 0u32;
        for a in chosen {
            if g.obj(a).zone == Zone::Battlefield && g.tap(a) {
                tapped += 1;
            }
        }
        if tapped == 0 {
            return Ok(());
        }
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(tapped);
        }
        g.log(|g| {
            format!(
                "{p} taps {tapped} artifact(s) to improvise {}",
                g.describe(spell)
            )
        });
        Ok(())
    }

    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        _card: ObjectId,
        chars: &crate::object::Characteristics,
        _kw: &Keyword,
        _method: &crate::object::CastMethod,
        cost: &mut Cost,
    ) {
        // (An artifact creature that convoke may tap is counted there: it pays any mana that
        // improvise could tap it for.)
        let convoke = chars.has_keyword(KeywordKind::Convoke);
        let mut artifacts = candidates(g, p);
        artifacts.retain(|a| !(convoke && g.obj(*a).is_creature()));
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(artifacts.len() as u32);
        }
    }

    fn could_take(
        &self,
        g: &Game,
        p: PlayerId,
        _spell: ObjectId,
        _cost: &Cost,
    ) -> Option<CostNeed> {
        let pool = candidates(g, p);
        Some(CostNeed {
            count: pool.len(),
            pool,
            taps: true,
        })
    }
}

inventory::submit! { KeywordRegistration(&Improvise) }
