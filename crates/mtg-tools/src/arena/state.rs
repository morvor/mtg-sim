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
    /// an event: effects, counters, attachments, levels, designations.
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
                        | "ReplacementEffect"
                        | "Attachment"
                        | "ClassLevel"
                        | "Designation"
                        | "EnteredZoneThisTurn"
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
    /// The record is of the 2018-19 protocol, without `persistentAnnotations`: each
    /// message's `annotations` repeat the effects in force, so those describing the state
    /// ([`Annotation::legacy_persistent`]) of the last message with annotations stand in for
    /// the persistent ones. Known of a record before its first message is applied.
    pub older: bool,
    /// Effect id → whether the effect was created by a spell or ability resolving (its
    /// `LayeredEffectCreated` annotation's affector was an ability, an instant or sorcery
    /// spell, or unknown) rather than by a static ability of a permanent or permanent
    /// spell (a characteristic-defining ability already applies on the stack).
    pub effect_resolved: BTreeMap<u32, bool>,
    /// What each effect of a resolved spell or ability in force adds to an object's power
    /// and toughness, by effect number ([`ArenaState::effect_number`]) and object: the
    /// `PowerToughnessModCreated` annotation of the message the effect came with. `None`
    /// when the record doesn't say (an effect that sets power and toughness has no such
    /// annotation, nor has one older than the last full state).
    pub pt_changes: BTreeMap<(u32, u32), Option<(i64, i64)>>,
    /// The turn each object on the battlefield entered it, 0 when it was there already in
    /// the last full state.
    pub entered: BTreeMap<u32, u32>,
    /// The record is a 17lands export, which leaves out the annotations of effects that
    /// give or remove abilities.
    pub export: bool,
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
                older: self.older,
                export: self.export,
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
                    obj::kind(o) == "Ability"
                        || self.zone_of(x).is_some_and(|z| z.kind == "Stack")
                            && obj::strs(o, "cardTypes", "CardType_")
                                .iter()
                                .any(|t| t == "Instant" || t == "Sorcery")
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
        if self.older {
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
        self.note_pt_changes(gsm);
        let here = self.ids_in("Battlefield");
        self.entered.retain(|x, _| here.contains(x));
        let turn = if full { 0 } else { self.turn.turn_number };
        for x in here {
            self.entered.entry(x).or_insert(turn);
        }
        self.applied += 1;
        out
    }

    /// Whether a permanent entered the battlefield this turn, as Arena says (but for
    /// tokens) or as the states read show.
    pub fn entered_this_turn(&self, id: u32) -> bool {
        self.entered.get(&id) == Some(&self.turn.turn_number)
            || self.persistent.values().any(|a| {
                a.is("EnteredZoneThisTurn")
                    && a.affected.contains(&id)
                    && a.affector
                        .and_then(|z| self.zones.get(&z))
                        .is_some_and(|z| z.kind == "Battlefield")
            })
    }

    /// Whether the game has ended: a player has left it, whose objects Arena may still
    /// list (CR 800.4a).
    pub fn over(&self) -> bool {
        self.stage.as_deref() == Some("GameOver")
    }

    /// The number of an annotation's continuous effect: its `effect_id`. The older
    /// protocol has none; there the affector of a resolved spell's or ability's effect is
    /// the effect itself.
    pub fn effect_number(&self, a: &Annotation) -> Option<u32> {
        match a.int("effect_id") {
            Some(e) => u32::try_from(e).ok(),
            None if self.older => a.affector,
            None => None,
        }
    }

    /// Whether an annotation's continuous effect was made by a spell or ability resolving,
    /// not by a permanent's static ability. Arena names the ability whose resolution
    /// created an effect (`sourceAbilityGRPID`) and tells what created an effect as it
    /// begins; in the older protocol the affector isn't a permanent.
    pub fn resolved_effect(&self, a: &Annotation) -> bool {
        a.details.contains_key("sourceAbilityGRPID")
            || match a.int("effect_id") {
                Some(e) => self.effect_resolved.get(&(e as u32)).copied(),
                None => None,
            }
            .unwrap_or_else(|| {
                self.older
                    && !a
                        .affector
                        .is_some_and(|x| self.zone_of(x).is_some_and(|z| z.kind == "Battlefield"))
            })
    }

    /// Keeps [`ArenaState::pt_changes`] up to date after a message.
    fn note_pt_changes(&mut self, gsm: &Value) {
        // The message's changes of power and toughness, by object. Counters put on it have
        // one too; they are placed as counters.
        let mut changes: BTreeMap<u32, Vec<(i64, i64)>> = BTreeMap::new();
        let mut counters: Vec<(u32, (i64, i64))> = Vec::new();
        for a in gsm["annotations"].as_array().into_iter().flatten() {
            let a = Annotation::from_json(a);
            let n = |k: &str| a.int(k).unwrap_or(0);
            if a.is("PowerToughnessModCreated") {
                for x in &a.affected {
                    let of = changes.entry(*x).or_default();
                    of.push((n("power"), n("toughness")));
                }
            } else if a.is("CounterAdded") {
                let by = match n("counter_type") {
                    1 => n("transaction_amount"),
                    2 => n("transaction_amount").saturating_neg(),
                    _ => continue,
                };
                counters.extend(a.affected.iter().map(|x| (*x, (by, by))));
            }
        }
        for (x, by) in counters {
            if let Some(of) = changes.get_mut(&x) {
                if let Some(i) = of.iter().position(|c| *c == by) {
                    of.remove(i);
                }
            }
        }
        let mut now = BTreeMap::new();
        let mut new: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for a in self.persistent.values() {
            if a.is("Counter")
                || !(a.is("ModifiedPower") || a.is("ModifiedToughness"))
                || !self.resolved_effect(a)
            {
                continue;
            }
            let Some(e) = self.effect_number(a) else {
                continue;
            };
            for x in &a.affected {
                match self.pt_changes.get(&(e, *x)) {
                    Some(c) => {
                        now.insert((e, *x), *c);
                    }
                    None => {
                        now.insert((e, *x), None);
                        new.entry(*x).or_default().push(e);
                    }
                }
            }
        }
        for (x, effects) in &new {
            // As many changes as new effects: they are theirs.
            let of = changes.get(x).map_or(&[][..], Vec::as_slice);
            if of.len() == effects.len() {
                for (e, c) in effects.iter().zip(of) {
                    now.insert((*e, *x), Some(*c));
                }
            }
        }
        if self.older {
            // The older protocol gives a change once for all the objects an effect changes.
            for (x, effects) in &new {
                for e in effects {
                    let mut same = now.iter().filter(|((f, _), c)| f == e && c.is_some());
                    if let (None, Some((_, c))) = (now[&(*e, *x)], same.next()) {
                        let c = *c;
                        now.insert((*e, *x), c);
                    }
                }
            }
        }
        self.pt_changes = now;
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
