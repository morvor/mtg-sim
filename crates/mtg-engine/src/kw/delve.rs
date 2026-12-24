//! CR 702.66 Delve: "For each generic mana in this spell's total cost, you may exile a
//! card from your graveyard rather than pay that mana." (CR 702.66a). It isn't an
//! additional or alternative cost: it applies once the total cost is determined
//! (CR 702.66b), so it can pay generic mana added by additional costs or cost increases,
//! and works with alternative costs. Several instances are redundant (CR 702.66c): the
//! payment is offered once per spell (see `kw::pay_mana_otherwise`).
//!
//! The cards are exiled as the total cost is paid (CR 601.2h), after the player's chance to
//! activate mana abilities (CR 601.2g): a permanent sacrificed for its own mana (Blood
//! Vassal, "Sacrifice this creature: Add {B}{B}.") is in the graveyard by then, and can be
//! exiled for delve too. When the cost can't be paid with the cards already there, the
//! payment is planned with those permanents' cards too ([`plan_with_fed_cards`]), and
//! their mana abilities are activated before the cards are chosen. Cards that another part of
//! the cost needs (Underworld Breach's escape cost, "exiling three other cards from your
//! graveyard") aren't exiled for delve ([`cost_order::spared`]).
//!
//! The exiled cards are recorded in `CastInfo::delved`: they're the cards "exiled with"
//! the spell and the permanent it becomes (Murktide Regent), found with
//! [`EXILED_WITH_IT`].

use super::{cast_method, spend_context, KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::Illegal;
use crate::cost_order;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{CostNeed, FedToDelve, ManaCost, ManaSymbol, ManaType, SpendContext};
use crate::mana_abilities::{activate_planned, plan_payment_by, ManaSource};
use crate::object::{CastMethod, Characteristics, Zone};
use crate::payment_rules;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;
use std::collections::BTreeSet;

/// `Filter::Custom`: a card exiled with the delve ability of the spell (or of the spell
/// the permanent was) whose cast information the context refers to.
pub const EXILED_WITH_IT: &str = "delve:exiled with it";

/// The generic mana in a mana cost.
fn generic(m: &ManaCost) -> u32 {
    m.symbols
        .iter()
        .map(|s| match s {
            ManaSymbol::Generic(n) => *n,
            _ => 0,
        })
        .sum()
}

pub struct Delve;

impl KeywordRules for Delve {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Delve]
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
        let n = generic(&m);
        let chars = g.obj(spell).chars.clone();
        let method = cast_method(g, spell);
        let spared =
            |g: &Game, cards: Vec<ObjectId>| cost_order::spared(g, p, &cost.parts, spell, cards);
        let there = spared(g, g.player(p).graveyard.clone()).len() as u32;
        let plan = plan_with_fed_cards(g, p, spell, &chars, &method, cost, there, false);
        if let Some((plan, _)) = plan {
            for (src, types) in plan {
                activate_planned(g, p, &src, types, Some(spell));
            }
        }
        // (From the bottom of the graveyard, those another part of the cost could exile last.)
        let spend = spend_context(g, p, spell, &chars, &method, cost, KeywordKind::Delve);
        let mut cards = g.player(p).graveyard.clone();
        cards.sort_by_key(|c| spend.cost_needs.iter().any(|n| n.pool.contains(c)));
        let cards = spared(g, cards);
        if n == 0 || cards.is_empty() {
            return Ok(());
        }
        let max = n.min(cards.len() as u32);
        let candidates: Vec<Entity> = g
            .player(p)
            .graveyard
            .iter()
            .filter(|c| spared(g, vec![**c]).len() == 1)
            .map(|c| Entity::Object(*c))
            .collect();
        let chosen: Vec<ObjectId> = match g.ask(
            p,
            Decision::ChooseEntities {
                source: Some(spell),
                prompt: "Exile cards from your graveyard to delve".into(),
                candidates: candidates.clone(),
                min: 0,
                max,
            },
        ) {
            Answer::Entities(v)
                if v.len() as u32 <= max
                    && v.iter().all(|e| candidates.contains(e))
                    && v.iter().collect::<BTreeSet<_>>().len() == v.len()
                    && spared(g, objects(&v)).len() == v.len() =>
            {
                objects(&v)
            }
            _ => default_choice(g, p, spell, cost, &spend, cards, max),
        };
        if chosen.is_empty() {
            return Ok(());
        }
        // CR 601.2h: the cards are exiled as the cost is paid, at the same time.
        let moves = chosen
            .iter()
            .map(|c| MoveEv {
                obj: *c,
                to: Zone::Exile,
                pos: LibraryPosition::Top,
                cause: MoveCause::Cost,
                by: Some(p),
                etb: EtbInfo::default(),
                source: Some(spell),
            })
            .collect();
        let exiled: Vec<ObjectId> = g
            .move_objects(moves)
            .into_iter()
            .flatten()
            .filter(|o| g.obj(*o).zone == Zone::Exile)
            .collect();
        let mut rest = m.clone();
        rest.reduce_generic(exiled.len() as u32);
        cost.mana = Some(rest);
        g.log(|g| {
            format!(
                "{p} exiles {} card(s) to delve {}",
                exiled.len(),
                g.describe(spell)
            )
        });
        if let Some(si) = g.objects[spell.0 as usize].stack.as_mut() {
            si.cast.delved.extend(exiled);
        }
        Ok(())
    }

    fn payable_otherwise(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        _kw: &Keyword,
        method: &CastMethod,
        cost: &mut Cost,
    ) {
        // The card being cast leaves the graveyard first (CR 601.2a).
        let cards = g.player(p).graveyard.iter().copied();
        let cards = cards.filter(|c| *c != card).collect();
        let there = cost_order::spared(g, p, &cost.parts, card, cards).len() as u32;
        let plan = plan_with_fed_cards(g, p, card, chars, method, cost, there, true);
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(there + plan.map_or(0, |(_, fed)| fed));
        }
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        (name == EXILED_WITH_IT).then(|| g.cast_info(ctx).is_some_and(|c| c.delved.contains(&id)))
    }
}

