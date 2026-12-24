//! The model: a game state reduced to what state-based actions (CR 704) and putting
//! triggered abilities on the stack (CR 603.3, 117.5) read and change.
//!
//! Everything here is plain data with a serde JSON form (see the crate README). Fields that
//! default sensibly are optional in JSON (`#[serde(default)]`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub type PlayerId = u32;
pub type ObjId = u32;

/// The whole input (and output) state.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct State {
    /// Players in turn order (seating order). Players who left the game stay listed with
    /// `left_game: true`.
    pub players: Vec<Player>,
    /// The player whose turn it is (CR 102.1). May have left the game (CR 800.4j).
    pub active_player: PlayerId,
    /// The player who would receive priority once the loop ends; `None` means the active
    /// player (CR 117.3a/b).
    pub priority_player: Option<PlayerId>,
    pub variant: Variant,
    /// Shared life and poison totals of Two-Headed Giant teams (CR 810.4, 810.9); read only
    /// when `variant.two_headed_giant`.
    pub teams: Vec<TeamTotals>,
    pub objects: Vec<Object>,
    /// The stack, bottom first (the last element is the topmost object, CR 405.2).
    pub stack: Vec<StackItem>,
    /// Triggered abilities that have triggered and are waiting to be put on the stack, in the
    /// order they triggered (CR 603.3). The caller lists them complete: abilities that
    /// trigger on these triggering (CR 603.3b's second part) are not derived from them.
    pub pending_triggers: Vec<PendingTrigger>,
    /// Events that happened since the last time a player received priority and haven't been
    /// checked for triggers yet; the loop checks the model's triggered abilities against them
    /// first (CR 603.2). See [`Event`] for the kinds read.
    pub events: Vec<Event>,
    /// The loop runs in a cleanup step (CR 514.3a and the last sentence of 704.3).
    pub cleanup_step: bool,
    /// The next fresh object id (CR 400.7: an object that changes zones becomes a new
    /// object). Fresh ids are always above every id in use: those of objects and the sources
    /// and subjects of abilities on the stack or waiting (0: no lower bound beyond that).
    pub next_id: ObjId,
    /// Set once the game has ended.
    pub game_over: Option<GameOutcome>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Variant {
    /// CR 810: shared team life and poison (704.6a, 704.6b; 704.5c is ignored), players win
    /// and lose as a team (810.8a). Uses the shared team turns option (810.2).
    pub two_headed_giant: bool,
    /// CR 805, the shared team turns option (always on in Two-Headed Giant; the default
    /// Archenemy setup uses it too, 904.2): APNAP order goes team by team (805.6), and each
    /// team puts all the triggered abilities its players control on the stack in one order
    /// of its choice (805.7).
    pub shared_team_turns: bool,
    /// CR 903: commander damage (704.6c) and commanders returning to the command zone (704.6d).
    pub commander: bool,
    /// CR 904: 704.6e.
    pub archenemy: bool,
    /// CR 901: 704.6f.
    pub planechase: bool,
    /// CR 809, Emperor: a team loses the game if its emperor loses (809.5b); uses limited
    /// range of influence (give each player's `range`).
    pub emperor: bool,
    /// CR 807, Grand Melee: uses limited range of influence (807.2a, give `range`); planes
    /// and phenomena aren't exempt from it (801.18). Several stacks (807.5) aren't modeled.
    pub grand_melee: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Player {
    pub id: PlayerId,
    pub life: i64,
    pub poison: u32,
    /// The player attempted to draw a card from a library with no cards in it since the last
    /// time state-based actions were checked (CR 704.5b).
    pub drew_from_empty_library: bool,
    /// Team in a team game (CR 102.3, 810); players without a team are each their own team.
    pub team: Option<u32>,
    /// The player has left the game (CR 104.5, 800.4).
    pub left_game: bool,
    /// The player lost the game (set when they lose; they also leave the game).
    pub lost: bool,
    /// Speed (CR 702.179); `None` = the player has no speed.
    pub speed: Option<u32>,
    /// Combat damage dealt to this player by each commander over the game (CR 903.10a),
    /// keyed by the commander's identity (`Object::commander`).
    pub commander_damage: BTreeMap<String, u32>,
    /// The player's protection abilities (CR 702.16c, 702.16j: Auras can't be attached).
    pub protections: Vec<Protection>,
    /// The planar controller in a Planechase game (CR 901.6).
    pub planar_controller: bool,
    /// The player's starting life total (CR 103.4: 20; 40 in Commander, 103.4c), for "your
    /// life total becomes equal to your starting life total". In Two-Headed Giant the team's
    /// is used instead: 30 (103.4a).
    pub starting_life: i64,
    /// The limited range of influence option (CR 801): the players within this player's
    /// range of influence, as determined when the turn began (801.2c). `None`: no limit.
    /// The player is always within their own range (801.2b), listed or not.
    pub range: Option<Vec<PlayerId>>,
    /// The emperor of their team in an Emperor game (CR 809.2, 809.5).
    pub emperor: bool,
    /// One-shot "the next time you would lose the game this turn, instead ..." effects
    /// applying to this player (Stunning Reversal, Nira, Hellkite Duelist): each is used up
    /// when it replaces a loss (the caller drops them when the turn ends).
    pub loss_replacements: Vec<LossReplacementEffect>,
}

/// A one-shot loss replacement effect of a player (no source object).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct LossReplacementEffect {
    pub label: String,
    pub instructions: Vec<LossInstruction>,
}

