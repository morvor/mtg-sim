//! Renderings read by a player during a game, as the text of a question
//! (`crate::prompts`): what the ability refers to is named ("P1", "Grizzly Bears") instead
//! of described ("target player", "that creature"), and the marks the comparison with
//! Oracle text reads (`~`, alternative and optional words) are resolved.

use super::effects::lower_first;
use super::nouns::possessive;
use super::*;

/// Names for what an ability refers to, as known while it's performed. `None` leaves the
/// wording to the renderer.
pub(crate) trait Naming {
    /// The objects or players a selection finds ("P1", "Grizzly Bears", "those 3 cards").
    fn selection(&self, s: &Sel) -> Option<String>;
    /// A player ("you" for the one who reads, "P1").
    fn player(&self, p: &PlayerRef) -> Option<String>;
    /// The player a relation is about ("P1" for "a creature target player controls").
    fn relation(&self, r: PlayerRel) -> Option<String>;
    /// Whether what a selection finds is on the stack or in a hidden zone: it's "put" onto the
    /// battlefield, not returned.
    fn comes_anew(&self, s: &Sel) -> bool;
}

/// Whether who `p` is depends on "each player" ("that player", "the player to their left").
pub(crate) fn of_each_player(p: &PlayerRef) -> bool {
    format!("{p:?}").contains("Iterated")
}

impl<'a> Renderer<'a> {
    /// A renderer whose references are named by `names`.
    pub(crate) fn naming(info: &'a FaceInfo, names: &'a dyn Naming) -> Renderer<'a> {
        let mut r = Renderer::new(info);
        r.names = Some(names);
        // What the triggering event was about is known.
        r.event_scope = true;
        r
    }

    /// Whether `p` is the player who reads ("you").
    pub(crate) fn is_reader(&self, p: &PlayerRef) -> bool {
        self.player_name(p).is_some_and(|s| s == "you")
    }

    /// The name for the player `p`, who isn't anyone yet within what each player does.
    pub(crate) fn player_name(&self, p: &PlayerRef) -> Option<String> {
        let unknown = self.each_in_turn && of_each_player(p);
        self.names.filter(|_| !unknown)?.player(p)
    }

    /// The player `p`, who is one the text named.
    pub(crate) fn that_player(&self, p: PlayerId) -> String {
        self.player_name(&PlayerRef::Player(p))
            .unwrap_or_else(|| "that player".into())
    }

    /// The name for the player `r` is about.
    pub(crate) fn relation_name(&self, r: PlayerRel) -> Option<String> {
        let unknown = self.each_in_turn && r == PlayerRel::Iterated;
        self.names.filter(|_| !unknown)?.relation(r)
    }

    /// The name for what `s` finds.
    pub(crate) fn selection_name(&self, s: &Sel) -> Option<String> {
        match s {
            Sel::Players(p) => self.player_name(p),
            _ => self.names?.selection(s),
        }
    }

    /// The group just mentioned that something is chosen from: "(one of) them", "(one of)
    /// those four cards".
    pub(crate) fn known_group(&self, s: &Sel) -> String {
        self.selection_name(s).unwrap_or_else(|| "them".into())
    }
}

