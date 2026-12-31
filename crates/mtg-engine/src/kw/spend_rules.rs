//! A player's rules for spending mana as though it were mana of another type (CR 609.4b),
//! from static abilities: "You may spend white mana as though it were red mana."
//! (Sunglasses of Urza), "You may spend white mana as though it were mana of any color.
//! You may spend other mana only as though it were colorless mana." (Celestial Dawn).
//! They change only how a cost may be paid: the mana spent is still what it is
//! (Celestial Dawn ruling: a spell or ability that checks the actual color of the mana
//! can tell the difference). See `mana::SpendRules`.

use super::{KeywordRegistration, KeywordRules};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::{ManaType, SpendRules};
use crate::types::*;

pub(crate) const AS_PREFIX: &str = "spend rules:as though:";
pub(crate) const COLORLESS_PREFIX: &str = "spend rules:only as though colorless:";

fn letters(types: &[ManaType]) -> String {
    types
        .iter()
        .map(|t| format!("{t:?}"))
        .collect::<Vec<_>>()
        .join("")
}

fn parse_letters(s: &str) -> Option<Vec<ManaType>> {
    s.chars().map(ManaType::from_letter).collect()
}

/// `StaticEffect::Custom`: "You may spend [from] mana as though it were [to] mana" (each
/// color in `to`).
pub fn as_though(from: ManaType, to: &[ManaType]) -> String {
    format!("{AS_PREFIX}{from:?}:{}", letters(to))
}

/// Whether the custom name `n` is one of [`as_though`].
pub(crate) fn is_as_though(n: &str) -> bool {
    n.starts_with(AS_PREFIX)
}

/// `StaticEffect::Custom`: "You may spend [types] mana only as though it were colorless
/// mana".
pub fn only_colorless(types: &[ManaType]) -> String {
    format!("{COLORLESS_PREFIX}{}", letters(types))
}

/// `base` with the rules the static abilities `p` controls give.
pub fn with_player_rules(g: &Game, p: PlayerId, base: &SpendRules) -> SpendRules {
    let mut out = base.clone();
    // Static abilities the player controls, and effects on the player ("Until end of turn,
    // you may spend white mana as though it were mana of any color.", False Dawn).
    let from_effects = g.player(p).mods.iter().filter_map(|m| match m {
        crate::ability::PlayerModification::Custom(n) => Some(n.as_str()),
        _ => None,
    });
    let names: Vec<&str> = g
        .statics
        .customs
        .iter()
        .filter(|(_, ctl, _)| *ctl == p)
        .map(|(_, _, n)| n.as_str())
        .chain(from_effects)
        .collect();
    for n in names {
        if let Some((from, to)) = n.strip_prefix(AS_PREFIX).and_then(|r| r.split_once(':')) {
            let (Some(from), Some(to)) = (ManaType::from_letter_str(from), parse_letters(to))
            else {
                continue;
            };
            for t in to {
                if let Some(c) = t.color() {
                    if !out.as_color.contains(&(from, c)) {
                        out.as_color.push((from, c));
                    }
                }
            }
        } else if let Some(types) = n.strip_prefix(COLORLESS_PREFIX).and_then(parse_letters) {
            for t in types {
                if !out.colorless_only.contains(&t) {
                    out.colorless_only.push(t);
                }
            }
        }
    }
    out
}

/// Whether `p` may spend other mana "only as though it were colorless mana" (Celestial
/// Dawn), which no permission to spend mana as though it were mana of any color (or type)
/// overrides (CR 101.2; register `only-as-colorless-before-other-spend-permissions`). The
/// mana that isn't limited is what the same ability already lets the player spend as though
/// it were mana of any color, so such a permission adds nothing for colored symbols, and
/// they're paid as they are.
pub fn limits_other_mana(g: &Game, p: PlayerId) -> bool {
    !with_player_rules(g, p, &SpendRules::default())
        .colorless_only
        .is_empty()
}

pub struct SpendRulesKw;

impl KeywordRules for SpendRulesKw {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
}

inventory::submit! { KeywordRegistration(&SpendRulesKw) }
