//! Deck-construction abilities that apply only when their card is the deck's commander
//! (CR 903.5e; usually after the ability word rulebreaker, CR 207.2c), as the
//! [`DeckRule`]s of `commander_rules.rs`:
//!
//! - "A deck with this commander can have [cards] of any color identity[ and any basic land
//!   cards]." (Seluma, Light of Aysen; The Everforger; Maular, the Next Evolution)
//! - "A deck with this commander can have any land cards." (Grizzlegom, Hurloon Hero)
//! - "If ~ is your commander, the color identity of [cards] in your deck can include one
//!   color of your choice not in your commander's color identity[, and your deck can have any
//!   basic land cards]." (Tolabow, Loch Rascal)
//! - "A deck with this commander has no maximum deck size." (Whtz, the Bibliophile)
//!
//! "If ~ is your commander, your deck ..." says the same as "A deck with this commander ...".

use super::AbilityPattern;
use crate::ability::*;
use crate::commander_rules::{deck_rules_ability, CardKind, DeckRule};
use crate::oracle::phrases::{end, parse_number};
use crate::oracle::CompileContext;

/// "7 or greater", "3 or less", "5".
fn mana_value(s: &str) -> Option<(Cmp, u32)> {
    let (n, cmp) = match (s.strip_suffix(" or greater"), s.strip_suffix(" or less")) {
        (Some(n), _) => (n, Cmp::Ge),
        (_, Some(n)) => (n, Cmp::Le),
        _ => (s, Cmp::Eq),
    };
    Some((cmp, n.parse().ok()?))
}

/// "[types] cards[ with mana value N or greater]", the types a list joined by "and" ("artifact
/// creature and Equipment", "instant, sorcery, and Aura"): the kinds, one for each.
fn card_kinds(s: &str) -> Option<Vec<CardKind>> {
    let (types, mv) = match s.split_once(" cards with mana value ") {
        Some((types, mv)) => (types, Some(mana_value(mv)?)),
        None => (s.strip_suffix(" cards")?, None),
    };
    let (list, last) = match types.split_once(", and ") {
        // A list of three or more.
        Some((list, last)) if list.contains(", ") => (list, Some(last)),
        Some(_) => return None,
        None => match types.split_once(" and ") {
            Some((a, b)) if !types.contains(", ") => (a, Some(b)),
            Some(_) => return None,
            None => (types, None),
        },
    };
    if last.is_none() && list.contains(", ") {
        return None;
    }
    list.split(", ")
        .chain(last)
        .map(|words| CardKind::parse(words, mv))
        .collect()
}

/// "any basic land cards", "any land cards".
fn any_cards(s: &str) -> Option<DeckRule> {
    card_kinds(s.strip_prefix("any ")?).map(DeckRule::Any)
}

/// After "a deck with this commander " or "if ~ is your commander, your deck ".
fn deck_with_this_commander(r: &str) -> Option<Vec<DeckRule>> {
    if r == "has no maximum deck size" {
        return Some(vec![DeckRule::NoMaximumSize]);
    }
    let r = r.strip_prefix("can have ")?;
    let Some((cards, rest)) = r.split_once(" of any color identity") else {
        return Some(vec![any_cards(r)?]);
    };
    let mut rules = vec![DeckRule::AnyColorIdentity(card_kinds(cards)?)];
    if !rest.is_empty() {
        rules.push(any_cards(rest.strip_prefix(" and ")?)?);
    }
    Some(rules)
}

/// After "if ~ is your commander, ".
fn if_your_commander(r: &str) -> Option<Vec<DeckRule>> {
    if let Some(r) = r.strip_prefix("your deck ") {
        return deck_with_this_commander(r);
    }
    let r = r.strip_prefix("the color identity of ")?;
    let (cards, r) = r.split_once(" in your deck can include ")?;
    let (n, r) = parse_number(r)?;
    let colors = u8::try_from(n.as_const()?).ok().filter(|n| *n > 0)?;
    let r = r.strip_prefix(if colors == 1 { "color" } else { "colors" })?;
    let rest = r.strip_prefix(" of your choice not in your commander's color identity")?;
    let mut rules = vec![DeckRule::ChosenColors {
        colors,
        of: card_kinds(cards)?,
    }];
    if !rest.is_empty() {
        rules.push(any_cards(rest.strip_prefix(", and your deck can have ")?)?);
    }
    Some(rules)
}

