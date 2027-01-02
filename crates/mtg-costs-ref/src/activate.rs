//! Activating abilities (CR 602, 606): restrictions as data, the activation cost as the
//! analog of a spell's mana cost (602.2b), loyalty abilities.

use crate::cost::{
    determine, effects_in_play, Announcement, Applied, Applies, CostEffect, CostError, CostOutcome,
    CostSpec, EffectKind, Inputs, NonManaCost, Target, TotalCost,
};
use crate::mana::Color;
use crate::model::{CardType, Chars, Game, ObjId, PaidFor, PlayerId};
use crate::pay::{pay, PayError, Payment};
use crate::policy::{Policy, TraceEntry};

/// When an ability may be activated (CR 602.5d–e).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Timing {
    #[default]
    Instant,
    Sorcery,
}

/// An activated ability as data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivatedAbility {
    /// The ability's identity for "activate only once each turn" counting, an opaque value the
    /// caller chooses. Two abilities of a permanent share a count exactly if their keys are
    /// equal, so the key must tell apart (README, reading 23):
    /// - each instance of an ability the permanent has (CR 113.2c), identically worded or not;
    /// - the object an acquired ability came from (CR 602.5c);
    /// - each acquisition of it: an ability acquired again, even from the same object (a
    ///   permanent that becomes a copy of the same card a second time), is a new ability with
    ///   its own count.
    ///
    /// It must stay the same for as long as the permanent keeps that instance, whoever
    /// controls the permanent (CR 602.5b).
    pub key: String,
    pub keyword: Option<String>,
    /// The activation cost: mana, `{T}`/`{Q}`/"sacrifice this" (as non-mana costs), life,
    /// loyalty.
    pub cost: CostSpec,
    pub timing: Timing,
    /// "Activate only once each turn" (`Some(1)`) and similar.
    pub max_per_turn: Option<u32>,
    /// "This ability costs ... less to activate ..." (the ability's own effects).
    pub self_effects: Vec<CostEffect>,
    /// "Spend only [colors] mana on X."
    pub x_colors: Option<Vec<Color>>,
    /// Whether it is a mana ability (CR 605.1a); mana abilities are activated while paying
    /// (601.2g), not through [`activate`].
    pub mana_ability: bool,
}

impl ActivatedAbility {
    pub fn new(key: &str, cost: CostSpec) -> ActivatedAbility {
        ActivatedAbility {
            key: key.to_string(),
            keyword: None,
            cost,
            timing: Timing::Instant,
            max_per_turn: None,
            self_effects: vec![],
            x_colors: None,
            mana_ability: false,
        }
    }
    /// A loyalty ability (CR 606.2).
    pub fn is_loyalty(&self) -> bool {
        self.cost.loyalty.is_some()
    }
    fn taps_or_untaps(&self) -> bool {
        self.cost
            .other
            .iter()
            .any(|c| matches!(c, NonManaCost::TapSelf | NonManaCost::UntapSelf))
    }
}

/// Why an ability can't be activated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivationError {
    NoSuchSource,
    NoSuchAbility,
    /// Only the source's controller may activate it (CR 602.2).
    NotController,
    /// CR 602.5a.
    SummoningSick,
    /// CR 602.5d, 606.3.
    Timing,
    /// CR 602.5b: the ability's per-turn limit is reached.
    LimitReached,
    /// CR 606.3: a loyalty ability of this permanent was already activated this turn.
    LoyaltyAlreadyActivated,
    /// CR 606.6.
    NotEnoughLoyalty,
    /// Mana abilities are activated while paying (CR 601.2g), not here.
    ManaAbility,
    Cost(CostError),
    Pay(PayError),
}

impl From<CostError> for ActivationError {
    fn from(e: CostError) -> Self {
        ActivationError::Cost(e)
    }
}
impl From<PayError> for ActivationError {
    fn from(e: PayError) -> Self {
        ActivationError::Pay(e)
    }
}

fn sorcery_timing_ok(game: &Game, p: PlayerId) -> bool {
    game.active_players.contains(&p) && game.main_phase && game.stack_empty
}

/// Whether `activator` may begin to activate ability `index` of `source` (CR 602.2, 602.5,
/// 606.3).
pub fn can_begin_activation(
    game: &Game,
    activator: PlayerId,
    source: ObjId,
    index: usize,
) -> Result<(), ActivationError> {
    let p = game
        .permanent(source)
        .ok_or(ActivationError::NoSuchSource)?;
    let ab = p
        .abilities
        .get(index)
        .ok_or(ActivationError::NoSuchAbility)?;
    if ab.mana_ability {
        return Err(ActivationError::ManaAbility);
    }
    if p.controller != activator {
        return Err(ActivationError::NotController);
    }
    if ab.taps_or_untaps() && p.is(CardType::Creature) && p.summoning_sick && !p.haste {
        return Err(ActivationError::SummoningSick);
    }
    if ab.timing == Timing::Sorcery && !sorcery_timing_ok(game, activator) {
        return Err(ActivationError::Timing);
    }
    if let Some(max) = ab.max_per_turn {
        if p.activations.get(&ab.key).copied().unwrap_or(0) >= max {
            return Err(ActivationError::LimitReached);
        }
    }
    if ab.is_loyalty() {
        if !sorcery_timing_ok(game, activator) {
            return Err(ActivationError::Timing);
        }
        if p.loyalty_activations >= p.loyalty_activations_allowed {
            return Err(ActivationError::LoyaltyAlreadyActivated);
        }
    }
    Ok(())
}

