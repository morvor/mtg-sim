//! Parsing of noun phrases: numbers, object descriptions ("nontoken creature you
//! control"), target phrases ("up to two target creatures"), and player phrases.
//!
//! Functions take a lowercase phrase and return the parsed structure plus the unparsed
//! remainder, so callers can chain them.

use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::types::*;
use smol_str::SmolStr;

/// A filter parsed from a probe phrase "card [qualifiers]" without the probe's own head
/// noun: only the qualifiers are meant ("you control", "of the chosen type"). `Card`
/// would exclude tokens (CR 108.2) and copies of cards that are cast (CR 112.1b), which the
/// qualifiers don't.
pub fn without_probe_card(f: Filter) -> Filter {
    match f {
        Filter::Card => Filter::Any,
        Filter::And(v) => Filter::and(
            v.into_iter()
                .filter(|x| !matches!(x, Filter::Card))
                .collect(),
        ),
        Filter::Or(v) => Filter::Or(v.into_iter().map(without_probe_card).collect()),
        other => other,
    }
}

/// Parses a number word or digits at the start of `s`. Returns (value, rest).
pub fn parse_number(s: &str) -> Option<(Value, &str)> {
    let s = s.trim_start();
    // "twice X", "three times X" (CR 107.3a: X is the value chosen or defined for it).
    for (p, k) in [("twice x", 2), ("three times x", 3)] {
        if let Some(rest) = s.strip_prefix(p) {
            if rest.is_empty() || rest.starts_with(' ') {
                let v = Value::Mul(Box::new(Value::Const(k)), Box::new(Value::X));
                return Some((v, rest.trim_start()));
            }
        }
    }
    // "X plus 3"
    if let Some(r) = s.strip_prefix("x plus ") {
        let (w, rest) = split_word(r);
        if let Ok(n) = w.parse::<i32>() {
            return Some((Value::Sum(vec![Value::X, Value::Const(n)]), rest));
        }
    }
    // "up to one hundred target creatures" (Baldin, Century Herdmaster).
    if let Some(rest) = s.strip_prefix("one hundred") {
        if rest.is_empty() || rest.starts_with(' ') {
            return Some((Value::Const(100), rest.trim_start()));
        }
    }
    let (w, rest) = split_word(s);
    let n = match w {
        "a" | "an" | "one" | "1" => 1,
        "two" | "2" => 2,
        "three" | "3" => 3,
        "four" | "4" => 4,
        "five" | "5" => 5,
        "six" | "6" => 6,
        "seven" | "7" => 7,
        "eight" | "8" => 8,
        "nine" | "9" => 9,
        "ten" | "10" => 10,
        "eleven" | "11" => 11,
        "twelve" | "12" => 12,
        "thirteen" | "13" => 13,
        "fourteen" | "14" => 14,
        "fifteen" | "15" => 15,
        "twenty" | "20" => 20,
        "thirty" => 30,
        "fifty" | "50" => 50,
        "x" => return Some((Value::X, rest)),
        // "mills twice X cards", "exile up to twice X target cards".
        "twice" => {
            let (w2, rest2) = split_word(rest);
            if w2 != "x" {
                return None;
            }
            return Some((
                Value::Mul(Box::new(Value::Const(2)), Box::new(Value::X)),
                rest2,
            ));
        }
        other => {
            // "2ˣ": a number raised to the power of X (Mathemagics).
            if let Some(n) = other.strip_suffix('ˣ').and_then(|b| b.parse::<i32>().ok()) {
                let v = Value::Pow(Box::new(Value::Const(n)), Box::new(Value::X));
                return Some((v, rest));
            }
            if let Ok(n) = other.parse::<i32>() {
                n
            } else if let Some(n) = hyphenated_number(other) {
                n
            } else {
                return None;
            }
        }
    };
    Some((Value::Const(n), rest))
}

/// "twenty-five", "forty-two" (CR 107.1).
fn hyphenated_number(w: &str) -> Option<i32> {
    let (t, o) = w.split_once('-')?;
    let tens = match t {
        "twenty" => 20,
        "thirty" => 30,
        "forty" => 40,
        "fifty" => 50,
        "sixty" => 60,
        "seventy" => 70,
        "eighty" => 80,
        "ninety" => 90,
        _ => return None,
    };
    let ones = [
        "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    ]
    .iter()
    .position(|x| *x == o)? as i32
        + 1;
    Some(tens + ones)
}

/// Splits off the first word.
pub fn split_word(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    match s.find(' ') {
        Some(i) => (&s[..i], &s[i + 1..]),
        None => (s, ""),
    }
}

/// Strips a prefix (case-sensitive; callers lowercase first). Returns the rest.
pub fn strip<'a>(s: &'a str, p: &str) -> Option<&'a str> {
    s.trim_start().strip_prefix(p).map(|r| r.trim_start())
}

fn singular(w: &str) -> String {
    let w = w.trim_end_matches(',');
    if let Some(t) = CardType::from_word(w) {
        return t.word().to_string();
    }
    for (pl, sg) in [
        ("sorceries", "sorcery"),
        ("elves", "elf"),
        ("dwarves", "dwarf"),
        ("wolves", "wolf"),
        ("werewolves", "werewolf"),
        ("fungi", "fungus"),
        ("mercenaries", "mercenary"),
        ("allies", "ally"),
        ("faeries", "faerie"),
        ("zombies", "zombie"),
        ("goblins", "goblin"),
        ("equipment", "equipment"),
        ("auras", "aura"),
        ("permanents", "permanent"),
        ("spells", "spell"),
        ("cards", "card"),
        ("tokens", "token"),
    ] {
        if w == pl {
            return sg.to_string();
        }
    }
    if let Some(stem) = w.strip_suffix("ies") {
        return format!("{stem}y");
    }
    if w.ends_with("ses") || w.ends_with("xes") || w.ends_with("ches") || w.ends_with("shes") {
        return w[..w.len() - 2].to_string();
    }
    if let Some(stem) = w.strip_suffix('s') {
        if !stem.ends_with('s') {
            return stem.to_string();
        }
    }
    w.to_string()
}

/// A noun whose plural is spelled like its singular ("Equipment", "Spacecraft").
fn invariant_plural(w: &str) -> bool {
    matches!(w, "equipment" | "spacecraft")
}

/// A two-word subtype at the start of `s` ("Time Lord", "Time Lords", CR 205.3m), as one
/// word, and the rest.
fn two_word_subtype(s: &str) -> Option<(&str, &str)> {
    let s = s.trim_start();
    let (a, r) = split_word(s);
    let (b, rest) = split_word(r);
    if a.ends_with(',') || b.is_empty() {
        return None;
    }
    let two = &s[..a.len() + 1 + b.len()];
    subtype_word(two.trim_end_matches(','))?;
    Some((two, rest))
}

/// Recognizes a subtype word (any case/plural) and returns its canonical form.
pub fn subtype_word(w: &str) -> Option<Subtype> {
    let lower = w.to_lowercase();
    let sg = singular(&lower);
    // Plurals the general rule gets wrong: "Horses", "Heroes", "Mice", "Pegasi".
    let irregular = match lower.as_str() {
        "mice" => Some("mouse"),
        "oxen" => Some("ox"),
        "pegasi" => Some("pegasus"),
        "cyclopes" => Some("cyclops"),
        _ => None,
    };
    for cand in [
        Some(sg.as_str()),
        lower.strip_suffix('s'),
        lower.strip_suffix("es"),
        irregular,
        // Possessive land types like "Urza's".
        Some(lower.as_str()),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(t) = subtype_from_lowercase(cand) {
            return Some(SmolStr::new(t));
        }
    }
    None
}

/// A single "head" noun: card type, subtype, "permanent", "spell", "card".
pub fn head_noun(w: &str) -> Option<Filter> {
    let sg = singular(w);
    match sg.as_str() {
        "permanent" => return Some(Filter::Permanent),
        "spell" => return Some(Filter::Spell),
        // Tokens and copies aren't cards (CR 108.2, 108.2b).
        "card" => return Some(Filter::Card),
        "token" => return Some(Filter::Token),
        // CR 903.3: "all commanders".
        "commander" => return Some(Filter::Commander),
        // CR 700.12.
        "outlaw" => return Some(crate::game_terms::outlaw_filter()),
        _ => {}
    }
    if let Some(t) = CardType::from_word(&sg) {
        return Some(Filter::Type(t));
    }
    subtype_word(w).map(Filter::Subtype)
}

/// Adjectives preceding the head noun.
pub fn adjective(w: &str) -> Option<Filter> {
    // CR 903.3: "commander creatures you own" (and, alone, the head noun "commander").
    if matches!(w, "commander" | "commanders") {
        return Some(Filter::Commander);
    }
    if let Some(c) = Color::from_word(w) {
        return Some(Filter::Color(c));
    }
    if let Some(rest) = w.strip_prefix("non-").or_else(|| w.strip_prefix("non")) {
        if let Some(c) = Color::from_word(rest) {
            return Some(Filter::not(Filter::Color(c)));
        }
        if let Some(f) = head_noun(rest) {
            return Some(Filter::not(f));
        }
        if let Some(s) = Supertype::from_word(rest) {
            return Some(Filter::not(Filter::Supertype(s)));
        }
        if rest == "token" {
            return Some(Filter::not(Filter::Token));
        }
        // CR 903.3d: "noncommander".
        if rest == "commander" {
            return Some(Filter::not(Filter::Commander));
        }
        // "nonattacking", "nonblocking": not in that combat state.
        if matches!(rest, "attacking" | "blocking") {
            return adjective(rest).map(Filter::not);
        }
    }
    // "1/1 creature": a creature with exactly that power and toughness.
    if let Some((p, t)) = w.split_once('/') {
        if let (Ok(p), Ok(t)) = (p.parse::<i32>(), t.parse::<i32>()) {
            return Some(Filter::and(vec![
                Filter::Power(Cmp::Eq, Box::new(Value::Const(p))),
                Filter::Toughness(Cmp::Eq, Box::new(Value::Const(t))),
            ]));
        }
    }
    if let Some(s) = Supertype::from_word(w) {
        return Some(Filter::Supertype(s));
    }
    Some(match w {
        "colorless" => Filter::Colorless,
        "multicolored" => Filter::Multicolored,
        "monocolored" => Filter::Monocolored,
        "tapped" => Filter::Tapped,
        "untapped" => Filter::Untapped,
        "attacking" => Filter::Attacking,
        "blocking" => Filter::Blocking,
        "blocked" => Filter::Blocked,
        "unblocked" => Filter::Unblocked,
        "token" => Filter::Token,
        "historic" => Filter::Historic,
        "face-down" => Filter::FaceDown,
        // CR 406.3, 708: a face-up permanent or exiled card.
        "face-up" => Filter::not(Filter::FaceDown),
        // CR 712.1.
        "double-faced" => Filter::Custom(crate::kw::dig_filters::DOUBLE_FACED.into()),
        // CR 700.2: "a modal spell".
        "modal" => Filter::Custom(crate::kw::modal_spells::MODAL_SPELL.into()),
        "enchanted" => Filter::Enchanted,
        "equipped" => Filter::Equipped,
        "modified" => Filter::Modified,
        // CR 702.112b.
        "renowned" => Filter::Custom(crate::kw::renown::RENOWNED.into()),
        // CR 702.143c–d: a foretold card in exile.
        "foretold" => Filter::Custom(crate::kw::foretell::FORETOLD_CARD.into()),
        // CR 700.16.
        "worthy" => crate::game_terms::worthy_filter(),
        // CR 701.27h.
        "transformed" => Filter::Custom(crate::transform_rules::TRANSFORMED.into()),
        // A prepared permanent (CR 723.3a); a spell cast as a prepare spell (CR 723.3d).
        "prepared" => Filter::Prepared,
        // CR 701.60b: a suspected permanent.
        "suspected" => Filter::Custom(crate::kwa::suspect_detain::SUSPECTED.into()),
        // CR 701.15: a goaded creature.
        "goaded" => Filter::Custom(crate::kw::combat_limits::GOADED.into()),
        // CR 702.171b: a saddled permanent.
        "saddled" => Filter::Custom(crate::kw::saddle::SADDLED.into()),
        _ => return None,
    })
}

