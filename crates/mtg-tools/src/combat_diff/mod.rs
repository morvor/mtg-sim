//! `combat-diff`: differential testing of the engine's combat (CR 506–511) against the
//! clean-room reference implementation `crates/mtg-combat-ref` (work item nversion-combat-2).
//!
//! The engine records its combat decision points as the reference's JSON
//! (`mtg_engine::combat_export`); this module runs the reference on each record:
//!
//! - **attack** / **block** records: the declaration the engine made must be legal by the
//!   reference (`check_attackers`/`check_blockers` with no limit on what can be paid: the
//!   engine checks payability apart) and obey the maximum number of requirements
//!   (`max_obeyable`; the reference's witness is printed when it doesn't); and the engine's
//!   verdict on each random declaration must be the reference's `legal`.
//! - **damage** records (each combat damage step, exported as the step begins, after the
//!   state-based actions of the step before): `has_first_strike_step` for a first or only
//!   step, the creatures that assign damage (`participants`), the engine's assignment
//!   replayed as `Policy::Scripted` (one answer per player, or per team under shared team
//!   turns, in APNAP order, built from the engine's per-creature assignments: an
//!   `IllegalAnswer` is a disagreement), the damage each source deals to each recipient, the
//!   results (life, poison, marked damage, loyalty, defense, -1/-1 counters, deathtouch)
//!   when no prevention or replacement changed the damage, and on small cases the answers
//!   the engine accepts for one creature's damage against the reference's
//!   `legal_assignments`. Where other sources assign to the same permanents (702.19b–c),
//!   the reference is asked the engine's question (`offer_request`, nversion-combat-3): the
//!   damage the engine had already assigned in the step as `prior` (with the damage of
//!   earlier announcements), and the attackers the engine has assign after this one (whose
//!   damage to shared blockers an answer may count on, checked as a whole, 510.1e) as
//!   sources of the same request; the creature's legal answers are those that some legal
//!   answer of the whole request has. Every such answer must be offered, and every answer
//!   the engine takes without counting on later damage must be one of them. (The engine's
//!   second pass after a failed total, `trample-reassignment-counts-only-assigned-damage`,
//!   counts only damage already assigned: compared with no later sources.)
//!
//! ```text
//! mtg-tools combat-diff --snapshots DIR      # records of the engine's tests (MTG_COMBAT_SNAPSHOT=DIR cargo test -p mtg-engine)
//! mtg-tools combat-diff --games N [--seed S] [--jobs J] [--turns T]   # random games of combat-heavy decks
//!     [--players N | --2hg] [--mix requirements] [--brawl]   # multiplayer, requirement decks, varied blocks (games.rs)
//! mtg-tools combat-diff --scenarios          # the reference's own test inputs, built with real cards
//! mtg-tools combat-diff --state FILE         # one record (as dumped)
//! ```
//! Options: `--show N` disagreements printed in full (default 20), `--dump DIR` writes every
//! disagreeing record there, `--show-known` prints every disagreement a registered reading
//! or a named harness limitation explains (`known.rs`), `--skip-cards` lists the cards
//! behind each skip reason, `--quiet`.
//! `--game-timeout SECS` (`--games`, default 300): a game still running after that long is
//! reported as a HANG with its seed (and `hang_seed_N.json` in the `--dump` directory) and
//! left behind while the run goes on (after 3 HANGs no more games start); the run then
//! exits 1 (`crate::game_guard`). With `--snapshots`, a record whose comparison panics is
//! counted as an error (and dumped as `panic_*.json`), and the run goes on to the other
//! records.

pub mod games;
pub mod known;
pub mod scenarios;

use mtg_combat_ref::{
    check_attackers, check_blockers, damage_step, has_first_strike_step, legal_assignments,
    participants, Answer, Assignment, AssignmentRequest, AttackDeclaration, BlockDeclaration,
    Combat, CombatError, DamageAmount, DamageStep, Decision, Scripted, SourceAssignment, State,
    StepResult, Target,
};
use serde_json::{json, Value as J};
use std::collections::BTreeMap;

/// One disagreement.
#[derive(Debug, Clone)]
pub struct Mismatch {
    /// What was compared ("declared attack", "random block legality", "damage events", ...).
    pub field: String,
    pub engine: J,
    pub reference: J,
    /// More context (the reference's violations, witness, ...).
    pub detail: String,
}

