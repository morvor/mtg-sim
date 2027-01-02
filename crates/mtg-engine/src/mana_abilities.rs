//! Mana abilities (CR 605) and automatic mana payment.
//!
//! When a cost requires mana that isn't already in the pool, the engine plans which
//! mana abilities to activate (CR 601.2g) using a small backtracking search over the
//! player's available mana sources, then activates them and pays from the pool.

use crate::ability::*;
use crate::decision::{Agent, PassiveAgent};
use crate::eval::Ctx;
use crate::game::{Game, ReplacementInstance};
use crate::keywords::KeywordKind;
use crate::mana::*;
use crate::object::{GameObject, Zone};
use crate::replacement::ReplEvent;
use crate::rule_statics::payment::CostOf;
use crate::types::*;
pub(crate) use filters::plan_tapping;
use filters::{
    could_activate, counted_later, plan_with_cheaper_filter, plan_with_filters, planned_infos,
    units_for_cost,
};
use payments::Limits;
use price::Price;
use std::borrow::Cow;
use std::cell::{Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

mod as_made;
mod filters;
mod in_words;
mod later;
pub(crate) mod life_for_symbols;
pub mod payments;
pub(crate) mod price;
mod steps;

pub use steps::StepsLeft;

/// A mana ability the player could activate to help pay a cost, or one use of a special
/// action that adds mana and may be taken any time the player could activate a mana
/// ability (`offer`, CR 605.3a, 116.2c).
#[derive(Clone, Debug)]
pub struct ManaSource {
    pub obj: ObjectId,
    pub ability: Ability,
    /// Each unit this source produces: the set of types that unit could be.
    pub units: Vec<Vec<ManaType>>,
    /// The runs of `units` that are mana of one type, chosen as the ability resolves
    /// ([`OneType`]), in order: the planner pays with each run as mana of one type.
    pub one_type: Vec<OneType>,
    /// What makes the last units: triggered mana abilities that trigger as it's tapped for mana
    /// ([`with_triggered_mana`]), one entry for each of those units.
    pub triggered: Vec<TriggeredMana>,
    /// The color chosen, where how much is made depends on it (Nykthos, Shrine to Nyx:
    /// [`production_ways`]).
    pub color: Option<ManaType>,
    /// In a plan: what to choose as the mana is made.
    pub planned: PlannedMana,
    /// What activating it takes besides life ([`price::TAPS_LAND`] and those after it): lower is
    /// preferred (tapping lands before sacrificing Treasures, etc.).
    pub cost_rank: u8,
    /// For an ability that costs sacrificing other permanents ("{T}, Sacrifice a Food:
    /// Add one mana of any color"): the permanents it could sacrifice, and how many.
    pub sac_pool: Vec<ObjectId>,
    pub sac_count: usize,
    /// The ability sacrifices its permanent as it resolves: "{T}, Remove a mining counter from
    /// this land: Add one mana of any color. If there are no mining counters on this land,
    /// sacrifice it." (Gemstone Mine), with the last counter.
    pub leaves: bool,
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
    /// The life its controller loses as the mana ability adds the mana, to its damage or
    /// otherwise ("{T}: Add {U} or {B}. This land deals 1 damage to you."), and to what triggered
    /// mana abilities do then (Overabundance): not a cost, but it lowers the life left to pay
    /// Phyrexian mana with (CR 601.2g–h: mana abilities are activated before costs are paid; CR
    /// 119.4).
    pub damage: u32,
    /// The damage and loss of life that tapping its permanent for mana costs its controller
    /// later, as abilities that trigger on it resolve ("Whenever this land becomes tapped, it
    /// deals 1 damage to you.", [`tap_harms`]): part of the mana's price as `damage` is, but the
    /// life is still there as the cost is paid. And what they do instead of paying life
    /// ([`crate::kw::replaces_paying_life`]).
    pub harm: u32,
    /// What deals that damage or has its controller lose that life, now (`damage`) or later
    /// (`harm`).
    pub harmed_by: Vec<price::Harm>,
    /// What else becomes of its permanent later that its controller would rather didn't.
    later: Vec<later::Later>,
    /// The life its controller gains then ("{T}: Add {G}{G}. You gain 2 life."), which the rest
    /// of the cost may take.
    pub gains: u32,
    /// The energy counters its cost takes ("{T}, Pay {E}: Add one mana of any color."): the
    /// sources planned for one payment can't cost more than the player has, less those the rest
    /// of the cost takes (CR 118.3).
    pub energy: u32,
    /// The value of X to announce for it ("{T}, Remove any number of storage counters from this
    /// land: Add {W} for each storage counter removed this way."): one source for each value.
    pub x: Option<u32>,
    /// The mana cost of a mana ability that costs mana (a filter: "{1}, {T}: Add {B}{G}"),
    /// paid with other mana before it's activated (CR 605.3a, 601.2g). Such abilities are
    /// planned only when a cost can't be paid without one, or not as cheaply (see
    /// [`plan_payment`]).
    pub mana: Option<ManaCost>,
    /// In a plan, for a mana ability that costs mana: the units of the mana pool (indices
    /// into the pool as the payment began) planned for its own cost. The rest of the
    /// pool's mana is kept for the cost being paid while it's activated (see
    /// `activate_planned`).
    pub cost_pool: Vec<usize>,
    /// In a plan, for a mana ability that costs mana: how many of the activations just before
    /// it make the rest of the mana for its cost, and that mana, what makes it and its type.
    /// What else they make, and what was made before them, is kept for the cost being paid too.
    pub cost_sources: usize,
    pub cost_mana: Vec<(ObjectId, ManaType)>,
    /// Which activation of its mana ability this source is: 0 for the first, `n` for the
    /// `n + 1`th. A mana ability whose cost neither taps nor sacrifices its permanent nor
    /// includes mana can be activated again while its cost can be paid (CR 605.3a, 118.3,
    /// 601.2g), so it's listed once per activation a payment could make (see
    /// [`repeat_bound`]); the planner uses them in order.
    pub repeat: u32,
    /// Only the objects its cost takes, and life, limit how often it can be activated in one
    /// payment, and its cost asks nothing of its own permanent ("Sacrifice a creature: Add {C}{C}."):
    /// several permanents with the ability make no more mana than one ([`Objects::doubles`]).
    pub shared: bool,
    /// In a plan: this ability sacrifices its permanent, whose card is then exiled for
    /// delve rather than pay a generic mana of the cost, or for another part of the cost
    /// ([`SpendContext::fed`]).
    pub delved: bool,
    /// Where another payment is looked for: which of its limits holds for this source, with the
    /// others that cost the same ([`payments::Limits`]).
    pub limited: Option<usize>,
}

/// What makes a unit of mana a triggered mana ability adds as a permanent is tapped for mana
/// (CR 605.4a): the ability's source produces it, not the permanent tapped (CR 106.3), and
/// what it may be spent on is the ability's own restriction, if any (CR 106.6).
#[derive(Clone, Debug, PartialEq)]
pub struct TriggeredMana {
    pub source: ObjectId,
    pub restriction: Option<ManaRestriction>,
}

/// The units of mana triggered mana abilities add: the types each could be, and what makes it.
type TriggeredUnits = Vec<(Vec<ManaType>, TriggeredMana)>;

/// What a payment planned for the mana of one activation of a mana ability: the types to choose
/// as it's made, in order (`Game::mana_hint`). A type the payment leaves open isn't listed: it's
/// the player's choice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlannedMana {
    /// For the mana the ability makes itself.
    pub own: Vec<ManaType>,
    /// That mana once replacement effects have changed it (CR 106.12b): what the order they're
    /// applied in should make, and the color of one that lets the player choose.
    pub made: Vec<ManaType>,
    /// For the triggered mana abilities that trigger on it (CR 605.4a).
    pub triggered: Vec<ManaType>,
    /// If the ability's own mana cost is paid by taking its permanent, which mana ability does.
    pub taken: Option<filters::Taken>,
    /// The value to announce for X in the ability's cost.
    pub x: Option<u32>,
    /// Its cost may tap the object the payment is for ([`SpendContext::reserve_may_tap`]).
    pub taps_reserve: bool,
    /// What the rest of the payment gives up: best tapped before that, if its cost taps permanents.
    pub given_up: Vec<ObjectId>,
    /// The cards planned as the evidence its cost collects. The player may choose others that leave
    /// enough for the `rest` of the payment ([`PlannedMana::leaves_enough`]).
    pub evidence: Vec<ObjectId>,
    rest: Vec<SacInfo>,
}

impl PlannedMana {
    /// Whether the rest of the payment can take what it needs without the cards `evidence`: a card
    /// is exiled for only one cost (CR 118.3).
    pub(crate) fn leaves_enough(&self, g: &Game, evidence: &[ObjectId]) -> bool {
        sacrifices_fit(&still_there(g, &self.rest, evidence), None)
    }
}

/// A run of the units of mana a source makes that are all of one type, chosen for them
/// together: "Add three mana of any one color." ([`one_type_units`]), each mana that a
/// replacement effect multiplies ("it produces twice as much of that mana instead": a {U} or
/// {R} becomes {U}{U} or {R}{R}, never {U}{R}, CR 106.12b), or the mana an effect changes to
/// "a color of your choice".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OneType {
    /// The first unit.
    pub start: usize,
    /// How many units.
    pub len: usize,
    /// How many units of the ability's own mana they come from: more than one for "three
    /// mana of any one color", and 0 if their type isn't the one chosen for the ability's
    /// own mana (a replacement effect changed it).
    pub own: usize,
}

/// The mana one activation makes: the units, each with the types it could be, the runs
/// of them that are of one type (in order), and what makes the last units, those of triggered
/// mana abilities.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Production {
    pub units: Vec<Vec<ManaType>>,
    pub one_type: Vec<OneType>,
    pub triggered: Vec<TriggeredMana>,
}

/// The choices of a type made for mana ([`Production`]'s `units` and `one_type`), in the order of
/// the units: for each, the first unit, how many units are of that type, and the run they are, if
/// they are one.
fn type_choices(
    units: &[Vec<ManaType>],
    one_type: &[OneType],
) -> Vec<(usize, usize, Option<OneType>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < units.len() {
        let run = one_type.iter().find(|r| r.start == i).copied();
        let len = run.map_or(1, |r| r.len);
        out.push((i, len, run));
        i += len;
    }
    out
}

impl Production {
    /// The mana an ability makes itself: the first `one` units are of one type
    /// ([`one_type_units`]).
    pub fn new(units: Vec<Vec<ManaType>>, one: usize) -> Self {
        let one = one.min(units.len());
        let one_type = if one >= 2 {
            vec![OneType {
                start: 0,
                len: one,
                own: one,
            }]
        } else {
            vec![]
        };
        Production {
            units,
            one_type,
            triggered: Vec::new(),
        }
    }

    /// Mana whose types are known.
    fn fixed(types: &[ManaType]) -> Self {
        Production::new(types.iter().map(|t| vec![*t]).collect(), 0)
    }

    /// How much of the mana planned for a payment (`hint`, one type per unit) this makes,
    /// each choice of a type made for as much of what's left of it as it can be.
    fn makes_of(&self, hint: &[ManaType]) -> usize {
        let mut left = hint.to_vec();
        let mut made = 0;
        for (start, len, _) in self.choices() {
            let of = |t: ManaType, left: &[ManaType]| left.iter().filter(|h| **h == t).count();
            let Some(best) = self.units[start]
                .iter()
                .copied()
                .max_by_key(|t| of(*t, &left).min(len))
            else {
                continue;
            };
            for _ in 0..len {
                if let Some(i) = left.iter().position(|h| *h == best) {
                    left.remove(i);
                    made += 1;
                }
            }
        }
        made
    }

    /// [`type_choices`].
    pub fn choices(&self) -> Vec<(usize, usize, Option<OneType>)> {
        type_choices(&self.units, &self.one_type)
    }

    /// With the mana of triggered mana abilities (CR 605.4a).
    fn with_triggered(mut self, extra: TriggeredUnits) -> Self {
        for (types, by) in extra {
            self.units.push(types);
            self.triggered.push(by);
        }
        self
    }

    /// `k` times as much of that mana: each unit becomes `k` of the type chosen for it (or as
    /// many as stay within [`MAX_MADE`] in all).
    fn multiplied(self, k: usize) -> Self {
        let k = k.min(times_within(MAX_MADE, self.units.len()));
        let mut out = Production {
            units: Vec::with_capacity(self.units.len() * k),
            one_type: Vec::new(),
            triggered: Vec::new(),
        };
        for (start, len, run) in self.choices() {
            let len = len * k;
            out.one_type.push(OneType {
                start: out.units.len(),
                len,
                own: run.map_or(1, |r| r.own),
            });
            let types = self.units[start].clone();
            out.units.extend(std::iter::repeat_n(types, len));
        }
        out
    }

    /// The mana after a change of its type or amount ([`crate::mana_change`]). A color of the
    /// player's choice is one color for all the mana that changes.
    fn changed(self, c: &crate::ability::ManaChange) -> Self {
        let units = crate::mana_change::apply_units(c, self.units.clone());
        if units == self.units {
            return self;
        }
        let to = crate::mana_change::targets(c);
        // Every unit is one of those changed: they're of one color.
        if to.len() > 1 && units.iter().all(|u| *u == to) {
            let mut out = Production::new(units, 0);
            if out.units.len() >= 2 {
                out.one_type.push(OneType {
                    start: 0,
                    len: out.units.len(),
                    own: 0,
                });
            }
            return out;
        }
        if units.len() != self.units.len() {
            return Production::new(units, 0);
        }
        // As much mana, some of it of another type.
        let one_type = self
            .one_type
            .iter()
            .map(|r| OneType {
                own: if units[r.start] == self.units[r.start] {
                    r.own
                } else {
                    0
                },
                ..*r
            })
            .collect();
        Production {
            units,
            one_type,
            triggered: Vec::new(),
        }
    }

    /// One type for the units of the choice at `start` ([`Production::choices`]).
    fn choose(&mut self, start: usize, len: usize, t: ManaType) {
        self.units[start..start + len]
            .iter_mut()
            .for_each(|u| *u = vec![t]);
    }
}

/// The most mana one spell or ability makes at a time (register `mana-made-at-once-capped`):
/// more than a game has a use for. Each unit is held on its own, and what multiplies mana
/// multiplies with the others: a Forest among thirty Nyxbloom Ancients would make 3³⁰ {G}.
pub const MAX_MADE: usize = 1 << 16;

/// The amount of mana the value `n` says a spell or ability makes, [`MAX_MADE`] at most.
pub(crate) fn amount_made(g: &Game, n: &Value, ctx: &Ctx) -> usize {
    g.eval_value(n, ctx).clamp(0, MAX_MADE as i64) as usize
}

/// How many times `len` of something stay within `most` (once at least).
fn times_within(most: usize, len: usize) -> usize {
    (most / len.max(1)).max(1)
}

const ALL_COLORS: [ManaType; 5] = [
    ManaType::W,
    ManaType::U,
    ManaType::B,
    ManaType::R,
    ManaType::G,
];

/// The life `p` loses and gains as the effect `e` of their mana ability resolves ("This land deals 1
/// damage to you.", "Each player loses 1 life.", "You gain 1 life."), or that of an ability that
/// triggers on it ([`tap_harms`]), with the replacement and prevention effects that apply (CR 614,
/// 615): prevented damage takes none (Glacial Chasm), and Furnace of Rath doubles it. As if there
/// were none that this uses up.
fn life_changes(g: &Game, p: PlayerId, e: &Effect, ctx: &Ctx) -> (u32, u32) {
    let number = |v: &Value| g.eval_value(v, ctx).max(0) as u32;
    let theirs = |who: &PlayerRef| g.eval_players(who, ctx).contains(&p);
    let (event, changes) = match e {
        Effect::Seq(v) => {
            let all = v.iter().map(|x| life_changes(g, p, x, ctx));
            return all.fold((0, 0), |(l, w), (lost, gained)| (l + lost, w + gained));
        }
        Effect::If {
            cond,
            then,
            otherwise,
        } => return life_changes(g, p, if_branch(g, cond, then, otherwise, ctx), ctx),
        Effect::DealDamage { source, amount, to }
            if g.eval_sel(to, ctx).contains(&Entity::Player(p)) =>
        {
            let Some(source) = g.eval_sel_objects(source, ctx).first().copied() else {
                return (0, 0);
            };
            let (target, amount) = (Entity::Player(p), number(amount));
            let combat = false;
            let dealt = ReplEvent::Damage {
                source,
                target,
                amount,
                combat,
            };
            (dealt, (amount, 0))
        }
        Effect::LoseLife { who, n } if theirs(who) => {
            let (player, amount, from_damage) = (p, number(n), false);
            let lost = ReplEvent::LoseLife {
                player,
                amount,
                from_damage,
            };
            (lost, (amount, 0))
        }
        Effect::GainLife { who, n } if theirs(who) => {
            let (player, amount) = (p, number(n));
            (ReplEvent::GainLife { player, amount }, (0, amount))
        }
        _ => return (0, 0),
    };
    if changes == (0, 0) {
        return changes;
    }
    // (Damage is then lost as life, unless it's poison counters instead: CR 120.3a-b.)
    let from_damage = |source: ObjectId| {
        let (player, amount, from_damage) = (p, changes.0, true);
        let lost = ReplEvent::LoseLife {
            player,
            amount,
            from_damage,
        };
        g.obj(source).has_keyword(KeywordKind::Infect) || g.has_replacement_for(&lost)
    };
    let changed = g.cant_lose_life(p)
        || g.cant_gain_life(p)
        || g.has_replacement_for(&event)
        || matches!(event, ReplEvent::Damage { source, .. } if from_damage(source));
    if !changed {
        return changes;
    }
    let mut then = looking_ahead(g);
    then.exec(e, &mut ctx.clone());
    let (before, after) = (g.player(p).life, then.player(p).life);
    let more = |a: i32, b: i32| a.saturating_sub(b).max(0) as u32;
    // (A shield that this uses up is there for only one of those a payment activates: "Prevent the
    // next 1 damage that would be dealt to you this turn.")
    let same = |a: &ReplacementInstance, b: &ReplacementInstance| {
        (a.id, a.uses, a.remaining) == (b.id, b.uses, b.remaining)
    };
    let there_still = |r| then.replacements.iter().any(|x| same(r, x));
    let least = match g.replacements.iter().all(there_still) {
        true => 0,
        false => changes.0,
    };
    (more(before, after).max(least), more(after, before))
}

/// A triggered ability that deals damage to a player or has them lose life as a permanent is
/// tapped, or does something else they'd rather it didn't ([`tap_harms`]), its source and that
/// object's controller.
type TapHarm<'a> = (ObjectId, PlayerId, &'a Ability, &'a TriggeredAbility);

/// Whether an effect may deal damage to a player or have them lose life.
fn costs_life(e: &Effect) -> bool {
    let harm = |e: &Effect| matches!(e, Effect::DealDamage { .. } | Effect::LoseLife { .. });
    match e {
        Effect::Seq(v) => v.iter().any(harm),
        e => harm(e),
    }
}

/// The triggered abilities that may cost a player life when a permanent is tapped, or tapped
/// for mana: "Whenever this land becomes tapped, it deals 1 damage to you." (City of Brass),
/// "Whenever a player taps a nonbasic land for mana, this enchantment deals 1 damage to that
/// player." (Burning Earth). And those that do something else to the permanent, or for an opponent
/// ([`later::by_trigger`]).
fn tap_harms(g: &Game) -> Vec<TapHarm<'_>> {
    let harms = |e: &Effect| costs_life(e) || later::by_trigger(e).is_some();
    let mut out = Vec::new();
    for s in g.permanents() {
        for a in &s.chars.abilities {
            if let AbilityKind::Triggered(t) = &a.kind {
                if !tappings(&t.trigger).is_empty() && harms(&t.body.effect) {
                    out.push((s.id, s.controller, a, t));
                }
            }
        }
    }
    out
}

/// Which permanents becoming tapped, or being tapped for mana by which player, `t` is about.
fn tappings(t: &TriggerCond) -> Vec<(Option<PlayerRel>, &Filter)> {
    match t {
        TriggerCond::BecomesTapped(f) => vec![(None, f)],
        TriggerCond::TappedForMana { who, filter } => vec![(Some(*who), filter)],
        // "Whenever an artifact becomes tapped or a player activates an artifact's ability
        // without {T} in its activation cost" (Haunting Wind).
        TriggerCond::AnyOf(v) => v.iter().flat_map(tappings).collect(),
        _ => Vec::new(),
    }
}

/// Whether the triggered ability triggers when `p` taps `obj`, `for_mana` or for a cost: what it's
/// about then.
fn as_tapped(
    g: &Game,
    p: PlayerId,
    obj: ObjectId,
    (s, controller, a, t): &TapHarm,
    for_mana: bool,
) -> Option<Ctx> {
    let mut ctx = Ctx::new(Some(*s), *controller);
    ctx.link = a.link;
    ctx.event = Some(crate::object::EventInfo {
        object: Some(obj),
        player: Some(p),
        ..Default::default()
    });
    let triggers = tappings(&t.trigger).iter().any(|(tapper, f)| {
        tapper.is_none_or(|w| for_mana && g.player_rel_matches(w, p, &ctx))
            && g.matches(obj, f, &ctx)
    });
    let met = |c: &Condition| g.eval_cond(c, &ctx);
    (triggers && t.intervening_if.as_ref().is_none_or(met)).then_some(ctx)
}

/// The damage and loss of life `harms` ([`tap_harms`]) cost `p` when they tap `obj`, `for_mana` or
/// for a cost: what triggered mana abilities do as the mana is made (CR 605.4a; Overabundance, "...
/// that player adds one mana of any type that land produced, and this enchantment deals 1 damage to
/// the player."), and what the others do later.
fn harm_of_tapping(
    g: &Game,
    p: PlayerId,
    obj: ObjectId,
    harms: &[TapHarm],
    for_mana: bool,
) -> Vec<price::Harm> {
    let harm = |h: &TapHarm| {
        let triggered = as_tapped(g, p, obj, h, for_mana);
        triggered.map_or(0, |ctx| life_changes(g, p, &h.3.body.effect, &ctx).0)
    };
    let of = |h: &TapHarm| price::Harm {
        by: h.0,
        amount: harm(h),
        damage: deals_damage(&h.3.body.effect),
        later: !h.3.is_mana_ability,
    };
    harms.iter().map(of).filter(|h| h.amount > 0).collect()
}

/// Whether (part of) an effect that costs its controller life deals damage.
fn deals_damage(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => v.iter().any(deals_damage),
        Effect::If {
            then, otherwise, ..
        } => deals_damage(then) || deals_damage(otherwise),
        e => matches!(e, Effect::DealDamage { .. }),
    }
}

/// Whether a mana ability may sacrifice its own permanent as it resolves
/// ([`ManaSource::leaves`]).
fn sacrifices_itself(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => v.iter().any(sacrifices_itself),
        Effect::If {
            then, otherwise, ..
        } => sacrifices_itself(then) || sacrifices_itself(otherwise),
        Effect::SacrificeObjects { what } => matches!(what, Sel::This),
        _ => false,
    }
}

/// Mana types an AddMana effect could produce, per unit.
pub(crate) fn production_units(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Vec<Vec<ManaType>>> {
    Some(as_added(g, ctx, production_units_raw(g, e, ctx)?))
}

/// The ways a mana ability's effect could make mana, where the units of one
/// ([`production_units`]) don't tell them all: the units of each and, if how much it makes
/// depends on the color chosen ("Choose a color. Add an amount of mana of that color equal to
/// your devotion to that color.", Nyx Lotus), that color, one way for each color it makes any
/// mana of. Otherwise the one way.
#[allow(clippy::type_complexity)]
pub(crate) fn production_ways(
    g: &Game,
    e: &Effect,
    ctx: &Ctx,
) -> Option<Vec<(Vec<Vec<ManaType>>, Option<ManaType>)>> {
    match e {
        Effect::AddMana {
            mana: ManaProduction::DevotionToChosenColor,
            ..
        } => {
            let ways = ALL_COLORS
                .iter()
                .map(|t| (*t, devotion_to(g, *t, ctx)))
                .filter(|(_, n)| *n > 0)
                .map(|(t, n)| (as_added(g, ctx, vec![vec![t]; n]), Some(t)))
                .collect();
            return Some(ways);
        }
        // "Add two mana of different colors." (Firemind Vessel)
        Effect::AddMana {
            mana: ManaProduction::DistinctColors(colors, each),
            ..
        } => {
            let mut ways = Vec::new();
            for way in different_colors(*colors as usize) {
                let units = way
                    .into_iter()
                    .flat_map(|t| std::iter::repeat_n(t, *each as usize));
                let units = as_added(g, ctx, units.collect());
                if !ways.contains(&(units.clone(), None)) {
                    ways.push((units, None));
                }
            }
            return Some(ways);
        }
        // "Add {U} or {C}{U}." (Adarkar Unicorn): options of different amounts.
        Effect::ChooseOne { options, .. } => {
            let each: Option<Vec<Vec<Vec<ManaType>>>> = options
                .iter()
                .map(|(_, o)| production_units(g, o, ctx))
                .collect();
            let each = each.filter(|v| v.iter().any(|units| units.len() != v[0].len()));
            if let Some(each) = each {
                return Some(each.into_iter().map(|units| (units, None)).collect());
            }
        }
        _ => {}
    }
    production_units(g, e, ctx).map(|units| vec![(units, None)])
}

/// The ways to choose `n` different colors, as `n` choices that can each be made alone (what a
/// payment doesn't need of them is the player's choice): of two, the five colors divided in two
/// parts three times, so that any two colors are in different parts at least once.
fn different_colors(n: usize) -> Vec<Vec<Vec<ManaType>>> {
    use ManaType::{B, G, R, U, W};
    if n == 2 {
        return vec![
            vec![vec![W, B, G], vec![U, R]],
            vec![vec![W, U, G], vec![B, R]],
            vec![vec![W, U, B, R], vec![G]],
        ];
    }
    (0u32..1 << ALL_COLORS.len())
        .filter(|set| set.count_ones() as usize == n)
        .map(|set| {
            let of_set = ALL_COLORS.iter().enumerate();
            of_set
                .filter(|(i, _)| set & (1 << i) != 0)
                .map(|(_, t)| vec![*t])
                .collect()
        })
        .collect()
}

/// The devotion of `ctx`'s controller to the color of mana `t`.
fn devotion_to(g: &Game, t: ManaType, ctx: &Ctx) -> usize {
    t.color().map_or(0, |c| {
        g.eval_value(&Value::Devotion(ColorSet::single(c)), ctx)
            .max(0) as usize
    })
}

/// The units of mana as an ability of `ctx`'s controller adds them: colored mana may be added
/// as another type (False Dawn).
fn as_added(g: &Game, ctx: &Ctx, units: Vec<Vec<ManaType>>) -> Vec<Vec<ManaType>> {
    match colored_added_becomes(g, ctx.controller) {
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
    }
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
            .position(|x| production_units(g, x, ctx).is_some())
            .map_or(0, |i| {
                one_type_units(&once_followed(g, &v[..i], ctx), &v[i], ctx)
            }),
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

/// The game once the first instructions of a mana ability have been followed, as far as they
/// put counters on its source: "Put a charge counter on this artifact. Add X mana of any one
/// color, where X is the number of charge counters on this artifact." (Empowered Autogenerator)
/// counts that one too.
fn once_followed<'g>(g: &'g Game, before: &[Effect], ctx: &Ctx) -> std::borrow::Cow<'g, Game> {
    let mut now = std::borrow::Cow::Borrowed(g);
    for e in before {
        let Effect::AddCounters {
            what: Sel::This, ..
        } = e
        else {
            continue;
        };
        if let std::borrow::Cow::Borrowed(g) = now {
            now = std::borrow::Cow::Owned(looking_ahead(g));
        }
        now.to_mut().exec(e, &mut ctx.clone());
    }
    now
}

