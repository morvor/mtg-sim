//! Costs (CR 118): unpayable costs (CR 118.6), cost reductions by mana symbols
//! (CR 118.7a–g), choosing how to pay symbols that can be paid in more than one way
//! (CR 118.13), and casting "if able" (CR 118.8c).

use crate::ability::*;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{ManaCost, ManaSymbol};
use crate::mana_abilities::Tapping;
use crate::types::*;
use smallvec::smallvec;
use std::collections::{BTreeMap, VecDeque};

/// Keys in a spell's `chosen_values` recording which half of each hybrid mana symbol of a
/// cost reduction the player chose (CR 118.7e): `REDUCTION_HALF_KEY + i` for the i-th
/// hybrid symbol among the reductions that apply.
pub const REDUCTION_HALF_KEY: u16 = 0x7e00;

/// The mana cost of an object with no mana cost: an unpayable cost (CR 118.6). No
/// payment can satisfy it, and increasing it or adding to it leaves it unpayable
/// (CR 118.6a).
pub fn unpayable() -> ManaCost {
    ManaCost {
        symbols: smallvec![ManaSymbol::Infinity],
        x_reduced: 0,
    }
}

/// A half of a hybrid mana symbol.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Half {
    Color(Color),
    Colorless,
    /// The generic half of a {2/W}-style symbol.
    Generic(u32),
}

/// The halves of a hybrid (or Phyrexian hybrid) mana symbol, if it is one.
pub fn halves(s: ManaSymbol) -> Option<[Half; 2]> {
    Some(match s {
        ManaSymbol::Hybrid(a, b) | ManaSymbol::PhyrexianHybrid(a, b) => {
            [Half::Color(a), Half::Color(b)]
        }
        ManaSymbol::TwoHybrid(c) => [Half::Color(c), Half::Generic(2)],
        ManaSymbol::ColorlessHybrid(c) => [Half::Colorless, Half::Color(c)],
        _ => return None,
    })
}

/// Reduces `cost` by one mana of color `c` (CR 118.7b, 118.7c): the halves of its hybrid
/// symbols that matter were announced before (CR 601.2b, 601.2f, `hybrid_halves`), so a
/// hybrid symbol still in it isn't reduced. A Phyrexian symbol of color `c` is, when the
/// cost has no plain `c` symbol: it's a colored mana symbol (CR 107.4f) whose controller is
/// taken to have announced paying it with mana rather than 2 life (interpretation
/// `phyrexian-symbol-colored-reduction`). Returns the generic mana it would still reduce the
/// cost by, but `cost` hasn't: 1 or 0.
pub(crate) fn reduce_one_colored(cost: &mut ManaCost, c: Color, colored_only: bool) -> u32 {
    // Last a hybrid Phyrexian symbol left open, which mana of its other color reduces too.
    let hybrid_with_c =
        |s: &ManaSymbol| matches!(*s, ManaSymbol::PhyrexianHybrid(a, b) if a == c || b == c);
    let find = |f: &dyn Fn(&ManaSymbol) -> bool| cost.symbols.iter().position(f);
    if let Some(i) = find(&|s| *s == ManaSymbol::Colored(c))
        .or_else(|| find(&|s| *s == ManaSymbol::Phyrexian(c)))
        .or_else(|| find(&hybrid_with_c))
    {
        cost.symbols.remove(i);
        0
    } else if !colored_only {
        // CR 118.7b, 118.7c: the generic component is reduced instead.
        reduce_generic_component(cost, 1)
    } else {
        0
    }
}

/// Reduces the generic component of `cost` by `n` (CR 118.7a); returns what it didn't have.
pub(crate) fn reduce_generic_component(cost: &mut ManaCost, n: u32) -> u32 {
    let left = n.saturating_sub(cost.generic_amount());
    cost.reduce_generic(n);
    left
}

fn reduce_one_colorless(cost: &mut ManaCost, colored_only: bool) -> u32 {
    if let Some(i) = cost
        .symbols
        .iter()
        .position(|s| *s == ManaSymbol::Colorless)
    {
        cost.symbols.remove(i);
        0
    } else if !colored_only {
        // CR 118.7b, 118.7d.
        reduce_generic_component(cost, 1)
    } else {
        0
    }
}

/// The half of a hybrid reduction symbol that reduces `cost` the most, used when the
/// player hasn't chosen.
pub fn default_half(cost: &ManaCost, s: ManaSymbol) -> Half {
    let [a, b] = halves(s).expect("hybrid symbol");
    let useful = |h: Half| match h {
        Half::Color(c) => cost.symbols.contains(&ManaSymbol::Colored(c)),
        Half::Colorless => cost.symbols.contains(&ManaSymbol::Colorless),
        Half::Generic(n) => cost.generic_amount() >= n,
    };
    if useful(a) || !useful(b) {
        a
    } else {
        b
    }
}

/// Reduces `cost` by the mana symbols of `by` (CR 118.7a–g). `half` gives the half the
/// player chose for the i-th hybrid symbol of `by` (CR 118.7e). With `colored_only`
/// ("This effect reduces only the amount of colored mana you pay"), colored reductions
/// don't reduce the generic component. Returns the generic mana it would still reduce the
/// cost by, but `cost` hasn't (the rest of a total cost may, `kwa::bending`).
pub fn reduce_by(
    cost: &mut ManaCost,
    by: &ManaCost,
    colored_only: bool,
    mut half: impl FnMut(usize, &ManaCost, ManaSymbol) -> Half,
) -> u32 {
    let mut hybrid_index = 0;
    let mut left = 0;
    for s in by.symbols.iter().copied() {
        left += match s {
            // CR 118.7a: generic reductions affect only the generic component.
            ManaSymbol::Generic(n) => reduce_generic_component(cost, n),
            // CR 118.7b, 118.7c; CR 118.7f: a Phyrexian symbol reduces the cost by one
            // mana of its color.
            ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => {
                reduce_one_colored(cost, c, colored_only)
            }
            // CR 118.7b, 118.7d.
            ManaSymbol::Colorless => reduce_one_colorless(cost, colored_only),
            // CR 118.7g: snow symbols reduce the generic component.
            ManaSymbol::Snow => reduce_generic_component(cost, 1),
            // CR 118.7e: the player chooses one half of a hybrid symbol.
            ManaSymbol::Hybrid(..)
            | ManaSymbol::TwoHybrid(_)
            | ManaSymbol::ColorlessHybrid(_)
            | ManaSymbol::PhyrexianHybrid(..) => {
                let h = half(hybrid_index, cost, s);
                hybrid_index += 1;
                match h {
                    Half::Color(c) => reduce_one_colored(cost, c, colored_only),
                    Half::Colorless => reduce_one_colorless(cost, colored_only),
                    Half::Generic(n) => reduce_generic_component(cost, n),
                }
            }
            ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z | ManaSymbol::Half(_) => 0,
            // Only in a total cost being paid, never in a reduction.
            ManaSymbol::Infinity
            | ManaSymbol::PhyrexianAny(..)
            | ManaSymbol::AnyType(..)
            | ManaSymbol::AnyTypeColorless => 0,
        };
    }
    left
}

