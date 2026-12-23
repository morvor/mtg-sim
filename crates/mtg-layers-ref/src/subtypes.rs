//! Subtype kinds and their correlation with card types (CR 205.3).

use crate::model::CardType;
use crate::subtype_lists::*;

/// Which list a subtype belongs to (CR 205.3g–205.3q).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {
    Creature,
    Land,
    /// "Spacecraft" included: it is also a planar type (CR 205.3n), but no other word is on
    /// two lists and this crate has no planes.
    Artifact,
    Enchantment,
    Planeswalker,
    Spell,
    Battle,
    Dungeon,
    /// Not in any list this crate knows (planar types, misspellings): never removed by
    /// correlation and never replaced by a "set subtypes" effect of another kind.
    Unknown,
}

fn norm(s: &str) -> String {
    s.replace('\u{2019}', "'").to_ascii_lowercase()
}

fn in_list(list: &[&str], s: &str) -> bool {
    let n = norm(s);
    list.iter().any(|x| norm(x) == n)
}

/// The kind of a subtype word.
pub fn kind(s: &str) -> Kind {
    if in_list(CREATURE_TYPES, s) {
        Kind::Creature
    } else if in_list(LAND_TYPES, s) {
        Kind::Land
    } else if in_list(ARTIFACT_TYPES, s) {
        Kind::Artifact
    } else if in_list(ENCHANTMENT_TYPES, s) {
        Kind::Enchantment
    } else if in_list(PLANESWALKER_TYPES, s) {
        Kind::Planeswalker
    } else if in_list(SPELL_TYPES, s) {
        Kind::Spell
    } else if in_list(BATTLE_TYPES, s) {
        Kind::Battle
    } else if in_list(DUNGEON_TYPES, s) {
        Kind::Dungeon
    } else {
        Kind::Unknown
    }
}

/// Whether an object with these card types can have a subtype of this kind
/// (CR 205.3c, 205.3d; creatures and kindreds share creature types, 205.3m; instants and
/// sorceries share spell types, 205.3k).
pub fn correlated(kind: Kind, card_types: &[CardType]) -> bool {
    let has = |t: CardType| card_types.contains(&t);
    match kind {
        Kind::Creature => has(CardType::Creature) || has(CardType::Kindred),
        Kind::Land => has(CardType::Land),
        Kind::Artifact => has(CardType::Artifact),
        Kind::Enchantment => has(CardType::Enchantment),
        Kind::Planeswalker => has(CardType::Planeswalker),
        Kind::Spell => has(CardType::Instant) || has(CardType::Sorcery),
        Kind::Battle => has(CardType::Battle),
        Kind::Dungeon => has(CardType::Dungeon),
        Kind::Unknown => true,
    }
}

/// The basic land types (CR 305.6) and the mana symbol of their intrinsic ability.
pub const BASIC_LAND_TYPES: [(&str, &str); 5] = [
    ("Plains", "{W}"),
    ("Island", "{U}"),
    ("Swamp", "{B}"),
    ("Mountain", "{R}"),
    ("Forest", "{G}"),
];

pub fn is_basic_land_type(s: &str) -> bool {
    BASIC_LAND_TYPES
        .iter()
        .any(|(t, _)| t.eq_ignore_ascii_case(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds() {
        assert_eq!(kind("Bear"), Kind::Creature);
        assert_eq!(kind("Time Lord"), Kind::Creature);
        assert_eq!(kind("Forest"), Kind::Land);
        assert_eq!(kind("Urza's"), Kind::Land);
        assert_eq!(kind("Equipment"), Kind::Artifact);
        assert_eq!(kind("Aura"), Kind::Enchantment);
        assert_eq!(kind("Shrine"), Kind::Enchantment);
        assert_eq!(kind("Jace"), Kind::Planeswalker);
        assert_eq!(kind("Arcane"), Kind::Spell);
        assert_eq!(kind("Siege"), Kind::Battle);
    }
}
