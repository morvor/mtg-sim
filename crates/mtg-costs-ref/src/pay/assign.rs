//! Whether what is left can pay what is still required, on counts instead of single objects.
//!
//! The requirement is a number per bucket: the nine kinds of mana (`BUCKETS` order) and one
//! bucket per "tap / sacrifice / discard / exile N ..." cost. Every object (a permanent, a card
//! in the hand or in the graveyard) that can still help is described by its alternatives
//! ([`Alt`]): the units it gives when used in one particular way, each unit with the set of
//! buckets it could pay. Equal objects are one group with a count, so 3,000 Mountains are one
//! entry whatever X is.
//!
//! Once every group has settled on alternatives, whether the units cover the requirement is a
//! transportation problem ([`covers`]), exact and small: at most one row per distinct set of
//! buckets. Only the groups with a real choice left ({W}{W} or {U}{U} from one land, life to pay
//! for the mana, a card that is in the graveyard only if it is discarded) are searched, by the
//! number of objects that take each alternative.

use std::collections::HashSet;
use std::rc::Rc;

use super::PayError;

/// A set of buckets.
pub(super) type Mask = u128;
/// Index of the generic bucket, the last of the nine mana buckets.
pub(super) const GENERIC: usize = 8;

/// A multiset of units, each the set of buckets it could pay: sorted by set, without empty sets.
pub(super) type Units = Vec<(Mask, u64)>;

/// Failed problems remembered at most (a bound on memory only).
const MAX_DEAD: usize = 20_000;
/// With more required buckets than this, only some sets of them are checked by the bound.
const MAX_BOUND_BUCKETS: usize = 6;

pub(super) fn add_units(units: &mut Units, mask: Mask, n: u64) {
    if mask == 0 || n == 0 {
        return;
    }
    match units.binary_search_by_key(&mask, |(m, _)| *m) {
        Ok(i) => units[i].1 = units[i].1.saturating_add(n),
        Err(i) => units.insert(i, (mask, n)),
    }
}

/// How many of the units can pay a bucket in `set`.
fn serves(units: &Units, set: Mask) -> u64 {
    units
        .iter()
        .filter(|(m, _)| m & set != 0)
        .fold(0, |a, (_, n)| a.saturating_add(*n))
}

/// One way to use an object.
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(super) struct Alt {
    /// Buckets this way pays one of each, whatever else happens: sacrificing a creature for a
    /// cost puts its card into the graveyard, but only if the cost really takes it.
    pub forced: Mask,
    /// Units it makes available; they may stay unused.
    pub units: Units,
    /// Life it costs.
    pub life: u64,
    /// Repeatable mana abilities (indices in [`Solver::reps`]) it leaves available, sorted.
    pub reps: Vec<u32>,
}

/// A mana ability whose cost is at most life: activated as often as wanted (up to the cap).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Rep {
    pub life: u64,
    pub outs: Vec<Units>,
}

impl Rep {
    /// The alternatives of one activation, with the outputs from the `after`th on.
    pub fn alts(&self, after: usize) -> Vec<Alt> {
        let mut v = vec![Alt::default()];
        v.extend(self.outs.iter().skip(after).map(|u| Alt {
            units: u.clone(),
            life: self.life,
            ..Alt::default()
        }));
        v
    }
}

/// `n` equal objects, each used in one of the ways `alts`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Group {
    pub n: u64,
    pub alts: Rc<Vec<Alt>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(super) struct Problem {
    /// Still required, per bucket.
    pub rem: Vec<u64>,
    /// Units that are there without any choice.
    pub supply: Units,
    pub groups: Vec<Group>,
    /// Life that may be paid for mana.
    pub life: u64,
}

/// Every unit of `a` can be matched to a unit of `b` that pays at least the same buckets
/// (matched greedily: `false` may be wrong, `true` isn't).
fn at_most(a: &Units, b: &Units) -> bool {
    let mut left = b.clone();
    let mut need: Vec<(Mask, u64)> = a.clone();
    need.sort_by_key(|(m, _)| std::cmp::Reverse(m.count_ones()));
    left.sort_by_key(|(m, _)| m.count_ones());
    need.into_iter().all(|(m, mut n)| {
        for (_, k) in left.iter_mut().filter(|(l, _)| m & l == m) {
            let t = n.min(*k);
            *k -= t;
            n -= t;
        }
        n == 0
    })
}

