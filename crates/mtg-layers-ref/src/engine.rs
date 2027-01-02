//! The layer system (CR 613): computing every object's characteristics from its copiable
//! base values and the continuous effects that apply to it.
//!
//! Outline (each step cites the rule it implements):
//! - Every object starts from its printed / token-defined values (613.1).
//! - Layers 1a, 1b, 2, 3, 4, 5, 6, 7a, 7b, 7c, 7d are applied in order (613.1, 613.2, 613.4),
//!   to all objects at once, because a static ability's affected set and the existence of
//!   its effect are evaluated against the characteristics as they stand at that point.
//! - Within a layer: characteristic-defining abilities first (613.3), then timestamp order
//!   (613.7) as altered by dependencies (613.8). After each effect is applied the set of
//!   remaining effects and their dependencies are re-evaluated (613.8c), so an effect whose
//!   source lost the generating ability before the effect was applied disappears, and an
//!   effect from an ability granted in this layer appears.
//! - An effect that has started to apply keeps applying, to the same objects, in its later
//!   layers even if its ability is removed (613.6).
//! - Player-affecting effects come last (613.10).

use crate::mana;
use crate::model::*;
use crate::output::{ComputedObject, ComputedPlayer, ComputedState, TraceStep};
use crate::subtypes::{self, Kind};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// A layer or sublayer (CR 613.1–613.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Layer {
    L1a,
    L1b,
    L2,
    L3,
    L4,
    L5,
    L6,
    L7a,
    L7b,
    L7c,
    L7d,
}

impl Layer {
    pub const ORDER: [Layer; 11] = [
        Layer::L1a,
        Layer::L1b,
        Layer::L2,
        Layer::L3,
        Layer::L4,
        Layer::L5,
        Layer::L6,
        Layer::L7a,
        Layer::L7b,
        Layer::L7c,
        Layer::L7d,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Layer::L1a => "1a",
            Layer::L1b => "1b",
            Layer::L2 => "2",
            Layer::L3 => "3",
            Layer::L4 => "4",
            Layer::L5 => "5",
            Layer::L6 => "6",
            Layer::L7a => "7a",
            Layer::L7b => "7b",
            Layer::L7c => "7c",
            Layer::L7d => "7d",
        }
    }
}

/// The layer a modification applies in (CR 613.1, 613.2, 613.4). `None` for
/// player-affecting modifications (613.10).
pub fn mod_layer(m: &Modification, cda: bool) -> Option<Layer> {
    use Modification as M;
    Some(match m {
        M::Copy(_) => Layer::L1a,
        M::Control(_) => Layer::L2,
        M::TextSwap { .. } | M::FullText { .. } | M::SetName(_) | M::AllCreatureNames => Layer::L3,
        M::AddTypes(_)
        | M::SetCardTypes(_)
        | M::SetSubtypes(_)
        | M::RemoveCardTypes(_)
        | M::RemoveSubtypes(_)
        | M::RemoveSupertypes(_)
        | M::AddSupertypes(_)
        | M::LoseAllCreatureTypes
        | M::LoseAllLandTypes
        | M::CreatureTypesOf(_)
        | M::AllCreatureTypes => Layer::L4,
        M::SetColors(_) | M::AddColors(_) => Layer::L5,
        M::AddAbilities(_)
        | M::AddAbilitiesOf { .. }
        | M::AddKeywordsOf { .. }
        | M::RemoveAbilities(_)
        | M::RemoveAllAbilities
        | M::RemoveAllAbilitiesExcept(_)
        | M::CantHave(_) => Layer::L6,
        M::SetPt { .. } => {
            if cda {
                Layer::L7a
            } else {
                Layer::L7b
            }
        }
        M::ModifyPt { .. } => Layer::L7c,
        M::SwitchPt => Layer::L7d,
        M::PlayerAddAbilities(_) | M::PlayerRemoveAbilities(_) => return None,
    })
}

fn has_layer(mods: &[Modification], cda: bool, layer: Layer) -> bool {
    mods.iter().any(|m| mod_layer(m, cda) == Some(layer))
}

fn has_player_part(mods: &[Modification]) -> bool {
    mods.iter().any(|m| {
        matches!(
            m,
            Modification::PlayerAddAbilities(_) | Modification::PlayerRemoveAbilities(_)
        )
    })
}

/// A timestamp sort key (CR 613.7), compared field by field. `primary` is the timestamp
/// proper; `rank` puts a static ability's effect before a simultaneous resolved effect
/// (613.7n); `secondary` keeps the relative order of the effects of an object's abilities, by
/// when each ability was created, once the object's own timestamp is the later one (613.7a);
/// `order` makes ties deterministic (input order).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct Ts {
    primary: u64,
    rank: u8,
    secondary: u64,
    order: u64,
}

#[derive(Debug, Clone, PartialEq)]
enum Origin {
    /// From the object's rules text. `created` is `None` for an ability printed on the
    /// object, defined with a token or listed for a face-down permanent; for one the object
    /// has because of a copy effect (copied, or added by it: CR 707.2a, 707.9a) or a "full
    /// text" effect (612.6), it's that effect's timestamp (613.7a).
    Text { created: Option<Ts> },
    /// An intrinsic mana ability of a basic land type (CR 305.6).
    Intrinsic,
    /// Granted by an effect (CR 113.10), with that effect's timestamp (613.7a).
    Granted { ts: Ts },
}

#[derive(Debug, Clone, PartialEq)]
struct AbInst {
    key: String,
    ability: Ability,
    origin: Origin,
}

/// Working characteristics of an object during the computation.
#[derive(Debug, Clone, PartialEq)]
struct Chars {
    name: Option<String>,
    mana_cost: Option<String>,
    color_indicator: Option<Vec<Color>>,
    colors: BTreeSet<Color>,
    card_types: BTreeSet<CardType>,
    subtypes: Vec<String>,
    all_creature_types: bool,
    /// CR 612.7.
    all_creature_names: bool,
    supertypes: BTreeSet<Supertype>,
    abilities: Vec<AbInst>,
    power: Option<i64>,
    toughness: Option<i64>,
    loyalty: Option<i64>,
    defense: Option<i64>,
    flip: Option<Box<FlipHalf>>,
    /// The timestamp of the copy or "full text" effect these values are from, if any: the
    /// abilities of `flip` are created by it too.
    created: Option<Ts>,
}

/// The colors of a set of values: explicit, or from mana cost and color indicator.
fn model_colors(c: &Characteristics) -> BTreeSet<Color> {
    match &c.colors {
        Some(cs) => cs.iter().copied().collect(),
        None => {
            let mut out: BTreeSet<Color> = c
                .mana_cost
                .as_deref()
                .map(mana::colors)
                .unwrap_or_default()
                .into_iter()
                .collect();
            if let Some(ci) = &c.color_indicator {
                out.extend(ci.iter().copied());
            }
            out
        }
    }
}

fn text_abilities(abilities: &[Ability], prefix: &str, created: Option<Ts>) -> Vec<AbInst> {
    abilities
        .iter()
        .enumerate()
        .map(|(i, a)| AbInst {
            key: format!("{prefix}#{i}"),
            ability: a.clone(),
            origin: Origin::Text { created },
        })
        .collect()
}

fn same_word(a: &str, b: &str) -> bool {
    a.replace('\u{2019}', "'")
        .eq_ignore_ascii_case(&b.replace('\u{2019}', "'"))
}

impl Chars {
    fn from_model(c: &Characteristics, prefix: &str, created: Option<Ts>) -> Chars {
        let mut ch = Chars {
            name: c.name.clone(),
            mana_cost: c.mana_cost.clone(),
            color_indicator: c.color_indicator.clone(),
            colors: model_colors(c),
            card_types: c.card_types.iter().copied().collect(),
            subtypes: Vec::new(),
            all_creature_types: false,
            all_creature_names: false,
            supertypes: c.supertypes.iter().copied().collect(),
            abilities: text_abilities(&c.abilities, prefix, created),
            power: c.power,
            toughness: c.toughness,
            loyalty: c.loyalty,
            defense: c.defense,
            flip: c.flip.clone(),
            created,
        };
        for s in &c.subtypes {
            if !ch.subtypes.iter().any(|x| same_word(x, s)) {
                ch.subtypes.push(s.clone());
            }
        }
        ch
    }

    /// These values as a [`Characteristics`] (with explicit colors), as a copy effect or
    /// a "full text" effect reads them.
    fn to_model(&self) -> Characteristics {
        Characteristics {
            name: self.name.clone(),
            mana_cost: self.mana_cost.clone(),
            color_indicator: self.color_indicator.clone(),
            colors: Some(self.colors.iter().copied().collect()),
            card_types: self.card_types.iter().copied().collect(),
            subtypes: self.subtypes.clone(),
            supertypes: self.supertypes.iter().copied().collect(),
            abilities: self.abilities.iter().map(|a| a.ability.clone()).collect(),
            power: self.power,
            toughness: self.toughness,
            loyalty: self.loyalty,
            defense: self.defense,
            flip: self.flip.clone(),
        }
    }

    fn types_vec(&self) -> Vec<CardType> {
        self.card_types.iter().copied().collect()
    }

    fn has_subtype(&self, s: &str) -> bool {
        self.subtypes.iter().any(|x| same_word(x, s))
            || (self.all_creature_types && subtypes::kind(s) == Kind::Creature)
    }

    /// Drops subtypes that don't correspond to a card type the object has (CR 205.1a,
    /// 205.3d).
    fn normalize_subtypes(&mut self) {
        let types = self.types_vec();
        self.subtypes
            .retain(|s| subtypes::correlated(subtypes::kind(s), &types));
        if !subtypes::correlated(Kind::Creature, &types) {
            self.all_creature_types = false;
        }
    }

    fn add_subtype(&mut self, s: &str) {
        if !self.subtypes.iter().any(|x| same_word(x, s)) {
            self.subtypes.push(s.to_string());
        }
    }
}

/// Working state of one object.
#[derive(Debug, Clone)]
struct ObjW {
    id: String,
    owner: PlayerId,
    controller: Option<PlayerId>,
    zone: Zone,
    ts: u64,
    token: bool,
    face_down: bool,
    fd_chars: Option<Characteristics>,
    flipped: bool,
    phased_out: bool,
    attached_to: Option<usize>,
    choices: BTreeMap<String, String>,
    counters: Vec<Counter>,
    ch: Chars,
    cant_have: BTreeSet<String>,
    base_pt: (Option<i64>, Option<i64>),
    copiable: Option<Characteristics>,
    /// What a copy effect copying this object reads, as of the end of layer 1a.
    copy_read: Option<Characteristics>,
}

