//! Mana abilities (CR 605) and automatic mana payment.
//!
//! When a cost requires mana that isn't already in the pool, the engine plans which
//! mana abilities to activate (CR 601.2g) using a small backtracking search over the
//! player's available mana sources, then activates them and pays from the pool.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::*;
use crate::object::Zone;
use crate::types::*;

/// A mana ability the player could activate to help pay a cost, or one use of a special
/// action that adds mana and may be taken any time the player could activate a mana
/// ability (`offer`, CR 605.3a, 116.2c).
#[derive(Clone, Debug)]
pub struct ManaSource {
    pub obj: ObjectId,
    pub ability: Ability,
    /// Each unit this source produces: the set of types that unit could be.
    pub units: Vec<Vec<ManaType>>,
    /// How many of the first `units` are mana of one type, chosen as the ability resolves
    /// ("Add three mana of any one color.", [`one_type_units`]): the planner pays with
    /// them as mana of that one type.
    pub one_type: usize,
    /// Lower is preferred (tapping lands before sacrificing Treasures, etc.).
    pub cost_rank: u8,
    /// For an ability that costs sacrificing other permanents ("{T}, Sacrifice a Food:
    /// Add one mana of any color"): the permanents it could sacrifice, and how many.
    pub sac_pool: Vec<ObjectId>,
    pub sac_count: usize,
    /// For an ability whose cost taps other untapped permanents ("Tap three untapped
    /// Elves you control: Add {G}{G}{G}."): the permanents it could tap, and how many.
    pub tap_pool: Vec<ObjectId>,
    pub tap_count: usize,
    /// One activation of an ability whose mana depends on the object its cost takes
    /// ("Sacrifice a land: Add one mana of any type the sacrificed land could produce."):
    /// listed once per object it could take, `sac_pool` holding that object alone, and
    /// planned to take exactly that one.
    pub exact: bool,
    /// The special action (`special_actions::SpecialOffer::id`) this is one use of.
    pub offer: Option<u32>,
    /// The life a use of the special action, or an activation of the mana ability (its
    /// total cost: "{T}, Pay 1 life", "Mana abilities of ~ cost an additional 1 life"),
    /// costs (CR 119.4, 118.3): the sources planned for one payment can't cost more life
    /// than the player has, Phyrexian mana paid with life included.
    pub life: u32,
    /// The damage the mana ability deals to its controller as it adds the mana ("{T}: Add
    /// {U} or {B}. This land deals 1 damage to you."): not a cost, but it lowers the life
    /// left to pay Phyrexian mana with (CR 601.2g–h: mana abilities are activated before
    /// costs are paid; CR 119.4).
    pub damage: u32,
    /// The mana cost of a mana ability that costs mana (a filter: "{1}, {T}: Add {B}{G}"),
    /// paid with other mana before it's activated (CR 605.3a, 601.2g). Such abilities are
    /// planned only when a cost can't be paid without one (see [`plan_payment`]).
    pub mana: Option<ManaCost>,
    /// In a plan, for a mana ability that costs mana: the units of the mana pool (indices
    /// into the pool as the payment began) planned for its own cost. The rest of the
    /// pool's mana is kept for the cost being paid while it's activated (see `pay_mana`).
    pub cost_pool: Vec<usize>,
    /// Which activation of its mana ability this source is: 0 for the first, `n` for the
    /// `n + 1`th. A mana ability whose cost neither taps nor sacrifices its permanent nor
    /// includes mana can be activated again while its cost can be paid (CR 605.3a, 118.3,
    /// 601.2g), so it's listed once per activation a payment could make (see
    /// [`repeat_bound`]); the planner uses them in order.
    pub repeat: u32,
    /// In a plan: this ability sacrifices its permanent, whose card is then exiled for
    /// delve rather than pay a generic mana of the cost, or for another part of the cost
    /// ([`SpendContext::fed`]).
    pub delved: bool,
}

const ALL_COLORS: [ManaType; 5] = [
    ManaType::W,
    ManaType::U,
    ManaType::B,
    ManaType::R,
    ManaType::G,
];

/// The damage a mana ability's effect deals to `p`, its controller ("This land deals 1
/// damage to you.").
fn self_damage(g: &Game, p: PlayerId, e: &Effect, ctx: &Ctx) -> u32 {
    match e {
        Effect::Seq(v) => v.iter().map(|x| self_damage(g, p, x, ctx)).sum(),
        Effect::DealDamage { amount, to, .. } if matches!(to, Sel::Players(PlayerRef::You)) => {
            g.eval_value(amount, ctx).max(0) as u32
        }
        _ => 0,
    }
}

/// Mana types an AddMana effect could produce, per unit.
pub(crate) fn production_units(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Vec<Vec<ManaType>>> {
    let units = production_units_raw(g, e, ctx)?;
    // Colored mana added as another type (False Dawn).
    Some(match colored_added_becomes(g, ctx.controller) {
        Some(to) => units
            .into_iter()
            .map(|u| {
                let mut v: Vec<ManaType> = u
                    .into_iter()
                    .map(|t| if t.color().is_some() { to } else { t })
                    .collect();
                v.dedup();
                v
            })
            .collect(),
        None => units,
    })
}

/// How many of the units of mana a mana ability's effect makes ([`production_units`]) are
/// all of one type the player chooses as it resolves: "Add three mana of any one color."
/// (Gilded Lotus), "Add X mana of any one color, where X is ..." (Food Chain), "Add X mana
/// of any one type that land could produce", "Add {B}{B} or {G}{G}." (Cadaverous Bloom).
/// Two or more, the first units it makes, or 0 (each unit is then planned on its own).
pub(crate) fn one_type_units(g: &Game, e: &Effect, ctx: &Ctx) -> usize {
    let at_least_two = |k: usize| if k >= 2 { k } else { 0 };
    match e {
        Effect::AddMana {
            mana: ManaProduction::AnyOneColor(n) | ManaProduction::CouldProduceAmount(_, n),
            ..
        } => at_least_two(g.eval_value(n, ctx).max(0) as usize),
        // Each option adds as much mana of one type ("{B}{B} or {G}{G}"): the merged units
        // (`production_units`) are of the one type chosen. Not "{W}{W}, {W}{U}, or {U}{U}".
        Effect::ChooseOne { options, .. } => {
            let sizes: Option<Vec<usize>> = options
                .iter()
                .map(|(_, o)| {
                    let u = production_units(g, o, ctx)?;
                    let first = u.first().filter(|t| t.len() == 1)?;
                    u.iter().all(|t| t == first).then_some(u.len())
                })
                .collect();
            match sizes.as_deref() {
                Some([k, rest @ ..]) if rest.iter().all(|r| r == k) => at_least_two(*k),
                _ => 0,
            }
        }
        // The first instruction that adds mana makes the first units.
        Effect::Seq(v) => v
            .iter()
            .find(|x| production_units(g, x, ctx).is_some())
            .map_or(0, |x| one_type_units(g, x, ctx)),
        Effect::If {
            cond,
            then,
            otherwise,
        } => one_type_units(g, if_branch(g, cond, then, otherwise, ctx), ctx),
        Effect::AddManaWithSpentTrigger { add, .. } => one_type_units(g, add, ctx),
        Effect::PersistentMana(inner) | Effect::CombatMana(inner) => one_type_units(g, inner, ctx),
        _ => 0,
    }
}

/// The branch of a mana ability's "If ..., add ... instead" that its condition picks now.
fn if_branch<'e>(
    g: &Game,
    cond: &Condition,
    then: &'e Effect,
    otherwise: &'e Effect,
    ctx: &Ctx,
) -> &'e Effect {
    if g.eval_cond(cond, ctx) {
        then
    } else {
        otherwise
    }
}

/// The mana types of the colors of the first selected object (as it is, or as it last
/// existed): "any combination of its colors".
pub(crate) fn colors_of_sel(g: &Game, sel: &Sel, ctx: &Ctx) -> Vec<ManaType> {
    g.eval_sel_objects(sel, ctx)
        .first()
        .and_then(|o| g.try_obj(*o))
        .map(|o| o.chars.colors.iter().map(ManaType::from_color).collect())
        .unwrap_or_default()
}

fn production_units_raw(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Vec<Vec<ManaType>>> {
    match e {
        Effect::AddMana { mana, .. } => Some(match mana {
            ManaProduction::Fixed(v) => v.iter().map(|t| vec![*t]).collect(),
            ManaProduction::Amount(t, n) => vec![vec![*t]; g.eval_value(n, ctx).max(0) as usize],
            ManaProduction::AnyOneColor(n) | ManaProduction::AnyCombination(n) => {
                vec![ALL_COLORS.to_vec(); g.eval_value(n, ctx).max(0) as usize]
            }
            ManaProduction::OneOf(opts) => vec![opts.clone()],
            ManaProduction::DistinctColors(colors, each) => {
                vec![ALL_COLORS.to_vec(); (*colors * *each) as usize]
            }
            ManaProduction::CombinationOf(opts, n) => {
                vec![opts.clone(); g.eval_value(n, ctx).max(0) as usize]
            }
            ManaProduction::CombinationOfColorsOf(sel, n) => {
                let opts = colors_of_sel(g, sel, ctx);
                if opts.is_empty() {
                    vec![]
                } else {
                    vec![opts; g.eval_value(n, ctx).max(0) as usize]
                }
            }
            ManaProduction::ChosenColor(n) => {
                // CR 607.2d: the color chosen by the linked ability; CR 607.5a: no mana if
                // no color was chosen.
                match g
                    .source_choices(ctx)
                    .and_then(|c| c.color)
                    .map(ManaType::from_color)
                {
                    Some(c) => vec![vec![c]; g.eval_value(n, ctx).max(0) as usize],
                    None => vec![],
                }
            }
            ManaProduction::OneOfOrChosenColor(opts) => {
                let mut u = opts.clone();
                if let Some(c) = g
                    .source_choices(ctx)
                    .and_then(|c| c.color)
                    .map(ManaType::from_color)
                {
                    if !u.contains(&c) {
                        u.push(c);
                    }
                }
                vec![u]
            }
            ManaProduction::CouldProduce(f) => {
                let t = types_could_produce(g, f, ctx);
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t]
                }
            }
            ManaProduction::CouldProduceAmount(f, n) => {
                let t = types_could_produce(g, f, ctx);
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t; g.eval_value(n, ctx).max(0) as usize]
                }
            }
            ManaProduction::Noted { amount } => crate::noted_mana::produced(g, *amount, ctx)
                .into_iter()
                .map(|t| vec![t])
                .collect(),
            ManaProduction::CouldProduceColor(f) => {
                let t: Vec<ManaType> = types_could_produce(g, f, ctx)
                    .into_iter()
                    .filter(|t| *t != ManaType::C)
                    .collect();
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t]
                }
            }
            ManaProduction::ColoredSymbolsOf(sel) => {
                let mut units = Vec::new();
                if let Some(o) = g.eval_sel_objects(sel, ctx).first() {
                    if let Some(mc) = &g.obj(*o).chars.mana_cost {
                        for s in &mc.symbols {
                            let u: Vec<ManaType> =
                                s.colors().iter().map(ManaType::from_color).collect();
                            if !u.is_empty() {
                                units.push(u);
                            }
                        }
                    }
                }
                units
            }
            ManaProduction::ManaCostOf(sel) => {
                let mut units = Vec::new();
                if let Some(o) = g.eval_sel_objects(sel, ctx).first() {
                    if let Some(mc) = &g.obj(*o).chars.mana_cost {
                        for s in &mc.symbols {
                            units.extend(symbol_units(*s));
                        }
                    }
                }
                units
            }
            ManaProduction::DoubleUnspent => {
                let pool = &g.player(ctx.controller).mana_pool;
                ManaType::ALL
                    .iter()
                    .flat_map(|t| std::iter::repeat_n(vec![*t], pool.count(*t)))
                    .collect()
            }
            ManaProduction::AnyColorAmong(f) => {
                let mut cs = ColorSet::NONE;
                for o in g.objects_matching(f, ctx) {
                    cs = cs.union(g.obj(o).chars.colors);
                }
                let t: Vec<ManaType> = cs.iter().map(ManaType::from_color).collect();
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t]
                }
            }
            ManaProduction::EachColorAmong(f) => {
                let mut cs = ColorSet::NONE;
                for o in g.objects_matching(f, ctx) {
                    cs = cs.union(g.obj(o).chars.colors);
                }
                cs.iter().map(|c| vec![ManaType::from_color(c)]).collect()
            }
            // The most mana it could make: the color with the greatest devotion (the
            // amount depends on the color chosen as it resolves).
            ManaProduction::DevotionToChosenColor => {
                let (best, n) = ALL_COLORS
                    .iter()
                    .map(|t| {
                        let c = t.color().expect("a color");
                        (*t, g.eval_value(&Value::Devotion(ColorSet::single(c)), ctx))
                    })
                    .max_by_key(|(_, n)| *n)
                    .expect("five colors");
                vec![vec![best]; n.max(0) as usize]
            }
            ManaProduction::DraftChosenColors => {
                let t: Vec<ManaType> = crate::draft::chosen_colors(g, ctx)
                    .into_iter()
                    .map(ManaType::from_color)
                    .collect();
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t]
                }
            }
            ManaProduction::CommanderIdentity => {
                let t = commander_identity_types(g, ctx.controller);
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t]
                }
            }
            // CR 106.12a: the types of mana the triggering mana ability produced.
            ManaProduction::AnyTypeProduced | ManaProduction::TypeProduced => {
                let t = crate::resolve::produced_types(ctx);
                if t.is_empty() {
                    vec![]
                } else {
                    vec![t]
                }
            }
        }),
        Effect::Seq(v) => {
            let mut out: Vec<Vec<ManaType>> = Vec::new();
            let mut any = false;
            for x in v {
                if let Some(u) = production_units(g, x, ctx) {
                    any = true;
                    out.extend(u);
                }
            }
            any.then_some(out)
        }
        // "add one mana of any type that land produced for each ...": the units, that
        // many times.
        Effect::Repeat { times, effect } => {
            let u = production_units(g, effect, ctx)?;
            let n = g.eval_value(times, ctx).max(0) as usize;
            Some(std::iter::repeat_n(u, n).flatten().collect())
        }
        Effect::ChooseOne { options, .. } => {
            // e.g. "Add {R} or {G}": union per unit position of the first option size.
            let mut merged: Option<Vec<Vec<ManaType>>> = None;
            for (_, o) in options {
                if let Some(u) = production_units(g, o, ctx) {
                    merged = Some(match merged {
                        None => u,
                        Some(mut m) => {
                            for (i, unit) in u.into_iter().enumerate() {
                                if i < m.len() {
                                    for t in unit {
                                        if !m[i].contains(&t) {
                                            m[i].push(t);
                                        }
                                    }
                                }
                            }
                            m
                        }
                    });
                }
            }
            merged
        }
        // "Add {C}. If you control an Urza's Mine and an Urza's Power-Plant, add {C}{C}{C}
        // instead.": the branch its condition picks now, as the mana ability resolves right
        // after it's activated (CR 605.3b).
        Effect::If {
            cond,
            then,
            otherwise,
        } => production_units(g, if_branch(g, cond, then, otherwise, ctx), ctx),
        Effect::AddManaWithSpentTrigger { add, .. } => production_units(g, add, ctx),
        Effect::PersistentMana(inner) | Effect::CombatMana(inner) => {
            production_units(g, inner, ctx)
        }
        _ => None,
    }
}

/// Whether the mana ability being activated was planned for a pending payment (CR 601.2g,
/// 605.3a), which counts on its mana: `Game::mana_hint` names the types planned (it names
/// none when an effect has the player activate mana abilities, with no payment pending).
/// The choices the ability asks for are then those the plan made: a player chosen to add
/// the mana ("A player of your choice adds {C}", "Choose a player. That player adds ...")
/// is the player paying (register `planned-mana-goes-to-the-player-paying`).
pub(crate) fn planned_for_a_payment(g: &Game) -> bool {
    g.mana_hint.as_ref().is_some_and(|h| !h.is_empty())
}

/// Among the options of a "choose one" effect that each add mana ("Add {W}{W}, {W}{U}, or
/// {U}{U}"), the first whose mana covers every type a pending payment planned for the
/// ability (`Game::mana_hint`, one type per unit of mana): each hinted type is matched to
/// a different unit of mana the option could make. `None` if an option doesn't add mana,
/// none covers the hint, or the hint names no type (an effect had the player activate the
/// ability, "activates a mana ability of each land they control", and no payment is
/// pending): the player chooses then.
pub(crate) fn option_making(
    g: &Game,
    options: &[(String, Effect)],
    hint: &[ManaType],
    ctx: &Ctx,
) -> Option<usize> {
    if hint.is_empty() {
        return None;
    }
    let units: Vec<Vec<Vec<ManaType>>> = options
        .iter()
        .map(|(_, e)| production_units(g, e, ctx))
        .collect::<Option<_>>()?;
    fn covers(units: &[Vec<ManaType>], hint: &[ManaType], used: &mut [bool]) -> bool {
        let Some((t, rest)) = hint.split_first() else {
            return true;
        };
        for (i, u) in units.iter().enumerate() {
            if !used[i] && u.contains(t) {
                used[i] = true;
                if covers(units, rest, used) {
                    return true;
                }
                used[i] = false;
            }
        }
        false
    }
    units
        .iter()
        .position(|u| covers(u, hint, &mut vec![false; u.len()]))
}

/// The colors of mana in `p`'s commanders' combined color identity (CR 903.4, 702.124c),
/// as established for their cards before the game began (CR 903.4a, 903.4b).
pub fn commander_identity_types(g: &Game, p: PlayerId) -> Vec<ManaType> {
    crate::commander_rules::commander_identity_types(g, p)
}