/// If the two multisets differ in exactly one unit each way, the units they share and one that
/// pays what either of the two could.
fn merged(a: &Units, b: &Units) -> Option<Units> {
    let count = |u: &Units, m: Mask| {
        u.binary_search_by_key(&m, |(x, _)| *x)
            .map_or(0, |i| u[i].1)
    };
    let extra = |a: &Units, b: &Units| -> Option<Mask> {
        let mut found = None;
        for (m, n) in a {
            match n.saturating_sub(count(b, *m)) {
                0 => {}
                1 if found.is_none() => found = Some(*m),
                _ => return None,
            }
        }
        found
    };
    let (x, y) = (extra(a, b)?, extra(b, a)?);
    let mut out: Units = a
        .iter()
        .map(|(m, n)| (*m, n - u64::from(*m == x)))
        .filter(|(_, n)| *n > 0)
        .collect();
    add_units(&mut out, x | y, 1);
    Some(out)
}

/// The same choice with as few alternatives as possible, looking only at the buckets in `need`.
pub(super) fn reduce(alts: &[Alt], need: Mask) -> Vec<Alt> {
    let mut v: Vec<Alt> = alts
        .iter()
        // A bucket that needs nothing more can't be paid.
        .filter(|a| a.forced & !need == 0)
        .map(|a| {
            let mut units = Units::new();
            for (m, n) in &a.units {
                add_units(&mut units, m & need, *n);
            }
            Alt { units, ..a.clone() }
        })
        .collect();
    let covers = |b: &Alt, a: &Alt| {
        b.life <= a.life && a.reps.iter().all(|r| b.reps.contains(r)) && at_most(&a.units, &b.units)
    };
    loop {
        v.sort();
        v.dedup();
        // Paying a bucket is optional if not paying it gives everything else just as well.
        let mut forced = v.iter().enumerate().filter(|(_, a)| a.forced != 0);
        let free = forced.find_map(|(i, a)| {
            (0..Mask::BITS)
                .map(|k| 1 << k)
                .filter(|bit| a.forced & bit != 0)
                .find(|bit| {
                    v.iter()
                        .any(|b| b.forced == a.forced & !bit && covers(b, a))
                })
                .map(|bit| (i, bit))
        });
        if let Some((i, bit)) = free {
            v[i].forced &= !bit;
            add_units(&mut v[i].units, bit, 1);
            continue;
        }
        // An alternative no better than another.
        let worse = (0..v.len()).find(|&i| {
            (0..v.len()).any(|j| j != i && v[j].forced == v[i].forced && covers(&v[j], &v[i]))
        });
        if let Some(i) = worse {
            v.remove(i);
            continue;
        }
        // Two that differ in one unit: a unit that pays what either could.
        let pair = (0..v.len()).find_map(|i| {
            (i + 1..v.len()).find_map(|j| {
                let (a, b) = (&v[i], &v[j]);
                if a.forced != b.forced || a.life != b.life || a.reps != b.reps {
                    return None;
                }
                merged(&a.units, &b.units).map(|u| (i, j, u))
            })
        });
        let Some((i, j, u)) = pair else { break };
        v[i].units = u;
        v.remove(j);
    }
    // The richest first: the search takes as many of it as it can.
    v.sort_by_key(|a| std::cmp::Reverse(serves(&a.units, Mask::MAX)));
    v
}

/// Whether the units can pay everything required, each unit one of its buckets: a maximum flow
/// from the distinct kinds of units to the buckets.
pub(super) fn covers(rem: &[u64], supply: &Units) -> bool {
    let mut need: Vec<(usize, u64, u64)> = Vec::new(); // bucket, required, units that can pay it
    for (b, r) in rem.iter().enumerate() {
        if *r > 0 {
            let have = serves(supply, 1 << b);
            if have < *r {
                return false;
            }
            need.push((b, *r, have));
        }
    }
    // First without looking back: the scarcest bucket first, from the least versatile units.
    need.sort_by_key(|(_, _, have)| *have);
    let mut left: Units = supply.clone();
    left.sort_by_key(|(m, _)| m.count_ones());
    // used[k][i]: units of kind i that pay bucket need[k].
    let mut used = vec![vec![0u64; left.len()]; need.len()];
    let mut short = Vec::new();
    for (k, (b, r, _)) in need.iter().enumerate() {
        let mut r = *r;
        for (i, (m, n)) in left.iter_mut().enumerate() {
            if r == 0 {
                break;
            }
            if *m & (1 << b) != 0 {
                let t = r.min(*n);
                *n -= t;
                used[k][i] = t;
                r -= t;
            }
        }
        if r > 0 {
            short.push((k, r));
        }
    }
    // Then along augmenting paths: a unit that pays another bucket pays this one, and that
    // bucket looks for another unit.
    for (k, mut r) in short {
        while r > 0 {
            // from[x]: the bucket that would take units of the given kind from x.
            let mut from: Vec<Option<(usize, usize)>> = vec![None; need.len()];
            let mut queue = vec![k];
            let mut end = None;
            let mut at = 0;
            'search: while at < queue.len() {
                let x = queue[at];
                at += 1;
                for (i, (m, n)) in left.iter().enumerate() {
                    if m & (1 << need[x].0) == 0 {
                        continue;
                    }
                    if *n > 0 {
                        end = Some((x, i));
                        break 'search;
                    }
                    for y in 0..need.len() {
                        if y != k && from[y].is_none() && used[y][i] > 0 {
                            from[y] = Some((x, i));
                            queue.push(y);
                        }
                    }
                }
            }
            let Some((mut x, i)) = end else {
                return false;
            };
            let mut t = r.min(left[i].1);
            let mut y = x;
            while let Some((z, j)) = from[y] {
                t = t.min(used[y][j]);
                y = z;
            }
            left[i].1 -= t;
            used[x][i] += t;
            while let Some((z, j)) = from[x] {
                used[x][j] -= t;
                used[z][j] += t;
                x = z;
            }
            r -= t;
        }
    }
    true
}

