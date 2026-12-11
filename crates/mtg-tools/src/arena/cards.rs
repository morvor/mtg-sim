//! Arena card ids (`grpId`) → our cards.
//!
//! Sources, in order:
//! 1. `--grp-map` files: TSV (`grpId<TAB>card name`, `#` comments) or JSON (an object
//!    `{"grpId_to_card": {"<id>": {"card_name": ...}}}`, entries marked `"synthetic": true`
//!    skipped; `{"tokens": {"<id>": {"kind": "copy", "name": ...}}}` for token copies of
//!    cards; `{"arena_only_cards": {"<id>": {"resolves_to": ...}}}`; or a flat
//!    `{"<id>": "name"}` object).
//! 2. Scryfall's `arena_id` in the Oracle bulk file (one printing per Oracle card).
//! 3. Inferred within the logs read: objects whose `name` (a localized-title id) equals
//!    that of an object mapped by 1 or 2 have the same card name (other printings of the
//!    card); a basic land (supertype Basic, type Land, one basic land type) is that basic.

use super::state::obj;
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};

/// How an id was mapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Via {
    GrpMap,
    Scryfall,
    TitleId,
    BasicLand,
    /// The back face of a double-faced card, by its other face's id (`othersideGrpId`).
    OtherFace,
    /// A predefined token (Treasure, Food, Clue, ..., CR 111.10) by its subtype.
    Predefined,
    /// A token with no abilities, from Arena's characteristics.
    Vanilla,
}

#[derive(Default)]
pub struct CardMap {
    /// From `--grp-map` files.
    pub extra: HashMap<u32, String>,
    /// From Scryfall's Oracle bulk data.
    pub scryfall: HashMap<u32, String>,
    /// Inferred from title ids.
    pub inferred: HashMap<u32, String>,
    /// Title id → card name (from directly mapped objects); `None` when two names
    /// conflict.
    pub titles: HashMap<u64, Option<String>>,
}

impl CardMap {
    pub fn with_scryfall() -> CardMap {
        let mut m = CardMap::default();
        for c in mtg_data::cards().iter() {
            if let Some(id) = c.arena_id {
                if c.is_playable_card() {
                    m.scryfall.insert(id, c.name.clone());
                }
            }
        }
        m
    }