fn half_label(h: Half) -> String {
    match h {
        Half::Color(c) => format!("{{{}}}", c.letter()),
        Half::Colorless => "{C}".into(),
        Half::Generic(n) => format!("{{{n}}}"),
    }
}

pub(crate) fn half_symbol(h: Half) -> ManaSymbol {
    match h {
        Half::Color(c) => ManaSymbol::Colored(c),
        Half::Colorless => ManaSymbol::Colorless,
        Half::Generic(n) => ManaSymbol::Generic(n),
    }
}

/// The hybrid reduction symbols that apply to casting `spell`, in the order
/// [`Game::total_cost_reduced`] applies them.
fn hybrid_reduction_symbols(g: &Game, p: PlayerId, spell: ObjectId) -> Vec<ManaSymbol> {
    let mut out = Vec::new();
    let o = g.obj(spell);
    let mut push = |m: &ManaCost| {
        out.extend(m.symbols.iter().copied().filter(|s| halves(*s).is_some()));
    };
    for a in &o.chars.abilities {
        if let AbilityKind::Static(s) = &a.kind {
            if let StaticEffect::CostModifier(
                cm @ CostModifier {
                    applies_to: CostTarget::ThisSpell,
                    change: CostChange::ReduceMana { mana, .. },
                    ..
                },
            ) = &s.effect
            {
                // Only a reduction that applies (its condition, CR 601.2f), as in
                // `total_cost_reduced`.
                let ctx = Ctx::new(Some(spell), p);
                if crate::spell_costs::own_change_applies(g, spell, &o.chars, s, cm, &ctx) {
                    push(mana);
                }
            }
        }
    }
    for (src, ctl, cm) in &g.statics.cost_modifiers {
        let ctx = Ctx::new(Some(*src), *ctl);
        if let (CostTarget::Spells(f), CostChange::ReduceMana { mana, .. }) =
            (&cm.applies_to, &cm.change)
        {
            if g.player_rel_matches(cm.who, p, &ctx)
                && g.matches(spell, &crate::casting::as_spell_filter(f), &ctx)
            {
                push(mana);
            }
        }
    }
    out
}

/// CR 118.7e, 601.2f: as the total cost of `spell` is determined, its controller chooses
/// a half of each hybrid mana symbol by which the cost is reduced. The choices are
/// recorded on the spell for [`Game::total_cost_reduced`].
pub fn choose_reduction_halves(g: &mut Game, p: PlayerId, spell: ObjectId) {
    for (i, s) in hybrid_reduction_symbols(g, p, spell)
        .into_iter()
        .enumerate()
    {
        let hs = halves(s).expect("hybrid symbol");
        let labels = hs.iter().map(|h| half_label(*h)).collect();
        let pick = g.ask_option(
            p,
            Some(spell),
            &format!("Cost reduction {s}: choose a half"),
            labels,
        );
        if let Some(si) = g.objects[spell.0 as usize].stack.as_mut() {
            si.chosen_values
                .insert(REDUCTION_HALF_KEY + i as u16, pick as i64);
        }
    }
}

/// The half of the i-th hybrid reduction symbol chosen for `spell` (CR 118.7e), or the
/// default choice.
pub fn chosen_half(g: &Game, spell: ObjectId, i: usize, cost: &ManaCost, s: ManaSymbol) -> Half {
    let chosen = g
        .obj(spell)
        .stack
        .as_deref()
        .and_then(|si| si.chosen_values.get(&(REDUCTION_HALF_KEY + i as u16)))
        .copied();
    match (chosen, halves(s)) {
        (Some(k), Some(hs)) if (k as usize) < 2 => hs[k as usize],
        _ => default_half(cost, s),
    }
}

/// Keys in the `chosen_values` of a spell or activated ability on the stack recording how
/// its controller announced they'll pay the k-th Phyrexian mana symbol of its cost
/// (CR 601.2b, 602.2b): `PHYREXIAN_WAY_KEY + k`, the option index of the question
/// [`choose_payment_ways`] asks, plus [`WAYS`] times which symbol it is
/// ([`phyrexian_colors`]).
pub const PHYREXIAN_WAY_KEY: u16 = 0x7d00;

/// More than the options for paying one symbol.
const WAYS: i64 = 8;

/// Which Phyrexian symbol `s` is, as a number for its colors: the same once mana of any
/// type may pay it ([`ManaSymbol::PhyrexianAny`]). A multiple of 6 for each first color,
/// plus the second one, or 5.
fn phyrexian_colors(s: ManaSymbol) -> Option<i64> {
    let (a, b) = match s {
        ManaSymbol::Phyrexian(a) | ManaSymbol::PhyrexianAny(a, None) => (a, 5),
        ManaSymbol::PhyrexianHybrid(a, b) | ManaSymbol::PhyrexianAny(a, Some(b)) => (a, b as i64),
        _ => return None,
    };
    Some(a as i64 * 6 + b)
}

/// The ways a mana symbol can be paid (CR 118.13): its halves (or its color, for a
/// Phyrexian symbol) and whether 2 life can pay it; `None` for a symbol paid one way.
fn payment_options(s: ManaSymbol) -> Option<(Vec<Half>, bool)> {
    Some(match s {
        ManaSymbol::Phyrexian(c) => (vec![Half::Color(c)], true),
        ManaSymbol::PhyrexianHybrid(..) => (halves(s)?.to_vec(), true),
        // One mana of any type (offered as "{1}"; paid as `ManaSymbol::AnyType`, which
        // keeps its colors) or 2 life.
        ManaSymbol::PhyrexianAny(..) => (vec![Half::Generic(1)], true),
        _ => (halves(s)?.to_vec(), false),
    })
}

