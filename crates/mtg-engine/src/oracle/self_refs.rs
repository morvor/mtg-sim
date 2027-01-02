//! Parts of [`super::normalize`] about how a card refers to itself (CR 201.5: text that
//! refers to the object it's on by name means just that object):
//!
//! - a name that's also a subtype ("Gideon", "Jace", "Assembly-Worker") is the card only
//!   where it isn't used as that subtype ("a Gideon planeswalker", "target Assembly-Worker
//!   creature", "Jaces you control", "empower Jace X");
//! - "Icingdeath, Frost Tongue" is another object's name, not the card's;
//! - legendary characters are "he", "she", "him", "her" and "his" (Fblthp, Impossibly Lost:
//!   "~'s owner shuffles him into their library");
//! - "Captain Kirk" is Captain James T. Kirk: a title and the surname (CR 201.5c);
//! - plural names take plural verbs and pronouns ("When The Fantastic Four enter", "if
//!   they're not a token, create two tokens that are copies of them");
//! - numbers with a thousands separator ("1,000 or more time counters").

/// Whether `c` continues a word.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '-'
}

/// Replaces "named [name]" inside quotes, for each of the card's `names`, by a placeholder
/// that [`restore_names`] turns back into the name: in an ability granted to another
/// object, the name is the name, not "~".
pub fn protect_names_in_quotes(s: &str, names: &[String]) -> (String, Vec<String>) {
    let mut out = String::with_capacity(s.len());
    let mut kept = Vec::new();
    for (i, part) in s.split('"').enumerate() {
        if i > 0 {
            out.push('"');
        }
        if i % 2 == 0 {
            out.push_str(part);
            continue;
        }
        let mut p = part.to_string();
        for n in names {
            if n.is_empty() {
                continue;
            }
            // Only a count of permanents by name ("the number of permanents named Food
            // Fight you control"); other phrases with the card's name read "named ~".
            let pat = format!("permanents named {n}");
            if p.contains(&pat) {
                let k = kept.len();
                kept.push(n.clone());
                p = p.replace(&pat, &format!("permanents named \u{3}{k}\u{3}"));
            }
        }
        out.push_str(&p);
    }
    (out, kept)
}

/// Undoes [`protect_names_in_quotes`].
pub fn restore_names(s: &str, kept: &[String]) -> String {
    let mut out = s.to_string();
    for (k, n) in kept.iter().enumerate() {
        out = out.replace(&format!("\u{3}{k}\u{3}"), n);
    }
    out
}

