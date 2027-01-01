//! `settle-diff`: differential testing of the engine's settle loop — state-based actions
//! (CR 704) and putting triggered abilities on the stack (CR 603.3b, 117.5, 101.4) — against
//! the clean-room reference `crates/mtg-settle-ref` (work item nversion-settle-2).
//!
//! The engine records each settle loop (`mtg_engine::settle_export`): the state before each
//! check of state-based actions in the reference's JSON, what each check did, the state
//! triggers found and the order triggered abilities went on the stack. This module compares
//! them two ways:
//!
//! - **step by step**: from the engine's own state before each step, the reference performs
//!   the same step (one check, `check_once`; finding state triggers, also in the state the
//!   loop starts from, in the state a check that performed something left and in each state
//!   the engine looked at because it was about to change again, before and after what an
//!   "until" effect returns, CR 603.8, 610.3;
//!   putting the waiting abilities on the stack) and the two results are compared: the
//!   actions performed (rule
//!   class and object, destination zone, counters, unattachments, players losing and
//!   leaving), the triggered abilities those actions triggered (source, controller, label;
//!   only abilities the export translated), and the order abilities went on the stack
//!   (abilities that triggered on one of them triggering, 603.3b's second part, given to the
//!   reference as waiting abilities flagged for that part);
//! - **whole loop**: when the loop stays within the reference's vocabulary (every state
//!   exported, no untranslated ability triggered during the loop, and no characteristic the
//!   reference doesn't recompute changed between checks), the reference runs the whole loop
//!   from the engine's first state, and the final zone of every object, the abilities added
//!   to the stack in order, and the game's outcome are compared under the id mapping the
//!   two sides' zone changes give (both mint new ids, CR 400.7).
//!
//! Decisions are replayed from what the engine did: the legendary permanent it kept, the
//! protector and sector it chose, whether it moved a commander, and the order it put each
//! player's triggered abilities on the stack. The reference asks them in its own order
//! (README "Decisions"); the answers it used are kept as its `Scripted` answers in the
//! dumped inputs, so `settle-ref < input.json` reproduces a dumped run.
//!
//! ```text
//! mtg-tools settle-diff --snapshots DIR      # settles of the engine's tests (MTG_SETTLE_SNAPSHOT=DIR cargo test -p mtg-engine)
//! mtg-tools settle-diff --games N [--seed S] [--jobs J] [--turns T]   # random games, two-player and multiplayer variants
//! mtg-tools settle-diff --stress             # stress boards: the reference's test boards with real cards
//! mtg-tools settle-diff --record FILE        # one recorded settle loop (a dumped `record`)
//! ```
//! Options: `--show N` disagreements printed in full (default 20), `--dump DIR` writes each
//! disagreeing step's reference input and the engine's record there, `--show-known`,
//! `--quiet`.
//! `--game-timeout SECS` (`--games`, default 300): a game still running after that long is
//! reported as a HANG with its seed (and `hang_seed_N.json` in the `--dump` directory) and
//! left behind while the run goes on (after 3 HANGs no more games start); the run then
//! exits 1 (`crate::game_guard`). With `--snapshots`, a record whose comparison panics is
//! counted as an error (and dumped as `panic_*.json`), and the run goes on to the other
//! records.

pub mod games;
pub mod known;
pub mod stress;

use mtg_settle_ref::policy::{Answer, Decision, Policy};
use mtg_settle_ref::settle::LogEntry;
use mtg_settle_ref::{Event, PendingTrigger, State};
use serde_json::{json, Value as J};
use std::collections::{BTreeMap, BTreeSet};

/// One disagreement.
#[derive(Debug, Clone)]
pub struct Mismatch {
    /// Which step: "check 2", "state triggers 1", "momentary state 1", "placement 1", "loop".
    pub step: String,
    pub field: String,
    pub engine: J,
    pub reference: J,
}

