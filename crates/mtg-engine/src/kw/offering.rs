//! CR 702.48 Offering: "[Quality] offering" means "As an additional cost to cast this
//! spell, you may sacrifice a [quality] permanent. If you chose to pay the additional
//! cost, this spell's total cost is reduced by the sacrificed permanent's mana cost, and
//! you may cast this spell any time you could cast an instant." (CR 702.48a).
//!
//! Casting with offering is a way of casting the card (the [`CastMethod::Keyword`]
//! `Offering`, with flash). The permanent is chosen as the spell is proposed (CR 601.2b), the
//! total cost reduced by its mana cost as it's determined (CR 601.2f, 702.48c, 118.7), and
//! the permanent sacrificed as the total cost is paid (CR 702.48b, 601.2h).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::{CastOption, Illegal};
use crate::cost_choices::Announcing;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::ManaCost;
use crate::object::{CastMethod, FaceState, Zone};
use crate::types::*;
use smol_str::SmolStr;

/// The name recorded in the spell's paid costs when it's cast with offering.
pub const OFFERING: &str = "offering";

/// The variable of the spell's saved context holding the permanent chosen to be sacrificed.
const CHOSEN: Var = vars::USER + 48;

/// Permanents `p` could sacrifice for this offering.
fn offerable(g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<ObjectId> {
    let quality = kw.filter.clone().unwrap_or(Filter::Permanent);
    let ctx = Ctx::new(Some(card), p);
    g.permanents()
        .filter(|o| o.controller == p && o.id != card)
        .map(|o| o.id)
        .filter(|o| g.matches(*o, &quality, &ctx) && !g.cant_be_sacrificed(*o))
        .collect()
}

/// CR 702.48c: generic mana in the sacrificed permanent's mana cost reduces generic
/// mana; colored and colorless mana reduce mana of the same type, any excess reducing
/// generic mana (CR 118.7).
fn reduce(cost: &mut ManaCost, by: &ManaCost) {
    crate::cost_rules::reduce_by(cost, &by.with_x(0), false, |_, cur, s| {
        crate::cost_rules::default_half(cur, s)
    });
}

/// The permanent chosen to be sacrificed for the spell `spell`.
fn chosen(g: &Game, spell: ObjectId) -> Option<ObjectId> {
    let v = g.saved_ctx.get(&spell)?.vars.get(&CHOSEN)?;
    v.first().and_then(|e| e.object())
}

/// Chooses `permanent` to be sacrificed for the spell `spell` that `p` is casting: the cost
/// that adds.
fn choose(g: &mut Game, p: PlayerId, spell: ObjectId, permanent: ObjectId) -> Cost {
    g.saved_ctx
        .entry(spell)
        .or_insert_with(|| Ctx::new(Some(spell), p))
        .vars
        .insert(CHOSEN, vec![Entity::Object(permanent)]);
    sacrificing(vec![permanent])
}

/// `cands`, those that reduce the cost of the spell `a` most first: {9} leaves {W}{W} of
/// {4}{W}{W}, and {3}{W}{W} leaves {1}.
fn most_reducing_first(g: &Game, a: &Announcing<'_>, cands: &[ObjectId]) -> Vec<ObjectId> {
    let left = |c: &ObjectId| {
        let mut cost = a.chars.mana_cost.clone().unwrap_or_default();
        reduce(
            &mut cost,
            &g.obj(*c).chars.mana_cost.clone().unwrap_or_default(),
        );
        cost.mana_value()
    };
    let mut order: Vec<ObjectId> = cands.iter().rev().copied().collect();
    order.sort_by_cached_key(|c| (left(c), std::cmp::Reverse(g.mana_value_of(*c))));
    order
}

/// The part of the total cost that is sacrificing one of `permanents` (CR 702.48a–b).
fn sacrificing(permanents: Vec<ObjectId>) -> Cost {
    Cost::free().with(CostPart::Sacrifice {
        filter: Filter::Objects(permanents),
        count: Value::c(1),
    })
}

fn is_offering(method: &CastMethod) -> bool {
    *method == CastMethod::Keyword(KeywordKind::Offering)
}

pub struct Offering;

impl KeywordRules for Offering {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Offering]
    }

    /// Casting it with offering: any time an instant could be cast (CR 702.48a).
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let o = g.obj(card);
        if o.zone != Zone::Hand(p) && !g.permitted_cards(p).contains(&card) {
            return vec![];
        }
        if offerable(g, p, card, kw).is_empty() {
            return vec![];
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Offering);
        opt.flash = true;
        opt.tag = Some(OFFERING);
        vec![opt]
    }

    /// CR 702.48b, 601.2b: the permanent to sacrifice is chosen now; sacrificing it is part
    /// of the total cost.
    fn announce(
        &self,
        g: &mut Game,
        a: &Announcing<'_>,
        kw: &Keyword,
        extra: &mut Cost,
        paid: &[SmolStr],
    ) -> Result<(), Illegal> {
        if !is_offering(&a.opt.method) {
            return Ok(());
        }
        let (p, spell) = (a.p, a.id);
        let cands = offerable(g, p, spell, kw);
        if cands.is_empty() {
            return Err(Illegal("no permanent to sacrifice for offering".into()));
        }
        let entities: Vec<Entity> = cands.iter().map(|c| Entity::Object(*c)).collect();
        let pick = match g.ask(
            p,
            Decision::ChooseEntities {
                source: Some(spell),
                prompt: "Choose a permanent to sacrifice (offering)".into(),
                candidates: entities.clone(),
                min: 1,
                max: 1,
            },
        ) {
            Answer::Entities(v) if v.len() == 1 && entities.contains(&v[0]) => v[0].object(),
            // By default, the permanent that reduces the cost most, of those with which it can
            // be paid.
            _ => {
                let order = most_reducing_first(g, a, &cands);
                a.first_payable(g, extra, paid, &order, &|g, c| choose(g, p, spell, c))
            }
        };
        let Some(pick) = pick else {
            return Err(Illegal("no permanent to sacrifice for offering".into()));
        };
        let cost = choose(g, p, spell, pick);
        crate::casting::add_cost(extra, &cost);
        g.log(|g| format!("{p} offers {} for {}", g.describe(pick), g.describe(spell)));
        Ok(())
    }

    /// CR 702.48a–c: the total cost is reduced by the chosen permanent's mana cost. A cost
    /// reduction, applied as the total cost is determined (CR 601.2f), before the effects
    /// that directly affect it, such as Trinisphere's floor of three mana.
    fn cost_reduction(
        &self,
        g: &Game,
        _p: PlayerId,
        card: ObjectId,
        _kw: &Keyword,
        method: &CastMethod,
        cost: &mut Cost,
        _x: u32,
    ) {
        if !is_offering(method) {
            return;
        }
        if let (Some(c), Some(m)) = (chosen(g, card), cost.mana.as_mut()) {
            reduce(m, &g.obj(c).chars.mana_cost.clone().unwrap_or_default());
        }
    }

    /// While checking whether it could be cast with offering, no permanent is chosen yet: one
    /// cost for each mana cost a permanent that could be offered has, with the sacrifice.
    fn undecided_cost_reductions(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        kw: &Keyword,
        method: &CastMethod,
        cost: &Cost,
    ) -> Vec<Cost> {
        if !is_offering(method) || chosen(g, card).is_some() {
            return vec![];
        }
        let mut by_cost: Vec<(ManaCost, Vec<ObjectId>)> = Vec::new();
        for o in offerable(g, p, card, kw) {
            let m = g.obj(o).chars.mana_cost.clone().unwrap_or_default();
            match by_cost.iter_mut().find(|(c, _)| *c == m) {
                Some((_, v)) => v.push(o),
                None => by_cost.push((m, vec![o])),
            }
        }
        by_cost.sort_by_key(|(m, _)| std::cmp::Reverse(m.mana_value()));
        let with = |(by, permanents): (ManaCost, Vec<ObjectId>)| {
            let mut cost = cost.clone();
            if let Some(m) = cost.mana.as_mut() {
                reduce(m, &by);
            }
            crate::casting::add_cost(&mut cost, &sacrificing(permanents));
            cost
        };
        by_cost.into_iter().map(with).collect()
    }
}

inventory::submit! { KeywordRegistration(&Offering) }
