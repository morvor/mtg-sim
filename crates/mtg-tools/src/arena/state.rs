//! Arena's game state, accumulated from `GameStateMessage`s.
//!
//! A `GameStateType_Full` message replaces the state; a `GameStateType_Diff` updates it:
//! the objects, zones, players and persistent annotations it lists replace those with the
//! same id (instance id, zone id, seat, annotation id), `diffDeletedInstanceIds` and
//! `diffDeletedPersistentAnnotationIds` remove entries, and `turnInfo`/`gameInfo`, when
//! present, replace the previous ones. Transient `annotations` describe what happened in
//! that message only and are not accumulated.

use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

/// A zone as Arena sends it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaZone {
    pub id: u32,
    /// `ZoneType_Battlefield`, `ZoneType_Hand`, ... without the prefix.
    pub kind: String,
    pub owner: Option<u32>,
    pub objects: Vec<u32>,
}

/// One annotation (`type` list without the `AnnotationType_` prefix).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Annotation {
    pub id: u32,
    pub types: Vec<String>,
    pub affector: Option<u32>,
    pub affected: Vec<u32>,
    pub details: BTreeMap<String, Vec<Value>>,
}

impl Annotation {
    pub fn from_json(v: &Value) -> Annotation {
        let types = v["type"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|t| t.trim_start_matches("AnnotationType_").to_string())
            .collect();
        let mut details = BTreeMap::new();
        for d in v["details"].as_array().into_iter().flatten() {
            let Some(k) = d["key"].as_str() else { continue };
            let vals: Vec<Value> = ["valueInt32", "valueUint32", "valueString", "valueInt64"]
                .iter()
                .filter_map(|f| d.get(*f).and_then(Value::as_array))
                .flatten()
                .cloned()
                .collect();
            details.insert(k.to_string(), vals);
        }
        Annotation {
            id: v["id"].as_u64().unwrap_or(0) as u32,
            types,
            affector: v
                .get("affectorId")
                .and_then(Value::as_u64)
                .map(|x| x as u32),
            affected: v["affectedIds"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_u64)
                .map(|x| x as u32)
                .collect(),
            details,
        }
    }
    /// In an older log's per-message annotations, one describing the state rather than
    /// an event: effects, counters, attachments, levels.
    pub fn legacy_persistent(&self) -> bool {
        self.types.iter().any(|t| {
            t == "LayeredEffect"
                || t.starts_with("Modified") && t != "ModifiedLife"
                || matches!(
                    t.as_str(),
                    "AddAbility"
                        | "RemoveAbility"
                        | "TextChange"
                        | "ControllerChanged"
                        | "Counter"
                        | "Attachment"
                        | "ClassLevel"
                )
        })
    }
    pub fn is(&self, t: &str) -> bool {
        self.types.iter().any(|x| x == t)
    }
    pub fn int(&self, key: &str) -> Option<i64> {
        self.details.get(key)?.first()?.as_i64()
    }
}

/// The turn as Arena reports it (`turnInfo`), prefixes stripped.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TurnInfo {
    pub phase: Option<String>,
    pub step: Option<String>,
    pub turn_number: u32,
    pub active: Option<u32>,
    pub priority: Option<u32>,
}

impl TurnInfo {
    fn from_json(v: &Value) -> TurnInfo {
        let s = |k: &str, p: &str| {
            v.get(k)
                .and_then(Value::as_str)
                .map(|x| x.trim_start_matches(p).to_string())
        };
        let n = |k: &str| v.get(k).and_then(Value::as_u64).map(|x| x as u32);
        TurnInfo {
            phase: s("phase", "Phase_"),
            step: s("step", "Step_"),
            turn_number: n("turnNumber").unwrap_or(0),
            active: n("activePlayer"),
            priority: n("priorityPlayer"),
        }
    }
    /// "Main1", "Upkeep", "CombatDamage", ...: the step, or the phase if it has no steps.
    pub fn step_name(&self) -> String {
        self.step
            .clone()
            .or_else(|| self.phase.clone())
            .unwrap_or_else(|| "?".into())
    }
}

