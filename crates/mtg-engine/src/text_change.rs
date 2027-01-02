//! Text-changing effects (CR 612): changing color words, basic land types, and creature
//! types in an object's rules text and type line (Sleight of Mind, Magical Hack,
//! Artificial Evolution), setting names, and exchanging or copying text boxes.
//!
//! The ability language stores text structurally, so "the text" of an ability is its
//! compiled form: a color word is a [`Filter::Color`], a [`Modification::SetColors`],
//! a protection keyword's filter, a token's color, and so on. A text change rewrites
//! exactly those places where the word is used as that kind of word (CR 612.2), never
//! names ([`Filter::Named`], the object's name).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::Keyword;
use crate::object::Characteristics;
use crate::types::*;
use serde::{Deserialize, Serialize};
use serde_json::Value as J;
use smol_str::SmolStr;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

/// Which kinds of words a text-changing effect replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextWords {
    /// Color words (Sleight of Mind).
    Color,
    /// Basic land types (Magical Hack).
    BasicLandType,
    /// Color words or basic land types (Mind Bend).
    ColorOrBasicLandType,
    /// Creature types (Artificial Evolution).
    CreatureType,
}

/// The kind of a word that text-changing effects can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordKind {
    Color(Color),
    BasicLandType,
    CreatureType,
}

/// The five color words (CR 105.1), as "choose a color word" offers them.
pub fn color_words() -> Vec<String> {
    Color::ALL.iter().map(|c| c.word().to_string()).collect()
}

pub fn word_kind(w: &str) -> Option<WordKind> {
    if let Some(c) = Color::from_word(w) {
        return Some(WordKind::Color(c));
    }
    if is_basic_land_type(w) {
        return Some(WordKind::BasicLandType);
    }
    if is_creature_type(w) {
        return Some(WordKind::CreatureType);
    }
    None
}

fn same_kind(a: &str, b: &str) -> bool {
    matches!(
        (word_kind(a), word_kind(b)),
        (Some(WordKind::Color(_)), Some(WordKind::Color(_)))
            | (Some(WordKind::BasicLandType), Some(WordKind::BasicLandType))
            | (Some(WordKind::CreatureType), Some(WordKind::CreatureType))
    )
}

/// Replaces one color word, basic land type, or creature type with another in the
/// object's text: its abilities and its type line (CR 612.1–612.2). Names are never
/// changed. Replacing a word with a word of a different kind does nothing.
pub fn change_text(c: &mut Characteristics, from: &str, to: &str) {
    if from == to || !same_kind(from, to) {
        return;
    }
    // Type line: land types and creature types (colors aren't words in the type line).
    if !matches!(word_kind(from), Some(WordKind::Color(_))) {
        let to_s = SmolStr::new(to);
        let mut changed = false;
        for s in c.subtypes.iter_mut() {
            if s.as_str() == from {
                *s = to_s.clone();
                changed = true;
            }
        }
        if changed {
            let mut seen: Vec<SmolStr> = Vec::new();
            c.subtypes.retain(|s| {
                if seen.contains(s) {
                    false
                } else {
                    seen.push(s.clone());
                    true
                }
            });
        }
    }
    // Rules text.
    let name = c.name.clone();
    c.abilities = c
        .abilities
        .iter()
        .map(|a| match ability_says(a, &name, from) {
            true => change_ability_text(a, from, to),
            false => a.clone(),
        })
        .collect();
    let text = replace_words(&c.rules_text, from, to);
    if text != *c.rules_text {
        c.rules_text = Arc::from(text.as_str());
    }
}

/// Whether an effect of a permanent changes words in the text of spells (Swirl the Mists).
pub(crate) fn reaches_spells(g: &Game) -> bool {
    let changes = |a: &Ability| match &a.kind {
        AbilityKind::Static(s) => matches!(&s.effect, StaticEffect::Continuous { mods, .. }
            if mods.iter().any(|m| matches!(m, Modification::ColorWordsToChosen))),
        _ => false,
    };
    let reaches = |id: &crate::types::ObjectId| g.obj(*id).chars.abilities.iter().any(changes);
    g.battlefield.iter().any(reaches)
}