/// Mana types that permanents matching `f` could produce (CR 106.7): any type an ability
/// of that permanent would produce if it resolved now, taking replacement effects into
/// account in any order and ignoring whether its costs could be paid.
pub fn types_could_produce(g: &Game, f: &Filter, ctx: &Ctx) -> Vec<ManaType> {
    let mut path = Vec::new();
    let mut out: Vec<ManaType> = Vec::new();
    // "the sacrificed land": the object as it last existed (Squandered Resources).
    let objs = match f {
        Filter::In(sel) if matches!(**sel, Sel::Var(_)) => g.eval_sel_objects(sel, ctx),
        _ => g.objects_matching(f, ctx),
    };
    for o in objs {
        for t in could_produce_of(g, o, &mut path) {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    out.sort();
    out
}

/// Mana types the permanent `o` could produce (CR 106.7), as [`types_could_produce`].
pub fn could_produce(g: &Game, o: ObjectId) -> Vec<ManaType> {
    could_produce_of(g, o, &mut Vec::new())
}

/// Types one permanent could produce. `path` holds the permanents whose "could produce"
/// abilities are being evaluated, so that mutually referential abilities (two Exotic
/// Orchards) don't recurse forever: a permanent can't help itself produce mana.
fn could_produce_of(g: &Game, o: ObjectId, path: &mut Vec<ObjectId>) -> Vec<ManaType> {
    if path.contains(&o) {
        return vec![];
    }
    path.push(o);
    let mut out: Vec<ManaType> = Vec::new();
    for a in &g.obj(o).chars.abilities {
        let AbilityKind::Activated(act) = &a.kind else {
            continue;
        };
        if !act.is_mana_ability {
            continue;
        }
        let c = Ctx::new(Some(o), g.obj(o).controller);
        let mut types: Vec<ManaType> = Vec::new();
        collect_could_produce(g, &act.body.effect, &c, path, &mut types);
        if act.cost.has_tap() && !types.is_empty() {
            // Replacement effects that apply when it's tapped for mana (CR 106.7, 106.12b).
            types = replaced_types_any_order(g, o, &types);
        }
        for t in types {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    }
    path.pop();
    out
}

fn collect_could_produce(
    g: &Game,
    e: &Effect,
    c: &Ctx,
    path: &mut Vec<ObjectId>,
    out: &mut Vec<ManaType>,
) {
    let push = |t: ManaType, out: &mut Vec<ManaType>| {
        if !out.contains(&t) {
            out.push(t);
        }
    };
    match e {
        Effect::AddMana {
            mana: ManaProduction::CouldProduce(f),
            ..
        }
        | Effect::AddMana {
            mana: ManaProduction::CouldProduceAmount(f, _),
            ..
        }
        | Effect::AddMana {
            mana: ManaProduction::CouldProduceColor(f),
            ..
        } => {
            let colors_only = matches!(
                e,
                Effect::AddMana {
                    mana: ManaProduction::CouldProduceColor(_),
                    ..
                }
            );
            for x in g.objects_matching(f, c) {
                for t in could_produce_of(g, x, path) {
                    if !(colors_only && t == ManaType::C) {
                        push(t, out);
                    }
                }
            }
        }
        Effect::Seq(v) => {
            for x in v {
                collect_could_produce(g, x, c, path, out);
            }
        }
        Effect::ChooseOne { options, .. } => {
            for (_, x) in options {
                collect_could_produce(g, x, c, path, out);
            }
        }
        Effect::If {
            then, otherwise, ..
        } => {
            collect_could_produce(g, then, c, path, out);
            collect_could_produce(g, otherwise, c, path, out);
        }
        other => {
            if let Some(units) = production_units(g, other, c) {
                for u in units {
                    for t in u {
                        push(t, out);
                    }
                }
            }
        }
    }
}

/// The ways one mana symbol could be added to a mana pool (CR 106.8–106.11): each inner
/// vector is one unit of mana and the types it could be.
pub fn symbol_units(s: ManaSymbol) -> Vec<Vec<ManaType>> {
    let col = ManaType::from_color;
    match s {
        ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => vec![vec![col(c)]],
        ManaSymbol::Generic(n) => vec![vec![ManaType::C]; n as usize],
        ManaSymbol::Colorless | ManaSymbol::Snow => vec![vec![ManaType::C]],
        ManaSymbol::Hybrid(a, b) | ManaSymbol::PhyrexianHybrid(a, b) => {
            vec![vec![col(a), col(b)]]
        }
        ManaSymbol::ColorlessHybrid(c) => vec![vec![ManaType::C, col(c)]],
        ManaSymbol::TwoHybrid(c) => vec![vec![col(c), ManaType::C]],
        // X is 0 off the stack (CR 107.3g); other variable/unusual symbols add nothing.
        _ => vec![],
    }
}

/// The mana replacement effects (CR 106.12b) that apply when `perm` is tapped for mana:
/// (source, controller, definition), in timestamp order.
fn produce_mana_replacements(
    g: &Game,
    perm: ObjectId,
) -> Vec<(ObjectId, PlayerId, ReplacementDef)> {
    let mut v: Vec<(u64, ObjectId, PlayerId, ReplacementDef)> = g
        .statics
        .replacements
        .iter()
        .filter_map(|(s, c, ts, _, d)| match &d.event {
            ReplacementEvent::ProduceMana(f) if g.matches(perm, f, &Ctx::new(Some(*s), *c)) => {
                Some((*ts, *s, *c, d.clone()))
            }
            _ => None,
        })
        .collect();
    // One-shot effects ("Until end of turn, if a player taps a nonbasic land for mana, it
    // produces colorless mana instead of any other type.").
    for inst in &g.replacements {
        if let (ReplacementEvent::ProduceMana(f), Some(s)) = (&inst.def.event, inst.source) {
            // Locked onto specific objects ("If target Plains is tapped for mana").
            if inst.objects.as_ref().is_some_and(|o| !o.contains(&perm)) {
                continue;
            }
            if g.matches(perm, f, &Ctx::new(Some(s), inst.controller)) {
                v.push((inst.timestamp, s, inst.controller, inst.def.clone()));
            }
        }
    }
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|(_, s, c, d)| (s, c, d)).collect()
}

/// Records in the structure log the static mana replacements that apply as `perm` is
/// tapped for mana (each of them is applied).
fn record_mana_replacements(g: &Game, perm: ObjectId) {
    if !crate::structure::enabled() {
        return;
    }
    for (s, c, _, a, d) in &g.statics.replacements {
        if let ReplacementEvent::ProduceMana(f) = &d.event {
            if g.matches(perm, f, &Ctx::new(Some(*s), *c)) {
                crate::structure::record_replacement(g, *s, a.uid);
            }
        }
    }
}

/// Applies one mana replacement to the produced types.
fn apply_mana_replacement(d: &ReplacementDef, types: &[ManaType]) -> Vec<ManaType> {
    match &d.action {
        // "it produces twice/three times as much of that mana instead".
        ReplacementAction::Multiply(k) => types
            .iter()
            .flat_map(|t| std::iter::repeat_n(*t, (*k).max(0) as usize))
            .collect(),
        // "it produces {B} instead of any other type and amount".
        ReplacementAction::Instead(e) => match &**e {
            Effect::AddMana {
                mana: ManaProduction::Fixed(v),
                ..
            } => v.clone(),
            _ => types.to_vec(),
        },
        // "Plains produce {R} ... instead of any other type": the same amount.
        ReplacementAction::ManaTypeInstead(t) => vec![*t; types.len()],
        ReplacementAction::ManaChange(c) => crate::mana_change::apply_any(c, types),
        _ => types.to_vec(),
    }
}

/// The orders in which the mana replacements that apply can be applied, when the order
/// matters (CR 616.1): several effects that each change the type of the mana ("Plains
/// produce {R}", "Islands produce {G}" for a land that's both), the last of which decides
/// its type. Otherwise just the timestamp order.
fn replacement_orders(reps: &[(ObjectId, PlayerId, ReplacementDef)]) -> Vec<Vec<usize>> {
    let mut types: Vec<ManaType> = Vec::new();
    for (_, _, d) in reps {
        if let ReplacementAction::ManaTypeInstead(t) = d.action {
            if !types.contains(&t) {
                types.push(t);
            }
        }
    }
    let n = reps.len();
    if types.len() < 2 || n > 4 {
        return vec![(0..n).collect()];
    }
    let mut out: Vec<Vec<usize>> = Vec::new();
    let mut idx: Vec<usize> = (0..n).collect();
    permute(&mut idx, 0, &mut |order| out.push(order.to_vec()));
    out
}

/// The units of mana `perm` makes when tapped for mana (CR 106.12b), given the units its
/// ability would make: the replacements are applied in timestamp order, the order a
/// payment uses when the player doesn't choose another (CR 616.1).
///
/// A replacement that multiplies the mana makes more of the type chosen for each unit
/// ("twice as much of that mana"): a unit that could be {U} or {R} becomes {U}{U} or
/// {R}{R}, never {U}{R}. So when one applies, each way of choosing the types is returned
/// as an alternative of its own (an ability that can make only one of them at a time). If
/// there are too many ways to list, a unit that could be one of several types isn't
/// multiplied, which underestimates what it makes.
pub(crate) fn replaced_units(
    g: &Game,
    perm: ObjectId,
    units: Vec<Vec<ManaType>>,
) -> Vec<Vec<Vec<ManaType>>> {
    let reps = produce_mana_replacements(g, perm);
    if reps.is_empty() {
        return vec![units];
    }
    let multiplies = reps
        .iter()
        .any(|(_, _, d)| matches!(d.action, ReplacementAction::Multiply(_)));
    let alternatives = if multiplies {
        each_choice(&units).unwrap_or_else(|| vec![units])
    } else {
        vec![units]
    };
    let orders = replacement_orders(&reps);
    let mut out: Vec<Vec<Vec<ManaType>>> = Vec::new();
    for units in alternatives {
        for order in &orders {
            let units = order
                .iter()
                .fold(units.clone(), |units, i| match &reps[*i].2.action {
                    ReplacementAction::Multiply(k) => units
                        .into_iter()
                        .flat_map(|u| {
                            let n = if u.len() == 1 {
                                (*k).max(0) as usize
                            } else {
                                1
                            };
                            std::iter::repeat_n(u, n)
                        })
                        .collect(),
                    ReplacementAction::Instead(e) => match &**e {
                        Effect::AddMana {
                            mana: ManaProduction::Fixed(v),
                            ..
                        } => v.iter().map(|t| vec![*t]).collect(),
                        _ => units,
                    },
                    ReplacementAction::ManaTypeInstead(t) => {
                        units.iter().map(|_| vec![*t]).collect()
                    }
                    ReplacementAction::ManaChange(c) => crate::mana_change::apply_units(c, units),
                    _ => units,
                });
            if !out.contains(&units) {
                out.push(units);
            }
        }
    }
    out
}

/// Each way of choosing one type for every unit that could be one of several types, or
/// None if there are more than a few.
fn each_choice(units: &[Vec<ManaType>]) -> Option<Vec<Vec<Vec<ManaType>>>> {
    const MAX: usize = 16;
    let mut out: Vec<Vec<Vec<ManaType>>> = vec![Vec::new()];
    for u in units {
        if u.len() <= 1 {
            out.iter_mut().for_each(|alt| alt.push(u.clone()));
            continue;
        }
        if out.len() * u.len() > MAX {
            return None;
        }
        out = out
            .iter()
            .flat_map(|alt| {
                u.iter().map(move |t| {
                    let mut alt = alt.clone();
                    alt.push(vec![*t]);
                    alt
                })
            })
            .collect();
    }
    Some(out)
}

/// Union of the types produced after applying the replacements in every possible order
/// (for "could produce", CR 106.7).
fn replaced_types_any_order(g: &Game, perm: ObjectId, types: &[ManaType]) -> Vec<ManaType> {
    let reps = produce_mana_replacements(g, perm);
    if reps.is_empty() {
        return types.to_vec();
    }
    let n = reps.len().min(4);
    let mut out: Vec<ManaType> = Vec::new();
    let mut idx: Vec<usize> = (0..n).collect();
    permute(&mut idx, 0, &mut |order| {
        let mut ts = types.to_vec();
        for i in order {
            ts = apply_mana_replacement(&reps[*i].2, &ts);
        }
        for t in ts {
            if !out.contains(&t) {
                out.push(t);
            }
        }
    });
    out
}

fn permute(v: &mut Vec<usize>, k: usize, f: &mut dyn FnMut(&[usize])) {
    if k == v.len() {
        f(v);
        return;
    }
    for i in k..v.len() {
        v.swap(k, i);
        permute(v, k + 1, f);
        v.swap(k, i);
    }
}

/// The mana cost an effect instructs a player to pay for "its mana cost" (CR 107.3h): X
/// is 0 unless the object is a spell on the stack, in which case it's the value chosen
/// or determined as it was cast.
pub fn mana_cost_to_pay(g: &Game, sel: &Sel, ctx: &Ctx) -> Option<ManaCost> {
    let o = g.eval_sel_objects(sel, ctx).first().copied()?;
    let obj = g.obj(o);
    let mc = obj.chars.mana_cost.clone()?;
    Some(mc.with_x(crate::object::x_value_of(obj) as u32))
}

/// [`mana_cost_to_pay`] with its generic mana reduced by `less` (CR 118.7d).
fn mana_cost_to_pay_less(g: &Game, sel: &Sel, less: u32, ctx: &Ctx) -> Option<ManaCost> {
    let mut m = mana_cost_to_pay(g, sel, ctx)?;
    m.reduce_generic(less);
    Some(m)
}

pub fn can_pay_mana_cost_of(
    g: &Game,
    p: PlayerId,
    sel: &Sel,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    can_pay_mana_cost_of_less(g, p, sel, 0, src, ctx)
}

/// [`can_pay_mana_cost_of`] for the mana cost reduced by `less` generic mana.
pub fn can_pay_mana_cost_of_less(
    g: &Game,
    p: PlayerId,
    sel: &Sel,
    less: u32,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    can_pay_mana_cost_without(g, p, sel, less, &[], src, ctx)
}

/// [`can_pay_mana_cost_of_less`] without the cards or permanents `gone`, which the same cost
/// takes first.
pub(crate) fn can_pay_mana_cost_without(
    g: &Game,
    p: PlayerId,
    sel: &Sel,
    less: u32,
    gone: &[ObjectId],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    let needed = |o: ObjectId| CostNeed {
        pool: vec![o],
        count: 1,
        taps: false,
    };
    match mana_cost_to_pay_less(g, sel, less, ctx) {
        None => false,
        Some(m) if m.mana_value() == 0 && m.symbols.is_empty() => true,
        Some(m) => {
            find_payment_with(
                &g.player(p).mana_pool.mana,
                &m,
                &SpendContext::default(),
                payable_life(g, p),
                &usable_pool(g, p, &SpendContext::default()),
            )
            .is_some()
                || plan_payment(
                    g,
                    p,
                    &m,
                    &SpendContext {
                        check_only: true,
                        cost_needs: gone.iter().map(|o| needed(*o)).collect(),
                        ..Default::default()
                    },
                    src,
                )
                .is_some()
        }
    }
}

pub fn pay_mana_cost_of(
    g: &mut Game,
    p: PlayerId,
    sel: &Sel,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    pay_mana_cost_of_less(g, p, sel, 0, src, ctx)
}

/// [`pay_mana_cost_of`] for the mana cost reduced by `less` generic mana.
pub fn pay_mana_cost_of_less(
    g: &mut Game,
    p: PlayerId,
    sel: &Sel,
    less: u32,
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    let Some(m) = mana_cost_to_pay_less(g, sel, less, ctx) else {
        return false;
    };
    let spend = SpendContext {
        is_ability: true,
        source: src,
        cost_of: ctx.cost_of,
        ..Default::default()
    };
    pay_mana(g, p, &m, &spend, None).is_some()
}

/// Fixes the value of X in a cost paid while a spell or ability resolves ("you may pay
/// {X}", "unless its controller pays {X}"). If the resolving spell or ability defines X
/// (it was announced for its costs, CR 107.3a, or inherited, CR 107.3m–n), that value is
/// used (CR 107.3i); otherwise the controller chooses it as the cost is paid (CR 107.3f),
/// and that choice is the value of X for the rest of the resolution.
pub fn bind_x_for_payment(g: &mut Game, cost: &Cost, ctx: &mut Ctx) -> Cost {
    let Some(m) = cost.mana.as_ref().filter(|m| m.has_x()) else {
        // "You may tap X untapped Myr you control" (CR 107.1c).
        crate::kw::optional_cost_x::choose_x_for_optional_cost(g, cost, ctx);
        return cost.clone();
    };
    let defined = ctx.x_defined
        || ctx
            .stack_obj
            .and_then(|s| g.try_obj(s))
            .and_then(|o| o.stack.as_ref())
            .is_some_and(|si| si.x.is_some());
    if !defined {
        let p = ctx.controller;
        let mut max = g.max_mana_available(p) as i64;
        // "X can't be greater than ..." (see `oracle::patterns::value_results`).
        if let Some(cap) = ctx.nums.get(&crate::oracle::patterns::value_results::X_MAX) {
            max = max.min((*cap).max(0));
        }
        let src = ctx.source.or(ctx.stack_obj).unwrap_or(ObjectId(0));
        let choice = crate::decision::Decision::ChooseX {
            source: src,
            min: 0,
            max,
        };
        ctx.x = match g.ask(p, choice) {
            crate::decision::Answer::Number(n) if n >= 0 => n.min(max) as i32,
            _ => 0,
        };
    }
    let mut out = cost.clone();
    out.mana = Some(m.with_x(ctx.x.max(0) as u32));
    out
}

/// "[Player] activates a mana ability of each [filter] they control" (Drain Power): for
/// each such permanent with a mana ability that can be activated, the player chooses one
/// and activates it.
pub fn activate_mana_abilities_of_each(g: &mut Game, who: &PlayerRef, filter: &Filter, ctx: &Ctx) {
    // The effect instructs the player to activate them, so they may do so without
    // priority (CR 605.3a), as during a mana payment; no particular type is needed.
    let prev_hint = g.mana_hint.replace(vec![]);
    activate_each(g, who, filter, ctx);
    g.mana_hint = prev_hint;
}

fn activate_each(g: &mut Game, who: &PlayerRef, filter: &Filter, ctx: &Ctx) {
    for p in g.eval_players(who, ctx) {
        let perms: Vec<ObjectId> = g
            .permanents()
            .filter(|o| o.controller == p)
            .map(|o| o.id)
            .filter(|id| g.matches(*id, filter, ctx))
            .collect();
        for perm in perms {
            if !g.is_live(perm) || g.obj(perm).zone != Zone::Battlefield {
                continue;
            }
            let usable: Vec<Ability> = g
                .obj(perm)
                .chars
                .abilities
                .iter()
                .filter(|a| match &a.kind {
                    AbilityKind::Activated(act) => {
                        act.is_mana_ability && g.can_activate(p, perm, a, act)
                    }
                    _ => false,
                })
                .cloned()
                .collect();
            if usable.is_empty() {
                continue;
            }
            let i = g.ask_option(
                p,
                Some(perm),
                "Choose a mana ability to activate",
                usable.iter().map(|a| a.text.clone()).collect(),
            );
            let _ = g.activate_ability(p, perm, usable[i.min(usable.len() - 1)].uid);
        }
    }
}

/// "[Player] loses all unspent mana [and you add the mana lost this way]" (CR 106.13).
/// The mana moves with its sources, restrictions, and riders unchanged.
/// Returns the amount of mana lost ("the amount of mana that player lost this way").
pub fn lose_unspent_mana(
    g: &mut Game,
    who: &PlayerRef,
    to: Option<&PlayerRef>,
    ctx: &Ctx,
) -> usize {
    let players = g.eval_players(who, ctx);
    let dest = to.and_then(|r| g.eval_player(r, ctx));
    let mut lost: Vec<Mana> = Vec::new();
    for p in players {
        let m = std::mem::take(&mut g.players[p.idx()].mana_pool.mana);
        g.dirty |= !m.is_empty();
        // "A player losing unspent mana causes that player to lose that much life."
        if !m.is_empty() && crate::kw::mana_grammar::mana_burn(g, p) {
            g.lose_life(p, m.len() as u32);
        }
        lost.extend(m);
    }
    let amount = lost.len();
    if let Some(d) = dest {
        if !lost.is_empty() {
            for m in lost {
                g.players[d.idx()].mana_pool.add(m);
            }
            g.emit(crate::events::Event::ManaAdded {
                player: d,
                source: ctx.source,
            });
        }
    }
    amount
}

/// Resolves an `Effect::AddMana` (CR 106.3–106.12): determines the mana produced, applies
/// replacement effects if a permanent is being tapped for mana (CR 106.12b; restrictions
/// apply to all the mana produced, CR 106.6a), adds it to the player's mana pool
/// (CR 106.4), and reports the permanent as tapped for mana (CR 106.12a).
pub fn resolve_add_mana(
    g: &mut Game,
    who: &PlayerRef,
    mana: &ManaProduction,
    restriction: &Option<ManaRestriction>,
    ctx: &Ctx,
) -> Vec<ManaType> {
    add_mana_with(g, who, mana, restriction, None, ctx)
}

/// Resolves `Effect::AddManaWithSpentTrigger` (CR 106.6): each unit of mana produced by
/// the inner `AddMana` carries its own delayed triggered ability (CR 106.6a).
pub fn resolve_add_mana_with_rider(
    g: &mut Game,
    add: &Effect,
    spell_filter: &Filter,
    (abilities, additional): (bool, bool),
    body: &Body,
    ctx: &mut Ctx,
) {
    match add {
        Effect::AddMana {
            who,
            mana,
            restriction,
        } => {
            let rider = ManaRider {
                id: 0,
                spell_filter: spell_filter.clone(),
                abilities,
                additional,
                body: body.clone(),
                controller: ctx.controller,
                source: ctx.source,
            };
            add_mana_with(g, who, mana, restriction, Some(rider), ctx);
        }
        other => g.exec(other, ctx),
    }
}

/// Player modification: "[Players] don't lose unspent mana as steps and phases end"
/// (all types), or with a type suffix ("... unspent red mana ...": `"keep unspent mana R"`).
pub const KEEP_UNSPENT_MANA: &str = "keep unspent mana";
/// Player modification: "If you would lose unspent mana, that mana becomes colorless
/// instead." with the new type as suffix (`"unspent mana becomes C"`).
pub const UNSPENT_MANA_BECOMES: &str = "unspent mana becomes";
/// Player modification: the colored mana the player's spells and abilities would add is
/// mana of this type instead, with the type as suffix (`"colored mana added becomes W"`,
/// False Dawn, CR 614.1a).
pub const COLORED_ADDED_BECOMES: &str = "colored mana added becomes ";

/// The type colored mana `p`'s spells and abilities add becomes, if an effect says so.
pub fn colored_added_becomes(g: &Game, p: PlayerId) -> Option<ManaType> {
    custom_mods(g, p)
        .iter()
        .filter_map(|m| m.strip_prefix(COLORED_ADDED_BECOMES))
        .filter_map(|t| ManaType::from_letter(t.trim().chars().next()?))
        .last()
}

fn custom_mods(g: &Game, p: PlayerId) -> Vec<smol_str::SmolStr> {
    g.player(p)
        .mods
        .iter()
        .filter_map(|m| match m {
            PlayerModification::Custom(n) => Some(n.clone()),
            _ => None,
        })
        .collect()
}

/// Empties `p`'s mana pool as a step or phase ends (CR 500.5): mana kept by an effect
/// ("don't lose unspent red mana", "until end of turn, you don't lose this mana") stays;
/// if a replacement effect applies ("that mana becomes colorless instead", CR 614.1a),
/// the mana that would be lost stays as that type instead.
pub fn empty_pool(g: &mut Game, p: PlayerId) {
    let mods = custom_mods(g, p);
    let keep_all = mods.iter().any(|m| m == KEEP_UNSPENT_MANA);
    let kept: Vec<ManaType> = ManaType::ALL
        .into_iter()
        .filter(|t| {
            keep_all
                || mods
                    .iter()
                    .any(|m| *m == format!("{KEEP_UNSPENT_MANA} {t:?}"))
        })
        .collect();
    let becomes: Vec<ManaType> = mods
        .iter()
        .filter_map(|m| m.strip_prefix(UNSPENT_MANA_BECOMES))
        .filter_map(|t| ManaType::from_letter(t.trim().chars().next()?))
        .collect();
    // Mana kept until end of combat stays as the steps of combat end, but not as its end
    // of combat step (and so the combat phase) ends (CR 702.189a).
    let step = g.turn.step;
    let in_combat = step.is_combat() && step != crate::turn::Step::EndOfCombat;
    // In Grand Melee, mana added during another turn being taken at the same time empties
    // as that turn's steps end (CR 807.4).
    let this_turn = crate::multiplayer::grand_melee::current_turn_key(g);
    let pool = &mut g.players[p.idx()].mana_pool;
    let stays = |m: &crate::mana::Mana| {
        m.persistent
            || (in_combat && m.until_end_of_combat)
            || this_turn.is_some_and(|n| m.turn != n)
    };
    if let Some(t) = becomes.first() {
        // CR 616.1: with several such effects the player would choose one; the first
        // applies (each makes the mana stay).
        for m in pool.mana.iter_mut() {
            if !stays(m) && !kept.contains(&m.ty) {
                m.ty = *t;
            }
        }
        g.dirty = true;
        return;
    }
    let before = pool.mana.len();
    pool.mana.retain(|m| stays(m) || kept.contains(&m.ty));
    let lost = before - pool.mana.len();
    // Statics may count unspent mana (see `kw/unspent_mana_value.rs`).
    g.dirty |= lost > 0;
    // "A player losing unspent mana causes that player to lose that much life."
    if lost > 0 && crate::kw::mana_grammar::mana_burn(g, p) {
        g.lose_life(p, lost as u32);
    }
}

/// Resolves `Effect::PersistentMana` (CR 106.4, 514.2): the mana the inner effect adds
/// doesn't empty from its pool as steps and phases end until the turn's cleanup step.
pub fn resolve_persistent_mana(g: &mut Game, inner: &Effect, ctx: &mut Ctx) {
    let before: Vec<usize> = g.players.iter().map(|p| p.mana_pool.mana.len()).collect();
    g.exec(inner, ctx);
    for (i, pl) in g.players.iter_mut().enumerate() {
        let from = before
            .get(i)
            .copied()
            .unwrap_or(0)
            .min(pl.mana_pool.mana.len());
        for m in &mut pl.mana_pool.mana[from..] {
            m.persistent = true;
        }
    }
}

/// Resolves `Effect::CombatMana`: the mana the inner effect adds stays in its pool as the
/// steps of combat end, until the end of combat step ends (as firebending's, CR 702.189a).
pub fn resolve_combat_mana(g: &mut Game, inner: &Effect, ctx: &mut Ctx) {
    let before: Vec<usize> = g.players.iter().map(|p| p.mana_pool.mana.len()).collect();
    g.exec(inner, ctx);
    for (i, pl) in g.players.iter_mut().enumerate() {
        let from = before
            .get(i)
            .copied()
            .unwrap_or(0)
            .min(pl.mana_pool.mana.len());
        for m in &mut pl.mana_pool.mana[from..] {
            m.until_end_of_combat = true;
        }
    }
}

fn add_mana_with(
    g: &mut Game,
    who: &PlayerRef,
    mana: &ManaProduction,
    restriction: &Option<ManaRestriction>,
    rider: Option<ManaRider>,
    ctx: &Ctx,
) -> Vec<ManaType> {
    let p = g.eval_player(who, ctx).unwrap_or(ctx.controller);
    let mut produced = g.produce_mana(p, mana, ctx);
    // "Spells and abilities you control that would add colored mana instead add that much
    // white mana." (False Dawn): the controller of the spell or ability adding it.
    if let Some(to) = colored_added_becomes(g, ctx.controller) {
        for t in produced.iter_mut() {
            if t.color().is_some() {
                *t = to;
            }
        }
    }
    // Tapped for mana: a mana ability of this permanent with {T} in its cost is resolving.
    let tapped = g
        .mana_ability_resolving
        .filter(|s| Some(*s) == ctx.source && g.obj(*s).zone == Zone::Battlefield);
    if let (Some(perm), false) = (tapped, produced.is_empty()) {
        let mut reps = produce_mana_replacements(g, perm);
        record_mana_replacements(g, perm);
        // Without a choice, an automatic payment gets the types it planned for (the order
        // that produces them), or the replacements apply in timestamp order.
        let mut preferred: Vec<usize> = g
            .mana_hint
            .as_ref()
            .and_then(|hint| {
                replacement_orders(&reps).into_iter().find(|order| {
                    let mut ts = produced.clone();
                    for i in order {
                        ts = apply_mana_replacement(&reps[*i].2, &ts);
                    }
                    ts.iter().all(|t| hint.contains(t))
                })
            })
            .unwrap_or_else(|| (0..reps.len()).collect());
        // CR 616.1: the affected player chooses the order.
        while !reps.is_empty() {
            let default = preferred.first().copied().unwrap_or(0);
            let i = if reps.len() == 1 {
                0
            } else {
                let options = reps
                    .iter()
                    .map(|(s, _, _)| g.obj(*s).chars.name.to_string())
                    .collect();
                match g.ask(p, crate::decision::Decision::ChooseReplacement { options }) {
                    crate::decision::Answer::Index(i) if i < reps.len() => i,
                    _ => default,
                }
            };
            let (_, _, d) = reps.remove(i);
            produced = match &d.action {
                // A change with a choice of color asks the player tapping it.
                ReplacementAction::ManaChange(c) => {
                    crate::mana_change::apply(g, p, ctx, c, &produced)
                }
                _ => apply_mana_replacement(&d, &produced),
            };
            // The remaining replacements keep their places in the preferred order.
            preferred.retain(|x| *x != i);
            for x in preferred.iter_mut() {
                if *x > i {
                    *x -= 1;
                }
            }
        }
    }
    // "of the chosen type": the type chosen for the source (CR 607.2d).
    let restriction = restriction
        .as_ref()
        .map(|r| bind_restriction(g, ctx.source, r))
        .or_else(|| {
            ctx.source
                .and_then(|src| crate::kw::added_mana_restriction(g, p, src))
        });
    let snow = ctx
        .source
        .is_some_and(|s| g.obj(s).chars.has_supertype(Supertype::Snow));
    let units: Vec<Mana> = produced
        .iter()
        .map(|t| Mana {
            ty: *t,
            snow,
            source: ctx.source,
            restriction: restriction.clone(),
            persistent: false,
            until_end_of_combat: false,
            turn: 0,
            activation: g.player_control.current_activation,
            // A separate delayed triggered ability for each mana (CR 106.6a).
            rider: rider.as_ref().map(|r| {
                Box::new(ManaRider {
                    id: crate::ability::next_ability_uid(),
                    ..r.clone()
                })
            }),
        })
        .collect();
    if units.is_empty() {
        // CR 106.5: mana of an undefined type isn't produced.
        return vec![];
    }
    // The types a pending payment planned for this activation that are now made are taken
    // off its hint: the types left are for the triggered mana abilities that trigger on it
    // (CR 605.4a): Azorius Chancery tapped for {W}{U} with a {U} planned for Heartbeat of
    // Spring's "one mana of any type that land produced" leaves {U} for it.
    if let Some(hint) = g.mana_hint.as_mut() {
        for t in &produced {
            if let Some(i) = hint.iter().position(|h| h == t) {
                hint.remove(i);
            }
        }
    }
    // CR 106.12a: `add_mana` reports the permanent as tapped for mana.
    g.add_mana(p, units, ctx.source);
    produced
}

/// Binds a restriction that refers to a choice made for the mana's source ("of the chosen
/// type", CR 607.2d) as the mana is produced.
fn bind_restriction(g: &Game, source: Option<ObjectId>, r: &ManaRestriction) -> ManaRestriction {
    match r {
        ManaRestriction::SpellOfChosenType => source
            .and_then(|s| g.obj(s).choices.creature_type.clone())
            .map(ManaRestriction::SpellWithSubtype)
            .unwrap_or(ManaRestriction::SpellOfChosenType),
        // "a spell of the chosen type", "monocolored spells of that color": the choice
        // made for the source as the mana is produced.
        ManaRestriction::CastSpell(f) => {
            ManaRestriction::CastSpell(SpendFilter::new(bind_chosen(g, source, &f.0)))
        }
        ManaRestriction::ActivateAbilityOf(f) => {
            ManaRestriction::ActivateAbilityOf(SpendFilter::new(bind_chosen(g, source, &f.0)))
        }
        ManaRestriction::AnyOf(v) => {
            ManaRestriction::AnyOf(v.iter().map(|x| bind_restriction(g, source, x)).collect())
        }
        other => other.clone(),
    }
}

/// `f` with "the chosen type" / "the chosen color" replaced by the choice made for
/// `source` (CR 607.2d). Left as is without a choice: it then matches nothing (CR 607.5a).
fn bind_chosen(g: &Game, source: Option<ObjectId>, f: &Filter) -> Filter {
    let Some(ch) = source.and_then(|s| g.try_obj(s)).map(|o| &o.choices) else {
        return f.clone();
    };
    match f {
        Filter::ChosenType => match ch.creature_type.clone().or(ch.basic_land_type.clone()) {
            Some(t) => Filter::Subtype(t),
            None => match ch.card_type {
                Some(t) => Filter::Type(t),
                None => f.clone(),
            },
        },
        Filter::ChosenColor => match ch.color {
            Some(c) => Filter::Color(c),
            None => f.clone(),
        },
        Filter::And(v) => Filter::And(v.iter().map(|x| bind_chosen(g, source, x)).collect()),
        Filter::Or(v) => Filter::Or(v.iter().map(|x| bind_chosen(g, source, x)).collect()),
        Filter::Not(x) => Filter::Not(Box::new(bind_chosen(g, source, x))),
        other => other.clone(),
    }
}

/// The spending restriction on the mana an ability's effect adds, if any (CR 106.6).
pub(crate) fn effect_restriction(e: &Effect) -> Option<&ManaRestriction> {
    match e {
        Effect::AddMana { restriction, .. } => restriction.as_ref(),
        Effect::Seq(v) => v.iter().find_map(effect_restriction),
        Effect::ChooseOne { options, .. } => {
            options.iter().find_map(|(_, o)| effect_restriction(o))
        }
        Effect::If { then, .. } => effect_restriction(then),
        Effect::AddManaWithSpentTrigger { add, .. } => effect_restriction(add),
        Effect::PersistentMana(inner) | Effect::CombatMana(inner) => effect_restriction(inner),
        _ => None,
    }
}

/// Whether each unit of mana in `p`'s pool may be spent on this payment (CR 106.6).
pub fn usable_pool(g: &Game, p: PlayerId, spend: &SpendContext) -> Vec<bool> {
    g.player(p)
        .mana_pool
        .mana
        .iter()
        .map(|m| !spend.no_mana && m.can_spend_in(g, p, spend))
        .collect()
}

/// Whether the mana `source` would produce may pay generic mana ("This mana can't be spent
/// to pay generic mana costs", [`ManaRestriction::NotGeneric`]).
fn source_pays_generic(source: &ManaSource) -> bool {
    let effect = match &source.ability.kind {
        AbilityKind::Activated(act) => &act.body.effect,
        AbilityKind::Spell(s) => &s.body.effect,
        _ => return true,
    };
    !matches!(
        effect_restriction(effect),
        Some(ManaRestriction::NotGeneric)
    )
}

/// Whether `p` has mana, or a permanent with a mana ability that makes some, that can't pay
/// generic mana ([`ManaRestriction::NotGeneric`]: Jegantha, the Wellspring).
pub(crate) fn has_mana_not_for_generic(g: &Game, p: PlayerId) -> bool {
    let makes_some = |a: &Ability| {
        matches!(&a.kind, AbilityKind::Activated(act) if act.is_mana_ability
            && matches!(effect_restriction(&act.body.effect), Some(ManaRestriction::NotGeneric)))
    };
    g.player(p).mana_pool.mana.iter().any(|m| !m.pays_generic())
        || g.permanents()
            .any(|o| o.controller == p && o.chars.abilities.iter().any(makes_some))
}

/// Whether mana `source` would produce may pay for `spend`. A rough "could this be paid"
/// check (`check_only`) ignores restrictions.
fn source_restriction_ok(g: &Game, p: PlayerId, source: &ManaSource, spend: &SpendContext) -> bool {
    if spend.check_only {
        return true;
    }
    // "Spend only mana produced by basic lands to cast ~".
    if let Some(f) = &spend.only_from {
        if !g.matches(source.obj, &f.0, &Ctx::new(Some(source.obj), p)) {
            return false;
        }
    }
    let AbilityKind::Activated(act) = &source.ability.kind else {
        return true;
    };
    if effect_restriction(&act.body.effect).is_none() {
        if let Some(r) = crate::kw::added_mana_restriction(g, p, source.obj) {
            return r.allows_in(g, p, Some(source.obj), spend);
        }
    }
    effect_restriction(&act.body.effect).is_none_or(|r| {
        bind_restriction(g, Some(source.obj), r).allows_in(g, p, Some(source.obj), spend)
    })
}

/// The units of mana `p` gets when `obj` is tapped for mana making `units` (after
/// replacement effects), with the mana the triggered mana abilities that trigger then add
/// (CR 605.1b, 605.4a), as the alternatives a payment can choose from. The first `one` of
/// `units` are of one type chosen for them all ("Add three mana of any one color.",
/// [`ManaSource::one_type`]).
///
/// What those abilities add can depend on the types of mana the permanent made: "one mana of
/// any type that land produced" (Heartbeat of Spring, Mana Flare, Kinnan) is mana of a type
/// the permanent actually made (CR 106.12a; "you choose one type that was produced"), and an
/// ability that triggers when it's tapped "for mana of the chosen color" or "for {C}"
/// triggers only if it made that type (CR 106.12a). So when a unit could be one of several
/// types (City of Brass) and what they add depends on the types chosen, each way of choosing
/// them is an alternative of its own, with what they add for it (one is used: it's one
/// activation), as long as there are only a few ways ([`each_type_choice`]). With more
/// (Axebane Guardian's "X mana in any combination of colors"), each type that one unit could
/// be is an alternative, with that unit of that type, the others as they are, and what the
/// abilities add for the mana it surely makes ([`each_type_of_one_unit`]): what such an
/// ability adds for some of the types made it adds whatever else is made (one of the types
/// made, or mana for a type being made), so no alternative has mana that can't be made
/// (some combinations go unlisted).
///
/// `any_triggers`: whether any permanent has a triggered mana ability
/// ([`any_triggered_mana_abilities`]).
fn with_triggered_mana(
    g: &Game,
    p: PlayerId,
    obj: ObjectId,
    mut units: Vec<Vec<ManaType>>,
    one: usize,
    any_triggers: bool,
) -> Vec<Vec<Vec<ManaType>>> {
    if !any_triggers {
        return vec![units];
    }
    let extra = triggered_mana_units(g, p, obj, &units);
    if units.iter().all(|u| u.len() <= 1) {
        units.extend(extra);
        return vec![units];
    }
    let each: Vec<(Vec<Vec<ManaType>>, Vec<Vec<ManaType>>)> = match each_type_choice(&units, one) {
        Some(choices) => choices
            .into_iter()
            .map(|c| {
                let e = triggered_mana_units(g, p, obj, &c);
                (c, e)
            })
            .collect(),
        None => each_type_of_one_unit(&units, one)
            .into_iter()
            .map(|c| {
                let sure: Vec<Vec<ManaType>> = c.iter().filter(|u| u.len() == 1).cloned().collect();
                let e = triggered_mana_units(g, p, obj, &sure);
                (c, e)
            })
            .collect(),
    };
    // What they add doesn't depend on the types chosen.
    if each.iter().all(|(_, e)| *e == extra) {
        units.extend(extra);
        return vec![units];
    }
    each.into_iter()
        .map(|(mut c, e)| {
            c.extend(e);
            c
        })
        .collect()
}

/// Each way of choosing one type for every unit of `units` that could be one of several,
/// the first `one` together (they're of one type chosen for them all), or None if there are
/// more than a few. Ways that differ only in which of two units with the same types is of
/// which type make the same mana: only one of them is listed.
fn each_type_choice(units: &[Vec<ManaType>], one: usize) -> Option<Vec<Vec<Vec<ManaType>>>> {
    const MAX: usize = 16;
    let block = if one >= 2 && units.len() >= one && units[0].len() > 1 {
        one
    } else {
        0
    };
    // The other units that could be one of several types, by their types: where each is.
    let mut groups: Vec<(&Vec<ManaType>, Vec<usize>)> = Vec::new();
    for (i, u) in units.iter().enumerate().skip(block) {
        if u.len() <= 1 {
            continue;
        }
        match groups.iter_mut().find(|(t, _)| *t == u) {
            Some((_, at)) => at.push(i),
            None => groups.push((u, vec![i])),
        }
    }
    let mut count = if block > 0 { units[0].len() } else { 1 };
    for (types, at) in &groups {
        count = count.saturating_mul(multiset_count(types.len(), at.len(), MAX));
        if count > MAX {
            return None;
        }
    }
    let mut out: Vec<Vec<Vec<ManaType>>> = if block > 0 {
        units[0]
            .iter()
            .map(|t| {
                let mut c = units.to_vec();
                c[..block].iter_mut().for_each(|u| *u = vec![*t]);
                c
            })
            .collect()
    } else {
        vec![units.to_vec()]
    };
    for (types, at) in &groups {
        let mut next = Vec::new();
        for c in &out {
            for_each_multiset(types.len(), at.len(), &mut |kinds: &[usize]| {
                let mut c = c.clone();
                for (i, k) in at.iter().zip(kinds) {
                    c[*i] = vec![types[*k]];
                }
                next.push(c);
            });
        }
        out = next;
    }
    Some(out)
}

/// How many ways there are to choose `k` of `m` kinds, repeats allowed and order aside
/// (`m + k - 1` choose `k`), or `cap + 1` if more than `cap`. `m` is at least 1.
fn multiset_count(m: usize, k: usize, cap: usize) -> usize {
    let mut n: usize = 1;
    for i in 1..=k {
        // n is (m - 1 + i - 1) choose (i - 1), at most cap: the product stays small.
        n = n * (m - 1 + i) / i;
        if n > cap {
            return cap + 1;
        }
    }
    n
}

/// Calls `f` with each way of choosing `k` of `m` kinds, repeats allowed, as a
/// nondecreasing list of kinds.
fn for_each_multiset(m: usize, k: usize, f: &mut dyn FnMut(&[usize])) {
    fn go(m: usize, k: usize, from: usize, cur: &mut Vec<usize>, f: &mut dyn FnMut(&[usize])) {
        if cur.len() == k {
            f(cur);
            return;
        }
        for kind in from..m {
            cur.push(kind);
            go(m, k, kind, cur, f);
            cur.pop();
        }
    }
    go(m, k, 0, &mut Vec::with_capacity(k), f);
}

/// For a unit of `units` that could be one of several types, `units` with that unit made of
/// each type it could be and the others left as they are; for one unit of each list of types
/// (units with the same types are alike), the first `one` taken together (they're of one type
/// chosen for them all).
fn each_type_of_one_unit(units: &[Vec<ManaType>], one: usize) -> Vec<Vec<Vec<ManaType>>> {
    let block = if one >= 2 && units.len() >= one && units[0].len() > 1 {
        one
    } else {
        0
    };
    let mut out = Vec::new();
    if block > 0 {
        for t in &units[0] {
            let mut c = units.to_vec();
            c[..block].iter_mut().for_each(|u| *u = vec![*t]);
            out.push(c);
        }
    }
    let mut seen: Vec<&Vec<ManaType>> = Vec::new();
    for (i, u) in units.iter().enumerate().skip(block) {
        if u.len() <= 1 || seen.contains(&u) {
            continue;
        }
        seen.push(u);
        for t in u {
            let mut c = units.to_vec();
            c[i] = vec![*t];
            out.push(c);
        }
    }
    out
}

/// Whether a permanent has a triggered mana ability (CR 605.1b).
fn any_triggered_mana_abilities(g: &Game) -> bool {
    g.permanents().any(|s| {
        s.chars
            .abilities
            .iter()
            .any(|a| matches!(&a.kind, AbilityKind::Triggered(t) if t.is_mana_ability))
    })
}

/// Extra mana units that triggered mana abilities would add to `p`'s pool when `obj`
/// (producing `units`) is tapped for mana (CR 605.1b, 605.4a). A triggered ability whose
/// trigger depends on the type of mana made (the type of a unit that could be one of
/// several, chosen as the mana is made) isn't counted: see [`with_triggered_mana`].
fn triggered_mana_units(
    g: &Game,
    p: PlayerId,
    obj: ObjectId,
    units: &[Vec<ManaType>],
) -> Vec<Vec<ManaType>> {
    let mut produced: Vec<ManaType> = Vec::new();
    for u in units {
        for t in u {
            if !produced.contains(t) {
                produced.push(*t);
            }
        }
    }
    let mut out = Vec::new();
    for s in g.permanents() {
        for a in &s.chars.abilities {
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            if !t.is_mana_ability {
                continue;
            }
            // "Whenever a basic land is tapped for mana of the chosen color" (Gauntlet of
            // Power): a tapped-for-mana trigger with a condition on the mana produced, known
            // only when each unit is of one type (otherwise it depends on the type chosen).
            let (trigger, cond) = match &t.trigger {
                TriggerCond::Where { trigger, cond } => (&**trigger, Some(cond)),
                other => (other, None),
            };
            if cond.is_some() && units.iter().any(|u| u.len() != 1) {
                continue;
            }
            let (tapper, f) = match trigger {
                TriggerCond::TappedForMana { who, filter } => (Some(*who), filter),
                // "Whenever you tap a permanent for {C}" (Forsaken Monument): only if that
                // type of mana is made (CR 106.12a), known only when a unit is of it alone.
                TriggerCond::TappedForManaOfType { filter, mana } => {
                    if !units.iter().any(|u| u.as_slice() == [*mana]) {
                        continue;
                    }
                    (None, filter)
                }
                _ => continue,
            };
            let mut ctx = Ctx::new(Some(s.id), s.controller);
            ctx.link = a.link;
            ctx.event = Some(crate::object::EventInfo {
                object: Some(obj),
                player: Some(p),
                amount: produced.len() as i32,
                mana: produced.clone(),
                ..Default::default()
            });
            if tapper.is_some_and(|w| !g.player_rel_matches(w, p, &ctx))
                || !g.matches(obj, f, &ctx)
                || cond.is_some_and(|c| !g.eval_cond(c, &ctx))
                // An intervening "if" clause (CR 603.4): "if this creature is tapped"
                // (Barbflare Gremlin), "if there are three or more tide counters on ~".
                || t
                    .intervening_if
                    .as_ref()
                    .is_some_and(|c| !g.eval_cond(c, &ctx))
            {
                continue;
            }
            // Only mana that goes to the paying player helps.
            fn recipient(e: &Effect) -> Option<&PlayerRef> {
                match e {
                    Effect::AddMana { who, .. } => Some(who),
                    Effect::Seq(v) => v.iter().find_map(recipient),
                    Effect::PersistentMana(inner) | Effect::CombatMana(inner) => recipient(inner),
                    _ => None,
                }
            }
            let who = recipient(&t.body.effect).and_then(|w| g.eval_player(w, &ctx));
            if who != Some(p) {
                continue;
            }
            if let Some(extra) = production_units(g, &t.body.effect, &ctx) {
                out.extend(extra);
            }
        }
    }
    out
}

/// Mana abilities the player could activate right now to pay a cost.
///
/// Every activatable mana ability is listed, including several of one permanent: a land
/// with two basic land types has an intrinsic mana ability for each (CR 305.6), and a
/// payment may use either of them. Abilities that can't both be activated for one payment
/// are told apart by [`ManaSource::conflicts_with`].
pub fn mana_sources(g: &Game, p: PlayerId, reserve: Option<ObjectId>) -> Vec<ManaSource> {
    mana_sources_with(g, p, reserve, false)
}

/// [`mana_sources`]; with `reserve_may_tap` the reserved object's own mana abilities that
/// don't sacrifice it are still listed (see [`SpendContext::reserve_may_tap`]).
pub fn mana_sources_with(
    g: &Game,
    p: PlayerId,
    reserve: Option<ObjectId>,
    reserve_may_tap: bool,
) -> Vec<ManaSource> {
    sources_inner(g, p, reserve, reserve_may_tap, false, None, MAX_REPEATS)
}

/// The most activations of one repeatable mana ability listed when no particular cost is
/// being paid ([`mana_sources`], [`potential_mana_count`]).
const MAX_REPEATS: usize = 40;

/// Whether a mana ability's activation restriction depends only on the turn and step
/// ("Any player may activate this ability but only during their turn before the end
/// step"), which activating it can't change: such an ability can be activated again in the
/// same payment.
fn timing_only(c: &Condition) -> bool {
    use crate::oracle::patterns::activation_restrictions::{BEFORE_END_STEP, DRAW_STEP};
    match c {
        Condition::YourTurn | Condition::NotYourTurn | Condition::Phase(_) => true,
        Condition::Custom(n) => n == BEFORE_END_STEP || n == DRAW_STEP,
        Condition::And(v) | Condition::Or(v) => v.iter().all(timing_only),
        Condition::Not(c) => timing_only(c),
        _ => false,
    }
}

/// How many times the mana ability `a` of `o`, with total cost `total`, could be activated
/// in one payment, at most `max` (CR 605.3a, 118.3: as long as its cost can be paid; its
/// activations per turn or in all, CR 602.5b). Once for an ability whose cost taps or
/// sacrifices its permanent or includes mana (`plan_with_filter` plans those once), one
/// with an activation condition that paying could change, and one a keyword limits
/// (exhaust, CR 702.177a).
#[allow(clippy::too_many_arguments)]
fn repeat_bound(
    g: &Game,
    p: PlayerId,
    o: &crate::object::GameObject,
    a: &Ability,
    act: &ActivatedAbility,
    total: &Cost,
    takes: [(usize, usize); 2],
    max: usize,
) -> usize {
    let once = total.parts.iter().any(|c| {
        !matches!(
            c,
            CostPart::Sacrifice { .. }
                | CostPart::Exile { .. }
                | CostPart::Discard { .. }
                | CostPart::TapUntapped { .. }
                | CostPart::PayLife(_)
                | CostPart::RemoveCounters { .. }
                | CostPart::AddCounters { .. }
        )
    }) || total.mana.as_ref().is_some_and(|m| !m.is_zero())
        || act.condition.as_ref().is_some_and(|c| !timing_only(c))
        || crate::kw::exhaust::is_exhaust(a);
    if once {
        return 1;
    }
    let ctx = Ctx::new(Some(o.id), p);
    let mut n = max;
    // The objects it sacrifices, exiles or discards, and those it taps.
    for (pool, each) in takes {
        if each > 0 {
            n = n.min(pool / each);
        }
    }
    for part in &total.parts {
        match part {
            CostPart::RemoveCounters { kind, count } => {
                let each = g.eval_value(count, &ctx).max(0) as u32;
                if each > 0 {
                    n = n.min((o.counter(kind) / each) as usize);
                }
            }
            CostPart::PayLife(v) => {
                let each = g.eval_value(v, &ctx).max(0) as u32;
                if each > 0 {
                    n = n.min((payable_life(g, p) / each) as usize);
                }
            }
            _ => {}
        }
    }
    let left = |used: u32, max: i64| (max - used as i64).max(0) as usize;
    if let Some(max) = act.max_per_turn {
        let used = o.activations_this_turn.get(&a.uid).copied().unwrap_or(0);
        n = n.min(left(used, max as i64));
    }
    if let Some(v) = &act.max_per_turn_value {
        let used = o.activations_this_turn.get(&a.uid).copied().unwrap_or(0);
        n = n.min(left(used, g.eval_value(v, &ctx)));
    }
    if let Some(max) = act.max_total {
        let used = o.activations.get(&a.uid).copied().unwrap_or(0);
        n = n.min(left(used, max as i64));
    }
    n.max(1)
}

/// The variables through which a mana ability's effect refers to the objects its cost
/// took ("the sacrificed land", "the exiled creature", CR 400.7j).
const COST_OBJECT_VARS: [Var; 4] = [
    vars::SACRIFICED,
    crate::zones::COST_EXILED,
    crate::zones::COST_MOVED,
    crate::discard_rules::DISCARDED,
];

/// Whether a mana ability's effect refers to an object its cost took, so the mana it makes
/// depends on which one (Squandered Resources, Food Chain).
fn depends_on_cost_object(e: &Effect) -> bool {
    serde_json::to_string(e).is_ok_and(|j| {
        COST_OBJECT_VARS
            .iter()
            .any(|v| j.contains(&format!("{{\"Var\":{v}}}")))
    })
}

/// `ctx` as it would be once the cost took `o`, for planning the mana it makes.
fn bind_cost_object(ctx: &mut Ctx, o: ObjectId) {
    for v in COST_OBJECT_VARS {
        ctx.vars.insert(v, vec![Entity::Object(o)]);
    }
}

/// [`mana_sources_with`]; with `filters`, mana abilities that cost mana are listed too
/// (with [`ManaSource::mana`]); with `beginning`, only abilities that could be activated
/// while that ability is being activated ([`crate::kw::activation_allowed_during`]). A
/// mana ability that can be activated more than once in a payment is listed once per
/// activation, at most `repeats` times ([`repeat_bound`]).
fn sources_inner(
    g: &Game,
    p: PlayerId,
    reserve: Option<ObjectId>,
    reserve_may_tap: bool,
    filters: bool,
    beginning: Option<(ObjectId, u64)>,
    repeats: usize,
) -> Vec<ManaSource> {
    let mut out = Vec::new();
    let any_triggers = std::cell::LazyCell::new(|| any_triggered_mana_abilities(g));
    // A player casting a spell "if able" who chose to activate no mana abilities for it
    // (Wild Evocation's ruling, `cost_rules::agrees_to_activate_mana_abilities`).
    if g.special.pool_only == Some(p) {
        return out;
    }
    for o in g.permanents() {
        let reserved = Some(o.id) == reserve;
        if reserved && !reserve_may_tap {
            continue;
        }
        for a in &o.chars.abilities {
            let AbilityKind::Activated(act) = &a.kind else {
                continue;
            };
            if !act.is_mana_ability {
                continue;
            }
            if reserved
                && act
                    .cost
                    .parts
                    .iter()
                    .any(|c| matches!(c, CostPart::SacrificeSelf))
            {
                continue;
            }
            // CR 601.2g–h: what convoke or improvise tapped is tapped as the total cost is
            // paid, after mana abilities: it can't also have been sacrificed for mana.
            if g.paid_otherwise.contains(&o.id)
                && act.cost.parts.iter().any(|c| {
                    matches!(
                        c,
                        CostPart::SacrificeSelf | CostPart::ExileSelf | CostPart::ReturnSelfToHand
                    )
                })
            {
                continue;
            }
            // CR 602.5e: "Activate only as an instant" — never in the middle of a payment.
            if act.timing == ActivationTiming::AsInstant {
                continue;
            }
            if let Some(f) = &act.activator {
                if !g.player_filter_matches(f, p, &Ctx::new(Some(o.id), o.controller)) {
                    continue;
                }
            } else if o.controller != p
                && !act.any_player
                && !act.only_opponents
                && !crate::cast_rules::may_activate_others_mana_ability(g, p, o.id, a)
            {
                continue;
            }
            if act.only_opponents && !g.are_opponents(o.controller, p) {
                continue;
            }
            // "Its activated abilities can't be activated" covers mana abilities.
            if g.activation_prohibited(p, o.id, true)
                || !crate::kw::activation_allowed(g, p, o.id, a)
                || beginning
                    .is_some_and(|b| !crate::kw::activation_allowed_during(g, p, o.id, a, b))
            {
                continue;
            }
            // A player controlled by another may be restricted to lands' mana abilities
            // (CR 724.7).
            if !crate::player_control::mana_source_allowed(g, p, o.id) {
                continue;
            }
            // Only plan with abilities whose costs are simple to pay automatically.
            let mut rank = 0u8;
            let mut ok = true;
            let mut sac_pool = Vec::new();
            let mut sac_count = 0;
            let mut tap_pool = Vec::new();
            let mut tap_count = 0;
            let mut life = 0u32;
            // What convoke or improvise tapped for the spell being cast is tapped as its
            // total cost is paid, after the mana abilities are activated (CR 601.2g–h): no
            // mana ability's cost takes it first.
            let otherwise = |x: &ObjectId| g.paid_otherwise.contains(x);
            // The total cost, with the changes effects make to it ("Mana abilities of ~
            // cost an additional 1 life to activate", CR 601.2f, 602.2b).
            let total = g.ability_total_cost(p, o.id, a, act);
            for part in &total.parts {
                match part {
                    CostPart::Tap => {
                        if o.tapped
                            || (o.is_creature()
                                && o.summoning_sick
                                && !o.has_keyword(KeywordKind::Haste)
                                && !crate::as_though::as_though_haste(
                                    g,
                                    o.id,
                                    crate::as_though::HasteUse::Activate(p),
                                ))
                        {
                            ok = false;
                        }
                    }
                    CostPart::SacrificeSelf => {
                        // "Players can't ... sacrifice [permanents] to ... activate
                        // abilities" (see `rule_statics::payment`).
                        if crate::rule_statics::payment::forbids_sacrifice(
                            g,
                            p,
                            o.id,
                            Some(crate::rule_statics::payment::CostOf::ManaAbility),
                        ) {
                            ok = false;
                        }
                        rank = rank.max(3)
                    }
                    // "Sacrifice a Food", "Sacrifice a creature": other permanents the
                    // player controls, never the object the payment is for.
                    CostPart::Sacrifice { filter, count } if sac_pool.is_empty() => {
                        let ctx = Ctx::new(Some(o.id), p);
                        sac_count = g.eval_value(count, &ctx).max(0) as usize;
                        sac_pool = g
                            .objects_matching(filter, &ctx)
                            .into_iter()
                            .filter(|x| {
                                Some(*x) != reserve
                                    && !otherwise(x)
                                    && g.obj(*x).controller == p
                                    && !g.cant_be_sacrificed(*x)
                                    && !crate::rule_statics::payment::forbids_sacrifice(
                                        g,
                                        p,
                                        *x,
                                        Some(crate::rule_statics::payment::CostOf::ManaAbility),
                                    )
                            })
                            .collect();
                        if sac_count == 0 || sac_pool.len() < sac_count {
                            ok = false;
                        }
                        rank = rank.max(4);
                    }
                    // "{T}, Exile a card from your graveyard: Add one mana of any color."
                    // (Molt Tender): the cards it could exile, kept in the same pool as a
                    // sacrifice so one card pays only one cost (CR 118.3). Likewise
                    // "Exile a creature you control: Add ..." with the permanents it could
                    // exile (as a sacrifice is planned: a last resort), and "Exile a card
                    // from your hand: Add {B}{B} or {G}{G}." (Cadaverous Bloom).
                    CostPart::Exile {
                        filter,
                        zone: zone @ (ZoneKind::Graveyard | ZoneKind::Battlefield | ZoneKind::Hand),
                        count,
                    } if sac_pool.is_empty() => {
                        let ctx = Ctx::new(Some(o.id), p);
                        sac_count = g.eval_value(count, &ctx).max(0) as usize;
                        sac_pool = g
                            .exile_cost_cards(p, *zone, filter, &ctx)
                            .into_iter()
                            .filter(|c| {
                                Some(*c) != reserve
                                    && !otherwise(c)
                                    && crate::draw_rules::usable_for_cost(g, *c, filter, &ctx)
                            })
                            .collect();
                        if sac_count == 0 || sac_pool.len() < sac_count {
                            ok = false;
                        }
                        rank = rank.max(4);
                    }
                    // "Discard a card: Add {B}." (Skirge Familiar): the cards in hand it
                    // could discard, in the same pool as a sacrifice or exile (CR 118.3);
                    // as a last resort, like a sacrifice. Which card is discarded is the
                    // player's choice as the cost is paid (`pay_cost_part`). Not a random
                    // discard: which card it takes can't be planned.
                    CostPart::Discard {
                        filter,
                        count,
                        random: false,
                    } if sac_pool.is_empty() => {
                        let ctx = Ctx::new(Some(o.id), p);
                        sac_count = g.eval_value(count, &ctx).max(0) as usize;
                        sac_pool = g
                            .player(p)
                            .hand
                            .iter()
                            .copied()
                            .filter(|c| {
                                Some(*c) != reserve
                                    && crate::draw_rules::usable_for_cost(g, *c, filter, &ctx)
                            })
                            .collect();
                        if sac_count == 0 || sac_pool.len() < sac_count {
                            ok = false;
                        }
                        rank = rank.max(4);
                    }
                    // "Tap two untapped Elves you control: Add one mana of any color."
                    // (Birchlore Rangers): the untapped permanents it could tap, the
                    // permanent with the ability among them, summoning sick or not (CR
                    // 302.6 is about {T} only; Heritage Druid's ruling). Not the object
                    // the payment is for. Tapping is planned after the permanents' own
                    // tapping for mana, before sacrificing.
                    CostPart::TapUntapped { filter, count }
                        if tap_pool.is_empty()
                            && !crate::casting::filter_names_other_controller(filter) =>
                    {
                        let ctx = Ctx::new(Some(o.id), p);
                        tap_count = g.eval_value(count, &ctx).max(0) as usize;
                        tap_pool = g
                            .objects_matching(filter, &ctx)
                            .into_iter()
                            .filter(|x| {
                                let ob = g.obj(*x);
                                Some(*x) != reserve
                                    && ob.controller == p
                                    && !ob.tapped
                                    && ob.zone == Zone::Battlefield
                            })
                            .collect();
                        if tap_count == 0 || tap_pool.len() < tap_count {
                            ok = false;
                        }
                        rank = rank.max(2);
                    }
                    CostPart::PayLife(v) => {
                        let n = g.eval_value(v, &Ctx::new(Some(o.id), p)).max(0) as u32;
                        let mut c = Ctx::new(Some(o.id), p);
                        c.cost_of = Some(crate::rule_statics::payment::CostOf::ManaAbility);
                        if !g.may_pay_life_for_cost(p, n, &c) {
                            ok = false;
                        }
                        life += n;
                        rank = rank.max(2);
                    }
                    CostPart::RemoveCounters { kind, count } => {
                        let n = g.eval_value(count, &Ctx::new(Some(o.id), p)).max(0) as u32;
                        if o.counter(kind) < n {
                            ok = false;
                        }
                        rank = rank.max(2);
                    }
                    // "Put a -0/-1 counter on this creature: Add {G}." (Wall of Roots): it
                    // shrinks the permanent, so it's used after cheaper sources.
                    CostPart::AddCounters { .. } => rank = rank.max(3),
                    _ => ok = false,
                }
            }
            // Mana abilities that cost mana (filters) are planned only as a last resort, and
            // not with X in their cost.
            let filter_cost = total.mana.clone().filter(|m| !m.is_zero());
            if filter_cost.as_ref().is_some_and(|m| !filters || m.has_x()) {
                ok = false;
            }
            if let Some(c) = &act.condition {
                if !g.eval_cond(c, &Ctx::new(Some(o.id), p)) {
                    ok = false;
                }
            }
            if let Some(max) = act.max_per_turn {
                if o.activations_this_turn.get(&a.uid).copied().unwrap_or(0) >= max {
                    ok = false;
                }
            }
            if let Some(v) = &act.max_per_turn_value {
                let max = g.eval_value(v, &Ctx::new(Some(o.id), p));
                if o.activations_this_turn.get(&a.uid).copied().unwrap_or(0) as i64 >= max {
                    ok = false;
                }
            }
            if let Some(max) = act.max_total {
                if o.activations.get(&a.uid).copied().unwrap_or(0) >= max {
                    ok = false;
                }
            }
            // Restrictions keywords add ("Activate only once", CR 702.177a).
            if !crate::kw::activation_allowed(g, p, o.id, a) {
                ok = false;
            }
            if !ok {
                continue;
            }
            let mut ctx = Ctx::new(Some(o.id), p);
            ctx.link = a.link;
            if let Some(units) = production_units(g, &act.body.effect, &ctx) {
                // "Add three mana of any one color.": the first units are of one type, as
                // long as no replacement effect changed them (CR 106.12b).
                let one = one_type_units(g, &act.body.effect, &ctx).min(units.len());
                let one_kind: Vec<Vec<ManaType>> = units[..one].to_vec();
                let one_type = |units: &[Vec<ManaType>]| {
                    if units.len() >= one && units[..one] == one_kind[..] {
                        one
                    } else {
                        0
                    }
                };
                let alternatives = if act.cost.has_tap() && !units.is_empty() {
                    // CR 106.12b: replacement effects that apply when it's tapped for mana
                    // change what it makes ("it produces {B} instead").
                    replaced_units(g, o.id, units)
                        .into_iter()
                        // CR 605.4a: triggered mana abilities that trigger on tapping it
                        // for mana add their mana right away, so they help pay too.
                        .flat_map(|units| {
                            let one = one_type(&units);
                            with_triggered_mana(g, p, o.id, units, one, *any_triggers)
                        })
                        .collect()
                } else {
                    vec![units]
                };
                if o.is_creature() {
                    rank = rank.max(1);
                }
                let uses = if alternatives.len() == 1 {
                    repeat_bound(
                        g,
                        p,
                        o,
                        a,
                        act,
                        &total,
                        [(sac_pool.len(), sac_count), (tap_pool.len(), tap_count)],
                        repeats,
                    )
                } else {
                    1
                };
                let source = |units: Vec<Vec<ManaType>>, repeat: u32| ManaSource {
                    obj: o.id,
                    ability: a.clone(),
                    one_type: one_type(&units),
                    units,
                    cost_rank: rank,
                    sac_pool: sac_pool.clone(),
                    sac_count,
                    tap_pool: tap_pool.clone(),
                    tap_count,
                    exact: false,
                    offer: None,
                    life,
                    damage: self_damage(g, p, &act.body.effect, &ctx),
                    mana: filter_cost.clone(),
                    cost_pool: Vec::new(),
                    repeat,
                    delved: false,
                };
                // Mana that depends on the object the cost takes ("any type the sacrificed
                // land could produce", "X mana ..., where X is 1 plus the exiled creature's
                // mana value"): one activation per object it could take, each planned to
                // take that object (CR 106.7; 605.3a, 118.3: as often as the cost can be
                // paid). Not for an ability limited to fewer activations than that, whose
                // activations would then have to conflict.
                let one_each = sac_count == 1
                    && tap_count == 0
                    && filter_cost.is_none()
                    && alternatives.len() == 1
                    && depends_on_cost_object(&act.body.effect)
                    && (act.cost.has_tap()
                        || repeat_bound(
                            g,
                            p,
                            o,
                            a,
                            act,
                            &total,
                            [(sac_pool.len(), 1), (0, 0)],
                            MAX_REPEATS,
                        ) >= sac_pool.len().min(MAX_REPEATS));
                if one_each {
                    for c in sac_pool.iter().copied().take(MAX_REPEATS) {
                        let mut cx = ctx.clone();
                        bind_cost_object(&mut cx, c);
                        let units = production_units(g, &act.body.effect, &cx).unwrap_or_default();
                        if units.is_empty() {
                            continue;
                        }
                        let mut s = source(units, 0);
                        // As many of one type as that object gives (Food Chain).
                        s.one_type = one_type_units(g, &act.body.effect, &cx).min(s.units.len());
                        s.sac_pool = vec![c];
                        s.exact = true;
                        out.push(s);
                    }
                    continue;
                }
                // Alternatives of one ability tap the permanent, so they conflict: only
                // one of them is used.
                for units in alternatives.into_iter().filter(|u| !u.is_empty()) {
                    for repeat in 0..uses as u32 {
                        out.push(source(units.clone(), repeat));
                    }
                }
            }
        }
    }
    out.extend(offer_sources(g, p));
    // How many types of mana each permanent's abilities could make between them.
    let mut flex: Vec<(ObjectId, Vec<ManaType>)> = Vec::new();
    for s in &out {
        let i = match flex.iter().position(|(o, _)| *o == s.obj) {
            Some(i) => i,
            None => {
                flex.push((s.obj, Vec::new()));
                flex.len() - 1
            }
        };
        for t in s.units.iter().flatten() {
            if !flex[i].1.contains(t) {
                flex[i].1.push(*t);
            }
        }
    }
    let flex_of = |o: ObjectId| {
        flex.iter()
            .find(|(x, _)| *x == o)
            .map_or(0, |(_, types)| types.len())
    };
    // Prefer cheap, less flexible sources first: among equally cheap abilities, those of
    // permanents that make fewer types of mana, so a payment of {R} taps a Mountain
    // rather than a Volcanic Island and keeps the island's {U} available.
    out.sort_by_cached_key(|s| {
        (
            s.cost_rank,
            s.units.iter().map(|u| u.len()).sum::<usize>(),
            flex_of(s.obj),
            s.obj,
        )
    });
    out
}

/// The most uses of one special action planned for a payment.
const MAX_OFFER_USES: u32 = 99;

/// Uses of special actions that add mana and may be taken any time `p` could activate a
/// mana ability ("Until end of turn, any time you could activate a mana ability, you may
/// pay 1 life. If you do, add {C}.", CR 605.3a, 116.2c): one source per use, as many as
/// `p`'s life total pays for (CR 119.4). Each use is taken as the payment is made, like
/// activating a mana ability (CR 601.2g).
fn offer_sources(g: &Game, p: PlayerId) -> Vec<ManaSource> {
    let mut out = Vec::new();
    let life = payable_life(g, p);
    for (id, ctx, life_each, effect) in crate::special_actions::mana_offers(g, p) {
        let Some(obj) = ctx.source else {
            continue;
        };
        // Mana restricted in how it's spent isn't planned for.
        if effect_restriction(&effect).is_some() {
            continue;
        }
        let Some(units) = production_units(g, &effect, &ctx).filter(|u| !u.is_empty()) else {
            continue;
        };
        let uses = match life_each {
            0 => MAX_OFFER_USES,
            n => (life / n).min(MAX_OFFER_USES),
        };
        let ability = AbilityDef::new(
            AbilityKind::Spell(SpellAbility {
                body: Body {
                    targets: Vec::new(),
                    effect,
                    modal: None,
                },
            }),
            "",
        );
        for _ in 0..uses {
            out.push(ManaSource {
                obj,
                ability: ability.clone(),
                units: units.clone(),
                one_type: 0,
                // After everything that doesn't cost life.
                cost_rank: 5,
                sac_pool: Vec::new(),
                sac_count: 0,
                tap_pool: Vec::new(),
                tap_count: 0,
                exact: false,
                offer: Some(id),
                life: life_each,
                damage: 0,
                mana: None,
                cost_pool: Vec::new(),
                repeat: 0,
                delved: false,
            });
        }
    }
    out
}

impl ManaSource {
    /// Whether activating this ability taps its permanent.
    pub fn taps(&self) -> bool {
        matches!(&self.ability.kind, AbilityKind::Activated(a) if a.cost.has_tap())
    }

    /// Whether activating this ability sacrifices its permanent.
    pub fn sacrifices(&self) -> bool {
        matches!(&self.ability.kind, AbilityKind::Activated(a)
            if a.cost.parts.iter().any(|p| matches!(p, CostPart::SacrificeSelf)))
    }

    /// Whether this source and `other` (a different source: another ability, or another
    /// way the same ability's mana can turn out) can't both be used for one payment: they
    /// belong to the same permanent and both tap it, or both sacrifice it. A tapped
    /// permanent can't be tapped to pay a cost (CR 118.3), so a Volcanic Island pays either
    /// {U} or {R}, not both.
    pub fn conflicts_with(&self, other: &ManaSource) -> bool {
        self.conflicts_on_object(other) || self.sacrifices_too_much_with(other)
    }

    /// Whether this source and `other` belong to the same permanent and both tap it, or
    /// both sacrifice it.
    fn conflicts_on_object(&self, other: &ManaSource) -> bool {
        self.obj == other.obj
            && ((self.taps() && other.taps()) || (self.sacrifices() && other.sacrifices()))
    }

    /// What its activation does to objects, for [`match_sacrifices`].
    fn sac_info(&self) -> SacInfo {
        SacInfo {
            obj: self.obj,
            pool: self.sac_pool.clone(),
            count: self.sac_count,
            self_sac: self.sacrifices(),
            offer: self.offer.is_some(),
            tap_pool: self.tap_pool.clone(),
            tap_count: self.tap_count,
            taps_self: self.taps(),
            exact: self.exact,
        }
    }

    /// Whether this source and `other` both sacrifice other permanents and there aren't
    /// enough of them for both: one permanent pays only one cost.
    fn sacrifices_too_much_with(&self, other: &ManaSource) -> bool {
        if self.sac_count == 0 || other.sac_count == 0 {
            return false;
        }
        let mut both = self.sac_pool.clone();
        both.extend(other.sac_pool.iter().filter(|o| !self.sac_pool.contains(o)));
        both.len() < self.sac_count + other.sac_count
    }
}

/// One planned activation of a mana ability, as far as the objects its cost sacrifices or
/// exiles go (see [`match_sacrifices`]).
#[derive(Clone, Debug)]
struct SacInfo {
    /// The permanent whose ability it is (or the source of a special action).
    obj: ObjectId,
    /// The objects its cost could sacrifice or exile, and how many it takes.
    pool: Vec<ObjectId>,
    count: usize,
    /// Its cost sacrifices its own permanent.
    self_sac: bool,
    /// A use of a special action (`ManaSource::offer`), or another part of the cost being
    /// paid ([`CostNeed`]): it doesn't need its source.
    offer: bool,
    /// The untapped permanents its cost could tap ("Tap two untapped Elves you control"),
    /// and how many it taps.
    tap_pool: Vec<ObjectId>,
    tap_count: usize,
    /// Its cost taps its own permanent ({T}).
    taps_self: bool,
    /// It must take the one object in `pool` ([`ManaSource::exact`]).
    exact: bool,
}

impl SacInfo {
    /// How many objects its cost takes, sacrificed, exiled, discarded or tapped.
    fn takes(&self) -> usize {
        self.count + self.tap_count
    }

    /// The objects another part of the cost being paid takes, as the last activation.
    fn of_need(n: &CostNeed) -> Self {
        let (pool, count, tap_pool, tap_count) = if n.taps {
            (Vec::new(), 0, n.pool.clone(), n.count)
        } else {
            (n.pool.clone(), n.count, Vec::new(), 0)
        };
        SacInfo {
            obj: ObjectId(u32::MAX),
            pool,
            count,
            self_sac: false,
            offer: true,
            tap_pool,
            tap_count,
            taps_self: false,
            exact: false,
        }
    }
}

/// What the other parts of the cost being paid take ([`SpendContext::cost_needs`]), as
/// activations after all the mana abilities (CR 601.2g–h).
fn need_infos(spend: &SpendContext) -> Vec<SacInfo> {
    spend.cost_needs.iter().map(SacInfo::of_need).collect()
}

/// Whether there are different objects for all of `needs` (CR 118.3).
pub(crate) fn needs_met(needs: &[CostNeed]) -> bool {
    let infos: Vec<SacInfo> = needs.iter().map(SacInfo::of_need).collect();
    match_sacrifices(&infos, None).is_some()
}

/// Matches what the activations `acts` (in the order they're activated) sacrifice, exile,
/// discard or tap to distinct objects (one object pays only one cost, CR 118.3; it's then a
/// new object, CR 400.7, or tapped: "a permanent that's already tapped can't be tapped to
/// pay a cost"): never a permanent one of them sacrifices as itself, and a permanent one of
/// them needs (its own ability, tapping it) only once its last such activation is under
/// way, so Skirk Prospector is sacrificed to its own ability last (its ruling). A cost that
/// taps other permanents never taps one whose own ability taps or sacrifices it. One
/// object pays for only one of them, also where it could be tapped for one and then
/// sacrificed for a later one (the matching doesn't try that). With `fixed`, the first
/// activation's cost takes that object. Returns the objects matched to each activation, or
/// `None` if there's no such matching.
fn match_sacrifices(acts: &[SacInfo], fixed: Option<ObjectId>) -> Option<Vec<Vec<ObjectId>>> {
    // One slot per object an activation takes: (activation, its candidates).
    let mut slots: Vec<(usize, Vec<ObjectId>)> = Vec::new();
    for (i, a) in acts.iter().enumerate() {
        if a.takes() == 0 {
            continue;
        }
        let removed = a.pool.iter().copied().filter(|o| {
            acts.iter()
                .enumerate()
                .all(|(j, b)| b.obj != *o || b.offer || (!b.self_sac && j <= i))
        });
        let tapped = a.tap_pool.iter().copied().filter(|o| {
            acts.iter()
                .all(|b| b.obj != *o || b.offer || (!b.self_sac && !b.taps_self))
        });
        let kinds = [
            (a.count, removed.collect::<Vec<ObjectId>>()),
            (a.tap_count, tapped.collect()),
        ];
        let mut first = true;
        for (count, cands) in kinds {
            for _ in 0..count {
                let cands = match fixed {
                    Some(f) if i == 0 && first => {
                        if !cands.contains(&f) {
                            return None;
                        }
                        vec![f]
                    }
                    Some(f) => cands.iter().copied().filter(|o| *o != f).collect(),
                    None => cands.clone(),
                };
                first = false;
                if cands.is_empty() {
                    return None;
                }
                slots.push((i, cands));
            }
        }
    }
    if slots.is_empty() {
        return Some(vec![Vec::new(); acts.len()]);
    }
    // Kuhn's augmenting paths.
    let mut owner: Vec<(ObjectId, usize)> = Vec::new();
    fn augment(
        s: usize,
        slots: &[(usize, Vec<ObjectId>)],
        owner: &mut Vec<(ObjectId, usize)>,
        seen: &mut Vec<ObjectId>,
    ) -> bool {
        for &o in &slots[s].1 {
            if seen.contains(&o) {
                continue;
            }
            seen.push(o);
            match owner.iter().position(|(x, _)| *x == o) {
                None => {
                    owner.push((o, s));
                    return true;
                }
                Some(i) => {
                    let prev = owner[i].1;
                    if augment(prev, slots, owner, seen) {
                        let i = owner.iter().position(|(x, _)| *x == o).unwrap_or(i);
                        owner[i].1 = s;
                        return true;
                    }
                }
            }
        }
        false
    }
    for s in 0..slots.len() {
        if !augment(s, &slots, &mut owner, &mut Vec::new()) {
            return None;
        }
    }
    let mut out = vec![Vec::new(); acts.len()];
    for (o, s) in owner {
        out[slots[s].0].push(o);
    }
    Some(out)
}

/// Number of mana units the player could produce (pool excluded).
pub fn potential_mana_count(g: &Game, p: PlayerId, reserve: Option<ObjectId>) -> u32 {
    let sources = mana_sources(g, p, reserve);
    let units: Vec<Unit> = sources
        .iter()
        .enumerate()
        .flat_map(|(si, s)| {
            s.units.iter().map(move |u| Unit {
                types: u.clone(),
                made: u.iter().map(|t| (*t, vec![*t])).collect(),
                snow: false,
                source: Some(si),
                pool_index: None,
                restriction_ok: true,
                generic_ok: true,
                one_type: false,
                card: None,
            })
        })
        .collect();
    let life = payable_life(g, p);
    Planner::new(&[], &units, &sources, life, Vec::new()).capacity(&|_| true) as u32
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Req {
    /// Not mana but the card of a permanent sacrificed for its own mana, which another part
    /// of the cost exiles from the graveyard (by its place in [`FedToDelve::needed`]).
    Card(usize),
    Colored(Color),
    Colorless,
    Snow,
    Generic,
    /// One generic mana that X represents, which only mana of these colors may pay
    /// ([`XSpend`]).
    XOf(ColorSet),
    Hybrid(Color, Color),
    TwoHybrid(Color),
    ColorlessHybrid(Color),
    Phyrexian(Color),
    PhyrexianHybrid(Color, Color),
    /// One mana of any type or 2 life ([`ManaSymbol::PhyrexianAny`]).
    PhyrexianAny,
    /// One mana of any type, or the life an effect lets the payer pay for mana of one of
    /// these colors ([`ManaSymbol::AnyType`]).
    AnyType(Color, Option<Color>),
}

impl Req {
    /// Whether the symbol can only be paid with a unit of mana ({2/C} can be paid with two
    /// generic mana instead, Phyrexian symbols with life, and so can symbols an effect lets
    /// the payer pay with life).
    fn needs_one_unit(self, life_for: &[(Color, u32)]) -> bool {
        !matches!(
            self,
            Req::TwoHybrid(_)
                | Req::Phyrexian(_)
                | Req::PhyrexianHybrid(..)
                | Req::PhyrexianAny
                | Req::AnyType(..)
        ) && self.life(life_for).is_none()
    }

    /// The types of mana that can pay the symbol, as a set of [`type_bit`]s, if it can only
    /// be paid with one unit of mana of particular types.
    fn type_mask(self, life_for: &[(Color, u32)]) -> Option<u8> {
        let c = |x: Color| type_bit(ManaType::from_color(x));
        if self.life(life_for).is_some() {
            return None;
        }
        match self {
            Req::Colored(x) => Some(c(x)),
            Req::Colorless => Some(type_bit(ManaType::C)),
            Req::Hybrid(x, y) => Some(c(x) | c(y)),
            Req::ColorlessHybrid(x) => Some(type_bit(ManaType::C) | c(x)),
            Req::XOf(colors) => Some(
                Color::ALL
                    .iter()
                    .filter(|x| colors.contains(**x))
                    .fold(0, |m, x| m | c(*x)),
            ),
            _ => None,
        }
    }

    /// The life that may pay the symbol instead of mana: 2 for a Phyrexian symbol
    /// (CR 107.4f), or what an effect lets the payer pay for a symbol of (or with a half
    /// of) a color, never for generic mana (see `payment_rules.rs`).
    fn life(self, life_for: &[(Color, u32)]) -> Option<u32> {
        let of = |c: Color| life_for.iter().find(|(x, _)| *x == c).map(|(_, n)| *n);
        match self {
            Req::Phyrexian(_) | Req::PhyrexianHybrid(..) | Req::PhyrexianAny => Some(2),
            Req::Colored(c) | Req::TwoHybrid(c) | Req::ColorlessHybrid(c) => of(c),
            Req::Hybrid(a, b) | Req::AnyType(a, Some(b)) => match (of(a), of(b)) {
                (Some(x), Some(y)) => Some(x.min(y)),
                (x, y) => x.or(y),
            },
            Req::AnyType(c, None) => of(c),
            Req::Card(_) | Req::Colorless | Req::Snow | Req::Generic | Req::XOf(_) => None,
        }
    }
}

/// A set of mana types as bits.
fn type_bit(t: ManaType) -> u8 {
    1 << (t as u8)
}

fn expand(cost: &ManaCost, x: Option<XSpend>) -> Option<Vec<Req>> {
    let mut v = Vec::new();
    for s in &cost.symbols {
        match *s {
            ManaSymbol::Generic(n) => v.extend(std::iter::repeat_n(Req::Generic, n as usize)),
            ManaSymbol::Colored(c) => v.push(Req::Colored(c)),
            ManaSymbol::Colorless => v.push(Req::Colorless),
            ManaSymbol::Snow => v.push(Req::Snow),
            ManaSymbol::Hybrid(a, b) => v.push(Req::Hybrid(a, b)),
            ManaSymbol::TwoHybrid(c) => v.push(Req::TwoHybrid(c)),
            ManaSymbol::ColorlessHybrid(c) => v.push(Req::ColorlessHybrid(c)),
            ManaSymbol::Phyrexian(c) => v.push(Req::Phyrexian(c)),
            ManaSymbol::PhyrexianHybrid(a, b) => v.push(Req::PhyrexianHybrid(a, b)),
            ManaSymbol::PhyrexianAny(..) => v.push(Req::PhyrexianAny),
            ManaSymbol::AnyType(a, b) => v.push(Req::AnyType(a, b)),
            // One mana of any type (no life pays it).
            ManaSymbol::AnyTypeColorless => v.push(Req::Generic),
            ManaSymbol::X | ManaSymbol::Y | ManaSymbol::Z | ManaSymbol::Half(_) => {}
            ManaSymbol::Infinity => return None,
        }
    }
    if let Some(x) = x {
        // The generic mana X represents (as much of it as is left to pay).
        let n = x.amount.min(cost.generic_amount()) as usize;
        let mut left = n;
        v.retain(|r| {
            if left > 0 && matches!(r, Req::Generic) {
                left -= 1;
                false
            } else {
                true
            }
        });
        v.extend(std::iter::repeat_n(Req::XOf(x.colors), n));
    }
    // Generic symbols come last: once only they remain, any usable unit pays each.
    v.sort_by_key(|r| match r {
        Req::Card(_) | Req::Colored(_) | Req::Colorless => 0,
        Req::Hybrid(..) | Req::ColorlessHybrid(_) => 1,
        Req::Snow | Req::XOf(_) => 2,
        Req::TwoHybrid(_)
        | Req::Phyrexian(_)
        | Req::PhyrexianHybrid(..)
        | Req::PhyrexianAny
        | Req::AnyType(..) => 3,
        Req::Generic => 4,
    });
    Some(v)
}

impl Unit {
    /// The type to make this unit as so that it may be spent as `t` (CR 609.4b): `t` itself
    /// if it can be made as `t` and spent so, otherwise the first type it could be made as
    /// that may be spent as `t`. Mana is spent as though it were another type only where
    /// it has to be: 609.4b doesn't change what mana was actually spent, and a spell can
    /// tell the difference (Celestial Dawn's ruling; Firespout's "if {R} was spent").
    fn made_as(&self, t: ManaType) -> ManaType {
        if self
            .made
            .iter()
            .any(|(k, spent)| *k == t && spent.contains(&t))
        {
            return t;
        }
        self.made
            .iter()
            .find(|(_, spent)| spent.contains(&t))
            .map_or(t, |(k, _)| *k)
    }
}

/// Whether two units of mana are alike for the planner (all but where they come from).
fn same_unit(a: &Unit, b: &Unit) -> bool {
    a.types == b.types
        && a.made == b.made
        && a.snow == b.snow
        && a.restriction_ok == b.restriction_ok
        && a.generic_ok == b.generic_ok
        && a.one_type == b.one_type
        && a.card == b.card
}

/// A unit of mana available for planning: from the pool or from a source.
#[derive(Clone, Debug)]
struct Unit {
    types: Vec<ManaType>,
    /// Each type of mana it could be made as, with the types that mana may be spent as
    /// (CR 609.4b): their union is `types`.
    made: Vec<(ManaType, Vec<ManaType>)>,
    snow: bool,
    /// Index into sources, or None for pool mana (with pool index).
    source: Option<usize>,
    pool_index: Option<usize>,
    restriction_ok: bool,
    /// It may pay generic mana ([`ManaRestriction::NotGeneric`]).
    generic_ok: bool,
    /// It's one of its source's units of one type ([`ManaSource::one_type`]): they pay
    /// only as one type between them.
    one_type: bool,
    /// Not mana but the card of the permanent its source sacrifices, exiled for delve or
    /// for another part of the cost ([`SpendContext::fed`]): it has no type and pays only for
    /// what [`CardUse`] says.
    card: Option<CardUse>,
}

/// What the card of a permanent sacrificed for its own mana may pay: a generic mana (delve),
/// and [`Req::Card`]s, by their number.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CardUse {
    delve: bool,
    parts: Vec<usize>,
}

/// Plans which sources to activate. Returns (source index, chosen types per unit) for
/// each source to activate, or None if the cost can't be paid.
pub fn plan_payment(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Vec<(ManaSource, Vec<ManaType>)>> {
    let mut reqs: Vec<Req> = Vec::new();
    for (i, (_, n)) in spend.fed.needed.iter().enumerate() {
        reqs.extend(std::iter::repeat_n(Req::Card(i), *n));
    }
    reqs.extend(expand(cost, spend.x_spend)?);
    // No mana may be spent: neither the pool's nor any mana ability's (only life pays).
    if spend.no_mana {
        return solve_payment(g, p, &reqs, spend, &[], &[]).map(|x| x.0);
    }
    let repeats = units_needed(&reqs);
    let sources = sources_inner(
        g,
        p,
        reserve,
        spend.reserve_may_tap,
        false,
        spend.beginning,
        repeats,
    );
    if let Some((plan, _)) = solve_payment(g, p, &reqs, spend, &sources, &[]) {
        return Some(fewer_objects(g, p, &reqs, spend, sources, plan));
    }
    plan_with_filter(g, p, &reqs, spend, reserve, &sources)
}

/// How many objects a plan's activations take (sacrifice, exile, discard or tap), their own
/// permanents sacrificed included.
fn objects_taken(plan: &[(ManaSource, Vec<ManaType>)]) -> usize {
    plan.iter()
        .map(|(s, _)| s.sac_count + s.tap_count + s.sacrifices() as usize)
        .sum()
}

/// `plan`, with activations listed once per object they could take ([`ManaSource::exact`])
/// left out one at a time while the rest of the sources still pay and take fewer objects:
/// the planner prefers the sources that make the least mana, so Food Chain would exile a
/// Memnite (one mana) and then a Grizzly Bears (three) for {2}{G}, where the Bears alone
/// pays.
fn fewer_objects(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    mut sources: Vec<ManaSource>,
    mut plan: Vec<(ManaSource, Vec<ManaType>)>,
) -> Vec<(ManaSource, Vec<ManaType>)> {
    let same = |a: &ManaSource, b: &ManaSource| {
        a.exact
            && b.exact
            && a.obj == b.obj
            && a.ability.uid == b.ability.uid
            && a.sac_pool == b.sac_pool
    };
    'improve: loop {
        let exact: Vec<ManaSource> = plan
            .iter()
            .filter(|(s, _)| s.exact)
            .map(|(s, _)| s.clone())
            .collect();
        if exact.len() < 2 {
            return plan;
        }
        for drop in exact {
            let without: Vec<ManaSource> = sources
                .iter()
                .filter(|s| !same(s, &drop))
                .cloned()
                .collect();
            if let Some((alt, _)) = solve_payment(g, p, reqs, spend, &without, &[]) {
                if objects_taken(&alt) < objects_taken(&plan) {
                    plan = alt;
                    sources = without;
                    continue 'improve;
                }
            }
        }
        return plan;
    }
}

/// The most units of mana a payment of `reqs` can take: one per symbol, two for a {2/W}
/// paid with generic mana. Each activation of a mana ability that's planned adds at least
/// one, so no ability is planned more often than this.
fn units_needed(reqs: &[Req]) -> usize {
    reqs.iter()
        .map(|r| if matches!(r, Req::TwoHybrid(_)) { 2 } else { 1 })
        .sum::<usize>()
        .max(1)
}

/// The most mana abilities that cost mana tried for one payment.
const MAX_FILTERS: usize = 8;

/// The most ways to pay such an ability's own cost tried for one payment.
const MAX_FILTER_PAYMENTS: usize = 32;

/// CR 605.3a, 601.2g: a mana ability that costs mana (a filter: "{1}, {T}: Add {B}{G}",
/// Loot's "Exhaust — {G}, {T}: Add three mana of any one color") may be activated while a
/// cost is paid, its own mana cost paid first with other mana. Planned only when the cost
/// can't be paid without one, and with one such ability per payment: the plan activates
/// the sources paying the filter's cost, then the filter, then the rest. The two parts are
/// planned one after the other, the filter's cost with other permanents' mana when the rest
/// can't be paid without what it took: an Izzet Signet's {1} for Mantis Rider ({U}{R}{W})
/// comes from Llanowar Elves rather than from the Tundra the {W} needs.
fn plan_with_filter(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    sources: &[ManaSource],
) -> Option<Vec<(ManaSource, Vec<ManaType>)>> {
    // Cheap test first: does the player control any mana ability with a mana cost?
    let any = g.permanents().any(|o| {
        o.controller == p
            && o.chars.abilities.iter().any(|a| {
                matches!(&a.kind, AbilityKind::Activated(act)
                if act.is_mana_ability && act.cost.mana.as_ref().is_some_and(|m| !m.is_zero()))
            })
    });
    if !any {
        return None;
    }
    let filters: Vec<ManaSource> = sources_inner(
        g,
        p,
        reserve,
        spend.reserve_may_tap,
        true,
        spend.beginning,
        units_needed(reqs),
    )
    .into_iter()
    .filter(|s| s.mana.is_some())
    .take(MAX_FILTERS)
    .collect();
    let same = |a: &ManaSource, b: &ManaSource| a.obj == b.obj && a.ability.uid == b.ability.uid;
    for f in &filters {
        let Some(f_reqs) = f.mana.as_ref().and_then(|m| expand(m, None)) else {
            continue;
        };
        // Its own cost: paid by other sources (not ones it conflicts with), as the cost of
        // a mana ability.
        let others: Vec<ManaSource> = sources
            .iter()
            .filter(|s| !s.conflicts_with(f))
            .cloned()
            .collect();
        let mut fs = f.clone();
        fs.mana = None;
        // Whatever pays the filter's cost, no more than this is there for the rest.
        let mut all = others.clone();
        all.push(fs.clone());
        if solve_payment(g, p, reqs, spend, &all, &[]).is_none() {
            continue;
        }
        let f_spend = SpendContext {
            is_ability: true,
            source: Some(f.obj),
            check_only: spend.check_only,
            cost_of: Some(crate::rule_statics::payment::CostOf::ManaAbility),
            ..Default::default()
        };
        let makes = |o: ObjectId| others.iter().filter(move |s| s.obj == o).map(|s| &s.units);
        let name = |o: ObjectId| &g.obj(o).chars.name;
        let alike = |a: ObjectId, b: ObjectId| name(a) == name(b) && makes(a).eq(makes(b));
        // Its cost is paid with other sources' mana if possible, keeping the pool's mana
        // for the rest of the cost; otherwise with the pool's mana too.
        let all_pool: Vec<usize> = (0..g.player(p).mana_pool.mana.len()).collect();
        let mut pools_kept = vec![all_pool, Vec::new()];
        pools_kept.dedup();
        for keep_pool in pools_kept {
            // What's kept for the rest of the cost, permanents and mana in the pool: each
            // try that leaves the rest unpayable adds one of those that paid the filter's
            // cost (for a cost of one mana, with all permanents like it).
            let mut tries = vec![(Vec::new(), keep_pool)];
            let mut next = 0;
            while next < tries.len().min(MAX_FILTER_PAYMENTS) {
                let (kept, kept_pool) = tries[next].clone();
                next += 1;
                let left = |s: &&ManaSource| !kept.contains(&s.obj);
                let left: Vec<ManaSource> = others.iter().filter(left).cloned().collect();
                let paid = solve_payment(g, p, &f_reqs, &f_spend, &left, &kept_pool);
                let Some((first, pool_used)) = paid else {
                    continue;
                };
                let mut keep = |mut kept: Vec<ObjectId>, mut kept_pool: Vec<usize>| {
                    kept.sort();
                    kept.dedup();
                    kept_pool.sort();
                    if !tries.contains(&(kept.clone(), kept_pool.clone())) {
                        tries.push((kept, kept_pool));
                    }
                };
                for (s, _) in &first {
                    let mut more = kept.clone();
                    more.push(s.obj);
                    if f_reqs.len() == 1 {
                        more.extend(left.iter().map(|x| x.obj).filter(|o| alike(*o, s.obj)));
                    }
                    keep(more, kept_pool.clone());
                }
                for m in &pool_used {
                    keep(kept.clone(), [kept_pool.as_slice(), &[*m]].concat());
                }
                // The rest of the cost: the filter's mana, the pool mana left, and the sources
                // not already used.
                let mut rest: Vec<ManaSource> = others
                    .iter()
                    .filter(|s| !first.iter().any(|(a, _)| same(a, s) || a.conflicts_with(s)))
                    .cloned()
                    .collect();
                rest.push(fs.clone());
                let Some((second, _)) = solve_payment(g, p, reqs, spend, &rest, &pool_used) else {
                    continue;
                };
                let (mut with_f, after): (Vec<_>, Vec<_>) =
                    second.into_iter().partition(|(s, _)| same(s, f));
                if with_f.is_empty() {
                    continue;
                }
                for (s, _) in &mut with_f {
                    s.mana = f.mana.clone();
                    s.cost_pool = pool_used.clone();
                }
                let mut out = first;
                out.extend(with_f);
                out.extend(after);
                // The two parts were planned apart: what all their activations sacrifice or
                // exile, in the order they're activated, must still be distinct objects
                // (Ashnod's Altar paying Celestial Prism's {2} takes a creature Phyrexian
                // Altar's activations for the rest can't have too).
                let mut infos: Vec<SacInfo> = out.iter().map(|(s, _)| s.sac_info()).collect();
                infos.extend(need_infos(spend));
                if match_sacrifices(&infos, None).is_none() {
                    continue;
                }
                return Some(out);
            }
        }
    }
    None
}

/// Solves a payment of `reqs` with the pool's mana (except the units at `skip_pool`) and
/// `sources`: the sources to activate with the types each unit should make, and the pool
/// units used.
#[allow(clippy::type_complexity)]
fn solve_payment(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    sources: &[ManaSource],
    skip_pool: &[usize],
) -> Option<(Vec<(ManaSource, Vec<ManaType>)>, Vec<usize>)> {
    // Mana that may be spent as though it were mana of any color (CR 602.1e) can meet
    // any colored requirement; white mana spent as though it were red can meet a red one;
    // mana spent only as though it were colorless meets only generic and {C} ones
    // (CR 609.4b), whatever the other permissions are (register
    // `only-as-colorless-before-other-spend-permissions`).
    let rules = crate::kw::spend_rules::with_player_rules(g, p, &spend.rules);
    let widen = |mut types: Vec<ManaType>, snow: bool| {
        if types.iter().any(|t| spend.any_color.contains(t)) || (snow && rules.snow_any_color) {
            for c in ALL_COLORS {
                if !types.contains(&c) {
                    types.push(c);
                }
            }
        }
        for (from, c) in &rules.as_color {
            let to = ManaType::from_color(*c);
            if types.contains(from) && !types.contains(&to) {
                types.push(to);
            }
        }
        types
    };
    let widen_snow = |types: Vec<ManaType>, snow: bool| {
        let restricted = |t: &ManaType| rules.colorless_only.contains(t);
        if types.iter().any(restricted) {
            // The types it could be made as that aren't restricted are widened as usual.
            let free: Vec<ManaType> = types.iter().copied().filter(|t| !restricted(t)).collect();
            let mut out = if free.is_empty() {
                Vec::new()
            } else {
                widen(free, snow)
            };
            if !out.contains(&ManaType::C) {
                out.push(ManaType::C);
            }
            return out;
        }
        widen(types, snow)
    };
    let mut units: Vec<Unit> = Vec::new();
    for (i, m) in g.player(p).mana_pool.mana.iter().enumerate() {
        if spend.no_mana {
            break;
        }
        if skip_pool.contains(&i) {
            continue;
        }
        let types = widen_snow(vec![m.ty], m.snow);
        units.push(Unit {
            made: vec![(m.ty, types.clone())],
            types,
            snow: m.snow,
            source: None,
            pool_index: Some(i),
            // A rough "could this be paid" check ignores restrictions (CR 106.6).
            restriction_ok: spend.check_only || m.can_spend_in(g, p, spend),
            generic_ok: m.pays_generic(),
            one_type: false,
            card: None,
        });
    }
    for (si, s) in sources.iter().enumerate() {
        let snow = g.obj(s.obj).chars.has_supertype(Supertype::Snow);
        let ok = source_restriction_ok(g, p, s, spend);
        let generic_ok = source_pays_generic(s);
        for (k, u) in s.units.iter().enumerate() {
            // Mana spent as though it were mana of another type pays requirements its own
            // type doesn't (CR 609.4b): what each type it could be made as may be spent as.
            units.push(Unit {
                types: widen_snow(u.clone(), snow),
                made: u.iter().map(|t| (*t, widen_snow(vec![*t], snow))).collect(),
                snow,
                source: Some(si),
                pool_index: None,
                restriction_ok: ok,
                generic_ok,
                one_type: k < s.one_type,
                card: None,
            });
        }
        let parts = spend.fed.needed.iter().enumerate();
        let card = CardUse {
            delve: spend.fed.permanents.contains(&s.obj),
            parts: parts
                .filter(|(_, (pool, _))| pool.contains(&s.obj))
                .map(|(i, _)| i)
                .collect(),
        };
        if s.sacrifices() && (card.delve || !card.parts.is_empty()) {
            units.push(Unit {
                types: Vec::new(),
                made: Vec::new(),
                snow: false,
                source: Some(si),
                pool_index: None,
                restriction_ok: true,
                generic_ok: card.delve,
                one_type: false,
                card: Some(card),
            });
        }
    }
    let life = payable_life(g, p);
    let mut planner = Planner::new(reqs, &units, sources, life, need_infos(spend));
    planner.life_for = crate::payment_rules::life_for_mana(g, p);
    planner.x_distinct = spend.x_spend.is_some_and(|x| x.distinct);
    planner.cards_left = spend.fed.generic;
    planner.one_with_mana = !spend.fed.needed.is_empty()
        && reqs.iter().all(|r| {
            matches!(
                r,
                Req::Card(_) | Req::Phyrexian(_) | Req::PhyrexianHybrid(..) | Req::PhyrexianAny
            )
        });
    planner.most_sacrificed = spend.fed.most;
    // "Players can't pay life to cast spells ..." (Phyrexian mana, CR 107.4f; see
    // `rule_statics::payment`).
    planner.phyrexian_life = !crate::rule_statics::payment::forbids_life(g, p, spend.cost_of);
    if !planner.solve(0) {
        return None;
    }
    // Which sources are used, and what each of their units should produce, in the order
    // they're to be activated (`Planner::exec_key`, `pay_mana`).
    let mut out: Vec<(ManaSource, Vec<ManaType>)> = Vec::new();
    let mut order: Vec<usize> = (0..sources.len()).collect();
    order.sort_by_key(|&si| planner.exec_key[si]);
    for si in order {
        let s = &sources[si];
        if planner.in_use[si] == 0 {
            continue;
        }
        // Each unit is made as a type that may be spent as the type planned for it, that
        // type itself where it can be (CR 609.4b: white mana spent as though it were red is
        // planned as red, made as white; `Unit::made_as`). Units of one type are all made as
        // the one type that may be spent as each type planned for them (generic mana they
        // pay takes any; `Planner::one_made`), listed first: the ability's one choice
        // follows the first type (`Game::choose_mana_color`). All are listed in the order of
        // the source's units, so the mana of triggered mana abilities (listed after the
        // ability's own, `with_triggered_mana`) comes last: the ability's choices follow the
        // first types, and the triggered abilities' the types left (`add_mana_with`).
        let kind = planner.one_made(si);
        let mut types: Vec<(usize, ManaType)> = planner
            .assign
            .iter()
            .filter(|(u, _)| units[*u].source == Some(si) && units[*u].card.is_none())
            .map(|(u, t)| match (units[*u].one_type, kind) {
                (true, Some(k)) => (*u, k),
                _ => (*u, units[*u].made_as(*t)),
            })
            .collect();
        types.sort_by_key(|(u, _)| *u);
        let mut s = s.clone();
        let mut used = planner.assign.iter().map(|(u, _)| &units[*u]);
        s.delved = used.any(|u| u.card.is_some() && u.source == Some(si));
        out.push((s, types.into_iter().map(|(_, t)| t).collect()));
    }
    let pool_used = planner
        .assign
        .iter()
        .filter_map(|(u, _)| units[*u].pool_index)
        .collect();
    Some((out, pool_used))
}

/// The search behind [`plan_payment`]: assigns a unit of mana to each mana symbol of a
/// cost, backtracking over the choices, and never uses two mana abilities that can't both
/// be activated ([`ManaSource::conflicts_with`]).
struct Planner<'a> {
    reqs: &'a [Req],
    units: &'a [Unit],
    /// The units each source produces.
    source_units: Vec<Vec<usize>>,
    /// `conflict[a][b]`: sources `a` and `b` can't both be activated.
    conflict: Vec<Vec<bool>>,
    /// Sources that conflict with another source, grouped by permanent.
    groups: Vec<Vec<usize>>,
    /// Sources that conflict with no other source.
    lone_sources: Vec<usize>,
    /// For each of `groups`: every two of its sources conflict (all of them tap one
    /// permanent), so at most one of them is used.
    group_clique: Vec<bool>,
    /// How X's units are paid ([`Planner::pay_x`]): the units that could pay them, in the
    /// order they're taken; each unit's place in it (`usize::MAX` if none); for each source,
    /// the source before it that's interchangeable with it ([`Planner::twins`]); and the
    /// first place the next unit of X may be taken from.
    x_order: Vec<usize>,
    x_pos: Vec<usize>,
    x_twin_prev: Vec<Option<usize>>,
    x_next: usize,
    used: Vec<bool>,
    /// How many units of each source are used.
    in_use: Vec<usize>,
    /// The unit chosen to pay each unit of mana, and the type it's paid with.
    assign: Vec<(usize, ManaType)>,
    /// What was tried and failed for the symbols being paid (see [`Planner::try_each`]):
    /// from `equal_from` on, for those equal to the last one, one after the other.
    failed: Vec<(usize, ManaType)>,
    equal_from: usize,
    /// Generic mana owed for {2/C} symbols paid with two generic mana.
    extra_generic: usize,
    /// How many more cards may be exiled for delve ([`FedToDelve::generic`]).
    cards_left: usize,
    /// Mana abilities put cards into the graveyard for another part of the cost
    /// ([`Req::Card`]), and every symbol to pay is a Phyrexian one: at least one is then paid
    /// with mana. With 2 life for each, the total cost would include no mana payment, and no
    /// mana ability could be activated (CR 601.2b, 601.2g).
    one_with_mana: bool,
    /// The most sources that sacrifice their own permanent ([`FedToDelve::most`]). With such
    /// a limit there is another payment already, so that this search is given up after
    /// `steps_left` symbols tried.
    most_sacrificed: Option<usize>,
    steps_left: usize,
    /// The life a use of each source costs ([`ManaSource::life`]).
    source_life: Vec<u32>,
    /// Life paid so far: for Phyrexian symbols and for uses of special actions.
    life_used: u32,
    /// The damage the use of each source deals to the player ([`ManaSource::damage`]).
    source_damage: Vec<u32>,
    /// Which sources are used before which others: [`ManaSource::cost_rank`].
    rank: Vec<u8>,
    /// Life paid so far for symbols (Phyrexian mana): it must be left after the damage
    /// the sources in use deal.
    symbol_life: u32,
    life: u32,
    /// Phyrexian symbols (and others an effect allows) may be paid with life.
    phyrexian_life: bool,
    /// Colors whose symbols an effect lets the payer pay with life
    /// ([`SpendContext::pay_life_for`]).
    life_for: Vec<(Color, u32)>,
    /// Each mana paying X is of a different color ([`XSpend::distinct`]), and the colors
    /// of those paying it so far.
    x_distinct: bool,
    x_used: ColorSet,
    /// For each source with units of one type ([`ManaSource::one_type`]): the types they
    /// pay symbols only those types can pay as, in the order taken. They're all made as one
    /// type that may be spent as each of them ([`Planner::fits`]).
    one_paid: Vec<Vec<ManaType>>,
    /// For each entry of `assign`: it added to its source's `one_paid`.
    kind_set: Vec<bool>,
    /// For each source, the previous activation of its ability (`ManaSource::repeat`):
    /// activations of one ability are used in order, so a failing search doesn't try
    /// their permutations.
    prev_copy: Vec<Option<usize>>,
    /// What each source's activation sacrifices, exiles, discards or taps
    /// ([`match_sacrifices`]).
    sac: Vec<SacInfo>,
    /// What the other parts of the cost being paid take, after all the mana abilities
    /// ([`SpendContext::cost_needs`]).
    tail: Vec<SacInfo>,
    /// The order planned activations are carried out in (`pay_mana`; the matching of
    /// sacrifices assumes it): those whose costs take no other object first, then those
    /// whose permanent another source's cost could take (Molt Tender is tapped for mana
    /// before Ashnod's Altar sacrifices it), then the rest; in the sources' order otherwise.
    exec_key: Vec<(u8, usize)>,
    /// Some source's cost sacrifices or exiles other objects.
    any_sac: bool,
    /// The objects some source's cost could sacrifice, exile, discard or tap.
    pooled: Vec<ObjectId>,
    /// Those of them that only costs that tap them could take, and that no source
    /// sacrifices: one tapped for its own mana isn't left for any other cost.
    only_tapped: Vec<ObjectId>,
    /// For each source: it can't be activated along with the sources in use, as there
    /// aren't enough objects for their costs between them (cached until the sources in
    /// use change).
    sac_blocked_cache: std::cell::RefCell<Option<Vec<bool>>>,
}

impl<'a> Planner<'a> {
    fn new(
        reqs: &'a [Req],
        units: &'a [Unit],
        sources: &[ManaSource],
        life: u32,
        tail: Vec<SacInfo>,
    ) -> Self {
        let n = sources.len();
        let mut source_units = vec![Vec::new(); n];
        for (u, unit) in units.iter().enumerate() {
            if let Some(s) = unit.source {
                source_units[s].push(u);
            }
        }
        // Two sources that sacrifice other objects can conflict only through the objects
        // all the sources in use need between them (`sac_blocked`).
        let conflict: Vec<Vec<bool>> = (0..n)
            .map(|a| {
                (0..n)
                    .map(|b| a != b && sources[a].conflicts_on_object(&sources[b]))
                    .collect()
            })
            .collect();
        let prev_copy = (0..n)
            .map(|s| {
                let src = &sources[s];
                (src.repeat > 0)
                    .then(|| {
                        (0..n).find(|&t| {
                            sources[t].obj == src.obj
                                && sources[t].ability.uid == src.ability.uid
                                && sources[t].offer == src.offer
                                && sources[t].repeat + 1 == src.repeat
                        })
                    })
                    .flatten()
            })
            .collect();
        let sac: Vec<SacInfo> = sources.iter().map(|s| s.sac_info()).collect();
        let exec_key = (0..n)
            .map(|s| {
                let i = &sac[s];
                let k = if i.takes() == 0 {
                    0
                } else if sac.iter().any(|t| {
                    t.obj != i.obj && (t.pool.contains(&i.obj) || t.tap_pool.contains(&i.obj))
                }) {
                    1
                } else {
                    2
                };
                (k, s)
            })
            .collect();
        let mut pooled: Vec<ObjectId> = Vec::new();
        for x in sac
            .iter()
            .chain(&tail)
            .flat_map(|i| i.pool.iter().chain(&i.tap_pool))
        {
            if !pooled.contains(x) {
                pooled.push(*x);
            }
        }
        let removed = |o: &ObjectId| {
            let mut infos = sac.iter().chain(&tail);
            infos.any(|i| i.pool.contains(o) || i.self_sac && i.obj == *o)
        };
        let only_tapped = pooled.iter().copied().filter(|o| !removed(o)).collect();
        let any_sac = sac.iter().chain(&tail).any(|i| i.takes() > 0);
        let mut groups: Vec<Vec<usize>> = Vec::new();
        let mut lone_sources = Vec::new();
        for s in 0..n {
            if !conflict[s].contains(&true) {
                lone_sources.push(s);
                continue;
            }
            match groups
                .iter_mut()
                .find(|gr| sources[gr[0]].obj == sources[s].obj)
            {
                Some(gr) => gr.push(s),
                None => groups.push(vec![s]),
            }
        }
        let group_clique = groups
            .iter()
            .map(|gr| {
                gr.iter()
                    .enumerate()
                    .all(|(i, &a)| gr[i + 1..].iter().all(|&b| conflict[a][b]))
            })
            .collect();
        Planner {
            reqs,
            units,
            source_units,
            conflict,
            groups,
            lone_sources,
            group_clique,
            x_order: Vec::new(),
            x_pos: vec![usize::MAX; units.len()],
            x_twin_prev: vec![None; n],
            x_next: 0,
            used: vec![false; units.len()],
            in_use: vec![0; n],
            assign: Vec::new(),
            failed: Vec::new(),
            equal_from: 0,
            extra_generic: 0,
            cards_left: 0,
            one_with_mana: false,
            most_sacrificed: None,
            steps_left: 2000,
            source_life: sources.iter().map(|s| s.life).collect(),
            life_used: 0,
            source_damage: sources.iter().map(|s| s.damage).collect(),
            rank: sources.iter().map(|s| s.cost_rank).collect(),
            symbol_life: 0,
            life,
            phyrexian_life: true,
            life_for: Vec::new(),
            x_distinct: false,
            x_used: ColorSet::NONE,
            one_paid: vec![Vec::new(); n],
            kind_set: Vec::new(),
            prev_copy,
            sac,
            tail,
            exec_key,
            any_sac,
            pooled,
            only_tapped,
            sac_blocked_cache: std::cell::RefCell::new(None),
        }
    }

    /// Whether source `s` takes part in the matching of sacrifices: its cost sacrifices or
    /// exiles other objects, or its permanent is one some cost could take.
    fn sac_relevant(&self, s: usize) -> bool {
        self.any_sac && (self.sac[s].takes() > 0 || self.pooled.contains(&self.sac[s].obj))
    }

    /// For each source not in use: activating it too would leave the sources in use
    /// without enough objects to sacrifice or exile between them ([`match_sacrifices`]):
    /// two creatures pay for two activations of Ashnod's Altar and Phyrexian Altar
    /// together, and a Blood Pet that sacrifices itself for mana can't also be sacrificed
    /// to Ashnod's Altar.
    fn sac_blocked_all(&self) -> std::cell::Ref<'_, Vec<bool>> {
        if self.sac_blocked_cache.borrow().is_none() {
            let n = self.sac.len();
            let in_use: Vec<usize> = (0..n).filter(|&t| self.in_use[t] > 0).collect();
            let v = (0..n)
                .map(|s| {
                    if self.in_use[s] > 0 || !self.sac_relevant(s) {
                        return false;
                    }
                    if self.sac[s].takes() == 0
                        && self.tail.is_empty()
                        && in_use.iter().all(|&t| self.sac[t].takes() == 0)
                    {
                        return false;
                    }
                    let mut acts: Vec<usize> = in_use.clone();
                    acts.push(s);
                    acts.sort_by_key(|&t| self.exec_key[t]);
                    let mut infos: Vec<SacInfo> =
                        acts.iter().map(|&t| self.sac[t].clone()).collect();
                    infos.extend(self.tail.iter().cloned());
                    match_sacrifices(&infos, None).is_none()
                })
                .collect();
            *self.sac_blocked_cache.borrow_mut() = Some(v);
        }
        std::cell::Ref::map(self.sac_blocked_cache.borrow(), |c| {
            c.as_ref().expect("filled above")
        })
    }

    /// The damage the sources in use deal to the player.
    fn damage_in_use(&self) -> u32 {
        self.source_damage
            .iter()
            .zip(&self.in_use)
            .filter(|(_, n)| **n > 0)
            .map(|(d, _)| *d)
            .sum()
    }

    /// Whether the life paid for symbols is left after the damage the sources in use deal
    /// (CR 601.2g–h, 119.4).
    fn life_left_for_symbols(&self) -> bool {
        self.symbol_life == 0 || self.life_used + self.damage_in_use() <= self.life
    }

    /// Whether the life left pays for using source `s` (if it isn't in use already).
    fn affordable(&self, s: usize) -> bool {
        self.in_use[s] > 0 || self.life_used + self.source_life[s] <= self.life
    }

    /// Whether a source can't be activated because a conflicting one is in use.
    fn blocked(&self, s: usize) -> bool {
        self.conflict[s]
            .iter()
            .zip(&self.in_use)
            .any(|(c, n)| *c && *n > 0)
            || self.prev_copy[s].is_some_and(|p| self.in_use[p] == 0)
            || self.sac_blocked_all()[s]
            || self.sacrifices_anew(s) && self.sacrifices_left() == Some(0)
    }

    /// Whether using source `s` would sacrifice its own permanent, and it isn't in use yet.
    fn sacrifices_anew(&self, s: usize) -> bool {
        self.sac[s].self_sac && self.in_use[s] == 0
    }

    /// How many more sources may sacrifice their own permanent, if that's limited.
    fn sacrifices_left(&self) -> Option<usize> {
        let most = self.most_sacrificed?;
        let in_use = (0..self.sac.len()).filter(|&s| self.sac[s].self_sac && self.in_use[s] > 0);
        Some(most.saturating_sub(in_use.count()))
    }

    /// Whether a unit is still free to pay with, ignoring conflicts.
    fn open(&self, u: usize) -> bool {
        let unit = &self.units[u];
        !self.used[u] && unit.restriction_ok && (unit.card.is_some() || !unit.types.is_empty())
    }

    fn usable(&self, u: usize) -> bool {
        self.open(u)
            && self.units[u]
                .source
                .is_none_or(|s| !self.blocked(s) && self.affordable(s))
    }

    /// Usable units, in order of preference: mana already in the pool, then more units of
    /// abilities already being activated, then units of other abilities (by
    /// [`ManaSource::cost_rank`]: lands before creatures, tapping before sacrificing; among
    /// equals the less flexible first, then in the order of [`mana_sources`]), then those
    /// that deal damage, and those that cost life last. (A card to exile for delve comes
    /// after the mana its ability makes.)
    fn candidates(&self) -> Vec<usize> {
        let mut cands: Vec<usize> = (0..self.units.len()).filter(|&u| self.usable(u)).collect();
        cands.sort_by_key(|&u| {
            let unit = &self.units[u];
            let source_in_use = unit.source.is_some_and(|s| self.in_use[s] > 0);
            let costs_life = unit.source.is_some_and(|s| self.source_life[s] > 0);
            let deals_damage = unit.source.is_some_and(|s| self.source_damage[s] > 0);
            let rank = unit.source.filter(|s| self.in_use[*s] == 0);
            let rank = rank.map_or(0, |s| self.rank[s]);
            (
                unit.pool_index.is_none(),
                costs_life,
                deals_damage && !source_in_use,
                !source_in_use,
                unit.card.is_some(),
                rank,
                unit.types.len(),
            )
        });
        cands
    }

    /// Whether unit `u` may pay a symbol only type `t` pays: a unit of one type
    /// ([`ManaSource::one_type`]) only if one type it could be made as may be spent as `t`
    /// and as each type its source's others already pay as (without mana spent as though
    /// it were another type, CR 609.4b: only as the type they pay as).
    fn fits(&self, u: usize, t: ManaType) -> bool {
        let unit = &self.units[u];
        let Some(s) = unit.source.filter(|_| unit.one_type) else {
            return true;
        };
        let paid = &self.one_paid[s];
        unit.made
            .iter()
            .any(|(_, spent)| spent.contains(&t) && paid.iter().all(|p| spent.contains(p)))
    }

    /// The one type source `si`'s units of one type are made as, once they pay a symbol
    /// only some types can: one that may be spent as each type they pay as, the type most
    /// of them pay as where it can be (mana is spent as though it were another type only
    /// where it has to be, [`Unit::made_as`]: Gilded Lotus makes {R}{R}{R} for Lightning
    /// Bolt under Sunglasses of Urza, as without it), otherwise the first.
    fn one_made(&self, si: usize) -> Option<ManaType> {
        let paid = &self.one_paid[si];
        if paid.is_empty() {
            return None;
        }
        let u = self.source_units[si]
            .iter()
            .find(|&&u| self.units[u].one_type)?;
        let mut best: Option<(usize, ManaType)> = None;
        for (k, spent) in &self.units[*u].made {
            if !paid.iter().all(|p| spent.contains(p)) {
                continue;
            }
            let n = paid.iter().filter(|p| *p == k).count();
            if best.is_none_or(|(m, _)| n > m) {
                best = Some((n, *k));
            }
        }
        best.map(|(_, k)| k)
    }

    /// Pays with unit `u` as type `t`; `specific`: for a symbol only that type pays (not
    /// generic or snow mana), which fixes the type of its source's units of one type.
    fn take(&mut self, u: usize, t: ManaType, specific: bool) {
        self.used[u] = true;
        self.cards_left -= self.delved(u, specific) as usize;
        if let Some(s) = self.units[u].source {
            if self.in_use[s] == 0 {
                self.life_used += self.source_life[s];
                *self.sac_blocked_cache.get_mut() = None;
            }
            self.in_use[s] += 1;
        }
        let sets = specific && self.units[u].one_type;
        if let (true, Some(s)) = (sets, self.units[u].source) {
            self.one_paid[s].push(t);
        }
        self.kind_set.push(sets);
        self.assign.push((u, t));
    }

    /// Whether unit `u` is a card exiled for a generic mana, not for a [`Req::Card`]
    /// (`specific`).
    fn delved(&self, u: usize, specific: bool) -> bool {
        self.units[u].card.is_some() && !specific
    }

    fn untake(&mut self) {
        if let Some((u, _)) = self.assign.pop() {
            self.used[u] = false;
            // (The first of `assign` are those that pay the `Req::Card`s.)
            let specific = matches!(self.reqs.get(self.assign.len()), Some(Req::Card(_)));
            self.cards_left += self.delved(u, specific) as usize;
            if let Some(s) = self.units[u].source {
                self.in_use[s] -= 1;
                if self.in_use[s] == 0 {
                    self.life_used -= self.source_life[s];
                    *self.sac_blocked_cache.get_mut() = None;
                }
                if self.kind_set.pop() == Some(true) {
                    self.one_paid[s].pop();
                }
            } else {
                self.kind_set.pop();
            }
        }
    }

    /// The most units matching `f` that could still be used together: exact for generic
    /// mana, and an upper bound for pruning otherwise.
    fn capacity(&self, f: &dyn Fn(&Unit) -> bool) -> usize {
        self.capacity_of(&|u| f(&self.units[u]))
    }

    /// [`Planner::capacity`] of the units (by index) `f` accepts.
    fn capacity_of(&self, f: &dyn Fn(usize) -> bool) -> usize {
        let Some(left) = self.sacrifices_left() else {
            return self.capacity_without(f, &|_| false);
        };
        // At most `left` more permanents are sacrificed for their own mana: those that add
        // the most.
        let anew = |s: usize| self.sacrifices_anew(s);
        let base = self.capacity_without(f, &anew);
        let mut objs: Vec<ObjectId> = (0..self.sac.len())
            .filter(|&s| anew(s))
            .map(|s| self.sac[s].obj)
            .collect();
        objs.sort();
        objs.dedup();
        let with = |o: ObjectId| self.capacity_without(f, &|s| anew(s) && self.sac[s].obj != o);
        let mut more: Vec<usize> = objs.iter().map(|o| with(*o).saturating_sub(base)).collect();
        more.sort_unstable_by(|a, b| b.cmp(a));
        base + more.iter().take(left).sum::<usize>()
    }

    /// [`Planner::capacity_of`] without the sources `skip` leaves out.
    fn capacity_without(&self, f: &dyn Fn(usize) -> bool, skip: &dyn Fn(usize) -> bool) -> usize {
        let blocked = self.sac_blocked_all();
        let free = |s: usize| {
            if blocked[s] || skip(s) {
                return 0;
            }
            self.source_units[s]
                .iter()
                .filter(|&&u| self.open(u) && f(u))
                .count()
        };
        let pool = (0..self.units.len())
            .filter(|&u| self.units[u].source.is_none() && self.open(u) && f(u))
            .count();
        // Sources not in use that would take objects some cost could sacrifice, exile or tap
        // (their own, or others): together they can't take more objects than are left. An
        // upper bound: the best units per object taken, as if each could take any of them.
        let consumes = |s: usize| {
            let i = &self.sac[s];
            if !self.any_sac || i.offer {
                0
            } else if i.takes() > 0 {
                i.takes()
            } else if i.self_sac && self.pooled.contains(&i.obj)
                || i.taps_self && self.only_tapped.contains(&i.obj)
            {
                1
            } else {
                0
            }
        };
        let (consumers, lone): (Vec<usize>, Vec<usize>) = self
            .lone_sources
            .iter()
            .partition(|&&s| self.in_use[s] == 0 && consumes(s) > 0);
        // The other parts of the cost take theirs too, after the mana abilities.
        let consumed: usize = (0..self.sac.len())
            .filter(|&s| self.in_use[s] > 0)
            .map(consumes)
            .sum::<usize>()
            + self.tail.iter().map(SacInfo::takes).sum::<usize>();
        let mut objects_left = self.pooled.len().saturating_sub(consumed);
        let mut items: Vec<(usize, usize)> = consumers
            .iter()
            .map(|&s| (free(s), consumes(s)))
            .filter(|(n, _)| *n > 0)
            .collect();
        // Most units per object first (compared as fractions).
        items.sort_by(|a, b| (b.0 * a.1).cmp(&(a.0 * b.1)));
        let mut by_objects = 0;
        for (n, each) in items {
            if objects_left == 0 {
                break;
            }
            if each <= objects_left {
                by_objects += n;
                objects_left -= each;
            } else {
                by_objects += n * objects_left / each;
                break;
            }
        }
        // Sources whose use costs life: those in use, then as many others as the life
        // left pays for, cheapest first.
        let (costly, free_sources): (Vec<usize>, Vec<usize>) = lone
            .iter()
            .partition(|&&s| self.source_life[s] > 0 && self.in_use[s] == 0);
        let mut costly: Vec<(u32, usize)> = costly
            .into_iter()
            .map(|s| (self.source_life[s], free(s)))
            .filter(|(_, n)| *n > 0)
            .collect();
        costly.sort_by_key(|&(life, n)| (life, std::cmp::Reverse(n)));
        let mut life_left = self.life.saturating_sub(self.life_used);
        let mut paid_with_life = 0;
        for (life, n) in costly {
            if life > life_left {
                break;
            }
            life_left -= life;
            paid_with_life += n;
        }
        let lone: usize = free_sources.iter().map(|&s| free(s)).sum::<usize>() + paid_with_life;
        let grouped: usize = self
            .groups
            .iter()
            .zip(&self.group_clique)
            .map(|(gr, &clique)| self.best_in_group(gr, clique, &free))
            .sum();
        pool + lone + grouped + by_objects
    }

    /// The most free units one permanent's conflicting abilities can still produce: the
    /// abilities in use, plus the best set of others that conflict with none of them nor
    /// with each other. When every two of them conflict (`clique`: they all tap the
    /// permanent, as Manascape Refractor's copies of twenty lands' abilities do), that's the
    /// one in use, or else the best one.
    fn best_in_group(&self, gr: &[usize], clique: bool, free: &dyn Fn(usize) -> usize) -> usize {
        let fixed: Vec<usize> = gr.iter().copied().filter(|&s| self.in_use[s] > 0).collect();
        let open: Vec<usize> = gr
            .iter()
            .copied()
            .filter(|&s| self.in_use[s] == 0 && !fixed.iter().any(|&x| self.conflict[s][x]))
            .collect();
        let base: usize = fixed.iter().map(|&s| free(s)).sum();
        if clique {
            return base + open.iter().map(|&s| free(s)).max().unwrap_or(0);
        }
        if open.len() > 12 {
            // Too many alternatives to enumerate: an upper bound.
            return base + open.iter().map(|&s| free(s)).sum::<usize>();
        }
        let mut best = 0;
        for mask in 0u32..(1 << open.len()) {
            let pick: Vec<usize> = (0..open.len())
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| open[i])
                .collect();
            let compatible = pick
                .iter()
                .enumerate()
                .all(|(i, &a)| pick[i + 1..].iter().all(|&b| !self.conflict[a][b]));
            if compatible {
                best = best.max(pick.iter().map(|&s| free(s)).sum());
            }
        }
        base + best
    }

    /// Whether the rest of the cost could still be paid, as far as counting units goes:
    /// enough units overall, enough snow units for the snow symbols, and for each set of
    /// types, enough units that can be one of them for the symbols that only those types
    /// can pay (Hall's condition). With three lands that make {W} or {U} and a Mountain,
    /// {W}{W}{U}{U} fails this at once, although each color on its own has enough lands.
    fn enough_units(&self, i: usize) -> bool {
        let rest = &self.reqs[i..];
        let needed = rest
            .iter()
            .filter(|r| r.needs_one_unit(&self.life_for))
            .count()
            + self.extra_generic;
        // (Each card counts for one [`Req::Card`], or for a generic mana as far as delve goes.)
        let cards = rest.iter().filter(|r| matches!(r, Req::Card(_))).count() + self.cards_left;
        if self.capacity(&|_| true) < needed
            || (self.units.iter().any(|u| u.card.is_some())
                && self.capacity(&|u| u.card.is_none()) + cards < needed)
        {
            return false;
        }
        let masks: Vec<u8> = rest
            .iter()
            .filter_map(|r| r.type_mask(&self.life_for))
            .collect();
        let all = masks.iter().fold(0, |a, m| a | m);
        // Each nonempty subset of the types these symbols can be paid with.
        let mut set = all;
        while set != 0 {
            let n = masks.iter().filter(|&&m| m & !set == 0).count();
            if n > 0 && self.capacity(&|u| u.types.iter().any(|t| type_bit(*t) & set != 0)) < n {
                return false;
            }
            set = (set - 1) & all;
        }
        let snow = rest.iter().filter(|r| matches!(r, Req::Snow)).count();
        if snow > 0 && self.capacity(&|u| u.snow && u.generic_ok) < snow {
            return false;
        }
        self.enough_for_x(i)
    }

    /// Whether enough units are left for the rest of X from symbol `i` on (CR 107.3a,
    /// 601.2h): units that may pay generic mana and make mana of one of the colors X may be
    /// paid with (one not used for X yet, if each must differ), and once X is being paid,
    /// only those its next unit may still be taken from ([`Planner::pay_x`]: those at or
    /// after `x_next`); and with each mana of a different color, as many such colors as
    /// there are units of X left.
    fn enough_for_x(&self, i: usize) -> bool {
        let rest = &self.reqs[i..];
        let Some(colors) = rest.iter().find_map(|r| match r {
            Req::XOf(c) => Some(*c),
            _ => None,
        }) else {
            return true;
        };
        let n = rest.iter().filter(|r| matches!(r, Req::XOf(_))).count();
        let open: Vec<ManaType> = Color::ALL
            .iter()
            .filter(|c| colors.contains(**c) && !(self.x_distinct && self.x_used.contains(**c)))
            .map(|c| ManaType::from_color(*c))
            .collect();
        let paying = i > 0 && matches!(self.reqs[i - 1], Req::XOf(_));
        let ahead =
            |u: usize| !paying || (self.x_pos[u] != usize::MAX && self.x_pos[u] >= self.x_next);
        let pays = |u: usize, t: &ManaType| {
            let unit = &self.units[u];
            ahead(u) && unit.generic_ok && unit.types.contains(t)
        };
        if self.capacity_of(&|u| open.iter().any(|t| pays(u, t))) < n {
            return false;
        }
        !self.x_distinct
            || open
                .iter()
                .filter(|t| self.capacity_of(&|u| pays(u, t)) > 0)
                .count()
                >= n
    }

    /// Pays the symbols from `i` on.
    fn solve(&mut self, i: usize) -> bool {
        if self.most_sacrificed.is_some() {
            if self.steps_left == 0 {
                return false;
            }
            self.steps_left -= 1;
        }
        if i == self.reqs.len() {
            let is_mana = |(u, _): &(usize, ManaType)| self.units[*u].card.is_none();
            if self.one_with_mana && self.extra_generic == 0 && !self.assign.iter().any(is_mana) {
                return false;
            }
            let start = self.assign.len();
            if self.fill_generic(self.extra_generic) {
                if self.life_left_for_symbols() {
                    return true;
                }
                while self.assign.len() > start {
                    self.untake();
                }
            }
            return false;
        }
        if !self.enough_units(i) {
            return false;
        }
        let has = |u: &Unit, t: ManaType| u.types.contains(&t);
        let col = ManaType::from_color;
        // The types a unit may pay the symbol as: one, or either half of a hybrid symbol.
        let one = |u: &Unit, t: ManaType| [has(u, t).then_some(t), None];
        let either =
            |u: &Unit, a: ManaType, b: ManaType| [has(u, a).then_some(a), has(u, b).then_some(b)];
        let req = self.reqs[i];
        let paid = match req {
            Req::Card(part) => self.pay_card(i, part),
            Req::Colored(c) => self.try_each(i, &|u| one(u, col(c))),
            Req::Colorless => self.try_each(i, &|u| one(u, ManaType::C)),
            Req::Snow => self.try_each(i, &|u| {
                if u.snow && u.generic_ok {
                    [u.types.first().copied(), None]
                } else {
                    [None, None]
                }
            }),
            Req::XOf(colors) => self.pay_x(i, colors),
            // Only generic symbols remain (they're sorted last): any unit pays each.
            Req::Generic => {
                let start = self.assign.len();
                if self.fill_generic(self.reqs.len() - i + self.extra_generic) {
                    if self.life_left_for_symbols() {
                        return true;
                    }
                    while self.assign.len() > start {
                        self.untake();
                    }
                }
                return false;
            }
            Req::Hybrid(a, b) | Req::PhyrexianHybrid(a, b) => {
                self.try_each(i, &|u| either(u, col(a), col(b)))
            }
            Req::ColorlessHybrid(c) => self.try_each(i, &|u| either(u, ManaType::C, col(c))),
            Req::TwoHybrid(c) => {
                if self.try_each(i, &|u| one(u, col(c))) {
                    return true;
                }
                self.extra_generic += 2;
                if self.solve(i + 1) {
                    return true;
                }
                self.extra_generic -= 2;
                false
            }
            Req::Phyrexian(c) => self.try_each(i, &|u| one(u, col(c))),
            // One mana of any type (CR 609.4b): paid with the generic mana at the end.
            Req::PhyrexianAny | Req::AnyType(..) => {
                self.extra_generic += 1;
                if self.solve(i + 1) {
                    return true;
                }
                self.extra_generic -= 1;
                false
            }
        };
        paid || req
            .life(&self.life_for)
            .is_some_and(|n| self.pay_life_instead(i, n))
    }

    /// Pays requirement `i` with the card of a permanent sacrificed for its own mana that
    /// `part` of the cost accepts ([`FedToDelve::needed`]), then the rest. The cards one part
    /// takes are interchangeable, so each set of them is tried once, in one order: those of
    /// abilities that cost no life and deal no damage first.
    fn pay_card(&mut self, i: usize, part: usize) -> bool {
        let units = self.units;
        let takes = |u: usize| {
            let card = units[u].card.as_ref();
            card.is_some_and(|c| c.parts.contains(&part))
        };
        let mut cards: Vec<usize> = (0..units.len()).filter(|&u| takes(u)).collect();
        cards.sort_by_key(|&u| {
            let costs = |of: &[u32]| units[u].source.is_some_and(|s| of[s] > 0);
            (costs(&self.source_life), costs(&self.source_damage), u)
        });
        let same = |r: Option<&Req>| matches!(r, Some(Req::Card(p)) if *p == part);
        let last = (i > 0 && same(self.reqs.get(i - 1)))
            .then(|| self.assign.last())
            .flatten()
            .and_then(|(u, _)| cards.iter().position(|c| c == u));
        let next = cards.split_off(last.map_or(0, |k| k + 1));
        let left = self.reqs[i..].iter().take_while(|r| same(Some(r))).count();
        for (k, &u) in next.iter().enumerate() {
            if next.len() - k < left {
                break;
            }
            if self.usable(u) {
                self.take(u, ManaType::C, true);
                if self.solve(i + 1) {
                    return true;
                }
                self.untake();
            }
        }
        false
    }

    /// Pays symbol `i` with `n` life (a Phyrexian symbol, or one an effect lets the payer
    /// pay with life), then the rest.
    fn pay_life_instead(&mut self, i: usize, n: u32) -> bool {
        if !self.phyrexian_life || self.life_used + self.damage_in_use() + n > self.life {
            return false;
        }
        self.life_used += n;
        self.symbol_life += n;
        if self.solve(i + 1) {
            return true;
        }
        self.life_used -= n;
        self.symbol_life -= n;
        false
    }

    /// Pays the generic mana `i` of X with a unit that makes mana of one of `colors` (one
    /// not used for X yet, if each must differ), then the rest.
    ///
    /// X's units are interchangeable symbols (CR 107.3a), so which units pay them matters,
    /// not in which order: trying every unit for each of them in turn would try every
    /// ordering of the same units (exponential in X: Atalya, Samite Master's "Spend only
    /// white mana on X" with two dozen Plains hung `mtg-sim`). Instead:
    ///
    /// - (order) The units that could pay X are put in one order `x_order` as the first
    ///   unit of X is paid (those that can make the first of X's colors first, then by
    ///   [`Planner::x_order_key`]: each source's units together, a source in use before
    ///   one that isn't), and the units paying X are taken in that
    ///   order: each one after the one before it (`x_next`). So each set of units is tried
    ///   once, not once per ordering.
    /// - (R1) Of a source's units that are alike (or of the pool's), the earlier ones are
    ///   taken first: a unit is skipped while an earlier one like it is still free (it could
    ///   never be taken any more).
    /// - (R2) Of interchangeable sources ([`Planner::twins`]: twenty Plains, Manascape
    ///   Refractor's twenty copies of "{T}: Add {W}"), a later one pays no more units of X
    ///   than the one before it.
    ///
    /// Why this loses no payment. Let S be the state as the first unit of X is paid and T
    /// any set of units (with the type each pays as) the planner could pay the rest of X
    /// with, in some order, such that the rest of the cost can then be paid.
    ///
    /// 1. Taking T in `x_order` is possible too, and ends in the same state. The state after
    ///    a take depends only on the set taken: which units are used, how many units of each
    ///    source are in use, the life the sources in use cost, the types units of one type
    ///    pay as (a multiset), the colors X was paid with (a set). And each take is
    ///    allowed in the new order: a unit is open; two conflicting sources are never both
    ///    in T (conflicts are symmetric); the sources in use, the life they cost and the
    ///    objects their costs take only grow along the way, up to what T as a whole was
    ///    allowed (affordability and `sac_blocked_all` are monotone: fewer activations never
    ///    need more objects); a source's units of one type have the same types, so a type
    ///    that fits all of T's fits each part of it; and a later activation of an ability
    ///    (`prev_copy`) comes after the earlier one in `x_order`: they have the same key and
    ///    the earlier activation's units come first among the sources (`sources_inner`
    ///    lists them in order), unless the earlier one is in use already.
    /// 2. Some such set T' satisfies R1 and R2. Interchangeable sources (twins in S, an
    ///    equivalence) can be permuted, and so can a source's units that are alike and free:
    ///    neither changes anything the planner looks at but which object is which, so it
    ///    maps T to another such set. Permute the twins so that each pays no more units of X
    ///    than the one before it, then each source's alike units so that the earlier ones
    ///    are the ones taken. (The rest of the cost is paid as before up to that renaming:
    ///    the search after X tries every candidate, except [`Planner::fill_generic`], which
    ///    relies on [`Planner::capacity`] being exact for generic mana, and capacity counts
    ///    twins alike.)
    /// 3. The search takes T' (or succeeds before): each unit of X tries every free unit at
    ///    or after `x_next`, in order, that R1 and R2 allow, as each type of X it can be
    ///    (one type is enough for a unit whose type matters nowhere else: no units of one
    ///    type, no distinct colors). By 1, T''s units are usable when their turn comes, in
    ///    order; R1 and R2 can be checked as each is taken, as everything before it in
    ///    `x_order` is settled by then (a source's units are together, a twin comes after
    ///    the twin before it), so they never skip a unit of T'. `enough_units` only
    ///    refuses states nothing can complete.
    ///
    /// The units of X then cost polynomial time: R1 and R2 leave one way to take a number
    /// of units from each kind of source.
    fn pay_x(&mut self, i: usize, colors: ColorSet) -> bool {
        if i == 0 || !matches!(self.reqs[i - 1], Req::XOf(_)) {
            self.start_x(colors);
        }
        let start = self.x_next;
        let units = self.units;
        for q in start..self.x_order.len() {
            let u = self.x_order[q];
            if !self.usable(u) || !self.x_turn(u, q) {
                continue;
            }
            // The type it pays as matters elsewhere only for units of one type and for X
            // whose mana must be of different colors.
            let one_type = units[u].one_type && units[u].source.is_some();
            for c in Color::ALL {
                if !colors.contains(c) || (self.x_distinct && self.x_used.contains(c)) {
                    continue;
                }
                let t = ManaType::from_color(c);
                if !units[u].generic_ok || !units[u].types.contains(&t) || !self.fits(u, t) {
                    continue;
                }
                let before = self.x_used;
                self.x_used.insert(c);
                self.take(u, t, true);
                self.x_next = q + 1;
                if self.solve(i + 1) {
                    return true;
                }
                self.untake();
                self.x_used = before;
                if !one_type && !self.x_distinct {
                    break;
                }
            }
        }
        self.x_next = start;
        false
    }

    /// The order the units paying X are taken in ([`Planner::pay_x`]): pool mana first,
    /// then sources in use, then the others (as in [`Planner::candidates`]: those whose use
    /// costs life or deals damage last, otherwise by [`ManaSource::cost_rank`], the less
    /// flexible first), each source's units together.
    fn x_order_key(&self, u: usize) -> (bool, bool, bool, bool, u8, usize) {
        let unit = &self.units[u];
        match unit.source {
            None => (false, false, false, false, 0, unit.types.len()),
            Some(s) => {
                let in_use = self.in_use[s] > 0;
                let types = self.source_units[s]
                    .iter()
                    .map(|&v| self.units[v].types.len())
                    .min()
                    .unwrap_or(0);
                (
                    true,
                    self.source_life[s] > 0,
                    self.source_damage[s] > 0 && !in_use,
                    !in_use,
                    if in_use { 0 } else { self.rank[s] },
                    types,
                )
            }
        }
    }

    /// As the first unit of X is paid: the order its units are taken in, and each source's
    /// twin before it in that order.
    fn start_x(&mut self, colors: ColorSet) {
        let allowed: Vec<ManaType> = Color::ALL
            .iter()
            .filter(|c| colors.contains(**c))
            .map(|c| ManaType::from_color(*c))
            .collect();
        let mut order: Vec<usize> = (0..self.units.len())
            .filter(|&u| {
                let unit = &self.units[u];
                self.open(u) && unit.generic_ok && unit.types.iter().any(|t| allowed.contains(t))
            })
            .collect();
        // The units of a source (or the pool's unit) that can make the first of X's colors
        // come first, as each unit pays X as the first of them it can (Soul Burn: "the
        // amount of {B} spent on X").
        let first = |v: usize| {
            let unit = &self.units[v];
            allowed
                .iter()
                .position(|t| unit.generic_ok && unit.types.contains(t))
                .unwrap_or(usize::MAX)
        };
        let first_of = |u: usize| match self.units[u].source {
            None => first(u),
            Some(s) => self.source_units[s]
                .iter()
                .map(|&v| first(v))
                .min()
                .unwrap_or(usize::MAX),
        };
        order.sort_by_key(|&u| (first_of(u), self.x_order_key(u), u));
        self.x_pos.iter_mut().for_each(|p| *p = usize::MAX);
        for (q, &u) in order.iter().enumerate() {
            self.x_pos[u] = q;
        }
        // Each source's twin before it: the last source of its class so far, in order.
        self.x_twin_prev.iter_mut().for_each(|p| *p = None);
        let mut classes: Vec<(usize, usize)> = Vec::new();
        let mut seen: Vec<usize> = Vec::new();
        for &u in &order {
            let Some(s) = self.units[u].source else {
                continue;
            };
            if seen.contains(&s) {
                continue;
            }
            seen.push(s);
            match classes.iter_mut().find(|(first, _)| self.twins(*first, s)) {
                Some((_, last)) => {
                    self.x_twin_prev[s] = Some(*last);
                    *last = s;
                }
                None => classes.push((s, s)),
            }
        }
        self.x_order = order;
        self.x_next = 0;
    }

    /// Whether unit `u`, at place `q` of `x_order`, may be the next to pay X (R1 and R2 of
    /// [`Planner::pay_x`]): no earlier unit like it of its source (or of the pool) is still
    /// free, and its source would then pay no more units of X than its twin before it.
    fn x_turn(&self, u: usize, q: usize) -> bool {
        let unit = &self.units[u];
        let earlier_alike = |v: usize| {
            v != u && !self.used[v] && self.x_pos[v] < q && same_unit(&self.units[v], unit)
        };
        match unit.source {
            // The pool's units come first (`solve_payment`).
            None => !(0..self.units.len())
                .take_while(|&v| self.units[v].source.is_none())
                .any(earlier_alike),
            Some(s) => {
                !self.source_units[s].iter().any(|&v| earlier_alike(v))
                    && self.x_twin_prev[s].is_none_or(|r| self.in_use[r] > self.in_use[s])
            }
        }
    }

    /// Whether sources `a` and `b` are interchangeable in the payment as it stands: swapping
    /// them (and their units) changes nothing the planner looks at. Neither takes part in
    /// the matching of sacrifices or is an activation of an ability another activation
    /// follows; they cost the same life and deal the same damage; the same number of their
    /// units are in use, alike units on each side, free alike; their units of one type pay
    /// the same types; and they conflict with nothing, or are abilities of one permanent
    /// that conflict with each other and alike with the rest.
    fn twins(&self, a: usize, b: usize) -> bool {
        let chained =
            |s: usize| self.prev_copy[s].is_some() || self.prev_copy.iter().any(|p| *p == Some(s));
        let lone = |s: usize| !self.conflict[s].contains(&true);
        if a == b
            || self.sac_relevant(a)
            || self.sac_relevant(b)
            || chained(a)
            || chained(b)
            || self.source_life[a] != self.source_life[b]
            || self.source_damage[a] != self.source_damage[b]
            || self.in_use[a] != self.in_use[b]
            || (self.most_sacrificed.is_some() && self.sac[a].self_sac != self.sac[b].self_sac)
        {
            return false;
        }
        let conflicts_alike = (lone(a) && lone(b))
            || (self.sac[a].obj == self.sac[b].obj
                && self.conflict[a][b]
                && (0..self.conflict.len())
                    .all(|x| x == a || x == b || self.conflict[a][x] == self.conflict[b][x]));
        if !conflicts_alike {
            return false;
        }
        let mut pa = self.one_paid[a].clone();
        let mut pb = self.one_paid[b].clone();
        pa.sort();
        pb.sort();
        if pa != pb {
            return false;
        }
        // The same units, used alike: match each of `a`'s with one of `b`'s.
        let (ua, ub) = (&self.source_units[a], &self.source_units[b]);
        if ua.len() != ub.len() {
            return false;
        }
        let mut matched = vec![false; ub.len()];
        ua.iter().all(|&x| {
            let m = ub.iter().enumerate().position(|(k, &y)| {
                !matched[k]
                    && self.used[x] == self.used[y]
                    && same_unit(&self.units[x], &self.units[y])
            });
            m.map(|k| matched[k] = true).is_some()
        })
    }

    /// Pays symbol `i` with each usable unit `pred` accepts in turn, as the first type
    /// `pred` gives for it, until the rest of the cost can be paid too. A unit of one type
    /// ([`ManaSource::one_type`]) is tried as each type `pred` gives that fits its source's
    /// others ([`Planner::fits`]): the half of a hybrid symbol it pays as decides what they
    /// may pay (Gilded Lotus pays {W/U}{U}{U/B} as {U}{U}{U}, CR 107.4e). Any other unit
    /// pays the rest of the cost the same whichever type it pays this symbol as.
    ///
    /// What failed for a symbol isn't tried again for an equal one after it: with the two the
    /// other way around it's the same payment ({U}{U} from an Island and a Tropical Island).
    fn try_each(&mut self, i: usize, pred: &dyn Fn(&Unit) -> [Option<ManaType>; 2]) -> bool {
        let units = self.units;
        // Snow mana of any type pays {S}; every other symbol here takes a type.
        let specific = !matches!(self.reqs[i], Req::Snow);
        let (outer, start) = (self.equal_from, self.failed.len());
        if i == 0 || self.reqs[i - 1] != self.reqs[i] {
            self.equal_from = start;
        }
        for u in self.candidates() {
            let one_type = specific && units[u].one_type && units[u].source.is_some();
            for t in pred(&units[u]).into_iter().flatten() {
                if specific && !self.fits(u, t) || self.failed[self.equal_from..].contains(&(u, t))
                {
                    continue;
                }
                self.take(u, t, specific);
                if self.solve(i + 1) {
                    return true;
                }
                self.untake();
                self.failed.push((u, t));
                if !one_type {
                    break;
                }
            }
        }
        self.failed.truncate(start);
        self.equal_from = outer;
        false
    }

    /// Pays `need` generic mana. Any usable unit pays generic mana, so this needs no
    /// search: take units in order of preference, skipping any whose use would leave too
    /// few (such as the only ability of a permanent that makes two mana).
    fn fill_generic(&mut self, need: usize) -> bool {
        if !self.enough_generic(need) {
            return false;
        }
        let start = self.assign.len();
        let units = self.units;
        for left in (0..need).rev() {
            let mut took = false;
            for u in self.candidates() {
                if !units[u].generic_ok || (units[u].card.is_some() && self.cards_left == 0) {
                    continue;
                }
                let t = units[u].types.first().copied().unwrap_or(ManaType::C);
                self.take(u, t, false);
                if self.enough_generic(left) {
                    took = true;
                    break;
                }
                self.untake();
            }
            if !took {
                while self.assign.len() > start {
                    self.untake();
                }
                return false;
            }
        }
        true
    }

    /// Whether `need` more generic mana can still be paid: with mana that may pay it, and
    /// with cards exiled for delve, `cards_left` at most. The two counts are exact together:
    /// what a permanent gives with its card is at most one more than what it gives as mana
    /// alone, so each card not counted takes away exactly one.
    fn enough_generic(&self, need: usize) -> bool {
        // Mana that can't pay generic mana costs doesn't count.
        let mana = |u: &Unit| u.generic_ok && u.card.is_none();
        self.capacity(&|u| u.generic_ok) >= need
            && (!self.units.iter().any(|u| u.card.is_some())
                || self.capacity(&mana) + self.cards_left >= need)
    }
}

