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
use crate::keywords::KeywordKind;
use crate::object::Characteristics;
use crate::types::*;
use serde::{Deserialize, Serialize};
use serde_json::Value as J;
use smol_str::SmolStr;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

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
    c.abilities = c
        .abilities
        .iter()
        .map(|a| change_ability_text(a, from, to))
        .collect();
    let text = replace_words(&c.rules_text, from, to);
    if text != *c.rules_text {
        c.rules_text = Arc::from(text.as_str());
    }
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
    let result = cache.lock().unwrap().entry(key).or_insert(result).clone();
    if result.uid != a.uid {
        let before = unchanged(a);
        REWORDED
            .originals
            .lock()
            .unwrap()
            .insert(result.uid, before);
    }
    result
}

/// What the abilities text changes made were made from.
#[derive(Default)]
struct Reworded {
    /// By the uid of a changed ability: the uid it had with its text unchanged.
    roots: Mutex<HashMap<u64, u64>>,
    /// The abilities of an object themselves (not those within them), with their text unchanged.
    originals: Mutex<HashMap<u64, Ability>>,
    /// Whether there are any.
    any: AtomicBool,
}

static REWORDED: LazyLock<Reworded> = LazyLock::new(Default::default);

/// The uid of the ability `uid` before text changes: with other words it's still the same
/// ability of its object, for "activate only once each turn" (CR 602.5b) or "this ability
/// triggers only once each turn" (CR 603.2h).
pub fn root_uid(uid: u64) -> u64 {
    if !REWORDED.any.load(Ordering::Acquire) {
        return uid;
    }
    *REWORDED.roots.lock().unwrap().get(&uid).unwrap_or(&uid)
}

/// The ability as it was before text changes.
pub fn unchanged(a: &Ability) -> Ability {
    if !REWORDED.any.load(Ordering::Acquire) {
        return a.clone();
    }
    let originals = REWORDED.originals.lock().unwrap();
    originals.get(&a.uid).unwrap_or(a).clone()
}