/// Whether an ability's text (of an object named `name`) says `word`, alone or in another word
/// ("nonblack", "swampwalk", "Elves"). What it only means stays: "each color", "every basic land
/// type" and "outlaw" are no color words, land types or creature types (CR 612.2), though the
/// compiled ability lists them.
fn ability_says(a: &Ability, name: &str, word: &str) -> bool {
    let says = |text: &str| {
        let text = text.to_lowercase();
        [word.to_string(), plural(word)]
            .iter()
            .any(|w| text.contains(&w.to_lowercase()))
    };
    // A keyword ability of a token may have the keyword's name as its text ("Landwalk"), and
    // its words in the keyword's ("mountainwalk").
    let named = |k: &Keyword| a.text.eq_ignore_ascii_case(k.kind.name());
    let keyword = a.keyword().is_some_and(|k| match &k.text {
        Some(text) => says(text),
        None => named(k),
    });
    // "~" is the object's name, or a creature type with that name ("each other attacking
    // Aurochs").
    a.text.is_empty() || keyword || says(&a.text) || (a.text.contains('~') && says(name))
}

/// An ability with one word replaced (the same ability if the word doesn't appear).
/// Results are cached so the changed ability keeps a stable identity across
/// recomputations.
pub fn change_ability_text(a: &Ability, from: &str, to: &str) -> Ability {
    type Key = (u64, SmolStr, SmolStr);
    static CACHE: OnceLock<Mutex<HashMap<Key, Ability>>> = OnceLock::new();
    let key: Key = (a.uid, SmolStr::new(from), SmolStr::new(to));
    let cache = CACHE.get_or_init(Default::default);
    if let Some(x) = cache.lock().unwrap().get(&key) {
        return x.clone();
    }
    let result = rewrite_ability(a, from, to).unwrap_or_else(|| a.clone());
    // Keep the first result if another thread computed it meanwhile (a stable identity).
    cache.lock().unwrap().entry(key).or_insert(result).clone()
}

fn rewrite_ability(a: &Ability, from: &str, to: &str) -> Option<Ability> {
    let json = serde_json::to_value(&**a).ok()?;
    let mut w = Rewriter {
        from,
        to,
        from_color: Color::from_word(from),
        to_color: Color::from_word(to),
        changed: false,
    };
    let new = w.walk(json, None);
    if !w.changed {
        return None;
    }
    let new = renumber(new, from, to);
    let def: AbilityDef = serde_json::from_value(new).ok()?;
    Some(Arc::new(def))
}

/// Names of named behaviors that end in a creature type, color word or landwalk ability of the
/// card's text: "twice the number of Goblins it devoured", "if an Assassin crewed it this turn",
/// "the top three black cards of your graveyard", "creatures without flying or islandwalk".
const ENDING_IN_A_WORD: [&str; 5] = [
    crate::kw::devour::DEVOURED_OF_TYPE,
    crate::kw::crew::CREWED_BY_TYPE,
    crate::kw::graveyard_top_n::AMONG_TOP_OF_GRAVEYARD,
    crate::kw::landwalk::HAS_LANDWALK,
    crate::kw::landwalk::BLOCKABLE_AS_THOUGH_NO_LANDWALK,
];

/// Names of what was found as the spell was cast and is remembered under that name: "if you
/// controlled a Mount as you cast this spell". They keep the words the spell had then (nothing
/// remembers what other words would have found).
const FOUND_AS_CAST: [&str; 2] = [
    crate::kw::basic_effects::CONTROLLED_AS_CAST,
    crate::kw::referents_values_4::AS_CAST_VALUE,
];

