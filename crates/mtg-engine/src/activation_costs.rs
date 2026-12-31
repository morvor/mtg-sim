//! Activated abilities' total costs (CR 602.2b, 601.2f, 118.7, 118.9) and the permissions
//! that relax when or how often abilities may be activated (CR 602.5d, 606.3, 302.6 with
//! 609.4).
//!
//! * [`CostChanges`] is the CR 601.2f ordering shared by spells and abilities: the total
//!   cost is the mana cost, activation cost or alternative cost plus every additional cost
//!   and cost increase, minus every cost reduction, so reductions are collected while the
//!   increases are added and applied after all of them.
//! * "This effect can't reduce the mana in that cost to less than one mana"
//!   ([`CostChange::ReduceGenericMinOne`]) reduces only generic mana, and only while the
//!   cost keeps at least one mana; it never adds mana to a cost.
//! * Cost changes for abilities that target something ("Abilities your opponents activate
//!   that target a Merfolk you control cost {2} more") look at the ability's targets,
//!   which are chosen before its total cost is determined (CR 601.2c, 601.2f). Before
//!   that (while checking whether it could be activated) a reduction is assumed to apply
//!   if the ability could have such a target ([`could_target`]) and an increase not to
//!   (register `castability-is-optimistic`).
//! * Alternative activation costs ("you may pay {0} rather than pay the equip cost of the
//!   first equip ability you activate each turn") are announced as the ability is
//!   activated (CR 601.2b, 118.9a: at most one); the rest of the total cost applies to
//!   them (CR 118.9d). For a keyword ability, the alternative replaces the keyword's cost
//!   only: a cycling ability's "Discard this card" is still paid (CR 702.29a).
//! * [`ActivationPermission`]s: instant timing for abilities that would need sorcery
//!   timing (CR 602.5d, 606.3), loyalty abilities more than once each turn (CR 606.3), and
//!   {T}/{Q} abilities of creatures as though they had haste (CR 302.6, 602.5a, 609.4: it
//!   doesn't grant haste or let them attack).

use crate::ability::*;
use crate::cost_rules::{halves, Half};
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::{ManaCost, ManaSymbol};
use crate::types::*;

/// A cost reduction waiting for every increase to be applied (CR 601.2f).
#[derive(Clone, Debug, PartialEq)]
pub enum Reduction {
    /// {N} less: generic mana, then the generic mana of a waterbend cost (CR 118.7a).
    Generic(u32),
    /// {N} less, keeping at least one mana in the cost.
    GenericMinOne(u32),
    /// Colored mana less; any excess reduces generic mana (CR 118.7b–c).
    Colored(Color, u32),
    /// The given mana symbols less (CR 118.7a–g); `bool`: colored mana only.
    Mana(ManaCost, bool),
}

/// CR 601.2f: increases apply as they're found, reductions after all of them.
#[derive(Clone, Debug, Default)]
pub struct CostChanges {
    pub reductions: Vec<Reduction>,
}

impl CostChanges {
    /// Applies `change` (its values evaluated in `ctx`) to `cost`: an increase or an
    /// additional cost at once, a reduction once [`CostChanges::apply`] is called. Returns
    /// false for changes that are announced choices instead (alternative and optional
    /// costs), which this leaves alone.
    pub fn add(&mut self, g: &Game, cost: &mut Cost, change: &CostChange, ctx: &Ctx) -> bool {
        // The differential harness's capture (`costs_export.rs`; off unless enabled).
        crate::costs_export::change(g, change, ctx);
        let n = |v: &Value| g.eval_value(v, ctx).max(0) as u32;
        match change {
            CostChange::IncreaseGeneric(v) => {
                crate::casting::add_cost(cost, &Cost::mana(ManaCost::generic(n(v))))
            }
            CostChange::IncreaseMana(m) => crate::casting::add_cost(cost, &Cost::mana(m.clone())),
            // A part repeated for each of something ("for each black mana symbol in their
            // activation costs") is counted now, for this spell or ability.
            CostChange::AdditionalCost(c) => crate::casting::add_cost(
                cost,
                &crate::kw::cumulative_upkeep::expand_repeated(g, c, ctx),
            ),
            CostChange::ReduceGeneric(v) => self.reductions.push(Reduction::Generic(n(v))),
            CostChange::ReduceGenericMinOne(v) => {
                self.reductions.push(Reduction::GenericMinOne(n(v)))
            }
            CostChange::ReduceColored(c, v) => self.reductions.push(Reduction::Colored(*c, n(v))),
            CostChange::ReduceMana { mana, colored_only } => self
                .reductions
                .push(Reduction::Mana(mana.clone(), *colored_only)),
            CostChange::AlternativeCost(_)
            | CostChange::AlternativeCostWithFlash(_)
            | CostChange::FlashForAdditionalCost(_)
            | CostChange::OptionalAdditionalCost { .. }
            | CostChange::AdditionalCostChoice(_) => return false,
            // How the cost is paid, not what it is (see `cost_rules::spend_any_type`,
            // `payment_rules`).
            CostChange::SpendAnyType | CostChange::Rule(_) => return false,
        }
        true
    }