/// Parses an object description like "nontoken creature you control with flying".
/// Returns (filter, plural?, rest).
/// Whether a filter is about cards (has a `Filter::Card` part).
/// "named ~": the card's name, as a name (CR 201.2), not "with the same name as ~". Text
/// that refers to the object it's on by name means only that object (CR 201.5), but "a
/// creature named ~" names other objects by that name: an object with that name, whatever
/// names this object has now (Spy Kit's "all names of nonlegendary creature cards", a
/// copy effect). Falls back to the same name as this object when the card's name isn't
/// known.
pub(crate) fn named_this_card() -> Filter {
    let n = super::card_name();
    if n.is_empty() {
        Filter::SameNameAs(Box::new(Sel::This))
    } else {
        Filter::Named(n.into())
    }
}

fn names_cards(f: &Filter) -> bool {
    match f {
        Filter::Card => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(names_cards),
        _ => false,
    }
}

/// "enchanted creature or enchantment creature", "artifact creature or enchantment
/// creature": two noun phrases with the same head noun joined by "or" name objects either
/// one describes (not "(enchanted creature or enchantment) creature").
fn two_phrases_same_head(s: &str) -> Option<(Filter, bool, &str)> {
    let s = s.trim_start();
    let i = s.find(" or ")?;
    let (left, right) = (&s[..i], &s[i + 4..]);
    let head = left.rsplit(' ').next()?;
    if !left.contains(' ') || head_noun(head).is_none() {
        return None;
    }
    // The second phrase: words before the same head noun ("enchantment creature"), then
    // what qualifies both ("you control").
    let (first, after) = right.split_once(' ')?;
    if first == head || head_noun(first).is_none() && adjective(first).is_none() {
        return None;
    }
    let at = after
        .split(' ')
        .position(|w| w == head)
        .filter(|&k| k <= 2)?;
    let words: Vec<&str> = after.split(' ').collect();
    let np = format!("{first} {}", words[..=at].join(" "));
    let tail = words[at + 1..].join(" ");
    if np.contains(" or ") {
        return None;
    }
    // "a Doctor spell or creature spell with doctor's companion": what the second phrase's
    // objects have ("with ...") is said of them alone, what follows it of both.
    let after_own = tail.strip_prefix("with").and_then(|_| {
        let (second, _, _) = parse_object_phrase(&np)?;
        let (_, r) = parse_stat_suffix(&tail)
            .or_else(|| parse_with_suffix(&tail))
            .or_else(|| {
                super::patterns::filter_suffix_patterns()
                    .iter()
                    .find_map(|p| (p.parse)(&tail, &second))
            })?;
        Some(r.trim_start().to_string())
    });
    let shared = after_own.as_deref().unwrap_or(&tail);
    let (a, b) = (format!("{left} {shared}"), format!("{np} {tail}"));
    let (f1, plural1, rest1) = parse_object_phrase(&a)?;
    let (f2, plural2, rest2) = parse_object_phrase(&b)?;
    if rest1.trim() != rest2.trim() {
        return None;
    }
    let n = rest2.len().min(s.len());
    let rest = &s[s.len() - n..];
    Some((Filter::Or(vec![f1, f2]), plural1 || plural2, rest))
}

/// After "X or": an alternative with adjectives of its own ("noncreature spell", "nonblack
/// creature", "tapped creature"), as a complete noun phrase ending in its head noun (what
/// follows, "you control", describes both alternatives). Returns its filter, plural, the
/// rest, and its head noun.
fn adjective_alternative(r: &str) -> Option<(Filter, bool, &str, &str)> {
    let first = split_word(r).0;
    if first.ends_with(',')
        || head_noun(first).is_some()
        || adjective(first).is_none()
        || matches!(first, "token" | "tokens" | "commander" | "commanders")
    {
        return None;
    }
    let (f, plural, rest) = parse_object_phrase(r)?;
    let consumed = r[..r.len() - rest.len()].trim_end();
    let noun = consumed.rsplit(' ').next()?;
    if head_noun(noun).is_none() {
        // "each artifact or non-Aura enchantment you control": who controls them is
        // said of both alternatives, so the alternative ends with its noun.
        let words: Vec<&str> = consumed.split(' ').collect();
        let k = words.iter().position(|w| head_noun(w).is_some())?;
        let prefix_len = words[..=k].join(" ").len();
        let after = r.get(prefix_len..)?;
        let shared = [
            "you control",
            "you don't control",
            "an opponent controls",
            "your opponents control",
        ];
        if !shared.iter().any(|p| after.trim_start().starts_with(p)) {
            return None;
        }
        if r[..prefix_len].contains(" or ") || r[..prefix_len].contains(',') {
            return None;
        }
        let (f2, pl2, rest2) = parse_object_phrase(&r[..prefix_len])?;
        if !rest2.trim().is_empty() {
            return None;
        }
        return Some((f2, pl2, after, words[k]));
    }
    if consumed.contains(" or ") || consumed.contains(',') {
        return None;
    }
    Some((f, plural, rest, noun))
}

/// Makes the phrase so far ("Hero", "nontoken land") one alternative and `alt` the other.
/// The adjectives before the first alternative are its own; a narrowing head noun ending
/// the second ("spell", "card", "permanent") narrows the first's pending heads too
/// ("Hero or noncreature spell": a Hero spell or a noncreature spell).
fn own_alternative(
    parts: &mut Vec<Filter>,
    heads: &mut Vec<Filter>,
    group_start: usize,
    alt: Filter,
    noun: &str,
) {
    let narrowing = match noun {
        "spell" | "spells" | "card" | "cards" | "permanent" | "permanents" => head_noun(noun),
        _ => None,
    };
    let pending: Vec<Filter> = heads.drain(group_start.min(heads.len())..).collect();
    // Only card types and subtypes are narrowed ("spell or nonland permanent" is a spell
    // or a nonland permanent).
    let narrowing = narrowing.filter(|_| {
        pending
            .iter()
            .all(|h| matches!(h, Filter::Type(_) | Filter::Subtype(_)))
    });
    let pending = match pending.len() {
        0 => None,
        1 => pending.into_iter().next(),
        _ => Some(Filter::Or(pending)),
    }
    .map(|p| match &narrowing {
        Some(n) => Filter::and(vec![p, n.clone()]),
        None => p,
    });
    let mut first: Vec<Filter> = parts
        .iter()
        .filter(|p| !matches!(p, Filter::Other))
        .cloned()
        .collect();
    parts.retain(|p| matches!(p, Filter::Other));
    let mut done: Vec<Filter> = std::mem::take(heads);
    done.extend(pending);
    first.push(if done.len() == 1 {
        done.pop().unwrap()
    } else {
        Filter::Or(done)
    });
    heads.push(Filter::and(first));
    heads.push(alt);
}

/// "basic, Sphere, or Locus land card", "the basic, Sphere, and Locus lands you
/// control": a list of alternatives whose first item is an adjective (a supertype) and the
/// others subtypes, sharing the noun after the last item. Each item is an alternative.
fn adjective_first_in_list(s: &str) -> Option<(Filter, bool, &str)> {
    let s = s.trim_start();
    let (w, r) = split_word(s);
    let adj = w.strip_suffix(',')?;
    if !matches!(adjective(adj)?, Filter::Supertype(_)) {
        return None;
    }
    let first_of_rest = split_word(r).0.trim_end_matches(',');
    if !matches!(head_noun(first_of_rest), Some(Filter::Subtype(_))) {
        return None;
    }
    let (f_rest, plural, rest) = parse_object_phrase(r)?;
    let consumed = r[..r.len() - rest.len()].trim_end();
    // The last item ("Locus land card") and the noun all items share ("land card").
    let last = [" or ", " and ", " and/or "]
        .iter()
        .filter_map(|sep| consumed.rfind(sep).map(|i| &consumed[i + sep.len()..]))
        .min_by_key(|x| x.len())?;
    let shared = split_word(last).1.trim();
    if shared.is_empty() {
        return None;
    }
    let phrase = format!("{adj} {shared}");
    let (f_adj, _, rest2) = parse_object_phrase(&phrase)?;
    if !rest2.trim().is_empty() {
        return None;
    }
    Some((Filter::Or(vec![f_adj, f_rest]), plural, rest))
}

/// "Adventure instant or sorcery spell": a spell type (CR 205.3k) before a list of the card
/// types it goes with describes each of them (not "(Adventure instant) or sorcery spell").
fn spell_type_before_types(s: &str) -> Option<(Filter, bool, &str)> {
    let s = s.trim_start();
    let (w, rest) = split_word(s);
    let (next, after) = split_word(rest);
    if !matches!(next, "instant" | "sorcery") || !matches!(split_word(after).0, "or" | "and/or") {
        return None;
    }
    let st @ Filter::Subtype(_) = head_noun(w)? else {
        return None;
    };
    if !matches!(&st, Filter::Subtype(n) if subtype_kind(n) == Some(SubtypeKind::Spell)) {
        return None;
    }
    let (f, plural, r) = parse_object_phrase(rest)?;
    Some((Filter::and(vec![st, f]), plural, r))
}

/// "enchanted creature", "equipped creature", "enchanted artifact" (the whole phrase,
/// without an article): the permanent this one is attached to (CR 301.5f, 303.4m), not
/// any permanent an Aura or Equipment is attached to ("an equipped creature").
pub fn attached_object(s: &str) -> Option<Filter> {
    let noun = s
        .strip_prefix("enchanted ")
        .or_else(|| s.strip_prefix("equipped "))?;
    let (_, plural, tail) = parse_object_phrase(noun)?;
    (!plural && end(tail).is_empty()).then_some(Filter::AttachedToSource)
}

