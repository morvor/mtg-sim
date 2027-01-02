//! "[if] you had 200 or more cards in your starting deck" (Whtz, the Bibliophile; CR 103.2a,
//! `kw/starting_deck.rs`).

use super::ConditionPattern;
use crate::ability::*;
use crate::kw::starting_deck::CARDS_IN_STARTING_DECK;
use crate::oracle::phrases::{end, parse_number};

/// "you had N or more/or fewer cards in your starting deck", "you had exactly N cards ...".
fn cards_in_starting_deck(c: &str) -> Option<Condition> {
    let r = end(c).strip_prefix("you had ")?;
    let r = r.strip_suffix(" cards in your starting deck")?;
    let (cmp, n) = if let Some(n) = r.strip_suffix(" or more") {
        (Cmp::Ge, n)
    } else if let Some(n) = r.strip_suffix(" or fewer") {
        (Cmp::Le, n)
    } else {
        (Cmp::Eq, r.strip_prefix("exactly ")?)
    };
    let (n, rest) = parse_number(n)?;
    if !rest.is_empty() {
        return None;
    }
    Some(Condition::Compare(
        Value::Custom(CARDS_IN_STARTING_DECK.into()),
        cmp,
        Value::Const(n.as_const()?),
    ))
}

inventory::submit! { ConditionPattern { name: "103.2a you had N or more cards in your starting deck", priority: 100, parse: cards_in_starting_deck } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_many_cards_the_starting_deck_had() {
        let parse = |s: &str| format!("{:?}", cards_in_starting_deck(s));
        for (text, cmp, n) in [
            (
                "you had 200 or more cards in your starting deck",
                Cmp::Ge,
                200,
            ),
            (
                "you had 60 or fewer cards in your starting deck",
                Cmp::Le,
                60,
            ),
            (
                "you had exactly 100 cards in your starting deck",
                Cmp::Eq,
                100,
            ),
        ] {
            let want = Condition::Compare(
                Value::Custom(CARDS_IN_STARTING_DECK.into()),
                cmp,
                Value::Const(n),
            );
            assert_eq!(parse(text), format!("{:?}", Some(want)), "{text}");
        }
        for text in [
            "you have 200 or more cards in your starting deck",
            "you had 200 or more cards in your deck",
            "you had 200 cards in your starting deck",
            "you had x or more cards in your starting deck",
            "you had 200 or more land cards in your starting deck",
            "an opponent had 200 or more cards in their starting deck",
            "you had 20 or more cards more than the minimum deck size in your starting deck",
        ] {
            assert_eq!(parse(text), "None", "{text}");
        }
    }
}
