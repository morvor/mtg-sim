//! Paying a locked-in total cost (CR 601.2g–h, 118.3, 605.3a, 702.51, 702.66, 702.126).
//!
//! The payment is a sequence of decisions in a fixed order that covers every legal outcome:
//!
//! 1. 601.2g: each mana ability of the payer's permanents, in battlefield order: skip it, or
//!    activate it for one of its outputs (each at most once per payment);
//! 2. tapping costs (`{T}`, `{Q}`, "tap an untapped creature you control"), then convoke and
//!    improvise taps (a permanent tapped first can still be sacrificed afterwards);
//! 3. sacrifices, discards, exiling from hand, counters, then exiling from the graveyard as
//!    a cost, then life (cards put into the graveyard by earlier costs can then be exiled,
//!    but not a discarded card that a replacement effect puts elsewhere:
//!    `Card::discard_misses_graveyard`);
//! 4. delve, then mana from the pool, symbol by symbol, in the order {W}{U}{B}{R}{G}, {C},
//!    {S}, restricted generic, generic.
//!
//! Each decision lists only the options from which the payment can still be completed.

use std::collections::BTreeSet;

use crate::cost::{NonManaCost, TotalCost};
use crate::mana::{ManaCost, ManaType, Symbol, COLORS};
use crate::model::{
    Card, CardType, Filter, Game, ManaAbility, ManaSource, ManaUnit, ObjId, PaidFor, PlayerId,
};
use crate::policy::{
    Bucket, Choice, ConvokePays, Decision, DecisionKind, IllegalChoice, Policy, TraceEntry,
};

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
        self.mana_abilities
            .iter()
            .all(|a| !contains_multiset(&self.mana_left, &a.produced))
    }
    /// Mana spent per type (W, U, B, R, G, C), for quick checks.
    pub fn spent_types(&self) -> Vec<ManaType> {
        let mut v: Vec<ManaType> = self.mana_spent.iter().map(|(_, u)| u.ty).collect();
        v.sort();
        v
    }
}

fn contains_multiset(hay: &[ManaUnit], needles: &[ManaUnit]) -> bool {
    let mut left: Vec<&ManaUnit> = hay.iter().collect();
    for n in needles {
        match left.iter().position(|h| *h == n) {
            Some(i) => {
                left.remove(i);
            }
            None => return false,
        }
    }
    true
}

/// Why a payment failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PayError {
    /// The cost can't be paid (CR 118.3, 118.6, 601.2h "Unpayable costs can't be paid").
    Unpayable,
    /// The policy chose an option that isn't legal (or can't lead to a complete payment).
    Illegal(Box<IllegalChoice>),
    /// The search exceeded its budget of explored states.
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
    /// Maximum number of search states explored.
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

#[derive(Clone, Debug, PartialEq, Eq)]
enum Step {
    ManaAbility(ObjId, usize),
    Cost(usize),
    Loyalty,
    Convoke(ObjId),
    Improvise(ObjId),
    Life,
    Delve,
    Spend,
}

/// Sub-state of a multi-choice step.
#[derive(Clone, Debug, Default)]
struct Sub {
    started: bool,
    chosen: u32,
    after: Option<usize>,
    cands: Vec<ObjId>,
    /// Spend: current bucket and the lowest class index allowed.
    bucket: usize,
    classes: Vec<(ManaUnit, u64)>,
}

#[derive(Clone, Debug)]
struct St {
    game: Game,
    rem: Rem,
    shape: PaymentShape,
    pos: usize,
    sub: Sub,
}

/// Remaining requirement, per bucket.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Rem {
    colored: [u64; 5],
    colorless: u64,
    snow: u64,
    restricted: u64,
    generic: u64,
}

impl Rem {
    fn get(&self, b: Bucket) -> u64 {
        match b {
            Bucket::Color(c) => self.colored[c.index()],
            Bucket::Colorless => self.colorless,
            Bucket::Snow => self.snow,
            Bucket::RestrictedGeneric => self.restricted,
            Bucket::Generic => self.generic,
        }
    }
    fn dec(&mut self, b: Bucket) {
        let v = match b {
            Bucket::Color(c) => &mut self.colored[c.index()],
            Bucket::Colorless => &mut self.colorless,
            Bucket::Snow => &mut self.snow,
            Bucket::RestrictedGeneric => &mut self.restricted,
            Bucket::Generic => &mut self.generic,
        };
        *v = v.saturating_sub(1);
    }
    fn total(&self) -> u64 {
        self.colored
            .iter()
            .fold(0u64, |a, c| a.saturating_add(*c))
            .saturating_add(self.colorless)
            .saturating_add(self.snow)
            .saturating_add(self.restricted)
            .saturating_add(self.generic)
    }
    fn any_generic(&self) -> bool {
        self.restricted > 0 || self.generic > 0
    }
    /// Pays one generic (restricted first: convoke, improvise and delve aren't mana, so the
    /// X restriction doesn't limit them, and leaving unrestricted generic is never worse).
    fn pay_generic(&mut self) {
        if self.restricted > 0 {
            self.restricted -= 1;
        } else {
            self.generic = self.generic.saturating_sub(1);
        }
    }
}

