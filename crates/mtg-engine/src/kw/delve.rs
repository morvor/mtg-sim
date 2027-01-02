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
//! exiled for delve too. When the cost can't be paid with the cards already there, or not with
//! permanents tapped for mana alone, the payment is planned with those permanents' cards too
//! ([`plan_with_fed_cards`]), and if it takes some, the mana abilities it uses are activated, as
//! far as those permanents', before the cards are chosen: in the order planned, so that one that
//! counts such a permanent makes its mana before that's sacrificed (Gaea's Cradle, then Blood
//! Vassal). If one counts the cards there (Crypt of Agadeem), they're all activated before any is
//! exiled ([`Ahead::counts_cards`]). Cards that another part of the cost needs (Underworld
//! Breach's escape cost, "exiling three other cards from your graveyard") aren't exiled for delve
//! ([`cost_order::spared`]).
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
use crate::mana_abilities::payments::{choose, Ways};
use crate::mana_abilities::price::{at_the_least, Price};
use crate::mana_abilities::{activate_plan, looking_ahead, not_needed, payable_by, Plan};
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
        let fed = |g: &Game, n: u32, instead: bool| {
            let judged = Judged {
                check_only: false,
                instead,
            };
            plan_with_fed_cards(g, p, spell, &chars, &method, cost, n, judged)
        };
        let fewer = |g: &Game, instead: bool| {
            let mut fewer = fewer_there(g, p, spell, &chars, &method, there);
            fewer.find_map(|n| fed(g, n, instead))
        };
        let unfed = |g: &Game| plan_with_cards_there(g, p, spell, &chars, &method, cost, there);
        // The payment that needs such cards; or the one that does without them, and if that doesn't
        // only tap permanents for mana, one that takes some: Blood Vassal sacrificed for {B}{B} and
        // exiled for {1} rather than 3 life paid.
        let mut known: Vec<Ahead> = fed(g, there, false).into_iter().collect();
        if known.is_empty() {
            match unfed(g) {
                Some((ahead, exiled, price)) => {
                    let look = !price.only_taps() && !g.special.short_search;
                    let instead = look.then(|| fed(g, there, true)).flatten();
                    if exiled > 0 || instead.is_some() {
                        known.push(ahead);
                    }
                    known.extend(instead);
                }
                None => known.extend(fewer(g, false)),
            }
        }
        let mut known = known.into_iter();
        if let Some(first) = known.next() {
            let others: Vec<Ahead> = known.collect();
            // (What's activated now is asked about now, and then it's all of the payment.)
            let now = first.until > 0 || !others.is_empty() || first.counts_cards(g, p, spell);
            let all = |_: &Game, _| false;
            let ways = Ways {
                plan: &|a: &Ahead| &a.plan,
                others: &|_: &Game| others.clone(),
                again: &|g: &Game, like: &Ahead| match like.cards {
                    0 => unfed(g).map(|(ahead, ..)| ahead),
                    _ => fed(g, there, true).or_else(|| fewer(g, true)),
                },
                make: &|g: &mut Game, a: &Ahead| {
                    activate_plan(g, p, &a.plan, &a.spend, Some(spell), all)?;
                    g.pay_life(p, a.plan.symbol_life).then_some(())
                },
                life_needed: first.spend.life_needed,
                fed: false,
            };
            let (ahead, chosen) = match (now, &cost.mana) {
                (true, Some(m)) => choose(g, p, m, Some(spell), first, &ways),
                _ => (first, None),
            };
            let all = ahead.plan.len();
            let whole = chosen.is_some() || ahead.counts_cards(g, p, spell);
            let until = if whole { all } else { ahead.until };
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
        let judged = Judged {
            check_only: true,
            instead: false,
        };
        let with_fed = |n| {
            let fed = plan_with_fed_cards(g, p, card, chars, method, cost, n, judged)?;
            Some(n + fed.cards)
        };
        let with_fewer = || {
            let mut fewer = fewer_there(g, p, card, chars, method, there).peekable();
            fewer.peek()?;
            // (Not if those there are enough.)
            let spend = SpendContext {
                check_only: true,
                any_payment: true,
                ..spend_context(g, p, card, chars, method, cost, KeywordKind::Delve)
            };
            let enough = plan_exiling(g, p, card, cost, cost.mana.as_ref()?, &spend, there);
            fewer.filter(|_| enough.is_none()).find_map(with_fed)
        };
        let most = with_fed(there).or_else(with_fewer).unwrap_or(0).max(there);
        if let Some(m) = cost.mana.as_mut() {
            m.reduce_generic(most);
        }
    }

    fn could_take(&self, g: &Game, p: PlayerId, spell: ObjectId, cost: &Cost) -> Option<CostNeed> {
        let n = cards_to_spare(g, p, spell, cost).len() as u32;
        Some(exiled_for_delve(g, p, spell, n))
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

/// With how many of the `there` cards that may be exiled for delve a payment is planned that also
/// exiles cards its mana abilities put there ([`plan_with_fed_cards`]), if none is found with all of
/// them: fewer, where a mana ability takes some ("{T}, Exile a card from your graveyard: Add one mana
/// of any color.", Molt Tender).
fn fewer_there(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    there: u32,
) -> impl Iterator<Item = u32> {
    let taken = could_be_fed(g, p, chars, method) > 0
        && crate::mana_abilities::could_take(g, p, &cards_there(g, p, spell));
    (0..there).rev().filter(move |_| taken)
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
#[derive(Clone)]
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

/// The payment of the mana `need` of `spell`'s total cost `cost`, once `n` cards are exiled for
/// delve and the spell's other keywords have taken `taken`, and what it's planned with
/// ([`super::plan_leaving`]).
#[allow(clippy::too_many_arguments)]
fn planned(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    need: &ManaCost,
    spend: &SpendContext,
    n: u32,
    mut taken: Vec<CostNeed>,
) -> Option<(Plan, SpendContext)> {
    let mut spend = spend.clone();
    spend.mana_paid_otherwise |= n > 0;
    if n > 0 {
        taken.push(exiled_for_delve(g, p, spell, n));
    }
    let by = KeywordKind::Delve;
    super::plan_leaving(g, p, spell, cost, need, &spend, by, taken)
}

/// What a payment with cards that its own mana abilities put into the graveyard is planned for
/// ([`plan_with_fed_cards`]).
#[derive(Clone, Copy)]
struct Judged {
    /// Whether there's one.
    check_only: bool,
    /// One that takes such a card although the cost can be paid without.
    instead: bool,
}

/// CR 601.2g-h: a payment of `spell`'s total cost `cost` that exiles the `there` cards of
/// `p`'s graveyard for delve and also cards the payment's own mana abilities put there
/// first ([`fed_by_mana_abilities`]). `None` if the cost can be paid without them (but for one
/// `instead`), or if no such payment is found. Whether the spell can be cast and how it's paid
/// for are both decided with this, so a cast that's offered can be paid for (but for mana that may
/// be spent only on some spells, which the check, `check_only`, counts for any: register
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
    judged: Judged,
) -> Option<Ahead> {
    let m = cost.mana.as_ref()?;
    let left = generic(m).checked_sub(there).filter(|n| *n > 0)?;
    let mut permanents = fed_by_mana_abilities(g, p, chars, method);
    if permanents.is_empty() {
        return None;
    }
    let mut spend = spend_context(g, p, spell, chars, method, cost, KeywordKind::Delve);
    spend.check_only = judged.check_only;
    let any = SpendContext {
        any_payment: true,
        ..spend.clone()
    };
    let unfed = less(m, there);
    let unneeded = || planned(g, p, spell, cost, &unfed, &any, there, vec![]).is_some();
    if !judged.instead && unneeded() {
        return None;
    }
    let one = u32::from(judged.instead);
    let need = less(m, there + one);
    spend.mana_paid_otherwise |= judged.instead;
    let (plan, spend) = loop {
        spend.fed = FedToDelve {
            permanents: permanents.clone(),
            generic: (left - one) as usize,
            one: judged.instead,
            ..Default::default()
        };
        let (plan, with) = planned(g, p, spell, cost, &need, &spend, there, vec![])?;
        // Not with the card of a permanent whose mana ability costs mana, but there may be a
        // payment with others' cards.
        let left_out = plan.iter().filter(|(s, _)| s.delved && s.mana.is_some());
        let left_out: Vec<ObjectId> = left_out.map(|(s, _)| s.obj).collect();
        if left_out.is_empty() {
            break (plan, with);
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
/// the `there` cards that may be ([`at_the_least`]), how many those are and what it costs: none of
/// its mana abilities has to be activated first unless one counts them.
fn plan_with_cards_there(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    chars: &Characteristics,
    method: &CastMethod,
    cost: &Cost,
    there: u32,
) -> Option<(Ahead, u32, Price)> {
    let m = cost.mana.as_ref()?;
    let max = generic(m).min(there);
    let feeds = || !fed_by_mana_abilities(g, p, chars, method).is_empty();
    if max == 0 && (generic(m) == 0 || !feeds()) || !plans_ahead(g, p, chars, method) {
        return None;
    }
    let spend = spend_context(g, p, spell, chars, method, cost, KeywordKind::Delve);
    let exiling = |g: &Game, n: usize| {
        let n = n as u32;
        let ahead = plan_exiling(g, p, spell, cost, m, &spend, n)?;
        let price = Price::of(g, p, &ahead.plan, &ahead.spend);
        Some(((ahead, n, price), price))
    };
    at_the_least(g, p, max as usize + 1, exiling)
}

/// The payment of the rest of the mana `m` of the total cost `cost` with `n` cards exiled for
/// delve, and what the keywords that pay after it could pay if it counts on them
/// ([`super::left_by_those_after`]), judged as the payment will be (`spend`), if there's one.
fn plan_exiling(
    g: &Game,
    p: PlayerId,
    spell: ObjectId,
    cost: &Cost,
    m: &ManaCost,
    spend: &SpendContext,
    n: u32,
) -> Option<Ahead> {
    let left = Cost {
        mana: Some(less(m, n)),
        parts: cost.parts.clone(),
    };
    let mut rests = super::left_by_those_after(g, p, spell, &left).into_iter();
    rests.find_map(|(rest, taken)| {
        let need = rest.mana?;
        let spend = SpendContext {
            mana_paid_otherwise: need != *m,
            ..spend.clone()
        };
        let (plan, spend) = planned(g, p, spell, cost, &need, &spend, n, taken)?;
        Some(Ahead {
            plan,
            need,
            spend,
            until: 0,
            cards: 0,
        })
    })
}

/// The default choice: no cards if permanents tapped for mana pay the cost; else the fewest of
/// `cards`, the first ones that the mana abilities paying the rest don't need, that have the rest
/// paid at the lowest price ([`at_the_least`]), judged as the payment will be (`spend`), or failing
/// that roughly (what restricts mana ignored: something else may help pay, or the permission the
/// spell is cast with may allow more).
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
    let planned = |g: &Game, k: usize| {
        let k = k as u32;
        let ahead = plan_exiling(g, p, spell, cost, m, spend, k)?;
        let price = Price::of(g, p, &ahead.plan, &ahead.spend);
        Some(((k, ahead), price))
    };
    let roughly = |k: &u32| {
        let rest = Cost::mana(less(m, *k));
        g.can_pay_cost_optimistic(p, &rest, Some(spell), &g.obj(spell).chars)
    };
    let k = match at_the_least(g, p, max as usize + 1, planned) {
        Some((k, ahead)) => {
            // (But for delve itself.)
            let mut with = ahead.spend;
            let own = exiled_for_delve(g, p, spell, k);
            if let Some(i) = with.cost_needs.iter().position(|n| *n == own) {
                with.cost_needs.remove(i);
            }
            let chosen = not_needed(g, &ahead.plan, &with, &cards, k as usize);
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
