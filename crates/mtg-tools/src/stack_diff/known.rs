//! Disagreements counted apart: those a registered reading explains, and those a reference
//! bug written up in `docs/agents/reports/nversion-stack-2-refbugs.md` explains (until the
//! clean-room fix lands). Each is matched narrowly, by re-deriving what the explanation
//! predicts, so anything else still disagrees.

use super::model::*;
use super::{Mismatch, Outcome};
use mtg_stack_ref::*;
use serde_json::Value as J;
use std::collections::BTreeSet;

/// Reference bug 1: a modal triggered ability that may choose no mode ("choose up to one")
/// is removed from the stack when no mode is chosen (CR 700.2b); the reference keeps it.
pub const REFBUG_NO_MODE_TRIGGER: &str = "reference bug 1 (700.2b: no mode chosen)";
/// Reference bug 2: a legal choice of targets for a divided amount gives each target at
/// least 1 (601.2d), so there can't be more targets than the amount; the reference's
/// `has_legal_choice` doesn't count the division.
pub const REFBUG_DIVISION_COUNT: &str = "reference bug 2 (601.2d: more targets than the amount)";
/// Reference bug 3: "can't be the target" abilities that apply to cards in graveyards
/// (Dennick, Pious Apprentice) are ignored by the reference outside the battlefield.
pub const REFBUG_GRAVEYARD_BANS: &str = "reference bug 3 (bans on cards in graveyards)";
/// The decided register entry: a relation among one instance's targets is checked against
/// a target that left its zone, by its last known information (the reference ignores it,
/// its reading 1).
pub const READING_LKI_RELATION: &str = "dependent-target-checked-against-an-illegal-target";

fn parse_set(s: &str) -> BTreeSet<String> {
    s.trim_matches(|c| c == '{' || c == '}')
        .split(", ")
        .filter(|x| !x.is_empty())
        .map(String::from)
        .collect()
}

/// Engine ids ("o12") of live objects off the battlefield with "can't be the target" bans.
fn banned_off_battlefield(rec: &J) -> BTreeSet<String> {
    rec["board"]["objects"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|o| {
            o["exists"] != false
                && o["zone"] != "battlefield"
                && o["bans"].as_array().is_some_and(|b| !b.is_empty())
        })
        .map(|o| format!("o{}", o["id"]))
        .collect()
}

/// Reading `dependent-target-checked-against-an-illegal-target` applied to the reference's
/// legality on resolution: a relation among one instance's targets also counts a target
/// that left its zone, by its last known information; a failing pair makes the target still
/// there illegal too. `None` when no relation involves a target that left.
fn lki_relation_legal(rec: &J) -> Option<(Vec<Vec<bool>>, bool)> {
    let mut built = board(rec, true).ok()?;
    let chosen = chosen(&built, &rec["chosen"]).ok()?;
    let id = set_item(&mut built, rec, chosen.clone(), true).ok()?;
    let g = &built.game;
    let mut legal = g.legal_now(id);
    let def = &g.item(id).def;
    let mut any_gone = false;
    for (i, c) in chosen.iter().enumerate() {
        let Some(rel) = &def.slots[c.slot].relation else {
            continue;
        };
        let objs: Vec<(usize, &Object)> = c
            .targets
            .iter()
            .enumerate()
            .filter_map(|(j, t)| match t {
                TargetRef::Object(o) => Some((j, g.obj(*o))),
                _ => None,
            })
            .collect();
        for (a, (ja, oa)) in objs.iter().enumerate() {
            for (jb, ob) in objs.iter().skip(a + 1) {
                if oa.exists && ob.exists {
                    continue;
                }
                any_gone = true;
                let fails = match rel {
                    Relation::DifferentControllers => oa.controller == ob.controller,
                    Relation::ShareCardType => {
                        !oa.chars.types.iter().any(|t| ob.chars.types.contains(t))
                    }
                };
                if fails {
                    legal[i][*ja] = false;
                    legal[i][*jb] = false;
                }
            }
        }
    }
    if !any_gone {
        return None;
    }
    let targeted = chosen.iter().any(|c| !c.targets.is_empty());
    let resolves = !targeted || legal.iter().flatten().any(|b| *b);
    Some((legal, resolves))
}

fn engine_legal(rec: &J) -> Vec<Vec<bool>> {
    rec["engine"]["legal"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            v.as_array()
                .into_iter()
                .flatten()
                .map(|b| *b == true)
                .collect()
        })
        .collect()
}

