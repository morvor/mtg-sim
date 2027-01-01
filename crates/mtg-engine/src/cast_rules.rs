//! Rules about casting spells and playing cards that rule-modifying effects change
//! ([`GameRule`]s of the casting / playing / paying family; see `game_rules.rs` for how
//! they're collected): the queries the engine makes of them where it determines a spell's
//! total cost (CR 601.2f), checks whether a spell may be cast or a land played (CR 601.3,
//! 305.1), and so on.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{ManaCost, ManaSymbol};
use crate::mana_abilities::price::{at_the_least, those_not_for_mana_first, Price};
use crate::object::{Characteristics, Zone};
use crate::types::{ObjectId, PlayerId};

/// The context an active rule's spell filter is checked in for `card`, a spell being cast
/// or a card considered for casting (it counts as on the stack, CR 601.2a).
fn spell_ctx(g: &Game, r: &crate::game_rules::ActiveRule, p: PlayerId, card: ObjectId) -> Ctx {
    let mut ctx = r.ctx();
    if g.obj(card).zone != Zone::Stack {
        ctx.casting_card = Some(card);
    }
    ctx.event = Some(crate::object::EventInfo {
        object: Some(card),
        spell: Some(card),
        player: Some(p),
        ..Default::default()
    });
    ctx
}

/// Whether `card`, cast by `p` with the characteristics `chars` (face down if
/// `face_down`), is a spell `f` (relative to the active rule `r`) describes.
fn spell_matches(
    g: &Game,
    r: &crate::game_rules::ActiveRule,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    face_down: bool,
    f: &Filter,
) -> bool {
    let ctx = spell_ctx(g, r, p, card);
    crate::casting::matches_with_chars_as(
        g,
        card,
        chars,
        face_down,
        &crate::casting::as_spell_filter(f),
        &ctx,
    )
}

