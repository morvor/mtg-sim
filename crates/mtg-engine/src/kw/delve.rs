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
//! payment is planned with those permanents' cards too ([`plan_with_fed_cards`]), and the
//! mana abilities it uses are activated, as far as those permanents', before the cards are
//! chosen: in the order planned, so that one that counts such a permanent makes its mana
//! before that's sacrificed (Gaea's Cradle, then Blood Vassal). If one counts the cards there
//! (Crypt of Agadeem), they're all activated before any is exiled ([`Ahead::counts_cards`]).
//! Cards that another part of the cost needs (Underworld Breach's escape cost, "exiling three
//! other cards from your graveyard") aren't exiled for delve ([`cost_order::spared`]).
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
use crate::mana::{CostNeed, FedToDelve, ManaCost, ManaSymbol, SpendContext};
use crate::mana_abilities::{
    activate_plan, looking_ahead, not_needed, payable_by, plan_payment_by, Plan,
};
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

    fn activate_mana_abilities_first(
        &self,
        g: &mut Game,
        p: PlayerId,
        spell: ObjectId,
        cost: &Cost,
    ) {
        let chars = g.obj(spell).chars.clone();
        let method = cast_method(g, spell);
        let there = cards_to_spare(g, p, spell, cost).len() as u32;
        let ahead = plan_with_fed_cards(g, p, spell, &chars, &method, cost, there, false)
            .or_else(|| plan_with_cards_there(g, p, spell, &chars, &method, cost, there));
        if let Some(ahead) = ahead {
            let all = ahead.plan.len();
            let counts_cards = ahead.counts_cards(g, p, spell);
            let until = if counts_cards { all } else { ahead.until };
            let enough = |_: &Game, activated| activated == until;
            activate_plan(g, p, &ahead.plan, &ahead.spend, Some(spell), enough);
        }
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
        let method = cast_method(g, spell);
        let chars = g.obj(spell).chars.clone();
        let spared =
            |g: &Game, cards: Vec<ObjectId>| cost_order::spared(g, p, &cost.parts, spell, cards);
        // (From the bottom of the graveyard, those another part of the cost could exile last.)
        let spend = spend_context(g, p, spell, &chars, &method, cost, KeywordKind::Delve);
        let mut cards = cards_there(g, p, spell);
        cards.sort_by_key(|c| spend.cost_needs.iter().any(|n| n.pool.contains(c)));
        let cards = spared(g, cards);
        if n == 0 || cards.is_empty() {
            return Ok(());
        }
        let max = n.min(cards.len() as u32);
        let candidates: Vec<Entity> = cards_there(g, p, spell)
            .into_iter()
            .filter(|c| spared(g, vec![*c]).len() == 1)
            .map(Entity::Object)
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
        let exiled = exile(g, p, spell, &chosen);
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
        let there = cards_to_spare(g, p, card, cost).len() as u32;
        let fed = plan_with_fed_cards(g, p, card, chars, method, cost, there, true);
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(there + fed.map_or(0, |x| x.cards));
        }
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        (name == EXILED_WITH_IT).then(|| g.cast_info(ctx).is_some_and(|c| c.delved.contains(&id)))
    }
}

fn objects(v: &[Entity]) -> Vec<ObjectId> {
    v.iter().filter_map(|e| e.object()).collect()
}

/// CR 601.2h: exiles `cards` for the delve of `spell` as its cost is paid, at the same time.
/// Returns those that are then in exile.
fn exile(g: &mut Game, p: PlayerId, spell: ObjectId, cards: &[ObjectId]) -> Vec<ObjectId> {
    let moves = cards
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
    let moved = g.move_objects(moves).into_iter().flatten();
    moved.filter(|o| g.obj(*o).zone == Zone::Exile).collect()
}

/// `m` once `k` of its generic mana are paid with exiled cards.
fn less(m: &ManaCost, k: u32) -> ManaCost {
    let mut rest = m.clone();
    rest.reduce_generic(k);
    rest
}

/// The cards in `p`'s graveyard that delve may exile for `spell`, which leaves the graveyard
/// before that if it's cast from there (CR 601.2a). Not a token just sacrificed for mana: it
/// isn't a card (CR 108.2b), and can't leave the graveyard (CR 111.8).
fn cards_there(g: &Game, p: PlayerId, spell: ObjectId) -> Vec<ObjectId> {
    let there = g.player(p).graveyard.iter().copied();
    there
        .filter(|c| *c != spell && g.obj(*c).is_card())
        .collect()
}