fn objects(v: &[Entity]) -> Vec<ObjectId> {
    v.iter().filter_map(|e| e.object()).collect()
}

/// `m` once `k` of its generic mana are paid with exiled cards.
fn less(m: &ManaCost, k: u32) -> ManaCost {
    let mut rest = m.clone();
    rest.reduce_generic(k);
    rest
}

/// `n` cards of `p`'s graveyard, exiled for delve: no mana ability can exile those too
/// ("{T}, Exile a card from your graveyard: Add one mana of any color.", Molt Tender).
fn exiled_for_delve(g: &Game, p: PlayerId, spell: ObjectId, n: u32) -> CostNeed {
    let cards = g.player(p).graveyard.iter().copied();
    CostNeed {
        pool: cards.filter(|c| *c != spell).collect(),
        count: n as usize,
        taps: false,
    }
}

/// The permanents whose card their own mana ability would put into `p`'s graveyard, for the
/// delve of a spell with the characteristics `chars` to exile
/// ([`cost_order::sacrificed_for_own_mana`]). None for a spell that something other than mana
/// and delve may help pay for, one whose mana is restricted by its own text, and one cast "if
/// able" as something resolves, whose caster is asked about mana abilities later (register
/// `default-cost-helpers`).
fn fed_by_mana_abilities(
    g: &Game,
    p: PlayerId,
    chars: &Characteristics,
    method: &CastMethod,
) -> Vec<ObjectId> {
    let rules = payment_rules::spell_rules_for(chars, method);
    if cost_order::PAY_TOO.iter().any(|k| chars.has_keyword(*k))
        || payment_rules::no_mana(&rules)
        || payment_rules::x_spend(&rules, 1).is_some()
        || g.special.casting_if_able == Some(p)
    {
        return Vec::new();
    }
    cost_order::sacrificed_for_own_mana(g, p)
}

