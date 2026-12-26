//! The hidden cards a decision shows are those the effect being followed entitles the
//! player to (CR 400.2, 401.2, 401.5, 701.20, 701.22a, 701.23a, 701.25a;
//! `docs/PROPERTIES.md`, property 13). Checked at every decision of the hidden-information
//! games ([`crate::hidden`]).
//!
//! What an effect entitles a player to is read here from the Oracle texts of what's
//! resolving (and of what the decision is for), never from the engine's compiled effects:
//!
//! * "search [a] library" (CR 701.23a): any card of that library. When the text says what to
//!   search for in plain types ("a basic land card", "an instant or sorcery card"), the
//!   cards offered must be exactly the library's cards of that description;
//! * "look at", "reveal", "scry N", "surveil N" (CR 701.20e, 701.22a, 701.25a) and the
//!   keywords and keyword actions that say so (hideaway N, ripple N, fateseal N, explore,
//!   clash, manifest dread): the top cards of a library, no more than the number the text
//!   gives, and for a scry or surveil exactly that many (or the whole library);
//! * "reveal cards from the top ... until": the top cards, any number of them;
//! * otherwise, no card of a library. A player who may play or cast the top card of a
//!   library (CR 401.5) is offered that card only.
//!
//! The same goes for another player's hand: its cards are offered only by an effect that
//! mentions a hand. And between spells and abilities (a priority decision with an empty
//! stack), the only card of a library a player can see is its top one, with some object
//! saying so.

use mtg_engine::decision::{Action, Decision};
use mtg_engine::object::{Characteristics, StackKind, Zone};
use mtg_engine::types::{CardType, Supertype};
use mtg_engine::{Game, ObjectId, PlayerId};
use std::collections::BTreeMap;

/// How many cards of the top of a library a text lets a player see.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Count {
    N(usize),
    /// A number the text leaves to the game (X, "that many", "until").
    Any,
}

/// What the texts entitle a player to see of libraries.
#[derive(Debug, Default)]
struct Entitled {
    search: bool,
    top: Vec<Count>,
    /// Of `top`, the numbers of scries, surveils and fateseals.
    looked: Vec<Count>,
}

fn number(w: &str) -> Option<Count> {
    const WORDS: [&str; 14] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen",
    ];
    let w = w.trim_matches(|c: char| !c.is_alphanumeric());
    if let Some(n) = WORDS.iter().position(|x| *x == w) {
        return Some(Count::N(n));
    }
    if let Ok(n) = w.parse() {
        return Some(Count::N(n));
    }
    // "top x cards", "top that many cards", "scry x".
    matches!(w, "x" | "that" | "n" | "twenty" | "fifteen" | "a").then_some(Count::Any)
}

/// The numbers following each occurrence of `word` in `text`.
fn numbers_after(text: &str, word: &str) -> Vec<Count> {
    text.match_indices(word)
        .filter(|(i, _)| {
            !text[..*i]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric())
        })
        .filter_map(|(i, _)| number(text[i + word.len()..].split_whitespace().next()?))
        .collect()
}

fn read(texts: &[String]) -> Entitled {
    let mut e = Entitled::default();
    for t in texts {
        // CR 702.29e (landcycling), 702.53 (transmute), 702.124i (partner with).
        e.search |= (t.contains("search") && t.contains("librar"))
            || [
                "landcycling",
                "plainscycling",
                "islandcycling",
                "swampcycling",
            ]
            .iter()
            .chain(&[
                "mountaincycling",
                "forestcycling",
                "wizardcycling",
                "slivercycling",
            ])
            .chain(&["transmute", "partner with"])
            .any(|k| t.contains(k));
        for (i, _) in t.match_indices("top ") {
            let mut words = t[i + 4..].split_whitespace();
            let first = words.next().unwrap_or("");
            if first.starts_with("card") {
                e.top.push(Count::N(1));
            } else if let Some(n) = number(first) {
                e.top.push(n);
            }
        }
        if t.contains("until") && (t.contains("reveal") || t.contains("exile")) {
            e.top.push(Count::Any);
        }
        for w in ["scry", "surveil", "fateseal", "scries", "surveils"] {
            let n = numbers_after(t, w);
            e.looked.extend(&n);
            e.top.extend(n);
        }
        for w in ["hideaway", "ripple"] {
            e.top.extend(numbers_after(t, w));
        }
        for (w, n) in [("explore", 1), ("clash", 1), ("manifest dread", 2)] {
            if t.contains(w) {
                e.top.push(Count::N(n));
            }
        }
    }
    e
}