pub(super) struct Solver {
    pub reps: Vec<Rep>,
    /// Activations of one repeatable mana ability at most.
    pub cap: u64,
    /// Dead ends the search may run into, over all calls.
    pub budget: usize,
    failed: usize,
    dead: HashSet<Problem>,
}

impl Solver {
    pub fn new(reps: Vec<Rep>, cap: u64, budget: usize) -> Solver {
        Solver {
            reps,
            cap,
            budget,
            failed: 0,
            dead: HashSet::new(),
        }
    }

    /// Whether each object of each group can take one of its alternatives so that everything
    /// required is paid.
    pub fn solve(&mut self, mut p: Problem) -> Result<bool, PayError> {
        if !self.settle(&mut p) {
            return Ok(false);
        }
        if p.groups.is_empty() {
            return Ok(covers(&p.rem, &p.supply));
        }
        if self.dead.contains(&p) {
            return Ok(false);
        }
        if self.bound_holds(&p) && self.branch(&p)? {
            return Ok(true);
        }
        self.failed += 1;
        if self.failed > self.budget {
            return Err(PayError::Budget);
        }
        if self.dead.len() < MAX_DEAD {
            self.dead.insert(p);
        }
        Ok(false)
    }

    /// Moves what needs no choice from the groups to the supply; `false` if some object has no
    /// legal use left.
    fn settle(&self, p: &mut Problem) -> bool {
        // Objects that pay a bucket other than generic: at most one per unit it still needs.
        let special = p
            .rem
            .iter()
            .enumerate()
            .filter(|(b, _)| *b != GENERIC)
            .fold(0u64, |a, (_, r)| a.saturating_add(*r));
        let mut i = 0;
        while i < p.groups.len() {
            let Group { n, alts } = p.groups[i].clone();
            if n == 0 {
                p.groups.remove(i);
                continue;
            }
            let Some(first) = alts.first() else {
                return false;
            };
            if alts.len() == 1 && first.forced == 0 && first.life == 0 {
                p.groups.remove(i);
                self.take(p, first, n);
                continue;
            }
            // The other objects pay generic mana or nothing, so the alternative with the most
            // units for that is as good as any for them, if it costs no life.
            if n > special && alts.iter().all(|a| a.reps.is_empty()) {
                let generic = |a: &Alt| serves(&a.units, 1 << GENERIC);
                let open = || alts.iter().filter(|a| a.forced == 0);
                let best = open().map(generic).max();
                if let Some(a) = open().find(|a| a.life == 0 && Some(generic(a)) == best) {
                    self.take(p, a, n - special);
                    p.groups[i].n = special;
                    if special == 0 {
                        continue;
                    }
                }
            }
            i += 1;
        }
        true
    }

    /// `n` objects use the alternative `a` (whose forced buckets and life have been checked).
    fn take(&self, p: &mut Problem, a: &Alt, n: u64) {
        for (b, r) in p.rem.iter_mut().enumerate() {
            if a.forced & (1 << b) != 0 {
                *r -= n;
            }
        }
        for (m, k) in &a.units {
            add_units(&mut p.supply, *m, k.saturating_mul(n));
        }
        p.life -= a.life.saturating_mul(n);
        let need = needed(&p.rem);
        for r in &a.reps {
            p.groups.push(Group {
                n: self.cap.saturating_mul(n),
                alts: Rc::new(reduce(&self.reps[*r as usize].alts(0), need)),
            });
        }
    }