/// [`cards_there`] without those the other parts of `cost` need ([`cost_order::spared`]).
fn cards_to_spare(g: &Game, p: PlayerId, spell: ObjectId, cost: &Cost) -> Vec<ObjectId> {
    cost_order::spared(g, p, &cost.parts, spell, cards_there(g, p, spell))
}

/// `n` cards of `p`'s graveyard, exiled for delve: no mana ability can exile those too
/// ("{T}, Exile a card from your graveyard: Add one mana of any color.", Molt Tender).
fn exiled_for_delve(g: &Game, p: PlayerId, spell: ObjectId, n: u32) -> CostNeed {
    CostNeed {
        pool: cards_there(g, p, spell),
        count: n as usize,
        taps: false,
    }
}

/// The permanents whose card their own mana ability would put into `p`'s graveyard, for the
/// delve of a spell with the characteristics `chars` to exile
/// ([`cost_order::sacrificed_for_own_mana`]), if mana abilities may be activated before the
/// cards are chosen ([`plans_ahead`]).
fn fed_by_mana_abilities(
    g: &Game,
    p: PlayerId,
    chars: &Characteristics,
    method: &CastMethod,
) -> Vec<ObjectId> {
    if plans_ahead(g, p, chars, method) {
        cost_order::sacrificed_for_own_mana(g, p)
    } else {
        Vec::new()
    }
}

/// How many cards mana abilities could at most put into `p`'s graveyard for the delve of a
/// spell with the characteristics `chars` to exile: none if it hasn't delve.
pub(crate) fn could_be_fed(
    g: &Game,
    p: PlayerId,
    chars: &Characteristics,
    method: &CastMethod,
) -> u32 {
    match chars.has_keyword(KeywordKind::Delve) {
        true => fed_by_mana_abilities(g, p, chars, method).len() as u32,
        false => 0,
    }
}

/// Whether mana abilities may be activated before the cards to exile are chosen, for a spell
/// with the characteristics `chars`. Not for one that something other than mana and delve may
/// help pay for, one whose mana is restricted by its own text, and one cast "if able" as
/// something resolves, whose caster is asked about mana abilities later (register
/// `default-cost-helpers`).
fn plans_ahead(g: &Game, p: PlayerId, chars: &Characteristics, method: &CastMethod) -> bool {
    let rules = payment_rules::spell_rules_for(chars, method);
    !(cost_order::PAY_TOO.iter().any(|k| chars.has_keyword(*k))
        || payment_rules::no_mana(&rules)
        || payment_rules::x_spend(&rules, 1).is_some()
        || g.special.casting_if_able == Some(p))
}

/// Whether delve could exile the card of a permanent sacrificed for its own mana for a spell with
/// the characteristics `chars`, a payment that isn't planned ([`plans_ahead`]).
pub(crate) fn leaves_out_fed_cards(
    g: &Game,
    p: PlayerId,
    chars: &Characteristics,
    method: &CastMethod,
) -> bool {
    chars.has_keyword(KeywordKind::Delve)
        && !plans_ahead(g, p, chars, method)
        && !cost_order::sacrificed_for_own_mana(g, p).is_empty()
}

/// A payment planned before the cards to exile are chosen.
struct Ahead {
    /// The mana abilities it activates, in order, what's paid with their mana (the cost without
    /// the generic mana cards are exiled for), and what that's spent on.
    plan: Plan,
    need: ManaCost,
    spend: SpendContext,
    /// How many of them are activated before the cards are chosen: until all the cards they
    /// put into the graveyard for delve ([`plan_with_fed_cards`]) are there.
    until: usize,
    /// How many cards those are.
    cards: u32,
}

impl Ahead {
    /// Whether the mana abilities make less once the cards there are exiled for delve, as one
    /// counts them ("{2}, {T}: Add {B} for each black creature card in your graveyard.", Crypt
    /// of Agadeem). They're activated before that (CR 601.2g-h).
    fn counts_cards(&self, g: &Game, p: PlayerId, spell: ObjectId) -> bool {
        let mut then = looking_ahead(g);
        exile(&mut then, p, spell, &cards_there(g, p, spell));
        if then.dirty {
            then.recompute();
        }
        !payable_by(&then, p, &self.need, &self.spend, Some(spell))
    }
}