/// One instruction of an "if you would lose the game, instead ..." replacement (CR 614,
/// 104.3), done in order by the player whose loss it replaces ("you").
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LossInstruction {
    /// "Exile [this]" (Exquisite Archangel, The Golden Throne): the source, if it is still
    /// where it was (a source this check moved stays where it went, reading 31).
    ExileSource,
    /// "Exile [this], then return it to the battlefield transformed under your control"
    /// (Liliana's Other Contract): a new object with its other face up (`other_face`); a card
    /// with no other face stays in exile (712.11a), and so does one whose other face is an
    /// instant or sorcery (712.11b), or a token (111.8).
    ExileSourceReturnTransformed,
    /// "You lose this emblem" (Puresteel Angel's emblem): the source ceases to exist.
    RemoveSource,
    /// "Shuffle your hand, your graveyard, and all permanents you own into your library"
    /// (Lich's Mirror: all three; Puresteel Angel's emblem: the graveyard only).
    ShuffleIntoLibrary {
        #[serde(default)]
        hand: bool,
        #[serde(default)]
        graveyard: bool,
        #[serde(default)]
        permanents: bool,
    },
    /// "Your life total becomes N" (in Two-Headed Giant, the team's, 810.9c).
    LifeBecomes { life: i64 },
    /// "Your life total becomes equal to your starting life total".
    LifeBecomesStarting,
    /// "You lose all poison counters" (in Two-Headed Giant, the team's, 810.10b).
    LosePoisonCounters,
    /// "Draw N cards": recorded (`cards_drawn` event), not performed.
    Draw { cards: u32 },
}

/// Which loss replacement a player chose (CR 616.1), in a `loss_replacement` decision.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LossReplacementRef {
    /// A static ability of `source` (`lose_replacement` or `loss_replacement`).
    Static { source: ObjId },
    /// `player`'s one-shot effect at `index` of `Player::loss_replacements`.
    Effect { player: PlayerId, index: usize },
}

/// The characteristics of an object's other face, or of what a bestowed Aura becomes: the
/// characteristics the model reads.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Face {
    pub name: String,
    pub card_types: Vec<CardType>,
    pub supertypes: Vec<Supertype>,
    pub subtypes: Vec<String>,
    pub colors: Vec<Color>,
    pub power: i64,
    pub toughness: i64,
    /// Printed loyalty: a planeswalker face put onto the battlefield gets this many loyalty
    /// counters (306.5b).
    pub loyalty: Option<u32>,
    pub keywords: Vec<String>,
    pub enchant: Option<Enchant>,
    pub statics: Vec<StaticAbility>,
    pub triggers: Vec<TriggeredAbility>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            id: 0,
            life: 20,
            poison: 0,
            drew_from_empty_library: false,
            team: None,
            left_game: false,
            lost: false,
            speed: None,
            commander_damage: BTreeMap::new(),
            protections: Vec::new(),
            planar_controller: false,
            starting_life: 20,
            range: None,
            emperor: false,
            loss_replacements: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct TeamTotals {
    pub team: u32,
    pub life: i64,
    pub poison: u32,
}

#[derive(
    Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    #[default]
    Battlefield,
    Graveyard,
    Exile,
    Hand,
    Library,
    Stack,
    Command,
    /// The bottom of a scheme deck (CR 704.6e).
    SchemeDeck,
    /// The bottom of a planar deck (CR 901, 704.6f).
    PlanarDeck,
    /// The ante zone (CR 407; objects there don't leave the game with their owner, 800.4n).
    Ante,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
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
    Dungeon,
    Scheme,
    Phenomenon,
    Plane,
    Emblem,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Supertype {
    Legendary,
    World,
    Basic,
    Snow,
    Ongoing,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    White,
    Blue,
    Black,
    Red,
    Green,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Sector {
    Alpha,
    Beta,
    Gamma,
}

/// What an Aura, Equipment or other permanent is attached to.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Attachment {
    Object(ObjId),
    Player(PlayerId),
}

