//! Conditions and other terms of the abilities compiled by work item
//! compile-manual-triggers-memory (formerly hand-written): "if it wasn't put onto the
//! battlefield with this ability" (`oracle/patterns/with_this_ability.rs`), "while you're
//! activating a craft ability" (`oracle/patterns/while_activating_craft.rs`), ...

use super::*;

impl Renderer<'_> {
    /// The trigger event, if it's one this module words: (subject, verb phrase).
    pub(crate) fn triggers_memory_event(&mut self, t: &TriggerCond) -> Option<(String, String)> {
        let TriggerCond::Where { trigger, cond } = t else {
            return None;
        };
        // "When ~ is exiled from the battlefield while you're activating a craft ability"
        // (`oracle/patterns/while_activating_craft.rs`).
        if matches!(cond, Condition::Custom(n)
            if n == crate::oracle::patterns::while_activating_craft::ACTIVATING_CRAFT)
        {
            let e = self.trigger_text(trigger);
            let e = e
                .strip_prefix("whenever ")
                .or_else(|| e.strip_prefix("when "))
                .unwrap_or(&e);
            let e = e.replace(" is put into exile from ", " is exiled from ");
            return Some((
                String::new(),
                format!("{e} while you're activating a craft ability"),
            ));
        }
        None
    }

    /// The condition, if it's one this module words.
    pub(crate) fn triggers_memory_condition(&mut self, c: &Condition) -> Option<String> {
        let key = format!("{c:?}");
        if key
            == format!(
                "{:?}",
                crate::oracle::patterns::with_this_ability::not_put_with_this_ability()
            )
        {
            return Some("it wasn't put onto the battlefield with this ability".into());
        }
        None
    }
}