/// One resource that may still pay part of the cost, for the search's bound
/// (`Searcher::bound_holds`): `times` uses of one of `alternatives`, each a list of units given
/// as the set of buckets (bits in `BUCKETS` order) each unit could pay.
struct Resource {
    times: u64,
    alternatives: Vec<Vec<u16>>,
}

impl Resource {
    /// At most how many units of this resource can pay a bucket in `set`.
    fn serves(&self, set: u16) -> u64 {
        let best = self
            .alternatives
            .iter()
            .map(|a| a.iter().filter(|m| **m & set != 0).count() as u64)
            .max()
            .unwrap_or(0);
        best.saturating_mul(self.times)
    }
}

enum Expand {
    Done(Box<St>),
    Fail,
    Branch(DecisionKind, Vec<(Choice, St)>),
}

struct Searcher<'a> {
    tc: &'a TotalCost,
    steps: Vec<Step>,
    budget: usize,
    used: usize,
    /// Whether costs paid before delve can put cards from the hand (discards) or from the
    /// battlefield (sacrifices) into the graveyard, for the search's bound on delve.
    gy_from_hand: bool,
    gy_from_battlefield: bool,
}

fn source_matches(f: &Filter, s: &Option<ManaSource>) -> bool {
    let Some(s) = s else { return false };
    (f.any_type.is_empty() || f.any_type.iter().any(|t| s.types.contains(t)))
        && !f.not_type.iter().any(|t| s.types.contains(t))
        && (f.any_subtype.is_empty() || f.any_subtype.iter().any(|x| s.subtypes.contains(x)))
        && f.snow.is_none_or(|v| v == s.snow)
}

