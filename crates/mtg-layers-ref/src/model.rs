//! The input model: a game state reduced to what the layer system needs.
//!
//! Everything here is `serde` (de)serializable; the JSON format is documented with a complete
//! example in the crate README. Field names are `snake_case`; enums are externally tagged
//! (`{"set_pt": {...}}`) with unit variants written as plain strings (`"switch_pt"`).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// An object's identifier: any string, unique within a [`GameState`].
pub type ObjectId = String;
/// A player, numbered from 0. Player 0 is the active player for APNAP purposes.
pub type PlayerId = u32;

/// The five colors (CR 105.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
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

    /// The color word as printed in rules text ("white", ...).
    pub fn word(self) -> &'static str {
        match self {
            Color::White => "white",
            Color::Blue => "blue",
            Color::Black => "black",
            Color::Red => "red",
            Color::Green => "green",
        }
    }

    pub fn from_word(s: &str) -> Option<Color> {
        Color::ALL
            .into_iter()
            .find(|c| c.word().eq_ignore_ascii_case(s))
    }
}

/// Card types (CR 205.2a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardType {
    Artifact,
    Battle,
    Conspiracy,
    Creature,
    Dungeon,
    Enchantment,
    Instant,
    Kindred,
    Land,
    Phenomenon,
    Plane,
    Planeswalker,
    Scheme,
    Sorcery,
    Vanguard,
}

/// Supertypes (CR 205.4a).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Supertype {
    Basic,
    Legendary,
    Ongoing,
    Snow,
    World,
}

/// Zones (CR 400.1). Only the zone matters to the layer system (which effects function there,
/// which objects an effect's description covers), not the order within it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Zone {
    Battlefield,
    Stack,
    Graveyard,
    Hand,
    Library,
    Exile,
    Command,
}

impl Zone {
    pub const ALL: [Zone; 7] = [
        Zone::Battlefield,
        Zone::Stack,
        Zone::Graveyard,
        Zone::Hand,
        Zone::Library,
        Zone::Exile,
        Zone::Command,
    ];
}

fn default_zone() -> Zone {
    Zone::Battlefield
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// A set of characteristics: an object's printed (or token-defined) values, the values a copy
/// effect provides, or a face-down object's listed values. These are the copiable values'
/// shape (CR 707.2) plus the colors.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Characteristics {
    /// `None` means the object has no name (a face-down permanent, CR 708.2a).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Mana cost in `{2}{W}{W}` notation; `None` means no mana cost.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_cost: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color_indicator: Option<Vec<Color>>,
    /// The object's colors. When absent they are derived from the mana cost and the color
    /// indicator (CR 202.2, 204.2). Give them explicitly only for values that don't follow
    /// from those (for example a copy effect's result that kept the copy's own color).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<Color>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub card_types: Vec<CardType>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supertypes: Vec<Supertype>,
    /// The rules text, one entry per ability (CR 113.2c).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub abilities: Vec<Ability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loyalty: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub defense: Option<i64>,
    /// The alternative (upside-down) half of a flip card (CR 710.1b). Used instead of the
    /// normal name, text box, type line, power and toughness while the object is a flipped
    /// permanent; color and mana cost don't change (CR 710.1c).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flip: Option<Box<FlipHalf>>,
}

/// The alternative characteristics of a flip card (CR 710.1b).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FlipHalf {
    pub name: Option<String>,
    pub card_types: Vec<CardType>,
    pub subtypes: Vec<String>,
    pub supertypes: Vec<Supertype>,
    pub abilities: Vec<Ability>,
    pub power: Option<i64>,
    pub toughness: Option<i64>,
}

/// One ability of an object (CR 113). Keyword and other abilities that don't generate
/// continuous effects are opaque tokens identified by `name`; static abilities that do list
/// the effects they generate in `effects` (CR 604.2), so that copying the ability, changing
/// its text or removing it changes or stops those effects.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ability {
    /// The identity used by "loses [ability]" / "can't have [ability]" and by
    /// [`Filter::HasAbility`]: a keyword ("Flying"), a variant of one ("Hexproof from black",
    /// "Trample over planeswalkers": effects naming the keyword mean it too, CR 702.11e and
    /// reading 30 of the README) or a short label. Compared ignoring case.
    pub name: String,
    /// The ability's text, informational except that text-changing effects rewrite it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The continuous effects this (static) ability generates.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<EffectSpec>,
    /// What kind of ability it is, for "has all activated abilities of [objects]"
    /// ([`Modification::AddAbilitiesOf`], CR 113.3b–c, 605.1a): `"activated"`, `"mana"` (an
    /// activated mana ability, which is also `"activated"`), `"triggered"`. A keyword
    /// ability that stands for abilities of those kinds lists them (CR 702.1: "Some keywords
    /// are activated abilities"). Empty for static and spell abilities.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<String>,
    /// The keyword this ability is an instance of (CR 702), for "has [keyword] as long as
    /// [object] has it" ([`Modification::AddKeywordsOf`]): `"Flying"`, `"Landwalk"`, ...
    /// Compared ignoring case. A variant is an instance of its keyword (`"Hexproof"` for
    /// "Hexproof from black"). Keyword counters (CR 122.1b) give instances of their keyword.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    /// The number of a keyword with a number ("Bushido 2": 2), for
    /// [`Value::KeywordAmount`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount: Option<i64>,
}