impl ObjW {
    fn controller_or_owner(&self) -> PlayerId {
        self.controller.unwrap_or(self.owner)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Work {
    objs: Vec<ObjW>,
    index: HashMap<String, usize>,
    players: Vec<PlayerId>,
    /// Whether layer 7b is done, so `ObjW::base_pt` holds the base power and toughness
    /// (CR 208.4b).
    base_known: bool,
}

impl Work {
    fn idx(&self, id: &str) -> Option<usize> {
        self.index.get(id).copied()
    }
}

/// Where an effect comes from.
#[derive(Debug, Clone, PartialEq)]
enum EffOrigin {
    /// A static ability of an object (by the ability instance's key and the index of the
    /// effect within the ability).
    Ability {
        obj: usize,
        ab_key: String,
        spec: usize,
    },
    /// An effect listed in the input.
    Listed(usize),
    /// Counters of one kind on an object (CR 613.4c / 613.1f with 122.1).
    Counter,
    /// Hone counters on an Equipment (CR 122.1j).
    Hone,
}

/// A continuous effect as the engine handles it.
#[derive(Debug, Clone)]
struct Eff {
    key: String,
    name: String,
    ts: Ts,
    cda: bool,
    source: Option<usize>,
    fixed_controller: Option<PlayerId>,
    origin: EffOrigin,
    affects: Affects,
    mods: Vec<Modification>,
}

/// An effect that has started to apply: it keeps applying to `locked` in its later layers
/// (CR 613.6), with the modifications it had (if its ability has since gone).
#[derive(Debug, Clone)]
struct Started {
    eff: Eff,
    locked: Vec<usize>,
}

/// Evaluation context: the effect's source and controller, and the object the effect is
/// being applied to (for values and filters that refer to it).
#[derive(Debug, Clone, Copy)]
struct Ctx {
    source: Option<usize>,
    you: Option<PlayerId>,
    affected: Option<usize>,
}

/// A modification with its values resolved for one affected object: what the effect "does"
/// to that object, compared for dependencies (CR 613.8a).
#[derive(Debug, Clone, PartialEq)]
enum RMod {
    Noop,
    Copy {
        vals: Characteristics,
        retain: Vec<CharKind>,
    },
    Control(PlayerId),
    TextSwap(Word, Word),
    /// The full text of object `of` (its copiable values, CR 612.6).
    FullText {
        of: String,
        vals: Characteristics,
    },
    SetName(String),
    AllCreatureNames,
    AddTypes {
        card_types: Vec<CardType>,
        subtypes: Vec<String>,
        supertypes: Vec<Supertype>,
    },
    SetCardTypes(Vec<CardType>),
    SetSubtypes(Vec<String>),
    RemoveCardTypes(Vec<CardType>),
    RemoveSubtypes(Vec<String>),
    RemoveSupertypes(Vec<Supertype>),
    AddSupertypes(Vec<Supertype>),
    LoseAllCreatureTypes,
    LoseAllLandTypes,
    AllCreatureTypes,
    /// The creature types of another object (every creature type?, the listed ones).
    CreatureTypes(bool, Vec<String>),
    SetColors(BTreeSet<Color>),
    AddColors(BTreeSet<Color>),
    AddAbilities(Vec<Ability>),
    RemoveAbilities(Vec<String>),
    RemoveAll,
    RemoveAllExcept(Vec<String>),
    CantHave(Vec<String>),
    SetPt(Option<i64>, Option<i64>),
    ModifyPt(i64, i64),
    Switch,
}

/// What dependency checks compare (CR 613.8a(b)): the effect's existence, its text, what it
/// applies to, and what it does to each of those things.
#[derive(Debug, PartialEq)]
struct Sig {
    exists: bool,
    text: String,
    affected: Vec<usize>,
    ops: Vec<(usize, Vec<RMod>)>,
}

/// Parses a `+X/+Y` counter kind (CR 122.1a).
fn pt_counter(kind: &str) -> Option<(i64, i64)> {
    let (p, t) = kind.split_once('/')?;
    let parse = |s: &str| -> Option<i64> {
        let s = s.trim();
        if !(s.starts_with('+') || s.starts_with('-')) {
            return None;
        }
        s.parse::<i64>().ok()
    };
    Some((parse(p)?, parse(t)?))
}

/// The keywords a keyword counter can be, besides their variants (CR 122.1b; checked by
/// `tests/cr_lists.rs`).
pub const KEYWORD_COUNTERS: [&str; 15] = [
    "flying",
    "first strike",
    "double strike",
    "deathtouch",
    "decayed",
    "exalted",
    "haste",
    "hexproof",
    "indestructible",
    "lifelink",
    "menace",
    "reach",
    "shadow",
    "trample",
    "vigilance",
];

/// The variants of those keywords, each with its keyword: the only ones the CR's sections on
/// the fifteen keywords define (702.11d, 702.19c; checked by `tests/cr_lists.rs`).
/// `[quality]` stands for any words.
pub const KEYWORD_COUNTER_VARIANTS: [(&str, &str); 2] = [
    ("hexproof from [quality]", "hexproof"),
    ("trample over planeswalkers", "trample"),
];

/// The keyword that `name` is a variant of ([`KEYWORD_COUNTER_VARIANTS`]), if it is one.
fn variant_of(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    KEYWORD_COUNTER_VARIANTS
        .iter()
        .find(|(form, _)| match form.strip_suffix("[quality]") {
            Some(start) => name
                .strip_prefix(start)
                .is_some_and(|quality| !quality.trim().is_empty()),
            None => name == *form,
        })
        .map(|(_, keyword)| *keyword)
}

/// The ability a keyword counter of this kind gives (CR 122.1b): the keyword, or the variant
/// of one, that the kind names. A variant is named as a printed one is ("Hexproof from
/// black", the quality as the kind spells it) and is an instance of its keyword ("Hexproof").
fn keyword_counter(kind: &str) -> Option<Ability> {
    let capitalized = |s: &str| s[..1].to_ascii_uppercase() + &s[1..];
    let kind = kind.trim();
    let lower = kind.to_ascii_lowercase();
    let (name, keyword) = if KEYWORD_COUNTERS.contains(&lower.as_str()) {
        (capitalized(&lower), capitalized(&lower))
    } else {
        let keyword = variant_of(kind)?;
        let name = match lower.strip_prefix("hexproof from ") {
            Some(quality) => {
                let quality = &kind[kind.len() - quality.len()..];
                format!("Hexproof from {}", quality.trim_start())
            }
            None => capitalized(&lower),
        };
        (name, capitalized(keyword))
    };
    Some(Ability {
        keyword: Some(keyword),
        ..Ability::named(&name)
    })
}

/// Whether an ability is one that an effect naming `named` means ("loses [named]", "can't
/// have [named]", "with [named]"): that ability, or a variant of that keyword. CR 702.11e
/// says so for hexproof; for trample over planeswalkers it is reading 30 of the README. An
/// effect naming a variant means only that variant.
fn ability_name_matches(ability: &str, named: &str) -> bool {
    ability.eq_ignore_ascii_case(named)
        || variant_of(ability).is_some_and(|keyword| keyword.eq_ignore_ascii_case(named))
}

/// The creature types of a set of characteristics: (every creature type?, the listed ones).
fn creature_types(c: &Chars) -> (bool, Vec<&String>) {
    (
        c.all_creature_types,
        c.subtypes
            .iter()
            .filter(|s| subtypes::kind(s) == Kind::Creature)
            .collect(),
    )
}

/// Whether two objects have a creature type in common (an object that is every creature
/// type has each of them, CR 702.73a).
fn shares_creature_type(a: &Chars, b: &Chars) -> bool {
    let (a_all, a_ts) = creature_types(a);
    let (b_all, b_ts) = creature_types(b);
    match (a_all, b_all) {
        (true, true) => true,
        (true, false) => !b_ts.is_empty(),
        (false, true) => !a_ts.is_empty(),
        (false, false) => a_ts.iter().any(|x| b_ts.iter().any(|y| same_word(x, y))),
    }
}

/// The creature types a party is made of (CR 700.8; checked by `tests/cr_lists.rs`).
pub const PARTY: [&str; 4] = ["Cleric", "Rogue", "Warrior", "Wizard"];

/// The most roles of [`PARTY`] that objects with these role masks can fill, one object per
/// role (CR 700.8a–b): the largest set of roles reachable by giving each object at most one
/// of its roles.
fn party(masks: &[u8]) -> i64 {
    let mut reachable: BTreeSet<u8> = BTreeSet::from([0]);
    for m in masks {
        let mut next = reachable.clone();
        for r in &reachable {
            for b in 0..4 {
                if m & (1 << b) != 0 && r & (1 << b) == 0 {
                    next.insert(r | (1 << b));
                }
            }
        }
        reachable = next;
    }
    reachable
        .iter()
        .map(|r| r.count_ones() as i64)
        .max()
        .unwrap_or(0)
}

/// The number an object has for [`Value::Aggregate`] (0 for a characteristic it lacks).
fn stat_of(o: &ObjW, stat: &Stat) -> i64 {
    match stat {
        Stat::Power => o.ch.power.unwrap_or(0),
        Stat::Toughness => o.ch.toughness.unwrap_or(0),
        Stat::PowerOrToughness => o.ch.power.unwrap_or(0).max(o.ch.toughness.unwrap_or(0)),
        // CR 202.3: from the mana cost (none: 0).
        Stat::ManaValue => o.ch.mana_cost.as_deref().map(mana::mana_value).unwrap_or(0),
        Stat::Counters(kind) => o
            .counters
            .iter()
            .filter(|c| {
                kind.as_deref()
                    .is_none_or(|k| c.kind.eq_ignore_ascii_case(k))
            })
            .map(|c| c.count.max(0))
            .fold(0i64, |a, b| a.saturating_add(b)),
        Stat::ManaSymbols(c) => {
            o.ch.mana_cost
                .as_deref()
                .map(|m| mana::symbols_of(m, *c))
                .unwrap_or(0)
        }
    }
}

/// How many different values of a kind the objects have between them ([`Value::Among`]).
fn among(objs: &[&ObjW], what: AmongKind) -> i64 {
    match what {
        AmongKind::CardTypes => objs
            .iter()
            .flat_map(|o| o.ch.card_types.iter().copied())
            .collect::<BTreeSet<_>>()
            .len() as i64,
        AmongKind::CreatureTypes => {
            // An object that is every creature type has all of them (CR 702.73a).
            if objs.iter().any(|o| o.ch.all_creature_types) {
                return crate::subtype_lists::CREATURE_TYPES.len() as i64;
            }
            objs.iter()
                .flat_map(|o| creature_types(&o.ch).1)
                .map(|s| s.replace('\u{2019}', "'").to_ascii_lowercase())
                .collect::<BTreeSet<_>>()
                .len() as i64
        }
        AmongKind::BasicLandTypes => objs
            .iter()
            .flat_map(|o| o.ch.subtypes.iter())
            .filter(|s| subtypes::is_basic_land_type(s))
            .map(|s| s.to_ascii_lowercase())
            .collect::<BTreeSet<_>>()
            .len() as i64,
        AmongKind::Colors => objs
            .iter()
            .flat_map(|o| o.ch.colors.iter().copied())
            .collect::<BTreeSet<_>>()
            .len() as i64,
        // CR 201.2b: nameless objects don't count.
        AmongKind::Names => objs
            .iter()
            .filter_map(|o| o.ch.name.as_deref())
            .map(|n| n.replace('\u{2019}', "'").to_ascii_lowercase())
            .collect::<BTreeSet<_>>()
            .len() as i64,
        AmongKind::ManaValues => objs
            .iter()
            .map(|o| stat_of(o, &Stat::ManaValue))
            .collect::<BTreeSet<_>>()
            .len() as i64,
    }
}

/// Whether an ability is of the kinds an "abilities of" effect selects: it is an activated
/// or triggered ability (CR 113.3b–c) and each of those it is (a keyword can stand for
/// both) is selected.
fn of_kinds(a: &Ability, kinds: &[String]) -> bool {
    let primary: Vec<&String> = a
        .kinds
        .iter()
        .filter(|k| k.eq_ignore_ascii_case("activated") || k.eq_ignore_ascii_case("triggered"))
        .collect();
    !primary.is_empty()
        && primary
            .iter()
            .all(|k| kinds.iter().any(|x| x.eq_ignore_ascii_case(k)))
}

/// Whether an ability's effect is from a characteristic-defining ability. CR 604.3a(2) and
/// (4): only an ability printed on the object, given to a token by the effect that created
/// it, or acquired through a copy or text-changing effect can be one; an ability granted by
/// another effect (layer 6) never is, whatever it says (CR 613.6's Svogthos example applies
/// such a granted "power and toughness are each equal to" ability in layer 7b). Nor is one
/// that affects other objects (604.3a(3)) or applies only under a condition (604.3a(5)).
fn is_cda(ab: &AbInst, spec: &EffectSpec) -> bool {
    spec.cda
        && !matches!(ab.origin, Origin::Granted { .. })
        && spec.affects == Affects::Source
        && spec.condition.is_none()
}

fn default_zones(cda: bool) -> Vec<Zone> {
    if cda {
        Zone::ALL.to_vec()
    } else {
        vec![Zone::Battlefield]
    }
}

// ---------------------------------------------------------------------------------------
// Text-changing (CR 612): rewriting words in an ability.
// ---------------------------------------------------------------------------------------

fn capitalize(s: &str) -> String {
    let mut cs = s.chars();
    match cs.next() {
        Some(f) => f.to_uppercase().collect::<String>() + cs.as_str(),
        None => String::new(),
    }
}

/// Replaces whole-word occurrences of `from` (any case; also "[from]s" and "[from]walk")
/// with `to`, keeping an initial capital.
fn swap_str(s: &str, from: &str, to: &str) -> String {
    if from.is_empty() {
        return s.to_string();
    }
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let end = i + from.len();
        if end <= s.len()
            && s.is_char_boundary(i)
            && s.is_char_boundary(end)
            && s[i..end].eq_ignore_ascii_case(from)
        {
            let before_ok = i == 0 || !(bytes[i - 1] as char).is_ascii_alphabetic();
            let rest = &s[end..];
            let after_ok = rest.chars().next().is_none_or(|c| !c.is_ascii_alphabetic())
                || rest.to_ascii_lowercase().starts_with("walk")
                || (rest.starts_with('s')
                    && rest[1..]
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_ascii_alphabetic()));
            if before_ok && after_ok {
                let cap = s[i..].chars().next().is_some_and(|c| c.is_uppercase());
                if cap {
                    out.push_str(&capitalize(to));
                } else {
                    out.push_str(&to.to_lowercase());
                }
                i = end;
                // A plural "-s" after a word whose replacement already ends in "s" ("Islands"
                // to "Plains", not "Plainss").
                if to.ends_with(['s', 'S'])
                    && rest.starts_with('s')
                    && rest[1..]
                        .chars()
                        .next()
                        .is_none_or(|c| !c.is_ascii_alphabetic())
                {
                    i += 1;
                }
                continue;
            }
        }
        match s[i..].chars().next() {
            Some(ch) => {
                out.push(ch);
                i += ch.len_utf8();
            }
            None => break,
        }
    }
    out
}

