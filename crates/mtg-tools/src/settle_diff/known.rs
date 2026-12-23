//! Disagreements a registered reading or a named harness limitation explains.
//!
//! Each explanation recognizes a disagreement by its exact shape and moves it from
//! `Outcome::mismatches` to `Outcome::known` with the register id (or the harness limit's
//! name). `--show-known` prints them.

use super::{Mismatch, Outcome};
use serde_json::Value as J;
use std::collections::BTreeSet;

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

/// The destination of a move (`move <obj> <cause> -> <zone>`).
fn destination(a: &str) -> Option<&str> {
    a.strip_prefix("move ")?.rsplit_once(" -> ").map(|(_, z)| z)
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
            // The same objects moved, and each move that differs went elsewhere in the
            // engine than the reference's graveyard: a replacement changed where it went
            // (not only the cause with the same destination, which would be a real
            // difference of rule, e.g. destroyed against put into a graveyard).
            let (ea, ra) = (strings(&m.engine), strings(&m.reference));
            e == r
                && ea.iter().filter(|a| !ra.contains(a)).all(|a| {
                    destination(a).is_some_and(|z| z != "graveyard")
                        && ra.iter().any(|b| {
                            without_destination(b) == without_destination(a)
                                && destination(b) == Some("graveyard")
                        })
                })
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
                && a["to"] != "nowhere"
                && ["destroy", "state_based", "sacrifice", "other"]
                    .contains(&a["cause"].as_str().unwrap_or(""))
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

/// The reference removes (and logs) the +1/+1 and -1/-1 counters of a permanent that 704.5q
/// or 704.5r applies to even when the same check puts that permanent into a graveyard
/// (its reading 18); the engine leaves them with the permanent, whose counters cease to
/// exist with it (CR 122.2, 400.7). Nothing observes the difference: last known
/// information is from before the check either way (704.8), and no in-scope card triggers
/// on counters removed from another permanent (Cloudsculpt Armorer is digital-only).
pub const COUNTERS_ON_LEAVING: &str =
    "harness: counters removed from a permanent leaving in the same check (unobservable)";

/// The reference gives a sector (704.5u) to a permanent with no sector that the same check
/// puts into a graveyard; the engine doesn't. The designation leaves with it (it's a new
/// object, 400.7) and last known information is from before the check (704.8), so nothing
/// observes it.
pub const SECTOR_ON_LEAVING: &str =
    "harness: a sector chosen for a permanent leaving in the same check (unobservable)";

/// The register entry the engine's reading of an Aura Equipment or a Fortification
/// Equipment follows (legal as each attachment subtype; an Aura Equipment illegal only as
/// an Equipment becomes unattached first); the reference follows the Aura rules only for an
/// Aura Equipment and takes either subtype for a Fortification Equipment.
pub const AURA_EQUIPMENT: &str = "aura-equipment-legal-as-each-subtype";

/// The reference's actions are the engine's plus actions of kind `kind` ("counters",
/// "sector") about permanents the same check moves.
fn extra_on_leaving(m: &Mismatch, kind: &str) -> bool {
    if m.field != "actions" {
        return false;
    }
    let e = strings(&m.engine);
    let r = strings(&m.reference);
    let moved: Vec<String> = r
        .iter()
        .filter_map(|a| a.strip_prefix("move ").and_then(|x| x.split(' ').next()))
        .map(String::from)
        .collect();
    let extra: Vec<&String> = r.iter().filter(|a| !e.contains(a)).collect();
    let prefix = format!("{kind} ");
    e.iter().all(|a| r.contains(a))
        && !extra.is_empty()
        && extra.iter().all(|a| {
            a.strip_prefix(&prefix)
                .and_then(|x| x.split(' ').next())
                .is_some_and(|id| moved.iter().any(|m| m == id))
        })
}

/// Permanents with two or more attachment subtypes (Aura, Equipment, Fortification) in any
/// of the record's states.
fn multi_attachment_ids(rec: &J) -> Vec<String> {
    let mut v = Vec::new();
    for st in rec["steps"].as_array().into_iter().flatten() {
        for o in st["state"]["objects"].as_array().into_iter().flatten() {
            let subs = strings(&o["subtypes"]);
            let n = ["Aura", "Equipment", "Fortification"]
                .iter()
                .filter(|k| subs.iter().any(|s| s == *k))
                .count();
            if n >= 2 {
                v.push(super::s(&o["id"]));
            }
        }
    }
    v
}

/// Objects attached to something, or with something attached to them, and cards in
/// graveyards, in any of the record's states: what umbra armor (the Aura destroyed instead of
/// what it enchants) and the other destruction replacements (an Emergence Aura sacrificed
/// instead of its land, which returns a land card from a graveyard) move instead.
fn replacement_ids(rec: &J) -> Vec<String> {
    let mut v = std::collections::BTreeSet::new();
    for st in rec["steps"].as_array().into_iter().flatten() {
        for o in st["state"]["objects"].as_array().into_iter().flatten() {
            if let Some(host) = o["attached_to"].get("object") {
                v.insert(super::s(&o["id"]));
                v.insert(super::s(host));
            }
            if o["zone"] == "graveyard" {
                v.insert(super::s(&o["id"]));
            }
        }
    }
    v.into_iter().collect()
}

/// An "actions" or "final zones" difference made only of moves (or final zones) of `ids`,
/// and of unattachments of them: the reference moves the creature the replacement kept on
/// the battlefield, and what was attached to it becomes unattached as it leaves (CR 701.3d)
/// — the Aura the engine destroyed or sacrificed instead.
fn moves_only_about(m: &Mismatch, ids: &[String]) -> bool {
    match m.field.as_str() {
        "actions" => {
            let e = strings(&m.engine);
            let r = strings(&m.reference);
            let diff: Vec<&String> = e
                .iter()
                .filter(|a| !r.contains(a))
                .chain(r.iter().filter(|a| !e.contains(a)))
                .collect();
            diff.iter().any(|a| a.starts_with("move "))
                && diff.iter().all(|a| {
                    (a.starts_with("move ") || a.starts_with("unattach "))
                        && a.split(' ')
                            .nth(1)
                            .is_some_and(|x| ids.iter().any(|i| i == x))
                })
        }
        "final zones" => m
            .engine
            .as_object()
            .is_some_and(|o| !o.is_empty() && o.keys().all(|k| ids.contains(k))),
        _ => false,
    }
}

/// One check both replaced a destruction (umbra armor, an Emergence Aura) and changed where
/// another permanent went (Kalitas's exile): neither explanation covers the difference by
/// itself. Without the moves whose only difference is that a replacement on the zone change
/// sent them elsewhere than the reference's graveyard (at least one, matched as
/// [`zone_replacement_explains`] matches them, and about none of `ids`), what is left must be
/// what the replaced destruction explains.
fn both_replacements_explain(m: &Mismatch, ids: &[String]) -> bool {
    let about_ids = |a: &str| {
        a.split(' ')
            .nth(1)
            .is_some_and(|x| ids.iter().any(|i| i == x))
    };
    let rest = match m.field.as_str() {
        "actions" => {
            let (mut e, mut r) = (strings(&m.engine), strings(&m.reference));
            let redirected: Vec<(String, String)> = e
                .iter()
                .filter(|a| !about_ids(a) && destination(a).is_some_and(|z| z != "graveyard"))
                .filter_map(|a| {
                    let b = r.iter().find(|b| {
                        without_destination(b) == without_destination(a)
                            && destination(b) == Some("graveyard")
                    })?;
                    Some((a.clone(), b.clone()))
                })
                .collect();
            if redirected.is_empty() {
                return false;
            }
            e.retain(|a| !redirected.iter().any(|(x, _)| x == a));
            r.retain(|b| !redirected.iter().any(|(_, y)| y == b));
            Mismatch {
                engine: e.into(),
                reference: r.into(),
                ..m.clone()
            }
        }
        "final zones" => {
            let Some(e) = m.engine.as_object() else {
                return false;
            };
            let mut rest = e.clone();
            rest.retain(|k, z| {
                ids.contains(k)
                    || z == "graveyard"
                    || m.reference.get(k).is_none_or(|r| r != "graveyard")
            });
            if rest.len() == e.len() {
                return false;
            }
            Mismatch {
                engine: J::Object(rest),
                ..m.clone()
            }
        }
        _ => return false,
    };
    moves_only_about(&rest, ids)
}

/// Every difference is about one of `ids`.
fn only_about(m: &Mismatch, ids: &[String]) -> bool {
    match m.field.as_str() {
        "actions" => {
            let e = strings(&m.engine);
            let r = strings(&m.reference);
            e.iter()
                .filter(|a| !r.contains(a))
                .chain(r.iter().filter(|a| !e.contains(a)))
                .all(|a| {
                    a.split(' ')
                        .nth(1)
                        .is_some_and(|x| ids.iter().any(|i| i == x))
                })
        }
        "final zones" => m
            .engine
            .as_object()
            .is_some_and(|o| o.keys().all(|k| ids.contains(k))),
        _ => false,
    }
}

/// The reference's actions are the engine's plus counter removals from permanents the same
/// check moves.
fn counters_on_leaving_explains(m: &Mismatch) -> bool {
    extra_on_leaving(m, "counters")
}

/// Lich's Mirror's ruling lets the controller of a creature dying in the check that its
/// replacement applies to put it into the library or the graveyard; the reference always
/// takes the graveyard (README "Not covered"), the engine asks.
pub const LICHS_MIRROR_CHOICE: &str =
    "harness: Lich's Mirror's graveyard-or-library choice (not a decision of the reference)";

/// Whether a state of the loop has a loss replacement that shuffles permanents into the
/// library (Lich's Mirror).
fn lose_replacement_in(rec: &J) -> bool {
    rec["steps"].as_array().into_iter().flatten().any(|s| {
        s["state"]["objects"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|o| {
                let st = o["statics"].to_string();
                st.contains("lose_replacement")
                    || (st.contains("loss_replacement") && st.contains("shuffle_into_library"))
            })
    })
}

/// Exquisite Archangel's ruling (2017-02-09): "If Exquisite Archangel is dealt lethal damage
/// at the same time that you're dealt damage that brings your life total to 0 or less, its
/// effect applies and your life total becomes equal to your starting life total. You choose
/// whether Exquisite Archangel is moved to exile or to your graveyard." The engine asks; the
/// reference always takes the graveyard (its README, "Not covered", and reading 31).
pub const EXILE_SOURCE_CHOICE: &str =
    "harness: a loss replacement's \"exile this\" or the graveyard (Exquisite Archangel's choice, not a decision of the reference)";

/// The sources of loss replacements that exile themselves (ids as strings).
fn exiling_loss_sources(rec: &J) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for s in rec["steps"].as_array().into_iter().flatten() {
        for o in s["state"]["objects"].as_array().into_iter().flatten() {
            let st = o["statics"].to_string();
            if st.contains("loss_replacement") && st.contains("exile_source") {
                out.insert(super::s(&o["id"]));
            }
        }
    }
    out
}