/// A continuous effect generated by a static ability (CR 604.2, 611.3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectSpec {
    /// Whether the ability is a characteristic-defining ability (CR 604.3). Ignored unless
    /// the ability meets 604.3a's criteria the model can see: it affects only its source
    /// (`affects: "source"`, 604.3a(3)), has no `condition` (604.3a(5)), and wasn't granted
    /// by an effect (604.3a(2), (4)).
    #[serde(default, skip_serializing_if = "is_false")]
    pub cda: bool,
    /// What the effect applies to.
    pub affects: Affects,
    /// "As long as ..." conditions: the effect exists only while this holds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<Condition>,
    /// Zones the source must be in for the ability to function (CR 113.6). Default: the
    /// battlefield, or every zone for a characteristic-defining ability (CR 604.3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub functions_in: Option<Vec<Zone>>,
    /// What the effect does; each modification applies in its own layer (CR 613.6).
    pub mods: Vec<Modification>,
}

/// What a continuous effect applies to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Affects {
    /// The source of the effect itself ("this creature").
    Source,
    /// The object the source is attached to ("enchanted creature", "equipped creature").
    Attached,
    /// A fixed set of objects (CR 611.2c: the set affected by an effect from a resolved spell
    /// or ability is locked in when the effect begins).
    Objects(Vec<ObjectId>),
    /// Every object in `zones` matching `filter` (default zones: the battlefield). For a
    /// static ability this is evaluated against current characteristics whenever the effect
    /// applies (CR 611.3a); for an effect from a resolved spell or ability it is evaluated
    /// once, against the game as it stood when the effect began (CR 611.2c; see the README).
    Matching {
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    /// Players rather than objects (CR 613.10).
    Players(PlayerSet),
}

/// A subtype written in an effect: either a literal word (which text-changing effects can
/// change) or a value chosen as the source entered (looked up in the source's `choices`;
/// text-changing effects can't change it and copy effects don't copy it, CR 707.6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SubtypeRef {
    Literal(String),
    Chosen { chosen: String },
}

/// A color written in an effect: a literal color word or a chosen color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ColorRef {
    Literal(Color),
    Chosen { chosen: String },
}

/// A player relative to an effect.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerRef {
    /// The effect's controller (for a static ability: its source's controller, or owner if
    /// the source has no controller).
    You,
    /// Any player other than "you".
    Opponent,
    Player(PlayerId),
}

/// A set of players for player-affecting effects (CR 613.10).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlayerSet {
    All,
    You,
    Opponents,
    Players(Vec<PlayerId>),
}

/// A description of objects, evaluated against their current characteristics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Filter {
    Any,
    /// The effect's source.
    Source,
    /// The object the effect's source is attached to.
    AttachedToSource,
    Token,
    Colorless,
    Multicolored,
    Id(ObjectId),
    Ids(Vec<ObjectId>),
    CardType(CardType),
    Subtype(SubtypeRef),
    Supertype(Supertype),
    Color(ColorRef),
    Controller(PlayerRef),
    Owner(PlayerRef),
    Zone(Vec<Zone>),
    HasAbility(String),
    And(Vec<Filter>),
    Or(Vec<Filter>),
    Not(Box<Filter>),
    /// The object `ObjRef` refers to ("it", "that creature").
    Is(ObjRef),
    /// Two numbers compared, each evaluated for the object tested ("creatures with power 2
    /// or less", "with toughness greater than its power", "with the greatest mana value
    /// among creatures").
    Compare {
        left: Box<Value>,
        cmp: Cmp,
        right: Box<Value>,
    },
    /// Shares a creature type with the object referred to: has at least one creature type
    /// the other has (CR 205.3m; an object that is every creature type, CR 702.73a, shares
    /// one with any object that has a creature type).
    SharesCreatureTypeWith(ObjRef),
    /// Shares a color with the object referred to (CR 105.2).
    SharesColorWith(ObjRef),
    /// Shares a card type with the object referred to.
    SharesCardTypeWith(ObjRef),
    /// Has this name (CR 201.2).
    Named(String),
    /// Has the same name as the object referred to (CR 201.2a; nameless objects share no
    /// name).
    SameNameAs(ObjRef),
    /// Modified (CR 700.9): it has a counter, is equipped, or is enchanted by an Aura its
    /// controller controls.
    Modified,
    /// An object attached to it (CR 301.5, 303.4, 701.3) matches the filter.
    AttachedBy(Box<Filter>),
    /// It is attached to an object that matches the filter.
    AttachedTo(Box<Filter>),
    /// It has at least one ability (CR 113; "creatures with no abilities").
    HasAbilities,
}

