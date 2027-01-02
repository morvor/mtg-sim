//! How much life is paid for the symbols of a cost that life can pay for (CR 107.4f; {B} with
//! K'rrik, Son of Yawgmoth), where that's settled before any of the cost is paid, as the life is
//! one of several payments or part of one ([`crate::life_payments::settle_symbols`]). It's chosen
//! as every payment of mana is ([`super::payments`], register `automatic-mana-payment`), the life
//! being among what the payments cost.

use super::as_made::{Before, Kinds};
use super::payments::{self, Ways};
use super::price::Price;
use super::Payment;
use crate::game::Game;
use crate::mana::{ManaCost, SpendContext};
use crate::types::*;

/// A way to pay a cost: with mana for some of its symbols, and life for the others.
pub(crate) struct WithLife {
    pub mana: ManaCost,
    /// How the mana may be spent, and the cost's source, if the cost uses it itself.
    pub spend: SpendContext,
    pub reserve: Option<ObjectId>,
    /// The life for those symbols, and the life already settled that's one payment with it.
    pub life: u32,
    pub announced: u32,
}

impl WithLife {
    fn planned(&self, g: &Game, p: PlayerId) -> Option<Payment> {
        let mut payment = Payment::planned(g, p, &self.mana, &self.spend, self.reserve)?;
        payment.plan.symbol_life += self.life;
        Some(payment)
    }

    /// What that `payment` costs `p` besides permanents tapped for mana.
    fn price(&self, g: &Game, p: PlayerId, payment: &Payment) -> Price {
        // (The life for the symbols is the payment's, not one of the rest of the cost.)
        let spend = SpendContext {
            life_needed: self.spend.life_needed.saturating_sub(self.life),
            ..self.spend.clone()
        };
        Price::of(g, p, &payment.plan, &spend)
    }

    fn make(&self, g: &mut Game, p: PlayerId, payment: &Payment) -> Option<()> {
        payment.make(g, p, &self.mana, self.reserve, true)?;
        let life = self.announced + self.life;
        (life == 0 || g.pay_life(p, life)).then_some(())
    }
}

/// What paying in one of the `ways` costs `p` besides permanents tapped for mana, at least.
pub(crate) fn price(g: &Game, p: PlayerId, ways: &[WithLife]) -> Option<Price> {
    let price = |way: &WithLife| Some(way.price(g, p, &way.planned(g, p)?));
    ways.iter().filter_map(price).min()
}

/// Which of the `ways` to pay a cost, of which `mana` is the mana, `p` chooses, those with the
/// least life first: by default the one that costs least. `None` if it can be paid in none.
pub(crate) fn choose(
    g: &mut Game,
    p: PlayerId,
    mana: &ManaCost,
    ways: &[WithLife],
) -> Option<usize> {
    let planned = |g: &Game, way: usize| {
        let most = g.special.payment_limits.symbol_life;
        let allowed = most.is_none_or(|most| ways[way].life <= most);
        let payment = allowed.then(|| ways[way].planned(g, p))??;
        Some((way, payment))
    };
    let mut others: Vec<(usize, Payment)> =
        (0..ways.len()).filter_map(|way| planned(g, way)).collect();
    let price = |k: &usize| {
        let (way, payment) = &others[*k];
        ways[*way].price(g, p, payment)
    };
    let cheapest = (0..others.len()).min_by_key(price)?;
    let first = others.remove(cheapest);
    // (A mana ability's own cost is paid as it was planned with the rest.)
    if g.mana_planned.is_some() {
        return Some(first.0);
    }
    let spend = &ways[first.0].spend;
    let of_symbols = ways[first.0].announced + ways[first.0].life;
    let offered = Ways {
        plan: &|(_, payment): &(usize, Payment)| &payment.plan,
        others: &|_: &Game| others.clone(),
        again: &|g: &Game, (way, _): &(usize, Payment)| planned(g, *way),
        make: &|g: &mut Game, (way, payment): &(usize, Payment)| ways[*way].make(g, p, payment),
        life_needed: spend.life_needed.saturating_sub(of_symbols),
        fed: spend.fed.first.is_some(),
    };
    let mut offered = payments::each_payment(g, p, first, &offered);
    let (k, _) = payments::ask(g, p, mana, spend.source, &offered, false);
    let asked = offered.payments.len() > 1;
    let (way, payment) = offered.payments.swap_remove(k).payment;
    if asked {
        // The mana of that way is then paid as chosen: that isn't asked about again.
        let chosen = &ways[way];
        let pay = |g: &mut Game| {
            let paid = payment.make(g, p, &chosen.mana, chosen.reserve, true);
            paid.map(|_| ())
        };
        let before = Before::new(g, p, Kinds::default());
        let costs = before.cost_of(chosen.spend.life_needed, pay);
        g.special.payment_chosen = costs.map(|(costs, _)| costs);
    }
    Some(way)
}