/// The greatest minimum total mana an active [`GameRule::MinimumSpellCost`] sets for `card`
/// cast by `p` (0 if none).
pub(crate) fn minimum_spell_cost(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    face_down: bool,
) -> u32 {
    crate::game_rules::active(g)
        .filter_map(|r| match &r.rule {
            GameRule::MinimumSpellCost { what, mana }
                if spell_matches(g, r, p, card, chars, face_down, what) =>
            {
                Some(*mana)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0)
}

/// The total cost `cost` of a spell with its mana raised to `min`, with generic mana, for
/// each way of paying the symbols that count as more or less mana by how they're paid: a
/// Phyrexian symbol is one mana, or none when 2 life is paid for it (CR 107.4f), and a
/// {2/C} symbol two mana, or one when its colored half is chosen (CR 107.4e). Those ways are
/// announced before the total cost is determined (CR 118.13a, 601.2b), so a minimum total
/// cost counts only the mana announced (register
/// `minimum-total-cost-counts-symbols-before-the-ways-are-applied`). With each cost, how
/// many Phyrexian symbols it pays with life. Applied after every other increase and
/// reduction (CR 601.2f; Trinisphere's ruling: "Finally, apply Trinisphere's effect"); X
/// counts as its chosen value (the cost has it by now).
///
/// A cost that reaches the minimum however its symbols are paid is returned alone, its
/// symbols still open. Otherwise the ways come in the order the automatic payment prefers
/// them: the least life, then the least mana, then the most colored halves.
pub(crate) fn raised_to_minimum(cost: &Cost, min: u32) -> Vec<(Cost, u32)> {
    let mana = cost.mana.clone().unwrap_or_default();
    // What an open symbol becomes paid with mana, and paid the other way; `None` for the
    // symbols that are the same amount of mana whichever way they're paid.
    let ways = |s: ManaSymbol| match s {
        ManaSymbol::Phyrexian(c) => Some((ManaSymbol::Colored(c), None)),
        ManaSymbol::PhyrexianHybrid(a, b) => Some((ManaSymbol::Hybrid(a, b), None)),
        ManaSymbol::PhyrexianAny(a, b) => Some((ManaSymbol::AnyType(a, b), None)),
        ManaSymbol::TwoHybrid(c) => Some((ManaSymbol::Colored(c), Some(ManaSymbol::Generic(2)))),
        _ => None,
    };
    let least = mana.symbols.iter().fold(0u32, |n, s| {
        n.saturating_add(match ways(*s) {
            Some((_, None)) => 0,
            Some((_, Some(_))) => 1,
            None => s.mana_value(0),
        })
    });
    if least >= min {
        return vec![(cost.clone(), 0)];
    }
    let (open, fixed): (Vec<ManaSymbol>, Vec<ManaSymbol>) =
        mana.symbols.iter().partition(|s| ways(**s).is_some());
    // Symbols alike are interchangeable: only how many are paid each way matters.
    let mut kinds: Vec<(ManaSymbol, usize)> = Vec::new();
    for s in open {
        match kinds.iter_mut().find(|(k, _)| *k == s) {
            Some((_, n)) => *n += 1,
            None => kinds.push((s, 1)),
        }
    }
    // (the symbols, the Phyrexian ones paid with life, the {2/C} ones paid with {2})
    let mut out: Vec<(Vec<ManaSymbol>, u32, u32)> = vec![(fixed, 0, 0)];
    for (s, n) in kinds {
        let (first, other) = ways(s).expect("an open symbol");
        out = out
            .into_iter()
            .flat_map(|(symbols, life, twos)| {
                (0..=n).map(move |k| {
                    let mut symbols = symbols.clone();
                    symbols.extend(std::iter::repeat_n(first, n - k));
                    let k = k as u32;
                    match other {
                        Some(o) => {
                            symbols.extend(std::iter::repeat_n(o, k as usize));
                            (symbols, life, twos + k)
                        }
                        None => (symbols, life + k, twos),
                    }
                })
            })
            .collect();
    }
    let mut out: Vec<((u32, u32, u32), Cost)> = out
        .into_iter()
        .map(|(symbols, life, twos)| {
            // Generic mana as a single symbol, first.
            let mut generic = 0u32;
            let mut m = ManaCost::default();
            for s in symbols {
                match s {
                    ManaSymbol::Generic(n) => generic = generic.saturating_add(n),
                    s => m.symbols.push(s),
                }
            }
            let have = m.mana_value().saturating_add(generic);
            generic = generic.saturating_add(min.saturating_sub(have));
            if generic > 0 {
                m.symbols.insert(0, ManaSymbol::Generic(generic));
            }
            let total = m.mana_value();
            let mut c = cost.clone();
            c.mana = Some(m);
            if life > 0 {
                c.parts
                    .push(CostPart::PayLife(Value::Const(2 * life as i32)));
            }
            ((life, total, twos), c)
        })
        .collect();
    out.sort_by_key(|(k, _)| *k);
    out.into_iter().map(|((life, ..), c)| (c, life)).collect()
}

/// Applies the minimum total cost `min` to `cost`, the total cost of the spell `spell` that
/// `p` is casting, whose symbols are paid as announced ([`raised_to_minimum`]). When the
/// ways of some were left to the automatic payment and change how much mana the minimum
/// adds, they're settled now: the first way `payable` accepts (the first of all if none).
pub(crate) fn apply_minimum(
    g: &mut Game,
    spell: ObjectId,
    min: u32,
    cost: &mut Cost,
    payable: impl Fn(&Game, &Cost) -> bool,
) {
    let mut ways = raised_to_minimum(cost, min);
    let pick = match ways.len() {
        1 => 0,
        _ => ways.iter().position(|(c, _)| payable(g, c)).unwrap_or(0),
    };
    let (settled, life) = ways.swap_remove(pick);
    *cost = settled;
    crate::kw::compleated::record_phyrexian_life(g, spell, life);
}

/// The zone `card` is being cast from by `p` (on the stack while its proposal is checked:
/// where it was cast from), and whether that zone is `p`'s own.
fn cast_from(g: &Game, p: PlayerId, card: ObjectId) -> (Option<ZoneKind>, bool) {
    let o = g.obj(card);
    match o.zone {
        Zone::Stack => {
            let from = o.stack.as_deref().and_then(|si| si.cast.from);
            // A card in a graveyard, library or hand is in its owner's.
            (from, o.owner == p)
        }
        z => (
            z.kind(),
            match z {
                Zone::Hand(q) | Zone::Library(q) | Zone::Graveyard(q) => q == p,
                _ => o.owner == p,
            },
        ),
    }
}

/// Whether `card` may be cast by `p` only from a zone it isn't being cast from
/// ([`GameRule::CastOnlyFromOwn`]: "from your graveyard, but not from anywhere else").
fn not_from_own(g: &Game, p: PlayerId, card: ObjectId, zone: ZoneKind) -> bool {
    let (from, own) = cast_from(g, p, card);
    !(from == Some(zone) && own)
}

/// Rule-modifying effects that prohibit `p` from casting `card` with the characteristics
/// `chars` (CR 601.3): checked with the other prohibitions as the spell is proposed and
/// once the proposal is complete (`Game::cast_prohibited_by_effects`).
pub fn cast_prohibited(g: &Game, p: PlayerId, card: ObjectId, chars: &Characteristics) -> bool {
    // The card's own rules about where it may be cast from, wherever it is (CR 113.6).
    let own = chars.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Static(s) => matches!(&s.effect,
            StaticEffect::Rule(GameRule::CastOnlyFromOwn { what: Filter::Source, zone })
                if not_from_own(g, p, card, *zone)),
        _ => false,
    });
    if own {
        return true;
    }
    // A card that can't be played (on the stack while its proposal is checked: as the
    // card it was).
    if revealed_and_unplayable(g, card)
        || g.obj(card)
            .prev
            .is_some_and(|c| g.obj(card).zone == Zone::Stack && was_revealed_and_unplayable(g, c))
    {
        return true;
    }
    let face_down = g.obj(card).face_down;
    crate::game_rules::active(g).any(|r| match &r.rule {
        GameRule::CastOnlyFromOwn { what, zone } => {
            !matches!(what, Filter::Source)
                && spell_matches(g, r, p, card, chars, face_down, what)
                && not_from_own(g, p, card, *zone)
        }
        GameRule::CantCastSharingColorWithLastSpell(who) => {
            g.player_filter_matches(who, p, &r.ctx())
                && g.history
                    .last_spell_colors
                    .is_some_and(|c| c.0 & chars.colors.0 != 0)
        }
        GameRule::OnlyMoreSpellsThisTurn { n, after } => {
            r.player == p
                && g.history
                    .spells_cast
                    .iter()
                    .skip(*after as usize)
                    .filter(|(q, _)| *q == p)
                    .count() as u32
                    >= *n
        }
        _ => false,
    })
}