/// The labels of the question "How will you pay {s}?": "either way" (left to the
/// automatic payment), each half, and the life that may pay it ("2 life" for a Phyrexian
/// symbol).
pub(crate) fn payment_labels(s: ManaSymbol, options: &[Half], life: Option<u32>) -> Vec<String> {
    let mut labels = vec![format!("{s}: either way")];
    labels.extend(options.iter().map(|h| half_label(*h)));
    if let Some(n) = life {
        labels.push(format!("{n} life"));
    }
    labels
}

/// The life an effect lets `p` pay rather than pay a mana symbol of (or with a half of) a
/// color ("For each {B} in a cost, you may pay 2 life rather than pay that mana"; see
/// `payment_rules.rs`): for a hybrid symbol, by choosing that half (K'rrik ruling).
/// Phyrexian symbols may already be paid with 2 life.
fn life_instead(s: ManaSymbol, life_for: &[(Color, u32)]) -> Option<u32> {
    let of = |c: Color| life_for.iter().find(|(x, _)| *x == c).map(|(_, n)| *n);
    match s {
        ManaSymbol::Colored(c) | ManaSymbol::TwoHybrid(c) | ManaSymbol::ColorlessHybrid(c) => of(c),
        ManaSymbol::AnyType(c, None) => of(c),
        ManaSymbol::Hybrid(a, b) | ManaSymbol::AnyType(a, Some(b)) => match (of(a), of(b)) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (x, y) => x.or(y),
        },
        _ => None,
    }
}

/// The life that may pay the mana symbol `s` rather than mana, and whether it's a Phyrexian symbol
/// (CR 107.4f), not one an effect lets be paid so ([`life_instead`]).
pub(crate) fn life_for_symbol(s: ManaSymbol, life_for: &[(Color, u32)]) -> Option<(u32, bool)> {
    match payment_options(s) {
        Some((_, true)) => Some((2, true)),
        _ => life_instead(s, life_for).map(|n| (n, false)),
    }
}

/// The mana symbol `s` with which only mana pays for it, if it's a Phyrexian one.
pub(crate) fn paid_with_mana(s: ManaSymbol) -> ManaSymbol {
    match s {
        ManaSymbol::Phyrexian(c) => ManaSymbol::Colored(c),
        ManaSymbol::PhyrexianHybrid(a, b) => ManaSymbol::Hybrid(a, b),
        ManaSymbol::PhyrexianAny(a, b) => ManaSymbol::AnyType(a, b),
        _ => s,
    }
}

/// CR 601.2b, 602.2b: as a spell or activated ability is proposed — as its modes and the
/// value of X are announced, before its targets — its controller announces whether they
/// intend to pay 2 life or mana for each Phyrexian mana symbol of the cost that will be
/// paid (`cost`). The answers are recorded on `stack_obj` and used as the total cost is
/// paid (see [`choose_payment_ways_for`]).
pub fn announce_phyrexian(g: &mut Game, p: PlayerId, stack_obj: ObjectId, cost: &ManaCost) {
    let mut k = 0u16;
    for s in cost.symbols.clone() {
        let Some((options, true)) = payment_options(s) else {
            continue;
        };
        let labels = payment_labels(s, &options, Some(2));
        let pick = g.ask_option(
            p,
            Some(stack_obj),
            &format!("How will you pay {s}?"),
            labels,
        );
        let symbol = phyrexian_colors(s).unwrap_or_default();
        if let Some(si) = g.objects[stack_obj.0 as usize].stack.as_mut() {
            si.chosen_values
                .insert(PHYREXIAN_WAY_KEY + k, symbol * WAYS + pick as i64);
        }
        k += 1;
    }
}

/// The announced way to pay the k-th Phyrexian symbol of the cost of `stack_obj`.
pub(crate) fn announced_phyrexian(g: &Game, stack_obj: Option<ObjectId>, k: u16) -> Option<usize> {
    phyrexian_announcement(g, stack_obj, k).map(|(_, way)| way)
}

/// How many Phyrexian symbols of the cost of `stack_obj` were announced to be paid with 2
/// life.
pub(crate) fn announced_as_life(g: &Game, stack_obj: Option<ObjectId>) -> usize {
    (0u16..)
        .map_while(|k| phyrexian_announcement(g, stack_obj, k))
        // (The last option: after the symbol's one or two colors.)
        .filter(|(symbol, way)| *way == if symbol % 6 == 5 { 2 } else { 3 })
        .count()
}

/// The life its controller announced they'd pay for Phyrexian symbols of the cost of `announced`
/// ([`as_announced`]; [`crate::mana::SpendContext::life_announced`]).
pub(crate) fn life_announced(g: &Game, announced: ObjectId) -> u32 {
    2 * announced_as_life(g, Some(announced)) as u32
}

/// [`announced_phyrexian`], with which symbol it is ([`phyrexian_colors`]).
fn phyrexian_announcement(g: &Game, stack_obj: Option<ObjectId>, k: u16) -> Option<(i64, usize)> {
    let v = g
        .obj(stack_obj?)
        .stack
        .as_deref()?
        .chosen_values
        .get(&(PHYREXIAN_WAY_KEY + k))
        .copied()?;
    Some((v / WAYS, (v % WAYS) as usize))
}

/// The single-color Phyrexian symbol a hybrid one ({G/U/P}) stands for once one of its
/// colors is announced for it (CR 601.2b), as a number ([`phyrexian_colors`]) and the way
/// announced for that symbol; the others as they are.
fn with_announced_color(symbol: i64, way: usize) -> (i64, usize) {
    match (symbol % 6, way) {
        (5, _) => (symbol, way),
        (_, 1) => (symbol - symbol % 6 + 5, 1),
        (b, 2) => (b * 6 + 5, 1),
        _ => (symbol, way),
    }
}

/// The Phyrexian symbols of a spell's cost its controller announced they'd pay 2 life for,
/// held out of the cost while its reductions apply ([`hold_announced`]).
#[derive(Clone)]
pub(crate) struct HeldLife {
    symbols: Vec<ManaSymbol>,
    /// For each Phyrexian symbol of the cost, in order, whether it's held.
    order: Vec<bool>,
}