/// What comparing one recorded settle loop found.
pub struct Outcome {
    pub steps_compared: usize,
    pub mismatches: Vec<Mismatch>,
    pub known: Vec<(Mismatch, &'static str)>,
    /// Steps not compared, by reason.
    pub skipped: Vec<String>,
    /// Whether the whole loop was compared, or why not.
    pub whole_loop: Result<(), String>,
    /// Reference inputs of disagreeing steps, for `--dump`.
    pub inputs: Vec<(String, J)>,
    pub errors: Vec<String>,
}

// ----- normalized actions -----

pub(crate) fn s(v: &J) -> String {
    match v {
        J::String(x) => x.clone(),
        J::Null => "-".into(),
        other => other.to_string(),
    }
}

/// The engine's actions of one check as comparable strings.
fn engine_actions(actions: &J) -> Vec<String> {
    let mut out = Vec::new();
    for a in actions.as_array().into_iter().flatten() {
        let line = match a["a"].as_str().unwrap_or("") {
            "move" => {
                let to = a["to"].as_str().unwrap_or("");
                if a["set_aside"] == true {
                    format!("set aside {}", s(&a["object"]))
                } else if to == "nowhere" {
                    format!("remove {}", s(&a["object"]))
                } else {
                    format!("move {} {} -> {}", s(&a["object"]), s(&a["cause"]), to)
                }
            }
            "cease" => format!("cease {}", s(&a["object"])),
            "counters" => format!(
                "counters {} {} {}",
                s(&a["object"]),
                s(&a["counter"]),
                s(&a["amount"])
            ),
            "unattach" => format!("unattach {}", s(&a["object"])),
            "regenerated" => format!("regenerated {}", s(&a["object"])),
            "unbestow" => format!("unbestow {}", s(&a["object"])),
            // Recorded for the decision's replay only.
            "loss_effect_used" => continue,
            "lost" => format!("lost {}", s(&a["player"])),
            "left" => format!("left {}", s(&a["player"])),
            "speed" => format!("speed {}", s(&a["player"])),
            "protector" => format!("protector {} {}", s(&a["battle"]), s(&a["player"])),
            "sector" => format!("sector {} {}", s(&a["object"]), s(&a["sector"])),
            other => format!("{other} {a}"),
        };
        out.push(line);
    }
    out.sort();
    out
}

/// A zone's name; scheme and planar decks are in the command zone (CR 904.4, 901.4).
fn zone_str(z: &mtg_settle_ref::Zone) -> String {
    match z {
        mtg_settle_ref::Zone::SchemeDeck | mtg_settle_ref::Zone::PlanarDeck => "command".into(),
        _ => s(&serde_json::to_value(z).unwrap_or(J::Null)),
    }
}

/// The reference's performed events as comparable strings (the same forms as
/// [`engine_actions`]).
fn reference_actions(performed: &[mtg_settle_ref::Performed]) -> Vec<String> {
    let mut out = Vec::new();
    // Objects the check itself made (a card put into a graveyard, then removed as its owner
    // left the game) are named by the object they were ("^<old id>"), as the engine's are.
    let minted: BTreeMap<u32, u32> = performed
        .iter()
        .filter_map(|p| match &p.event {
            Event::ZoneChange { object, new_id, .. } => Some((*new_id, *object)),
            _ => None,
        })
        .collect();
    let id = |x: &u32| -> String {
        match minted.get(x) {
            Some(o) => format!("^{o}"),
            None => x.to_string(),
        }
    };
    for p in performed {
        let rule = p.rule.as_str();
        let line = match &p.event {
            Event::ZoneChange {
                object,
                to,
                sacrificed,
                ..
            } => {
                let destroy_only = rule.split('+').all(|r| r == "704.5g" || r == "704.5h");
                if matches!(
                    to,
                    mtg_settle_ref::Zone::SchemeDeck | mtg_settle_ref::Zone::PlanarDeck
                ) {
                    out.push(format!("set aside {object}"));
                    continue;
                }
                let cause = if *sacrificed {
                    "sacrifice"
                } else if destroy_only {
                    "destroy"
                } else if rule == "704.6d" {
                    "commander"
                } else if rule.starts_with("704.5") || rule.starts_with("704.6") {
                    "state_based"
                } else {
                    "other"
                };
                format!("move {} {cause} -> {}", id(object), zone_str(to))
            }
            Event::Regenerated { object, .. } => format!("regenerated {object}"),
            Event::CeasedToExist { object } => format!("cease {}", id(object)),
            Event::CeasedToBeBestowed { object } => format!("unbestow {object}"),
            Event::LeftGameWithOwner { object, .. } => format!("remove {}", id(object)),
            Event::DungeonRemoved { object } => format!("remove {object}"),
            Event::Unattached { object, .. } => format!("unattach {object}"),
            Event::CountersRemoved {
                object,
                counter,
                amount,
            } => format!("counters {object} {counter} {amount}"),
            Event::PlayerLost { player, .. } => format!("lost {player}"),
            Event::PlayerLeftGame { player } => format!("left {player}"),
            Event::SpeedBecameOne { player } => format!("speed {player}"),
            Event::ProtectorChosen { battle, player } => format!("protector {battle} {player}"),
            Event::SectorChosen { object, sector } => format!(
                "sector {object} {}",
                s(&serde_json::to_value(sector).unwrap_or(J::Null))
            ),
            // Not actions of the engine's vocabulary: compared through their effects.
            Event::ControlReverted { .. }
            | Event::StackObjectCeasedToExist { .. }
            | Event::LossReplaced { .. }
            | Event::LifeBecame { .. }
            | Event::SchemeSetAside { .. }
            | Event::Planeswalked { .. }
            | Event::TriggerNotPut { .. }
            | Event::PoisonCountersLost { .. }
            | Event::CardsDrawn { .. } => continue,
            other => format!(
                "{} {}",
                rule,
                serde_json::to_string(other).unwrap_or_default()
            ),
        };
        out.push(line);
    }
    out.sort();
    out
}

/// A triggered ability as compared: (source, controller, label).
type Trig = (u32, u32, String);

fn trig_of_json(t: &J) -> Trig {
    (
        t["source"].as_u64().unwrap_or(0) as u32,
        t["controller"].as_u64().unwrap_or(0) as u32,
        t["label"].as_str().unwrap_or("").to_lowercase(),
    )
}

/// Labels are compared without case (a granted keyword's text may be "undying" where the
/// waiting ability's name is "Undying").
fn trig_of(t: &PendingTrigger) -> Trig {
    (t.source, t.controller, t.label.to_lowercase())
}

fn translated_set(state: &J) -> BTreeSet<(u32, String)> {
    state["translated"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            Some((
                x.get(0)?.as_u64()? as u32,
                x.get(1)?.as_str()?.to_lowercase(),
            ))
        })
        .collect()
}

/// Why the export left each triggered ability of a state untranslated, by (source, label).
fn untranslated_map(state: &J) -> BTreeMap<(u32, String), String> {
    state["untranslated"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| {
            Some((
                (
                    x.get(0)?.as_u64()? as u32,
                    x.get(1)?.as_str()?.to_lowercase(),
                ),
                x.get(2)?.as_str()?.to_string(),
            ))
        })
        .collect()
}

/// Why an untranslated ability that triggered has no translation (the export's reason, or
/// "not in the state" with its label: a delayed trigger, an ability of an object the
/// state doesn't list).
fn why_untranslated(why: &BTreeMap<(u32, String), String>, t: &Trig) -> String {
    match why.get(&(t.0, t.2.clone())) {
        Some(w) => w.clone(),
        None => format!(
            "not in the state: {}",
            t.2.chars().take(50).collect::<String>()
        ),
    }
}

fn sorted<T: Ord + Clone>(v: &[T]) -> Vec<T> {
    let mut v = v.to_vec();
    v.sort();
    v
}

// ----- decision replay -----

/// Answers the reference's decisions with what the engine did.
#[derive(Default, Clone)]
pub struct Replay {
    /// Objects the engine moved (a legend-rule or Role option it didn't keep).
    moved: BTreeSet<u32>,
    protectors: BTreeMap<u32, u32>,
    sectors: BTreeMap<u32, String>,
    commanders_moved: BTreeSet<u32>,
    /// Triggered abilities in the order the engine put them on the stack (consumed as
    /// matched).
    placed: Vec<Trig>,
    used: Vec<bool>,
    /// The owners of the commanders the engine moved (for the whole loop, where the
    /// reference's ids for objects that changed zones aren't the engine's).
    commander_owners: BTreeSet<u32>,
    loose: bool,
    /// Permanents the engine regenerated: true by a static ability, false by a shield.
    regenerated: BTreeMap<u32, bool>,
    /// One-shot loss replacements the engine used, by (player, label).
    loss_used: BTreeSet<(u32, String)>,
    /// Each player's one-shot loss replacements in the state, by (player, index).
    loss_labels: BTreeMap<(u32, usize), String>,
}

impl Replay {
    fn from_actions(actions: &J) -> Replay {
        let mut r = Replay::default();
        r.add_actions(actions);
        r
    }

    fn add_actions(&mut self, actions: &J) {
        for a in actions.as_array().into_iter().flatten() {
            let obj = a["object"].as_u64().map(|x| x as u32);
            match a["a"].as_str().unwrap_or("") {
                "move" => {
                    if let Some(o) = obj {
                        self.moved.insert(o);
                        if a["cause"] == "commander" {
                            self.commanders_moved.insert(o);
                            if let Some(p) = a["owner"].as_u64() {
                                self.commander_owners.insert(p as u32);
                            }
                        }
                    }
                }
                "protector" => {
                    if let (Some(b), Some(p)) = (a["battle"].as_u64(), a["player"].as_u64()) {
                        self.protectors.insert(b as u32, p as u32);
                    }
                }
                "sector" => {
                    if let (Some(o), Some(x)) = (obj, a["sector"].as_str()) {
                        self.sectors.insert(o, x.to_lowercase());
                    }
                }
                "regenerated" => {
                    if let Some(o) = obj {
                        self.regenerated.insert(o, a["by_static"] == true);
                    }
                }
                "loss_effect_used" => {
                    if let (Some(p), Some(l)) = (a["player"].as_u64(), a["label"].as_str()) {
                        self.loss_used.insert((p as u32, l.to_string()));
                    }
                }
                _ => {}
            }
        }
    }