/// CR 601.2g-h: a payment of `spell`'s total cost `cost` that exiles `there` cards of `p`'s
/// graveyard for delve (all it can) and also cards the payment's own mana abilities put there
/// first ([`fed_by_mana_abilities`]): the planned activations of those permanents' mana
/// abilities, in order, and how many of their cards are exiled. `None` if the cost can be
/// paid without them, or if no such payment is found. Whether the spell can be cast and how
/// it's paid for are both decided with this, so a cast that's offered can be paid for (but
/// for mana that may be spent only on some spells, which the check, `check_only`, counts for
/// any: register `castability-is-optimistic`).
#[allow(clippy::too_many_arguments)]
fn plan_with_fed_cards(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
    there: u32,
    check_only: bool,
) -> Option<(Vec<(ManaSource, Vec<ManaType>)>, u32)> {
    let m = cost.mana.as_ref()?;
    let left = generic(m).checked_sub(there).filter(|n| *n > 0)?;
    let permanents = fed_by_mana_abilities(g, p, chars, method);
    if permanents.is_empty() {
        return None;
    }
    let mut spend = spend_context(g, p, spell, chars, method, cost, KeywordKind::Delve);
    spend.check_only = check_only;
    if there > 0 {
        spend.cost_needs.push(exiled_for_delve(g, p, spell, there));
    }
    let need = crate::as_though::payment_cost(g, p, &less(m, there));
    if plan_payment_by(g, p, &need, &spend, Some(spell)).is_some() {
        return None;
    }
    spend.fed = FedToDelve {
        permanents,
        generic: left as usize,
        ..Default::default()
    };
    let plan = plan_payment_by(g, p, &need, &spend, Some(spell))?;
    let exiled = plan.iter().filter(|(s, _)| s.delved).count() as u32;
    feeding_activations(plan).map(|plan| (plan, exiled))
}

/// The activations of `plan` that belong to the permanents whose card the payment then exiles
/// ([`ManaSource::delved`]), another ability of such a permanent included: it comes before
/// the sacrifice ("{T}: Add {B}. Sacrifice this artifact: Add {B}.", Skull of Ramos). `None`
/// if there are none, or if one of them takes other objects or costs mana.
fn feeding_activations(
    mut plan: Vec<(ManaSource, Vec<ManaType>)>,
) -> Option<Vec<(ManaSource, Vec<ManaType>)>> {
    let exiled: Vec<ObjectId> = plan
        .iter()
        .filter(|(s, _)| s.delved)
        .map(|x| x.0.obj)
        .collect();
    plan.retain(|(s, _)| exiled.contains(&s.obj));
    let simple = |s: &ManaSource| s.mana.is_none() && s.sac_count == 0 && s.tap_count == 0;
    (!plan.is_empty() && plan.iter().all(|(s, _)| simple(s))).then_some(plan)
}

/// The default choice: no cards if the cost can be paid otherwise; else the fewest of
/// `cards`, the first ones, that make the rest payable, judged as the payment will be
/// (`spend`), or failing that roughly (what restricts mana ignored: something else may help
/// pay, or the permission the spell is cast with may allow more).
fn default_choice(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    spend: &SpendContext,
    mut cards: Vec<ObjectId>,
    max: u32,
) -> Vec<ObjectId> {
    let Some(m) = cost.mana.as_ref() else {
        return Vec::new();
    };
    let payable = |k: &u32| {
        let need = crate::as_though::payment_cost(g, p, &less(m, *k));
        let mut spend = spend.clone();
        if *k > 0 {
            spend.cost_needs.push(exiled_for_delve(g, p, spell, *k));
        }
        plan_payment_by(g, p, &need, &spend, Some(spell)).is_some()
    };
    let roughly = |k: &u32| {
        let rest = Cost::mana(less(m, *k));
        g.can_pay_cost_optimistic(p, &rest, Some(spell), &g.obj(spell).chars)
    };
    let k = (0..=max)
        .find(payable)
        .or_else(|| (0..=max).find(roughly))
        .unwrap_or(max);
    cards.truncate(k as usize);
    cards
}

inventory::submit! { KeywordRegistration(&Delve) }
