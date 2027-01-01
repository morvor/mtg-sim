//! Arena card ids (`grpId`) → our cards.
//!
//! Sources, in order:
//! 1. `--grp-map` files: TSV (`grpId<TAB>card name[<TAB>set code]`, `#` comments; made from
//!    Scryfall's per-printing data by `scripts/arena_grp_map.py`) or JSON (an object
//!    `{"grpId_to_card": {"<id>": {"card_name": ...}}}`, entries marked `"synthetic": true`
//!    skipped; `{"tokens": {"<id>": {"kind": "copy", "name": ...}}}` for token copies of
//!    cards; `{"arena_only_cards": {"<id>": {"resolves_to": ...}}}`; or a flat
//!    `{"<id>": "name"}` object).
//! 2. Scryfall's `arena_id` in the Oracle bulk file (one printing per Oracle card).
//! 3. 17lands' `cards.csv`, given as a `--grp-map` file too (told by its header; not in this
//!    repository, see `docs/17lands/README.md`): cards, also those Scryfall has no id for, the
//!    second faces and halves of cards, and tokens. Where it names an id otherwise than 1 or
//!    2, those win and the id is counted ([`CardMap::disputed`]), but for a card Arena has
//!    changed (17lands writes `A-` before its name, as Scryfall does for its own entry of
//!    it): such an id is the changed card, which isn't ours.
//! 4. Inferred within the logs read: objects whose `name` (a localized-title id) equals
//!    that of an object mapped by 1 to 3 have the same card name (other printings of the
//!    card); a basic land (supertype Basic, type Land, one basic land type) is that basic.
//!
//! 17lands' `abilities.csv`, another `--grp-map` file, gives the texts of Arena's ability ids.

use super::state::obj;
use crate::lands17::ids::{self, Ids, LandsCard};
use crate::lands17::texts;
use mtg_engine::ability::Ability;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

/// How an id was mapped.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Via {
    GrpMap,
    Scryfall,
    /// 17lands' `cards.csv`.
    Lands17,
    TitleId,
    BasicLand,
    /// The back face of a double-faced card, by its other face's id (`othersideGrpId`).
    OtherFace,
    /// A predefined token (Treasure, Food, Clue, ..., CR 111.10) by its subtype.
    Predefined,
    /// A token with no abilities but keywords, from Arena's characteristics.
    Vanilla,
    /// Such a token that something has changed, from the characteristics it was seen with
    /// when nothing had.
    KnownToken,
    /// A token with other abilities, from Arena's characteristics and the texts of its
    /// abilities in 17lands' `abilities.csv`.
    Described,
}