/// `s` in plain words: the first of alternative wordings, optional words said, and the
/// object itself called `me` ("it" where it was just named).
pub(crate) fn plain(s: &str, me: &str) -> String {
    let words = first_wording(s)
        .replace(KEEP_YOU, "")
        .replace("~it's", "its")
        .replace("~it", "it")
        .replace("that-object's", "its")
        .replace("that-object", "it");
    let words = quoted_selves(&words)
        .replace("~'s", &possessive(me))
        .replace('~', me);
    // An optional phrase left out of a rendering leaves two spaces.
    let mut out = String::with_capacity(words.len());
    for w in words.split_whitespace() {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    for (a, b) in [
        (" ,", ","),
        (" .", "."),
        // Cards that aren't on the battlefield are chosen among too.
        ("a permanent among ", "one of "),
        ("permanents among ", "of "),
    ] {
        out = out.replace(a, b);
    }
    for (one, many) in [
        ("hand", "hands"),
        ("graveyard", "graveyards"),
        ("library", "libraries"),
    ] {
        let of = |z: &str| format!("their owners' {z}");
        out = out
            .replace(&of(many), &of(one))
            .replace(&of(one), &of(many));
    }
    // Whose cards those in "your" graveyard are is known.
    out.replace(
        "from your graveyard to their owners' hands",
        "from your graveyard to your hand",
    )
}

/// `s` with the object that has an ability `s` quotes named in it as such: "a Fish creature
/// token with "This token can't be blocked."" isn't about the object that creates the token.
fn quoted_selves(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for (i, part) in s.split('"').enumerate() {
        if i > 0 {
            out.push('"');
        }
        if i % 2 == 0 || !part.contains('~') {
            out.push_str(part);
            continue;
        }
        let clause = out.rsplit(". ").next().unwrap_or_default();
        let me = match clause.contains(" token") {
            true => "this token",
            false => "this permanent",
        };
        let named = part.replace('~', me);
        match part.starts_with('~') {
            true => out.push_str(&capitalize(&named)),
            false => out.push_str(&named),
        }
    }
    out
}

/// The instructions `s` that follow "if you do", as one sentence: "draw a card, then create
/// two Treasure tokens". In a sentence of its own, the second reads as followed whatever
/// the answer is.
pub(crate) fn in_one_sentence(s: &str) -> String {
    /// What begins a sentence with a condition of its own, or about the one before it.
    const APART: [&str; 7] = ["at", "if", "otherwise", "until", "when", "whenever", "X"];
    /// Words with a capital only at the beginning of a sentence, if a word without one
    /// follows ("The copy", not "The Mindskinner").
    const BEGIN: [&str; 9] = [
        "All", "Each", "For", "It", "That", "The", "They", "Those", "You",
    ];
    let (mut depth, mut quoted) = (0usize, false);
    let mut parts = vec![];
    let mut from = 0;
    for (i, c) in s.char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '"' => quoted = !quoted,
            '.' if depth == 0 && !quoted && s[i..].starts_with(". ") => {
                parts.push(&s[from..i]);
                from = i + 2;
            }
            _ => {}
        }
    }
    parts.push(&s[from..]);
    let mut parts = parts.into_iter();
    let mut out = parts.next().unwrap_or_default().to_string();
    let mut one = true;
    for p in parts {
        let begins = p.split([' ', ',']).next().unwrap_or_default();
        // What follows such a sentence may be about its condition too.
        one &= !APART.contains(&begins);
        out.push_str(match (one, begins) {
            (false, _) => ". ",
            (true, "then") => ", ",
            // (About how the one before it is done.)
            (true, "It" | "They") if p.ends_with("can't be regenerated") => ", and ",
            (true, _) => ", then ",
        });
        let next = p[begins.len()..].trim_start();
        if one && BEGIN.contains(&begins) && next.starts_with(char::is_lowercase) {
            out.push_str(&lower_first(p));
        } else {
            out.push_str(p);
        }
    }
    out
}

/// Whether `s` is a whole text: a part that isn't said leaves a clause without its end
/// ("If you do,.").
pub(crate) fn whole(s: &str) -> bool {
    const TORN: [&str; 8] = [",.", ",,", "..", ". ,", "? ,", ": .", " .", "  "];
    !s.trim().is_empty()
        && !TORN.iter().any(|t| s.contains(t))
        && !s.trim_end().ends_with([',', ':', '—'])
}

/// The verbs of instructions as someone other than the reader follows them.
const FOLLOWED: [&str; 48] = [
    "adds",
    "assigns",
    "attacks",
    "becomes",
    "blocks",
    "casts",
    "chooses",
    "connives",
    "copies",
    "creates",
    "deals",
    "destroys",
    "discards",
    "doubles",
    "draws",
    "endures",
    "enters",
    "exiles",
    "explores",
    "fights",
    "flips",
    "gains",
    "gets",
    "has",
    "investigates",
    "is",
    "loses",
    "manifests",
    "mills",
    "pays",
    "phases",
    "plays",
    "puts",
    "regenerates",
    "removes",
    "returns",
    "reveals",
    "sacrifices",
    "scries",
    "searches",
    "shuffles",
    "skips",
    "surveils",
    "taps",
    "transforms",
    "turns",
    "unattaches",
    "untaps",
];

/// The words a clause with a subject of its own begins with (or a name).
const SUBJECTS: [&str; 9] = [
    "each",
    "that",
    "those",
    "it",
    "they",
    "target",
    "another",
    "all",
    "creatures",
];

/// What a player may have others do as an offer says it: "you may have P1 discard a card",
/// from "you may P1 discards a card"; "you may have it get +2/+0 and gain haste", from "you
/// may have it gets +2/+0 and gains haste".
pub(crate) fn offered(s: &str) -> String {
    s.split_inclusive(". ")
        .map(|sentence| {
            let Some((who, does)) = sentence.split_once(" may ") else {
                return sentence.to_string();
            };
            let first = does.split(' ').next().unwrap_or("");
            let does = match does.strip_prefix("have ") {
                Some(d) => d,
                None if first.starts_with(char::is_uppercase) || SUBJECTS.contains(&first) => does,
                None => return sentence.to_string(),
            };
            format!("{who} may have {}", unfollowed(does))
        })
        .collect()
}

/// What a player has another do to pay a cost: "have P1 draw a card", from "have P1 draws a
/// card".
pub(crate) fn had(s: &str) -> String {
    match s.strip_prefix("have ") {
        Some(does) => format!("have {}", unfollowed(does)),
        None => s.to_string(),
    }
}

