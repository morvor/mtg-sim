//! Building our engine's state from Arena's.
//!
//! Every permanent on Arena's battlefield becomes one of ours, either
//! * **real**: the card itself (mapped, in our card data, a paper card, fully compiled, its
//!   face known, nothing on it that a placed card can't reproduce), or
//! * a **proxy**: an object with Arena's current card types, subtypes, supertypes, colors
//!   and power/toughness, and no abilities but the keywords we know Arena's numbers of. It
//!   counts for others ("for each creature you control") but its own abilities are missing,
//!   so it is never compared.
//!
//! A proxy's static abilities are missing from our game. Arena lists the continuous effects
//! applying to objects as persistent `LayeredEffect` annotations naming the effect's
//! source (`affectorId`) and the objects it applies to. An effect whose source isn't a
//! real permanent (a proxy, a resolved spell or ability, an emblem, ...) is one our game
//! doesn't have. When the record tells what it does (so much power and toughness, a keyword
//! we know, no abilities any more), an effect of ours stands in for it. When it only tells
//! that the power/toughness changes, the objects it applies to are *uncertain* (their
//! power/toughness is Arena's, and isn't compared). Any other effect (types, text, colors,
//! other abilities) turns them into proxies, and so on until nothing changes.

use super::cards::{CardMap, Via};
use super::state::{obj, Annotation, ArenaState};
use mtg_engine::ability::{
    Ability, AbilityDef, AbilityKind, Duration, Modification, Value as Amount,
};
use mtg_engine::card::{CardDb, CardDef, Layout};
use mtg_engine::game::{Affected, ContinuousEffect};
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::{Characteristics, FaceState, ObjKind, Zone};
use mtg_engine::testing::{filler_card, TestGame};
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

/// Why an object isn't real.
pub type Reason = String;

/// A placed Arena object.
#[derive(Clone, Debug)]
pub enum Placed {
    Real {
        name: String,
        via: Via,
        def: Arc<CardDef>,
        /// A double-faced card's back face is up.
        back: bool,
        /// A token with a card's id: a copy of the card, perhaps with exceptions
        /// (CR 707.9) Arena doesn't tell, so its characteristics aren't compared.
        copy: bool,
    },
    Proxy {
        reason: Reason,
    },
}

impl Placed {
    /// Built from Arena's own characteristics (an unchanged token): comparing them would
    /// compare Arena with itself.
    pub fn derived(&self) -> bool {
        matches!(
            self,
            Placed::Real {
                via: Via::Vanilla | Via::Described,
                ..
            } | Placed::Real { copy: true, .. }
        )
    }
}

/// Arena's numbers for plain keyword abilities (the `grpId` of an entry of an object's
/// `uniqueAbilities`, the `grpid` of an `AddAbility` annotation). Each was read off the
/// recorded cards: cards printed with the keyword have the number, and the other cards
/// seen with it were being given the keyword.
pub fn keyword_of(ability: u32) -> Option<KeywordKind> {
    KEYWORDS
        .iter()
        .find(|(n, _)| *n == ability)
        .map(|(_, k)| *k)
}

const KEYWORDS: [(u32, KeywordKind); 18] = [
    (1, KeywordKind::Deathtouch),
    (2, KeywordKind::Defender),
    (3, KeywordKind::DoubleStrike),
    (6, KeywordKind::FirstStrike),
    (7, KeywordKind::Flash),
    (8, KeywordKind::Flying),
    (9, KeywordKind::Haste),
    (10, KeywordKind::Hexproof),
    (12, KeywordKind::Lifelink),
    (13, KeywordKind::Reach),
    (14, KeywordKind::Trample),
    (15, KeywordKind::Vigilance),
    (74, KeywordKind::Changeling),
    (104, KeywordKind::Indestructible),
    (137, KeywordKind::Prowess),
    (142, KeywordKind::Menace),
    (171, KeywordKind::Mentor),
    (175, KeywordKind::Riot),
];

fn keyword_ability(k: KeywordKind) -> Ability {
    AbilityDef::new(AbilityKind::Keyword(Keyword::new(k)), k.name())
}

/// Arena's numbers of the abilities an object has now (0 for an entry without one): its
/// printed ones, less what it lost, and those it was given.
pub fn ability_numbers(o: &Value) -> Vec<u32> {
    let list = o.get("uniqueAbilities").or_else(|| o.get("abilities"));
    list.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|a| {
            // `{"id", "grpId"}`, or the number itself in older logs.
            let id = a.get("grpId").unwrap_or(a).as_u64();
            id.and_then(|x| u32::try_from(x).ok()).unwrap_or(0)
        })
        .collect()
}

/// Whether an object's every ability is one of [`keyword_of`]'s.
fn only_keywords(o: &Value) -> bool {
    (ability_numbers(o).into_iter()).all(|n| keyword_of(n).is_some())
}