impl<'a> Searcher<'a> {
    fn new(game: &Game, tc: &'a TotalCost, budget: usize) -> Searcher<'a> {
        let payer = tc.payer;
        let mut steps = Vec::new();
        for p in game.battlefield.iter().filter(|p| p.controller == payer) {
            for i in 0..p.mana_abilities.len() {
                steps.push(Step::ManaAbility(p.id, i));
            }
        }
        let stage_a = |c: &NonManaCost| {
            matches!(
                c,
                NonManaCost::TapSelf | NonManaCost::UntapSelf | NonManaCost::TapUntapped { .. }
            )
        };
        let gy = |c: &NonManaCost| matches!(c, NonManaCost::ExileFromGraveyard { .. });
        for (i, c) in tc.other.iter().enumerate() {
            if stage_a(c) {
                steps.push(Step::Cost(i));
            }
        }
        if tc.convoke {
            for p in game
                .battlefield
                .iter()
                .filter(|p| p.controller == payer && p.is(CardType::Creature))
            {
                steps.push(Step::Convoke(p.id));
            }
        }
        if tc.improvise {
            for p in game
                .battlefield
                .iter()
                .filter(|p| p.controller == payer && p.is(CardType::Artifact))
            {
                steps.push(Step::Improvise(p.id));
            }
        }
        for (i, c) in tc.other.iter().enumerate() {
            if !stage_a(c) && !gy(c) {
                steps.push(Step::Cost(i));
            }
        }
        steps.push(Step::Loyalty);
        for (i, c) in tc.other.iter().enumerate() {
            if gy(c) {
                steps.push(Step::Cost(i));
            }
        }
        steps.push(Step::Life);
        if tc.delve {
            steps.push(Step::Delve);
        }
        steps.push(Step::Spend);
        let gy_from_hand = tc
            .other
            .iter()
            .any(|c| matches!(c, NonManaCost::Discard { .. }));
        let gy_from_battlefield = tc.other.iter().any(|c| {
            matches!(
                c,
                NonManaCost::Sacrifice { .. }
                    | NonManaCost::SacrificeSelf
                    | NonManaCost::SacrificeSpecific(_)
            )
        }) || game
            .battlefield
            .iter()
            .filter(|p| p.controller == payer)
            .any(|p| p.mana_abilities.iter().any(|m| m.cost.sacrifice_self));
        Searcher {
            tc,
            steps,
            budget,
            used: 0,
            gy_from_hand,
            gy_from_battlefield,
        }
    }

    fn initial(&self, game: &Game) -> St {
        let m = &self.tc.mana;
        St {
            game: game.clone(),
            rem: Rem {
                colored: m.colored,
                colorless: m.colorless,
                snow: m.snow,
                restricted: m.restricted,
                generic: m.generic,
            },
            shape: PaymentShape::default(),
            pos: 0,
            sub: Sub::default(),
        }
    }

    fn payer(&self) -> PlayerId {
        self.tc.payer
    }

    /// Whether a unit of mana may be spent on this cost at all.
    fn spendable(&self, g: &Game, u: &ManaUnit) -> bool {
        if let Some(r) = &u.restriction {
            if !g.restriction_allows(r, &self.tc.paid_for, self.payer()) {
                return false;
            }
        }
        if let Some(f) = &self.tc.mana_from {
            if !source_matches(f, &u.source) {
                return false;
            }
        }
        true
    }

    fn pays(&self, u: &ManaUnit, b: Bucket) -> bool {
        let any = self.tc.any_type;
        match b {
            Bucket::Color(c) => any || u.ty == ManaType::Color(c),
            Bucket::Colorless => any || u.ty == ManaType::Colorless,
            Bucket::Snow => u.is_snow(),
            Bucket::RestrictedGeneric => {
                any || match (u.ty, &self.tc.x_colors) {
                    (ManaType::Color(c), Some(cs)) => cs.contains(&c),
                    (ManaType::Color(_), None) => true,
                    (ManaType::Colorless, _) => false,
                }
            }
            Bucket::Generic => true,
        }
    }

    /// The buckets (bits in `BUCKETS` order) a unit of mana could pay here.
    fn unit_mask(&self, g: &Game, u: &ManaUnit) -> u16 {
        if !self.spendable(g, u) {
            return 0;
        }
        let mut m = 0u16;
        for (k, b) in BUCKETS.iter().enumerate() {
            if self.pays(u, *b) {
                m |= 1 << k;
            }
        }
        m
    }

    /// A necessary condition for finishing the payment from `st` (Hall's condition on a
    /// relaxation): for each set of the buckets still required, the mana in the pool, the
    /// mana the remaining mana abilities could add, and the creatures, artifacts and graveyard
    /// cards that could still convoke, improvise or delve must be able to pay that much. A
    /// branch that fails it can't finish, so the search drops it at once instead of trying
    /// every combination of the other resources (ten blue symbols with nine Islands, or
    /// {W}{W}{U}{U} with three Azorius duals and any number of Mountains).
    fn bound_holds(&self, st: &St) -> bool {
        let g = &st.game;
        let payer = self.payer();
        let Some(pl) = g.player(payer) else {
            return st.rem.total() == 0;
        };
        const COLORED_OR_GENERIC: u16 = 0b1_1001_1111; // W U B R G, restricted, generic
        const GENERIC: u16 = 0b1_1000_0000; // restricted, generic
        let mut res: Vec<Resource> = Vec::new();
        for u in &pl.pool {
            res.push(Resource {
                times: 1,
                alternatives: vec![vec![self.unit_mask(g, u)]],
            });
        }
        for (k, s) in self.steps.iter().enumerate().skip(st.pos) {
            match s {
                Step::ManaAbility(id, i) => {
                    let Some(perm) = g.permanent(*id) else {
                        continue;
                    };
                    let Some(ab) = perm.mana_abilities.get(*i) else {
                        continue;
                    };
                    let sick = perm.is(CardType::Creature) && perm.summoning_sick && !perm.haste;
                    // A tapped permanent stays tapped while mana abilities are activated
                    // (601.2g comes before any {Q} cost is paid).
                    if ab.cost.tap && (perm.tapped || sick) {
                        continue;
                    }
                    let alternatives = ab
                        .outputs
                        .iter()
                        .map(|out| {
                            out.iter()
                                .map(|t| {
                                    self.unit_mask(
                                        g,
                                        &ManaUnit {
                                            ty: *t,
                                            source: Some(perm.source_info()),
                                            restriction: ab.restriction.clone(),
                                        },
                                    )
                                })
                                .collect()
                        })
                        .collect();
                    res.push(Resource {
                        times: self.max_activations(ab, pl.life),
                        alternatives,
                    });
                }
                Step::Convoke(id) => {
                    if let Some(p) = g.permanent(*id).filter(|p| !p.tapped) {
                        let mut m = GENERIC;
                        for c in &p.colors {
                            m |= 1 << c.index();
                        }
                        res.push(Resource {
                            times: 1,
                            alternatives: vec![vec![m & COLORED_OR_GENERIC]],
                        });
                    }
                }
                Step::Improvise(id) => {
                    if g.permanent(*id).is_some_and(|p| !p.tapped) {
                        res.push(Resource {
                            times: 1,
                            alternatives: vec![vec![GENERIC]],
                        });
                    }
                }
                Step::Delve => {
                    let n = if k == st.pos && st.sub.started {
                        // The candidates not yet decided on.
                        let next = st.sub.after.map_or(0, |a| a + 1);
                        st.sub.cands.len().saturating_sub(next) as u64
                    } else {
                        // The graveyard, plus what earlier costs could still put there.
                        let mut n = pl.graveyard.len() as u64;
                        if self.gy_from_hand {
                            let reach = pl.hand.iter().filter(|c| !c.discard_misses_graveyard);
                            n = n.saturating_add(reach.count() as u64);
                        }
                        if self.gy_from_battlefield {
                            n = n.saturating_add(g.battlefield.len() as u64);
                        }
                        n
                    };
                    res.push(Resource {
                        times: n,
                        alternatives: vec![vec![GENERIC]],
                    });
                }
                _ => {}
            }
        }
        // The sets checked: every set of the required buckets other than generic (all of
        // them when at most six are required, else each one and their union), and everything.
        let need = |set: u16| -> u64 {
            BUCKETS
                .iter()
                .enumerate()
                .filter(|(k, _)| set & (1 << k) != 0)
                .fold(0u64, |a, (_, b)| a.saturating_add(st.rem.get(*b)))
        };
        let have = |set: u16| -> u64 {
            res.iter()
                .fold(0u64, |a, r| a.saturating_add(r.serves(set)))
        };
        let required: Vec<u16> = (0..BUCKETS.len() - 1)
            .filter(|k| st.rem.get(BUCKETS[*k]) > 0)
            .map(|k| 1u16 << k)
            .collect();
        let mut sets: Vec<u16> = Vec::new();
        if required.len() <= 6 {
            for pick in 1u32..(1 << required.len()) {
                let set = required
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| pick & (1 << j) != 0)
                    .fold(0u16, |a, (_, b)| a | b);
                sets.push(set);
            }
        } else {
            sets.extend(required.iter().copied());
            sets.push(required.iter().fold(0, |a, b| a | b));
        }
        sets.push((1 << BUCKETS.len()) - 1);
        sets.into_iter().all(|set| need(set) <= have(set))
    }