/// A protection ability (CR 702.16), as far as attachments are concerned.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Protection {
    /// CR 702.16j.
    Everything,
    Color(Color),
    /// Protection from a card type (e.g. enchantments, artifacts), CR 702.16a.
    CardType(CardType),
    /// Protection from a subtype (e.g. Auras), CR 702.16a.
    Subtype(String),
    /// Protection from a player (CR 702.16k): objects that player controls.
    Player(PlayerId),
}

/// What an Aura can legally enchant (its enchant ability, CR 303.4a, 702.5).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Enchant {
    /// "Enchant [permanent quality]": the filter is relative to the Aura's controller.
    Permanent(Filter),
    /// "Enchant player" / "Enchant opponent": relative to the Aura's controller.
    Player(Rel),
    /// "Enchant creature card in a graveyard" (Animate Dead, Dance of the Dead): a card in
    /// `zone` matching the filter. Protection and similar abilities of the card don't
    /// function there (Animate Dead ruling).
    CardInZone { zone: Zone, filter: Filter },
    /// "Enchant creature put onto the battlefield with this Aura" (Animate Dead after its
    /// trigger; Necromancy): only the permanent `object` (by id, CR 400.7), matching the
    /// filter.
    Specific { object: ObjId, filter: Filter },
}

/// A player relative to "you" (the controller of the ability or Aura in question).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Rel {
    #[default]
    Any,
    You,
    /// An opponent of you (CR 102.2, 102.3).
    Opponent,
    /// A player other than you ("another player", "each other player").
    NotYou,
}

/// A permanent filter. All present conditions must hold; empty lists mean "any".
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Filter {
    /// At least one of these card types.
    pub types: Vec<CardType>,
    /// At least one of these subtypes.
    pub subtypes: Vec<String>,
    /// All of these supertypes.
    pub supertypes: Vec<Supertype>,
    /// Exactly this name.
    pub name: Option<String>,
    /// Who controls it, relative to the ability's controller.
    pub controller: Rel,
    /// Who owns it, relative to the ability's controller ("put into your graveyard").
    pub owner: Rel,
    /// At least one of these colors.
    pub colors: Vec<Color>,
    /// None of these colors ("nonwhite").
    pub not_colors: Vec<Color>,
    /// `Some(true)`: tokens only; `Some(false)`: nontokens only.
    pub token: Option<bool>,
    /// It has no counters of this kind (undying's "if it had no +1/+1 counters on it",
    /// read from last known information for leaves-the-battlefield abilities).
    pub without_counter: Option<String>,
    /// `Some(true)`: only the ability's own source ("this"); `Some(false)`: excludes it
    /// ("another", "other").
    pub this: Option<bool>,
    /// Power in this range ("with power 4 or greater"): the model's power, after counters
    /// and `modify_pt` (see [`Object::power`]).
    pub power: Option<Range>,
    /// Toughness in this range, computed like `power`.
    pub toughness: Option<Range>,
    /// It has at least one counter of this kind ("with a phylactery counter on it").
    pub with_counter: Option<String>,
    /// The number of counters of a kind is in a range ("nine or more incarnation counters").
    pub counter_count: Option<CounterCount>,
    /// It has all of these keywords (as given in `Object::keywords`, e.g. "flying").
    pub keywords: Vec<String>,
    /// `Some(true)`: its controller is its owner; `Some(false)`: a player other than its
    /// owner controls it (Bronze Bombshell).
    pub controlled_by_owner: Option<bool>,
    /// `Some(true)`: an attacking creature ("attacking creatures you control"); read from
    /// last known information for leaves-the-battlefield abilities (603.10a).
    pub attacking: Option<bool>,
    /// `Some(true)`: a blocking creature.
    pub blocking: Option<bool>,
    /// If not empty, it also matches at least one of these ("a legendary permanent or an
    /// artifact").
    pub any_of: Vec<Filter>,
    /// "A creature dealt damage by [this creature / equipped creature] this turn": the
    /// object's `damaged_by_this_turn` lists that object (CR 400.7: the same object).
    pub dealt_damage_by: Option<DamagedBy>,
}

/// Whose damage this turn a filter asks about (`Filter::dealt_damage_by`).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DamagedBy {
    /// The ability's source ("dealt damage by this creature this turn", Sengir Vampire).
    This,
    /// The object the ability's source is attached to ("dealt damage by equipped creature
    /// / enchanted creature this turn", Scythe of the Wretched, Vampiric Embrace), as it is
    /// when the ability triggers: only the currently equipped creature counts (Unscythe
    /// ruling).
    Attached,
}

/// An inclusive range of numbers; a missing bound is open. `{}` matches everything.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct Range {
    pub at_least: Option<i64>,
    pub at_most: Option<i64>,
}