    /// The labels of the players' one-shot loss replacements in `state`.
    fn add_state(&mut self, state: &J) {
        for p in state["players"].as_array().into_iter().flatten() {
            let id = p["id"].as_u64().unwrap_or(0) as u32;
            for (i, e) in p["loss_replacements"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                self.loss_labels
                    .insert((id, i), e["label"].as_str().unwrap_or("").to_string());
            }
        }
    }

    fn add_placed(&mut self, placed: &J) {
        for t in placed.as_array().into_iter().flatten() {
            self.placed.push(trig_of_json(t));
            self.used.push(false);
        }
    }

    /// The position of the first unused placed ability matching `t` (by source too, then
    /// by controller and label only).
    fn position(&mut self, t: &Trig) -> Option<usize> {
        let exact = (0..self.placed.len()).find(|&i| !self.used[i] && self.placed[i] == *t);
        let loose = || {
            (0..self.placed.len())
                .find(|&i| !self.used[i] && self.placed[i].1 == t.1 && self.placed[i].2 == t.2)
        };
        let i = exact.or_else(loose)?;
        self.used[i] = true;
        Some(i)
    }
}

impl Policy for Replay {
    fn decide(&mut self, d: &Decision) -> Option<Answer> {
        match d {
            Decision::LegendRule { options, .. } | Decision::RoleToKeep { options, .. } => options
                .iter()
                .find(|o| !self.moved.contains(o))
                .map(|id| Answer::Object { id: *id }),
            Decision::Protector { battle, .. } => self
                .protectors
                .get(battle)
                .map(|p| Answer::Player { id: *p }),
            Decision::Sector { object, .. } => {
                let s = self.sectors.get(object)?;
                serde_json::from_value(json!(s))
                    .ok()
                    .map(|sector| Answer::Sector { sector })
            }
            Decision::CommanderToCommandZone { object, player } => Some(Answer::Yes {
                yes: self.commanders_moved.contains(object)
                    || (self.loose && self.commander_owners.contains(player)),
            }),
            // CR 616.1: a static "regenerate it" or a shield; what the engine used.
            Decision::RegenerationReplacement { object, .. } => self
                .regenerated
                .get(object)
                .map(|by_static| Answer::Yes { yes: *by_static }),
            // CR 616.1: the loss replacement the engine applied: a static one whose source
            // the check moved (exiled, shuffled away), or a one-shot effect it used up.
            Decision::LossReplacement { options, .. } => options
                .iter()
                .position(|o| match o {
                    mtg_settle_ref::LossReplacementRef::Static { source } => {
                        self.moved.contains(source)
                    }
                    mtg_settle_ref::LossReplacementRef::Effect { player, index } => self
                        .loss_labels
                        .get(&(*player, *index))
                        .is_some_and(|l| self.loss_used.contains(&(*player, l.clone()))),
                })
                .map(|index| Answer::Index { index }),
            Decision::TriggerOrder { triggers, .. } => {
                let mut keyed: Vec<(usize, usize)> = triggers
                    .iter()
                    .enumerate()
                    .map(|(i, t)| (self.position(&trig_of(t)).unwrap_or(usize::MAX), i))
                    .collect();
                keyed.sort();
                Some(Answer::Order {
                    order: keyed.into_iter().map(|(_, i)| i).collect(),
                })
            }
        }
    }
}

// ----- comparing a record -----

/// Sector designations are lost as soon as no player controls a permanent with space sculptor
/// or an ability whose source has it (CR 702.158b). That isn't a state-based action, and the
/// reference doesn't do it (its README's list of what it doesn't cover), but the recorded
/// actions of a check show it: what the check `after` is the state after would lose so is
/// added to the reference's actions, and a sector it chose then is lost at once.
fn sectors_lost(before: &J, after: &State, actions: &mut Vec<String>) {
    let on_battlefield =
        |o: &&mtg_settle_ref::Object| o.zone == mtg_settle_ref::Zone::Battlefield && !o.phased_out;
    let permanent = (after.objects.iter().filter(on_battlefield)).any(|o| o.space_sculptor);
    let ability = before["stack"].as_array().into_iter().flatten().any(|s| {
        let left = |p: &mtg_settle_ref::Player| p.left_game && s["controller"] == json!(p.id);
        s["space_sculptor"] == true && !after.players.iter().any(left)
    });
    if permanent || ability {
        return;
    }
    actions.retain(|a| !a.starts_with("sector "));
    for o in before["objects"].as_array().into_iter().flatten() {
        let still = |x: &mtg_settle_ref::Object| {
            o["id"] == json!(x.id) && x.zone == mtg_settle_ref::Zone::Battlefield
        };
        if o["zone"] == "battlefield" && !o["sector"].is_null() && after.objects.iter().any(still) {
            actions.push(format!("sector {} -", s(&o["id"])));
        }
    }
    actions.sort();
}

fn parse_state(v: &J) -> Result<State, String> {
    serde_json::from_value(v.clone()).map_err(|e| format!("reference rejected the state: {e}"))
}

fn input_json(state: &J, mode: &str, decisions: &[mtg_settle_ref::DecisionRecord]) -> J {
    let answers: Vec<&Answer> = decisions.iter().map(|d| &d.answer).collect();
    json!({"mode": mode, "state": state, "answers": answers})
}

/// The orders of recorded waiting abilities (they name each in the engine).
fn orders(list: &[J]) -> BTreeSet<u64> {
    list.iter().filter_map(|t| t["order"].as_u64()).collect()
}

/// A recorded state without the waiting abilities of these orders.
fn without(state: &J, gone: &BTreeSet<u64>) -> J {
    let mut state = state.clone();
    if let Some(p) = state["pending_triggers"].as_array_mut() {
        p.retain(|t| !t["order"].as_u64().is_some_and(|o| gone.contains(&o)));
    }
    state
}

/// Compares the state triggers the engine found as it looked at a game state (CR 603.8) with
/// those the reference finds in it (`state`: before the look, so without them waiting).
fn compare_look(
    step: &str,
    state: &J,
    found: &[J],
    out: &mut Outcome,
    untranslated_fired: &mut Option<String>,
) {
    let Ok(st) = parse_state(state) else {
        return;
    };
    out.steps_compared += 1;
    let reference = sorted(
        &mtg_settle_ref::triggers::detect_state(&st)
            .iter()
            .map(trig_of)
            .collect::<Vec<_>>(),
    );
    let translated = translated_set(state);
    let why = untranslated_map(state);
    let mut engine: Vec<Trig> = Vec::new();
    for t in found {
        let tr = trig_of_json(t);
        if translated.contains(&(tr.0, tr.2.clone())) {
            engine.push(tr);
        } else if untranslated_fired.is_none() {
            *untranslated_fired = Some(why_untranslated(&why, &tr));
        }
    }
    let engine = sorted(&engine);
    if engine != reference {
        out.mismatches.push(Mismatch {
            step: step.into(),
            field: "triggered".into(),
            engine: json!(engine),
            reference: json!(reference),
        });
        out.inputs
            .push((step.into(), input_json(state, "check", &[])));
    }
}