/// What's known of one Arena object's place in our game (see [`classify`]).
#[derive(Default)]
pub struct Classes {
    /// Battlefield objects, real or proxy.
    pub placed: BTreeMap<u32, Placed>,
    /// Real permanents whose power/toughness an effect we don't have changes, by how much
    /// the record doesn't say.
    pub uncertain_pt: BTreeMap<u32, Reason>,
    /// What effects we don't have, but can stand in for, do to real permanents.
    pub given: BTreeMap<u32, Vec<Modification>>,
    /// Permanents whose controller a static ability of a permanent we have decides (an
    /// Aura's "you control enchanted creature").
    pub controlled: BTreeSet<u32>,
}

/// Our game built from an Arena state.
pub struct Built {
    pub t: TestGame,
    /// Arena instance id → our object (battlefield, graveyard, exile).
    pub ours: HashMap<u32, ObjectId>,
    pub arena_of: HashMap<ObjectId, u32>,
    /// Battlefield objects, real or proxy.
    pub placed: BTreeMap<u32, Placed>,
    /// Real permanents whose power/toughness an effect we don't have modifies.
    pub uncertain_pt: BTreeMap<u32, Reason>,
}

impl Built {
    pub fn is_real(&self, id: u32) -> bool {
        matches!(self.placed.get(&id), Some(Placed::Real { .. }))
    }
    pub fn name(&self, id: u32) -> String {
        match self.placed.get(&id) {
            Some(Placed::Real { name, .. }) => name.clone(),
            _ => format!("[arena object {id}]"),
        }
    }
}

pub fn seat_player(seat: u32) -> Option<PlayerId> {
    match seat {
        1 | 2 => Some(PlayerId((seat - 1) as u8)),
        _ => None,
    }
}

/// Arena's step/phase name → our step.
pub fn step_of(name: &str) -> Option<Step> {
    Some(match name {
        "Untap" => Step::Untap,
        "Upkeep" => Step::Upkeep,
        "Draw" => Step::Draw,
        "Main1" => Step::PrecombatMain,
        "BeginCombat" => Step::BeginningOfCombat,
        "DeclareAttack" => Step::DeclareAttackers,
        "DeclareBlock" => Step::DeclareBlockers,
        "FirstStrikeDamage" => Step::FirstStrikeDamage,
        "CombatDamage" => Step::CombatDamage,
        "EndCombat" => Step::EndOfCombat,
        "Main2" => Step::PostcombatMain,
        "End" => Step::End,
        "Cleanup" => Step::Cleanup,
        _ => return None,
    })
}

fn card_type(s: &str) -> Option<CardType> {
    CardType::ALL
        .into_iter()
        .find(|t| format!("{t:?}").eq_ignore_ascii_case(s))
}
fn supertype(s: &str) -> Option<Supertype> {
    [
        Supertype::Basic,
        Supertype::Legendary,
        Supertype::Ongoing,
        Supertype::Snow,
        Supertype::World,
    ]
    .into_iter()
    .find(|t| format!("{t:?}").eq_ignore_ascii_case(s))
}
fn color(s: &str) -> Option<Color> {
    Color::ALL
        .into_iter()
        .find(|c| format!("{c:?}").eq_ignore_ascii_case(s))
}

/// Normalizes a subtype for comparison ("Time Lord", "TimeLord", "Time_Lord").
pub fn norm_subtype(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

/// Arena's subtypes of an object as today's card data has them, for a log of a client older
/// than an update of the creature types, and whether that changed anything. `ours` are our
/// subtypes of it.
///
/// * Viashino became Lizard (and Cephalid Octopus) with Modern Horizons 3 (June 2024), Hound
///   became Dog with Core Set 2021 (June 2020): the old types no longer exist, so a record
///   having one is always older.
/// * Sharks were Fish until Ikoria (April 2020), and 23 cards became Rangers and three Bards
///   with Adventures in the Forgotten Realms (July 2021). Fish still exists and a missing
///   Ranger could be a real difference, so these count only in the 2018-19 protocol
///   ([`ArenaState::older`]).
pub fn update_subtypes(
    theirs: &BTreeSet<String>,
    ours: &BTreeSet<String>,
    old_protocol: bool,
) -> (BTreeSet<String>, bool) {
    let mut out: BTreeSet<String> = theirs
        .iter()
        .map(|t| match t.as_str() {
            "viashino" => "lizard",
            "cephalid" => "octopus",
            "hound" => "dog",
            "fish" if old_protocol && ours.contains("shark") && !ours.contains("fish") => "shark",
            t => t,
        })
        .map(str::to_string)
        .collect();
    if old_protocol {
        for t in ["ranger", "bard"] {
            if ours.contains(t) {
                out.insert(t.into());
            }
        }
    }
    let changed = out != *theirs;
    (out, changed)
}

/// How Arena lists "every creature type" (changeling) among an object's subtypes.
const EVERY_CREATURE_TYPE: &str = "allcreaturetypes";

/// Arena's characteristics of an object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaChars {
    pub types: BTreeSet<String>,
    pub supertypes: BTreeSet<String>,
    pub subtypes: BTreeSet<String>,
    pub colors: BTreeSet<String>,
    /// The keywords it has, of those whose numbers we know ([`keyword_of`]).
    pub keywords: BTreeSet<String>,
    pub power: Option<i64>,
    pub toughness: Option<i64>,
}