/// `cost` of `p` with each symbol of `mana_cost` mana of any type may pay under
/// [`GameRule::SpendAnyTypeForOneSpell`] (colored, hybrid and colorless symbols; generic
/// mana is paid with any type already) turned into one mana of any type that keeps the
/// symbol's colors and other ways of paying it, never into generic mana (the permission
/// "doesn't change that cost", CR 609.4b): a Phyrexian one, one mana of any type or 2 life
/// (CR 107.4f); a colored or hybrid one, [`ManaSymbol::AnyType`] (life `p` may pay rather
/// than mana of its color still pays it, K'rrik, Son of Yawgmoth; delve and improvise can't,
/// CR 702.66a, 702.126a); {C}, [`ManaSymbol::AnyTypeColorless`]. Only {C} for a player who
/// may spend other mana "only as though it were colorless mana"
/// ([`crate::kw::spend_rules::limits_other_mana`]). Returns whether anything changed.
fn any_type_for(g: &Game, p: PlayerId, mana_cost: &ManaCost, cost: &mut Cost) -> bool {
    let limited = crate::kw::spend_rules::limits_other_mana(g, p);
    let Some(m) = cost.mana.as_mut() else {
        return false;
    };
    // The symbol of the total cost each symbol of the mana cost is; none, if a cost reduction
    // took it. (`of`: by the total cost's symbols.)
    let total = m.symbols.clone();
    let mut of: Vec<Option<usize>> = vec![None; total.len()];
    let mut halved: Vec<usize> = Vec::new();
    for (i, s) in mana_cost.symbols.iter().enumerate() {
        match (0..total.len()).find(|j| of[*j].is_none() && total[*j] == *s) {
            Some(j) => of[j] = Some(i),
            None if crate::cost_rules::halves(*s).is_some() => halved.push(i),
            None => {}
        }
    }
    // A hybrid symbol whose half was announced before the reductions applied is a symbol of
    // that half (`hybrid_halves`); so is a hybrid Phyrexian one.
    let whole: Vec<bool> = of.iter().map(Option::is_some).collect();
    for i in halved {
        let mut seen = whole.clone();
        find_half(i, &mana_cost.symbols, &total, &mut of, &mut seen);
    }
    let mut changed = false;
    for (j, s) in total.iter().enumerate().filter(|(j, _)| of[*j].is_some()) {
        let to = match s.paid_with_any_mana_by() {
            Some(_) if limited => continue,
            Some(any) => any,
            // {C}: one mana of any type (not generic mana).
            None if *s == ManaSymbol::Colorless => ManaSymbol::AnyTypeColorless,
            None => continue,
        };
        m.symbols[j] = to;
        changed = true;
    }
    changed
}