/// The outcome of comparing one record.
#[derive(Default)]
pub struct Outcome {
    pub mismatches: Vec<Mismatch>,
    /// Disagreements a registered reading (or a named harness limitation) explains.
    pub known: Vec<(Mismatch, &'static str)>,
    /// Checks the reference couldn't run (search over its cap), by reason.
    pub partial: Vec<String>,
    /// Checks made.
    pub checks: usize,
    /// Things counted for the report (not checks): e.g. offers compared with other
    /// sources' damage.
    pub notes: Vec<String>,
}

/// Why a record couldn't be compared at all.
pub enum Failure {
    /// A reference error that is a limitation (its search cap): counted as a skip.
    Skip(String),
    /// The reference rejected the input: an error of the run.
    Error(String),
}

fn parse<T: serde::de::DeserializeOwned>(v: &J, what: &str) -> Result<T, Failure> {
    serde_json::from_value(v.clone()).map_err(|e| Failure::Error(format!("{what}: {e}")))
}

fn ref_err(e: CombatError) -> Failure {
    match e {
        CombatError::SearchTooLarge { .. } => {
            Failure::Skip("reference: requirement search over its cap (SEARCH_CAP)".into())
        }
        other => Failure::Error(format!("reference error: {other}")),
    }
}

/// Compares one record.
pub fn compare(rec: &J) -> Result<Outcome, Failure> {
    let state: State = parse(&rec["state"], "state")?;
    let mut out = Outcome::default();
    match rec["kind"].as_str() {
        Some("attack") => compare_attack(rec, &state, &mut out)?,
        Some("block") => compare_block(rec, &state, &mut out)?,
        Some("damage") => compare_damage(rec, &state, &mut out)?,
        _ => return Err(Failure::Error("unknown record kind".into())),
    }
    let ms = std::mem::take(&mut out.mismatches);
    for m in ms {
        match known::reading(rec, &state, &m) {
            Some(r) => out.known.push((m, r)),
            None => out.mismatches.push(m),
        }
    }
    Ok(out)
}

fn violations(v: &impl serde::Serialize) -> String {
    serde_json::to_string(v).unwrap_or_default()
}

fn compare_attack(rec: &J, state: &State, out: &mut Outcome) -> Result<(), Failure> {
    if !rec["declared"].is_null() {
        let decl: AttackDeclaration = parse(&rec["declared"], "declared")?;
        match check_attackers(state, &decl) {
            Ok(c) => {
                out.checks += 1;
                if !c.legal {
                    out.mismatches.push(Mismatch {
                        field: "declared attack".into(),
                        engine: json!("legal (declared)"),
                        reference: json!("illegal"),
                        detail: format!(
                            "declaration {} violations {} (obeyed {}, max {})",
                            rec["declared"],
                            violations(&c.violations),
                            c.obeyed,
                            c.max_obeyable
                        ),
                    });
                }
            }
            Err(e) => match ref_err(e) {
                Failure::Skip(r) => out.partial.push(r),
                f => return Err(f),
            },
        }
    }
    for r in rec["random"].as_array().into_iter().flatten() {
        let mut decl: AttackDeclaration = parse(&r["decl"], "random declaration")?;
        // Without bands, and with no limit on costs (the engine checks payability apart).
        decl.max_payable = None;
        let el = r["engine_legal"].as_bool().unwrap_or(false);
        match check_attackers(state, &decl) {
            Ok(c) => {
                out.checks += 1;
                if c.legal != el {
                    out.mismatches.push(Mismatch {
                        field: "random attack legality".into(),
                        engine: json!(el),
                        reference: json!(c.legal),
                        detail: format!(
                            "declaration {} violations {} (obeyed {}, max {})",
                            r["decl"],
                            violations(&c.violations),
                            c.obeyed,
                            c.max_obeyable
                        ),
                    });
                }
            }
            Err(e) => match ref_err(e) {
                Failure::Skip(x) => out.partial.push(x),
                f => return Err(f),
            },
        }
    }
    Ok(())
}

fn compare_block(rec: &J, state: &State, out: &mut Outcome) -> Result<(), Failure> {
    let combat: Combat = parse(&rec["combat"], "combat")?;
    if !rec["declared"].is_null() {
        let decl: BlockDeclaration = parse(&rec["declared"], "declared")?;
        match check_blockers(state, &combat, &decl) {
            Ok(c) => {
                out.checks += 1;
                if !c.legal {
                    out.mismatches.push(Mismatch {
                        field: "declared block".into(),
                        engine: json!("legal (declared)"),
                        reference: json!("illegal"),
                        detail: format!(
                            "declaration {} violations {} (obeyed {}, max {})",
                            rec["declared"],
                            violations(&c.violations),
                            c.obeyed,
                            c.max_obeyable
                        ),
                    });
                }
            }
            Err(e) => match ref_err(e) {
                Failure::Skip(r) => out.partial.push(r),
                f => return Err(f),
            },
        }
    }
    for r in rec["random"].as_array().into_iter().flatten() {
        let mut decl: BlockDeclaration = parse(&r["decl"], "random declaration")?;
        decl.max_payable = None;
        let el = r["engine_legal"].as_bool().unwrap_or(false);
        match check_blockers(state, &combat, &decl) {
            Ok(c) => {
                out.checks += 1;
                if c.legal != el {
                    out.mismatches.push(Mismatch {
                        field: "random block legality".into(),
                        engine: json!(el),
                        reference: json!(c.legal),
                        detail: format!(
                            "declaration {} violations {} (obeyed {}, max {})",
                            r["decl"],
                            violations(&c.violations),
                            c.obeyed,
                            c.max_obeyable
                        ),
                    });
                }
            }
            Err(e) => match ref_err(e) {
                Failure::Skip(x) => out.partial.push(x),
                f => return Err(f),
            },
        }
    }
    Ok(())
}

fn target_of(v: &J) -> Option<Target> {
    serde_json::from_value(v.clone()).ok()
}

/// The engine's damage by (source, recipient), from `[source, target, amount]` triples.
fn by_pair(v: &J) -> BTreeMap<(u32, Target), u32> {
    let mut m = BTreeMap::new();
    for x in v.as_array().into_iter().flatten() {
        let (Some(s), Some(t), Some(n)) = (x[0].as_u64(), target_of(&x[1]), x[2].as_u64()) else {
            continue;
        };
        *m.entry((s as u32, t)).or_insert(0) += n as u32;
    }
    m.retain(|_, n| *n > 0);
    m
}

fn pairs_json(m: &BTreeMap<(u32, Target), u32>) -> J {
    json!(m
        .iter()
        .map(|((s, t), n)| json!([s, t, n]))
        .collect::<Vec<_>>())
}

/// The state with the prevention and replacement effects the engine found applying to the
/// step's damage (`damage_effects` of the record: effects, and each player's protection).
fn with_damage_effects(rec: &J, state: &State) -> Result<State, Failure> {
    let mut s = state.clone();
    let fx = &rec["damage_effects"];
    for e in fx["effects"].as_array().into_iter().flatten() {
        s.effects.push(parse(e, "damage effect")?);
    }
    if let Some(m) = fx["player_protection"].as_object() {
        for (p, filters) in m {
            let Ok(p) = p.parse::<u32>() else { continue };
            let fs: Vec<mtg_combat_ref::Filter> = parse(filters, "player protection")?;
            if let Some(pl) = s.player_mut(p) {
                pl.protection.extend(fs);
            }
        }
    }
    Ok(s)
}

/// The reference's damage assignment requests of a step (asked with first-legal answers)
/// and the engine's answer to each, built from the engine's damage per creature (`engine`):
/// (requests, answers, the sources the reference asked about).
fn engine_answers(
    state: &State,
    combat: &Combat,
    step: &DamageStep,
    engine: &BTreeMap<(u32, Target), u32>,
) -> Result<(Vec<AssignmentRequest>, Vec<Assignment>, Vec<u32>), Failure> {
    let mut probe = Scripted {
        fallback_to_first_legal: true,
        ..Default::default()
    };
    damage_step(state, combat, step.clone(), &mut probe).map_err(ref_err)?;
    let mut requests: Vec<AssignmentRequest> = Vec::new();
    let mut answers: Vec<Assignment> = Vec::new();
    let mut covered: Vec<u32> = Vec::new();
    for d in &probe.asked {
        let Decision::AssignCombatDamage(req) = d else {
            continue;
        };
        let mut sources = Vec::new();
        for o in &req.sources {
            covered.push(o.source);
            let damage: Vec<DamageAmount> = engine
                .iter()
                .filter(|((s, _), _)| *s == o.source)
                .map(|((_, t), n)| DamageAmount { to: *t, amount: *n })
                .collect();
            if damage.is_empty() {
                // No damage: "as though it weren't blocked" while attacking nothing (510.1b),
                // or blocked with no blockers left (510.1c). A forced source is left to the
                // reference, which then reports the damage it deals.
                if !o.forced() {
                    sources.push(SourceAssignment {
                        source: o.source,
                        as_though_unblocked: o.as_though_unblocked_assigns_nothing,
                        damage: vec![],
                    });
                }
                continue;
            }
            let as_though = o.as_though_unblocked.is_some_and(|t| {
                damage.len() == 1
                    && damage[0].to == t
                    && (!o.blockers.is_empty() || !o.recipients.contains(&t))
            });
            sources.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: as_though,
                damage,
            });
        }
        answers.push(Assignment { sources });
        requests.push(req.clone());
    }
    Ok((requests, answers, covered))
}