pub fn arena_chars(o: &Value) -> ArenaChars {
    ArenaChars {
        types: obj::strs(o, "cardTypes", "CardType_").into_iter().collect(),
        supertypes: obj::strs(o, "superTypes", "SuperType_")
            .into_iter()
            .collect(),
        subtypes: obj::strs(o, "subtypes", "SubType_")
            .iter()
            .map(|s| norm_subtype(s))
            .collect(),
        colors: obj::strs(o, "color", "CardColor_").into_iter().collect(),
        keywords: ability_numbers(o)
            .into_iter()
            .filter_map(keyword_of)
            .map(|k| format!("{k:?}"))
            .collect(),
        power: obj::stat(o, "power"),
        toughness: obj::stat(o, "toughness"),
    }
}

/// A proxy's definition: Arena's current characteristics, no abilities but known keywords.
fn proxy_def(o: &Value) -> Arc<CardDef> {
    Arc::new(CardDef::custom(proxy_chars(o)))
}

/// A token's definition from Arena's characteristics and the texts of its abilities; `None`
/// when one has no text or our compiler doesn't read it. Its name comes from 17lands' list.
fn described(o: &Value, cards: &CardMap) -> Option<Arc<CardDef>> {
    let mut ch = proxy_chars(o);
    ch.abilities.clear();
    for n in ability_numbers(o) {
        match keyword_of(n) {
            Some(k) => ch.abilities.push(keyword_ability(k)),
            None => ch.abilities.extend(cards.ability(n)?.iter().cloned()),
        }
    }
    if let Some(l) = obj::grp(o).and_then(|g| cards.lands.get(&g)) {
        ch.name = l.name.as_str().into();
    }
    Some(Arc::new(CardDef::custom(ch)))
}

fn proxy_chars(o: &Value) -> Characteristics {
    let mut ch = Characteristics {
        name: format!("Arena proxy {}", obj::u(o, "instanceId").unwrap_or(0)).into(),
        rules_text: Arc::from(""),
        ..Default::default()
    };
    for t in obj::strs(o, "cardTypes", "CardType_") {
        if let Some(t) = card_type(&t) {
            ch.card_types.insert(t);
        }
    }
    for t in obj::strs(o, "superTypes", "SuperType_") {
        if let Some(t) = supertype(&t) {
            ch.supertypes.insert(t);
        }
    }
    for s in obj::strs(o, "subtypes", "SubType_") {
        if norm_subtype(&s) == EVERY_CREATURE_TYPE {
            ch.all_creature_types = true;
        } else {
            ch.subtypes.push(s.replace('_', " ").into());
        }
    }
    for c in obj::strs(o, "color", "CardColor_") {
        if let Some(c) = color(&c) {
            ch.colors.insert(c);
        }
    }
    if ch.card_types.contains(CardType::Creature) {
        ch.power = Some(obj::num(obj::stat(o, "power").unwrap_or(0)));
        ch.toughness = Some(obj::num(obj::stat(o, "toughness").unwrap_or(0)));
    }
    ch.abilities = (ability_numbers(o).into_iter().filter_map(keyword_of))
        .map(keyword_ability)
        .collect();
    if let Some(l) = obj::stat(o, "loyalty") {
        ch.loyalty = Some(obj::num(l));
    }
    ch
}

/// Layouts whose state on the battlefield (face, level, prototype, door) a placed card
/// doesn't capture.
fn layout_unplaceable(l: Layout) -> bool {
    matches!(
        l,
        Layout::Split
            | Layout::Flip
            | Layout::Meld
            | Layout::Leveler
            | Layout::Case
            | Layout::Mutate
            | Layout::Prototype
            | Layout::ReversibleCard
            | Layout::Augment
            | Layout::Host
    )
}

/// Whether a mapped card can be placed as itself, or why not.
pub fn real_card(name: &str) -> Result<Arc<CardDef>, Reason> {
    let Some(sc) = mtg_data::cards().by_name(name) else {
        return Err("not in the card data".into());
    };
    if !sc.is_paper() {
        return Err("digital-only card".into());
    }
    let Some(def) = CardDb::global().get(name) else {
        return Err("not in the card data".into());
    };
    if !def.is_fully_supported() {
        return Err("not fully supported".into());
    }
    if layout_unplaceable(def.layout) {
        return Err(format!("layout {:?}", def.layout));
    }
    // A choice made as it entered (a color, a creature type, a card name, ...) that a
    // placed card wouldn't have.
    if def
        .faces
        .iter()
        .any(|f| choice_as_it_enters(&f.chars.rules_text))
    {
        return Err("choice made as it entered".into());
    }
    Ok(def)
}

/// Whether a card's text makes a lasting choice as it enters ("As this creature enters,
/// choose a color", "... an opponent chooses ...", "secretly choose ...") or lets it
/// enter as a copy of something: a card placed on our battlefield wouldn't have made it.
/// A choice that leaves nothing behind (paying life or revealing a card so as not to
/// enter tapped) doesn't count, nor does a modal "When this enters, choose one".
pub fn choice_as_it_enters(text: &str) -> bool {
    let text = text.to_lowercase();
    text.split(['\n', '.']).any(|s| {
        let s = s.trim_start_matches([' ', '(', '\u{2022}']);
        (s.starts_with("as ")
            && s.contains(" enters")
            && ["choose", "choice", "secretly", "vote", "note"]
                .iter()
                .any(|w| s.contains(w)))
            || s.contains("enter as a copy")
            || s.contains("enters as a copy")
    })
}