fn ability_scope_applies(
    a: &Applied<'_>,
    game: &Game,
    source: &Chars,
    activator: PlayerId,
    ab: &ActivatedAbility,
    targets: &[Target],
) -> bool {
    let _ = game;
    match &a.effect.applies {
        Applies::Abilities(s) => {
            s.source.matches(source, a.viewpoint)
                && s.activator.matches(a.viewpoint, activator)
                && (!s.loyalty_only || ab.is_loyalty())
                && s.keyword
                    .as_ref()
                    .is_none_or(|k| ab.keyword.as_ref() == Some(k))
                && match &s.target {
                    None => true,
                    Some(f) => targets.iter().any(|t| match t {
                        Target::Object(c) => f.matches(c, a.viewpoint),
                        Target::Player(_) => false,
                    }),
                }
        }
        Applies::Spells(_) => false,
    }
}

/// The total cost to activate an ability (CR 602.2b, 601.2f): its activation cost (with X,
/// hybrid and Phyrexian choices from the announcement), plus increases, minus reductions.
pub fn ability_total_cost(
    game: &Game,
    activator: PlayerId,
    source: ObjId,
    index: usize,
    ann: &Announcement,
    policy: &mut Policy<'_>,
) -> Result<CostOutcome, CostError> {
    let p = game.permanent(source).ok_or(CostError::NoSuchCard)?;
    let ab = p.abilities.get(index).ok_or(CostError::NoSuchCard)?;
    let chars = p.chars();
    if ann.x != 0
        && !ab.cost.mana.as_ref().is_some_and(|m| m.has_x())
        && ab.cost.life != crate::cost::Amount::X
        && !ab.cost.loyalty.is_some_and(|l| l.minus_x)
    {
        return Err(CostError::XNotApplicable);
    }
    let mut effects: Vec<Applied<'_>> = effects_in_play(game)
        .into_iter()
        .filter(|a| ability_scope_applies(a, game, &chars, activator, ab, &ann.targets))
        .collect();
    for e in &ab.self_effects {
        let a = Applied {
            viewpoint: p.controller,
            source: Some(source),
            effect: e,
        };
        if ability_scope_applies(&a, game, &chars, activator, ab, &ann.targets) {
            effects.push(a);
        }
    }
    let any_type = effects
        .iter()
        .any(|a| a.effect.kind == EffectKind::SpendAnyType);
    let mut trace = Vec::new();
    let d = determine(
        Inputs {
            game,
            base: Some(ab.cost.clone()),
            additional: vec![],
            any_amount: 0,
            effects,
            extra_reductions: vec![],
            extra_other: vec![],
            ann,
            x_colors: ab.x_colors.clone(),
        },
        0,
        policy,
        &mut trace,
    )?;
    Ok(CostOutcome {
        total: TotalCost {
            payer: activator,
            unpayable: false,
            mana: d.mana,
            life: d.life,
            other: d.other,
            loyalty: d.loyalty,
            source: Some(source),
            convoke: false,
            delve: false,
            improvise: false,
            any_type,
            mana_from: None,
            x_colors: ab.x_colors.clone(),
            paid_for: PaidFor::Ability(chars),
        },
        mana_value: 0,
        trace,
    })
}

/// Every total cost the player could arrive at for this activation, over all orders of cost
/// reductions and hybrid halves (deduplicated, in discovery order).
pub fn all_ability_total_costs(
    game: &Game,
    activator: PlayerId,
    source: ObjId,
    index: usize,
    ann: &Announcement,
) -> Result<Vec<TotalCost>, CostError> {
    crate::cost::explore(|p| {
        ability_total_cost(game, activator, source, index, ann, p).map(|o| o.total)
    })
}

/// The result of activating an ability.
#[derive(Clone, Debug)]
pub struct ActivationOutcome {
    pub total: TotalCost,
    pub payment: Payment,
    /// The game afterwards, with the activation counted on the source (CR 602.5b, 606.3).
    pub game: Game,
    pub cost_trace: Vec<TraceEntry>,
}

/// Activates an ability: checks it may begin (CR 602.5, 606.3), determines the total cost
/// (602.2b), checks loyalty (606.6) and pays (601.2g–h).
pub fn activate(
    game: &Game,
    activator: PlayerId,
    source: ObjId,
    index: usize,
    ann: &Announcement,
    policy: &mut Policy<'_>,
) -> Result<ActivationOutcome, ActivationError> {
    can_begin_activation(game, activator, source, index)?;
    let out = ability_total_cost(game, activator, source, index, ann, policy)?;
    let p = game
        .permanent(source)
        .ok_or(ActivationError::NoSuchSource)?;
    if let Some(l) = out.total.loyalty {
        if l < 0 && p.counter("loyalty") < l.unsigned_abs() {
            return Err(ActivationError::NotEnoughLoyalty);
        }
    }
    let key = p.abilities[index].key.clone();
    let limited = p.abilities[index].max_per_turn.is_some();
    let loyalty = p.abilities[index].is_loyalty();
    let payment = pay(game, &out.total, policy)?;
    let mut after = payment.game.clone();
    if let Some(p) = after.permanent_mut(source) {
        if limited {
            *p.activations.entry(key).or_insert(0) += 1;
        }
        if loyalty {
            p.loyalty_activations += 1;
        }
    }
    Ok(ActivationOutcome {
        total: out.total,
        payment,
        game: after,
        cost_trace: out.trace,
    })
}
