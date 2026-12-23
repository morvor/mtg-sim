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
//! their mana abilities are activated before the cards are chosen.
//!
//! The exiled cards are recorded in `CastInfo::delved`: they're the cards "exiled with"
//! the spell and the permanent it becomes (Murktide Regent), found with
//! [`EXILED_WITH_IT`].

use super::{cast_method, spend_context, KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::Illegal;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::mana::{CostNeed, FedToDelve, ManaCost, ManaSymbol, ManaType};
use crate::mana_abilities::{activate_planned, plan_payment_by, ManaSource};
use crate::object::{CastMethod, Characteristics, Zone};
use crate::payment_rules;
use crate::replacement::{EtbInfo, MoveEv, ReplEvent};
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
        let there = g.player(p).graveyard.len() as u32;
        if let Some((plan, _)) = plan_with_fed_cards(g, p, spell, &chars, &method, cost, there) {
            for (src, types) in plan {
                activate_planned(g, p, &src, types, Some(spell));
            }
        }
        let cards = g.player(p).graveyard.clone();
        if n == 0 || cards.is_empty() {
            return Ok(());
        }
        let max = n.min(cards.len() as u32);
        let candidates: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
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
                    && v.iter().collect::<BTreeSet<_>>().len() == v.len() =>
            {
                v.iter().filter_map(|e| e.object()).collect()
            }
            _ => default_choice(g, p, spell, &method, cost, &cards, max),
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
        let there = g.player(p).graveyard.iter().filter(|c| **c != card).count() as u32;
        let fed = plan_with_fed_cards(g, p, card, chars, method, cost, there).map_or(0, |x| x.1);
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(there + fed);
        }
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        (name == EXILED_WITH_IT).then(|| g.cast_info(ctx).is_some_and(|c| c.delved.contains(&id)))
    }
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
/// delve of a spell with the characteristics `chars` to exile ("Sacrifice this creature: Add
/// {B}{B}."): nontoken permanents `p` owns (a token isn't a card and ceases to exist, CR
/// 111.7; a card goes to its owner's graveyard, CR 400.3) that nothing would put somewhere
/// else instead (Rest in Peace, CR 614.6). Left out, so that a cast that needs them isn't
/// offered (register `default-cost-helpers`): an ability that costs mana itself (Chromatic
/// Star) or takes other objects, and a permanent sacrificed to another one's ability
/// (Phyrexian Altar); every one of them for a spell that something other than mana and
/// delve may help pay for, one whose mana is restricted by its own text, and one cast "if
/// able" as something resolves, whose caster is asked about mana abilities later.
fn fed_by_mana_abilities(
    g: &Game,
    p: PlayerId,
    chars: &Characteristics,
    method: &CastMethod,
) -> Vec<ObjectId> {
    const PAY_TOO: [KeywordKind; 5] = [
        KeywordKind::Assist,
        KeywordKind::Convoke,
        KeywordKind::Harmonize,
        KeywordKind::Improvise,
        KeywordKind::Offering,
    ];
    let rules = payment_rules::spell_rules_for(chars, method);
    if PAY_TOO.iter().any(|k| chars.has_keyword(*k))
        || payment_rules::no_mana(&rules)
        || payment_rules::x_spend(&rules, 1).is_some()
        || g.special.casting_if_able == Some(p)
    {
        return Vec::new();
    }
    let sacrifices_itself = |a: &Ability| {
        matches!(&a.kind, AbilityKind::Activated(act) if act.is_mana_ability
            && act.cost.mana.as_ref().is_none_or(|m| m.is_zero())
            && act.cost.parts.iter().any(|c| matches!(c, CostPart::SacrificeSelf)))
    };
    g.permanents()
        .filter(|o| {
            o.controller == p
                && o.owner == p
                && !o.is_token()
                && o.chars.abilities.iter().any(sacrifices_itself)
        })
        .map(|o| o.id)
        .filter(|o| {
            !g.has_replacement_for(&ReplEvent::Move(MoveEv {
                obj: *o,
                to: Zone::Graveyard(p),
                pos: LibraryPosition::Top,
                cause: MoveCause::Sacrifice,
                by: Some(p),
                etb: EtbInfo::default(),
                source: None,
            }))
        })
        .collect()
}

/// CR 601.2g-h: a payment of `spell`'s total cost `cost` that exiles the `there` cards of
/// `p`'s graveyard for delve and also cards the payment's own mana abilities put there
/// first ([`fed_by_mana_abilities`]): the planned activations of those permanents' mana
/// abilities, in order, and how many of their cards are exiled. `None` if the cost can be
/// paid without them, or if no such payment is found. Whether the spell can be cast and how
/// it's paid for are both decided with this, so a cast that's offered can be paid for.
fn plan_with_fed_cards(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
    there: u32,
) -> Option<(Vec<(ManaSource, Vec<ManaType>)>, u32)> {
    let m = cost.mana.as_ref()?;
    let left = generic(m).checked_sub(there).filter(|n| *n > 0)?;
    let permanents = fed_by_mana_abilities(g, p, chars, method);
    if permanents.is_empty() {
        return None;
    }
    let mut spend = spend_context(g, p, spell, chars, method, cost, KeywordKind::Delve);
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
    };
    let mut plan = plan_payment_by(g, p, &need, &spend, Some(spell))?;
    let exiled: Vec<ObjectId> = plan
        .iter()
        .filter(|(s, _)| s.delved)
        .map(|x| x.0.obj)
        .collect();
    // Another ability of such a permanent that the payment uses comes before its sacrifice
    // ("{T}: Add {B}. Sacrifice this artifact: Add {B}.", Skull of Ramos).
    plan.retain(|(s, _)| exiled.contains(&s.obj));
    let simple = |s: &ManaSource| s.mana.is_none() && s.sac_count == 0 && s.tap_count == 0;
    (!exiled.is_empty() && plan.iter().all(|(s, _)| simple(s)))
        .then_some((plan, exiled.len() as u32))
}

/// The default choice: no cards if the cost can be paid otherwise; else the fewest cards
/// (from the bottom of the graveyard, those another part of the cost could exile last) that
/// make the rest payable, judged as the payment will be, or failing that roughly (what
/// restricts mana ignored: something else may help pay, or the permission the spell is cast
/// with may allow more).
fn default_choice(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    method: &CastMethod,
    cost: &Cost,
    cards: &[ObjectId],
    max: u32,
) -> Vec<ObjectId> {
    let Some(m) = cost.mana.as_ref() else {
        return Vec::new();
    };
    let chars = g.obj(spell).chars.clone();
    let spend = spend_context(g, p, spell, &chars, method, cost, KeywordKind::Delve);
    let mut cards = cards.to_vec();
    cards.sort_by_key(|c| spend.cost_needs.iter().any(|n| n.pool.contains(c)));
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
        g.can_pay_cost_optimistic(p, &rest, Some(spell), &chars)
    };
    let k = (0..=max)
        .find(payable)
        .or_else(|| (0..=max).find(roughly))
        .unwrap_or(max);
    cards.truncate(k as usize);
    cards
}

inventory::submit! { KeywordRegistration(&Delve) }
