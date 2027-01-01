//! The cards behind Arena's ids, and boards made of them.
//!
//! The columns name the permanents each player has at the end of each turn, and nothing else
//! about them: not whether they're tapped, what's attached to them, their counters, or what
//! an effect did to them. A board built here has every permanent untapped and as printed.
//! What that leaves out is noise, which is why the checks count per card over many games.

use super::ids::LandsCard;
use super::texts;
use crate::arena::cards::CardMap;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::game::Game;
use mtg_engine::object::{Characteristics, FaceState, ObjKind, Zone};
use mtg_engine::testing::TestGame;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

/// Arena's id for a card or permanent that is face down.
pub const FACE_DOWN: u32 = 3;

/// What an id is in our data.
#[derive(Debug)]
pub struct Card {
    pub id: u32,
    /// Arena's name for it: a half's or face's own name.
    pub name: String,
    /// What it is here. `None` with the reason in `problem`.
    pub def: Option<Arc<CardDef>>,
    /// Which face of `def` the id names.
    pub face: usize,
    /// The id of the whole of a card with halves, whose halves have ids of their own.
    pub token: bool,
    pub problem: Option<&'static str>,
}

impl Card {
    /// The characteristics of the face the id names.
    pub fn chars(&self) -> Option<&Characteristics> {
        Some(&self.def.as_ref()?.faces.get(self.face)?.chars)
    }
    /// The card's name here (both halves), for reports.
    pub fn full_name(&self) -> &str {
        self.def.as_ref().map_or(&self.name, |d| &d.name)
    }
    pub fn is(&self, t: CardType) -> bool {
        self.chars().is_some_and(|c| c.is(t))
    }
    fn unknown(id: u32, name: &str, token: bool, problem: &'static str) -> Card {
        Card {
            id,
            name: name.to_string(),
            def: None,
            face: 0,
            token,
            problem: Some(problem),
        }
    }
}

/// The ids, and the cards already looked up.
pub struct World {
    pub map: CardMap,
    cards: Mutex<HashMap<u32, Arc<Card>>>,
    /// Arena's triggered abilities by key ([`texts::key`]).
    by_key: HashMap<String, Vec<u32>>,
    /// The ids for each key of ours asked about.
    ids: Mutex<HashMap<String, Arc<Vec<u32>>>>,
    /// The ability ids that take mana, or may.
    mana: BTreeSet<u32>,
}

impl World {
    pub fn new(map: CardMap) -> World {
        let mut by_key: HashMap<String, Vec<u32>> = HashMap::new();
        let mut mana = BTreeSet::new();
        for (id, text) in &map.abilities {
            if takes_mana(text) {
                mana.insert(*id);
            }
            let key = texts::key(text, "CARDNAME", &texts::creature());
            by_key.entry(key).or_default().push(*id);
        }
        World {
            map,
            cards: Mutex::default(),
            by_key,
            ids: Mutex::default(),
            mana,
        }
    }

    /// Whether an ability by Arena's id takes mana, or may for all its text tells.
    pub fn takes_mana(&self, id: u32) -> bool {
        self.mana.contains(&id) || !self.map.abilities.contains_key(&id)
    }

    /// Arena's ids for a triggered ability of ours: those with its text, or, when none has,
    /// those worded most like it.
    pub fn ability_ids(&self, key: &str) -> Arc<Vec<u32>> {
        if let Some(v) = self.ids.lock().unwrap().get(key) {
            return v.clone();
        }
        let v = self.by_key.get(key).cloned().unwrap_or_else(|| {
            let mut best = (0.6, vec![]);
            for (k, ids) in &self.by_key {
                // Only those that begin alike can be the same trigger.
                if k.get(..4) != key.get(..4) {
                    continue;
                }
                let l = texts::likeness(k, key);
                if l > best.0 {
                    best = (l, ids.clone());
                } else if l == best.0 {
                    best.1.extend(ids);
                }
            }
            best.1
        });
        let v = Arc::new(v);
        self.ids.lock().unwrap().insert(key.to_string(), v.clone());
        v
    }

    /// The ids looked up that are no card here, with why.
    pub fn unknown(&self) -> Vec<(u32, String)> {
        let cards = self.cards.lock().unwrap();
        let mut out: Vec<_> = (cards.values())
            .filter_map(|c| Some((c.id, format!("{}: {}", c.name, c.problem?))))
            .collect();
        out.sort();
        out
    }