/// Finds the hybrid symbol `i` of `mana_cost` one of the symbols of `total` not `seen` that's
/// one of its halves, moving others found before (in `of`) to their other half's if need be:
/// the halves announced as {W}{G} for {G/W}{G/U} are both found. The last ones first: the
/// halves follow the cost's other symbols (`hybrid_halves::reduced`), such as those of an
/// increase or an additional cost.
fn find_half(
    i: usize,
    mana_cost: &[ManaSymbol],
    total: &[ManaSymbol],
    of: &mut [Option<usize>],
    seen: &mut [bool],
) -> bool {
    let halves: Vec<ManaSymbol> = match mana_cost[i] {
        // (Announced as one of its colors: that color's, `cost_rules::hold_announced`.)
        ManaSymbol::PhyrexianHybrid(a, b) => [a, b].map(ManaSymbol::Phyrexian).into(),
        s => {
            let halves = crate::cost_rules::halves(s).into_iter().flatten();
            halves.map(crate::cost_rules::half_symbol).collect()
        }
    };
    for j in (0..total.len()).rev() {
        if seen[j] || !halves.contains(&total[j]) {
            continue;
        }
        seen[j] = true;
        if of[j].is_none_or(|k| find_half(k, mana_cost, total, of, seen)) {
            of[j] = Some(i);
            return true;
        }
    }
    false
}