    /// Applies the collected reductions to `cost` (CR 118.7), whose hybrid symbols are
    /// already the halves announced for them where that matters (`hybrid_halves::reduced`,
    /// CR 601.2b): reductions by an amount of
    /// mana first, then reductions by mana symbols, where `half` chooses the half of a
    /// hybrid symbol each one uses (CR 118.7e; its index counts the hybrid symbols of the
    /// reductions in the order found).
    ///
    /// CR 601.2f: "If multiple cost reductions apply, the player may apply them in any
    /// order." This order leaves the least to pay (but see [`CostChanges::least`]); the
    /// player is asked when another total is possible ([`CostChanges::totals`], register
    /// entry `cost-reduction-order-asked-when-totals-differ`). Those that "can't reduce the mana in that
    /// cost to less than one mana" go first, while the cost is largest, and among reductions
    /// by mana symbols, those that reduce "only the amount of colored mana you pay" before
    /// those whose colored symbols spill into generic mana (CR 118.7b–c), the "{G} less
    /// for each ..." kind ([`Reduction::Colored`]) included. Otherwise in the order found.
    pub fn apply(&self, cost: &mut Cost, half: impl Fn(usize, &ManaCost, ManaSymbol) -> Half) {
        let first = self.first_hybrid_symbols();
        let mut order: Vec<usize> = (0..self.reductions.len()).collect();
        // (A stable sort.)
        order.sort_by_key(|i| match &self.reductions[*i] {
            Reduction::GenericMinOne(_) => 0,
            Reduction::Generic(_) => 1,
            // Colored-only reductions without hybrid symbols first.
            Reduction::Mana(by, true) if !by.symbols.iter().any(|s| halves(*s).is_some()) => 2,
            Reduction::Colored(..) | Reduction::Mana(..) => 3,
        });
        for i in order {
            self.reductions[i].apply(cost, first[i], &half);
        }
    }

    /// The cost the reductions leave of `cost` by default: the least mana any order can
    /// leave. That's what [`CostChanges::apply`]'s order leaves, except of some costs with
    /// hybrid Phyrexian symbols (see [`CostChanges::colors_compete`]).
    pub fn least(&self, cost: &Cost, half: impl Fn(usize, &ManaCost, ManaSymbol) -> Half) -> Cost {
        if self.colors_compete(cost) {
            return self.totals(cost, half).swap_remove(0);
        }
        let mut least = cost.clone();
        self.apply(&mut least, half);
        least
    }

    /// The different costs the reductions can leave of `cost`, applied in any order (CR
    /// 601.2f): the least mana to pay first (of those that leave as little, the one
    /// [`CostChanges::apply`] leaves).
    pub fn totals(
        &self,
        cost: &Cost,
        half: impl Fn(usize, &ManaCost, ManaSymbol) -> Half,
    ) -> Vec<Cost> {
        /// The most partly reduced costs looked at (a few reductions make a few dozen).
        const MOST: usize = 4000;
        let mut usual = cost.clone();
        self.apply(&mut usual, &half);
        if !self.order_matters(cost) {
            return vec![usual];
        }
        let key = |c: &Cost| (mana_amount(c), format!("{c:?}"));
        let first = self.first_hybrid_symbols();
        let n = self.reductions.len();
        let mut others = std::collections::BTreeMap::new();
        let mut seen = std::collections::BTreeSet::new();
        let mut open = vec![(vec![false; n], cost.clone())];
        while let Some((applied, c)) = open.pop() {
            if seen.len() >= MOST {
                break;
            }
            if !seen.insert((applied.clone(), key(&c))) {
                continue;
            }
            if applied.iter().all(|x| *x) {
                others.insert(key(&c), c);
                continue;
            }
            for i in 0..n {
                // (Of reductions that are the same, the first left.)
                let same = |j: usize| !applied[j] && self.reductions[j] == self.reductions[i];
                if applied[i] || (0..i).any(same) {
                    continue;
                }
                let mut next = c.clone();
                self.reductions[i].apply(&mut next, first[i], &half);
                let mut applied = applied.clone();
                applied[i] = true;
                open.push((applied, next));
            }
        }
        others.remove(&key(&usual));
        let mut all: Vec<Cost> = std::iter::once(usual).chain(others.into_values()).collect();
        // (A stable sort.)
        all.sort_by_key(mana_amount);
        all
    }

