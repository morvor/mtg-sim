//! Building our engine's state from Arena's.
//!
//! Every permanent on Arena's battlefield becomes one of ours, either
//! * **real**: the card itself (mapped, in our card data, a paper card, fully compiled, its
//!   face known, nothing on it that a placed card can't reproduce), or
//! * a **proxy**: an object with Arena's current card types, subtypes, supertypes, colors
//!   and power/toughness and no abilities. It counts for others ("for each creature you
//!   control") but its own abilities are missing, so it is never compared.
//!
//! A proxy's static abilities are missing from our game. Arena lists the continuous effects
//! applying to objects as persistent `LayeredEffect` annotations naming the effect's
//! source (`affectorId`) and the objects it applies to. An effect whose source isn't a
//! real permanent (a proxy, a resolved spell or ability, an emblem, ...) is one our game
//! doesn't have: a power/toughness-only effect makes the objects it applies to *uncertain*
//! (not compared), any other effect (abilities, types, text, control) turns them into
//! proxies, and so on until nothing changes.

use super::cards::{CardMap, Via};
use super::state::{obj, ArenaState};
use mtg_engine::card::{CardDb, CardDef, Layout};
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
    /// Built from Arena's own characteristics (a vanilla token): comparing them would
    /// compare Arena with itself.
    pub fn derived(&self) -> bool {
        matches!(
            self,
            Placed::Real {
                via: Via::Vanilla,
                ..
            } | Placed::Real { copy: true, .. }
        )
    }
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

/// Arena's characteristics of an object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArenaChars {
    pub types: BTreeSet<String>,
    pub supertypes: BTreeSet<String>,
    pub subtypes: BTreeSet<String>,
    pub colors: BTreeSet<String>,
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
        power: obj::stat(o, "power"),
        toughness: obj::stat(o, "toughness"),
    }
}

/// A proxy's definition: Arena's current characteristics, no abilities.
fn proxy_def(o: &Value) -> Arc<CardDef> {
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
        ch.subtypes.push(s.replace('_', " ").into());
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
    if let Some(l) = obj::stat(o, "loyalty") {
        ch.loyalty = Some(obj::num(l));
    }
    Arc::new(CardDef::custom(ch))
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

/// Whether an annotation modifies an object's power/toughness (an effect or counters).
fn modifies_pt(s: &ArenaState, id: u32) -> bool {
    s.persistent
        .values()
        .any(|a| (a.is("ModifiedPower") || a.is("ModifiedToughness")) && a.affected.contains(&id))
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
    if token && abilities == 0 && !modifies_pt(s, id) {
        // A token with no abilities and nothing changing its power/toughness: Arena's
        // characteristics are its own.
        let def = proxy_def(o);
        return Placed::Real {
            name: format!(
                "{}/{} {} token",
                obj::stat(o, "power").unwrap_or(0),
                obj::stat(o, "toughness").unwrap_or(0),
                subs.join(" ")
            ),
            via: Via::Vanilla,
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

/// Annotation types of a layered effect that only change power/toughness.
fn pt_only(types: &[String]) -> bool {
    types.iter().all(|t| {
        matches!(
            t.as_str(),
            "ModifiedPower" | "ModifiedToughness" | "LayeredEffect"
        )
    })
}

/// Which battlefield objects are real, and which real ones have uncertain P/T.
pub fn classify(s: &ArenaState, cards: &CardMap) -> (BTreeMap<u32, Placed>, BTreeMap<u32, Reason>) {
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
            if !matches!(kind, 1 | 7) && (a.is("ModifiedPower") || a.is("ModifiedToughness")) {
                for x in &a.affected {
                    uncertain.insert(*x, format!("counter type {kind}"));
                }
            }
        }
    }
    loop {
        let mut changed = false;
        for a in s.persistent.values() {
            if !is_effect(a) {
                continue;
            }
            // A real permanent's static ability (not an effect a spell or ability of it
            // created as it resolved).
            // Arena names the ability whose resolution created an effect
            // (`sourceAbilityGRPID`); a static ability's effect has none (checked on the
            // logs with `LayeredEffectCreated` annotations: every effect created by an
            // ability resolving had it, no static's had it).
            let resolved = a.details.contains_key("sourceAbilityGRPID")
                || a.int("effect_id")
                    .and_then(|e| s.effect_resolved.get(&(e as u32)))
                    .copied()
                    .unwrap_or(false);
            let src_real = !resolved
                && a.affector
                    .is_some_and(|x| matches!(placed.get(&x), Some(Placed::Real { .. })));
            if src_real {
                continue;
            }
            for x in &a.affected {
                let Some(Placed::Real { name, .. }) = placed.get(x) else {
                    continue;
                };
                if pt_only(&a.types) {
                    if !uncertain.contains_key(x) {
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
    uncertain.retain(|id, _| matches!(placed.get(id), Some(Placed::Real { .. })));
    (placed, uncertain)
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
    let (placed, uncertain_pt) = classify(s, cards);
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
        let x = t.place_def(controller, def.clone(), Zone::Battlefield);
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
        ob.counters.clear();
        if let Some(l) = obj::stat(o, "loyalty") {
            if ob.chars.is(CardType::Planeswalker) || ob.base.is(CardType::Planeswalker) {
                ob.counters.insert(counters::LOYALTY.into(), obj::count(l));
            }
        }
        ours.insert(*id, x);
    }
    // Counters and attachments, from the persistent annotations.
    for a in s.persistent.values() {
        if a.is("Counter") {
            let n = obj::count(a.int("count").unwrap_or(0));
            for x in &a.affected {
                let (Some(our), Some(p)) = (ours.get(x), placed.get(x)) else {
                    continue;
                };
                let kind = match (a.int("counter_type"), p) {
                    (Some(1), _) => Some(counters::PLUS1.to_string()),
                    // Loyalty is placed from the object's `loyalty`.
                    (Some(7), _) => None,
                    (_, Placed::Real { def, .. }) => only_counter_kind(def),
                    _ => None,
                };
                if let Some(k) = kind {
                    t.g.objects[our.0 as usize].counters.insert(k.into(), n);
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
        }
    }
    t.g.dirty = true;
    t.set_step(active, step);
    t.g.turn.priority = s.turn.priority.and_then(seat_player).or(Some(active));
    t.g.events.clear();
    t.g.recompute();
    let arena_of = ours.iter().map(|(a, o)| (*o, *a)).collect();
    Ok(Built {
        t,
        ours,
        arena_of,
        placed,
        uncertain_pt,
    })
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
        subtypes: c.subtypes.iter().map(|s| norm_subtype(s)).collect(),
        colors: c.colors.iter().map(|c| format!("{c:?}")).collect(),
        power: c.power.map(|_| o.power() as i64),
        toughness: c.toughness.map(|_| o.toughness() as i64),
    }
}