/// The [`GameRule::SpendAnyTypeForOneSpell`] permissions `p` has, earliest first (their
/// player effects' ids).
fn one_spell_permissions(g: &Game, p: PlayerId) -> Vec<u32> {
    let mut v: Vec<u32> = crate::game_rules::active(g)
        .filter(|r| r.player == p && matches!(r.rule, GameRule::SpendAnyTypeForOneSpell))
        .filter_map(|r| r.effect)
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The total cost `cost` of `card` cast by `p` as though a permission to spend mana in
/// another way were used, for the check whether it could be cast (CR 609.4b): `mana_cost`
/// is the spell's mana cost when it's cast paying it (not an alternative cost).
pub fn spend_permission(g: &Game, p: PlayerId, mana_cost: Option<&ManaCost>, cost: &mut Cost) {
    if let Some(mc) = mana_cost {
        if !one_spell_permissions(g, p).is_empty() {
            any_type_for(g, p, mc, cost);
        }
    }
}

/// As [`spend_permission`], as `spell` is cast and its total cost is about to be paid
/// (CR 601.2g-h): the player may use a [`GameRule::SpendAnyTypeForOneSpell`] permission
/// for it (by default only when the spell can't be paid for without it), and it ends.
pub fn use_spend_permission(
    g: &mut Game,
    p: PlayerId,
    spell: ObjectId,
    mana_cost: Option<&ManaCost>,
    cost: &mut Cost,
) {
    let Some(mc) = mana_cost else {
        return;
    };
    let Some(first) = one_spell_permissions(g, p).first().copied() else {
        return;
    };
    let mut with = cost.clone();
    if !any_type_for(g, p, mc, &mut with) {
        return; // nothing for it to do
    }
    let src = g
        .player_effects
        .iter()
        .find(|e| e.id == first)
        .and_then(|e| e.source);
    let chars = g.obj(spell).chars.clone();
    let needed = !g.can_pay_cost_optimistic(p, cost, Some(spell), &chars);
    if !g.ask_yes_no(
        p,
        src,
        "For this spell, spend mana as though it were mana of any type to pay its mana cost (using up the permission)?",
        needed,
    ) {
        return;
    }
    crate::game_rules::end_effect(g, first);
    *cost = with;
    g.log(|_| format!("{p} uses a permission to spend mana as though any type"));
}

/// The [`GameRule::TapForManaOthers`] rule that lets `p` tap `src`, a permanent another
/// player controls, for mana.
fn tap_others_for_mana(g: &Game, p: PlayerId, src: ObjectId) -> Option<&GameRule> {
    let o = g.try_obj(src)?;
    if o.zone != Zone::Battlefield || o.controller == p {
        return None;
    }
    crate::game_rules::active(g)
        .find(|r| {
            r.player == p
                && matches!(&r.rule, GameRule::TapForManaOthers { what, .. }
                    if g.matches(src, what, &r.ctx()))
        })
        .map(|r| &r.rule)
}

/// Whether `p` may activate the mana ability `a` of `src`, a permanent another player
/// controls ([`GameRule::TapForManaOthers`]: "tap ... for mana" is a mana ability with
/// {T} in its cost).
pub fn may_activate_others_mana_ability(g: &Game, p: PlayerId, src: ObjectId, a: &Ability) -> bool {
    matches!(&a.kind, AbilityKind::Activated(act) if act.cost.has_tap())
        && tap_others_for_mana(g, p, src).is_some()
}

/// The spending restriction (CR 106.6) on mana `p` adds with a mana ability of `src`, a
/// permanent another player controls, that a [`GameRule::TapForManaOthers`] rule lets them
/// tap for mana. (No land has a mana ability any player may activate, so such mana is
/// always mana the rule let them make.)
pub fn added_mana_restriction(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
) -> Option<crate::mana::ManaRestriction> {
    match tap_others_for_mana(g, p, src)? {
        GameRule::TapForManaOthers { spend, .. } => spend.clone(),
        _ => None,
    }
}

/// The filter of the permanents that may be tapped rather than pay mana of the activation
/// cost of `a` ([`CostRule::TapRatherThanPayMana`]), if its text says so.
fn tap_rather_than_pay(a: &Ability) -> Option<Filter> {
    let AbilityKind::Activated(act) = &a.kind else {
        return None;
    };
    crate::payment_rules::ability_rules(act)
        .into_iter()
        .find_map(|r| match r {
            CostRule::TapRatherThanPayMana(f) => Some(f),
            _ => None,
        })
}

/// The untapped permanents matching `f` (relative to `src` and `p`) that `p` could tap
/// rather than pay mana of `cost`: not the source if the cost taps it ({T}).
fn tappable(g: &Game, p: PlayerId, src: ObjectId, f: &Filter, cost: &Cost) -> Vec<ObjectId> {
    let ctx = Ctx::new(Some(src), p);
    let taps_source = cost.has_tap();
    g.permanents_controlled_by(p)
        .into_iter()
        .filter(|o| !(taps_source && *o == src))
        .filter(|o| !g.obj(*o).tapped && g.matches(*o, f, &ctx))
        .collect()
}

/// The mana in `cost` (one for each mana symbol, generic mana by its amount).
fn mana_count(cost: &Cost) -> u32 {
    cost.mana.as_ref().map_or(0, |m| {
        m.symbols
            .iter()
            .map(|s| match s {
                ManaSymbol::Generic(n) => *n,
                _ => 1,
            })
            .sum()
    })
}

/// Takes `n` mana out of `cost`, the hardest to pay first: colored, hybrid and colorless
/// symbols, then generic mana, then symbols that could be paid with life.
fn take_mana(cost: &mut Cost, n: u32) {
    let Some(m) = cost.mana.as_mut() else {
        return;
    };
    let rank = |s: &ManaSymbol| match s {
        ManaSymbol::Generic(_) => 1,
        ManaSymbol::Phyrexian(_) | ManaSymbol::PhyrexianHybrid(..) => 2,
        _ => 0,
    };
    let mut left = n;
    let mut syms: Vec<ManaSymbol> = m.symbols.to_vec();
    syms.sort_by_key(rank);
    let mut out = Vec::new();
    for s in syms {
        match s {
            _ if left == 0 => out.push(s),
            ManaSymbol::Generic(k) => {
                let take = k.min(left);
                left -= take;
                if k > take {
                    out.push(ManaSymbol::Generic(k - take));
                }
            }
            _ => left -= 1,
        }
    }
    let mut kept = ManaCost::default();
    // Generic first, as costs are written.
    kept.symbols.extend(
        out.iter()
            .filter(|s| matches!(s, ManaSymbol::Generic(_)))
            .cloned(),
    );
    kept.symbols.extend(
        out.into_iter()
            .filter(|s| !matches!(s, ManaSymbol::Generic(_))),
    );
    *m = kept;
}

/// For an upper bound of what `p` could pay to activate the ability `a` of `src`: takes out of
/// `cost` the mana they could pay by tapping permanents instead
/// ([`CostRule::TapRatherThanPayMana`]), though those may also make the mana that pays the rest.
pub fn activation_payable_otherwise(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    cost: &mut Cost,
) {
    if let Some(f) = tap_rather_than_pay(a) {
        let n = tappable(g, p, src, &f, cost).len() as u32;
        take_mana(cost, n);
    }
}

/// Whether `p` could pay `cost`, a total cost of activating the ability `a` of `src`, if need be
/// by tapping permanents rather than pay mana of it ([`CostRule::TapRatherThanPayMana`]).
/// `payable`: whether what's left of it then could be paid.
pub(crate) fn payable_with_taps(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    cost: &Cost,
    payable: impl Fn(&Game, &Cost) -> bool,
) -> bool {
    match tap_rather_than_pay(a) {
        None => payable(g, cost),
        Some(f) => {
            let cands = tappable(g, p, src, &f, cost);
            let payable = |g: &Game, c: &Cost| payable(g, c).then(Price::default);
            default_taps(g, p, cost, &cands, payable).is_some()
        }
    }
}

/// The default choice of the permanents among `cands` to tap rather than pay mana of `cost`
/// (`default-cost-helpers`, as for improvise): none if permanents tapped for mana pay the cost; else
/// permanents (preferring ones that couldn't be tapped or sacrificed for their own mana now), as
/// many as have the rest paid at the lowest `price` ([`at_the_least`]) with them tapped (CR
/// 601.2g–h), or as many of them as leave one that can be paid. `None` if there's none.
fn default_taps(
    g: &Game,
    p: PlayerId,
    cost: &Cost,
    cands: &[ObjectId],
    price: impl Fn(&Game, &Cost) -> Option<Price>,
) -> Option<Vec<ObjectId>> {
    let without = |n: usize| {
        let mut c = cost.clone();
        take_mana(&mut c, n as u32);
        c
    };
    // Not even if they could be tapped for mana too: none.
    if price(g, &without(cands.len())).is_none() {
        return None;
    }
    let price = |g: &Game, set: &[ObjectId]| {
        let mut then = g.clone();
        for o in set {
            then.objects[o.0 as usize].tapped = true;
        }
        then.paid_otherwise.extend_from_slice(set);
        Some(price(&then, &without(set.len()))?.with_tapped(g, set))
    };
    let mut order = cands.to_vec();
    those_not_for_mana_first(g, p, &mut order);
    let max = (mana_count(cost) as usize).min(order.len());
    let first = |g: &Game, n: usize| Some((order[..n].to_vec(), price(g, &order[..n])?));
    at_the_least(g, p, max + 1, first).or_else(|| {
        let sets: Vec<Vec<ObjectId>> = crate::kw::convoke::sets(g, &order, max).collect();
        let each = |g: &Game, i: usize| Some((sets[i].clone(), price(g, &sets[i])?));
        at_the_least(g, p, sets.len(), each)
    })
}

/// As `p` pays the total cost of activating `a` of `src` (CR 602.2b, 601.2h): they may tap
/// permanents rather than pay mana of it ([`CostRule::TapRatherThanPayMana`]), at most one
/// for each mana in the total cost (CR 602.1e); what they pay that way is taken out of
/// `cost`. `spendable`: the price of the mana left of it, paid with mana that may be spent on it, if
/// that can be; by default they tap permanents that leave such mana, if there are any.
pub(crate) fn pay_activation_otherwise(
    g: &mut Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    cost: &mut Cost,
    spendable: impl Fn(&Game, &Cost) -> Option<Price>,
) {
    let Some(f) = tap_rather_than_pay(a) else {
        return;
    };
    let mana = mana_count(cost);
    let cands = tappable(g, p, src, &f, cost);
    if mana == 0 || cands.is_empty() {
        return;
    }
    let entities: Vec<crate::types::Entity> = cands
        .iter()
        .map(|c| crate::types::Entity::Object(*c))
        .collect();
    let max = mana.min(cands.len() as u32);
    let chosen: Vec<ObjectId> = match g.ask(
        p,
        crate::decision::Decision::ChooseEntities {
            source: Some(src),
            prompt: "Tap permanents rather than pay mana".into(),
            candidates: entities.clone(),
            min: 0,
            max,
        },
    ) {
        crate::decision::Answer::Entities(v)
            if v.len() as u32 <= max
                && v.iter().all(|e| entities.contains(e))
                && v.iter().collect::<std::collections::BTreeSet<_>>().len() == v.len() =>
        {
            v.iter().filter_map(|e| e.object()).collect()
        }
        _ => {
            let chars = g.obj(src).chars.clone();
            let mut ctx = Ctx::new(Some(src), p);
            ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Ability);
            let payable =
                |g: &Game, c: &Cost| g.can_pay_cost_optimistic_in(p, c, Some(src), &chars, &ctx);
            let roughly = |g: &Game, c: &Cost| payable(g, c).then(Price::default);
            let strictly = |g: &Game, c: &Cost| spendable(g, c).filter(|_| payable(g, c));
            default_taps(g, p, cost, &cands, strictly)
                .or_else(|| default_taps(g, p, cost, &cands, roughly))
                .unwrap_or_else(|| cands[..max as usize].to_vec())
        }
    };
    let tapped = chosen.into_iter().filter(|c| g.tap(*c)).count() as u32;
    take_mana(cost, tapped);
}