/// CR 601.2b, 601.2f: how each Phyrexian symbol is paid is announced before the total cost
/// is determined, so the reductions see what was announced for `stack_obj` (a spell, or an
/// ability, CR 602.2b):
///
/// * a symbol announced to be paid with 2 life is no longer part of the cost's mana, and a
///   reduction by mana of its color can't remove it (interpretation
///   `phyrexian-symbol-announced-as-life-isnt-reduced`): it's taken out of `cost`, and
///   [`HeldLife::put_back`] returns it;
/// * a hybrid Phyrexian symbol announced as one of its colors ({G/U/P} as {U}) becomes that
///   color's ({U/P}), which a reduction by the other color doesn't reduce (interpretation
///   `hybrid-half-for-a-reduction`). It stays so: [`choose_payment_ways_for`] finds its
///   announcement.
pub(crate) fn hold_announced(g: &Game, stack_obj: ObjectId, cost: &mut Cost) -> Option<HeldLife> {
    let mana = cost.mana.as_mut()?;
    let mut held = HeldLife {
        symbols: vec![],
        order: vec![],
    };
    let mut k = 0u16;
    mana.symbols.retain(|s| {
        let Some((options, true)) = payment_options(*s) else {
            return true;
        };
        let way = announced_phyrexian(g, Some(stack_obj), k);
        let life = way == Some(options.len() + 1);
        k += 1;
        held.order.push(life);
        if life {
            held.symbols.push(*s);
        } else if let (ManaSymbol::PhyrexianHybrid(a, b), Some(way @ (1 | 2))) = (*s, way) {
            *s = ManaSymbol::Phyrexian([a, b][way - 1]);
        }
        !life
    });
    (!held.symbols.is_empty()).then_some(held)
}

impl HeldLife {
    /// Returns the symbols to the reduced cost, among its other Phyrexian symbols where
    /// [`choose_payment_ways_for`] looks for them: as many of the first symbols announced
    /// to be paid with mana as the reductions removed are gone.
    pub(crate) fn put_back(self, cost: &mut Cost) {
        let mana = cost.mana.get_or_insert_with(ManaCost::default);
        let phyrexian = |s: &ManaSymbol| matches!(payment_options(*s), Some((_, true)));
        let left: Vec<ManaSymbol> = mana.symbols.iter().copied().filter(phyrexian).collect();
        mana.symbols.retain(|s| !phyrexian(s));
        let with_mana = self.order.iter().filter(|life| !**life).count();
        let mut gone = with_mana.saturating_sub(left.len());
        let (mut held, mut left) = (self.symbols.into_iter(), left.into_iter());
        for life in self.order {
            if life {
                mana.symbols.extend(held.next());
            } else if gone > 0 {
                gone -= 1;
            } else {
                mana.symbols.extend(left.next());
            }
        }
        mana.symbols.extend(left);
    }
}

/// The ways announced for the Phyrexian symbols of the cost of `announced` as it was proposed
/// (CR 601.2b), for those of them that `mana`, its total cost's, still has: by symbol
/// ([`phyrexian_colors`]), in order. A colored cost reduction may have removed some since
/// (`phyrexian-symbol-colored-reduction`): ones announced to be paid with mana
/// ([`hold_announced`]), so the first announcements of mana payments for the same symbol are
/// dropped and the rest apply to the remaining symbols in order. (A hybrid Phyrexian symbol
/// announced as one of its colors is that color's since.)
fn announced_ways(
    g: &Game,
    announced: Option<ObjectId>,
    mana: &ManaCost,
) -> BTreeMap<i64, VecDeque<usize>> {
    let mut ways: BTreeMap<i64, VecDeque<usize>> = BTreeMap::new();
    for (symbol, way) in (0u16..).map_while(|k| phyrexian_announcement(g, announced, k)) {
        let (symbol, way) = with_announced_color(symbol, way);
        ways.entry(symbol).or_default().push_back(way);
    }
    for (symbol, ways) in &mut ways {
        let same = |s: &&ManaSymbol| phyrexian_colors(**s) == Some(*symbol);
        let left = mana.symbols.iter().filter(same).count();
        // The option announcing 2 life, as the announcement numbered it (for the original
        // symbol, before a permission made it `PhyrexianAny`): after its one or two colors.
        let life_pick = if symbol % 6 == 5 { 2 } else { 3 };
        let mut extra = ways.len().saturating_sub(left);
        ways.retain(|w| {
            let gone = extra > 0 && *w != life_pick;
            extra -= usize::from(gone);
            !gone
        });
    }
    ways
}

/// `cost`, a total cost of the spell or ability `announced`, with its Phyrexian symbols as they
/// were announced to be paid (CR 601.2b), to judge what can still be chosen for it: those for
/// which life is paid as a payment of life, which leaves less for a target that asks for some
/// too, and those paid with mana as that mana. Those left to the automatic payment stay as they
/// are. (As it's paid: [`choose_payment_ways_for`].)
pub(crate) fn as_announced(g: &Game, announced: ObjectId, mut cost: Cost) -> Cost {
    let Some(mana) = cost.mana.as_mut() else {
        return cost;
    };
    let mut ways = announced_ways(g, Some(announced), mana);
    if ways.is_empty() {
        return cost;
    }
    let mut life = 0;
    let symbols = std::mem::take(&mut mana.symbols).into_iter();
    let as_paid = symbols.filter_map(|s| {
        let way = phyrexian_colors(s).and_then(|c| ways.get_mut(&c)?.pop_front());
        let Some((way, (options, _))) = way.filter(|i| *i > 0).zip(payment_options(s)) else {
            return Some(s);
        };
        match options.get(announced_way_as(s, way) - 1) {
            Some(_) if matches!(s, ManaSymbol::PhyrexianAny(..)) => Some(paid_with_mana(s)),
            Some(half) => Some(half_symbol(*half)),
            None => {
                life += 2;
                None
            }
        }
    });
    mana.symbols = as_paid.collect();
    if life > 0 {
        cost.parts.push(CostPart::PayLife(Value::c(life)));
    }
    cost
}

/// CR 118.13a–c: for each mana symbol of a cost that can be paid in more than one way
/// (hybrid and Phyrexian symbols), the player chooses how they'll pay for it before
/// paying. The cost is rewritten accordingly; paying 2 life for a Phyrexian symbol
/// becomes a life payment. The first option leaves the choice to the automatic payment.
pub fn choose_payment_ways(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    cost: &mut Cost,
) -> PaidWithLife {
    choose_payment_ways_for(g, p, source, None, cost)
}