struct Swap<'a> {
    from: &'a Word,
    to: &'a Word,
}

impl Swap<'_> {
    fn words(&self) -> Option<(String, String)> {
        match (self.from, self.to) {
            (Word::Color(a), Word::Color(b)) => Some((a.word().to_string(), b.word().to_string())),
            (Word::Subtype(a), Word::Subtype(b)) => Some((a.clone(), b.clone())),
            _ => None,
        }
    }

    fn str(&self, s: &str) -> String {
        match self.words() {
            Some((a, b)) => swap_str(s, &a, &b),
            None => s.to_string(),
        }
    }

    fn subtype(&self, s: &mut SubtypeRef) {
        if let (SubtypeRef::Literal(x), Word::Subtype(a), Word::Subtype(b)) =
            (&*s, self.from, self.to)
        {
            if same_word(x, a) {
                *s = SubtypeRef::Literal(b.clone());
            }
        }
    }

    fn color(&self, c: &mut ColorRef) {
        if let (ColorRef::Literal(x), Word::Color(a), Word::Color(b)) = (&*c, self.from, self.to) {
            if x == a {
                *c = ColorRef::Literal(*b);
            }
        }
    }

    fn filter(&self, f: &mut Filter) {
        match f {
            Filter::Subtype(s) => self.subtype(s),
            Filter::Color(c) => self.color(c),
            Filter::HasAbility(n) => *n = self.str(n),
            Filter::And(fs) | Filter::Or(fs) => fs.iter_mut().for_each(|f| self.filter(f)),
            Filter::Not(f) | Filter::AttachedBy(f) | Filter::AttachedTo(f) => self.filter(f),
            Filter::Compare { left, right, .. } => {
                self.value(left);
                self.value(right);
            }
            _ => {}
        }
    }

    fn value(&self, v: &mut Value) {
        match v {
            Value::Count { filter, .. }
            | Value::CardTypesAmong { filter, .. }
            | Value::Aggregate { filter, .. }
            | Value::Among { filter, .. } => self.filter(filter),
            Value::Sum(vs) | Value::Max(vs) | Value::Min(vs) | Value::Product(vs) => {
                vs.iter_mut().for_each(|v| self.value(v))
            }
            Value::Difference(a, b) => {
                self.value(a);
                self.value(b);
            }
            Value::Divide { value, .. } => self.value(value),
            Value::PartySize { filter, .. } => self.filter(filter),
            Value::ManaValue
            | Value::Fixed(_)
            | Value::Power
            | Value::Toughness
            | Value::BasePower
            | Value::BaseToughness
            | Value::PowerOf(_)
            | Value::ToughnessOf(_)
            | Value::ManaValueOf(_)
            | Value::CountersOn { .. }
            | Value::KeywordAmount { .. }
            | Value::ByObject(_) => {}
        }
    }

    fn condition(&self, c: &mut Condition) {
        match c {
            Condition::CountAtLeast { filter, .. } | Condition::ObjectMatches { filter, .. } => {
                self.filter(filter)
            }
            Condition::And(cs) | Condition::Or(cs) => cs.iter_mut().for_each(|c| self.condition(c)),
            Condition::Not(c) => self.condition(c),
            Condition::Const(_) => {}
        }
    }

    fn modification(&self, m: &mut Modification) {
        use Modification as M;
        match m {
            M::AddTypes(t) => t.subtypes.iter_mut().for_each(|s| self.subtype(s)),
            M::SetSubtypes(ss) | M::RemoveSubtypes(ss) => {
                ss.iter_mut().for_each(|s| self.subtype(s))
            }
            M::SetColors(cs) | M::AddColors(cs) => cs.iter_mut().for_each(|c| self.color(c)),
            M::AddAbilities(abs) => abs.iter_mut().for_each(|a| self.ability(a)),
            M::AddAbilitiesOf { filter, .. } | M::AddKeywordsOf { filter, .. } => {
                self.filter(filter)
            }
            M::RemoveAbilities(ns) | M::CantHave(ns) => {
                ns.iter_mut().for_each(|n| *n = self.str(n))
            }
            M::SetPt { power, toughness } => {
                if let Some(p) = power {
                    self.value(p);
                }
                if let Some(t) = toughness {
                    self.value(t);
                }
            }
            M::ModifyPt { power, toughness } => {
                self.value(power);
                self.value(toughness);
            }
            M::PlayerAddAbilities(ns) | M::PlayerRemoveAbilities(ns) => {
                ns.iter_mut().for_each(|n| *n = self.str(n))
            }
            _ => {}
        }
    }

    fn ability(&self, a: &mut Ability) {
        a.name = self.str(&a.name);
        a.text = self.str(&a.text);
        for spec in &mut a.effects {
            if let Affects::Matching { filter, .. } = &mut spec.affects {
                self.filter(filter);
            }
            if let Some(c) = &mut spec.condition {
                self.condition(c);
            }
            spec.mods.iter_mut().for_each(|m| self.modification(m));
        }
    }
}

// ---------------------------------------------------------------------------------------
// Copy effects (CR 707).
// ---------------------------------------------------------------------------------------

/// The characteristics a characteristic-defining ability defines (for CR 707.9d).
fn cda_defines(a: &Ability) -> BTreeSet<CharKind> {
    use Modification as M;
    let mut out = BTreeSet::new();
    for spec in a.effects.iter().filter(|s| s.cda) {
        for m in &spec.mods {
            match m {
                M::SetPt { power, toughness } => {
                    if power.is_some() {
                        out.insert(CharKind::Power);
                    }
                    if toughness.is_some() {
                        out.insert(CharKind::Toughness);
                    }
                }
                M::SetColors(_) | M::AddColors(_) => {
                    out.insert(CharKind::Colors);
                }
                M::AddTypes(t) => {
                    if !t.card_types.is_empty() {
                        out.insert(CharKind::CardTypes);
                    }
                    if !t.subtypes.is_empty() {
                        out.insert(CharKind::Subtypes);
                    }
                    if !t.supertypes.is_empty() {
                        out.insert(CharKind::Supertypes);
                    }
                }
                M::SetCardTypes(_) | M::RemoveCardTypes(_) => {
                    out.insert(CharKind::CardTypes);
                }
                M::SetSubtypes(_)
                | M::RemoveSubtypes(_)
                | M::LoseAllCreatureTypes
                | M::AllCreatureTypes => {
                    out.insert(CharKind::Subtypes);
                }
                M::RemoveSupertypes(_) | M::AddSupertypes(_) => {
                    out.insert(CharKind::Supertypes);
                }
                _ => {}
            }
        }
    }
    out
}

fn resolve_subtype(work: &Work, ctx: Ctx, s: &SubtypeRef) -> Option<String> {
    match s {
        SubtypeRef::Literal(x) => Some(x.clone()),
        SubtypeRef::Chosen { chosen } => ctx
            .source
            .and_then(|i| work.objs[i].choices.get(chosen).cloned()),
    }
}

fn resolve_color(work: &Work, ctx: Ctx, c: &ColorRef) -> Option<Color> {
    match c {
        ColorRef::Literal(x) => Some(*x),
        ColorRef::Chosen { chosen } => ctx
            .source
            .and_then(|i| work.objs[i].choices.get(chosen))
            .and_then(|w| Color::from_word(w)),
    }
}

/// Applies copy exceptions (CR 707.9) to copied values. Retained characteristics (707.9c)
/// are filled in from the copying object when the effect is applied.
fn apply_exceptions(
    work: &Work,
    ctx: Ctx,
    mut v: Characteristics,
    ex: &CopyExceptions,
) -> (Characteristics, Vec<CharKind>) {
    let mut overridden: BTreeSet<CharKind> = ex.retain.iter().copied().collect();
    if let Some(set) = &ex.set {
        if let Some(n) = &set.name {
            v.name = Some(n.clone());
            overridden.insert(CharKind::Name);
        }
        if let Some(mc) = &set.mana_cost {
            v.mana_cost = Some(mc.clone());
            overridden.insert(CharKind::ManaCost);
        }
        if let Some(cs) = &set.colors {
            v.colors = Some(cs.clone());
            overridden.insert(CharKind::Colors);
        }
        if let Some(ct) = &set.card_types {
            v.card_types = ct.clone();
            overridden.insert(CharKind::CardTypes);
        }
        if let Some(st) = &set.subtypes {
            v.subtypes = st.clone();
            overridden.insert(CharKind::Subtypes);
        }
        if let Some(sp) = &set.supertypes {
            v.supertypes = sp.clone();
            overridden.insert(CharKind::Supertypes);
        }
        if let Some(p) = set.power {
            v.power = Some(p);
            overridden.insert(CharKind::Power);
        }
        if let Some(t) = set.toughness {
            v.toughness = Some(t);
            overridden.insert(CharKind::Toughness);
        }
    }
    // CR 707.9d: a characteristic-defining ability defining a characteristic the exception
    // doesn't copy / retains / provides isn't copied; for color, neither is the color
    // indicator. Exceptions "in addition to its other types" don't count.
    if !overridden.is_empty() {
        v.abilities
            .retain(|a| cda_defines(a).is_disjoint(&overridden));
        if overridden.contains(&CharKind::Colors) {
            v.color_indicator = None;
        }
    }
    if let Some(add) = &ex.add_types {
        for t in &add.card_types {
            if !v.card_types.contains(t) {
                v.card_types.push(*t);
            }
        }
        for s in &add.supertypes {
            if !v.supertypes.contains(s) {
                v.supertypes.push(*s);
            }
        }
        for s in &add.subtypes {
            if let Some(s) = resolve_subtype(work, ctx, s) {
                // CR 205.3d: not gained unless it corresponds to one of the copy's card
                // types (Glasspool Mimic copying an animated land "won't be a Shapeshifter
                // Rogue, even if it becomes a creature later"; found by the differential
                // harness, nversion-layers-2).
                if !subtypes::correlated(subtypes::kind(&s), &v.card_types) {
                    continue;
                }
                if !v.subtypes.iter().any(|x| same_word(x, &s)) {
                    v.subtypes.push(s);
                }
            }
        }
    }
    v.abilities.extend(ex.add_abilities.iter().cloned());
    let mut retain: Vec<CharKind> = ex.retain.clone();
    // CR 707.9f: whether a conditional exception applies is decided from the resulting
    // permanent without that exception: as decided when the effect began (see
    // `decide_conditional_exceptions`), else from the copied values with the other exceptions.
    if let Some(cond) = &ex.if_card_type {
        if cond
            .decided
            .unwrap_or_else(|| v.card_types.contains(&cond.card_type))
        {
            let (v2, r2) = apply_exceptions(work, ctx, v, &cond.then);
            v = v2;
            retain.extend(r2);
        }
    }
    (v, retain)
}

// ---------------------------------------------------------------------------------------
// The engine.
// ---------------------------------------------------------------------------------------

struct Engine<'a> {
    listed: &'a [ContinuousEffect],
    started: BTreeMap<String, Started>,
    trace: Vec<TraceStep>,
}

