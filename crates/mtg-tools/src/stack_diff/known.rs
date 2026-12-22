//! Disagreements counted apart: those a registered reading explains. Each is matched
//! narrowly, by re-deriving what the explanation predicts, so anything else still
//! disagrees. (The three reference bugs of `docs/agents/reports/nversion-stack-2-refbugs.md`
//! were counted here until the clean-room fixes landed, commit 1f21c7a0: they now agree.)

use super::model::*;
use super::{Mismatch, Outcome};
use mtg_stack_ref::*;
use serde_json::Value as J;

/// The decided register entry: a relation among one instance's targets is checked against
/// a target that left its zone, by its last known information (the reference ignores it,
/// its reading 1).
pub const READING_LKI_RELATION: &str = "dependent-target-checked-against-an-illegal-target";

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

/// Moves the mismatches of `out` a registered reading explains to `out.known`.
pub fn explain(rec: &J, out: &mut Outcome) {
    if out.mismatches.is_empty() {
        return;
    }
    let kind = rec["kind"].as_str().unwrap_or("");
    let lki_ok = kind == "resolve"
        && lki_relation_legal(rec).is_some_and(|(legal, resolves)| {
            engine_legal(rec) == legal
                && (rec["engine"]["resolved"].is_null()
                    || (rec["engine"]["resolved"] == true) == resolves)
        });
    let mut keep: Vec<Mismatch> = Vec::new();
    for m in std::mem::take(&mut out.mismatches) {
        let why = if lki_ok && (m.check == "legal on resolution" || m.check == "resolved") {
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
    use super::explain;

    fn outcome(rec: &J) -> Outcome {
        let mut out = compare_record(rec);
        explain(rec, &mut out);
        out
    }

    /// The last-known-information reading explains Chaos Mutation's resolution only while
    /// the target that left had the other one's controller; doctored, it doesn't.
    #[test]
    fn lki_relation_is_matched_narrowly() {
        let recs =
            records_of("Chaos Mutation: one target gone, the other now under its last controller");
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

    /// Dennick's "Cards in graveyards can't be the targets of spells or abilities" is the
    /// reference's zone ban on Dennick, and the two agree; without it they don't (so the
    /// zone ban is what the comparison reads).
    #[test]
    fn graveyard_bans_are_zone_bans_of_the_permanent() {
        let recs = records_of("Dennick, Pious Apprentice stops Raise Dead");
        let rec = recs
            .iter()
            .find(|r| r["kind"] == "announce" && r["item"]["name"] == "Raise Dead")
            .expect("its announcement")
            .clone();
        let dennick = rec["board"]["objects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|o| o["name"] == "Dennick, Pious Apprentice")
            .expect("Dennick on the board");
        assert_eq!(dennick["zone"], "battlefield");
        assert_eq!(
            dennick["zone_bans"],
            json!([{"zone": "graveyard", "q": ["all"], "spells": true, "abilities": true}])
        );
        let out = outcome(&rec);
        assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
        assert!(out.known.is_empty(), "{:?}", out.known);
        assert!(out.checks.get("candidates").is_some_and(|n| *n > 0));
        let mut doctored = rec.clone();
        for o in doctored["board"]["objects"].as_array_mut().unwrap() {
            o["zone_bans"] = json!([]);
        }
        let out = outcome(&doctored);
        assert!(
            out.mismatches
                .iter()
                .any(|m| m.check.starts_with("candidates")),
            "{:?}",
            out.mismatches
        );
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
        let mut rec = recs.iter().find(|r| r["kind"] == "change").unwrap().clone();
        assert!(compare_record(&rec).mismatches.is_empty());
        // The spell's own target kept as its "new" target.
        rec["engine"]["after"] = rec["chosen"][0]["targets"].clone();
        rec["engine"]["changed"] = json!(true);
        let m = compare_record(&rec).mismatches;
        assert!(m.iter().any(|m| m.check == "change made"), "{m:?}");
    }

    /// A triggered ability whose controller chose no mode is compared as such (CR 700.2b):
    /// the reference removes Ravager Wurm's "choose up to one" trigger announced with no
    /// mode, and refuses the same announcement for a "choose one" trigger.
    #[test]
    fn no_mode_chosen_is_checked() {
        let recs = records_of("Ravager Wurm: choose neither mode");
        let mut rec = recs
            .iter()
            .find(|r| r["kind"] == "announce" && r["item"]["kind"] == "triggered")
            .unwrap()
            .clone();
        assert_eq!(rec["ok"], false);
        assert_eq!(rec["engine"]["picked_modes"], json!([]));
        let out = compare_record(&rec);
        assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
        assert_eq!(out.checks.get("no mode chosen"), Some(&1));
        rec["item"]["modal"]["min"] = json!(1);
        let m = compare_record(&rec).mismatches;
        assert!(m.iter().any(|m| m.check == "no mode chosen"), "{m:?}");
    }
}