/// An object an effect's description refers to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ObjRef {
    /// The effect's source.
    Source,
    /// The object the effect is being applied to (in a value or filter evaluated for it:
    /// "for each other creature that shares a creature type with it").
    Affected,
    /// The object the effect's source is attached to ("enchanted creature").
    Attached,
    Id(ObjectId),
    /// The last of the listed objects (in the order given) that matches the filter as
    /// layers stand ("the last creature card exiled with Duplicant").
    LastOf {
        ids: Vec<ObjectId>,
        filter: Box<Filter>,
    },
}

/// A comparison.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cmp {
    #[serde(rename = "<")]
    Lt,
    #[serde(rename = "<=")]
    Le,
    #[serde(rename = "==")]
    Eq,
    #[serde(rename = "!=")]
    Ne,
    #[serde(rename = ">=")]
    Ge,
    #[serde(rename = ">")]
    Gt,
}

impl Cmp {
    pub fn holds(self, a: i64, b: i64) -> bool {
        match self {
            Cmp::Lt => a < b,
            Cmp::Le => a <= b,
            Cmp::Eq => a == b,
            Cmp::Ne => a != b,
            Cmp::Ge => a >= b,
            Cmp::Gt => a > b,
        }
    }
}

/// How [`Value::Aggregate`] combines the objects' numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AggOp {
    /// "the greatest" (0 when nothing matches).
    Max,
    /// "the least" (0 when nothing matches).
    Min,
    /// "the total" (CR 607.3).
    Sum,
}

/// A number each object has, for [`Value::Aggregate`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stat {
    Power,
    Toughness,
    /// "power and/or toughness": the greater of the two.
    PowerOrToughness,
    ManaValue,
    /// Counters of a kind on it (all kinds when `None`).
    Counters(Option<String>),
    /// Mana symbols of a color in its mana cost ("for each white mana symbol in its mana
    /// cost", chroma; hybrid and Phyrexian symbols of the color count, CR 107.4e–f).
    ManaSymbols(Color),
}

/// What [`Value::Among`] counts the different values of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmongKind {
    /// Card types (CR 205.2a).
    CardTypes,
    /// Creature types (CR 205.3m); an object that is every creature type has them all.
    CreatureTypes,
    /// Basic land types (CR 205.3i), e.g. domain (CR 207.2c).
    BasicLandTypes,
    /// Colors (CR 105.2).
    Colors,
    /// Names (CR 201.2b: "differently named"; nameless objects don't count).
    Names,
    /// Mana values (CR 202.3).
    ManaValues,
}

/// A condition on a static ability ("as long as ...").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Condition {
    /// A condition the layer system doesn't evaluate (supplied by the caller).
    Const(bool),
    /// At least `n` objects in `zones` (default: the battlefield) match `filter`.
    CountAtLeast {
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
        n: i64,
    },
    /// A specific object currently matches `filter`.
    ObjectMatches {
        object: ObjectId,
        filter: Filter,
    },
    And(Vec<Condition>),
    Or(Vec<Condition>),
    Not(Box<Condition>),
}