/// CR 601.2g-h: a payment of `spell`'s total cost `cost` that exiles the `there` cards of
/// `p`'s graveyard for delve and also cards the payment's own mana abilities put there
/// first ([`fed_by_mana_abilities`]). `None` if the cost can be paid without them, or if no
/// such payment is found. Whether the spell can be cast and how it's paid for are both decided
/// with this, so a cast that's offered can be paid for (but for mana that may be spent only on
/// some spells, which the check, `check_only`, counts for any: register
/// `castability-is-optimistic`).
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
) -> Option<Ahead> {
    let m = cost.mana.as_ref()?;
    let left = generic(m).checked_sub(there).filter(|n| *n > 0)?;
    let mut permanents = fed_by_mana_abilities(g, p, chars, method);
    if permanents.is_empty() {
        return None;
    }
    let mut spend = spend_context(g, p, spell, chars, method, cost, KeywordKind::Delve);
    spend.check_only = check_only;
    if there > 0 {
        spend.cost_needs.push(exiled_for_delve(g, p, spell, there));
    }
    let need = crate::as_though::payment_cost(g, p, &less(m, there));
    if payable_by(g, p, &need, &spend, Some(spell)) {
        return None;
    }
    let plan = loop {
        spend.fed = FedToDelve {
            permanents: permanents.clone(),
            generic: left as usize,
            ..Default::default()
        };
        let plan = plan_payment_by(g, p, &need, &spend, Some(spell))?;
        // Not with the card of a permanent whose mana ability costs mana, but there may be a
        // payment with others' cards.
        let left_out = plan.iter().filter(|(s, _)| s.delved && s.mana.is_some());
        let left_out: Vec<ObjectId> = left_out.map(|(s, _)| s.obj).collect();
        if left_out.is_empty() {
            break plan;
        }
        permanents.retain(|o| !left_out.contains(o));
    };
    let last = plan.iter().rposition(|(s, _)| s.delved)?;
    let cards = plan.iter().filter(|(s, _)| s.delved).count() as u32;
    Some(Ahead {
        plan,
        need,
        spend,
        until: last + 1,
        cards,
    })
}

/// The payment of `spell`'s total cost `cost` that exiles for delve as few as it can do with of
/// the `there` cards that may be, if it needs some: none of its mana abilities has to be
/// activated first unless one counts them.
fn plan_with_cards_there(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
    there: u32,
) -> Option<Ahead> {
    let m = cost.mana.as_ref()?;
    let max = generic(m).min(there);
    if max == 0 || !plans_ahead(g, p, chars, method) {
        return None;
    }
    let spend = spend_context(g, p, spell, chars, method, cost, KeywordKind::Delve);
    let exiling = |n: u32| Some((n, plan_exiling(g, p, spell, m, &spend, n)?));
    let (n, ahead) = (0..=max).find_map(exiling)?;
    (n > 0).then_some(ahead)
}

/// The payment of the rest of the mana `m` with `n` cards exiled for delve, judged as the
/// payment will be (`spend`), if there's one.
fn plan_exiling(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    m: &ManaCost,
    spend: &SpendContext,
    n: u32,
) -> Option<Ahead> {
    let need = crate::as_though::payment_cost(g, p, &less(m, n));
    let mut spend = spend.clone();
    if n > 0 {
        spend.cost_needs.push(exiled_for_delve(g, p, spell, n));
    }
    let plan = plan_payment_by(g, p, &need, &spend, Some(spell))?;
    Some(Ahead {
        plan,
        need,
        spend,
        until: 0,
        cards: 0,
    })
}

/// The default choice: no cards if the cost can be paid otherwise; else the fewest of
/// `cards`, the first ones that the mana abilities paying the rest don't need, that make the rest
/// payable, judged as the payment will be (`spend`), or failing that roughly (what restricts mana
/// ignored: something else may help pay, or the permission the spell is cast with may allow more).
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
    let planned = |k: u32| Some((k, plan_exiling(g, p, spell, m, spend, k)?));
    let roughly = |k: &u32| {
        let rest = Cost::mana(less(m, *k));
        g.can_pay_cost_optimistic(p, &rest, Some(spell), &g.obj(spell).chars)
    };
    let k = match (0..=max).find_map(planned) {
        Some((k, ahead)) => {
            let chosen = not_needed(g, &ahead.plan, spend, &cards, k as usize);
            if chosen.len() == k as usize {
                return chosen;
            }
            k
        }
        None => (0..=max).find(roughly).unwrap_or(max),
    };
    cards.truncate(k as usize);
    cards
}

inventory::submit! { KeywordRegistration(&Delve) }