impl<'a> Engine<'a> {
    fn ctx(&self, work: &Work, e: &Eff) -> Ctx {
        Ctx {
            affected: None,
            source: e.source,
            you: e
                .fixed_controller
                .or_else(|| e.source.map(|s| work.objs[s].controller_or_owner())),
        }
    }

    // ----- evaluation -----

    fn player_matches(ctx: Ctx, p: Option<PlayerId>, r: &PlayerRef) -> bool {
        match (p, r) {
            (None, _) => false,
            (Some(p), PlayerRef::You) => ctx.you == Some(p),
            (Some(p), PlayerRef::Opponent) => ctx.you.is_some_and(|y| y != p),
            (Some(p), PlayerRef::Player(n)) => p == *n,
        }
    }

    fn matches(work: &Work, ctx: Ctx, oi: usize, f: &Filter) -> bool {
        let o = &work.objs[oi];
        match f {
            Filter::Any => true,
            Filter::Source => ctx.source == Some(oi),
            Filter::AttachedToSource => ctx
                .source
                .is_some_and(|s| work.objs[s].attached_to == Some(oi)),
            Filter::Token => o.token,
            Filter::Colorless => o.ch.colors.is_empty(),
            Filter::Multicolored => o.ch.colors.len() >= 2,
            Filter::Id(id) => &o.id == id,
            Filter::Ids(ids) => ids.iter().any(|x| x == &o.id),
            Filter::CardType(t) => o.ch.card_types.contains(t),
            Filter::Subtype(s) => {
                resolve_subtype(work, ctx, s).is_some_and(|s| o.ch.has_subtype(&s))
            }
            Filter::Supertype(s) => o.ch.supertypes.contains(s),
            Filter::Color(c) => {
                resolve_color(work, ctx, c).is_some_and(|c| o.ch.colors.contains(&c))
            }
            Filter::Controller(r) => Self::player_matches(ctx, o.controller, r),
            Filter::Owner(r) => Self::player_matches(ctx, Some(o.owner), r),
            Filter::Zone(zs) => zs.contains(&o.zone),
            // An effect looking for a keyword finds its variants too (CR 702.11e, reading 30).
            Filter::HasAbility(n) => {
                o.ch.abilities
                    .iter()
                    .any(|a| ability_name_matches(&a.ability.name, n))
            }
            Filter::And(fs) => fs.iter().all(|f| Self::matches(work, ctx, oi, f)),
            Filter::Or(fs) => fs.iter().any(|f| Self::matches(work, ctx, oi, f)),
            Filter::Not(f) => !Self::matches(work, ctx, oi, f),
            Filter::Is(r) => Self::obj_ref(work, ctx, r) == Some(oi),
            // Both numbers are evaluated for the object tested.
            Filter::Compare { left, cmp, right } => cmp.holds(
                Self::eval_value(work, ctx, oi, left),
                Self::eval_value(work, ctx, oi, right),
            ),
            Filter::SharesCreatureTypeWith(r) => Self::obj_ref(work, ctx, r)
                .is_some_and(|x| shares_creature_type(&o.ch, &work.objs[x].ch)),
            Filter::SharesColorWith(r) => Self::obj_ref(work, ctx, r)
                .is_some_and(|x| !o.ch.colors.is_disjoint(&work.objs[x].ch.colors)),
            Filter::SharesCardTypeWith(r) => Self::obj_ref(work, ctx, r)
                .is_some_and(|x| !o.ch.card_types.is_disjoint(&work.objs[x].ch.card_types)),
            // CR 201.2, 201.2a: an object with no name has no name in common with any.
            Filter::Named(n) => o.ch.name.as_deref().is_some_and(|x| same_word(x, n)),
            Filter::SameNameAs(r) => Self::obj_ref(work, ctx, r).is_some_and(|x| {
                match (&o.ch.name, &work.objs[x].ch.name) {
                    (Some(a), Some(b)) => same_word(a, b),
                    _ => false,
                }
            }),
            // CR 700.9: a counter, an Equipment attached (301.5), or an Aura controlled by
            // the permanent's controller attached (303.4).
            Filter::Modified => {
                o.counters.iter().any(|c| c.count > 0)
                    || Self::attachments(work, oi).any(|a| {
                        let x = &work.objs[a];
                        x.ch.has_subtype("Equipment")
                            || (x.ch.has_subtype("Aura") && x.controller == o.controller)
                    })
            }
            Filter::AttachedBy(f) => {
                Self::attachments(work, oi).any(|a| Self::matches(work, ctx, a, f))
            }
            Filter::AttachedTo(f) => o
                .attached_to
                .is_some_and(|h| !work.objs[h].phased_out && Self::matches(work, ctx, h, f)),
            Filter::HasAbilities => !o.ch.abilities.is_empty(),
        }
    }

    /// The object an [`ObjRef`] refers to, if any (phased-out objects are treated as though
    /// they don't exist, CR 702.26b).
    fn obj_ref(work: &Work, ctx: Ctx, r: &ObjRef) -> Option<usize> {
        let i = match r {
            ObjRef::Source => ctx.source,
            ObjRef::Affected => ctx.affected,
            ObjRef::Attached => ctx.source.and_then(|s| work.objs[s].attached_to),
            ObjRef::Id(id) => work.idx(id),
            ObjRef::LastOf { ids, filter } => ids
                .iter()
                .filter_map(|id| work.idx(id))
                .filter(|&i| !work.objs[i].phased_out && Self::matches(work, ctx, i, filter))
                .last(),
        }?;
        (!work.objs[i].phased_out).then_some(i)
    }

