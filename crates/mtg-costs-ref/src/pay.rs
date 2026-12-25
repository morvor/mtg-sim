//! Paying a locked-in total cost (CR 601.2g–h, 118.3, 605.3a, 702.51, 702.66, 702.126).
//!
//! The payment is a sequence of decisions in a fixed order that covers every legal outcome:
//!
//! 1. 601.2g, if the total cost includes a mana payment ({0} is none: README, reading 29): each
//!    mana ability of the payer's permanents, in battlefield order: skip it, or activate it for
//!    one of its outputs (once if its cost taps or sacrifices its source, else until it is
//!    skipped);
//! 2. tapping costs (`{T}`, `{Q}`, "tap an untapped creature you control"), then convoke and
//!    improvise taps (a permanent tapped first can still be sacrificed afterwards);
//! 3. sacrifices, discards, exiling from hand, counters, then exiling from the graveyard as
//!    a cost, then life (cards put into the graveyard by earlier costs can then be exiled,
//!    but not a discarded card that a replacement effect puts elsewhere:
//!    `Card::discard_misses_graveyard`);
//! 4. delve, then mana from the pool, symbol by symbol, in the order {W}{U}{B}{R}{G}, {C},
//!    {S}, restricted generic, generic.
//!
//! Each decision lists only the options from which the payment can still be completed. `search`
//! goes through the decisions; `assign` answers whether a payment can still be completed, on
//! counts of equal objects and equal mana, so the size of X hardly matters.

mod assign;
mod search;

#[cfg(test)]
mod brute;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

use crate::cost::TotalCost;
use crate::mana::ManaType;
use crate::model::{Game, ManaUnit, ObjId, PaidFor};
use crate::policy::{Bucket, ConvokePays, IllegalChoice, Policy, TraceEntry};
use search::Searcher;

/// A mana ability activated during the payment and the mana it produced.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ActivatedMana {
    pub source: ObjId,
    pub ability: usize,
    pub produced: Vec<ManaUnit>,
}

/// What was used to pay: one legal payment "shape".
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct PaymentShape {
    pub mana_abilities: Vec<ActivatedMana>,
    /// Tapped for `{T}` or "tap an untapped ... you control".
    pub tapped: Vec<ObjId>,
    pub untapped: Vec<ObjId>,
    pub convoked: Vec<(ObjId, ConvokePays)>,
    pub improvised: Vec<ObjId>,
    pub sacrificed: Vec<ObjId>,
    pub discarded: Vec<ObjId>,
    pub exiled_from_hand: Vec<ObjId>,
    pub exiled_from_graveyard: Vec<ObjId>,
    pub delved: Vec<ObjId>,
    pub counters_removed: Vec<(ObjId, String, u64)>,
    pub counters_added: Vec<(ObjId, String, u64)>,
    pub life_paid: u64,
    /// Mana spent from the pool and the bucket each paid, sorted.
    pub mana_spent: Vec<(Bucket, ManaUnit)>,
    /// Mana left in the pool afterwards (CR 106.4a), sorted.
    pub mana_left: Vec<ManaUnit>,
}

impl PaymentShape {
    /// No activated mana ability's whole output was left unspent.
    pub fn is_minimal(&self) -> bool {
        let left = counts(&self.mana_left);
        self.mana_abilities.iter().all(|a| {
            counts(&a.produced)
                .iter()
                .any(|(u, n)| left.get(u).is_none_or(|m| m < n))
        })
    }
    /// Mana spent per type (W, U, B, R, G, C), for quick checks.
    pub fn spent_types(&self) -> Vec<ManaType> {
        let mut v: Vec<ManaType> = self.mana_spent.iter().map(|(_, u)| u.ty).collect();
        v.sort();
        v
    }
}

fn counts(units: &[ManaUnit]) -> BTreeMap<&ManaUnit, usize> {
    let mut m = BTreeMap::new();
    for u in units {
        *m.entry(u).or_insert(0) += 1;
    }
    m
}