/// `searcher` begins searching their own library: of the cards they see (`seen`, the top
/// cards only if an effect limits the search to those, CR 701.23f), they may cast those that
/// may be cast while they search it ([`GameRule::CastWhileSearching`]), before any card is
/// found (Panglacial Wurm's rulings), during the resolution of the searching spell or
/// ability (CR 608.2g).
pub fn searching_library(g: &mut Game, searcher: PlayerId, seen: &[ObjectId]) {
    let castable: Vec<ObjectId> = seen
        .iter()
        .copied()
        .filter(|c| {
            g.obj(*c).chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Static(s)
                    if matches!(&s.effect, StaticEffect::Rule(GameRule::CastWhileSearching(Filter::Source))))
            })
        })
        .collect();
    for c in castable {
        if !g.is_live(c) || g.obj(c).zone != Zone::Library(searcher) {
            continue;
        }
        let name = g.obj(c).chars.name.clone();
        // The structure log: the rule is used as the search begins.
        for a in g.obj(c).chars.abilities.clone().iter() {
            if matches!(&a.kind, AbilityKind::Static(s)
                if matches!(&s.effect, StaticEffect::Rule(GameRule::CastWhileSearching(_))))
            {
                crate::structure::record(a, &name, "static");
            }
        }
        if !g.ask_yes_no(
            searcher,
            Some(c),
            &format!("Cast {name} from your library?"),
            false,
        ) {
            continue;
        }
        let _ = crate::casting::cast_during_resolution_as(
            g,
            searcher,
            c,
            crate::object::CastMethod::Normal,
            None,
        );
    }
}