    /// The phased-in permanents attached to object `oi`.
    fn attachments(work: &Work, oi: usize) -> impl Iterator<Item = usize> + '_ {
        (0..work.objs.len()).filter(move |&a| {
            let x = &work.objs[a];
            x.attached_to == Some(oi) && x.zone == Zone::Battlefield && !x.phased_out
        })
    }

    fn matching(work: &Work, ctx: Ctx, f: &Filter, zones: &[Zone]) -> Vec<usize> {
        (0..work.objs.len())
            .filter(|&i| {
                let o = &work.objs[i];
                !o.phased_out && zones.contains(&o.zone) && Self::matches(work, ctx, i, f)
            })
            .collect()
    }

    fn eval_value(work: &Work, ctx: Ctx, target: usize, v: &Value) -> i64 {
        match v {
            Value::Fixed(n) => *n,
            Value::ManaValue => work.objs[target]
                .ch
                .mana_cost
                .as_deref()
                .map(mana::mana_value)
                .unwrap_or(0),
            Value::Count { filter, zones } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                Self::matching(work, ctx, filter, &zones).len() as i64
            }
            Value::CardTypesAmong { filter, zones } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                let mut types = BTreeSet::new();
                for i in Self::matching(work, ctx, filter, &zones) {
                    types.extend(work.objs[i].ch.card_types.iter().copied());
                }
                types.len() as i64
            }
            Value::Sum(vs) => vs
                .iter()
                .map(|v| Self::eval_value(work, ctx, target, v))
                .fold(0i64, |a, b| a.saturating_add(b)),
            Value::Power => work.objs[target].ch.power.unwrap_or(0),
            // Reading 26: once layer 7b is done, the base values (a creature without one
            // has 0, CR 208.5, even after a 7c modification gives it a power); before, the
            // values as they stand.
            Value::BasePower => {
                let o = &work.objs[target];
                if work.base_known {
                    o.base_pt.0
                } else {
                    o.ch.power
                }
                .unwrap_or(0)
            }
            Value::BaseToughness => {
                let o = &work.objs[target];
                if work.base_known {
                    o.base_pt.1
                } else {
                    o.ch.toughness
                }
                .unwrap_or(0)
            }
            Value::PartySize { filter, zones } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                let masks: Vec<u8> = Self::matching(work, ctx, filter, &zones)
                    .into_iter()
                    .map(|i| {
                        let o = &work.objs[i];
                        PARTY
                            .iter()
                            .enumerate()
                            .filter(|(_, t)| o.ch.has_subtype(t))
                            .fold(0u8, |m, (b, _)| m | (1 << b))
                    })
                    .filter(|m| *m != 0)
                    .collect();
                party(&masks)
            }
            Value::Toughness => work.objs[target].ch.toughness.unwrap_or(0),
            Value::PowerOf(r) => Self::obj_ref(work, ctx, r)
                .and_then(|i| work.objs[i].ch.power)
                .unwrap_or(0),
            Value::ToughnessOf(r) => Self::obj_ref(work, ctx, r)
                .and_then(|i| work.objs[i].ch.toughness)
                .unwrap_or(0),
            Value::ManaValueOf(r) => Self::obj_ref(work, ctx, r)
                .map(|i| stat_of(&work.objs[i], &Stat::ManaValue))
                .unwrap_or(0),
            Value::CountersOn { object, kind } => Self::obj_ref(work, ctx, object)
                .map(|i| stat_of(&work.objs[i], &Stat::Counters(kind.clone())))
                .unwrap_or(0),
            Value::Aggregate {
                op,
                stat,
                filter,
                zones,
            } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                let vals = Self::matching(work, ctx, filter, &zones)
                    .into_iter()
                    .map(|i| stat_of(&work.objs[i], stat));
                // Nothing to measure: 0.
                match op {
                    AggOp::Max => vals.max().unwrap_or(0),
                    AggOp::Min => vals.min().unwrap_or(0),
                    AggOp::Sum => vals.fold(0i64, |a, b| a.saturating_add(b)),
                }
            }
            Value::Among {
                what,
                filter,
                zones,
            } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                let objs: Vec<&ObjW> = Self::matching(work, ctx, filter, &zones)
                    .into_iter()
                    .map(|i| &work.objs[i])
                    .collect();
                among(&objs, *what)
            }
            Value::Max(vs) => vs
                .iter()
                .map(|v| Self::eval_value(work, ctx, target, v))
                .max()
                .unwrap_or(0),
            Value::Min(vs) => vs
                .iter()
                .map(|v| Self::eval_value(work, ctx, target, v))
                .min()
                .unwrap_or(0),
            Value::Difference(a, b) => Self::eval_value(work, ctx, target, a)
                .saturating_sub(Self::eval_value(work, ctx, target, b)),
            Value::Product(vs) => vs
                .iter()
                .map(|v| Self::eval_value(work, ctx, target, v))
                .fold(1i64, |a, b| a.saturating_mul(b)),
            Value::Divide {
                value,
                by,
                round_up,
            } => {
                let n = Self::eval_value(work, ctx, target, value);
                match (*by, *round_up) {
                    (d, _) if d <= 0 => 0,
                    (d, false) => n.div_euclid(d),
                    (d, true) => n.saturating_add(d - 1).div_euclid(d),
                }
            }
            Value::ByObject(m) => m.get(&work.objs[target].id).copied().unwrap_or(0),
            Value::KeywordAmount { keyword, object } => Self::obj_ref(work, ctx, object)
                .map(|i| {
                    work.objs[i]
                        .ch
                        .abilities
                        .iter()
                        .filter(|a| {
                            a.ability
                                .keyword
                                .as_deref()
                                .is_some_and(|k| k.eq_ignore_ascii_case(keyword))
                        })
                        .map(|a| a.ability.amount.unwrap_or(0).max(0))
                        .fold(0i64, |a, b| a.saturating_add(b))
                })
                .unwrap_or(0),
        }
    }

    fn eval_cond(work: &Work, ctx: Ctx, c: &Condition) -> bool {
        match c {
            Condition::Const(b) => *b,
            Condition::CountAtLeast { filter, zones, n } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                Self::matching(work, ctx, filter, &zones).len() as i64 >= *n
            }
            Condition::ObjectMatches { object, filter } => work
                .idx(object)
                .is_some_and(|i| !work.objs[i].phased_out && Self::matches(work, ctx, i, filter)),
            Condition::And(cs) => cs.iter().all(|c| Self::eval_cond(work, ctx, c)),
            Condition::Or(cs) => cs.iter().any(|c| Self::eval_cond(work, ctx, c)),
            Condition::Not(c) => !Self::eval_cond(work, ctx, c),
        }
    }

    // ----- effect existence -----

    /// The effect generated by the `si`-th effect of the `ai`-th ability of object `oi`, if
    /// it currently exists: the ability functions in the object's zone, the object is phased
    /// in, and the ability's condition holds (CR 604.2, 611.3b, 702.26b).
    fn ability_effect(work: &Work, oi: usize, ai: usize, si: usize) -> Option<Eff> {
        let o = &work.objs[oi];
        let ab = o.ch.abilities.get(ai)?;
        let spec = ab.ability.effects.get(si)?;
        let cda = is_cda(ab, spec);
        if o.phased_out && !(cda && spec.affects == Affects::Source) {
            return None;
        }
        let zones = spec
            .functions_in
            .clone()
            .unwrap_or_else(|| default_zones(cda));
        if !zones.contains(&o.zone) {
            return None;
        }
        let order = ((oi as u64) << 24) | ((ai as u64) << 8) | (si as u64 & 0xff);
        // CR 613.7a: the object's timestamp, or that of the effect that created the ability
        // (a granting, copy or "full text" effect) if later. When the object's is the later
        // one, its abilities' effects stay in the order they were created in.
        let created = match ab.origin {
            Origin::Granted { ts } => Some(ts.primary),
            Origin::Text { created } => created.map(|ts| ts.primary),
            Origin::Intrinsic => None,
        };
        let ts = Ts {
            primary: created.map_or(o.ts, |c| o.ts.max(c)),
            rank: 0,
            secondary: created.map_or(0, |c| c.saturating_add(1)),
            order,
        };
        let eff = Eff {
            key: format!("{}/{}", ab.key, si),
            name: if ab.ability.effects.len() > 1 {
                format!("{}:{}#{}", o.id, ab.ability.name, si)
            } else {
                format!("{}:{}", o.id, ab.ability.name)
            },
            ts,
            cda,
            source: Some(oi),
            fixed_controller: None,
            origin: EffOrigin::Ability {
                obj: oi,
                ab_key: ab.key.clone(),
                spec: si,
            },
            affects: spec.affects.clone(),
            mods: spec.mods.clone(),
        };
        if let Some(c) = &spec.condition {
            let ctx = Ctx {
                affected: None,
                source: Some(oi),
                you: Some(o.controller_or_owner()),
            };
            if !Self::eval_cond(work, ctx, c) {
                return None;
            }
        }
        Some(eff)
    }

    fn listed_exists(&self, work: &Work, i: usize) -> bool {
        let le = &self.listed[i];
        match le.kind {
            EffectKind::Resolved => true,
            EffectKind::Static => {
                let Some(s) = le.source.as_deref().and_then(|s| work.idx(s)) else {
                    return le.source.is_none();
                };
                let o = &work.objs[s];
                o.zone == Zone::Battlefield
                    && !o.phased_out
                    && le.source_ability.as_deref().is_none_or(|n| {
                        o.ch.abilities
                            .iter()
                            .any(|a| a.ability.name.eq_ignore_ascii_case(n))
                    })
            }
        }
    }

    fn listed_eff(&self, work: &Work, i: usize) -> Eff {
        let le = &self.listed[i];
        Eff {
            key: format!("effect:{}", le.id),
            name: le.id.clone(),
            ts: Ts {
                primary: le.timestamp,
                rank: if le.kind == EffectKind::Static { 0 } else { 1 },
                secondary: 0,
                order: i as u64,
            },
            cda: le.cda,
            source: le.source.as_deref().and_then(|s| work.idx(s)),
            // A static ability's "you" is its source's controller as it now stands (reading
            // 21); a resolved effect's is the controller of the spell or ability (611.2c).
            fixed_controller: match (le.kind, &le.source) {
                (EffectKind::Static, Some(_)) => None,
                _ => Some(le.controller),
            },
            origin: EffOrigin::Listed(i),
            affects: le.affects.clone(),
            mods: le.mods.clone(),
        }
    }

    fn counter_effects(work: &Work, layer: Layer) -> Vec<Eff> {
        let mut out = Vec::new();
        for (oi, o) in work.objs.iter().enumerate() {
            for (ci, c) in o.counters.iter().enumerate() {
                let ts = Ts {
                    primary: c.timestamp.unwrap_or(o.ts),
                    rank: 1,
                    secondary: 0,
                    order: ((oi as u64) << 24) | (1 << 20) | ci as u64,
                };
                let mods = match layer {
                    Layer::L6 => match keyword_counter(&c.kind) {
                        // Each keyword counter is an instance of the keyword: "A creature
                        // with multiple exalted counters will have that many instances of
                        // exalted." (Emissary of Soulfire ruling, 2024-06-07).
                        Some(a) if c.count > 0 => {
                            vec![Modification::AddAbilities(vec![
                                a;
                                c.count.min(1000) as usize
                            ])]
                        }
                        _ => continue,
                    },
                    Layer::L7c => {
                        if let Some((p, t)) = pt_counter(&c.kind) {
                            // CR 122.1a: on a creature, or a creature card elsewhere.
                            if !o.ch.card_types.contains(&CardType::Creature) {
                                continue;
                            }
                            vec![Modification::ModifyPt {
                                power: Value::Fixed(p.saturating_mul(c.count)),
                                toughness: Value::Fixed(t.saturating_mul(c.count)),
                            }]
                        } else if c.kind.eq_ignore_ascii_case("hone")
                            && o.ch.has_subtype("Equipment")
                            && o.attached_to.is_some()
                            && !o.phased_out
                        {
                            out.push(Eff {
                                key: format!("{}|hone", o.id),
                                name: format!("{}:hone counters", o.id),
                                ts,
                                cda: false,
                                source: Some(oi),
                                fixed_controller: None,
                                origin: EffOrigin::Hone,
                                affects: Affects::Attached,
                                mods: vec![Modification::modify_pt(c.count, 0)],
                            });
                            continue;
                        } else {
                            continue;
                        }
                    }
                    _ => continue,
                };
                out.push(Eff {
                    key: format!("{}|counter:{}", o.id, c.kind),
                    name: format!("{}:{} counters", o.id, c.kind),
                    ts,
                    cda: false,
                    source: Some(oi),
                    fixed_controller: None,
                    origin: EffOrigin::Counter,
                    affects: Affects::Source,
                    mods,
                });
            }
        }
        out
    }

    /// Every effect that currently exists, has a part in `layer` and hasn't been applied in
    /// it yet.
    fn collect(&self, work: &Work, layer: Layer, applied: &HashSet<String>) -> Vec<Eff> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for (oi, o) in work.objs.iter().enumerate() {
            for (ai, ab) in o.ch.abilities.iter().enumerate() {
                for (si, spec) in ab.ability.effects.iter().enumerate() {
                    if !has_layer(&spec.mods, is_cda(ab, spec), layer) {
                        continue;
                    }
                    let key = format!("{}/{}", ab.key, si);
                    if applied.contains(&key) || seen.contains(&key) {
                        continue;
                    }
                    if let Some(st) = self.started.get(&key) {
                        let mut e = st.eff.clone();
                        e.mods = spec.mods.clone();
                        seen.insert(key);
                        out.push(e);
                        continue;
                    }
                    if let Some(e) = Self::ability_effect(work, oi, ai, si) {
                        seen.insert(key);
                        out.push(e);
                    }
                }
            }
        }
        // CR 613.6: effects that started in an earlier layer apply in this one even if the
        // ability generating them is gone.
        for (key, st) in &self.started {
            if !seen.contains(key)
                && !applied.contains(key)
                && has_layer(&st.eff.mods, st.eff.cda, layer)
            {
                seen.insert(key.clone());
                out.push(st.eff.clone());
            }
        }
        for (i, le) in self.listed.iter().enumerate() {
            if !has_layer(&le.mods, le.cda, layer) {
                continue;
            }
            let key = format!("effect:{}", le.id);
            if applied.contains(&key) || seen.contains(&key) {
                continue;
            }
            if self.listed_exists(work, i) {
                out.push(self.listed_eff(work, i));
            }
        }
        for e in Self::counter_effects(work, layer) {
            if !applied.contains(&e.key) && !seen.contains(&e.key) {
                out.push(e);
            }
        }
        out
    }

    /// The current version of an effect, or `None` if it no longer exists.
    fn rederive(&self, work: &Work, e: &Eff, layer: Layer) -> Option<Eff> {
        let current = match &e.origin {
            EffOrigin::Ability { obj, ab_key, spec } => work.objs[*obj]
                .ch
                .abilities
                .iter()
                .position(|a| &a.key == ab_key)
                .and_then(|ai| Self::ability_effect(work, *obj, ai, *spec)),
            EffOrigin::Listed(i) => self
                .listed_exists(work, *i)
                .then(|| self.listed_eff(work, *i)),
            EffOrigin::Counter | EffOrigin::Hone => Self::counter_effects(work, layer)
                .into_iter()
                .find(|c| c.key == e.key),
        };
        match (self.started.get(&e.key), current) {
            (Some(_), Some(mut c)) => {
                c.ts = e.ts;
                Some(c)
            }
            (Some(st), None) => Some(st.eff.clone()),
            (None, c) => c,
        }
    }

    // ----- what an effect applies to and does -----

    fn compute_affected(&self, work: &Work, e: &Eff) -> Vec<usize> {
        let ctx = self.ctx(work, e);
        let alive = |i: usize| !work.objs[i].phased_out;
        match &e.affects {
            Affects::Source => e
                .source
                .filter(|&s| alive(s) || e.cda || e.origin == EffOrigin::Counter)
                .into_iter()
                .collect(),
            Affects::Attached => e
                .source
                .and_then(|s| work.objs[s].attached_to)
                .filter(|&t| alive(t))
                .into_iter()
                .collect(),
            Affects::Objects(ids) => ids
                .iter()
                .filter_map(|id| work.idx(id))
                .filter(|&i| alive(i))
                .collect(),
            Affects::Matching { filter, zones } => {
                let zones = zones.clone().unwrap_or_else(|| default_zones(e.cda));
                Self::matching(work, ctx, filter, &zones)
            }
            Affects::Players(_) => Vec::new(),
        }
    }

    fn affected(&self, work: &Work, e: &Eff) -> Vec<usize> {
        match self.started.get(&e.key) {
            Some(st) => st.locked.clone(),
            None => self.compute_affected(work, e),
        }
    }

    /// What a copy effect copies from `s`: its copiable values so far in layer 1a, or the
    /// values its face-down status gives it (CR 707.2, 707.3, 708.2).
    fn copyable_read(work: &Work, s: usize) -> Characteristics {
        let o = &work.objs[s];
        if o.face_down && matches!(o.zone, Zone::Battlefield | Zone::Stack) {
            face_down_values(o)
        } else {
            o.ch.to_model()
        }
    }

    fn resolve_one(&self, work: &Work, ctx: Ctx, target: usize, m: &Modification) -> RMod {
        use Modification as M;
        let subs = |v: &[SubtypeRef]| -> Vec<String> {
            v.iter()
                .filter_map(|s| resolve_subtype(work, ctx, s))
                .collect()
        };
        let colors = |v: &[ColorRef]| -> BTreeSet<Color> {
            v.iter()
                .filter_map(|c| resolve_color(work, ctx, c))
                .collect()
        };
        match m {
            M::Copy(spec) => {
                let base = match (
                    &spec.values,
                    spec.source.as_deref().and_then(|s| work.idx(s)),
                ) {
                    (Some(v), _) => {
                        let mut v = v.clone();
                        v.colors = Some(model_colors(&v).into_iter().collect());
                        v
                    }
                    (None, Some(s)) => Self::copyable_read(work, s),
                    (None, None) => return RMod::Noop,
                };
                let copied_pt = base.power.is_some() || base.toughness.is_some();
                let (mut vals, retain) = apply_exceptions(work, ctx, base, &spec.except);
                // A copy exception can't give power and toughness to a copy whose copiable
                // values don't make it a creature when what it copies has none (CR 208.3;
                // Quicksilver Gargantuan copying an animated land "won't be 7/7"; Mindlink
                // Mech: "a copy effect can't set the power and toughness of a permanent if
                // being a creature isn't part of that permanent's copiable characteristics").
                if !copied_pt && !vals.card_types.contains(&CardType::Creature) {
                    vals.power = None;
                    vals.toughness = None;
                }
                RMod::Copy { vals, retain }
            }
            M::Control(r) => match r {
                PlayerRef::You => ctx.you.map(RMod::Control).unwrap_or(RMod::Noop),
                PlayerRef::Player(p) => RMod::Control(*p),
                PlayerRef::Opponent => RMod::Noop,
            },
            M::TextSwap { from, to } => RMod::TextSwap(from.clone(), to.clone()),
            M::FullText { of, plus_abilities } => match work.idx(of) {
                Some(i) => {
                    let o = &work.objs[i];
                    let mut vals = o.copiable.clone().unwrap_or_else(|| o.ch.to_model());
                    vals.abilities.extend(plus_abilities.iter().cloned());
                    RMod::FullText {
                        of: of.clone(),
                        vals,
                    }
                }
                None => RMod::Noop,
            },
            M::SetName(n) => RMod::SetName(n.clone()),
            M::AllCreatureNames => RMod::AllCreatureNames,
            M::AddTypes(t) => RMod::AddTypes {
                card_types: t.card_types.clone(),
                subtypes: subs(&t.subtypes),
                supertypes: t.supertypes.clone(),
            },
            M::SetCardTypes(t) => RMod::SetCardTypes(t.clone()),
            M::SetSubtypes(s) => RMod::SetSubtypes(subs(s)),
            M::RemoveCardTypes(t) => RMod::RemoveCardTypes(t.clone()),
            M::RemoveSubtypes(s) => RMod::RemoveSubtypes(subs(s)),
            M::RemoveSupertypes(s) => RMod::RemoveSupertypes(s.clone()),
            M::AddSupertypes(s) => RMod::AddSupertypes(s.clone()),
            M::LoseAllCreatureTypes => RMod::LoseAllCreatureTypes,
            M::LoseAllLandTypes => RMod::LoseAllLandTypes,
            M::CreatureTypesOf(r) => match Self::obj_ref(work, ctx, r) {
                Some(i) => {
                    let (all, ts) = creature_types(&work.objs[i].ch);
                    RMod::CreatureTypes(all, ts.into_iter().cloned().collect())
                }
                None => RMod::Noop,
            },
            M::AllCreatureTypes => RMod::AllCreatureTypes,
            M::SetColors(c) => RMod::SetColors(colors(c)),
            M::AddColors(c) => RMod::AddColors(colors(c)),
            M::AddAbilities(a) => RMod::AddAbilities(a.clone()),
            M::RemoveAbilities(n) => RMod::RemoveAbilities(n.clone()),
            M::RemoveAllAbilities => RMod::RemoveAll,
            M::RemoveAllAbilitiesExcept(k) => RMod::RemoveAllExcept(k.clone()),
            // The abilities of the kinds selected that the other matching objects have now
            // (an object doesn't gain its own abilities again).
            M::AddAbilitiesOf {
                filter,
                zones,
                kinds,
                only,
                except,
            } => {
                let has = |a: &Ability, k: &Option<String>| {
                    k.as_deref()
                        .is_some_and(|k| a.kinds.iter().any(|x| x.eq_ignore_ascii_case(k)))
                };
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                let mut out = Vec::new();
                for i in Self::matching(work, ctx, filter, &zones) {
                    if i == target {
                        continue;
                    }
                    out.extend(
                        work.objs[i]
                            .ch
                            .abilities
                            .iter()
                            .filter(|a| {
                                of_kinds(&a.ability, kinds)
                                    && (only.is_none() || has(&a.ability, only))
                                    && !has(&a.ability, except)
                            })
                            .map(|a| a.ability.clone()),
                    );
                }
                RMod::AddAbilities(out)
            }
            // Each distinct keyword ability (by name) of those keywords the matching objects
            // have now.
            M::AddKeywordsOf {
                keywords,
                filter,
                zones,
            } => {
                let zones = zones.clone().unwrap_or_else(|| vec![Zone::Battlefield]);
                let mut out: Vec<Ability> = Vec::new();
                for i in Self::matching(work, ctx, filter, &zones) {
                    for a in &work.objs[i].ch.abilities {
                        let is_kw =
                            a.ability.keyword.as_deref().is_some_and(|k| {
                                keywords.iter().any(|x| x.eq_ignore_ascii_case(k))
                            });
                        if is_kw
                            && !out
                                .iter()
                                .any(|x| x.name.eq_ignore_ascii_case(&a.ability.name))
                        {
                            out.push(a.ability.clone());
                        }
                    }
                }
                RMod::AddAbilities(out)
            }
            M::CantHave(n) => RMod::CantHave(n.clone()),
            M::SetPt { power, toughness } => RMod::SetPt(
                power
                    .as_ref()
                    .map(|v| Self::eval_value(work, ctx, target, v)),
                toughness
                    .as_ref()
                    .map(|v| Self::eval_value(work, ctx, target, v)),
            ),
            M::ModifyPt { power, toughness } => RMod::ModifyPt(
                Self::eval_value(work, ctx, target, power),
                Self::eval_value(work, ctx, target, toughness),
            ),
            M::SwitchPt => RMod::Switch,
            M::PlayerAddAbilities(_) | M::PlayerRemoveAbilities(_) => RMod::Noop,
        }
    }

    fn resolve(&self, work: &Work, e: &Eff, layer: Layer, target: usize) -> Vec<RMod> {
        let mut ctx = self.ctx(work, e);
        ctx.affected = Some(target);
        e.mods
            .iter()
            .filter(|m| mod_layer(m, e.cda) == Some(layer))
            .map(|m| self.resolve_one(work, ctx, target, m))
            .collect()
    }

    /// Applies the parts of `e` that belong to `layer`; returns the objects affected.
    fn apply_parts(&self, work: &mut Work, layer: Layer, e: &Eff) -> Vec<usize> {
        let targets = self.affected(work, e);
        // All values are determined before any object is changed: the effect changes the
        // objects it applies to simultaneously.
        let ops: Vec<(usize, Vec<RMod>)> = targets
            .iter()
            .map(|&t| (t, self.resolve(work, e, layer, t)))
            .collect();
        for (t, rms) in ops {
            for (mi, rm) in rms.iter().enumerate() {
                // Each modification of the effect is its own: two "add abilities" parts of one
                // effect ("has menace and trample" given as two) add both (their abilities'
                // keys include the part's position).
                if mi == 0 {
                    apply_rmod(work, &e.key, e.ts, t, rm);
                } else {
                    apply_rmod(work, &format!("{}~{mi}", e.key), e.ts, t, rm);
                }
            }
        }
        targets
    }

    fn signature(&self, work: &Work, layer: Layer, e: &Eff) -> Sig {
        let Some(cur) = self.rederive(work, e, layer) else {
            return Sig {
                exists: false,
                text: String::new(),
                affected: Vec::new(),
                ops: Vec::new(),
            };
        };
        let affected = self.affected(work, &cur);
        let ops = affected
            .iter()
            .map(|&t| (t, self.resolve(work, &cur, layer, t)))
            .collect();
        Sig {
            exists: true,
            text: format!("{:?}|{:?}", cur.affects, cur.mods),
            affected,
            ops,
        }
    }

    /// Chooses the next effect to apply among `group` (CR 613.7, 613.8b).
    fn pick(&self, work: &Work, layer: Layer, group: &[Eff]) -> usize {
        let n = group.len();
        if n <= 1 {
            return 0;
        }
        let sigs: Vec<Sig> = group
            .iter()
            .map(|e| self.signature(work, layer, e))
            .collect();
        // dep[i][j]: effect i depends on effect j (CR 613.8a).
        let mut dep = vec![vec![false; n]; n];
        for j in 0..n {
            let mut w2 = work.clone();
            self.apply_parts(&mut w2, layer, &group[j]);
            for i in 0..n {
                if i != j
                    && group[i].cda == group[j].cda
                    && self.signature(&w2, layer, &group[i]) != sigs[i]
                {
                    dep[i][j] = true;
                }
            }
        }
        // Transitive closure, to find dependency loops.
        let mut reach = dep.clone();
        for k in 0..n {
            for i in 0..n {
                if reach[i][k] {
                    for j in 0..n {
                        if reach[k][j] {
                            reach[i][j] = true;
                        }
                    }
                }
            }
        }
        // An effect may apply now if (i) no older effect of its own dependency loop is still
        // waiting and (ii) everything it depends on is in that loop (613.8b: a loop's effects
        // are applied in timestamp order). So a loop starts as soon as its oldest remaining
        // member depends on nothing outside it, and a younger member's dependency on an
        // outside effect doesn't hold back the older members (README reading 5(b)).
        // Some effect always may: the oldest of a loop none of whose members depends on
        // anything outside.
        let same_loop = |a: usize, b: usize| a == b || (reach[a][b] && reach[b][a]);
        let order = |i: usize| (group[i].ts, i);
        (0..n)
            .filter(|&i| {
                (0..n).all(|j| {
                    if same_loop(i, j) {
                        order(i) <= order(j)
                    } else {
                        !dep[i][j]
                    }
                })
            })
            .min_by_key(|&i| order(i))
            .expect("some loop or lone effect depends on nothing outside itself")
    }

    fn run_layer(&mut self, work: &mut Work, layer: Layer) {
        let mut applied: HashSet<String> = HashSet::new();
        // Each effect applies once per layer, but applying a copy, "full text" or
        // ability-granting effect can create abilities (and so effects) that didn't exist
        // before. A pathological input could do that without end (abilities that copy or
        // grant themselves); the budget keeps the computation bounded and the trace says so.
        let budget = 256
            + 16 * (work.objs.len()
                + self.listed.len()
                + work
                    .objs
                    .iter()
                    .map(|o| {
                        o.counters.len()
                            + o.ch
                                .abilities
                                .iter()
                                .map(|a| a.ability.effects.len())
                                .sum::<usize>()
                    })
                    .sum::<usize>());
        let mut steps = 0;
        loop {
            let cands = self.collect(work, layer, &applied);
            if cands.is_empty() {
                break;
            }
            if steps == budget {
                self.trace.push(TraceStep {
                    layer: layer.label().to_string(),
                    effect: "(stopped: effects keep re-creating themselves)".to_string(),
                    objects: Vec::new(),
                });
                break;
            }
            steps += 1;
            // CR 613.3: characteristic-defining abilities first.
            let group: Vec<Eff> = if cands.iter().any(|e| e.cda) {
                cands.into_iter().filter(|e| e.cda).collect()
            } else {
                cands
            };
            let i = self.pick(work, layer, &group);
            let e = group[i].clone();
            let targets = self.apply_parts(work, layer, &e);
            self.trace.push(TraceStep {
                layer: layer.label().to_string(),
                effect: e.name.clone(),
                objects: targets.iter().map(|&t| work.objs[t].id.clone()).collect(),
            });
            self.started.entry(e.key.clone()).or_insert(Started {
                eff: e.clone(),
                locked: targets,
            });
            applied.insert(e.key);
        }
    }

    /// Layer 1b (CR 613.2b) and the copiable values (613.2c); flip status (710.2) is
    /// applied here too, after copy effects, since the copy uses its own flip status (707.3).
    fn layer_1b(&mut self, work: &mut Work) {
        for o in &mut work.objs {
            if let Some(f) = o.ch.flip.take() {
                if o.flipped && o.zone == Zone::Battlefield {
                    o.ch.name = f.name.clone();
                    o.ch.card_types = f.card_types.iter().copied().collect();
                    o.ch.subtypes = f.subtypes.clone();
                    o.ch.all_creature_types = false;
                    o.ch.supertypes = f.supertypes.iter().copied().collect();
                    o.ch.abilities =
                        text_abilities(&f.abilities, &format!("{}|flip", o.id), o.ch.created);
                    o.ch.power = f.power;
                    o.ch.toughness = f.toughness;
                }
            }
            if o.face_down && matches!(o.zone, Zone::Battlefield | Zone::Stack) {
                o.ch = Chars::from_model(&face_down_values(o), &format!("{}|fd", o.id), None);
                self.trace.push(TraceStep {
                    layer: "1b".to_string(),
                    effect: "face-down (708.2)".to_string(),
                    objects: vec![o.id.clone()],
                });
            }
            o.copiable = Some(o.ch.to_model());
        }
    }

    /// CR 305.6: a land with a basic land type has that type's mana ability. Added once the
    /// types are known (after layer 4) so that layer 6 can remove it.
    fn intrinsic_abilities(work: &mut Work) {
        for o in &mut work.objs {
            if !o.ch.card_types.contains(&CardType::Land) {
                continue;
            }
            for (t, sym) in subtypes::BASIC_LAND_TYPES {
                if o.ch.subtypes.iter().any(|s| same_word(s, t)) {
                    // Added even if the object has its own ability with these words: a
                    // Pendelhaven that is also a Forest has both (CR 305.6; found by the
                    // differential harness, nversion-layers-2).
                    let name = format!("{{T}}: Add {sym}.");
                    o.ch.abilities.push(AbInst {
                        key: format!("{}|land:{}", o.id, t),
                        ability: Ability {
                            kinds: vec!["activated".into(), "mana".into()],
                            ..Ability::named(&name).with_text(&name)
                        },
                        origin: Origin::Intrinsic,
                    });
                }
            }
        }
    }

    /// CR 613.10: player-affecting effects, in timestamp order, after objects.
    fn players(&mut self, work: &Work) -> BTreeMap<PlayerId, Vec<String>> {
        let mut out: BTreeMap<PlayerId, Vec<String>> =
            work.players.iter().map(|p| (*p, Vec::new())).collect();
        let mut effs: Vec<Eff> = Vec::new();
        for (oi, o) in work.objs.iter().enumerate() {
            for (ai, ab) in o.ch.abilities.iter().enumerate() {
                for (si, spec) in ab.ability.effects.iter().enumerate() {
                    if has_player_part(&spec.mods) {
                        if let Some(e) = Self::ability_effect(work, oi, ai, si) {
                            effs.push(e);
                        }
                    }
                }
            }
        }
        for (i, le) in self.listed.iter().enumerate() {
            if has_player_part(&le.mods) && self.listed_exists(work, i) {
                effs.push(self.listed_eff(work, i));
            }
        }
        effs.sort_by_key(|e| e.ts);
        for e in effs {
            let ctx = self.ctx(work, &e);
            let players: Vec<PlayerId> = match &e.affects {
                Affects::Players(PlayerSet::All) => work.players.clone(),
                Affects::Players(PlayerSet::You) => ctx.you.into_iter().collect(),
                Affects::Players(PlayerSet::Opponents) => work
                    .players
                    .iter()
                    .copied()
                    .filter(|p| ctx.you.is_some_and(|y| y != *p))
                    .collect(),
                Affects::Players(PlayerSet::Players(ps)) => ps.clone(),
                _ => Vec::new(),
            };
            for p in &players {
                let abs = out.entry(*p).or_default();
                for m in &e.mods {
                    match m {
                        Modification::PlayerAddAbilities(ns) => {
                            for n in ns {
                                if !abs.iter().any(|a| a.eq_ignore_ascii_case(n)) {
                                    abs.push(n.clone());
                                }
                            }
                        }
                        Modification::PlayerRemoveAbilities(ns) => {
                            abs.retain(|a| !ns.iter().any(|n| ability_name_matches(a, n)));
                        }
                        _ => {}
                    }
                }
            }
            self.trace.push(TraceStep {
                layer: "players".to_string(),
                effect: e.name.clone(),
                objects: players.iter().map(|p| format!("player:{p}")).collect(),
            });
        }
        out
    }
}

