//! CR 702.73 Changeling: "Changeling" means "This object is every creature type." It's a
//! characteristic-defining ability that works everywhere, even outside the game
//! (CR 702.73a, 604.3).
//!
//! A printed changeling (or one an object has through a copy effect) comes with the
//! characteristic-defining static ability that gives the object every creature type in
//! layer 4 (see `oracle::keywords::compile_keyword`): so an effect that later removes the
//! ability (in layer 6) leaves the object every creature type, and an effect setting its
//! creature types overwrites them. That characteristic-defining ability exists only when
//! the keyword is printed, granted to a token by the effect creating it, or acquired
//! through a copy or text-changing effect (CR 604.3a). A changeling keyword any other
//! effect grants isn't a characteristic-defining ability: it's added in layer 6
//! (CR 613.1f), after creature types were determined in layer 4 (CR 613.1d), so it
//! doesn't make the object every creature type. The layer-4 flag `all_creature_types`
//! is the single source of truth.

use crate::ability::*;
use crate::object::Characteristics;
use crate::types::{is_creature_type, subtype_lists, CardType, UNLISTED_CREATURE_TYPES};
use std::collections::BTreeSet;

/// Whether an object with these characteristics is every creature type: through
/// changeling's characteristic-defining ability or another "is every creature type"
/// effect (the layer-4 flag). A bare changeling keyword granted by an effect doesn't count
/// (CR 604.3a, 613.1d, 613.1f). Only creatures and kindred objects have creature types
/// (CR 205.3d).
pub fn every_creature_type(c: &Characteristics) -> bool {
    c.all_creature_types && (c.is(CardType::Creature) || c.is(CardType::Kindred))
}

/// Whether a card with these printed characteristics is every creature type by a
/// characteristic-defining ability of its own, which works even outside the game
/// (CR 604.3, 702.73a): for the checks made on a deck's cards, which have no layer-4 flag.
pub fn card_is_every_creature_type(c: &Characteristics) -> bool {
    (c.is(CardType::Creature) || c.is(CardType::Kindred))
        && c.abilities.iter().any(|a| match &a.kind {
            AbilityKind::Static(s) if s.is_cda => matches!(
                &s.effect,
                StaticEffect::Continuous { affected: Filter::Source, mods }
                    if mods.iter().any(|m| matches!(m, Modification::AllCreatureTypes))
            ),
            _ => false,
        })
}

/// The number of different creature types among objects with these characteristics. One that
/// is every creature type has each type of 205.3m's list (CR 702.73a); a type outside it
/// ([`UNLISTED_CREATURE_TYPES`]) counts if one of the objects itself has it.
pub fn creature_types_among<'a>(objs: impl IntoIterator<Item = &'a Characteristics>) -> i64 {
    let mut every = false;
    let mut own = BTreeSet::new();
    for c in objs {
        // Only creatures and kindred objects have creature types (CR 205.3d).
        if c.is(CardType::Creature) || c.is(CardType::Kindred) {
            every |= every_creature_type(c);
            own.extend(c.subtypes.iter().filter(|s| is_creature_type(s)));
        }
    }
    if every {
        own.retain(|s| UNLISTED_CREATURE_TYPES.contains(&s.as_str()));
        return (subtype_lists().creature.len() + own.len()) as i64;
    }
    own.len() as i64
}

/// The characteristic-defining ability changeling stands for: "This object is every
/// creature type" (layer 4, functioning in every zone).
pub fn changeling_cda() -> StaticAbility {
    let mut s = StaticAbility::new(StaticEffect::Continuous {
        affected: Filter::Source,
        mods: vec![Modification::AllCreatureTypes],
    });
    s.is_cda = true;
    s.zone = FunctionZone::Anywhere;
    s
}
