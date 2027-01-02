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

/// Whether a replacement effect sends to zone `z` what would be put into a graveyard: no
/// card leaves it on the battlefield, or returns it there, instead.
fn elsewhere(z: &str) -> bool {
    z != "graveyard" && z != "battlefield"
}

/// Engine move `a` is reference move `b` of the same object, sent elsewhere than to the
/// graveyard.
fn sent_elsewhere(a: &str, b: &str) -> bool {
    destination(a).is_some_and(elsewhere)
        && destination(b) == Some("graveyard")
        && without_destination(a) == without_destination(b)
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
                && ea
                    .iter()
                    .filter(|a| !ra.contains(a))
                    .all(|a| ra.iter().any(|b| sent_elsewhere(a, b)))
        }
        // The final zone differs only for objects a replacement moved elsewhere.
        "final zones" => m
            .engine
            .as_object()
            .is_some_and(|e| e.keys().all(|k| ended_elsewhere(m, k))),
        _ => false,
    }
}

/// Object `k` of a "final zones" difference ended elsewhere than in the reference's
/// graveyard.
fn ended_elsewhere(m: &Mismatch, k: &str) -> bool {
    m.engine[k].as_str().is_some_and(elsewhere) && m.reference[k] == "graveyard"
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

/// The players who lost leave the game after what the check performed (the reference's reading
/// 25). If what an Aura or Equipment was attached to is gone by then, or is a player who leaves
/// too, the reference logs the attachment as unattached, then as leaving with its owner or, as
/// its controller left, exiled (CR 800.4a); the engine records only that it left. It becomes
/// unattached once either way (CR 701.3d), and the abilities that trigger on that are compared
/// on their own.
pub const UNATTACHED_ON_LEAVING: &str =
    "harness: an attachment unattached, then leaving, in the same check (unobservable)";

/// The register entry the engine's reading of an Aura Equipment or a Fortification
/// Equipment follows (legal as each attachment subtype; an Aura Equipment illegal only as
/// an Equipment becomes unattached first); the reference follows the Aura rules only for an
/// Aura Equipment and takes either subtype for a Fortification Equipment.
pub const AURA_EQUIPMENT: &str = "aura-equipment-legal-as-each-subtype";

/// What the reference's check does besides to a permanent that leaves in it, by kind of action.
const ON_LEAVING: [(&str, &str); 3] = [
    ("counters", COUNTERS_ON_LEAVING),
    ("sector", SECTOR_ON_LEAVING),
    ("unattach", UNATTACHED_ON_LEAVING),
];

/// The difference `m` without the actions of [`ON_LEAVING`] only the reference has, about
/// permanents that leave in the same check in the engine too, and the limit that names the
/// first of them. `None`: there are none.
fn less_on_leaving(m: &Mismatch, rec: &J) -> Option<(Mismatch, &'static str)> {
    if m.field != "actions" {
        return None;
    }
    let (e, r) = (strings(&m.engine), strings(&m.reference));
    let leaves = |id: &str, by: &[&str]| {
        let does = |a: &String| {
            let mut words = a.split(' ');
            words.next().is_some_and(|w| by.contains(&w)) && words.next() == Some(id)
        };
        e.iter().any(does) && r.iter().any(does)
    };
    // Whether the controller of `id` leaves the game in the check: it's exiled if another player
    // owns it.
    let controller_left = |id: &str| {
        let states = rec["steps"].as_array().into_iter().flatten();
        let mut objects =
            states.flat_map(|s| s["state"]["objects"].as_array().into_iter().flatten());
        objects.any(|o| {
            let left = format!("left {}", super::s(&o["controller"]));
            super::s(&o["id"]) == id && r.contains(&left)
        })
    };
    let why = |a: &String| {
        let (kind, rest) = a.split_once(' ')?;
        let (_, limit) = ON_LEAVING.iter().find(|(k, _)| *k == kind)?;
        let id = rest.split(' ').next()?;
        // (Of an attachment that changes zones for another reason, both sides tell whether it was
        // unattached first.)
        let by: &[&str] = match kind {
            "unattach" if !controller_left(id) => &["remove"],
            _ => &["move", "remove"],
        };
        (leaves(id, by) && !e.contains(a)).then_some(*limit)
    };
    let limit = r.iter().find_map(why)?;
    let reference = r.iter().filter(|a| why(a).is_none()).collect::<Vec<_>>();
    let rest = Mismatch {
        reference: serde_json::json!(reference),
        ..m.clone()
    };
    Some((rest, limit))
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

/// What was attached to what in the record's states: (attachment, permanent).
type Attached = BTreeSet<(String, String)>;

fn attachments(rec: &J) -> Attached {
    let mut v = Attached::new();
    for st in rec["steps"].as_array().into_iter().flatten() {
        for o in st["state"]["objects"].as_array().into_iter().flatten() {
            if let Some(host) = o["attached_to"].get("object") {
                v.insert((super::s(&o["id"]), super::s(host)));
            }
        }
    }
    v
}

/// The Auras of the record's states that a replacement moves instead of what they're
/// attached to (umbra armor, an Emergence Aura).
fn going_instead(rec: &J) -> BTreeSet<String> {
    let states = rec["steps"].as_array().into_iter().flatten();
    states
        .filter_map(|s| s["state"]["goes_instead"].as_array())
        .flatten()
        .map(super::s)
        .collect()
}

/// The object of a move that can happen instead of a destruction: destroyed (umbra armor),
/// sacrificed (an Emergence Aura), or sent elsewhere by a replacement of that move.
fn moved_instead(a: &str) -> Option<&str> {
    let (id, how) = a.strip_prefix("move ")?.split_once(' ')?;
    (matches!(how, "destroy -> graveyard" | "sacrifice -> graveyard")
        || destination(a).is_some_and(elsewhere))
    .then_some(id)
}

/// What can have kept permanents from being destroyed in the check `m` is about, but moving an
/// Aura: the removal of all their counters of a kind instead (Dr. McCoy, Surly Surgeon), as the
/// action "counters X +1/+1 2". Only for a permanent the engine finds such an effect about in the
/// state before the check, with that many of those counters there, and healed (CR 701.69a) in
/// the state after it.
fn counters_instead(rec: &J, m: &Mismatch) -> BTreeSet<String> {
    let steps = rec["steps"].as_array().into_iter().flatten();
    let tops: Vec<&J> = steps.filter(|s| s["at"] == "top").collect();
    let check = m.step.strip_prefix("check ").and_then(|n| n.parse().ok());
    let Some(before) = check.and_then(|n: usize| n.checked_sub(1)) else {
        return BTreeSet::new();
    };
    let object = |top: usize, id: &J| {
        let mut objects = tops.get(top)?["state"]["objects"].as_array()?.iter();
        objects.find(|o| o["id"] == *id)
    };
    let about = tops.get(before).map(|t| &t["state"]["counters_instead"]);
    let about = about.and_then(J::as_array).into_iter().flatten();
    about
        .filter_map(|x| {
            let (id, kind) = (&x[0], x[1].as_str()?);
            let n = object(before, id)?["counters"][kind].as_u64()?;
            let healed = object(before + 1, id).is_none_or(|o| o["damage"] == 0);
            healed.then(|| format!("counters {} {kind} {n}", super::s(id)))
        })
        .collect()
}

/// The permanents whose destruction in the check `m` is about can have been replaced by removing
/// the damage on them, with nothing else to see ("... remove all damage marked on it instead",
/// Pyramids): only one the engine finds such an effect about in the state before the check, and
/// without damage in the state after it.
fn healed_instead(rec: &J, m: &Mismatch) -> BTreeSet<String> {
    let steps = rec["steps"].as_array().into_iter().flatten();
    let tops: Vec<&J> = steps.filter(|s| s["at"] == "top").collect();
    let check = m.step.strip_prefix("check ").and_then(|n| n.parse().ok());
    let Some(before) = check.and_then(|n: usize| n.checked_sub(1)) else {
        return BTreeSet::new();
    };
    let state = |top: usize| tops.get(top).map(|t| &t["state"]);
    let about = state(before).map(|s| &s["healed_instead"]);
    let about = about.and_then(J::as_array).into_iter().flatten();
    let healed = |id: &&J| {
        let objects = state(before + 1).and_then(|s| s["objects"].as_array());
        let mut objects = objects.into_iter().flatten();
        objects.any(|o| o["id"] == **id && o["damage"] == 0)
    };
    about.filter(healed).map(super::s).collect()
}

/// Permanent and kind of the action "counters X +1/+1 2".
fn counters_of(a: &str) -> Option<(&str, &str)> {
    let (what, _) = a.strip_prefix("counters ")?.rsplit_once(' ')?;
    what.split_once(' ')
}

/// What replacements the reference doesn't know kept on the battlefield.
#[derive(Default)]
struct Kept {
    /// The permanents that weren't destroyed.
    permanents: Vec<String>,
    /// The Auras that went instead of permanents the reference regenerated: with those, they
    /// are still on the battlefield in the reference.
    for_regeneration: Vec<String>,
    /// Whether an Aura went instead of any of them.
    by_auras: bool,
}

/// The permanents whose destruction a check replaced by moving an Aura attached to them, one
/// of `instead` (umbra armor, CR 702.89a; an Emergence Aura), or by one of the `counters`
/// removals ([`counters_instead`]) or the damage on one of `healed` going ([`healed_instead`]), if
/// that explains the whole "actions" difference: the
/// reference destroys each permanent, and what was attached to it becomes unattached (701.3d),
/// or regenerates it, the only replacement it knows (the engine asked its controller which one
/// applies, 616.1); the engine moves one Aura for each instead, or removes its counters. The
/// same check may have sent other permanents elsewhere (Kalitas's exile), and removed +1/+1 and
/// -1/-1 counters from one of these (704.5q). Any other difference, such as the Aura staying,
/// another one going or the permanent destroyed or regenerated as well, isn't explained.
fn kept_by_replacement(
    m: &Mismatch,
    on: &Attached,
    instead: &BTreeSet<String>,
    counters: &BTreeSet<String>,
    healed: &BTreeSet<String>,
) -> Option<Kept> {
    if m.field != "actions" {
        return None;
    }
    let (all, mut r) = (strings(&m.engine), strings(&m.reference));
    let mut e = all.clone();
    let same: Vec<String> = e.iter().filter(|a| r.contains(a)).cloned().collect();
    e.retain(|a| !same.contains(a));
    r.retain(|a| !same.contains(a));
    e.retain(|a| match r.iter().position(|b| sent_elsewhere(a, b)) {
        Some(i) => {
            r.remove(i);
            false
        }
        None => true,
    });
    let is_on = |a: &str, host: &str| on.contains(&(a.to_string(), host.to_string()));
    let destroyed = |a: &str| {
        a.strip_prefix("move ")
            .and_then(|x| x.strip_suffix(" destroy -> graveyard"))
            .map(String::from)
    };
    let regenerated = |a: &str| a.strip_prefix("regenerated ").map(String::from);
    let kept: Vec<String> = r
        .iter()
        .filter_map(|a| destroyed(a).or_else(|| regenerated(a)))
        .collect();
    let auras: Vec<&str> = e.iter().filter_map(|a| moved_instead(a)).collect();
    let by_aura = |h: &str| auras.iter().any(|a| is_on(a, h));
    // Those that lost their counters instead (with 704.5q, the reference may remove as many).
    let without: Vec<(&str, &str)> = (all.iter())
        .filter(|a| counters.contains(*a))
        .filter_map(|a| counters_of(a))
        .filter(|(x, _)| kept.iter().any(|h| h == x) && !by_aura(x))
        .collect();
    let theirs = |a: &str| counters_of(a).is_some_and(|c| without.contains(&c));
    let explained = !kept.is_empty()
        && e.iter().all(|a| moved_instead(a).is_some() || theirs(a))
        && auras.len() == kept.iter().filter(|h| by_aura(h)).count()
        && auras.iter().all(|a| instead.contains(*a))
        && (kept.iter())
            .all(|h| by_aura(h) || without.iter().any(|(x, _)| x == h) || healed.contains(h))
        && r.iter().all(|a| {
            destroyed(a).is_some()
                || regenerated(a).is_some()
                || theirs(a)
                || a.strip_prefix("unattach ")
                    .is_some_and(|x| kept.iter().any(|h| is_on(x, h)))
        });
    explained.then(|| Kept {
        for_regeneration: auras
            .iter()
            .filter(|a| {
                r.iter()
                    .filter_map(|x| regenerated(x))
                    .any(|h| is_on(a, &h))
            })
            .map(|a| a.to_string())
            .collect(),
        by_auras: !auras.is_empty(),
        permanents: kept,
    })
}

/// A "final zones" difference made only of the permanents in `kept`
/// ([`kept_by_replacement`]) and what is still attached to them, on the battlefield, of the
/// Auras that went where the reference regenerated a permanent, and of objects sent
/// elsewhere.
fn final_zones_with_kept(m: &Mismatch, kept: &Kept, on: &Attached) -> bool {
    m.field == "final zones"
        && m.engine.as_object().is_some_and(|e| {
            e.iter().all(|(k, z)| {
                let with = |h: &String| h == k || on.contains(&(k.clone(), h.clone()));
                let gone = z != "battlefield" && m.reference[k] == "battlefield";
                (z == "battlefield" && kept.permanents.iter().any(with))
                    || (gone && kept.for_regeneration.contains(k))
                    || ended_elsewhere(m, k)
            })
        })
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
    // Each difference as found, and as judged: without what the reference does besides to
    // permanents leaving in the same check.
    let mut found: Vec<(Mismatch, Mismatch)> = Vec::new();
    for m in std::mem::take(&mut out.mismatches) {
        match less_on_leaving(&m, rec) {
            Some((rest, why)) if rest.engine == rest.reference => out.known.push((m, why)),
            Some((rest, _)) => found.push((m, rest)),
            None => found.push((m.clone(), m)),
        }
    }
    let judged = || found.iter().map(|(_, m)| m);
    let exiled_instead =
        !exiling.is_empty() && judged().any(|m| exile_instead_of_graveyard(m, &exiling));
    let (on, instead) = (attachments(rec), going_instead(rec));
    let triggers = |m: &Mismatch| matches!(m.field.as_str(), "triggered" | "stack order");
    // What a replacement demonstrably did in this loop: the differences in the abilities
    // that triggered are put down to it only then.
    let lichs_moved = lichs && judged().any(library_instead_of_graveyard);
    let mut kept = Kept::default();
    let kept_in = |m: &Mismatch| {
        let (counters, healed) = (counters_instead(rec, m), healed_instead(rec, m));
        kept_by_replacement(m, &on, &instead, &counters, &healed)
    };
    if destroy_repl || umbra {
        for k in judged().filter_map(kept_in) {
            kept.permanents.extend(k.permanents);
            kept.for_regeneration.extend(k.for_regeneration);
            kept.by_auras |= k.by_auras;
        }
    }
    for (as_found, m) in found {
        let why: Option<&'static str> = if lichs
            && (library_instead_of_graveyard(&m)
                || (lichs_moved && triggers(&m) && engine_subset(&m)))
        {
            Some(LICHS_MIRROR_CHOICE)
        } else if exile_instead_of_graveyard(&m, &exiling)
            || (exiled_instead && triggers(&m) && engine_subset(&m))
        {
            Some(EXILE_SOURCE_CHOICE)
        } else if !multi.is_empty() && only_about(&m, &multi) {
            Some(AURA_EQUIPMENT)
        } else if !kept.permanents.is_empty()
            && (kept_in(&m).is_some()
                || final_zones_with_kept(&m, &kept, &on)
                || (!redirect && triggers(&m) && (kept.by_auras || engine_subset(&m))))
        {
            // Abilities that see the Aura go trigger in the engine, those that see the
            // permanent die in the reference. With no Aura that went, or with a permanent sent
            // elsewhere in the loop too (below), only the missing ones are put down to the
            // replacements.
            Some(if destroy_repl {
                ZONE_REPLACEMENT
            } else {
                UMBRA_ARMOR
            })
        } else if zr && zone_replacement_explains(&m) {
            Some(ZONE_REPLACEMENT)
        } else if redirect && triggers(&m) && engine_subset(&m) {
            Some(ZONE_REPLACEMENT)
        } else {
            None
        };
        match why {
            Some(w) => out.known.push((as_found, w)),
            None => out.mismatches.push(as_found),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_engine::decision::Answer;
    use mtg_engine::testing::*;
    use mtg_engine::types::*;
    use serde_json::json;
    use std::sync::{Arc, Mutex};

    const KALITAS: &str = "Kalitas, Traitor of Ghet";
    const MCCOY: &str = "Dr. McCoy, Surly Surgeon";

    /// Settles, and returns the record of the settle loop.
    fn settled(t: &mut TestGame) -> J {
        let recs: Arc<Mutex<Vec<J>>> = Arc::default();
        let sink = recs.clone();
        mtg_engine::settle_export::set_sink(Some(Box::new(move |r| {
            sink.lock().unwrap().push(r);
        })));
        t.settle();
        mtg_engine::settle_export::set_sink(None);
        let rec = recs.lock().unwrap().remove(0);
        rec
    }

    /// The settle loop after lethal damage to P0's Grizzly Bears, enchanted with `auras`, and
    /// to P1's Hill Giant, enchanted with Pacifism, while P0 controls Force of Savagery (an
    /// 8/0) and `others`: umbra armor keeps the Bears (CR 702.89a). Returns the record and
    /// the ids of the Bears, the Giant, its Pacifism, Force of Savagery and `auras`.
    fn umbra_armor_loop(auras: &[&str], others: &[&str]) -> (J, Vec<ObjectId>) {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let pacifism = t.battlefield(P0, "Pacifism");
        let force = t.battlefield(P0, "Force of Savagery");
        let mut ids = vec![bears, giant, pacifism, force];
        ids.extend(auras.iter().map(|a| t.battlefield(P0, a)));
        assert!(t.g.attach(pacifism, Entity::Object(giant)));
        for a in &ids[4..] {
            assert!(t.g.attach(*a, Entity::Object(bears)));
        }
        for o in others {
            t.battlefield(P0, o);
        }
        t.g.recompute();
        for id in [bears, giant] {
            t.g.objects[id.0 as usize].damage = 3;
        }
        t.g.dirty = true;
        let rec = settled(&mut t);
        assert!(t.on_battlefield(bears) && !t.on_battlefield(giant));
        let gone = ids[4..].iter().filter(|a| !t.on_battlefield(**a)).count();
        assert_eq!(gone, 1, "one Aura is destroyed instead of the Bears");
        (rec, ids)
    }

    /// P0 controls an Aura that P2 owns, attached to P1 (Curse of Vengeance) or a creature of P1's,
    /// and both P0 and P1 lose in one check, of four players.
    #[test]
    fn an_aura_leaving_with_its_controller_and_what_it_enchants_is_explained() {
        for (aura, both) in [
            ("Curse of Vengeance", true),
            ("Curse of Vengeance", false),
            ("Pacifism", true),
            ("Pacifism", false),
        ] {
            let mut t = TestGame::new(4);
            let curse = t.battlefield(P2, aura);
            t.g.objects[curse.0 as usize].base_controller = P0;
            let bears = t.battlefield(P1, "Grizzly Bears");
            let host = match aura {
                "Pacifism" => Entity::Object(bears),
                _ => Entity::Player(P1),
            };
            assert!(t.g.attach(curse, host));
            t.g.recompute();
            assert_eq!(t.obj_now(curse).controller, P0);
            t.g.players[1].life = 0;
            if both {
                t.g.players[0].life = 0;
            }
            let rec = settled(&mut t);
            assert!(!t.on_battlefield(curse) && t.has_lost(P1));
            let out = explained(&rec);
            assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
            let why: Vec<&str> = out.known.iter().map(|(_, why)| *why).collect();
            let want = if both {
                vec![UNATTACHED_ON_LEAVING]
            } else {
                vec![]
            };
            assert_eq!(why, want, "{aura}");
            // Not if the engine doesn't have it leave.
            let mut rec = rec.clone();
            let steps = rec["steps"].as_array_mut().unwrap();
            let mut checks = steps.iter_mut().filter(|s| s["at"] == "check");
            let about = |a: &J| a["a"] == "move" && a["object"] == curse.0;
            let check = checks
                .find(|s| s["actions"].as_array().unwrap().iter().any(about))
                .unwrap();
            check["actions"]
                .as_array_mut()
                .unwrap()
                .retain(|a| !about(a));
            let out = explained(&rec);
            assert!(
                out.mismatches.iter().any(|m| m.field == "actions"),
                "{aura} {both}"
            );
        }
    }

    /// The settle loop after lethal damage to P0's Drudge Skeletons, enchanted with `aura` and
    /// with a regeneration shield: its controller chooses umbra armor (CR 616.1, 702.89a).
    /// Returns the record, and the ids of the Skeletons and the Aura.
    fn umbra_armor_over_regeneration(aura: &str) -> (J, ObjectId, ObjectId) {
        // Which of the two options umbra armor is isn't the test's business.
        for pick in 0..2 {
            let mut t = TestGame::new(2);
            let skeletons = t.battlefield(P0, "Drudge Skeletons");
            let aura = t.battlefield(P0, aura);
            assert!(t.g.attach(aura, Entity::Object(skeletons)));
            t.battlefield(P0, "Swamp");
            t.g.recompute();
            t.activate(P0, skeletons, 0, &[]).unwrap();
            t.resolve();
            t.g.objects[skeletons.0 as usize].damage = 5;
            t.g.dirty = true;
            t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
            let rec = settled(&mut t);
            assert!(t.on_battlefield(skeletons));
            if !t.on_battlefield(aura) {
                return (rec, skeletons, aura);
            }
        }
        panic!("umbra armor wasn't an option");
    }

    /// Both could replace the destruction, and the reference knows only regeneration.
    #[test]
    fn umbra_armor_chosen_over_regeneration_is_explained() {
        for (aura, field) in [("Hyena Umbra", "actions"), ("Penumbra Umbra", "triggered")] {
            let (rec, ..) = umbra_armor_over_regeneration(aura);
            let out = explained(&rec);
            assert!(out.mismatches.is_empty(), "{aura}: {:?}", out.mismatches);
            // (The regeneration shield is a replacement of the destruction too.)
            assert!(out.known.iter().all(|(_, why)| *why == ZONE_REPLACEMENT));
            assert!(
                out.known.iter().any(|(m, _)| m.field == field),
                "{aura}: {:?}",
                out.known
            );
        }
    }

    #[test]
    fn an_engine_bug_beside_umbra_armor_and_regeneration_stays_a_disagreement() {
        let (rec, skeletons, aura) = umbra_armor_over_regeneration("Hyena Umbra");
        let mv = |id: u32, cause: &str| {
            json!({"a": "move", "object": id, "new": 900 + id, "from": "battlefield",
                "to": "graveyard", "cause": cause})
        };
        let regenerated = json!({"a": "regenerated", "object": skeletons.0, "by_static": false});
        for (what, aura_stays, more) in [
            ("nothing happens", true, None),
            ("both replacements apply", false, Some(regenerated)),
            (
                "the Skeletons go too",
                false,
                Some(mv(skeletons.0, "destroy")),
            ),
            (
                "the Aura isn't destroyed",
                true,
                Some(mv(aura.0, "state_based")),
            ),
            ("another Aura goes", true, Some(mv(999, "destroy"))),
            ("another Aura goes too", false, Some(mv(999, "destroy"))),
        ] {
            let mut rec = rec.clone();
            let steps = rec["steps"].as_array_mut().unwrap();
            let check = steps.iter_mut().find(|s| s["at"] == "check").unwrap();
            let actions = check["actions"].as_array_mut().unwrap();
            if aura_stays {
                actions.retain(|a| a["object"] != aura.0);
            }
            actions.extend(more);
            let out = explained(&rec);
            assert!(
                out.mismatches.iter().any(|m| m.field == "actions"),
                "{what}, is explained: {:?}",
                out.known
            );
        }
    }

    fn explained(rec: &J) -> Outcome {
        let mut out = super::super::compare_record(rec);
        assert!(out.errors.is_empty(), "{:?}", out.errors);
        explain(rec, &mut out);
        out
    }

    #[test]
    fn umbra_armor_and_a_zone_replacement_in_one_check_are_explained() {
        for (auras, others, fields) in [
            (vec!["Hyena Umbra"], vec![], vec!["actions"]),
            // The Aura's own ability triggers as it's destroyed instead; no characteristics
            // change, so the whole loop is compared.
            (
                vec!["Penumbra Umbra"],
                vec![],
                vec!["actions", "triggered", "final zones"],
            ),
            // Kalitas exiles the Giant in the same check (CR 614.6, 704.3).
            (vec!["Hyena Umbra"], vec![KALITAS], vec!["actions"]),
            // The Aura is exiled too.
            (vec!["Hyena Umbra"], vec!["Rest in Peace"], vec!["actions"]),
            // One Aura stays on the Bears; the whole loop is compared.
            (
                vec!["Pacifism", "Arrest"],
                vec!["Umbra Mystic", KALITAS],
                vec!["actions", "final zones"],
            ),
        ] {
            let (rec, _) = umbra_armor_loop(&auras, &others);
            let out = explained(&rec);
            assert!(out.mismatches.is_empty(), "{others:?} {:?}", out.mismatches);
            let known: BTreeSet<&str> = out.known.iter().map(|(m, _)| m.field.as_str()).collect();
            assert_eq!(known, fields.into_iter().collect(), "{auras:?} {others:?}");
        }
    }

    /// The same check with an engine bug in it, with and without Kalitas.
    #[test]
    fn an_engine_bug_beside_umbra_armor_stays_a_disagreement() {
        let mv = |id: u32, cause: &str| {
            json!({"a": "move", "object": id, "new": 900 + id, "from": "battlefield",
                "to": "graveyard", "cause": cause})
        };
        for others in [vec![], vec![KALITAS]] {
            let (rec, ids) = umbra_armor_loop(&["Hyena Umbra"], &others);
            let [bears, giant, pacifism, force, aura] = ids[..] else {
                panic!("{ids:?}");
            };
            // The check did nothing to `without`, and `more`.
            let bug = |what: &str, without: Option<ObjectId>, more: Option<J>| {
                let mut rec = rec.clone();
                let steps = rec["steps"].as_array_mut().unwrap();
                let check = steps.iter_mut().find(|s| s["at"] == "check").unwrap();
                let actions = check["actions"].as_array_mut().unwrap();
                let n = actions.len();
                actions.retain(|a| without.is_none_or(|id| a["object"] != id.0));
                assert_eq!(actions.len(), n - without.iter().count(), "{what}");
                actions.extend(more);
                let out = explained(&rec);
                assert!(
                    out.mismatches.iter().any(|m| m.field == "actions"),
                    "{what}, beside {others:?}, is explained: {:?}",
                    out.known
                );
            };
            bug("the Aura stays", Some(aura), None);
            bug("the Bears go too", None, Some(mv(bears.0, "destroy")));
            let sba = |id: ObjectId| Some(mv(id.0, "state_based"));
            bug("the Aura isn't destroyed", Some(aura), sba(aura));
            bug("the Giant isn't destroyed", Some(giant), sba(giant));
            bug("the Giant stays", Some(giant), None);
            bug("Force of Savagery stays", Some(force), None);
            bug("Pacifism stays attached", Some(pacifism), None);
            bug("another Aura goes too", None, Some(mv(999, "destroy")));
            bug("another Aura goes", Some(aura), Some(mv(999, "destroy")));
            let counters = json!({"a": "counters", "object": 999, "counter": "x", "amount": 1});
            bug("counters go", None, Some(counters));
        }
    }

    /// The settle loop after lethal damage to P0's Grizzly Bears, with `plus` +1/+1 and `minus`
    /// -1/-1 counters, and Hill Giant, while P0 controls Dr. McCoy: "If another creature you
    /// control with a +1/+1 counter on it would be destroyed, instead remove all +1/+1 counters
    /// from it and all damage already dealt to it is healed." Returns the record and the ids of
    /// the Bears and the Giant.
    fn mccoy_loop(plus: u32, minus: u32) -> (J, u32, u32) {
        let mut t = TestGame::new(2);
        let mccoy = t.battlefield(P0, MCCOY);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let theirs = t.battlefield(P1, "Hill Giant");
        // (He isn't "another creature", nor is P1's one P0 controls.)
        for (id, kind, n) in [
            (bears, "+1/+1", plus),
            (bears, "-1/-1", minus),
            (mccoy, "+1/+1", 1),
            (theirs, "+1/+1", 1),
        ] {
            if n > 0 {
                t.g.obj_mut(id).counters.insert(kind.into(), n);
            }
        }
        t.g.recompute();
        for id in [bears, giant] {
            t.g.objects[id.0 as usize].damage = 9;
        }
        t.g.dirty = true;
        let rec = settled(&mut t);
        assert!(t.on_battlefield(bears) && !t.on_battlefield(giant));
        assert_eq!(t.counters(bears, "+1/+1"), 0);
        let mut steps = rec["steps"].as_array().unwrap().iter();
        let top = steps.find(|s| s["at"] == "top").unwrap();
        assert_eq!(
            top["state"]["counters_instead"],
            json!([[bears.0, "+1/+1"]])
        );
        (rec, bears.0, giant.0)
    }

    #[test]
    fn counters_removed_instead_of_a_destruction_are_explained() {
        // (With -1/-1 counters, the same check removes as many of both, CR 704.5q.)
        for (plus, minus) in [(1, 0), (3, 0), (2, 1), (1, 1)] {
            let (rec, ..) = mccoy_loop(plus, minus);
            let out = explained(&rec);
            let what = format!("{plus} and {minus}: {:?}", out.mismatches);
            assert!(out.mismatches.is_empty(), "{what}");
            assert!(out.known.iter().any(|(m, _)| m.field == "actions"));
            assert!(out.known.iter().all(|(_, why)| *why == ZONE_REPLACEMENT));
        }
    }

    /// Only that effect explains a creature kept, only with what it does.
    #[test]
    fn an_engine_bug_beside_counters_removed_instead_stays_a_disagreement() {
        let (rec, bears, giant) = mccoy_loop(2, 0);
        let step = |rec: &mut J, at: &str, n: usize, f: &dyn Fn(&mut J)| {
            let steps = rec["steps"].as_array_mut().unwrap().iter_mut();
            f(steps.filter(|s| s["at"] == at).nth(n).unwrap());
        };
        let bug = |what: &str, at: &str, n: usize, f: &dyn Fn(&mut J)| {
            let mut rec = rec.clone();
            step(&mut rec, at, n, f);
            let out = explained(&rec);
            assert!(
                out.mismatches.iter().any(|m| m.field == "actions"),
                "{what}, is explained: {:?}",
                out.known
            );
        };
        // The check did something else to the Bears' counters.
        let counters = |what: &str, key: &'static str, value: J| {
            bug(what, "check", 0, &|check: &mut J| {
                let mut actions = check["actions"].as_array_mut().unwrap().iter_mut();
                actions.find(|a| a["a"] == "counters").unwrap()[key] = value.clone();
            });
        };
        counters("one counter stays", "amount", json!(1));
        // (A shield counter replaces only destruction by an effect, CR 122.1c.)
        counters("a counter of another kind goes", "counter", json!("shield"));
        counters("another creature's counters go", "object", json!(giant));
        bug("the counters stay", "check", 0, &|check: &mut J| {
            let actions = check["actions"].as_array_mut().unwrap();
            actions.retain(|a| a["a"] != "counters");
        });
        bug("the Bears go too", "check", 0, &|check: &mut J| {
            let actions = check["actions"].as_array_mut().unwrap();
            actions.push(
                json!({"a": "move", "object": bears, "new": 999, "from": "battlefield",
                "to": "graveyard", "cause": "destroy"}),
            );
        });
        bug("the Giant stays", "check", 0, &|check: &mut J| {
            let actions = check["actions"].as_array_mut().unwrap();
            actions.retain(|a| a["object"] != giant);
        });
        bug("the damage isn't healed", "top", 1, &|top: &mut J| {
            let mut objects = top["state"]["objects"].as_array_mut().unwrap().iter_mut();
            objects.find(|o| o["id"] == bears).unwrap()["damage"] = json!(9);
        });
        bug("nothing replaces it", "top", 0, &|top: &mut J| {
            top["state"]["counters_instead"] = json!([]);
        });
        // The abilities that saw the Bears die in the reference are explained, not others.
        let dies = json!([[bears, 0, "when this creature dies, draw a card."]]);
        for (engine, reference, stays) in
            [(json!([]), &dies, false), (dies.clone(), &json!([]), true)]
        {
            let mut out = super::super::compare_record(&rec);
            out.mismatches.push(Mismatch {
                step: "check 1".into(),
                field: "triggered".into(),
                engine,
                reference: reference.clone(),
            });
            explain(&rec, &mut out);
            assert_eq!(!out.mismatches.is_empty(), stays, "{:?}", out.known);
        }
    }

    /// "The next time that land would be destroyed this turn, remove all damage marked on it
    /// instead." (Pyramids), with nothing else to see: only if the damage is gone.
    #[test]
    fn damage_removed_instead_of_a_destruction_is_explained() {
        let mut t = TestGame::new(2);
        let pyramids = t.battlefield(P0, "Pyramids");
        let arbor = t.battlefield(P0, "Dryad Arbor");
        t.lands(P0, "Plains", 2);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        t.activate(P0, pyramids, 0, &[Entity::Object(arbor)])
            .unwrap();
        t.resolve();
        t.g.obj_mut(arbor).damage = 1;
        t.g.dirty = true;
        let rec = settled(&mut t);
        assert!(t.on_battlefield(arbor));
        let out = explained(&rec);
        assert!(out.mismatches.is_empty(), "{:?}", out.mismatches);
        assert!(out.known.iter().any(|(m, _)| m.field == "actions"));
        assert!(out.known.iter().all(|(_, why)| *why == ZONE_REPLACEMENT));
        // Not if the damage stays, nor without such an effect.
        for (top, key) in [(1, "damage"), (0, "healed_instead")] {
            let mut rec = rec.clone();
            let steps = rec["steps"].as_array_mut().unwrap().iter_mut();
            let state = steps.filter(|s| s["at"] == "top").nth(top).unwrap();
            if key == "damage" {
                let mut objects = state["state"]["objects"].as_array_mut().unwrap().iter_mut();
                objects.find(|o| o["id"] == arbor.0).unwrap()[key] = json!(1);
            } else {
                state["state"][key] = json!([]);
            }
            let out = explained(&rec);
            assert!(out.mismatches.iter().any(|m| m.field == "actions"), "{key}");
        }
    }

    /// Dr. McCoy's effect and another could replace the destruction, whichever its controller
    /// chose (CR 616.1): regeneration, the only one the reference knows, or umbra armor, with
    /// CR 704.5q removing as many counters in the same check as Dr. McCoy's effect would.
    #[test]
    fn counters_removed_or_another_replacement_chosen_are_explained() {
        for umbra in [false, true] {
            // Which of the two options is which isn't the test's business.
            let mut chosen = BTreeSet::new();
            for pick in 0..2 {
                let mut t = TestGame::new(2);
                t.battlefield(P0, MCCOY);
                let skeletons = t.battlefield(P0, "Drudge Skeletons");
                t.g.obj_mut(skeletons).counters.insert("+1/+1".into(), 1);
                let aura = umbra.then(|| t.battlefield(P0, "Hyena Umbra"));
                if let Some(aura) = aura {
                    assert!(t.g.attach(aura, Entity::Object(skeletons)));
                    t.g.obj_mut(skeletons).counters.insert("-1/-1".into(), 1);
                    t.g.recompute();
                } else {
                    t.battlefield(P0, "Swamp");
                    t.g.recompute();
                    t.activate(P0, skeletons, 0, &[]).unwrap();
                    t.resolve();
                }
                t.g.objects[skeletons.0 as usize].damage = 5;
                t.g.dirty = true;
                t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
                let rec = settled(&mut t);
                assert!(t.on_battlefield(skeletons));
                let out = explained(&rec);
                assert!(out.mismatches.is_empty(), "{umbra}: {:?}", out.mismatches);
                chosen.insert(match aura {
                    Some(aura) => t.on_battlefield(aura),
                    None => t.counters(skeletons, "+1/+1") == 0,
                });
            }
            assert_eq!(chosen.len(), 2, "{umbra}: both were options");
        }
    }

    /// An Aura without umbra armor destroyed instead of the one that has it.
    #[test]
    fn the_wrong_aura_destroyed_instead_stays_a_disagreement() {
        let (rec, ids) = umbra_armor_loop(&["Hyena Umbra", "Pacifism"], &[]);
        assert!(explained(&rec).mismatches.is_empty());
        let (umbra, other) = (ids[4], ids[5]);
        let mut rec = rec.clone();
        let steps = rec["steps"].as_array_mut().unwrap();
        let check = steps.iter_mut().find(|s| s["at"] == "check").unwrap();
        let actions = check["actions"].as_array_mut().unwrap();
        let destroyed = actions.iter_mut().find(|a| a["object"] == umbra.0);
        destroyed.expect("Hyena Umbra is destroyed")["object"] = json!(other.0);
        let out = explained(&rec);
        assert!(
            out.mismatches.iter().any(|m| m.field == "actions"),
            "{:?}",
            out.known
        );
    }

    /// Beside a permanent sent elsewhere, only abilities the engine lacks (those that would
    /// have seen it die) are explained, and only the final zones the replacements gave.
    #[test]
    fn extra_triggers_and_zones_beside_both_replacements_stay_disagreements() {
        let (rec, ids) = umbra_armor_loop(&["Hyena Umbra"], &[KALITAS]);
        let (bears, giant) = (ids[0].0.to_string(), ids[1].0.to_string());
        let stays = |field: &str, engine: &J, reference: &J| {
            let mut out = super::super::compare_record(&rec);
            out.mismatches.push(Mismatch {
                step: "loop".into(),
                field: field.into(),
                engine: engine.clone(),
                reference: reference.clone(),
            });
            explain(&rec, &mut out);
            !out.mismatches.is_empty()
        };
        let dies = json!([[ids[1].0, 1, "when this creature dies, draw a card."]]);
        for field in ["triggered", "stack order"] {
            assert!(!stays(field, &json!([]), &dies));
            assert!(stays(field, &dies, &json!([])));
        }
        let zones = |b: &str, g: &str| json!({&bears: b, &giant: g});
        let reference = zones("graveyard", "graveyard");
        assert!(!stays(
            "final zones",
            &zones("battlefield", "exile"),
            &reference
        ));
        assert!(stays(
            "final zones",
            &zones("battlefield", "battlefield"),
            &reference
        ));
    }
}