impl Range {
    pub fn at_least(n: i64) -> Range {
        Range {
            at_least: Some(n),
            at_most: None,
        }
    }
    pub fn at_most(n: i64) -> Range {
        Range {
            at_least: None,
            at_most: Some(n),
        }
    }
    pub fn contains(&self, n: i64) -> bool {
        self.at_least.map(|l| n >= l).unwrap_or(true)
            && self.at_most.map(|h| n <= h).unwrap_or(true)
    }
    /// For counts of objects: with neither bound, "one or more" ("you control a Dwarf").
    pub fn count_contains(&self, n: i64) -> bool {
        if self.at_least.is_none() && self.at_most.is_none() {
            n >= 1
        } else {
            self.contains(n)
        }
    }
}

/// "With N or more [kind] counters on it".
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct CounterCount {
    pub kind: String,
    pub at_least: Option<i64>,
    pub at_most: Option<i64>,
}

/// A battle being attacked, a creature attacking or blocking: only the facts the model reads.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct CombatStatus {
    pub attacking: bool,
    pub blocking: bool,
    /// For a battle: one or more attacking creatures are attacking it (CR 704.5x).
    pub attacked: bool,
}

/// An object: a permanent, a card in another zone, an emblem, a token or copy anywhere.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Object {
    pub id: ObjId,
    pub name: String,
    pub owner: PlayerId,
    pub controller: PlayerId,
    /// The player who would control it if no control-changing effect applied (CR 800.4a,
    /// 800.4c). `None` means its owner.
    pub default_controller: Option<PlayerId>,
    pub zone: Zone,
    pub token: bool,
    /// A copy of a card (not a token), e.g. a copy cast from exile (CR 704.5e).
    pub card_copy: bool,
    /// A copy of a spell (CR 704.5e, 707.10a).
    pub spell_copy: bool,
    pub phased_out: bool,
    pub tapped: bool,
    pub card_types: Vec<CardType>,
    pub supertypes: Vec<Supertype>,
    pub subtypes: Vec<String>,
    pub colors: Vec<Color>,
    /// Power and toughness before counters and before this model's own `modify_pt` static
    /// abilities (i.e. after layers 7a and 7b).
    pub power: i64,
    pub toughness: i64,
    /// Counters by kind: "+1/+1", "-1/-1", "loyalty", "defense", "lore", ...
    pub counters: BTreeMap<String, u32>,
    /// Damage marked (CR 120.6).
    pub damage: u32,
    /// The objects that dealt damage to this object this turn, by id (any damage, combat or
    /// not). A source that has changed zones since is a different object (CR 400.7); an
    /// object that changes zones starts with an empty list.
    pub damaged_by_this_turn: Vec<ObjId>,
    /// Dealt damage by a source with deathtouch since state-based actions were last checked
    /// (CR 704.5h).
    pub deathtouch_damage: bool,
    pub indestructible: bool,
    /// Regeneration shields (CR 701.19a).
    pub regeneration_shields: u32,
    pub cant_be_regenerated: bool,
    pub attached_to: Option<Attachment>,
    /// For Auras: what they can enchant. An Aura without one can't legally enchant anything.
    pub enchant: Option<Enchant>,
    /// Reconfigure (CR 702.151, 301.5c). An attached Equipment with reconfigure isn't a
    /// creature (702.151b): pass it without the creature type. One that is a creature while
    /// attached becomes unattached (704.5p) whether or not it has reconfigure.
    pub reconfigure: bool,
    pub protections: Vec<Protection>,
    /// The object's timestamp (CR 613.7), read by the Role rule (704.5z).
    pub timestamp: u64,
    /// When the object most recently gained the world supertype (CR 704.5k); larger is later.
    /// Defaults to `timestamp` when 0.
    pub world_since: u64,
    /// "Can't have more than N counters of kind K on it" (CR 704.5r).
    pub max_counters: BTreeMap<String, u32>,
    /// A dungeon's venture marker is on its bottommost room (CR 704.5t, 309.6).
    pub venture_on_bottommost_room: bool,
    /// A battle's protector (CR 310.9).
    pub protector: Option<PlayerId>,
    pub combat: CombatStatus,
    /// Space sculptor (CR 702.158) and sector designations.
    pub space_sculptor: bool,
    pub sector: Option<Sector>,
    /// Start your engines! (CR 702.179).
    pub start_your_engines: bool,
    /// Keyword abilities the object has, as the caller computes them (e.g. "flying"), read
    /// only by filters (`Filter::keywords`).
    pub keywords: Vec<String>,
    /// The commander identity, if this object is a commander (CR 903.3).
    pub commander: Option<String>,
    /// Put into its current zone since state-based actions were last checked (CR 704.6d).
    pub entered_zone_since_last_check: bool,
    /// A scheme card (CR 904): face up, ongoing via `supertypes`.
    pub face_up: bool,
    /// A double-faced card's other face.
    pub other_face: Option<Box<Face>>,
    /// A bestowed Aura (CR 702.103b): the object's characteristics are the Aura's, and
    /// `bestow_creature` (if given) what it is once it ceases to be bestowed.
    pub bestowed: bool,
    /// The characteristics of a bestowed Aura's card as the enchantment creature it is when
    /// not bestowed (702.103e-g). Without it, ceasing to be bestowed removes the Aura
    /// subtype and the enchant ability and adds the creature type.
    pub bestow_creature: Option<Box<Face>>,
    /// A double-faced permanent with its back face up (CR 701.27h).
    pub transformed: bool,
    pub statics: Vec<StaticAbility>,
    pub triggers: Vec<TriggeredAbility>,
}