struct Rewriter<'a> {
    from: &'a str,
    to: &'a str,
    from_color: Option<Color>,
    to_color: Option<Color>,
    changed: bool,
}

impl Rewriter<'_> {
    fn color_name(c: Color) -> &'static str {
        match c {
            Color::White => "White",
            Color::Blue => "Blue",
            Color::Black => "Black",
            Color::Red => "Red",
            Color::Green => "Green",
        }
    }

    fn remap_colors(&mut self, n: u64) -> u64 {
        let (Some(f), Some(t)) = (self.from_color, self.to_color) else {
            return n;
        };
        let mut set = ColorSet(n as u8);
        if set.contains(f) {
            set.remove(f);
            set.insert(t);
            self.changed = true;
        }
        set.0 as u64
    }

    fn walk(&mut self, v: J, key: Option<&str>) -> J {
        match v {
            J::Object(m) => {
                let is_token_spec = m.contains_key("subtypes") && m.contains_key("card_types");
                // (What a keyword action such as a vote offers is counted under its name.)
                let named_options = m.contains_key("action");
                let mut out = serde_json::Map::new();
                for (k, v) in m {
                    let nv = match (k.as_str(), v) {
                        // Names are never changed (CR 612.2) ...
                        ("Named", v) | ("SameNameAs", v) | ("scryfall_name", v) => v,
                        // ... except a token's name defined by its creature types
                        // (CR 612.2a).
                        ("name", J::String(s)) if is_token_spec => {
                            J::String(self.replace_in_name(&s))
                        }
                        // Color sets named by color words ("becomes black", "black Zombie",
                        // "your devotion to black").
                        (
                            "SetColors" | "AddColors" | "ExactColors" | "colors" | "Devotion",
                            J::Number(n),
                        ) => match n.as_u64() {
                            Some(x) => J::Number(self.remap_colors(x).into()),
                            None => J::Number(n),
                        },
                        ("uid", v) | ("link", v) => v,
                        // Mana symbols aren't color words (CR 107.4, 612.2): a cost's or a
                        // cost change's {U} stays {U}, and so does the {B} of "For each {B}
                        // in a cost, you may pay 2 life" (Glamerdye rulings).
                        (
                            "Colored" | "Hybrid" | "TwoHybrid" | "ColorlessHybrid" | "Phyrexian"
                            | "PhyrexianHybrid" | "Half" | "PayLifeForMana",
                            v,
                        ) => v,
                        // "costs {G} less to cast for each green creature you control": the
                        // symbol stays, the words in the amount change.
                        ("ReduceColored", J::Array(a)) => J::Array(
                            a.into_iter()
                                .enumerate()
                                .map(|(i, x)| {
                                    if i == 0 {
                                        x
                                    } else {
                                        self.walk(x, Some("ReduceColored"))
                                    }
                                })
                                .collect(),
                        ),
                        // What each option does, in words, and its effect.
                        ("options", v) if !named_options => self.walk(v, Some("text")),
                        (_, v) => self.walk(v, Some(k.as_str())),
                    };
                    out.insert(k, nv);
                }
                J::Object(out)
            }
            J::Array(a) => J::Array(a.into_iter().map(|x| self.walk(x, key)).collect()),
            J::String(s) => {
                // Display text: replace whole words.
                if matches!(key, Some("text")) {
                    let r = replace_words(&s, self.from, self.to);
                    return J::String(r);
                }
                if let Some(r) = self.in_named_behavior(&s) {
                    return J::String(r);
                }
                // "choose black or red", "choose white Citizen, blue Camarid, ...", but not
                // "choose Khans or Dragons": those are anchor words (CR 614.12c).
                if matches!(key, Some("OneOf"))
                    && (s.contains(' ') || s.eq_ignore_ascii_case(self.from))
                {
                    return J::String(self.replace_in_name(&s));
                }
                if let (Some(f), Some(t)) = (self.from_color, self.to_color) {
                    if s == Self::color_name(f) {
                        self.changed = true;
                        return J::String(Self::color_name(t).to_string());
                    }
                    return J::String(s);
                }
                if s == self.from {
                    self.changed = true;
                    return J::String(self.to.to_string());
                }
                J::String(s)
            }
            other => other,
        }
    }

    /// The name of a named behavior with the words its parameters say changed, if they say any:
    /// parameters written in the ability language ("...:{"Subtype":"Zombie"}"), or a word that
    /// ends the name ([`ENDING_IN_A_WORD`]).
    fn in_named_behavior(&mut self, s: &str) -> Option<String> {
        if FOUND_AS_CAST.iter().any(|p| s.starts_with(p)) {
            return None;
        }
        if ENDING_IN_A_WORD.iter().any(|p| s.starts_with(p)) {
            let words = s.strip_suffix("walk").unwrap_or(s);
            let start = words.len().checked_sub(self.from.len())?;
            let word = words.get(start..)?;
            let own = s[..start].ends_with([':', ' ']) && word.eq_ignore_ascii_case(self.from);
            return own.then(|| {
                self.changed = true;
                let lower = word.chars().all(|c| !c.is_uppercase());
                let to = match lower {
                    true => self.to.to_lowercase(),
                    false => self.to.to_string(),
                };
                format!("{}{to}{}", &s[..start], &s[words.len()..])
            });
        }
        let start = s.find(['{', '[', '"'])?;
        let parameters: J = serde_json::from_str(&s[start..]).ok()?;
        let outside = std::mem::take(&mut self.changed);
        let new = self.walk(parameters, None);
        let inside = std::mem::replace(&mut self.changed, outside);
        self.changed |= inside;
        inside.then(|| format!("{}{}", &s[..start], renumber(new, self.from, self.to)))
    }

    fn replace_in_name(&mut self, s: &str) -> String {
        let r = replace_words(s, self.from, self.to);
        if r != s {
            self.changed = true;
        }
        r
    }
}