/// Compares one recorded settle loop (see the module docs).
pub fn compare_record(rec: &J) -> Outcome {
    let mut out = Outcome {
        steps_compared: 0,
        mismatches: Vec::new(),
        known: Vec::new(),
        skipped: Vec::new(),
        whole_loop: Ok(()),
        inputs: Vec::new(),
        errors: Vec::new(),
    };
    // The looks at states about to change again (CR 603.8, 610.3) are compared on their own;
    // here by the index of the step they come right before.
    let mut steps: Vec<&J> = Vec::new();
    let mut moments: BTreeMap<usize, Vec<&J>> = BTreeMap::new();
    for s in rec["steps"].as_array().into_iter().flatten() {
        if s["at"] == "moment" {
            moments.entry(steps.len()).or_default().push(s);
        } else {
            steps.push(s);
        }
    }
    let tops: Vec<usize> = (0..steps.len())
        .filter(|&i| steps[i]["at"] == "top")
        .collect();
    let mut check_no = 0;
    let mut place_no = 0;
    let mut untranslated_fired: Option<String> = None;
    let new_of = |step: &J| step["new"].as_array().cloned().unwrap_or_default();
    // What those looks found, which the steps around them list as waiting.
    let mut momentary: BTreeSet<u64> = BTreeSet::new();
    for (n, m) in moments.values().flatten().enumerate() {
        let found = new_of(m);
        if let Some(r) = m["skip"].as_str() {
            out.skipped.push(r.into());
        } else if m["game_over"] != true {
            compare_look(
                &format!("momentary state {}", n + 1),
                &without(&m["state"], &orders(&found)),
                &found,
                &mut out,
                &mut untranslated_fired,
            );
        }
        momentary.extend(orders(&found));
    }
    let apart = |found: Vec<J>| -> Vec<J> {
        let of_a_moment = |t: &J| t["order"].as_u64().is_some_and(|o| momentary.contains(&o));
        found.into_iter().filter(|t| !of_a_moment(t)).collect()
    };
    // The state triggers the engine found in the state the loop started from (CR 603.8),
    // before the first top: from that top's state without them.
    let start = steps
        .first()
        .filter(|s| s["at"] == "state_triggers" && s["start"] == true)
        .map(|s| new_of(s));
    let first_state = tops
        .first()
        .map(|&t| steps[t])
        .filter(|t| t["skip"].is_null() && t["game_over"] != true)
        .and_then(|t| t.get("state"));
    if let (Some(start), Some(sj)) = (start, first_state) {
        compare_look(
            "state triggers at the start",
            &without(sj, &orders(&start)),
            &start,
            &mut out,
            &mut untranslated_fired,
        );
    }
    for (k, &ti) in tops.iter().enumerate() {
        let top = steps[ti];
        let next_top = tops.get(k + 1).map(|&j| steps[j]);
        // The first state recorded after the check: a momentary one before what follows it
        // (the check left it so), or else the next top's.
        let left = tops
            .get(k + 1)
            .and_then(|j| moments.get(j)?.first().copied())
            .or(next_top);
        let state_j = top.get("state");
        let skip = top["skip"].as_str().map(String::from);
        let mut i = ti + 1;
        // The check.
        let Some(check) = steps.get(i).filter(|s| s["at"] == "check") else {
            continue; // the game ended before this check
        };
        check_no += 1;
        i += 1;
        let performed = check["performed"].as_bool().unwrap_or(false);
        // The state triggers the engine found in the state after a check that performed
        // something (CR 603.8, the state between two checks): compared apart.
        let between: Vec<J> = steps
            .get(i)
            .filter(|s| s["at"] == "state_triggers" && s["between"] == true)
            .map(|s| apart(new_of(s)))
            .unwrap_or_default();
        // What the check triggered: the engine's new waiting abilities at the next top.
        let mut before: BTreeSet<u64> = top["pending"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|t| t["order"].as_u64())
            .collect();
        before.extend(orders(&between));
        before.extend(&momentary);
        let translated = state_j.map(translated_set).unwrap_or_default();
        let why = state_j.map(untranslated_map).unwrap_or_default();
        let mut engine_new: Vec<Trig> = Vec::new();
        if performed {
            for t in next_top
                .and_then(|n| n["pending"].as_array())
                .into_iter()
                .flatten()
            {
                if before.contains(&t["order"].as_u64().unwrap_or(0)) {
                    continue;
                }
                let tr = trig_of_json(t);
                if translated.contains(&(tr.0, tr.2.clone())) {
                    engine_new.push(tr);
                } else if untranslated_fired.is_none() {
                    untranslated_fired = Some(why_untranslated(&why, &tr));
                }
            }
        }
        let step_name = format!("check {check_no}");
        match (&skip, state_j) {
            (Some(r), _) => out.skipped.push(r.clone()),
            (None, Some(sj)) => match parse_state(sj) {
                Err(e) => out.errors.push(e),
                Ok(mut st) => {
                    out.steps_compared += 1;
                    let mut policy = Replay::from_actions(&check["actions"]);
                    policy.add_state(sj);
                    let res = mtg_settle_ref::check_once(&mut st, &mut policy);
                    let mut performed_ref = Vec::new();
                    let mut trig_ref: Vec<Trig> = Vec::new();
                    for e in &res.log {
                        match e {
                            LogEntry::Check { performed, .. } => {
                                performed_ref.extend(performed.iter().cloned())
                            }
                            LogEntry::Triggered { triggers } => {
                                trig_ref.extend(triggers.iter().map(trig_of))
                            }
                            _ => {}
                        }
                    }
                    let mut ea = engine_actions(&check["actions"]);
                    let mut ra = reference_actions(&performed_ref);
                    sectors_lost(sj, &st, &mut ra);
                    // When the game ends, whether the losers also "left" isn't compared
                    // (CR 104.2a: the game is over), nor whether what was attached to them
                    // became unattached as they left (701.3d, 800.4a).
                    if res.game_over.is_some() || next_top.is_some_and(|n| n["game_over"] == true) {
                        let on_players: BTreeSet<String> = sj["objects"]
                            .as_array()
                            .into_iter()
                            .flatten()
                            .filter(|o| o["attached_to"].get("player").is_some())
                            .filter_map(|o| o["id"].as_u64())
                            .map(|id| format!("unattach {id}"))
                            .collect();
                        ea.retain(|a| !a.starts_with("left ") && !on_players.contains(a));
                        ra.retain(|a| !a.starts_with("left ") && !on_players.contains(a));
                    }
                    let before_len = out.mismatches.len();
                    if ea != ra {
                        out.mismatches.push(Mismatch {
                            step: step_name.clone(),
                            field: "actions".into(),
                            engine: json!(ea),
                            reference: json!(ra),
                        });
                    }
                    // Triggers are compared when the engine's next state shows them. Those
                    // of a player who left the game in this check aren't (800.4d: neither
                    // side puts them on the stack; the engine doesn't keep them waiting).
                    if performed && next_top.is_some() {
                        let gone: BTreeSet<u32> = st
                            .players
                            .iter()
                            .filter(|p| p.left_game)
                            .map(|p| p.id)
                            .collect();
                        trig_ref.retain(|t| !gone.contains(&t.1));
                        engine_new.retain(|t| !gone.contains(&t.1));
                        let et = sorted(&engine_new);
                        let rt = sorted(&trig_ref);
                        if et != rt {
                            out.mismatches.push(Mismatch {
                                step: step_name.clone(),
                                field: "triggered".into(),
                                engine: json!(et),
                                reference: json!(rt),
                            });
                        }
                        // State triggers in the state the check left (CR 603.8), from the
                        // engine's own state: the next one recorded, without the abilities
                        // this look added, or one after it (characteristics are the caller's
                        // in the reference, so its own state after the check doesn't see a
                        // static ability's effect end).
                        let after = left
                            .filter(|n| n["skip"].is_null() && n["game_over"] != true)
                            .and_then(|n| Some((n.get("state")?, orders(&new_of(n)))));
                        if let (None, Some((sj, mut later))) = (&res.game_over, after) {
                            later.extend(orders(&between));
                            compare_look(
                                &format!("state triggers after {step_name}"),
                                &without(sj, &later),
                                &between,
                                &mut out,
                                &mut untranslated_fired,
                            );
                        }
                    }
                    let eo = rec["result"].clone();
                    let game_over_engine = next_top.map(|n| n["game_over"] == true);
                    if let Some(over) = game_over_engine {
                        if over != res.game_over.is_some() {
                            out.mismatches.push(Mismatch {
                                step: step_name.clone(),
                                field: "game_over".into(),
                                engine: if over { eo } else { J::Null },
                                reference: json!(res.game_over),
                            });
                        }
                    }
                    if out.mismatches.len() > before_len {
                        out.inputs
                            .push((step_name.clone(), input_json(sj, "check", &res.decisions)));
                    }
                }
            },
            (None, None) => out.skipped.push("no state".into()),
        }
        if performed {
            continue;
        }
        // State triggers.
        let mut state_new: Vec<J> = Vec::new();
        if let Some(st_step) = steps.get(i).filter(|s| s["at"] == "state_triggers") {
            i += 1;
            state_new = st_step["new"].as_array().cloned().unwrap_or_default();
            if let (None, Some(sj)) = (&skip, state_j) {
                compare_look(
                    &format!("state triggers {check_no}"),
                    sj,
                    &apart(state_new.clone()),
                    &mut out,
                    &mut untranslated_fired,
                );
            }
        }
        // Placement.
        if let Some(pl) = steps.get(i).filter(|s| s["at"] == "place") {
            place_no += 1;
            let step_name = format!("placement {place_no}");
            let (None, Some(sj)) = (&skip, state_j) else {
                continue;
            };
            let mut sj = sj.clone();
            let mut pending = top["pending"].as_array().cloned().unwrap_or_default();
            pending.extend(state_new.iter().cloned());
            // The abilities that triggered on one of these triggering (CR 603.3b's second
            // part): the engine sees them as the first is put on the stack; the reference
            // takes them as waiting, flagged for the second part.
            pending.extend(pl["second"].as_array().cloned().unwrap_or_default());
            sj["pending_triggers"] = J::Array(pending.clone());
            let Ok(mut st) = parse_state(&sj) else {
                out.errors
                    .push("reference rejected the placement state".into());
                continue;
            };
            out.steps_compared += 1;
            let mut policy = Replay::default();
            policy.add_placed(&pl["placed"]);
            let mut decisions = Vec::new();
            let (placements, _dropped) =
                mtg_settle_ref::triggers::put_on_stack(&mut st, &mut policy, &mut decisions);
            let engine_placed: Vec<Trig> = pl["placed"]
                .as_array()
                .into_iter()
                .flatten()
                .map(trig_of_json)
                .collect();
            // Abilities the engine removed for lack of targets (CR 603.3d) aren't on its
            // stack: leave them out of the reference's order too.
            let mut removed: Vec<Trig> = pending.iter().map(trig_of_json).collect();
            for t in &engine_placed {
                if let Some(p) = removed.iter().position(|x| x == t) {
                    removed.remove(p);
                }
            }
            let mut ref_placed: Vec<Trig> = Vec::new();
            for p in &placements {
                for t in &p.triggers {
                    let tr = trig_of(t);
                    if let Some(x) = removed.iter().position(|r| *r == tr) {
                        removed.remove(x);
                        continue;
                    }
                    ref_placed.push(tr);
                }
            }
            if engine_placed != ref_placed {
                out.mismatches.push(Mismatch {
                    step: step_name.clone(),
                    field: "stack order".into(),
                    engine: json!(engine_placed),
                    reference: json!(ref_placed),
                });
                out.inputs
                    .push((step_name, input_json(&sj, "settle", &decisions)));
            }
        }
    }
    // What a momentary look before the first top found is among that top's waiting abilities;
    // the reference's own loop, which returns nothing, doesn't see the later ones.
    let after_the_start = tops.first().map_or(0, |t| t + 1);
    let mut later = moments.range(after_the_start..).flat_map(|(_, m)| m);
    out.whole_loop = if later.any(|m| !new_of(m).is_empty()) {
        Err("a state trigger in a state before or after what an \"until\" effect returned (610.3, not modelled)".into())
    } else {
        whole_loop(rec, &steps, untranslated_fired, &mut out)
    };
    out
}

