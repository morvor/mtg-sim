//! Disagreements counted apart: those a registered reading explains, and those a reference
//! bug written up in `docs/agents/reports/nversion-stack-2-refbugs.md` explains (until the
//! clean-room fix lands; each is matched narrowly, so anything else still disagrees).

use super::Outcome;
use serde_json::Value as J;

/// Reference bug 1: a modal triggered ability that may choose no mode ("choose up to one")
/// with no mode it could choose is removed from the stack (CR 700.2b: "If no mode is chosen,
/// the ability is removed from the stack."); the reference keeps it with no mode.
pub const REFBUG_NO_MODE_TRIGGER: &str = "reference bug 1 (700.2b: no mode chosen)";

/// Moves the mismatches of `out` a registered reading or a written-up reference bug
/// explains to `out.known`.
pub fn explain(rec: &J, out: &mut Outcome) {
    let item = &rec["item"];
    let no_mode_trigger = rec["kind"] == "announce"
        && rec["ok"] == false
        && item["kind"] == "triggered"
        && item["modal"]["modes"].as_u64().unwrap_or(0) > 0
        && item["modal"]["min"] == 0
        && rec["engine"]["available_modes"]
            .as_array()
            .is_some_and(|v| v.is_empty());
    let mut keep = Vec::new();
    for m in std::mem::take(&mut out.mismatches) {
        if no_mode_trigger && m.check == "no legal choice" {
            out.known.push((m, REFBUG_NO_MODE_TRIGGER));
        } else {
            keep.push(m);
        }
    }
    out.mismatches = keep;
}