    /// Loads a `--grp-map` file (TSV or JSON). Returns the number of entries read.
    pub fn load_extra(&mut self, path: &std::path::Path) -> Result<usize, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let n0 = self.extra.len();
        if text.trim_start().starts_with('{') {
            let v: Value =
                serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
            self.load_json(&v);
        } else {
            for line in text.lines() {
                let line = line.trim_end_matches('\r');
                if line.trim().is_empty() || line.starts_with('#') {
                    continue;
                }
                let mut it = line.splitn(2, '\t');
                let (Some(id), Some(name)) = (it.next(), it.next()) else {
                    continue;
                };
                if let Ok(id) = id.trim().parse::<u32>() {
                    self.extra.insert(id, name.trim().to_string());
                }
            }
        }
        Ok(self.extra.len() - n0)
    }

    pub fn load_json(&mut self, v: &Value) {
        let mut any = false;
        if let Some(m) = v.get("grpId_to_card").and_then(Value::as_object) {
            any = true;
            for (k, e) in m {
                if e.get("synthetic").and_then(Value::as_bool) == Some(true) {
                    continue;
                }
                if let (Ok(id), Some(name)) = (k.parse::<u32>(), e["card_name"].as_str()) {
                    self.extra.insert(id, name.to_string());
                }
            }
        }
        if let Some(m) = v.get("tokens").and_then(Value::as_object) {
            any = true;
            for (k, e) in m {
                if e["kind"].as_str() != Some("copy") {
                    continue;
                }
                if let (Ok(id), Some(name)) = (k.parse::<u32>(), e["name"].as_str()) {
                    self.extra.insert(id, name.to_string());
                }
            }
        }
        if let Some(m) = v.get("arena_only_cards").and_then(Value::as_object) {
            any = true;
            for (k, e) in m {
                if let (Ok(id), Some(name)) = (k.parse::<u32>(), e["resolves_to"].as_str()) {
                    self.extra.insert(id, name.to_string());
                }
            }
        }
        if !any {
            if let Some(m) = v.as_object() {
                for (k, e) in m {
                    if let (Ok(id), Some(name)) = (k.parse::<u32>(), e.as_str()) {
                        self.extra.insert(id, name.to_string());
                    }
                }
            }
        }
    }

    /// A directly mapped id (1, 2).
    pub fn direct(&self, grp: u32) -> Option<(&str, Via)> {
        if let Some(n) = self.extra.get(&grp) {
            return Some((n, Via::GrpMap));
        }
        self.scryfall.get(&grp).map(|n| (n.as_str(), Via::Scryfall))
    }

    /// Learns title ids from the objects of a record (call for every record before
    /// resolving).
    pub fn learn(&mut self, objects: &[&Value]) {
        for o in objects {
            let (Some(g), Some(t)) = (obj::grp(o), o.get("name").and_then(Value::as_u64)) else {
                continue;
            };
            if !matches!(obj::kind(o), "Card" | "Token") {
                continue;
            }
            let Some((name, _)) = self.direct(g) else {
                continue;
            };
            let name = name.to_string();
            match self.titles.get(&t) {
                None => {
                    self.titles.insert(t, Some(name));
                }
                Some(Some(n)) if *n != name => {
                    self.titles.insert(t, None);
                }
                _ => {}
            }
        }
        for o in objects {
            let (Some(g), Some(t)) = (obj::grp(o), o.get("name").and_then(Value::as_u64)) else {
                continue;
            };
            if self.direct(g).is_some() {
                continue;
            }
            if let Some(Some(n)) = self.titles.get(&t) {
                self.inferred.insert(g, n.clone());
            }
        }
    }

    /// The card name of an Arena object's id (its front face's, for a double-faced card).
    pub fn by_id(&self, g: u32) -> Option<(String, Via)> {
        if let Some((n, via)) = self.direct(g) {
            return Some((n.to_string(), via));
        }
        self.inferred.get(&g).map(|n| (n.clone(), Via::TitleId))
    }

    /// The card name of an Arena object, and how it was found. An object whose own id
    /// isn't known but whose other face's is (`othersideGrpId`) is that card's back face
    /// (`Via::OtherFace`): Arena gives a double-faced card's back face its own id and the
    /// other face's as `othersideGrpId`, and Scryfall's `arena_id` is the front face's.
    pub fn resolve(&self, o: &Value) -> Option<(String, Via)> {
        if let Some(g) = obj::grp(o) {
            if let Some(r) = self.by_id(g) {
                return Some(r);
            }
        }
        if let Some(n) = basic_land(o) {
            return Some((n.to_string(), Via::BasicLand));
        }
        let other = obj::u(o, "othersideGrpId")?;
        self.by_id(other).map(|(n, _)| (n, Via::OtherFace))
    }
}

/// A basic land by its types: supertype Basic, card type Land only, one basic land type.
pub fn basic_land(o: &Value) -> Option<&'static str> {
    let sup = obj::strs(o, "superTypes", "SuperType_");
    let types = obj::strs(o, "cardTypes", "CardType_");
    let subs = obj::strs(o, "subtypes", "SubType_");
    if !sup.iter().any(|s| s == "Basic") || types != ["Land"] || subs.len() != 1 {
        return None;
    }
    let snow = sup.iter().any(|s| s == "Snow");
    Some(match (subs[0].as_str(), snow) {
        ("Plains", false) => "Plains",
        ("Island", false) => "Island",
        ("Swamp", false) => "Swamp",
        ("Mountain", false) => "Mountain",
        ("Forest", false) => "Forest",
        ("Plains", true) => "Snow-Covered Plains",
        ("Island", true) => "Snow-Covered Island",
        ("Swamp", true) => "Snow-Covered Swamp",
        ("Mountain", true) => "Snow-Covered Mountain",
        ("Forest", true) => "Snow-Covered Forest",
        _ => return None,
    })
}

/// Mapping coverage of a set of card grpIds.
#[derive(Clone, Debug, Default)]
pub struct Coverage {
    pub ids: usize,
    pub mapped: BTreeMap<Via, usize>,
}

impl Coverage {
    pub fn mapped_total(&self) -> usize {
        self.mapped.values().sum()
    }
    pub fn line(&self) -> String {
        let parts: Vec<String> = self
            .mapped
            .iter()
            .map(|(v, n)| format!("{v:?} {n}"))
            .collect();
        format!(
            "{}/{} card ids mapped ({})",
            self.mapped_total(),
            self.ids,
            parts.join(", ")
        )
    }
}