pub fn parse_object_phrase(s: &str) -> Option<(Filter, bool, &str)> {
    if let Some(r) = spell_type_before_types(s) {
        return Some(r);
    }
    if let Some(r) = two_phrases_same_head(s) {
        return Some(r);
    }
    if let Some(r) = adjective_first_in_list(s) {
        return Some(r);
    }
    // "legendary or Rat card", "instant, sorcery, and/or Tamiyo planeswalker cards".
    if let Some(r) = super::patterns::filter_qualities::listed_kinds(s) {
        return Some(r);
    }
    let mut s = s.trim_start();
    let mut parts: Vec<Filter> = Vec::new();
    // "another"/"other"
    if let Some(r) = strip(s, "another ") {
        parts.push(Filter::Other);
        s = r;
    } else if let Some(r) = strip(s, "other ") {
        parts.push(Filter::Other);
        s = r;
    }
    // Adjectives. Space- and comma-separated adjectives are conjunctive ("nonartifact,
    // nonblack creature"); a list joined by "or" is disjunctive ("attacking or blocking
    // creature", "red, white, or black creature").
    let is_adj = |w: &str| {
        let w2 = w.trim_end_matches(',');
        !w2.is_empty()
            && (head_noun(w2).is_none() || matches!(w2, "token" | "tokens"))
            && adjective(w2).is_some()
    };
    let mut items: Vec<Vec<Filter>> = vec![vec![]];
    let mut disjunctive = false;
    let mut last_adjective = "";
    loop {
        let (w, rest) = split_word(s);
        let w2 = w.trim_end_matches(',');
        if w2.is_empty() {
            break;
        }
        if matches!(w2, "or" | "and/or") && items.iter().any(|v| !v.is_empty()) {
            // Only an adjective list continues after "or".
            if !is_adj(split_word(rest).0) {
                break;
            }
            disjunctive = true;
            if !items.last().unwrap().is_empty() {
                items.push(vec![]);
            }
            s = rest;
            continue;
        }
        // Stop if this word is a head noun (but "token" can be either).
        if !is_adj(w) {
            break;
        }
        items.last_mut().unwrap().push(adjective(w2).unwrap());
        last_adjective = w2;
        s = rest;
        if w.ends_with(',') {
            let next = split_word(rest).0;
            if is_adj(next) || matches!(next, "or" | "and/or") {
                items.push(vec![]);
            }
        }
    }
    items.retain(|v| !v.is_empty());
    if disjunctive && items.len() > 1 {
        // "blue or black noncreature permanent": adjectives after the last alternative
        // describe them all.
        if let Some(last) = items.last_mut().filter(|v| v.len() > 1) {
            let shared = last.split_off(1);
            parts.extend(shared);
        }
        parts.push(Filter::Or(
            items.into_iter().map(Filter::and).collect::<Vec<_>>(),
        ));
    } else {
        parts.extend(items.into_iter().flatten());
    }
    // Head nouns joined by "or", "and/or", commas.
    let mut heads: Vec<Filter> = Vec::new();
    // Start of the heads joined since the last narrowing noun ("instant or sorcery"
    // before "spell").
    let mut group_start = 0;
    let mut plural = false;
    let mut head_subtypes_only = true;
    // The heads are a comma list ("artifact, enchantment, or creature").
    let mut comma_list = false;
    loop {
        let (w, rest) = two_word_subtype(s).unwrap_or_else(|| split_word(s));
        let w2 = w.trim_end_matches(',');
        let Some(f) = head_noun(w2) else { break };
        if w.ends_with(',') {
            comma_list = true;
        }
        if !matches!(f, Filter::Subtype(_)) {
            head_subtypes_only = false;
        }
        if (w2.ends_with('s') && singular(w2) != w2) || matches!(w2, "mice" | "pegasi" | "oxen") {
            plural = true;
        }
        heads.push(f);
        s = rest;
        // Continue after "or", "and/or", "and", or comma lists.
        let t = s.trim_start();
        if let Some(r) = t.strip_prefix("or ").or_else(|| t.strip_prefix("and/or ")) {
            // (Not the last item of a comma list, which `object_alternatives` reads.)
            if let Some((alt, pl, rest, noun)) =
                adjective_alternative(r).filter(|_| !w.ends_with(','))
            {
                // "Hero or noncreature spell", "land or nonblack creature": the
                // alternative has adjectives of its own.
                own_alternative(&mut parts, &mut heads, group_start, alt, noun);
                plural |= pl;
                s = rest;
                break;
            }
            s = r;
            continue;
        }
        if w.ends_with(',') {
            if let Some(r) = t.strip_prefix("or ").or_else(|| t.strip_prefix("and/or ")) {
                s = r;
            } else if let Some(r) = t.strip_prefix("and ") {
                // "artifacts, creatures, and lands" (a plural list names a union), "each
                // artifact, creature, and enchantment" (card types).
                let next = head_noun(split_word(r).0.trim_end_matches(','));
                let types = matches!(heads.last(), Some(Filter::Type(_)))
                    && matches!(next, Some(Filter::Type(_)));
                // "each Scout, Pirate, and Rogue you control": a list of subtypes names
                // objects with any of them.
                let subtypes = matches!(heads.last(), Some(Filter::Subtype(_)))
                    && matches!(next, Some(Filter::Subtype(_)));
                if (plural && next.is_some()) || types || subtypes {
                    s = r;
                }
            }
            continue;
        }
        // "artifacts and enchantments": plural nouns joined by "and" name a union (also
        // a noun whose plural is the same word: "creatures and Spacecraft", "Auras and
        // Equipment").
        if plural {
            if let Some(r) = t.strip_prefix("and ") {
                let nw = split_word(r).0.trim_end_matches(',');
                if (nw.ends_with('s') || invariant_plural(nw)) && head_noun(nw).is_some() {
                    s = r;
                    continue;
                }
            }
        }
        // "each creature and planeswalker", "all artifact and creature cards": card types
        // joined by "and" name objects with either type.
        if let Some(r) = t.strip_prefix("and ") {
            let nw = split_word(r).0.trim_end_matches(',');
            if matches!(heads.last(), Some(Filter::Type(_)))
                && matches!(head_noun(nw), Some(Filter::Type(_)))
            {
                s = r;
                continue;
            }
            // "Aura and Equipment spells", "Equipment and Vehicle spells": subtypes joined
            // by "and" before a plural noun that narrows them name objects with either.
            let after = split_word(split_word(r).1).0;
            if matches!(heads.last(), Some(Filter::Subtype(_) | Filter::Type(_)))
                && matches!(head_noun(nw), Some(Filter::Subtype(_)))
                && matches!(after, "spells" | "cards" | "permanents")
            {
                s = r;
                continue;
            }
        }
        // "creature card", "artifact spell", "Elf creature": a following head noun narrows.
        let (nw, nrest) = split_word(s);
        let nw2 = nw.trim_end_matches(',');
        // "Mercenary permanent card": "permanent card" narrows as one noun (CR 110.4a-b).
        let (nw2, nrest, perm_card) = match (nw2, split_word(nrest)) {
            ("permanent", (w, r)) if matches!(w.trim_end_matches(','), "card" | "cards") => {
                (w.trim_end_matches(','), r, true)
            }
            _ => (nw2, nrest, false),
        };
        if let Some(nf) = head_noun(nw2) {
            let nf = if perm_card {
                Filter::and(vec![Filter::PermanentCard, nf])
            } else {
                nf
            };
            // The noun narrows every head joined since the last narrowing: "instant or
            // sorcery spell", "artifact and enchantment cards".
            let group: Vec<Filter> = heads
                .drain(group_start..)
                .map(|last| match (last, &nf) {
                    // "permanent card" / "permanent spell" (CR 110.4a-b): not on the
                    // battlefield, but with a permanent card type.
                    (Filter::Permanent, Filter::Card | Filter::Spell | Filter::Any) => {
                        Filter::PermanentCard
                    }
                    (last, _) => last,
                })
                .collect();
            if nw2.ends_with('s') && singular(nw2) != nw2 {
                plural = true;
            }
            // "Saga or enchantment creature", "Vehicle or artifact creature": a subtype
            // that isn't a creature type isn't narrowed by "creature" (no Saga is a
            // creature); it is an alternative of its own. One right before "creature"
            // is: "Officers, Pilots, and Spacecraft creatures" are Spacecraft that are
            // creatures (a Spacecraft not yet one isn't among them).
            let foreign_type =
                |h: &Filter| matches!(h, Filter::Subtype(st) if !is_creature_type(st));
            let (foreign, group): (Vec<Filter>, Vec<Filter>) =
                if matches!(nf, Filter::Type(CardType::Creature))
                    && group.len() > 1
                    && !group.last().is_some_and(foreign_type)
                {
                    group.into_iter().partition(foreign_type)
                } else {
                    (vec![], group)
                };
            let (foreign, group) = if group.is_empty() {
                (vec![], foreign)
            } else {
                (foreign, group)
            };
            heads.extend(foreign);
            let joined = if group.len() == 1 {
                group.into_iter().next().unwrap()
            } else {
                Filter::Or(group)
            };
            let subtype_pair = matches!(nf, Filter::Subtype(_));
            heads.push(Filter::and(vec![joined, nf]));
            group_start = heads.len();
            s = nrest;
            // "Goblin Warrior creatures", "Eldrazi Spawn creatures": two subtypes, then a
            // card type.
            if subtype_pair {
                let (tw, trest) = split_word(s);
                let tw2 = tw.trim_end_matches(',');
                if let Some(tf @ Filter::Type(_)) = head_noun(tw2) {
                    if tw2.ends_with('s') && singular(tw2) != tw2 {
                        plural = true;
                    }
                    let last = heads.pop().unwrap();
                    heads.push(Filter::and(vec![last, tf]));
                    group_start = heads.len();
                    s = trest;
                }
            }
            // "Dragon creature cards": a subtype narrowed by a card type, then by "card".
            let mut ends_in_card = matches!(nw2, "card" | "cards");
            let (cw, crest) = split_word(s);
            let cw2 = cw.trim_end_matches(',');
            if matches!(cw2, "card" | "cards")
                && matches!(heads.last(), Some(Filter::And(v)) if v.len() == 2
                    // "Dragon creature card", "artifact creature card", "Klingon or Warrior
                    // creature card" (the type goes with every subtype of the list).
                    && (matches!(v[0], Filter::Subtype(_) | Filter::Type(_))
                        || matches!(&v[0], Filter::Or(o)
                            if o.iter().all(|x| matches!(x, Filter::Subtype(_)))))
                    && matches!(v[1], Filter::Type(_)))
            {
                if cw2 == "cards" {
                    plural = true;
                }
                let last = heads.pop().unwrap();
                heads.push(Filter::and(vec![last, Filter::Card]));
                group_start = heads.len();
                s = crest;
                ends_in_card = true;
            }
            // allow "creature card or artifact card", "artifact creature and/or Vehicle"
            let t = s.trim_start();
            if let Some(r) = t.strip_prefix("or ").or_else(|| t.strip_prefix("and/or ")) {
                if let Some((alt, pl, rest, noun)) = adjective_alternative(r) {
                    // "artifact card or noncreature permanent card".
                    own_alternative(&mut parts, &mut heads, group_start, alt, noun);
                    plural |= pl;
                    s = rest;
                    break;
                }
                // "basic land card or Gate card": adjectives before a complete "... card"
                // phrase describe only that phrase, not the alternative after "or" (but
                // "nontoken artifact creature or Vehicle" is one description).
                if ends_in_card && parts.iter().any(|p| !matches!(p, Filter::Other)) {
                    let adjs: Vec<Filter> = parts
                        .iter()
                        .filter(|p| !matches!(p, Filter::Other))
                        .cloned()
                        .collect();
                    parts.retain(|p| matches!(p, Filter::Other));
                    for h in heads.iter_mut() {
                        let mut v = adjs.clone();
                        v.push(h.clone());
                        *h = Filter::and(v);
                    }
                }
                s = r;
                continue;
            }
        }
        break;
    }
    // "a token", "tokens you control": "token" was the head noun after all.
    if heads.is_empty() && !disjunctive && matches!(last_adjective, "token" | "tokens") {
        parts.pop();
        heads.push(Filter::Token);
        plural = last_adjective == "tokens";
    }
    // "target commander", "commanders you control" (CR 903.3): "commander" was the head
    // noun; "commander creatures" uses it as an adjective.
    if heads.is_empty() && !disjunctive && matches!(last_adjective, "commander" | "commanders") {
        parts.pop();
        heads.push(Filter::Commander);
        plural = last_adjective == "commanders";
    }
    if heads.is_empty() {
        return None;
    }
    let _ = head_subtypes_only;
    // "Assassin card or card with freerunning", "host card or card with augment": a bare
    // "card" alternative would name every card, so the "with ..." qualifier after it
    // describes that alternative alone.
    if heads.len() > 1 && matches!(heads.last(), Some(Filter::Card)) {
        let t = s.trim_start();
        if t.starts_with("with") {
            if let Some((f, r)) = parse_stat_suffix(t).or_else(|| parse_with_suffix(t)) {
                let last = heads.pop().unwrap();
                heads.push(Filter::and(vec![last, f]));
                s = r;
            }
        }
    } else if heads.len() > 1 && comma_list {
        // "target artifact, enchantment, or creature with flying", "artifact, enchantment,
        // or creature with power 4 or greater": an ability or a power/toughness after a
        // comma list describes its last item only (the others don't have one). Other
        // qualifiers ("with mana value 3 or less", "you control") describe them all.
        let t = s.trim_start();
        let keyword = |f: &Filter| match f {
            Filter::HasKeyword(_) => true,
            Filter::Not(x) => matches!(**x, Filter::HasKeyword(_)),
            _ => false,
        };
        let last_only = parse_with_suffix(t)
            .filter(|(f, _)| keyword(f))
            .or_else(|| {
                parse_stat_suffix(t).filter(|(f, _)| {
                    matches!(
                        f,
                        Filter::Power(..) | Filter::Toughness(..) | Filter::PowerVsBase(_)
                    )
                })
            });
        if let Some((f, r)) = last_only {
            let last = heads.pop().unwrap();
            heads.push(Filter::and(vec![last, f]));
            s = r;
        }
    }
    let head = if heads.len() == 1 {
        heads.pop().unwrap()
    } else {
        Filter::Or(heads)
    };
    parts.push(head);
    // Suffixes.
    loop {
        let t = s.trim_start();
        let (f, rest) = if let Some(r) = t.strip_prefix("you control but don't own") {
            (
                Filter::and(vec![
                    Filter::ControlledBy(PlayerRel::You),
                    Filter::not(Filter::OwnedBy(PlayerRel::You)),
                ]),
                r,
            )
        } else if let Some(r) = t.strip_prefix("you neither own nor control") {
            // "target permanent you neither own nor control" (Conjured Currency).
            (
                Filter::and(vec![
                    Filter::ControlledBy(PlayerRel::NotYou),
                    Filter::not(Filter::OwnedBy(PlayerRel::You)),
                ]),
                r,
            )
        } else if let Some(r) = t
            .strip_prefix("you own or control")
            .or_else(|| t.strip_prefix("you control or own"))
        {
            // "target permanent you own or control" (Telim'Tor's Edict).
            (
                Filter::Or(vec![
                    Filter::OwnedBy(PlayerRel::You),
                    Filter::ControlledBy(PlayerRel::You),
                ]),
                r,
            )
        } else if let Some(r) = t.strip_prefix("you control") {
            (Filter::ControlledBy(PlayerRel::You), r)
        } else if let Some(r) = t.strip_prefix("not named ~") {
            // "a legendary permanent card not named ~" (Staff of Eden, Vault's Key).
            (Filter::not(named_this_card()), r)
        } else if let Some(r) = t
            .strip_prefix("named ~")
            .filter(|_| !parts.iter().any(names_cards))
        {
            // "each creature you control named ~" (Gary Clone). ("card named ~" is the
            // card's printed name, see `card_flow_search`.)
            (named_this_card(), r)
        } else if let Some(r) = t.strip_prefix("with the same name as ~") {
            // "target creature with the same name as this creature" (Evil Twin, CR 201.2a).
            (Filter::SameNameAs(Box::new(Sel::This)), r)
        } else if let Some(r) = t.strip_prefix("your team controls") {
            // CR 102.4: "your team" means "you and/or your teammates".
            (
                Filter::Or(vec![
                    Filter::ControlledBy(PlayerRel::You),
                    Filter::ControlledBy(PlayerRel::Teammate),
                ]),
                r,
            )
        } else if let Some(r) = t.strip_prefix("you don't control") {
            (Filter::ControlledBy(PlayerRel::NotYou), r)
        } else if let Some(r) = t
            .strip_prefix("an opponent controls")
            .or_else(|| t.strip_prefix("your opponents control"))
        {
            (Filter::ControlledBy(PlayerRel::Opponent), r)
        } else if let Some(r) = t.strip_prefix("the triggering player controls") {
            // Internal form of "that player controls" inside a trigger whose player is
            // the triggering player (see `triggers_effects::that_player_controls`).
            (Filter::ControlledBy(PlayerRel::TriggerPlayer), r)
        } else if let Some(r) = t.strip_prefix("the iterated player controls") {
            // Internal form of "that player controls" after "for each opponent," (see
            // `patterns::per_player_targets`).
            (Filter::ControlledBy(PlayerRel::Iterated), r)
        } else if let Some(r) = t.strip_prefix("you don't own") {
            (Filter::not(Filter::OwnedBy(PlayerRel::You)), r)
        } else if let Some(r) = t.strip_prefix("the referenced player owns") {
            // Internal form of "that player owns" (see `patterns::filter_qualities`).
            (
                Filter::OwnedByPlayer(Box::new(PlayerRef::Var(
                    crate::oracle::patterns::filter_qualities::REFERENCED_PLAYER,
                ))),
                r,
            )
        } else if let Some(r) = t.strip_prefix("you own") {
            (Filter::OwnedBy(PlayerRel::You), r)
        } else if let Some(r) = t.strip_prefix("an opponent owns") {
            (Filter::OwnedBy(PlayerRel::Opponent), r)
        } else if let Some(r) = t
            .strip_prefix("in your graveyard")
            .or_else(|| t.strip_prefix("from your graveyard"))
        {
            (
                Filter::and(vec![
                    Filter::InZone(ZoneKind::Graveyard),
                    Filter::OwnedBy(PlayerRel::You),
                ]),
                r,
            )
        } else if let Some(r) = t
            .strip_prefix("in a graveyard")
            .or_else(|| t.strip_prefix("from a graveyard"))
            .or_else(|| t.strip_prefix("from graveyards"))
            .or_else(|| t.strip_prefix("in graveyards"))
        {
            (Filter::InZone(ZoneKind::Graveyard), r)
        } else if let Some(r) = t
            .strip_prefix("in defending player's graveyard")
            .or_else(|| t.strip_prefix("from defending player's graveyard"))
        {
            (
                Filter::and(vec![
                    Filter::InZone(ZoneKind::Graveyard),
                    Filter::OwnedBy(PlayerRel::Defending),
                ]),
                r,
            )
        } else if let Some(r) = t
            .strip_prefix("from the iterated player's graveyard")
            .or_else(|| t.strip_prefix("in the iterated player's graveyard"))
        {
            // Internal form of "from that player's graveyard" after "for each opponent,"
            // (see `patterns::per_player_targets`).
            (
                Filter::and(vec![
                    Filter::InZone(ZoneKind::Graveyard),
                    Filter::OwnedBy(PlayerRel::Iterated),
                ]),
                r,
            )
        } else if let Some(r) = t.strip_prefix("from the triggering player's graveyard") {
            // Internal form of "from that player's graveyard" inside a trigger whose
            // player is the triggering player (`triggers_effects::that_player_controls`).
            (
                Filter::and(vec![
                    Filter::InZone(ZoneKind::Graveyard),
                    Filter::OwnedBy(PlayerRel::TriggerPlayer),
                ]),
                r,
            )
        } else if let Some(r) = t
            .strip_prefix("in an opponent's graveyard")
            .or_else(|| t.strip_prefix("from an opponent's graveyard"))
        {
            (
                Filter::and(vec![
                    Filter::InZone(ZoneKind::Graveyard),
                    Filter::OwnedBy(PlayerRel::Opponent),
                ]),
                r,
            )
        } else if let Some(r) = t
            .strip_prefix("in your hand")
            .or_else(|| t.strip_prefix("from your hand"))
        {
            (
                Filter::and(vec![
                    Filter::InZone(ZoneKind::Hand),
                    Filter::OwnedBy(PlayerRel::You),
                ]),
                r,
            )
        } else if let Some(r) = t.strip_prefix("with a basic land type") {
            // "a land card with a basic land type" (Nervous Gardener).
            (
                Filter::Or(
                    ["Plains", "Island", "Swamp", "Mountain", "Forest"]
                        .iter()
                        .map(|n| Filter::Subtype((*n).into()))
                        .collect(),
                ),
                r,
            )
        } else if let Some(r) = t.strip_prefix("other than ~") {
            // "each Mount and/or Vehicle you control other than ~" (Spire Mechcycle).
            (Filter::Other, r)
        } else if let Some(r) = t
            .strip_prefix("other than enchanted creature")
            .or_else(|| t.strip_prefix("other than equipped creature"))
        {
            // "target creature you control other than enchanted creature" (Due Diligence).
            (Filter::not(Filter::AttachedToSource), r)
        } else if let Some(r) = t
            .strip_prefix("that's attached to a creature")
            .or_else(|| t.strip_prefix("that are attached to creatures"))
        {
            // "each Aura you control that's attached to a creature" (Sage's Reverie).
            (
                Filter::Custom(crate::kw::attached_to_creature::ATTACHED_TO_A_CREATURE.into()),
                r,
            )
        } else if let Some(r) = t.strip_prefix("that didn't attack this turn") {
            // "untapped creatures that player controls that didn't attack this turn".
            (Filter::not(Filter::AttackedThisTurn), r)
        } else if let Some(r) = t.strip_prefix("that attacked this turn") {
            (Filter::AttackedThisTurn, r)
        } else if let Some(r) = t.strip_prefix("in exile") {
            (Filter::InZone(ZoneKind::Exile), r)
        } else if let Some(r) = t.strip_prefix("on the battlefield") {
            (Filter::InZone(ZoneKind::Battlefield), r)
        } else if let Some((f, r)) = super::patterns::filter_qualities::early_suffix(t) {
            // "without first strike, double strike, or vigilance", "that's an artifact or
            // that has mana value 3 or less" (read before the core's shorter readings).
            (f, r)
        } else if let Some((f @ Filter::Or(_), r)) = t
            .starts_with("with ")
            .then(|| parse_with_suffix(t))
            .flatten()
        {
            // "with flying, deathtouch, and/or lifelink".
            (f, r)
        } else if let Some(r) = t.strip_prefix("with flying") {
            (Filter::HasKeyword(KeywordKind::Flying), r)
        } else if let Some(r) = t.strip_prefix("without flying") {
            (Filter::not(Filter::HasKeyword(KeywordKind::Flying)), r)
        } else if let Some(r) = t.strip_prefix("with defender") {
            (Filter::HasKeyword(KeywordKind::Defender), r)
        } else if let Some(r) = t.strip_prefix("with a +1/+1 counter on it") {
            (
                Filter::HasCounter(Some(crate::types::counters::PLUS1.into())),
                r,
            )
        } else if let Some(r) = t.strip_prefix("with a counter on it") {
            (Filter::HasCounter(None), r)
        } else if let Some((f, r)) = parse_stat_suffix(t) {
            (f, r)
        } else if let Some((f, r)) = parse_with_suffix(t) {
            (f, r)
        } else if let Some((f, r)) = t
            .strip_prefix("that has ")
            .or_else(|| t.strip_prefix("that have "))
            .and_then(|x| {
                // "a spell that has freerunning" (Brotherhood Headquarters): "with [keyword]".
                let with = format!("with {x}");
                let (f, rest) = parse_with_suffix(&with)?;
                let n = rest.len();
                Some((f, &t[t.len() - n..]))
            })
        {
            (f, r)
        } else if let Some(r) = t.strip_prefix("that's attacking that player") {
            // "Whenever you attack a player, target creature that's attacking that player
            // ..." (Ordruun Mentor): the player the trigger is about.
            (
                Filter::Custom(crate::kw::attacking_that_player::ATTACKING_THAT_PLAYER.into()),
                r,
            )
        } else if let Some(r) = t.strip_prefix("that's attacking alone") {
            // CR 506.5: the only creature declared as an attacker.
            (Filter::AttackingAlone, r)
        } else if let Some(r) = t
            .strip_prefix("that's attacking")
            .or_else(|| t.strip_prefix("that is attacking"))
            .filter(|r| !continues_predicate(r))
        {
            (Filter::Attacking, r)
        } else if let Some(r) = t
            .strip_prefix("that's blocking")
            .filter(|r| !continues_predicate(r))
        {
            (Filter::Blocking, r)
        } else if let Some((f, r)) = t.strip_prefix("that's ").and_then(color_list_suffix) {
            // "target creature or planeswalker that's black or red" (Devout Decree).
            (f, r)
        } else if let Some((f, r)) = t.strip_prefix("that's ").and_then(type_list_suffix) {
            // "each creature you control that's an artifact or Human" (Paladin Danse).
            (f, r)
        } else if let Some(r) = t
            .strip_prefix("that was dealt damage this turn")
            .or_else(|| t.strip_prefix("that were dealt damage this turn"))
        {
            (Filter::DealtDamageThisTurn, r)
        } else if let Some(r) = t
            .strip_prefix("that entered the battlefield this turn")
            .or_else(|| t.strip_prefix("that entered this turn"))
        {
            // "target token that entered this turn" (Romana II, Octomancer).
            (Filter::EnteredThisTurn, r)
        } else if let Some(r) = t
            .strip_prefix("that was activated this turn")
            .or_else(|| t.strip_prefix("that were activated this turn"))
        {
            // CR 700.10.
            (
                Filter::Custom(crate::game_terms::ACTIVATED_THIS_TURN.into()),
                r,
            )
        } else if let Some(r) = t.strip_prefix("that crewed it this turn") {
            // CR 702.122c.
            (
                Filter::Custom(crate::kw::crew::CREWED_IT_THIS_TURN.into()),
                r,
            )
        } else if let Some(r) = t.strip_prefix("that saddled it this turn") {
            // CR 702.171c.
            (
                Filter::Custom(crate::kw::saddle::SADDLED_IT_THIS_TURN.into()),
                r,
            )
        } else if let Some(r) = t.strip_prefix("crewed by ~ this turn") {
            (
                Filter::Custom(crate::kw::crew::CREWED_BY_IT_THIS_TURN.into()),
                r,
            )
        } else if let Some(r) = t.strip_prefix("defending player controls") {
            (Filter::ControlledBy(PlayerRel::Defending), r)
        } else if let Some(r) = t.strip_prefix("enchanted player controls") {
            // A Curse's player (CR 303.4).
            (
                Filter::ControlledByPlayer(Box::new(PlayerRef::ControllerOf(Box::new(
                    Sel::AttachedTo,
                )))),
                r,
            )
        } else if let Some(r) = t.strip_prefix("the monarch controls") {
            // CR 726: none while there's no monarch.
            (
                Filter::ControllerMatches(Box::new(PlayerFilter::Monarch)),
                r,
            )
        } else if let Some(r) = t.strip_prefix("blocking or blocked by ~") {
            (
                Filter::Or(vec![Filter::BlockingSource, Filter::BlockedBySource]),
                r,
            )
        } else if let Some(r) = t.strip_prefix("blocking ~") {
            (Filter::BlockingSource, r)
        } else if let Some(r) = t.strip_prefix("blocked by ~") {
            (Filter::BlockedBySource, r)
        } else if let Some((f, r)) = parse_chosen_suffix(t) {
            (f, r)
        } else if let Some((f, r)) = parse_originally_printed_suffix(t) {
            (f, r)
        } else if let Some((f, r)) = parse_inset_suffix(t) {
            (f, r)
        } else if let Some(r) = [
            "that are enchanted by auras you control",
            "that are enchanted by Auras you control",
            "that's enchanted by an aura you control",
            "that's enchanted by an Aura you control",
        ]
        .into_iter()
        .find_map(|p| t.strip_prefix(p))
        {
            // (CR 303.4b) An Aura you control attached to it.
            (
                Filter::Custom(crate::attach::ENCHANTED_BY_YOUR_AURA.into()),
                r,
            )
        } else if let Some((f, r)) = {
            let so_far = Filter::and(parts.clone());
            super::patterns::filter_suffix_patterns()
                .iter()
                .find_map(|p| (p.parse)(t, &so_far))
        } {
            // Qualifiers registered by pattern files (`FilterSuffixPattern`).
            (f, r)
        } else {
            break;
        };
        parts.push(f);
        s = rest;
    }
    let mut f = Filter::and(parts);
    if plural {
        f = super::patterns::filters_relational::counters_on_another(f);
    }
    // "each other creature that shares a color with it": other than "it".
    let f = super::patterns::filters_relational::other_than_referent(f);
    Some((f, plural, s))
}