/// An ability's text as our compiler reads it, by Arena's id.
type Compiled = HashMap<u32, Option<Arc<Vec<Ability>>>>;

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
    /// The (card id, title id) pairs of the card and token objects seen.
    seen: BTreeSet<(u32, u64)>,
    /// The set code of each id a `--grp-map` TSV gives one for.
    pub sets: BTreeMap<u32, String>,
    /// Token id → the token as it was seen with nothing changing it; `None` when two
    /// sightings differ (a token created with a power and toughness of its own).
    pub tokens: BTreeMap<u32, Option<Arc<Value>>>,
    /// 17lands' `cards.csv`.
    pub lands: BTreeMap<u32, LandsCard>,
    /// 17lands' `abilities.csv`: Arena's ability ids and their texts.
    pub abilities: BTreeMap<u32, String>,
    compiled: Mutex<Compiled>,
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

    /// Loads a `--grp-map` file (TSV or JSON, or 17lands' `cards.csv` or `abilities.csv`).
    /// Returns what was read.
    pub fn load(&mut self, path: &std::path::Path) -> Result<String, String> {
        Ok(match ids::load(path)? {
            Some(Ids::Cards(c)) => {
                let (n, tokens) = (c.len(), c.values().filter(|c| c.token).count());
                self.lands.extend(c);
                format!("{n} ids, {tokens} of them tokens")
            }
            Some(Ids::Abilities(a)) => {
                let n = a.len();
                self.abilities.extend(a);
                format!("{n} ability texts")
            }
            None => format!("{} ids", self.load_extra(path)?),
        })
    }

    /// The ids `cards.csv` and the maps before it give to different cards, with both names.
    /// A card's own face or half is no difference, nor is a name that differs only in
    /// letters outside ASCII, case or punctuation.
    pub fn disputed(&self) -> Vec<(u32, String, String)> {
        let plain = |s: &str| -> String {
            (s.chars().filter(|c| c.is_ascii_alphanumeric()))
                .map(|c| c.to_ascii_lowercase())
                .collect()
        };
        (self.lands.iter())
            .filter_map(|(id, l)| {
                let (ours, _) = self.before(*id)?;
                let same = plain(ours) == plain(&l.name)
                    || ours.split(" // ").any(|f| plain(f) == plain(&l.name));
                (!same).then(|| (*id, ours.to_string(), l.name.clone()))
            })
            .collect()
    }

    /// An ability id's text compiled for an object that has it, if our compiler reads all
    /// of it.
    pub fn ability(&self, id: u32) -> Option<Arc<Vec<Ability>>> {
        let text = self.abilities.get(&id)?;
        if let Some(a) = self.compiled.lock().unwrap().get(&id) {
            return a.clone();
        }
        let a = texts::compile(text, "CARDNAME", &texts::creature()).map(Arc::new);
        self.compiled.lock().unwrap().insert(id, a.clone());
        a
    }

    /// Loads a TSV or JSON `--grp-map` file. Returns the number of entries read.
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
                let mut it = line.split('\t');
                let (Some(id), Some(name)) = (it.next(), it.next()) else {
                    continue;
                };
                if let Ok(id) = id.trim().parse::<u32>() {
                    self.extra.insert(id, name.trim().to_string());
                    if let Some(set) = it.next().map(str::trim).filter(|s| !s.is_empty()) {
                        self.sets.insert(id, set.to_string());
                    }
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

    /// The set of an id: its own, or, for an id no map has, the set of the nearest ids that
    /// have one (Arena numbers a set's cards together), `a..b` when they differ. `None`
    /// without a map with sets.
    pub fn set_of(&self, grp: u32) -> Option<String> {
        let own = self.sets.get(&grp);
        if let Some(s) = own.or_else(|| Some(&self.lands.get(&grp)?.set)) {
            return Some(s.clone());
        }
        let below = self.sets.range(..grp).next_back().map(|(_, s)| s.as_str());
        let above = self.sets.range(grp..).next().map(|(_, s)| s.as_str());
        match (below, above) {
            (Some(a), Some(b)) if a == b => Some(a.to_string()),
            (None, None) => None,
            (a, b) => Some(format!("{}..{}", a.unwrap_or(""), b.unwrap_or(""))),
        }
    }

    /// An id in the maps before 17lands' (1, 2).
    fn before(&self, grp: u32) -> Option<(&str, Via)> {
        if let Some(n) = self.extra.get(&grp) {
            // A reversible printing, with the same card on both sides, is called "X // X".
            let n = match n.split_once(" // ") {
                Some((a, b)) if a == b => a,
                _ => n,
            };
            return Some((n, Via::GrpMap));
        }
        self.scryfall.get(&grp).map(|n| (n.as_str(), Via::Scryfall))
    }

    /// A directly mapped id (1 to 3).
    pub fn direct(&self, grp: u32) -> Option<(&str, Via)> {
        let lands = self
            .lands
            .get(&grp)
            .map(|l| (l.name.as_str(), Via::Lands17));
        // Scryfall gives some ids of changed cards to the card they were changed from.
        if lands.is_some_and(|(n, _)| n.starts_with("A-")) {
            return lands;
        }
        // A token only by the name of a card it copies; other tokens are told by what the
        // record says of them.
        let card = |n: &str| (mtg_data::cards().by_name(n)).is_some_and(|c| c.is_playable_card());
        self.before(grp)
            .or_else(|| lands.filter(|(n, _)| !self.lands[&grp].token || card(n)))
    }

    /// Notes an object's title id (every record's objects, before [`CardMap::infer`]).
    pub fn observe(&mut self, o: &Value) {
        if !matches!(obj::kind(o), "Card" | "Token") {
            return;
        }
        if let (Some(g), Some(t)) = (obj::grp(o), o.get("name").and_then(Value::as_u64)) {
            self.seen.insert((g, t));
        }
    }

    /// Notes a token seen with nothing changing its characteristics.
    pub fn observe_token(&mut self, o: &Arc<Value>) {
        use super::build::{ability_numbers, arena_chars};
        let Some(g) = obj::grp(o) else { return };
        let same = |a: &Value| {
            arena_chars(a) == arena_chars(o) && ability_numbers(a) == ability_numbers(o)
        };
        match self.tokens.get(&g) {
            None => self.tokens.insert(g, Some(o.clone())),
            Some(Some(a)) if !same(a) => self.tokens.insert(g, None),
            _ => None,
        };
    }

    /// Infers names from the title ids observed (before resolving).
    pub fn infer(&mut self) {
        for (g, t) in &self.seen {
            let Some(name) = self.direct(*g).map(|(n, _)| n.to_string()) else {
                continue;
            };
            match self.titles.get(t) {
                None => {
                    self.titles.insert(*t, Some(name));
                }
                Some(Some(n)) if *n != name => {
                    self.titles.insert(*t, None);
                }
                _ => {}
            }
        }
        for (g, t) in &self.seen {
            if self.direct(*g).is_some() {
                continue;
            }
            if let Some(Some(n)) = self.titles.get(t) {
                self.inferred.insert(*g, n.clone());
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
            match self.by_id(g) {
                // `cards.csv` names the face or half the id is of.
                Some((n, Via::Lands17)) => return Some(whole_card(n)),
                Some(r) => return Some(r),
                None => {}
            }
        }
        if let Some(n) = basic_land(o) {
            return Some((n.to_string(), Via::BasicLand));
        }
        let other = obj::u(o, "othersideGrpId")?;
        self.by_id(other).map(|(n, _)| (n, Via::OtherFace))
    }
}

/// The card a name of `cards.csv` is of: the name is a double-faced card's back face's, or a
/// half's or Adventure's, for an id of its own.
fn whole_card(name: String) -> (String, Via) {
    let Some(c) = mtg_data::cards().by_name(&name) else {
        return (name, Via::Lands17);
    };
    let back = c.faces().get(1).is_some_and(|f| f.name == name);
    let double = mtg_engine::card::Layout::from_scryfall(&c.layout).is_double_faced_or_meld();
    match back && double {
        true => (c.name.clone(), Via::OtherFace),
        false => (c.name.clone(), Via::Lands17),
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