/// A number, evaluated when the effect applies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Value {
    /// The mana value of the affected object (CR 202.3).
    ManaValue,
    /// How many objects in `zones` (default: the battlefield) match `filter`.
    Count {
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    /// How many card types appear among objects in `zones` matching `filter`.
    CardTypesAmong {
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    Sum(Vec<Value>),
    /// The power of the object the value is evaluated for (the affected object, or the
    /// object a [`Filter::Compare`] tests); 0 if it has none.
    Power,
    /// Its toughness; 0 if it has none.
    Toughness,
    /// Its base power (CR 208.4b): after layer 7b; while layers 7a and 7b are still being
    /// applied, its power as it stands. 0 if it has none.
    BasePower,
    /// Its base toughness (as [`Value::BasePower`]).
    BaseToughness,
    /// The total of the numbers of an object's instances of a keyword ("for each point of
    /// bushido it has": [`Ability::amount`], negative ones counting as 0).
    KeywordAmount {
        keyword: String,
        object: ObjRef,
    },
    /// The number of creatures in a party (CR 700.8): the most of Cleric, Rogue, Warrior
    /// and Wizard that the matching objects can fill, one object each (700.8a–b).
    PartySize {
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    PowerOf(ObjRef),
    ToughnessOf(ObjRef),
    ManaValueOf(ObjRef),
    /// Counters of a kind (all kinds when `kind` is absent) on the object referred to.
    CountersOn {
        object: ObjRef,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        kind: Option<String>,
    },
    /// "the greatest power among creatures you control", "the total mana value of ...".
    Aggregate {
        op: AggOp,
        stat: Stat,
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    /// How many different values of something the matching objects have between them.
    Among {
        what: AmongKind,
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    /// The greatest of the values.
    Max(Vec<Value>),
    /// The least of the values.
    Min(Vec<Value>),
    /// The first value minus the second.
    Difference(Box<Value>, Box<Value>),
    /// The product of the values.
    Product(Vec<Value>),
    /// Integer division, rounded down or up.
    Divide {
        value: Box<Value>,
        by: i64,
        #[serde(default, skip_serializing_if = "is_false")]
        round_up: bool,
    },
    /// A number the caller gives for each object the value may be evaluated for (one that
    /// doesn't depend on characteristics, such as how many times it attacked this turn);
    /// 0 for an object not listed.
    ByObject(BTreeMap<ObjectId, i64>),
    #[serde(untagged)]
    Fixed(i64),
}

/// A word a text-changing effect replaces (CR 612.2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Word {
    Color(Color),
    Subtype(String),
}

/// A characteristic, for copy-effect exceptions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CharKind {
    Name,
    ManaCost,
    Colors,
    CardTypes,
    Subtypes,
    Supertypes,
    Abilities,
    Power,
    Toughness,
    Loyalty,
}

/// Types added "in addition to its other types".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TypeAdd {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub card_types: Vec<CardType>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub subtypes: Vec<SubtypeRef>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub supertypes: Vec<Supertype>,
}

/// Specific values a copy effect provides ("except it's 7/7", CR 707.9b).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CharOverride {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mana_cost: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Vec<Color>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_types: Option<Vec<CardType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtypes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supertypes: Option<Vec<Supertype>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub toughness: Option<i64>,
}

/// Exceptions to a copy effect (CR 707.9).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CopyExceptions {
    /// Characteristics given specific values (CR 707.9b).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub set: Option<CharOverride>,
    /// "... in addition to its other types" (CR 707.9b, 707.9d last sentence).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub add_types: Option<TypeAdd>,
    /// Abilities the copy gains as part of the copying process (CR 707.9a).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub add_abilities: Vec<Ability>,
    /// Characteristics not copied: the object keeps its own values (CR 707.9c).
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub retain: Vec<CharKind>,
    /// Exceptions that apply only if the copy has a card type (CR 707.9f).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub if_card_type: Option<Box<ConditionalExceptions>>,
}

/// Exceptions that apply only if the resulting permanent would have `card_type` were the copy
/// effect applied without them (CR 707.9f).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConditionalExceptions {
    pub card_type: CardType,
    pub then: CopyExceptions,
    /// Whether the condition holds, when already decided. The decision is made when the copy
    /// effect begins: for a `resolved` effect left undecided, the reference decides it from
    /// the game computed with the effects that began earlier plus this copy effect without
    /// these exceptions, looking at the affected object's resulting card types (other effects
    /// and its own copied static abilities included). Otherwise (a static ability's copy
    /// effect, or a resolved one whose objects disagree) the copy effect's own values decide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub decided: Option<bool>,
}

/// A copy effect (CR 707).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CopySpec {
    /// The object copied (its copiable values: copy effects and face-down status included,
    /// CR 707.2, 707.3). For an effect listed in [`GameState::effects`] as `resolved`, the
    /// values are those the object had when the effect began, computed from the effects with
    /// earlier timestamps (CR 707.2b); for a static ability, its current values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<ObjectId>,
    /// The copiable values as they were when the copy effect began (CR 707.2b, 707.2c).
    /// When given, these are used instead of `source`'s current values.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub values: Option<Characteristics>,
    #[serde(skip_serializing_if = "is_default_exceptions")]
    pub except: CopyExceptions,
}

