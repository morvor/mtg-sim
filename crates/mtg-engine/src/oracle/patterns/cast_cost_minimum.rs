//! A minimum total cost for spells ([`GameRule::MinimumSpellCost`], CR 601.2f):
//!
//! - "Each spell that would cost less than three mana to cast costs three mana to cast."
//!   (Trinisphere, after "As long as ~ is untapped, "); also "each [instant] spell".

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::{end, parse_number};
use crate::oracle::CompileContext;

/// "each [spell] that would cost less than N mana to cast costs N mana to cast".
fn minimum_spell_cost(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let l = end(l).trim();
    let rest = l.strip_prefix("each ")?;
    let (noun, rest) = rest.split_once(" that would cost less than ")?;
    let what = Filter::and(super::spell_cost_grammar::spell_noun(noun, true)?);
    let (Value::Const(n), rest) = parse_number(rest)? else {
        return None;
    };
    let rest = rest.strip_prefix("mana to cast costs ")?;
    let (Value::Const(m), rest) = parse_number(rest)? else {
        return None;
    };
    if n != m || n <= 0 || end(rest).trim() != "mana to cast" {
        return None;
    }
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Rule(
            GameRule::MinimumSpellCost {
                what,
                mana: n as u32,
            },
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "game rule: minimum spell cost", priority: 100, parse: minimum_spell_cost } }
