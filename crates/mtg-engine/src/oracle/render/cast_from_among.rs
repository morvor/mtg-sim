//! "Look at the top six cards of your library. You may cast a spell from among them
//! without paying its mana cost. Put the rest on the bottom of your library in a random
//! order.": the cards looked at that are still in the library after the cast.

use super::nouns::Det;
use super::players::Case;
use super::*;

/// The group a cast instruction chooses its card from (`In(Var(x))`).
pub(crate) fn cast_group(e: &Effect) -> Option<Var> {
    let Effect::CastCard {
        what: Sel::Choose { filter, .. },
        ..
    } = e
    else {
        return None;
    };
    let Filter::And(v) = filter else {
        return None;
    };
    v.iter().find_map(|f| match f {
        Filter::In(s) => match s.as_ref() {
            Sel::Var(x) => Some(*x),
            _ => None,
        },
        _ => None,
    })
}

impl Renderer<'_> {
    /// "You may cast that card without paying its mana cost if that spell's mana value is 8 or
    /// less" (Breaching Dragonstorm), "... if it's an instant or sorcery spell" (Galvanoth):
    /// cards that earlier instructions moved, looked at or revealed, and what's asked of the
    /// spells they'd be cast as (CR 601.3e). Returns the cards and the condition.
    pub(crate) fn cast_if_the_spell(&mut self, what: &Sel) -> Option<(String, String)> {
        let Sel::All(Filter::And(v)) = what else {
            return None;
        };
        let [Filter::In(cards), Filter::InZone(_), asked @ ..] = v.as_slice() else {
            return None;
        };
        let named = match cards.as_ref() {
            Sel::Var(v) => *v == vars::IT,
            Sel::TopOfLibrary(PlayerRef::You, Value::Const(1)) => true,
            _ => false,
        };
        let asked = asked.iter().filter(|f| !matches!(f, Filter::Card));
        let asked: Vec<Filter> = asked.cloned().collect();
        if !named || asked.is_empty() {
            return None;
        }
        // "... if its mana value is odd" (Yennett, Cryptic Sovereign).
        use crate::oracle::patterns::zone_move_grammar::{EVEN_MANA_VALUE, ODD_MANA_VALUE};
        if let [Filter::Custom(n)] = asked.as_slice() {
            for (name, parity) in [(ODD_MANA_VALUE, "odd"), (EVEN_MANA_VALUE, "even")] {
                if n == name {
                    let cond = format!("its mana value is {parity}");
                    return Some((self.sel(cards, Case::Obj), cond));
                }
            }
        }
        let only_mana_value = matches!(asked.as_slice(), [Filter::ManaValue(..)]);
        let spell = self.spell_noun(&Filter::and(asked), Det::A);
        let cond = match spell.strip_prefix("a spell with mana value ") {
            Some(n) if only_mana_value => {
                format!("{{alt:that spell's mana value is {n}|it's {spell}}}")
            }
            _ => format!("it's {spell}"),
        };
        Some((self.sel(cards, Case::Obj), cond))
    }

    /// "Put the rest on the bottom of your library in a random order", after a cast from
    /// among the cards an earlier instruction looked at (`v[i]` is the move).
    pub(crate) fn rest_after_cast(&mut self, v: &[Effect], i: usize) -> Option<(String, usize)> {
        let Effect::Move {
            what: Sel::All(Filter::And(parts)),
            to,
        } = v.get(i)?
        else {
            return self.exiled_rest_after_cast(v, i);
        };
        let [Filter::In(g), Filter::InZone(ZoneKind::Library)] = parts.as_slice() else {
            return self.exiled_rest_after_cast(v, i);
        };
        let Sel::Var(x) = g.as_ref() else {
            return None;
        };
        // The cast just before chose among that group.
        if i == 0 || cast_group(&v[i - 1]) != Some(*x) {
            return None;
        }
        // The group is the cards a dig in your library looked at.
        let yours = v[..i].iter().any(|e| {
            matches!(
                e,
                Effect::Dig {
                    who: PlayerRef::You,
                    ..
                }
            )
        });
        if !yours || to.zone != ZoneKind::Library || to.controller.is_some() {
            return None;
        }
        let order = match to.position {
            LibraryPosition::BottomRandom => "in a random order",
            LibraryPosition::Bottom => "{opt:in any order}",
            _ => return None,
        };
        Some((
            format!("put the rest on the bottom of your library {order}"),
            1,
        ))
    }
}