    /// Whether the order of the reductions can change what they leave of `cost`: one that
    /// keeps at least one mana in the cost with one that doesn't, one that reduces only
    /// colored mana with one whose colored symbols spill into generic mana, or two by symbols
    /// of different colors where both can reduce the same hybrid Phyrexian symbol of the cost.
    fn order_matters(&self, cost: &Cost) -> bool {
        let floor = |r: &Reduction| matches!(r, Reduction::GenericMinOne(_));
        let colored_only = |r: &Reduction| matches!(r, Reduction::Mana(_, true));
        let spills =
            |r: &Reduction| matches!(r, Reduction::Colored(..) | Reduction::Mana(_, false));
        let any = |f: &dyn Fn(&Reduction) -> bool| self.reductions.iter().any(f);
        any(&floor) && any(&|r| !floor(r))
            || any(&colored_only) && any(&spills)
            || self.colors_compete(cost)
    }

    /// Whether two reductions by mana of different colors can both reduce the same hybrid
    /// Phyrexian symbol of `cost` ({G/U/P}): whichever comes first may take the only symbol
    /// the other could. (The halves of the other hybrid symbols are announced before the
    /// reductions apply, `hybrid_halves`.)
    fn colors_compete(&self, cost: &Cost) -> bool {
        let half_colors = |s: ManaSymbol| -> Vec<Color> {
            let color = |h: Half| match h {
                Half::Color(c) => Some(c),
                _ => None,
            };
            halves(s).into_iter().flatten().filter_map(color).collect()
        };
        let colors: Vec<Vec<Color>> = self
            .reductions
            .iter()
            .map(|r| match r {
                Reduction::Colored(c, _) => vec![*c],
                Reduction::Mana(by, _) => by
                    .symbols
                    .iter()
                    .flat_map(|s| match s {
                        ManaSymbol::Colored(c) | ManaSymbol::Phyrexian(c) => vec![*c],
                        s => half_colors(*s),
                    })
                    .collect(),
                Reduction::Generic(_) | Reduction::GenericMinOne(_) => vec![],
            })
            .collect();
        cost.mana.iter().flat_map(|m| &m.symbols).any(|s| {
            let ManaSymbol::PhyrexianHybrid(a, b) = *s else {
                return false;
            };
            let (with_a, with_b): (Vec<bool>, Vec<bool>) = colors
                .iter()
                .map(|c| (c.contains(&a), c.contains(&b)))
                .unzip();
            // (Two different reductions, one by each color.)
            (0..colors.len()).any(|i| with_a[i] && (0..colors.len()).any(|j| j != i && with_b[j]))
        })
    }

    /// Whether one of the reductions "can't reduce the mana in that cost to less than one
    /// mana".
    pub fn keep_one_mana(&self) -> bool {
        let keeps = |r: &Reduction| matches!(r, Reduction::GenericMinOne(n) if *n > 0);
        self.reductions.iter().any(keeps)
    }

    /// For each reduction, how many hybrid symbols the ones found before it have.
    fn first_hybrid_symbols(&self) -> Vec<usize> {
        let mut n = 0;
        self.reductions
            .iter()
            .map(|r| {
                let first = n;
                if let Reduction::Mana(by, _) = r {
                    n += by.symbols.iter().filter(|s| halves(**s).is_some()).count();
                }
                first
            })
            .collect()
    }
}

impl Reduction {
    /// Applies this reduction to `cost`; `first`: the index of its first hybrid symbol.
    fn apply(
        &self,
        cost: &mut Cost,
        first: usize,
        half: impl Fn(usize, &ManaCost, ManaSymbol) -> Half,
    ) {
        match self {
            Reduction::Generic(n) => {
                let left = match cost.mana.as_mut() {
                    Some(m) => crate::cost_rules::reduce_generic_component(m, *n),
                    None => *n,
                };
                // CR 601.2f: then the generic mana of a waterbend cost, part of the total
                // cost too.
                crate::kwa::bending::reduce_waterbend_generic(cost, left);
            }
            Reduction::GenericMinOne(n) => reduce_keeping_one_mana(cost, *n),
            // "{G} less for each ...": each {G} spills into generic mana when the cost has
            // no green mana left (CR 118.7b–c), a waterbend cost's included (CR 601.2f).
            Reduction::Colored(c, n) => {
                let mut none = ManaCost::default();
                let m = cost.mana.as_mut().unwrap_or(&mut none);
                let left = (0..*n)
                    .map(|_| crate::cost_rules::reduce_one_colored(m, *c, false))
                    .sum();
                crate::kwa::bending::reduce_waterbend_generic(cost, left);
            }
            Reduction::Mana(by, colored_only) => {
                let mut none = ManaCost::default();
                let m = cost.mana.as_mut().unwrap_or(&mut none);
                let left = crate::cost_rules::reduce_by(m, by, *colored_only, |i, cur, s| {
                    half(first + i, cur, s)
                });
                crate::kwa::bending::reduce_waterbend_generic(cost, left);
            }
        }
    }
}