/// The one kind of counter a card's text puts on or removes from something ("revival
/// counters on it", "a lore counter on"), other than +1/+1 and loyalty counters: Arena's
/// numbers for counter kinds aren't known here, so a counter of another kind on the card
/// is taken to be that one.
pub fn only_counter_kind(def: &CardDef) -> Option<String> {
    use std::sync::OnceLock;
    static RE: OnceLock<regex::Regex> = OnceLock::new();
    let re =
        RE.get_or_init(|| regex::Regex::new(r"([a-z0-9+/\-]+) counters? (?:on|from)\b").unwrap());
    const NOT_KINDS: &[&str] = &[
        "a",
        "an",
        "the",
        "that",
        "those",
        "each",
        "another",
        "any",
        "no",
        "more",
        "its",
        "of",
        "with",
        "additional",
        "other",
        "one",
        "two",
        "three",
        "four",
        "five",
        "x",
        "+1/+1",
        "-1/-1",
        "loyalty",
        "many",
        "all",
        "twice",
        "same",
        "number",
        "kind",
    ];
    let mut kinds = BTreeSet::new();
    for f in &def.faces {
        let text = f.chars.rules_text.to_lowercase();
        for c in re.captures_iter(&text) {
            let k = &c[1];
            if !NOT_KINDS.contains(&k) {
                kinds.insert(k.to_string());
            }
        }
    }
    if kinds.len() == 1 {
        kinds.into_iter().next()
    } else {
        None
    }
}

/// Whether an annotation modifies an object's characteristics (an effect or counters).
pub fn modified(s: &ArenaState, id: u32) -> bool {
    s.persistent.values().any(|a| {
        (is_effect(a) || a.is("ModifiedPower") || a.is("ModifiedToughness"))
            && a.affected.contains(&id)
    })
}

/// How a battlefield object is placed.
fn identify(s: &ArenaState, id: u32, o: &Value, cards: &CardMap) -> Placed {
    if obj::flag(o, "isFacedown") || obj::flag(o, "isFaceDown") || obj::grp(o).is_none() {
        return Placed::Proxy {
            reason: "face down or hidden".into(),
        };
    }
    let token = obj::kind(o) == "Token";
    if let Some((name, via)) = cards.resolve(o) {
        return match real_card(&name) {
            Ok(def) => {
                let back = via == Via::OtherFace;
                if back && !def.layout.is_double_faced_or_meld() {
                    return Placed::Proxy {
                        reason: format!("{name}: other face of a card that isn't double-faced"),
                    };
                }
                Placed::Real {
                    name,
                    via,
                    def,
                    back,
                    copy: token,
                }
            }
            Err(reason) => Placed::Proxy {
                reason: format!("{name}: {reason}"),
            },
        };
    }
    let types = obj::strs(o, "cardTypes", "CardType_");
    let subs = obj::strs(o, "subtypes", "SubType_");
    let abilities = obj::abilities(o);
    if token && types == ["Artifact"] && subs.len() == 1 {
        // A predefined token (CR 111.10): its subtype names it.
        if let Some(spec) = mtg_engine::tokens_predefined::predefined(&subs[0]) {
            if spec.subtypes.len() == 1 && abilities <= spec.abilities.len().max(1) {
                let mut ch = mtg_engine::tokens::token_characteristics(&spec);
                ch.name = format!("{} Token", subs[0]).into();
                return Placed::Real {
                    name: format!("{} token", subs[0]),
                    via: Via::Predefined,
                    def: Arc::new(CardDef::custom(ch)),
                    back: false,
                    copy: false,
                };
            }
        }
    }
    // A token with no abilities but keywords. Arena's characteristics are its own unless
    // something changes them; then its own are those it was seen with when nothing did.
    let own = match modified(s, id) {
        false => Some((o, Via::Vanilla)),
        true => (obj::grp(o).and_then(|g| cards.tokens.get(&g)?.as_deref()))
            .map(|own| (own, Via::KnownToken)),
    };
    let plain_name = |own: &Value| {
        format!(
            "{}/{} {} token",
            obj::stat(own, "power").unwrap_or(0),
            obj::stat(own, "toughness").unwrap_or(0),
            subs.join(" ")
        )
    };
    if let Some((own, via)) = own.filter(|(own, _)| token && only_keywords(own)) {
        return Placed::Real {
            name: plain_name(own),
            via,
            def: proxy_def(own),
            back: false,
            copy: false,
        };
    }
    // One with other abilities, each of whose texts is known and compiles.
    if let Some((own, def)) =
        (own.filter(|_| token)).and_then(|(own, _)| Some((own, described(own, cards)?)))
    {
        return Placed::Real {
            name: plain_name(own),
            via: Via::Described,
            def,
            back: false,
            copy: false,
        };
    }
    Placed::Proxy {
        reason: format!(
            "{} {} {:?}: unmapped",
            obj::kind(o),
            obj::grp(o).unwrap_or(0),
            types
        ),
    }
}