/// Fields of a permanent the reference doesn't recompute between checks: if one changes
/// during the engine's loop, the whole loop isn't compared.
const FIXED: [&str; 18] = [
    "name",
    "controller",
    "default_controller",
    "card_types",
    "supertypes",
    "subtypes",
    "colors",
    "power",
    "toughness",
    "indestructible",
    "statics",
    "triggers",
    "enchant",
    "protections",
    "max_counters",
    "cant_be_regenerated",
    "phased_out",
    "keywords",
];

fn fixed_of(o: &J) -> J {
    let mut m = serde_json::Map::new();
    for k in FIXED {
        let mut v = o.get(k).cloned().unwrap_or(J::Null);
        // The reference records "triggered this turn" itself as an ability triggers.
        if k == "triggers" {
            for t in v.as_array_mut().into_iter().flatten() {
                if let Some(t) = t.as_object_mut() {
                    t.remove("triggered_this_turn");
                }
            }
        }
        m.insert(k.into(), v);
    }
    J::Object(m)
}

/// Objects of a state by id (synthetic emblems by owner and abilities).
fn objects_by_id(state: &J) -> BTreeMap<String, J> {
    let mut m = BTreeMap::new();
    for o in state["objects"].as_array().into_iter().flatten() {
        let key = if o["name"] == "(engine: player effects)" {
            format!("emblem {} {}", o["owner"], o["statics"])
        } else {
            s(&o["id"])
        };
        m.insert(key, o.clone());
    }
    m
}