fn deck_rules(block: &str) -> Option<Vec<DeckRule>> {
    let l = crate::oracle::strip_ability_word(block.trim()).to_lowercase();
    let l = end(&l);
    if let Some(r) = l.strip_prefix("a deck with this commander ") {
        return deck_with_this_commander(r);
    }
    if_your_commander(l.strip_prefix("if ~ is your commander, ")?)
}

fn commander_deck(block: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let s = deck_rules_ability(&deck_rules(block)?)?;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), block.trim())])
}

inventory::submit! { AbilityPattern { name: "903.5e deck construction rules of the deck's commander", priority: 100, parse: commander_deck } }

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(words: &str, mv: Option<(Cmp, u32)>) -> CardKind {
        CardKind::parse(words, mv).unwrap()
    }

    #[test]
    fn what_a_commanders_deck_can_have() {
        let basics = || DeckRule::Any(vec![kind("basic land", None)]);
        let parse = |s: &str| deck_rules(s).unwrap_or_else(|| panic!("{s}"));
        let can = |s: &str| {
            let rules = parse(&format!("A deck with this commander can have {s}."));
            let other = format!("If ~ is your commander, your deck can have {s}.");
            assert_eq!(parse(&other), rules, "{other}");
            rules
        };
        for (text, rules) in [
            (
                "creature cards with mana value 7 or greater of any color identity and any basic land cards",
                vec![DeckRule::AnyColorIdentity(vec![kind("creature", Some((Cmp::Ge, 7)))]), basics()],
            ),
            (
                "noncreature artifact cards with mana value 2 or less of any color identity",
                vec![DeckRule::AnyColorIdentity(vec![kind("noncreature artifact", Some((Cmp::Le, 2)))])],
            ),
            (
                "Angel, artifact creature, and Aura cards with mana value 3 of any color identity",
                vec![DeckRule::AnyColorIdentity(vec![
                    kind("angel", Some((Cmp::Eq, 3))),
                    kind("artifact creature", Some((Cmp::Eq, 3))),
                    kind("aura", Some((Cmp::Eq, 3))),
                ])],
            ),
            ("any land cards", vec![DeckRule::Any(vec![kind("land", None)])]),
            ("any snow land and Equipment cards", vec![DeckRule::Any(vec![kind("snow land", None), kind("equipment", None)])]),
        ] {
            assert_eq!(can(text), rules, "{text}");
        }
        assert_eq!(
            parse("If ~ is your commander, the color identity of enchantment cards in your deck can include two colors of your choice not in your commander's color identity."),
            vec![DeckRule::ChosenColors { colors: 2, of: vec![kind("enchantment", None)] }]
        );
        for text in [
            "A deck with this commander has no maximum deck size.",
            "Rulebreaker — A deck with this commander has no maximum deck size.",
            "If ~ is your commander, your deck has no maximum deck size.",
        ] {
            assert_eq!(parse(text), vec![DeckRule::NoMaximumSize], "{text}");
        }
    }

    #[test]
    fn near_misses_are_refused() {
        for text in [
            // More than one of a card, not any color identity (CR 903.5b).
            "A deck with this commander can have any number of land cards.",
            "A deck with this commander can have any cards.",
            "A deck with this commander can have cards of any color identity.",
            "A deck with this commander can have land cards.",
            "A deck with this commander can have creature cards with power 4 or greater of any color identity.",
            "A deck with this commander can have creature cards with mana value X or greater of any color identity.",
            "A deck with this commander can have creature cards with mana value 7 or greater of any color identity and basic land cards.",
            "A deck with this commander can have creature or land cards of any color identity.",
            "A deck with this commander can have Angel, Demon cards of any color identity.",
            "A deck with this commander can have only Angel cards of any color identity.",
            "A deck with this commander has no minimum deck size.",
            "A deck with this commander has a maximum deck size of 200.",
            "If ~ is your commander, the color identity of instant cards in your deck can include one color of your choice.",
            "If ~ is your commander, the color identity of instant cards in your deck can include a color of your choice not in ~'s color identity.",
            "If ~ is your commander, the color identity of instant cards in your deck can include two color of your choice not in your commander's color identity.",
            "If ~ is your commander, the color identity of instant cards in your deck can include one color of your choice not in your commander's color identity and any basic land cards.",
            "If ~ is in your deck, your deck has no maximum deck size.",
            "If ~ is your commander, your deck can have any number of Angel cards.",
            "If ~ is your commander, your deck can have Angel cards.",
        ] {
            assert_eq!(deck_rules(text), None, "{text}");
        }
    }
}
