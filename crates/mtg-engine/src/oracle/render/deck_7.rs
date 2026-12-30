//! The deck-construction abilities of a commander (CR 903.5e, `commander_rules::DeckRule`) and
//! conditions on a player's starting deck (CR 103.2a), in words.

use super::*;
use crate::commander_rules::{CardKind, DeckRule};

/// "creature cards with mana value 7 or greater", "artifact creature and Equipment cards".
fn card_kinds(kinds: &[CardKind]) -> Option<String> {
    let first = kinds.first()?;
    // One mana value said of all of them.
    if kinds.iter().any(|k| k.mana_value != first.mana_value) {
        return None;
    }
    // Card types and supertypes are lowercase, subtypes capitalized.
    let word = |w: &String| {
        let plain = w.strip_prefix("non").unwrap_or(w);
        if [w.as_str(), plain]
            .iter()
            .any(|w| CardType::from_word(w).is_some() || Supertype::from_word(w).is_some())
        {
            w.clone()
        } else {
            capitalize(w)
        }
    };
    let types: Vec<String> = kinds
        .iter()
        .map(|k| k.words.iter().map(word).collect::<Vec<_>>().join(" "))
        .collect();
    let mana_value = match first.mana_value {
        None => String::new(),
        Some((Cmp::Ge, n)) => format!(" with mana value {n} or greater"),
        Some((Cmp::Le, n)) => format!(" with mana value {n} or less"),
        Some((Cmp::Eq, n)) => format!(" with mana value {n}"),
        Some(_) => return None,
    };
    Some(format!("{} cards{mana_value}", join_list(&types, "and")))
}

impl Renderer<'_> {
    /// "a deck with this commander can have Angel cards of any color identity and any basic
    /// land cards", "a deck with this commander has no maximum deck size", ...
    pub(crate) fn commander_deck_rules(&mut self, rules: &[DeckRule]) -> Option<String> {
        let any = |r: &[DeckRule]| match r {
            [] => Some(None),
            [DeckRule::Any(k)] => Some(Some(format!("any {}", card_kinds(k)?))),
            _ => None,
        };
        let m = self.me();
        Some(match rules {
            [DeckRule::NoMaximumSize] => format!(
                "{{alt:a deck with this commander has no maximum deck size|if {m} is your commander, your deck has no maximum deck size}}"
            ),
            [DeckRule::AnyColorIdentity(k), rest @ ..] => {
                let and = any(rest)?.map_or(String::new(), |a| format!(" and {a}"));
                format!(
                    "a deck with this commander can have {} of any color identity{and}",
                    card_kinds(k)?
                )
            }
            [DeckRule::ChosenColors { colors, of }, rest @ ..] => {
                let and = any(rest)?
                    .map_or(String::new(), |a| format!(", and your deck can have {a}"));
                let n = number_word(*colors as i32);
                let color = if *colors == 1 { "color" } else { "colors" };
                format!(
                    "if {m} is your commander, the color identity of {} in your deck can include {n} {color} of your choice not in your commander's color identity{and}",
                    card_kinds(of)?
                )
            }
            rest => format!("a deck with this commander can have {}", any(rest)??),
        })
    }

    /// "you had 200 or more cards in your starting deck".
    pub(crate) fn starting_deck_condition(&mut self, c: &Condition) -> Option<String> {
        let Condition::Compare(Value::Custom(name), cmp, Value::Const(n)) = c else {
            return None;
        };
        if name != crate::kw::starting_deck::CARDS_IN_STARTING_DECK {
            return None;
        }
        let n = number_word(*n);
        let n = match cmp {
            Cmp::Ge => format!("{n} or more"),
            Cmp::Le => format!("{n} or fewer"),
            Cmp::Eq => format!("exactly {n}"),
            _ => return None,
        };
        Some(format!("you had {n} cards in your starting deck"))
    }
}
