//! Disagreements a registered reading or a named harness limitation explains.
//!
//! Each explanation recognizes a disagreement by its exact shape and moves it from
//! `Outcome::mismatches` to `Outcome::known` with the register id (or the harness limit's
//! name). `--show-known` prints them.

use super::{Mismatch, Outcome};
use serde_json::Value as J;

/// A replacement effect moved a permanent elsewhere than its owner's graveyard (Rest in
/// Peace, "if it would die, exile it instead", umbra armor): the reference models no
/// replacement effect on zone changes other than regeneration (README "Not covered").
pub const ZONE_REPLACEMENT: &str =
    "harness: a replacement effect on the zone change (not modelled by the reference)";

fn strings(v: &J) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(String::from))
        .collect()
}

/// Strips the destination (and the cause, which a replacement turns into another event)
/// from a move.
fn without_destination(a: &str) -> String {
    if let Some(rest) = a.strip_prefix("move ") {
        let obj = rest.split(' ').next().unwrap_or("");
        return format!("move {obj}");
    }
    a.to_string()
}

fn zone_replacements_in(rec: &J) -> bool {
    rec["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|s| s["state"]["zone_replacements"] == true)
}

fn zone_replacement_explains(m: &Mismatch) -> bool {
    match m.field.as_str() {
        "actions" => {
            let mut e: Vec<String> = strings(&m.engine)
                .iter()
                .map(|a| without_destination(a))
                .collect();
            let mut r: Vec<String> = strings(&m.reference)
                .iter()
                .map(|a| without_destination(a))
                .collect();
            e.sort();
            r.sort();
            e == r
        }
        // The final zone differs only for objects a replacement moved elsewhere: the
        // engine's zone is not a graveyard, the reference's is.
        "final zones" => m.engine.as_object().is_some_and(|e| {
            e.iter().all(|(k, z)| {
                z != "graveyard" && m.reference.get(k).is_some_and(|r| r == "graveyard")
            })
        }),
        _ => false,
    }
}

/// Umbra armor (CR 702.89a) replaced a destruction: the reference models no replacement
/// effect but regeneration.
pub const UMBRA_ARMOR: &str =
    "harness: umbra armor replaced a destruction (not modelled by the reference)";

fn flag_in(rec: &J, key: &str) -> bool {
    rec["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|s| s["state"][key] == true)
}

/// Whether the engine moved a permanent a state-based action put into a graveyard
/// somewhere else (a replacement effect did): the triggers the reference finds for it
/// "dying" then don't happen in the engine.
fn redirected(rec: &J) -> bool {
    rec["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|s| s["at"] == "check")
        .flat_map(|s| s["actions"].as_array().cloned().unwrap_or_default())
        .any(|a| {
            a["a"] == "move"
                && a["from"] == "battlefield"
                && a["to"] != "graveyard"
                && ["destroy", "state_based", "sacrifice"].contains(&a["cause"].as_str().unwrap_or(""))
        })
}

/// The engine's list is the reference's less some entries.
fn engine_subset(m: &Mismatch) -> bool {
    let e = m.engine.as_array().cloned().unwrap_or_default();
    let mut r = m.reference.as_array().cloned().unwrap_or_default();
    for x in &e {
        match r.iter().position(|y| y == x) {
            Some(i) => {
                r.remove(i);
            }
            None => return false,
        }
    }
    true
}

/// Moves the disagreements of `out` that a registered reading or a named harness
/// limitation explains to `out.known`.
pub fn explain(rec: &J, out: &mut Outcome) {
    let zr = zone_replacements_in(rec);
    let redirect = zr && redirected(rec);
    let umbra = flag_in(rec, "umbra_armor");
    let ms = std::mem::take(&mut out.mismatches);
    for m in ms {
        let why: Option<&'static str> = if zr && zone_replacement_explains(&m) {
            Some(ZONE_REPLACEMENT)
        } else if redirect
            && matches!(m.field.as_str(), "triggered" | "stack order")
            && engine_subset(&m)
        {
            Some(ZONE_REPLACEMENT)
        } else if umbra
            && matches!(
                m.field.as_str(),
                "actions" | "triggered" | "stack order" | "final zones"
            )
        {
            Some(UMBRA_ARMOR)
        } else {
            None
        };
        match why {
            Some(w) => out.known.push((m, w)),
            None => out.mismatches.push(m),
        }
    }
}
