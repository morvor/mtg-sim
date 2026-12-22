//! Deck-construction abilities that apply only when their card is the deck's commander
//! (CR 903.5e, `commander_rules::commander_allows_any_identity`): "A deck with this
//! commander can have [types] cards of any color identity[ and any basic land cards]."
//! (Seluma, Light of Aysen; usually after the ability word rulebreaker, CR 207.2c).

use super::AbilityPattern;
use crate::ability::*;
use crate::commander_rules::{ANY_BASIC_LANDS, ANY_IDENTITY};
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;
use crate::types::{subtype_kind, CardType};

/// A type word: a card type or a subtype ("angel", "equipment").
fn type_word(w: &str) -> bool {
    let cap = {
        let mut cs = w.chars();
        cs.next()
            .map(|f| f.to_uppercase().collect::<String>() + cs.as_str())
            .unwrap_or_default()
    };
    CardType::from_word(w).is_some() || subtype_kind(&cap).is_some()
}

fn any_identity(block: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = crate::oracle::strip_ability_word(block.trim());
    let l = t.to_lowercase();
    let r = end(&l).strip_prefix("a deck with this commander can have ")?;
    let (r, basics) = match r.strip_suffix(" and any basic land cards") {
        Some(r) => (r, true),
        None => (r, false),
    };
    let types = r.strip_suffix(" cards of any color identity")?;
    let groups: Vec<&str> = types.split(" and ").collect();
    if groups
        .iter()
        .any(|g| g.is_empty() || !g.split(' ').all(type_word))
    {
        return None;
    }
    let mut name = format!("{ANY_IDENTITY}{}", groups.join("|"));
    if basics {
        name.push_str(ANY_BASIC_LANDS);
    }
    let mut s = StaticAbility::new(StaticEffect::Custom(name.into()));
    // It functions before the game begins (CR 113.6n), not in any zone of the game.
    s.zone = FunctionZone::Anywhere;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), block.trim())])
}

inventory::submit! { AbilityPattern { name: "903.5e a deck with this commander can have ... of any color identity", priority: 100, parse: any_identity } }
