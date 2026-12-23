//! The halves of a cost's hybrid symbols, announced before its total cost is determined
//! (CR 601.2b, 602.2b, 118.13a): a cost reduction sees the nonhybrid cost the player
//! announced (CR 601.2f, 118.7).
//!
//! Which half was announced matters only for some symbols of some costs: with "costs {1}
//! less", {2/U}{2/R}{2/W} costs {1}{R}{W}, {U}{1}{W}, {U}{R}{1}, {U}{R}{W} (nothing to
//! reduce), {U}{3}, ... and with "costs {W} less", {W/U} costs nothing or {U}; the {2/U} of
//! {3}{2/U} costs the same either way once "costs {1} less" has taken {1} of the {3}.
//! [`reduced`] applies the reductions to a cost with every assignment of halves, and leaves
//! open the symbols whose half makes no difference (how they're paid is chosen as the cost
//! is paid, `cost_rules::choose_payment_ways_for`, as when nothing is reduced).
//!
//! * A check whether something could be cast or activated tries each of the costs.
//! * As a spell or ability is proposed, its controller is asked for the half of each symbol
//!   that matters ([`announce`]); the answers are recorded on it and restrict the costs.
//! * A symbol left to the automatic payment ("either way", the default answer) is settled as
//!   the total cost is determined: the first of the costs that can be paid, the least mana
//!   first.
//!
//! Phyrexian symbols, hybrid ones ({G/U/P}) included, aren't part of this: a colored
//! reduction reduces them as `phyrexian-symbol-colored-reduction` says.

use crate::ability::{Cost, CostPart};
use crate::cost_rules::{half_symbol, halves, payment_labels};
use crate::game::Game;
use crate::mana::{ManaCost, ManaSymbol};
use crate::types::*;

/// Keys in the `chosen_values` of a spell or activated ability on the stack recording how
/// its controller announced they'll pay its hybrid symbols: `HYBRID_WAY_KEY` plus the
/// symbol's code, for all the symbols alike (they're interchangeable), an [`Announced`].
const HYBRID_WAY_KEY: u16 = 0x7b00;

/// How many symbols of one kind were announced each way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Announced {
    /// Paid with the first half.
    first: u32,
    /// Paid with the second half.
    second: u32,
    /// Left to the automatic payment.
    either: u32,
}

impl Announced {
    fn pack(self) -> i64 {
        i64::from(self.first) | i64::from(self.second) << 20 | i64::from(self.either) << 40
    }

    fn unpack(v: i64) -> Announced {
        let part = |shift: u32| ((v >> shift) & 0xf_ffff) as u32;
        Announced {
            first: part(0),
            second: part(20),
            either: part(40),
        }
    }
}

/// The code of a hybrid symbol; `None` for the others (Phyrexian ones included).
fn code(s: ManaSymbol) -> Option<u16> {
    let i = |c: Color| c as u16;
    Some(match s {
        ManaSymbol::Hybrid(a, b) => i(a) * 8 + i(b),
        ManaSymbol::TwoHybrid(c) => 0x40 + i(c),
        ManaSymbol::ColorlessHybrid(c) => 0x48 + i(c),
        _ => return None,
    })
}

/// The ways announced for the hybrid symbols `s` of the cost of `stack_obj`.
fn announced(g: &Game, stack_obj: Option<ObjectId>, s: ManaSymbol) -> Announced {
    let si = stack_obj.and_then(|id| g.obj(id).stack.as_deref());
    code(s)
        .and_then(|c| si?.chosen_values.get(&(HYBRID_WAY_KEY + c)).copied())
        .map(Announced::unpack)
        .unwrap_or_default()
}

/// How many hybrid symbols `s` of the cost of `stack_obj` were announced "either way" (not
/// asked about again as the cost is paid).
pub(crate) fn left_either_way(g: &Game, stack_obj: Option<ObjectId>, s: ManaSymbol) -> u32 {
    announced(g, stack_obj, s).either
}

/// One total cost the announcements allow.
#[derive(Clone, Debug)]
pub struct HalfWay {
    /// The cost once reduced; its hybrid symbols still open are paid either way.
    pub cost: Cost,
    /// How much of its generic mana X still represents (`payment_rules::x_left`).
    pub x_left: u32,
}

/// The costs [`reduced`] finds.
pub struct Reduced {
    /// At least one, the least mana first, then the fewest colored symbols.
    pub ways: Vec<HalfWay>,
    /// The first hybrid symbol of the cost whose half changes them and hasn't been
    /// announced yet.
    unannounced: Option<ManaSymbol>,
}

/// A cost's mana as symbols in a canonical order, its generic mana apart.
fn canonical(cost: &Cost) -> (u32, Vec<ManaSymbol>) {
    let Some(m) = &cost.mana else {
        return (0, vec![]);
    };
    let mut v: Vec<ManaSymbol> = m
        .symbols
        .iter()
        .copied()
        .filter(|s| !matches!(s, ManaSymbol::Generic(_)))
        .collect();
    v.sort_unstable();
    (m.generic_amount(), v)
}