/// CR 601.2f: "If multiple cost reductions apply, the player may apply them in any order."
/// `totals`: the total costs the orders give (with how much of each X still represents),
/// the cheapest first. If they differ, `p` chooses one; by default, the cheapest. They're
/// compared, and shown, with the minimum total cost `raised` applies to them after the
/// reductions (Trinisphere; one cost for each way of paying the symbols it depends on).
/// Only the cheapest and those `payable` says could be paid are offered, as for optional
/// costs: a total the player can't pay would only reverse the spell or ability (CR 734.1).
pub fn choose_total(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    totals: Vec<(Cost, u32)>,
    raised: impl Fn(&Game, &Cost) -> Vec<Cost>,
    payable: impl Fn(&Game, &Cost) -> bool,
) -> (Cost, u32) {
    let mut different: Vec<(Cost, u32)> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for t in totals {
        let ways = raised(g, &t.0);
        let key = format!("{ways:?}");
        if !seen.contains(&key) && (different.is_empty() || ways.iter().any(|c| payable(g, c))) {
            labels.push(match &ways[..] {
                [one] => total_label(one),
                _ => total_label(&t.0),
            });
            seen.push(key);
            different.push(t);
        }
    }
    let i = g.ask_option(
        p,
        source,
        "Apply the cost reductions in the order that makes the total cost",
        labels,
    );
    crate::costs_export::reductions_ordered(i > 0);
    different.swap_remove(i)
}

/// The mana of a total cost, as a choice between total costs shows it.
fn total_label(c: &Cost) -> String {
    let mut label = match &c.mana {
        Some(m) if !m.symbols.is_empty() => m.to_string(),
        _ => "{0}".into(),
    };
    let w = waterbend_generic(c);
    if w > 0 {
        label.push_str(&format!(" and waterbend {{{w}}}"));
    }
    label
}

/// The mana `cost` asks for: its mana component (with X already announced) and the
/// generic mana of a waterbend cost.
pub(crate) fn mana_amount(cost: &Cost) -> u32 {
    cost.mana.as_ref().map_or(0, |m| m.mana_value()) + waterbend_generic(cost)
}

fn waterbend_generic(cost: &Cost) -> u32 {
    cost.parts
        .iter()
        .map(|p| match p {
            CostPart::Effect(e) => match &**e {
                Effect::KeywordAction {
                    action: KeywordAction::Waterbend,
                    n: Value::Const(k),
                    ..
                } => (*k).max(0) as u32,
                _ => 0,
            },
            _ => 0,
        })
        .sum()
}

/// "Costs {N} less ... This effect can't reduce the mana in that cost to less than one
/// mana": generic mana only (never colored or snow mana), and only as far as the cost
/// keeps one mana; a cost with no mana is left alone.
pub fn reduce_keeping_one_mana(cost: &mut Cost, n: u32) {
    let total = mana_amount(cost);
    let n = n.min(total.saturating_sub(1));
    if n == 0 {
        return;
    }
    let left = match cost.mana.as_mut() {
        Some(m) => {
            let before = m.generic_amount();
            m.reduce_generic(n);
            n - (before - m.generic_amount())
        }
        None => n,
    };
    crate::kwa::bending::reduce_waterbend_generic(cost, left);
}

/// Whether an activated ability is of the kind `class` names.
pub fn class_matches(class: AbilityClass, a: &Ability, act: &ActivatedAbility) -> bool {
    match class {
        AbilityClass::Any => true,
        AbilityClass::Loyalty => act.is_loyalty,
        AbilityClass::Mana => act.is_mana_ability,
        AbilityClass::Keyword(k) => crate::keyword_impls::ability_from_keyword(a) == Some(k),
    }
}

/// Whether `p` activated an ability of the kind `class` describes (of a source matching
/// `sources`, relative to `ctx`) earlier this turn.
fn activated_one_this_turn(g: &Game, p: PlayerId, scope: &AbilityScope, ctx: &Ctx) -> bool {
    g.history.activated.iter().any(|(who, src, uid)| {
        *who == p
            && g.obj(*src).chars.abilities.iter().any(|a| {
                a.uid == *uid
                    && matches!(&a.kind, AbilityKind::Activated(act)
                        if class_matches(scope.class, a, act)
                            && (!scope.nonmana || !act.is_mana_ability))
            })
            && (matches!(scope.sources, Filter::Any) || g.matches(*src, &scope.sources, ctx))
    })
}