    /// How many times a mana ability can be activated during this payment: once if its cost
    /// taps or sacrifices its source; otherwise again and again (CR 605.3c only forbids
    /// activating it again during its own activation), as long as the life can be paid and,
    /// as a bound on the search, at most once per mana in the total cost (in a payment
    /// listed by `payment_shapes(minimal: true)` every activation's mana is spent).
    fn max_activations(&self, ab: &ManaAbility, life: i64) -> u64 {
        if ab.cost.tap || ab.cost.sacrifice_self {
            return 1;
        }
        let cap = self.tc.mana.total();
        if ab.cost.life == 0 {
            return cap;
        }
        let affordable = u64::try_from(life.max(0)).unwrap_or(0) / ab.cost.life;
        affordable.min(cap)
    }

    fn tick(&mut self) -> Result<(), PayError> {
        self.used += 1;
        if self.used > self.budget {
            Err(PayError::Budget)
        } else {
            Ok(())
        }
    }

    fn advance(mut st: St) -> St {
        st.pos += 1;
        st.sub = Sub::default();
        st
    }

    /// Runs automatic steps until a decision, the end, or a failure.
    fn expand(&mut self, mut st: St) -> Result<Expand, PayError> {
        self.tick()?;
        let payer = self.payer();
        loop {
            if !self.bound_holds(&st) {
                return Ok(Expand::Fail);
            }
            let Some(step) = self.steps.get(st.pos).cloned() else {
                if st.rem.total() != 0 {
                    return Ok(Expand::Fail);
                }
                let mut s = st;
                if let Some(pl) = s.game.player(payer) {
                    let mut left = pl.pool.clone();
                    left.sort();
                    s.shape.mana_left = left;
                }
                s.shape.mana_spent.sort();
                for v in [
                    &mut s.shape.tapped,
                    &mut s.shape.untapped,
                    &mut s.shape.improvised,
                    &mut s.shape.sacrificed,
                    &mut s.shape.discarded,
                    &mut s.shape.exiled_from_hand,
                    &mut s.shape.exiled_from_graveyard,
                    &mut s.shape.delved,
                ] {
                    v.sort();
                }
                s.shape.convoked.sort();
                return Ok(Expand::Done(Box::new(s)));
            };
            match step {
                Step::ManaAbility(id, i) => {
                    let Some(perm) = st.game.permanent(id) else {
                        st = Self::advance(st);
                        continue;
                    };
                    let Some(ab) = perm.mana_abilities.get(i).cloned() else {
                        st = Self::advance(st);
                        continue;
                    };
                    let life = st.game.player(payer).map_or(0, |p| p.life);
                    let sick = perm.is(CardType::Creature) && perm.summoning_sick && !perm.haste;
                    let usable = (!ab.cost.tap || (!perm.tapped && !sick))
                        && (ab.cost.life == 0 || (life >= 0 && life as u64 >= ab.cost.life));
                    // An ability whose cost doesn't tap or sacrifice its source is offered
                    // again after each activation (skipping it moves on).
                    let repeatable = !ab.cost.tap && !ab.cost.sacrifice_self;
                    let again = !repeatable
                        || u64::from(st.sub.chosen) < self.max_activations(&ab, i64::MAX);
                    if !usable || ab.outputs.is_empty() || !again {
                        st = Self::advance(st);
                        continue;
                    }
                    let info = perm.source_info();
                    let owner = perm.owner;
                    let mut kids = vec![(Choice::SkipManaAbility, Self::advance(st.clone()))];
                    let mut seen: BTreeSet<Vec<ManaType>> = BTreeSet::new();
                    // Repeated activations take their outputs in the order listed (an output
                    // at or after the previous one), so each multiset of outputs is one
                    // payment, not one per order of activation.
                    let first_output = if repeatable {
                        st.sub.after.unwrap_or(0)
                    } else {
                        0
                    };
                    for (oi, out) in ab.outputs.iter().enumerate() {
                        let mut key = out.clone();
                        key.sort();
                        if !seen.insert(key) || oi < first_output {
                            continue;
                        }
                        let mut s = st.clone();
                        let units: Vec<ManaUnit> = out
                            .iter()
                            .map(|t| ManaUnit {
                                ty: *t,
                                source: Some(info.clone()),
                                restriction: ab.restriction.clone(),
                            })
                            .collect();
                        if ab.cost.tap {
                            if let Some(p) = s.game.permanent_mut(id) {
                                p.tapped = true;
                            }
                        }
                        if ab.cost.sacrifice_self {
                            sacrifice(&mut s.game, id, owner);
                        }
                        if let Some(pl) = s.game.player_mut(payer) {
                            pl.life -= ab.cost.life as i64;
                            pl.pool.extend(units.iter().cloned());
                        }
                        s.shape.mana_abilities.push(ActivatedMana {
                            source: id,
                            ability: i,
                            produced: units,
                        });
                        let next = if repeatable {
                            s.sub.chosen = s.sub.chosen.saturating_add(1);
                            s.sub.after = Some(oi);
                            s
                        } else {
                            Self::advance(s)
                        };
                        kids.push((
                            Choice::ActivateManaAbility {
                                source: id,
                                ability: i,
                                output: out.clone(),
                            },
                            next,
                        ));
                    }
                    return Ok(Expand::Branch(
                        DecisionKind::ManaAbility {
                            source: id,
                            ability: i,
                        },
                        kids,
                    ));
                }
                Step::Cost(ci) => {
                    let Some(cost) = self.tc.other.get(ci).cloned() else {
                        st = Self::advance(st);
                        continue;
                    };
                    match self.cost_step(st, &cost)? {
                        Ok(next) => st = next,
                        Err(e) => return Ok(e),
                    }
                }
                Step::Loyalty => {
                    if let Some(l) = self.tc.loyalty {
                        let Some(src) = self.tc.source else {
                            return Ok(Expand::Fail);
                        };
                        let Some(p) = st.game.permanent_mut(src) else {
                            return Ok(Expand::Fail);
                        };
                        if l < 0 {
                            let need = l.unsigned_abs();
                            let have = p.counter("loyalty");
                            if have < need {
                                return Ok(Expand::Fail);
                            }
                            p.counters.insert("loyalty".into(), have - need);
                            st.shape
                                .counters_removed
                                .push((src, "loyalty".into(), need));
                        } else if l > 0 {
                            let have = p.counter("loyalty");
                            p.counters
                                .insert("loyalty".into(), have.saturating_add(l as u64));
                            st.shape
                                .counters_added
                                .push((src, "loyalty".into(), l as u64));
                        }
                    }
                    st = Self::advance(st);
                }
                Step::Convoke(id) => {
                    let Some(p) = st.game.permanent(id) else {
                        st = Self::advance(st);
                        continue;
                    };
                    if p.tapped || p.controller != payer || !p.is(CardType::Creature) {
                        st = Self::advance(st);
                        continue;
                    }
                    let colors = p.colors.clone();
                    let mut kids = vec![(Choice::SkipConvoke, Self::advance(st.clone()))];
                    let mut opts: Vec<ConvokePays> = Vec::new();
                    for c in COLORS {
                        if colors.contains(&c) && st.rem.colored[c.index()] > 0 {
                            opts.push(ConvokePays::Color(c));
                        }
                    }
                    if st.rem.any_generic() {
                        opts.push(ConvokePays::Generic);
                    }
                    if opts.is_empty() {
                        st = Self::advance(st);
                        continue;
                    }
                    for o in opts {
                        let mut s = st.clone();
                        if let Some(pm) = s.game.permanent_mut(id) {
                            pm.tapped = true;
                        }
                        match o {
                            ConvokePays::Color(c) => s.rem.colored[c.index()] -= 1,
                            ConvokePays::Generic => s.rem.pay_generic(),
                        }
                        s.shape.convoked.push((id, o));
                        kids.push((
                            Choice::Convoke {
                                creature: id,
                                pays: o,
                            },
                            Self::advance(s),
                        ));
                    }
                    return Ok(Expand::Branch(DecisionKind::Convoke { creature: id }, kids));
                }
                Step::Improvise(id) => {
                    let ok = st.game.permanent(id).is_some_and(|p| {
                        !p.tapped && p.controller == payer && p.is(CardType::Artifact)
                    });
                    if !ok || !st.rem.any_generic() {
                        st = Self::advance(st);
                        continue;
                    }
                    let mut s = st.clone();
                    if let Some(pm) = s.game.permanent_mut(id) {
                        pm.tapped = true;
                    }
                    s.rem.pay_generic();
                    s.shape.improvised.push(id);
                    let kids = vec![
                        (Choice::SkipImprovise, Self::advance(st)),
                        (Choice::Improvise { artifact: id }, Self::advance(s)),
                    ];
                    return Ok(Expand::Branch(
                        DecisionKind::Improvise { artifact: id },
                        kids,
                    ));
                }
                Step::Life => {
                    let need = self.tc.life;
                    if need > 0 {
                        let Some(pl) = st.game.player_mut(payer) else {
                            return Ok(Expand::Fail);
                        };
                        // CR 118.3, 119.4.
                        if pl.life < 0 || (pl.life as u64) < need {
                            return Ok(Expand::Fail);
                        }
                        pl.life -= need as i64;
                        st.shape.life_paid = need;
                    }
                    st = Self::advance(st);
                }
                Step::Delve => {
                    if !st.sub.started {
                        st.sub.started = true;
                        st.sub.cands = st
                            .game
                            .player(payer)
                            .map_or(vec![], |p| p.graveyard.iter().map(|c| c.id).collect());
                        st.sub.after = None;
                    }
                    let next = st.sub.after.map_or(0, |a| a + 1);
                    if next >= st.sub.cands.len() || !st.rem.any_generic() {
                        st = Self::advance(st);
                        continue;
                    }
                    let card = st.sub.cands[next];
                    let mut skip = st.clone();
                    skip.sub.after = Some(next);
                    let mut take = st;
                    take.sub.after = Some(next);
                    if let Some(pl) = take.game.player_mut(payer) {
                        if let Some(i) = pl.graveyard.iter().position(|c| c.id == card) {
                            let c = pl.graveyard.remove(i);
                            pl.exile.push(c);
                        }
                    }
                    take.rem.pay_generic();
                    take.shape.delved.push(card);
                    let kids = vec![(Choice::SkipDelve, skip), (Choice::Delve(card), take)];
                    return Ok(Expand::Branch(DecisionKind::Delve { card }, kids));
                }
                Step::Spend => {
                    if !st.sub.started {
                        st.sub.started = true;
                        let pool = st.game.player(payer).map_or(vec![], |p| p.pool.clone());
                        if st.rem.total() > pool.len() as u64 {
                            return Ok(Expand::Fail);
                        }
                        let mut classes: Vec<(ManaUnit, u64)> = Vec::new();
                        let mut sorted = pool;
                        sorted.sort();
                        for u in sorted {
                            match classes.last_mut() {
                                Some((v, n)) if *v == u => *n += 1,
                                _ => classes.push((u, 1)),
                            }
                        }
                        st.sub.classes = classes;
                        st.sub.bucket = 0;
                        st.sub.after = None;
                    }
                    while st.sub.bucket < BUCKETS.len() && st.rem.get(BUCKETS[st.sub.bucket]) == 0 {
                        st.sub.bucket += 1;
                        st.sub.after = None;
                    }
                    if st.sub.bucket >= BUCKETS.len() {
                        st = Self::advance(st);
                        continue;
                    }
                    let b = BUCKETS[st.sub.bucket];
                    let from = st.sub.after.unwrap_or(0);
                    let mut kids = Vec::new();
                    for ci in from..st.sub.classes.len() {
                        let (u, n) = &st.sub.classes[ci];
                        if *n == 0 || !self.spendable(&st.game, u) || !self.pays(u, b) {
                            continue;
                        }
                        let mut s = st.clone();
                        s.sub.classes[ci].1 -= 1;
                        s.sub.after = Some(ci);
                        s.rem.dec(b);
                        if let Some(pl) = s.game.player_mut(payer) {
                            if let Some(i) = pl.pool.iter().position(|x| x == u) {
                                pl.pool.remove(i);
                            }
                        }
                        s.shape.mana_spent.push((b, u.clone()));
                        kids.push((
                            Choice::Spend {
                                unit: u.clone(),
                                bucket: b,
                            },
                            s,
                        ));
                    }
                    if kids.is_empty() {
                        return Ok(Expand::Fail);
                    }
                    return Ok(Expand::Branch(DecisionKind::SpendMana { bucket: b }, kids));
                }
            }
        }
    }

