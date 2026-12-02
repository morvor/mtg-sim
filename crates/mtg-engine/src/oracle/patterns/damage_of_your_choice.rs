//! "When ~ enters, it deals an amount of damage of your choice to you and target creature."
//! (Volcano Hellion): the amount is a number chosen as the ability resolves, 0 included
//! (its ruling; CR 608.2d), with no upper limit but the engine's ceiling for unbounded
//! numbers (interpretation `unbounded-number-ceiling`); the damage is dealt to every
//! recipient at once.

use super::{EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

/// The damage instruction's amount of 1 (as parsed from the stand-in wording) made the
/// chosen number; whether there was exactly one.
fn chosen_amount(e: &mut Effect) -> bool {
    match e {
        Effect::DealDamage { amount, .. } if matches!(amount, Value::Const(1)) => {
            *amount = Value::Chosen;
            true
        }
        _ => false,
    }
}

fn damage_of_your_choice(l: &str, b: &mut Builder) -> Option<Effect> {
    let (subject, rest) = end(l).split_once(" deals an amount of damage of your choice to ")?;
    if subject.contains(' ') && subject != "that creature" {
        return None;
    }
    let before = b.targets.len();
    let e = crate::oracle::effects::parse_clause(&format!("{subject} deals 1 damage to {rest}"), b);
    let Some(mut e) = e else {
        b.targets.truncate(before);
        return None;
    };
    if !chosen_amount(&mut e) {
        b.targets.truncate(before);
        return None;
    }
    Some(Effect::Seq(vec![
        Effect::Choose {
            who: PlayerRef::You,
            kind: ChoiceKind::Number {
                min: 0,
                max: crate::choices::MAX_CHOSEN_NUMBER,
            },
        },
        e,
    ]))
}

inventory::submit! { EffectPattern { name: "[source] deals an amount of damage of your choice to [recipients]", priority: 100, parse: damage_of_your_choice } }

/// "The damage can't be prevented." after a permanent's triggered ability deals damage
/// (CR 615.12): the source's damage can't be prevented while that ability resolves, so
/// only the damage the instruction deals is affected (interpretation
/// `ability-damage-cant-be-prevented-while-it-resolves`). (An instant's or sorcery's form
/// is `damage_removal_prevention`; an activated ability's isn't compiled.)
fn ability_damage_cant_be_prevented(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    if l != "the damage can't be prevented" || b.ctx.is_spell() || !b.in_trigger {
        return false;
    }
    fn deals_from_this(e: &Effect) -> bool {
        match e {
            Effect::DealDamage {
                source: Sel::This,
                ..
            } => true,
            Effect::Seq(v) => v.iter().any(deals_from_this),
            _ => false,
        }
    }
    if !deals_from_this(prev) {
        return false;
    }
    let old = std::mem::replace(prev, Effect::Noop);
    *prev = Effect::seq(vec![
        Effect::AddRestriction {
            restriction: Restriction::SourceDamageCantBePrevented(Filter::In(Box::new(
                Sel::This,
            ))),
            duration: Duration::WhileCondition(Condition::Custom(
                crate::kw::resolving_object::SOURCE_ABILITY_RESOLVING.into(),
            )),
        },
        old,
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "the damage can't be prevented (a permanent's ability)", priority: 50, apply: ability_damage_cant_be_prevented } }
