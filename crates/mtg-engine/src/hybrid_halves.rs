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
//!   first. Its controller then chooses the order of the reductions, if that changes the
//!   total cost (`activation_costs::choose_total`).
//!
//! Phyrexian symbols, hybrid ones ({G/U/P}) included, aren't part of this: how each is paid
//! is always asked, and a colored reduction reduces them as
//! `phyrexian-symbol-colored-reduction` says, a hybrid one announced as a color as a symbol
//! of that color alone (`cost_rules::hold_announced`).

use crate::ability::{Cost, CostPart, Value};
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
    /// Which halves its hybrid symbols are paid with: the same for the total costs different
    /// orders of the reductions give (CR 601.2f).
    halves: usize,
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

/// What the half announced for the hybrid symbols of one kind does to a cost once reduced
/// (see [`reduced`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum HalfEffect {
    /// Nothing: the reductions take the symbols whichever half it is.
    Reduced,
    /// The symbols are still to be paid, with whichever half it is.
    Paid,
    /// It changes the cost otherwise.
    Matters,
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
/// (see the module's documentation). `reduce` gives the costs the reductions leave of a cost
/// (in one order or in every one, the least mana first), each with how much of its generic
/// mana X still represents.
pub(crate) fn reduced(
    g: &Game,
    stack_obj: Option<ObjectId>,
    cost: &Cost,
    reduce: &dyn Fn(&Cost) -> Vec<(Cost, u32)>,
) -> Reduced {
    let run = |halves: usize, c: &Cost| -> Vec<HalfWay> {
        let way = |(cost, x_left)| HalfWay {
            halves,
            cost,
            x_left,
        };
        reduce(c).into_iter().map(way).collect()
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
            ways: run(0, cost),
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
    let nothing_reduced = run(0, &plenty).iter().all(|after| {
        canonical(&after.cost) == canonical(&plenty)
            && parts_text(&after.cost.parts) == parts_text(&plenty.parts)
    });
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
                ways: run(0, &with_symbols(cost, symbols)),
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
        let results: Vec<Vec<HalfWay>> = assignments
            .iter()
            .enumerate()
            .map(|(n, a)| {
                let mut symbols = fixed.clone();
                for (o, k) in open.iter().zip(a) {
                    symbols.extend(std::iter::repeat_n(o.first, (o.count - k) as usize));
                    symbols.extend(std::iter::repeat_n(o.second, *k as usize));
                }
                run(n, &with_symbols(cost, symbols))
            })
            .collect();
        // Each cost found, in a form that can be compared; `less`: one such symbol less in
        // each (`None` if one has none).
        type Key = ((u32, Vec<ManaSymbol>), String, u32);
        let keys: Vec<Vec<Key>> = results
            .iter()
            .map(|ways| {
                let key = |w: &HalfWay| (canonical(&w.cost), parts_text(&w.cost.parts), w.x_left);
                let mut keys: Vec<Key> = ways.iter().map(key).collect();
                keys.sort_unstable();
                keys
            })
            .collect();
        let less = |keys: &[Key], s: ManaSymbol| -> Option<Vec<Key>> {
            let one = |(mana, parts, x): &Key| Some((without(mana, s)?, parts.clone(), *x));
            let mut v = keys.iter().map(one).collect::<Option<Vec<Key>>>()?;
            v.sort_unstable();
            Some(v)
        };
        // What the half of a kind's symbols does, whatever the others are: paying one more
        // symbol with its second half can put that half in the reduced costs in place of the
        // first (the symbol is still to be paid), or leave them as they are (the reductions
        // take the symbol, whichever its half).
        let mut stride = assignments.len();
        let effects: Vec<HalfEffect> = open
            .iter()
            .enumerate()
            .map(|(i, o)| {
                stride /= o.count as usize + 1;
                let each = |f: &dyn Fn(&[Key], &[Key]) -> bool| {
                    (0..assignments.len())
                        .filter(|n| assignments[*n][i] < o.count)
                        .all(|n| f(&keys[n], &keys[n + stride]))
                };
                if each(&|first, second| first == second) {
                    HalfEffect::Reduced
                } else if each(&|first, second| {
                    let rest = less(first, o.first);
                    rest.is_some() && rest == less(second, o.second)
                }) {
                    HalfEffect::Paid
                } else {
                    HalfEffect::Matters
                }
            })
            .collect();
        let matters = |i: usize| effects[i] == HalfEffect::Matters;
        let mut ways: Vec<HalfWay> = Vec::new();
        let mut seen: Vec<&Vec<Key>> = Vec::new();
        for (n, a) in assignments.iter().enumerate() {
            // The kinds whose half doesn't matter stay open.
            if a.iter().enumerate().any(|(i, k)| *k > 0 && !matters(i)) || seen.contains(&&keys[n])
            {
                continue;
            }
            seen.push(&keys[n]);
            for mut way in results[n].iter().cloned() {
                if let Some(m) = way.cost.mana.as_mut() {
                    let still_paid = open.iter().zip(&effects);
                    for (o, _) in still_paid.filter(|(_, e)| **e == HalfEffect::Paid) {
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
        }
        // (A stable sort: the costs of the same halves stay in their order.)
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
                .enumerate()
                .find(|(i, o)| matters(*i) && o.unasked)
                .map(|(_, o)| o.symbol),
        }
    })
}

/// [`reduced`] for a cost with a reduction that "can't reduce the mana in that cost to less
/// than one mana" (Training Grounds). 2 life announced for a Phyrexian symbol isn't mana (CR
/// 601.2b, 107.4f): {1}{R/P} costs {R}, or {1} and 2 life, never 2 life alone. So when that
/// minimum is reached by paying life for every Phyrexian symbol left open (none being
/// announced as mana), the ways with one of them paid with mana come first, then the one with
/// all of them paid with life, as `cast_rules::raised_to_minimum` does for a minimum total
/// cost. (`cost`: without the symbols announced as life, `cost_rules::hold_announced`.)
pub(crate) fn reduced_to_one_mana(
    g: &Game,
    stack_obj: Option<ObjectId>,
    cost: &Cost,
    reduce: &dyn Fn(&Cost) -> Vec<(Cost, u32)>,
) -> Reduced {
    let usual = reduced(g, stack_obj, cost, reduce);
    let mut open: Vec<ManaSymbol> = cost
        .mana
        .iter()
        .flat_map(|m| m.symbols.iter().copied())
        .filter(|s| s.is_phyrexian())
        .collect();
    let as_mana = (0u16..)
        .map_while(|k| crate::cost_rules::announced_phyrexian(g, stack_obj, k))
        .filter(|way| *way > 0)
        .count();
    // (Those announced as life aren't in `cost`; one announced as mana is one mana at least.)
    if open.is_empty() || as_mana > crate::cost_rules::announced_as_life(g, stack_obj) {
        return usual;
    }
    let mut life = cost.clone();
    if let Some(m) = life.mana.as_mut() {
        m.symbols.retain(|s| !s.is_phyrexian());
    }
    life.parts.push(CostPart::PayLife(Value::c(
        open.len().saturating_mul(2) as i32
    )));
    crate::costs_export::uncaptured(|| {
        let life = reduced(g, stack_obj, &life, reduce);
        // Whether the mana left is the same either way: the minimum doesn't matter then.
        let mana = |r: &Reduced| -> Vec<(u32, Vec<ManaSymbol>)> {
            let mana = |w: &HalfWay| {
                let (generic, mut symbols) = canonical(&w.cost);
                symbols.retain(|s| !s.is_phyrexian());
                (generic, symbols)
            };
            r.ways.iter().map(mana).collect()
        };
        if mana(&life) == mana(&usual) {
            return usual;
        }
        open.sort_unstable();
        open.dedup();
        let with_mana = open.into_iter().map(|s| {
            let mut c = cost.clone();
            let symbols = c.mana.iter_mut().flat_map(|m| m.symbols.iter_mut());
            for x in symbols.filter(|x| **x == s).take(1) {
                *x = match s {
                    ManaSymbol::PhyrexianHybrid(a, b) => ManaSymbol::Hybrid(a, b),
                    ManaSymbol::PhyrexianAny(a, b) => ManaSymbol::AnyType(a, b),
                    s => s.colors().iter().next().map_or(s, ManaSymbol::Colored),
                };
            }
            reduced(g, stack_obj, &c, reduce)
        });
        let mut all = Reduced {
            ways: vec![],
            unannounced: usual.unannounced,
        };
        let mut halves = 0;
        for r in with_mana.chain([life]) {
            let most = r.ways.iter().map(|w| w.halves).max().unwrap_or(0);
            all.ways.extend(r.ways.into_iter().map(|w| HalfWay {
                halves: halves + w.halves,
                ..w
            }));
            halves += most + 1;
        }
        all
    })
}

/// What a reduction by `n` generic mana can leave of `cost`, a cost that isn't a spell's or an
/// ability's total cost ("pay its mana cost reduced by {2}", "Its foretell cost is equal to
/// its mana cost reduced by {2}"), as [`reduced`] does for those: the player pays its
/// monocolored hybrid symbols with the halves they choose, and the reduction takes from one
/// only if that's {2} (CR 118.7a, 118.13b). At least one cost. Its symbols stay hybrid where
/// both halves can still be paid, and a cost that never lets the player pay less than another
/// is left out: {2/R}{2/R}{2/R} reduced by {2} is {2/R}{2/R}, {2/W}{2/U} is {2/U} or {2/W},
/// and {2/R}{2/R} reduced by {1} is {1}{2/R}. The reduction can also take from what an {X}
/// stands for (CR 107.4b): {X}{2/R} reduced by {2} is {X}, or {R} with X = 2.
pub(crate) fn generic_reduced(cost: &ManaCost, n: u32) -> Vec<ManaCost> {
    let two = |s: &&ManaSymbol| matches!(s, ManaSymbol::TwoHybrid(_));
    let symbols = |m: &ManaCost| m.symbols.iter().filter(two).count();
    let beyond = n.saturating_sub(cost.generic_amount());
    // How many of the symbols the rest of the reduction takes from.
    let most = (beyond.div_ceil(2) as usize).min(symbols(cost));
    let fewest = if cost.has_x() { 0 } else { most };
    let mut ways = with_generic_halves(cost);
    ways.retain(|w| (fewest..=most).contains(&(symbols(cost) - symbols(w))));
    ways.sort_by_key(symbols);
    for w in &mut ways {
        w.reduce_generic(n);
    }
    ways
}

/// Reduces `cost` by `n` generic mana, a monocolored hybrid symbol of it too: the first of
/// the costs [`generic_reduced`] finds (there's only one unless the symbols the reduction
/// could take have different colors).
pub(crate) fn reduce_generic(cost: &mut ManaCost, n: u32) {
    if n > 0 {
        *cost = generic_reduced(cost, n).swap_remove(0);
    }
}

/// `cost` with its monocolored hybrid symbols ({2/W}) paid with either half, and with some or
/// all of them paid with {2}, generic mana (CR 107.4e) that something other than mana may pay
/// then (improvise, delve, assist): the fewest of them first, `cost` itself being the first.
pub(crate) fn with_generic_halves(cost: &ManaCost) -> Vec<ManaCost> {
    let mut ways = vec![cost.clone()];
    let mut last = 0;
    // (Each way of the last round with one more symbol paid with {2}.)
    while last < ways.len() {
        let round = last..ways.len();
        last = ways.len();
        for n in round {
            for i in 0..ways[n].symbols.len() {
                if !matches!(ways[n].symbols[i], ManaSymbol::TwoHybrid(_)) {
                    continue;
                }
                let mut way = ways[n].clone();
                way.symbols.remove(i);
                way.add(&ManaCost::generic(2));
                let way = Cost::mana(way);
                let seen = |x: &ManaCost| canonical(&Cost::mana(x.clone())) == canonical(&way);
                if !ways[last..].iter().any(seen) {
                    ways.extend(way.mana);
                }
            }
        }
    }
    ways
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

/// The halves left to the automatic payment, settled as the total cost is determined: those
/// of the first of `ways` that can be paid (`payable`), with the mana that may be spent on it
/// (`true`: with the restrictions on how mana may be spent, CR 106.6, that a check whether
/// something could be cast or activated leaves out). If none can, those of the first that check
/// accepts (`false`), or of the first of all. Returns the total costs they allow, one for
/// each order of the reductions that makes a different one (with how much of its generic mana
/// X still represents).
pub(crate) fn settle(
    ways: Vec<HalfWay>,
    payable: impl Fn(&HalfWay, bool) -> bool,
) -> Vec<(Cost, u32)> {
    let halves = |w: &HalfWay| w.halves;
    let first = halves(&ways[0]);
    let settled = match ways.iter().all(|w| w.halves == first) {
        true => first,
        false => [true, false]
            .into_iter()
            .find_map(|restrictions| ways.iter().find(|w| payable(w, restrictions)))
            .map_or(first, halves),
    };
    ways.into_iter()
        .filter(|w| w.halves == settled)
        .map(|w| (w.cost, w.x_left))
        .collect()
}