/// Rewords a cost to cast a spell that one of its abilities `chars` offers, if text changes
/// changed that ability: the cost has the words it had without them.
pub(crate) fn reword_cost(cost: &mut Cost, chars: &Characteristics) {
    fn cost_of(a: &Ability) -> Option<&Cost> {
        match &a.kind {
            AbilityKind::Keyword(k) => k.cost.as_ref(),
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::CostModifier(m) => match &m.change {
                    CostChange::AlternativeCost(c)
                    | CostChange::AlternativeCostWithFlash(c)
                    | CostChange::FlashForAdditionalCost(c) => Some(c),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        }
    }
    let same = |a: &Cost, b: &Cost| format!("{:?}", a.parts) == format!("{:?}", b.parts);
    for a in &chars.abilities {
        let own = unchanged(a);
        if own.uid == a.uid {
            continue;
        }
        if let (Some(old), Some(new)) = (cost_of(&own), cost_of(a)) {
            if same(old, cost) {
                cost.parts = new.parts.clone();
                return;
            }
        }
    }
}

/// Whether the ability is one of the five that "protection from each color" stands for (CR
/// 702.16h), whose text names no color.
fn is_from_each_color(a: &Ability) -> bool {
    let AbilityKind::Keyword(k) = &a.kind else {
        return false;
    };
    let text = a.text.to_lowercase();
    matches!(k.filter, Some(Filter::Color(_)))
        && ["from each color", "from all colors"]
            .iter()
            .any(|w| text.contains(w))
}

fn rewrite_ability(a: &Ability, from: &str, to: &str) -> Option<Ability> {
    if is_from_each_color(a) {
        return None;
    }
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
        // ("All colors" names none.)
        if set.contains(f) && !Color::ALL.iter().all(|c| set.contains(*c)) {
            set.remove(f);
            set.insert(t);
            self.changed = true;
        }
        set.0 as u64
    }

    fn walk(&mut self, v: J, key: Option<&str>) -> J {
        match v {
            J::Object(m) => {
                if names_no_word(&m) {
                    return J::Object(m);
                }
                let is_token_spec = m.contains_key("subtypes") && m.contains_key("card_types");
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
                        // "instead of white mana" (not "instead of any other color").
                        ("only" | "types" | "spend_as_any_color", J::Array(a)) => {
                            J::Array(self.mana_types(a, &k))
                        }
                        // "with Vampire", written as the types the new word can't be.
                        ("exclude", J::Array(a)) if a.len() > 1 => J::Array(self.all_but_one(a)),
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
                        (_, v) => self.walk(v, Some(k.as_str())),
                    };
                    out.insert(k, nv);
                }
                J::Object(out)
            }
            J::Array(a) => {
                let of_each_color = self.of_each_color(&a, key);
                let one = |(i, x): (usize, J)| match of_each_color.contains(&i) {
                    true => x,
                    false => self.walk(x, key),
                };
                J::Array(a.into_iter().enumerate().map(one).collect())
            }
            J::String(s) => {
                // Display text: replace whole words.
                if matches!(key, Some("text")) {
                    let r = replace_words(&s, self.from, self.to);
                    return J::String(r);
                }
                // The words to choose from ("choose black or red"), and what options are called.
                if let Some("options" | "OneOf" | "AdditionalCostChoice") = key {
                    let r = match s == self.from {
                        true => self.to.to_string(),
                        false => replace_words(&s, self.from, self.to),
                    };
                    self.changed |= r != s;
                    return J::String(r);
                }
                if let Some("Custom" | "name") = key {
                    return J::String(self.custom_name(&s).unwrap_or(s));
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

    /// The name of a custom effect, value or condition with the words it carries replaced: a word
    /// or a filter in JSON after a prefix.
    fn custom_name(&mut self, s: &str) -> Option<String> {
        use crate::kw::landwalk::{BLOCKABLE_AS_THOUGH_NO_LANDWALK, HAS_LANDWALK};
        const WITH_WORDS: [&str; 6] = [
            crate::kw::spell_cost_grammar::PAID_TIMES,
            crate::kw::spell_cost_grammar::TARGETS_PREFIX,
            crate::kw::graveyard_top_n::AMONG_TOP_OF_GRAVEYARD,
            crate::kw::devour::DEVOURED_OF_TYPE,
            BLOCKABLE_AS_THOUGH_NO_LANDWALK,
            HAS_LANDWALK,
        ];
        let new = if let Some(p) = WITH_WORDS.iter().find(|p| s.starts_with(**p)) {
            let words = replace_words(&s[p.len()..], self.from, self.to);
            Some(format!("{p}{words}")).filter(|n| n != s)
        } else if let Some((at, inner)) = json_suffix(s) {
            let before = std::mem::replace(&mut self.changed, false);
            let inner = self.walk(inner, None);
            let changed = std::mem::replace(&mut self.changed, before);
            changed.then(|| format!("{}{inner}", &s[..at]))
        } else {
            let (from, to) = (self.from_color?, self.to_color?);
            with_letters(s, from, to)
        };
        self.changed |= new.is_some();
        new
    }

    /// Which items of a list stand for "each color" together ("protection from each color" is
    /// one ability for each): the same but for the color, once with every one. No color is
    /// named there.
    fn of_each_color(&self, a: &[J], key: Option<&str>) -> Vec<usize> {
        let Some(from) = self.from_color else {
            return Vec::new();
        };
        if a.len() < Color::ALL.len() || !a[0].is_object() && !a[a.len() - 1].is_object() {
            return Vec::new();
        }
        let texts: Vec<String> = a.iter().map(J::to_string).collect();
        let name = |c: Color| format!("\"{}\"", Self::color_name(c));
        let own = name(from);
        let quality = |t: &str| {
            [KeywordKind::Protection, KeywordKind::Hexproof]
                .iter()
                .any(|k| t.contains(&format!("\"{k:?}\"")))
        };
        // ("If that spell was all colors": white and blue and ...)
        let all_colors = |x: &J| key == Some("And") && x.as_object().is_some_and(|m| m.len() == 1);
        let every = |i: &usize| {
            texts[*i].contains(&own)
                && (quality(&texts[*i]) || all_colors(&a[*i]))
                && Color::ALL
                    .iter()
                    .all(|c| texts.contains(&texts[*i].replace(&own, &name(*c))))
        };
        (0..a.len()).filter(every).collect()
    }

    /// The types of mana an effect names, when it names one.
    fn mana_types(&mut self, a: Vec<J>, key: &str) -> Vec<J> {
        let (Some(f), Some(t)) = (self.from_color, self.to_color) else {
            return a.into_iter().map(|x| self.walk(x, Some(key))).collect();
        };
        if a.len() == 1 && a[0].as_str() == Some(letter(f).as_str()) {
            self.changed = true;
            return vec![J::String(letter(t))];
        }
        a.into_iter().map(|x| self.walk(x, Some(key))).collect()
    }

    /// A long list of the words a new word can't be is every word but the one the text names
    /// ("replacing all instances of one creature type with Vampire").
    fn all_but_one(&mut self, a: Vec<J>) -> Vec<J> {
        let has = |w: &str| a.iter().any(|x| x.as_str() == Some(w));
        if self.from_color.is_some() || has(self.from) || !has(self.to) {
            return a;
        }
        self.changed = true;
        a.into_iter()
            .map(|x| match x.as_str() == Some(self.to) {
                true => J::String(self.from.to_string()),
                false => x,
            })
            .collect()
    }

    fn replace_in_name(&mut self, s: &str) -> String {
        let r = replace_words(s, self.from, self.to);
        if r != s {
            self.changed = true;
        }
        r
    }
}

fn letter(c: Color) -> String {
    c.letter().to_string()
}

/// Whether these are the characteristics of a predefined token (CR 111.10), or what a word the
/// rules define means (outlaw, worthy: CR 700.12, 700.16): what the rules say, not the text.
fn names_no_word(m: &serde_json::Map<String, J>) -> bool {
    static DEFINED: LazyLock<Vec<J>> = LazyLock::new(|| {
        let filters = [
            crate::game_terms::outlaw_filter(),
            crate::game_terms::worthy_filter(),
        ];
        let json = filters.iter().map(serde_json::to_value);
        json.filter_map(Result::ok).collect()
    });
    if m.contains_key("card_types") {
        let names = ["name", "scryfall_name"]
            .iter()
            .filter_map(|k| m.get(*k)?.as_str());
        return names
            .into_iter()
            .any(|n| crate::tokens_predefined::predefined(n).is_some());
    }
    m.len() == 1 && DEFINED.iter().any(|d| d.as_object() == Some(m))
}

/// The JSON a custom name ends with, after a colon, and where it starts.
fn json_suffix(s: &str) -> Option<(usize, J)> {
    if !s.contains(['{', '[']) {
        return None;
    }
    let starts = s.match_indices(':').map(|(i, _)| i + 1);
    starts
        .filter(|i| s[*i..].starts_with(['{', '[']))
        .find_map(|i| Some((i, serde_json::from_str(&s[i..]).ok()?)))
}

/// The named custom behavior `s` with the color word `from`, which its name has as a letter,
/// replaced by `to`. `None` if no color word of the text is in it (a mana symbol isn't one).
fn with_letters(s: &str, from: Color, to: Color) -> Option<String> {
    // The colors named after each of these, separated by ":". All five of them are "any
    // color" or "each color".
    const NAMED: [&str; 10] = [
        "you_cast_another_spell_this_turn:",
        "most_common_color:",
        crate::kw::unspent_mana_value::UNSPENT_MANA_OF_TYPE,
        crate::kw::spend_rules::AS_PREFIX,
        crate::mana_abilities::COLORED_ADDED_BECOMES,
        crate::mana_abilities::KEEP_UNSPENT_MANA,
        crate::mana_abilities::UNSPENT_MANA_BECOMES,
        crate::custom::COLOR_WORD_SPENT,
        crate::kw::cost_modifier_values::COLOR_SYMBOLS,
        crate::kw::mana_grammar::CHROMA_GRAVEYARD,
    ];
    let (f, t) = (letter(from), letter(to));
    // "You may spend other mana only as though ...": every type but the one named before.
    if let Some(others) = s.strip_prefix(crate::kw::spend_rules::COLORLESS_PREFIX) {
        return (!others.contains(&f) && others.contains(&t)).then(|| {
            let others = others.replace(&t, &f);
            format!("{}{others}", crate::kw::spend_rules::COLORLESS_PREFIX)
        });
    }
    let prefix = NAMED.iter().find(|p| s.starts_with(**p))?;
    let changed: Vec<String> = s[prefix.len()..]
        .split(':')
        .map(|part| match part.len() < Color::ALL.len() {
            true => part.replace(&f, &t),
            false => part.to_string(),
        })
        .collect();
    let new = format!("{prefix}{}", changed.join(":"));
    (new != s).then_some(new)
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
    let new = *m
        .lock()
        .unwrap()
        .entry((uid, SmolStr::new(from), SmolStr::new(to)))
        .or_insert_with(next_ability_uid);
    let root = root_uid(uid);
    REWORDED.roots.lock().unwrap().insert(new, root);
    REWORDED.any.store(true, Ordering::Release);
    new
}

/// Replaces whole-word occurrences of `from` (case-insensitively, keeping the case of
/// the first letter) in display text.
pub fn replace_words(text: &str, from: &str, to: &str) -> String {
    let lower = text.to_lowercase();
    if from.is_empty() || lower.len() != text.len() {
        return text.to_string();
    }
    let (from, to) = (from.to_lowercase(), to.to_lowercase());
    let is_color = Color::from_word(&from).is_some();
    let forms = [(plural(&from), plural(&to)), (from, to)];
    // "Islandwalk", "mountaincycling": the word followed by what the ability is.
    let ends = |rest: &str| {
        !rest.starts_with(|c: char| c.is_alphabetic())
            || rest.starts_with("walk")
            || rest.starts_with("cycling")
    };
    let begins = |before: &str| {
        let word = before.rsplit(|c: char| !c.is_alphanumeric()).next();
        // ("Nonblack" names black.)
        word == Some("") || is_color && word == Some("non")
    };
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(c) = text[i..].chars().next() {
        let here = |(f, _): &&(String, String)| {
            lower[i..].strip_prefix(f.as_str()).is_some_and(ends) && begins(&lower[..i])
        };
        let Some((f, t)) = forms.iter().find(here) else {
            out.push(c);
            i += c.len_utf8();
            continue;
        };
        let mut new = t.chars();
        match (c.is_uppercase(), new.next()) {
            (true, Some(first)) => out.extend(first.to_uppercase()),
            (false, Some(first)) => out.push(first),
            _ => {}
        }
        out.push_str(new.as_str());
        i += f.len();
    }
    out
}

/// The plural of a word such an effect can change (lowercase).
fn plural(w: &str) -> String {
    const IRREGULAR: [(&str, &str); 9] = [
        ("elf", "elves"),
        ("dwarf", "dwarves"),
        ("wolf", "wolves"),
        ("werewolf", "werewolves"),
        ("mouse", "mice"),
        ("ox", "oxen"),
        ("fungus", "fungi"),
        ("pegasus", "pegasi"),
        ("cyclops", "cyclopes"),
    ];
    let same = crate::oracle::patterns::statics::plural_like_singular(w);
    if same || ["plains", "treefolk"].contains(&w) {
        return w.to_string();
    }
    if let Some((_, p)) = IRREGULAR.iter().find(|(s, _)| *s == w) {
        return p.to_string();
    }
    match w.strip_suffix('y') {
        Some(stem) if !stem.ends_with(['a', 'e', 'o', 'u']) => format!("{stem}ies"),
        _ if ["s", "x", "ch", "sh"].iter().any(|e| w.ends_with(e)) => format!("{w}es"),
        _ => format!("{w}s"),
    }
}

/// True if `n` is the name of a nonlegendary creature card in the Oracle card reference,
/// including faces of multi-faced cards but not tokens (CR 612.7).
pub fn is_nonlegendary_creature_name(n: &str) -> bool {
    let Some(c) = mtg_data::cards().by_name(n) else {
        return false;
    };
    c.is_playable_card()
        && c.faces().iter().any(|f| {
            let ty = f.type_line.as_deref().unwrap_or("");
            let ty = ty.split('\u{2014}').next().unwrap_or("");
            f.name.eq_ignore_ascii_case(n)
                && ty.split_whitespace().any(|w| w == "Creature")
                && !ty.split_whitespace().any(|w| w == "Legendary")
        })
}

/// Gives an object the full text of a card (CR 612.6): the text representing its name,
/// mana cost, color indicator, type line, rules text, power, and toughness. Its color
/// follows its new mana cost and color indicator (CR 202.2). A card with no mana cost (Dryad
/// Arbor) leaves the object none too, so its mana value is 0 and its colors are only the
/// card's (register `full-text-undefined-mana-cost`).
pub fn take_full_text(c: &mut Characteristics, of: &Characteristics) {
    c.name = of.name.clone();
    c.all_creature_names = of.all_creature_names;
    c.mana_cost = of.mana_cost.clone();
    c.colors = of.colors;
    c.color_indicator = of.color_indicator;
    c.supertypes = of.supertypes;
    c.card_types = of.card_types;
    c.subtypes = of.subtypes.clone();
    c.abilities = of.abilities.clone();
    c.rules_text = of.rules_text.clone();
    c.power = of.power;
    c.toughness = of.toughness;
    c.loyalty = of.loyalty;
    c.loyalty_is_x = of.loyalty_is_x;
    c.defense = of.defense;
}

/// The abilities of the text box of `from` as `to` gets them: linked to one another as they
/// were, and to no other ability (CR 607.5), so that they don't see what was paid or chosen for,
/// or exiled with, the ones `to` had or has. A text box that comes back to the object whose it
/// was is as it was there.
fn relinked(
    g: &mut Game,
    abilities: Vec<Ability>,
    from: crate::types::ObjectId,
    to: crate::types::ObjectId,
) -> Vec<Ability> {
    let mut links: HashMap<u16, u16> = HashMap::new();
    let mut out = Vec::with_capacity(abilities.len());
    for a in abilities {
        let link = match links.get(&a.link) {
            Some(l) => *l,
            None => {
                let origin = g.text_box_links.get(&a.link).copied();
                let origin = origin.unwrap_or((from, a.link));
                let new = if origin.0 == to {
                    origin.1
                } else {
                    let l = crate::ability_grants::one_fresh_link(g);
                    g.text_box_links.insert(l, origin);
                    l
                };
                links.insert(a.link, new);
                new
            }
        };
        out.push(with_link(&a, link));
    }
    out
}

/// The same ability with another link.
fn with_link(a: &Ability, link: u16) -> Ability {
    if a.link == link {
        return a.clone();
    }
    let new = AbilityDef::with_link(a.kind.clone(), a.text.clone(), link);
    let root = root_uid(a.uid);
    REWORDED.roots.lock().unwrap().insert(new.uid, root);
    REWORDED.any.store(true, Ordering::Release);
    new
}

/// "Exchange the text boxes of [two objects]" (CR 612.5): each loses its rules text and
/// gets the rules text the other had as the effect began (abilities granted by other
/// effects aren't part of the rules text, CR 612.3; other text changes are). Returns the per-object modification
/// lists, or `None` if the modifications don't ask for an exchange of two objects.
pub fn exchange_mods(
    g: &mut Game,
    objs: &[crate::types::ObjectId],
    mods: &[Modification],
) -> Option<Vec<(crate::types::ObjectId, Vec<Modification>)>> {
    if !mods.iter().any(|m| matches!(m, Modification::ExchangeText)) || objs.len() != 2 {
        return None;
    }
    let texts = crate::layers::rules_texts(g, objs);
    let mut texts: Vec<Modification> = texts
        .into_iter()
        .enumerate()
        .map(|(o, (abilities, text))| Modification::SetText {
            abilities: relinked(g, abilities, objs[o], objs[1 - o]),
            text: SmolStr::new(&*text),
        })
        .collect();
    let rest: Vec<Modification> = mods
        .iter()
        .filter(|m| !matches!(m, Modification::ExchangeText))
        .cloned()
        .collect();
    let mut a = rest.clone();
    a.extend(texts.pop());
    let mut b = rest;
    b.extend(texts.pop());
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