/// `cost` (in canonical form) without one `s`, if it has it.
fn without(cost: &(u32, Vec<ManaSymbol>), s: ManaSymbol) -> Option<(u32, Vec<ManaSymbol>)> {
    let (generic, symbols) = cost;
    if let ManaSymbol::Generic(n) = s {
        return Some((generic.checked_sub(n)?, symbols.clone()));
    }
    let i = symbols.iter().position(|x| *x == s)?;
    let mut symbols = symbols.clone();
    symbols.remove(i);
    Some((*generic, symbols))
}

/// `cost` without its hybrid symbols, plus `add` (generic mana as a single symbol, first).
fn with_symbols(cost: &Cost, add: impl IntoIterator<Item = ManaSymbol>) -> Cost {
    let mut generic = 0u32;
    let mut symbols = ManaCost::default();
    let kept = cost.mana.iter().flat_map(|m| m.symbols.iter().copied());
    for s in kept.filter(|s| code(*s).is_none()).chain(add) {
        match s {
            ManaSymbol::Generic(n) => generic = generic.saturating_add(n),
            s => symbols.symbols.push(s),
        }
    }
    if generic > 0 {
        symbols.symbols.insert(0, ManaSymbol::Generic(generic));
    }
    Cost {
        mana: Some(symbols),
        parts: cost.parts.clone(),
    }
}

fn parts_text(parts: &[CostPart]) -> String {
    format!("{parts:?}")
}

/// Applies the reductions `reduce` to `cost` (every increase in it already, CR 601.2f),
/// with its hybrid symbols paid as announced for `stack_obj` and the others with each half
/// (see the module's documentation). `x_part`: how much of its generic mana X represents.
pub(crate) fn reduced(
    g: &Game,
    stack_obj: Option<ObjectId>,
    cost: &Cost,
    x_part: u32,
    reduce: &dyn Fn(&mut Cost),
) -> Reduced {
    let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
    let run = |mut c: Cost| {
        let before = generic(&c);
        reduce(&mut c);
        let x_left = crate::payment_rules::x_left(x_part, before, generic(&c));
        HalfWay { cost: c, x_left }
    };
    // The hybrid symbols by kind, in the order they first appear.
    let mut kinds: Vec<(ManaSymbol, u32)> = Vec::new();
    for s in cost.mana.iter().flat_map(|m| m.symbols.iter().copied()) {
        if code(s).is_some() {
            match kinds.iter_mut().find(|(k, _)| *k == s) {
                Some((_, n)) => *n += 1,
                None => kinds.push((s, 1)),
            }
        }
    }
    if kinds.is_empty() {
        return Reduced {
            ways: vec![run(cost.clone())],
            unannounced: None,
        };
    }
    // The halves announced; the other symbols are open.
    let mut fixed: Vec<ManaSymbol> = Vec::new();
    struct Open {
        symbol: ManaSymbol,
        first: ManaSymbol,
        second: ManaSymbol,
        count: u32,
        unasked: bool,
    }
    let mut open: Vec<Open> = Vec::new();
    for (s, n) in kinds {
        let [a, b] = halves(s).expect("a hybrid symbol").map(half_symbol);
        let said = announced(g, stack_obj, s);
        let first = said.first.min(n);
        let second = said.second.min(n - first);
        let count = n - first - second;
        fixed.extend(std::iter::repeat_n(a, first as usize));
        fixed.extend(std::iter::repeat_n(b, second as usize));
        if count > 0 {
            open.push(Open {
                symbol: s,
                first: a,
                second: b,
                count,
                unasked: said.either < count,
            });
        }
    }
    // Whether anything reduces a cost with plenty of every kind of mana: if not, no half
    // matters. (The first run: the one the differential harness captures the changes of.)
    let plenty = {
        let mut m = ManaCost::generic(PLENTY);
        for c in Color::ALL {
            m.symbols
                .extend(std::iter::repeat_n(ManaSymbol::Colored(c), PLENTY as usize));
        }
        m.symbols
            .extend(std::iter::repeat_n(ManaSymbol::Colorless, PLENTY as usize));
        Cost {
            mana: Some(m),
            parts: cost.parts.clone(),
        }
    };
    let after = run(plenty.clone()).cost;
    let nothing_reduced = canonical(&after) == canonical(&plenty)
        && parts_text(&after.parts) == parts_text(&plenty.parts);
    crate::costs_export::uncaptured(|| {
        if nothing_reduced || open.is_empty() {
            let symbols: Vec<ManaSymbol> = fixed
                .into_iter()
                .chain(
                    open.iter()
                        .flat_map(|o| std::iter::repeat_n(o.symbol, o.count as usize)),
                )
                .collect();
            return Reduced {
                ways: vec![run(with_symbols(cost, symbols))],
                unannounced: None,
            };
        }
        // Every assignment: how many symbols of each kind are paid with their second half,
        // the last kind varying fastest.
        let mut assignments: Vec<Vec<u32>> = vec![vec![]];
        for o in &open {
            assignments = assignments
                .into_iter()
                .flat_map(|a| {
                    (0..=o.count).map(move |k| {
                        let mut a = a.clone();
                        a.push(k);
                        a
                    })
                })
                .collect();
        }
        let results: Vec<HalfWay> = assignments
            .iter()
            .map(|a| {
                let mut symbols = fixed.clone();
                for (o, k) in open.iter().zip(a) {
                    symbols.extend(std::iter::repeat_n(o.first, (o.count - k) as usize));
                    symbols.extend(std::iter::repeat_n(o.second, *k as usize));
                }
                run(with_symbols(cost, symbols))
            })
            .collect();
        let keys: Vec<(u32, Vec<ManaSymbol>)> =
            results.iter().map(|r| canonical(&r.cost)).collect();
        let parts: Vec<String> = results.iter().map(|r| parts_text(&r.cost.parts)).collect();
        // A kind's half doesn't matter if, whatever the others are, paying one more symbol
        // with its second half only puts that half in the reduced cost in place of the first.
        let mut stride = assignments.len();
        let matters: Vec<bool> = open
            .iter()
            .enumerate()
            .map(|(i, o)| {
                stride /= o.count as usize + 1;
                (0..assignments.len()).any(|n| {
                    if assignments[n][i] == o.count {
                        return false;
                    }
                    let m = n + stride;
                    let same = match (without(&keys[n], o.first), without(&keys[m], o.second)) {
                        (Some(x), Some(y)) => x == y,
                        _ => false,
                    };
                    !same
                        || parts[n] != parts[m]
                        || results[n].x_left != results[m].x_left
                })
            })
            .collect();
        let mut ways: Vec<HalfWay> = Vec::new();
        let mut seen: Vec<((u32, Vec<ManaSymbol>), &String, u32)> = Vec::new();
        for (n, a) in assignments.iter().enumerate() {
            // The kinds whose half doesn't matter stay open.
            if a.iter().zip(&matters).any(|(k, m)| *k > 0 && !m) {
                continue;
            }
            let key = (keys[n].clone(), &parts[n], results[n].x_left);
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let mut way = results[n].clone();
            if let Some(m) = way.cost.mana.as_mut() {
                for (o, _) in open.iter().zip(&matters).filter(|(_, m)| !**m) {
                    let mut left = o.count;
                    for s in m.symbols.iter_mut() {
                        if left > 0 && *s == o.first {
                            *s = o.symbol;
                            left -= 1;
                        }
                    }
                }
            }
            ways.push(way);
        }
        ways.sort_by_key(|w| {
            let colored = w.cost.mana.iter().flat_map(|m| m.symbols.iter());
            (
                crate::activation_costs::mana_amount(&w.cost),
                colored
                    .filter(|s| !matches!(s, ManaSymbol::Generic(_)))
                    .count(),
            )
        });
        Reduced {
            ways,
            unannounced: open
                .iter()
                .zip(&matters)
                .find(|(o, m)| **m && o.unasked)
                .map(|(o, _)| o.symbol),
        }
    })
}