/// The characteristics a face-down permanent or spell has (CR 708.2, 708.2a).
fn face_down_values(o: &ObjW) -> Characteristics {
    match &o.fd_chars {
        Some(c) => {
            let mut c = c.clone();
            if c.colors.is_none() {
                c.colors = Some(model_colors(&c).into_iter().collect());
            }
            c
        }
        None => Characteristics {
            card_types: vec![CardType::Creature],
            colors: Some(Vec::new()),
            power: Some(2),
            toughness: Some(2),
            ..Default::default()
        },
    }
}

/// Applies one resolved modification to one object.
fn apply_rmod(work: &mut Work, ekey: &str, ets: Ts, target: usize, m: &RMod) {
    let o = &mut work.objs[target];
    let ch = &mut o.ch;
    match m {
        RMod::Noop => {}
        RMod::Copy { vals, retain } => {
            let mut v = vals.clone();
            for k in retain {
                match k {
                    CharKind::Name => v.name = ch.name.clone(),
                    CharKind::ManaCost => v.mana_cost = ch.mana_cost.clone(),
                    CharKind::Colors => {
                        v.colors = Some(ch.colors.iter().copied().collect());
                        v.color_indicator = ch.color_indicator.clone();
                    }
                    CharKind::CardTypes => v.card_types = ch.types_vec(),
                    CharKind::Subtypes => v.subtypes = ch.subtypes.clone(),
                    CharKind::Supertypes => v.supertypes = ch.supertypes.iter().copied().collect(),
                    // Below: they aren't created by this effect.
                    CharKind::Abilities => {}
                    CharKind::Power => v.power = ch.power,
                    CharKind::Toughness => v.toughness = ch.toughness,
                    CharKind::Loyalty => v.loyalty = ch.loyalty,
                }
            }
            let keep_all = retain.contains(&CharKind::Subtypes) && ch.all_creature_types;
            let own = retain
                .contains(&CharKind::Abilities)
                .then(|| std::mem::take(&mut ch.abilities));
            *ch = Chars::from_model(&v, &format!("{}|copy:{}", o.id, ekey), Some(ets));
            ch.all_creature_types = keep_all;
            // CR 707.9c: abilities it retains are the same ones it had, with the timestamps
            // they had (613.7a) and their effects already applied or not as before.
            if let Some(own) = own {
                ch.abilities = own;
            }
        }
        RMod::Control(p) => {
            if matches!(o.zone, Zone::Battlefield | Zone::Stack) {
                o.controller = Some(*p);
            }
        }
        RMod::TextSwap(from, to) => {
            let sw = Swap { from, to };
            if let (Word::Subtype(a), Word::Subtype(b)) = (from, to) {
                for s in &mut ch.subtypes {
                    if same_word(s, a) {
                        *s = b.clone();
                    }
                }
            }
            // CR 612.3: only the object's own text, not abilities granted by effects.
            for ab in &mut ch.abilities {
                if matches!(ab.origin, Origin::Text { .. }) {
                    sw.ability(&mut ab.ability);
                }
            }
        }
        RMod::FullText { of, vals } => {
            // The abilities' identities depend only on the object whose text is taken, not on
            // the effect applying it: a Volrath's Shapeshifter whose top graveyard card is
            // another one gains the same "full text" ability again, and that ability's effect
            // must count as already applied rather than as a new effect each time.
            let new = Chars::from_model(vals, &format!("{}|full:{}", o.id, of), Some(ets));
            ch.name = new.name;
            ch.mana_cost = new.mana_cost;
            ch.color_indicator = new.color_indicator;
            ch.colors = new.colors;
            ch.card_types = new.card_types;
            ch.subtypes = new.subtypes;
            ch.all_creature_types = false;
            ch.all_creature_names = false;
            ch.supertypes = new.supertypes;
            ch.abilities = new.abilities;
            ch.power = new.power;
            ch.toughness = new.toughness;
        }
        // CR 612.8: it loses any names it had and has only the specified name.
        RMod::SetName(n) => {
            ch.name = Some(n.clone());
            ch.all_creature_names = false;
        }
        RMod::AllCreatureNames => ch.all_creature_names = true,
        RMod::AddTypes {
            card_types,
            subtypes: subs,
            supertypes,
        } => {
            ch.card_types.extend(card_types.iter().copied());
            ch.supertypes.extend(supertypes.iter().copied());
            for s in subs {
                ch.add_subtype(s);
            }
            ch.normalize_subtypes();
        }
        RMod::SetCardTypes(ts) => {
            // CR 205.1a: an instant or sorcery retains that type.
            let keep: Vec<CardType> = ch
                .card_types
                .iter()
                .copied()
                .filter(|t| matches!(t, CardType::Instant | CardType::Sorcery))
                .collect();
            ch.card_types = ts.iter().copied().chain(keep).collect();
            ch.normalize_subtypes();
        }
        RMod::SetSubtypes(subs) => {
            let kinds: BTreeSet<Kind> = subs.iter().map(|s| subtypes::kind(s)).collect();
            ch.subtypes.retain(|s| !kinds.contains(&subtypes::kind(s)));
            if kinds.contains(&Kind::Creature) {
                ch.all_creature_types = false;
            }
            for s in subs {
                ch.add_subtype(s);
            }
            ch.normalize_subtypes();
            // CR 305.7: setting a land's subtype to basic land types removes the abilities
            // from its rules text (and copy effects) and its old land types' mana abilities.
            let land_subs: Vec<&String> = subs
                .iter()
                .filter(|s| subtypes::kind(s) == Kind::Land)
                .collect();
            if ch.card_types.contains(&CardType::Land)
                && !land_subs.is_empty()
                && land_subs.iter().all(|s| subtypes::is_basic_land_type(s))
            {
                ch.abilities
                    .retain(|a| !matches!(a.origin, Origin::Text { .. } | Origin::Intrinsic));
            }
        }
        RMod::RemoveCardTypes(ts) => {
            for t in ts {
                ch.card_types.remove(t);
            }
            ch.normalize_subtypes();
        }
        RMod::RemoveSubtypes(subs) => {
            ch.subtypes
                .retain(|s| !subs.iter().any(|x| same_word(x, s)));
        }
        RMod::RemoveSupertypes(sp) => {
            for s in sp {
                ch.supertypes.remove(s);
            }
        }
        RMod::AddSupertypes(sp) => ch.supertypes.extend(sp.iter().copied()),
        RMod::LoseAllCreatureTypes => {
            ch.subtypes.retain(|s| subtypes::kind(s) != Kind::Creature);
            ch.all_creature_types = false;
        }
        RMod::LoseAllLandTypes => ch.subtypes.retain(|s| subtypes::kind(s) != Kind::Land),
        RMod::CreatureTypes(all, ts) => {
            ch.subtypes.retain(|s| subtypes::kind(s) != Kind::Creature);
            for s in ts {
                ch.add_subtype(s);
            }
            ch.all_creature_types = *all;
            ch.normalize_subtypes();
        }
        RMod::AllCreatureTypes => {
            ch.all_creature_types = true;
            ch.normalize_subtypes();
        }
        RMod::SetColors(cs) => ch.colors = cs.clone(),
        RMod::AddColors(cs) => ch.colors.extend(cs.iter().copied()),
        RMod::AddAbilities(abs) => {
            for (i, a) in abs.iter().enumerate() {
                // CR 113.11: can't gain an ability it "can't have", nor a variant of it
                // (702.11d: a "hexproof from [quality]" ability is a hexproof ability).
                if o.cant_have.iter().any(|n| ability_name_matches(&a.name, n)) {
                    continue;
                }
                let key = format!("{}|g:{}#{}", o.id, ekey, i);
                if ch.abilities.iter().any(|x| x.key == key) {
                    continue;
                }
                ch.abilities.push(AbInst {
                    key,
                    ability: a.clone(),
                    origin: Origin::Granted { ts: ets },
                });
            }
        }
        RMod::RemoveAbilities(names) => {
            ch.abilities.retain(|a| {
                !names
                    .iter()
                    .any(|n| ability_name_matches(&a.ability.name, n))
            });
        }
        RMod::RemoveAll => ch.abilities.clear(),
        RMod::RemoveAllExcept(kinds) => ch.abilities.retain(|a| {
            a.ability
                .kinds
                .iter()
                .any(|k| kinds.iter().any(|x| x.eq_ignore_ascii_case(k)))
        }),
        RMod::CantHave(names) => {
            ch.abilities.retain(|a| {
                !names
                    .iter()
                    .any(|n| ability_name_matches(&a.ability.name, n))
            });
            o.cant_have
                .extend(names.iter().map(|n| n.to_ascii_lowercase()));
        }
        RMod::SetPt(p, t) => {
            if let Some(p) = p {
                ch.power = Some(*p);
            }
            if let Some(t) = t {
                ch.toughness = Some(*t);
            }
        }
        RMod::ModifyPt(dp, dt) => {
            ch.power = Some(ch.power.unwrap_or(0).saturating_add(*dp));
            ch.toughness = Some(ch.toughness.unwrap_or(0).saturating_add(*dt));
        }
        RMod::Switch => std::mem::swap(&mut ch.power, &mut ch.toughness),
    }
}