/// The engine exiled one of `ids` where the reference put it into a graveyard; nothing
/// else differs.
fn exile_instead_of_graveyard(m: &Mismatch, ids: &BTreeSet<String>) -> bool {
    let obj = |a: &str| a.split(' ').nth(1).map(String::from).unwrap_or_default();
    match m.field.as_str() {
        "actions" => {
            let e = strings(&m.engine);
            let r = strings(&m.reference);
            let de: Vec<&String> = e.iter().filter(|a| !r.contains(a)).collect();
            let dr: Vec<&String> = r.iter().filter(|a| !e.contains(a)).collect();
            !de.is_empty()
                && de.len() == dr.len()
                && de
                    .iter()
                    .all(|a| a.ends_with("-> exile") && ids.contains(&obj(a)))
                && dr.iter().all(|a| {
                    a.ends_with("-> graveyard")
                        && de
                            .iter()
                            .any(|x| without_destination(x) == without_destination(a))
                })
        }
        "final zones" => m.engine.as_object().is_some_and(|e| {
            e.iter().all(|(k, z)| {
                ids.contains(k)
                    && z == "exile"
                    && m.reference.get(k).is_some_and(|r| r == "graveyard")
            })
        }),
        _ => false,
    }
}

/// The engine moved to a library what the reference put into a graveyard; nothing else
/// differs.
fn library_instead_of_graveyard(m: &Mismatch) -> bool {
    match m.field.as_str() {
        "actions" => {
            let e = strings(&m.engine);
            let r = strings(&m.reference);
            let de: Vec<&String> = e.iter().filter(|a| !r.contains(a)).collect();
            let dr: Vec<&String> = r.iter().filter(|a| !e.contains(a)).collect();
            !de.is_empty()
                && de.len() == dr.len()
                && de.iter().all(|a| a.ends_with("-> library"))
                && dr.iter().all(|a| {
                    a.ends_with("-> graveyard")
                        && de
                            .iter()
                            .any(|x| without_destination(x) == without_destination(a))
                })
        }
        "final zones" => m.engine.as_object().is_some_and(|e| {
            e.iter().all(|(k, z)| {
                z == "library" && m.reference.get(k).is_some_and(|r| r == "graveyard")
            })
        }),
        _ => false,
    }
}