/// Whether the text after "that's attacking" / "that's blocking" goes on with the
/// predicate ("that's attacking or blocking", "that's attacking you", "that's blocking
/// equipped creature"): read by `patterns::noun_phrase_predicates` and the blocking
/// grammar instead.
fn continues_predicate(r: &str) -> bool {
    let w = r.trim_start().split([' ', ',', '.']).next().unwrap_or("");
    r.starts_with(' ')
        && matches!(
            w,
            "or" | "and/or"
                | "you"
                | "a"
                | "an"
                | "one"
                | "your"
                | "target"
                | "enchanted"
                | "equipped"
                | "it"
        )
}

/// "target player controls" / "target opponent controls" after an object phrase. The
/// phrase parser leaves this suffix unparsed because it introduces a target of its own;
/// callers that can add targets bind it (see `effects::bind_target_player`).
pub fn target_player_controls(s: &str) -> Option<(PlayerFilter, &'static str, &str)> {
    let t = s.trim_start();
    if let Some(r) = t.strip_prefix("target player controls") {
        return Some((PlayerFilter::Any, "target player", r));
    }
    if let Some(r) = t.strip_prefix("target opponent controls") {
        return Some((PlayerFilter::Opponent, "target opponent", r));
    }
    None
}

/// "that has an Adventure" (CR 716.2a), "that has an Omen" (CR 721.2a).
fn parse_inset_suffix(t: &str) -> Option<(Filter, &str)> {
    for (p, name) in [
        ("that has an adventure", crate::adventure::HAS_ADVENTURE),
        ("that have an adventure", crate::adventure::HAS_ADVENTURE),
        ("that has an omen", crate::adventure::HAS_OMEN),
        ("that have an omen", crate::adventure::HAS_OMEN),
    ] {
        if let Some(r) = t.strip_prefix(p) {
            return Some((Filter::Custom(name.into()), r));
        }
    }
    None
}