/// Whether `card` is still the top card of its owner's library (a permission with the
/// term "for as long as that card remains on top of your library", `PlayTerms::while_on_top`).
pub fn still_on_top(g: &Game, card: ObjectId) -> bool {
    g.is_live(card)
        && matches!(g.obj(card).zone, Zone::Library(p) if g.player(p).library.last() == Some(&card))
}

/// `p`'s library was shuffled: the permissions to play one of its cards "for as long as
/// that card remains on top of your library" end, even if the card is on top again
/// (Temporal Aperture's ruling: "If your library is shuffled or that card otherwise leaves
/// the top of your library, the effect ends"; CR 611.2b: it doesn't begin again).
pub fn library_shuffled(g: &mut Game, p: PlayerId) {
    let ended: Vec<bool> = g
        .play_grants
        .iter()
        .map(|gr| {
            gr.terms.while_on_top
                && g.try_obj(gr.object)
                    .is_some_and(|o| o.zone == Zone::Library(p))
        })
        .collect();
    if !ended.contains(&true) {
        return;
    }
    let mut i = 0;
    g.play_grants.retain(|_| {
        i += 1;
        !ended[i - 1]
    });
    g.dirty = true;
}

/// Whether `card` is a card in a hand that a [`GameRule::RevealedAndUnplayable`] rule
/// keeps revealed and unplayable ("Until that player's next turn, that player plays with
/// that card revealed in their hand and can't play it").
pub fn revealed_and_unplayable(g: &Game, card: ObjectId) -> bool {
    let Some(Zone::Hand(p)) = g.try_obj(card).filter(|_| g.is_live(card)).map(|o| o.zone) else {
        return false;
    };
    crate::game_rules::active(g).any(|r| {
        matches!(&r.rule, GameRule::RevealedAndUnplayable { what, turns }
            if r.player == p
                && g.player(p).turns_taken == *turns
                && g.matches(card, what, &r.ctx()))
    })
}

