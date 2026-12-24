//! Disagreements a registered reading (docs/interpretations/) fully explains, counted apart
//! from the unexplained ones. A reading here re-runs the reference with the reading applied,
//! so a disagreement is explained only when the reading accounts for all of it.
//!
//! There are none at present: the engine and the reference read costs the same way. (Earlier
//! ones, with their re-runs and unit tests on doctored records, are in this file's history:
//! Trinisphere counting a Phyrexian symbol paid with life, and a colored reduction taking
//! one.)

use super::Mismatch;
use serde_json::Value as J;

/// The register entry explaining `m` on `rec`, if one does.
pub fn reading(_rec: &J, _m: &Mismatch) -> Option<&'static str> {
    None
}
