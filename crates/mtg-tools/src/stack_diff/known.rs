//! Disagreements a registered reading explains, counted apart (none yet).

use super::Outcome;
use serde_json::Value as J;

/// Moves the mismatches of `out` a registered reading explains to `out.known`.
pub fn explain(_rec: &J, _out: &mut Outcome) {}