fn is_default_exceptions(e: &CopyExceptions) -> bool {
    *e == CopyExceptions::default()
}

/// One modification a continuous effect makes. Its layer follows from its kind (CR 613.1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modification {
    // Layer 1a
    Copy(CopySpec),
    // Layer 2
    Control(PlayerRef),
    // Layer 3
    TextSwap {
        from: Word,
        to: Word,
    },
    /// "Has the full text of" another object (CR 612.6): its name, mana cost, color
    /// indicator (and so its colors), type line, rules text, power and toughness, plus
    /// `plus_abilities`.
    FullText {
        of: ObjectId,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        plus_abilities: Vec<Ability>,
    },
    /// Sets the name (CR 612.8).
    SetName(String),
    /// "Has all names of nonlegendary creature cards" (CR 612.7, Spy Kit): reported as
    /// [`crate::ComputedObject::all_creature_names`]. The reference doesn't know the card
    /// names, so a state comparing names with such an object isn't meaningful.
    AllCreatureNames,
    // Layer 4
    AddTypes(TypeAdd),
    /// Sets the card types (CR 205.1a; instant and sorcery are retained).
    SetCardTypes(Vec<CardType>),
    /// Sets subtypes: each listed subtype replaces the existing subtypes of its kind
    /// (creature types, land types, ...), CR 205.1a; CR 305.7 for basic land types.
    SetSubtypes(Vec<SubtypeRef>),
    RemoveCardTypes(Vec<CardType>),
    RemoveSubtypes(Vec<SubtypeRef>),
    RemoveSupertypes(Vec<Supertype>),
    AddSupertypes(Vec<Supertype>),
    LoseAllCreatureTypes,
    /// "Is every creature type" (changeling, CR 702.73a).
    AllCreatureTypes,
    /// "Has the creature types of [object]": its creature types are replaced by those the
    /// object has as the effect applies (every creature type included).
    CreatureTypesOf(ObjRef),
    // Layer 5
    SetColors(Vec<ColorRef>),
    AddColors(Vec<ColorRef>),
    // Layer 6
    AddAbilities(Vec<Ability>),
    RemoveAbilities(Vec<String>),
    RemoveAllAbilities,
    /// "Can't have [ability]" (CR 113.11).
    CantHave(Vec<String>),
    /// "Has all activated abilities of [objects]" (CR 113.10, 613.1f): the abilities whose
    /// `kinds` meet `kinds` ([`Ability::kinds`]) that the objects in `zones` matching
    /// `filter` have as the effect applies (abilities other layer-6 effects gave them
    /// included, CR 613.8), other than the affected object itself.
    AddAbilitiesOf {
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
        kinds: Vec<String>,
        /// Only abilities with this kind ("mana": "all activated mana abilities of").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        only: Option<String>,
        /// Not abilities with this kind ("except mana abilities").
        #[serde(default, skip_serializing_if = "Option::is_none")]
        except: Option<String>,
    },
    /// "Has [keyword] as long as [objects] have it" (CR 702.1c): the keyword abilities whose
    /// `keyword` is one of `keywords` that the objects in `zones` matching `filter` have as
    /// the effect applies, each distinct ability once.
    AddKeywordsOf {
        keywords: Vec<String>,
        filter: Filter,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        zones: Option<Vec<Zone>>,
    },
    /// Loses all abilities except those whose `kinds` include one of these ("loses all
    /// abilities except mana abilities").
    RemoveAllAbilitiesExcept(Vec<String>),
    /// Loses all land types (CR 205.3i).
    LoseAllLandTypes,
    // Layer 7a (characteristic-defining) / 7b
    SetPt {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        power: Option<Value>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        toughness: Option<Value>,
    },
    // Layer 7c
    ModifyPt {
        power: Value,
        toughness: Value,
    },
    // Layer 7d
    SwitchPt,
    // Player-affecting effects (CR 613.10), applied after all object layers.
    PlayerAddAbilities(Vec<String>),
    PlayerRemoveAbilities(Vec<String>),
}

/// A counter kind on an object, with the timestamp all counters of that kind share
/// (CR 613.7c). `+X/+Y` / `-X/-Y` kinds modify power and toughness in layer 7c (CR 122.1a);
/// keyword counters grant their keyword, or the variant of one that they name ("hexproof from
/// black", "trample over planeswalkers"), in layer 6 (CR 122.1b); `loyalty`/`defense` counters
/// are a planeswalker's loyalty / battle's defense (CR 306.5c, 310.4c); `hone` counters on an
/// Equipment give +1/+0 to the equipped creature (CR 122.1j). Kinds are compared ignoring case.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Counter {
    pub kind: String,
    pub count: i64,
    /// Default: the object's timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timestamp: Option<u64>,
}