/// [`revealed_and_unplayable`] for `card` as it last existed (it has just left the hand to
/// be cast).
fn was_revealed_and_unplayable(g: &Game, card: ObjectId) -> bool {
    let Some(Zone::Hand(p)) = g.try_obj(card).map(|o| o.zone) else {
        return false;
    };
    crate::game_rules::active(g).any(|r| {
        matches!(&r.rule, GameRule::RevealedAndUnplayable { what: Filter::Objects(v), turns }
            if r.player == p && g.player(p).turns_taken == *turns && v.contains(&card))
    })
}

/// Cards `searcher` found in a search that included `owner`'s library (in any of the zones
/// searched), before the searching effect puts them anywhere: if a
/// [`GameRule::SearchFoundExiled`] rule applies, they're exiled instead and the rule's
/// controller may play them (returns true: the effect doesn't move them).
pub fn search_found(g: &mut Game, searcher: PlayerId, owner: PlayerId, found: &[ObjectId]) -> bool {
    if searcher != owner {
        return false;
    }
    // The rules that would apply, the most recently entered source first.
    let mut rules: Vec<(ObjectId, PlayerId)> = crate::game_rules::active(g)
        .filter(|r| {
            matches!(&r.rule, GameRule::SearchFoundExiled { searchers }
                if g.player_filter_matches(searchers, searcher, &r.ctx()))
        })
        .map(|r| (r.source, r.player))
        .collect();
    if rules.is_empty() {
        return false;
    }
    rules.sort_by_key(|(s, _)| std::cmp::Reverse(g.obj(*s).statics_timestamp()));
    // One per controller (the latest): which player gets the permissions.
    let mut options: Vec<(ObjectId, PlayerId)> = Vec::new();
    for r in &rules {
        if !options.iter().any(|(_, c)| *c == r.1) {
            options.push(*r);
        }
    }
    // Each found card's owner chooses which of the replacement effects applies to it (CR
    // 616.1); the owner is the searcher, controlled during the search by the latest
    // source's controller, who makes that choice (Opposition Agent's ruling, CR 724.5).
    // Default: the latest one's (the first listed).
    let chooser = options[0].1;
    for &card in found {
        let i = if options.len() > 1 {
            let names = options
                .iter()
                .map(|(s, c)| format!("P{}'s {}", c.idx(), g.obj(*s).chars.name))
                .collect();
            g.ask_option(
                chooser,
                Some(options[0].0),
                "Which effect applies to the found card?",
                names,
            )
        } else {
            0
        };
        let (src, you) = options[i.min(options.len() - 1)];
        let Some(n) = g.move_object_ev(crate::replacement::MoveEv {
            obj: card,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: crate::events::MoveCause::Effect,
            by: Some(searcher),
            etb: crate::replacement::EtbInfo::default(),
            source: Some(src),
        }) else {
            continue;
        };
        if g.obj(n).zone != Zone::Exile {
            continue;
        }
        // "For as long as they remain exiled": each permission ends when its card leaves
        // exile, as it becomes a new object.
        crate::casting::grant_play_permission(
            g,
            you,
            vec![n],
            Duration::Permanent,
            false,
            Some(src),
        );
        let turn = g.turn.number;
        g.special
            .any_color_mana
            .push((you, n, Duration::Permanent, Some(src), turn));
    }
    true
}

/// Whether `card` is the top card of a library whose owner plays with it revealed while a
/// permission to play it lasts "for as long as that card remains on top of your library"
/// (`PlayTerms::while_on_top`: "play with the top card of your library revealed").
pub fn revealed_while_on_top(g: &Game, card: ObjectId) -> bool {
    still_on_top(g, card)
        && g.play_grants
            .iter()
            .any(|gr| gr.object == card && gr.terms.while_on_top)
}