/// Whether the ability `a` of `src` that `p` activates (or would activate) is one of the
/// abilities `scope` describes, relative to `ctx` (the effect's source and controller).
/// `stack`: the ability on the stack, once its targets are chosen; before that, a
/// requirement on its targets is assumed met when `optimistic`, if it could have such a
/// target, and not met otherwise.
#[allow(clippy::too_many_arguments)]
pub fn scope_matches(
    g: &Game,
    scope: &AbilityScope,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
    stack: Option<ObjectId>,
    optimistic: bool,
    ctx: &Ctx,
) -> bool {
    if !class_matches(scope.class, a, act) || (scope.nonmana && act.is_mana_ability) {
        return false;
    }
    if !g.matches(src, &scope.sources, ctx) {
        return false;
    }
    if let Some(t) = &scope.targeting {
        let met = match stack {
            Some(id) => g.matches(id, &Filter::Targets(Box::new(t.clone())), ctx),
            None => optimistic && could_target(g, p, src, act, &|o| g.matches(o, t, ctx)),
        };
        if !met {
            return false;
        }
    }
    if !scope.first_each_turn {
        return true;
    }
    match &scope.targeting {
        // "The first activated ability you activate during your turn that targets a
        // creature you control": the first one this turn with such a target.
        Some(t) => !activated_one_targeting_this_turn(g, p, stack, t, ctx),
        None => !activated_one_this_turn(g, p, scope, ctx),
    }
}

/// Whether the ability `act` of `src` could have, activated by `p`, an object as a target that
/// is `such`, as far as that can be told before anything is chosen: a target that depends on X,
/// a chosen type or another target may be one.
fn could_target(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    act: &ActivatedAbility,
    such: &dyn Fn(ObjectId) -> bool,
) -> bool {
    let ctx = Ctx::new(Some(src), p);
    let modes = act.body.modal.iter().flat_map(|m| &m.modes);
    let mut specs = act
        .body
        .targets
        .iter()
        .chain(modes.flat_map(|m| m.targets.iter()));
    specs.any(|s| {
        s.per_player.is_some()
            || s.related_to.is_some()
            || s.chosen_by_opponent
            || serde_json::to_string(&s.what).map_or(true, |j| {
                ["\"X\"", "\"ChosenType\"", "\"Target\""]
                    .iter()
                    .any(|w| j.contains(w))
            })
            || g.legal_target_candidates(s, &ctx, src)
                .iter()
                .any(|e| matches!(e, Entity::Object(o) if such(*o)))
    })
}

/// Whether `p` activated an ability earlier this turn (not the one being activated,
/// `current`) that targeted an object matching `t` as it became its target.
fn activated_one_targeting_this_turn(
    g: &Game,
    p: PlayerId,
    current: Option<ObjectId>,
    t: &Filter,
    ctx: &Ctx,
) -> bool {
    g.turn_events.iter().any(|e| match e {
        crate::events::Event::BecameTarget {
            target: Entity::Object(o),
            by,
            controller,
        } => {
            *controller == p
                && Some(*by) != current
                && matches!(
                    g.obj(*by).stack.as_deref().map(|si| &si.kind),
                    Some(crate::object::StackKind::Activated { .. })
                )
                && g.matches(*o, t, ctx)
        }
        _ => false,
    })
}

fn is_reduction(c: &CostChange) -> bool {
    matches!(
        c,
        CostChange::ReduceGeneric(_)
            | CostChange::ReduceGenericMinOne(_)
            | CostChange::ReduceColored(..)
            | CostChange::ReduceMana { .. }
    )
}

/// Whether the cost modifier `cm` (of a static or effect from `ctx.source`) applies to
/// the ability `a` of `src` that `p` activates. `stack`: as for [`scope_matches`].
#[allow(clippy::too_many_arguments)]
pub fn modifier_applies(
    g: &Game,
    cm: &CostModifier,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
    stack: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    if !g.player_rel_matches(cm.who, p, ctx) {
        return false;
    }
    match &cm.applies_to {
        CostTarget::Abilities(f) => g.matches(src, f, ctx),
        CostTarget::Keyword(k) => crate::keyword_impls::ability_from_keyword(a) == Some(*k),
        CostTarget::KeywordAbilitiesOf(k, f) => {
            crate::keyword_impls::ability_from_keyword(a) == Some(*k) && g.matches(src, f, ctx)
        }
        // CR 606.4: the cost of a loyalty ability may be modified by other effects.
        CostTarget::LoyaltyAbilities(f) => act.is_loyalty && g.matches(src, f, ctx),
        CostTarget::ActivatedAbilities(scope) => scope_matches(
            g,
            scope,
            p,
            src,
            a,
            act,
            stack,
            is_reduction(&cm.change),
            ctx,
        ),
        CostTarget::Spells(_) | CostTarget::ThisSpell => false,
    }
}

