//! "Each opponent loses 2 life for each spell or ability that ... this turn": a life amount
//! that's a multiple of a number of selected things, said either as "N life for each [thing]" or as "X life,
//! where X is N times the number of [things]" (both wordings are printed).

use super::*;

impl Renderer<'_> {
    /// `lose`/`gain` and the amount `n`, with both wordings when `n` is a positive multiple
    /// of a number of things other than a plain count; `None` otherwise.
    pub(crate) fn life_for_each(&mut self, verb: &str, n: &Value) -> Option<String> {
        let Value::Mul(a, b) = n else {
            return None;
        };
        // A number of things selected ("the number of spells ... this turn"), not a plain
        // count (said "for each" already) or another number.
        if !matches!(a.as_ref(), Value::Const(k) if *k > 1)
            || !matches!(b.as_ref(), Value::CountSel(_))
        {
            return None;
        }
        let (k, thing) = self.per_each(n)?;
        if thing.contains(['{', '|', '}']) {
            return None;
        }
        let (x, w) = self.amount(n);
        let w = w.unwrap_or_default();
        if w.contains(['{', '|', '}']) {
            return None;
        }
        Some(format!(
            "{verb} {{alt:{k} life for each {}|{x} life{w}}}",
            super::singular(&thing)
        ))
    }
}