    /// Tries the first group's first alternative for each possible number of its objects.
    fn branch(&mut self, p: &Problem) -> Result<bool, PayError> {
        // Groups that pay life last: when only one is left, it pays all it can.
        let costly = |g: &Group| g.alts.iter().any(|a| a.life > 0 || !a.reps.is_empty());
        let at = p.groups.iter().position(|g| !costly(g)).unwrap_or(0);
        let mut rest = p.clone();
        let Group { n, alts } = rest.groups.remove(at);
        let (a, others) = (&alts[0], &alts[1..]);
        let mut most = n;
        if let Some(t) = p.life.checked_div(a.life) {
            most = most.min(t);
        }
        for (b, r) in p.rem.iter().enumerate() {
            if a.forced & (1 << b) != 0 {
                most = most.min(*r);
            }
        }
        let least = if others.is_empty() {
            n
        } else if a.forced == 0
            && a.reps.is_empty()
            && !rest.groups.iter().any(costly)
            && others.iter().all(|o| {
                o.forced == 0 && o.life == 0 && o.reps.is_empty() && at_most(&o.units, &a.units)
            })
        {
            // Better than the others in everything but life, which nothing else needs.
            most
        } else {
            0
        };
        let others = Rc::new(others.to_vec());
        let mut k = most;
        while k >= least {
            let mut q = rest.clone();
            if n > k {
                q.groups.push(Group {
                    n: n - k,
                    alts: others.clone(),
                });
            }
            self.take(&mut q, a, k);
            if self.solve(q)? {
                return Ok(true);
            }
            if k == 0 {
                break;
            }
            k -= 1;
        }
        Ok(false)
    }

    /// A necessary condition (Hall's condition on a relaxation): for each set of the buckets
    /// still required, the supply and the best each group could do for that set are enough,
    /// with the life shared by the groups as well as fractions of objects could share it.
    fn bound_holds(&self, p: &Problem) -> bool {
        let required: Vec<Mask> = (0..p.rem.len())
            .filter(|b| p.rem[*b] > 0)
            .map(|b| 1 << b)
            .collect();
        let mut sets: Vec<Mask> = Vec::new();
        if required.len() <= MAX_BOUND_BUCKETS {
            sets.push(0);
            for b in &required {
                for i in 0..sets.len() {
                    sets.push(sets[i] | b);
                }
            }
        } else {
            sets.extend(&required);
            sets.push(needed(&p.rem));
        }
        sets.into_iter().all(|set| {
            let need = (0..p.rem.len())
                .filter(|b| set & (1 << b) != 0)
                .fold(0u64, |a, b| a.saturating_add(p.rem[b]));
            serves(&p.supply, set) >= need || self.most(p, set) >= need
        })
    }

    /// At least as many units for the buckets in `set` as the problem can provide.
    fn most(&self, p: &Problem, set: Mask) -> u64 {
        let mut have = serves(&p.supply, set);
        // (units gained, life) for up to n objects of a group.
        let mut paid: Vec<(u64, u64, u64)> = Vec::new();
        for g in &p.groups {
            let gives = |a: &Alt| {
                serves(&a.units, set).saturating_add(u64::from((a.forced & set).count_ones()))
            };
            let free = |a: &&Alt| a.life == 0;
            let base = g.alts.iter().filter(free).map(gives).max().unwrap_or(0);
            have = have.saturating_add(base.saturating_mul(g.n));
            let dear = || g.alts.iter().filter(|a| a.life > 0 && gives(a) > base);
            if let (Some(gain), Some(life)) = (
                dear().map(|a| gives(a) - base).max(),
                dear().map(|a| a.life).min(),
            ) {
                paid.push((gain, life, g.n));
            }
            for r in g.alts.iter().flat_map(|a| &a.reps) {
                let outs = &self.reps[*r as usize].outs;
                let best = outs.iter().map(|u| serves(u, set)).max().unwrap_or(0);
                let times = self.cap.saturating_mul(g.n);
                have = have.saturating_add(best.saturating_mul(times));
            }
        }
        paid.sort_by(|a, b| {
            let (x, y) = (
                u128::from(a.0) * u128::from(b.1),
                u128::from(b.0) * u128::from(a.1),
            );
            y.cmp(&x)
        });
        let mut life = p.life;
        for (gain, cost, n) in paid {
            let t = n.min(life / cost);
            have = have.saturating_add(gain.saturating_mul(t));
            life -= t * cost;
            if t < n {
                let part = (u128::from(gain) * u128::from(life)).div_ceil(u128::from(cost));
                have = have.saturating_add(u64::try_from(part).unwrap_or(u64::MAX));
                break;
            }
        }
        have
    }
}

/// The buckets that still require something.
pub(super) fn needed(rem: &[u64]) -> Mask {
    rem.iter()
        .enumerate()
        .filter(|(_, r)| **r > 0)
        .fold(0, |a, (b, _)| a | 1 << b)
}