/// "with a name originally printed in the Arabian Nights expansion" (CR 206.3).
fn parse_originally_printed_suffix(t: &str) -> Option<(Filter, &str)> {
    let r = t.strip_prefix("with a name originally printed in the ")?;
    let (set, rest) = r.split_once(" expansion")?;
    // Only the expansions whose names the Comprehensive Rules list are known (CR 206.3a-c).
    if !crate::names::has_listed_names(set) {
        return None;
    }
    Some((Filter::NameOriginallyPrintedIn(set.trim().into()), rest))
}

/// "black or red", "white, blue, black, or red": a list of colors (any of them) at the
/// start of `t`, and the rest.
fn color_list_suffix(t: &str) -> Option<(Filter, &str)> {
    // The color word at the start of `s`, and the text after it.
    fn color(s: &str) -> Option<(Color, &str)> {
        let n = s
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(s.len());
        Some((Color::from_word(&s[..n])?, &s[n..]))
    }
    let mut colors = Vec::new();
    let mut rest = t;
    loop {
        let (c, r) = color(rest)?;
        colors.push(Filter::Color(c));
        rest = r;
        let next = [", or ", " or ", ", "]
            .iter()
            .find_map(|sep| rest.strip_prefix(sep).filter(|r2| color(r2).is_some()));
        match next {
            Some(r2) => rest = r2,
            None => break,
        }
    }
    let f = if colors.len() == 1 {
        colors.pop()?
    } else {
        Filter::Or(colors)
    };
    Some((f, rest))
}

/// "a Human", "an artifact or Human", "an artifact or an enchantment" after "that's": card
/// types and subtypes, each with an optional article, joined by "or".
fn type_list_suffix(t: &str) -> Option<(Filter, &str)> {
    fn one(s: &str) -> Option<(Filter, &str)> {
        let s = s
            .strip_prefix("an ")
            .or_else(|| s.strip_prefix("a "))
            .unwrap_or(s);
        let n = s.find(|c: char| !c.is_alphanumeric()).unwrap_or(s.len());
        let w = &s[..n];
        // A singular word only ("Humans" would be a different phrase).
        if w.is_empty() || singular(w) != w {
            return None;
        }
        match head_noun(w)? {
            f @ (Filter::Type(_) | Filter::Subtype(_)) => Some((f, &s[n..])),
            _ => None,
        }
    }
    let (first, mut rest) = one(t)?;
    let mut alts = vec![first];
    while let Some((f, r)) = rest.strip_prefix(" or ").and_then(one) {
        alts.push(f);
        rest = r;
    }
    // Comma-separated lists ("that's a Cat, Elemental, ... or Beast") are parsed elsewhere.
    if rest.starts_with(',') {
        return None;
    }
    let f = if alts.len() == 1 {
        alts.pop()?
    } else {
        Filter::Or(alts)
    };
    Some((f, rest))
}

/// References to a choice made for the source (CR 607.2d): "of the chosen type",
/// "of the chosen color", "with the chosen name", "of the chosen card type".
fn parse_chosen_suffix(t: &str) -> Option<(Filter, &str)> {
    for (p, f) in [
        ("of the chosen creature type", Filter::ChosenType),
        ("of the chosen card type", Filter::ChosenCardType),
        ("of the chosen type", Filter::ChosenType),
        ("of the chosen color", Filter::ChosenColor),
        ("that's the chosen color", Filter::ChosenColor),
        ("that are the chosen color", Filter::ChosenColor),
        ("with the chosen name", Filter::ChosenName),
        // Double agenda's names (CR 702.106f).
        (
            "with one of the chosen names",
            Filter::Custom(crate::kw::hidden_agenda::ONE_OF_CHOSEN_NAMES.into()),
        ),
        (
            "with the other chosen name",
            Filter::Custom(crate::kw::hidden_agenda::OTHER_CHOSEN_NAME.into()),
        ),
        // A sector chosen by the resolving ability (CR 702.158d).
        (
            "in the chosen sector",
            Filter::Custom(crate::kw::space_sculptor::IN_CHOSEN_SECTOR.into()),
        ),
        // "the exiled cards used to craft it" (CR 702.167c).
        ("used to craft it", crate::kw::craft::used_to_craft_filter()),
        ("used to craft ~", crate::kw::craft::used_to_craft_filter()),
        // "Choose a creature type. ... creatures of that type": the choice just made.
        ("of that type", Filter::ChosenType),
        ("of that color", Filter::ChosenColor),
        ("with that name", Filter::ChosenName),
        (
            "that aren't of the chosen type",
            Filter::not(Filter::ChosenType),
        ),
        (
            "that isn't of the chosen type",
            Filter::not(Filter::ChosenType),
        ),
        (
            "that aren't the chosen color",
            Filter::not(Filter::ChosenColor),
        ),
        (
            "that isn't the chosen color",
            Filter::not(Filter::ChosenColor),
        ),
    ] {
        if let Some(r) = t.strip_prefix(p) {
            if r.is_empty() || r.starts_with([' ', ',', '.']) {
                return Some((f, r));
            }
        }
    }
    None
}