/// More mana of each kind than cost reductions are checked against (see [`reduced`]).
const PLENTY: u32 = 4;

/// CR 601.2b, 602.2b, 118.13a: as the spell or ability `stack_obj` is proposed, its
/// controller `p` announces the half they'll pay for each hybrid symbol of its cost whose
/// half changes its total cost, one after another (`costs`: the total costs the
/// announcements so far allow). "Either way", the default answer, leaves the choice to the
/// automatic payment.
pub(crate) fn announce(
    g: &mut Game,
    p: PlayerId,
    stack_obj: ObjectId,
    costs: impl Fn(&mut Game) -> Reduced,
) {
    while let Some(s) = costs(g).unannounced {
        let options = halves(s).expect("a hybrid symbol");
        let pick = g.ask_option(
            p,
            Some(stack_obj),
            &format!("How will you pay {s}?"),
            payment_labels(s, &options, None),
        );
        let mut said = announced(g, Some(stack_obj), s);
        match pick {
            1 => said.first += 1,
            2 => said.second += 1,
            _ => said.either += 1,
        }
        let Some(si) = g.objects[stack_obj.0 as usize].stack.as_mut() else {
            return;
        };
        let code = code(s).expect("a hybrid symbol");
        si.chosen_values.insert(HYBRID_WAY_KEY + code, said.pack());
    }
}

/// The way to pay settled as the total cost is determined: the first of `ways` that
/// `payable` accepts (the first of all if none).
pub(crate) fn settle(mut ways: Vec<HalfWay>, payable: impl Fn(&HalfWay) -> bool) -> HalfWay {
    let pick = match ways.len() {
        1 => 0,
        _ => ways.iter().position(payable).unwrap_or(0),
    };
    ways.swap_remove(pick)
}