// ---------------------------------------------------------------------------------------
// Entry points.
// ---------------------------------------------------------------------------------------

fn initial_work(state: &GameState) -> Work {
    let index: HashMap<String, usize> = state
        .objects
        .iter()
        .enumerate()
        .map(|(i, o)| (o.id.clone(), i))
        .collect();
    let objs = state
        .objects
        .iter()
        .map(|o| {
            let on_bf_or_stack = matches!(o.zone, Zone::Battlefield | Zone::Stack);
            ObjW {
                id: o.id.clone(),
                owner: o.owner,
                controller: if on_bf_or_stack {
                    Some(o.controller.unwrap_or(o.owner))
                } else {
                    None
                },
                zone: o.zone,
                ts: o.timestamp,
                token: o.token,
                face_down: o.face_down,
                fd_chars: o.face_down_characteristics.clone(),
                flipped: o.flipped,
                phased_out: o.phased_out,
                attached_to: o.attached_to.as_deref().and_then(|a| index.get(a).copied()),
                choices: o.choices.clone(),
                counters: o.counters.clone(),
                ch: Chars::from_model(&o.printed, &o.id, None),
                cant_have: BTreeSet::new(),
                base_pt: (None, None),
                copiable: None,
                copy_read: None,
            }
        })
        .collect();
    let players: Vec<PlayerId> = if state.players.is_empty() {
        let mut ps: BTreeSet<PlayerId> = BTreeSet::new();
        for o in &state.objects {
            ps.insert(o.owner);
            if let Some(c) = o.controller {
                ps.insert(c);
            }
        }
        for e in &state.effects {
            ps.insert(e.controller);
        }
        ps.into_iter().collect()
    } else {
        state.players.clone()
    };
    Work {
        objs,
        index,
        players,
        base_known: false,
    }
}

