//! Several payments of life in one cost (CR 119.4, 601.2h). The life paid for the symbols of a mana
//! cost (Phyrexian ones, {B} with K'rrik, Son of Yawgmoth) is one payment (register
//! `phyrexian-symbols-of-a-cost-one-life-payment`); an additional cost of life (Terror of the
//! Peaks: "Spells your opponents cast that target this creature cost an additional 3 life to
//! cast.") is one of its own, made before or after it as the player chooses (register
//! `life-payments-of-a-cost-in-the-order-chosen`). Life one cost asks for several times, as Liesa,
//! Shroud of Dusk's commander tax does, is one payment of the total (register
//! `commander-tax-in-life-one-payment`).
//!
//! In what order they're made matters only where paying life may do something else than take that
//! much from the player's life total ([`changed`]): Ashiok, Wicked Manipulator ("If you would pay
//! life while your library has at least that many cards in it, exile that many cards from the top
//! of your library instead."), Bloodletter of Aclazotz and Selenia's Curse (twice that much is
//! lost), Enduring Angel (the life total becomes 3 instead of 0). There,
//!
//! * the payments are made in a copy of the game to see what an order comes to ([`made`]);
//! * a cost can be paid if they can all be made in some order ([`payable`]);
//! * the player chooses the first, if something else comes of another ([`choose_first`]);
//! * how many of the symbols left to the automatic payment are paid with life is settled before
//!   any of the cost is paid ([`symbol_ways`]), so that this payment is ordered too.
//!
//! Elsewhere the payments can be made if the player has the life for all of them, in the order
//! written.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{ManaSymbol, SpendContext};
use crate::types::*;
use std::collections::BTreeSet;

/// How many payments may follow the first for every order of them to be looked at; of more, only
/// the one with the greatest first.
const ORDERED: usize = 5;

/// The payments of life among the cost parts `parts`, in the order written.
pub(crate) fn amounts<'a>(
    g: &Game,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
) -> Vec<u32> {
    let amount = |part: &CostPart| match part {
        CostPart::PayLife(v) => Some(g.eval_value(v, ctx).max(0) as u32).filter(|n| *n > 0),
        _ => None,
    };
    parts.into_iter().filter_map(amount).collect()
}

/// Whether paying life may do something else than take that much from `p`'s life total: something
/// else is done instead ([`crate::kw::replaces_paying_life`]), or an effect replaces losing life.
pub(crate) fn changed(g: &Game, p: PlayerId) -> bool {
    fn on_losing(e: &ReplacementEvent) -> bool {
        match e {
            ReplacementEvent::LoseLife(_) | ReplacementEvent::LifeReducedTo { .. } => true,
            ReplacementEvent::Where { event, .. } => on_losing(event),
            _ => false,
        }
    }
    let statics = g.statics.replacements.iter().map(|(.., d)| d);
    let others = g.replacements.iter().map(|r| &r.def);
    crate::kw::replaces_paying_life(g, p, 1) || statics.chain(others).any(|d| on_losing(&d.event))
}

/// Whether the payments of life of a cost with the parts `parts` can be judged only together: one
/// of them may leave the player with more life than another needs (Enduring Angel).
pub(crate) fn judged_together<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
) -> bool {
    amounts(g, parts, ctx).len() > 1 && changed(g, p)
}

/// Whether the payments of life of a cost with the parts `parts` can all be made, one after
/// another (CR 119.4, 601.2h: partial payments aren't allowed): each from the life total the
/// earlier ones left, in some order. `gained`: the life `p` gains first
/// ([`crate::cost_needs::life_gained_meanwhile`]). (One payment, with none gained, is checked with
/// the cost's other parts.)
pub(crate) fn payable<'a>(
    g: &Game,
    p: PlayerId,
    parts: impl IntoIterator<Item = &'a CostPart>,
    ctx: &Ctx,
    gained: u32,
) -> bool {
    let amounts = amounts(g, parts, ctx);
    let life = g.player(p).life.saturating_add(gained as i32);
    amounts.len() < 2 && gained == 0 || payable_at(g, p, &amounts, ctx, life)
}

/// Whether `p` could make the payments `amounts` with the life total `life`.
pub(crate) fn payable_at(g: &Game, p: PlayerId, amounts: &[u32], ctx: &Ctx, life: i32) -> bool {
    let ok = |order: &[u32]| made(g, p, order, ctx, life).is_some();
    let other = |first: &u32| orders(amounts, *first).iter().any(|order| ok(order));
    ok(amounts) || changed(g, p) && distinct(amounts).iter().any(other)
}

/// What comes of payments of life: each amount with the life lost for it, whatever their order,
/// and the life left.
type Outcome = (Vec<(u32, i32)>, i32);