/// "with deathtouch", "without first strike", "with a -1/-1 counter on it": a keyword
/// without parameters, or a counter of a kind.
fn parse_with_suffix(t: &str) -> Option<(Filter, &str)> {
    let (negate, rest) = if let Some(r) = t.strip_prefix("without ") {
        (true, r)
    } else {
        (false, t.strip_prefix("with ")?)
    };
    // "with three or more +1/+1 counters on it", "with counters on them", "with no
    // counters on it" (see `patterns::counter_grammar`).
    if let Some(r) = super::patterns::counter_grammar::counters_on(rest, negate) {
        return Some(r);
    }
    // "with no abilities" (CR 113.12: granted abilities count, characteristics and
    // qualities don't).
    if let Some(tail) = rest.strip_prefix("no abilities") {
        return Some((Filter::not(Filter::HasAbilities), tail));
    }
    // "with a cycling ability" (typecycling abilities are cycling abilities, CR 702.29f),
    // "with a morph ability" (megamorph is morph, CR 702.37b), "with a kicker ability"
    // (multikicker is kicker, CR 702.33c).
    for (word, kind) in [
        ("cycling", KeywordKind::Cycling),
        ("morph", KeywordKind::Morph),
        ("kicker", KeywordKind::Kicker),
    ] {
        let one = format!("a {word} ability");
        let many = format!("{word} abilities");
        if let Some(tail) = rest
            .strip_prefix(one.as_str())
            .or_else(|| rest.strip_prefix(many.as_str()))
        {
            let f = Filter::HasKeyword(kind);
            return Some((if negate { Filter::not(f) } else { f }, tail));
        }
    }
    // "with an activated ability that isn't a mana ability" (an ability such as cycling
    // exists in every zone, CR 702.29b).
    if let Some(tail) = rest
        .strip_prefix("an activated ability that isn't a mana ability")
        .or_else(|| rest.strip_prefix("activated abilities that aren't mana abilities"))
    {
        let f = Filter::Custom(crate::custom::HAS_NONMANA_ACTIVATED_ABILITY.into());
        return Some((if negate { Filter::not(f) } else { f }, tail));
    }
    // "with a +1/+1 counter on it", "without a +1/+1 counter on it" (Arcus Acolyte).
    if let Some(r) = rest.strip_prefix("a ").or_else(|| {
        (!negate)
            .then(|| rest.strip_prefix("one or more "))
            .flatten()
    }) {
        let (kind, r2) = split_word(r);
        if let Some(tail) = r2
            .strip_prefix("counter on it")
            .or_else(|| r2.strip_prefix("counters on it"))
        {
            if kind.starts_with('+')
                || kind.starts_with('-')
                || kind.chars().all(|c| c.is_alphabetic())
            {
                let f = Filter::HasCounter(Some(kind.into()));
                return Some((if negate { Filter::not(f) } else { f }, tail));
            }
        }
    }
    // "with corruption counters on them", "with +1/+1 counters on them" (a plural
    // subject: each one with one or more counters of that kind).
    if !negate {
        // "with no counters on them" (Damning Verdict, Hazardous Conditions).
        if let Some(tail) = rest.strip_prefix("no counters on them") {
            return Some((Filter::not(Filter::HasCounter(None)), tail));
        }
        // "creatures you control with counters on them" (Synchronized Charge): any kind.
        if let Some(tail) = rest.strip_prefix("counters on them") {
            return Some((Filter::HasCounter(None), tail));
        }
        let (kind, r2) = split_word(rest);
        if let Some(tail) = r2.strip_prefix("counters on them") {
            if kind.starts_with('+')
                || kind.starts_with('-')
                || (!kind.is_empty()
                    && kind.chars().all(|c| c.is_alphabetic())
                    // "with no counters on them" (Damning Verdict), "with two counters
                    // on them": not a counter kind.
                    && !matches!(
                        kind,
                        "no" | "any" | "some" | "two" | "three" | "four" | "five" | "more"
                    ))
            {
                return Some((Filter::HasCounter(Some(kind.into())), tail));
            }
        }
    }
    // "with islandwalk": one landwalk ability (CR 702.14), not every landwalk.
    {
        let n = rest
            .find(|c: char| !c.is_ascii_alphabetic())
            .unwrap_or(rest.len());
        let w = &rest[..n];
        if let Some(stem) = w.strip_suffix("walk").filter(|s| !s.is_empty()) {
            let is_land_type = crate::types::subtype_lists()
                .land
                .iter()
                .any(|t| t.eq_ignore_ascii_case(stem));
            if is_land_type && !rest[n..].starts_with(" or") && !rest[n..].starts_with(',') {
                let f = Filter::Custom(format!("{}{w}", crate::kw::landwalk::HAS_LANDWALK).into());
                return Some((if negate { Filter::not(f) } else { f }, &rest[n..]));
            }
        }
    }
    // Two-word keywords first ("first strike", "double strike").
    let words: Vec<&str> = rest.splitn(3, ' ').collect();
    for n in [2usize, 1] {
        if words.len() < n {
            continue;
        }
        let name = words[..n].join(" ");
        let name = name.trim_end_matches(',');
        let Some(k) = KeywordKind::from_name(name) else {
            continue;
        };
        let consumed: usize = words[..n].iter().map(|w| w.len()).sum::<usize>() + (n - 1);
        let tail = &rest[consumed.min(rest.len())..];
        if !negate {
            // The list's comma belongs to the separator.
            let before_comma = consumed - usize::from(words[n - 1].ends_with(','));
            if let Some((ks, tail)) = keyword_alternatives(k, &rest[before_comma.min(rest.len())..])
            {
                return Some((
                    Filter::Or(ks.into_iter().map(Filter::HasKeyword).collect()),
                    tail,
                ));
            }
        }
        let f = Filter::HasKeyword(k);
        // "with flash or haste": either keyword. (A landwalk keyword names one kind of
        // landwalk, which `HasKeyword` doesn't.)
        if !negate && k != KeywordKind::Landwalk {
            if let Some((g, t)) = tail
                .strip_prefix(" or ")
                .and_then(|t| parse_with_suffix(&format!("with {t}")).map(|(g, r)| (g, r.len())))
                .filter(
                    |(g, _)| matches!(g, Filter::HasKeyword(k2) if *k2 != KeywordKind::Landwalk),
                )
            {
                return Some((Filter::Or(vec![f, g]), &tail[tail.len() - t..]));
            }
        }
        return Some((if negate { Filter::not(f) } else { f }, tail));
    }
    None
}

/// The rest of a list of keywords after the first: "with flying, deathtouch, and/or
/// lifelink" (Henrika Domnathi), "with flying, deathtouch, or lifelink": objects with any of
/// them. A comma list must end in "or" or "and/or".
fn keyword_alternatives(first: KeywordKind, mut t: &str) -> Option<(Vec<KeywordKind>, &str)> {
    let mut ks = vec![first];
    loop {
        let (last, r) = if let Some(r) = [", and/or ", ", or ", " and/or ", " or "]
            .into_iter()
            .find_map(|p| t.strip_prefix(p))
        {
            (true, r)
        } else if let Some(r) = t.strip_prefix(", ") {
            (false, r)
        } else {
            return None;
        };
        let words: Vec<&str> = r.splitn(3, ' ').collect();
        let (k, consumed) = [2usize, 1].into_iter().find_map(|n| {
            if words.len() < n {
                return None;
            }
            let name = words[..n].join(" ");
            let k = KeywordKind::from_name(name.trim_end_matches(','))?;
            let consumed = name.trim_end_matches(',').len();
            Some((k, consumed))
        })?;
        ks.push(k);
        t = &r[consumed..];
        if last {
            return (ks.len() > 1).then_some((ks, t));
        }
    }
}

/// "with power 2 or less", "with mana value 3 or greater", "with toughness 4 or greater".
fn parse_stat_suffix(t: &str) -> Option<(Filter, &str)> {
    // "with power greater than its base power" (CR 208.4b).
    for (p, cmp) in [
        ("with power greater than its base power", Cmp::Gt),
        ("each with power greater than its base power", Cmp::Gt),
        ("with power different from its base power", Cmp::Ne),
    ] {
        if let Some(r) = t.strip_prefix(p) {
            return Some((Filter::PowerVsBase(cmp), r));
        }
    }
    // "with that spell's mana value" (the Kirins: "Whenever you cast a Spirit or Arcane
    // spell, ... target creature with that spell's mana value"): the spell that triggered
    // the ability, with X its value on the stack (CR 202.3e).
    if let Some(r) = t.strip_prefix("with that spell's mana value") {
        let v = Value::ManaValueOf(Box::new(Sel::TriggerSpell));
        return Some((Filter::ManaValue(Cmp::Eq, Box::new(v)), r));
    }
    // "with power less than ~'s [power]" (Mirko, Obsessive Theorist; Radha's Firebrand):
    // compared with the source's power (its last known information if it's gone).
    for (p, cmp) in [
        ("with power less than or equal to ~'s", Cmp::Le),
        ("with power less than ~'s", Cmp::Lt),
        ("with power greater than ~'s", Cmp::Gt),
    ] {
        if let Some(r) = t.strip_prefix(p) {
            let r = r.strip_prefix(" power").unwrap_or(r);
            let v = Value::PowerOf(Box::new(Sel::This));
            return Some((Filter::Power(cmp, Box::new(v)), r));
        }
    }
    // "with mana value less than ~'s power" (Narset, Enlightened Exile; Arcane Proxy).
    for (p, cmp) in [
        ("with mana value less than or equal to ~'s power", Cmp::Le),
        ("with mana value less than ~'s power", Cmp::Lt),
    ] {
        if let Some(r) = t.strip_prefix(p) {
            let v = Value::PowerOf(Box::new(Sel::This));
            return Some((Filter::ManaValue(cmp, Box::new(v)), r));
        }
    }
    // "with base power and toughness 2/2", "with base power or toughness 1 [or less]"
    // (CR 208.4b).
    if let Some(r) = t
        .strip_prefix("with base power and toughness ")
        .or_else(|| t.strip_prefix("each with base power and toughness "))
    {
        let end = r
            .find(|c: char| !(c.is_ascii_digit() || c == '/'))
            .unwrap_or(r.len());
        let (pt, rest) = r.split_at(end);
        let (p, tough) = pt.split_once('/')?;
        let base = crate::kw::base_pt::base_filter;
        let f = Filter::and(vec![
            base(true, Cmp::Eq, p.parse().ok()?),
            base(false, Cmp::Eq, tough.parse().ok()?),
        ]);
        return Some((f, rest));
    }
    if let Some(r) = t
        .strip_prefix("with base power or toughness ")
        .or_else(|| t.strip_prefix("each with base power or toughness "))
    {
        let (n, r) = parse_number(r)?;
        let n = n.as_const()?;
        let r = r.trim_start();
        let (cmp, rest) = if let Some(x) = r.strip_prefix("or less") {
            (Cmp::Le, x)
        } else if let Some(x) = r.strip_prefix("or greater") {
            (Cmp::Ge, x)
        } else {
            (Cmp::Eq, r)
        };
        let base = crate::kw::base_pt::base_filter;
        let f = Filter::Or(vec![base(true, cmp, n), base(false, cmp, n)]);
        return Some((f, rest));
    }
    // "with base power 1" (Zinnia, Valley's Voice; CR 208.4b).
    if let Some(r) = t.strip_prefix("with base power ") {
        let (n, r) = parse_number(r)?;
        let n = n.as_const()?;
        return Some((
            Filter::Custom(format!("{}{n}", crate::kw::offspring::BASE_POWER).into()),
            r,
        ));
    }
    // "with power 4, 5, or 6"
    if let Some(x) = super::patterns::basic_effects_filters::stat_in_list(t) {
        return Some(x);
    }
    let (stat, rest) = if let Some(r) = t.strip_prefix("with power ") {
        ("power", r)
    } else if let Some(r) = t.strip_prefix("with toughness ") {
        ("toughness", r)
    } else if let Some(r) = t.strip_prefix("with mana value ") {
        ("mv", r)
    } else {
        return None;
    };
    // "with mana value equal to the chosen number" (CR 607.2d)
    for (p, cmp) in [
        ("equal to the chosen number", Cmp::Eq),
        ("greater than or equal to the chosen number", Cmp::Ge),
        ("less than or equal to the chosen number", Cmp::Le),
    ] {
        if let Some(r) = rest.strip_prefix(p) {
            let v = Box::new(Value::Chosen);
            let f = match stat {
                "power" => Filter::Power(cmp, v),
                "toughness" => Filter::Toughness(cmp, v),
                _ => Filter::ManaValue(cmp, v),
            };
            return Some((f, r));
        }
    }
    // "with mana value equal to the number of charge counters on ~" (read as the effect
    // checks each object; the source's last known information if it's gone); "less than
    // the number of eyestalk counters on ~" (Underdark Beholder).
    for (p, cmp) in [
        ("equal to the number of ", Cmp::Eq),
        ("less than or equal to the number of ", Cmp::Le),
        ("less than the number of ", Cmp::Lt),
        ("greater than the number of ", Cmp::Gt),
    ] {
        if let Some(r) = rest.strip_prefix(p) {
            let (kind, r) = split_word(r);
            let r = r
                .strip_prefix("counters on ~")
                .or_else(|| r.strip_prefix("counter on ~"))?;
            if !kind
                .chars()
                .all(|c| c.is_alphabetic() || c == '+' || c == '-' || c == '/')
            {
                return None;
            }
            let v = Box::new(Value::CountersOn(Box::new(Sel::This), Some(kind.into())));
            let f = match stat {
                "power" => Filter::Power(cmp, v),
                "toughness" => Filter::Toughness(cmp, v),
                _ => Filter::ManaValue(cmp, v),
            };
            return Some((f, r));
        }
    }
    let (n, rest) = parse_number(rest)?;
    let rest = rest.trim_start();
    let (cmp, rest) = if let Some(r) = rest.strip_prefix("or less") {
        (Cmp::Le, r)
    } else if let Some(r) = rest
        .strip_prefix("or greater")
        .or_else(|| rest.strip_prefix("or more"))
    {
        (Cmp::Ge, r)
    } else {
        (Cmp::Eq, rest)
    };
    let v = Box::new(n);
    let f = match stat {
        "power" => Filter::Power(cmp, v),
        "toughness" => Filter::Toughness(cmp, v),
        _ => Filter::ManaValue(cmp, v),
    };
    Some((f, rest))
}