/// A static ability of the kinds the loop must know about. It functions while its source is
/// a phased-in permanent on the battlefield, or (for emblems, schemes, planes and
/// phenomena) in the command zone (CR 113.6p).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct StaticAbility {
    pub effect: StaticEffect,
    /// "As long as ..." / "If ..." conditions.
    pub condition: Option<Condition>,
}

impl Default for StaticAbility {
    fn default() -> Self {
        StaticAbility {
            effect: StaticEffect::CantLose,
            condition: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StaticEffect {
    /// "[Filter] get +P/+T" (layer 7c), relative to the source's controller.
    ModifyPt {
        power: i64,
        toughness: i64,
        affects: Filter,
    },
    /// "The 'legend rule' doesn't apply to [filter]" (Mirror Gallery, Mirror Box, Cadric).
    LegendRuleDoesntApply { affects: Filter },
    /// "You can't lose the game" (Platinum Angel, Lich's Mastery, Gideon's emblem).
    CantLose,
    /// "Your opponents can't win the game": kept for completeness; no state-based action
    /// makes a player win (CR 104.2a overrides it), so the loop never reads it.
    OpponentsCantWin,
    /// "You don't lose the game for having 0 or less life" (Lich, Phyrexian Unlife).
    DontLoseForZeroLife,
    /// "If you would lose the game, instead ..." (Lich's Mirror), first form: the owned
    /// permanents and the hand and graveyard cards go to the library (if
    /// `shuffle_into_library`), then the life total becomes `life_becomes`. Same as
    /// `loss_replacement` with those two instructions.
    LoseReplacement {
        shuffle_into_library: bool,
        life_becomes: Option<i64>,
    },
    /// "If you would lose the game, instead [instructions]" (Exquisite Archangel, The Golden
    /// Throne, Liliana's Other Contract, Lich's Mirror, Puresteel Angel's emblem).
    LossReplacement { instructions: Vec<LossInstruction> },
    /// "If [affects] would be destroyed, regenerate it" (Clergy of the Holy Nimbus, Mossbridge
    /// Troll: `affects` is "this"): a replacement effect that regenerates it each time it
    /// would be destroyed (CR 701.19b), unless it can't be regenerated (701.19c).
    Regenerate { affects: Filter },
    /// "If a creature dying causes a triggered ability of a permanent you control to trigger,
    /// that ability triggers an additional time" (Teysa Karlov, CR 603.2d). Same as
    /// `additional_trigger` with `cause: dying` (creatures) and `abilities_of: permanents`.
    DyingTriggersAdditionalTime,
    /// "If [cause] causes a triggered ability of [abilities_of] to trigger, that ability
    /// triggers an additional time" (CR 603.2d): Annie Joins Up, Harmonic Prodigy, Roaming
    /// Throne, Delney, Jabs, Fractured Realm, Wizard's Staff, Drivnod, Gandalf the White,
    /// The Masamune's granted ability. `as_long_as` is the caller's value of an "as long as"
    /// condition (Bifur, Sanctum of All, Wizard from Beyond). Each such ability adds one.
    AdditionalTrigger {
        #[serde(default)]
        cause: TriggerCause,
        #[serde(default)]
        abilities_of: AbilitiesOf,
        #[serde(default = "yes")]
        as_long_as: bool,
    },
}

fn yes() -> bool {
    true
}

/// What must cause the triggering, for [`StaticEffect::AdditionalTrigger`]. Filters are
/// relative to the static ability's controller and source, and read the objects as they
/// last existed on the battlefield.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TriggerCause {
    /// Any trigger event ("If a triggered ability of ... triggers").
    #[default]
    Any,
    /// "A [filter] dying" (Drivnod: creatures; "a creature you control dying").
    Dying { filter: Filter },
    /// "A [filter] entering or leaving the battlefield" (Gandalf the White: `any_of`
    /// legendary permanents and artifacts). Only leaving occurs in this model.
    EnteringOrLeaving { filter: Filter },
    /// A cause that never occurs while state-based actions and triggers are settled
    /// (dealing damage, attacking, casting, drawing, gaining life, turning face up):
    /// representable, never applies. `event` names it.
    Inert { event: String },
}

/// Whose triggered abilities, for [`StaticEffect::AdditionalTrigger`].
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum AbilitiesOf {
    /// "A permanent you control" matching the filter (relative to the static ability's
    /// controller and source: "another Wizard" is `this: false`, "you control but don't own"
    /// is `owner: "not_you"`, "with power 2 or less" is `power`).
    Permanents { filter: Filter },
    /// "Equipped creature" / "enchanted creature": the permanent the source is attached to.
    Attached,
    /// "This creature or an emblem you own" (The Masamune's granted ability).
    ThisOrYourEmblems,
}

impl Default for AbilitiesOf {
    fn default() -> Self {
        AbilitiesOf::Permanents {
            filter: Filter::default(),
        }
    }
}

impl Default for StaticEffect {
    fn default() -> Self {
        StaticEffect::CantLose
    }
}

/// Conditions for static abilities, relative to the source's controller.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Condition {
    /// "As long as you control a [filter]".
    YouControl { filter: Filter },
    /// "If there are exactly N [filter] on the battlefield" (Brothers Yamazaki).
    ExactlyOnBattlefield { filter: Filter, count: u32 },
}

/// A triggered ability of an object, of the kinds the loop detects itself.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct TriggeredAbility {
    /// A name for the ability; with the source it identifies the ability (CR 603.8).
    pub label: String,
    pub event: TriggerEvent,
    /// The value of an intervening "if" clause at the time of the trigger event, supplied by
    /// the caller (CR 603.4). `false`: the ability doesn't trigger.
    pub intervening_if: bool,
    /// "This ability triggers only once each turn" (Xander's Wake, Vraan): it doesn't
    /// trigger while `triggered_this_turn`, triggers at most once per detection, and the
    /// loop sets `triggered_this_turn` when it triggers (reading 26).
    pub once_each_turn: bool,
    /// The caller's (and the loop's) record that the ability triggered this turn.
    pub triggered_this_turn: bool,
    /// "... during your turn" (Oni-Cult Anvil): triggers only while the source's controller
    /// is the active player.
    pub during_your_turn: bool,
    /// The zones the ability functions from (CR 113.6b, 113.6m). Empty: the battlefield (for
    /// emblems, schemes, planes and phenomena the command zone, 113.6p). `["graveyard"]`:
    /// Bridge from Below, Nether Traitor; `["battlefield", "graveyard"]`: Soul Shredder ("also
    /// triggers if Soul Shredder is in your graveyard"). Whether the source was there is read
    /// from the look-back state for abilities that look back (reading 28).
    pub zones: Vec<Zone>,
}