    /// One non-mana cost step: `Ok(Ok(state))` to continue, `Ok(Err(expand))` to stop here.
    fn cost_step(
        &mut self,
        mut st: St,
        cost: &NonManaCost,
    ) -> Result<Result<St, Expand>, PayError> {
        let payer = self.payer();
        let src = self.tc.source;
        let fail = Ok(Err(Expand::Fail));
        match cost {
            NonManaCost::TapSelf => {
                let Some(p) = src.and_then(|s| st.game.permanent_mut(s)) else {
                    return fail;
                };
                if p.tapped {
                    return fail;
                }
                p.tapped = true;
                let id = p.id;
                st.shape.tapped.push(id);
                Ok(Ok(Self::advance(st)))
            }
            NonManaCost::UntapSelf => {
                let Some(p) = src.and_then(|s| st.game.permanent_mut(s)) else {
                    return fail;
                };
                if !p.tapped {
                    return fail;
                }
                p.tapped = false;
                let id = p.id;
                st.shape.untapped.push(id);
                Ok(Ok(Self::advance(st)))
            }
            NonManaCost::SacrificeSelf | NonManaCost::SacrificeSpecific(_) => {
                let id = match cost {
                    NonManaCost::SacrificeSpecific(id) => *id,
                    _ => match src {
                        Some(s) => s,
                        None => return fail,
                    },
                };
                let Some(p) = st.game.permanent(id) else {
                    return fail;
                };
                if p.controller != payer {
                    return fail;
                }
                let owner = p.owner;
                sacrifice(&mut st.game, id, owner);
                st.shape.sacrificed.push(id);
                Ok(Ok(Self::advance(st)))
            }
            NonManaCost::RemoveCountersSelf { kind, count } => {
                let Some(p) = src.and_then(|s| st.game.permanent_mut(s)) else {
                    return fail;
                };
                let have = p.counter(kind);
                if have < *count {
                    return fail;
                }
                p.counters.insert(kind.clone(), have - count);
                let id = p.id;
                st.shape.counters_removed.push((id, kind.clone(), *count));
                Ok(Ok(Self::advance(st)))
            }
            NonManaCost::PutCountersSelf { kind, count } => {
                let Some(p) = src.and_then(|s| st.game.permanent_mut(s)) else {
                    return fail;
                };
                let have = p.counter(kind);
                p.counters.insert(kind.clone(), have.saturating_add(*count));
                let id = p.id;
                st.shape.counters_added.push((id, kind.clone(), *count));
                Ok(Ok(Self::advance(st)))
            }
            NonManaCost::TapUntapped { filter, count }
            | NonManaCost::Sacrifice { filter, count }
            | NonManaCost::Discard { filter, count }
            | NonManaCost::ExileFromHand { filter, count }
            | NonManaCost::ExileFromGraveyard { filter, count } => {
                if !st.sub.started {
                    st.sub.started = true;
                    st.sub.cands = self.candidates(&st.game, cost, filter);
                    st.sub.chosen = 0;
                    st.sub.after = None;
                }
                if st.sub.chosen >= *count {
                    return Ok(Ok(Self::advance(st)));
                }
                let from = st.sub.after.map_or(0, |a| a + 1);
                let need = (*count - st.sub.chosen) as usize;
                if st.sub.cands.len().saturating_sub(from) < need {
                    return fail;
                }
                let mut kids = Vec::new();
                for j in from..st.sub.cands.len() {
                    let id = st.sub.cands[j];
                    if !self.still_valid(&st.game, cost, filter, id) {
                        continue;
                    }
                    let mut s = st.clone();
                    self.apply_choice(&mut s, cost, id);
                    s.sub.chosen += 1;
                    s.sub.after = Some(j);
                    kids.push((Choice::Object(id), s));
                }
                if kids.is_empty() {
                    return fail;
                }
                let desc = match cost {
                    NonManaCost::TapUntapped { .. } => "tap",
                    NonManaCost::Sacrifice { .. } => "sacrifice",
                    NonManaCost::Discard { .. } => "discard",
                    NonManaCost::ExileFromHand { .. } => "exile from hand",
                    _ => "exile from graveyard",
                };
                Ok(Err(Expand::Branch(
                    DecisionKind::ChooseObject {
                        cost: desc.to_string(),
                        remaining: *count - st.sub.chosen,
                    },
                    kids,
                )))
            }
        }
    }

