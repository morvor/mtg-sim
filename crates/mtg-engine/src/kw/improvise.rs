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
use crate::mana::CostNeed;
use crate::mana_abilities::price::at_the_least;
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

/// The default choice: no artifacts if permanents tapped for mana pay all of it; else artifacts (preferring
/// ones that can't pay for the spell another way: one that gives it improvise, [`granter`], then
/// those that couldn't be tapped or sacrificed for their own mana now), as many as have the rest
/// paid at the lowest price ([`at_the_least`], [`price_once_tapped`], `strictly` or not), or as many
/// of them as leave one that can be paid. `Err` if there's none: as many as may be tapped.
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
    let for_mana = crate::mana_abilities::used_up_for_mana(g, p);
    order.sort_by_key(|c| for_mana.contains(c));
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
    let first = |g: &Game, n: usize| Some((&order[..n], payable(g, &order[..n])?));
    if let Some(set) = at_the_least(g, p, max + 1, first) {
        return Ok(set.to_vec());
    }
    if g.special.short_search {
        return Err(order[..max].to_vec());
    }
    // A mana ability needs one of the first artifacts (a Mox pays the {U}, and the Powerstone
    // after it, whose mana can't be spent on the spell, should be tapped).
    let found = sets(g, &order, max).find(|set| payable(g, set).is_some());
    found.ok_or_else(|| order[..max].to_vec())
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