/// "1,000" → "1000" (digits grouped by commas, CR 107.1).
pub fn thousands(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let c = b[i];
        if c == b','
            && i > 0
            && b[i - 1].is_ascii_digit()
            && i + 3 < s.len() + 1
            && b.get(i + 1..i + 4)
                .is_some_and(|d| d.iter().all(u8::is_ascii_digit))
            && !b.get(i + 4).is_some_and(u8::is_ascii_digit)
        {
            // The digits before form a group of one to three ("10,000", not "{2},000").
            let run = b[..i]
                .iter()
                .rev()
                .take_while(|d| d.is_ascii_digit())
                .count();
            let before = i.checked_sub(run + 1).map(|j| b[j]);
            if run <= 3 && !before.is_some_and(|x| x == b'{' || x == b',') {
                i += 1;
                continue;
            }
        }
        // Push the whole UTF-8 character.
        let ch = s[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

/// A title before a character's name ("General Kudro", "Dr. Crusher").
pub fn is_title(w: &str) -> bool {
    ABBREVIATED_TITLES.contains(&w)
        || matches!(
            w,
            "General"
                | "Captain"
                | "Commander"
                | "Lieutenant"
                | "Ensign"
                | "Lord"
                | "Lady"
                | "King"
                | "Queen"
                | "Sir"
                | "Doctor"
        )
}

/// Titles written with a period, which doesn't end a sentence.
const ABBREVIATED_TITLES: [&str; 6] = ["Dr.", "Lt.", "Cmdr.", "Mr.", "Mrs.", "Ms."];

/// Whether `s` ends in a title whose period belongs to it ("put a +1/+1 counter on Dr.").
pub fn ends_in_abbreviated_title(s: &str) -> bool {
    s.rsplit(|c: char| !is_word(c) && c != '.')
        .next()
        .is_some_and(|w| ABBREVIATED_TITLES.contains(&w))
}

/// The title and the surname a character's card calls itself by (CR 201.5c): "Captain Kirk"
/// for Captain James T. Kirk, "Dr. McCoy" for Dr. Leonard "Bones" McCoy, "Ensign Kim" for
/// Ensign Harry Kim, Operations. `None` when the name has no title, nothing between the
/// title and the last word, or isn't a person's ("King Tiro of Meletis", "Captain
/// America's Shield").
pub fn title_and_surname(card_name: &str) -> Option<String> {
    let name = card_name.split_once(',').map_or(card_name, |(n, _)| n);
    let words: Vec<&str> = name.split(' ').collect();
    let titles = words.iter().take_while(|w| is_title(w)).count();
    let given = &words[titles..];
    let person = given
        .iter()
        .all(|w| w.starts_with(|c: char| c.is_uppercase() || c == '"') && !w.ends_with("'s"));
    let surname = given.last()?;
    if titles == 0
        || given.len() < 2
        || !person
        // A regnal number ("King Darien XLVIII").
        || surname.len() > 1 && surname.chars().all(|c| "IVXLCDM".contains(c))
    {
        return None;
    }
    Some(format!("{} {surname}", words[..titles].join(" ")))
}

/// Words before a subtype that make it a subtype, not a name: "a Gideon planeswalker",
/// "each Garruk you control", "target Assembly-Worker creature", "empower Jace X".
const SUBTYPE_DETERMINERS: [&str; 13] = [
    "a", "an", "each", "target", "another", "other", "empower", "among", "no", "any", "all",
    "every", "non",
];

/// Words after a subtype that make it a subtype: "Gideon planeswalker", "Assembly-Worker
/// creature".
const SUBTYPE_NOUNS: [&str; 8] = [
    "planeswalker",
    "planeswalkers",
    "creature",
    "creatures",
    "token",
    "tokens",
    "card",
    "cards",
];

/// Replaces whole-word occurrences of the card's name `name` by `~`, except where `name`
/// is used as a subtype (`subtype`: the name is one) or is the start of another object's
/// name ("Icingdeath, Frost Tongue").
pub fn replace_self_name(s: &str, name: &str, subtype: bool) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while let Some(pos) = s[i..].find(name) {
        let start = i + pos;
        let end = start + name.len();
        let before = s[..start].chars().next_back();
        let after = s[end..].chars().next();
        let rest = &s[end..];
        let prev_word = s[..start]
            .trim_end()
            .rsplit(|c: char| !is_word(c))
            .next()
            .unwrap_or("")
            .to_lowercase();
        let next_word = rest
            .trim_start()
            .split(|c: char| !is_word(c))
            .next()
            .unwrap_or("");
        let as_subtype = subtype
            && ((before.is_some_and(|c| c == ' ')
                && SUBTYPE_DETERMINERS.contains(&prev_word.as_str()))
                || (rest.starts_with(' ') && SUBTYPE_NOUNS.contains(&next_word)));
        // "create Icingdeath, Frost Tongue": a token's name that starts with this one.
        let other_name = s[..start].ends_with("create ")
            && rest
                .strip_prefix(", ")
                .is_some_and(|r| r.starts_with(|c: char| c.is_uppercase()));
        out.push_str(&s[i..start]);
        if before.is_some_and(is_word) || after.is_some_and(is_word) || as_subtype || other_name {
            out.push_str(name);
        } else {
            out.push('~');
        }
        i = end;
    }
    out.push_str(&s[i..]);
    out
}

/// A word after "her" that makes it an object ("on her.", "attach her to", "her and"),
/// not a possessive ("her power").
const AFTER_OBJECT_HER: [&str; 32] = [
    "to", "into", "onto", "from", "on", "and", "or", "with", "this", "until", "for", "as", "at",
    "if", "unless", "then", "where", "instead", "gains", "the", "a", "an", "deal", "assign",
    "attack", "block", "become", "fight", "gain", "lose", "enter", "get",
];

/// Replaces a legendary character's gendered pronouns by the neuter ones (CR 201.5:
/// they mean the card itself).
pub fn neuter_pronouns(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let words: [(&str, &str); 13] = [
        ("he's", "it's"),
        ("she's", "it's"),
        ("himself", "itself"),
        ("herself", "itself"),
        ("him", "it"),
        ("his", "its"),
        ("he", "it"),
        ("she", "it"),
        ("He's", "It's"),
        ("She's", "It's"),
        ("He", "It"),
        ("She", "It"),
        ("His", "Its"),
    ];
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or(' ');
        let at_word_start = s[..i]
            .chars()
            .next_back()
            .is_none_or(|p| !is_word(p) && p != '\'');
        if at_word_start && c.is_alphabetic() {
            let rest = &s[i..];
            let word_len = rest
                .find(|c: char| !(is_word(c) || c == '\''))
                .unwrap_or(rest.len());
            let word = &rest[..word_len];
            if let Some((_, rep)) = words.iter().find(|(w, _)| *w == word) {
                out.push_str(rep);
                i += word_len;
                continue;
            }
            if word == "her" || word == "Her" {
                let next = rest[word_len..]
                    .trim_start()
                    .split(|c: char| !is_word(c))
                    .next()
                    .unwrap_or("");
                let ends = rest[word_len..]
                    .chars()
                    .next()
                    .is_none_or(|c| !c.is_alphanumeric() && c != ' ');
                let object = ends || AFTER_OBJECT_HER.contains(&next);
                let rep = match (object, word == "Her") {
                    (true, false) => "it",
                    (true, true) => "It",
                    (false, false) => "its",
                    (false, true) => "Its",
                };
                out.push_str(rep);
                i += word_len;
                continue;
            }
            out.push_str(word);
            i += word_len;
            continue;
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// A plural name's verbs and pronouns, on the lines that use them ("When ~ enter, if
/// they're not a token, create two tokens that are copies of them" → "When ~ enters, if
/// it's not a token, create two tokens that are copies of it").
pub fn singular_self(s: &str) -> String {
    const VERBS: [(&str, &str); 6] = [
        ("~ enter ", "~ enters "),
        ("~ enter,", "~ enters,"),
        ("~ die,", "~ dies,"),
        ("~ die ", "~ dies "),
        ("~ deal ", "~ deals "),
        ("~ attack,", "~ attacks,"),
    ];
    s.lines()
        .map(|line| {
            if !VERBS.iter().any(|(p, _)| line.contains(p)) {
                return line.to_string();
            }
            let mut l = line.to_string();
            for (p, r) in VERBS {
                // Not a bare infinitive ("you may have ~ deal 3 damage").
                let mut out = String::new();
                let mut rest = l.as_str();
                while let Some(i) = rest.find(p) {
                    out.push_str(&rest[..i]);
                    out.push_str(if rest[..i].ends_with("have ") { p } else { r });
                    rest = &rest[i + p.len()..];
                }
                out.push_str(rest);
                l = out;
            }
            let mut out = String::new();
            let mut rest = l.as_str();
            while !rest.is_empty() {
                let n = rest
                    .find(|c: char| !(is_word(c) || c == '\''))
                    .unwrap_or(rest.len());
                let n = if n == 0 {
                    rest.chars().next().map_or(1, char::len_utf8)
                } else {
                    n
                };
                let w = &rest[..n];
                let next = rest[n..].trim_start();
                let rep = match w {
                    "they're" => "it's",
                    "They're" => "It's",
                    "them" => "it",
                    "they" if next.starts_with("were ") => "it",
                    "They" if next.starts_with("were ") => "It",
                    "they" | "They" => {
                        out.push_str(if w == "they" { "it" } else { "It" });
                        // "they are" → "it is"
                        if let Some(r) = next.strip_prefix("are ") {
                            out.push_str(" is ");
                            rest = r;
                            continue;
                        }
                        rest = &rest[n..];
                        continue;
                    }
                    "were" if out.ends_with("it ") || out.ends_with("It ") => "was",
                    "their" => "its",
                    _ => w,
                };
                out.push_str(rep);
                rest = &rest[n..];
            }
            out
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thousands_separators() {
        assert_eq!(thousands("10,000 Needles"), "10000 Needles");
        assert_eq!(thousands("loses 1,000 life"), "loses 1000 life");
        assert_eq!(thousands("1, 2, or 3"), "1, 2, or 3");
        assert_eq!(thousands("{2},000"), "{2},000");
        assert_eq!(thousands("1,0000"), "1,0000");
    }

    #[test]
    fn titles_and_surnames() {
        for (name, short) in [
            ("Captain James T. Kirk", Some("Captain Kirk")),
            ("Dr. Leonard \"Bones\" McCoy", Some("Dr. McCoy")),
            ("Ensign Harry Kim, Operations", Some("Ensign Kim")),
            ("Lieutenant Hikaru Sulu", Some("Lieutenant Sulu")),
            ("Captain Jean-Luc Picard", Some("Captain Picard")),
            // Nothing to shorten, no title, or not a person's name.
            ("Dr. McCoy, Surly Surgeon", None),
            ("Lieutenant Commander Data", None),
            ("Edgar Markov", None),
            ("James T. Kirk", None),
            ("King Tiro of Meletis", None),
            ("King Darien XLVIII", None),
            ("Captain America's Shield", None),
            ("Commander Greven il-Vec", None),
        ] {
            assert_eq!(title_and_surname(name).as_deref(), short, "{name}");
        }
        // The whole word only, and not the start of another name.
        assert_eq!(
            replace_self_name(
                "Captain Kirk's power is Captain Kirkland's. create Captain Kirk, Hero",
                "Captain Kirk",
                false
            ),
            "~'s power is Captain Kirkland's. create Captain Kirk, Hero"
        );
    }

    #[test]
    fn abbreviated_titles_dont_end_a_sentence() {
        for (s, yes) in [
            ("put a +1/+1 counter on Dr.", true),
            ("Lt. Cmdr.", true),
            ("Draw a card.", false),
            ("Investigate twice, Mr.", true),
            ("put them on the Xdr.", false),
        ] {
            assert_eq!(ends_in_abbreviated_title(s), yes, "{s}");
        }
        assert_eq!(
            super::super::effects::split_sentences("Tap Dr. Crusher. Draw a card."),
            ["Tap Dr. Crusher.", "Draw a card."]
        );
    }

    #[test]
    fn subtype_names() {
        assert_eq!(
            replace_self_name(
                "As long as you control a Gideon planeswalker, Gideon wins",
                "Gideon",
                true
            ),
            "As long as you control a Gideon planeswalker, ~ wins"
        );
        assert_eq!(
            replace_self_name(
                "+1: Empower Jace X. Among Jaces you control. Jace deals",
                "Jace",
                true
            ),
            "+1: Empower Jace X. Among Jaces you control. ~ deals"
        );
        assert_eq!(
            replace_self_name(
                "{T}: Target Assembly-Worker creature gets +1/+1",
                "Assembly-Worker",
                true
            ),
            "{T}: Target Assembly-Worker creature gets +1/+1"
        );
        assert_eq!(
            replace_self_name(
                "put a loyalty counter on each Garruk you control",
                "Garruk",
                true
            ),
            "put a loyalty counter on each Garruk you control"
        );
        assert_eq!(
            replace_self_name(
                "When Icingdeath dies, create Icingdeath, Frost Tongue, a token",
                "Icingdeath",
                false
            ),
            "When ~ dies, create Icingdeath, Frost Tongue, a token"
        );
    }

    #[test]
    fn gendered_pronouns() {
        assert_eq!(
            neuter_pronouns("~'s owner shuffles him into their library."),
            "~'s owner shuffles it into their library."
        );
        assert_eq!(
            neuter_pronouns("As long as ~ has seven counters on him, he's a 7/7 Dragon"),
            "As long as ~ has seven counters on it, it's a 7/7 Dragon"
        );
        assert_eq!(
            neuter_pronouns("put a counter on her. Then she deals damage equal to her power"),
            "put a counter on it. Then it deals damage equal to its power"
        );
        assert_eq!(
            neuter_pronouns("Sarkhan deals damage to himself"),
            "Sarkhan deals damage to itself"
        );
        assert_eq!(neuter_pronouns("other Heroes"), "other Heroes");
        assert_eq!(
            neuter_pronouns("She's a land named Moon."),
            "It's a land named Moon."
        );
    }

    #[test]
    fn plural_names() {
        assert_eq!(
            singular_self("When ~ enter, if they're not a token, create two tokens that are copies of them, except the tokens aren't legendary."),
            "When ~ enters, if it's not a token, create two tokens that are copies of it, except the tokens aren't legendary."
        );
        assert_eq!(
            singular_self("When ~ die, if they were a creature, return them to the battlefield. They're an artifact."),
            "When ~ dies, if it was a creature, return it to the battlefield. It's an artifact."
        );
        assert_eq!(
            singular_self("Each player discards their hand."),
            "Each player discards their hand."
        );
    }
}