/// An object: a card, token, or copy of a card or spell, in some zone.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Object {
    pub id: ObjectId,
    pub owner: PlayerId,
    /// The controller before control-changing effects (CR 110.2). Default: the owner.
    /// Ignored outside the battlefield and the stack (cards elsewhere have no controller).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<PlayerId>,
    #[serde(default = "default_zone")]
    pub zone: Zone,
    /// The object's timestamp (CR 613.7d–g): when it entered its zone, or the latest of
    /// becoming attached / turning face up or down / transforming. Becoming a copy or
    /// gaining an ability gives the object no new timestamp: the effect that did it has its
    /// own (CR 613.7a).
    #[serde(default)]
    pub timestamp: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub token: bool,
    /// The printed values (for a card) or the values defined by the effect that created it
    /// (for a token or a copy of a card), CR 613.1.
    pub printed: Characteristics,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<Counter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attached_to: Option<ObjectId>,
    /// Face-down status (CR 708). Only meaningful for permanents and spells.
    #[serde(default, skip_serializing_if = "is_false")]
    pub face_down: bool,
    /// The characteristics listed by the ability or rules that made it face down (CR 708.2).
    /// Default: a 2/2 creature with no text, no name, no subtypes and no mana cost (708.2a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down_characteristics: Option<Characteristics>,
    /// Flipped status of a flip card permanent (CR 710).
    #[serde(default, skip_serializing_if = "is_false")]
    pub flipped: bool,
    /// Phased out (CR 702.26b): treated as though it doesn't exist.
    #[serde(default, skip_serializing_if = "is_false")]
    pub phased_out: bool,
    /// Choices made as the object entered ("choose a color"), referenced by
    /// [`SubtypeRef::Chosen`] / [`ColorRef::Chosen`]. Not copiable (CR 707.6).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub choices: BTreeMap<String, String>,
}

/// Where a continuous effect listed in [`GameState::effects`] comes from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EffectKind {
    /// Generated by the resolution of a spell or ability (CR 611.2): its affected set is
    /// locked in when it begins (CR 611.2c) and it lasts for its duration.
    #[default]
    Resolved,
    /// Generated by a static ability (CR 611.3) that the caller describes here rather than
    /// in the source's abilities. It exists while `source` is on the battlefield, phased in,
    /// and (if `source_ability` is set) has an ability with that name; its "you" is the
    /// source's current controller, not `controller`.
    Static,
}

/// A continuous effect not described by an ability of an object: typically one from a
/// resolved spell or ability.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ContinuousEffect {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    /// CR 613.7b: when the effect was created. For a `static` one, as CR 613.7a says: the
    /// source's timestamp, or that of the effect that created the ability if later.
    pub timestamp: u64,
    /// Informational ("until end of turn"); every listed effect is treated as active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    #[serde(default)]
    pub kind: EffectKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_ability: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub cda: bool,
    pub affects: Affects,
    pub mods: Vec<Modification>,
}

/// The whole input: objects and the continuous effects not carried by their abilities.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GameState {
    /// The players in turn order starting with the active player. Default: every player
    /// mentioned as an owner, controller or effect controller, in numeric order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub players: Vec<PlayerId>,
    pub objects: Vec<Object>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub effects: Vec<ContinuousEffect>,
}

// ---------------------------------------------------------------------------------------
// Convenience constructors (used by the tests; the JSON format doesn't need them).
// ---------------------------------------------------------------------------------------

impl Characteristics {
    /// A card with a name, mana cost and card types.
    pub fn card(name: &str, mana_cost: &str, card_types: &[CardType]) -> Self {
        Characteristics {
            name: Some(name.to_string()),
            mana_cost: if mana_cost.is_empty() {
                None
            } else {
                Some(mana_cost.to_string())
            },
            card_types: card_types.to_vec(),
            ..Default::default()
        }
    }

    /// A creature card.
    pub fn creature(
        name: &str,
        mana_cost: &str,
        subtypes: &[&str],
        power: i64,
        toughness: i64,
    ) -> Self {
        Characteristics {
            subtypes: subtypes.iter().map(|s| s.to_string()).collect(),
            power: Some(power),
            toughness: Some(toughness),
            ..Characteristics::card(name, mana_cost, &[CardType::Creature])
        }
    }

    pub fn with_types(mut self, card_types: &[CardType]) -> Self {
        self.card_types = card_types.to_vec();
        self
    }