impl Default for TriggeredAbility {
    fn default() -> Self {
        TriggeredAbility {
            label: String::new(),
            event: TriggerEvent::LeavesBattlefield {
                filter: Filter::default(),
            },
            intervening_if: true,
            once_each_turn: false,
            triggered_this_turn: false,
            during_your_turn: false,
            zones: Vec::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TriggerEvent {
    /// "When/Whenever [filter] dies": put into a graveyard from the battlefield (CR 700.4;
    /// any permanent: a noncreature Rat dies for "whenever a Rat dies"). Looks back in time
    /// (CR 603.10a).
    Dies { filter: Filter },
    /// "When/Whenever [filter] is put into a graveyard from the battlefield" (603.10a).
    PutIntoGraveyardFromBattlefield { filter: Filter },
    /// "When/Whenever [filter] leaves the battlefield" (CR 603.6c, 603.10a), including a
    /// phased-in permanent leaving the game with its owner.
    LeavesBattlefield { filter: Filter },
    /// "Whenever [filter] leaves the battlefield without dying" (to any zone other than a
    /// graveyard, or out of the game with its owner; Taeko): looks back in time (603.10a).
    LeavesWithoutDying { filter: Filter },
    /// "Whenever one or more [filter] die / are put into a graveyard from the battlefield /
    /// leave the battlefield [without dying]": triggers once for each event in which at
    /// least one matching object did so, however many (CR 603.2c; reading 25). Looks back in
    /// time (603.10a).
    OneOrMore { what: LeaveKind, filter: Filter },
    /// "Whenever a player sacrifices [filter]" (CR 603.10a; 701.21).
    Sacrificed { filter: Filter },
    /// "Whenever [rel] player loses the game" (CR 603.10f).
    PlayerLosesGame { player: Rel },
    /// "Whenever this Equipment becomes unattached from a permanent" (CR 603.10c).
    BecomesUnattached,
    /// A chapter ability "{rN}" (CR 715.2b): lore counters were put on this Saga and the
    /// number went from below N to at least N.
    Chapter { chapter: u32 },
    /// "Whenever the final chapter ability of a Saga [rel controls] triggers" — a trigger
    /// condition that is another ability triggering (CR 603.3b, second part).
    FinalChapterTriggers { controller: Rel },
    /// A state trigger (CR 603.8).
    State { condition: StateCondition },
}

/// How a permanent left the battlefield, for [`TriggerEvent::OneOrMore`].
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LeaveKind {
    /// Put into a graveyard from the battlefield (CR 700.4).
    Dies,
    /// Same as `dies`, for "are put into a graveyard from the battlefield".
    PutIntoGraveyard,
    /// Any zone change from the battlefield, or leaving the game with its owner (603.6c).
    LeavesBattlefield,
    /// Leaving the battlefield other than to a graveyard.
    LeavesWithoutDying,
}

/// State-trigger conditions, relative to the ability's controller ("you"). A state trigger
/// triggers once when its condition becomes true, however many players or objects make it
/// true (CR 603.8; reading 22).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StateCondition {
    /// "When you control no [filter]" (Dandân). Same as `player` with `players: "you"` and
    /// `controls` at most 0.
    YouControlNo { filter: Filter },
    /// "Whenever you have no cards in hand" (CR 603.8 example).
    NoCardsInHand,
    /// "When you have N or less life".
    LifeAtMost { life: i64 },
    /// A player quantifier and a predicate: "when an opponent has 10 or less life" (`players:
    /// "opponent"`), "when a player has no cards in hand" (`"any"`), "when your opponents
    /// control no creatures" (`"opponent"`, `all: true`). Only players still in the game are
    /// counted; with `all`, no such player at all makes it true.
    Player {
        players: Rel,
        #[serde(default)]
        all: bool,
        predicate: PlayerPredicate,
    },
    /// "When there are no creatures on the battlefield" (Drop of Honey): the number of
    /// phased-in permanents matching the filter is in the range (neither bound: one or
    /// more).
    Battlefield {
        filter: Filter,
        #[serde(default)]
        at_least: Option<i64>,
        #[serde(default)]
        at_most: Option<i64>,
    },
    /// The ability's own source matches the filter: "when this creature's power is 7 or
    /// greater" (`power`), "when this enchantment has no +1/+1 counters on it"
    /// (`without_counter`), "when this creature has flying" (`keywords`), "when a player
    /// other than this creature's owner controls it" (`controlled_by_owner: false`).
    This { filter: Filter },
}

/// What a player has, for [`StateCondition::Player`]. Ranges are inclusive; life in
/// Two-Headed Giant is the team's (CR 810.9a).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlayerPredicate {
    /// "Has N or less life" (`at_most`), "has N or more life" (`at_least`).
    Life {
        #[serde(default)]
        at_least: Option<i64>,
        #[serde(default)]
        at_most: Option<i64>,
    },
    /// The number of cards in their hand ("has no cards in hand": `at_most: 0`).
    CardsInHand {
        #[serde(default)]
        at_least: Option<i64>,
        #[serde(default)]
        at_most: Option<i64>,
    },
    /// The number of permanents they control matching the filter (relative to the
    /// ability's controller, so "other" is "other than this"); neither bound: one or more
    /// ("controls a Dwarf"); "seven or more Thrulls": `at_least: 7`; "no other creatures":
    /// `at_most: 0`.
    Controls {
        filter: Filter,
        #[serde(default)]
        at_least: Option<i64>,
        #[serde(default)]
        at_most: Option<i64>,
    },
}

/// The kind of a triggered ability, as rules 704.5s, 704.5t, 704.6e and 603.3b read it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AbilityKind {
    #[default]
    Other,
    /// A Saga's chapter ability (CR 715.2); `final_chapter` if it is the final one (715.2e).
    Chapter { chapter: u32, final_chapter: bool },
    /// A dungeon's room ability (CR 309.4c).
    Room,
}

