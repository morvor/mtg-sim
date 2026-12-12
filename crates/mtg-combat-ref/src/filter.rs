//! Evaluating [`Filter`]s against permanents.

use crate::model::{Filter, Permanent};

impl Filter {
    /// Whether the permanent matches the filter.
    pub fn matches(&self, p: &Permanent) -> bool {
        match self {
            Filter::Any => true,
            Filter::Color(c) => p.colors.contains(c),
            Filter::Colorless => p.colors.is_empty(),
            Filter::Type(t) => p.types.contains(t),
            Filter::Subtype(s) => p.subtypes.iter().any(|x| x.eq_ignore_ascii_case(s)),
            Filter::Supertype(s) => p.supertypes.iter().any(|x| x.eq_ignore_ascii_case(s)),
            Filter::Name(n) => p.name.eq_ignore_ascii_case(n),
            Filter::Has(name) => p.abilities.iter().any(|a| a.name() == *name),
            Filter::PowerAtLeast(n) => p.power >= *n,
            Filter::PowerAtMost(n) => p.power <= *n,
            Filter::PowerGreaterThan(n) => p.power > *n,
            Filter::ToughnessAtLeast(n) => p.toughness >= *n,
            Filter::ToughnessAtMost(n) => p.toughness <= *n,
            Filter::ControlledBy(pl) => p.controller == *pl,
            Filter::Tapped => p.tapped,
            Filter::Not(f) => !f.matches(p),
            Filter::All(fs) => fs.iter().all(|f| f.matches(p)),
            Filter::AnyOf(fs) => fs.iter().any(|f| f.matches(p)),
            Filter::Ids(ids) => ids.contains(&p.id),
        }
    }
}