/// Gives every ability in a rewritten ability tree a new, stable uid.
fn renumber(v: J, from: &str, to: &str) -> J {
    match v {
        J::Object(m) => J::Object(
            m.into_iter()
                .map(|(k, v)| {
                    let nv = match (k.as_str(), &v) {
                        ("uid", J::Number(n)) => {
                            J::Number(derived_uid(n.as_u64().unwrap_or(0), from, to).into())
                        }
                        _ => renumber(v, from, to),
                    };
                    (k, nv)
                })
                .collect(),
        ),
        J::Array(a) => J::Array(a.into_iter().map(|x| renumber(x, from, to)).collect()),
        other => other,
    }
}

fn derived_uid(uid: u64, from: &str, to: &str) -> u64 {
    type Key = (u64, SmolStr, SmolStr);
    static UIDS: OnceLock<Mutex<HashMap<Key, u64>>> = OnceLock::new();
    let m = UIDS.get_or_init(Default::default);
    *m.lock()
        .unwrap()
        .entry((uid, SmolStr::new(from), SmolStr::new(to)))
        .or_insert_with(|| {
            // (The same ability: what's counted for it stays.)
            let new = next_ability_uid();
            crate::ability_origin::changed_text(new, uid);
            new
        })
}

/// The plural of a word a text-changing effect can change ("Elves"; for a color word, a word
/// no text has).
fn plural(word: &str) -> String {
    crate::oracle::render::plural(word)
}

/// Replaces the word `from` with `to` in display text, in the plural too ("Elves") and where
/// it's part of a word ("nonblack", "swampwalk", "islandcycling"), case-insensitively and
/// keeping the case of the first letter.
pub fn replace_words(text: &str, from: &str, to: &str) -> String {
    let (many, new_many) = (plural(from), plural(to));
    if many == from {
        return replace_word(text, from, to);
    }
    replace_word(&replace_word(text, &many, &new_many), from, to)
}