/// Arena's accumulated state.
#[derive(Clone, Debug, Default)]
pub struct ArenaState {
    pub game_state_id: u32,
    pub match_id: Option<String>,
    pub game_number: u32,
    pub stage: Option<String>,
    /// `GameType_Duel`, ...
    pub game_type: Option<String>,
    pub turn: TurnInfo,
    /// Seat → the player's JSON (`lifeTotal`, ...).
    pub players: BTreeMap<u32, Value>,
    pub zones: BTreeMap<u32, ArenaZone>,
    /// Object records and persistent annotations are shared between the states kept for
    /// each message (`Arc`): a message changes few of them, and a deep copy of every
    /// object per message would take hundreds of megabytes for one long log.
    pub objects: BTreeMap<u32, Arc<Value>>,
    pub persistent: BTreeMap<u32, Arc<Annotation>>,
    /// A message has had `persistentAnnotations`. Older logs don't: each message's
    /// `annotations` repeat the effects in force, so until one does, the effect-like ones
    /// of the last message with annotations stand in for the persistent ones.
    pub seen_persistent: bool,
    /// Effect id → whether the effect was created by a spell or ability resolving (its
    /// `LayeredEffectCreated` annotation's affector was an ability or an object on the
    /// stack, or unknown) rather than by a permanent's static ability.
    pub effect_resolved: BTreeMap<u32, bool>,
    /// Messages are missing since the last full state (a diff didn't follow the state
    /// before it, or the record starts with a diff): persistent annotations and deletions
    /// may have been lost, so the state isn't checked.
    pub incomplete: bool,
    /// Number of messages applied.
    pub applied: usize,
}

/// What applying a message did.
#[derive(Clone, Debug, Default)]
pub struct Applied {
    pub full: bool,
    /// A diff whose `prevGameStateId` isn't the last state applied.
    pub gap: bool,
    /// A full state starting a different game (match id or game number changed).
    pub new_game: bool,
}

impl ArenaState {
    /// Applies a `gameStateMessage`.
    pub fn apply(&mut self, gsm: &Value) -> Applied {
        let mut out = Applied::default();
        let full = gsm["type"].as_str() == Some("GameStateType_Full");
        out.full = full;
        if let Some(gi) = gsm.get("gameInfo") {
            let mid = gi
                .get("matchID")
                .and_then(Value::as_str)
                .map(str::to_string);
            let gn = gi.get("gameNumber").and_then(Value::as_u64).unwrap_or(0) as u32;
            if self.applied > 0 && (mid != self.match_id || gn != self.game_number) {
                out.new_game = true;
            }
        }
        if full || out.new_game {
            let keep_match = (self.match_id.clone(), self.game_number);
            *self = ArenaState {
                match_id: keep_match.0,
                game_number: keep_match.1,
                applied: self.applied,
                seen_persistent: self.seen_persistent,
                ..Default::default()
            };
        } else if let Some(prev) = gsm.get("prevGameStateId").and_then(Value::as_u64) {
            if self.applied > 0 && prev as u32 != self.game_state_id {
                out.gap = true;
                self.incomplete = true;
            }
        }
        if (self.applied == 0 || out.new_game) && !full {
            self.incomplete = true;
        }
        if let Some(id) = gsm.get("gameStateId").and_then(Value::as_u64) {
            self.game_state_id = id as u32;
        }
        if let Some(gi) = gsm.get("gameInfo") {
            if let Some(m) = gi.get("matchID").and_then(Value::as_str) {
                self.match_id = Some(m.to_string());
            }
            if let Some(n) = gi.get("gameNumber").and_then(Value::as_u64) {
                self.game_number = n as u32;
            }
            if let Some(s) = gi.get("stage").and_then(Value::as_str) {
                self.stage = Some(s.trim_start_matches("GameStage_").to_string());
            }
            if let Some(s) = gi.get("type").and_then(Value::as_str) {
                self.game_type = Some(s.to_string());
            }
        }
        if let Some(ti) = gsm.get("turnInfo") {
            self.turn = TurnInfo::from_json(ti);
        }
        for p in gsm["players"].as_array().into_iter().flatten() {
            if let Some(seat) = p.get("systemSeatNumber").and_then(Value::as_u64) {
                self.players.insert(seat as u32, p.clone());
            }
        }
        for z in gsm["zones"].as_array().into_iter().flatten() {
            let Some(id) = z.get("zoneId").and_then(Value::as_u64) else {
                continue;
            };
            self.zones.insert(
                id as u32,
                ArenaZone {
                    id: id as u32,
                    kind: z["type"]
                        .as_str()
                        .unwrap_or("")
                        .trim_start_matches("ZoneType_")
                        .to_string(),
                    owner: z
                        .get("ownerSeatId")
                        .and_then(Value::as_u64)
                        .map(|x| x as u32),
                    objects: z["objectInstanceIds"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(Value::as_u64)
                        .map(|x| x as u32)
                        .collect(),
                },
            );
        }
        for o in gsm["gameObjects"].as_array().into_iter().flatten() {
            if let Some(id) = o.get("instanceId").and_then(Value::as_u64) {
                self.objects.insert(id as u32, Arc::new(o.clone()));
            }
        }
        for a in gsm["annotations"].as_array().into_iter().flatten() {
            let a = Annotation::from_json(a);
            if !a.is("LayeredEffectCreated") {
                continue;
            }
            let resolved = match a
                .affector
                .and_then(|x| self.objects.get(&x).map(|o| (x, o)))
            {
                Some((x, o)) => {
                    obj::kind(o) == "Ability" || self.zone_of(x).is_some_and(|z| z.kind == "Stack")
                }
                None => true,
            };
            for e in &a.affected {
                self.effect_resolved.insert(*e, resolved);
            }
        }
        for id in gsm["diffDeletedInstanceIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            self.objects.remove(&(id as u32));
        }
        let has_persistent = gsm.get("persistentAnnotations").is_some()
            || gsm.get("diffDeletedPersistentAnnotationIds").is_some();
        if has_persistent && !self.seen_persistent {
            self.seen_persistent = true;
            self.persistent.clear();
        }
        if !self.seen_persistent {
            if let Some(anns) = gsm.get("annotations").and_then(Value::as_array) {
                self.persistent = anns
                    .iter()
                    .map(Annotation::from_json)
                    .filter(Annotation::legacy_persistent)
                    .map(|a| (a.id, Arc::new(a)))
                    .collect();
            }
        }
        for a in gsm["persistentAnnotations"]
            .as_array()
            .into_iter()
            .flatten()
        {
            let a = Annotation::from_json(a);
            self.persistent.insert(a.id, Arc::new(a));
        }
        for id in gsm["diffDeletedPersistentAnnotationIds"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_u64)
        {
            self.persistent.remove(&(id as u32));
        }
        self.applied += 1;
        out
    }

    /// The zone holding an object, by the zones' lists (falling back to its `zoneId`).
    pub fn zone_of(&self, id: u32) -> Option<&ArenaZone> {
        self.zones
            .values()
            .find(|z| z.objects.contains(&id))
            .or_else(|| {
                let zid = self.objects.get(&id)?.get("zoneId")?.as_u64()? as u32;
                self.zones.get(&zid)
            })
    }

    /// The zones of a kind (`Battlefield`, `Hand`, `Library`, `Graveyard`, `Exile`,
    /// `Stack`, `Command`, ...).
    pub fn zones_of_kind<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a ArenaZone> {
        self.zones.values().filter(move |z| z.kind == kind)
    }

    /// The ids of the objects in zones of a kind.
    pub fn ids_in(&self, kind: &str) -> Vec<u32> {
        self.zones_of_kind(kind)
            .flat_map(|z| z.objects.iter().copied())
            .collect()
    }

    pub fn life(&self, seat: u32) -> Option<i64> {
        self.players.get(&seat)?.get("lifeTotal")?.as_i64()
    }

    /// The objects on the battlefield (with an object record).
    pub fn battlefield(&self) -> Vec<u32> {
        self.ids_in("Battlefield")
            .into_iter()
            .filter(|id| self.objects.contains_key(id))
            .collect()
    }
}

/// Field helpers for an Arena game object's JSON.
pub mod obj {
    use serde_json::Value;