/// What a player chose to pay with life for the mana symbols of a cost
/// ([`choose_payment_ways_for`]).
#[derive(Clone, Copy, Default)]
pub struct PaidWithLife {
    /// The life, one payment among the cost's parts now
    /// ([`crate::mana::SpendContext::life_announced`]).
    pub life: u32,
    /// How much of the cost's mana an effect lets be paid with life instead (K'rrik, Son of
    /// Yawgmoth: "It changes only how you may pay those costs."): that mana is still part of the
    /// total cost, unlike a Phyrexian symbol announced as 2 life.
    pub mana: u32,
}

/// [`choose_payment_ways`] for the cost of the spell or ability `announced` on the stack:
/// its Phyrexian symbols are paid the way announced as it was proposed
/// ([`announce_phyrexian`]).
pub fn choose_payment_ways_for(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    announced: Option<ObjectId>,
    cost: &mut Cost,
) -> PaidWithLife {
    let life_for = crate::payment_rules::life_for_mana(g, p);
    let Some(mana) = cost.mana.as_mut() else {
        return PaidWithLife::default();
    };
    let mut ways = announced_ways(g, announced, mana);
    // Life paid for Phyrexian symbols (CR 107.4f), and for other symbols an effect lets
    // the player pay with life.
    let mut life = 0;
    let mut other_life = 0;
    let mut mana_as_life = 0;
    let mut out: Vec<ManaSymbol> = Vec::new();
    let mut settled: Vec<ManaSymbol> = Vec::new();
    for s in mana.symbols.clone() {
        let instead = life_instead(s, &life_for);
        let options = payment_options(s).or_else(|| match (s, instead) {
            (ManaSymbol::Colored(c), Some(_)) => Some((vec![Half::Color(c)], false)),
            // One mana of any type, or the life (CR 609.4b).
            (ManaSymbol::AnyType(..), Some(_)) => Some((vec![Half::Generic(1)], false)),
            _ => None,
        });
        let Some((mut options, phyrexian)) = options else {
            out.push(s);
            continue;
        };
        let life_option = if phyrexian { Some(2) } else { instead };
        let labels = payment_labels(s, &options, life_option);
        let n = labels.len();
        let before = phyrexian_colors(s)
            .and_then(|c| ways.get_mut(&c)?.pop_front())
            .map(|i| announced_way_as(s, i))
            .filter(|i| *i < n);
        // A hybrid symbol whose controller already left it to the automatic payment, asked
        // before the total cost was determined (`hybrid_halves::announce`).
        let said = settled.iter().filter(|x| **x == s).count() as u32;
        let either =
            instead.is_none() && said < crate::hybrid_halves::left_either_way(g, announced, s);
        let pick = match before {
            Some(i) => i,
            None if either => {
                settled.push(s);
                0
            }
            None => g.ask_option(p, source, &format!("How will you pay {s}?"), labels),
        };
        // A Phyrexian symbol to be paid with mana is a cost of that mana, which an effect may
        // let the player pay with life in its turn (K'rrik's ruling: "If you choose to pay {B}
        // this way, K'rrik's ability allows you to pay life rather than pay that mana.").
        if phyrexian && (1..=options.len()).contains(&pick) {
            let half = half_symbol(options[pick - 1]);
            if let (Half::Color(_), Some(n)) = (options[pick - 1], life_instead(half, &life_for)) {
                let labels = payment_labels(half, &options[pick - 1..pick], Some(n));
                if g.ask_option(p, source, &format!("How will you pay {half}?"), labels) == 2 {
                    other_life += n;
                    mana_as_life += 1;
                    continue;
                }
            }
        }
        if pick == 0 {
            out.push(s);
        } else if pick <= options.len() {
            out.push(match s {
                // One mana of any type: still a symbol of its colors, not generic mana
                // (CR 609.4b), so delve, improvise and convoke pay it only as they would
                // pay the printed symbol.
                ManaSymbol::PhyrexianAny(a, b) | ManaSymbol::AnyType(a, b) => {
                    ManaSymbol::AnyType(a, b)
                }
                _ => half_symbol(options.swap_remove(pick - 1)),
            });
        } else if phyrexian {
            life += 2;
        } else {
            other_life += life_option.unwrap_or(0);
            // One mana of its color (the half chosen of a hybrid symbol).
            mana_as_life += 1;
        }
    }
    let mut m = ManaCost::default();
    m.symbols = out.into_iter().collect();
    // Keep generic mana as a single symbol.
    let generic = m.generic_amount();
    m.symbols.retain(|s| !matches!(s, ManaSymbol::Generic(_)));
    if generic > 0 {
        m.symbols.insert(0, ManaSymbol::Generic(generic));
    }
    *mana = m;
    if life + other_life > 0 {
        cost.parts
            .push(CostPart::PayLife(Value::c((life + other_life) as i32)));
    }
    if let (Some(s), true) = (source, life > 0) {
        crate::kw::compleated::record_phyrexian_life(g, s, (life / 2) as u32);
    }
    PaidWithLife {
        life: life + other_life,
        mana: mana_as_life,
    }
}

/// The way `i` announced for the Phyrexian symbol `s` stands for (CR 601.2b) as an option
/// of the question [`choose_payment_ways_for`] asks for `s`: for a hybrid Phyrexian symbol
/// that mana of any type may pay ([`ManaSymbol::PhyrexianAny`]), the life option moves down
/// one. (One announced as a color is that color's symbol by then, [`hold_announced`].)
fn announced_way_as(s: ManaSymbol, i: usize) -> usize {
    match (s, i) {
        (ManaSymbol::PhyrexianAny(_, Some(_)), 3) => 2,
        _ => i,
    }
}

/// Whether a mana cost contains symbols that can be paid in more than one way
/// (CR 118.13).
pub fn has_payment_choices(cost: &Cost) -> bool {
    cost.mana.as_ref().is_some_and(|m| {
        m.symbols.iter().any(|s| {
            halves(*s).is_some()
                || matches!(s, ManaSymbol::Phyrexian(_) | ManaSymbol::PhyrexianAny(..))
        })
    })
}