fn replace_word(text: &str, from: &str, to: &str) -> String {
    if from.is_empty() || text.is_empty() {
        return text.to_string();
    }
    let lower = text.to_lowercase();
    let lf = from.to_lowercase();
    if lower.len() != text.len() {
        return text.to_string();
    }
    let ends_a_word = |s: &str| s.chars().next_back().is_none_or(|c| !c.is_alphanumeric());
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(pos) = lower[i..].find(&lf) {
        let start = i + pos;
        let end = start + lf.len();
        let (before, after) = (&lower[..start], &lower[end..]);
        let boundary = (ends_a_word(before) || before.strip_suffix("non").is_some_and(ends_a_word))
            && (after.chars().next().is_none_or(|c| !c.is_alphabetic())
                || after.starts_with("walk")
                || after.starts_with("cycling"));
        out.push_str(&text[i..start]);
        if boundary {
            let upper = text[start..]
                .chars()
                .next()
                .is_some_and(|c| c.is_uppercase());
            if upper {
                let mut cs = to.chars();
                if let Some(f) = cs.next() {
                    out.extend(f.to_uppercase());
                    out.push_str(cs.as_str());
                }
            } else {
                out.push_str(&to.to_lowercase());
            }
        } else {
            out.push_str(&text[start..end]);
        }
        i = end;
    }
    out.push_str(&text[i..]);
    out
}

/// The names `card` has as a nonlegendary creature card, including those of the faces of a
/// multi-faced card (CR 612.7); none for a token.
fn nonlegendary_creature_faces(card: &mtg_data::scryfall::ScryfallCard) -> Vec<String> {
    if !card.is_playable_card() {
        return vec![];
    }
    let of_creature = |f: &mtg_data::scryfall::CardFace| {
        let ty = f.type_line.as_deref().unwrap_or("");
        let ty = ty.split('\u{2014}').next().unwrap_or("");
        ty.split_whitespace().any(|w| w == "Creature")
            && !ty.split_whitespace().any(|w| w == "Legendary")
    };
    let faces = card.faces().into_iter().filter(of_creature);
    faces.map(|f| f.name.to_string()).collect()
}

/// True if `n` is the name of a nonlegendary creature card in the Oracle card reference,
/// including faces of multi-faced cards but not tokens (CR 612.7).
pub fn is_nonlegendary_creature_name(n: &str) -> bool {
    let card = mtg_data::cards().by_name(n);
    card.is_some_and(|c| {
        nonlegendary_creature_faces(c)
            .iter()
            .any(|f| f.eq_ignore_ascii_case(n))
    })
}

/// All names of nonlegendary creature cards (CR 612.7), in lower case.
pub fn nonlegendary_creature_names() -> &'static std::collections::HashSet<String> {
    static NAMES: OnceLock<std::collections::HashSet<String>> = OnceLock::new();
    NAMES.get_or_init(|| {
        let cards = mtg_data::cards().iter();
        let names = cards.flat_map(nonlegendary_creature_faces);
        names.map(|n| n.to_lowercase()).collect()
    })
}

/// Gives an object the full text of a card (CR 612.6): the text representing its name,
/// mana cost, color indicator, type line, rules text, power, and toughness. Its color
/// follows its new mana cost and color indicator (CR 202.2). A card with no mana cost (Dryad
/// Arbor) leaves the object none too, so its mana value is 0 and its colors are only the
/// card's (register `full-text-undefined-mana-cost`).
///
/// The abilities are those of that card, `from`: with the text of another card, even one of the
/// same name, `target` has new instances of them (CR 602.5c, 607.5a; register
/// `full-text-of-another-card-gives-new-abilities`; [`crate::ability_grants::in_text_of`]).
pub fn take_full_text(
    g: &Game,
    c: &mut Characteristics,
    target: ObjectId,
    from: ObjectId,
    granter: Option<ObjectId>,
) {
    let of = &g.obj(from).base;
    c.name = of.name.clone();
    c.all_creature_names = of.all_creature_names;
    c.mana_cost = of.mana_cost.clone();
    c.colors = of.colors;
    c.color_indicator = of.color_indicator;
    c.supertypes = of.supertypes;
    c.card_types = of.card_types;
    c.subtypes = of.subtypes.clone();
    c.abilities = crate::ability_grants::in_text_of(g, target, from, granter, &of.abilities);
    c.rules_text = of.rules_text.clone();
    c.power = of.power;
    c.toughness = of.toughness;
    c.loyalty = of.loyalty;
    c.loyalty_is_x = of.loyalty_is_x;
    c.defense = of.defense;
}