    pub fn card(&self, id: u32) -> Arc<Card> {
        if let Some(c) = self.cards.lock().unwrap().get(&id) {
            return c.clone();
        }
        let c = Arc::new(self.look_up(id));
        self.cards.lock().unwrap().insert(id, c.clone());
        c
    }

    fn look_up(&self, id: u32) -> Card {
        if id == FACE_DOWN {
            return Card {
                id,
                name: "a face-down card".into(),
                def: Some(Arc::new(CardDef::custom(face_down()))),
                face: 0,
                token: true,
                problem: None,
            };
        }
        let lands = self.map.lands.get(&id);
        let token = lands.is_some_and(|l| l.token);
        let Some((mapped, _)) = self.map.by_id(id) else {
            return Card::unknown(id, "?", token, "id without a name");
        };
        // 17lands names the face or half the id is of, Scryfall's map the card.
        let name = lands.map_or(mapped.as_str(), |l| &l.name);
        if let Some(l) = lands.filter(|_| token) {
            return token_card(id, l);
        }
        if name.starts_with("A-") {
            return Card::unknown(id, name, false, "changed by Arena");
        }
        let Some(sc) = mtg_data::cards().by_name(&mapped) else {
            return Card::unknown(id, name, false, "not in the card data");
        };
        if !sc.is_paper() {
            return Card::unknown(id, name, false, "digital-only card");
        }
        let Some(def) = CardDb::global().get(&mapped) else {
            return Card::unknown(id, name, false, "not in the card data");
        };
        if !def.is_fully_supported() {
            return Card::unknown(id, name, false, "not fully supported");
        }
        let face = def.faces.iter().position(|f| f.chars.name == name);
        Card {
            id,
            name: name.to_string(),
            face: face.unwrap_or(0),
            def: Some(def),
            token: false,
            problem: None,
        }
    }
}

/// Whether an ability's text takes mana, or offers to: a mana symbol other than in mana it
/// adds, or paying.
fn takes_mana(text: &str) -> bool {
    use std::sync::OnceLock;
    static ADD: OnceLock<regex::Regex> = OnceLock::new();
    static MANA: OnceLock<regex::Regex> = OnceLock::new();
    let add = ADD.get_or_init(|| regex::Regex::new(r"(?i)\badds? (\{[^}]*\}|,| or )+").unwrap());
    let mana = MANA.get_or_init(|| regex::Regex::new(r"\{[0-9WUBRGXCS]").unwrap());
    let text = add.replace_all(text, "");
    mana.is_match(&text) || text.to_lowercase().contains("pay")
}

/// A face-down permanent (CR 708.2a).
fn face_down() -> Characteristics {
    let mut ch = Characteristics {
        rules_text: Arc::from(""),
        power: Some(2),
        toughness: Some(2),
        ..Default::default()
    };
    ch.card_types.insert(CardType::Creature);
    ch
}

/// A token, by its name and types, when they say what it is: a token named after a card is a
/// copy of it, and our card data's tokens with the name and types are all alike.
fn token_card(id: u32, l: &LandsCard) -> Card {
    let front = l.types.split(" // ").next().unwrap_or("");
    let words = |s: &str| {
        let s = s.replace('\u{2014}', "-");
        let mut v: Vec<String> = (s.split_whitespace().filter(|w| *w != "-"))
            .filter(|w| *w != "Token")
            .map(str::to_string)
            .collect();
        v.sort();
        v
    };
    let types = words(front);
    let named = mtg_data::cards().all_by_name(&l.name);
    if named.iter().any(|c| c.is_playable_card()) {
        if let Some(def) = CardDb::global().get(&l.name) {
            if def.is_fully_supported() {
                return Card {
                    id,
                    name: l.name.clone(),
                    def: Some(def),
                    face: 0,
                    token: true,
                    problem: None,
                };
            }
        }
    }
    let same: Vec<_> = (named.iter())
        .filter(|c| c.layout == "token")
        .filter(|c| words(c.type_line.as_deref().unwrap_or("")) == types)
        .collect();
    let looks = |c: &mtg_data::scryfall::ScryfallCard| {
        (
            c.power.clone(),
            c.toughness.clone(),
            c.oracle_text.clone(),
            c.colors.clone(),
        )
    };
    let Some(first) = same.first() else {
        return Card::unknown(id, &l.name, true, "token not in the card data");
    };
    if same.iter().any(|c| looks(c) != looks(first)) {
        return Card::unknown(id, &l.name, true, "several tokens with the name and types");
    }
    let def = CardDef::from_scryfall(first);
    if !def.is_fully_supported() {
        return Card::unknown(id, &l.name, true, "token not fully supported");
    }
    Card {
        id,
        name: l.name.clone(),
        def: Some(Arc::new(def)),
        face: 0,
        token: true,
        problem: None,
    }
}