/// "P1 discard a card and lose 1 life", from "P1 discards a card and loses 1 life".
fn unfollowed(clause: &str) -> String {
    let words: Vec<&str> = clause.split(' ').collect();
    let mut out: Vec<String> = Vec::with_capacity(words.len());
    let (mut found, mut over) = (false, false);
    for (i, w) in words.iter().enumerate() {
        let after = i.checked_sub(1).map(|j| words[j]);
        // (A quoted ability, or what a value is, isn't what the subject does.)
        over |= matches!(*w, "where" | "if" | "unless") || w.starts_with('"');
        let next = match found {
            false => i > 0,
            true => after.is_some_and(|a| matches!(a, "and" | "then" | "or") || a.ends_with(',')),
        };
        if next && !over && FOLLOWED.contains(w) {
            found = true;
            out.push(match *w {
                "is" => "be".into(),
                _ => super::each_player::base_form(w),
            });
        } else {
            out.push(w.to_string());
        }
    }
    out.join(" ")
}

/// Resolves `{alt:a|b}` to `a` and `{opt:x}` to `x`; other braces are mana symbols.
fn first_wording(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let alt = rest.starts_with("{alt:");
        if !alt && !rest.starts_with("{opt:") {
            out.push('{');
            rest = &rest[1..];
            continue;
        }
        let body = &rest["{alt:".len()..];
        // The closing brace, and the first `|` between alternatives.
        let (mut depth, mut end, mut bar) = (0usize, body.len(), None);
        for (j, c) in body.char_indices() {
            match c {
                '{' => depth += 1,
                '}' if depth == 0 => {
                    end = j;
                    break;
                }
                '}' => depth -= 1,
                '|' if depth == 0 && alt && bar.is_none() => bar = Some(j),
                _ => {}
            }
        }
        out.push_str(&first_wording(&body[..bar.unwrap_or(end)]));
        rest = body.get(end + 1..).unwrap_or("");
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{in_one_sentence, offered, plain, whole};

    #[test]
    fn the_first_wording_is_said() {
        for (s, want) in [
            ("draw a card", "draw a card"),
            (
                "{alt:that player|they} {alt:discards {opt:up to} {2}|pays {W}} a card",
                "that player discards up to {2} a card",
            ),
            (
                "sacrifice ~. If you do, ~it deals 2 damage",
                "sacrifice Mogg Fanatic. If you do, it deals 2 damage",
            ),
            (
                "~'s power and ~it's toughness",
                "Mogg Fanatic's power and its toughness",
            ),
            ("tap {opt:} it .", "tap it."),
            (
                "~ creates a token with \"~ can't block.\" and \"Sacrifice ~: Add {C}.\"",
                "Mogg Fanatic creates a token with \"This token can't block.\" and \
                 \"Sacrifice this token: Add {C}.\"",
            ),
            (
                "create a token. ~ gains \"When ~'s power is 5, untap ~.\"",
                "create a token. Mogg Fanatic gains \"When this permanent's power is 5, \
                 untap this permanent.\"",
            ),
            (
                "return ~ {opt:from your graveyard} to their owners' hand",
                "return Mogg Fanatic from your graveyard to your hand",
            ),
            (
                "return up to two permanents among those five cards to their owners' hand",
                "return up to two of those five cards to their owners' hands",
            ),
        ] {
            assert_eq!(plain(s, "Mogg Fanatic"), want);
        }
    }

    #[test]
    fn what_follows_if_you_do_is_one_sentence() {
        for (s, want) in [
            (
                "destroy Grizzly Bears. It can't be regenerated",
                "destroy Grizzly Bears, and it can't be regenerated",
            ),
            (
                "copy it. The Mindskinner gets +1/+1. The copy gains haste",
                "copy it, then The Mindskinner gets +1/+1, then the copy gains haste",
            ),
            (
                "draw a card. if you control a Swamp, You lose 1 life. You gain 1 life",
                "draw a card. if you control a Swamp, You lose 1 life. You gain 1 life",
            ),
        ] {
            assert_eq!(in_one_sentence(s), want);
        }
    }

    #[test]
    fn a_torn_text_isnt_whole() {
        for s in ["If you do,.", "Draw a card. If X is 0,", "Pay {1}, .", ""] {
            assert!(!whole(s), "{s:?}");
        }
        assert!(whole("Pay {1}? If you do, draw a card."));
    }

    #[test]
    fn an_offer_has_others_do_it() {
        for (s, want) in [
            ("You may draw a card.", "You may draw a card."),
            (
                "You may P1 discards a card. If you do, P1 loses 1 life.",
                "You may have P1 discard a card. If you do, P1 loses 1 life.",
            ),
            (
                "You may have Mogg Fanatic gets +2/+0 and gains haste until end of turn.",
                "You may have Mogg Fanatic get +2/+0 and gain haste until end of turn.",
            ),
            (
                "You may have it deals X damage to P1, where X is its power.",
                "You may have it deal X damage to P1, where X is its power.",
            ),
            (
                "You may search your library for a card.",
                "You may search your library for a card.",
            ),
        ] {
            assert_eq!(offered(s), want);
        }
    }
}
