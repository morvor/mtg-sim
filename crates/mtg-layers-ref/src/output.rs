//! The result of the computation.

use crate::model::*;
use crate::subtypes::{self, Kind};
use serde::{Deserialize, Serialize};

/// An object's characteristics after all continuous effects (CR 613).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComputedObject {
    pub id: ObjectId,
    pub zone: Zone,
    pub owner: PlayerId,
    /// `None` outside the battlefield and the stack.
    pub controller: Option<PlayerId>,
    pub name: Option<String>,
    pub mana_cost: Option<String>,
    pub mana_value: i64,
    pub color_indicator: Option<Vec<Color>>,
    pub colors: Vec<Color>,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<String>,
    /// "Is every creature type" (changeling and similar effects).
    pub all_creature_types: bool,
    /// "Has all names of nonlegendary creature cards" (CR 612.7), besides `name`.
    #[serde(default)]
    pub all_creature_names: bool,
    pub supertypes: Vec<Supertype>,
    pub abilities: Vec<Ability>,
    /// `None` when the object has no power (a noncreature permanent, CR 208.3).
    pub power: Option<i64>,
    pub toughness: Option<i64>,
    /// Power and toughness after layer 7b (CR 208.4b).
    pub base_power: Option<i64>,
    pub base_toughness: Option<i64>,
    pub loyalty: Option<i64>,
    pub defense: Option<i64>,
    pub face_down: bool,
    pub phased_out: bool,
    /// The copiable values: the characteristics after layer 1 (CR 613.2c, 707.2).
    pub copiable: Characteristics,
}

impl ComputedObject {
    pub fn is(&self, t: CardType) -> bool {
        self.card_types.contains(&t)
    }

    pub fn has_ability(&self, name: &str) -> bool {
        self.abilities
            .iter()
            .any(|a| a.name.eq_ignore_ascii_case(name))
    }

    pub fn ability_names(&self) -> Vec<&str> {
        self.abilities.iter().map(|a| a.name.as_str()).collect()
    }

    /// Whether the object has the subtype (an object that is every creature type has every
    /// creature type).
    pub fn has_subtype(&self, s: &str) -> bool {
        let n = |x: &str| x.replace('\u{2019}', "'").to_ascii_lowercase();
        self.subtypes.iter().any(|x| n(x) == n(s))
            || (self.all_creature_types && subtypes::kind(s) == Kind::Creature)
    }

    pub fn has_color(&self, c: Color) -> bool {
        self.colors.contains(&c)
    }

    pub fn has_supertype(&self, s: Supertype) -> bool {
        self.supertypes.contains(&s)
    }

    /// Power and toughness, if the object has them.
    pub fn pt(&self) -> Option<(i64, i64)> {
        Some((self.power?, self.toughness?))
    }
}

/// A player's abilities after player-affecting effects (CR 613.10).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComputedPlayer {
    pub id: PlayerId,
    pub abilities: Vec<String>,
}

/// One effect applied in one layer, in the order applied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceStep {
    /// "1a", "1b", "2", ..., "7d", or "players".
    pub layer: String,
    /// The listed effect's id, `object:ability name` for a static ability, or
    /// `object:kind counters`.
    pub effect: String,
    /// The objects (or `player:N`) it applied to.
    pub objects: Vec<String>,
}

/// The whole result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ComputedState {
    pub objects: Vec<ComputedObject>,
    pub players: Vec<ComputedPlayer>,
    pub trace: Vec<TraceStep>,
}

impl ComputedState {
    pub fn get(&self, id: &str) -> Option<&ComputedObject> {
        self.objects.iter().find(|o| o.id == id)
    }

    pub fn player(&self, id: PlayerId) -> Option<&ComputedPlayer> {
        self.players.iter().find(|p| p.id == id)
    }

    /// The effects applied in `layer`, in order.
    pub fn applied_in(&self, layer: &str) -> Vec<&str> {
        self.trace
            .iter()
            .filter(|t| t.layer == layer)
            .map(|t| t.effect.as_str())
            .collect()
    }
}