/// An alternative cost `p` may pay rather than the activation cost of the ability `a` of
/// `src` (CR 118.9): (the effect's source, the cost).
pub fn alternative_costs(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
) -> Vec<(ObjectId, Cost)> {
    let mut out = Vec::new();
    for (s, ctl, cm) in &g.statics.cost_modifiers {
        let CostChange::AlternativeCost(c) = &cm.change else {
            continue;
        };
        let ctx = Ctx::new(Some(*s), *ctl);
        if modifier_applies(g, cm, p, src, a, act, None, &ctx) {
            out.push((*s, c.clone()));
        }
    }
    out
}

/// The activation cost of `act` with `alt` paid rather than its cost: for an ability a
/// keyword defines ("Cycling [cost]" is "[Cost], Discard this card: ...", CR 702.29a),
/// the parts the keyword adds to its cost are still paid.
pub fn with_alternative(
    g: &Game,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
    alt: &Cost,
) -> Cost {
    // (Cost parts are compared by their description.)
    let key = |c: &CostPart| format!("{c:?}");
    let mut cost = alt.clone();
    let kw_cost = crate::keyword_impls::ability_from_keyword(a).and_then(|k| {
        g.obj(src)
            .chars
            .keywords()
            .find(|kw| {
                kw.kind == k
                    && kw.cost.as_ref().is_some_and(|c| {
                        c.mana == act.cost.mana
                            && c.parts
                                .iter()
                                .all(|x| act.cost.parts.iter().any(|y| key(x) == key(y)))
                    })
            })
            .and_then(|kw| kw.cost.clone())
    });
    if let Some(kc) = kw_cost {
        let mut own: Vec<String> = kc.parts.iter().map(key).collect();
        for part in &act.cost.parts {
            match own.iter().position(|x| *x == key(part)) {
                Some(i) => {
                    own.remove(i);
                }
                None => cost.parts.push(part.clone()),
            }
        }
    }
    cost
}

/// The activation permissions that apply to `p` activating the ability `a` of `src`.
fn permissions<'g>(
    g: &'g Game,
    p: PlayerId,
    src: ObjectId,
    a: &'g Ability,
    act: &'g ActivatedAbility,
) -> impl Iterator<Item = &'g ActivationPermission> + 'g {
    g.statics.other.iter().filter_map(move |(s, ctl, e)| {
        let StaticEffect::ActivationPermission(perm) = e else {
            return None;
        };
        let ctx = Ctx::new(Some(*s), *ctl);
        (*ctl == p && scope_matches(g, &perm.scope, p, src, a, act, None, false, &ctx))
            .then_some(perm)
    })
}

/// Whether `p` may activate the ability any time they could cast an instant although it
/// would need sorcery timing (CR 602.5d, 606.3).
pub fn instant_timing_allowed(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
) -> bool {
    permissions(g, p, src, a, act).any(|x| x.instant_timing)
}

/// "You may activate ~'s loyalty ability N more times this turn" (Comet, Stellar Pup): that
/// one ability of the permanent, not other loyalty abilities it has.
#[derive(Clone, Copy, Debug)]
pub struct ExtraLoyaltyActivations {
    /// The ability's uid.
    pub ability: u64,
    /// How many more times it may be activated.
    pub n: u32,
    /// How often it had been activated this turn as this was allowed: those activations
    /// aren't among the N.
    pub after: u32,
}

/// Whether `p` may activate the loyalty ability `a` of `src` once more this turn (CR 606.3:
/// only if no loyalty ability of it was activated yet, unless an effect says otherwise;
/// several "twice rather than only once" effects don't add up).
pub fn loyalty_activation_left(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    a: &Ability,
    act: &ActivatedAbility,
) -> bool {
    // The activations of any of its loyalty abilities.
    let any = permissions(g, p, src, a, act)
        .filter_map(|x| x.loyalty_per_turn)
        .fold(1, u32::max)
        + crate::game_rules::extra_loyalty_activations(g, p, src);
    // Those only for one of them: each covers activations of that ability since it was
    // allowed. What they don't cover, with this activation, has to be among the others.
    let mut extra = crate::kw::extra_loyalty_activations(g, p, src);
    extra.sort_by_key(|x| std::cmp::Reverse(x.after));
    let o = g.obj(src);
    let mut total: std::collections::BTreeMap<u64, u32> = o
        .activations_this_turn
        .iter()
        .filter(|(uid, _)| o.loyalty_activations_this_turn.contains_key(uid))
        .map(|(uid, n)| (*uid, *n))
        .collect();
    *total
        .entry(crate::text_change::root_uid(a.uid))
        .or_insert(0) += 1;
    let uncovered: u32 = total
        .into_iter()
        .map(|(uid, n)| {
            // The latest allowances first: they cover only the latest activations.
            let covered = extra
                .iter()
                .filter(|x| crate::text_change::root_uid(x.ability) == uid)
                .fold(0, |c, x| c + x.n.min(n.saturating_sub(x.after + c)));
            n - covered
        })
        .sum();
    uncovered <= any
}