    pub fn u(o: &Value, k: &str) -> Option<u32> {
        o.get(k).and_then(Value::as_u64).map(|x| x as u32)
    }
    pub fn grp(o: &Value) -> Option<u32> {
        u(o, "grpId").filter(|g| *g != 0)
    }
    /// `power`/`toughness`/`loyalty` `{value}`: an absent `value` is 0 (proto default).
    pub fn stat(o: &Value, k: &str) -> Option<i64> {
        let v = o.get(k)?;
        Some(v.get("value").and_then(Value::as_i64).unwrap_or(0))
    }
    pub fn strs(o: &Value, k: &str, prefix: &str) -> Vec<String> {
        o.get(k)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .map(|s| s.trim_start_matches(prefix).to_string())
            .collect()
    }
    pub fn kind(o: &Value) -> &str {
        o.get("type")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim_start_matches("GameObjectType_")
    }
    /// The number of abilities Arena lists (`uniqueAbilities`; `abilities` in older logs).
    pub fn abilities(o: &Value) -> usize {
        ["uniqueAbilities", "abilities"]
            .iter()
            .filter_map(|k| o.get(*k).and_then(Value::as_array))
            .map(Vec::len)
            .sum()
    }
    pub fn flag(o: &Value, k: &str) -> bool {
        o.get(k).and_then(Value::as_bool).unwrap_or(false)
    }

    /// The largest magnitude of a game number (life, power, damage, a count of counters,
    /// a turn number) taken from a record. Records are untrusted input: a larger number
    /// is clamped to it, so that nothing built from a record can overflow our engine's
    /// arithmetic.
    pub const LIMIT: i64 = 1_000_000;

    /// A signed game number from a record, clamped to [`LIMIT`].
    pub fn num(x: i64) -> i32 {
        x.clamp(-LIMIT, LIMIT) as i32
    }

    /// A count (damage, counters, life gained) from a record, clamped to `0..=LIMIT`.
    pub fn count(x: i64) -> u32 {
        x.clamp(0, LIMIT) as u32
    }
}