    fn candidates(&self, g: &Game, cost: &NonManaCost, filter: &Filter) -> Vec<ObjId> {
        let payer = self.payer();
        let Some(pl) = g.player(payer) else {
            return vec![];
        };
        match cost {
            NonManaCost::TapUntapped { .. } | NonManaCost::Sacrifice { .. } => g
                .battlefield
                .iter()
                .filter(|p| p.controller == payer && filter.matches(&p.chars(), payer))
                .map(|p| p.id)
                .collect(),
            NonManaCost::Discard { .. } | NonManaCost::ExileFromHand { .. } => pl
                .hand
                .iter()
                .filter(|c| filter.matches(&c.chars(payer, 0), payer))
                .map(|c| c.id)
                .collect(),
            _ => pl
                .graveyard
                .iter()
                .filter(|c| filter.matches(&c.chars(payer, 0), payer))
                .map(|c| c.id)
                .collect(),
        }
    }

    fn still_valid(&self, g: &Game, cost: &NonManaCost, filter: &Filter, id: ObjId) -> bool {
        let payer = self.payer();
        let Some(pl) = g.player(payer) else {
            return false;
        };
        match cost {
            NonManaCost::TapUntapped { .. } => g.permanent(id).is_some_and(|p| {
                !p.tapped && p.controller == payer && filter.matches(&p.chars(), payer)
            }),
            NonManaCost::Sacrifice { .. } => g.permanent(id).is_some_and(|p| p.controller == payer),
            NonManaCost::Discard { .. } | NonManaCost::ExileFromHand { .. } => {
                pl.hand.iter().any(|c| c.id == id)
            }
            _ => pl.graveyard.iter().any(|c| c.id == id),
        }
    }