/// The Oracle texts, lowercased, of an object: its card's and its abilities'.
fn object_texts(g: &Game, id: ObjectId, out: &mut Vec<String>) {
    let o = g.obj(id);
    out.push(o.chars.rules_text.to_lowercase());
    out.extend(o.chars.abilities.iter().map(|a| a.text.to_lowercase()));
    if let Some(def) = &o.card {
        out.extend(def.faces.iter().map(|f| f.chars.rules_text.to_lowercase()));
    }
    match o.stack.as_deref().map(|s| &s.kind) {
        Some(
            StackKind::Activated { source, ability } | StackKind::Triggered { source, ability },
        ) => {
            out.push(ability.text.to_lowercase());
            if *source != id {
                object_texts(g, *source, out);
            }
        }
        _ => {}
    }
}

/// The texts of what's being followed: what the decision is for and what's resolving.
fn texts_for(g: &Game, d: &Decision) -> Vec<String> {
    let source = match d {
        Decision::ChooseTargets { source, .. } => Some(*source),
        Decision::ChooseEntities { source, .. } => *source,
        _ => None,
    };
    let mut v = Vec::new();
    for id in source.iter().chain(g.stack.last()) {
        object_texts(g, *id, &mut v);
    }
    v.sort();
    v.dedup();
    v
}

/// The Oracle texts of everything public.
fn public_texts(g: &Game) -> Vec<String> {
    let mut v = Vec::new();
    let graveyards = g.players.iter().flat_map(|p| &p.graveyard);
    for id in g
        .battlefield
        .iter()
        .chain(&g.command)
        .chain(&g.stack)
        .chain(&g.exile)
        .chain(graveyards)
    {
        object_texts(g, *id, &mut v);
    }
    v
}

/// A description of cards in plain types: "basic", and alternatives each of which is card
/// types and basic land types that must all be there.
struct Types {
    basic: bool,
    any_of: Vec<Vec<String>>,
}

const LAND_TYPES: [&str; 5] = ["plains", "island", "swamp", "mountain", "forest"];

fn card_type(w: &str) -> Option<CardType> {
    Some(match w {
        "artifact" => CardType::Artifact,
        "creature" => CardType::Creature,
        "enchantment" => CardType::Enchantment,
        "instant" => CardType::Instant,
        "sorcery" => CardType::Sorcery,
        "land" => CardType::Land,
        "planeswalker" => CardType::Planeswalker,
        _ => return None,
    })
}

impl Types {
    fn matches(&self, c: &Characteristics) -> bool {
        (!self.basic || c.has_supertype(Supertype::Basic))
            && self.any_of.iter().any(|all| {
                all.iter().all(|w| match card_type(w) {
                    Some(t) => c.is(t),
                    None => {
                        let mut name = w.clone();
                        name[..1].make_ascii_uppercase();
                        c.has_subtype(&name)
                    }
                })
            })
    }
}

/// What the single search of the texts looks for, if it's described by plain types alone.
fn searched_for(texts: &[String]) -> Option<Types> {
    // Several texts describe the same card or ability: they must agree on one search.
    let mut found: Option<&str> = None;
    for t in texts {
        // "Plainscycling {2}, islandcycling {2} (... Search your library for a Plains or Island
        // card ...)": each of the two abilities looks for its own (CR 702.29e).
        if t.matches("cycling {").count() > 1 {
            return None;
        }
        if t.matches("search").count() > t.matches("search your library for ").count() {
            return None;
        }
        for (i, m) in t.match_indices("search your library for ") {
            let rest = &t[i + m.len()..];
            let end = rest.find(" card")?;
            let after = rest[end + 5..].trim_start_matches('s');
            // ("... an Island card, a Swamp card, and a Mountain card" looks for three.)
            let more = after.starts_with(", a ") || after.starts_with(", an ");
            if !(after.starts_with(',') || after.starts_with('.') || after.starts_with(" and put"))
                || after.contains("another")
                || more
            {
                return None;
            }
            match found {
                Some(f) if f != &rest[..end] => return None,
                _ => found = Some(&rest[..end]),
            }
        }
    }
    let mut t = Types {
        basic: false,
        any_of: vec![vec![]],
    };
    let text = found?.replace(',', " or ").replace("and/or", "or");
    let mut words: Vec<&str> = text.split_whitespace().collect();
    if words.starts_with(&["up", "to"]) {
        words.drain(..2);
    }
    if number(words.first()?).is_some() || matches!(words[0], "an" | "a") {
        words.remove(0);
    }
    for w in words {
        match w {
            "basic" if t.any_of == [Vec::<String>::new()] => t.basic = true,
            "or" => t.any_of.push(vec![]),
            w if card_type(w).is_some() || LAND_TYPES.contains(&w) => {
                t.any_of.last_mut()?.push(w.to_string());
            }
            _ => return None,
        }
    }
    t.any_of.retain(|a| !a.is_empty());
    (!t.any_of.is_empty()).then_some(t)
}

