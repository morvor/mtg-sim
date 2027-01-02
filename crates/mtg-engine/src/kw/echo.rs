//! CR 702.30 Echo: "At the beginning of your upkeep, if this permanent came under your
//! control since the beginning of your last upkeep, sacrifice it unless you pay [cost]."
//! (CR 702.30a). Urza block cards have Oracle echo costs equal to their mana costs
//! (CR 702.30b), so the cost always comes from the keyword.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::types::*;

/// The intervening "if" of the echo trigger (a [`Condition::Custom`]).
pub const CAME_UNDER_CONTROL: &str = "came under your control since your last upkeep";

/// `Effect::Custom` performed, and `Event::Custom` emitted, when a permanent's echo cost
/// is paid: "When ~'s echo cost is paid" (Shah of Naar Isle). The event is about the
/// permanent and the player who paid.
pub const ECHO_PAID: &str = "echo cost paid";
/// `StaticEffect::Custom` name: "You may pay {0} rather than pay the echo cost for
/// permanents you control." (Thick-Skinned Goblin; CR 118.9). Also the
/// [`Condition::Custom`] that the echo ability's controller controls such an effect's
/// source as the echo ability resolves.
pub const ECHO_FOR_ZERO: &str = "you may pay {0} rather than pay echo costs";

pub struct Echo;

/// Whether the permanent `id` came under its controller's control since the beginning of
/// that player's last upkeep. During that player's upkeep, "your last upkeep" is the one
/// before it (the echo trigger checks this as the current upkeep begins).
pub fn came_under_control_since_last_upkeep(g: &Game, id: ObjectId) -> bool {
    let o = g.obj(id);
    let p = o.controller;
    let ups = &g.player(p).upkeeps_begun;
    let in_own_upkeep = g.turn.step == crate::turn::Step::Upkeep && g.active_players().contains(&p);
    let last = if in_own_upkeep {
        ups.iter().rev().nth(1)
    } else {
        ups.last()
    };
    last.is_none_or(|t| o.control_since > *t)
}

impl KeywordRules for Echo {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Echo]
    }

    /// "Echo {X}, where X is ..." granted by an effect (Volcano Hellion): the cost is
    /// determined as the echo ability resolves (CR 608.2h), see [`Keyword::x`].
    fn x_determined_on_resolution(&self) -> bool {
        true
    }

    fn derived(&self, kw: &Keyword) -> Option<Vec<Ability>> {
        let cost = match (&kw.x, kw.costs.first()) {
            // The cost with X, as granted; `cost` shows its current value (CR 702.1b).
            (Some(_), Some(c)) => c.clone(),
            _ => kw.cost.clone().unwrap_or_default(),
        };
        let pay_with = |cost: Cost| Effect::PayOptional {
            who: PlayerRef::You,
            cost,
            then: Box::new(Effect::Custom(ECHO_PAID.into())),
            otherwise: Box::new(Effect::SacrificeObjects { what: Sel::This }),
        };
        // CR 118.9: or {0} rather than the echo cost, where an effect allows it.
        let pay = Effect::If {
            cond: Condition::Custom(ECHO_FOR_ZERO.into()),
            then: Box::new(pay_with(
                Cost::free().with(CostPart::OneOf(vec![Cost::free(), cost.clone()])),
            )),
            otherwise: Box::new(pay_with(cost)),
        };
        let effect = match &kw.x {
            Some(x) => Effect::Seq(vec![Effect::SetX { value: x.clone() }, pay]),
            None => pay,
        };
        let mut t = TriggeredAbility::new(
            TriggerCond::BeginningOf {
                step: TriggerStep::Upkeep,
                whose: PlayerRel::You,
            },
            Body::effect(effect),
        );
        t.intervening_if = Some(Condition::Custom(CAME_UNDER_CONTROL.into()));
        Some(vec![AbilityDef::new(
            AbilityKind::Triggered(t),
            KeywordKind::Echo.name(),
        )])
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != ECHO_PAID {
            return false;
        }
        upkeep_payment_event(g, ECHO_PAID, ctx);
        true
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name == ECHO_FOR_ZERO {
            return Some(
                g.statics
                    .customs
                    .iter()
                    .any(|(_, ctl, n)| *ctl == ctx.controller && n == ECHO_FOR_ZERO),
            );
        }
        if name != CAME_UNDER_CONTROL {
            return None;
        }
        // For a permanent that has left the battlefield since, as it last existed there (CR
        // 608.2h): there's nothing left to sacrifice, but the cost may be paid all the same
        // (CR 118.12a).
        Some(
            ctx.source
                .is_some_and(|s| came_under_control_since_last_upkeep(g, s)),
        )
    }
}

inventory::submit! { KeywordRegistration(&Echo) }

/// Reports a payment (or non-payment) of an upkeep cost of the ability's source (echo,
/// cumulative upkeep) as an event about that permanent and the player.
pub(crate) fn upkeep_payment_event(g: &mut Game, name: &str, ctx: &Ctx) {
    g.emit(crate::events::Event::Custom {
        name: name.into(),
        player: Some(ctx.controller),
        obj: ctx.source,
        // The payment's number, for "for each {B} or {R} spent this way"
        // (`kw/payment_mana.rs`).
        amount: crate::kw::payment_mana::last_payment(ctx),
    });
}
