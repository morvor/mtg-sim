//! "[lands] that could produce any type of mana that land could produce" (Mana Web:
//! "Whenever a land an opponent controls is tapped for mana, tap all lands that player
//! controls that could produce any type of mana that land could produce."): the types of
//! mana a permanent could produce, using any of its mana abilities (CR 106.7; Mana Web's
//! ruling: "not merely the one the player just used"). "That land" is the triggering
//! land ([`Filter::CouldProduceManaTypeOf`]).

use super::FilterSuffixPattern;
use crate::ability::*;

fn could_produce_type<'a>(s: &'a str, _f: &Filter) -> Option<(Filter, &'a str)> {
    let rest = s.strip_prefix("that could produce any type of mana that land could produce")?;
    if !(rest.is_empty() || rest.starts_with([' ', ',', '.'])) {
        return None;
    }
    Some((
        Filter::CouldProduceManaTypeOf(Box::new(Sel::TriggerObject)),
        rest,
    ))
}

inventory::submit! { FilterSuffixPattern { name: "that could produce any type of mana that land could produce", priority: 100, parse: could_produce_type } }