/// What comes of `p` making these payments of life in this order with the life total `life`, if
/// they can all be made.
fn made(g: &Game, p: PlayerId, order: &[u32], ctx: &Ctx, life: i32) -> Option<Outcome> {
    // Paid in a copy of the game, which is then dropped.
    let mut sim = g.clone();
    if sim.player(p).life != life {
        sim.players[p.idx()].life = life;
        crate::life_totals::share_team_life(&mut sim, p);
        sim.dirty = true;
    }
    let passive = |_| Box::new(crate::decision::PassiveAgent) as Box<dyn crate::decision::Agent>;
    sim.set_agents(g.players.iter().map(passive).collect());
    let mut pay = |n: u32| {
        let before = sim.player(p).life;
        let paid = sim.may_pay_life_for_cost(p, n, ctx) && sim.pay_life(p, n);
        paid.then(|| (n, before - sim.player(p).life))
    };
    let mut each: Vec<(u32, i32)> = crate::costs_export::untracked(|| {
        crate::replace_log::unlogged(|| order.iter().map(|n| pay(*n)).collect::<Option<_>>())
    })?;
    each.sort_unstable();
    Some((each, sim.player(p).life))
}

/// The amounts above 0, each once, in the order they come in.
fn distinct(amounts: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for n in amounts.iter().filter(|n| **n > 0) {
        if !out.contains(n) {
            out.push(*n);
        }
    }
    out
}

/// The orders of the payments `amounts` that start with one of `first`, up to [`ORDERED`].
fn orders(amounts: &[u32], first: u32) -> Vec<Vec<u32>> {
    fn add(made: &mut Vec<u32>, rest: &[u32], out: &mut Vec<Vec<u32>>) {
        if rest.is_empty() {
            out.push(made.clone());
        }
        for n in distinct(rest) {
            made.push(n);
            add(made, &without(rest, n), out);
            made.pop();
        }
    }
    let mut rest = without(amounts, first);
    rest.retain(|n| *n > 0);
    if rest.len() > ORDERED {
        rest.sort_by_key(|n| std::cmp::Reverse(*n));
        rest.insert(0, first);
        return vec![rest];
    }
    let mut out = Vec::new();
    add(&mut vec![first], &rest, &mut out);
    out
}

/// `amounts` without one `n`.
fn without(amounts: &[u32], n: u32) -> Vec<u32> {
    let mut rest = amounts.to_vec();
    if let Some(i) = rest.iter().position(|x| *x == n) {
        rest.remove(i);
    }
    rest
}