/// Parses a target phrase. Returns (spec, rest).
pub fn parse_target(s: &str) -> Option<(TargetSpec, &str)> {
    let mut s = s.trim_start();
    // "each of X target creatures": X targets (CR 601.2c), each of which the instruction
    // affects.
    if let Some(r) = strip(s, "each of ") {
        if parse_number(r).is_some_and(|(_, r2)| strip(r2, "target ").is_some()) {
            s = r;
        }
    }
    let mut min = Value::Const(1);
    let mut max = Value::Const(1);
    let mut another = false;
    let mut together = None;
    if let Some(r) = strip(s, "up to ") {
        let (n, r2) = parse_number(r)?;
        min = Value::Const(0);
        max = n;
        s = r2;
    } else if let Some(r) = strip(s, "one or two ") {
        min = Value::Const(1);
        max = Value::Const(2);
        s = r;
    } else if let Some(r) = strip(s, "one or more ").filter(|r| strip(r, "target ").is_some()) {
        // "one or more target creatures": any number of them, at least one (CR 601.2c).
        min = Value::Const(1);
        max = Value::Const(99);
        s = r;
    } else if let Some((n, r)) = parse_number(s) {
        if strip(r, "target").is_some() || strip(r, "other target").is_some() {
            // "X target creatures" means exactly X of them (CR 601.2c).
            min = n.clone();
            max = n;
            s = r;
        }
    }
    if let Some(r) = strip(s, "any number of ") {
        min = Value::Const(0);
        max = Value::Const(99);
        s = r;
    }
    if let Some(r) = strip(s, "another target ").or_else(|| strip(s, "other target ")) {
        another = true;
        s = r;
    } else {
        s = strip(s, "target ")
            .or_else(|| strip(s, "targets "))
            .or_else(|| {
                // "any target"
                None
            })?;
    }
    let (what, rest) = if let Some(r) = strip(s, "player or planeswalker") {
        (
            TargetKind::ObjectOrPlayer(Filter::Type(CardType::Planeswalker), PlayerFilter::Any),
            r,
        )
    } else if let Some(r) = strip(s, "opponent or planeswalker") {
        (
            TargetKind::ObjectOrPlayer(
                Filter::Type(CardType::Planeswalker),
                PlayerFilter::Opponent,
            ),
            r,
        )
    } else if let Some(r) = strip(
        s,
        "opponent, creature an opponent controls, or planeswalker an opponent controls",
    ) {
        // Nicol Bolas, God-Pharaoh: an opponent or a creature or planeswalker they control.
        (
            TargetKind::ObjectOrPlayer(
                Filter::and(vec![
                    Filter::Or(vec![
                        Filter::creature(),
                        Filter::Type(CardType::Planeswalker),
                    ]),
                    Filter::ControlledBy(PlayerRel::Opponent),
                ]),
                PlayerFilter::Opponent,
            ),
            r,
        )
    } else if let Some(r) = strip(s, "creature or player") {
        (
            TargetKind::ObjectOrPlayer(Filter::creature(), PlayerFilter::Any),
            r,
        )
    } else if let Some(r) = strip(s, "players").or_else(|| strip(s, "player")) {
        (TargetKind::Player(PlayerFilter::Any), r)
    } else if let Some(r) = strip(s, "opponents").or_else(|| strip(s, "opponent")) {
        (TargetKind::Player(PlayerFilter::Opponent), r)
    } else if let Some(r) = strip(s, "spell or ability")
        .or_else(|| strip(s, "spell, activated ability, or triggered ability"))
    {
        (TargetKind::SpellOrAbility(Filter::Any), r)
    } else if let Some(r) = strip(s, "activated or triggered ability") {
        // An ability on the stack, not a spell (Stifle).
        (TargetKind::Ability(Filter::Any), r)
    } else if let Some(r) = strip(s, "loyalty ability of a planeswalker") {
        // A loyalty ability on the stack whose source is a planeswalker (Verdant Command):
        // other permanents can have loyalty abilities (CR 606.2).
        let f = Filter::and(vec![
            Filter::Custom(crate::kw::game_rules::LOYALTY_ABILITY.into()),
            Filter::AbilityFrom(Box::new(Filter::Type(CardType::Planeswalker))),
        ]);
        (TargetKind::Ability(f), r)
    } else if let Some(r) = strip(s, "loyalty ability") {
        // A loyalty ability on the stack (CR 606.3).
        let f = Filter::Custom(crate::kw::game_rules::LOYALTY_ABILITY.into());
        (TargetKind::Ability(f), r)
    } else if let Some(r) = strip(s, "activated ability") {
        let f = Filter::Custom(crate::game_terms::ACTIVATED_ABILITY.into());
        (TargetKind::Ability(f), r)
    } else if let Some(r) = strip(s, "triggered ability") {
        let f = Filter::Custom(crate::game_terms::TRIGGERED_ABILITY.into());
        (TargetKind::Ability(f), r)
    } else {
        let (f, _plural, r) = parse_object_phrase(s)?;
        // Requirements on the targets taken together ("with different names", "with
        // total mana value 6 or less") belong to the target slot.
        let (f, groups) = crate::relational::split_groups(f);
        if groups.len() > 1 || crate::relational::has_nested_group(&f) {
            return None;
        }
        let lifted = groups.into_iter().next();
        let (f, r) = target_group_suffix(f, &s[..s.len() - r.len()], r, &mut together)?;
        if lifted.is_some() {
            // Only one requirement per slot.
            if together.is_some() {
                return None;
            }
            together = lifted;
        }
        // "target planeswalker that was activated this turn or tapped creature": an
        // alternative description after the first one's suffixes, ending the phrase. Not
        // after a list ("target Spirit, creature with disturb, or enchantment"), whose
        // suffixes belong to its last item only.
        let listed = s[..s.len() - r.len()].contains(',') || r.trim_start().starts_with(',');
        let alternative = if listed {
            None
        } else {
            strip(r, "or ").and_then(parse_object_phrase)
        };
        let (f, r) = match alternative {
            Some((f2, _, tail)) if end(tail).is_empty() && !filter_mentions_spell(&f2) => {
                (Filter::Or(vec![f, f2]), tail)
            }
            _ => (f, r),
        };
        let is_spell = filter_mentions_spell(&f);
        let f = if another {
            Filter::and(vec![f, Filter::Other])
        } else {
            f
        };
        if is_spell {
            (TargetKind::Spell(f), r)
        } else {
            (TargetKind::Object(f), r)
        }
    };
    // "target player who lost life this turn" (`patterns::history_filters_4`).
    let (what, rest) = match what {
        TargetKind::Player(pf) => {
            match super::patterns::history_filters_4::player_qualifier(rest) {
                Some((q, r)) => (TargetKind::Player(PlayerFilter::And(vec![pf, q])), r),
                None => (TargetKind::Player(pf), rest),
            }
        }
        w => (w, rest),
    };
    let (what, rest) = player_alternatives(what, &s[..s.len() - rest.len()], rest);
    // "any target of an opponent's choice" (CR 115.1, 601.2c): an opponent chooses it.
    let (chosen_by_opponent, rest) = match rest.trim_start().strip_prefix("of an opponent's choice")
    {
        Some(r) => (true, r),
        None => (false, rest),
    };
    // "target creature card of an opponent's choice from your graveyard": the zone
    // follows the choice and still describes the target.
    let (what, rest) = match (chosen_by_opponent, what) {
        (true, TargetKind::Object(f)) => {
            match rest.trim_start().strip_prefix("from your graveyard") {
                Some(r) => (
                    TargetKind::Object(Filter::and(vec![
                        f,
                        Filter::InZone(ZoneKind::Graveyard),
                        Filter::OwnedBy(PlayerRel::You),
                    ])),
                    r,
                ),
                None if rest.trim_start().starts_with("from ") => return None,
                // "target creature of an opponent's choice they control" (Evangelize): one
                // the opponent who chooses controls (CR 601.2c).
                None => match rest.trim_start().strip_prefix("they control") {
                    Some(r) => (
                        TargetKind::Object(Filter::and(vec![
                            f,
                            Filter::ControlledBy(PlayerRel::Chosen),
                        ])),
                        r,
                    ),
                    None => (TargetKind::Object(f), rest),
                },
            }
        }
        (_, w) => (w, rest),
    };
    // "up to one target [card] of each card type": as many targets as there are card
    // types, none of which stands for the same card type as another.
    if matches!(together, Some(TargetGroup::OnePerCardType)) {
        if !(matches!(min, Value::Const(0)) && matches!(max, Value::Const(1))) {
            return None;
        }
        max = Value::c(CardType::ALL.len() as i32);
    }
    let spec = TargetSpec {
        what,
        min,
        max,
        distinct_from: vec![],
        divide: None,
        divide_up_to: false,
        chosen_by_opponent,
        text: String::new(),
        condition: None,
        together,
        related_to: None,
        per_player: None,
        random: false,
        chosen_by: None,
    };
    Some((spec, rest))
}

/// Players among the kinds a target may be: "target creature token, player, or
/// planeswalker", "any number of target creatures, planeswalkers, and/or players", "any
/// number of target players or planeswalkers" (CR 115.1, 115.4).
fn player_alternatives<'a>(
    what: TargetKind,
    consumed: &str,
    rest: &'a str,
) -> (TargetKind, &'a str) {
    let planeswalker_alt = |r: &'a str| -> Option<&'a str> {
        let r = r.trim_start();
        let r = r.strip_prefix(", ").unwrap_or(r);
        let r = r
            .strip_prefix("and/or ")
            .or_else(|| r.strip_prefix("or "))?;
        strip(r, "planeswalkers").or_else(|| strip(r, "planeswalker"))
    };
    match what {
        TargetKind::Object(f) => {
            let c = consumed.trim_end();
            let listed = c.ends_with(',') || c.ends_with(" or") || c.ends_with(" and/or");
            let r = rest.trim_start();
            let after = if listed {
                strip(r, "players").or_else(|| strip(r, "player"))
            } else {
                None
            };
            match after {
                Some(r2) => {
                    // "player, or planeswalker": another object kind after the player.
                    let (f, r3) = match planeswalker_alt(r2) {
                        Some(r3) => (
                            Filter::Or(vec![f, Filter::Type(CardType::Planeswalker)]),
                            r3,
                        ),
                        None => (f, r2),
                    };
                    (TargetKind::ObjectOrPlayer(f, PlayerFilter::Any), r3)
                }
                None => (TargetKind::Object(f), rest),
            }
        }
        TargetKind::Player(pf) => match planeswalker_alt(rest) {
            Some(r) => (
                TargetKind::ObjectOrPlayer(Filter::Type(CardType::Planeswalker), pf),
                r,
            ),
            None => (TargetKind::Player(pf), rest),
        },
        w => (w, rest),
    }
}