/// Moves the disagreements of `out` that a registered reading or a named harness
/// limitation explains to `out.known`.
pub fn explain(rec: &J, out: &mut Outcome) {
    let zr = zone_replacements_in(rec);
    let redirect = zr && redirected(rec);
    let umbra = flag_in(rec, "umbra_armor");
    let destroy_repl = flag_in(rec, "destroy_replacements");
    let multi = multi_attachment_ids(rec);
    let lichs = lose_replacement_in(rec);
    let exiling = exiling_loss_sources(rec);
    let exiled_instead = !exiling.is_empty()
        && out
            .mismatches
            .iter()
            .any(|m| exile_instead_of_graveyard(m, &exiling));
    let repl_ids = replacement_ids(rec);
    let moves = |m: &Mismatch| matches!(m.field.as_str(), "actions" | "final zones");
    let triggers = |m: &Mismatch| matches!(m.field.as_str(), "triggered" | "stack order");
    // What a replacement demonstrably did in this loop: the differences in the abilities
    // that triggered are put down to it only then.
    let lichs_moved = lichs && out.mismatches.iter().any(library_instead_of_graveyard);
    let destruction_replaced = (destroy_repl || umbra)
        && out.mismatches.iter().any(|m| {
            moves(m)
                && (moves_only_about(m, &repl_ids)
                    || (zr && both_replacements_explain(m, &repl_ids)))
        });
    let ms = std::mem::take(&mut out.mismatches);
    for m in ms {
        let why: Option<&'static str> = if lichs
            && (library_instead_of_graveyard(&m)
                || (lichs_moved && triggers(&m) && engine_subset(&m)))
        {
            Some(LICHS_MIRROR_CHOICE)
        } else if exile_instead_of_graveyard(&m, &exiling)
            || (exiled_instead && triggers(&m) && engine_subset(&m))
        {
            Some(EXILE_SOURCE_CHOICE)
        } else if counters_on_leaving_explains(&m) {
            Some(COUNTERS_ON_LEAVING)
        } else if extra_on_leaving(&m, "sector") {
            Some(SECTOR_ON_LEAVING)
        } else if !multi.is_empty() && only_about(&m, &multi) {
            Some(AURA_EQUIPMENT)
        } else if destroy_repl
            && ((moves(&m) && moves_only_about(&m, &repl_ids))
                || (destruction_replaced && triggers(&m)))
        {
            Some(ZONE_REPLACEMENT)
        } else if zr && zone_replacement_explains(&m) {
            Some(ZONE_REPLACEMENT)
        } else if redirect && triggers(&m) && engine_subset(&m) {
            Some(ZONE_REPLACEMENT)
        } else if umbra
            && ((moves(&m) && moves_only_about(&m, &repl_ids))
                || (destruction_replaced && triggers(&m)))
        {
            Some(UMBRA_ARMOR)
        } else if zr && (umbra || destroy_repl) && both_replacements_explain(&m, &repl_ids) {
            Some(ZONE_REPLACEMENT)
        } else {
            None
        };
        match why {
            Some(w) => out.known.push((m, w)),
            None => out.mismatches.push(m),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_engine::object::Zone;
    use mtg_engine::testing::*;
    use mtg_engine::types::*;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    /// The settle loop of one check that destroys P0's Grizzly Bears, enchanted with Hyena
    /// Umbra, and P1's Hill Giant while P0 controls Kalitas, Traitor of Ghet: umbra armor
    /// destroys the Aura instead of the Bears, and Kalitas exiles the Giant (CR 614.6,
    /// 702.89a, 704.3).
    fn umbra_armor_and_kalitas() -> (J, [ObjectId; 3]) {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let aura = t.battlefield(P0, "Hyena Umbra");
        t.battlefield(P0, "Kalitas, Traitor of Ghet");
        assert!(t.g.attach(aura, Entity::Object(bears)));
        t.g.recompute();
        for id in [bears, giant] {
            t.g.objects[id.0 as usize].damage = 3;
        }
        t.g.dirty = true;
        let recs: Arc<Mutex<Vec<J>>> = Arc::default();
        let sink = recs.clone();
        mtg_engine::settle_export::set_sink(Some(Box::new(move |r| {
            sink.lock().unwrap().push(r);
        })));
        t.settle();
        mtg_engine::settle_export::set_sink(None);
        assert!(t.on_battlefield(bears));
        assert_eq!(t.zone(t.g.current(giant)), Zone::Exile);
        assert!(t.in_graveyard(P0, "Hyena Umbra"));
        let rec = recs.lock().unwrap().remove(0);
        (rec, [bears, giant, aura])
    }

    #[test]
    fn umbra_armor_and_a_zone_replacement_in_one_check_are_explained() {
        let (rec, _) = umbra_armor_and_kalitas();
        let mut out = super::super::compare_record(&rec);
        assert!(out.mismatches.iter().any(|m| m.field == "actions"));
        explain(&rec, &mut out);
        assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
        assert!(out.known.iter().any(|(_, w)| *w == ZONE_REPLACEMENT));
    }

    #[test]
    fn a_difference_neither_replacement_makes_stays_a_disagreement() {
        let (rec, [bears, giant, aura]) = umbra_armor_and_kalitas();
        let ids = replacement_ids(&rec);
        let engine = |giant_moves: &str, more: &[&str]| {
            let mut e = vec![
                format!("move {} {giant_moves}", giant.0),
                format!("move {} destroy -> graveyard", aura.0),
            ];
            e.extend(more.iter().map(|s| s.to_string()));
            Mismatch {
                step: "check 1".into(),
                field: "actions".into(),
                engine: json!(e),
                reference: json!([
                    format!("move {} destroy -> graveyard", bears.0),
                    format!("move {} destroy -> graveyard", giant.0),
                    format!("unattach {}", aura.0),
                ]),
            }
        };
        let explains = |m: &Mismatch| both_replacements_explain(m, &ids);
        assert!(explains(&engine("other -> exile", &[])));
        // The Giant put into the graveyard by another cause, and moves or actions about an
        // object neither replacement touched.
        assert!(!explains(&engine("state_based -> graveyard", &[])));
        assert!(!explains(&engine(
            "other -> exile",
            &["move 999 destroy -> graveyard"]
        )));
        assert!(!explains(&engine("other -> exile", &["counters 999"])));
        // The Giant left on the battlefield.
        let mut kept = engine("other -> exile", &[]);
        kept.engine = json!([format!("move {} destroy -> graveyard", aura.0)]);
        assert!(!explains(&kept));
    }
}