    fn apply_choice(&self, s: &mut St, cost: &NonManaCost, id: ObjId) {
        let payer = self.payer();
        match cost {
            NonManaCost::TapUntapped { .. } => {
                if let Some(p) = s.game.permanent_mut(id) {
                    p.tapped = true;
                }
                s.shape.tapped.push(id);
            }
            NonManaCost::Sacrifice { .. } => {
                let owner = s.game.permanent(id).map_or(payer, |p| p.owner);
                sacrifice(&mut s.game, id, owner);
                s.shape.sacrificed.push(id);
            }
            NonManaCost::Discard { .. } | NonManaCost::ExileFromHand { .. } => {
                if let Some(pl) = s.game.player_mut(payer) {
                    if let Some(i) = pl.hand.iter().position(|c| c.id == id) {
                        let c = pl.hand.remove(i);
                        if matches!(cost, NonManaCost::ExileFromHand { .. }) {
                            pl.exile.push(c);
                        } else if !c.discard_misses_graveyard {
                            pl.graveyard.push(c);
                        }
                        // Otherwise it was discarded, but to a zone the model isn't told
                        // (CR 614.6, 702.35a): it leaves the model.
                    }
                }
                if matches!(cost, NonManaCost::Discard { .. }) {
                    s.shape.discarded.push(id);
                } else {
                    s.shape.exiled_from_hand.push(id);
                }
            }
            _ => {
                if let Some(pl) = s.game.player_mut(payer) {
                    if let Some(i) = pl.graveyard.iter().position(|c| c.id == id) {
                        let c = pl.graveyard.remove(i);
                        pl.exile.push(c);
                    }
                }
                s.shape.exiled_from_graveyard.push(id);
            }
        }
    }

