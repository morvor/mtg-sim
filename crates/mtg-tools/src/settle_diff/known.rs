//! Disagreements a registered reading or a named harness limitation explains.
//!
//! Each explanation recognizes a disagreement by its exact shape and moves it from
//! `Outcome::mismatches` to `Outcome::known` with the register id (or harness-limit name).

use super::Outcome;
use serde_json::Value as J;

/// Moves the disagreements of `out` that a registered reading or a named harness
/// limitation explains to `out.known`.
pub fn explain(rec: &J, out: &mut Outcome) {
    let _ = rec;
    let _ = out;
}