/// Moves the mismatches of `out` a registered reading or a written-up reference bug
/// explains to `out.known`.
pub fn explain(rec: &J, out: &mut Outcome) {
    if out.mismatches.is_empty() {
        return;
    }
    let item = &rec["item"];
    let kind = rec["kind"].as_str().unwrap_or("");
    let no_mode_trigger = kind == "announce"
        && rec["ok"] == false
        && item["kind"] == "triggered"
        && item["modal"]["modes"].as_u64().unwrap_or(0) > 0
        && item["modal"]["min"] == 0;
    let division_count = kind == "announce"
        && item["slots"].as_array().into_iter().flatten().any(|s| {
            s["divided"]
                .as_i64()
                .is_some_and(|d| s["min"].as_i64().unwrap_or(0) > d)
        });
    let banned = banned_off_battlefield(rec);
    let lki_ok = kind == "resolve"
        && lki_relation_legal(rec).is_some_and(|(legal, resolves)| {
            engine_legal(rec) == legal
                && (rec["engine"]["resolved"].is_null()
                    || (rec["engine"]["resolved"] == true) == resolves)
        });
    let banned_only = |m: &Mismatch| {
        !banned.is_empty() && m.check.starts_with("candidates") && {
            let e = parse_set(&m.engine);
            let r = parse_set(&m.reference);
            e.is_subset(&r) && r.difference(&e).all(|x| banned.contains(x))
        }
    };
    // Every difference in the legal targets is such a card: then so is the difference in
    // whether a legal choice exists.
    let all_banned = out
        .mismatches
        .iter()
        .any(|m| m.check.starts_with("candidates"))
        && out
            .mismatches
            .iter()
            .filter(|m| m.check.starts_with("candidates"))
            .all(banned_only);
    let mut keep: Vec<Mismatch> = Vec::new();
    for m in std::mem::take(&mut out.mismatches) {
        let banned_candidates = banned_only(&m);
        let banned_choice = all_banned
            && (m.check == "no legal choice" || m.check == "targets possible");
        let why = if no_mode_trigger && m.check == "no legal choice" {
            Some(REFBUG_NO_MODE_TRIGGER)
        } else if division_count
            && (m.check == "no legal choice" || m.check == "targets possible")
        {
            Some(REFBUG_DIVISION_COUNT)
        } else if banned_candidates || banned_choice {
            Some(REFBUG_GRAVEYARD_BANS)
        } else if lki_ok && (m.check == "legal on resolution" || m.check == "resolved") {
            Some(READING_LKI_RELATION)
        } else {
            None
        };
        match why {
            Some(w) => out.known.push((m, w)),
            None => keep.push(m),
        }
    }
    out.mismatches = keep;
}

#[cfg(test)]
mod tests {
    use super::super::scenarios::records_of;
    use super::super::*;
    use super::{explain, REFBUG_GRAVEYARD_BANS};

    fn outcome(rec: &J) -> Outcome {
        let mut out = compare_record(rec);
        explain(rec, &mut out);
        out
    }

    /// The last-known-information reading explains Chaos Mutation's resolution only while
    /// the target that left had the other one's controller; doctored, it doesn't.
    #[test]
    fn lki_relation_is_matched_narrowly() {
        let recs = records_of(
            "Chaos Mutation: one target gone, the other now under its last controller",
        );
        let rec = recs
            .iter()
            .find(|r| r["kind"] == "resolve" && r["item"]["name"] == "Chaos Mutation")
            .expect("its resolution")
            .clone();
        let out = outcome(&rec);
        assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
        assert_eq!(out.known.len(), 2);
        // The creature that left last had another controller: the reading no longer
        // predicts the engine's verdict.
        let mut doctored = rec.clone();
        for o in doctored["board"]["objects"].as_array_mut().unwrap() {
            if o["exists"] == false && o["types"][0] == "creature" {
                o["controller"] = json!(0);
            }
        }
        let out = outcome(&doctored);
        assert!(!out.mismatches.is_empty());
    }

    /// Reference bug 3 explains only differences made of cards in graveyards with bans.
    #[test]
    fn graveyard_bans_are_matched_narrowly() {
        let recs = records_of("Dennick, Pious Apprentice stops Raise Dead");
        let rec = recs
            .iter()
            .find(|r| r["kind"] == "announce" && r["item"]["name"] == "Raise Dead")
            .expect("its announcement")
            .clone();
        let out = outcome(&rec);
        assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
        assert!(out.known.iter().all(|(_, w)| *w == REFBUG_GRAVEYARD_BANS));
        let mut doctored = rec.clone();
        for o in doctored["board"]["objects"].as_array_mut().unwrap() {
            o["bans"] = json!([]);
        }
        let out = outcome(&doctored);
        assert!(!out.mismatches.is_empty());
    }
}

#[cfg(test)]
mod doctored {
    use super::super::scenarios::records_of;
    use super::super::*;

    /// Each check sees a doctored engine verdict: a legal target left out, a target found
    /// legal on resolution that isn't, a change the reference wouldn't allow.
    #[test]
    fn the_checks_see_doctored_engine_verdicts() {
        let recs = records_of("Hexproof, shroud, protection and bans");
        let mut rec = recs
            .iter()
            .find(|r| r["kind"] == "announce" && r["item"]["name"] == "Doom Blade")
            .unwrap()
            .clone();
        assert!(compare_record(&rec).mismatches.is_empty());
        rec["engine"]["candidates"][0]["targets"]
            .as_array_mut()
            .unwrap()
            .pop();
        let m = compare_record(&rec).mismatches;
        assert!(m.iter().any(|m| m.check.starts_with("candidates")), "{m:?}");

        let recs = records_of("Sorin's Thirst with an illegal target");
        let mut rec = recs
            .iter()
            .find(|r| r["kind"] == "resolve" && r["item"]["name"] == "Sorin's Thirst")
            .unwrap()
            .clone();
        assert!(compare_record(&rec).mismatches.is_empty());
        rec["engine"]["legal"] = json!([[true]]);
        rec["engine"]["resolved"] = json!(true);
        let m = compare_record(&rec).mismatches;
        assert_eq!(m.len(), 2, "{m:?}");

        let recs = records_of("Deflection: a spell with a single target");
        let mut rec = recs
            .iter()
            .find(|r| r["kind"] == "change")
            .unwrap()
            .clone();
        assert!(compare_record(&rec).mismatches.is_empty());
        // The spell's own target kept as its "new" target.
        rec["engine"]["after"] = rec["chosen"][0]["targets"].clone();
        rec["engine"]["changed"] = json!(true);
        let m = compare_record(&rec).mismatches;
        assert!(m.iter().any(|m| m.check == "change made"), "{m:?}");
    }
}
