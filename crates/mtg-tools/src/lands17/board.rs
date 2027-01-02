//! The cards behind Arena's ids, and boards made of them.
//!
//! The columns name the permanents each player has at the end of each turn, and nothing else
//! about them: not whether they're tapped, what's attached to them, their counters, or what
//! an effect did to them. A board built here has every permanent untapped and as printed.
//! What that leaves out is noise, which is why the checks count per card over many games.

use super::ids::{type_words, LandsCard};
use super::texts;
use crate::arena::cards::CardMap;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::game::Game;
use mtg_engine::object::{Characteristics, FaceState, ObjKind, Zone};
use mtg_engine::testing::TestGame;
use mtg_engine::turn::{Step, TurnState};
use mtg_engine::types::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

/// Arena's id for a card or permanent that is face down.
pub const FACE_DOWN: u32 = 3;

/// What an id is in our data.
#[derive(Clone, Debug)]
pub struct Card {
    pub id: u32,
    /// Arena's name for it: a half's or face's own name.
    pub name: String,
    /// What it is here. `None` with the reason in `problem`.
    pub def: Option<Arc<CardDef>>,
    /// Which face of `def` the id names.
    pub face: usize,
    pub token: bool,
    pub problem: Option<&'static str>,
    /// The types 17lands gives a token we don't know.
    pub types: String,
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
    /// Whether the permanent can be a creature by itself: a creature card, a Vehicle, one
    /// whose own text makes it one (a land that animates itself, a Spacecraft), or unknown.
    pub fn may_be_creature(&self) -> bool {
        let Some(def) = &self.def else { return true };
        def.faces.iter().any(|f| {
            let c = &f.chars;
            c.is(CardType::Creature)
                || c.is(CardType::Land)
                || c.has_subtype("Vehicle")
                || c.has_subtype("Spacecraft")
                || c.rules_text.contains(" creature")
        })
    }
    fn unknown(id: u32, name: &str, token: bool, problem: &'static str) -> Card {
        Card {
            id,
            name: name.to_string(),
            def: None,
            face: 0,
            token,
            problem: Some(problem),
            types: String::new(),
        }
    }
}

/// The ids, and the cards already looked up.
pub struct World {
    pub map: CardMap,
    cards: Mutex<HashMap<u32, Arc<Card>>>,
    /// Arena's abilities by key ([`texts::key`]).
    by_key: HashMap<String, Vec<u32>>,
    /// The ids for each key of ours asked about.
    ids: Mutex<HashMap<String, Arc<Vec<u32>>>>,
    /// The ability ids that take mana, or may.
    mana: BTreeSet<u32>,
    /// Those of triggered abilities, and of activated mana abilities.
    triggers: BTreeSet<u32>,
    makes_mana: BTreeSet<u32>,
    /// One id for all the printings of a card.
    one: HashMap<u32, u32>,
}

impl World {
    pub fn new(map: CardMap) -> World {
        let mut by_key: HashMap<String, Vec<u32>> = HashMap::new();
        let (mut mana, mut triggers) = (BTreeSet::new(), BTreeSet::new());
        let mut makes_mana = BTreeSet::new();
        for (id, text) in &map.abilities {
            if takes_mana(text) {
                mana.insert(*id);
            }
            if texts::triggers(text) {
                triggers.insert(*id);
            }
            if texts::makes_mana(text) {
                makes_mana.insert(*id);
            }
            let key = texts::key(text, "CARDNAME", &texts::creature());
            by_key.entry(key).or_default().push(*id);
        }
        let apart: BTreeSet<u32> = map.disputed().into_iter().map(|d| d.0).collect();
        let mut first: HashMap<&str, u32> = HashMap::new();
        let mut one = HashMap::new();
        // (A `BTreeMap`: the lowest id of a name comes first.)
        for (id, l) in &map.lands {
            if !l.token && !apart.contains(id) {
                one.insert(*id, *first.entry(&l.name).or_insert(*id));
            }
        }
        World {
            map,
            cards: Mutex::default(),
            by_key,
            ids: Mutex::default(),
            mana,
            triggers,
            makes_mana,
            one,
        }
    }

    /// The id standing for all the printings of the card an id is of (or of its face or
    /// half).
    pub fn one(&self, id: u32) -> u32 {
        self.one.get(&id).copied().unwrap_or(id)
    }

    /// Whether an ability by Arena's id takes mana, or may for all its text tells.
    pub fn takes_mana(&self, id: u32) -> bool {
        self.mana.contains(&id) || !self.map.abilities.contains_key(&id)
    }

    /// Whether an ability by Arena's id is a triggered one.
    pub fn triggers(&self, id: u32) -> bool {
        self.triggers.contains(&id)
    }

