//! "When its power becomes 20 this way, it deals 20 damage to any target." after an
//! instruction changing the object's power (`oracle/patterns/power_becomes_this_way.rs`).

use super::*;
use crate::oracle::patterns::power_becomes_this_way::{became, POWER_BEFORE};

impl Renderer<'_> {
    /// [power noted, instruction, if it became N: reflexive ability]: the text and how
    /// many instructions it covers.
    pub(crate) fn power_becomes(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::StoreValue { var, .. }, inst, Effect::If {
            cond,
            then,
            otherwise,
        }, ..] = v
        else {
            return None;
        };
        if *var != POWER_BEFORE || !matches!(otherwise.as_ref(), Effect::Noop) {
            return None;
        }
        let Effect::Reflexive { body } = then.as_ref() else {
            return None;
        };
        let n = match cond {
            Condition::And(c) => match c.first() {
                Some(Condition::Compare(_, Cmp::Eq, Value::Const(n))) => *n,
                _ => return None,
            },
            _ => return None,
        };
        if format!("{:?}", became(n)) != format!("{cond:?}") {
            return None;
        }
        let first = self.effect(inst);
        let b = self.reflexive_body(body);
        Some((
            format!(
                "{first}. When its power becomes {n} this way, {}",
                effects::lower_first(&b)
            ),
            3,
        ))
    }
}