/// Why a payment failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayError {
    /// The cost can't be paid (CR 118.3, 118.6, 601.2h "Unpayable costs can't be paid").
    Unpayable,
    /// The policy chose an option that isn't legal (or can't lead to a complete payment).
    Illegal(Box<IllegalChoice>),
    /// The search exceeded its budget of explored states (or the payment has more decisions, or
    /// the cost more kinds of objects to take, than the search handles).
    Budget,
    NoSuchPlayer,
}

impl From<Box<IllegalChoice>> for PayError {
    fn from(e: Box<IllegalChoice>) -> Self {
        PayError::Illegal(e)
    }
}

/// A completed payment.
#[derive(Clone, Debug)]
pub struct Payment {
    pub shape: PaymentShape,
    /// The game after paying (permanents tapped or sacrificed, cards moved, life, counters,
    /// the pool's leftover mana).
    pub game: Game,
    pub trace: Vec<TraceEntry>,
}

/// Options for [`payment_shapes`].
#[derive(Clone, Copy, Debug)]
pub struct ShapeOptions {
    /// Leave out shapes that activate a mana ability whose whole output stays unspent.
    pub minimal: bool,
    /// Maximum number of search states explored: decisions reached while listing the shapes,
    /// and dead ends met while checking whether a payment can be completed.
    pub budget: usize,
}

impl Default for ShapeOptions {
    fn default() -> Self {
        ShapeOptions {
            minimal: true,
            budget: 2_000_000,
        }
    }
}

/// The mana buckets, in the order they are paid.
const BUCKETS: [Bucket; 9] = [
    Bucket::Color(crate::mana::Color::W),
    Bucket::Color(crate::mana::Color::U),
    Bucket::Color(crate::mana::Color::B),
    Bucket::Color(crate::mana::Color::R),
    Bucket::Color(crate::mana::Color::G),
    Bucket::Colorless,
    Bucket::Snow,
    Bucket::RestrictedGeneric,
    Bucket::Generic,
];

fn check(game: &Game, tc: &TotalCost) -> Result<(), PayError> {
    if game.player(tc.payer).is_none() {
        return Err(PayError::NoSuchPlayer);
    }
    Ok(())
}

/// Whether the total cost can be paid (CR 601.2g–h).
pub fn can_pay(game: &Game, tc: &TotalCost) -> Result<bool, PayError> {
    check(game, tc)?;
    if tc.unpayable {
        return Ok(false);
    }
    Searcher::new(game, tc, ShapeOptions::default().budget).exists()
}

/// Every legal way to pay the total cost, deduplicated and sorted.
pub fn payment_shapes(
    game: &Game,
    tc: &TotalCost,
    opts: ShapeOptions,
) -> Result<Vec<PaymentShape>, PayError> {
    check(game, tc)?;
    if tc.unpayable {
        return Ok(vec![]);
    }
    let mut s = Searcher::new(game, tc, opts.budget);
    let found = s.all()?;
    let shapes: BTreeSet<PaymentShape> = found
        .into_iter()
        .map(|log| s.shape(&log))
        .filter(|sh| !opts.minimal || sh.is_minimal())
        .collect();
    Ok(shapes.into_iter().collect())
}

/// Pays the total cost, answering each decision with `policy`.
pub fn pay(game: &Game, tc: &TotalCost, policy: &mut Policy<'_>) -> Result<Payment, PayError> {
    check(game, tc)?;
    if tc.unpayable {
        return Err(PayError::Unpayable);
    }
    Searcher::new(game, tc, ShapeOptions::default().budget).follow(policy)
}

/// Convenience: the characteristics a payment is for.
pub fn paid_for_spell(tc: &TotalCost) -> Option<&crate::model::Chars> {
    match &tc.paid_for {
        PaidFor::Spell(c) => Some(c),
        PaidFor::Ability(_) => None,
    }
}
