//! Which continuous effects of static abilities plainly don't depend on each other in a layer
//! (CR 613.8a): the characteristics one's existence, affected objects and values are judged by
//! aren't any the other changes. `Game::depends_on` answers the rest by applying one on trial
//! and judging the other again, which looks at every object; for many copies of a permanent
//! whose ability counts permanents ("As long as you control eight or more permanents named
//! Phoenix Fleet Airship, this Vehicle is an artifact creature") that took time growing with
//! the cube of their number.
//!
//! Only what's certain is listed: anything else reads, or changes, everything.

use crate::ability::*;

/// Sets of the characteristics effects read and change (bits).
type Set = u8;
/// Card types, subtypes and supertypes.
const TYPES: Set = 1;
const COLORS: Set = 1 << 1;
/// Abilities, those keywords stand for included.
const ABILITIES: Set = 1 << 2;
const NAME: Set = 1 << 3;
const CONTROL: Set = 1 << 4;
/// Anything else (power and toughness, text, mana cost, ...).
const OTHER: Set = 1 << 5;
const ALL: Set = u8::MAX;

/// Whether applying the effect of the static ability `b` in `layer` can't change the existence
/// of `a`'s effect, what it applies to or what it does: the effect `a` doesn't depend on `b`
/// (CR 613.8a). `false` when that isn't certain. `on_battlefield`: whether `a`'s object is
/// there (in the command zone its card types decide whether its abilities function).
pub(crate) fn certain(
    a: &StaticAbility,
    on_battlefield: bool,
    b: &StaticAbility,
    layer: Layer,
) -> bool {
    let zone = if on_battlefield { 0 } else { TYPES };
    (reads(a, layer) | zone) & writes(b, layer) == 0
}

/// What the existence, the affected objects and the values in `layer` of a static ability's
/// effect are judged by (`Game::effect_footprint`).
fn reads(s: &StaticAbility, layer: Layer) -> Set {
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return ALL;
    };
    // The object must have the ability, and "you" is its controller.
    let own = ABILITIES | CONTROL;
    let values = mods.iter().filter(|m| m.layer() == layer).map(|m| match m {
        Modification::ModifyPT(p, t) => value(p) | value(t),
        Modification::SetPT(p, t) | Modification::CdaPT(p, t) => {
            p.as_ref().map_or(0, value) | t.as_ref().map_or(0, value)
        }
        Modification::AddTypes(_)
        | Modification::RemoveTypes(_)
        | Modification::AddSupertypes(_)
        | Modification::RemoveSupertypes(_)
        | Modification::AddSubtypes(_)
        | Modification::RemoveSubtypes(_)
        | Modification::SetSubtypes(_)
        | Modification::SetTypes { .. }
        | Modification::AllCreatureTypes
        | Modification::RemoveAllCreatureTypes
        | Modification::SetColors(_)
        | Modification::AddColors(_)
        | Modification::AddAbility(_)
        | Modification::AddKeyword(_) => 0,
        _ => ALL,
    });
    let mut set = own | filter(affected) | s.condition.as_ref().map_or(0, condition);
    for v in values {
        set |= v;
    }
    set
}

/// What a static ability's effect changes in `layer`.
fn writes(s: &StaticAbility, layer: Layer) -> Set {
    let StaticEffect::Continuous { mods, .. } = &s.effect else {
        return ALL;
    };
    let each = mods.iter().filter(|m| m.layer() == layer).map(|m| match m {
        Modification::AddTypes(_)
        | Modification::RemoveTypes(_)
        | Modification::AddSupertypes(_)
        | Modification::RemoveSupertypes(_)
        | Modification::AddSubtypes(_)
        | Modification::RemoveSubtypes(_)
        | Modification::SetSubtypes(_)
        | Modification::SetTypes { .. }
        | Modification::AllCreatureTypes
        | Modification::RemoveAllCreatureTypes => TYPES,
        Modification::SetColors(_) | Modification::AddColors(_) => COLORS,
        Modification::AddAbility(_) | Modification::AddKeyword(_) => ABILITIES,
        Modification::SetPT(..) | Modification::CdaPT(..) | Modification::ModifyPT(..) => OTHER,
        _ => ALL,
    });
    each.fold(0, |a, b| a | b)
}

fn condition(c: &Condition) -> Set {
    match c {
        Condition::Always | Condition::Never => 0,
        Condition::Not(c) => condition(c),
        Condition::And(v) | Condition::Or(v) => v.iter().fold(0, |s, c| s | condition(c)),
        Condition::Compare(a, _, b) => value(a) | value(b),
        Condition::Exists(f) => filter(f),
        _ => ALL,
    }
}

fn value(v: &Value) -> Set {
    match v {
        Value::Const(_) => 0,
        Value::Count(f) => filter(f),
        _ => ALL,
    }
}

fn filter(f: &Filter) -> Set {
    match f {
        Filter::Any | Filter::Source | Filter::Permanent | Filter::Token | Filter::Card => 0,
        Filter::InZone(_) => 0,
        Filter::Type(_) | Filter::Subtype(_) | Filter::Supertype(_) => TYPES,
        Filter::Color(_) | Filter::Colorless | Filter::Multicolored => COLORS,
        // (A card in a graveyard can have an ability that has it counted as one with another
        // name, `counts_as_named`.)
        Filter::Named(_) => NAME | ABILITIES | TYPES,
        Filter::ControlledBy(PlayerRel::You | PlayerRel::Opponent | PlayerRel::Any) => CONTROL,
        Filter::OwnedBy(PlayerRel::You | PlayerRel::Opponent | PlayerRel::Any) => 0,
        Filter::Not(f) => filter(f),
        // On the battlefield a name is the object's own.
        Filter::And(v) if v.iter().any(|f| matches!(f, Filter::Permanent)) => {
            let each = v.iter().map(|f| match f {
                Filter::Named(_) => NAME,
                f => filter(f),
            });
            each.fold(0, |a, b| a | b)
        }
        Filter::And(v) | Filter::Or(v) => v.iter().fold(0, |s, f| s | filter(f)),
        _ => ALL,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::card;
    use mtg_data::cr;

    /// The static ability of the card that has an effect in `layer`.
    fn static_in(name: &str, layer: Layer) -> StaticAbility {
        let def = card(name);
        let mut it = def.front().chars.abilities.iter();
        it.find_map(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::Continuous { mods, .. }
                    if mods.iter().any(|m| m.layer() == layer) =>
                {
                    Some(s.clone())
                }
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_else(|| panic!("{name}: no effect in {layer:?}"))
    }

    #[test]
    fn only_what_plainly_doesnt_depend_is_certain() {
        cr!("613.8a");
        let types = Layer::L4Type;
        let certain = |a: &str, b: &str| {
            let (a, b) = (static_in(a, types), static_in(b, types));
            super::certain(&a, true, &b, types)
        };
        // The number of permanents with a name isn't changed by types.
        assert!(certain("Phoenix Fleet Airship", "Phoenix Fleet Airship"));
        assert!(certain("Phoenix Fleet Airship", "Mycosynth Lattice"));
        // What's animated depends on what's an artifact.
        assert!(!certain("March of the Machines", "Mycosynth Lattice"));
        assert!(!certain("March of the Machines", "Phoenix Fleet Airship"));
        // Blood Moon takes the abilities of the lands it affects away (CR 305.7).
        assert!(!certain("Phoenix Fleet Airship", "Blood Moon"));
        assert!(!certain("Urborg, Tomb of Yawgmoth", "Blood Moon"));
    }
}