fn compare_damage(rec: &J, state: &State, out: &mut Outcome) -> Result<(), Failure> {
    let combat: Combat = parse(&rec["combat"], "combat")?;
    // Prevention and replacement effects the reference models (step 2a of
    // nversion-combat-3): the reference applies them to its damage; `modeled` says whether
    // its damage dealt and results can be compared with the engine's.
    let unmodeled = rec["damage_effects_unmodeled"].as_str();
    let state_fx;
    let state: &State = if rec["damage_effects"].is_object() {
        state_fx = with_damage_effects(rec, state)?;
        &state_fx
    } else {
        state
    };
    let step: DamageStep = parse(&rec["step"], "step")?;
    // 510.4: whether this is a first-strike step.
    if !matches!(step, DamageStep::Second { .. }) {
        out.checks += 1;
        let r = has_first_strike_step(state, &combat);
        let e = matches!(step, DamageStep::FirstStrike);
        if r != e {
            out.mismatches.push(Mismatch {
                field: "first-strike step".into(),
                engine: json!(e),
                reference: json!(r),
                detail: String::new(),
            });
        }
    }
    // The creatures that assign combat damage in this step.
    out.checks += 1;
    let mut rp: Vec<u32> = participants(state, &combat, &step);
    rp.sort_unstable();
    let mut ep: Vec<u32> = rec["engine_deals"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_u64().map(|x| x as u32))
        .collect();
    ep.sort_unstable();
    if rp != ep {
        out.mismatches.push(Mismatch {
            field: "participants".into(),
            engine: json!(ep),
            reference: json!(rp),
            detail: String::new(),
        });
    }
    // The engine's assignment, replayed.
    let engine = by_pair(&rec["assigned"]);
    let (_, answers, covered) = engine_answers(state, &combat, &step, &engine)?;
    // Damage from a creature the reference doesn't have assign any.
    let stray: Vec<u32> = engine
        .keys()
        .map(|(s, _)| *s)
        .filter(|s| !covered.contains(s))
        .collect();
    if !stray.is_empty() {
        out.mismatches.push(Mismatch {
            field: "damage from a creature that assigns none".into(),
            engine: pairs_json(&engine),
            reference: json!(covered),
            detail: format!("sources {stray:?}"),
        });
    }
    out.checks += 1;
    let dealt = by_pair(&rec["dealt"]);
    let mut script = Scripted::new(answers.into_iter().map(Answer::AssignCombatDamage));
    // The choices of how prevention and replacement effects apply (616.1, 615.7) are the
    // engine's: the outcome dealing what the engine dealt, if one does.
    script.fallback_to_first_legal = true;
    let compare_dealt = unmodeled.is_none() && !rec["dealt"].is_null();
    if compare_dealt {
        script.dealt = dealt
            .iter()
            .map(|((s, t), n)| mtg_combat_ref::DealtDamage {
                source: *s,
                to: *t,
                amount: *n,
            })
            .collect();
    }
    let result: StepResult = match damage_step(state, &combat, step.clone(), &mut script) {
        Ok(r) => r,
        Err(CombatError::IllegalAnswer { decision, reason }) => {
            out.mismatches.push(Mismatch {
                field: "damage assignment".into(),
                engine: pairs_json(&engine),
                reference: json!("illegal"),
                detail: format!("decision {decision}: {reason}"),
            });
            return Ok(());
        }
        Err(CombatError::PolicyFailed(why)) if compare_dealt => {
            out.mismatches.push(Mismatch {
                field: "damage dealt after prevention and replacement".into(),
                engine: pairs_json(&dealt),
                reference: json!("not a legal outcome"),
                detail: why,
            });
            return Ok(());
        }
        Err(e) => return Err(ref_err(e)),
    };
    // The damage assigned: the reference's validated answers.
    let mut reference: BTreeMap<(u32, Target), u32> = BTreeMap::new();
    for (_, a) in &result.decisions {
        for src in &a.sources {
            for d in &src.damage {
                *reference.entry((src.source, d.to)).or_insert(0) += d.amount;
            }
        }
    }
    reference.retain(|_, n| *n > 0);
    out.checks += 1;
    if reference != engine {
        out.mismatches.push(Mismatch {
            field: "damage assigned".into(),
            engine: pairs_json(&engine),
            reference: pairs_json(&reference),
            detail: String::new(),
        });
        return Ok(());
    }
    // The engine's offered options against the reference's legal assignments, for a
    // creature whose damage depends on no other creature's (no other source assigns to
    // the permanents among its recipients in this step).
    for o in rec["offers"].as_array().into_iter().flatten() {
        compare_offer(state, &result, o, out)?;
    }
    // Results, unless an effect the reference doesn't model could have changed the damage
    // or what it does (each reason counted apart).
    let unmodeled_why = unmodeled
        .map(|w| format!("results: an effect on the damage the reference doesn't model ({w})"));
    // The damage dealt: the reference's, after the effects it models (none: what was
    // assigned), unless an effect it doesn't model applied or the assignment changed.
    let modified = rec["assignment_modified"].as_bool() == Some(true);
    if let Some(w) = &unmodeled_why {
        out.partial.push(w.clone());
        return Ok(());
    }
    if modified {
        out.partial
            .push("results: the assignment changed before the damage was dealt".into());
        return Ok(());
    }
    if rec["dealt"].is_null() {
        out.partial
            .push("results: the damage events weren't recorded".into());
        return Ok(());
    }
    let mut ref_dealt: BTreeMap<(u32, Target), u32> = BTreeMap::new();
    for e in &result.events {
        *ref_dealt.entry((e.source, e.to)).or_insert(0) += e.amount;
    }
    ref_dealt.retain(|_, n| *n > 0);
    out.checks += 1;
    if rec["damage_effects"].is_object() {
        out.notes
            .push("damage dealt compared under prevention or replacement".into());
    }
    if dealt != ref_dealt {
        out.mismatches.push(Mismatch {
            field: "damage dealt".into(),
            engine: pairs_json(&dealt),
            reference: pairs_json(&ref_dealt),
            detail: "after the prevention and replacement effects the reference models".into(),
        });
        return Ok(());
    }
    // Results, unless an effect on them could apply (each reason counted apart).
    let why = if rec["damage_effects"]["followup"].as_bool() == Some(true) {
        Some("results: a prevention effect's additional instruction (615.5)")
    } else if rec["replaceable"].as_bool() == Some(true) {
        Some("results: a replacement or a rule could change them")
    } else {
        None
    };
    if let Some(why) = why {
        out.partial.push(why.into());
        return Ok(());
    }
    compare_results(rec, state, &result, out);
    Ok(())
}