/// What the checks did, by kind.
#[derive(Clone, Debug, Default)]
pub struct Shown {
    pub counts: BTreeMap<&'static str, u64>,
}

impl Shown {
    pub fn merge(&mut self, o: &Shown) {
        for (k, n) in &o.counts {
            *self.counts.entry(k).or_default() += n;
        }
    }

    fn count(&mut self, k: &'static str) {
        *self.counts.entry(k).or_default() += 1;
    }
}

/// The card's place in its owner's library, 0 being the top.
fn place(g: &Game, q: PlayerId, id: ObjectId) -> Option<usize> {
    g.player(q).library.iter().rev().position(|c| *c == id)
}

/// Checks the hidden cards that `d` shows `p`. `Err` says what's shown without a reason.
pub fn check(g: &Game, p: PlayerId, d: &Decision, done: &mut Shown) -> Result<(), String> {
    let name = |id: ObjectId| g.obj(id).chars.name.to_string();
    if let Decision::Priority { actions } = d {
        return check_priority(g, p, actions, done);
    }
    let shown: Vec<ObjectId> = match d {
        Decision::ChooseEntities { candidates, .. }
        | Decision::ChooseTargets { candidates, .. } => {
            candidates.iter().filter_map(|e| e.object()).collect()
        }
        Decision::Scry { cards } | Decision::Surveil { cards } => cards.clone(),
        _ => return Ok(()),
    };
    let mut libraries: BTreeMap<u8, Vec<ObjectId>> = BTreeMap::new();
    let mut hand: Option<ObjectId> = None;
    for id in shown {
        match g.obj(id).zone {
            Zone::Library(q) => libraries.entry(q.0).or_default().push(id),
            Zone::Hand(q) if q != p => hand = Some(id),
            _ => {}
        }
    }
    if libraries.is_empty() && hand.is_none() {
        return Ok(());
    }
    let mut texts = texts_for(g, d);
    let wrong = |what: String, texts: &[String]| {
        Err(format!(
            "turn {}, a decision of P{}: {what}; the texts: {}",
            g.turn.number,
            p.0,
            texts.join(" | ").replace('\n', " / ")
        ))
    };
    if let Some(c) = hand {
        done.count("cards of another player's hand");
        if !texts.iter().any(|t| t.contains("hand")) {
            return wrong(
                format!("{} of another player's hand is offered (CR 402.3)", name(c)),
                &texts,
            );
        }
    }
    if libraries.is_empty() {
        return Ok(());
    }
    let mut e = read(&texts);
    let public = public_texts(g);
    // A replacement effect changing how many cards are looked at ("if you would scry a
    // number of cards, scry that many cards plus one instead").
    let changed = [
        "would scry",
        "would surveil",
        "would look at",
        "while you're scrying",
    ]
    .iter()
    .chain(&[
        "additional cards each time you surveil",
        "each time you surveil",
    ])
    .any(|w| public.iter().any(|t| t.contains(w)));
    if changed {
        e.top.push(Count::Any);
    }
    // Nothing being followed says anything of a library: a rule or an effect that isn't on
    // the stack does (a permanent entering, a replacement effect).
    if !e.search && e.top.is_empty() {
        done.count("explained by an object that isn't being followed");
        e = read(&public);
        texts = vec!["(everything public)".into()];
    }
    for (q, cards) in libraries {
        let q = PlayerId(q);
        let size = g.player(q).library.len();
        let mut places: Vec<usize> = cards.iter().filter_map(|c| place(g, q, *c)).collect();
        places.sort_unstable();
        let last = places.last().copied().unwrap_or(0);
        let top = e.top.iter().any(|n| match n {
            Count::N(n) => last < *n,
            Count::Any => true,
        });
        if let Decision::Scry { .. } | Decision::Surveil { .. } = d {
            done.count("scry, surveil and fateseal");
            let exact = changed
                || e.looked.iter().any(|n| match n {
                    Count::N(n) => places.len() == size.min(*n),
                    Count::Any => true,
                });
            if !exact || places != (0..places.len()).collect::<Vec<_>>() {
                return wrong(
                    format!(
                        "the cards looked at are those in places {places:?} of a library of \
                         {size} (CR 701.22a, 701.25a)"
                    ),
                    &texts,
                );
            }
        } else if e.search {
            // CR 701.23a, 701.23f: the whole library, or its top cards under an effect that
            // says so (Aven Mindcensor).
            let portion = public.iter().any(|t| t.contains("search the top"));
            match searched_for(&texts).filter(|_| q == p && !portion && !top) {
                Some(t) => {
                    done.count("searches for cards of plain types");
                    let expected = g
                        .player(q)
                        .library
                        .iter()
                        .filter(|c| t.matches(&g.obj(**c).chars))
                        .count();
                    if let Some(c) = cards.iter().find(|c| !t.matches(&g.obj(**c).chars)) {
                        return wrong(
                            format!("the search offers {} (CR 701.23a)", name(*c)),
                            &texts,
                        );
                    }
                    if cards.len() != expected {
                        return wrong(
                            format!(
                                "the search offers {} of the library's {expected} cards of \
                                 its description (CR 701.23a)",
                                cards.len()
                            ),
                            &texts,
                        );
                    }
                }
                None => done.count("other searches"),
            }
        } else if top {
            done.count("cards looked at or revealed from the top");
        } else {
            return wrong(
                format!(
                    "the cards in places {places:?} of P{}'s library are offered (CR 401.2)",
                    q.0
                ),
                &texts,
            );
        }
        // "Your library" isn't another player's.
        if q != p
            && !texts.iter().chain(&public).any(|t| {
                (t.contains("librar") || t.contains("fateseal"))
                    && ["opponent", "player", "their", "owner", "fateseal"]
                        .iter()
                        .any(|w| t.contains(w))
            })
        {
            return wrong(format!("cards of P{}'s library are offered", q.0), &texts);
        }
    }
    Ok(())
}

