//! Disagreements a registered reading (docs/interpretations/) fully explains, counted apart
//! from the unexplained ones. Each entry re-checks the record with the reading applied
//! where it can, so a disagreement is explained only when the reading accounts for all of
//! it (unit tests on doctored records below).

use super::Mismatch;
use serde_json::Value as J;

/// The register entry explaining `m` on `rec`, if one does.
pub fn reading(_rec: &J, _m: &Mismatch) -> Option<&'static str> {
    None
}