fn compare_offer(
    state: &State,
    result: &StepResult,
    o: &J,
    out: &mut Outcome,
) -> Result<(), Failure> {
    let Some(creature) = o["creature"].as_u64().map(|x| x as u32) else {
        return Ok(());
    };
    let recipients: Vec<Target> = o["recipients"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(target_of)
        .collect();
    let Some((req, _)) = result
        .decisions
        .iter()
        .find(|(r, _)| r.sources.iter().any(|s| s.source == creature))
    else {
        return Ok(());
    };
    let Some(src) = req.sources.iter().find(|s| s.source == creature) else {
        return Ok(());
    };
    // Who makes the choice (510.1c-d: the creature's controller; 702.22j-k: the other
    // player, under banding; Defensive Formation's controller for the creatures attacking
    // them): the reference's chooser of the source. Under shared team turns a team
    // announces together (805.10f), so any player of the chooser's team.
    if let Some(chooser) = o["chooser"].as_u64().map(|x| x as u32) {
        out.checks += 1;
        let team = |p: u32| state.player(p).and_then(|x| x.team);
        let same = chooser == src.chooser
            || (state.options.shared_team_turns
                && team(chooser).is_some()
                && team(chooser) == team(src.chooser));
        if !same {
            out.mismatches.push(Mismatch {
                field: "damage chooser".into(),
                engine: json!(chooser),
                reference: json!(src.chooser),
                detail: format!("creature {creature}"),
            });
        }
    }
    let Some(accepted) = o["accepted"].as_array() else {
        out.partial.push("offer: too many compositions".into());
        return Ok(());
    };
    // Interplay: another source of the step assigning to one of its recipients that is a
    // permanent (whose lethal damage or loyalty counts that damage, 702.19b-c; damage to a
    // player changes no other source's options).
    let shared_permanent = |t: &Target| {
        matches!(t, Target::Permanent(_)) && (recipients.contains(t) || src.recipients.contains(t))
    };
    let others = result
        .events
        .iter()
        .any(|e| e.source != creature && shared_permanent(&e.to));
    let shared = req
        .sources
        .iter()
        .any(|o| o.source != creature && o.recipients.iter().any(shared_permanent));
    let interplay = others || shared || !req.prior.is_empty();
    let mut single = req.clone();
    single.sources = vec![src.clone()];
    if interplay {
        // The options the engine offered given the damage already assigned in the step and
        // the attackers assigning after it (`context`): the reference is asked the same
        // question, with the damage of this announcement already assigned as `prior` and
        // those later attackers of the same announcement still to assign.
        let all: Vec<&mtg_combat_ref::SourceOptions> = result
            .decisions
            .iter()
            .flat_map(|(r, _)| r.sources.iter())
            .collect();
        match offer_request(req, src, &all, &o["context"]) {
            Ok(r) => single = r,
            Err(why) => {
                out.partial.push(why);
                return Ok(());
            }
        }
        out.notes.push(if single.sources.len() > 1 {
            "offers compared with prior damage and later sources".into()
        } else {
            "offers compared with prior damage".into()
        });
    }
    let legal = match legal_assignments(state, &single, 200_000) {
        Ok(v) => v,
        Err(_) => {
            out.partial
                .push("offer: reference enumeration over its cap".into());
            return Ok(());
        }
    };
    let mut r: Vec<Vec<u32>> = legal
        .iter()
        .filter_map(|a| a.sources.iter().find(|s| s.source == creature))
        .filter(|s| !s.as_though_unblocked)
        // Only answers within the engine's recipients can be compared.
        .filter(|s| s.damage.iter().all(|d| recipients.contains(&d.to)))
        .map(|s| {
            recipients
                .iter()
                .map(|t| {
                    s.damage
                        .iter()
                        .filter(|d| d.to == *t)
                        .map(|d| d.amount)
                        .sum()
                })
                .collect::<Vec<u32>>()
        })
        .collect();
    r.sort();
    r.dedup();
    let e: Vec<Vec<u32>> = nums(&J::Array(accepted.clone()));
    out.checks += 1;
    let rset: Vec<&Target> = src.recipients.iter().collect();
    let mut same_recipients = rset.len() == recipients.len();
    for t in &recipients {
        same_recipients &= src.recipients.contains(t);
    }
    if !same_recipients {
        out.mismatches.push(Mismatch {
            field: "damage recipients offered".into(),
            engine: json!(recipients),
            reference: json!(src.recipients),
            detail: format!("creature {creature}"),
        });
    } else if single.sources.len() > 1 {
        // With attackers still to assign (702.19b, 510.1e): every answer the reference
        // completes legally must be offered, and every answer the engine takes without
        // counting on later damage must be completable; the engine's other answers count on
        // damage the later attackers may assign, and its check of the whole assignment
        // (510.1e) refuses those the later attackers didn't complete (then it asks again,
        // counting only the damage assigned).
        let strict: Vec<Vec<u32>> = match o.get("accepted_strict") {
            Some(v) => nums(v),
            None => e.clone(),
        };
        let missing: Vec<&Vec<u32>> = r.iter().filter(|x| !e.contains(x)).take(5).collect();
        let uncompletable: Vec<&Vec<u32>> =
            strict.iter().filter(|x| !r.contains(x)).take(5).collect();
        if !missing.is_empty() || !uncompletable.is_empty() {
            out.mismatches.push(Mismatch {
                field: "damage options offered (with later sources)".into(),
                engine: json!(uncompletable),
                reference: json!(missing),
                detail: format!(
                    "creature {creature}, recipients {} (engine answers counting on no later damage that no legal completion has / legal answers the engine refuses)",
                    json!(recipients)
                ),
            });
        } else if e.iter().any(|x| !r.contains(x)) {
            out.notes.push(
                "offers taking answers that need later damage (checked as a whole, 510.1e)".into(),
            );
        }
    } else if e != r {
        let only_e: Vec<&Vec<u32>> = e.iter().filter(|x| !r.contains(x)).take(5).collect();
        let only_r: Vec<&Vec<u32>> = r.iter().filter(|x| !e.contains(x)).take(5).collect();
        out.mismatches.push(Mismatch {
            field: "damage options offered".into(),
            engine: json!(only_e),
            reference: json!(only_r),
            detail: format!(
                "creature {creature}, recipients {} (engine-only / reference-only answers)",
                json!(recipients)
            ),
        });
    }
    Ok(())
}

/// Answers as `[[n, ...], ...]`, sorted and deduplicated.
fn nums(v: &J) -> Vec<Vec<u32>> {
    let mut e: Vec<Vec<u32>> = v
        .as_array()
        .into_iter()
        .flatten()
        .map(|v| {
            v.as_array()
                .into_iter()
                .flatten()
                .map(|x| x.as_u64().unwrap_or(0) as u32)
                .collect()
        })
        .collect();
    e.sort();
    e.dedup();
    e
}

/// The reference's question matching an offer the engine made with other sources'
/// damage in play (part of nversion-combat-3): `src` from the announcement `req`, with
/// `prior` the damage of earlier announcements (the reference's) and of this
/// announcement's sources the engine assigned before it (the offer's `context.prior`), and
/// with the sources of this announcement the engine has assign after it (`context.later`)
/// that share a permanent with it, directly or through each other. `Err` (a reason) when
/// the engine's question isn't one the reference can be asked: no context recorded, or
/// the engine counting damage the reference assigns in another announcement.
fn offer_request(
    req: &mtg_combat_ref::AssignmentRequest,
    src: &mtg_combat_ref::SourceOptions,
    all: &[&mtg_combat_ref::SourceOptions],
    ctx: &J,
) -> Result<mtg_combat_ref::AssignmentRequest, String> {
    if ctx.is_null() {
        return Err("offer: interplay with other sources (no context recorded)".into());
    }
    let creature = src.source;
    let in_req = |s: u32| req.sources.iter().any(|x| x.source == s);
    let earlier: Vec<u32> = req.prior.iter().map(|x| x.source).collect();
    let mut prior = req.prior.clone();
    let mut by_source: BTreeMap<u32, Vec<DamageAmount>> = BTreeMap::new();
    for ((s, t), n) in by_pair(&ctx["prior"]) {
        by_source
            .entry(s)
            .or_default()
            .push(DamageAmount { to: t, amount: n });
    }
    let permanents = |o: &mtg_combat_ref::SourceOptions| -> Vec<Target> {
        o.recipients
            .iter()
            .copied()
            .filter(|t| matches!(t, Target::Permanent(_)))
            .collect()
    };
    let mine = permanents(src);
    for (s, damage) in by_source {
        if s == creature {
            continue;
        }
        if in_req(s) {
            prior.push(SourceAssignment {
                source: s,
                as_though_unblocked: false,
                damage,
            });
        } else if !earlier.contains(&s) && damage.iter().any(|d| mine.contains(&d.to)) {
            // The engine assigned it earlier, the reference in a later announcement
            // (banding's 702.22j), and its damage to a shared permanent would count.
            return Err("offer: the engine counts damage the reference announces later".into());
        }
    }
    let later: Vec<u32> = ctx["later"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_u64().map(|x| x as u32))
        .collect();
    let mut group = vec![src.clone()];
    let mut touched: Vec<Target> = mine.clone();
    loop {
        let next = req.sources.iter().find(|o| {
            later.contains(&o.source)
                && !group.iter().any(|g| g.source == o.source)
                && permanents(o).iter().any(|t| touched.contains(t))
        });
        match next {
            Some(o) => {
                touched.extend(permanents(o));
                group.push(o.clone());
            }
            None => break,
        }
    }
    if all.iter().any(|o| {
        later.contains(&o.source)
            && !in_req(o.source)
            && permanents(o).iter().any(|t| touched.contains(t))
    }) {
        // A later attacker the reference has another player assign (702.22j) whose
        // damage the engine counted on: not the same question.
        return Err("offer: the engine counts on damage of a later announcement".into());
    }
    if req
        .prior
        .iter()
        .any(|p| later.contains(&p.source) && p.damage.iter().any(|d| touched.contains(&d.to)))
    {
        // The reference counts damage announced earlier that the engine assigns after
        // this creature (an attacker another player assigns, 702.22j).
        return Err("offer: the reference counts damage the engine assigns later".into());
    }
    group.sort_by_key(|o| o.source);
    let mut r = req.clone();
    r.sources = group;
    r.prior = prior;
    Ok(r)
}

/// The results of the damage (120.3): what the reference's step result implies against
/// what changed in the engine.
fn compare_results(rec: &J, state: &State, result: &StepResult, out: &mut Outcome) {
    use mtg_combat_ref::DamageResult as R;
    let mut life: BTreeMap<u32, i64> = BTreeMap::new();
    let mut poison: BTreeMap<u32, i64> = BTreeMap::new();
    let mut damage: BTreeMap<u32, i64> = BTreeMap::new();
    let mut loyalty: BTreeMap<u32, i64> = BTreeMap::new();
    let mut defense: BTreeMap<u32, i64> = BTreeMap::new();
    let mut minus: BTreeMap<u32, i64> = BTreeMap::new();
    let mut deathtouch: BTreeMap<u32, bool> = BTreeMap::new();
    for e in &result.events {
        for r in &e.results {
            match r {
                R::LifeLoss { player, amount } => {
                    *life.entry(*player).or_default() -= *amount as i64
                }
                R::PoisonFromInfect { player, amount } | R::PoisonFromToxic { player, amount } => {
                    *poison.entry(*player).or_default() += *amount as i64
                }
                R::LoyaltyRemoved { permanent, amount } => {
                    *loyalty.entry(*permanent).or_default() += *amount as i64
                }
                R::DefenseRemoved { permanent, amount } => {
                    *defense.entry(*permanent).or_default() += *amount as i64
                }
                R::MinusCounters { permanent, amount } => {
                    *minus.entry(*permanent).or_default() += *amount as i64
                }
                R::DamageMarked { permanent, amount } => {
                    *damage.entry(*permanent).or_default() += *amount as i64
                }
            }
        }
        if e.deathtouch {
            if let Target::Permanent(p) = e.to {
                if state.permanent(p).is_some_and(|x| x.is_creature()) {
                    deathtouch.insert(p, true);
                }
            }
        }
    }
    for g in &result.life_gained {
        *life.entry(g.player).or_default() += g.amount as i64;
    }
    let get = |v: &J, key: &str, id: u32, field: &str| -> Option<i64> {
        v[key]
            .as_array()?
            .iter()
            .find(|x| x["id"].as_u64() == Some(id as u64))
            .and_then(|x| x[field].as_i64().or(x[field].as_bool().map(|b| b as i64)))
    };
    let before = &rec["before"];
    let after = &rec["after"];
    let mut found: Vec<Mismatch> = Vec::new();
    let mut diff_dt: Vec<Mismatch> = Vec::new();
    let mut diff = |field: &str, id: u32, e: Option<i64>, r: i64| {
        if e != Some(r) {
            found.push(Mismatch {
                field: format!("result: {field}"),
                engine: json!(e),
                reference: json!(r),
                detail: format!("object/player {id}"),
            });
        }
    };
    out.checks += 1;
    // Two-Headed Giant: each team has one shared life total (810.9), which the reference
    // doesn't model: a member's life changes by the team's total change.
    let shared = rec["shared_life"].as_bool() == Some(true);
    let team_change = |p: &mtg_combat_ref::Player| -> i64 {
        state
            .players
            .iter()
            .filter(|q| q.id == p.id || (shared && q.team.is_some() && q.team == p.team))
            .map(|q| life.get(&q.id).copied().unwrap_or(0))
            .sum()
    };
    for p in &state.players {
        let d = |f: &str| Some(get(after, "players", p.id, f)? - get(before, "players", p.id, f)?);
        diff("life change", p.id, d("life"), team_change(p));
        diff(
            "poison change",
            p.id,
            d("poison"),
            poison.get(&p.id).copied().unwrap_or(0),
        );
    }
    for x in &state.permanents {
        // A permanent that left the battlefield as the damage was dealt has no "after".
        if get(after, "permanents", x.id, "damage").is_none() {
            continue;
        }
        let d = |f: &str| {
            Some(get(after, "permanents", x.id, f)? - get(before, "permanents", x.id, f)?)
        };
        diff(
            "damage marked",
            x.id,
            d("damage"),
            damage.get(&x.id).copied().unwrap_or(0),
        );
        diff(
            "-1/-1 counters",
            x.id,
            d("minus_counters"),
            minus.get(&x.id).copied().unwrap_or(0),
        );
        if x.is(mtg_combat_ref::CardType::Planeswalker) {
            let r = loyalty
                .get(&x.id)
                .copied()
                .unwrap_or(0)
                .min(x.loyalty.max(0));
            diff("loyalty removed", x.id, d("loyalty").map(|v| -v), r);
        }
        if x.is(mtg_combat_ref::CardType::Battle) {
            let r = defense
                .get(&x.id)
                .copied()
                .unwrap_or(0)
                .min(x.defense.max(0));
            diff("defense removed", x.id, d("defense").map(|v| -v), r);
        }
        let ed = get(after, "permanents", x.id, "deathtouch_damage").map(|v| v != 0);
        let rd = x.deathtouch_damage || deathtouch.get(&x.id).copied().unwrap_or(false);
        if ed != Some(rd) {
            diff_dt.push(Mismatch {
                field: "result: deathtouch damage".into(),
                engine: json!(ed),
                reference: json!(rd),
                detail: format!("object {}", x.id),
            });
        }
    }
    out.mismatches.extend(found);
    out.mismatches.extend(diff_dt);
}

/// A one-line description of a record's board.
pub fn board(rec: &J) -> String {
    let names: Vec<String> = rec["state"]["permanents"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|p| {
            p["types"]
                .as_array()
                .is_some_and(|t| t.iter().any(|x| x != "land"))
        })
        .map(|p| format!("{}={}", p["id"], p["name"].as_str().unwrap_or("")))
        .collect();
    names.join(", ")
}

/// A human-readable report of one disagreeing record.
pub fn describe(label: &str, rec: &J, outcome: &Outcome) -> String {
    let mut s = format!("=== {label} ({})\n", rec["kind"].as_str().unwrap_or("?"));
    for m in &outcome.mismatches {
        s.push_str(&format!(
            "  {}: engine {} | reference {}\n    {}\n",
            m.field, m.engine, m.reference, m.detail
        ));
    }
    s.push_str(&format!("  board: {}\n", board(rec)));
    s
}

/// Counts for a run.
#[derive(Default)]
pub struct Tally {
    /// Records compared, by kind.
    pub compared: BTreeMap<String, usize>,
    pub checks: usize,
    pub agreed: usize,
    pub disagreed: usize,
    /// Records skipped, by kind and reason.
    pub skipped: BTreeMap<String, usize>,
    /// Checks within compared records the reference couldn't run, by reason.
    pub partial: BTreeMap<String, usize>,
    pub errors: BTreeMap<String, usize>,
    /// Disagreements grouped by (kind, field), with a sample label.
    pub groups: BTreeMap<String, (usize, String)>,
    pub reports: Vec<String>,
    pub readings: BTreeMap<String, usize>,
    pub known_reports: Vec<String>,
    /// For each skip reason, the cards the export named behind it, with counts.
    pub skip_cards: BTreeMap<String, BTreeMap<String, usize>>,
    /// Counts about the records (declarations with multi-blocks, requirements, offers
    /// compared with other sources' damage, ...).
    pub stats: BTreeMap<String, usize>,
}

impl Tally {
    pub fn skip(&mut self, kind: &str, reason: &str) {
        *self.skipped.entry(format!("{kind}: {reason}")).or_default() += 1;
    }

    pub fn error(&mut self, what: &str) {
        *self
            .errors
            .entry(what.chars().take(160).collect())
            .or_default() += 1;
    }

    /// Compares one record and records the outcome.
    pub fn record(&mut self, label: &str, rec: &J, opts: &Opts) {
        let kind = rec["kind"].as_str().unwrap_or("?").to_string();
        if let Some(r) = rec["skip"].as_str() {
            if r == mtg_engine::combat_export::EXPORT_PANICKED {
                self.error(&format!("{kind}: {r} ({label})"));
            } else {
                self.skip(&kind, r);
                let cards = self.skip_cards.entry(format!("{kind}: {r}")).or_default();
                let names: Vec<&str> = rec["skip_cards"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(|x| x.as_str())
                    .collect();
                if names.is_empty() {
                    *cards.entry("(no card named)".into()).or_default() += 1;
                }
                for n in names {
                    *cards.entry(n.to_string()).or_default() += 1;
                }
            }
            return;
        }
        self.count_stats(&kind, rec);
        match compare(rec) {
            Err(Failure::Skip(r)) => self.skip(&kind, &r),
            Err(Failure::Error(e)) => {
                self.error(&format!("{kind}: {e}"));
                if let Some(dir) = &opts.dump {
                    dump(dir, &format!("error_{label}"), rec);
                }
            }
            Ok(out) => {
                *self.compared.entry(kind.clone()).or_default() += 1;
                self.checks += out.checks;
                for p in &out.partial {
                    *self.partial.entry(format!("{kind}: {p}")).or_default() += 1;
                }
                for p in &out.notes {
                    *self.stats.entry(format!("{kind}: {p}")).or_default() += 1;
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
                            "=== {label}\n  {}: engine {} | reference {}\n    {}\n    explained by: {r}\n  board: {}",
                            m.field, m.engine, m.reference, m.detail, board(rec)
                        ));
                    }
                }
                if out.mismatches.is_empty() {
                    self.agreed += 1;
                    return;
                }
                self.disagreed += 1;
                let mut fields: Vec<String> =
                    out.mismatches.iter().map(|m| m.field.clone()).collect();
                fields.sort();
                fields.dedup();
                let key = format!("{kind}: {}", fields.join("; "));
                let e = self.groups.entry(key).or_insert((0, label.to_string()));
                e.0 += 1;
                if let Some(dir) = &opts.dump {
                    dump(dir, label, rec);
                }
                if self.reports.len() < opts.show {
                    self.reports.push(describe(label, rec, &out));
                }
            }
        }
    }

    /// Counts what a record's declarations look like (multi-blocks, several defenders,
    /// requirements in effect).
    fn count_stats(&mut self, kind: &str, rec: &J) {
        let mut note = |k: &str| *self.stats.entry(format!("{kind}: {k}")).or_default() += 1;
        if rec["engine_requirements"].as_u64().unwrap_or(0) > 0 {
            note("requirements in effect");
        }
        let d = &rec["declared"];
        match kind {
            "attack" if !d.is_null() => {
                let a = d["attackers"].as_array().cloned().unwrap_or_default();
                if a.is_empty() {
                    return;
                }
                note("declarations with attackers");
                let mut t: Vec<String> = a.iter().map(|x| x["target"].to_string()).collect();
                t.sort();
                t.dedup();
                if t.len() > 1 {
                    note("declarations attacking 2+ players or permanents");
                }
                let players: std::collections::BTreeSet<String> = a
                    .iter()
                    .filter(|x| x["target"].get("player").is_some())
                    .map(|x| x["target"].to_string())
                    .collect();
                if players.len() > 1 {
                    note("declarations attacking 2+ players");
                }
                if d["bands"]
                    .as_array()
                    .is_some_and(|b| b.iter().any(|x| x.as_array().is_some_and(|m| m.len() > 1)))
                {
                    note("declarations with a band");
                }
            }
            "block" if !d.is_null() => {
                let b = d["blockers"].as_array().cloned().unwrap_or_default();
                if b.is_empty() {
                    return;
                }
                note("declarations with blockers");
                if b.iter()
                    .any(|x| x["attackers"].as_array().is_some_and(|a| a.len() > 1))
                {
                    note("declarations with a creature blocking 2+ attackers");
                }
                let mut per: BTreeMap<u64, usize> = BTreeMap::new();
                for x in &b {
                    for a in x["attackers"].as_array().into_iter().flatten() {
                        *per.entry(a.as_u64().unwrap_or(0)).or_default() += 1;
                    }
                }
                if per.values().any(|n| *n > 1) {
                    note("declarations with an attacker blocked by 2+ creatures");
                }
            }
            _ => {}
        }
    }

    pub fn merge(&mut self, o: Tally) {
        for (k, v) in o.compared {
            *self.compared.entry(k).or_default() += v;
        }
        self.checks += o.checks;
        self.agreed += o.agreed;
        self.disagreed += o.disagreed;
        for (k, v) in o.skipped {
            *self.skipped.entry(k).or_default() += v;
        }
        for (k, v) in o.partial {
            *self.partial.entry(k).or_default() += v;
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
        for (k, v) in o.skip_cards {
            let e = self.skip_cards.entry(k).or_default();
            for (c, n) in v {
                *e.entry(c).or_default() += n;
            }
        }
        for (k, v) in o.stats {
            *self.stats.entry(k).or_default() += v;
        }
    }

    pub fn total_compared(&self) -> usize {
        self.compared.values().sum()
    }

    /// The cards behind each skip reason (`--skip-cards`).
    pub fn print_skip_cards(&self) {
        println!("skip cards (by reason):");
        let mut sk: Vec<_> = self.skip_cards.iter().collect();
        sk.sort_by_key(|(k, v)| (std::cmp::Reverse(v.values().sum::<usize>()), (*k).clone()));
        for (reason, cards) in sk {
            println!("  [reason] {reason}");
            let mut cs: Vec<_> = cards.iter().collect();
            cs.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            for (c, n) in cs {
                println!("    {n}\t{c}");
            }
        }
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
            "compared {} records ({}; {} checks): {} agree, {} disagree",
            self.total_compared(),
            self.compared
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join(", "),
            self.checks,
            self.agreed,
            self.disagreed
        );
        if !self.readings.is_empty() {
            println!(
                "records with disagreements explained by registered readings or named limits:"
            );
            for (k, v) in &self.readings {
                println!("  {v:>6}  {k}");
            }
        }
        let skipped: usize = self.skipped.values().sum();
        println!("skipped {skipped}:");
        let mut sk: Vec<_> = self.skipped.iter().collect();
        sk.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in sk {
            println!("  {v:>6}  {k}");
        }
        if !self.partial.is_empty() {
            println!("checks not made within compared records:");
            for (k, v) in &self.partial {
                println!("  {v:>6}  {k}");
            }
        }
        if !self.stats.is_empty() {
            println!("counts:");
            for (k, v) in &self.stats {
                println!("  {v:>6}  {k}");
            }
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

fn sanitize(label: &str) -> String {
    label
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .take(150)
        .collect()
}

fn dump(dir: &str, label: &str, rec: &J) {
    let _ = std::fs::create_dir_all(dir);
    let file = format!("{}/{}.json", dir, sanitize(label));
    let _ = std::fs::write(
        file,
        serde_json::to_string_pretty(&json!({"label": label, "record": rec})).unwrap_or_default(),
    );
}

#[derive(Clone)]
pub struct Opts {
    pub show: usize,
    pub dump: Option<String>,
    pub quiet: bool,
    pub show_known: bool,
    /// Print, for each skip reason, the cards the export named behind it.
    pub skip_cards: bool,
}

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

/// Compares the records `MTG_COMBAT_SNAPSHOT=DIR cargo test` wrote.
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
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        for line in text.lines() {
            let Ok(v) = serde_json::from_str::<J>(line) else {
                t.skip("?", "unreadable line");
                continue;
            };
            let test = v["test"].as_str().unwrap_or("?").to_string();
            // This harness's own scenarios aren't the engine's tests.
            if test.starts_with("combat_diff::") {
                continue;
            }
            let label = format!("{test} #{}", v["index"]);
            if let Err(m) = crate::record_guard::catch(|| record(&mut t, &label, &v, opts)) {
                t.error(&format!("comparison panicked ({label}): {m}"));
                if let Some(dir) = &opts.dump {
                    dump(dir, &format!("panic_{label}"), &v);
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
        skip_cards: args.iter().any(|a| a == "--skip-cards"),
    };
    let mut any = false;
    let mut failed = false;
    let mut report = |t: Tally, what: &str| {
        t.print(what, opts.quiet);
        if opts.skip_cards {
            t.print_skip_cards();
        }
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    };
    if let Some(dir) = arg(args, "--snapshots") {
        any = true;
        report(snapshots(dir, &opts), "(a) engine tests");
    }
    if args.iter().any(|a| a == "--scenarios") {
        any = true;
        report(scenarios::run(&opts), "(b) reference scenarios");
    }
    if let Some(n) = arg(args, "--games").and_then(|s| s.parse::<u64>().ok()) {
        any = true;
        let seed = arg(args, "--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let jobs = arg(args, "--jobs")
            .and_then(|s| s.parse().ok())
            .unwrap_or(2);
        let mut setup = games::Setup {
            players: arg(args, "--players")
                .and_then(|s| s.parse().ok())
                .unwrap_or(2),
            two_headed_giant: args.iter().any(|a| a == "--2hg"),
            mix: match arg(args, "--mix") {
                Some("requirements") => games::Mix::Requirements,
                Some("default") | None => games::Mix::Default,
                Some(m) => {
                    eprintln!("unknown --mix {m} (default, requirements)");
                    std::process::exit(2);
                }
            },
            brawl: args.iter().any(|a| a == "--brawl"),
            turns: 14,
        };
        // Each player gets about seven turns by default.
        let default_turns = if setup.two_headed_giant {
            14
        } else {
            7 * setup.players.max(2) as u32
        };
        setup.turns = arg(args, "--turns")
            .and_then(|s| s.parse().ok())
            .unwrap_or(default_turns);
        let start = std::time::Instant::now();
        let limit = crate::game_guard::limit_from_args(args);
        let t = games::run(n, seed, jobs, &setup, limit, &opts);
        report(t, &format!("(c) random games: {}", setup.describe()));
        println!("time: {:.1} s", start.elapsed().as_secs_f64());
    }
    if let Some(f) = arg(args, "--state") {
        any = true;
        let text = std::fs::read_to_string(f).expect("record file");
        let v: J = serde_json::from_str(&text).expect("JSON");
        let rec = if v.get("record").is_some() {
            v["record"].clone()
        } else {
            v
        };
        let mut t = Tally::default();
        let o = Opts {
            show: 1000,
            dump: None,
            quiet: false,
            show_known: true,
            skip_cards: true,
        };
        t.record(f, &rec, &o);
        t.print(f, false);
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    }
    if failed {
        std::process::exit(1);
    }
    if !any {
        eprintln!("usage: mtg-tools combat-diff [--snapshots DIR] [--scenarios] [--games N [--seed S] [--jobs J] [--turns T] [--players N | --2hg] [--mix default|requirements] [--brawl] [--game-timeout SECS]] [--state FILE] [--show N] [--dump DIR] [--show-known] [--skip-cards] [--quiet]");
        std::process::exit(2);
    }
}