thread_local! {
    /// The objects whose rules texts [`rules_texts`] asks for, and what was found.
    static RULES_TEXTS: std::cell::RefCell<Option<Vec<(ObjectId, Modification)>>> =
        const { std::cell::RefCell::new(None) };
}

/// The rules text each of `objs` has now, as the modification that gives it to another
/// object: with the text changes made to it (Magical Hack, a text box got in an earlier
/// exchange), which apply in layer 3 (CR 613.1c), but without the abilities effects of later
/// layers give or take away, which aren't part of the text (CR 612.3).
fn rules_texts(g: &mut Game, objs: &[ObjectId]) -> Vec<Modification> {
    let in_use = |o: &ObjectId| text_of(&crate::card_parts::values_in_use(g, *o));
    let asked = objs.iter().map(|o| (*o, in_use(o))).collect();
    RULES_TEXTS.with(|t| t.replace(Some(asked)));
    g.compute_characteristics(false);
    let found = RULES_TEXTS.with(|t| t.take()).unwrap_or_default();
    found.into_iter().map(|(_, m)| m).collect()
}

/// Notes the rules texts [`rules_texts`] asks for, as they are once the effects of layer 3
/// have been applied.
pub(crate) fn note_rules_texts(g: &Game, live: &[ObjectId]) {
    RULES_TEXTS.with(|t| {
        for (o, text) in t.borrow_mut().iter_mut().flatten() {
            if live.contains(o) {
                *text = text_of(&g.obj(*o).chars);
            }
        }
    });
}

fn text_of(c: &Characteristics) -> Modification {
    Modification::SetText {
        abilities: c.abilities.clone(),
        text: SmolStr::new(&*c.rules_text),
    }
}

/// "As ~ enters, you may exchange his text box and another creature's" (Deadpool, Trading
/// Card), once applied to an object that's entering: what each of the two gets, of the text
/// boxes as they were then. How that object and those entering with it enter is worked out as
/// if the exchange had happened (CR 614.12, 616.2), though it's carried out only as the object
/// enters ([`settle_exchanges`]).
#[derive(Clone, Debug)]
pub struct TextExchanged {
    pub entering: ObjectId,
    /// Which of its effects as it enters (`EtbInfo::as_enters`) this is.
    pub nth: usize,
    pub parts: Vec<(ObjectId, Vec<Modification>)>,
}

/// Whether `e` exchanges the text boxes of two objects.
fn is_exchange(e: &Effect) -> bool {
    matches!(e, Effect::Modify { mods, .. }
        if mods.iter().any(|m| matches!(m, Modification::ExchangeText)))
}

/// Whether `m`'s object is to exchange text boxes with a creature as it enters.
pub(crate) fn exchanges_text(m: &crate::replacement::MoveEv) -> bool {
    m.etb.as_enters.iter().any(|(_, e)| is_exchange(e))
}