/// Whether a cost part includes an action involving cards with a stated quality in a
/// hidden zone (CR 118.8c, 400.2): discarding, revealing from hand, putting from hand on
/// the library or exiling from hand or library a card of a stated quality, beholding
/// ("Reveal a [quality] card from your hand or choose a [quality] permanent ...", CR
/// 701.4a), or a choice among costs one of which does.
fn involves_hidden_quality(part: &CostPart) -> bool {
    match part {
        CostPart::Discard { filter, .. }
        | CostPart::RevealFromHand { filter, .. }
        | CostPart::PutFromHandOnLibrary { filter, .. } => !matches!(filter, Filter::Any),
        CostPart::Exile {
            filter,
            zone: ZoneKind::Hand | ZoneKind::Library,
            ..
        } => !matches!(filter, Filter::Any),
        CostPart::Effect(e) => beholds_quality(e),
        CostPart::OneOf(options) => options.iter().any(cost_involves_hidden_quality),
        _ => false,
    }
}

/// Whether a cost paid by an effect beholds a [quality] (CR 701.4a), alone ("behold a
/// Kithkin") or followed by what's done with what was beheld ("behold a Goblin and exile
/// it", Champion of the Weird; "choose a creature you control or reveal a creature card
/// from your hand", Monstrous Emergence, remembered for the spell).
fn beholds_quality(e: &Effect) -> bool {
    match e {
        Effect::KeywordAction {
            action: KeywordAction::Behold,
            what,
            ..
        } => !matches!(crate::behold::quality(what), Filter::Any),
        Effect::Seq(v) => v.iter().any(beholds_quality),
        _ => false,
    }
}

fn cost_involves_hidden_quality(c: &Cost) -> bool {
    c.parts.iter().any(involves_hidden_quality)
}

/// CR 118.8c: casting a spell "if able" doesn't require casting it if it has a mandatory
/// additional cost that includes actions involving cards with a stated quality in a
/// hidden zone. A mandatory choice between additional costs ("reveal a Dinosaur card from
/// your hand or pay {1}", "behold a Kithkin or pay {2}") or within one ("behold a Goblin
/// and exile it": a Goblin card from the hand or a Goblin permanent) is such a cost when
/// one of its options includes such an action, whichever option the player could pay
/// (`cast-if-able-hidden-cost-choice`).
pub fn additional_cost_involves_hidden_quality(g: &Game, card: ObjectId) -> bool {
    g.obj(card).chars.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Static(s) => match &s.effect {
            StaticEffect::CostModifier(CostModifier {
                applies_to: CostTarget::ThisSpell,
                change,
                ..
            }) => match change {
                CostChange::AdditionalCost(c) => cost_involves_hidden_quality(c),
                CostChange::AdditionalCostChoice(options) => {
                    options.iter().any(|(_, c)| cost_involves_hidden_quality(c))
                }
                _ => false,
            },
            _ => false,
        },
        _ => false,
    })
}

/// Asks whether to cast a card "if able" when it isn't required (CR 118.8c).
pub fn may_decline_cast_if_able(g: &mut Game, p: PlayerId, card: ObjectId) -> bool {
    additional_cost_involves_hidden_quality(g, card)
        && !matches!(
            g.ask(
                p,
                Decision::YesNo {
                    source: Some(card),
                    prompt: "Cast this spell?".into(),
                },
            ),
            Answer::Bool(true) | Answer::Default
        )
}

/// The casting of a spell cast "if able" ends with this error when its caster declines to
/// activate mana abilities for it ([`agrees_to_activate_mana_abilities`]).
pub const DECLINED_MANA_ABILITIES: &str = "declined to activate mana abilities";

/// For a spell `p` is casting "if able" while an effect resolves (Wild Evocation): when
/// its total cost has a mana payment the mana in their pool doesn't cover but their mana
/// abilities could, whether they activate them (CR 601.2g). The ruling of Wild Evocation:
/// "if the player has the means to produce enough mana to pay the cost, then they have a
/// choice: The player may cast the card, produce mana, and pay the cost. Or the player may
/// choose to activate no mana abilities, thus making the card impossible to cast". Mana
/// already in the pool must be spent; a cost no mana ability could pay isn't asked about.
/// A player who declines has the casting reversed (CR 734.1) and casts the card again if
/// the mana in their pool alone pays for it (`SpecialState::pool_only`, `Effect::CastCard`):
/// one who announced a kicker cost only those mana abilities would pay casts it unkicked
/// (CR 734.2). By default the player activates them (`cast-if-able-mana-abilities-default`).
pub fn agrees_to_activate_mana_abilities(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    total: &Cost,
    spend: &crate::mana::SpendContext,
) -> bool {
    if g.special.casting_if_able != Some(p) || g.special.pool_only == Some(p) {
        return true;
    }
    let Some(m) = total.mana.as_ref().filter(|m| !m.is_zero()) else {
        return true;
    };
    if crate::mana_abilities::pool_pays(g, p, m, spend)
        || crate::mana_abilities::plan_payment_by(g, p, m, spend, Some(spell)).is_none()
    {
        return true;
    }
    !matches!(
        g.ask(
            p,
            Decision::YesNo {
                source: Some(spell),
                prompt: "Activate mana abilities to pay for this spell?".into(),
            },
        ),
        Answer::Bool(false)
    )
}

/// Whether `p` may spend mana of any type to cast `spell` (CR 118.14): an effect allowed
/// it for the card the spell was cast from.
pub fn may_spend_any_type(g: &Game, p: PlayerId, spell: ObjectId) -> bool {
    permitted(g, &g.special.any_type_mana, p, spell)
}

/// Whether `p` may spend mana as though it were mana of any color to cast `spell` (CR
/// 609.4b): an effect allowed it for the card the spell was cast from.
pub fn may_spend_as_any_color(g: &Game, p: PlayerId, spell: ObjectId) -> bool {
    permitted(g, &g.special.any_color_mana, p, spell)
}

fn permitted(
    g: &Game,
    list: &[(PlayerId, ObjectId, Duration, Option<ObjectId>, u32)],
    p: PlayerId,
    spell: ObjectId,
) -> bool {
    let card = g.obj(spell).prev;
    list.iter().any(|(q, o, d, src, turn)| {
        *q == p
            && (*o == spell || Some(*o) == card)
            && match d {
                Duration::EndOfTurn | Duration::ThisTurn => *turn == g.turn.number,
                other => !g.effect_expired(other, *src, p),
            }
    }) || spend_any_type_static(g, p, spell)
}