    fn exists(&mut self, st: St) -> Result<bool, PayError> {
        match self.expand(st)? {
            Expand::Done(_) => Ok(true),
            Expand::Fail => Ok(false),
            Expand::Branch(_, kids) => {
                for (_, k) in kids {
                    if self.exists(k)? {
                        return Ok(true);
                    }
                }
                Ok(false)
            }
        }
    }

    fn enumerate(&mut self, st: St, out: &mut BTreeSet<PaymentShape>) -> Result<(), PayError> {
        match self.expand(st)? {
            Expand::Done(s) => {
                out.insert(s.shape);
            }
            Expand::Fail => {}
            Expand::Branch(_, kids) => {
                for (_, k) in kids {
                    self.enumerate(k, out)?;
                }
            }
        }
        Ok(())
    }

    fn follow(
        &mut self,
        st: St,
        policy: &mut Policy<'_>,
        trace: &mut Vec<TraceEntry>,
    ) -> Result<St, PayError> {
        let mut st = st;
        loop {
            match self.expand(st)? {
                Expand::Done(s) => return Ok(*s),
                Expand::Fail => return Err(PayError::Unpayable),
                Expand::Branch(kind, kids) => {
                    let mut feasible = Vec::new();
                    for (c, k) in kids {
                        if self.exists(k.clone())? {
                            feasible.push((c, k));
                        }
                    }
                    if feasible.is_empty() {
                        return Err(PayError::Unpayable);
                    }
                    let d = Decision {
                        kind,
                        options: feasible.iter().map(|(c, _)| c.clone()).collect(),
                    };
                    let (i, forced) = if feasible.len() == 1 {
                        (0, true)
                    } else {
                        (policy.decide(&d)?, false)
                    };
                    trace.push(TraceEntry {
                        choice: d.options[i].clone(),
                        decision: d,
                        forced,
                    });
                    st = feasible.swap_remove(i).1;
                }
            }
        }
    }
}

/// Removes a permanent; a nontoken card goes to its owner's graveyard (CR 701.21a). The
/// model keeps the object's id for the card (CR 400.7 would make it a new object).
fn sacrifice(g: &mut Game, id: ObjId, owner: PlayerId) {
    let Some(i) = g.battlefield.iter().position(|p| p.id == id) else {
        return;
    };
    let p = g.battlefield.remove(i);
    if p.token {
        return;
    }
    // The card keeps the permanent's mana value (as a generic mana cost; its colors are kept
    // separately below), so graveyard costs filtering by mana value see it.
    let cost = (p.mana_value > 0).then(|| ManaCost {
        symbols: vec![Symbol::Generic(p.mana_value)],
    });
    let mut c = Card::new(p.id.0, owner, &p.name, cost, &p.types);
    c.subtypes = p.subtypes.clone();
    c.colors_override = Some(p.colors.clone());
    c.snow = p.snow;
    c.power = p.power;
    if let Some(pl) = g.player_mut(owner) {
        pl.graveyard.push(c);
    }
}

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
    let mut s = Searcher::new(game, tc, ShapeOptions::default().budget);
    let st = s.initial(game);
    s.exists(st)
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
    let st = s.initial(game);
    let mut out = BTreeSet::new();
    s.enumerate(st, &mut out)?;
    Ok(out
        .into_iter()
        .filter(|sh| !opts.minimal || sh.is_minimal())
        .collect())
}

/// Pays the total cost, answering each decision with `policy`.
pub fn pay(game: &Game, tc: &TotalCost, policy: &mut Policy<'_>) -> Result<Payment, PayError> {
    check(game, tc)?;
    if tc.unpayable {
        return Err(PayError::Unpayable);
    }
    let mut s = Searcher::new(game, tc, ShapeOptions::default().budget);
    let st = s.initial(game);
    let mut trace = Vec::new();
    let done = s.follow(st, policy, &mut trace)?;
    Ok(Payment {
        shape: done.shape,
        game: done.game,
        trace,
    })
}

/// Convenience: the characteristics a payment is for.
pub fn paid_for_spell(tc: &TotalCost) -> Option<&crate::model::Chars> {
    match &tc.paid_for {
        PaidFor::Spell(c) => Some(c),
        PaidFor::Ability(_) => None,
    }
}
