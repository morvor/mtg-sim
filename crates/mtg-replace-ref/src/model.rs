//! The small game model the reference works on: players, objects and their
//! characteristics. Only what CR 614–616 needs to decide which effects apply and what
//! the resulting events do.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type PlayerId = u32;
pub type ObjectId = u32;
pub type EffectId = u32;

#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Library,
    Hand,
    #[default]
    Battlefield,
    Graveyard,
    Stack,
    Exile,
    Command,
    /// Not in the game yet (a token about to be created), or not any more (its owner has
    /// left the game, CR 800.4a).
    Outside,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardType {
    Artifact,
    Battle,
    Creature,
    Enchantment,
    Instant,
    Kindred,
    Land,
    Planeswalker,
    Sorcery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

impl Color {
    pub const ALL: [Color; 5] = [
        Color::White,
        Color::Blue,
        Color::Black,
        Color::Red,
        Color::Green,
    ];
}

/// Steps of a turn (CR 500–514), for skip effects.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    CombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

/// The characteristics of an object as far as replacement effects look at them.
/// For an object on the battlefield these are its current characteristics (the caller
/// computes layers); for a card elsewhere, its characteristics in that zone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chars {
    pub name: String,
    pub types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub colors: Vec<Color>,
    /// Lower-case keyword abilities the reference looks at: "infect", "wither",
    /// "lifelink".
    pub keywords: Vec<String>,
    /// Its total toxic value (CR 702.164b): the poison counters its controller gives a player
    /// it deals combat damage to as a creature (120.3g). 0: none, or the caller gives them.
    #[serde(skip_serializing_if = "is_zero")]
    pub toxic: u32,
    pub power: Option<i64>,
    pub toughness: Option<i64>,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

impl Chars {
    pub fn has_type(&self, t: CardType) -> bool {
        self.types.contains(&t)
    }
    pub fn has_keyword(&self, k: &str) -> bool {
        self.keywords.iter().any(|x| x.eq_ignore_ascii_case(k))
    }
    pub fn is_permanent_card(&self) -> bool {
        !self.types.is_empty()
            && !self.has_type(CardType::Instant)
            && !self.has_type(CardType::Sorcery)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Object {
    pub id: ObjectId,
    pub owner: PlayerId,
    /// Controller (battlefield and stack). `None` elsewhere: the owner is then the
    /// player the rules treat as affected (CR 616.1).
    pub controller: Option<PlayerId>,
    /// On the battlefield: an effect gives its controller control of it, which ends as that
    /// player leaves the game (CR 800.4a; its default controller controls it then). False:
    /// it's under that player's control by default, and is exiled as they leave if they
    /// don't own it. `control_effects` says more.
    pub control_effect: bool,
    /// The effects giving players control of it that exist now, oldest first: the last one's
    /// player controls it (CR 613.7), who should be `controller`. README reading 31.
    pub control_effects: Vec<ControlEffect>,
    /// The player who controls it by default (CR 110.2, 110.2b): under whose control it
    /// entered, or who put it onto the stack. `None`: its owner (without a control effect,
    /// `controller`).
    pub default_controller: Option<PlayerId>,
    pub zone: Zone,
    pub token: bool,
    pub chars: Chars,
    pub tapped: bool,
    pub damage: u32,
    pub counters: BTreeMap<String, u32>,
    pub in_combat: bool,
    /// The object whose "this permanent ..." abilities this object has, when it is a
    /// copy of something (CR 707). `None`: its own.
    pub abilities_from: Option<ObjectId>,
    /// Its copiable values (CR 707.2) when they differ from `chars` (non-copy effects
    /// change it); what a copy of it gets. `None`: `chars`.
    pub copiable: Option<Chars>,
    /// Choices made as it entered ("choose a color" ...), label → value.
    pub choices: BTreeMap<String, String>,
    /// A face-down permanent (CR 708.2): `chars` are those it has face down, and the
    /// abilities given with it as their source don't exist.
    pub face_down: bool,
    /// Of a face-down permanent: the characteristics it has face up, and has again once it
    /// leaves the battlefield. `None`: `chars` stay as they are.
    pub face_up_chars: Option<Chars>,
    /// It has no abilities: a copy of a face-down permanent (CR 707.2, 708.2a).
    pub no_abilities: bool,
}

/// An effect that gives a player control of an object (CR 613.1b).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ControlEffect {
    /// The player it gives control to. `None`: whoever controls `source`, for a static
    /// ability ("You control enchanted creature", Mind Control; CR 109.5).
    pub player: Option<PlayerId>,
    /// The permanent it needs on the battlefield ("for as long as ~ remains on the
    /// battlefield", or a static ability of it): the effect ends as that leaves.
    pub source: Option<ObjectId>,
}

impl Chars {
    /// What a permanent turned face down becomes: "a 2/2 face-down creature with no text, no
    /// name, no subtypes, and no mana cost" (CR 708.2a).
    pub fn face_down() -> Chars {
        Chars {
            types: vec![CardType::Creature],
            power: Some(2),
            toughness: Some(2),
            ..Default::default()
        }
    }
}

impl Object {
    pub fn controller_or_owner(&self) -> PlayerId {
        self.controller.unwrap_or(self.owner)
    }

    /// Whether the abilities given with this object as their source exist.
    pub fn has_abilities(&self) -> bool {
        !self.face_down && !self.no_abilities
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Player {
    pub id: PlayerId,
    pub life: i64,
    pub counters: BTreeMap<String, u32>,
    /// Library, top card first.
    pub library: Vec<ObjectId>,
    pub left_game: bool,
    /// An effect says this player can't win the game.
    pub cant_win: bool,
    /// They won: an effect says so, or every other player has left the game (CR 104.2a).
    pub won: bool,
    /// They lost, and so left the game (`left_game`, CR 104.5).
    pub lost: bool,
    /// Set when the player draws from an empty library (CR 121.4).
    pub drew_from_empty_library: bool,
    /// Cards drawn in the current step (for "the first one they draw in each of their
    /// draw steps").
    pub cards_drawn_this_step: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GameState {
    /// Players in turn order.
    pub players: Vec<Player>,
    pub active_player: PlayerId,
    pub step: Step,
    pub objects: Vec<Object>,
}

impl Default for GameState {
    fn default() -> Self {
        GameState {
            players: vec![],
            active_player: 0,
            step: Step::PrecombatMain,
            objects: vec![],
        }
    }
}

impl GameState {
    pub fn obj(&self, id: ObjectId) -> Option<&Object> {
        self.objects.iter().find(|o| o.id == id)
    }
    pub fn obj_mut(&mut self, id: ObjectId) -> Option<&mut Object> {
        self.objects.iter_mut().find(|o| o.id == id)
    }
    pub fn player(&self, id: PlayerId) -> Option<&Player> {
        self.players.iter().find(|p| p.id == id)
    }
    pub fn player_mut(&mut self, id: PlayerId) -> Option<&mut Player> {
        self.players.iter_mut().find(|p| p.id == id)
    }
    /// An id no object has: one above the largest, or (if the largest is the largest
    /// possible) the smallest unused one.
    pub fn next_object_id(&self) -> ObjectId {
        match self.objects.iter().map(|o| o.id).max() {
            None => 1,
            Some(m) if m < ObjectId::MAX => m + 1,
            Some(_) => (1..=ObjectId::MAX)
                .find(|i| self.obj(*i).is_none())
                .unwrap_or(0),
        }
    }
    /// Players in APNAP order (CR 101.4): the active player, then the others in turn
    /// order.
    pub fn apnap(&self) -> Vec<PlayerId> {
        let n = self.players.len();
        let start = self
            .players
            .iter()
            .position(|p| p.id == self.active_player)
            .unwrap_or(0);
        (0..n).map(|i| self.players[(start + i) % n].id).collect()
    }
    /// The player who makes a choice `p` would make: `p`, or the next player in turn order
    /// if `p` has left the game (CR 800.4h).
    pub fn still_in_game(&self, p: PlayerId) -> PlayerId {
        let n = self.players.len();
        let Some(i) = self.players.iter().position(|x| x.id == p) else {
            return p;
        };
        (0..n)
            .map(|k| &self.players[(i + k) % n])
            .find(|x| !x.left_game)
            .map_or(p, |x| x.id)
    }
    pub fn apnap_rank(&self, p: PlayerId) -> usize {
        self.apnap()
            .iter()
            .position(|&x| x == p)
            .unwrap_or(usize::MAX)
    }
    pub fn on_battlefield(&self, id: ObjectId) -> bool {
        self.obj(id).is_some_and(|o| o.zone == Zone::Battlefield)
    }
    pub fn count_controlled(&self, p: PlayerId, f: impl Fn(&Object) -> bool) -> usize {
        self.objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield && o.controller_or_owner() == p && f(o))
            .count()
    }
}