/// Which of the payments of life `amounts` that a cost still has (all of them, in the order
/// written) `p` makes first (CR 601.2h; register `life-payments-of-a-cost-in-the-order-chosen`).
/// They choose among those after which the others can be made, if it makes a difference which it
/// is; by default it's one that can leave them the most life, of those the greatest.
pub(crate) fn choose_first(
    g: &mut Game,
    p: PlayerId,
    amounts: &[u32],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> usize {
    let firsts = distinct(amounts);
    if firsts.len() < 2 {
        return 0;
    }
    if g.dirty {
        g.recompute();
    }
    if !changed(g, p) {
        return 0;
    }
    let life = g.player(p).life;
    // Each payment after which the others can be made, with what can come of making it first.
    let mut possible: Vec<(u32, BTreeSet<Outcome>)> = Vec::new();
    for first in firsts {
        let orders = orders(amounts, first);
        let come: BTreeSet<Outcome> = orders
            .iter()
            .filter_map(|o| made(g, p, o, ctx, life))
            .collect();
        if !come.is_empty() {
            possible.push((first, come));
        }
    }
    let chosen = if possible.iter().all(|(_, come)| *come == possible[0].1) {
        0
    } else {
        let most_left = |i: &usize| {
            let (first, come) = &possible[*i];
            (come.iter().map(|(_, left)| *left).max(), *first)
        };
        let default = (0..possible.len()).max_by_key(most_left).unwrap_or(0);
        let options = possible
            .iter()
            .map(|(n, _)| format!("Pay {n} life first"))
            .collect();
        let prompt = "Which payment of life do you make first?";
        g.ask_option_or(p, src, prompt, options, default)
    };
    let first = possible.get(chosen).map(|(n, _)| *n);
    amounts.iter().position(|n| Some(*n) == first).unwrap_or(0)
}

/// A way to pay a cost whose symbols are left to the automatic payment.
pub(crate) struct SymbolWay {
    /// The cost, in which mana pays for some of the symbols, and the life for the others is a
    /// payment like others.
    pub cost: Cost,
    /// That life, and the life announced for other symbols that it's one payment with (if it's 0,
    /// still a part of the cost).
    pub life: u32,
    pub announced: u32,
    /// How many of those others are Phyrexian symbols.
    phyrexian: u32,
}

impl SymbolWay {
    /// How the mana of its cost is spent.
    pub fn spend(&self, spend: &SpendContext) -> SpendContext {
        SpendContext {
            life_settled: true,
            life_permitted: spend.life_permitted || self.life > 2 * self.phyrexian,
            ..spend.clone()
        }
    }
}

/// The ways to pay the symbols of `cost` that life can pay for (CR 107.4f; K'rrik, Son of
/// Yawgmoth), the least life first, if the cost has another payment of life and it may matter in
/// what order they're made, or one of life announced for other symbols of it
/// ([`SpendContext::life_announced`]), which is the same payment. The mana of each is to be paid as
/// [`SymbolWay::spend`] says.
pub(crate) fn symbol_ways(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    spend: &SpendContext,
    ctx: &Ctx,
) -> Option<Vec<SymbolWay>> {
    let mana = cost.mana.as_ref()?;
    // (The life announced is the last payment of that amount written.)
    let same = |v: &Value| v.as_const() == Some(spend.life_announced as i32);
    let of_others = |part: &CostPart| matches!(part, CostPart::PayLife(v) if same(v));
    let others = (spend.life_announced > 0)
        .then(|| cost.parts.iter().rposition(of_others))
        .flatten();
    let announced = others.map_or(0, |_| spend.life_announced);
    let ordered = || !amounts(g, &cost.parts, ctx).is_empty() && changed(g, p);
    if spend.life_settled || announced == 0 && !ordered() {
        return None;
    }
    let life_for = crate::payment_rules::life_for_mana(g, p);
    let life = |s: ManaSymbol| crate::cost_rules::life_for_symbol(s, &life_for);
    if !mana.symbols.iter().any(|s| life(*s).is_some()) {
        return None;
    }
    // Which symbols: (those paid with mana, the life for the others, the Phyrexian ones of them).
    let mut ways: BTreeSet<(u32, u32, Vec<ManaSymbol>)> = [(0, 0, vec![])].into();
    for s in mana.symbols.iter().copied() {
        let mut more = BTreeSet::new();
        for (paid, phyrexian, with_mana) in ways {
            if let Some((n, of_symbol)) = life(s) {
                let phyrexian = phyrexian + u32::from(of_symbol);
                more.insert((paid + n, phyrexian, with_mana.clone()));
            }
            let mut with_mana = with_mana;
            with_mana.push(crate::cost_rules::paid_with_mana(s));
            more.insert((paid, phyrexian, with_mana));
        }
        ways = more;
    }
    let way = |(paid, phyrexian, symbols): (u32, u32, Vec<ManaSymbol>)| {
        let mut cost = cost.clone();
        cost.mana = Some(crate::mana::ManaCost {
            symbols: symbols.into_iter().collect(),
            ..mana.clone()
        });
        if paid > 0 {
            if let Some(i) = others {
                cost.parts.remove(i);
            }
            let life = Value::c((announced + paid) as i32);
            cost.parts.push(CostPart::PayLife(life));
        }
        SymbolWay {
            cost,
            life: paid,
            announced,
            phyrexian,
        }
    };
    Some(ways.into_iter().map(way).collect())
}

/// The way in which `p` pays `cost`, the total cost of `src`, if that's to be settled before any
/// of it is paid ([`symbol_ways`]): one that costs no more than permanents tapped for mana, or the
/// one they choose ([`crate::mana_abilities::life_for_symbols`]).
pub(crate) fn settle_symbols(
    g: &mut Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    spend: &SpendContext,
    ctx: &Ctx,
) -> Option<(Cost, SpendContext)> {
    let mut ways = symbol_ways(g, p, cost, spend, ctx)?;
    let chosen = if crate::kwa::bending::waterbends(cost) {
        // (What's tapped for that isn't among what the payments cost: the least life that does.)
        let payable = |w: &SymbolWay| g.mana_payable(p, &w.cost, src, &w.spend(spend), ctx);
        ways.iter().position(payable)
    } else {
        let planned = g.ways_with_life(p, &ways, src, spend, ctx);
        let (at, planned): (Vec<usize>, Vec<_>) = planned.into_iter().unzip();
        let mana = cost.mana.as_ref()?;
        let chosen = crate::mana_abilities::life_for_symbols::choose(g, p, mana, &planned);
        chosen.map(|k| at[k])
    };
    // (If it can be paid in none, paying with mana for all of them fails. Life for them wouldn't be
    // a payment of its own beside the life announced for others.)
    let none = (spend.life_announced > 0).then_some(0);
    let way = ways.swap_remove(chosen.or(none)?);
    let spend = way.spend(spend);
    // (As when it's paid with the mana, `mana_abilities::pay_mana`.)
    if let (true, Some(spell), true) = (spend.is_spell, spend.source, way.phyrexian > 0) {
        crate::kw::compleated::record_phyrexian_life(g, spell, way.phyrexian);
    }
    Some((way.cost, spend))
}