/// A requirement on several targets taken together, after their object phrase ("two
/// target creature cards that share a creature type from your graveyard", "up to three
/// target cards from a single graveyard"; see `target_groups.rs`). `consumed` is the
/// object phrase already parsed and `r` what follows it.
fn target_group_suffix<'a>(
    f: Filter,
    consumed: &str,
    r: &'a str,
    together: &mut Option<TargetGroup>,
) -> Option<(Filter, &'a str)> {
    // "two target cards from an opponent's graveyard": cards in one opponent's graveyard.
    if consumed.contains("an opponent's graveyard") {
        *together = Some(TargetGroup::SameOwner);
        return Some((f, r));
    }
    let t = r.trim_start();
    if let Some(rest) = t
        .strip_prefix("from a single graveyard")
        .or_else(|| t.strip_prefix("in a single graveyard"))
    {
        *together = Some(TargetGroup::SameOwner);
        return Some((
            Filter::and(vec![f, Filter::InZone(ZoneKind::Graveyard)]),
            rest,
        ));
    }
    // "up to one target nonland card of each card type" (Uldaros Theorix): one target for
    // each card type (CR 205.2a), each standing for a different card type it has (see
    // `parse_target`).
    let one_per_type = t
        .strip_prefix("of each card type")
        .filter(|r| r.is_empty() || r.starts_with([' ', ',', '.']))
        .map(|r| (r, TargetGroup::OnePerCardType));
    let Some((rest, grp)) = one_per_type.or_else(|| group_phrase(t)) else {
        return Some((f, r));
    };
    // "... a different mana value X or less": each also has mana value X or less.
    let mut bound = None;
    let rest = match (&grp, parse_number(rest)) {
        (TargetGroup::DifferentManaValues, Some((n, r2))) => {
            match r2.trim_start().strip_prefix("or less") {
                Some(r3) => {
                    bound = Some(Filter::ManaValue(Cmp::Le, Box::new(n)));
                    r3
                }
                None => rest,
            }
        }
        _ => rest,
    };
    *together = Some(grp);
    // The object phrase's own suffixes may follow ("... from your graveyard"): parsed
    // after a stand-in noun, which is then dropped.
    let probe = format!("cards{rest}");
    let (more, _, tail) = parse_object_phrase(&probe)?;
    let rest = &rest[rest.len() - tail.len()..];
    let mut parts = vec![f];
    parts.extend(bound);
    match more {
        Filter::Card => {}
        Filter::And(v) => parts.extend(v.into_iter().filter(|x| !matches!(x, Filter::Card))),
        other => parts.push(other),
    }
    Some((Filter::and(parts), rest))
}

/// A relationship several objects must have, at the start of `t` ("that share a creature
/// type", "with different names", "with total mana value 6 or less"; see
/// `target_groups.rs`), and what follows it.
pub fn group_phrase(t: &str) -> Option<(&str, TargetGroup)> {
    let groups = [
        ("that share a creature type", TargetGroup::ShareCreatureType),
        (
            "that share no creature types",
            TargetGroup::ShareNoCreatureType,
        ),
        ("that share a card type", TargetGroup::ShareCardType),
        (
            "that share a permanent type",
            TargetGroup::SharePermanentType,
        ),
        ("that share a land type", TargetGroup::ShareLandType),
        (
            "with different controllers",
            TargetGroup::DifferentControllers,
        ),
        ("with different names", TargetGroup::DifferentNames),
        (
            "with different mana values",
            TargetGroup::DifferentManaValues,
        ),
        // "any number of target creature cards that each have a different mana value X
        // or less" (Agadeem's Awakening).
        (
            "that each have a different mana value",
            TargetGroup::DifferentManaValues,
        ),
        ("with different powers", TargetGroup::DifferentPowers),
        ("with equal toughness", TargetGroup::EqualToughness),
    ];
    // "with the same name" and "that share a color" on their own, not "with the same
    // name as ~" or "that share a color with it".
    for (p, g) in [
        ("with the same name", TargetGroup::SameName),
        ("that share a color", TargetGroup::ShareColor),
    ] {
        if let Some(rest) = t.strip_prefix(p) {
            if rest.is_empty() || rest.starts_with([',', '.', ':']) {
                return Some((rest, g));
            }
        }
    }
    groups
        .iter()
        .find_map(|(p, g)| t.strip_prefix(p).map(|rest| (rest, g.clone())))
        .or_else(|| total_at_most(t))
        .or_else(|| card_types_among(t))
        .or_else(|| super::patterns::costs_6::mana_symbols_among(t))
}

/// "with four or more card types among them" (CR 205.2a).
fn card_types_among(t: &str) -> Option<(&str, TargetGroup)> {
    let r = t.strip_prefix("with ")?;
    let (n, r) = parse_number(r)?;
    let r = r
        .trim_start()
        .strip_prefix("or more card types among them")?;
    Some((r, TargetGroup::CardTypesAmong(Box::new(n))))
}

/// The first relationship phrase (see [`group_phrase`]) in `l`, after a space: its start,
/// its end and the relationship.
pub fn find_group_phrase(l: &str) -> Option<(usize, usize, TargetGroup)> {
    l.match_indices(' ').find_map(|(i, _)| {
        let rest = &l[i + 1..];
        let (after, grp) = group_phrase(rest)?;
        // A whole phrase: not "with different names" inside a longer word.
        (after.is_empty() || after.starts_with([' ', ',', '.']))
            .then(|| (i, l.len() - after.len(), grp))
    })
}

/// "with total mana value 6 or less", "with total power 10 or less", "with total mana
/// value X or less": a bound on the targets' total.
fn total_at_most(t: &str) -> Option<(&str, TargetGroup)> {
    let (r, mana_value) = if let Some(r) = t.strip_prefix("with total mana value ") {
        (r, true)
    } else {
        (t.strip_prefix("with total power ")?, false)
    };
    let (n, r) = parse_number(r)?;
    let stat = if mana_value {
        TotalStat::ManaValue
    } else {
        TotalStat::Power
    };
    if let Some(r) = r.trim_start().strip_prefix("or greater") {
        return Some((r, TargetGroup::TotalAtLeast(stat, Box::new(n))));
    }
    // "with total mana value X": exactly X (an X announced for the cost, CR 107.3a).
    if r.is_empty() || r.starts_with([',', '.', ':']) {
        return Some((r, TargetGroup::TotalExactly(stat, Box::new(n))));
    }
    let r = r.trim_start().strip_prefix("or less")?;
    let grp = TargetGroup::TotalAtMost(stat, Box::new(n));
    Some((r, grp))
}

fn filter_mentions_spell(f: &Filter) -> bool {
    match f {
        Filter::Spell => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(filter_mentions_spell),
        _ => false,
    }
}

/// Parses "any target" or a target phrase.
pub fn parse_any_target(s: &str) -> Option<(TargetSpec, &str)> {
    if let Some(r) = strip(s, "any target") {
        return Some((TargetSpec::any_target(), r));
    }
    if let Some(r) = strip(s, "any other target") {
        let mut t = TargetSpec::any_target();
        t.what = TargetKind::AnyTarget;
        return Some((t, r));
    }
    // "1 damage to any target and 2 damage to another target" (Cone of Flame): any target
    // other than the earlier ones (the text "another target" makes it so, see
    // `Builder::add_target`).
    if let Some(r) = s.trim_start().strip_prefix("another target") {
        if r.is_empty() || r.starts_with(',') || r.starts_with('.') || r.starts_with(" and ") {
            return Some((TargetSpec::any_target(), r));
        }
    }
    parse_target(s)
}

/// Player phrases: "you", "each player", "each opponent", "target player", "that player",
/// "its controller", "its owner", "defending player". Returns (ref, target spec if any, rest).
pub fn parse_player(s: &str) -> Option<(PlayerRef, Option<TargetSpec>, &str)> {
    let t = s.trim_start();
    let pairs: [(&str, PlayerRef); 16] = [
        ("you ", PlayerRef::You),
        // CR 506.2, 805.10c.
        ("the attacking player ", PlayerRef::AttackingPlayer),
        ("attacking player ", PlayerRef::AttackingPlayer),
        // Internal form of "that player" in an ability linked to one that targeted a
        // player (CR 607.1, see `patterns::r607_linked_targets`).
        ("the noted player ", PlayerRef::LinkedNoted),
        // A Curse's player (CR 303.4).
        (
            "enchanted player ",
            PlayerRef::ControllerOf(Box::new(Sel::AttachedTo)),
        ),
        ("each player ", PlayerRef::EachPlayer),
        ("each opponent ", PlayerRef::EachOpponent),
        ("each other player ", PlayerRef::EachOtherPlayer),
        ("that player ", PlayerRef::TriggerPlayer),
        ("defending player ", PlayerRef::DefendingPlayer),
        (
            "its controller ",
            PlayerRef::ControllerOf(Box::new(Sel::Target(0))),
        ),
        ("its owner ", PlayerRef::OwnerOf(Box::new(Sel::Target(0)))),
        (
            "their controller ",
            PlayerRef::ControllerOf(Box::new(Sel::Target(0))),
        ),
        ("the active player ", PlayerRef::ActivePlayer),
        ("your opponents ", PlayerRef::EachOpponent),
        ("each of your opponents ", PlayerRef::EachOpponent),
    ];
    for (p, r) in pairs {
        if let Some(rest) = t.strip_prefix(p) {
            return Some((r, None, rest));
        }
    }
    // "target player who lost life this turn" (`patterns::history_filters_4`).
    for (p, pf) in [
        ("target player", PlayerFilter::Any),
        ("target opponent", PlayerFilter::Opponent),
    ] {
        let Some(r) = t.strip_prefix(p) else { continue };
        if let Some((q, rest)) = super::patterns::history_filters_4::player_qualifier(r) {
            let text = &t[..t.len() - rest.len()];
            let spec = TargetSpec::player(PlayerFilter::And(vec![pf, q]), text);
            return Some((PlayerRef::Target(0), Some(spec), rest.trim_start()));
        }
    }
    if let Some(rest) = t.strip_prefix("target player ") {
        return Some((
            PlayerRef::Target(0),
            Some(TargetSpec::player(PlayerFilter::Any, "target player")),
            rest,
        ));
    }
    if let Some(rest) = t.strip_prefix("target opponent ") {
        return Some((
            PlayerRef::Target(0),
            Some(TargetSpec::player(
                PlayerFilter::Opponent,
                "target opponent",
            )),
            rest,
        ));
    }
    None
}

/// Maps a count phrase like "a card", "two cards", "x cards" to a value.
pub fn parse_card_count(s: &str) -> Option<(Value, &str)> {
    let (n, rest) = parse_number(s)?;
    let rest = strip(rest, "cards").or_else(|| strip(rest, "card"))?;
    Some((n, rest))
}

/// Trims trailing period and whitespace.
pub fn end(s: &str) -> &str {
    s.trim().trim_end_matches('.').trim()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_phrases() {
        let (f, plural, rest) = parse_object_phrase("nontoken creatures you control get").unwrap();
        assert!(plural);
        assert_eq!(rest.trim(), "get");
        assert!(format!("{f:?}").contains("Token"));
        let (f, _, _) = parse_object_phrase("artifact or enchantment").unwrap();
        assert!(matches!(f, Filter::Or(_)));
        let (f, _, _) = parse_object_phrase("creature card in your graveyard").unwrap();
        assert_eq!(f.zone(), Some(ZoneKind::Graveyard));
        assert!(parse_object_phrase("goblins you control").is_some());
    }

    /// The compiler reads text in lowercase, so each subtype of the rules' lists must be found
    /// from it whatever capitals it has ("Jem'Hadar", "Vau-N'Akat", "Alfava Metraxis").
    #[test]
    fn every_listed_subtype_is_read_from_lowercase_text() {
        let l = subtype_lists();
        for list in [
            &l.artifact,
            &l.battle,
            &l.creature_set,
            &l.dungeon,
            &l.enchantment,
            &l.land,
            &l.plane,
            &l.planeswalker,
            &l.spell,
        ] {
            assert!(!list.is_empty());
            for t in list {
                assert_eq!(subtype_word(&t.to_lowercase()).as_deref(), Some(t.as_str()));
            }
        }
    }

    #[test]
    fn targets() {
        let (t, rest) = parse_target("target creature you control.").unwrap();
        assert!(matches!(t.what, TargetKind::Object(_)));
        assert_eq!(end(rest), "");
        let (t, _) = parse_target("up to two target creatures").unwrap();
        assert_eq!(t.fixed_min(), Some(0));
        let (t, _) = parse_any_target("any target").unwrap();
        assert!(matches!(t.what, TargetKind::AnyTarget));
        let (t, _) = parse_target("target spell").unwrap();
        assert!(matches!(t.what, TargetKind::Spell(_)));
    }
}