fn whole_loop(
    rec: &J,
    steps: &[&J],
    untranslated_fired: Option<String>,
    out: &mut Outcome,
) -> Result<(), String> {
    let tops: Vec<&J> = steps.iter().copied().filter(|s| s["at"] == "top").collect();
    let Some(first) = tops.first() else {
        return Err("no state".into());
    };
    // The engine checks 1,000 times, then ends a loop that would go on forever in a draw
    // (CR 104.4b; Lich's Mirror controlled by a player who doesn't own it, its ruling); the
    // reference doesn't model 104.4b and stops with an error after 10,000 iterations (its
    // README, "Not covered"). The steps are compared all the same.
    if tops.len() >= 1000 {
        return Err("an endless loop the engine ended in a draw (104.4b, not modelled)".into());
    }
    if let Some(r) = tops.iter().find_map(|t| t["skip"].as_str()) {
        return Err(format!("a state was skipped: {r}"));
    }
    if let Some(l) = untranslated_fired {
        return Err(format!(
            "an untranslated ability triggered during the loop: {l}"
        ));
    }
    let s0 = &first["state"];
    let objs0 = objects_by_id(s0);
    for t in tops.iter().skip(1) {
        let objs = objects_by_id(&t["state"]);
        for (k, o) in &objs {
            if k.starts_with("emblem") {
                if !objs0.contains_key(k) {
                    return Err("a player effect changed during the loop".into());
                }
                continue;
            }
            if o["zone"] != "battlefield" {
                continue;
            }
            if let Some(o0) = objs0.get(k) {
                if o0["zone"] == "battlefield" && fixed_of(o0) != fixed_of(o) {
                    return Err("characteristics changed during the loop".into());
                }
            }
        }
        for k in objs0.keys().filter(|k| k.starts_with("emblem")) {
            if !objs.contains_key(k) {
                return Err("a player effect changed during the loop".into());
            }
        }
        // Life totals the loop doesn't change itself (no replacement effects are exported).
        if t["state"]["players"] != s0["players"] {
            let strip = |v: &J| -> J {
                let mut v = v.clone();
                for p in v.as_array_mut().into_iter().flatten() {
                    if let Some(m) = p.as_object_mut() {
                        m.remove("left_game");
                        m.remove("lost");
                        m.remove("drew_from_empty_library");
                        m.remove("speed");
                    }
                }
                v
            };
            if strip(&t["state"]["players"]) != strip(&s0["players"]) {
                return Err("players changed during the loop".into());
            }
        }
    }
    let Ok(mut st) = parse_state(s0) else {
        return Err("reference rejected the state".into());
    };
    // The engine's whole-loop decisions.
    let mut policy = Replay {
        loose: true,
        ..Default::default()
    };
    policy.add_state(s0);
    let mut engine_moves: Vec<(u32, u32, String)> = Vec::new(); // old, new, to
    let mut engine_placed: Vec<Trig> = Vec::new();
    let mut removed_all: Vec<Trig> = Vec::new();
    let mut pending: Vec<Trig> = first["pending"]
        .as_array()
        .into_iter()
        .flatten()
        .map(trig_of_json)
        .collect();
    for (k, st_) in steps.iter().enumerate() {
        match st_["at"].as_str().unwrap_or("") {
            "check" => {
                policy.add_actions(&st_["actions"]);
                for a in st_["actions"].as_array().into_iter().flatten() {
                    if a["a"] == "cease" {
                        engine_moves.push((
                            a["object"].as_u64().unwrap_or(0) as u32,
                            u32::MAX,
                            "nowhere".into(),
                        ));
                    }
                    if a["a"] == "move" {
                        // "^<old>": the object an earlier move of this check made from <old>.
                        let object = match a["object"].as_str().and_then(|x| x.strip_prefix('^')) {
                            Some(old) => {
                                let old: u32 = old.parse().unwrap_or(0);
                                engine_moves
                                    .iter()
                                    .rev()
                                    .find(|(o, _, _)| *o == old)
                                    .map(|(_, n, _)| *n)
                                    .unwrap_or(0)
                            }
                            None => a["object"].as_u64().unwrap_or(0) as u32,
                        };
                        engine_moves.push((
                            object,
                            a["new"].as_u64().unwrap_or(u64::MAX) as u32,
                            a["to"].as_str().unwrap_or("").to_string(),
                        ));
                    }
                }
            }
            "top" if k > 0 => {
                let after_placement = steps[..k]
                    .iter()
                    .rev()
                    .find(|s| s["at"] != "top")
                    .is_some_and(|s| s["at"] == "place");
                for t in st_["pending"].as_array().into_iter().flatten() {
                    let tr = trig_of_json(t);
                    if !pending.contains(&tr) {
                        if after_placement {
                            // Triggered by abilities being put on the stack (their
                            // targets, 603.3d): outside the reference's model.
                            return Err(
                                "an ability triggered as abilities were put on the stack".into()
                            );
                        }
                        pending.push(tr);
                    }
                }
            }
            // Those found as the loop started are among the first top's waiting abilities.
            "state_triggers" if st_["start"] != true => {
                pending.extend(
                    st_["new"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(trig_of_json),
                );
            }
            "place" => {
                if st_["second"].as_array().is_some_and(|v| !v.is_empty()) {
                    // The reference doesn't derive these from the abilities given to it as
                    // waiting (its reading 15).
                    return Err(
                        "an ability triggered on another ability triggering (603.3b)".into(),
                    );
                }
                policy.add_placed(&st_["placed"]);
                let placed: Vec<Trig> = st_["placed"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(trig_of_json)
                    .collect();
                let mut rem = std::mem::take(&mut pending);
                for t in &placed {
                    if let Some(p) = rem.iter().position(|x| x == t) {
                        rem.remove(p);
                    }
                }
                removed_all.extend(rem);
                engine_placed.extend(placed);
            }
            _ => {}
        }
    }
    if !removed_all.is_empty() {
        // What the engine did next depends on an ability it removed (a Saga whose final
        // chapter ability left the stack this way is sacrificed, 704.5s).
        return Err("a triggered ability was removed for lack of targets (603.3d)".into());
    }
    let res = mtg_settle_ref::settle(&mut st, &mut policy);
    out.steps_compared += 1;
    if let Some(e) = &res.error {
        out.errors.push(format!("reference loop error: {e}"));
        return Ok(());
    }
    // Id mapping: the reference's new ids to the engine's, by the old id both moved.
    let mut ref_moves: Vec<(u32, u32, String)> = Vec::new();
    for e in &res.log {
        if let LogEntry::Check { performed, .. } = e {
            for p in performed {
                match &p.event {
                    Event::ZoneChange {
                        object, new_id, to, ..
                    } => ref_moves.push((*object, *new_id, zone_str(to))),
                    Event::LeftGameWithOwner { object, .. }
                    | Event::CeasedToExist { object }
                    | Event::DungeonRemoved { object } => {
                        ref_moves.push((*object, u32::MAX, "nowhere".into()))
                    }
                    _ => {}
                }
            }
        }
    }
    let mut map: BTreeMap<u32, u32> = BTreeMap::new();
    for (old, new, _) in &ref_moves {
        if let Some((_, enew, _)) = engine_moves.iter().find(|(o, _, _)| o == old) {
            map.insert(*new, *enew);
        }
    }
    let mapped = |id: u32| -> u32 { map.get(&id).copied().unwrap_or(id) };
    let mut mism = Vec::new();
    // Final zones of the first state's objects.
    let final_zone = |moves: &[(u32, u32, String)], id: u32, zone: &str| -> String {
        let mut cur = id;
        let mut z = zone.to_string();
        let mut seen = BTreeSet::new();
        while let Some((_, new, to)) = moves.iter().find(|(o, _, _)| *o == cur) {
            if !seen.insert(cur) {
                break;
            }
            cur = *new;
            z = to.clone();
        }
        z
    };
    let mut zones_e = BTreeMap::new();
    let mut zones_r = BTreeMap::new();
    for o in s0["objects"].as_array().into_iter().flatten() {
        let Some(id) = o["id"].as_u64() else { continue };
        let zone = o["zone"].as_str().unwrap_or("");
        let ze = final_zone(&engine_moves, id as u32, zone);
        let zr = final_zone(&ref_moves, id as u32, zone);
        if ze != zr {
            zones_e.insert(id, ze);
            zones_r.insert(id, zr);
        }
    }
    if !zones_e.is_empty() {
        mism.push(Mismatch {
            step: "loop".into(),
            field: "final zones".into(),
            engine: json!(zones_e),
            reference: json!(zones_r),
        });
    }
    // Abilities put on the stack, in order: from the log, not from the stack the loop leaves,
    // which has lost the objects of the players who left the game (CR 800.4a).
    let mut ref_placed: Vec<Trig> = Vec::new();
    let put = res.log.iter().filter_map(|e| match e {
        LogEntry::PutOnStack { placement } => Some(&placement.triggers),
        _ => None,
    });
    for t in put.flatten() {
        let (source, controller, label) = trig_of(t);
        let tr = (mapped(source), controller, label);
        if let Some(x) = removed_all.iter().position(|r| *r == tr) {
            removed_all.remove(x);
            continue;
        }
        ref_placed.push(tr);
    }
    if ref_placed != engine_placed {
        mism.push(Mismatch {
            step: "loop".into(),
            field: "stack order".into(),
            engine: json!(engine_placed),
            reference: json!(ref_placed),
        });
    }
    // The outcome.
    let eo = &rec["result"];
    let ro = res
        .game_over
        .as_ref()
        .map(|o| json!({"winners": o.winners, "draw": o.draw}));
    let eo_norm = if eo.is_null() {
        None
    } else {
        let mut w: Vec<u64> = eo["winners"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_u64())
            .collect();
        w.sort();
        Some(json!({"winners": w, "draw": eo["draw"]}))
    };
    let ro_norm = ro.map(|o| {
        let mut w: Vec<u64> = o["winners"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_u64())
            .collect();
        w.sort();
        json!({"winners": w, "draw": o["draw"]})
    });
    if eo_norm != ro_norm {
        mism.push(Mismatch {
            step: "loop".into(),
            field: "outcome".into(),
            engine: json!(eo_norm),
            reference: json!(ro_norm),
        });
    }
    if !mism.is_empty() {
        out.inputs
            .push(("loop".into(), input_json(s0, "settle", &res.decisions)));
    }
    out.mismatches.extend(mism);
    Ok(())
}

// ----- tallies -----

#[derive(Default)]
pub struct Tally {
    /// Settle loops seen.
    pub records: usize,
    /// Steps compared (checks, state-trigger checks, placements, whole loops).
    pub steps: usize,
    pub loops: usize,
    /// Records with no unexplained disagreement.
    pub agreed: usize,
    pub disagreed: usize,
    pub skipped: BTreeMap<String, usize>,
    pub loop_skipped: BTreeMap<String, usize>,
    pub errors: BTreeMap<String, usize>,
    pub readings: BTreeMap<String, usize>,
    pub groups: BTreeMap<String, (usize, String)>,
    pub reports: Vec<String>,
    pub known_reports: Vec<String>,
}

pub struct Opts {
    pub show: usize,
    pub dump: Option<String>,
    pub quiet: bool,
    pub show_known: bool,
}

impl Opts {
    fn copy(&self) -> Opts {
        Opts {
            show: self.show,
            dump: self.dump.clone(),
            quiet: self.quiet,
            show_known: self.show_known,
        }
    }
}

fn sanitize(label: &str) -> String {
    label
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect()
}

impl Tally {
    pub fn skip(&mut self, why: &str) {
        *self.skipped.entry(why.to_string()).or_default() += 1;
    }

    pub fn error(&mut self, what: &str) {
        *self
            .errors
            .entry(what.chars().take(160).collect())
            .or_default() += 1;
    }

    /// Compares one record and adds its outcome.
    pub fn record(&mut self, label: &str, rec: &J, opts: &Opts) {
        let mut out = compare_record(rec);
        known::explain(rec, &mut out);
        self.records += 1;
        self.steps += out.steps_compared;
        for r in &out.skipped {
            self.skip(r);
        }
        for e in &out.errors {
            self.error(e);
        }
        match &out.whole_loop {
            Ok(()) => self.loops += 1,
            Err(r) => *self.loop_skipped.entry(r.clone()).or_default() += 1,
        }
        let mut ids: Vec<&str> = out.known.iter().map(|(_, r)| *r).collect();
        ids.sort();
        ids.dedup();
        for r in ids {
            *self.readings.entry(r.to_string()).or_default() += 1;
        }
        if opts.show_known {
            for (m, r) in &out.known {
                self.known_reports.push(format!(
                    "=== {label}\n  {}: {}: engine {} | reference {}\n    explained by: {r}",
                    m.step, m.field, m.engine, m.reference
                ));
            }
        }
        if !out.errors.is_empty() {
            if self.reports.len() < opts.show {
                self.reports
                    .push(format!("=== {label}\n  errors: {:?}\n", out.errors));
            }
            if let Some(dir) = &opts.dump {
                let _ = std::fs::create_dir_all(dir);
                let file = format!("{}/{}.json", dir, sanitize(label));
                let _ = std::fs::write(
                    file,
                    serde_json::to_string_pretty(&json!({"label": label, "record": rec}))
                        .unwrap_or_default(),
                );
            }
        }
        if out.mismatches.is_empty() {
            self.agreed += 1;
            return;
        }
        self.disagreed += 1;
        let mut fields: Vec<String> = out
            .mismatches
            .iter()
            .map(|m| format!("{}: {}", m.step.split(' ').next().unwrap_or(""), m.field))
            .collect();
        fields.sort();
        fields.dedup();
        let key = fields.join("; ");
        let e = self.groups.entry(key).or_insert((0, label.to_string()));
        e.0 += 1;
        if let Some(dir) = &opts.dump {
            let _ = std::fs::create_dir_all(dir);
            let inputs: BTreeMap<String, J> = out.inputs.iter().cloned().collect();
            let file = format!("{}/{}.json", dir, sanitize(label));
            let _ = std::fs::write(
                file,
                serde_json::to_string_pretty(
                    &json!({"label": label, "record": rec, "inputs": inputs}),
                )
                .unwrap_or_default(),
            );
        }
        if e.0 == 1 && self.reports.len() < opts.show {
            self.reports.push(describe(label, rec, &out));
        }
    }

    pub fn merge(&mut self, o: Tally) {
        self.records += o.records;
        self.steps += o.steps;
        self.loops += o.loops;
        self.agreed += o.agreed;
        self.disagreed += o.disagreed;
        for (k, v) in o.skipped {
            *self.skipped.entry(k).or_default() += v;
        }
        for (k, v) in o.loop_skipped {
            *self.loop_skipped.entry(k).or_default() += v;
        }
        for (k, v) in o.errors {
            *self.errors.entry(k).or_default() += v;
        }
        for (k, v) in o.readings {
            *self.readings.entry(k).or_default() += v;
        }
        for (k, (n, l)) in o.groups {
            let e = self.groups.entry(k).or_insert((0, l));
            e.0 += n;
        }
        self.reports.extend(o.reports);
        self.known_reports.extend(o.known_reports);
    }

    pub fn print(&self, what: &str, quiet: bool) {
        if !quiet {
            for r in &self.reports {
                println!("{r}");
            }
        }
        for r in &self.known_reports {
            println!("{r}");
        }
        println!("## {what}");
        println!(
            "settle loops: {} ({} agree, {} disagree); steps compared: {}; whole loops compared: {}",
            self.records, self.agreed, self.disagreed, self.steps, self.loops
        );
        if !self.readings.is_empty() {
            println!("loops with disagreements explained by registered readings or named harness limits:");
            for (k, v) in &self.readings {
                println!("  {v:>6}  {k}");
            }
        }
        let skipped: usize = self.skipped.values().sum();
        println!("steps skipped {skipped}:");
        let mut sk: Vec<_> = self.skipped.iter().collect();
        sk.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in sk {
            println!("  {v:>6}  {k}");
        }
        let lskipped: usize = self.loop_skipped.values().sum();
        println!("whole loops not compared {lskipped}:");
        let mut sk: Vec<_> = self.loop_skipped.iter().collect();
        sk.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in sk {
            println!("  {v:>6}  {k}");
        }
        if !self.errors.is_empty() {
            println!("errors:");
            for (k, v) in &self.errors {
                println!("  {v:>6}  {k}");
            }
        }
        if !self.groups.is_empty() {
            println!("disagreements by kind ({}):", self.groups.len());
            let mut gs: Vec<_> = self.groups.iter().collect();
            gs.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
            for (k, (n, l)) in gs {
                println!("  {n:>6}  {k}   [e.g. {l}]");
            }
        }
    }
}

/// A disagreement in full: each mismatch, and the names of the objects involved.
pub fn describe(label: &str, rec: &J, out: &Outcome) -> String {
    let mut names: BTreeMap<u64, String> = BTreeMap::new();
    for t in rec["steps"].as_array().into_iter().flatten() {
        for o in t["state"]["objects"].as_array().into_iter().flatten() {
            if let Some(id) = o["id"].as_u64() {
                names.entry(id).or_insert_with(|| {
                    format!(
                        "{} [{} of P{}]",
                        o["name"].as_str().unwrap_or(""),
                        o["zone"].as_str().unwrap_or(""),
                        o["controller"]
                    )
                });
            }
        }
    }
    let mut text = format!("=== {label}\n");
    let mut ids: BTreeSet<u64> = BTreeSet::new();
    for m in &out.mismatches {
        text.push_str(&format!(
            "  {}: {}\n    engine:    {}\n    reference: {}\n",
            m.step, m.field, m.engine, m.reference
        ));
        let blob = format!("{} {}", m.engine, m.reference);
        for w in blob.split(|c: char| !c.is_ascii_digit()) {
            if let Ok(n) = w.parse::<u64>() {
                if names.contains_key(&n) {
                    ids.insert(n);
                }
            }
        }
    }
    for id in ids {
        text.push_str(&format!("    {id} = {}\n", names[&id]));
    }
    text
}

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

/// Compares the records `MTG_SETTLE_SNAPSHOT=DIR cargo test` wrote.
pub fn snapshots(dir: &str, opts: &Opts) -> Tally {
    snapshots_with(dir, opts, &|t, label, v, opts| t.record(label, v, opts))
}

/// [`snapshots`], comparing each record with `record`. A record whose comparison panics is
/// an error of the run (dumped as `panic_<label>.json`), and the run goes on.
pub(crate) fn snapshots_with(
    dir: &str,
    opts: &Opts,
    record: &dyn Fn(&mut Tally, &str, &J, &Opts),
) -> Tally {
    let mut t = Tally::default();
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    let mut n_by_test: BTreeMap<String, usize> = BTreeMap::new();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        for line in text.lines() {
            let Ok(v) = serde_json::from_str::<J>(line) else {
                t.error("unreadable line");
                continue;
            };
            let test = v["test"].as_str().unwrap_or("?").to_string();
            // This harness's own tests (the stress boards) aren't the engine's tests.
            if test.starts_with("settle_diff::") {
                continue;
            }
            let n = n_by_test.entry(test.clone()).or_default();
            *n += 1;
            let label = format!("{test} #{n}");
            if let Err(m) = crate::record_guard::catch(|| record(&mut t, &label, &v, opts)) {
                t.error(&format!("comparison panicked ({label}): {m}"));
                if let Some(dir) = &opts.dump {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(
                        format!("{}/panic_{}.json", dir, sanitize(&label)),
                        serde_json::to_string_pretty(&json!({"label": label, "record": v}))
                            .unwrap_or_default(),
                    );
                }
            }
        }
    }
    t
}

pub fn run(args: &[String]) {
    let opts = Opts {
        show: arg(args, "--show")
            .and_then(|s| s.parse().ok())
            .unwrap_or(20),
        dump: arg(args, "--dump").map(String::from),
        quiet: args.iter().any(|a| a == "--quiet"),
        show_known: args.iter().any(|a| a == "--show-known"),
    };
    let mut any = false;
    // Exit status 1 when a run has an unexplained disagreement or an error, for CI.
    let mut failed = false;
    let mut report = |t: Tally, what: &str| {
        t.print(what, opts.quiet);
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    };
    if let Some(dir) = arg(args, "--snapshots") {
        any = true;
        report(snapshots(dir, &opts), "(a) test settles");
    }
    if args.iter().any(|a| a == "--stress") {
        any = true;
        report(stress::run(&opts), "(d) stress boards");
    }
    if let Some(n) = arg(args, "--games").and_then(|s| s.parse::<u64>().ok()) {
        any = true;
        let seed = arg(args, "--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let jobs = arg(args, "--jobs")
            .and_then(|s| s.parse().ok())
            .unwrap_or(2);
        let turns = arg(args, "--turns")
            .and_then(|s| s.parse().ok())
            .unwrap_or(12);
        let only = arg(args, "--variant");
        let limit = crate::game_guard::limit_from_args(args);
        report(
            games::run(n, seed, jobs, turns, only, limit, &opts),
            "(b, c) random games",
        );
    }
    if let Some(f) = arg(args, "--record") {
        any = true;
        let text = std::fs::read_to_string(f).expect("record file");
        let v: J = serde_json::from_str(&text).expect("JSON");
        let rec = if v.get("record").is_some() {
            v["record"].clone()
        } else {
            v
        };
        let mut t = Tally::default();
        t.record(
            f,
            &rec,
            &Opts {
                show: 1,
                ..opts.copy()
            },
        );
        report(t, "record");
    }
    if failed {
        std::process::exit(1);
    }
    if !any {
        eprintln!("usage: mtg-tools settle-diff [--snapshots DIR] [--stress] [--games N [--seed S] [--jobs J] [--turns T] [--variant V] [--game-timeout SECS]] [--record FILE] [--show N] [--dump DIR] [--show-known] [--quiet]");
        std::process::exit(2);
    }
}
