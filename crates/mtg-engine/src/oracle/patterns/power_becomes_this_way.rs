//! "[~ gets +N/+M until end of turn.] When its power becomes 20 this way, it deals 20
//! damage to any target." (Inferno of the Star Mounts): a reflexive triggered ability
//! (CR 603.12) that triggers only if the instruction just performed made the object's
//! power exactly that number: it wasn't that number before the instruction and is after
//! it (the rulings: "causes the power of Inferno of the Star Mounts to become exactly 20";
//! "If its power becomes 21 or greater this way, the ability won't trigger").
//!
//! Compiled as: note the power, perform the instruction, then, if the power is now the
//! number and wasn't before, the reflexive ability.

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

/// The object's power before the instruction.
pub const POWER_BEFORE: Var = vars::USER + 9760;

/// The condition "its power became `n` this way".
pub fn became(n: i32) -> Condition {
    Condition::And(vec![
        Condition::Compare(
            Value::PowerOf(Box::new(Sel::This)),
            Cmp::Eq,
            Value::Const(n),
        ),
        Condition::Compare(Value::Var(POWER_BEFORE), Cmp::Ne, Value::Const(n)),
    ])
}

/// Whether `e` is an instruction changing the object's own characteristics.
fn modifies_self(e: &Effect) -> bool {
    matches!(
        e,
        Effect::Modify {
            what: Sel::This,
            ..
        }
    )
}

fn power_becomes(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Some(r) = l.strip_prefix("when its power becomes ") else {
        return false;
    };
    let Some((n, text)) = r.split_once(" this way, ") else {
        return false;
    };
    let Ok(n) = n.parse::<i32>() else {
        return false;
    };
    if !modifies_self(prev) {
        return false;
    }
    let Some(body) = super::r600_triggers::reflexive_body_about(text, b, Sel::This) else {
        return false;
    };
    let old = std::mem::take(prev);
    *prev = Effect::Seq(vec![
        Effect::StoreValue {
            var: POWER_BEFORE,
            value: Value::PowerOf(Box::new(Sel::This)),
        },
        old,
        Effect::If {
            cond: became(n),
            then: Box::new(Effect::Reflexive {
                body: Box::new(body),
            }),
            otherwise: Box::new(Effect::Noop),
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "when its power becomes N this way, [reflexive]", priority: 50, apply: power_becomes } }