/// Runs the whole layer system on a state whose resolved effects all have fixed sets.
fn run(state: &GameState) -> (Work, Vec<TraceStep>, BTreeMap<PlayerId, Vec<String>>) {
    let mut work = initial_work(state);
    let mut engine = Engine {
        listed: &state.effects,
        started: BTreeMap::new(),
        trace: Vec::new(),
    };
    for layer in Layer::ORDER {
        if layer == Layer::L1b {
            engine.layer_1b(&mut work);
            continue;
        }
        engine.run_layer(&mut work, layer);
        if layer == Layer::L1a {
            for i in 0..work.objs.len() {
                let v = Engine::copyable_read(&work, i);
                work.objs[i].copy_read = Some(v);
            }
        }
        match layer {
            Layer::L4 => Engine::intrinsic_abilities(&mut work),
            Layer::L7b => {
                // CR 208.4b: base power and toughness.
                for o in &mut work.objs {
                    o.base_pt = (o.ch.power, o.ch.toughness);
                }
                work.base_known = true;
            }
            _ => {}
        }
    }
    let players = engine.players(&work);
    (work, engine.trace, players)
}

/// CR 611.2c: the set of objects an effect from a resolved spell or ability affects is
/// determined when the effect begins; CR 707.2b: so are the values a copy effect copies.
/// For each such effect (in timestamp order), the game is computed with only the effects
/// that began before it (earlier timestamps); a `Matching` set is replaced by the resulting
/// fixed list and a copy effect's `source` by the values it read.
fn lock_resolved_sets(state: &GameState) -> GameState {
    let needs_copy_lock = |e: &ContinuousEffect| {
        e.mods.iter().any(|m| {
            matches!(m, Modification::Copy(c)
                if (c.values.is_none() && c.source.is_some()) || undecided(c))
        })
    };
    let mut st = state.clone();
    let mut order: Vec<usize> = st
        .effects
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            e.kind == EffectKind::Resolved
                && (matches!(e.affects, Affects::Matching { .. }) || needs_copy_lock(e))
        })
        .map(|(i, _)| i)
        .collect();
    order.sort_by_key(|&i| (st.effects[i].timestamp, i));
    for i in order {
        let key_i = (st.effects[i].timestamp, i);
        let mut prefix = st.clone();
        prefix.effects = st
            .effects
            .iter()
            .enumerate()
            .filter(|(j, e)| (e.timestamp, *j) < key_i)
            .map(|(_, e)| e.clone())
            .collect();
        let (work, _, _) = run(&prefix);
        let e = st.effects[i].clone();
        let ctx = Ctx {
            affected: None,
            source: e.source.as_deref().and_then(|s| work.idx(s)),
            you: Some(e.controller),
        };
        if let Affects::Matching { filter, zones } = &e.affects {
            let zones = zones.clone().unwrap_or_else(|| default_zones(e.cda));
            let ids: Vec<ObjectId> = Engine::matching(&work, ctx, filter, &zones)
                .into_iter()
                .map(|i| work.objs[i].id.clone())
                .collect();
            st.effects[i].affects = Affects::Objects(ids);
        }
        // CR 707.2b: a copy effect from a resolved spell or ability copies the copiable
        // values the original had when the effect began; later changes don't follow.
        for m in &mut st.effects[i].mods {
            if let Modification::Copy(c) = m {
                if c.values.is_none() {
                    if let Some(s) = c.source.as_deref().and_then(|s| work.idx(s)) {
                        c.values = work.objs[s].copy_read.clone();
                    }
                }
            }
        }
        decide_conditional_exceptions(&prefix, &mut st.effects[i]);
    }
    st
}

fn undecided(c: &CopySpec) -> bool {
    c.except
        .if_card_type
        .as_ref()
        .is_some_and(|x| x.decided.is_none())
}

/// CR 707.9f: "To determine whether such an exception applies, consider what the resulting
/// permanent's characteristics would be if the copy effect were applied without that
/// exception, taking into account any other exceptions that effect includes." For a resolved
/// copy effect that's decided once, when it begins: the game is computed with the effects
/// that began earlier plus this one without its undecided conditional exceptions, and each
/// affected object's resulting card types decide (Moritte of the Frost copying an
/// enchantment while Opalescence is on the battlefield is a creature, so it has changeling;
/// copying a God whose own copied ability keeps it from being a creature, it doesn't). When
/// the affected objects disagree the decision is left to the copied values.
fn decide_conditional_exceptions(prefix: &GameState, e: &mut ContinuousEffect) {
    if !e
        .mods
        .iter()
        .any(|m| matches!(m, Modification::Copy(c) if undecided(c)))
    {
        return;
    }
    let targets: Vec<ObjectId> = match &e.affects {
        Affects::Objects(ids) => ids.clone(),
        Affects::Source => e.source.iter().cloned().collect(),
        Affects::Attached => {
            let source = e
                .source
                .as_deref()
                .and_then(|s| prefix.objects.iter().find(|o| o.id == s));
            source
                .and_then(|o| o.attached_to.clone())
                .into_iter()
                .collect()
        }
        _ => return,
    };
    let mut without = e.clone();
    for m in &mut without.mods {
        if let Modification::Copy(c) = m {
            if undecided(c) {
                c.except.if_card_type = None;
            }
        }
    }
    let mut probe = prefix.clone();
    probe.effects.push(without);
    let (work, _, _) = run(&probe);
    let resulting: Vec<&ObjW> = targets
        .iter()
        .filter_map(|id| work.idx(id))
        .map(|i| &work.objs[i])
        .filter(|o| !o.phased_out)
        .collect();
    for m in &mut e.mods {
        if let Modification::Copy(c) = m {
            if let Some(cond) = c.except.if_card_type.as_mut() {
                if cond.decided.is_none() {
                    let answers: BTreeSet<bool> = resulting
                        .iter()
                        .map(|o| o.ch.card_types.contains(&cond.card_type))
                        .collect();
                    if answers.len() == 1 {
                        cond.decided = answers.into_iter().next();
                    }
                }
            }
        }
    }
}

/// Computes every object's characteristics (CR 613) and the players' abilities (613.10).
pub(crate) fn compute_state(state: &GameState) -> ComputedState {
    let locked = lock_resolved_sets(state);
    let (work, trace, players) = run(&locked);
    let objects = work
        .objs
        .iter()
        .map(|o| {
            let ch = &o.ch;
            let is_creature = ch.card_types.contains(&CardType::Creature);
            // CR 208.3: a noncreature permanent has no power or toughness; a noncreature
            // object elsewhere only if it has printed values. CR 208.5: no value means 0.
            let pt = |v: Option<i64>| -> Option<i64> {
                if is_creature {
                    Some(v.unwrap_or(0))
                } else if o.zone == Zone::Battlefield {
                    None
                } else {
                    v
                }
            };
            let counter = |kind: &str| -> i64 {
                o.counters
                    .iter()
                    .filter(|c| c.kind.eq_ignore_ascii_case(kind))
                    .map(|c| c.count)
                    .fold(0i64, |a, b| a.saturating_add(b))
            };
            let on_bf = o.zone == Zone::Battlefield;
            ComputedObject {
                id: o.id.clone(),
                zone: o.zone,
                owner: o.owner,
                controller: o.controller,
                name: ch.name.clone(),
                mana_cost: ch.mana_cost.clone(),
                mana_value: ch.mana_cost.as_deref().map(mana::mana_value).unwrap_or(0),
                color_indicator: ch.color_indicator.clone(),
                colors: ch.colors.iter().copied().collect(),
                card_types: ch.card_types.iter().copied().collect(),
                subtypes: ch.subtypes.clone(),
                all_creature_types: ch.all_creature_types,
                all_creature_names: ch.all_creature_names,
                supertypes: ch.supertypes.iter().copied().collect(),
                abilities: ch.abilities.iter().map(|a| a.ability.clone()).collect(),
                power: pt(ch.power),
                toughness: pt(ch.toughness),
                base_power: pt(o.base_pt.0),
                base_toughness: pt(o.base_pt.1),
                // CR 306.5c / 310.4c: on the battlefield, loyalty and defense are counters.
                loyalty: if on_bf && ch.card_types.contains(&CardType::Planeswalker) {
                    Some(counter("loyalty"))
                } else {
                    ch.loyalty
                },
                defense: if on_bf && ch.card_types.contains(&CardType::Battle) {
                    Some(counter("defense"))
                } else {
                    ch.defense
                },
                face_down: o.face_down,
                phased_out: o.phased_out,
                copiable: o.copiable.clone().unwrap_or_default(),
            }
        })
        .collect();
    ComputedState {
        objects,
        players: players
            .into_iter()
            .map(|(id, abilities)| ComputedPlayer { id, abilities })
            .collect(),
        trace,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_words() {
        assert_eq!(swap_str("Swampwalk", "Swamp", "Island"), "Islandwalk");
        assert_eq!(
            swap_str("Protection from black", "black", "white"),
            "Protection from white"
        );
        assert_eq!(swap_str("Blackmail", "black", "white"), "Blackmail");
        assert_eq!(swap_str("no Islands.", "Island", "Swamp"), "no Swamps.");
        assert_eq!(swap_str("Islandsy", "Island", "Swamp"), "Islandsy");
        assert_eq!(
            swap_str("Each land is a Swamp.", "Swamp", "Forest"),
            "Each land is a Forest."
        );
        assert_eq!(swap_str("no Islands.", "Island", "Plains"), "no Plains.");
        assert_eq!(swap_str("Islandwalk", "Island", "Plains"), "Plainswalk");
    }

    #[test]
    fn counters_parse() {
        assert_eq!(pt_counter("+1/+1"), Some((1, 1)));
        assert_eq!(pt_counter("-1/-1"), Some((-1, -1)));
        assert_eq!(pt_counter("+2/+0"), Some((2, 0)));
        assert_eq!(pt_counter("1/1"), None);
        let gives = |kind: &str| keyword_counter(kind).map(|a| (a.name, a.keyword.unwrap()));
        let ability = |name: &str, keyword: &str| Some((name.to_string(), keyword.to_string()));
        assert_eq!(
            gives("first strike"),
            ability("First strike", "First strike")
        );
        assert_eq!(
            gives("hexproof from Dragons"),
            ability("Hexproof from Dragons", "Hexproof")
        );
        assert_eq!(
            gives(" TRAMPLE over Planeswalkers "),
            ability("Trample over planeswalkers", "Trample")
        );
        for kind in ["", "hexproof from", "hexproof from ", "hexproof fromage"] {
            assert_eq!(gives(kind), None, "{kind:?}");
        }
    }
}