/// Whether an annotation reports a continuous effect on objects: a `LayeredEffect`, or (in
/// older logs, which don't mark them so) an annotation that modifies characteristics.
/// Counters (`Counter`) are placed, not effects.
pub fn is_effect(a: &super::state::Annotation) -> bool {
    if a.is("Counter") {
        return false;
    }
    a.is("LayeredEffect")
        || a.types.iter().any(|t| {
            matches!(
                t.as_str(),
                "ModifiedPower"
                    | "ModifiedToughness"
                    | "AddAbility"
                    | "RemoveAbility"
                    | "ModifiedType"
                    | "ModifiedColor"
                    | "ModifiedName"
                    | "TextChange"
                    | "ControllerChanged"
                    | "ModifiedSubtype"
            )
        })
}

/// What an effect we don't have does to the object `on`, when a rebuilt permanent can
/// carry it: give keywords we know, take all abilities away, change power/toughness, change
/// its controller (it is placed under the control of the player Arena says).
struct Carried {
    mods: Vec<Modification>,
    /// It changes the power/toughness, and the record doesn't say by how much.
    uncertain_pt: bool,
}

/// `None` when a permanent the effect applies to can't be rebuilt. A `LayeredEffect`
/// without any of the types that say what it changes is Arena's mark of a merged
/// permanent (mutate, CR 731).
fn carried(s: &ArenaState, cards: &CardMap, a: &Annotation, on: u32) -> Option<Carried> {
    let mut mods = Vec::new();
    let mut uncertain_pt = false;
    let mut control = false;
    for t in &a.types {
        match t.as_str() {
            "LayeredEffect" | "ModifiedPower" | "ModifiedToughness" => {}
            "ControllerChanged" => control = true,
            "AddAbility" => {
                for v in a.details.get("grpid").filter(|v| !v.is_empty())? {
                    let n = u32::try_from(v.as_u64()?).ok()?;
                    let given = match keyword_of(n) {
                        Some(k) => vec![keyword_ability(k)],
                        None => cards.ability(n)?.to_vec(),
                    };
                    mods.extend(given.into_iter().map(Modification::AddAbility));
                }
            }
            // The detail named by the object's id says which abilities it lost.
            "RemoveAbility" => match a.details.get(&on.to_string())?.as_slice() {
                [v] if v.as_str() == Some("all") => mods.push(Modification::RemoveAllAbilities),
                _ => return None,
            },
            _ => return None,
        }
    }
    if a.is("ModifiedPower") || a.is("ModifiedToughness") {
        let by = s.effect_number(a).and_then(|e| s.pt_changes.get(&(e, on)));
        match by {
            Some(Some((p, t))) => mods.push(Modification::ModifyPT(
                Amount::c(obj::num(*p)),
                Amount::c(obj::num(*t)),
            )),
            _ => uncertain_pt = true,
        }
    }
    (control || uncertain_pt || !mods.is_empty()).then_some(Carried { mods, uncertain_pt })
}

/// Arena's numbers for counter kinds this tool places (`counter_type`), other than loyalty.
fn counter_kind(n: i64) -> Option<&'static str> {
    match n {
        1 => Some(counters::PLUS1),
        2 => Some(counters::MINUS1),
        _ => None,
    }
}

/// The kind of a counter that gives an ability: the keyword's name.
fn keyword_counter(cards: &CardMap, a: &Annotation) -> Option<String> {
    let n = u32::try_from(a.int("grpid")?).ok()?;
    let k = keyword_of(n).or_else(|| KeywordKind::from_name(cards.abilities.get(&n)?))?;
    Some(k.name().to_lowercase())
}

