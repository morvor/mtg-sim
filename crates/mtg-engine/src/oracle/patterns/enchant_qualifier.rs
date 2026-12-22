//! "with enchant creature" after an object phrase (CR 702.5a: the enchant keyword's
//! parameter): "Aura spells with enchant creature" (Rootwater Shaman), "an Aura card with
//! enchant creature" (the search grammar has its own copy for searches).

use super::FilterSuffixPattern;
use crate::ability::*;

fn with_enchant_creature<'a>(s: &'a str, _f: &Filter) -> Option<(Filter, &'a str)> {
    let r = s.strip_prefix("with enchant creature")?;
    if !(r.is_empty() || r.starts_with(' ') || r.starts_with(',')) {
        return None;
    }
    Some((
        Filter::Custom(crate::search_rules::ENCHANT_CREATURE.into()),
        r.trim_start(),
    ))
}

inventory::submit! { FilterSuffixPattern { name: "with enchant creature", priority: 100, parse: with_enchant_creature } }

/// A qualifier after the noun of "[kind] spells [qualifier]" ("Aura spells with enchant
/// creature"): the filter the suffix patterns make of all of it, or `None`.
pub(crate) fn spells_qualifier(q: &str, base: &Filter) -> Option<Filter> {
    super::filter_suffix_patterns().iter().find_map(|p| {
        let (f, rest) = (p.parse)(q, base)?;
        rest.trim().is_empty().then_some(f)
    })
}