/// A static ability lets `p` spend mana of any type to cast `spell` ("You can spend mana
/// of any type to cast creature spells.", CR 609.4b).
fn spend_any_type_static(g: &Game, p: PlayerId, spell: ObjectId) -> bool {
    g.statics.cost_modifiers.iter().any(|(src, ctl, cm)| {
        let CostTarget::Spells(f) = &cm.applies_to else {
            return false;
        };
        let ctx = Ctx::new(Some(*src), *ctl);
        matches!(cm.change, CostChange::SpendAnyType)
            && g.player_rel_matches(cm.who, p, &ctx)
            && crate::spell_costs::spells_change_applies(g, spell, f, &cm.change, &ctx)
    })
}

/// CR 118.14: when mana of any type can be spent to cast a spell, mana may be spent as
/// though it were colorless mana or mana of any color: each colored, colorless or hybrid
/// symbol of its cost can be paid with one mana of any type. When mana may only be spent
/// as though it were mana of any color (CR 609.4b), colorless symbols still need
/// colorless mana.
pub fn spend_any_type(g: &Game, p: PlayerId, spell: ObjectId, cost: &mut Cost) {
    let any_type = may_spend_any_type(g, p, spell);
    if !any_type && !may_spend_as_any_color(g, p, spell) {
        return;
    }
    pay_with_any_mana(g, p, cost, any_type);
}

/// The mana `cost` asks `p` for when mana may be spent as though it were mana of any color
/// (and, if `any_type`, colorless too) to pay it: each such symbol can be paid with one
/// mana of any type (CR 609.4b, 118.14), a Phyrexian one still with 2 life instead
/// ([`ManaSymbol::PhyrexianAny`]), and one that `p` may pay with life rather than mana of
/// its color still with that life ([`ManaSymbol::AnyType`]). The permission "doesn't change
/// that cost" (CR 609.4b): no symbol becomes generic mana, so what pays only generic mana
/// (delve, improvise, CR 702.66a, 702.126a) still can't pay it. A player who may spend other
/// mana "only as though it were colorless mana" gets no more from the permission than paying
/// {C} with any mana ([`crate::kw::spend_rules::limits_other_mana`]).
pub fn pay_with_any_mana(g: &Game, p: PlayerId, cost: &mut Cost, any_type: bool) {
    let limited = crate::kw::spend_rules::limits_other_mana(g, p);
    let Some(m) = cost.mana.as_mut() else {
        return;
    };
    for s in m.symbols.iter_mut() {
        if let Some(any) = s.paid_with_any_mana_by() {
            if !limited {
                *s = any;
            }
        } else if any_type && matches!(s, ManaSymbol::Colorless) {
            *s = ManaSymbol::AnyTypeColorless;
        }
    }
}

/// CR 118.3, 701.21a: one permanent can't be sacrificed to pay two parts of a cost
/// ("Sacrifice a Swamp and a Forest" needs two lands even if one is both). Whether the
/// cost's sacrifice parts can be paid with different permanents (each part on its own is
/// checked elsewhere).
pub(crate) fn sacrifices_jointly_payable(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    // Parts with X in their filter are checked for each value of X elsewhere.
    let parts: Vec<&CostPart> = cost
        .parts
        .iter()
        .filter(|c| {
            matches!(c, CostPart::SacrificeSelf | CostPart::Sacrifice { .. })
                && !crate::x_cost_filters::part_has_x_filter(c)
        })
        .collect();
    let single = |c: &CostPart| match c {
        CostPart::Sacrifice { count, .. } => count.as_const().is_some_and(|n| n <= 1),
        _ => true,
    };
    if parts.len() < 2 && parts.iter().all(|c| single(c)) {
        return true;
    }
    // One slot per permanent to sacrifice, with its candidates.
    let mut slots: Vec<Vec<ObjectId>> = Vec::new();
    for part in parts {
        match part {
            CostPart::SacrificeSelf => slots.push(src.into_iter().collect()),
            CostPart::Sacrifice { filter, count } => {
                let n = g.eval_value(count, ctx).max(0) as usize;
                let cands: Vec<ObjectId> = g
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| g.obj(*o).controller == p && g.may_sacrifice_for_cost(*o, ctx))
                    .collect();
                slots.extend(std::iter::repeat_n(cands, n));
            }
            _ => {}
        }
    }
    if slots.len() < 2 {
        return true;
    }
    // Bipartite matching of slots to permanents (augmenting paths).
    fn augment(
        slot: usize,
        slots: &[Vec<ObjectId>],
        owner: &mut std::collections::HashMap<ObjectId, usize>,
        seen: &mut std::collections::HashSet<ObjectId>,
    ) -> bool {
        for &o in &slots[slot] {
            if !seen.insert(o) {
                continue;
            }
            let free = match owner.get(&o) {
                None => true,
                Some(&other) => augment(other, slots, owner, seen),
            };
            if free {
                owner.insert(o, slot);
                return true;
            }
        }
        false
    }
    let mut owner = std::collections::HashMap::new();
    (0..slots.len()).all(|i| augment(i, &slots, &mut owner, &mut std::collections::HashSet::new()))
}

/// The part of a cost that takes `n` permanents that are tapped as it's paid, "Untap a tapped
/// creature you control" (Halo Fountain) or "return a tapped creature you control to its owner's
/// hand" (web-slinging, CR 702.188a; Urban Retreat): which ones, tapped or not.
struct OfTapped {
    n: usize,
    /// Those that may pay for it, once they're tapped.
    any: Vec<ObjectId>,
}

impl OfTapped {
    /// (`untaps_src`: the cost has {Q}, so its source isn't untapped for another part.)
    fn new(
        g: &Game,
        p: PlayerId,
        part: &CostPart,
        src: Option<ObjectId>,
        untaps_src: bool,
        ctx: &Ctx,
    ) -> Option<Self> {
        let (any, count) = match part {
            CostPart::UntapTapped { filter, count } => {
                let mut any = g.objects_matching(filter, ctx);
                any.retain(|o| {
                    !(untaps_src && Some(*o) == src)
                        && crate::counter_rules::can_untap_for_cost(g, *o)
                });
                (any, count)
            }
            CostPart::ReturnToHand {
                filter: Filter::And(of),
                count,
            } if of.iter().any(|f| matches!(f, Filter::Tapped)) => {
                let rest = of.iter().filter(|f| !matches!(f, Filter::Tapped));
                let mut any = g.objects_matching(&Filter::And(rest.cloned().collect()), ctx);
                any.retain(|o| {
                    g.obj(*o).controller == p && !crate::zones::changing_zones_with_entering(g, *o)
                });
                (any, count)
            }
            _ => return None,
        };
        let n = g.eval_value(count, ctx).max(0) as usize;
        Some(OfTapped { n, any })
    }

