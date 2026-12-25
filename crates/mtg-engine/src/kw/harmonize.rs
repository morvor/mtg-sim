//! CR 702.180 Harmonize.
//!
//! * "Harmonize [cost]" means "You may cast this card from your graveyard by paying
//!   [cost] and tapping up to one untapped creature you control rather than paying this
//!   spell's mana cost," "If you cast this spell using its harmonize ability, its total
//!   cost is reduced by an amount of generic mana equal to the tapped creature's power,"
//!   and "If the harmonize cost was paid, exile this card instead of putting it anywhere
//!   else any time it would leave the stack." (CR 702.180a). It's an alternative cost
//!   (CR 601.2b, 601.2f–h): timing restrictions still apply, and the spell's mana value
//!   doesn't change.
//! * The creature to tap is chosen as the player chooses to pay the harmonize cost
//!   (CR 601.2b, [`KeywordRules::announce`]) and tapped as the total cost is paid
//!   (CR 702.180b, 601.2h): it's still untapped while the total cost is determined, which
//!   is reduced by its power then ([`KeywordRules::cost_reduction`]). Only generic mana is
//!   reduced.
//! * A harmonize ability granted with "Its harmonize cost is equal to its mana cost" has
//!   no cost of its own ([`Keyword::cost`] is `None`): the card's mana cost is paid.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::{CastOption, Illegal};
use crate::cost_choices::Announcing;
use crate::decision::{Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;
use smol_str::SmolStr;

/// The name recorded in `CastInfo::paid` when a spell is cast using its harmonize
/// ability.
pub const HARMONIZE: &str = "harmonize";

/// The variable of the spell's saved context holding the creature chosen to be tapped.
const CHOSEN: Var = vars::USER + 180;

fn is_harmonize(method: &CastMethod) -> bool {
    *method == CastMethod::Keyword(KeywordKind::Harmonize)
}

/// Whether the spell was cast using its harmonize ability.
pub fn cast_with_harmonize(g: &Game, spell: ObjectId) -> bool {
    g.obj(spell)
        .stack
        .as_deref()
        .is_some_and(|s| is_harmonize(&s.cast.method))
}

/// Untapped creatures `p` controls that could be tapped for the harmonize cost of `card`.
fn candidates(g: &Game, p: PlayerId, card: ObjectId) -> Vec<ObjectId> {
    g.permanents()
        .filter(|o| o.controller == p && o.id != card && o.is_creature() && !o.tapped)
        .map(|o| o.id)
        .collect()
}

/// The creature chosen to be tapped for the harmonize cost of the spell `spell`; `None`
/// before the choice is made, `Some(None)` if none was chosen.
fn chosen(g: &Game, spell: ObjectId) -> Option<Option<ObjectId>> {
    let v = g.saved_ctx.get(&spell)?.vars.get(&CHOSEN)?;
    Some(v.first().and_then(|e| e.object()))
}

/// Chooses `creature`, or none, to be tapped for the harmonize cost of the spell `spell` that
/// `p` is casting: the cost that adds.
fn choose(g: &mut Game, p: PlayerId, spell: ObjectId, creature: Option<ObjectId>) -> Cost {
    g.saved_ctx
        .entry(spell)
        .or_insert_with(|| Ctx::new(Some(spell), p))
        .vars
        .insert(CHOSEN, creature.into_iter().map(Entity::Object).collect());
    creature.map_or_else(Cost::free, |c| tapping(vec![c]))
}

/// How much tapping `creature` reduces the total cost by.
fn power(g: &Game, creature: ObjectId) -> u32 {
    g.obj(creature).power().max(0) as u32
}

/// The part of the total cost that is tapping one of `creatures` (CR 702.180b).
fn tapping(creatures: Vec<ObjectId>) -> Cost {
    Cost::free().with(CostPart::TapUntapped {
        filter: Filter::Objects(creatures),
        count: Value::c(1),
    })
}

pub struct Harmonize;

impl KeywordRules for Harmonize {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Harmonize]
    }

    /// "If the harmonize cost was paid, exile this card instead of putting it anywhere
    /// else any time it would leave the stack."
    fn derived(&self, _kw: &Keyword) -> Option<Vec<Ability>> {
        let mut s = StaticAbility::new(StaticEffect::Replacement(ReplacementDef {
            event: ReplacementEvent::ZoneChange {
                filter: Filter::Source,
                from: Some(ZoneKind::Stack),
                to: None,
            },
            action: ReplacementAction::MoveInstead(Destination::zone(ZoneKind::Exile)),
            self_replacement: false,
            optional: false,
        }));
        s.zone = FunctionZone::Stack;
        s.condition = Some(Condition::CostPaid(HARMONIZE.into()));
        Some(vec![AbilityDef::new(
            AbilityKind::Static(s),
            KeywordKind::Harmonize.name(),
        )])
    }

    /// "You may cast this card from your graveyard by paying [cost] ... rather than paying
    /// this spell's mana cost."
    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        if !crate::as_though::in_graveyard_for(g, p, card) {
            return vec![];
        }
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Harmonize);
        let cost = match &kw.cost {
            Some(c) => c.clone(),
            None => {
                // A card with no mana cost has an unpayable harmonize cost (CR 118.6).
                let chars = g.option_characteristics(card, &opt);
                Cost::mana(
                    chars
                        .mana_cost
                        .clone()
                        .unwrap_or_else(crate::cost_rules::unpayable),
                )
            }
        };
        super::set_alternative_keyword_cost(g, p, KeywordKind::Harmonize, &cost, &mut opt);
        opt.tag = Some(HARMONIZE);
        vec![opt]
    }

    /// CR 702.180b, 601.2b: up to one untapped creature to tap is chosen now; tapping it
    /// is part of the total cost.
    fn announce(
        &self,
        g: &mut Game,
        a: &Announcing<'_>,
        _kw: &Keyword,
        extra: &mut Cost,
        paid: &[SmolStr],
    ) -> Result<(), Illegal> {
        if !is_harmonize(&a.opt.method) {
            return Ok(());
        }
        let (p, spell) = (a.p, a.id);
        let cands = candidates(g, p, spell);
        if cands.is_empty() {
            return Ok(());
        }
        let entities: Vec<Entity> = cands.iter().map(|c| Entity::Object(*c)).collect();
        let pick = match g.ask(
            p,
            Decision::ChooseEntities {
                source: Some(spell),
                prompt: "Choose up to one untapped creature to tap (harmonize)".into(),
                candidates: entities.clone(),
                min: 0,
                max: 1,
            },
        ) {
            Answer::Entities(v) if v.is_empty() => None,
            Answer::Entities(v) if v.len() == 1 && entities.contains(&v[0]) => v[0].object(),
            // By default, the one that reduces the cost most, of those with which it can be
            // paid (the one tapped may be the only one that makes a mana it needs), or none.
            _ => {
                let mut order: Vec<ObjectId> = cands.iter().rev().copied().collect();
                order.sort_by_cached_key(|c| std::cmp::Reverse(g.obj(*c).power()));
                let order: Vec<Option<ObjectId>> =
                    order.into_iter().map(Some).chain([None]).collect();
                a.first_payable(g, extra, paid, &order, &|g, c| choose(g, p, spell, c))
                    .flatten()
            }
        };
        let cost = choose(g, p, spell, pick);
        crate::casting::add_cost(extra, &cost);
        if let Some(pick) = pick {
            g.log(|g| format!("{p} will tap {} (harmonize)", g.describe(pick)));
        }
        Ok(())
    }

    /// CR 702.180a: the total cost is reduced by generic mana equal to the chosen creature's
    /// power. A cost reduction, applied as the total cost is determined (CR 601.2f): it sees
    /// the halves announced for hybrid symbols (CR 601.2b, 118.7a) and comes before the
    /// effects that directly affect the total cost, such as Trinisphere's floor of three mana.
    fn cost_reduction(
        &self,
        g: &Game,
        _p: PlayerId,
        card: ObjectId,
        _kw: &Keyword,
        method: &CastMethod,
        cost: &mut Cost,
        _x: u32,
    ) {
        if !is_harmonize(method) {
            return;
        }
        if let (Some(Some(c)), Some(m)) = (chosen(g, card), cost.mana.as_mut()) {
            m.reduce_generic(power(g, c));
        }
    }

    /// While checking whether it could be cast using harmonize, no creature is chosen yet:
    /// one cost for each power a creature that could be tapped has, the greatest first, with
    /// the tapping, and the cost with none. (The creature is tapped as the total cost is paid,
    /// CR 702.180b, 601.2h, after mana abilities are activated, CR 601.2g: it can't be tapped
    /// for mana too.)
    fn undecided_cost_reductions(
        &self,
        g: &Game,
        p: PlayerId,
        card: ObjectId,
        _kw: &Keyword,
        method: &CastMethod,
        cost: &Cost,
    ) -> Vec<Cost> {
        if !is_harmonize(method) || chosen(g, card).is_some() {
            return vec![];
        }
        let mut by_power: std::collections::BTreeMap<u32, Vec<ObjectId>> = Default::default();
        for c in candidates(g, p, card) {
            by_power.entry(power(g, c)).or_default().push(c);
        }
        by_power.remove(&0);
        let with = |(n, creatures): (u32, Vec<ObjectId>)| {
            let mut cost = cost.clone();
            if let Some(m) = cost.mana.as_mut() {
                m.reduce_generic(n);
            }
            crate::casting::add_cost(&mut cost, &tapping(creatures));
            cost
        };
        let costs = by_power.into_iter().rev().map(with);
        costs.chain([cost.clone()]).collect()
    }

    /// "Exile it instead of putting it anywhere else" applies wherever the card would go,
    /// after any other replacement effect: its controller has nothing to choose among the
    /// keywords' destinations.
    fn resolved_destination_replaces(&self) -> bool {
        false
    }

    /// But an effect replacing the spell's being put into a graveyard may be applied
    /// first, and then this one doesn't apply (CR 616.1).
    fn resolved_destination_anywhere_else(&self) -> bool {
        true
    }

    fn resolved_destination(
        &self,
        g: &Game,
        spell: ObjectId,
        _kw: &Keyword,
    ) -> Option<(Zone, LibraryPosition)> {
        cast_with_harmonize(g, spell).then_some((Zone::Exile, LibraryPosition::Top))
    }
}

inventory::submit! { KeywordRegistration(&Harmonize) }
