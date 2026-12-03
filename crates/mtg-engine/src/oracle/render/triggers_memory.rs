//! Conditions and other terms of the abilities compiled by work item
//! compile-manual-triggers-memory (formerly hand-written): "if it wasn't put onto the
//! battlefield with this ability" (`oracle/patterns/with_this_ability.rs`), ...

use super::*;

impl Renderer<'_> {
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