    fn tapped(&self, g: &Game) -> Vec<ObjectId> {
        let any = self.any.iter().copied();
        any.filter(|o| g.obj(*o).tapped).collect()
    }

    /// How many tapped ones are missing.
    fn short(&self, g: &Game) -> usize {
        self.n.saturating_sub(self.tapped(g).len())
    }

    /// Whether there are enough once `also` are tapped too.
    fn enough_with(&self, g: &Game, also: &[ObjectId]) -> bool {
        let more = |o: &&ObjectId| also.contains(o) && !g.obj(**o).tapped;
        self.short(g) <= self.any.iter().filter(more).count()
    }

    /// Those `p` could tap for mana first: mana abilities are activated before the costs are paid
    /// (CR 601.2g-h, 602.2b), so a creature tapped for mana may then be untapped or returned
    /// (Halo Fountain's and Spider-Sense's rulings). With how many of them could be tapped
    /// together.
    fn tappable(&self, g: &Game, p: PlayerId, src: Option<ObjectId>) -> (Vec<ObjectId>, usize) {
        let untapped = self.any.iter().copied();
        let untapped = untapped.filter(|o| Some(*o) != src && !g.obj(*o).tapped);
        crate::mana_abilities::tappable_for_mana(g, p, untapped.collect())
    }
}

/// Whether `part` takes tapped permanents ([`OfTapped`]).
pub(crate) fn takes_tapped(part: &CostPart) -> bool {
    match part {
        CostPart::UntapTapped { .. } => true,
        CostPart::ReturnToHand {
            filter: Filter::And(of),
            ..
        } => of.iter().any(|f| matches!(f, Filter::Tapped)),
        _ => false,
    }
}

/// The permanents that may pay for the `part` of a cost with a mana payment that takes tapped
/// ones ([`OfTapped`]): the tapped ones and, if they're too few, those that could be tapped for
/// mana first. `None` for another part.
pub(crate) fn tapped_for_part(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    src: Option<ObjectId>,
    untaps_src: bool,
    ctx: &Ctx,
) -> Option<Vec<ObjectId>> {
    let of = OfTapped::new(g, p, part, src, untaps_src, ctx)?;
    let mut out = of.tapped(g);
    if of.short(g) > 0 {
        out.extend(of.tappable(g, p, src).0);
    }
    Some(out)
}

/// Whether the `part` of a cost with a mana payment, which takes tapped permanents
/// ([`OfTapped`]), could be paid once mana abilities have tapped some.
pub(crate) fn payable_once_tapped(
    g: &Game,
    p: PlayerId,
    part: &CostPart,
    src: Option<ObjectId>,
    untaps_src: bool,
    ctx: &Ctx,
) -> bool {
    OfTapped::new(g, p, part, src, untaps_src, ctx)
        .is_some_and(|of| of.short(g) == 0 || of.tappable(g, p, src).1 >= of.short(g))
}

/// How a cost with a mana payment can be paid with a permanent tapped for mana first, given how
/// things would be with it tapped ([`crate::mana_abilities::plan_tapping`]).
type TapFirst<'a> = &'a dyn Fn(&Game, &Game, ObjectId) -> Option<Tapping>;

/// Those of `cands` that can be tapped for mana first, each with `how`.
fn tapped_first<'a>(
    g: &'a Game,
    cands: &'a [ObjectId],
    how: TapFirst<'a>,
) -> impl Iterator<Item = (ObjectId, Tapping)> + 'a {
    cands.iter().filter_map(move |o| {
        let mut then = g.clone();
        then.obj_mut(*o).tapped = true;
        Some((*o, how(g, &then, *o)?))
    })
}

/// Whether a cost with a mana payment can be paid, given what a payment that keeps what its other
/// parts take taps, if one is `planned` ([`crate::mana_abilities::tapped_by`]): if a part takes
/// more tapped permanents than there are then ([`OfTapped`]), or those there are needed for the
/// mana (a tapped Blood Pet to sacrifice), with one tapped for mana first.
pub(crate) fn payable_tapping_first(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
    planned: Option<Vec<ObjectId>>,
    how: TapFirst,
) -> bool {
    let of = |part| OfTapped::new(g, p, part, src, cost.has_untap(), ctx);
    let mut parts = cost.parts.iter().filter_map(of).peekable();
    if parts.peek().is_none() {
        return planned.is_some();
    }
    parts.all(|of| match &planned {
        Some(taps) if of.enough_with(g, taps) => true,
        // (Without enough tapped ones, a payment had to keep no more than some that can be tapped:
        // there's none with one of those tapped first either.)
        None if of.short(g) > 0 => false,
        _ => {
            let cands = of.tappable(g, p, src).0;
            let first = tapped_first(g, &cands, how).next();
            first.is_some()
        }
    })
}

/// Before paying a cost with a mana payment and a part that takes tapped permanents
/// ([`OfTapped`]), taps others for mana (the mana stays in the pool for the payment, CR 601.2g)
/// until there are enough, or one if there are but the payment needs them for their mana.
pub(crate) fn tap_for_mana_first(
    g: &mut Game,
    p: PlayerId,
    cost: &Cost,
    src: Option<ObjectId>,
    ctx: &Ctx,
    how: TapFirst,
) {
    let untaps_src = cost.has_untap();
    for part in &cost.parts {
        let Some(of) = OfTapped::new(g, p, part, src, untaps_src, ctx) else {
            continue;
        };
        let short = of.short(g).max(1);
        let cands = of.tappable(g, p, src).0;
        let mut cands: Vec<ObjectId> = tapped_first(g, &cands, how).map(|(o, _)| o).collect();
        // Which permanents to tap for mana is the payer's choice (the mana they make, and
        // any other effect of their mana abilities, can differ).
        if cands.len() > short {
            cands = g.ask_objects(
                p,
                src,
                "Choose permanents to tap for mana for the cost",
                cands,
                short as u32,
                short as u32,
            );
        }
        for o in cands.into_iter().take(short) {
            let first = tapped_first(g, &[o], how).next();
            if let Some((_, tapping)) = first {
                tapping.activate(g, p);
            }
        }
    }
}