/// A triggered ability that has triggered and waits to be put on the stack.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct PendingTrigger {
    pub source: ObjId,
    pub controller: PlayerId,
    pub label: String,
    pub kind: AbilityKind,
    /// Its trigger condition is another ability triggering (CR 603.3b's second part).
    pub on_ability_triggering: bool,
    /// A state trigger (CR 603.8).
    pub state_trigger: bool,
    /// The source is a scheme (CR 704.6e).
    pub from_scheme: bool,
    /// What the trigger event was about, for the log.
    pub about_object: Option<ObjId>,
    pub about_player: Option<PlayerId>,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StackKind {
    /// A spell represented by a card.
    #[default]
    Spell,
    /// A copy of a spell (not represented by a card, CR 800.4a).
    SpellCopy,
    ActivatedAbility,
    TriggeredAbility,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct StackItem {
    pub kind: StackKind,
    pub source: ObjId,
    pub controller: PlayerId,
    pub label: String,
    pub ability_kind: AbilityKind,
    pub state_trigger: bool,
    pub from_scheme: bool,
}

/// Why a player loses the game.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum LossReason {
    /// CR 704.5a.
    ZeroLife,
    /// CR 704.5b.
    DrewFromEmptyLibrary,
    /// CR 704.5c.
    Poison,
    /// CR 704.6a.
    TeamZeroLife,
    /// CR 704.6b.
    TeamPoison,
    /// CR 704.6c.
    CommanderDamage,
    /// CR 810.8a: a teammate lost.
    Teammate,
    /// CR 809.5b: the team's emperor lost.
    Emperor,
}