/// A copy of the game to look ahead with: its events never happen, and its players make the
/// default choices.
pub(crate) fn looking_ahead(g: &Game) -> Game {
    let mut copy = g.clone();
    copy.observer = None;
    copy.special.tried_out = true;
    copy.set_agents(
        (0..g.players.len())
            .map(|_| Box::new(PassiveAgent) as Box<dyn Agent>)
            .collect(),
    );
    copy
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
            ManaProduction::Amount(t, n) => vec![vec![*t]; amount_made(g, n, ctx)],
            ManaProduction::AnyOneColor(n) | ManaProduction::AnyCombination(n) => {
                vec![ALL_COLORS.to_vec(); amount_made(g, n, ctx)]
            }
            ManaProduction::OneOf(opts) => vec![opts.clone()],
            ManaProduction::DistinctColors(colors, each) => {
                vec![ALL_COLORS.to_vec(); (*colors * *each) as usize]
            }
            ManaProduction::CombinationOf(opts, n) => {
                vec![opts.clone(); amount_made(g, n, ctx)]
            }
            ManaProduction::CombinationOfColorsOf(sel, n) => {
                let opts = colors_of_sel(g, sel, ctx);
                if opts.is_empty() {
                    vec![]
                } else {
                    vec![opts; amount_made(g, n, ctx)]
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
                    Some(c) => vec![vec![c]; amount_made(g, n, ctx)],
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
                    vec![t; amount_made(g, n, ctx)]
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
                for o in g.info_sel_objects(sel, ctx) {
                    if let Some(mc) = &g.obj(o).chars.mana_cost {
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
                    .flat_map(|t| std::iter::repeat_n(vec![*t], pool.count(*t).min(MAX_MADE)))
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
            // The most mana it could make: the color with the greatest devotion (the amount
            // depends on the color chosen as it resolves, see `production_ways`).
            ManaProduction::DevotionToChosenColor => {
                let (best, n) = ALL_COLORS
                    .iter()
                    .map(|t| (*t, devotion_to(g, *t, ctx)))
                    .max_by_key(|(_, n)| *n)
                    .expect("five colors");
                vec![vec![best]; n]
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
            for (i, x) in v.iter().enumerate() {
                if let Some(u) = production_units(&once_followed(g, &v[..i], ctx), x, ctx) {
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
            let n = amount_made(g, times, ctx).min(times_within(MAX_MADE, u.len()));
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
        // "Each player adds {B}{R}{G}." (Yurlok of Scorch Thrash): what the ability's controller,
        // the player paying, adds.
        Effect::ForEachPlayer { who, effect } => {
            let me = ctx.controller;
            let mut as_me = ctx.clone();
            as_me.iter_player = Some(me);
            let adds = g.eval_players(who, ctx).contains(&me);
            adds.then(|| production_units(g, effect, &as_me)).flatten()
        }
        _ => None,
    }
}

/// Whether the mana ability being activated was planned for a pending payment (CR 601.2g,
/// 605.3a), which counts on its mana, or on that of the triggered mana abilities that trigger
/// on it: `Game::mana_planned` (no payment is pending when an effect has the player activate
/// mana abilities), or the types `Game::mana_hint` names for a triggered one.
/// The choices the ability asks for are then those the plan made: a player chosen to add
/// the mana ("A player of your choice adds {C}", "Choose a player. That player adds ...")
/// is the player paying (register `planned-mana-goes-to-the-player-paying`).
pub(crate) fn planned_for_a_payment(g: &Game) -> bool {
    g.mana_planned.is_some() || g.mana_hint.as_ref().is_some_and(|h| !h.is_empty())
}

/// Among the options of a "choose one" effect that each add mana ("Add {W}{W}, {W}{U}, or
/// {U}{U}"), the first whose mana covers every type a pending payment planned for the
/// ability's own mana (`Game::mana_hint`, one type per unit of mana): each is matched to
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
    // "the sacrificed land": the object as it last existed (Squandered Resources).
    let objs = match f {
        Filter::In(sel) if matches!(**sel, Sel::Var(_)) => g.eval_sel_objects(sel, ctx),
        _ => g.objects_matching(f, ctx),
    };
    let known = CouldProduce::each(g, &objs);
    let mut out: Vec<ManaType> = objs.iter().flat_map(|o| known.of(*o)).copied().collect();
    out.sort();
    out.dedup();
    out
}

/// Mana types the permanent `o` could produce (CR 106.7), as [`types_could_produce`].
pub fn could_produce(g: &Game, o: ObjectId) -> Vec<ManaType> {
    CouldProduce::each(g, &[o]).of(o).to_vec()
}

/// The types of mana each of some permanents could produce (CR 106.7). Where an ability makes what
/// others could ("any type that a land you control could produce"), they're worked out together:
/// nothing is known of any at first, then what follows from what's known of the others, until that
/// adds nothing. So they don't help each other (two Reflecting Pools alone make no mana), and many
/// of them take no longer than a few (not each order in which they could refer to one another).
#[derive(Default)]
struct CouldProduce {
    /// What's known, if it was looked at.
    types: BTreeMap<ObjectId, Option<Vec<ManaType>>>,
    /// Those that depend on others.
    on_others: BTreeSet<ObjectId>,
}

impl CouldProduce {
    /// Of `objects`, and those they depend on.
    fn each(g: &Game, objects: &[ObjectId]) -> CouldProduce {
        let mut known = CouldProduce::default();
        known.types.extend(objects.iter().map(|o| (*o, None)));
        let mut changes = 0;
        loop {
            let before = changes;
            for o in known.types.keys().copied().collect::<Vec<_>>() {
                if known.types[&o].is_some() && !known.on_others.contains(&o) {
                    continue;
                }
                let types = Some(types_of(g, o, &mut known));
                if known.types[&o] != types {
                    known.types.insert(o, types);
                    changes += 1;
                }
            }
            // (Each change is another type, but for what replacement effects make of more mana.)
            let most = known.types.len() * (ManaType::ALL.len() + 1);
            if changes == before || changes > most {
                return known;
            }
        }
    }

    fn of(&self, o: ObjectId) -> &[ManaType] {
        self.types.get(&o).and_then(Option::as_deref).unwrap_or(&[])
    }

    /// What's known of `other`, which an ability of `o` makes.
    fn for_another(&mut self, o: Option<ObjectId>, other: ObjectId) -> Vec<ManaType> {
        self.on_others.extend(o);
        self.types
            .entry(other)
            .or_insert(None)
            .clone()
            .unwrap_or_default()
    }
}

/// Types one permanent could produce, by what's `known` of others ([`CouldProduce`]).
fn types_of(g: &Game, o: ObjectId, known: &mut CouldProduce) -> Vec<ManaType> {
    let mut out: Vec<ManaType> = Vec::new();
    for a in &g.obj(o).chars.abilities {
        let mut c = Ctx::new(Some(o), g.obj(o).controller);
        // "An ability of that permanent" doesn't have to be a mana ability: "When this land enters,
        // add one mana of any color." (Crumbling Vestige) counts, as a rules NetRep answered
        // (https://apps.magicjudges.org/forum/topic/25604/, Nathan Long, April 13, 2016).
        let (effect, cost) = match &a.kind {
            AbilityKind::Activated(act) if act.is_mana_ability || adds_mana(&act.body.effect) => {
                (&act.body.effect, Some(&act.cost))
            }
            // Resolving now, it does nothing if its condition isn't true (CR 603.4).
            AbilityKind::Triggered(t)
                if adds_mana(&t.body.effect)
                    && t.intervening_if
                        .as_ref()
                        .is_none_or(|cond| g.eval_cond(cond, &c)) =>
            {
                (&t.body.effect, None)
            }
            _ => continue,
        };
        // Replacement effects that apply when it's tapped for mana (CR 106.12), in any order (CR
        // 106.7, 106.12b), to as much mana as the ability would make: Damping Sphere's "two or
        // more mana" isn't about City of Brass's one mana of any color.
        let reps = match &a.kind {
            AbilityKind::Activated(act) if act.is_mana_ability && act.cost.has_tap() => {
                produce_mana_replacements(g, o, c.controller)
            }
            _ => vec![],
        };
        // Whether its costs could be paid doesn't matter: "Remove X storage counters from this
        // land: Add X mana in any combination of {U} and/or {B}" (Dreadship Reef) adds mana for
        // an X of 1 or more, whatever counters there are ("two or more mana", from 2 on).
        let has_x = cost.is_some_and(|cost| {
            cost.mana.as_ref().is_some_and(|m| m.has_x())
                || cost.parts.iter().any(crate::casting::cost_part_has_x)
        });
        for x in if has_x { 1..=2 } else { 0..=0 } {
            c.x = x;
            for units in could_produce_ways(g, effect, &c, false, known) {
                for (_, made) in replacement_results(&reps, Production::new(units, 0)) {
                    for t in made.units.concat() {
                        if !out.contains(&t) {
                            out.push(t);
                        }
                    }
                }
            }
        }
    }
    out.sort();
    out
}

/// Whether an effect adds mana, as far as [`could_produce_ways`] follows it.
fn adds_mana(e: &Effect) -> bool {
    match e {
        Effect::AddMana { .. } | Effect::AddManaWithSpentTrigger { .. } => true,
        Effect::Seq(v) => v.iter().any(adds_mana),
        Effect::ChooseOne { options, .. } => options.iter().any(|(_, e)| adds_mana(e)),
        Effect::If {
            then, otherwise, ..
        }
        | Effect::PayOptional {
            then, otherwise, ..
        } => adds_mana(then) || adds_mana(otherwise),
        Effect::May { effect: e, .. } | Effect::PersistentMana(e) | Effect::CombatMana(e) => {
            adds_mana(e)
        }
        _ => false,
    }
}

/// The mana `e` would make if it were to resolve now (CR 106.7), for each way it could: the
/// units, each with the types it could be. `any_color`: a color is chosen earlier in its
/// resolution, which "that color" refers to.
fn could_produce_ways(
    g: &Game,
    e: &Effect,
    c: &Ctx,
    any_color: bool,
    known: &mut CouldProduce,
) -> Vec<Vec<Vec<ManaType>>> {
    let one = Value::Const(1);
    match e {
        Effect::AddMana {
            mana: ManaProduction::ChosenColor(n),
            ..
        } if any_color => {
            let units = vec![ALL_COLORS.to_vec(); amount_made(g, n, c)];
            vec![as_added(g, c, units)]
        }
        Effect::AddMana {
            mana:
                mana @ (ManaProduction::CouldProduce(f)
                | ManaProduction::CouldProduceAmount(f, _)
                | ManaProduction::CouldProduceColor(f)),
            ..
        } => {
            let colors_only = matches!(mana, ManaProduction::CouldProduceColor(_));
            let mut types: Vec<ManaType> = Vec::new();
            for x in g.objects_matching(f, c) {
                for t in known.for_another(c.source, x) {
                    if !(colors_only && t == ManaType::C) && !types.contains(&t) {
                        types.push(t);
                    }
                }
            }
            if types.is_empty() {
                return vec![vec![]];
            }
            let n = match mana {
                ManaProduction::CouldProduceAmount(_, n) => n,
                _ => &one,
            };
            let units = vec![types; amount_made(g, n, c)];
            vec![as_added(g, c, units)]
        }
        Effect::Seq(v) => {
            let any_color = any_color
                || v.iter().any(|x| {
                    let color = ChoiceKind::Color;
                    matches!(x, Effect::Choose { kind, .. } if *kind == color)
                });
            let mut ways: Vec<Vec<Vec<ManaType>>> = vec![vec![]];
            for (i, x) in v.iter().enumerate() {
                let now = once_followed(g, &v[..i], c);
                let more = could_produce_ways(&now, x, c, any_color, known);
                ways = ways
                    .iter()
                    .flat_map(|w| more.iter().map(move |m| [&w[..], &m[..]].concat()))
                    .collect();
            }
            ways
        }
        Effect::ChooseOne { options, .. } => {
            let mut ways = Vec::new();
            for (_, x) in options {
                ways.extend(could_produce_ways(g, x, c, any_color, known));
            }
            ways
        }
        // "Add one mana of that color unless any player pays {1}." (Rhystic Cave)
        Effect::PayOptional {
            then, otherwise, ..
        } => {
            let mut ways = could_produce_ways(g, then, c, any_color, known);
            ways.extend(could_produce_ways(g, otherwise, c, any_color, known));
            ways
        }
        // "Whenever Radha attacks, you may add {R}{R}." (Radha, Heir to Keld)
        Effect::May { effect, .. } if adds_mana(effect) => {
            let mut ways = could_produce_ways(g, effect, c, any_color, known);
            ways.push(vec![]);
            ways
        }
        // "{T}: Add {U}. If you played a land this turn, add {B} instead." (River of Tears):
        // what it would add now.
        Effect::If {
            cond,
            then,
            otherwise,
        } => {
            let now = if_branch(g, cond, then, otherwise, c);
            could_produce_ways(g, now, c, any_color, known)
        }
        other => match production_ways(g, other, c) {
            Some(ways) if !ways.is_empty() => ways.into_iter().map(|(units, _)| units).collect(),
            _ => vec![vec![]],
        },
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

/// Whether the replacement of `controller`'s `source` is about `perm` being tapped for mana by
/// `by` (CR 106.12b).
fn about_tapping(
    g: &Game,
    event: &ReplacementEvent,
    (source, controller): (ObjectId, PlayerId),
    (perm, by): (ObjectId, PlayerId),
) -> bool {
    let ReplacementEvent::ProduceMana { who, filter } = event else {
        return false;
    };
    let ctx = Ctx::new(Some(source), controller);
    g.player_rel_matches(*who, by, &ctx) && g.matches(perm, filter, &ctx)
}

/// The mana replacement effects (CR 106.12b) that apply when `by` taps `perm` for mana:
/// (source, controller, definition), in timestamp order.
fn produce_mana_replacements(
    g: &Game,
    perm: ObjectId,
    by: PlayerId,
) -> Vec<(ObjectId, PlayerId, ReplacementDef)> {
    let mut v: Vec<(u64, ObjectId, PlayerId, ReplacementDef)> = g
        .statics
        .replacements
        .iter()
        .filter(|(s, c, _, _, d)| about_tapping(g, &d.event, (*s, *c), (perm, by)))
        .map(|(s, c, ts, _, d)| (*ts, *s, *c, d.clone()))
        .collect();
    // One-shot effects ("Until end of turn, if a player taps a nonbasic land for mana, it
    // produces colorless mana instead of any other type.").
    for inst in &g.replacements {
        // Locked onto specific objects ("If target Plains is tapped for mana").
        if inst.objects.as_ref().is_some_and(|o| !o.contains(&perm)) {
            continue;
        }
        let Some(s) = inst.source else { continue };
        if about_tapping(g, &inst.def.event, (s, inst.controller), (perm, by)) {
            v.push((inst.timestamp, s, inst.controller, inst.def.clone()));
        }
    }
    v.sort_by_key(|x| x.0);
    v.into_iter().map(|(_, s, c, d)| (s, c, d)).collect()
}

/// Records in the structure log the static mana replacements that apply as `by` taps `perm`
/// for mana (each of them is applied).
fn record_mana_replacements(g: &Game, perm: ObjectId, by: PlayerId) {
    if !crate::structure::enabled() {
        return;
    }
    for (s, c, _, a, d) in &g.statics.replacements {
        if about_tapping(g, &d.event, (*s, *c), (perm, by)) {
            crate::structure::record_replacement(g, *s, a.uid);
        }
    }
}

/// Whether the replacement applies to the mana a permanent tapped for mana would produce now
/// (CR 616.1f): "If a land is tapped for two or more mana" (Damping Sphere) doesn't apply to a
/// Forest's {G}, but it does to the {G}{G} Mana Reflection makes of it.
fn mana_replacement_applies(d: &ReplacementDef, made: &Production) -> bool {
    match &d.action {
        ReplacementAction::ManaChange(c) => crate::mana_change::applies_to_units(c, &made.units),
        // (At the bound on the mana made at a time, it makes no more.)
        ReplacementAction::Multiply(_) => {
            !made.units.is_empty() && times_within(MAX_MADE, made.units.len()) > 1
        }
        _ => !made.units.is_empty(),
    }
}

/// The mana after one replacement effect (CR 106.12b). One that multiplies the mana makes
/// more of the type chosen for each unit ("twice as much of that mana"): a unit that could be
/// {U} or {R} becomes {U}{U} or {R}{R}, never {U}{R}, a run of one type ([`OneType`]).
fn replaced_by(d: &ReplacementDef, made: Production) -> Production {
    match &d.action {
        // "it produces twice/three times as much of that mana instead".
        ReplacementAction::Multiply(k) => made.multiplied((*k).max(0) as usize),
        // "it produces {B} instead of any other type and amount".
        ReplacementAction::Instead(e) => match &**e {
            Effect::AddMana {
                mana: ManaProduction::Fixed(v),
                ..
            } => Production::fixed(v),
            _ => made,
        },
        // "Plains produce {R} ... instead of any other type": the same amount.
        ReplacementAction::ManaTypeInstead(t) => Production::fixed(&vec![*t; made.units.len()]),
        ReplacementAction::ManaChange(c) => made.changed(c),
        _ => made,
    }
}

/// Whether two mana replacements change the mana in the same way (two Mana Reflections), so that
/// the order the two are applied in doesn't matter.
fn same_mana_change(a: &ReplacementDef, b: &ReplacementDef) -> bool {
    use ReplacementAction as R;
    match (&a.action, &b.action) {
        (R::Multiply(a), R::Multiply(b)) => a == b,
        (R::ManaTypeInstead(a), R::ManaTypeInstead(b)) => a == b,
        (R::ManaChange(a), R::ManaChange(b)) => a == b,
        _ => false,
    }
}

/// What the mana replacements make of `made`: each different result, with the replacements in the
/// order chosen for it, the result of the timestamp order first. Each time, the player chooses one
/// of those that apply to the mana as it is by then and haven't been applied yet, until there are
/// none (CR 616.1, 616.1f, 614.5): "Plains produce {R}" and "Islands produce {G}" for a land that's
/// both (the last one decides its type), "two or more mana" or "instead of any other type and
/// amount" with Mana Reflection (Contamination first makes {B}{B}).
fn replacement_results(
    reps: &[(ObjectId, PlayerId, ReplacementDef)],
    made: Production,
) -> Vec<(Vec<usize>, Production)> {
    /// How many states (what has been applied, the mana made of it) are looked at, at most:
    /// more than seven or so different effects applying to one permanent have.
    const MAX: usize = 1000;
    // The same mana, whichever of the ability's own choices or an effect's its types are.
    let same = |a: &Production, b: &Production| {
        let runs = |p: &Production| -> Vec<(usize, usize)> {
            let open = p.one_type.iter().filter(|r| p.units[r.start].len() > 1);
            open.map(|r| (r.start, r.len)).collect()
        };
        a.units == b.units && runs(a) == runs(b)
    };
    let mut out: Vec<(Vec<usize>, Production)> = Vec::new();
    let mut seen: Vec<(Vec<usize>, Production)> = Vec::new();
    let mut left: Vec<(Vec<usize>, Production)> = vec![(Vec::new(), made)];
    while let Some((order, made)) = left.pop() {
        let mut now: Vec<usize> = Vec::new();
        for (i, (_, _, d)) in reps.iter().enumerate() {
            if !order.contains(&i)
                && mana_replacement_applies(d, &made)
                && !now.iter().any(|j| same_mana_change(&reps[*j].2, d))
            {
                now.push(i);
            }
        }
        if now.is_empty() {
            if !out.iter().any(|(_, m)| same(m, &made)) {
                out.push((order, made));
            }
            if seen.len() > MAX {
                break;
            }
            continue;
        }
        // Multipliers alone come to the same in any order.
        let multiplies = |i: &usize| matches!(reps[*i].2.action, ReplacementAction::Multiply(_));
        if (0..reps.len()).all(|i| order.contains(&i) || multiplies(&i)) {
            now.truncate(1);
        }
        // (The last one put there is looked at first.)
        for i in now.into_iter().rev() {
            let mut order = order.clone();
            order.push(i);
            let mut applied = order.clone();
            applied.sort_unstable();
            let state = (applied, replaced_by(&reps[i].2, made.clone()));
            if !seen.contains(&state) {
                left.push((order, state.1.clone()));
                seen.push(state);
            }
        }
    }
    out
}

/// The units of mana `perm` makes when `by` taps it for mana (CR 106.12b), given the units its
/// ability would make. Each different result of the orders the replacements can be applied in
/// ([`replacement_results`]) is an alternative (an ability makes only one of them at a time).
pub(crate) fn replaced_units(
    g: &Game,
    perm: ObjectId,
    by: PlayerId,
    made: Production,
) -> Vec<Production> {
    let reps = produce_mana_replacements(g, perm, by);
    if reps.is_empty() {
        return vec![made];
    }
    // `by` can't count on a color another player chooses.
    let chosen = |d: &ReplacementDef| match &d.action {
        ReplacementAction::ManaChange(c) => matches!(c.to, ManaChangeTo::ColorOfChoice),
        _ => false,
    };
    if reps.iter().any(|(_, c, d)| *c != by && chosen(d)) {
        return Vec::new();
    }
    let results = replacement_results(&reps, made);
    results.into_iter().map(|(_, made)| made).collect()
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

/// [`mana_cost_to_pay`] with its generic mana reduced by `less` (CR 118.7d): what that can
/// leave of it, one cost unless its monocolored hybrid symbols of different colors leave a
/// choice ([`crate::hybrid_halves::generic_reduced`]); none if there's no mana cost to pay.
fn mana_cost_to_pay_less(g: &Game, sel: &Sel, less: u32, ctx: &Ctx) -> Vec<ManaCost> {
    match mana_cost_to_pay(g, sel, ctx) {
        Some(m) if less > 0 => crate::hybrid_halves::generic_reduced(&m, less),
        m => m.into_iter().collect(),
    }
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
    mana_cost_to_pay_less(g, sel, less, ctx)
        .iter()
        .any(|m| mana_payable_without(g, p, m, gone, src, ctx))
}

/// Whether `p` could pay `m` as a spell or ability resolves, without the cards or permanents
/// `gone`.
fn mana_payable_without(
    g: &Game,
    p: PlayerId,
    m: &ManaCost,
    gone: &[ObjectId],
    src: Option<ObjectId>,
    ctx: &Ctx,
) -> bool {
    let needed = |o: ObjectId| CostNeed {
        pool: vec![o],
        count: 1,
        taps: false,
    };
    let spend = SpendContext {
        check_only: true,
        cost_needs: gone.iter().map(|o| needed(*o)).collect(),
        ..mana_cost_of_spend(src, ctx)
    };
    m.symbols.is_empty() || payable_by(g, p, m, &spend, None)
}

/// The payment of a card's mana cost as a cost of its own. (Its source's own mana abilities may
/// pay for it: "Sacrifice this creature unless you pay its mana cost.")
fn mana_cost_of_spend(src: Option<ObjectId>, ctx: &Ctx) -> SpendContext {
    SpendContext {
        is_ability: true,
        source: src,
        cost_of: ctx.cost_of,
        ..Default::default()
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
    let mut ways = mana_cost_to_pay_less(g, sel, less, ctx);
    if ways.len() > 1 {
        // CR 118.13b: how its hybrid symbols are paid is chosen immediately before the cost
        // is paid; which of them is paid with the {2} the reduction takes is asked only among
        // those that leave a cost the player can pay.
        ways.retain(|m| mana_payable_without(g, p, m, &[], src, ctx));
        if ways.len() > 1 {
            let costs = ways.iter().map(|m| m.to_string()).collect();
            let i = g.ask_option(p, src, "Which reduced mana cost will you pay?", costs);
            ways.swap(0, i);
        }
    }
    let Some(m) = ways.into_iter().next() else {
        return false;
    };
    let spend = mana_cost_of_spend(src, ctx);
    payments::of_one_cost(g, |g| pay_mana(g, p, &m, &spend, None)).is_some()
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

/// Whether "[player] activates a mana ability of each [filter] they control" can be chosen as
/// an optional action ("you may have defending player activate a mana ability of each land
/// they control and lose all unspent mana. If you do, ...", Pygmy Hippo): a cost paid as the
/// ability resolves (CR 118.12), so not one that can't be paid (CR 118.3, 608.2d). It can if
/// at least one of those permanents has a mana ability that can be activated (the others are
/// skipped, interpretation `optional-action-on-each-when-some-cant`), or if there are none.
pub(crate) fn can_activate_one_of_each(
    g: &Game,
    who: &PlayerRef,
    filter: &Filter,
    ctx: &Ctx,
) -> bool {
    g.eval_players(who, ctx).into_iter().all(|p| {
        let perms = controlled(g, p, filter, ctx);
        perms.is_empty() || perms.iter().any(|o| !usable(g, p, *o).is_empty())
    })
}

/// The permanents matching `filter` that `p` controls.
fn controlled(g: &Game, p: PlayerId, filter: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
    g.permanents()
        .filter(|o| o.controller == p)
        .map(|o| o.id)
        .filter(|id| g.matches(*id, filter, ctx))
        .collect()
}

/// The mana abilities of `perm` that `p` can activate when an effect tells them to.
fn usable(g: &Game, p: PlayerId, perm: ObjectId) -> Vec<Ability> {
    let can = |a: &&Ability| match &a.kind {
        AbilityKind::Activated(act) => {
            act.is_mana_ability && g.can_activate_when_told(p, perm, a, act)
        }
        _ => false,
    };
    let abilities = &g.obj(perm).chars.abilities;
    abilities.iter().filter(can).cloned().collect()
}

fn activate_each(g: &mut Game, who: &PlayerRef, filter: &Filter, ctx: &Ctx) {
    for p in g.eval_players(who, ctx) {
        for perm in controlled(g, p, filter, ctx) {
            if !g.is_live(perm) || g.obj(perm).zone != Zone::Battlefield {
                continue;
            }
            let usable = usable(g, p, perm);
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
                spell_filter: crate::kw::history_7::made_now(g, spell_filter),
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
    // The types a pending payment planned that are now made are used up: those left are for
    // the rest of the ability's mana, or for the next triggered mana ability.
    if let Some(hint) = g.mana_hint.as_mut() {
        use_up(hint, &produced);
    }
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
        // (The ability's controller is the player who activated it.)
        let reps = produce_mana_replacements(g, perm, ctx.controller);
        record_mana_replacements(g, perm, ctx.controller);
        // Without a choice, an automatic payment gets the mana it planned for (the order that
        // makes the most of it), or the replacements apply in timestamp order.
        let planned = g.mana_planned.as_ref().map(|m| m.made.clone());
        let mut preferred: (usize, Vec<usize>) = (0, Vec::new());
        if let Some(planned) = &planned {
            for (order, made) in replacement_results(&reps, Production::fixed(&produced)) {
                let n = made.makes_of(planned);
                if n > preferred.0 {
                    preferred = (n, order);
                }
            }
        }
        let mut left = preferred.1;
        left.extend(
            (0..reps.len())
                .filter(|i| !left.contains(i))
                .collect::<Vec<_>>(),
        );
        // (So does the color of one that lets the player choose.)
        let own_left = g.mana_hint.clone();
        if planned.is_some() {
            g.mana_hint = planned;
        }
        // CR 616.1, 616.1f: the affected player chooses one of those that apply to the mana
        // as it is now, until none that hasn't been applied does.
        loop {
            let made = Production::fixed(&produced);
            let now: Vec<usize> = left
                .iter()
                .copied()
                .filter(|i| mana_replacement_applies(&reps[*i].2, &made))
                .collect();
            let i = match now.as_slice() {
                [] => break,
                [i] => *i,
                [default, ..] => {
                    // (Offered in timestamp order.)
                    let mut offered = now.clone();
                    offered.sort_unstable();
                    let options = offered
                        .iter()
                        .map(|i| g.obj(reps[*i].0).chars.name.to_string())
                        .collect();
                    match g.ask(p, crate::decision::Decision::ChooseReplacement { options }) {
                        crate::decision::Answer::Index(k) if k < offered.len() => offered[k],
                        _ => *default,
                    }
                }
            };
            left.retain(|x| *x != i);
            let d = &reps[i].2;
            produced = match &d.action {
                // "A color of your choice": the effect's controller chooses it, for the payment
                // the mana is made for if it's theirs.
                ReplacementAction::ManaChange(c) => {
                    let chooser = reps[i].1;
                    let hint = g.mana_hint.take();
                    if chooser == ctx.controller {
                        g.mana_hint = hint.clone();
                    }
                    let made = crate::mana_change::apply(g, chooser, ctx, c, &produced);
                    g.mana_hint = hint;
                    made
                }
                _ => replaced_by(d, made).units.concat(),
            };
        }
        g.mana_hint = own_left;
        if let Some(planned) = g.mana_planned.as_mut() {
            use_up(&mut planned.made, &produced);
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
            made_in: Default::default(),
            // A separate delayed triggered ability for each mana (CR 106.6a).
            rider: rider.as_ref().map(|r| {
                Box::new(ManaRider {
                    id: crate::ability::next_ability_uid(),
                    ..r.clone()
                })
            }),
        })
        .collect();
    // (A mana ability a reversal keeps adds the mana it added the first time.)
    let units = crate::kept_mana_abilities::mana_added(g, units);
    let produced: Vec<ManaType> = units.iter().map(|m| m.ty).collect();
    if units.is_empty() {
        // CR 106.5: mana of an undefined type isn't produced.
        return vec![];
    }
    // CR 106.12a: `add_mana` reports the permanent as tapped for mana.
    g.add_mana(p, units, ctx.source);
    crate::kw::mana_ability_added::by_resolving_ability(g, p, &produced, ctx);
    produced
}

/// Takes the types of mana made off those a payment planned.
fn use_up(planned: &mut Vec<ManaType>, made: &[ManaType]) {
    for t in made {
        if let Some(i) = planned.iter().position(|h| h == t) {
            planned.remove(i);
        }
    }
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

/// The spending restriction of the effect of a mana source, if any (CR 106.6).
fn source_restriction(source: &ManaSource) -> Option<&ManaRestriction> {
    match &source.ability.kind {
        AbilityKind::Activated(act) => effect_restriction(&act.body.effect),
        AbilityKind::Spell(s) => effect_restriction(&s.body.effect),
        _ => None,
    }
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

/// Whether mana `source` would produce with an effect that has this spending restriction may
/// pay for `spend`, as it will be made ([`add_mana_with`]). A rough "could this be paid"
/// check (`check_only`) ignores that restriction.
fn may_pay_for(
    g: &Game,
    p: PlayerId,
    source: ObjectId,
    restriction: Option<&ManaRestriction>,
    spend: &SpendContext,
) -> bool {
    // "Spend only mana produced by basic lands to cast ~".
    if let Some(f) = &spend.only_from {
        if !g.matches(source, &f.0, &Ctx::new(Some(source), p)) {
            return false;
        }
    }
    if spend.check_only {
        return true;
    }
    restriction
        .map(|r| bind_restriction(g, Some(source), r))
        .or_else(|| crate::kw::added_mana_restriction(g, p, source))
        .is_none_or(|r| r.allows_in(g, p, Some(source), spend))
}

/// The mana `p` gets when `obj` is tapped for mana making `made` (after replacement
/// effects), with the mana the triggered mana abilities that trigger then add (CR 605.1b,
/// 605.4a), as the alternatives a payment can choose from.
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
/// (some combinations go unlisted). Units of one type ([`OneType`]) are one choice.
///
/// `triggers`: the triggered mana abilities there are ([`mana_triggers`]).
fn with_triggered_mana(
    g: &Game,
    p: PlayerId,
    obj: ObjectId,
    made: Production,
    triggers: &[ManaTrigger],
) -> Vec<Production> {
    if triggers.is_empty() {
        return vec![made];
    }
    let extra = triggered_mana_units(g, p, obj, &made.units, triggers);
    if made.units.iter().all(|u| u.len() <= 1) {
        return vec![made.with_triggered(extra)];
    }
    let each: Vec<(Production, TriggeredUnits)> = match each_type_choice(&made) {
        Some(choices) => choices
            .into_iter()
            .map(|c| {
                let e = triggered_mana_units(g, p, obj, &c.units, triggers);
                (c, e)
            })
            .collect(),
        None => each_type_of_one_unit(&made)
            .into_iter()
            .map(|c| {
                let sure: Vec<Vec<ManaType>> =
                    c.units.iter().filter(|u| u.len() == 1).cloned().collect();
                let e = triggered_mana_units(g, p, obj, &sure, triggers);
                (c, e)
            })
            .collect(),
    };
    // What they add doesn't depend on the types chosen.
    if each.iter().all(|(_, e)| *e == extra) {
        return vec![made.with_triggered(extra)];
    }
    each.into_iter().map(|(c, e)| c.with_triggered(e)).collect()
}

/// The choices of a type ([`Production::choices`]) among several, those alike together: as
/// many units that could be of the same types (and made of as many units of the ability's
/// own mana). For each group, the types, how many units each choice is for, and where they
/// start.
fn alike_choices(made: &Production) -> Vec<(Vec<ManaType>, usize, Vec<usize>)> {
    let mut groups: Vec<(Vec<ManaType>, usize, usize, Vec<usize>)> = Vec::new();
    for (start, len, run) in made.choices() {
        let types = &made.units[start];
        if types.len() <= 1 {
            continue;
        }
        let own = run.map_or(1, |r| r.own);
        match groups
            .iter_mut()
            .find(|(t, l, o, _)| t == types && *l == len && *o == own)
        {
            Some((.., at)) => at.push(start),
            None => groups.push((types.clone(), len, own, vec![start])),
        }
    }
    groups
        .into_iter()
        .map(|(types, len, _, at)| (types, len, at))
        .collect()
}

/// Each way of choosing one type for every unit that could be one of several (units of one
/// type together), or None if there are more than a few. Ways that differ only in which of
/// two units with the same types is of which type make the same mana: only one of them is
/// listed.
fn each_type_choice(made: &Production) -> Option<Vec<Production>> {
    const MAX: usize = 16;
    let groups = alike_choices(made);
    let mut count: usize = 1;
    for (types, _, at) in &groups {
        count = count.saturating_mul(multiset_count(types.len(), at.len(), MAX));
        if count > MAX {
            return None;
        }
    }
    let mut out = vec![made.clone()];
    for (types, len, at) in &groups {
        let mut next = Vec::new();
        for c in &out {
            for_each_multiset(types.len(), at.len(), &mut |kinds: &[usize]| {
                let mut c = c.clone();
                for (start, k) in at.iter().zip(kinds) {
                    c.choose(*start, *len, types[*k]);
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

/// For a unit that could be one of several types, the mana with that unit made of each type
/// it could be and the others left as they are (units of one type together); for one unit of
/// each kind (units with the same types are alike).
fn each_type_of_one_unit(made: &Production) -> Vec<Production> {
    let mut out = Vec::new();
    for (types, len, at) in alike_choices(made) {
        for t in types {
            let mut c = made.clone();
            c.choose(at[0], len, t);
            out.push(c);
        }
    }
    out
}

/// A triggered mana ability that can trigger now (CR 605.1b).
struct ManaTrigger<'a> {
    source: ObjectId,
    /// Its controller, and what it refers to.
    ctx: Ctx,
    /// Without how long it lasts ([`lasting`]).
    trigger: &'a TriggerCond,
    intervening_if: Option<&'a Condition>,
    effect: &'a Effect,
    /// A delayed one: it isn't an ability of its source (CR 603.2d, 603.7).
    delayed: bool,
}

/// The triggered mana abilities that can trigger now, in the order in which they trigger on one
/// event: those of permanents, those of planes and other objects in the command zone ("Whenever a
/// player taps a permanent for mana, ...", Eloren Wilds), then the delayed ones ("Until end of
/// turn, whenever a player taps an Island for mana, that player adds an additional {U}.", High
/// Tide; CR 603.7).
fn mana_triggers(g: &Game) -> Vec<ManaTrigger<'_>> {
    let mut out = Vec::new();
    for o in g.permanents().chain(g.command.iter().map(|c| g.obj(*c))) {
        for a in &o.chars.abilities {
            let AbilityKind::Triggered(t) = &a.kind else {
                continue;
            };
            if !t.is_mana_ability || !g.ability_functions(o, t.zone, false) {
                continue;
            }
            let mut ctx = Ctx::new(Some(o.id), o.controller);
            ctx.link = a.link;
            out.push(ManaTrigger {
                source: o.id,
                ctx,
                trigger: &t.trigger,
                intervening_if: t.intervening_if.as_ref(),
                effect: &t.body.effect,
                delayed: false,
            });
        }
    }
    for d in &g.delayed_triggers {
        // (One that triggers only once, CR 603.7b, would be counted for each permanent.)
        if d.once || !is_triggered_mana_ability(&d.trigger, &d.body) {
            continue;
        }
        let mut ctx = d.ctx.clone();
        ctx.source = d.source;
        ctx.controller = d.performer.unwrap_or(d.controller);
        out.push(ManaTrigger {
            source: d.source.unwrap_or(ObjectId(0)),
            ctx,
            trigger: lasting(&d.trigger),
            intervening_if: None,
            effect: &d.body.effect,
            delayed: true,
        });
    }
    out
}

/// What a delayed triggered ability triggers on, without how long it lasts: one that's over is
/// gone (`Game::end_delayed_triggers_of_past_turns`).
fn lasting(t: &TriggerCond) -> &TriggerCond {
    match t {
        TriggerCond::ThisTurn(t)
        | TriggerCond::UntilYourNextTurn(t)
        | TriggerCond::ForRestOfGame(t)
        | TriggerCond::ThisCombat(t)
        | TriggerCond::ForAsLongAs(t, _) => lasting(t),
        t => t,
    }
}

/// Whether a triggered mana ability that isn't a permanent's can trigger now: a plane's, or a
/// delayed one.
pub(crate) fn mana_triggers_of_no_permanent(g: &Game) -> bool {
    let permanent = |t: &ManaTrigger| !t.delayed && g.obj(t.source).zone == Zone::Battlefield;
    !mana_triggers(g).iter().all(permanent)
}

/// Whether `o` has a triggered mana ability, or makes triggered abilities trigger additional times
/// (CR 603.2d).
fn adds_triggered_mana(o: &GameObject) -> bool {
    o.chars.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Triggered(t) => t.is_mana_ability,
        AbilityKind::Static(s) => matches!(s.effect, StaticEffect::AdditionalTrigger { .. }),
        _ => false,
    })
}

/// A copy of the game as `p` sacrificed `o`, to look ahead with.
fn without(g: &Game, p: PlayerId, o: ObjectId) -> Game {
    let mut now = looking_ahead(g);
    now.sacrifice(o, p);
    if now.dirty {
        now.recompute();
    }
    now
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
    triggers: &[ManaTrigger],
) -> TriggeredUnits {
    let mut produced: Vec<ManaType> = Vec::new();
    for u in units {
        for t in u {
            if !produced.contains(t) {
                produced.push(*t);
            }
        }
    }
    let any = Filter::Any;
    let mut out = Vec::new();
    for t in triggers {
        // "Whenever a basic land is tapped for mana of the chosen color" (Gauntlet of
        // Power): a tapped-for-mana trigger with a condition on the mana produced, known
        // only when each unit is of one type (otherwise it depends on the type chosen).
        let (trigger, cond) = match t.trigger {
            TriggerCond::Where { trigger, cond } => (&**trigger, Some(cond)),
            other => (other, None),
        };
        if cond.is_some() && units.iter().any(|u| u.len() != 1) {
            continue;
        }
        let (tapper, f) = match trigger {
            TriggerCond::TappedForMana { who, filter } => (Some(*who), filter),
            // "Whenever a land's ability causes you to add one or more mana of the chosen
            // color" (Caged Sun).
            TriggerCond::Custom(name)
                if crate::kw::mana_ability_added::triggers_on(
                    g,
                    name,
                    t.ctx.controller,
                    obj,
                    p,
                ) =>
            {
                (None, &any)
            }
            // "Whenever you tap a permanent for {C}" (Forsaken Monument): only if that
            // type of mana is made (CR 106.12a), known only when a unit is of it alone.
            TriggerCond::TappedForManaOfType { who, filter, mana } => {
                if !units.iter().any(|u| u.as_slice() == [*mana]) {
                    continue;
                }
                (Some(*who), filter)
            }
            _ => continue,
        };
        let mut ctx = t.ctx.clone();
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
            || t.intervening_if.is_some_and(|c| !g.eval_cond(c, &ctx))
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
        let who = recipient(t.effect).and_then(|w| g.eval_player(w, &ctx));
        if who != Some(p) {
            continue;
        }
        let by = TriggeredMana {
            source: t.source,
            restriction: effect_restriction(t.effect).cloned(),
        };
        let Some(extra) = production_units(g, t.effect, &ctx) else {
            continue;
        };
        // "If a triggered ability of a colorless spell you control or another colorless permanent
        // you control triggers, that ability triggers an additional time." (Echoes of Eternity; CR
        // 603.2d: not a delayed one.)
        let times = if t.delayed {
            1
        } else {
            let tapped = crate::events::Event::TappedForMana {
                obj,
                player: p,
                mana: produced.clone(),
            };
            1 + g.additional_triggers(t.source, t.trigger, &t.ctx, &tapped, None)
        };
        for _ in 0..times {
            out.extend(extra.iter().map(|types| (types.clone(), by.clone())));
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
    sources_inner(g, p, reserve, reserve_may_tap, false, None, None, None)
}

/// The mana abilities `p` could activate now that tap, sacrifice or exile their own permanent: if
/// that's tapped to pay for something else (convoke, improvise), it makes no mana.
pub(crate) fn used_up_for_mana(g: &Game, p: PlayerId) -> Vec<ManaSource> {
    let listed = |filters| sources_inner(g, p, None, false, filters, None, None, Some(1));
    let sources = [false, true].into_iter().flat_map(listed);
    sources.filter(|s| s.taps() || s.sacrifices()).collect()
}

/// Whether the cost of a mana ability `p` could activate now takes one of `objects`, whichever its
/// player chooses.
pub(crate) fn could_take(g: &Game, p: PlayerId, objects: &[ObjectId]) -> bool {
    let listed = |filters| sources_inner(g, p, None, false, filters, None, None, Some(1));
    let mut sources = [false, true].into_iter().flat_map(listed);
    !objects.is_empty() && sources.any(|s| s.sac_pool.iter().any(|o| objects.contains(o)))
}

/// The most activations of one repeatable mana ability listed when no particular cost is
/// being paid ([`mana_sources`], [`potential_mana_count`]), and the greatest value of X up to
/// which each is listed ([`ways_to_pay`]).
const MAX_REPEATS: usize = 40;

/// Whether a mana ability's activation restriction depends only on the turn and step
/// ("Any player may activate this ability but only during their turn before the end
/// step"), which activating it can't change: such an ability can be activated again in the
/// same payment.
fn timing_only(c: &Condition) -> bool {
    use crate::oracle::patterns::activation_restrictions::{BEFORE_END_STEP, DRAW_STEP};
    match c {
        Condition::YourTurn | Condition::NotYourTurn | Condition::Phase(_) => true,
        c if c.is_opponents_turn() => true,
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
                    let there = crate::counter_rules::removable_from(g, o.id, Some(kind));
                    n = n.min((there / each) as usize);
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
    let counted = crate::ability_origin::counted_as(a.uid);
    let this_turn = || o.activations_this_turn.get(&counted).copied().unwrap_or(0);
    if let Some(max) = act.max_per_turn {
        n = n.min(left(this_turn(), max as i64));
    }
    if let Some(v) = &act.max_per_turn_value {
        n = n.min(left(this_turn(), g.eval_value(v, &ctx)));
    }
    if let Some(max) = act.max_total {
        let used = o.activations.get(&counted).copied().unwrap_or(0);
        n = n.min(left(used, max as i64));
    }
    n.max(1)
}

/// [`sources_inner`] for the payment `spend` describes: they take nothing that lets the payer pay
/// as they do ([`SpendContext::kept`]).
fn sources_to_pay(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    filters: bool,
    needed: Option<usize>,
) -> Vec<ManaSource> {
    let mut sources = sources_inner(
        g,
        p,
        reserve,
        spend.reserve_may_tap,
        filters,
        spend.beginning,
        spend.casting,
        needed,
    );
    if !g.special.payment_limits.is_empty() {
        sources = g.special.payment_limits.within(g, p, sources);
    }
    if spend.kept.is_empty() {
        return sources;
    }
    let sparing = sources.iter().filter_map(|s| s.sparing(&spend.kept));
    sparing.collect()
}

/// Whether only the objects the mana ability `a` takes for its total cost `total`, and life, limit
/// how often it can be activated in one payment ([`ManaSource::shared`]).
fn limited_by_objects_only(a: &Ability, act: &ActivatedAbility, total: &Cost) -> bool {
    let of_others = |c: &CostPart| {
        matches!(
            c,
            CostPart::Sacrifice { .. }
                | CostPart::Exile { .. }
                | CostPart::Discard { .. }
                | CostPart::TapUntapped { .. }
                | CostPart::PayLife(_)
        )
    };
    total.parts.iter().all(of_others)
        && total.mana.as_ref().is_none_or(|m| m.is_zero())
        && act.max_per_turn.is_none()
        && act.max_per_turn_value.is_none()
        && act.max_total.is_none()
        && act.condition.as_ref().is_none_or(timing_only)
        && !crate::kw::exhaust::is_exhaust(a)
}

/// The variables through which a mana ability's effect refers to the objects its cost
/// took ("the sacrificed land", "the exiled creature", CR 400.7j; "that land", untapped).
const COST_OBJECT_VARS: [Var; 5] = [
    vars::SACRIFICED,
    crate::cost_sets::COST_UNTAPPED,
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

/// `p`'s cards in hand and graveyard with a mana ability that functions there: "Exile this card
/// from your hand: Add {R}." (Simian Spirit Guide), "{1}, Exile this card from your graveyard:
/// Add one mana of any color." (Jack-o'-Lantern; CR 113.6, 605.3a).
pub(crate) fn cards_with_mana_abilities(
    g: &Game,
    p: PlayerId,
) -> impl Iterator<Item = &GameObject> {
    let cards = g.player(p).hand.iter().chain(&g.player(p).graveyard);
    cards.map(|c| g.obj(*c)).filter(|o| {
        o.chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Activated(act)
                if act.is_mana_ability && g.ability_functions(o, act.zone, false))
        })
    })
}

/// One of the ways to pay the cost of a mana ability that are planned apart
/// ([`ways_to_pay`]).
#[derive(Clone, Debug, Default)]
struct WayToPay {
    /// The value of X announced ([`ManaSource::x`]).
    x: Option<u32>,
    /// What foraging or collecting evidence takes: the objects it could, and how many of them.
    takes: (Vec<ObjectId>, usize),
}

impl WayToPay {
    /// The context in which `p` pays the cost of an ability of `o` this way, with the card
    /// `casting` on the stack.
    fn ctx(&self, o: ObjectId, p: PlayerId, casting: Option<ObjectId>) -> Ctx {
        let mut ctx = Ctx::new(Some(o), p);
        ctx.casting_card = casting;
        if let Some(x) = self.x {
            ctx.x = x as i32;
            ctx.x_defined = true;
        }
        ctx
    }
}

/// The most mana planned for the {X} of a mana ability's own cost (Wizard's Rockets).
const MAX_FILTERED: u32 = filters::MAX_FILTERS as u32;

/// The ways to pay the cost of the mana ability `act` of `o` that are planned apart: with each
/// value of X there's enough for (CR 107.3a, 602.2b; "remove any number of storage counters from
/// this land") up to the mana `needed`, if that's known, those between [`MAX_REPEATS`] and the
/// greatest left out; and for "forage" and "collect evidence N" with either of what they take (CR
/// 701.59a, 701.61a). Other abilities have one. None costs `reserve` or the card `casting`.
#[allow(clippy::too_many_arguments)]
fn ways_to_pay(
    g: &Game,
    p: PlayerId,
    o: &GameObject,
    act: &ActivatedAbility,
    reserve: Option<ObjectId>,
    filters: bool,
    casting: Option<ObjectId>,
    needed: Option<usize>,
) -> Vec<WayToPay> {
    use crate::kwa::evidence_forage as kwa;
    let has_x = |m: &ManaCost| m.has_x();
    let mana_x = act.cost.mana.as_ref().is_some_and(has_x);
    let parts = || act.cost.parts.iter();
    if mana_x || parts().any(crate::casting::cost_part_has_x) {
        // (Those that cost mana are looked for only with `filters`.)
        let costs_mana = act.cost.mana.as_ref().is_some_and(|m| !m.is_zero());
        if costs_mana && !filters {
            return Vec::new();
        }
        let most = |part: &CostPart| match part {
            CostPart::RemoveCounters { kind, .. } => {
                crate::counter_rules::removable_from(g, o.id, Some(kind))
            }
            CostPart::PayEnergy(_) => g.player(p).counter(counters::ENERGY),
            CostPart::PayPlayerCounters { kind, .. } => g.player(p).counter(kind),
            CostPart::Sacrifice { .. } | CostPart::TapUntapped { .. } => {
                g.permanents_controlled_by(p).len() as u32
            }
            _ => 0,
        };
        let with_x = parts().filter(|c| crate::casting::cost_part_has_x(c));
        let most = with_x.map(most).chain(mana_x.then_some(MAX_FILTERED)).min();
        let rules = crate::payment_rules::ability_rules(act);
        let least = crate::payment_rules::x_minimum(&rules).max(0) as u32;
        let cap = crate::payment_rules::x_maximum(g, &rules, &Ctx::new(Some(o.id), p));
        let caps = [cap.map(|c| c.max(0) as u32), needed.map(|n| n as u32)];
        let most = caps.into_iter().flatten().fold(most.unwrap_or(0), u32::min);
        let each = most.min(MAX_REPEATS as u32);
        return (least..=each)
            .chain((most > each).then_some(most))
            .map(|x| WayToPay {
                x: Some(x),
                ..Default::default()
            })
            .collect();
    }
    let with = |takes: (Vec<ObjectId>, usize)| WayToPay { x: None, takes };
    let free =
        |c: &ObjectId| Some(*c) != reserve && !g.paid_otherwise.contains(c) && !newly_there(g, *c);
    let mut ctx = WayToPay::default().ctx(o.id, p, casting);
    ctx.cost_of = Some(CostOf::ManaAbility);
    if parts().any(|c| matches!(c, CostPart::Forage)) {
        let (mut cards, mut foods) = kwa::forageable(g, p, &ctx);
        cards.retain(|c| *c != o.id && free(c));
        foods.retain(free);
        let ways = [(foods, 1), (cards, 3)].into_iter();
        return ways.filter(|(of, n)| of.len() >= *n).map(with).collect();
    }
    let evidence = |c: &CostPart| match c {
        CostPart::CollectEvidence(n) => Some(*n),
        _ => None,
    };
    if let Some(n) = parts().find_map(evidence) {
        // Cards with a mana ability of their own (Jack-o'-Lantern) last.
        let makes_mana: Vec<ObjectId> = cards_with_mana_abilities(g, p).map(|o| o.id).collect();
        let mut cards = kwa::exilable(g, p, casting.as_slice());
        cards.retain(|c| *c != o.id && free(c));
        cards.sort_by_key(|c| makes_mana.contains(c));
        let ways = kwa::evidence_ways(g, &cards, n).into_iter();
        return ways
            .map(|of| (of.len(), of))
            .map(|(n, of)| with((of, n)))
            .collect();
    }
    vec![WayToPay::default()]
}

/// Whether `o` came to be after the payment that `g` looks ahead in began
/// ([`crate::special_actions::SpecialState::planned_among`]).
fn newly_there(g: &Game, o: ObjectId) -> bool {
    g.special
        .planned_among
        .is_some_and(|there| o.0 as usize >= there)
}

/// [`mana_sources_with`]; with `filters`, mana abilities that cost mana are listed too
/// (with [`ManaSource::mana`]); with `beginning`, only abilities that could be activated
/// while that ability is being activated ([`crate::kw::activation_allowed_during`]). A
/// mana ability that can be activated more than once in a payment is listed once per
/// activation ([`repeat_bound`]), as often as could be of use for the mana `needed`, if that's
/// known ([`units_needed`]); once with `filters`. The card `casting`, which `p` considers casting,
/// is on the stack by the time mana abilities are activated (CR 601.2a, 601.2g): it isn't in the
/// zone it would be cast from ("Add {B} for each black creature card in your graveyard").
#[allow(clippy::too_many_arguments)]
fn sources_inner(
    g: &Game,
    p: PlayerId,
    reserve: Option<ObjectId>,
    reserve_may_tap: bool,
    filters: bool,
    beginning: Option<(ObjectId, u64)>,
    casting: Option<ObjectId>,
    needed: Option<usize>,
) -> Vec<ManaSource> {
    let repeats = if filters {
        1
    } else {
        needed.unwrap_or(MAX_REPEATS)
    };
    let mut out = Vec::new();
    let triggers = std::cell::LazyCell::new(|| mana_triggers(g));
    let harms = std::cell::LazyCell::new(|| tap_harms(g));
    // A player casting a spell "if able" who chose to activate no mana abilities for it
    // (Wild Evocation's ruling, `cost_rules::agrees_to_activate_mana_abilities`).
    if g.special.pool_only == Some(p) {
        return out;
    }
    for o in g.permanents().chain(cards_with_mana_abilities(g, p)) {
        let reserved = Some(o.id) == reserve;
        if reserved && !reserve_may_tap || Some(o.id) == casting || newly_there(g, o.id) {
            continue;
        }
        for a in &o.chars.abilities {
            let AbilityKind::Activated(act) = &a.kind else {
                continue;
            };
            // (Not "Exile this card from your hand: Add {G}." of one on the battlefield.)
            if !act.is_mana_ability || !g.ability_functions(o, act.zone, false) {
                continue;
            }
            if reserved
                && act
                    .cost
                    .parts
                    .iter()
                    .any(|c| matches!(c, CostPart::SacrificeSelf | CostPart::ExileSelf))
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
            // CR 602.5d-e: "Activate only as an instant", "only as a sorcery": never in the
            // middle of a payment. "Activate only during your turn" (Vivi Ornitier) and the
            // like: at those times (CR 602.5b).
            if matches!(
                act.timing,
                ActivationTiming::AsInstant | ActivationTiming::Sorcery
            ) || !g.is_activation_turn_and_step(p, act.timing)
            {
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
            // Only plan with abilities whose costs are simple to pay automatically, each of the
            // ways to pay them that are told apart.
            let ways = ways_to_pay(g, p, o, act, reserve, filters, casting, needed);
            for way in &ways {
                let cx = || way.ctx(o.id, p, casting);
                // (A card in hand or a graveyard is exiled for it as a last resort, as one is
                // discarded.)
                let mut rank = if o.zone == Zone::Battlefield {
                    price::TAPS_LAND
                } else {
                    price::GIVES_UP
                };
                let mut ok = true;
                let mut sac_pool = Vec::new();
                let mut sac_count = 0;
                let mut tap_pool = Vec::new();
                let mut tap_count = 0;
                let mut life = 0u32;
                let mut instead = 0u32;
                let mut energy = 0u32;
                // What convoke or improvise tapped for the spell being cast is tapped as its
                // total cost is paid, after the mana abilities are activated (CR 601.2g–h): no
                // mana ability's cost takes it first.
                let otherwise = |x: &ObjectId| g.paid_otherwise.contains(x);
                // The total cost, with the changes effects make to it ("Mana abilities of ~
                // cost an additional 1 life to activate", CR 601.2f, 602.2b).
                let x = way.x.unwrap_or(0);
                let total = g.ability_total_cost_with(p, o.id, a, act, None, x, None);
                // {T} and {Q} of a creature (CR 302.6).
                let too_soon = || crate::as_though::summoning_sick(g, p, o);
                for part in &total.parts {
                    match part {
                        CostPart::Tap => {
                            if o.tapped || too_soon() {
                                ok = false;
                            }
                        }
                        // "{2}, {Q}: Add one mana of any color." (Pili-Pala, CR 107.6)
                        CostPart::Untap => {
                            let can = crate::counter_rules::can_untap_for_cost(g, o.id);
                            if !o.tapped || too_soon() || !can {
                                ok = false;
                            }
                        }
                        // Not if that can't happen (CR 614.17b): "You can't sacrifice Treasure
                        // tokens." (Quark, Humble Proprietor), "Players can't ... sacrifice
                        // creatures to ... activate abilities." (Angel of Jubilation); and for
                        // "Put a -0/-1 counter on this creature: Add {G}." (Wall of Roots, which
                        // that shrinks, so it's used after cheaper sources), "Counters can't be put
                        // on ... creatures ..." (Solemnity).
                        CostPart::SacrificeSelf | CostPart::AddCounters { .. } => {
                            let mut c = cx();
                            c.cost_of = Some(CostOf::ManaAbility);
                            if !g.cost_part_payable(p, part, Some(o.id), false, false, &c) {
                                ok = false;
                            }
                            rank = rank.max(match part {
                                CostPart::AddCounters { .. } => price::TAKES_OTHERWISE,
                                _ => price::of_itself(o),
                            });
                        }
                        // "{T}, Exile this artifact: Add {U}." (Ether)
                        CostPart::ExileSelf => rank = rank.max(price::of_itself(o)),
                        // "{T}, Exert this creature: Add two mana of any one color." (Oasis
                        // Ritualist): never activated for the player, who does it with priority
                        // (register `never-exerted-for-mana-automatically`).
                        CostPart::ExertSelf => ok = false,
                        // "Sacrifice a Food", "Sacrifice a creature": other permanents the
                        // player controls, never the object the payment is for.
                        CostPart::Sacrifice { filter, count } if sac_pool.is_empty() => {
                            let ctx = cx();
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
                                            Some(CostOf::ManaAbility),
                                        )
                                })
                                .collect();
                            if sac_count == 0 || sac_pool.len() < sac_count {
                                ok = false;
                            }
                            rank = rank.max(price::GIVES_UP);
                        }
                        // "{T}, Exile a card from your graveyard: Add one mana of any color."
                        // (Molt Tender): the cards it could exile, kept in the same pool as a
                        // sacrifice so one card pays only one cost (CR 118.3). Likewise
                        // "Exile a creature you control: Add ..." with the permanents it could
                        // exile (as a sacrifice is planned: a last resort), and "Exile a card
                        // from your hand: Add {B}{B} or {G}{G}." (Cadaverous Bloom).
                        CostPart::Exile {
                            filter,
                            zone:
                                zone @ (ZoneKind::Graveyard | ZoneKind::Battlefield | ZoneKind::Hand),
                            count,
                        } if sac_pool.is_empty() => {
                            let ctx = cx();
                            sac_count = g.eval_value(count, &ctx).max(0) as usize;
                            sac_pool = g
                                .exile_cost_cards(p, *zone, filter, &ctx)
                                .into_iter()
                                .filter(|c| {
                                    Some(*c) != reserve
                                        && Some(*c) != casting
                                        && !otherwise(c)
                                        && crate::draw_rules::usable_for_cost(g, *c, filter, &ctx)
                                })
                                .collect();
                            if sac_count == 0 || sac_pool.len() < sac_count {
                                ok = false;
                            }
                            rank = rank.max(price::GIVES_UP);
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
                            let ctx = cx();
                            sac_count = g.eval_value(count, &ctx).max(0) as usize;
                            sac_pool = g
                                .player(p)
                                .hand
                                .iter()
                                .copied()
                                .filter(|c| {
                                    Some(*c) != reserve
                                        && Some(*c) != casting
                                        && crate::draw_rules::usable_for_cost(g, *c, filter, &ctx)
                                })
                                .collect();
                            if sac_count == 0 || sac_pool.len() < sac_count {
                                ok = false;
                            }
                            rank = rank.max(price::GIVES_UP);
                        }
                        // "Tap two untapped Elves you control: Add one mana of any color."
                        // (Birchlore Rangers): the untapped permanents it could tap, the
                        // permanent with the ability among them, summoning sick or not (CR
                        // 302.6 is about {T} only; Heritage Druid's ruling). Not the object
                        // the payment is for, if its cost taps that. Tapping is planned after
                        // the permanents' own tapping for mana, before sacrificing.
                        CostPart::TapUntapped { filter, count }
                            if tap_pool.is_empty()
                                && !crate::casting::filter_names_other_controller(filter) =>
                        {
                            let ctx = cx();
                            tap_count = g.eval_value(count, &ctx).max(0) as usize;
                            tap_pool = g
                                .objects_matching(filter, &ctx)
                                .into_iter()
                                .filter(|x| {
                                    let ob = g.obj(*x);
                                    (Some(*x) != reserve || reserve_may_tap)
                                        && ob.controller == p
                                        && !ob.tapped
                                        && ob.zone == Zone::Battlefield
                                })
                                .collect();
                            if tap_count == 0 || tap_pool.len() < tap_count {
                                ok = false;
                            }
                            rank = rank.max(price::TAKES_OTHERWISE);
                        }
                        // "{T}, Untap a tapped land an opponent controls: Add one mana of any type
                        // that land could produce." (Benthic Explorers): one planned
                        // activation per such land, as for a sacrificed one.
                        CostPart::UntapTapped { filter, count } if sac_pool.is_empty() => {
                            let ctx = cx();
                            sac_count = g.eval_value(count, &ctx).max(0) as usize;
                            sac_pool = g.objects_matching(filter, &ctx);
                            sac_pool.retain(|x| {
                                g.obj(*x).tapped && crate::counter_rules::can_untap_for_cost(g, *x)
                            });
                            if sac_count == 0 || sac_pool.len() < sac_count {
                                ok = false;
                            }
                            rank = rank.max(price::TAKES_OTHERWISE);
                        }
                        CostPart::PayLife(v) => {
                            let n = g.eval_value(v, &cx()).max(0) as u32;
                            let mut c = cx();
                            c.cost_of = Some(CostOf::ManaAbility);
                            if !g.may_pay_life_for_cost(p, n, &c) {
                                ok = false;
                            }
                            // (Not lost if something else is done instead: Ashiok, Wicked
                            // Manipulator. That's as dear.)
                            if n > 0 && crate::kw::replaces_paying_life(g, p, n) {
                                instead += n;
                            } else {
                                life += n;
                            }
                        }
                        CostPart::RemoveCounters { kind, count } => {
                            let n = g.eval_value(count, &cx()).max(0) as u32;
                            if crate::counter_rules::removable_from(g, o.id, Some(kind)) < n {
                                ok = false;
                            }
                            rank = rank.max(price::TAKES_OTHERWISE);
                        }
                        CostPart::PayPlayerCounters { kind, .. } if kind != counters::ENERGY => {
                            ok = false;
                        }
                        CostPart::PayEnergy(v) | CostPart::PayPlayerCounters { count: v, .. } => {
                            energy += g.eval_value(v, &cx()).max(0) as u32;
                            if g.player(p).counter(counters::ENERGY) < energy {
                                ok = false;
                            }
                            rank = rank.max(price::TAKES_OTHERWISE);
                        }
                        // "{T}, Forage: Add two mana in any combination of colors." (Thornvault
                        // Forager), "{T}, Collect evidence 3: Add one mana of any color." (Cryptex):
                        // with the objects of this way to do it, a last resort as above.
                        CostPart::Forage | CostPart::CollectEvidence(_) if sac_pool.is_empty() => {
                            (sac_pool, sac_count) = way.takes.clone();
                            if sac_count == 0 {
                                ok = false;
                            }
                            rank = rank.max(price::GIVES_UP);
                        }
                        _ => ok = false,
                    }
                }
                sac_pool.retain(|o| !newly_there(g, *o));
                tap_pool.retain(|o| !newly_there(g, *o));
                if sac_pool.len() < sac_count || tap_pool.len() < tap_count {
                    ok = false;
                }
                // Mana abilities that cost mana (filters) are planned apart (`plan_with_filter`).
                let filter_cost = total.mana.as_ref().map(|m| m.with_x(x));
                let filter_cost = filter_cost.filter(|m| !m.is_zero());
                if filter_cost.is_some() && !filters {
                    ok = false;
                }
                if let Some(c) = &act.condition {
                    if !g.eval_cond(c, &cx()) {
                        ok = false;
                    }
                }
                let counted = crate::ability_origin::counted_as(a.uid);
                let this_turn = || o.activations_this_turn.get(&counted).copied().unwrap_or(0);
                if let Some(max) = act.max_per_turn {
                    if this_turn() >= max {
                        ok = false;
                    }
                }
                if let Some(v) = &act.max_per_turn_value {
                    if this_turn() as i64 >= g.eval_value(v, &cx()) {
                        ok = false;
                    }
                }
                if let Some(max) = act.max_total {
                    if o.activations.get(&counted).copied().unwrap_or(0) >= max {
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
                let mut ctx = cx();
                ctx.link = a.link;
                // (Of the counters it's about, the cost takes the last ones.)
                let leaves = sacrifices_itself(&act.body.effect)
                    && total.parts.iter().all(|c| match c {
                        CostPart::RemoveCounters { kind, count } => {
                            i64::from(o.counter(kind)) <= g.eval_value(count, &ctx)
                        }
                        _ => true,
                    });
                if let Some(outcomes) = production_ways(g, &act.body.effect, &ctx) {
                    // "Add three mana of any one color.": the first units are of one type.
                    let one = one_type_units(g, &act.body.effect, &ctx);
                    let taps = act.cost.has_tap();
                    // (`gone`: the game without an object that its cost takes.)
                    let made_of = |gone: Option<&Game>, units: Vec<Vec<ManaType>>, one: usize| {
                        let made = Production::new(units, one);
                        if !taps || made.units.is_empty() {
                            return vec![made];
                        }
                        let then = gone.map(mana_triggers);
                        let triggers = then.as_ref().unwrap_or_else(|| &*triggers);
                        let g = gone.unwrap_or(g);
                        // CR 106.12b: replacement effects that apply when it's tapped for mana
                        // change what it makes ("it produces {B} instead").
                        replaced_units(g, o.id, p, made)
                            .into_iter()
                            // CR 605.4a: triggered mana abilities that trigger on tapping it
                            // for mana add their mana right away, so they help pay too.
                            .flat_map(|made| with_triggered_mana(g, p, o.id, made, triggers))
                            .collect::<Vec<Production>>()
                    };
                    let alternatives: Vec<(Production, Option<ManaType>)> = outcomes
                        .into_iter()
                        .flat_map(|(units, color)| {
                            let made = made_of(None, units, one);
                            made.into_iter().map(move |m| (m, color))
                        })
                        .collect();
                    // An object its cost takes may be one that changes what it makes, or adds to it
                    // (Nyxbloom Ancient, sacrificed to Phyrexian Tower): that object is gone as the
                    // mana is made (CR 106.12a-b).
                    let changing: Vec<ObjectId> = if taps && sac_count == 1 {
                        let changes = produce_mana_replacements(g, o.id, p);
                        let adds = |c: &ObjectId| adds_triggered_mana(g.obj(*c));
                        let does = |c: &ObjectId| changes.iter().any(|(s, ..)| s == c) || adds(c);
                        sac_pool.iter().copied().filter(does).collect()
                    } else {
                        Vec::new()
                    };
                    if o.is_creature() {
                        rank = rank.max(price::TAPS_CREATURE);
                    }
                    if leaves {
                        rank = rank.max(price::of_itself(o));
                    }
                    let later = later::of(g, p, o, act, &harms);
                    rank = later.iter().map(|later| later.rank()).fold(rank, u8::max);
                    let uses = if alternatives.len() == 1 && ways.len() == 1 {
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
                    let (damage, gains) = life_changes(g, p, &act.body.effect, &ctx);
                    let mut harmed_by = if taps && !harms.is_empty() {
                        harm_of_tapping(g, p, o.id, &harms, true)
                    } else {
                        Vec::new()
                    };
                    let sum = |later: bool| {
                        let of = harmed_by.iter().filter(|h| h.later == later);
                        of.map(|h| h.amount).sum::<u32>()
                    };
                    let (harm_now, harm) = (sum(false), sum(true) + instead);
                    if damage > 0 {
                        harmed_by.push(price::Harm {
                            by: o.id,
                            amount: damage,
                            damage: deals_damage(&act.body.effect),
                            later: false,
                        });
                    }
                    let shared = alternatives.len() == 1
                        && ways.len() == 1
                        && limited_by_objects_only(a, act, &total);
                    let source =
                        |made: Production, color: Option<ManaType>, repeat: u32| ManaSource {
                            obj: o.id,
                            ability: a.clone(),
                            one_type: made.one_type,
                            triggered: made.triggered,
                            color,
                            planned: PlannedMana::default(),
                            units: made.units,
                            cost_rank: rank,
                            sac_pool: sac_pool.clone(),
                            sac_count,
                            leaves,
                            tap_pool: tap_pool.clone(),
                            tap_count,
                            exact: false,
                            offer: None,
                            life,
                            damage: damage + harm_now,
                            harm,
                            harmed_by: harmed_by.clone(),
                            later: later.clone(),
                            gains,
                            energy,
                            x: way.x,
                            mana: filter_cost.clone(),
                            cost_pool: Vec::new(),
                            cost_sources: 0,
                            cost_mana: Vec::new(),
                            repeat,
                            shared,
                            delved: false,
                            limited: None,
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
                        && (taps || alternatives.len() == 1)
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
                            let units =
                                production_units(g, &act.body.effect, &cx).unwrap_or_default();
                            // As many of one type as that object gives (Food Chain).
                            let one = one_type_units(g, &act.body.effect, &cx);
                            let gone = changing.contains(&c).then(|| without(g, p, c));
                            for made in made_of(gone.as_ref(), units, one) {
                                if made.units.is_empty() {
                                    continue;
                                }
                                let mut s = source(made, None, 0);
                                s.sac_pool = vec![c];
                                s.exact = true;
                                out.push(s);
                            }
                        }
                        continue;
                    }
                    // Each object that changes what it makes is one way of paying its cost, and
                    // the others another.
                    for &c in &changing {
                        let now = without(g, p, c);
                        let outcomes = production_ways(&now, &act.body.effect, &ctx);
                        for (units, color) in outcomes.unwrap_or_default() {
                            for made in made_of(Some(&now), units, one) {
                                let mut s = source(made, color, 0);
                                s.sac_pool = vec![c];
                                s.exact = true;
                                out.push(s);
                            }
                        }
                    }
                    let others: Vec<ObjectId> = sac_pool
                        .iter()
                        .copied()
                        .filter(|c| !changing.contains(c))
                        .collect();
                    if others.len() < sac_count {
                        continue;
                    }
                    // Alternatives of one ability tap the permanent, so they conflict: only
                    // one of them is used.
                    for (made, color) in alternatives {
                        if made.units.is_empty() {
                            continue;
                        }
                        for repeat in 0..uses as u32 {
                            let mut s = source(made.clone(), color, repeat);
                            s.sac_pool = others.clone();
                            out.push(s);
                        }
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
    // rather than a Volcanic Island and keeps the island's {U} available. One that gives others
    // the ability it's sacrificed for comes after them.
    let givers = givers(g, &out);
    out.sort_by_cached_key(|s| {
        (
            s.cost_rank,
            s.units.iter().map(|u| u.len()).sum::<usize>(),
            flex_of(s.obj),
            s.sacrifices() && givers.contains(&s.obj),
            s.obj,
        )
    });
    out
}

/// The permanents among `sources` sacrificed for their own mana that give others of them the
/// mana ability they're sacrificed for ("All Slivers have 'Sacrifice this permanent: Add
/// {B}{B}.'", Basal Sliver): they lose it as that one leaves the battlefield (CR 604.2, 611.3a).
fn givers(g: &Game, sources: &[ManaSource]) -> Vec<ObjectId> {
    fn given(m: &Modification) -> Option<&Ability> {
        match m {
            Modification::AddAbility(a) => Some(a),
            _ => None,
        }
    }
    let gives = |o: ObjectId| -> Vec<&Ability> {
        let statics = g.obj(o).chars.abilities.iter().map(|a| match &a.kind {
            AbilityKind::Static(StaticAbility {
                effect: StaticEffect::Continuous { mods, .. },
                ..
            }) => mods.as_slice(),
            _ => &[],
        });
        statics.flatten().filter_map(given).collect()
    };
    let gone = |s: &&ManaSource| s.offer.is_none() && s.sacrifices();
    let mut out = Vec::new();
    for s in sources.iter().filter(gone) {
        let given = gives(s.obj);
        let has = |t: &ManaSource| given.iter().any(|a| same_words(a, &t.ability));
        let others = || sources.iter().filter(gone).filter(|t| t.obj != s.obj);
        if !given.is_empty() && !out.contains(&s.obj) && others().any(has) {
            out.push(s.obj);
        }
    }
    out
}

/// Whether two abilities do the same (they're one, or two like each other).
fn same_words(a: &Ability, b: &Ability) -> bool {
    let words = |a: &Ability| crate::ability::without_ability_uids(|| format!("{:?}", a.kind));
    a.uid == b.uid || words(a) == words(b)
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
                one_type: Vec::new(),
                triggered: Vec::new(),
                color: None,
                planned: PlannedMana::default(),
                cost_rank: price::TAPS_LAND,
                sac_pool: Vec::new(),
                sac_count: 0,
                leaves: false,
                tap_pool: Vec::new(),
                tap_count: 0,
                exact: false,
                offer: Some(id),
                life: life_each,
                damage: 0,
                gains: 0,
                energy: 0,
                x: None,
                harm: 0,
                harmed_by: Vec::new(),
                later: Vec::new(),
                mana: None,
                cost_pool: Vec::new(),
                cost_sources: 0,
                cost_mana: Vec::new(),
                repeat: 0,
                shared: false,
                delved: false,
                limited: None,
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

    /// Whether activating this ability sacrifices or exiles its permanent.
    pub fn sacrifices(&self) -> bool {
        self.exiles()
            || self.leaves
            || matches!(&self.ability.kind, AbilityKind::Activated(a)
                if a.cost.parts.iter().any(|p| matches!(p, CostPart::SacrificeSelf)))
    }

    /// Whether activating this ability exiles its permanent, rather than sacrifice it.
    fn exiles(&self) -> bool {
        matches!(&self.ability.kind, AbilityKind::Activated(a)
            if a.cost.parts.iter().any(|p| matches!(p, CostPart::ExileSelf)))
    }

    /// Whether activating this ability changes what others may count: it sacrifices or exiles
    /// its permanent, sacrifices, exiles or discards other objects, or removes counters from
    /// its permanent or puts some on it (Workhorse's power).
    fn changes_what_counts(&self) -> bool {
        self.sacrifices()
            || self.sac_count > 0
            || matches!(&self.ability.kind, AbilityKind::Activated(a)
            if a.cost.parts.iter().any(|p| {
                matches!(p, CostPart::RemoveCounters { .. } | CostPart::AddCounters { .. })
            }))
    }

    /// Whether `other` can't be used once this source is: it's the same activation (whatever
    /// its mana), or they conflict ([`Self::conflicts_with`]).
    fn used_up_with(&self, other: &ManaSource) -> bool {
        self.conflicts_with(other)
            || same_ability(self, other)
                && self.repeat == other.repeat
                && (!self.exact || self.sac_pool == other.sac_pool)
    }

    /// This source, taking none of the objects `spared`; `None` if its cost can't be paid
    /// without them.
    fn sparing(&self, spared: &[ObjectId]) -> Option<ManaSource> {
        let mut s = self.clone();
        s.sac_pool.retain(|o| !spared.contains(o));
        let own = s.sacrifices() && spared.contains(&s.obj);
        (!own && s.sac_pool.len() >= s.sac_count).then_some(s)
    }

    /// What makes unit `u` of its mana: its own object, or a triggered mana ability's source.
    fn maker(&self, u: usize) -> ObjectId {
        let own = self.units.len() - self.triggered.len();
        match u.checked_sub(own) {
            Some(i) => self.triggered[i].source,
            None => self.obj,
        }
    }

    /// Whether its cost takes other objects: sacrifices, exiles, discards or taps some.
    fn takes_others(&self) -> bool {
        self.sac_count > 0 || self.tap_count > 0
    }

    /// Whether activating it takes energy or life from the player, or deals damage to them.
    fn takes_from_player(&self) -> bool {
        self.energy > 0 || self.life + self.damage > 0
    }

    /// The counters its cost removes from its permanent, if any: their kind and how many.
    fn removes_counters(&self, g: &Game, p: PlayerId) -> Option<(&CounterKind, u32)> {
        let AbilityKind::Activated(a) = &self.ability.kind else {
            return None;
        };
        let way = WayToPay {
            x: self.x,
            ..Default::default()
        };
        let ctx = way.ctx(self.obj, p, None);
        a.cost.parts.iter().find_map(|part| match part {
            CostPart::RemoveCounters { kind, count } => {
                Some((kind, g.eval_value(count, &ctx).max(0) as u32))
            }
            _ => None,
        })
    }

    /// The objects activating this ability could sacrifice, exile or discard, its own permanent
    /// included.
    fn could_take(&self) -> Vec<ObjectId> {
        let own = self.sacrifices().then_some(self.obj);
        own.into_iter()
            .chain(self.sac_pool.iter().copied())
            .collect()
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
    /// both sacrifice or exile it, or are one ability with different values of X.
    fn conflicts_on_object(&self, other: &ManaSource) -> bool {
        self.obj == other.obj
            && ((same_ability(self, other) && self.x != other.x)
                || (self.taps() && other.taps())
                || (self.sacrifices() && other.sacrifices()))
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
            or_others: false,
        }
    }

    /// Whether its cost collects evidence, planned with one of the sets of cards that are enough
    /// ([`ways_to_pay`]).
    fn collects_evidence(&self) -> bool {
        let evidence = |c: &CostPart| matches!(c, CostPart::CollectEvidence(_));
        matches!(&self.ability.kind, AbilityKind::Activated(act)
            if act.cost.parts.iter().any(evidence))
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
#[derive(Clone, PartialEq, Eq, Debug)]
struct SacInfo {
    /// The permanent whose ability it is (or the source of a special action).
    obj: ObjectId,
    /// The objects its cost could sacrifice or exile, and how many it takes.
    pool: Vec<ObjectId>,
    count: usize,
    /// Its cost sacrifices or exiles its own permanent.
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
    /// The player may choose other cards than those of the `pool`, all of which are planned for it,
    /// if nothing else needs them: evidence (CR 701.59a).
    or_others: bool,
}

/// [`SacInfo::obj`] of the other parts of the cost being paid.
const TAIL: ObjectId = ObjectId(u32::MAX);

impl SacInfo {
    /// How many objects its cost takes, sacrificed, exiled, discarded or tapped.
    fn takes(&self) -> usize {
        self.count + self.tap_count
    }

    /// Whether its cost takes an object that isn't there any more then, its own permanent
    /// included.
    fn takes_for_good(&self) -> bool {
        self.count > 0 || self.self_sac && !self.offer
    }

    /// The objects another part of the cost being paid takes, as the last activation, of those
    /// there.
    fn of_need(g: &Game, n: &CostNeed) -> Self {
        let there = |o: &ObjectId| g.is_live(*o) && !(n.taps && g.obj(*o).tapped);
        SacInfo::of_kept(&CostNeed {
            pool: n.pool.iter().copied().filter(there).collect(),
            ..*n
        })
    }

    /// [`SacInfo::of_need`] of objects that are all there.
    fn of_kept(n: &CostNeed) -> Self {
        let pool = n.pool.clone();
        let (pool, count, tap_pool, tap_count) = if n.taps {
            (Vec::new(), 0, pool, n.count)
        } else {
            (pool, n.count, Vec::new(), 0)
        };
        SacInfo {
            obj: TAIL,
            pool,
            count,
            self_sac: false,
            offer: true,
            tap_pool,
            tap_count,
            taps_self: false,
            or_others: false,
        }
    }
}

/// What the other parts of the cost being paid take ([`SpendContext::cost_needs`]), as
/// activations after all the mana abilities (CR 601.2g–h). `g` may look ahead to when some of
/// those have been activated: what they took isn't there then.
fn need_infos(g: &Game, spend: &SpendContext) -> Vec<SacInfo> {
    let needs = spend.cost_needs.iter();
    needs.map(|n| SacInfo::of_need(g, n)).collect()
}

/// Whether there are different objects for all of `needs` (CR 118.3).
pub(crate) fn needs_met(needs: &[CostNeed]) -> bool {
    let infos: Vec<SacInfo> = needs.iter().map(SacInfo::of_kept).collect();
    sacrifices_fit(&infos, None)
}

/// The first `n` of `cards` that neither the mana abilities `plan` activates nor the other parts
/// of the cost being paid ([`SpendContext::cost_needs`]) need between them: one of them can be
/// had without the others exactly when the rest can still be matched to different objects.
pub(crate) fn not_needed(
    g: &Game,
    plan: &Plan,
    spend: &SpendContext,
    cards: &[ObjectId],
    n: usize,
) -> Vec<ObjectId> {
    let mut infos = filters::planned_infos(g, plan, spend);
    let mut out = Vec::new();
    for c in cards {
        if out.len() == n {
            break;
        }
        if infos.iter().any(|i| i.obj == *c && !i.offer) {
            continue;
        }
        let mut without = infos.clone();
        without.iter_mut().for_each(|i| i.pool.retain(|o| o != c));
        if sacrifices_fit(&without, None) {
            infos = without;
            out.push(*c);
        }
    }
    out
}

/// Matches what the activations `acts` (in the order they're activated) sacrifice, exile,
/// discard or tap to objects: one object is removed for only one cost, and tapped for only one
/// (CR 118.3; it's then a new object, CR 400.7, or tapped: "a permanent that's already tapped
/// can't be tapped to pay a cost"). It can be tapped for one and then removed for the same or a
/// later one (the parts of one cost are paid in any order, CR 601.2h), where there aren't
/// different objects for both. Never a permanent one of them sacrifices as itself, and a
/// permanent one of them needs (its own ability, tapping it) only once its last such activation
/// is under way, so Skirk Prospector is sacrificed to its own ability last (its ruling). A cost
/// that taps other permanents never taps one whose own ability taps it, nor one already
/// sacrificed to its own. With `fixed`, the first activation's cost takes that object. Returns
/// the objects matched to each activation, or `None` if there's no such matching.
fn match_sacrifices(acts: &[SacInfo], fixed: Option<ObjectId>) -> Option<Vec<Vec<ObjectId>>> {
    let slots = slots_of(acts, fixed)?;
    // Different objects for all of them if possible.
    let all: Vec<usize> = (0..slots.len()).collect();
    let owner = match_apart(&slots, &all).or_else(|| match_shared(&slots))?;
    let mut out = vec![Vec::new(); acts.len()];
    for (o, s) in owner {
        out[slots[s].of].push(o);
    }
    Some(out)
}

/// Whether there's such a matching ([`match_sacrifices`]).
fn sacrifices_fit(acts: &[SacInfo], fixed: Option<ObjectId>) -> bool {
    let fit = |slots: Vec<Slot>| can_be_apart(&slots) || match_shared(&slots).is_some();
    slots_of(acts, fixed).is_some_and(fit)
}

/// What the activations `acts` take ([`match_sacrifices`]), a slot for each object; `None` if
/// there's none for one.
fn slots_of(acts: &[SacInfo], fixed: Option<ObjectId>) -> Option<Vec<Slot>> {
    let mut slots: Vec<Slot> = Vec::new();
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
                .enumerate()
                .all(|(j, b)| b.obj != *o || b.offer || !b.taps_self && (!b.self_sac || i <= j))
        });
        let kinds = [
            (false, a.count, removed.collect::<Vec<ObjectId>>()),
            (true, a.tap_count, tapped.collect()),
        ];
        // (All that the cost being paid takes is paid together.)
        let act = if a.obj == TAIL { acts.len() } else { i };
        for (taps, count, cands) in kinds {
            let slot = Slot {
                act,
                of: i,
                taps,
                cands,
            };
            slots.extend(std::iter::repeat_n(slot, count));
        }
    }
    if let (Some(f), Some((first, rest))) = (fixed, slots.split_first_mut()) {
        if first.of == 0 {
            if !first.cands.contains(&f) {
                return None;
            }
            first.cands = vec![f];
            for s in rest.iter_mut().filter(|s| !s.shares_with(first)) {
                s.cands.retain(|o| *o != f);
            }
        }
    }
    (slots.iter().all(|s| !s.cands.is_empty())).then_some(slots)
}

/// An object the activation `of` takes, one of `cands` ([`match_sacrifices`]).
#[derive(Clone)]
struct Slot {
    /// When it's taken: the activation's place, all parts of the cost being paid having one.
    act: usize,
    of: usize,
    /// It's tapped, not removed.
    taps: bool,
    cands: Vec<ObjectId>,
}

impl Slot {
    /// Whether both can take one object: it's tapped, and then removed.
    fn shares_with(&self, other: &Slot) -> bool {
        self.taps != other.taps
            && if self.taps {
                self.act <= other.act
            } else {
                other.act <= self.act
            }
    }
}

/// A different object for each of those of `slots` that `of` names, with the slot. (Kuhn's
/// augmenting paths.)
fn match_apart(slots: &[Slot], of: &[usize]) -> Option<Vec<(ObjectId, usize)>> {
    fn augment(
        s: usize,
        slots: &[Slot],
        owner: &mut Vec<(ObjectId, usize)>,
        seen: &mut Vec<ObjectId>,
    ) -> bool {
        let cands = &slots[s].cands;
        // (Those seen are often its first ones, as activations of one ability have the same.)
        let known = match cands.starts_with(seen) {
            true => seen.len(),
            false => 0,
        };
        for &o in &cands[known..] {
            if seen.contains(&o) {
                continue;
            }
            seen.push(o);
            let holder = owner.iter().find(|(x, _)| *x == o).map(|(_, t)| *t);
            if holder.is_none_or(|t| augment(t, slots, owner, seen)) {
                if let Some(had) = owner.iter().position(|(_, t)| *t == s) {
                    owner.remove(had);
                }
                owner.push((o, s));
                return true;
            }
        }
        false
    }
    let mut owner = Vec::new();
    of.iter()
        .all(|s| augment(*s, slots, &mut owner, &mut Vec::new()))
        .then_some(owner)
}

/// Whether there's a different object for each of `slots`. ([`match_apart`] says which one, and
/// takes longer: here it's first one that no other has yet.)
fn can_be_apart(slots: &[Slot]) -> bool {
    /// Finds one for the slot `s`: `owner` is the slot that has each object, counted from 1 (0 if
    /// none has it), and `seen` says which objects were looked at already.
    fn find(s: usize, slots: &[Slot], owner: &mut Vec<usize>, seen: &mut Vec<bool>) -> bool {
        let cands = &slots[s].cands;
        let free = |o: &&ObjectId| owner.get(o.0 as usize).is_none_or(|t| *t == 0);
        let free = cands.iter().find(free);
        let found = free.or_else(|| {
            cands.iter().find(|o| {
                let o = o.0 as usize;
                seen.resize(seen.len().max(o + 1), false);
                !std::mem::replace(&mut seen[o], true) && find(owner[o] - 1, slots, owner, seen)
            })
        });
        let Some(o) = found.map(|o| o.0 as usize) else {
            return false;
        };
        owner.resize(owner.len().max(o + 1), 0);
        owner[o] = s + 1;
        true
    }
    let mut owner = Vec::new();
    (0..slots.len()).all(|s| find(s, slots, &mut owner, &mut Vec::new()))
}

/// An object for each of `slots`, with the slot, one object for two of them where they can share
/// it ([`Slot::shares_with`]); `None` if no two can.
fn match_shared(slots: &[Slot]) -> Option<Vec<(ObjectId, usize)>> {
    if slots.iter().all(|s| s.taps) || slots.iter().all(|s| !s.taps) {
        return None;
    }
    // What's removed before some time and what's tapped from then on are different objects.
    let apart = |time: usize| {
        let of = |s: &usize| slots[*s].taps == (slots[*s].act >= time);
        let of: Vec<usize> = (0..slots.len()).filter(of).collect();
        match_apart(slots, &of).is_some()
    };
    let times = slots.iter().flat_map(|s| [s.act, s.act + 1]);
    let times: std::collections::BTreeSet<usize> = times.collect();
    if !times.into_iter().all(apart) {
        return None;
    }
    // Tries those with the fewest objects left to them first. (Few steps do but in rare cases:
    // it gives up after many.)
    fn search(slots: &[Slot], owner: &mut Vec<(ObjectId, usize)>, steps: &mut usize) -> bool {
        let open = (0..slots.len()).filter(|s| owner.iter().all(|(_, t)| t != s));
        let left = |s: usize| -> Vec<ObjectId> {
            let free = |o: &ObjectId| {
                let mut by = owner.iter().filter(|(x, _)| x == o);
                by.all(|(_, t)| slots[s].shares_with(&slots[*t]))
            };
            slots[s].cands.iter().copied().filter(free).collect()
        };
        let next = open.map(|s| (s, left(s))).min_by_key(|(_, v)| v.len());
        let Some((s, objects)) = next else {
            return true;
        };
        for o in objects {
            if *steps == 0 {
                return false;
            }
            *steps -= 1;
            owner.push((o, s));
            if search(slots, owner, steps) {
                return true;
            }
            owner.pop();
        }
        false
    }
    let mut owner = Vec::new();
    search(slots, &mut owner, &mut 1000).then_some(owner)
}

/// Number of mana units the player could produce (pool excluded), an upper bound: what a mana
/// ability that costs mana makes beyond its cost counts once there's as much mana as that, and
/// some of each type it asks for.
pub fn potential_mana_count(g: &Game, p: PlayerId, reserve: Option<ObjectId>) -> u32 {
    potential_mana_leaving(g, p, reserve, &[CostNeed::default()])[0]
}

/// Whether the mana `p` has available, and the permanents `tapped` that could be tapped rather
/// than pay one mana of `cost` each (convoke, improvise), could be enough for `cost`: a quick
/// count that never rules out a payment, with each permanent tapped once, for mana or for that.
pub(crate) fn could_be_enough(g: &Game, p: PlayerId, cost: &ManaCost, tapped: &[ObjectId]) -> bool {
    let Some(needed) = least_mana(g, p, cost) else {
        return false;
    };
    let most = needed.max(MAX_REPEATS);
    let sources = sources_inner(g, p, None, false, false, None, None, Some(most));
    // Tapping one for mana, if that takes nothing else, pays at least as much.
    let for_mana = |o: &ObjectId| {
        sources.iter().any(|s| {
            let takes_more = s.sac_count + s.tap_count > 0 || s.life + s.damage > 0;
            s.obj == *o && s.taps() && !takes_more && !s.units.is_empty()
        })
    };
    let more = tapped.iter().filter(|o| !for_mana(o)).count();
    needed <= most_mana(g, p) + more
}

/// The least mana that pays `cost`: one for each symbol that life can't pay. `None` if nothing
/// pays it.
pub(crate) fn least_mana(g: &Game, p: PlayerId, cost: &ManaCost) -> Option<usize> {
    let life_for = crate::payment_rules::life_for_mana(g, p);
    let reqs = expand(cost, None)?;
    Some(reqs.iter().filter(|r| r.needs_one_unit(&life_for)).count())
}

/// The most mana `p` could have for a cost, an upper bound ([`potential_mana_count`]).
pub(crate) fn most_mana(g: &Game, p: PlayerId) -> usize {
    g.player(p).mana_pool.mana.len() + potential_mana_count(g, p, None) as usize
}

/// [`potential_mana_count`] with mana abilities that leave what each of `needs` asks for, one
/// count for each.
pub(crate) fn potential_mana_leaving(
    g: &Game,
    p: PlayerId,
    reserve: Option<ObjectId>,
    needs: &[CostNeed],
) -> Vec<u32> {
    let life = payable_life(g, p);
    let count = |sources: &[ManaSource], needs: &[CostNeed]| {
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
                    run: None,
                    card: None,
                })
            })
            .collect();
        // (Which objects are alike doesn't matter for this.)
        let objects = Objects::default();
        let most = |n: &CostNeed| {
            let left = vec![SacInfo::of_need(g, n)];
            let planner = Planner::new(&[], &units, sources, &objects, life, left);
            planner.capacity(&|_| true) as u32
        };
        needs.iter().map(most).collect::<Vec<u32>>()
    };
    let life_for = crate::payment_rules::life_for_mana(g, p);
    let in_pool = g.player(p).mana_pool.mana.len();
    let mut sources = mana_sources(g, p, reserve);
    let mut types = types_there(g, p, &sources);
    let mut left = filters::yields(g, p, reserve);
    while !left.is_empty() {
        let most = in_pool + count(&sources, &[CostNeed::default()])[0] as usize;
        let there = |r: &Req| r.type_mask(&life_for).is_none_or(|of| of & types != 0);
        let (now, later): (Vec<_>, Vec<_>) = left
            .into_iter()
            .partition(|f| f.cost.len() <= most && f.cost.iter().all(there));
        if now.is_empty() {
            break;
        }
        types = now.iter().fold(types, |a, f| a | f.types);
        sources.extend(now.into_iter().filter_map(|f| f.source));
        left = later;
    }
    count(&sources, needs)
}

/// The types `p` may spend the mana in their pool and what `sources` could make as (CR 609.4b),
/// as a set of [`type_bit`]s.
fn types_there(g: &Game, p: PlayerId, sources: &[ManaSource]) -> u8 {
    let spend = payer_spend(g, p, &SpendContext::default());
    let units = units_for(g, p, &spend, sources, &[], &FedToDelve::default());
    let types = units.iter().flat_map(|u| &u.types);
    types.fold(0, |all, t| all | type_bit(*t))
}

#[derive(Clone, Copy, Debug, PartialEq)]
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
    /// Whether paying the symbol takes at least one unit of mana ({2/C} takes one or two):
    /// Phyrexian symbols can be paid with life, and so can symbols an effect lets the payer
    /// pay with life.
    fn needs_one_unit(self, life_for: &[(Color, u32)]) -> bool {
        self.life(life_for).is_none()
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

    /// Whether the symbol is a mana payment (CR 601.2g) even if life pays for it: a Phyrexian
    /// one is only as mana of its color (CR 601.2b), and that an effect may let the payer pay
    /// life rather than ("For each {B} in a cost, you may pay 2 life rather than pay that mana.").
    fn is_mana_payment(self, life_for: &[(Color, u32)]) -> bool {
        let of = |c: Color| life_for.iter().any(|(x, _)| *x == c);
        match self {
            Req::Card(_) | Req::PhyrexianAny => false,
            Req::Phyrexian(c) => of(c),
            Req::PhyrexianHybrid(a, b) => of(a) || of(b),
            _ => true,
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

/// The types unit `u` may pay symbol `req` as with one mana: one, or either half of a hybrid
/// symbol. (Snow mana of any type pays {S}, and any mana generic mana.)
fn pays_as(req: Req, u: &Unit) -> [Option<ManaType>; 2] {
    let as_type = |t: ManaType| u.types.contains(&t).then_some(t);
    let color = |c: Color| as_type(ManaType::from_color(c));
    match req {
        Req::Colored(c) | Req::TwoHybrid(c) | Req::Phyrexian(c) => [color(c), None],
        Req::Colorless => [as_type(ManaType::C), None],
        Req::Hybrid(a, b) | Req::PhyrexianHybrid(a, b) => [color(a), color(b)],
        Req::ColorlessHybrid(c) => [as_type(ManaType::C), color(c)],
        Req::Snow if u.snow && u.generic_ok => [u.types.first().copied(), None],
        Req::Generic if u.generic_ok => [u.types.first().copied(), None],
        Req::Card(_)
        | Req::Snow
        | Req::Generic
        | Req::XOf(_)
        | Req::PhyrexianAny
        | Req::AnyType(..) => [None, None],
    }
}

/// Whether two units of mana are alike for the planner (all but where they come from).
fn same_unit(a: &Unit, b: &Unit) -> bool {
    a.types == b.types
        && a.made == b.made
        && a.snow == b.snow
        && a.restriction_ok == b.restriction_ok
        && a.generic_ok == b.generic_ok
        && a.run.map(|r| r.at) == b.run.map(|r| r.at)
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
    /// It's one of a run of its source's units of one type ([`ManaSource::one_type`]):
    /// they pay only as one type between them.
    run: Option<Run>,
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

/// A run of units of one type in a payment: which of all the sources' runs it is, and its
/// place among those of its source.
#[derive(Clone, Copy, Debug)]
struct Run {
    id: usize,
    at: usize,
}

/// Plans which sources to activate. Returns (source index, chosen types per unit) for
/// each source to activate, or None if the cost can't be paid.
pub fn plan_payment(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Plan> {
    plan_keeping(g, p, cost, spend, reserve).map(|(plan, _)| plan)
}

/// [`plan_payment`], and `spend` with what the plan leaves for the cost's other parts: so many
/// objects of each kind for a total power or number of counters
/// ([`SpendContext::totals_needed`]).
fn plan_keeping<'a>(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &'a SpendContext,
    reserve: Option<ObjectId>,
) -> Option<(Plan, Cow<'a, SpendContext>)> {
    if spend.totals_needed.is_empty() {
        return Some((plan_mana(g, p, cost, spend, reserve)?, Cow::Borrowed(spend)));
    }
    crate::cost_needs::each_way_to_reach(spend)
        .into_iter()
        .find_map(|s| Some((plan_mana(g, p, cost, &s, reserve)?, Cow::Owned(s))))
}

/// [`plan_payment`] with nothing left to choose among for the cost's other parts.
fn plan_mana(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Plan> {
    let mut reqs: Vec<Req> = Vec::new();
    for (i, n) in spend.fed.parts().enumerate() {
        reqs.extend(std::iter::repeat_n(Req::Card(i), n));
    }
    reqs.extend(expand(cost, spend.x_spend)?);
    // No mana may be spent: neither the pool's nor any mana ability's (only life pays).
    if spend.no_mana {
        return solve_payment(g, p, &reqs, spend, &Means::of(g, p, &[]));
    }
    let sources_for = |needed: usize| {
        let mut sources = sources_to_pay(g, p, spend, reserve, false, Some(needed));
        if let Some(taken) = g.mana_planned.as_ref().and_then(|m| m.taken.as_ref()) {
            sources = taken.sources(sources);
        }
        // The permanent whose ability is being paid for, only if no other land does as well: one
        // that becomes a creature (Treetop Village) is to attack or block, untapped.
        if spend.is_ability {
            let own = |s: &&mut ManaSource| Some(s.obj) == spend.source;
            for s in sources.iter_mut().filter(own) {
                s.cost_rank = s.cost_rank.max(price::TAPS_CREATURE);
            }
        }
        sources
    };
    let sources = sources_for(units_needed(&reqs));
    let means = Means::of(g, p, &sources);
    // A mana ability that costs mana may pay for less: Fetid Heath turns a Plains's {W} into
    // {W}{B}, and no Blood Pet is sacrificed for the {B}. (The cost of one that's planned is
    // paid with what's planned for it.)
    let as_planned = spend.check_only || spend.any_payment || g.mana_planned.is_some();
    let cheaper = |plan: &Plan| {
        if as_planned || price::is_trivial(plan) || could_activate(g, p) == 0 {
            return None;
        }
        let price = Price::of(g, p, plan, spend);
        let mut g = g.clone();
        let new = || StepsLeft::new(&g, p, STEPS_FOR_CHEAPER);
        let steps = g.special.steps_left.clone().unwrap_or_else(new);
        g.special.steps_left = Some(steps);
        g.special.short_search = true;
        let one = plan_with_cheaper_filter(&g, p, &reqs, spend, reserve, &sources_for, price);
        let known = one.as_ref().unwrap_or(plan);
        // (That one pays no symbol with life.)
        let life = reqs.iter().any(|r| r.life(&spend.pay_life_for).is_some());
        let not_looked_for = if life { 1 } else { 2 };
        let others =
            g.special.payment_limits.allow_any() && could_activate(&g, p) >= not_looked_for;
        let less = || plan_with_nothing_as_dear(&g, p, cost, spend, reserve, known, life);
        others.then(less).flatten().or(one)
    };
    let with_filters = || {
        let plan = plan_with_filters(g, p, &reqs, spend, reserve, &sources_for)?;
        cheaper(&plan).or(Some(plan))
    };
    let Some(mut plan) = solve_payment(g, p, &reqs, spend, &means) else {
        return with_filters();
    };
    if let Some(plan) = cheaper(&plan) {
        return Some(plan);
    }
    if !spend.any_payment {
        plan = fewer_objects(g, p, &reqs, spend, sources.clone(), plan);
    }
    as_it_works(g, p, plan, spend, reserve).or_else(with_filters)
}

/// How many symbols are tried in all for a payment with mana abilities that cost mana that costs
/// less than the one there is ([`plan_with_cheaper_filter`], [`plan_with_nothing_as_dear`]).
const STEPS_FOR_CHEAPER: usize = 1500;

/// A payment of `cost` that costs less than `plan` as nothing in it costs as much as what costs the
/// most in `plan` ([`price::level`]), or as no life is paid for a symbol where that kills the
/// player. Several mana abilities that cost mana are planned together only where the cost can't be
/// paid otherwise ([`plan_with_filters`]): Izzet and Golgari Signet, rather than Composite Golem
/// sacrificed for {U}{R}{B}{G}. (`life`: it may pay for some of the symbols.)
fn plan_with_nothing_as_dear(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    plan: &Plan,
    life: bool,
) -> Option<Plan> {
    let price = Price::of(g, p, plan, spend);
    let paid = (plan.symbol_life > 0).then_some(price::COSTS_LIFE);
    let levels = plan.iter().map(|(s, _)| price::level(s)).chain(paid);
    let dearest = levels.max()?;
    let all = sources_to_pay(g, p, spend, reserve, true, None);
    let there = |level: &u8| {
        life && *level == price::COSTS_LIFE || all.iter().any(|s| price::level(s) == *level)
    };
    let dearer = (price::TAKES_OTHERWISE..dearest).filter(there);
    let levels = std::iter::once(price::TAPS_CREATURE).chain(dearer);
    let survives = price.lethal && plan.symbol_life > 0;
    let mut limits = levels
        .map(Limits::up_to)
        .chain(survives.then(Limits::symbols_with_mana));
    let mut then = g.clone();
    limits.find_map(|limits| {
        then.special.payment_limits = limits;
        let cheaper = plan_mana(&then, p, cost, spend, reserve)?;
        (Price::of(g, p, &cheaper, spend) < price).then_some(cheaper)
    })
}

/// `plan` as it works: if the mana of some of its activations depends on the object they take
/// ([`ManaSource::exact`]), the order matters, and those after the last mana ability that costs
/// mana are put in one that works ([`in_a_working_order`]). `None` if none is found.
fn as_it_works(
    g: &Game,
    p: PlayerId,
    mut plan: Plan,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<Plan> {
    let filter = plan.iter().rposition(|(s, _)| s.mana.is_some());
    let start = filter.map_or(0, |at| at + 1);
    let changing = plan.iter().filter(|(s, _)| s.changes_what_counts());
    if changing.count() < 2 || !plan[start..].iter().any(|(s, _)| s.exact) {
        return Some(plan);
    }
    let mut then = looking_ahead(g);
    crate::costs_export::untracked(|| {
        activate_plan(&mut then, p, &plan, spend, reserve, |_, k| k == start)
    })?;
    let rest = Plan::from(plan.split_off(start));
    let mut tries = rest.len() + MAX_TO_ORDER;
    let rest = in_a_working_order(&then, p, rest, spend, reserve, &mut tries)?;
    plan.extend(rest.acts);
    Some(plan)
}

/// How many activations are looked ahead to for the order of one payment, besides those of the
/// order tried first ([`in_a_working_order`]).
const MAX_TO_ORDER: usize = 40;

/// `plan`, with its activations in an order in which each makes the mana planned for it; `None`
/// if none is found. What one takes can be what the mana of another counts, or what the other
/// takes: Squandered Resources ("Sacrifice a land: Add one mana of any type the sacrificed land
/// could produce.") sacrifices Nykthos, Shrine to Nyx before a creature that adds to its devotion
/// is taken; but Lake of the Dead sacrifices a land that's a Swamp because of Urborg, Tomb of
/// Yawgmoth before Squandered Resources sacrifices Urborg. They're activated on copies of the
/// game, at most `tries` in all; the order they're in is tried first.
fn in_a_working_order(
    g: &Game,
    p: PlayerId,
    mut plan: Plan,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    tries: &mut usize,
) -> Option<Plan> {
    if plan.is_empty() {
        return Some(plan);
    }
    let of = |g: &Game, t: ManaType| {
        let pool = &g.player(p).mana_pool.mana;
        pool.iter().filter(|m| m.ty == t).count()
    };
    for k in 0..plan.len() {
        // (Those that change nothing the others count stay where they are.)
        if k > 0 && !(plan[0].0.changes_what_counts() && plan[k].0.changes_what_counts()) {
            continue;
        }
        *tries = tries.checked_sub(1)?;
        plan[..=k].rotate_right(1);
        let (_, types) = &plan[0];
        let mut then = looking_ahead(g);
        let infos = planned_infos(g, &plan, spend);
        let rest = Rest::of(g, &plan, &infos);
        let activated = crate::costs_export::untracked(|| {
            activate_planned(&mut then, p, &plan[0], rest, 0, reserve)
        });
        let made = |t: &ManaType| {
            let planned = types.iter().filter(|u| *u == t).count();
            of(&then, *t) >= of(g, *t) + planned
        };
        if activated.is_some() && types.iter().all(made) {
            let rest = Plan::from(plan[1..].to_vec());
            if let Some(rest) = in_a_working_order(&then, p, rest, spend, reserve, tries) {
                plan.truncate(1);
                plan.extend(rest.acts);
                return Some(plan);
            }
        }
        plan[..=k].rotate_left(1);
    }
    None
}

/// How many objects a plan's activations take (sacrifice, exile, discard or tap), their own
/// permanents sacrificed included.
fn objects_taken(plan: &Plan) -> usize {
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
    mut plan: Plan,
) -> Plan {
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
            if let Some(alt) = solve_payment(g, p, reqs, spend, &Means::of(g, p, &without)) {
                let fewer = objects_taken(&alt) < objects_taken(&plan);
                let of = |plan: &Plan| Price::of(g, p, plan, spend);
                if fewer && of(&alt) <= of(&plan) {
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

/// One activation of a planned payment, with the types its units are planned as.
pub type PlannedAct = (ManaSource, Vec<ManaType>);

/// The activations of a payment, in the order they're carried out.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    acts: Vec<PlannedAct>,
    /// The life paid for symbols besides (CR 107.4f).
    pub symbol_life: u32,
}

impl Plan {
    /// This, the rest of a payment, after the activations `begun`.
    fn after(mut self, begun: impl IntoIterator<Item = PlannedAct>) -> Plan {
        self.acts.splice(0..0, begun);
        self
    }
}

impl std::ops::Deref for Plan {
    type Target = Vec<PlannedAct>;
    fn deref(&self) -> &Vec<PlannedAct> {
        &self.acts
    }
}

impl std::ops::DerefMut for Plan {
    fn deref_mut(&mut self) -> &mut Vec<PlannedAct> {
        &mut self.acts
    }
}

impl From<Vec<PlannedAct>> for Plan {
    fn from(acts: Vec<PlannedAct>) -> Plan {
        Plan {
            acts,
            symbol_life: 0,
        }
    }
}

/// Whether two sources are uses of one ability.
fn same_ability(a: &ManaSource, b: &ManaSource) -> bool {
    a.obj == b.obj && a.ability.uid == b.ability.uid
}

/// What there is to pay a cost with.
#[derive(Clone, Copy)]
struct Means<'a> {
    sources: &'a [ManaSource],
    /// The pool's mana, but for these units of it.
    skip_pool: &'a [usize],
    life: u32,
    /// The mana cost of one of the sources, to be paid before it's activated.
    first: Option<&'a FirstCost<'a>>,
}

impl<'a> Means<'a> {
    /// `sources`, and all of `p`'s pool and life.
    fn of(g: &Game, p: PlayerId, sources: &'a [ManaSource]) -> Self {
        Means {
            sources,
            skip_pool: &[],
            life: payable_life(g, p),
            first: None,
        }
    }
}

/// A cost paid along with another, before it: the mana cost of a mana ability that the payment
/// of the other uses (CR 605.3a, 601.2g; [`filters`]). It's paid with what there is before that
/// ability is activated, and the mana it leaves pays for the other too.
struct FirstCost<'a> {
    /// The mana ability. (Among the sources, each of the ways its mana can turn out, as if it
    /// cost no mana.)
    of: &'a ManaSource,
    reqs: &'a [Req],
    spend: &'a SpendContext,
    /// What the sources that pay it may not take (sacrifice, exile or discard).
    spared: &'a [ObjectId],
    /// The ability is activated even if the other cost needs none of its mana
    /// ([`filters::plan_tapping`]).
    anyway: bool,
}

/// The units of mana there are to pay `spend` with: the pool's (except those at `skip_pool`),
/// then those `sources` make, each source's with the card of its permanent if `fed`
/// ([`SpendContext::fed`]) has a use for that and it sacrifices it.
fn units_for(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    sources: &[ManaSource],
    skip_pool: &[usize],
    fed: &FedToDelve,
) -> Vec<Unit> {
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
            restriction_ok: m.can_spend_in(g, p, spend),
            generic_ok: m.pays_generic(),
            run: None,
            card: None,
        });
    }
    let mut runs = 0;
    // (Those of one permanent mostly pay alike.)
    let mut last: Option<(ObjectId, Option<&ManaRestriction>, (bool, bool, bool))> = None;
    for (si, s) in sources.iter().enumerate() {
        // What made the mana decides what it may pay: whether it's from a snow source, and
        // the restrictions on spending it (a triggered mana ability's source makes what that
        // ability adds, CR 106.3).
        let pays = |from: ObjectId, restriction: Option<&ManaRestriction>| {
            let snow = g.obj(from).chars.has_supertype(Supertype::Snow);
            let ok = may_pay_for(g, p, from, restriction, spend);
            (
                snow,
                ok,
                !matches!(restriction, Some(ManaRestriction::NotGeneric)),
            )
        };
        let restriction = source_restriction(s);
        let own = match last {
            Some((o, r, own)) if o == s.obj && r == restriction => own,
            _ => pays(s.obj, restriction),
        };
        last = Some((s.obj, restriction, own));
        let made = s.units.len() - s.triggered.len();
        // (Units of a known type are of one type whatever they pay.)
        let open: Vec<OneType> = s
            .one_type
            .iter()
            .copied()
            .filter(|r| s.units[r.start].len() > 1)
            .collect();
        for (k, u) in s.units.iter().enumerate() {
            let (snow, ok, generic_ok) = match k.checked_sub(made).map(|i| &s.triggered[i]) {
                Some(t) => pays(t.source, t.restriction.as_ref()),
                None => own,
            };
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
                run: open
                    .iter()
                    .position(|r| (r.start..r.start + r.len).contains(&k))
                    .map(|at| Run { id: runs + at, at }),
                card: None,
            });
        }
        if let Some(card) = card_use(s, fed) {
            units.push(Unit {
                types: Vec::new(),
                made: Vec::new(),
                snow: false,
                source: Some(si),
                pool_index: None,
                restriction_ok: true,
                generic_ok: card.delve,
                run: None,
                card: Some(card),
            });
        }
        runs += open.len();
    }
    units
}

/// What the card of the permanent that `s` sacrifices may be exiled for, if anything, once it's
/// in the graveyard.
fn card_use(s: &ManaSource, fed: &FedToDelve) -> Option<CardUse> {
    // (Not of one that takes another object too: register `default-cost-helpers`.)
    let delve = s.sac_count + s.tap_count == 0 && fed.permanents.contains(&s.obj);
    let takes = |i: &usize| match *i < fed.needed.len() {
        true => fed.accepted_by(*i).contains(&s.obj),
        false => delve,
    };
    let parts = (0..fed.parts().count()).filter(takes).collect();
    let card = CardUse { delve, parts };
    let feeds = s.sacrifices() && !s.exiles() && (card.delve || !card.parts.is_empty());
    feeds.then_some(card)
}

/// The objects that the sources of a payment are of, or that one takes as its only choice (Food
/// Chain, listed once for each creature it could exile), and which of them are alike.
#[derive(Default)]
struct Objects {
    ids: Vec<ObjectId>,
    /// The sources of each: its own, then others' that take it as their only choice.
    of: Vec<Vec<usize>>,
    /// For each source: the objects it's one of the sources of, and its place among those.
    places: Vec<Vec<(usize, usize)>>,
    /// For each object: the first one like it, itself if there's none before it. Exchanging two
    /// that are alike, with their sources, makes of each payment another that costs the same:
    /// each source of one makes the same mana as the other's for the same cost, and every other
    /// cost that takes objects could take both or neither.
    like: Vec<usize>,
}

impl Objects {
    /// Those of `sources`, which make `units` and pay a cost whose other parts take what `tail`
    /// says. (Which are alike is told only if some cost takes objects: otherwise
    /// [`Planner::twins`] finds what there is.)
    fn new(sources: &[ManaSource], units: &[Unit], tail: &[SacInfo]) -> Objects {
        let mut ids: Vec<ObjectId> = Vec::new();
        let mut of: Vec<Vec<usize>> = Vec::new();
        let mut places = vec![Vec::new(); sources.len()];
        let mut add = |o: ObjectId, s: usize| {
            let at = ids.iter().position(|x| *x == o).unwrap_or_else(|| {
                ids.push(o);
                of.push(Vec::new());
                of.len() - 1
            });
            places[s].push((at, of[at].len()));
            of[at].push(s);
        };
        for (s, source) in sources.iter().enumerate() {
            add(source.obj, s);
        }
        for (s, source) in sources.iter().enumerate() {
            match source.sac_pool[..] {
                [only] if source.exact && only != source.obj => add(only, s),
                _ => {}
            }
        }
        let mut objects = Objects {
            like: (0..of.len()).collect(),
            ids,
            of,
            places,
        };
        let sac: Vec<SacInfo> = sources.iter().map(|s| s.sac_info()).collect();
        if sac.iter().chain(tail).any(|i| i.takes() > 0) {
            objects.find_alike(sources, units, tail, &sac);
        }
        objects
    }

    /// Fills in which are alike, where costs take objects.
    fn find_alike(
        &mut self,
        sources: &[ManaSource],
        units: &[Unit],
        tail: &[SacInfo],
        sac: &[SacInfo],
    ) {
        let (ids, of) = (&self.ids, &self.of);
        let mut units_of: Vec<Vec<&Unit>> = vec![Vec::new(); sources.len()];
        for unit in units {
            if let Some(s) = unit.source {
                units_of[s].push(unit);
            }
        }
        // The different sets of objects that costs take some of, and whose costs do (sources; the
        // cost's other parts come after those).
        let mut sets: Vec<(&[ObjectId], Vec<usize>)> = Vec::new();
        for (k, i) in sac.iter().chain(tail).enumerate() {
            for set in [&i.pool[..], &i.tap_pool[..]] {
                let at = sets.iter().position(|(x, _)| *x == set);
                let at = at.unwrap_or_else(|| {
                    sets.push((set, Vec::new()));
                    sets.len() - 1
                });
                sets[at].1.push(k);
            }
        }
        // The ability source `s` of object `x` is of: one of its own, by the first of its sources
        // that is, or another's.
        let ability = |x: usize, s: usize| {
            let same = |t: &usize| same_ability(&sources[*t], &sources[s]);
            let another = (sources[s].obj, sources[s].ability.uid);
            match sources[s].obj == ids[x] {
                true => Err(of[x].iter().position(same)),
                false => Ok(another),
            }
        };
        let costs = |s: usize| {
            let (x, i) = (&sources[s], &sac[s]);
            let price = (
                x.life,
                x.damage,
                x.harm,
                x.gains,
                x.energy,
                x.x,
                x.cost_rank,
            );
            let takes = (i.count, i.tap_count, i.self_sac, i.taps_self, i.offer);
            (price, takes, x.repeat, x.shared, x.exact)
        };
        let alike = |x: usize, y: usize| {
            let (a, b) = (ids[x], ids[y]);
            let other = |o: ObjectId| match o {
                o if o == a => b,
                o if o == b => a,
                o => o,
            };
            let exchanged = |p: &[ObjectId], q: &[ObjectId]| {
                p.len() == q.len() && p.iter().all(|o| q.contains(&other(*o)))
            };
            let pairs = || of[x].iter().copied().zip(of[y].iter().copied());
            let same_mana = |(s, t): (usize, usize)| {
                let (u, v) = (&units_of[s], &units_of[t]);
                costs(s) == costs(t)
                    && u.len() == v.len()
                    && u.iter().zip(v).all(|(u, v)| same_unit(u, v))
                    && ability(x, s) == ability(y, t)
            };
            let same_objects = |(s, t): (usize, usize)| {
                exchanged(&sac[s].pool, &sac[t].pool)
                    && exchanged(&sac[s].tap_pool, &sac[t].tap_pool)
            };
            let both_or_neither = |(set, by): &(&[ObjectId], Vec<usize>)| {
                set.contains(&a) == set.contains(&b)
                    || by.iter().all(|s| of[x].contains(s) || of[y].contains(s))
            };
            of[x].len() == of[y].len()
                && pairs().all(same_mana)
                && sets.iter().all(both_or_neither)
                && pairs().all(same_objects)
        };
        for y in 1..of.len() {
            let mut before = (0..y).filter(|&x| self.like[x] == x);
            if let Some(x) = before.find(|&x| alike(x, y)) {
                self.like[y] = x;
            }
        }
    }

    /// The sources of a permanent that's like one before it and adds nothing to it: all of them
    /// are such that it doesn't matter which of the two activates them ([`ManaSource::shared`]).
    fn doubles(&self, sources: &[ManaSource]) -> Vec<usize> {
        let same = |a: &[ObjectId], b: &[ObjectId]| a.iter().all(|o| b.contains(o));
        let either = |(&s, &t): (&usize, &usize)| {
            let (a, b) = (&sources[s], &sources[t]);
            a.shared && same(&a.sac_pool, &b.sac_pool) && same(&a.tap_pool, &b.tap_pool)
        };
        let double = |y: &usize| {
            let x = self.like[*y];
            x != *y && self.of[x].iter().zip(&self.of[*y]).all(either)
        };
        let doubles = (0..self.of.len()).filter(double);
        doubles.flat_map(|y| &self.of[y]).copied().collect()
    }
}

/// Solves a payment of `reqs` with `means`: the sources to activate, in order, with the types
/// each unit should make.
fn solve_payment(
    g: &Game,
    p: PlayerId,
    reqs: &[Req],
    spend: &SpendContext,
    means: &Means,
) -> Option<Plan> {
    let mut sources = means.sources;
    let fed = &spend.fed;
    let mut units = units_for(g, p, spend, sources, means.skip_pool, fed);
    let tail = need_infos(g, spend);
    let mut objects = Objects::new(sources, &units, &tail);
    // (One permanent's activations of an ability do for all that have it.)
    let doubles = objects.doubles(sources);
    let left: Vec<ManaSource>;
    if !doubles.is_empty() {
        let kept = (0..sources.len()).filter(|s| !doubles.contains(s));
        left = kept.map(|s| sources[s].clone()).collect();
        sources = &left;
        units = units_for(g, p, spend, sources, means.skip_pool, fed);
        objects = Objects::new(sources, &units, &tail);
    }
    let mut first_units = Vec::new();
    if let Some(first) = means.first {
        first_units = units_for(g, p, first.spend, sources, means.skip_pool, fed);
        for u in &mut first_units {
            let may = |s: usize| !same_ability(&sources[s], first.of);
            let may = |s: usize| may(s) && sources[s].sparing(first.spared).is_some();
            // (The card of a permanent pays only for what exiles it.)
            u.restriction_ok &= u.card.is_none() && u.source.is_none_or(may);
        }
    }
    let energy = energy_for_mana(g, p, spend);
    // Whether the player would pay something else than the life the symbols could take.
    let life_replaced = crate::kw::replaces_paying_life(g, p, 2 * reqs.len() as u32);
    // Whether the total cost includes a mana payment if life pays for each symbol it can.
    let is_mana = |r: &Req| r.is_mana_payment(&spend.pay_life_for);
    let mana_payment = spend.mana_paid_otherwise || reqs.iter().any(is_mana);
    let one_with_mana =
        !mana_payment && (!spend.fed.needed.is_empty() || spend.fed.first.is_some());
    // The life total that the payment shouldn't bring to 0 or less.
    let life_total = u32::try_from(g.player(p).life).unwrap_or(0);
    // The most life paid for symbols, and the most sources used of those that cost the same.
    let limits = &g.special.payment_limits;
    let most_for_symbols = limits.symbol_life;
    let most_used = limits.most_used();
    // As `search` says, given up after `steps` symbols tried.
    let steps_left = g.special.steps_left.as_ref();
    let solved = |search: &Search, steps: usize| {
        let steps = steps_left.map_or(steps, |left| left.left().min(steps));
        let Search {
            twos,
            left_out,
            life,
            most,
            survives,
        } = *search;
        let mut planner = Planner::new(reqs, &units, sources, &objects, means.life, tail.clone());
        planner.life_total = life_total;
        planner.survives = survives;
        planner.most_for_symbols = most_for_symbols;
        planner.most_used = most_used.clone();
        planner.twos_left = twos;
        planner.life_kept = spend.life_needed;
        planner.life_used = spend.life_needed;
        planner.life_replaced = life_replaced;
        planner.mana_payment = mana_payment;
        planner.energy = energy;
        planner.life_for = spend.pay_life_for.clone();
        planner.x_distinct = spend.x_spend.is_some_and(|x| x.distinct);
        planner.cards_left = spend.fed.generic;
        planner.one_with_mana = one_with_mana;
        planner.most_sacrificed = most.or(spend.fed.most);
        planner.all_given_up = most.is_some();
        planner.steps_left = steps;
        // "Players can't pay life to cast spells ..." (Phyrexian mana, CR 107.4f; see
        // `rule_statics::payment`).
        planner.phyrexian_life =
            life && !crate::rule_statics::payment::forbids_life(g, p, spend.cost_of);
        planner.first = means
            .first
            .map(|first| First::new(first, &first_units, sources));
        planner.left_out = left_out.to_vec();
        // (The mana ability whose cost is paid first is activated whatever it costs.)
        if let Some(first) = &planner.first {
            let of = planner.left_out.iter_mut().zip(&first.of);
            of.for_each(|(out, of)| *out &= !*of);
        }
        // (One activated anyway is so in the first way its mana can turn out that does.)
        let run = |planner: &mut Planner| match means.first.filter(|first| first.anyway) {
            None => planner.solve_first(0, &[]),
            Some(first) => {
                let mut ways = (0..sources.len()).filter(|&s| same_ability(&sources[s], first.of));
                ways.any(|s| {
                    if planner.blocked(s) || !planner.affordable(s) {
                        return false;
                    }
                    planner.put_in_use(s);
                    let solved = planner.solve_first(0, &[]);
                    if !solved {
                        planner.out_of_use(s);
                    }
                    solved
                })
            }
        };
        let mut paid = run(&mut planner);
        if !paid && planner.miscounted {
            planner.each_way = true;
            paid = run(&mut planner);
        }
        if let Some(left) = steps_left {
            let given_up = !paid && planner.steps_left == 0;
            left.take(steps - planner.steps_left, given_up);
        }
        paid.then_some(planner)
    };
    let any = vec![false; sources.len()];
    // (Shared among the mana abilities that cost mana, where there's another payment already.)
    let steps = match spend.fed.most {
        None if g.special.short_search => STEPS_FOR_LESS,
        None => STEPS,
        Some(_) if means.first.is_some() => STEPS_TO_FEED / filters::MAX_FILTERS,
        Some(_) => STEPS_TO_FEED,
    };
    // The plan of a payment found, if the player's life lasts for it.
    let planned = |planner: &Planner| -> Option<Plan> {
        // Which sources are used, and what each of their units should produce, in the order
        // they're to be activated (`Planner::in_order`, `pay_mana`).
        let mut order: Vec<(usize, bool)> = (0..sources.len())
            .filter(|&s| planner.in_use[s] > 0)
            .map(|s| (s, planner.pays_first(s)))
            .collect();
        planner.in_order(&mut order);
        // Each unit is made as a type that may be spent as the type planned for it, that
        // type itself where it can be (CR 609.4b: white mana spent as though it were red is
        // planned as red, made as white; `Unit::made_as`). A run of units of one type are all
        // made as the one type that may be spent as each type planned for them (generic mana they
        // pay takes any; `Planner::one_made`).
        let made = |(u, t): (usize, ManaType)| {
            let run = units[u].run.and_then(|r| planner.one_made(r.id));
            run.unwrap_or_else(|| units[u].made_as(t))
        };
        let mut out: Vec<PlannedAct> = Vec::new();
        for &(si, pays_first) in &order {
            // All are listed in the order of the source's units.
            let start = planner.source_units[si].first().copied().unwrap_or(0);
            let mut types: Vec<(usize, ManaType)> = planner
                .assign
                .iter()
                .filter(|(u, _)| units[*u].source == Some(si) && units[*u].card.is_none())
                .map(|&(u, t)| (u - start, made((u, t))))
                .collect();
            types.sort_by_key(|(u, _)| *u);
            let mut s = sources[si].clone();
            if let Some(first) = means.first.filter(|_| pays_first) {
                s = s.sparing(first.spared)?;
            }
            s.planned = planned_mana(&s, &types);
            let mut used = planner.assign.iter().map(|(u, _)| &units[*u]);
            s.delved = used.any(|u| u.card.is_some() && u.source == Some(si));
            out.push((s, types.into_iter().map(|(_, t)| t).collect()));
        }
        if let Some(first) = means.first {
            // The mana that pays the cost of the mana ability, for when it's activated.
            let by = &planner.assign[..first.reqs.len()];
            let (f, _) = out.iter_mut().find(|(s, _)| same_ability(s, first.of))?;
            f.mana = first.of.mana.clone();
            f.cost_pool = by
                .iter()
                .filter_map(|(u, _)| units[*u].pool_index)
                .collect();
            f.cost_sources = order.iter().filter(|(_, pays_first)| *pays_first).count();
            let of_source = |&(u, t): &(usize, ManaType)| {
                let s = units[u].source?;
                Some((
                    sources[s].maker(u - planner.source_units[s][0]),
                    made((u, t)),
                ))
            };
            f.cost_mana = by.iter().filter_map(of_source).collect();
        }
        let used = out.iter().map(|(s, _)| s);
        life_lasts(used, means.life, spend.life_needed).then_some(Plan {
            acts: out,
            symbol_life: planner.symbol_life,
        })
    };
    let all = Search {
        twos: reqs.len(),
        left_out: &any,
        life: true,
        most: None,
        survives: false,
    };
    let first = solved(&all, steps)?;
    let plan = planned(&first);
    // (X paid with mana of several colors takes the first of them whatever that costs,
    // [`Planner::start_x`]: Soul Burn.)
    let any_color_of_x = |r: &Req| matches!(r, Req::XOf(colors) if colors.count() > 1);
    let enough = spend.check_only || spend.any_payment && plan.is_some();
    if enough || reqs.iter().any(any_color_of_x) {
        return plan;
    }
    // (What delve or another part of the cost then exiles is sacrificed for that too.)
    let fed = !fed.needed.is_empty() || !fed.permanents.is_empty() || fed.most.is_some();
    planned(&cheapest(first, solved, !fed)).or(plan)
}

/// How one more payment is looked for ([`cheapest`]).
#[derive(Clone, Copy)]
struct Search<'a> {
    /// The most {2/C} symbols paid with two mana.
    twos: usize,
    /// The sources that aren't used.
    left_out: &'a [bool],
    /// Whether life is paid for symbols.
    life: bool,
    /// The most objects sacrificed, exiled or discarded for mana.
    most: Option<usize>,
    /// Not one that brings the player to 0 life or less ([`Planner::lethal`]).
    survives: bool,
}

/// The payment to make, given the first one the search finds and how to look for others.
///
/// The search pays each symbol with the cheapest mana left for it, whatever that leaves for the
/// others: {W}{B} with Scrubland, Savannah and Blood Pet as Scrubland's {W} and Blood Pet's {B}.
/// And it pays each {2/C} with one mana of its color wherever it can, whatever that costs, and
/// otherwise with two, even if only because an earlier symbol took the last unit of its color,
/// where another would have done (Kin-Tree Severance's {2/W}{2/B}{2/G} with Savannah, Scrubland and
/// Bayou). So:
///
/// 1. Permanents tapped for mana pay for all of it, with no life or damage, wherever they can.
/// 2. No payment brings the player to 0 life or less where another doesn't.
/// 3. No life is paid for symbols where that costs more ([`Price`]).
/// 4. None of what costs the player more than a tapped land (the worst first) is used where the
///    rest pays at a lower price in another way: creatures aren't tapped where lands pay, nor
///    damage taken for what a Treasure pays, nor anything else sacrificed for what damage does.
/// 5. As few objects as can be are sacrificed, exiled or discarded, at no higher price (if
///    `fewest`): one Blood Vassal pays {1}{B} rather than two Blood Pets.
/// 6. As few {2/C} symbols as can be are paid with two mana, at no higher price.
fn cheapest<'a>(
    first: Planner<'a>,
    solved: impl Fn(&Search, usize) -> Option<Planner<'a>>,
    fewest: bool,
) -> Planner<'a> {
    let all = first.reqs.len();
    let mut planner = first;
    let sources = planner.in_use.len();
    let none = vec![false; sources];
    let mut search = Search {
        twos: all,
        left_out: &none,
        life: false,
        most: None,
        survives: false,
    };
    let solve = |search: Search| solved(&search, STEPS_FOR_LESS);
    let not_just_tapped =
        |s: usize| planner.life_or_damage(s) > 0 || planner.rank[s] > price::TAPS_CREATURE;
    let costly: Vec<bool> = (0..sources).map(not_just_tapped).collect();
    let mut used = costly.iter().zip(&planner.in_use);
    if planner.symbol_life > 0 || used.any(|(more, n)| *more && *n > 0) {
        let left_out = &costly[..];
        planner = solve(Search { left_out, ..search }).unwrap_or(planner);
    }
    if planner.lethal() {
        let with = Search {
            life: true,
            survives: true,
            ..search
        };
        planner = solve(with).unwrap_or(planner);
    }
    search.survives = !planner.lethal();
    let dear = |planner: &Planner, s: usize| planner.dear(s) != Price::default();
    let unused = |planner: &Planner| -> Vec<bool> {
        let costs = |s: usize| planner.in_use[s] == 0 && dear(planner, s);
        (0..sources).map(costs).collect()
    };
    if planner.symbol_life > 0 {
        let life = Price::of_life(planner.symbol_life);
        let costs_more = |s: usize| planner.in_use[s] == 0 && planner.dear(s) >= life;
        let left_out: Vec<bool> = (0..sources).map(costs_more).collect();
        let without = solve(Search {
            left_out: &left_out,
            ..search
        });
        let cheaper = without.filter(|w| w.price() < planner.price());
        planner = cheaper.unwrap_or(planner);
    }
    let mut needed = vec![false; sources];
    loop {
        let spared = |s: &usize| planner.in_use[*s] > 0 && !needed[*s] && dear(&planner, *s);
        let worst = |s: &usize| (planner.dear(*s), *s);
        let Some(s) = (0..sources).filter(spared).max_by_key(worst) else {
            break;
        };
        // Nor with another in its place that costs as much, or more.
        let (of_s, mut left_out) = (planner.dear(s), unused(&planner));
        for (t, out) in left_out.iter_mut().enumerate() {
            *out &= planner.dear(t) >= of_s;
        }
        left_out[s] = true;
        let without = solve(Search {
            left_out: &left_out,
            // (Life may be paid for a symbol rather than anything given up.)
            life: planner.symbol_life > 0 || of_s > Price::of_life(1),
            ..search
        });
        match without.filter(|w| w.price() < planner.price()) {
            Some(cheaper) => planner = cheaper,
            None => needed[s] = true,
        }
    }
    search.life = planner.symbol_life > 0;
    planner.all_given_up = true;
    while fewest && planner.given_up_for() > 1 {
        // With none that costs more than each of those used.
        let used = (0..sources).filter(|s| planner.in_use[*s] > 0);
        let most_used = used.map(|s| planner.dear(s)).max().unwrap_or_default();
        let dearer = |s: usize| planner.in_use[s] == 0 && planner.dear(s) > most_used;
        let left_out: Vec<bool> = (0..sources).map(dearer).collect();
        let fewer = solve(Search {
            left_out: &left_out,
            most: Some(planner.given_up_for() - 1),
            ..search
        });
        let Some(fewer) = fewer.filter(|w| w.price() <= planner.price()) else {
            break;
        };
        planner = fewer;
    }
    let left_out = unused(&planner);
    while all > planner.twos_left {
        let fewer = all - planner.twos_left - 1;
        let with = solve(Search {
            twos: fewer,
            left_out: &left_out,
            ..search
        });
        let Some(mut with) = with.filter(|w| w.price() <= planner.price()) else {
            break;
        };
        with.twos_left += all - fewer;
        planner = with;
    }
    planner
}

/// The energy `p` has for mana abilities as they pay for `spend`: not what the rest of the cost
/// takes ([`SpendContext::energy_kept`]).
fn energy_for_mana(g: &Game, p: PlayerId, spend: &SpendContext) -> u32 {
    let energy = g.player(p).counter(counters::ENERGY);
    energy.saturating_sub(spend.energy_kept)
}

/// Whether `life` pays for the life the activations of `sources` cost, in order: damage they deal
/// leaves less for the ones after them (CR 119.4; Ancient Tomb, then Mana Confluence), and for
/// the `kept` life the rest of the cost takes, and life they gain leaves more. (Damage can bring
/// the life total below 0 meanwhile: no player gets priority, CR 704.3.)
fn life_lasts<'a>(mut sources: impl Iterator<Item = &'a ManaSource>, life: u32, kept: u32) -> bool {
    let mut left = i64::from(life);
    let pays = |n: u32, left: i64| n == 0 || i64::from(n) <= left;
    sources.all(|s| {
        let enough = pays(s.life, left);
        left += i64::from(s.gains) - i64::from(s.life + s.damage);
        enough
    }) && pays(kept, left)
}

/// What to choose as the mana of a planned activation of `s` is made, given the type planned for
/// each of its units the payment spends (`types`, by unit).
fn planned_mana(s: &ManaSource, types: &[(usize, ManaType)]) -> PlannedMana {
    let made = s.units.len() - s.triggered.len();
    let mut out = PlannedMana::default();
    for (start, len, run) in type_choices(&s.units, &s.one_type) {
        let spent = types
            .iter()
            .find(|(u, _)| (start..start + len).contains(u))
            .map(|(_, t)| *t);
        if start >= made {
            out.triggered.extend(spent);
            continue;
        }
        // Mana of a known type that the payment doesn't spend matters too: this plan can be the
        // one where the ability makes it ("one mana of any type that land produced").
        let t = match (spent, s.units[start].as_slice()) {
            (Some(t), _) => t,
            (None, [t]) => *t,
            _ => continue,
        };
        out.made.extend(std::iter::repeat_n(t, len));
        // Mana a replacement effect multiplies: the ability's own is of the types before that,
        // one for each of its own units ({U}{B} for {U}{U}{B}{B}).
        let own = run.map_or(1, |r| r.own);
        out.own.extend(std::iter::repeat_n(t, own));
    }
    if let Some(color) = s.color {
        out.own = vec![color];
    }
    out.x = s.x;
    if s.collects_evidence() {
        out.evidence = s.sac_pool.clone();
    }
    out
}

/// The search behind [`plan_payment`]: assigns a unit of mana to each mana symbol of a
/// cost, backtracking over the choices, and never uses two mana abilities that can't both
/// be activated ([`ManaSource::conflicts_with`]).
struct Planner<'a> {
    reqs: &'a [Req],
    units: &'a [Unit],
    objects: &'a Objects,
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
    /// How many units of each source are used, and one more if it's activated anyway
    /// ([`FirstCost::anyway`]).
    in_use: Vec<usize>,
    /// The unit chosen to pay each unit of mana, and the type it's paid with.
    assign: Vec<(usize, ManaType)>,
    /// Generic mana owed for {2/C} symbols paid with two generic mana.
    extra_generic: usize,
    /// How many more {2/C} symbols may be paid so.
    twos_left: usize,
    /// Sources that aren't used ([`cheapest`]).
    left_out: Vec<bool>,
    /// How many more cards may be exiled for delve ([`FedToDelve::generic`]).
    cards_left: usize,
    /// Mana abilities put cards into the graveyard for another part of the cost
    /// ([`Req::Card`], [`FedToDelve::first`]), and every symbol to pay is a Phyrexian one: at
    /// least one is then paid with mana. With 2 life for each, the total cost would include no
    /// mana payment, and no mana ability could be activated (CR 601.2b, 601.2g,
    /// [`Planner::mana_payment`]).
    one_with_mana: bool,
    /// The most sources that sacrifice their own permanent ([`FedToDelve::most`]). With
    /// `all_given_up`, the most objects they sacrifice, exile or discard between them
    /// ([`cheapest`]).
    most_sacrificed: Option<usize>,
    all_given_up: bool,
    /// The search is given up after this many more symbols tried ([`STEPS`]).
    steps_left: usize,
    /// The life a use of each source costs ([`ManaSource::life`]).
    source_life: Vec<u32>,
    /// Life the payment takes so far: for the sources in use, and [`Planner::paid_after`].
    life_used: u32,
    /// The damage the use of each source deals to the player ([`ManaSource::damage`]), and the
    /// life it gains them ([`ManaSource::gains`]).
    source_damage: Vec<u32>,
    /// What tapping the permanent of each source costs the player later ([`ManaSource::harm`]).
    source_harm: Vec<u32>,
    source_gains: Vec<u32>,
    /// The energy each source costs ([`ManaSource::energy`]), what they all cost, and how much
    /// there is for them.
    source_energy: Vec<u32>,
    all_energy: u32,
    energy: u32,
    /// Which sources are used before which others, by what else their use costs:
    /// [`ManaSource::cost_rank`].
    rank: Vec<u8>,
    /// The least of those ranks that [`cheapest`] spares: a creature's {T}, but not to pay a
    /// {2/C} symbol with two lands.
    least_rank: u8,
    /// Life paid so far for symbols (Phyrexian mana): it must be left after the damage
    /// the sources in use deal.
    symbol_life: u32,
    /// Life the rest of the cost takes, which must be left too ([`SpendContext::life_needed`]).
    life_kept: u32,
    /// The player pays something else instead of life ([`crate::kw::replaces_paying_life`]).
    life_replaced: bool,
    /// The total cost includes a mana payment whatever pays for its symbols (CR 601.2g,
    /// [`SpendContext::mana_paid_otherwise`], [`Req::is_mana_payment`]).
    mana_payment: bool,
    life: u32,
    /// `life` with all that the sources gain the player. What those that turn out not to be
    /// used gain is left out in the end ([`Planner::enough_life`]).
    most_life: u32,
    /// Phyrexian symbols (and others an effect allows) may be paid with life.
    phyrexian_life: bool,
    /// The most life paid for symbols, if that's limited.
    most_for_symbols: Option<u32>,
    /// Which limit holds for each source ([`ManaSource::limited`]), and how many of those that each
    /// holds for may be used.
    limited: Vec<Option<usize>>,
    most_used: Vec<usize>,
    /// The player's life total, and whether the payment must leave some of it
    /// ([`Planner::lethal`]).
    life_total: u32,
    survives: bool,
    /// Colors whose symbols an effect lets the payer pay with life
    /// ([`SpendContext::pay_life_for`]).
    life_for: Vec<(Color, u32)>,
    /// Each mana paying X is of a different color ([`XSpend::distinct`]), and the colors
    /// of those paying it so far.
    x_distinct: bool,
    x_used: ColorSet,
    /// For each run of a source's units of one type ([`ManaSource::one_type`]): its units.
    runs: Vec<Vec<usize>>,
    /// For each of `runs`: the types they pay symbols only those types can pay as, in the
    /// order taken. They're all made as one type that may be spent as each of them
    /// ([`Planner::fits`]).
    one_paid: Vec<Vec<ManaType>>,
    /// For each of `runs`: the run before it of its source that's interchangeable with it as
    /// the first unit of X is paid ([`Planner::alike_runs`], [`Planner::pay_x`]).
    x_run_prev: Vec<Option<usize>>,
    /// For each entry of `assign`: it added to its run's `one_paid`.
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
    /// What's paid first ([`FirstCost`]).
    first: Option<First<'a>>,
    /// Some source's cost sacrifices or exiles other objects.
    any_sac: bool,
    /// Whether each set of units is tried for generic mana, and whether that may pay for what
    /// isn't paid otherwise ([`Planner::fill_generic`]).
    each_way: bool,
    miscounted: bool,
    /// The objects some source's cost could sacrifice or exile.
    pooled: Vec<ObjectId>,
    /// The different sets of objects costs take objects from, as places in `pooled` (counting
    /// on from its end for those a cost taps, if another could then take them for good), and
    /// which of them each object a source's cost takes is from: its own permanent alone, if it
    /// sacrifices that and another cost could take it, or taps it and the cost's other parts
    /// could.
    pools: Vec<Vec<usize>>,
    takes: Vec<Vec<usize>>,
    /// The same for the other parts of the cost being paid (`tail`): what they tap counted among
    /// what's tapped, and, if that isn't among what's taken for good, counted there instead.
    tail_takes: Vec<Vec<usize>>,
    /// For each source whose own cost takes no object: the kind of its permanent, for those that
    /// could. Two of one kind are in the same `pools`, and used alike by their own abilities.
    taken_alike: Vec<Option<usize>>,
    /// For each source: it can't be activated along with the sources in use, as there
    /// aren't enough objects for their costs between them (cached until the sources in
    /// use change).
    sac_blocked_cache: RefCell<Option<Rc<Vec<SacBlocked>>>>,
    /// The same for each set of sources that has been in use: a search comes back to many of
    /// them. (Not where the cost of a mana ability is paid first.)
    sac_blocked_seen: RefCell<HashMap<Vec<bool>, Rc<Vec<SacBlocked>>>>,
}

/// How many symbols a search for a payment tries, at most. On boards with many permanents that
/// make mana by tapping or sacrificing others, one that fails can take longer than anyone waits,
/// while of those that succeeded on 24,000 random boards none took more than a fifth of this.
const STEPS: usize = 5000;

/// The same where there's a payment already, for one that costs less or takes fewer objects
/// ([`cheapest`]), or where many are looked for (`SpecialState::short_search`); and for one that
/// feeds the graveyard with fewer permanents ([`FedToDelve::most`]).
const STEPS_FOR_LESS: usize = 500;
const STEPS_TO_FEED: usize = 2000;

/// How many parts a unit of mana is counted in where a cost takes several objects for it
/// ([`Planner::capacity_without`]): whole ones for each of up to ten objects.
const PARTS: usize = 2520;

/// Whether a source can't be activated for lack of objects for its cost.
#[derive(Clone, Copy, Debug, Default)]
struct SacBlocked {
    /// For what's being paid ([`Planner::solve_first`] or the rest).
    now: bool,
    /// Nor for what's paid after that.
    at_all: bool,
}

/// What a payment pays first ([`FirstCost`]).
struct First<'a> {
    reqs: &'a [Req],
    /// The units of mana as this payment sees them: what each may be spent as, and whether it
    /// may be spent on it at all.
    units: &'a [Unit],
    /// The sources that are the mana ability it's the cost of.
    of: Vec<bool>,
    /// What each source's activation takes if it pays this, which is none of `spared`.
    sac: Vec<SacInfo>,
    spared: &'a [ObjectId],
}

impl<'a> First<'a> {
    fn new(cost: &FirstCost<'a>, units: &'a [Unit], sources: &[ManaSource]) -> Self {
        let sac = |s: &ManaSource| {
            let mut i = s.sac_info();
            i.pool.retain(|o| !cost.spared.contains(o));
            i
        };
        First {
            reqs: cost.reqs,
            units,
            of: sources.iter().map(|s| same_ability(s, cost.of)).collect(),
            sac: sources.iter().map(sac).collect(),
            spared: cost.spared,
        }
    }
}

impl<'a> Planner<'a> {
    fn new(
        reqs: &'a [Req],
        units: &'a [Unit],
        sources: &[ManaSource],
        objects: &'a Objects,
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
        let mut runs: Vec<Vec<usize>> = Vec::new();
        for (u, unit) in units.iter().enumerate() {
            if let Some(r) = unit.run {
                if runs.len() <= r.id {
                    runs.resize(r.id + 1, Vec::new());
                }
                runs[r.id].push(u);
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
                            same_ability(&sources[t], src)
                                && sources[t].offer == src.offer
                                && sources[t].x == src.x
                                && sources[t].repeat + 1 == src.repeat
                        })
                    })
                    .flatten()
            })
            .collect();
        let sac: Vec<SacInfo> = sources.iter().map(|s| s.sac_info()).collect();
        let every = || sac.iter().chain(&tail);
        // Whether one could take for good what another has tapped. (What one of the cost's other
        // parts taps, only another of them can take then.)
        let taps = |i: &SacInfo| i.tap_count > 0;
        let tail_does = tail.iter().any(taps) && tail.iter().any(SacInfo::takes_for_good);
        let twice = sac.iter().any(taps) && every().any(SacInfo::takes_for_good) || tail_does;
        // What one of the cost's other parts taps mustn't have been tapped nor taken for good. Of
        // the two, only one can be counted at a time: each gives too much, the least counts.
        let apart = twice && tail.iter().any(taps) && !tail_does;
        // (Each activation of an ability could take the same objects.)
        let mut sets: Vec<(&[ObjectId], bool)> = Vec::new();
        for i in every() {
            for of in [(&i.pool[..], false), (&i.tap_pool[..], twice)] {
                if !sets.contains(&of) {
                    sets.push(of);
                }
            }
        }
        for i in tail.iter().filter(|_| apart) {
            let of = (&i.tap_pool[..], false);
            if !sets.contains(&of) {
                sets.push(of);
            }
        }
        let mut pooled: Vec<ObjectId> = Vec::new();
        for x in sets.iter().flat_map(|(set, _)| set.iter()) {
            if !pooled.contains(x) {
                pooled.push(*x);
            }
        }
        let any_sac = every().any(|i| i.takes() > 0);
        let mut kinds: Vec<(Vec<bool>, bool, bool)> = Vec::new();
        let taken_alike = sac
            .iter()
            .map(|i| {
                let by: Vec<bool> = sets.iter().map(|(x, _)| x.contains(&i.obj)).collect();
                let any = by.contains(&true);
                if i.takes() > 0 || i.offer && any {
                    return None;
                }
                let kind = (by, any && i.self_sac, any && i.taps_self);
                Some(kinds.iter().position(|k| *k == kind).unwrap_or_else(|| {
                    kinds.push(kind);
                    kinds.len() - 1
                }))
            })
            .collect();
        // What one of the cost's other parts could tap and nothing takes for good is tapped for its
        // own ability or left for that part.
        let left = |x: &ObjectId| {
            let gone = |i: &SacInfo| i.pool.contains(x) || i.self_sac && i.obj == *x;
            tail.iter().any(|i| taps(i) && i.tap_pool.contains(x)) && !every().any(gone)
        };
        let own: Vec<bool> = sac
            .iter()
            .zip(sources)
            .map(|(i, s)| {
                let tapped = || i.taps_self && s.life == 0 && left(&i.obj);
                !i.offer && pooled.contains(&i.obj) && (i.self_sac || tapped())
            })
            .collect();
        for (i, _) in sac.iter().zip(&own).filter(|(_, own)| **own) {
            let of = (std::slice::from_ref(&i.obj), false);
            if !sets.contains(&of) {
                sets.push(of);
            }
        }
        let taken = |i: &SacInfo, twice: bool, own: bool| -> Vec<usize> {
            let each = [
                ((&i.pool[..], false), i.count),
                ((&i.tap_pool[..], twice), i.tap_count),
                ((std::slice::from_ref(&i.obj), false), usize::from(own)),
            ];
            let of = each.into_iter().filter(|(_, n)| *n > 0);
            let set = |x| sets.iter().position(|y| *y == x);
            of.filter_map(|(x, n)| Some((set(x)?, n)))
                .flat_map(|(k, n)| std::iter::repeat_n(k, n))
                .collect()
        };
        let sources_too = sac.iter().zip(&own);
        let takes: Vec<Vec<usize>> = sources_too.map(|(i, own)| taken(i, twice, *own)).collect();
        let tail_takes = std::iter::once(twice)
            .chain(apart.then_some(false))
            .map(|twice| tail.iter().flat_map(|i| taken(i, twice, false)).collect())
            .collect();
        let place = |x: &ObjectId, tapped: bool| {
            let at = pooled.iter().position(|o| o == x)?;
            Some(at + usize::from(tapped) * pooled.len())
        };
        let pools: Vec<Vec<usize>> = sets
            .iter()
            .map(|(set, taps)| set.iter().filter_map(|x| place(x, *taps)).collect())
            .collect();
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
            objects,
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
            extra_generic: 0,
            twos_left: usize::MAX,
            left_out: vec![false; n],
            cards_left: 0,
            one_with_mana: false,
            most_sacrificed: None,
            all_given_up: false,
            steps_left: STEPS,
            source_life: sources.iter().map(|s| s.life).collect(),
            life_used: 0,
            source_damage: sources.iter().map(|s| s.damage).collect(),
            source_harm: sources.iter().map(|s| s.harm).collect(),
            source_gains: sources.iter().map(|s| s.gains).collect(),
            source_energy: sources.iter().map(|s| s.energy).collect(),
            all_energy: sources.iter().map(|s| s.energy).sum(),
            energy: u32::MAX,
            rank: sources.iter().map(|s| s.cost_rank).collect(),
            least_rank: if reqs.iter().any(|r| matches!(r, Req::TwoHybrid(_))) {
                2
            } else {
                1
            },
            symbol_life: 0,
            life_kept: 0,
            life_replaced: false,
            mana_payment: false,
            life,
            most_life: life + sources.iter().map(|s| s.gains).sum::<u32>(),
            phyrexian_life: true,
            most_for_symbols: None,
            limited: sources.iter().map(|s| s.limited).collect(),
            most_used: Vec::new(),
            life_total: life,
            survives: false,
            life_for: Vec::new(),
            x_distinct: false,
            x_used: ColorSet::NONE,
            one_paid: vec![Vec::new(); runs.len()],
            x_run_prev: vec![None; runs.len()],
            runs,
            kind_set: Vec::new(),
            prev_copy,
            sac,
            tail,
            first: None,
            any_sac,
            each_way: false,
            miscounted: false,
            pooled,
            pools,
            takes,
            tail_takes,
            taken_alike,
            sac_blocked_cache: Default::default(),
            sac_blocked_seen: Default::default(),
        }
    }

    /// Whether source `s` takes part in the matching of sacrifices: its cost sacrifices or
    /// exiles other objects, or its permanent is one some cost could take.
    fn sac_relevant(&self, s: usize) -> bool {
        self.any_sac && (self.sac[s].takes() > 0 || self.pooled.contains(&self.sac[s].obj))
    }

    /// Whether what's paid first ([`FirstCost`]) is still being paid.
    fn paying_first(&self) -> bool {
        self.first
            .as_ref()
            .is_some_and(|f| self.assign.len() < f.reqs.len())
    }

    /// Whether source `s` makes mana for what's paid first ([`FirstCost`]).
    fn pays_first(&self, s: usize) -> bool {
        let n = self.first.as_ref().map_or(0, |f| f.reqs.len());
        let of = |(u, _): &(usize, ManaType)| self.units[*u].source == Some(s);
        self.assign.iter().take(n).any(of)
    }

    /// Puts `acts`, sources and whether each pays what's paid first ([`FirstCost`]), in the
    /// order they're activated in (`pay_mana`; the matching of sacrifices assumes it):
    ///
    /// - those whose costs take no object for good, so that they count what the others take: first
    ///   those that tap others, which may then be taken for good, and of the rest those that gain
    ///   life;
    /// - those that pay the cost of a mana ability ([`FirstCost`]), then that ability;
    /// - the others: first those whose costs only tap others, as what they tap may then be
    ///   sacrificed (Springleaf Drum taps Blood Pet, before its own ability or Ashnod's Altar
    ///   sacrifices it); then those that sacrifice or exile their own permanent, or deal damage
    ///   (after those whose costs take life: CR 119.4); then those whose costs take others.
    ///
    /// Of those whose costs take others, one whose permanent another's cost could take comes
    /// before that one: Molt Tender is tapped for mana, and then Ashnod's Altar sacrifices it. (If
    /// two could take each other's, one that needs the other's comes after it, and otherwise only
    /// one order is tried.) Otherwise those that tap their permanent come first, as others may
    /// take what adds to the mana it's tapped for (Nyxbloom Ancient), and they're in the sources'
    /// order.
    ///
    /// An ability that sacrifices or exiles its own permanent comes after that permanent's
    /// others: Ancient Tomb is tapped for {C}{C}, and then sacrificed for {B} (Rain of Filth).
    /// If it pays the cost of a mana ability, they come before all that pay it. So does one that
    /// takes nothing another needs, if one that pays such a cost could take its permanent: Cryptex
    /// exiles cards for its mana, and then Krark-Clan Ironworks sacrifices it for Izzet Signet's
    /// {1}.
    ///
    /// (Where the mana of some depends on the object they take, another order may be needed:
    /// [`in_a_working_order`].)
    fn in_order(&self, acts: &mut [(usize, bool)]) {
        let first = acts.iter().filter(|(_, first)| *first);
        let first: Vec<&SacInfo> = first.map(|(s, _)| &self.sac[*s]).collect();
        let needed = |o: &ObjectId| acts.iter().any(|(s, _)| self.sac[*s].obj == *o);
        let before = |s: usize| {
            let i = &self.sac[s];
            let could_go = |f: &&SacInfo| !i.self_sac && f.pool.contains(&i.obj);
            first.iter().any(|f| f.self_sac && f.obj == i.obj)
                || first.iter().any(could_go) && !i.pool.iter().any(needed)
        };
        let before: Vec<usize> = match first.is_empty() {
            true => Vec::new(),
            false => acts.iter().map(|a| a.0).filter(|s| before(*s)).collect(),
        };
        let place = |&(s, first): &(usize, bool)| {
            let mut place = self.place(s, first);
            if place.0 == 3 && before.contains(&s) {
                place.0 = 0;
            }
            place
        };
        acts.sort_by_key(place);
        let part = |a: &(usize, bool)| place(a).0;
        for at in 0..acts.len() {
            let left = acts[at..].iter().take_while(|a| part(a) == part(&acts[at]));
            let left: Vec<&SacInfo> = left.map(|(s, _)| &self.sac[*s]).collect();
            if left.len() < 2 || left[0].count == 0 {
                continue;
            }
            let could_take = |i: &SacInfo, all: bool| {
                let of = |o: &ObjectId| *o != i.obj && left.iter().any(|j| j.obj == *o);
                i.count > 0 && i.pool.iter().any(of) && !(all && i.pool.len() > i.count)
            };
            let free = |all: bool| left.iter().position(|i| !could_take(i, all));
            if let Some(next) = free(false).or_else(|| free(true)) {
                acts[at..=at + next].rotate_right(1);
            }
        }
        for at in (0..acts.len()).rev() {
            let i = &self.sac[acts[at].0];
            let own = |a: &(usize, bool)| self.sac[a.0].obj == i.obj && part(a) == part(&acts[at]);
            if let Some(last) = acts.iter().rposition(own).filter(|_| i.self_sac) {
                acts[at..=last].rotate_left(1);
            }
        }
    }

    /// What source `s` goes by in [`Planner::in_order`].
    fn place(&self, s: usize, pays_first: bool) -> (u8, bool, bool, bool, bool, bool, usize) {
        let takes = self.sac[s].takes() > 0;
        let taps = self.sac[s].tap_count > 0 && self.sac[s].count == 0;
        let damage = self.source_damage[s] > 0;
        let part = if pays_first {
            1
        } else if self.first.as_ref().is_some_and(|f| f.of[s]) {
            2
        } else if (taps || !takes) && !self.sac[s].self_sac && !damage {
            0
        } else {
            3
        };
        let gains = part == 0 && self.source_gains[s] > 0;
        (
            part,
            !taps,
            takes,
            damage,
            !gains,
            !self.sac[s].taps_self,
            s,
        )
    }

    /// For each source not in use: activating it too would leave the sources in use
    /// without enough objects to sacrifice or exile between them ([`match_sacrifices`]):
    /// two creatures pay for two activations of Ashnod's Altar and Phyrexian Altar
    /// together, and a Blood Pet that sacrifices itself for mana can't also be sacrificed
    /// to Ashnod's Altar.
    fn sac_blocked_all(&self) -> Ref<'_, Vec<SacBlocked>> {
        if self.sac_blocked_cache.borrow().is_none() {
            let in_use = || self.in_use.iter().map(|n| *n > 0).collect();
            let key: Option<Vec<bool>> = (self.any_sac && self.first.is_none()).then(in_use);
            let seen = |k: &Vec<bool>| self.sac_blocked_seen.borrow().get(k).cloned();
            let blocked = key.as_ref().and_then(seen).unwrap_or_else(|| {
                let blocked = Rc::new(self.find_sac_blocked());
                if let Some(k) = key {
                    let mut seen = self.sac_blocked_seen.borrow_mut();
                    seen.insert(k, blocked.clone());
                }
                blocked
            });
            *self.sac_blocked_cache.borrow_mut() = Some(blocked);
        }
        Ref::map(self.sac_blocked_cache.borrow(), |c| {
            &**c.as_ref().expect("filled above")
        })
    }

    /// [`Planner::sac_blocked_all`] for the sources in use now.
    fn find_sac_blocked(&self) -> Vec<SacBlocked> {
        let n = self.sac.len();
        let mut in_use: Vec<(usize, bool)> = (0..n)
            .filter(|&t| self.in_use[t] > 0)
            .map(|t| (t, self.pays_first(t)))
            .collect();
        // The mana ability whose cost is paid first will be activated too.
        let paid_first = |t: usize| self.first.as_ref().is_some_and(|f| f.of[t]);
        if !in_use.iter().any(|(t, _)| paid_first(*t)) {
            in_use.extend((0..n).find(|&t| paid_first(t)).map(|t| (t, false)));
        }
        let blocked = |s: usize, first: bool| {
            if self.sac[s].takes() == 0
                && self.tail.is_empty()
                && in_use.iter().all(|&(t, _)| self.sac[t].takes() == 0)
            {
                return false;
            }
            let mut acts = in_use.clone();
            // (Once, whichever way its mana turns out.)
            acts.retain(|(t, _)| !(paid_first(s) && paid_first(*t)));
            acts.push((s, first));
            self.in_order(&mut acts);
            let mut infos: Vec<SacInfo> = acts
                .iter()
                .map(|&(t, first)| match &self.first {
                    Some(f) if first => f.sac[t].clone(),
                    _ => self.sac[t].clone(),
                })
                .collect();
            infos.extend(self.tail.iter().cloned());
            !sacrifices_fit(&infos, None)
        };
        let first = self.paying_first();
        let mut v: Vec<SacBlocked> = Vec::with_capacity(n);
        for s in 0..n {
            if self.in_use[s] > 0 || !self.sac_relevant(s) {
                v.push(SacBlocked::default());
                continue;
            }
            // (Another activation of the same ability takes the same, at the same time.)
            let same = |t: &usize| {
                *t < s && self.in_use[*t..s].iter().all(|n| *n == 0) && self.sac[*t] == self.sac[s]
            };
            if let Some(t) = self.prev_copy[s].filter(same) {
                v.push(v[t]);
                continue;
            }
            let now = blocked(s, first);
            let at_all = now && (!first || blocked(s, false));
            v.push(SacBlocked { now, at_all });
        }
        v
    }

    /// The damage the sources in use deal to the player.
    fn damage_in_use(&self) -> u32 {
        self.of_those_in_use(&self.source_damage)
    }

    /// The sum of `each` source's number for those in use.
    fn of_those_in_use(&self, each: &[u32]) -> u32 {
        let in_use = each.iter().zip(&self.in_use).filter(|(_, n)| **n > 0);
        in_use.map(|(x, _)| *x).sum()
    }

    /// The life the use of source `s` costs, and the damage it deals to the player, now or once
    /// what it triggers resolves (City of Brass).
    fn life_or_damage(&self, s: usize) -> u32 {
        self.source_life[s] + self.source_damage[s] + self.source_harm[s]
    }

    /// What the use of source `s` costs the player beyond a tapped land: the life and the damage,
    /// and what its rank says ([`ManaSource::cost_rank`]) from `least_rank` on.
    fn dear(&self, s: usize) -> Price {
        let rank = self.rank[s];
        let counts = rank >= self.least_rank;
        Price::with(self.life_or_damage(s), if counts { rank } else { 0 })
    }

    /// What the payment costs the player beyond tapped lands ([`Planner::dear`]).
    fn price(&self) -> Price {
        let used = (0..self.rank.len()).filter(|s| self.in_use[*s] > 0);
        let mut price = Price::of_life(self.symbol_life);
        used.for_each(|s| price.add(self.dear(s)));
        price.lethal = self.lethal();
        price
    }

    /// Whether the payment brings the player to 0 life or less, with the life the rest of the
    /// cost takes: what's paid and lost, now or as what it triggers resolves, less what's gained.
    fn lethal(&self) -> bool {
        self.lethal_with(0)
    }

    /// Whether it would with so much `more` life lost.
    fn lethal_with(&self, more: u32) -> bool {
        let harm = self.of_those_in_use(&self.source_harm);
        let own = self.life_used + self.damage_in_use() + harm + more - self.life_kept;
        let gained = self.of_those_in_use(&self.source_gains);
        own > 0 && own + self.life_kept >= self.life_total + gained
    }

    /// The life that must be there once the mana abilities are activated (CR 601.2g–h, 119.4):
    /// that paid for symbols and that the rest of the cost takes, or the more of the two if
    /// neither is lost.
    fn paid_after(&self) -> u32 {
        if self.life_replaced {
            self.symbol_life.max(self.life_kept)
        } else {
            self.symbol_life + self.life_kept
        }
    }

    /// Whether there's enough life for the sources in use, and after the damage they deal for
    /// [`Planner::paid_after`], with the life they gain.
    fn life_left_for_symbols(&self) -> bool {
        let paid_after = self.paid_after() > 0;
        let damage = if paid_after { self.damage_in_use() } else { 0 };
        let gained = self.of_those_in_use(&self.source_gains);
        self.life_used + damage <= self.life + gained
    }

    /// Whether the payment found leaves enough life ([`Planner::life_left_for_symbols`]), if need
    /// be with sources put to use only for the life they gain: the player may activate mana
    /// abilities whose mana they don't need, if the total cost includes a mana payment (CR 601.2g).
    fn enough_life(&mut self) -> bool {
        if self.life_left_for_symbols() {
            return true;
        }
        let first = self.first.as_ref().map_or(0, |f| f.reqs.len());
        let mut paid = self.assign.iter().skip(first);
        if !self.mana_payment && !paid.any(|(u, _)| self.units[*u].card.is_none()) {
            return false;
        }
        let (life_used, in_use) = (self.life_used, self.in_use.clone());
        for s in 0..self.in_use.len() {
            // (Not what it costs them once the cost is paid, [`ManaSource::harm`].)
            let costs = self.source_life[s] + self.source_damage[s];
            let gains = self.source_gains[s] > costs && self.in_use[s] == 0;
            let of_first = self.first.as_ref().is_some_and(|f| f.of[s]);
            if !gains || of_first || self.left_out[s] || self.blocked(s) || !self.affordable(s) {
                continue;
            }
            self.in_use[s] = 1;
            self.life_used += self.source_life[s];
            *self.sac_blocked_cache.get_mut() = None;
            if self.life_left_for_symbols() {
                return true;
            }
        }
        (self.life_used, self.in_use) = (life_used, in_use);
        *self.sac_blocked_cache.get_mut() = None;
        false
    }

    /// Whether the life and energy left pay for using source `s` (if it isn't in use already).
    fn affordable(&self, s: usize) -> bool {
        let energy = self.source_energy[s];
        self.in_use[s] > 0
            || self.life_used + self.source_life[s] <= self.most_life
                && (energy == 0 || energy <= self.energy_left())
                && !(self.survives && self.life_or_damage(s) > 0 && {
                    self.lethal_with(self.life_or_damage(s))
                })
    }

    /// The energy the sources in use leave.
    fn energy_left(&self) -> u32 {
        self.energy
            .saturating_sub(self.of_those_in_use(&self.source_energy))
    }

    /// Whether a source can't be activated because a conflicting one is in use.
    fn blocked(&self, s: usize) -> bool {
        self.conflict[s]
            .iter()
            .zip(&self.in_use)
            .any(|(c, n)| *c && *n > 0)
            || self.prev_copy[s].is_some_and(|p| self.in_use[p] == 0)
            || self.in_use[s] == 0 && self.limited[s].is_some_and(|l| self.left_of(l) == 0)
            || self.sac_blocked_all()[s].now
            || self.most_sacrificed.is_some() && self.in_use[s] == 0 && {
                let n = self.gives_up(s);
                n > 0 && self.sacrifices_left().is_some_and(|left| n > left)
            }
    }

    /// How many more of the sources that limit `l` holds for may be used ([`payments::Limits`]).
    fn left_of(&self, l: usize) -> usize {
        let used = self.limited.iter().zip(&self.in_use);
        let used = used.filter(|(of, n)| **of == Some(l) && **n > 0).count();
        let most = self.most_used.get(l).copied().unwrap_or(usize::MAX);
        most.saturating_sub(used)
    }

    /// What the use of source `s` counts for against `most_sacrificed`: its own permanent, if
    /// it sacrifices that, and with `all_given_up` the others its cost sacrifices, exiles or
    /// discards.
    fn gives_up(&self, s: usize) -> usize {
        let sac = &self.sac[s];
        let others = if self.all_given_up { sac.count } else { 0 };
        others + usize::from(sac.self_sac)
    }

    /// Whether using source `s` would sacrifice something ([`Planner::gives_up`]), and it isn't
    /// in use yet.
    fn sacrifices_anew(&self, s: usize) -> bool {
        self.in_use[s] == 0 && self.gives_up(s) > 0
    }

    /// How much more the sources may sacrifice, if that's limited.
    fn sacrifices_left(&self) -> Option<usize> {
        Some(self.most_sacrificed?.saturating_sub(self.given_up_for()))
    }

    /// What the sources in use sacrifice ([`Planner::gives_up`]).
    fn given_up_for(&self) -> usize {
        let in_use = (0..self.sac.len()).filter(|&s| self.in_use[s] > 0);
        in_use.map(|s| self.gives_up(s)).sum()
    }

    /// Whether a unit is still free to pay with, ignoring conflicts.
    fn open(&self, u: usize) -> bool {
        let unit = &self.units[u];
        !self.used[u]
            && unit.restriction_ok
            && (unit.card.is_some() || !unit.types.is_empty())
            && !unit.source.is_some_and(|s| self.left_out[s])
    }

    fn usable(&self, u: usize) -> bool {
        self.open(u) && self.can_be_made(u)
    }

    /// Whether unit `u` is of the pool, or its source can be activated along with those in use.
    fn can_be_made(&self, u: usize) -> bool {
        self.units[u]
            .source
            .is_none_or(|s| !self.left_out[s] && !self.blocked(s) && self.affordable(s))
    }

    /// Usable units, in order of preference ([`Planner::by_preference`]).
    fn candidates(&self) -> Vec<usize> {
        self.by_preference((0..self.units.len()).filter(|&u| self.usable(u)).collect())
    }

    /// `units` in order of preference: mana already in the pool, then more units of
    /// abilities already being activated, then units of other abilities (by
    /// [`ManaSource::cost_rank`]: lands before creatures, tapping before sacrificing; among
    /// equals the less flexible first, then in the order of [`mana_sources`]), then those
    /// that deal damage, those that cost life, and last those that give up something else than
    /// what's made for that ([`price::GIVES_UP`]). (A card to exile for delve comes after the
    /// mana its ability makes.)
    fn by_preference(&self, mut units: Vec<usize>) -> Vec<usize> {
        units.sort_by_key(|&u| {
            let unit = &self.units[u];
            let source_in_use = unit.source.is_some_and(|s| self.in_use[s] > 0);
            let costs_life = unit.source.is_some_and(|s| self.source_life[s] > 0);
            let harms = |s: usize| self.source_damage[s] + self.source_harm[s] > 0;
            let deals_damage = unit.source.is_some_and(harms);
            let rank = unit.source.filter(|s| self.in_use[*s] == 0);
            let rank = rank.map_or(0, |s| self.rank[s]);
            (
                unit.pool_index.is_none(),
                rank == price::GIVES_UP,
                costs_life,
                deals_damage && !source_in_use,
                !source_in_use,
                unit.card.is_some(),
                rank,
                unit.types.len(),
            )
        });
        units
    }

    /// Whether unit `u` may pay a symbol only type `t` pays: a unit of a run of one type
    /// ([`ManaSource::one_type`]) only if one type it could be made as may be spent as `t`
    /// and as each type the run's others already pay as (without mana spent as though
    /// it were another type, CR 609.4b: only as the type they pay as).
    fn fits(&self, u: usize, t: ManaType) -> bool {
        let unit = &self.units[u];
        let Some(run) = unit.run else {
            return true;
        };
        let paid = &self.one_paid[run.id];
        unit.made
            .iter()
            .any(|(_, spent)| spent.contains(&t) && paid.iter().all(|p| spent.contains(p)))
    }

    /// Whether runs `a` and `b` of one source are interchangeable as the payment stands: as
    /// many units that could be of the same types, none of them used yet.
    fn alike_runs(&self, a: usize, b: usize) -> bool {
        let (ra, rb) = (&self.runs[a], &self.runs[b]);
        let (ua, ub) = (&self.units[ra[0]], &self.units[rb[0]]);
        ua.source == ub.source
            && ra.len() == rb.len()
            && ua.types == ub.types
            && ua.made == ub.made
            && !ra.iter().chain(rb).any(|&u| self.used[u])
    }

    /// Whether two free units of one source are interchangeable as the payment stands:
    /// swapping them (or the runs of one type they're in) changes nothing the planner looks
    /// at.
    fn alike(&self, u: usize, v: usize) -> bool {
        let (a, b) = (&self.units[u], &self.units[v]);
        a.source.is_some()
            && a.source == b.source
            && (same_unit(a, b)
                || matches!((a.run, b.run), (Some(x), Some(y)) if self.alike_runs(x.id, y.id)))
    }

    /// Whether usable unit `v` needn't be tried for symbol `i` once `u` was tried in vain, `u`
    /// being as good a choice: exchanging what the two pay in a payment with `v` there makes one
    /// with `u` there. (Without this, a cost with many symbols of a color that can't be paid is
    /// tried with every division of them among the runs of one type.) `t`: the only type of
    /// mana that pays the symbol with one mana, if there's one.
    ///
    /// - They're interchangeable units of one source ([`Planner::alike`]), or of two
    ///   interchangeable sources ([`Planner::twins`]) or objects ([`Planner::like`]).
    /// - Or `u` is mana of the pool or of a source in use, so spending it takes no other
    ///   activation, and no other activation depends on `v`'s ([`Planner::chained`]); and either
    ///   the two are alike, with the runs they're in in the same state, or `u` can be spent
    ///   only as `t` ([`Planner::spent_only_as`]), so that `v` can pay whatever it pays (generic
    ///   mana and {S} only if `v` may).
    fn no_better(&self, i: usize, t: Option<ManaType>, u: usize, v: usize) -> bool {
        if self.alike(u, v) {
            return true;
        }
        let (a, b) = (&self.units[u], &self.units[v]);
        let in_use = |s: usize| self.in_use[s] > 0;
        if !a.source.is_none_or(in_use) {
            return matches!((a.source, b.source), (Some(x), Some(y))
                if same_unit(a, b) && (self.twins(x, y) || self.like(x, y, &|_, _| true)));
        }
        if b.source.is_some_and(|s| !in_use(s) && self.chained(s)) {
            return false;
        }
        let paid = |r: Run| {
            let mut paid = self.one_paid[r.id].clone();
            paid.sort();
            let free = self.runs[r.id].iter().filter(|&&x| !self.used[x]).count();
            (free, paid)
        };
        let alike = a.types == b.types
            && a.made == b.made
            && a.snow == b.snow
            && a.generic_ok == b.generic_ok
            && a.run.map(&paid) == b.run.map(&paid);
        alike
            || t.is_some_and(|t| self.spent_only_as(u, t))
                && (b.generic_ok || !a.generic_ok)
                && (b.snow || !a.snow || !self.reqs[i..].iter().any(|r| matches!(r, Req::Snow)))
    }

    /// Whether free unit `u` can be spent only as `t`, given what the rest of its run already
    /// pays.
    fn spent_only_as(&self, u: usize, t: ManaType) -> bool {
        let unit = &self.units[u];
        let paid: &[ManaType] = unit.run.map_or(&[], |r| &self.one_paid[r.id]);
        unit.made
            .iter()
            .filter(|(_, spent)| paid.iter().all(|p| spent.contains(p)))
            .all(|(_, spent)| spent.iter().all(|x| *x == t))
    }

    /// The one type run `run` of units of one type is made as, once they pay a symbol
    /// only some types can: one that may be spent as each type they pay as, the type most
    /// of them pay as where it can be (mana is spent as though it were another type only
    /// where it has to be, [`Unit::made_as`]: Gilded Lotus makes {R}{R}{R} for Lightning
    /// Bolt under Sunglasses of Urza, as without it), otherwise the first.
    fn one_made(&self, run: usize) -> Option<ManaType> {
        let paid = &self.one_paid[run];
        if paid.is_empty() {
            return None;
        }
        let u = self.runs[run].first()?;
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
    /// generic or snow mana), which fixes the type of the run of one type it's in.
    fn take(&mut self, u: usize, t: ManaType, specific: bool) {
        if self.paying_first() {
            *self.sac_blocked_cache.get_mut() = None;
        }
        self.used[u] = true;
        self.cards_left -= self.delved(u, specific) as usize;
        if let Some(s) = self.units[u].source {
            self.put_in_use(s);
        }
        let sets = self.units[u].run.filter(|_| specific);
        if let Some(r) = sets {
            self.one_paid[r.id].push(t);
        }
        self.kind_set.push(sets.is_some());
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
            // (Those that pay the `Req::Card`s come first, after what's paid first.)
            let first = self.first.as_ref().map_or(0, |f| f.reqs.len());
            let at = self.assign.len().checked_sub(first);
            let specific = matches!(at.and_then(|i| self.reqs.get(i)), Some(Req::Card(_)));
            self.cards_left += self.delved(u, specific) as usize;
            if let Some(s) = self.units[u].source {
                self.out_of_use(s);
            }
            if let (Some(true), Some(r)) = (self.kind_set.pop(), self.units[u].run) {
                self.one_paid[r.id].pop();
            }
            if self.paying_first() {
                *self.sac_blocked_cache.get_mut() = None;
            }
        }
    }

    /// Source `s` is activated for one more of its units, or for none ([`FirstCost::anyway`]).
    fn put_in_use(&mut self, s: usize) {
        if self.in_use[s] == 0 {
            self.life_used += self.source_life[s];
            *self.sac_blocked_cache.get_mut() = None;
        }
        self.in_use[s] += 1;
    }

    fn out_of_use(&mut self, s: usize) {
        self.in_use[s] -= 1;
        if self.in_use[s] == 0 {
            self.life_used -= self.source_life[s];
            *self.sac_blocked_cache.get_mut() = None;
        }
    }

    /// The most units matching `f` that could still be used together: an upper bound for
    /// pruning, and exact for generic mana but for what [`Planner::fill_generic`] describes.
    fn capacity(&self, f: &dyn Fn(&Unit) -> bool) -> usize {
        self.capacity_of(&|u| f(&self.units[u]))
    }

    /// [`Planner::capacity`] of the units (by index) `f` accepts.
    fn capacity_of(&self, f: &dyn Fn(usize) -> bool) -> usize {
        let capacity = self.capacity_with_sacrifices(f);
        match self.capacity_within_limits(f) {
            Some(within) => within.min(capacity),
            None => capacity,
        }
    }

    /// [`Planner::capacity_of`] where only some of the sources that cost the same may be used
    /// ([`Planner::left_of`]), if that leaves any out: of each such kind, those that add the most.
    fn capacity_within_limits(&self, f: &dyn Fn(usize) -> bool) -> Option<usize> {
        let anew = |l: usize| {
            let of = (0..self.in_use.len()).filter(move |&s| self.limited[s] == Some(l));
            of.filter(|&s| self.in_use[s] == 0).collect::<Vec<usize>>()
        };
        let mut few: Vec<(usize, Vec<usize>)> = Vec::new();
        for l in 0..self.most_used.len() {
            let (left, of) = (self.left_of(l), anew(l));
            if of.len() > left {
                few.push((left, of));
            }
        }
        if few.is_empty() {
            return None;
        }
        let without = |s: usize| few.iter().any(|(_, of)| of.contains(&s));
        let base = self.capacity_without(f, &without);
        let adds = |s: usize| {
            let units = self.source_units[s].iter();
            let n = units.filter(|&&u| self.open(u) && f(u)).count();
            if n == 0 || self.sac_blocked_all()[s].at_all {
                return 0;
            }
            // (One that takes nothing the others could need adds just what it makes.)
            let alone = !self.conflict[s].contains(&true)
                && self.takes[s].is_empty()
                && self.source_life[s] + self.source_energy[s] == 0;
            if alone {
                return n * PARTS;
            }
            let with = self.capacity_without(f, &|t| t != s && without(t));
            with.saturating_sub(base)
        };
        let of_each = few.iter().map(|(left, of)| {
            let mut more: Vec<usize> = match left {
                0 => Vec::new(),
                _ => of.iter().map(|s| adds(*s)).collect(),
            };
            more.sort_unstable_by_key(|n| std::cmp::Reverse(*n));
            more.iter().take(*left).sum::<usize>()
        });
        Some((base + of_each.sum::<usize>()) / PARTS)
    }

    /// [`Planner::capacity_of`] but for [`Planner::capacity_within_limits`].
    fn capacity_with_sacrifices(&self, f: &dyn Fn(usize) -> bool) -> usize {
        let Some(left) = self.sacrifices_left() else {
            return self.capacity_without(f, &|_| false) / PARTS;
        };
        // At most `left` more objects are given up for mana: those that add the most.
        let anew = |s: usize| self.sacrifices_anew(s);
        let base = self.capacity_without(f, &anew);
        let mut objs: Vec<ObjectId> = (0..self.sac.len())
            .filter(|&s| anew(s))
            .map(|s| self.sac[s].obj)
            .collect();
        objs.sort();
        objs.dedup();
        // (What each adds, and how many objects it gives up for that.)
        let mut more: Vec<(usize, usize)> = Vec::new();
        for o in objs {
            let of_o = |s: &usize| anew(*s) && self.sac[*s].obj == o;
            let once = |s: usize| self.sac[s].taps_self || self.sac[s].self_sac;
            if (0..self.sac.len()).filter(of_o).all(once) {
                let least = (0..self.sac.len()).filter(of_o).map(|s| self.gives_up(s));
                let with = self.capacity_without(f, &|s| anew(s) && self.sac[s].obj != o);
                more.push((with.saturating_sub(base), least.min().unwrap_or(1)));
            } else {
                // (Activated any number of times: Ashnod's Altar.)
                more.extend((0..self.sac.len()).filter(of_o).map(|s| {
                    let units = self.source_units[s].iter();
                    let adds = units.filter(|&&u| self.open(u) && f(u)).count();
                    (adds * PARTS, self.gives_up(s))
                }));
            }
        }
        more.sort_by_key(|&(n, takes)| std::cmp::Reverse(n * 60 / takes));
        let (mut left, mut capacity) = (left, base);
        for (n, takes) in more {
            if left == 0 {
                break;
            }
            left = left.saturating_sub(takes);
            capacity += n;
        }
        capacity / PARTS
    }

    /// [`Planner::capacity_of`] without the sources `skip` leaves out, in [`PARTS`] of a unit.
    fn capacity_without(&self, f: &dyn Fn(usize) -> bool, skip: &dyn Fn(usize) -> bool) -> usize {
        let blocked = self.sac_blocked_all();
        let free = |s: usize| {
            if blocked[s].at_all || skip(s) {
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
        // Sources not in use whose costs take objects (or their own permanent, which another
        // cost could take): the most units they make with a different object for each of what
        // they, those in use and the other parts of the cost take. (`items`: units and the
        // source. Which can be given objects together is a matroid, so taking the best first is
        // exact; one that takes several counts as that many, each with its part of the units, and
        // what parts of a unit there are at the end make none.)
        let (consumers, lone): (Vec<usize>, Vec<usize>) = self
            .lone_sources
            .iter()
            .partition(|&&s| self.in_use[s] == 0 && !self.takes[s].is_empty());
        let mut items: Vec<(usize, usize)> = consumers.iter().map(|&s| (free(s), s)).collect();
        // Without enough energy for all: the most units of each permanent that could spend some,
        // by how much it may spend.
        let energy_left = (self.all_energy > self.energy).then(|| self.energy_left());
        let wants_energy =
            |s: usize| energy_left.is_some() && self.source_energy[s] > 0 && self.in_use[s] == 0;
        let up_to = energy_left.unwrap_or(0).min(self.all_energy);
        let mut by_energy: Vec<Vec<usize>> = Vec::new();
        let mut grouped = 0;
        for (gr, &clique) in self.groups.iter().zip(&self.group_clique) {
            // Of a permanent's abilities that take objects and those that don't, only one is
            // used: the best that doesn't, and what one that does would add for the objects
            // (Lake of the Dead: {B}, or {B}{B}{B}{B} and a Swamp).
            let taking = |s: &&usize| !self.takes[**s].is_empty();
            let mut takers = gr.iter().filter(taking);
            let first = takers.next().filter(|&&s| {
                clique
                    && gr.iter().all(|&s| self.in_use[s] == 0)
                    && takers.all(|&x| self.takes[x] == self.takes[s])
            });
            let Some(&first) = first else {
                let best = |energy: u32| self.best_in_group(gr, clique, &free, energy);
                if gr.iter().any(|s| wants_energy(*s)) {
                    by_energy.push((0..=up_to).map(best).collect());
                } else {
                    grouped += best(u32::MAX);
                }
                continue;
            };
            let most = |s: &usize| free(*s);
            let without = gr
                .iter()
                .filter(|s| !taking(s))
                .map(most)
                .max()
                .unwrap_or(0);
            let with = gr.iter().filter(taking).map(most).max().unwrap_or(0);
            grouped += without;
            items.push((with.saturating_sub(without), first));
        }
        items.retain(|(n, _)| *n > 0);
        // Most units per object first.
        let takes = |s: usize| self.takes[s].len();
        items.sort_by(|&(n, s), &(m, t)| (m * takes(s)).cmp(&(n * takes(t))));
        let places = 2 * self.pooled.len();
        let with_objects = |tail: &Vec<usize>| {
            let in_use = (0..self.takes.len()).filter(|&s| self.in_use[s] > 0);
            let mut given: Vec<usize> = in_use.flat_map(|s| &self.takes[s]).copied().collect();
            given.extend(tail);
            let mut holder: Vec<Option<usize>> = vec![None; places];
            for k in 0..given.len() {
                self.give(k, &given, &mut holder, &mut vec![false; places]);
            }
            let mut by_objects = 0;
            let mut none_left = vec![false; self.pools.len()];
            for &(n, s) in &items {
                let mut got = 0;
                for &k in &self.takes[s] {
                    if !none_left[k] {
                        given.push(k);
                        let seen = &mut vec![false; places];
                        if self.give(given.len() - 1, &given, &mut holder, seen) {
                            got += 1;
                        } else {
                            none_left[k] = true;
                        }
                    }
                }
                by_objects += (n * got * PARTS).div_ceil(takes(s));
            }
            by_objects
        };
        let by_objects = match &items[..] {
            [] => 0,
            _ => self.tail_takes.iter().map(with_objects).min().unwrap_or(0),
        };
        let (lone_with_energy, lone): (Vec<usize>, Vec<usize>) =
            lone.iter().partition(|s| wants_energy(**s));
        for s in lone_with_energy {
            let most = |energy: u32| free(s) * usize::from(self.source_energy[s] <= energy);
            by_energy.push((0..=up_to).map(most).collect());
        }
        // Sources whose use costs life: those in use, then of the others what the life left
        // could pay for, most units per life first (and a part of the units for a part).
        let (costly, free_sources): (Vec<usize>, Vec<usize>) = lone
            .iter()
            .partition(|&&s| self.source_life[s] > 0 && self.in_use[s] == 0);
        let mut costly: Vec<(usize, usize)> = costly
            .into_iter()
            .map(|s| (self.source_life[s] as usize, free(s)))
            .filter(|(_, n)| *n > 0)
            .collect();
        costly.sort_by(|&(life, n), &(other, m)| (m * life).cmp(&(n * other)));
        let mut life_left = self.most_life.saturating_sub(self.life_used) as usize;
        let mut by_life = 0;
        for (life, n) in costly {
            let paid = life.min(life_left);
            life_left -= paid;
            by_life += (n * paid * PARTS).div_ceil(life);
        }
        let lone: usize = free_sources.iter().map(|&s| free(s)).sum();
        (pool + lone + grouped + most_together(&by_energy)) * PARTS + by_objects + by_life
    }

    /// Gives what's `given[k]` (the set of `pools` it's from) an object of its own, moving those
    /// given already (`holder`) as needed; `seen`: objects tried.
    fn give(
        &self,
        k: usize,
        given: &[usize],
        holder: &mut [Option<usize>],
        seen: &mut [bool],
    ) -> bool {
        self.pools[given[k]].iter().any(|&o| {
            if std::mem::replace(&mut seen[o], true) {
                return false;
            }
            let free = match holder[o] {
                None => true,
                Some(other) => self.give(other, given, holder, seen),
            };
            if free {
                holder[o] = Some(k);
            }
            free
        })
    }

    /// The most free units one permanent's conflicting abilities can still produce: the
    /// abilities in use, plus the best set of others that conflict with none of them nor
    /// with each other. When every two of them conflict (`clique`: they all tap the
    /// permanent, as Manascape Refractor's copies of twenty lands' abilities do), that's the
    /// one in use, or else the best one. The others spend no more than `energy`.
    fn best_in_group(
        &self,
        gr: &[usize],
        clique: bool,
        free: &dyn Fn(usize) -> usize,
        energy: u32,
    ) -> usize {
        let fixed: Vec<usize> = gr.iter().copied().filter(|&s| self.in_use[s] > 0).collect();
        let open: Vec<usize> = gr
            .iter()
            .copied()
            .filter(|&s| self.in_use[s] == 0 && self.source_energy[s] <= energy)
            .filter(|&s| !fixed.iter().any(|&x| self.conflict[s][x]))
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
            if compatible && pick.iter().map(|&s| self.source_energy[s]).sum::<u32>() <= energy {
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
    /// (`units_left`: [`Planner::capacity`] of all.)
    fn enough_units(&self, i: usize, units_left: usize) -> bool {
        let rest = &self.reqs[i..];
        let needed = self.needed(i);
        // (Each card counts for one [`Req::Card`], or for a generic mana as far as delve goes.)
        let cards = rest.iter().filter(|r| matches!(r, Req::Card(_))).count() + self.cards_left;
        if units_left < needed
            || (self.units.iter().any(|u| u.card.is_some())
                && self.capacity(&|u| u.card.is_none()) + cards < needed)
        {
            return false;
        }
        let masks: Vec<u8> = rest
            .iter()
            .filter_map(|r| match r {
                // Paid with one mana of its color, if no more of them may take two.
                Req::TwoHybrid(c) if self.twos_left == 0 => {
                    Req::Colored(*c).type_mask(&self.life_for)
                }
                r => r.type_mask(&self.life_for),
            })
            .collect();
        let all = masks.iter().fold(0, |a, m| a | m);
        // Each nonempty subset of the types these symbols can be paid with, after those of its own:
        // it has the units that each of those has, and is counted only if they aren't enough.
        let mut units = [0; 1 << ManaType::ALL.len()];
        let mut set = 0u8;
        loop {
            set = set.wrapping_sub(all) & all;
            if set == 0 {
                break;
            }
            let n = masks.iter().filter(|&&m| m & !set == 0).count();
            let of_set = (0..ManaType::ALL.len()).filter(|t| set & (1 << t) != 0);
            let without = of_set.map(|t| units[usize::from(set & !(1 << t))]);
            let mut there = without.max().unwrap_or(0);
            if there < n {
                there = self.capacity(&|u| u.types.iter().any(|t| type_bit(*t) & set != 0));
            }
            if there < n {
                return false;
            }
            units[usize::from(set)] = there;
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

    /// Whether the search is given up as another symbol is tried (`steps_left`).
    fn given_up(&mut self) -> bool {
        let left = self.steps_left.checked_sub(1);
        self.steps_left = left.unwrap_or(0);
        left.is_none()
    }

    /// Pays the symbols of what's paid first ([`FirstCost`]) from `k` on, then the rest of the
    /// cost. `tried`: units for which every payment of symbol `k` or one like it was tried.
    fn solve_first(&mut self, k: usize, tried: &[usize]) -> bool {
        let Some((reqs, units)) = self.first.as_ref().map(|f| (f.reqs, f.units)) else {
            return self.solve(0, &[]);
        };
        let Some(&req) = reqs.get(k) else {
            return self.solve(0, &[]);
        };
        if self.given_up() {
            return false;
        }
        // Enough mana for both, and for the rest of the cost without it.
        let all = 0..units.len();
        let for_this = all
            .clone()
            .filter(|&u| !self.used[u] && units[u].restriction_ok && !self.units[u].restriction_ok);
        let units_left = self.capacity(&|_| true);
        if units_left + for_this.count() < reqs.len() - k + self.needed(0)
            || !self.enough_units(0, units_left)
        {
            return false;
        }
        let specific = !matches!(req, Req::Generic | Req::Snow);
        let next_alike = reqs.get(k + 1) == Some(&req);
        let mut tried = tried.to_vec();
        let usable =
            all.filter(|&u| !self.used[u] && units[u].restriction_ok && !units[u].types.is_empty());
        let usable = usable.filter(|&u| self.can_be_made(u)).collect();
        for u in self.by_preference(usable) {
            if !tried.iter().any(|&v| self.alike_for_both(units, v, u)) {
                for t in pays_as(req, &units[u]).into_iter().flatten() {
                    // The type it's made as, for the units of one type with it.
                    let t = units[u].made_as(t);
                    if specific && !self.fits(u, t) {
                        continue;
                    }
                    self.take(u, t, specific);
                    if self.solve_first(k + 1, if next_alike { &tried } else { &[] }) {
                        return true;
                    }
                    self.untake();
                }
            }
            tried.push(u);
        }
        false
    }

    /// Whether units `u` and `v` are interchangeable as the payment stands, both for the cost
    /// paid first, which sees them as `units`, and for the rest.
    fn alike_for_both(&self, units: &[Unit], u: usize, v: usize) -> bool {
        let same = |u: usize, v: usize| {
            units[u].types == units[v].types
                && units[u].made == units[v].made
                && units[u].restriction_ok == units[v].restriction_ok
        };
        u == v
            || same(u, v)
                && match (self.units[u].source, self.units[v].source) {
                    (None, None) => same_unit(&self.units[u], &self.units[v]),
                    (Some(a), Some(b)) if a == b => self.alike(u, v),
                    (Some(a), Some(b)) => {
                        let all_same = |a: usize, b: usize| {
                            let (ua, ub) = (&self.source_units[a], &self.source_units[b]);
                            ua.iter().zip(ub).all(|(&x, &y)| same(x, y))
                        };
                        same_unit(&self.units[u], &self.units[v])
                            && (self.twins(a, b) && all_same(a, b) || self.like(a, b, &all_same))
                    }
                    _ => false,
                }
    }

    /// How many units of mana the symbols from `i` on take at least.
    fn needed(&self, i: usize) -> usize {
        self.reqs[i..]
            .iter()
            .filter(|r| r.needs_one_unit(&self.life_for))
            .count()
            + self.extra_generic
    }

    /// Pays the symbols after `i`. If the next one is like `i`, the units `tried` in vain for
    /// `i` needn't be tried for it: which of the units that pay the two pays which makes no
    /// difference.
    fn solve_next(&mut self, i: usize, tried: &[usize]) -> bool {
        let alike = self.reqs.get(i + 1) == Some(&self.reqs[i]);
        self.solve(i + 1, if alike { tried } else { &[] })
    }

    /// Pays the symbols from `i` on. `tried`: units for which every payment of symbol `i` or one
    /// like it was tried.
    fn solve(&mut self, i: usize, tried: &[usize]) -> bool {
        if self.given_up() {
            return false;
        }
        if i == self.reqs.len() {
            let is_mana = |(u, _): &(usize, ManaType)| self.units[*u].card.is_none();
            // (What pays the cost of a mana ability first doesn't pay this one.)
            let first = self.first.as_ref().map_or(0, |f| f.reqs.len());
            let paid = self.assign.get(first..).unwrap_or_default();
            if self.one_with_mana && self.extra_generic == 0 && !paid.iter().any(is_mana) {
                return false;
            }
            return self.fill_generic(self.extra_generic);
        }
        if !self.enough_units(i, self.capacity(&|_| true)) {
            return false;
        }
        let req = self.reqs[i];
        let mut tried = tried.to_vec();
        let paid = match req {
            Req::Card(part) => self.pay_card(i, part),
            Req::Colored(_)
            | Req::Colorless
            | Req::Snow
            | Req::Hybrid(..)
            | Req::ColorlessHybrid(_)
            | Req::Phyrexian(_)
            | Req::PhyrexianHybrid(..) => self.try_each(i, &mut tried),
            Req::XOf(colors) => self.pay_x(i, colors),
            // Only generic symbols remain (they're sorted last): any unit pays each.
            Req::Generic => return self.fill_generic(self.reqs.len() - i + self.extra_generic),
            Req::TwoHybrid(_) => {
                if self.try_each(i, &mut tried) {
                    return true;
                }
                if self.twos_left > 0 {
                    self.twos_left -= 1;
                    self.extra_generic += 2;
                    if self.solve_next(i, &tried) {
                        return true;
                    }
                    self.extra_generic -= 2;
                    self.twos_left += 1;
                }
                false
            }
            // One mana of any type (CR 609.4b): paid with the generic mana at the end.
            Req::PhyrexianAny | Req::AnyType(..) => {
                self.extra_generic += 1;
                if self.solve_next(i, &[]) {
                    return true;
                }
                self.extra_generic -= 1;
                false
            }
        };
        paid || req
            .life(&self.life_for)
            .is_some_and(|n| self.pay_life_instead(i, n, &tried))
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
            let harm = costs(&self.source_damage) || costs(&self.source_harm);
            (costs(&self.source_life), harm, u)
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
                if self.solve(i + 1, &[]) {
                    return true;
                }
                self.untake();
            }
        }
        false
    }

    /// Pays symbol `i` with `n` life (a Phyrexian symbol, or one an effect lets the payer
    /// pay with life), then the rest.
    fn pay_life_instead(&mut self, i: usize, n: u32, tried: &[usize]) -> bool {
        let before = self.paid_after();
        self.symbol_life += n;
        let more = self.paid_after() - before;
        let used = self.life_used + self.damage_in_use();
        let allowed = self.most_for_symbols.is_none_or(|n| self.symbol_life <= n)
            && !(self.survives && self.lethal_with(more));
        if self.phyrexian_life && allowed && used + more <= self.most_life {
            self.life_used += more;
            if self.solve_next(i, tried) {
                return true;
            }
            self.life_used -= more;
        }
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
    /// - (R3) Of a source's interchangeable runs of one type ([`Planner::alike_runs`]:
    ///   Axebane Guardian's mana under Mana Reflection, {W}{W} or {U}{U} or ... for each
    ///   creature with defender), a later one pays no more units of X than the one before.
    ///   Where each type is spent only as itself and X's colors may repeat, more: such
    ///   runs come in the order of the types they pay X as, and a run pays X as a type
    ///   only once the run before it paying as that type is used up.
    ///
    /// Why this loses no payment. Let S be the state as the first unit of X is paid and T
    /// any set of units (with the type each pays as) the planner could pay the rest of X
    /// with, in some order, such that the rest of the cost can then be paid.
    ///
    /// 1. Taking T in `x_order` is possible too, and ends in the same state. The state after
    ///    a take depends only on the set taken: which units are used, how many units of each
    ///    source are in use, the life the sources in use cost, the types units of one type
    ///    pay as (a multiset per run), the colors X was paid with (a set). And each take is
    ///    allowed in the new order: a unit is open; two conflicting sources are never both
    ///    in T (conflicts are symmetric); the sources in use, the life they cost and the
    ///    objects their costs take only grow along the way, up to what T as a whole was
    ///    allowed (affordability and `sac_blocked_all` are monotone: fewer activations never
    ///    need more objects); a run's units of one type have the same types, so a type
    ///    that fits all of T's fits each part of it; and a later activation of an ability
    ///    (`prev_copy`) comes after the earlier one in `x_order`: they have the same key and
    ///    the earlier activation's units come first among the sources (`sources_inner`
    ///    lists them in order), unless the earlier one is in use already.
    /// 2. Some such set T' satisfies R1, R2 and R3. Interchangeable sources (twins in S, an
    ///    equivalence) can be permuted, and so can a source's interchangeable runs and a
    ///    source's units that are alike and free: none of it changes anything the planner
    ///    looks at but which object is which, so it maps T to another such set. Permute the
    ///    twins so that each pays no more units of X than the one before it, then each
    ///    source's interchangeable runs likewise (which leaves how many units each source
    ///    pays), then each source's alike units so that the earlier ones are the ones
    ///    taken. (The rest of the cost is paid as before up to that renaming:
    ///    the search after X tries every candidate, except [`Planner::fill_generic`], which
    ///    goes by what [`Planner::capacity`] counts for generic mana, and capacity counts
    ///    twins alike.) For the second part of R3: sort the runs by the type they pay X as
    ///    instead; of two runs that both pay X as type t, spent only as itself, everything
    ///    either pays that isn't generic is t (now and later in the cost), so units of X
    ///    and what's paid later can be moved between them at will, as long as the two pay
    ///    as much together: the earlier one can pay units of X until it's used up.
    /// 3. The search takes T' (or succeeds before): each unit of X tries every free unit at
    ///    or after `x_next`, in order, that R1 to R3 allow, as each type of X it can be
    ///    (one type is enough for a unit whose type matters nowhere else: no units of one
    ///    type, no distinct colors). By 1, T''s units are usable when their turn comes, in
    ///    order; R1 to R3 can be checked as each is taken, as everything before it in
    ///    `x_order` is settled by then (a source's units are together, a twin comes after
    ///    the twin before it, and a run's units are together, after those of the run before
    ///    it), so they never skip a unit of T'. `enough_units` only
    ///    refuses states nothing can complete.
    ///
    /// The units of X then cost polynomial time: R1 to R3 leave one way to take a number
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
            let one_type = units[u].run.is_some();
            for c in Color::ALL {
                if !colors.contains(c) || (self.x_distinct && self.x_used.contains(c)) {
                    continue;
                }
                let t = ManaType::from_color(c);
                if !units[u].generic_ok
                    || !units[u].types.contains(&t)
                    || !self.fits(u, t)
                    || !self.x_run_turn(u, t)
                {
                    continue;
                }
                let before = self.x_used;
                self.x_used.insert(c);
                self.take(u, t, true);
                self.x_next = q + 1;
                if self.solve_next(i, &[]) {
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
    /// then sources in use, then the others (as in [`Planner::by_preference`]: those that give
    /// up something last, before them those whose use costs life or deals damage, otherwise by [`ManaSource::cost_rank`], the less
    /// flexible first), each source's units together.
    fn x_order_key(&self, u: usize) -> (bool, bool, bool, bool, bool, u8, usize) {
        let unit = &self.units[u];
        match unit.source {
            None => (false, false, false, false, false, 0, unit.types.len()),
            Some(s) => {
                let in_use = self.in_use[s] > 0;
                let types = self.source_units[s]
                    .iter()
                    .map(|&v| self.units[v].types.len())
                    .min()
                    .unwrap_or(0);
                (
                    true,
                    !in_use && self.rank[s] == price::GIVES_UP,
                    self.source_life[s] > 0,
                    self.source_damage[s] + self.source_harm[s] > 0 && !in_use,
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
        // Each run's interchangeable run before it, of the same source.
        for r in 0..self.runs.len() {
            self.x_run_prev[r] = (0..r).rev().find(|&q| self.alike_runs(q, r));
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

    /// Whether unit `u` may be the next to pay X as type `t` as far as its run of one type
    /// goes (R3 of [`Planner::pay_x`]), given the interchangeable run before it.
    fn x_run_turn(&self, u: usize, t: ManaType) -> bool {
        let Some(run) = self.units[u].run else {
            return true;
        };
        let Some(before) = self.x_run_prev[run.id] else {
            return true;
        };
        let taken = |r: usize| self.runs[r].iter().filter(|&&v| self.used[v]).count();
        let as_itself = self.units[u]
            .made
            .iter()
            .all(|(k, spent)| spent.iter().all(|s| s == k));
        if self.x_distinct || !as_itself {
            return taken(before) > taken(run.id);
        }
        match self.one_paid[before].first() {
            None => false,
            Some(b) if *b == t => taken(before) == self.runs[before].len(),
            Some(b) => *b < t,
        }
    }

    /// Whether `s` is one of several activations of an ability (`prev_copy`).
    fn chained(&self, s: usize) -> bool {
        self.prev_copy[s].is_some() || self.prev_copy.contains(&Some(s))
    }

    /// Whether sources `a` and `b` are interchangeable in the payment as it stands: swapping
    /// them (and their units) changes nothing the planner looks at. Their costs take no object,
    /// and those that do could take the permanents of both or of neither (`taken_alike`);
    /// neither is an activation of an ability another activation follows; they cost the same
    /// life and deal the same damage; the same number of their units are in use, alike units on
    /// each side, free alike; their runs of one type pay the same types; and they conflict with
    /// nothing, or are abilities of one permanent that conflict with each other and alike with
    /// the rest.
    fn twins(&self, a: usize, b: usize) -> bool {
        let lone = |s: usize| !self.conflict[s].contains(&true);
        let spared = |s: usize| {
            let first = self.first.as_ref();
            first.is_some_and(|f| f.spared.contains(&self.sac[s].obj))
        };
        if a == b
            || self.taken_alike[a].is_none()
            || self.taken_alike[a] != self.taken_alike[b]
            || spared(a) != spared(b)
            || self.chained(a)
            || self.chained(b)
            || self.source_life[a] != self.source_life[b]
            || self.source_damage[a] != self.source_damage[b]
            || self.source_gains[a] != self.source_gains[b]
            || self.source_energy[a] != self.source_energy[b]
            || self.source_harm[a] != self.source_harm[b]
            || self.limited[a] != self.limited[b]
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
        // What each run of one type pays, in the order of the source's runs.
        let paid = |s: usize| -> Vec<Vec<ManaType>> {
            let mut runs: Vec<usize> = Vec::new();
            for r in self.source_units[s]
                .iter()
                .filter_map(|&u| self.units[u].run)
            {
                if !runs.contains(&r.id) {
                    runs.push(r.id);
                }
            }
            runs.into_iter()
                .map(|r| {
                    let mut paid = self.one_paid[r].clone();
                    paid.sort();
                    paid
                })
                .collect()
        };
        if paid(a) != paid(b) {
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

    /// Whether sources `a` and `b` are the same one of two objects that are alike
    /// ([`Objects::like`]), in the payment as it stands too: none of the sources of either is in
    /// use. (Loam Dryads: "{T}, Tap an untapped creature you control: Add one mana of any color.")
    /// `also`: what's asked of each pair of their sources besides.
    fn like(&self, a: usize, b: usize, also: &dyn Fn(usize, usize) -> bool) -> bool {
        let Objects {
            ids,
            of,
            places,
            like,
        } = self.objects;
        let first = self.first.as_ref();
        let spared = |x: usize| first.is_some_and(|f| f.spared.contains(&ids[x]));
        let paid_first = |s: usize| first.is_some_and(|f| f.of[s]);
        let alike = |(&s, &t): (&usize, &usize)| {
            self.in_use[s] == 0
                && self.in_use[t] == 0
                && self.limited[s] == self.limited[t]
                && self.left_out[s] == self.left_out[t]
                && paid_first(s) == paid_first(t)
                && also(s, t)
        };
        let same = |&(x, i): &(usize, usize), &(y, j): &(usize, usize)| {
            x != y
                && i == j
                && like[x] == like[y]
                && spared(x) == spared(y)
                && of[x].iter().zip(&of[y]).all(alike)
        };
        places[a]
            .iter()
            .any(|x| places[b].iter().any(|y| same(x, y)))
    }

    /// Pays symbol `i` with each usable unit that can pay it ([`pays_as`]) in turn, as the first
    /// type it can, until the rest of the cost can be paid too. A unit of one type
    /// ([`ManaSource::one_type`]) is tried as each type it can pay as that fits its run's
    /// others ([`Planner::fits`]): the half of a hybrid symbol it pays as decides what they
    /// may pay (Gilded Lotus pays {W/U}{U}{U/B} as {U}{U}{U}, CR 107.4e). Any other unit
    /// pays the rest of the cost the same whichever type it pays this symbol as. A unit no
    /// better than one tried in vain ([`Planner::no_better`]; `tried`, which those that fail are
    /// added to) isn't tried.
    fn try_each(&mut self, i: usize, tried: &mut Vec<usize>) -> bool {
        let units = self.units;
        // Snow mana of any type pays {S}; every other symbol here takes a type.
        let specific = !matches!(self.reqs[i], Req::Snow);
        // (Two generic mana for {2/B} and life for {B/P} are tried apart from this.)
        let only = match self.reqs[i] {
            Req::Colored(c) | Req::TwoHybrid(c) | Req::Phyrexian(c) => {
                Some(ManaType::from_color(c))
            }
            Req::Colorless => Some(ManaType::C),
            _ => None,
        };
        for u in self.candidates() {
            // A card exiled for delve pays only generic mana ([`Planner::fill_generic`]).
            if units[u].card.is_some() {
                continue;
            }
            if tried.iter().any(|&v| self.no_better(i, only, v, u)) {
                continue;
            }
            let one_type = specific && units[u].run.is_some();
            for t in pays_as(self.reqs[i], &units[u]).into_iter().flatten() {
                if specific && !self.fits(u, t) {
                    continue;
                }
                self.take(u, t, specific);
                if self.solve_next(i, tried) {
                    return true;
                }
                self.untake();
                if !one_type {
                    break;
                }
            }
            tried.push(u);
        }
        false
    }

    /// Pays `need` generic mana, and leaves the life paid for symbols. Any usable unit pays
    /// generic mana, so this needs no search: take units in order of preference, skipping any
    /// whose use would leave too few (such as the only ability of a permanent that makes two
    /// mana). But those left can be fewer than [`Planner::capacity`] counts, as what's tapped for
    /// another permanent's mana ability isn't tapped for its own (Springleaf Drum and Basal
    /// Thrull make {B}{B}, not three mana). If that ends the search (`miscounted`), it's done
    /// again with each set of units in turn (`each_way`).
    fn fill_generic(&mut self, need: usize) -> bool {
        if self.each_way {
            return self.fill_each_way(need, &[]);
        }
        if !self.enough_generic(need) {
            return false;
        }
        let start = self.assign.len();
        let filled = (0..need).rev().all(|left| {
            self.candidates().into_iter().any(|u| {
                if !self.pays_generic(u) {
                    return false;
                }
                self.take_as_generic(u);
                let enough = self.enough_generic(left);
                if !enough {
                    self.untake();
                }
                enough
            })
        });
        if filled && self.enough_life() {
            return true;
        }
        self.miscounted = true;
        while self.assign.len() > start {
            self.untake();
        }
        false
    }

    /// [`Planner::fill_generic`] with each set of units in turn. `tried`: units with which every
    /// one was tried.
    fn fill_each_way(&mut self, need: usize, tried: &[usize]) -> bool {
        if need == 0 {
            return self.enough_life();
        }
        if self.given_up() || !self.enough_generic(need) {
            return false;
        }
        let mut units = self.candidates();
        units.retain(|&u| self.pays_generic(u));
        // One that takes nothing from the others is as good as any.
        if let Some(&u) = units.iter().find(|&&u| self.only_adds(u)) {
            units = vec![u];
        }
        let mut tried = tried.to_vec();
        for u in units {
            let as_good = |&v: &usize| self.no_better(self.reqs.len(), None, v, u);
            if !tried.iter().any(as_good) {
                self.take_as_generic(u);
                if self.fill_each_way(need - 1, &tried) {
                    return true;
                }
                self.untake();
            }
            tried.push(u);
        }
        false
    }

    /// Whether unit `u`, if it's usable, pays a generic mana.
    fn pays_generic(&self, u: usize) -> bool {
        let unit = &self.units[u];
        unit.generic_ok && (unit.card.is_none() || self.cards_left > 0)
    }

    fn take_as_generic(&mut self, u: usize) {
        let t = self.units[u].types.first().copied();
        self.take(u, t.unwrap_or(ManaType::C), false);
    }

    /// Whether the use of unit `u` leaves every other that's usable: it's mana of the pool or of
    /// a source in use, or its source costs nothing another could need.
    fn only_adds(&self, u: usize) -> bool {
        let lone = |s: usize| {
            !self.sac_relevant(s)
                && !self.conflict[s].contains(&true)
                && self.source_life[s] + self.source_damage[s] + self.source_energy[s] == 0
                && self.gives_up(s) == 0
                && self.limited[s].is_none()
        };
        let unit = &self.units[u];
        unit.card.is_none() && unit.source.is_none_or(|s| self.in_use[s] > 0 || lone(s))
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

/// The greatest sum of one number of each of `lists`, all as long, with places in them that add
/// up to the last one at most (no list decreases: the most units permanents make with the
/// energy each spends).
fn most_together(lists: &[Vec<usize>]) -> usize {
    let mut most = vec![0; lists.first().map_or(1, Vec::len)];
    for list in lists {
        for e in (0..most.len()).rev() {
            let with = (0..=e).map(|k| most[e - k] + list[k]);
            most[e] = with.max().unwrap_or(0);
        }
    }
    most.last().copied().unwrap_or(0)
}

/// `spend` with how `p` may pay added (see [`pay_mana`]), and what lets them pay so.
fn payer_spend(g: &Game, p: PlayerId, spend: &SpendContext) -> SpendContext {
    let mut adjusted = spend.clone();
    adjusted.kept = crate::payment_rules::permitting(g, p);
    adjusted.pay_life_for = match spend.life_settled {
        true => Vec::new(),
        false => crate::payment_rules::life_for_mana(g, p),
    };
    adjusted.rules = crate::kw::spend_rules::with_player_rules(g, p, &spend.rules);
    if crate::as_though::spends_as_any_color(g, p) {
        adjusted.any_color = ManaType::ALL.to_vec();
    }
    // What lets only this cost be paid so, first what no mana ability can take.
    let on_battlefield = |o: ObjectId| g.is_in_zone(o, Zone::Battlefield);
    let mut by: Vec<_> = spend.any_color_by.iter().collect();
    by.retain(|(o, _)| g.is_live(*o));
    by.sort_by_key(|(o, _)| on_battlefield(*o));
    for (o, types) in by {
        if types.iter().any(|t| !adjusted.any_color.contains(t)) {
            adjusted.any_color.extend(types);
            adjusted.kept.extend(on_battlefield(*o).then_some(*o));
        }
    }
    adjusted
}

/// `cost` and `spend` as `p` pays ([`payer_spend`]): "as though it were mana of any color" changes
/// only how a cost is paid (CR 609.4b).
fn as_paid_by(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
) -> (ManaCost, SpendContext) {
    let cost = crate::as_though::payment_cost(g, p, cost);
    (cost, payer_spend(g, p, spend))
}

/// Whether the mana already in `p`'s mana pool pays `cost` (no mana ability activated,
/// no life paid for Phyrexian mana).
pub fn pool_pays(g: &Game, p: PlayerId, cost: &ManaCost, spend: &SpendContext) -> bool {
    let (cost, spend) = as_paid_by(g, p, cost, spend);
    find_payment_with(
        &g.player(p).mana_pool.mana,
        &cost,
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
) -> Option<Plan> {
    plan_by_payer(g, p, cost, spend, reserve).map(|(plan, _)| plan)
}

/// [`plan_payment_by`], and `cost` and `spend` as it's paid ([`as_paid_by`]). What lets the payer
/// pay as they do must be there as the cost is paid, once the mana abilities are activated (CR
/// 601.2g–h): K'rrik, Son of Yawgmoth ("For each {B} in a cost, you may pay 2 life rather than pay
/// that mana.") isn't sacrificed for mana, or if there's no such payment, no {B} is paid that way.
fn plan_by_payer(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> Option<(Plan, (ManaCost, SpendContext))> {
    let planned = |(need, spend): (ManaCost, SpendContext)| {
        let (plan, spend) = plan_keeping(g, p, &need, &spend, reserve)?;
        let spend = spend.into_owned();
        Some((plan, (need, spend)))
    };
    let with = as_paid_by(g, p, cost, spend);
    // (Life already settled on for {B} must be paid as they let it.)
    let permitted = !with.1.kept.is_empty() && !spend.life_permitted;
    planned(with).or_else(|| {
        let then = permitted.then(|| crate::payment_rules::without_permitted(g, p))?;
        let mut spend = spend.clone();
        spend
            .any_color_by
            .retain(|(o, _)| !g.is_in_zone(*o, Zone::Battlefield));
        planned(as_paid_by(&then, p, cost, &spend))
    })
}

/// Whether [`plan_payment_by`] finds a payment (quicker: not which it would be).
pub(crate) fn payable_by(
    g: &Game,
    p: PlayerId,
    cost: &ManaCost,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
) -> bool {
    let spend = SpendContext {
        any_payment: true,
        ..spend.clone()
    };
    plan_payment_by(g, p, cost, &spend, reserve).is_some()
}

/// The objects a payment `plan`ned leaves for each part of the cost that takes some
/// ([`SpendContext::cost_needs`]).
pub(crate) fn left_for_needs(g: &Game, plan: &Plan, spend: &SpendContext) -> Vec<Vec<ObjectId>> {
    let given = match_sacrifices(&planned_infos(g, plan, spend), None);
    given.map_or(Vec::new(), |mut each| each.split_off(plan.len()))
}

/// A payment of a mana cost, planned for the player who makes it ([`plan_by_payer`]).
#[derive(Clone)]
struct Payment {
    /// What it's planned for; first a permanent may be sacrificed for another part of the cost
    /// ([`FedToDelve::first`]).
    spend: SpendContext,
    plan: Plan,
    /// The cost and what's spent on it as the player pays.
    as_planned: (ManaCost, SpendContext),
    /// It doesn't leave what the cost's other parts take: the attempt to pay it is then reversed.
    leaves_too_little: bool,
}

impl Payment {
    /// The one that leaves what the cost's other parts take (CR 601.2g-h).
    fn planned(
        g: &Game,
        p: PlayerId,
        cost: &ManaCost,
        spend: &SpendContext,
        reserve: Option<ObjectId>,
    ) -> Option<Payment> {
        let g = match &spend.fed.first {
            None => Cow::Borrowed(g),
            Some(first) => {
                let mut fed = looking_ahead(g);
                crate::costs_export::untracked(|| feed_first(&mut fed, p, first, reserve))?;
                Cow::Owned(fed)
            }
        };
        let (plan, as_planned) = plan_by_payer(&g, p, cost, spend, reserve)?;
        Some(Payment {
            spend: spend.clone(),
            plan,
            as_planned,
            leaves_too_little: false,
        })
    }

    /// The one for each of the `ways` to spend mana, where there is one.
    fn each(
        g: &Game,
        p: PlayerId,
        cost: &ManaCost,
        ways: Vec<SpendContext>,
        reserve: Option<ObjectId>,
    ) -> Vec<Payment> {
        let ways = ways.iter();
        ways.filter_map(|s| Payment::planned(g, p, cost, s, reserve))
            .collect()
    }

    /// One of the mana alone, if the cost has other parts: a player could activate mana abilities
    /// and then find the rest of the cost unpayable, and the attempt is reversed (CR 734.1). (The
    /// list of castable spells has only the other kind, `can_pay_cost_optimistic`.)
    fn of_mana_alone(
        g: &Game,
        p: PlayerId,
        cost: &ManaCost,
        spend: &SpendContext,
        reserve: Option<ObjectId>,
    ) -> Option<Payment> {
        let needs = !spend.cost_needs.is_empty() || !spend.totals_needed.is_empty();
        if !needs && spend.life_needed == 0 {
            return None;
        }
        let alone = SpendContext {
            cost_needs: Vec::new(),
            totals_needed: Vec::new(),
            life_needed: 0,
            fed: Default::default(),
            ..spend.clone()
        };
        let payment = Payment::planned(g, p, cost, &alone, reserve)?;
        Some(Payment {
            leaves_too_little: true,
            ..payment
        })
    }

    /// Activates the mana abilities (CR 601.2g), once what's to be exiled for another part of the
    /// cost is sacrificed: how the cost is then paid. `as_said`: with no more life than planned, as
    /// the player chose it for that.
    fn make(
        &self,
        g: &mut Game,
        p: PlayerId,
        cost: &ManaCost,
        reserve: Option<ObjectId>,
        as_said: bool,
    ) -> Option<Ready> {
        let spend = &self.spend;
        if let Some(first) = &spend.fed.first {
            feed_first(g, p, first, reserve)?;
        }
        let mut as_paid = as_paid_by(g, p, cost, spend);
        // Triggered mana abilities (CR 605.4a, "whenever enchanted land is tapped for mana, ...
        // adds an additional {G}") may add enough before all of the plan is activated.
        activate_plan(g, p, &self.plan, &self.as_planned.1, reserve, |g, _| {
            let as_now = if all_there(g, &as_paid.1.kept) {
                &as_paid
            } else {
                &self.as_planned
            };
            spend.life_needed <= payable_life(g, p) && pool_payment(g, p, as_now, 0).is_some()
        })?;
        // (If what let them pay so was taken, nothing or something else does now.)
        if !all_there(g, &as_paid.1.kept) {
            if g.dirty {
                g.recompute();
            }
            as_paid = as_paid_by(g, p, cost, spend);
        }
        // The life left after any life paid for mana (CR 119.4), but for what the cost's other
        // parts take (unless the player pays something else instead of life).
        let needed = as_paid.1.life_needed;
        let max_life = if crate::rule_statics::payment::forbids_life(g, p, as_paid.1.cost_of) {
            0
        } else if crate::kw::replaces_paying_life(g, p, 2 * cost.symbols.len() as u32) {
            payable_life(g, p)
        } else {
            payable_life(g, p).saturating_sub(needed)
        };
        let planned = self.plan.symbol_life.min(max_life);
        let most = if as_said { planned } else { max_life };
        let from_pool = [0, planned, most]
            .into_iter()
            .find_map(|life| pool_payment(g, p, &as_paid, life))?;
        Some(Ready { as_paid, from_pool })
    }
}

/// How a mana cost is paid once the mana abilities for it are activated: the cost and what's spent
/// on it as the player pays, and the mana of the pool and the life that pay it.
struct Ready {
    as_paid: (ManaCost, SpendContext),
    from_pool: PaymentPlan,
}

/// How `p`'s mana pool pays, with at most so much life.
fn pool_payment(
    g: &Game,
    p: PlayerId,
    (cost, spend): &(ManaCost, SpendContext),
    allow_life: u32,
) -> Option<PaymentPlan> {
    let pool = &g.player(p).mana_pool.mana;
    let usable = usable_pool(g, p, spend);
    let plan = find_payment_with(pool, cost, spend, allow_life, &usable)?;
    // Word of Command: some mana of each activation is to be spent, if it can be.
    let groups = crate::player_control::unspent_activations(g, p);
    if groups.is_empty() {
        return Some(plan);
    }
    find_payment_covering(pool, cost, spend, allow_life, &usable, &groups).or(Some(plan))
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
    pay_mana_one_way(g, p, cost, (spend, &|_| Vec::new()), reserve)
}

/// How a mana cost can be paid where what another part of it exiles from the graveyard is sacrificed
/// first: one way, and the others there are (`cost_order::other_ways_with_fed_cards`).
type WaysToSpend<'a> = (&'a SpendContext, &'a dyn Fn(&Game) -> Vec<SpendContext>);

/// [`pay_mana`] in one of several ways, the player's choice.
pub(crate) fn pay_mana_one_way(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    (spend, others): WaysToSpend,
    reserve: Option<ObjectId>,
) -> Option<Vec<ManaType>> {
    // How the payer may pay: symbols they may pay with life instead ("For each {B} in a
    // cost, you may pay 2 life rather than pay that mana"), and with mana that may be spent
    // as though it were mana of any color, any mana pays the X a spell or ability limits to
    // mana of particular colors (CR 609.4b).
    let as_paid = as_paid_by(g, p, cost, spend);
    // Prefer paying from the pool if possible (without life for Phyrexian if mana suffices).
    // Permanents are sacrificed for their own mana also for the cards another part of the cost
    // then exiles from the graveyard (`cost_order::spend_with_fed_cards`), whatever's in the
    // pool. The life the cost's other parts take must be there too: mana abilities may gain it, also
    // ones whose mana isn't needed (CR 601.2g–h).
    let from_pool = match payments::activates_for_the_rest(g, p, spend) {
        true => None,
        false => pool_payment(g, p, &as_paid, 0),
    };
    let ready = match from_pool {
        Some(from_pool) => Ready { as_paid, from_pool },
        None => {
            let first = Payment::planned(g, p, cost, spend, reserve)
                .or_else(|| Payment::of_mana_alone(g, p, cost, spend, reserve))?;
            let (payment, chosen) = choose_payment(g, p, cost, first, others, reserve);
            payment.make(g, p, cost, reserve, chosen)?
        }
    };
    let (spend, plan) = (&ready.as_paid.1, &ready.from_pool);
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
        // Which mana abilities paid for the one being activated (CR 734.1).
        crate::kept_mana_abilities::mana_spent(g, &m);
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

/// The payment of the mana `cost` that `p` makes, of `first`, those that spend mana in one of the
/// `other` ways and those there are beside them: the one they choose, if every one costs more than
/// permanents tapped for mana and they differ in what they cost ([`payments`]); and whether that
/// was so.
fn choose_payment(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    first: Payment,
    others: &dyn Fn(&Game) -> Vec<SpendContext>,
    reserve: Option<ObjectId>,
) -> (Payment, bool) {
    // (A mana ability's own cost is paid as it was planned with the rest.)
    if g.mana_planned.is_some() || first.leaves_too_little {
        return (first, false);
    }
    let make = |g: &mut Game, of: &Payment| {
        let life = of.make(g, p, cost, reserve, true)?.from_pool.life;
        (life == 0 || g.pay_life(p, life)).then_some(())
    };
    let ways = payments::Ways {
        plan: &|of: &Payment| &of.plan,
        others: &|g: &Game| Payment::each(g, p, cost, others(g), reserve),
        again: &|g: &Game, like: &Payment| Payment::planned(g, p, cost, &like.spend, reserve),
        make: &make,
        life_needed: first.spend.life_needed,
        fed: first.spend.fed.first.is_some(),
    };
    let source = first.spend.source;
    let (payment, chosen) = payments::choose(g, p, cost, source, first, &ways);
    let asked = chosen.is_some();
    if asked {
        g.special.payment_chosen = chosen;
    }
    (payment, asked)
}

/// The mana `cost` can be paid from the pool, but its other parts can't be paid before mana
/// abilities are activated (one puts a card into the graveyard that another part exiles, or gains
/// life). Activates them, and returns whether the mana is then paid last: which payment is made
/// and that order are one question. `None` if they can't be activated.
pub(crate) fn activate_and_order(
    g: &mut Game,
    p: PlayerId,
    cost: &ManaCost,
    (spend, others): WaysToSpend,
    reserve: Option<ObjectId>,
    ask_order: impl FnOnce(&mut Game) -> bool,
) -> Option<bool> {
    let first = Payment::planned(g, p, cost, spend, reserve)?;
    let make = |g: &mut Game, of: &Payment| {
        if let Some(first) = &of.spend.fed.first {
            feed_first(g, p, first, reserve)?;
        }
        activate_plan(g, p, &of.plan, &of.as_planned.1, reserve, |_, _| false)
    };
    let ways = payments::Ways {
        plan: &|of: &Payment| &of.plan,
        others: &|g: &Game| Payment::each(g, p, cost, others(g), reserve),
        again: &|g: &Game, like: &Payment| Payment::planned(g, p, cost, &like.spend, reserve),
        make: &make,
        life_needed: first.spend.life_needed,
        fed: first.spend.fed.first.is_some(),
    };
    let source = first.spend.source;
    let mut offered = payments::each_payment(g, p, first, &ways);
    let (k, last) = match offered.payments.len() {
        1 => (0, ask_order(g)),
        _ => payments::ask(g, p, cost, source, &offered, true),
    };
    make(g, &offered.payments.swap_remove(k).payment)?;
    if g.dirty {
        g.recompute();
    }
    Some(last)
}

/// Whether all of the permanents `ids` are still on the battlefield.
fn all_there(g: &Game, ids: &[ObjectId]) -> bool {
    ids.iter().all(|o| g.is_in_zone(*o, Zone::Battlefield))
}

/// Activates the mana abilities `plan`ned for a payment, in order, until `enough` says that it
/// needs no more of them, given how many have been activated (those that put a card into the
/// graveyard for another part of the cost, [`ManaSource::delved`], in any case). Each takes
/// nothing that the later ones, the other parts of the cost being paid
/// ([`SpendContext::cost_needs`]) or the payer ([`SpendContext::kept`]) need. `None` if one can't
/// be activated.
pub(crate) fn activate_plan(
    g: &mut Game,
    p: PlayerId,
    plan: &Plan,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    enough: impl Fn(&Game, usize) -> bool,
) -> Option<()> {
    let infos = planned_infos(g, plan, spend);
    // What comes to be meanwhile (a card drawn for mana, a permanent Hostage Taker gives back as
    // it's sacrificed for mana) isn't planned for anything: the player may choose it for a cost
    // (CR 601.2g), unless the mana depends on what that cost takes.
    let known = g.objects.len();
    // The mana that doesn't pay the cost of a mana ability planned: the pool's, and what's made
    // before the sources planned for that cost ([`ManaSource::cost_sources`]).
    let mut apart = 0;
    // The cards the activations put into the graveyard for another part of the cost.
    let mut fed: Vec<ObjectId> = Vec::new();
    let last_feeding = plan.iter().rposition(|(s, _)| s.delved);
    for k in 0..plan.len() {
        if !plan[k].0.delved && enough(g, k) {
            if last_feeding.is_none_or(|l| l < k) {
                break;
            }
            continue;
        }
        let mut from_here = plan[k..].iter().enumerate();
        if from_here.any(|(i, (s, _))| s.mana.is_some() && s.cost_sources == i) {
            apart = g.player(p).mana_pool.mana.len();
        }
        let (acts, taking) = (&plan[k..], &infos[k..]);
        let mut rest = Rest::of(g, acts, taking);
        let keep = &mut rest.keep;
        // (What lets the payer pay as they do may be tapped.)
        if infos[k].count > 0 {
            keep.extend(&spend.kept);
        }
        keep.extend(counted_later(
            g, p, acts, taking, keep, apart, spend, reserve,
        ));
        if !plan[k].0.exact {
            keep.retain(|o| (o.0 as usize) < known);
        }
        keep.extend(fed.iter().copied());
        activate_planned(g, p, &plan[k], rest, apart, reserve)?;
        if plan[k].0.delved {
            fed.push(g.current(plan[k].0.obj));
        }
    }
    Some(())
}

/// What the planned activations `acts`, whose costs take what `infos` say, and the other parts of the
/// cost being paid give up whatever is chosen for them.
fn given_up(acts: &[(ManaSource, Vec<ManaType>)], infos: &[SacInfo]) -> Vec<ObjectId> {
    let itself = acts.iter().filter(|(s, _)| s.sacrifices() || s.leaves);
    let all = infos.iter().filter(|a| a.pool.len() == a.count);
    let all = all.flat_map(|a| a.pool.iter().copied());
    itself.map(|(s, _)| s.obj).chain(all).collect()
}

/// The permanents `cands`, of which some are tapped for a part of a cost, in the order it's best to
/// tap them: what the payment gives up anyway ([`PlannedMana::given_up`]), then those that cost
/// nothing more as they become tapped ("Whenever City of Brass becomes tapped, it deals 1 damage to
/// you.").
pub(crate) fn best_to_tap(g: &Game, p: PlayerId, mut cands: Vec<ObjectId>) -> Vec<ObjectId> {
    let harms = tap_harms(g);
    let given_up = g.mana_planned.as_ref().map_or(&[][..], |m| &m.given_up);
    cands.sort_by_cached_key(|o| match given_up.contains(o) {
        true => (0, 0),
        false => {
            let harm = harm_of_tapping(g, p, *o, &harms, false);
            (1, harm.iter().map(|h| h.amount).sum())
        }
    });
    cands
}

/// The planned mana ability as its permanent has it now: another one just like it, if what gave
/// it that one is gone (each of two Basal Slivers gives both of them one).
fn ability_now(g: &Game, s: &ManaSource) -> Option<u64> {
    let has = &g.obj(s.obj).chars.abilities;
    if has.iter().any(|a| a.uid == s.ability.uid) {
        return Some(s.ability.uid);
    }
    has.iter()
        .find(|a| same_words(a, &s.ability))
        .map(|a| a.uid)
}

/// The ways to have a mana ability that costs no mana sacrifice one of `objects`, with each type of
/// mana it could make: one that sacrifices a permanent of `p`'s choice, one at a time, or one of the
/// object's own that sacrifices it as it makes the mana ([`ManaSource::leaves`]). Each also with
/// the object tapped for mana of its own before that.
pub(crate) fn ways_to_feed(
    g: &Game,
    p: PlayerId,
    spend: &SpendContext,
    reserve: Option<ObjectId>,
    objects: &[ObjectId],
) -> Vec<FedFirst> {
    let mut out = Vec::new();
    let sources = sources_to_pay(g, p, spend, reserve, false, Some(1));
    for s in &sources {
        let sacrifices = matches!(&s.ability.kind, AbilityKind::Activated(act)
            if act.cost.parts.iter().any(|c| matches!(c, CostPart::Sacrifice { .. })));
        let pool = match s.sac_count {
            1 if sacrifices => s.sac_pool.as_slice(),
            0 if s.leaves => std::slice::from_ref(&s.obj),
            _ => continue,
        };
        let mut types: Vec<ManaType> = s.units.iter().flatten().copied().collect();
        types.sort_unstable();
        types.dedup();
        for &object in pool.iter().filter(|o| objects.contains(o)) {
            let own = sources.iter().filter(|own| {
                let other = !(own.obj == s.obj && s.taps());
                let alone = own.sac_count == 0 && own.tap_count == 0 && own.repeat == 0;
                own.obj == object && other && alone && taps_and_leaves(own, object)
            });
            let made = |own: &ManaSource| {
                let ways = filters::each_choice(own, ManaType::ALL.len()).into_iter();
                let uid = own.ability.uid;
                let ways = ways.map(|way| Some((uid, way.into_iter().map(|(_, t)| t).collect())));
                ways.collect::<Vec<_>>()
            };
            for tapped in std::iter::once(None).chain(own.flat_map(made)) {
                for &t in &types {
                    let of = |u: &Vec<ManaType>| {
                        if u.contains(&t) {
                            Some(t)
                        } else {
                            u.first().copied()
                        }
                    };
                    let way = FedFirst {
                        object,
                        tapped: tapped.clone(),
                        by: (s.obj, s.ability.uid),
                        types: s.units.iter().filter_map(of).collect(),
                    };
                    if !out.contains(&way) {
                        out.push(way);
                    }
                }
            }
        }
    }
    out
}

/// Activates the mana ability of `first` as a cost is paid (CR 601.2g), sacrificing its object,
/// once that's tapped for its own mana if it is to be. `None` if it can't be.
pub(crate) fn feed_first(
    g: &mut Game,
    p: PlayerId,
    first: &FedFirst,
    reserve: Option<ObjectId>,
) -> Option<()> {
    let mut activate = |of: &dyn Fn(&ManaSource) -> bool, types: &[ManaType], keep_it: bool| {
        let sources = sources_inner(g, p, reserve, true, false, None, None, Some(1));
        let mut s = sources.into_iter().find(|s| of(s))?;
        let by_unit: Vec<(usize, ManaType)> = types.iter().copied().enumerate().collect();
        s.planned = planned_mana(&s, &by_unit);
        let kept = g.battlefield.iter().copied();
        let rest = Rest {
            keep: kept.filter(|o| keep_it || *o != first.object).collect(),
            ..Rest::default()
        };
        let apart = g.player(p).mana_pool.mana.len();
        activate_planned(g, p, &(s, types.to_vec()), rest, apart, reserve)?;
        if g.dirty {
            g.recompute();
        }
        Some(())
    };
    if let Some((uid, types)) = &first.tapped {
        let own = |s: &ManaSource| (s.obj, s.ability.uid) == (first.object, *uid);
        activate(&own, types, true)?;
    }
    let by = |s: &ManaSource| {
        let it = s.obj == first.object || s.sac_pool.contains(&first.object);
        (s.obj, s.ability.uid) == first.by && it
    };
    activate(&by, &first.types, false)?;
    (!g.is_live(first.object)).then_some(())
}

/// The rest of a payment, as one of its mana abilities is activated.
#[derive(Default)]
struct Rest {
    /// What the ability's cost may not take ([`kept_for_later`]).
    keep: Vec<ObjectId>,
    /// What the rest gives up ([`PlannedMana::given_up`]).
    given_up: Vec<ObjectId>,
    /// What it takes, if that ability collects evidence ([`PlannedMana::leaves_enough`]).
    takes: Vec<SacInfo>,
}

impl Rest {
    /// After the first of the planned activations `acts`, which take what `infos` say.
    fn of(g: &Game, acts: &[(ManaSource, Vec<ManaType>)], infos: &[SacInfo]) -> Rest {
        let takes = if infos[0].or_others { &infos[1..] } else { &[] };
        Rest {
            keep: kept_for_later(g, infos),
            given_up: given_up(&acts[1..], &infos[1..]),
            takes: takes.to_vec(),
        }
    }
}

/// Activates a planned mana ability, or takes a planned special action, as a cost is paid (CR
/// 601.2g), to make mana of the types planned. Its cost takes nothing that the `rest` of the
/// payment keeps, and is paid with the mana planned for it, if it costs mana ([`units_for_cost`]).
/// `None` if it can't be activated.
fn activate_planned(
    g: &mut Game,
    p: PlayerId,
    (src, types): &(ManaSource, Vec<ManaType>),
    rest: Rest,
    apart: usize,
    reserve: Option<ObjectId>,
) -> Option<()> {
    // (Ahead, as another payment is looked for: the rest of it has fewer left to use.)
    if let Some(limit) = src.limited {
        g.special.payment_limits.use_one(limit);
    }
    if let Some(id) = src.offer {
        // A special action taken as the mana payment is made (CR 605.3a, 116.2c).
        let prev_hint = g.mana_hint.replace(types.clone());
        let sa = crate::decision::SpecialAction::Offer { id };
        let r = crate::special_actions::perform(g, p, &sa);
        g.mana_hint = prev_hint;
        return matches!(r, Some(Ok(()))).then_some(());
    }
    if !g.is_live(src.obj) {
        return Some(());
    }
    // A mana ability that costs mana (CR 605.3a): its cost is paid with the mana planned for
    // it, so the other mana stays for the cost being paid.
    let mut held = Vec::new();
    if src.mana.is_some() {
        let spent = units_for_cost(g, p, src, apart);
        let pool = &mut g.players[p.idx()].mana_pool.mana;
        for i in (0..pool.len()).rev() {
            let kept = match &spent {
                Some(units) => !units.contains(&i),
                None => i < apart && !src.cost_pool.contains(&i),
            };
            if kept {
                held.push(pool.remove(i));
            }
        }
        held.reverse();
    }
    let prev_hint = g.mana_hint.replace(src.planned.own.clone());
    let planned = PlannedMana {
        taps_reserve: reserve.is_some_and(|o| src.tap_pool.contains(&o)),
        given_up: rest.given_up,
        rest: rest.takes,
        ..src.planned.clone()
    };
    let prev_planned = g.mana_planned.replace(planned);
    let prev_reserve = std::mem::replace(&mut g.mana_reserve, reserve);
    let prev_keep = std::mem::replace(&mut g.mana_keep, rest.keep);
    let uid = ability_now(g, src).unwrap_or(src.ability.uid);
    let r = g.activate_ability(p, src.obj, uid);
    g.mana_keep = prev_keep;
    g.mana_reserve = prev_reserve;
    g.mana_hint = prev_hint;
    g.mana_planned = prev_planned;
    if !held.is_empty() {
        g.players[p.idx()].mana_pool.mana.splice(0..0, held);
    }
    r.is_ok().then_some(())
}

/// Whether activating the mana ability `s` can tap the permanent `o` as part of its cost and leaves
/// it there: its own ("{T}: Add {G}.", or "Tap an untapped Druid you control: Add {G}." of a
/// Druid), or another's.
fn taps_and_leaves(s: &ManaSource, o: ObjectId) -> bool {
    let own = s.obj == o;
    let tapped = own && s.taps() || s.tap_count > 0 && s.tap_pool.contains(&o);
    tapped && !(own && (s.sacrifices() || s.leaves))
}

/// The permanents that the mana abilities `plan`ned tap and leave there, tapped, as far as the plan
/// settles which.
pub(crate) fn tapped_by(plan: &Plan) -> Vec<ObjectId> {
    let sources = || plan.iter().map(|(s, _)| s);
    let gone = |o: &ObjectId| {
        let itself = |s: &ManaSource| s.obj == *o && (s.sacrifices() || s.leaves);
        sources().any(|s| itself(s) || s.sac_count > 0 && s.sac_pool.contains(o))
    };
    let tapped = |s: &ManaSource| {
        let own = s.taps().then_some(s.obj);
        let others = s
            .tap_pool
            .iter()
            .filter(|_| s.tap_pool.len() == s.tap_count);
        own.into_iter().chain(others.copied()).collect::<Vec<_>>()
    };
    let tapped = sources().flat_map(tapped);
    tapped.filter(|o| !gone(o)).collect()
}

/// Those of the untapped permanents `among` that a mana ability `p` controls could tap now, if
/// what it costs beyond that can be paid, and how many of them at most together: a Springleaf
/// Drum taps one.
pub(crate) fn tappable_for_mana(
    g: &Game,
    p: PlayerId,
    among: Vec<ObjectId>,
) -> (Vec<ObjectId>, usize) {
    if among.is_empty() {
        return (among, 0);
    }
    let sources = sources_inner(g, p, None, false, true, None, None, None);
    let itself = |o: &ObjectId| {
        let mut own = sources.iter().filter(|s| s.obj == *o);
        own.any(|s| taps_and_leaves(s, *o))
    };
    let (own, others): (Vec<ObjectId>, Vec<ObjectId>) = among.into_iter().partition(itself);
    // How many each permanent's abilities that tap others can: one that taps itself too, once.
    let mut by: Vec<(ObjectId, usize)> = Vec::new();
    for s in sources.iter().filter(|s| s.tap_count > 0) {
        // (Without {T} in its cost, it can be activated again: "Tap an untapped Druid ...".)
        let most = if s.taps() {
            s.tap_count
        } else {
            s.tap_pool.len()
        };
        match by.iter_mut().find(|(o, _)| *o == s.obj) {
            Some((_, n)) if s.taps() => *n = most.max(*n),
            Some((_, n)) => *n += most,
            None => by.push((s.obj, most)),
        }
    }
    let by_others = |o: &ObjectId| sources.iter().any(|s| taps_and_leaves(s, *o));
    let others: Vec<ObjectId> = others.into_iter().filter(by_others).collect();
    let most = own.len() + others.len().min(by.iter().map(|(_, n)| n).sum());
    (own.into_iter().chain(others).collect(), most)
}

/// A payment in which a mana ability taps a given permanent ([`filters::plan_tapping`]).
pub(crate) struct Tapping {
    plan: Plan,
    /// How many of its activations there are up to that one.
    upto: usize,
    spend: SpendContext,
    reserve: Option<ObjectId>,
}

impl Tapping {
    /// Activates the mana abilities up to the one that taps it. Their mana stays in the pool.
    pub(crate) fn activate(&self, g: &mut Game, p: PlayerId) -> Option<()> {
        let enough = |_: &Game, k: usize| k == self.upto;
        activate_plan(g, p, &self.plan, &self.spend, self.reserve, enough)
    }
}

/// The planned activations `acts` with those of the objects they could take that are there, and not
/// tapped if they're to be, but for `without`.
fn still_there(g: &Game, acts: &[SacInfo], without: &[ObjectId]) -> Vec<SacInfo> {
    let present = |o: &ObjectId| g.is_live(*o) && !without.contains(o);
    let untapped = |o: &ObjectId| present(o) && !g.obj(*o).tapped;
    let there = |a: &SacInfo| SacInfo {
        pool: a.pool.iter().copied().filter(present).collect(),
        tap_pool: a.tap_pool.iter().copied().filter(untapped).collect(),
        ..a.clone()
    };
    acts.iter().map(there).collect()
}

/// The objects the first of the planned activations `acts` (the rest of a payment, in
/// order, then what the cost's other parts take) may not sacrifice, exile, discard or tap
/// for its cost: the permanents of the later activations (their abilities, or tapping
/// them, need them: Skirk Prospector's ruling, "be sure to sacrifice Skirk Prospector
/// last"; a cost that taps permanents may still tap one whose later ability doesn't tap
/// it), those its cost could take that would leave the later activations' costs, or the
/// cost's other parts, unpayable ([`match_sacrifices`]), and every object it isn't planned
/// to take or tap (an activation planned with one object, [`ManaSource::exact`], or to tap a
/// given one, [`plan_tapping`]; or one spared for a later mana ability,
/// [`plan_with_filters`]). Objects already gone, or already tapped, are left out of every
/// activation's candidates. (Not what evidence takes, [`SacInfo::or_others`]: what the player
/// chooses for that has to leave enough, [`PlannedMana::leaves_enough`].)
fn kept_for_later(g: &Game, acts: &[SacInfo]) -> Vec<ObjectId> {
    let Some(first) = acts.first() else {
        return Vec::new();
    };
    // A cost that only taps permanents may tap one whose later ability doesn't tap it
    // (Birchlore Rangers tapping Heritage Druid before Heritage Druid's ability taps three
    // Elves), as the matching allows.
    let only_taps = first.tap_count > 0 && first.count == 0;
    let mut keep: Vec<ObjectId> = acts[1..]
        .iter()
        .filter(|a| !a.offer && (!only_taps || a.taps_self))
        .map(|a| a.obj)
        .collect();
    // An activation planned to take one object (Squandered Resources sacrificing the land
    // whose mana was planned) takes no other.
    if first.count > 0 && !first.or_others {
        keep.extend(
            g.battlefield
                .iter()
                .chain(
                    g.players
                        .iter()
                        .flat_map(|pl| pl.hand.iter().chain(&pl.graveyard)),
                )
                .copied()
                .filter(|o| !first.pool.contains(o)),
        );
    }
    // One planned to tap a given permanent ([`plan_tapping`]) taps no other.
    if first.tap_count > 0 {
        let others = g.battlefield.iter().copied();
        keep.extend(others.filter(|o| !first.tap_pool.contains(o)));
    }
    if first.takes() == 0 || first.or_others || !acts[1..].iter().any(|a| a.takes() > 0) {
        return keep;
    }
    let acts = still_there(g, acts, &[]);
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
            .filter(|o| sacrifices_fit(&acts, Some(*o)))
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