/// The new texts of an exchange of text boxes with another creature that `entering` is to make
/// as it enters (`e`, the `nth` of `EtbInfo::as_enters`), worked out once and noted in
/// `ZoneState::texts_as_they_enter`. `None` if `e` is another effect. The characteristics are
/// those of the permanent as it would exist on the battlefield so far.
pub(crate) fn exchange_as_it_enters(
    g: &mut Game,
    entering: ObjectId,
    nth: usize,
    ctx: &Ctx,
    e: &Effect,
) -> Option<Vec<(ObjectId, Vec<Modification>)>> {
    let Effect::Modify { what, mods, .. } = e else {
        return None;
    };
    if !is_exchange(e) {
        return None;
    }
    let mut noted = g.zones.texts_as_they_enter.iter().flatten();
    if let Some(x) = noted.find(|x| x.entering == entering && x.nth == nth) {
        return Some(x.parts.clone());
    }
    let objs = g.eval_sel_objects(what, ctx);
    let mut parts = exchange_mods(g, &objs, mods).unwrap_or_default();
    if let [(a, _), (b, _)] = parts[..] {
        let from = if a == entering { b } else { a };
        // (Unless that's a text box it gave the other creature itself.)
        let mut noted = g.zones.texts_as_they_enter.iter().flatten();
        let gave = noted.any(|x| x.entering == entering && x.parts.iter().any(|p| p.0 == from));
        for (_, mods) in parts.iter_mut().filter(|p| p.0 == entering && !gave) {
            for m in mods {
                if let Modification::SetText { abilities, .. } = m {
                    of_another(g, entering, from, abilities);
                }
            }
        }
    }
    if let Some(noted) = &mut g.zones.texts_as_they_enter {
        noted.push(TextExchanged {
            entering,
            nth,
            parts: parts.clone(),
        });
    }
    Some(parts)
}

/// The abilities `to` gets with the text box of `from` are other ones than its own, though they
/// may read the same (one Deadpool exchanging with another): its own effect having been applied
/// to its entering (CR 614.5) doesn't keep the one it gets from applying too, as a Clone that
/// enters as a copy of another applies the effect it gains. Cached, so that they're the same
/// each time this is worked out.
fn of_another(g: &Game, to: ObjectId, from: ObjectId, abilities: &mut [Ability]) {
    static CACHE: OnceLock<Mutex<HashMap<(u64, ObjectId), Ability>>> = OnceLock::new();
    let own = &g.obj(to).copiable.abilities;
    for a in abilities {
        if own.iter().any(|x| x.uid == a.uid) {
            let mut others = CACHE.get_or_init(Default::default).lock().unwrap();
            let same = || AbilityDef::with_link(a.kind.clone(), a.text.clone(), a.link);
            let other = others.entry((a.uid, from)).or_insert_with(same).clone();
            *a = other;
        }
    }
}

/// The exchanges `m`'s object is to make as it enters are of the text boxes as they were when
/// its effect was applied, whatever its effects do since: one its new text box gives it can
/// have it enter as a copy of something (Clone's), or take the other creature away before it
/// enters (with Mycoloth's, Deadpool can devour Mycoloth).
pub(crate) fn settle_exchanges(g: &Game, m: &mut crate::replacement::MoveEv) {
    let noted = g.zones.texts_as_they_enter.iter().flatten();
    let noted: Vec<&TextExchanged> = noted.filter(|x| x.entering == m.obj).collect();
    if noted.is_empty() {
        return;
    }
    let effects = std::mem::take(&mut m.etb.as_enters);
    for (n, (c, e)) in effects.into_iter().enumerate() {
        let exchange = noted.iter().find(|x| x.nth == n && is_exchange(&e));
        let (Some(x), Effect::Modify { duration, .. }) = (exchange, &e) else {
            m.etb.as_enters.push((c, e));
            continue;
        };
        for (to, mods) in &x.parts {
            let what = match *to == m.obj {
                true => Sel::This,
                // (If it's still on the battlefield then.)
                false => Sel::All(Filter::and(vec![
                    Filter::Objects(vec![*to]),
                    Filter::InZone(ZoneKind::Battlefield),
                ])),
            };
            let one = Effect::Modify {
                what,
                mods: mods.clone(),
                duration: duration.clone(),
            };
            m.etb.as_enters.push((c.clone(), one));
        }
    }
}