/// Something that happened. The loop produces these (each tagged with the rule that did
/// it, see [`Performed`]) and also reads them as input (`State::events`) for trigger
/// detection.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    /// An object moved from one zone to another and became the new object `new_id`
    /// (CR 400.7). `lki` is the object as it last existed before the move.
    ZoneChange {
        object: ObjId,
        new_id: ObjId,
        from: Zone,
        to: Zone,
        sacrificed: bool,
        lki: Box<Object>,
    },
    /// A permanent was destroyed but regenerated instead: by a regeneration shield
    /// (CR 701.19a), or by the static ability of `by_static` (701.19b), which isn't used up.
    Regenerated {
        object: ObjId,
        #[serde(default)]
        by_static: Option<ObjId>,
    },
    /// A token or copy ceased to exist (CR 704.5d, 704.5e).
    CeasedToExist { object: ObjId },
    /// An object left the game with its owner (CR 800.4a). For a phased-in permanent this is
    /// a leaves-the-battlefield event (CR 603.6c).
    LeftGameWithOwner { object: ObjId, lki: Box<Object> },
    /// An object on the stack not represented by a card ceased to exist (CR 800.4a).
    StackObjectCeasedToExist { index: usize, item: StackItem },
    /// An object stopped being controlled by a player who left the game (CR 800.4a).
    ControlReverted {
        object: ObjId,
        from: PlayerId,
        to: PlayerId,
    },
    /// An object became unattached (CR 704.5n, 704.5p).
    Unattached {
        object: ObjId,
        from: Attachment,
        lki: Box<Object>,
    },
    CountersRemoved {
        object: ObjId,
        counter: String,
        amount: u32,
    },
    /// A player lost the game (CR 104.3).
    PlayerLost {
        player: PlayerId,
        reasons: Vec<LossReason>,
    },
    /// A game loss was replaced (CR 704.7; Lich's Mirror): by a static ability of `by`, or
    /// (`effect`, with `by` 0) by `player`'s one-shot effect at that index.
    LossReplaced {
        player: PlayerId,
        by: ObjId,
        #[serde(default)]
        effect: Option<usize>,
    },
    /// A bestowed Aura ceased to be bestowed (CR 702.103f) and is now an enchantment
    /// creature.
    CeasedToBeBestowed { object: ObjId },
    /// A player's poison counters were removed (a loss replacement).
    PoisonCountersLost { player: PlayerId },
    /// A loss replacement told a player to draw cards (not performed by the model).
    CardsDrawn { player: PlayerId, cards: u32 },
    /// A player left the game (CR 104.5, 800.4a).
    PlayerLeftGame { player: PlayerId },
    /// A player's life total became a value (as part of a replacement).
    LifeBecame { player: PlayerId, life: i64 },
    /// A battle's protector was chosen (CR 704.5x, 704.5y).
    ProtectorChosen { battle: ObjId, player: PlayerId },
    /// A sector designation was chosen (CR 704.5u).
    SectorChosen { object: ObjId, sector: Sector },
    /// A player's speed became 1 (CR 704.5aa).
    SpeedBecameOne { player: PlayerId },
    /// A dungeon was removed from the game (CR 704.5t).
    DungeonRemoved { object: ObjId },
    /// A scheme was turned face down and put on the bottom of its owner's scheme deck
    /// (CR 704.6e).
    SchemeSetAside { object: ObjId },
    /// The planar controller planeswalks (CR 704.6f); the phenomenon goes to the bottom of
    /// the planar deck.
    Planeswalked { player: PlayerId, phenomenon: ObjId },
    /// Input only: lore counters were put on a Saga (CR 715.2b).
    LoreCountersAdded {
        object: ObjId,
        before: u32,
        after: u32,
    },
    /// A triggered ability wasn't put on the stack because its controller left the game
    /// (CR 800.4d).
    TriggerNotPut { trigger: PendingTrigger },
}

/// An event performed by the loop, with the rule that performed it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Performed {
    pub rule: String,
    pub event: Event,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default)]
pub struct GameOutcome {
    pub winners: Vec<PlayerId>,
    pub draw: bool,
}