/// A game made of a board.
pub struct Board {
    pub t: TestGame,
    /// The permanents placed: whose, the id they're of, ours.
    pub placed: Vec<(usize, u32, ObjectId)>,
    /// The ids of permanents that couldn't be.
    pub missing: [Vec<u32>; 2],
}

thread_local! {
    /// An empty game to start from.
    static EMPTY: Game = TestGame::new(2).g.clone();
}

/// Puts a card in a zone as [`mtg_engine::testing::place_card`] does, without computing
/// characteristics in between.
pub fn place(g: &mut Game, p: PlayerId, def: Arc<CardDef>, zone: Zone) -> ObjectId {
    let (loyalty, defense) = {
        let c = &def.front().chars;
        (c.loyalty, c.defense)
    };
    let id = g.create_card_object(def, p, zone);
    match zone {
        Zone::Library(q) => g.players[q.idx()].library.push(id),
        Zone::Hand(q) => g.players[q.idx()].hand.push(id),
        Zone::Graveyard(q) => g.players[q.idx()].graveyard.push(id),
        Zone::Exile => g.exile.push(id),
        Zone::Battlefield => {
            g.battlefield.push(id);
            let o = &mut g.objects[id.0 as usize];
            o.controller = p;
            o.base_controller = p;
            o.summoning_sick = false;
            for (n, kind) in [(loyalty, counters::LOYALTY), (defense, counters::DEFENSE)] {
                if let Some(n) = n {
                    o.counters.insert(kind.into(), n.max(0) as u32);
                }
            }
        }
        _ => {}
    }
    g.dirty = true;
    id
}

/// An empty board, in the first player's main phase.
pub fn empty() -> Board {
    Board {
        t: TestGame {
            g: empty_game(),
            script: Default::default(),
        },
        placed: Vec::new(),
        missing: Default::default(),
    }
}

pub fn empty_game() -> Game {
    EMPTY.with(Clone::clone)
}

/// Builds a board: each player's permanents, and their life.
pub fn build(
    world: &World,
    permanents: [&[u32]; 2],
    life: [f64; 2],
    active: usize,
    step: Step,
) -> Board {
    let mut b = empty();
    for p in 0..2 {
        if life[p] > 0.0 {
            b.t.g.players[p].life = life[p] as i32;
        }
        for id in permanents[p] {
            let card = world.card(*id);
            b.put(p, &card);
        }
    }
    b.t.g.turn.number = 9;
    b.t.g.players.iter_mut().for_each(|p| p.turns_taken = 4);
    b.to_step(active, step);
    b
}

impl Board {
    /// Puts a permanent of a player's on the battlefield; `None` when we don't know it.
    pub fn put(&mut self, p: usize, card: &Card) -> Option<ObjectId> {
        let Some(def) = card.def.clone() else {
            self.missing[p].push(card.id);
            return None;
        };
        let back = card.face == 1 && def.layout.is_double_faced();
        let x = place(
            &mut self.t.g,
            PlayerId(p as u8),
            def.clone(),
            Zone::Battlefield,
        );
        let o = &mut self.t.g.objects[x.0 as usize];
        if back {
            o.face = FaceState::Back;
            o.base = def.characteristics(FaceState::Back);
        }
        if card.token && card.id != FACE_DOWN {
            o.kind = ObjKind::Token;
        }
        self.placed.push((p, card.id, x));
        Some(x)
    }

    /// Jumps to a step of a player's turn.
    pub fn to_step(&mut self, active: usize, step: Step) {
        self.t.set_step(PlayerId(active as u8), step);
        self.t.g.events.clear();
    }
}

/// How many of each id two lists have.
pub fn counts(v: impl IntoIterator<Item = u32>) -> BTreeMap<u32, usize> {
    let mut out = BTreeMap::new();
    for x in v {
        *out.entry(x).or_default() += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn which_abilities_take_mana() {
        for (text, takes) in [
            ("{2}{G}: CARDNAME gets +1/+1 until end of turn.", true),
            ("{T}: Add {G} or {W}.", false),
            ("{1}, {T}: Add {G}{G}.", true),
            ("When CARDNAME enters, you may pay {2}.", true),
            ("When CARDNAME enters, unless you pay its cost, sacrifice it.", true),
            ("Equip {1}", true),
            ("When CARDNAME enters, draw a card.", false),
        ] {
            assert_eq!(takes_mana(text), takes, "{text}");
        }
    }
}