/// "Exchange the text boxes of [two objects]" (CR 612.5): each loses its rules text and
/// gets the rules text the other had as the effect began ("the previous rules text of the
/// other", CR 701.12h; [`rules_texts`]). Returns the per-object modification lists, or
/// `None` if the modifications don't ask for an exchange of two objects.
pub fn exchange_mods(
    g: &mut Game,
    objs: &[crate::types::ObjectId],
    mods: &[Modification],
) -> Option<Vec<(crate::types::ObjectId, Vec<Modification>)>> {
    if !mods.iter().any(|m| matches!(m, Modification::ExchangeText)) || objs.len() != 2 {
        return None;
    }
    let texts = rules_texts(g, objs);
    let rest: Vec<Modification> = mods
        .iter()
        .filter(|m| !matches!(m, Modification::ExchangeText))
        .cloned()
        .collect();
    let mut a = rest.clone();
    a.push(texts[1].clone());
    let mut b = rest;
    b.push(texts[0].clone());
    Some(vec![(objs[0], a), (objs[1], b)])
}

/// "Change the text of [objects] by replacing all instances of one [kind of word] with
/// another": the controller chooses the words as the effect resolves, then a layer 3
/// continuous effect is created (CR 612.1, 613.1c). `exclude_to` lists words the new word
/// can't be ("The new creature type can't be Wall").
pub fn exec_change_text(
    g: &mut Game,
    objs: Vec<crate::types::ObjectId>,
    words: TextWords,
    exclude_to: &[SmolStr],
    duration: &Duration,
    ctx: &Ctx,
) {
    let objs: Vec<_> = objs.into_iter().filter(|o| g.is_live(*o)).collect();
    if objs.is_empty() {
        return;
    }
    let mut options: Vec<String> = Vec::new();
    if matches!(words, TextWords::Color | TextWords::ColorOrBasicLandType) {
        options.extend(Color::ALL.iter().map(|c| c.word().to_string()));
    }
    if matches!(
        words,
        TextWords::BasicLandType | TextWords::ColorOrBasicLandType
    ) {
        options.extend(
            ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                .iter()
                .map(|s| s.to_string()),
        );
    }
    if words == TextWords::CreatureType {
        // Offer the creature types that appear on the objects first.
        for o in &objs {
            for s in &g.obj(*o).chars.subtypes {
                if is_creature_type(s) && !options.contains(&s.to_string()) {
                    options.push(s.to_string());
                }
            }
        }
        for s in &subtype_lists().creature {
            if !options.iter().any(|o| o == s) {
                options.push(s.to_string());
            }
        }
    }
    if options.len() < 2 {
        return;
    }
    let p = ctx.controller;
    let from_i = g.ask_option(p, ctx.source, "Replace which word?", options.clone());
    let from = options[from_i].clone();
    let to_options: Vec<String> = options
        .iter()
        .filter(|w| **w != from && same_kind(w, &from) && !exclude_to.iter().any(|x| x == *w))
        .cloned()
        .collect();
    if to_options.is_empty() {
        return;
    }
    let to_i = g.ask_option(p, ctx.source, "With which word?", to_options.clone());
    let to = to_options[to_i].clone();
    let (from, to) = match (Color::from_word(&from), Color::from_word(&to)) {
        (Some(_), Some(_)) => (from.to_lowercase(), to.to_lowercase()),
        _ => (from, to),
    };
    let id = g.new_effect_id();
    let ts = g.new_timestamp();
    g.effects.push(ContinuousEffect {
        id,
        source: ctx.source,
        controller: ctx.controller,
        timestamp: ts,
        duration: duration.clone(),
        affected: Affected::Objects(objs),
        mods: vec![Modification::ChangeText {
            from: SmolStr::new(from),
            to: SmolStr::new(to),
        }],
        layer1: None,
        created_turn: g.turn.number,
    });
    g.dirty = true;
}
