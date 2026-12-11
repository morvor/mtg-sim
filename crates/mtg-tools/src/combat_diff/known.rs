//! Disagreements a registered reading of the engine (docs/interpretations/combat.md) or a
//! named harness limitation explains. Each is recognized by its exact shape, so that a new
//! disagreement of another shape on the same board still counts as unexplained.

use super::Mismatch;
use mtg_combat_ref::State;
use serde_json::Value as J;

/// The register id (or harness limitation) explaining the disagreement, if any.
pub fn reading(rec: &J, state: &State, m: &Mismatch) -> Option<&'static str> {
    let _ = (rec, state, m);
    None
}