    pub fn with_subtypes(mut self, subtypes: &[&str]) -> Self {
        self.subtypes = subtypes.iter().map(|s| s.to_string()).collect();
        self
    }

    pub fn with_supertypes(mut self, supertypes: &[Supertype]) -> Self {
        self.supertypes = supertypes.to_vec();
        self
    }

    pub fn with_ability(mut self, ability: Ability) -> Self {
        self.abilities.push(ability);
        self
    }

    pub fn with_pt(mut self, power: i64, toughness: i64) -> Self {
        self.power = Some(power);
        self.toughness = Some(toughness);
        self
    }

    pub fn with_color_indicator(mut self, colors: &[Color]) -> Self {
        self.color_indicator = Some(colors.to_vec());
        self
    }

    pub fn with_loyalty(mut self, loyalty: i64) -> Self {
        self.loyalty = Some(loyalty);
        self
    }
}

impl Ability {
    /// An ability with no continuous effects (a keyword, an activated or triggered ability).
    pub fn named(name: &str) -> Self {
        Ability {
            name: name.to_string(),
            ..Default::default()
        }
    }

    /// A static ability generating one continuous effect.
    pub fn static_(name: &str, spec: EffectSpec) -> Self {
        Ability {
            name: name.to_string(),
            effects: vec![spec],
            ..Default::default()
        }
    }

    /// The ability's kinds ([`Ability::kinds`]).
    pub fn of_kinds(mut self, kinds: &[&str]) -> Self {
        self.kinds = kinds.iter().map(|k| k.to_string()).collect();
        self
    }

    /// The number of a keyword with a number ([`Ability::amount`]).
    pub fn with_amount(mut self, n: i64) -> Self {
        self.amount = Some(n);
        self
    }

    /// The keyword this ability is an instance of ([`Ability::keyword`]).
    pub fn keyword(mut self, keyword: &str) -> Self {
        self.keyword = Some(keyword.to_string());
        self
    }

    pub fn with_text(mut self, text: &str) -> Self {
        self.text = text.to_string();
        self
    }

    pub fn with_effect(mut self, spec: EffectSpec) -> Self {
        self.effects.push(spec);
        self
    }
}

impl EffectSpec {
    pub fn new(affects: Affects, mods: Vec<Modification>) -> Self {
        EffectSpec {
            cda: false,
            affects,
            condition: None,
            functions_in: None,
            mods,
        }
    }

    /// A characteristic-defining ability (affects its source, functions everywhere).
    pub fn cda(mods: Vec<Modification>) -> Self {
        EffectSpec {
            cda: true,
            affects: Affects::Source,
            condition: None,
            functions_in: None,
            mods,
        }
    }

    pub fn when(mut self, condition: Condition) -> Self {
        self.condition = Some(condition);
        self
    }

    pub fn functions_in(mut self, zones: &[Zone]) -> Self {
        self.functions_in = Some(zones.to_vec());
        self
    }
}

impl Affects {
    /// Objects on the battlefield matching `filter`.
    pub fn matching(filter: Filter) -> Self {
        Affects::Matching {
            filter,
            zones: None,
        }
    }

    /// Objects in the given zones matching `filter`.
    pub fn matching_in(filter: Filter, zones: &[Zone]) -> Self {
        Affects::Matching {
            filter,
            zones: Some(zones.to_vec()),
        }
    }

    pub fn objects(ids: &[&str]) -> Self {
        Affects::Objects(ids.iter().map(|s| s.to_string()).collect())
    }
}

impl Filter {
    pub fn and(filters: Vec<Filter>) -> Self {
        Filter::And(filters)
    }

    pub fn or(filters: Vec<Filter>) -> Self {
        Filter::Or(filters)
    }

    #[allow(clippy::should_implement_trait)]
    pub fn not(filter: Filter) -> Self {
        Filter::Not(Box::new(filter))
    }

    pub fn subtype(s: &str) -> Self {
        Filter::Subtype(SubtypeRef::Literal(s.to_string()))
    }

    pub fn color(c: Color) -> Self {
        Filter::Color(ColorRef::Literal(c))
    }

    pub fn id(id: &str) -> Self {
        Filter::Id(id.to_string())
    }
}

impl SubtypeRef {
    pub fn lit(s: &str) -> Self {
        SubtypeRef::Literal(s.to_string())
    }

    pub fn chosen(key: &str) -> Self {
        SubtypeRef::Chosen {
            chosen: key.to_string(),
        }
    }
}

impl Modification {
    /// "Is a [subtypes]" — sets subtypes of the listed kinds.
    pub fn set_subtypes(subtypes: &[&str]) -> Self {
        Modification::SetSubtypes(subtypes.iter().map(|s| SubtypeRef::lit(s)).collect())
    }