/// A priority decision: the top card of a library can be played or cast if something says
/// so, and with an empty stack the only library card in sight is a top one something shows
/// (CR 401.2, 401.5).
fn check_priority(
    g: &Game,
    p: PlayerId,
    actions: &[Action],
    done: &mut Shown,
) -> Result<(), String> {
    let mut seen: Vec<(PlayerId, ObjectId, &str)> = Vec::new();
    for a in actions {
        let card = match a {
            Action::Cast { card, .. } | Action::PlayLand { card } => *card,
            Action::Activate { source, .. } => *source,
            Action::Special(s) => match s.object() {
                Some(o) => o,
                None => continue,
            },
            _ => continue,
        };
        if let Zone::Library(q) = g.obj(card).zone {
            seen.push((q, card, "can be played or used"));
        }
    }
    if g.stack.is_empty() {
        for q in g.player_ids() {
            for c in &g.player(q).library {
                if crate::visibility::can_see(g, Some(p), *c) {
                    seen.push((q, *c, "is in sight"));
                }
            }
        }
    }
    if seen.is_empty() {
        return Ok(());
    }
    done.count("top cards of libraries at priority");
    let texts = public_texts(g);
    // An effect of something that has left ("until end of turn, you may ...") isn't in
    // sight itself.
    let effects = !g.rule_effects.is_empty() || !g.player_effects.is_empty();
    let shows = |t: &String| t.contains("top") && t.contains("librar");
    for (q, c, how) in seen {
        let at = place(g, q, c);
        if at != Some(0) || !(effects || texts.iter().any(shows)) {
            return Err(format!(
                "turn {}: {} {how} for P{} in place {at:?} of P{}'s library (CR 401.2, 401.5)",
                g.turn.number,
                g.obj(c).chars.name,
                p.0,
                q.0
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_lowercase()).collect()
    }

    #[test]
    fn numbers_are_read_from_the_text() {
        let e = read(&strings(&["Scry 2, then draw a card."]));
        assert_eq!(e.looked, [Count::N(2)]);
        let e = read(&strings(&["Look at the top five cards of your library."]));
        assert_eq!((e.top, e.search), (vec![Count::N(5)], false));
        let e = read(&strings(&["Reveal the top card of your library."]));
        assert_eq!(e.top, [Count::N(1)]);
        assert!(read(&strings(&["Search your library for a card."])).search);
    }

    #[test]
    fn a_search_for_plain_types_is_read() {
        let t = |s: &str| searched_for(&strings(&[s]));
        let basic = t("Search your library for a basic land card, put it into your hand.").unwrap();
        assert!(basic.basic && basic.any_of == [vec!["land".to_string()]]);
        let two = t("Search your library for an instant or sorcery card, reveal it.").unwrap();
        assert_eq!(two.any_of.len(), 2);
        // Descriptions with more to them aren't judged.
        assert!(
            t("Search your library for a creature card with mana value 2, reveal it.").is_none()
        );
        assert!(t("Search your library for a Goblin card, reveal it.").is_none());
        assert!(t(
            "Search your library for an Island card, a Swamp card, and a Mountain card. Reveal \
                   those cards, put them into your hand, then shuffle."
        )
        .is_none());
        // Two abilities described by one reminder text.
        assert!(t(
            "Plainscycling {2}, islandcycling {2} ({2}, Discard this card: Search your \
                   library for a Plains or Island card, reveal it, put it into your hand, then \
                   shuffle.)"
        )
        .is_none());
    }
}