/// Whether `p` may activate {T}/{Q} abilities of the creature `src` as though it had
/// haste (CR 302.6, 609.4).
pub fn as_though_haste(g: &Game, p: PlayerId, src: ObjectId) -> bool {
    g.statics.other.iter().any(|(s, ctl, e)| {
        let StaticEffect::ActivationPermission(perm) = e else {
            return false;
        };
        *ctl == p
            && perm.as_though_haste
            && g.matches(src, &perm.scope.sources, &Ctx::new(Some(*s), *ctl))
    })
}

/// "Activate only as an instant" (CR 602.5e): the player has priority and isn't in the
/// middle of casting a spell, activating an ability or paying a cost.
pub fn as_instant_ok(g: &Game, p: PlayerId) -> bool {
    g.has_priority(p) && g.special.casting == 0 && g.mana_hint.is_none()
}

/// `ctx` with the targets chosen for the ability `stack` on the stack (CR 601.2c: they're
/// chosen before its total cost is determined, CR 601.2f), so that a cost change can look
/// at "the creature it targets".
pub fn with_ability_targets(g: &Game, mut ctx: Ctx, stack: Option<ObjectId>) -> Ctx {
    if let Some(si) = stack.and_then(|id| g.obj(id).stack.as_deref()) {
        if let Some(cm) = si.chosen.first() {
            ctx.targets = cm.targets.clone();
        }
        ctx.x = si.x.map(|x| x as i32).unwrap_or(ctx.x);
    }
    ctx
}

/// Whether a value or condition looks at the ability's targets.
pub fn mentions_targets<T: serde::Serialize>(x: &T) -> bool {
    serde_json::to_string(x).is_ok_and(|s| s.contains("\"Target\""))
}

/// Adds `change` (from `base`'s source) to the total cost of the ability `act` while
/// `condition` holds, judged with the ability's targets (CR 601.2c, 601.2f). Before
/// targets are chosen (`stack` is `None`, checking whether the ability could be
/// activated), a reduction that depends on the targets is assumed to be as large as the
/// best target available makes it, and an increase that depends on them not to apply.
#[allow(clippy::too_many_arguments)]
pub fn add_change_for_targets(
    g: &Game,
    act: &ActivatedAbility,
    base: Ctx,
    stack: Option<ObjectId>,
    condition: Option<&Condition>,
    change: &CostChange,
    cost: &mut Cost,
    changes: &mut CostChanges,
) {
    let depends = mentions_targets(change) || condition.is_some_and(mentions_targets);
    let holds = |ctx: &Ctx| condition.is_none_or(|c| g.eval_cond(c, ctx));
    if stack.is_some() || !depends {
        let ctx = with_ability_targets(g, base, stack);
        if holds(&ctx) {
            changes.add(g, cost, change, &ctx);
        }
        return;
    }
    if !is_reduction(change) {
        return;
    }
    // A condition on the targets is assumed met, if some target would meet it; any other
    // condition must hold.
    let met = |c: &Condition| {
        if !mentions_targets(c) {
            return g.eval_cond(c, &base);
        }
        let Some(src) = base.source.filter(|_| act.body.targets.len() == 1) else {
            return true;
        };
        let with = |o| {
            let mut ctx = base.clone();
            ctx.targets = vec![vec![Entity::Object(o)]];
            g.eval_cond(c, &ctx)
        };
        could_target(g, base.controller, src, act, &with)
    };
    if !condition.is_none_or(met) {
        return;
    }
    if !mentions_targets(change) {
        changes.add(g, cost, change, &base);
        return;
    }
    // The candidate target that leaves the least mana to pay.
    let Some(TargetKind::Object(f)) = act.body.targets.first().map(|t| &t.what) else {
        return;
    };
    let mut best: Option<(u32, Ctx)> = None;
    for o in g.objects_matching(f, &base) {
        let mut ctx = base.clone();
        ctx.targets = vec![vec![Entity::Object(o)]];
        let mut trial = cost.clone();
        let mut ch = changes.clone();
        ch.add(g, &mut trial, change, &ctx);
        let reduce = |c: &Cost| {
            let half = |_: usize, cur: &ManaCost, s| crate::cost_rules::default_half(cur, s);
            vec![(ch.least(c, half), 0)]
        };
        // Its hybrid symbols paid with the halves that leave the least.
        let left = crate::costs_export::uncaptured(|| {
            let ways = crate::hybrid_halves::reduced(g, None, &trial, &reduce).ways;
            ways.first().map_or(0, |w| mana_amount(&w.cost))
        });
        if best.as_ref().is_none_or(|(b, _)| left < *b) {
            best = Some((left, ctx));
        }
    }
    if let Some((_, ctx)) = best {
        changes.add(g, cost, change, &ctx);
    }
}