    /// "Is a [card types and subtypes] in addition to its other types".
    pub fn add_types(card_types: &[CardType], subtypes: &[&str]) -> Self {
        Modification::AddTypes(TypeAdd {
            card_types: card_types.to_vec(),
            subtypes: subtypes.iter().map(|s| SubtypeRef::lit(s)).collect(),
            supertypes: Vec::new(),
        })
    }

    pub fn set_pt(power: i64, toughness: i64) -> Self {
        Modification::SetPt {
            power: Some(Value::Fixed(power)),
            toughness: Some(Value::Fixed(toughness)),
        }
    }

    pub fn set_pt_values(power: Value, toughness: Value) -> Self {
        Modification::SetPt {
            power: Some(power),
            toughness: Some(toughness),
        }
    }

    pub fn modify_pt(power: i64, toughness: i64) -> Self {
        Modification::ModifyPt {
            power: Value::Fixed(power),
            toughness: Value::Fixed(toughness),
        }
    }

    pub fn set_colors(colors: &[Color]) -> Self {
        Modification::SetColors(colors.iter().map(|c| ColorRef::Literal(*c)).collect())
    }

    pub fn add_colors(colors: &[Color]) -> Self {
        Modification::AddColors(colors.iter().map(|c| ColorRef::Literal(*c)).collect())
    }

    pub fn add_abilities(abilities: Vec<Ability>) -> Self {
        Modification::AddAbilities(abilities)
    }

    pub fn add_keywords(names: &[&str]) -> Self {
        Modification::AddAbilities(names.iter().map(|n| Ability::named(n)).collect())
    }

    pub fn remove_abilities(names: &[&str]) -> Self {
        Modification::RemoveAbilities(names.iter().map(|n| n.to_string()).collect())
    }

    pub fn copy_of(source: &str) -> Self {
        Modification::Copy(CopySpec {
            source: Some(source.to_string()),
            values: None,
            except: CopyExceptions::default(),
        })
    }

    pub fn copy_with(source: &str, except: CopyExceptions) -> Self {
        Modification::Copy(CopySpec {
            source: Some(source.to_string()),
            values: None,
            except,
        })
    }
}

impl Object {
    /// A permanent on the battlefield owned and controlled by `owner`.
    pub fn new(id: &str, owner: PlayerId, timestamp: u64, printed: Characteristics) -> Self {
        Object {
            id: id.to_string(),
            owner,
            controller: None,
            zone: Zone::Battlefield,
            timestamp,
            token: false,
            printed,
            counters: Vec::new(),
            attached_to: None,
            face_down: false,
            face_down_characteristics: None,
            flipped: false,
            phased_out: false,
            choices: BTreeMap::new(),
        }
    }

    pub fn in_zone(mut self, zone: Zone) -> Self {
        self.zone = zone;
        self
    }

    pub fn attached_to(mut self, id: &str) -> Self {
        self.attached_to = Some(id.to_string());
        self
    }

    pub fn with_counter(mut self, kind: &str, count: i64) -> Self {
        self.counters.push(Counter {
            kind: kind.to_string(),
            count,
            timestamp: None,
        });
        self
    }

    pub fn with_counter_at(mut self, kind: &str, count: i64, timestamp: u64) -> Self {
        self.counters.push(Counter {
            kind: kind.to_string(),
            count,
            timestamp: Some(timestamp),
        });
        self
    }

    pub fn with_choice(mut self, key: &str, value: &str) -> Self {
        self.choices.insert(key.to_string(), value.to_string());
        self
    }

    pub fn face_down(mut self) -> Self {
        self.face_down = true;
        self
    }

    pub fn controlled_by(mut self, player: PlayerId) -> Self {
        self.controller = Some(player);
        self
    }
}

impl ContinuousEffect {
    /// An effect from a resolved spell or ability.
    pub fn resolved(
        id: &str,
        controller: PlayerId,
        timestamp: u64,
        affects: Affects,
        mods: Vec<Modification>,
    ) -> Self {
        ContinuousEffect {
            id: id.to_string(),
            source: None,
            controller,
            timestamp,
            duration: None,
            kind: EffectKind::Resolved,
            source_ability: None,
            cda: false,
            affects,
            mods,
        }
    }

    pub fn from_source(mut self, source: &str) -> Self {
        self.source = Some(source.to_string());
        self
    }

    pub fn until_end_of_turn(mut self) -> Self {
        self.duration = Some("until end of turn".to_string());
        self
    }
}