/// Which battlefield objects are real, and what effects we don't have do to the real ones.
pub fn classify(s: &ArenaState, cards: &CardMap) -> Classes {
    let mut placed = BTreeMap::new();
    for id in s.battlefield() {
        let o = &s.objects[&id];
        if !matches!(obj::kind(o), "Card" | "Token") {
            continue;
        }
        let p = identify(s, id, o, cards);
        placed.insert(id, p);
    }
    // Counters of kinds we don't know make the P/T uncertain when Arena says they modify
    // it; other unknown counters are left off.
    let mut uncertain: BTreeMap<u32, Reason> = BTreeMap::new();
    for a in s.persistent.values() {
        if a.is("Counter") {
            let kind = a.int("counter_type").unwrap_or(0);
            if counter_kind(kind).is_none()
                && kind != 7
                && (a.is("ModifiedPower") || a.is("ModifiedToughness"))
            {
                for x in &a.affected {
                    uncertain.insert(*x, format!("counter type {kind}"));
                }
            }
        }
    }
    let mut given;
    loop {
        let mut changed = false;
        given = BTreeMap::<u32, Vec<Modification>>::new();
        for a in s.persistent.values() {
            if !is_effect(a) {
                continue;
            }
            // A real permanent's static ability (not an effect a spell or ability of it
            // created as it resolved).
            let resolved = s.resolved_effect(a);
            let src_real = !resolved
                && a.affector
                    .is_some_and(|x| matches!(placed.get(&x), Some(Placed::Real { .. })));
            // But what a permanent gives of a card exiled with it we don't know: which
            // card that is isn't among what we place.
            let of_exiled = a.is("AddAbility")
                && (a.int("originalAbilityObjectZcid"))
                    .and_then(|x| s.zone_of(u32::try_from(x).ok()?))
                    .is_some_and(|z| z.kind == "Exile")
                && (a.affected.iter()).all(|x| carried(s, cards, a, *x).is_some());
            if src_real && !of_exiled {
                continue;
            }
            for x in &a.affected {
                let Some(Placed::Real { name, .. }) = placed.get(x) else {
                    continue;
                };
                if let Some(c) = carried(s, cards, a, *x) {
                    if !c.mods.is_empty() {
                        given.entry(*x).or_default().extend(c.mods);
                    }
                    if c.uncertain_pt && !uncertain.contains_key(x) {
                        let why = if resolved {
                            "P/T effect of a resolved spell or ability"
                        } else {
                            "P/T effect from a source we don't have"
                        };
                        uncertain.insert(*x, why.into());
                    }
                } else {
                    let reason = format!(
                        "{name}: affected by an effect we don't have ({})",
                        a.types.join("+")
                    );
                    placed.insert(*x, Placed::Proxy { reason });
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    let real = |id: &u32| matches!(placed.get(id), Some(Placed::Real { .. }));
    uncertain.retain(|id, _| real(id));
    given.retain(|id, _| real(id));
    // A permanent with riot that gives itself haste chose it over a +1/+1 counter as it
    // entered (CR 702.136a); one we place didn't choose.
    for a in s.persistent.values().filter(|a| a.is("AddAbility")) {
        for x in a.affected.iter().filter(|x| a.affector == Some(**x)) {
            let Some(Placed::Real { def, .. }) = placed.get(x) else {
                continue;
            };
            if def.faces[0].chars.has_keyword(KeywordKind::Riot) {
                if let Some(c) = carried(s, cards, a, *x) {
                    given.entry(*x).or_default().extend(c.mods);
                }
            }
        }
    }
    let controlled = (s.persistent.values())
        .filter(|a| a.is("ControllerChanged") && !s.resolved_effect(a))
        .filter(|a| a.affector.is_some_and(|x| real(&x)))
        .flat_map(|a| a.affected.iter().copied())
        .collect();
    Classes {
        placed,
        uncertain_pt: uncertain,
        given,
        controlled,
    }
}

/// The most objects a zone we place (library, hand, graveyard, exile, battlefield) may
/// hold for the state to be built: far more than a game has (a 250-card deck, a board of
/// tokens), and few enough that a malformed record can't make building take hours (each
/// object placed recomputes the game). Zones we don't place (Arena's limbo, which keeps
/// every id an object left behind) aren't limited.
pub const MAX_ZONE: usize = 1000;

/// Builds our game from Arena's state at the given step. `None` with a reason when the
/// state can't be built (not a two-player game, no active player, ...).
pub fn build(s: &ArenaState, cards: &CardMap) -> Result<Built, Reason> {
    if s.players.len() != 2 || !s.players.keys().all(|k| matches!(k, 1 | 2)) {
        return Err("not a two-player game with seats 1 and 2".into());
    }
    if s.zones.values().any(|z| {
        matches!(
            z.kind.as_str(),
            "Library" | "Hand" | "Graveyard" | "Exile" | "Battlefield"
        ) && z.objects.len() > MAX_ZONE
    }) {
        return Err(format!("a zone with more than {MAX_ZONE} objects"));
    }
    let active = s
        .turn
        .active
        .and_then(seat_player)
        .ok_or("no active player")?;
    let step = step_of(&s.turn.step_name()).ok_or("unknown step")?;
    let Classes {
        placed,
        uncertain_pt,
        given,
        controlled,
    } = classify(s, cards);
    let mut t = TestGame::new(2);
    t.g.logging = false;
    let turn = s.turn.turn_number.clamp(1, obj::LIMIT as u32);
    t.g.turn.number = turn;
    for seat in [1u32, 2] {
        let p = seat_player(seat).unwrap();
        if let Some(l) = s.life(seat) {
            t.g.players[p.idx()].life = obj::num(l);
        }
        t.g.players[p.idx()].turns_taken = (turn / 2).max(1);
    }
    let mut ours: HashMap<u32, ObjectId> = HashMap::new();
    // Libraries and hands: as many fillers as Arena has cards there.
    for z in s.zones.values() {
        let Some(p) = z.owner.and_then(seat_player) else {
            continue;
        };
        match z.kind.as_str() {
            "Library" => {
                let lib = &mut t.g.players[p.idx()].library;
                while lib.len() > z.objects.len() {
                    if let Some(x) = lib.pop() {
                        t.g.objects[x.0 as usize].zone = Zone::Nowhere;
                    }
                }
                while t.g.players[p.idx()].library.len() < z.objects.len() {
                    t.place_def(p, filler_card(), Zone::Library(p));
                }
            }
            "Hand" => {
                for _ in &z.objects {
                    t.place_def(p, filler_card(), Zone::Hand(p));
                }
            }
            "Graveyard" | "Exile" => {
                for id in &z.objects {
                    let zone = if z.kind == "Graveyard" {
                        Zone::Graveyard(p)
                    } else {
                        Zone::Exile
                    };
                    let def = match s.objects.get(id) {
                        Some(o) => match cards.resolve(o).map(|(n, _)| real_card(&n)) {
                            Some(Ok(def)) => def,
                            _ if obj::grp(o).is_some() => proxy_def(o),
                            _ => filler_card(),
                        },
                        None => filler_card(),
                    };
                    let x = t.place_def(p, def, zone);
                    ours.insert(*id, x);
                }
            }
            _ => {}
        }
    }
    // The battlefield.
    for (id, p) in &placed {
        let o = &s.objects[id];
        let controller = obj::u(o, "controllerSeatId")
            .and_then(seat_player)
            .ok_or("permanent without a controller")?;
        let owner = obj::u(o, "ownerSeatId")
            .and_then(seat_player)
            .unwrap_or(controller);
        let (def, back) = match p {
            Placed::Real { def, back, .. } => (def.clone(), *back),
            Placed::Proxy { .. } => (proxy_def(o), false),
        };
        // Our own effect has to give it to the player who controls it, which is compared.
        let under = match controlled.contains(id) {
            true => owner,
            false => controller,
        };
        let x = t.place_def(under, def.clone(), Zone::Battlefield);
        let g = &mut t.g;
        let ob = &mut g.objects[x.0 as usize];
        if back {
            ob.face = FaceState::Back;
            ob.base = def.characteristics(FaceState::Back);
        }
        ob.owner = owner;
        if obj::kind(o) == "Token" {
            ob.kind = ObjKind::Token;
        }
        ob.tapped = obj::flag(o, "isTapped");
        ob.damage = obj::count(o.get("damage").and_then(Value::as_i64).unwrap_or(0));
        ob.summoning_sick = obj::flag(o, "hasSummoningSickness");
        ob.entered_turn = if s.entered_this_turn(*id) { turn } else { 0 };
        ob.counters.clear();
        if let Some(l) = obj::stat(o, "loyalty") {
            if ob.chars.is(CardType::Planeswalker) || ob.base.is(CardType::Planeswalker) {
                ob.counters.insert(counters::LOYALTY.into(), obj::count(l));
            }
        }
        ours.insert(*id, x);
    }
    // Counters and attachments, from the persistent annotations.
    let mut attached = Vec::new();
    for a in s.persistent.values() {
        if a.is("Counter") {
            let n = obj::count(a.int("count").unwrap_or(0));
            for x in &a.affected {
                let (Some(our), Some(p)) = (ours.get(x), placed.get(x)) else {
                    continue;
                };
                let kind = match (a.int("counter_type"), p) {
                    (Some(k), _) if counter_kind(k).is_some() => {
                        counter_kind(k).map(str::to_string)
                    }
                    // Loyalty is placed from the object's `loyalty`, which Arena leaves out
                    // while a planeswalker is only a creature (Kaito, Bane of Nightmares).
                    (Some(7), _) => obj::stat(&s.objects[x], "loyalty")
                        .is_none()
                        .then(|| counters::LOYALTY.to_string()),
                    // A keyword counter (CR 122.1b).
                    _ if a.is("AddAbility") => keyword_counter(cards, a),
                    (_, Placed::Real { def, .. }) => only_counter_kind(def),
                    _ => None,
                };
                if let Some(k) = kind {
                    t.g.objects[our.0 as usize].counters.insert(k.into(), n);
                }
            }
        }
        if a.is("Designation") {
            for p in a.affected.iter().filter_map(|x| seat_player(*x)) {
                match a.int("DesignationType") {
                    Some(2) => t.g.monarch = Some(p),
                    Some(5) => t.g.players[p.idx()].has_citys_blessing = true,
                    Some(21) => t.g.players[p.idx()].speed = a.int("value").map(obj::count),
                    _ => {}
                }
            }
        }
        if a.is("ClassLevel") {
            if let (Some(x), Some(l)) = (a.affected.first(), a.int("Level")) {
                if let (Some(our), true) = (ours.get(x), placed.contains_key(x)) {
                    t.g.objects[our.0 as usize].class_level = obj::count(l).max(1);
                }
            }
        }
        if a.is("Attachment") {
            let (Some(src), Some(host)) = (a.affector, a.affected.first()) else {
                continue;
            };
            // Nothing is attached to itself (CR 301.5c, 303.4d); a record saying so is
            // malformed.
            if src == *host {
                continue;
            }
            let (Some(src_o), true) = (ours.get(&src).copied(), placed.contains_key(&src)) else {
                continue;
            };
            let to = if let (Some(h), true) = (ours.get(host), placed.contains_key(host)) {
                Entity::Object(*h)
            } else if let Some(p) = seat_player(*host).filter(|_| !s.objects.contains_key(host)) {
                Entity::Player(p)
            } else {
                continue;
            };
            t.g.objects[src_o.0 as usize].attached_to = Some(to);
            attached.push(src_o);
        }
    }
    // What becoming attached does by itself (an Equipment with reconfigure stops being a
    // creature, CR 702.151b).
    t.g.dirty = true;
    t.g.recompute();
    for x in attached {
        mtg_engine::kw::became_attached(&mut t.g, x);
    }
    for (x, mods) in given {
        // One effect each, in the order Arena numbers them.
        for m in mods {
            push_effect(&mut t, ours[&x], vec![m]);
        }
    }
    t.g.dirty = true;
    t.set_step(active, step);
    t.g.turn.priority = s.turn.priority.and_then(seat_player).or(Some(active));
    t.g.events.clear();
    t.g.recompute();
    let arena_of = ours.iter().map(|(a, o)| (*o, *a)).collect();
    let mut b = Built {
        t,
        ours,
        arena_of,
        placed,
        uncertain_pt,
    };
    if s.export {
        b.take_arena_keywords(s);
    }
    b.take_arena_pt(s);
    Ok(b)
}

/// A continuous effect on one permanent until end of turn, standing in for one Arena has
/// and we don't.
fn push_effect(t: &mut TestGame, on: ObjectId, mods: Vec<Modification>) {
    let id = t.g.new_effect_id();
    let timestamp = t.g.new_timestamp();
    let controller = t.g.obj(on).controller;
    let created_turn = t.g.turn.number;
    t.g.effects.push(ContinuousEffect {
        id,
        source: None,
        controller,
        timestamp,
        duration: Duration::EndOfTurn,
        affected: Affected::Objects(vec![on]),
        mods,
        layer1: None,
        created_turn,
    });
    t.g.dirty = true;
}

impl Built {
    /// Gives each creature whose power/toughness our game can't work out (a proxy, whose
    /// counters and effects are in Arena's numbers already, or a real one an effect changes
    /// by an unknown amount) the power/toughness Arena shows. Neither is compared, but other
    /// permanents may depend on it, and it is the damage dealt.
    pub fn take_arena_pt(&mut self, s: &ArenaState) {
        // One's may depend on another's: until nothing changes, within reason.
        for _ in 0..4 {
            let mut settled = true;
            for (id, p) in &self.placed {
                let on = self.ours[id];
                if !(matches!(p, Placed::Proxy { .. }) || self.uncertain_pt.contains_key(id))
                    || !self.t.g.obj(on).is_creature()
                {
                    continue;
                }
                let want = |k: &str| obj::num(obj::stat(&s.objects[id], k).unwrap_or(0));
                let o = self.t.g.obj(on);
                let (dp, dt) = (want("power") - o.power(), want("toughness") - o.toughness());
                if (dp, dt) != (0, 0) {
                    let by = Modification::ModifyPT(Amount::c(dp), Amount::c(dt));
                    push_effect(&mut self.t, on, vec![by]);
                    self.t.g.recompute();
                    settled = false;
                }
            }
            if settled {
                break;
            }
        }
    }

    /// Gives each real permanent the keywords it has in a 17lands export and not in our
    /// game: the export doesn't tell which effects give abilities.
    fn take_arena_keywords(&mut self, s: &ArenaState) {
        for (id, p) in &self.placed {
            if !matches!(p, Placed::Real { .. }) {
                continue;
            }
            let on = self.ours[id];
            for k in ability_numbers(&s.objects[id])
                .into_iter()
                .filter_map(keyword_of)
            {
                if !self.t.g.obj(on).has_keyword(k) {
                    let gives = Modification::AddAbility(keyword_ability(k));
                    push_effect(&mut self.t, on, vec![gives]);
                    self.t.g.recompute();
                }
            }
        }
    }
}

/// Our characteristics of an object, in Arena's vocabulary.
pub fn our_chars(t: &TestGame, id: ObjectId) -> ArenaChars {
    let o = t.g.obj(id);
    let c = &o.chars;
    ArenaChars {
        types: c.card_types.iter().map(|t| format!("{t:?}")).collect(),
        supertypes: [
            Supertype::Basic,
            Supertype::Legendary,
            Supertype::Ongoing,
            Supertype::Snow,
            Supertype::World,
        ]
        .into_iter()
        .filter(|t| c.supertypes.contains(*t))
        .map(|t| format!("{t:?}"))
        .collect(),
        subtypes: (c.subtypes.iter().map(|s| norm_subtype(s)))
            .chain(
                c.all_creature_types
                    .then(|| EVERY_CREATURE_TYPE.to_string()),
            )
            .collect(),
        colors: c.colors.iter().map(|c| format!("{c:?}")).collect(),
        keywords: (c.abilities.iter().filter_map(|a| a.keyword()))
            // Arena numbers "hexproof from [quality]" apart.
            .filter(|k| k.filter.is_none() && KEYWORDS.iter().any(|(_, x)| *x == k.kind))
            .map(|k| format!("{:?}", k.kind))
            .collect(),
        power: c.power.map(|_| o.power() as i64),
        toughness: c.toughness.map(|_| o.toughness() as i64),
    }
}