/// Adds the ability's own cost changes ("This ability costs {1} less to activate for each
/// ...", [`OwnCostChange`]) to its total cost (CR 601.2f); see [`add_change_for_targets`].
pub fn add_own_cost_changes(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    act: &ActivatedAbility,
    stack: Option<ObjectId>,
    cost: &mut Cost,
    changes: &mut CostChanges,
) {
    for oc in &act.own_cost_changes {
        add_change_for_targets(
            g,
            act,
            Ctx::new(Some(src), p),
            stack,
            oc.condition.as_ref(),
            &oc.change,
            cost,
            changes,
        );
    }
}

/// The greatest value of X a player could announce for the ability `act` (CR 107.3a):
/// the mana they could make, or, for an X among its other cost parts ("Remove X +1/+1
/// counters from among creatures you control", "Exile X cards from your graveyard",
/// "Sacrifice X artifacts"), how many counters and objects there are to pay it with, or
/// what else such a part could be paid with ("Pay X {E}": the player's energy).
pub fn x_bound(g: &Game, p: PlayerId, act: &ActivatedAbility) -> i64 {
    let mana = g.max_mana_available(p) as i64;
    if !act.cost.parts.iter().any(crate::casting::cost_part_has_x) {
        return mana;
    }
    let pl = g.player(p);
    let objects = g.permanents_controlled_by(p).len() + pl.graveyard.len() + pl.hand.len();
    let counters: u32 = g
        .permanents()
        .map(|o| o.counters.values().sum::<u32>())
        .sum();
    // "Sacrifice an artifact with mana value X" (Scrap Welder): X is a characteristic
    // of the object paid with, which neither mana nor the number of objects limits.
    fn inner(c: &CostPart) -> &CostPart {
        match c {
            CostPart::AnyNumberOf { part, .. } | CostPart::AndPayItsManaCost(part) => part,
            c => c,
        }
    }
    let describes = act.cost.parts.iter().map(inner).any(|c| match c {
        CostPart::Sacrifice { filter, .. }
        | CostPart::Discard { filter, .. }
        | CostPart::Exile { filter, .. }
        | CostPart::ReturnToHand { filter, .. }
        | CostPart::TapUntapped { filter, .. } => crate::casting::filter_mentions_x(filter),
        _ => false,
    });
    let described = if describes { 20 } else { 0 };
    // What each part could be paid with, as for a spell's X: the life ("Pay X life"), the
    // player's own counters ("Pay X {E}", Chthonian Nightmare), the library ("Mill X"), the
    // mana and the untapped artifacts and creatures ("waterbend {X}", CR 701.67a), which
    // the objects and the counters on permanents don't bound (`Game::x_bound_of_parts`).
    let parts: Vec<&CostPart> = act.cost.parts.iter().collect();
    let by_part = g.x_bound_of_parts(p, &parts, None);
    mana.max(objects as i64 + counters as i64)
        .max(described)
        .max(by_part)
}

/// `act`, an activated ability of `src` that `p` activates, with a cost of paying an object's
/// mana cost (`CostPart::PayManaCostOf`: "The scavenge cost is equal to its mana cost.", "Pay
/// enchanted creature's mana cost") written as that mana cost, so that what changes the total
/// cost changes it (CR 601.2f, 602.2b: Embalmer's Tools with a scavenge cost Varolz gives).
/// `None` if its cost has no such part, or the object no mana cost (it can't be paid, CR
/// 118.6).
pub fn with_mana_costs_written(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
    act: &ActivatedAbility,
) -> Option<ActivatedAbility> {
    let ctx = Ctx::new(Some(src), p);
    let mut act = act.clone();
    let mut costs = Vec::new();
    act.cost.parts.retain(|c| match c {
        CostPart::PayManaCostOf(s) => {
            costs.push(crate::mana_abilities::mana_cost_to_pay(g, s, &ctx));
            false
        }
        _ => true,
    });
    if costs.is_empty() {
        return None;
    }
    let mana = act.cost.mana.get_or_insert_default();
    for c in costs {
        mana.add(&c?);
    }
    Some(act)
}