    /// Whether it's an activated mana ability, which is listed now and then.
    pub fn makes_mana(&self, id: u32) -> bool {
        self.makes_mana.contains(&id)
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
    pub fn unknown(&self) -> Vec<(u32, String, &'static str)> {
        let cards = self.cards.lock().unwrap();
        let mut out: Vec<_> = (cards.values())
            .filter_map(|c| Some((c.id, c.name.clone(), c.problem?)))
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
                types: String::new(),
            };
        }
        let lands = self.map.lands.get(&id);
        if let Some(l) = lands.filter(|l| l.token) {
            let types = l.types.clone();
            return Card {
                types,
                ..token_card(id, l)
            };
        }
        let Some((mapped, _)) = self.map.by_id(id) else {
            return Card::unknown(id, "?", false, "id without a name");
        };
        // 17lands names the face or half the id is of, Scryfall's map the card.
        let name = lands.map_or(mapped.as_str(), |l| &l.name);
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
            types: String::new(),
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

/// Something in the place of a token we don't know: a 1/1 with its types.
fn stand_in(card: &Card) -> Characteristics {
    let mut ch = face_down();
    (ch.power, ch.toughness) = (Some(1), Some(1));
    ch.name = card.name.as_str().into();
    if card.types.contains("Artifact") {
        ch.card_types.insert(CardType::Artifact);
    }
    if let Some((_, sub)) = card.types.split_once(" - ") {
        ch.subtypes = sub.split_whitespace().map(Into::into).collect();
    }
    ch
}

/// A token, by its name and types, when they say what it is: a token named after a card is a
/// copy of it, and our card data's tokens with the name and types are all alike.
fn token_card(id: u32, l: &LandsCard) -> Card {
    let types = type_words(l.front_types());
    let named = mtg_data::cards().all_by_name(&l.name);
    if l.copies_a_card() {
        if let Some(def) = CardDb::global().get(&l.name) {
            if def.is_fully_supported() {
                return Card {
                    id,
                    name: l.name.clone(),
                    def: Some(def),
                    face: 0,
                    token: true,
                    problem: None,
                    types: String::new(),
                };
            }
        }
    }
    let same: Vec<_> = (named.iter())
        .filter(|c| c.layout == "token")
        .filter(|c| type_words(c.type_line.as_deref().unwrap_or("")) == types)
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
        types: String::new(),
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

/// The loyalty of a planeswalker made without any, such as a Jace token (CR 701.71a): how many
/// counters it had isn't told. Enough for either of that token's abilities.
const LOYALTY: i32 = 3;

/// Puts a card in a zone as [`mtg_engine::testing::place_card`] does, without computing
/// characteristics in between.
pub fn place(g: &mut Game, p: PlayerId, def: Arc<CardDef>, zone: Zone) -> ObjectId {
    let (loyalty, defense) = {
        let c = &def.front().chars;
        let some = |n: i32| if n > 0 { n } else { LOYALTY };
        (c.loyalty.map(some), c.defense)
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
            // A token we don't know is still a creature, to be counted or targeted.
            if card.token && card.types.contains("Creature") {
                let d = Arc::new(CardDef::custom(stand_in(card)));
                let x = place(&mut self.t.g, PlayerId(p as u8), d, Zone::Battlefield);
                self.t.g.objects[x.0 as usize].kind = ObjKind::Token;
            }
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
            if let Some(n) = o.base.loyalty {
                o.counters.insert(counters::LOYALTY.into(), n.max(1) as u32);
            }
        }
        if card.token && card.id != FACE_DOWN {
            o.kind = ObjKind::Token;
        }
        // Which doors of a Room are unlocked isn't told: both.
        if def.faces[0].chars.has_subtype("Room") {
            self.t.g.special.rooms.unlocked.insert(x, [true, true]);
        }
        self.placed.push((p, card.id, x));
        Some(x)
    }

    /// Jumps to a step of a player's turn.
    pub fn to_step(&mut self, active: usize, step: Step) {
        self.t.set_step(PlayerId(active as u8), step);
        if step == Step::Untap {
            // The turn is before it, not over.
            self.t.g.turn.schedule = TurnState::default_schedule();
        }
        self.t.g.events.clear();
    }
}

/// How many there are of each.
pub fn counts<T: Ord>(v: impl IntoIterator<Item = T>) -> BTreeMap<T, usize> {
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
            (
                "When CARDNAME enters, unless you pay its cost, sacrifice it.",
                true,
            ),
            ("Equip {1}", true),
            ("When CARDNAME enters, draw a card.", false),
        ] {
            assert_eq!(takes_mana(text), takes, "{text}");
        }
    }
}