/// `spend` with how `p` may pay added (see [`pay_mana`]).
fn payer_spend(g: &Game, p: PlayerId, spend: &SpendContext) -> SpendContext {
    let mut adjusted = spend.clone();
    adjusted.pay_life_for = crate::payment_rules::life_for_mana(g, p);
    adjusted.rules = crate::kw::spend_rules::with_player_rules(g, p, &spend.rules);
    if crate::as_though::spends_as_any_color(g, p) {
        adjusted.any_color = ManaType::ALL.to_vec();
    }
    adjusted
}

/// Whether the mana already in `p`'s mana pool pays `cost` (no mana ability activated,
/// no life paid for Phyrexian mana).
pub fn pool_pays(g: &Game, p: PlayerId, cost: &ManaCost, spend: &SpendContext) -> bool {
    let spend = payer_spend(g, p, spend);
    find_payment_with(
        &g.player(p).mana_pool.mana,
        cost,
        &spend,
        0,
        &usable_pool(g, p, &spend),
    )
    .is_some()
}

/// [`plan_payment`] as [`pay_mana`] would make it for the payer `p` (what they may pay with
/// life, and how they may spend mana, CR 609.4b).
pub(crate) fn plan_payment_by(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Vec<(ManaSource, Vec<ManaType>)>> {
    plan_payment(g, p, cost, &payer_spend(g, p, spend), reserve)
}

/// Activates one mana ability a payment planned (CR 601.2g), making the `types` planned
/// from it. Returns whether it was activated.
pub(crate) fn activate_planned(
    g: &mut Game,
    p: PlayerId,
    src: &ManaSource,
    types: Vec<ManaType>,
    reserve: Option<ObjectId>,
) -> bool {
    g.mana_hint = Some(types);
    let prev = std::mem::replace(&mut g.mana_reserve, reserve);
    let r = g.activate_ability(p, src.obj, src.ability.uid);
    g.mana_reserve = prev;
    g.mana_hint = None;
    r.is_ok()
}

/// Pays a mana cost: activates planned mana abilities, then spends mana from the pool.
/// Returns the types of mana spent.
pub fn pay_mana(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Vec<ManaType>> {
    // How the payer may pay: symbols they may pay with life instead ("For each {B} in a
    // cost, you may pay 2 life rather than pay that mana"), and with mana that may be spent
    // as though it were mana of any color, any mana pays the X a spell or ability limits to
    // mana of particular colors (CR 609.4b).
    let adjusted = payer_spend(g, p, spend);
    let spend = &adjusted;
    // Prefer paying from the pool if possible (without life for Phyrexian if mana suffices).
    let try_pool = |g: &Game, allow_life: u32| {
        let pool = &g.player(p).mana_pool.mana;
        let usable = usable_pool(g, p, spend);
        let plan = find_payment_with(pool, cost, spend, allow_life, &usable)?;
        // Word of Command: some mana of each activation is to be spent, if it can be.
        let groups = crate::player_control::unspent_activations(g, p);
        if groups.is_empty() {
            return Some(plan);
        }
        find_payment_covering(pool, cost, spend, allow_life, &usable, &groups).or(Some(plan))
    };
    // Permanents are sacrificed for their own mana also for the cards another part of the cost
    // then exiles from the graveyard (`cost_order::spend_with_fed_cards`), whatever's in the
    // pool.
    let plan_now = try_pool(g, 0).filter(|_| spend.fed.needed.is_empty());
    if plan_now.is_none() {
        let pool_len = g.player(p).mana_pool.mana.len();
        // A plan that keeps what the cost's other parts take (CR 601.2g–h); if there's
        // none, the mana alone, as a player could activate mana abilities and then find
        // the rest of the cost unpayable: the attempt is then reversed (CR 734.1). (The
        // list of castable spells has only the first kind, `can_pay_cost_optimistic`.)
        let lax = SpendContext {
            cost_needs: Vec::new(),
            fed: Default::default(),
            ..spend.clone()
        };
        let (plan, kept) = match plan_payment(g, p, cost, spend, reserve) {
            Some(plan) => (plan, need_infos(spend)),
            None if !spend.cost_needs.is_empty() => {
                (plan_payment(g, p, cost, &lax, reserve)?, Vec::new())
            }
            None => return None,
        };
        // What each activation takes, then what the cost's other parts take once the mana
        // abilities are activated.
        let mut infos: Vec<SacInfo> = plan.iter().map(|(s, _)| s.sac_info()).collect();
        infos.extend(kept);
        // The cards the activations put into the graveyard for another part of the cost.
        let mut fed: Vec<ObjectId> = Vec::new();
        let last_feeding = plan.iter().rposition(|(s, _)| s.delved);
        for (k, (src, types)) in plan.into_iter().enumerate() {
            // Triggered mana abilities (CR 605.4a, "whenever enchanted land is tapped for
            // mana, ... adds an additional {G}") may already have added enough.
            if !src.delved && try_pool(g, 0).is_some() {
                if last_feeding.is_none_or(|l| l < k) {
                    break;
                }
                continue;
            }
            if let Some(id) = src.offer {
                // A special action taken as the mana payment is made (CR 605.3a, 116.2c).
                g.mana_hint = Some(types);
                let sa = crate::decision::SpecialAction::Offer { id };
                let r = crate::special_actions::perform(g, p, &sa);
                g.mana_hint = None;
                if !matches!(r, Some(Ok(()))) {
                    return None;
                }
                continue;
            }
            if !g.is_live(src.obj) || g.obj(src.obj).zone != Zone::Battlefield {
                continue;
            }
            // A mana ability that costs mana (CR 605.3a): its cost is paid with the mana
            // planned for it, so the pool's other mana stays for the cost being paid.
            let mut held = Vec::new();
            if src.mana.is_some() {
                let pool = &mut g.players[p.idx()].mana_pool.mana;
                for i in (0..pool_len.min(pool.len())).rev() {
                    if !src.cost_pool.contains(&i) {
                        held.push(pool.remove(i));
                    }
                }
                held.reverse();
            }
            let mut keep = kept_for_later(g, &infos[k..]);
            keep.extend(fed.iter().copied());
            let prev_keep = std::mem::replace(&mut g.mana_keep, keep);
            let activated = activate_planned(g, p, &src, types, reserve);
            g.mana_keep = prev_keep;
            if !held.is_empty() {
                g.players[p.idx()].mana_pool.mana.splice(0..0, held);
            }
            if !activated {
                return None;
            }
            if src.delved {
                fed.push(g.current(src.obj));
            }
        }
    }
    // The life left after any life paid for mana (CR 119.4).
    let max_life = if crate::rule_statics::payment::forbids_life(g, p, spend.cost_of) {
        0
    } else {
        payable_life(g, p)
    };
    let plan = try_pool(g, 0).or_else(|| try_pool(g, max_life))?;
    if plan.life > 0 && !g.pay_life(p, plan.life) {
        return None;
    }
    // The life paid for the spell or ability being paid for (Phyrexian mana).
    let paying_for = spend
        .ability_on_stack
        .or(spend.source.filter(|_| spend.is_spell));
    if let (Some(id), true) = (paying_for, plan.life > 0) {
        if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
            si.cast.life_paid += plan.life;
        }
    }
    if let (true, Some(spell), true) = (spend.is_spell, spend.source, plan.phyrexian > 0) {
        crate::kw::compleated::record_phyrexian_life(g, spell, plan.phyrexian);
    }
    // "The amount of {B} spent on X" (see `payment_rules`).
    if let (true, Some(spell), false) = (spend.is_spell, spend.source, plan.x_indices.is_empty()) {
        let on_x: Vec<ManaType> = plan
            .x_indices
            .iter()
            .map(|i| g.player(p).mana_pool.mana[*i].ty)
            .collect();
        crate::payment_rules::record_x_mana(g, spell, &on_x);
    }
    let mut spent = Vec::new();
    let mut idxs = plan.pool_indices.clone();
    idxs.sort_unstable_by(|a, b| b.cmp(a));
    let mut riders = Vec::new();
    let mut snow = 0;
    let mut snow_types = Vec::new();
    let mut sources = Vec::new();
    for i in idxs {
        let m = g.players[p.idx()].mana_pool.mana.remove(i);
        g.dirty = true;
        spent.push(m.ty);
        snow += m.snow as u32;
        if m.snow {
            snow_types.push(m.ty);
        }
        sources.extend(m.source);
        crate::player_control::note_mana_spent(g, m.activation);
        if let Some(r) = m.rider {
            riders.push(r);
        }
    }
    // "The amount of {S} spent to cast this spell" (CR 107.4h).
    if let (true, Some(spell)) = (spend.is_spell, spend.source) {
        crate::kw::snow_mana::record(g, spell, snow);
    }
    // "If mana from a Treasure was spent to cast it / to activate this ability".
    crate::kw::cast_history::record_payment(g, spend, &spent, sources, &snow_types);
    // "When that mana is spent to cast ..." (CR 106.6): the delayed triggers trigger now
    // and are put on the stack the next time a player would receive priority. "... or
    // activate an ability": the ability on the stack whose cost it paid.
    let spent_on = match (spend.is_spell, spend.source, spend.ability_on_stack) {
        (true, Some(spell), _) => Some((spell, true)),
        (false, _, Some(ability)) => Some((ability, false)),
        _ => None,
    };
    if let Some((spell, is_spell)) = spent_on {
        for r in riders.into_iter().rev() {
            let rctx = Ctx::new(r.source, r.controller);
            let triggers = if is_spell {
                g.matches(spell, &r.spell_filter, &rctx)
            } else {
                r.abilities
            };
            if !triggers {
                continue;
            }
            // An additional effect of the mana applies to the spell now (CR 106.6).
            if r.additional {
                let mut c = rctx.clone();
                c.event = Some(crate::object::EventInfo {
                    object: Some(spell),
                    spell: Some(spell),
                    player: Some(p),
                    ..Default::default()
                });
                g.exec(&r.body.effect, &mut c);
                continue;
            }
            g.trigger_order += 1;
            let ability = AbilityDef::new(
                AbilityKind::Triggered(TriggeredAbility::new(
                    TriggerCond::Custom("mana spent".into()),
                    r.body.clone(),
                )),
                "When that mana is spent",
            );
            let order = g.trigger_order;
            g.pending_triggers.push(crate::game::PendingTrigger {
                source: r.source.unwrap_or(spell),
                controller: r.controller,
                ability,
                // Stamped with its trigger time (CR 603.2, 611.2b).
                event: g.stamped_now(crate::object::EventInfo {
                    object: Some(spell),
                    spell: Some(spell),
                    player: Some(p),
                    ..Default::default()
                }),
                source_lki: None,
                saved: None,
                body: None,
                order,
            });
        }
    }
    Some(spent)
}

/// The objects the first of the planned activations `acts` (the rest of a payment, in
/// order, then what the cost's other parts take) may not sacrifice, exile, discard or tap
/// for its cost: the permanents of the later activations (their abilities, or tapping
/// them, need them: Skirk Prospector's ruling, "be sure to sacrifice Skirk Prospector
/// last"; a cost that taps permanents may still tap one whose later ability doesn't tap
/// or sacrifice it), those its cost could take that would leave the later activations'
/// costs, or the cost's other parts, unpayable ([`match_sacrifices`]), and, for an
/// activation planned with one object ([`ManaSource::exact`]), every other object.
/// Objects already gone, or already tapped, are left out of every activation's
/// candidates.
fn kept_for_later(g: &Game, acts: &[SacInfo]) -> Vec<ObjectId> {
    let Some(first) = acts.first() else {
        return Vec::new();
    };
    // A cost that taps permanents may tap one whose later ability neither taps nor
    // sacrifices it (Birchlore Rangers tapping Heritage Druid before Heritage Druid's
    // ability taps three Elves), as the matching allows.
    let taps = first.tap_count > 0;
    let mut keep: Vec<ObjectId> = acts[1..]
        .iter()
        .filter(|a| !a.offer && (!taps || a.self_sac || a.taps_self))
        .map(|a| a.obj)
        .collect();
    // An activation planned to take one object (Squandered Resources sacrificing the land
    // whose mana was planned) takes no other.
    if first.exact {
        let only = first.pool.first().copied();
        keep.extend(
            g.battlefield
                .iter()
                .chain(
                    g.players
                        .iter()
                        .flat_map(|pl| pl.hand.iter().chain(&pl.graveyard)),
                )
                .copied()
                .filter(|o| Some(*o) != only),
        );
    }
    if first.takes() == 0 || !acts[1..].iter().any(|a| a.takes() > 0) {
        return keep;
    }
    let present = |o: &ObjectId| g.is_live(*o);
    let untapped = |o: &ObjectId| g.is_live(*o) && !g.obj(*o).tapped;
    let acts: Vec<SacInfo> = acts
        .iter()
        .map(|a| SacInfo {
            pool: a.pool.iter().copied().filter(present).collect(),
            tap_pool: a.tap_pool.iter().copied().filter(untapped).collect(),
            ..a.clone()
        })
        .collect();
    let cands: Vec<ObjectId> = acts[0]
        .pool
        .iter()
        .chain(&acts[0].tap_pool)
        .copied()
        .collect();
    let allowed: Vec<ObjectId> = if acts[0].takes() == 1 {
        // Each object it could take with which the rest can still be paid.
        cands
            .iter()
            .copied()
            .filter(|o| match_sacrifices(&acts, Some(*o)).is_some())
            .collect()
    } else {
        // Several objects at once: those one matching gives it, and those no later
        // activation needs in it.
        match match_sacrifices(&acts, None) {
            Some(m) => cands
                .iter()
                .copied()
                .filter(|o| m[0].contains(o) || !m[1..].iter().any(|x| x.contains(o)))
                .collect(),
            None => return keep,
        }
    };
    keep.extend(cands.iter().filter(|o| !allowed.contains(o)));
    keep
}

/// The most life `p` can pay toward a cost (CR 119.4): their life total, or none if they
/// can't lose life (CR 119.8: "a cost that involves having that player pay life can't be
/// paid").
fn payable_life(g: &Game, p: PlayerId) -> u32 {
    if g.cant_lose_life(p) {
        0
    } else {
        g.player(p).life.max(0) as u32
    }
}
