//! "Slivers you control have devoid and annihilator 1." (Slivdrazi Monstrosity): by the
//! layers, an object given devoid keeps its colors (the ability is added after colors are
//! determined, CR 613.1), but the card's rulings have it played as though it read "... have
//! devoid and annihilator 1 and are colorless". Said of a static ability that gives other
//! objects devoid, whatever else it gives them.

use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::patterns::AbilityPattern;
use crate::oracle::statics::parse_static;
use crate::oracle::CompileContext;
use crate::types::ColorSet;

/// Whether the modifications give devoid, for which they also say "colorless".
pub(crate) fn gives_devoid(mods: &[Modification]) -> bool {
    mods.iter()
        .any(|m| matches!(m, Modification::AddKeyword(k) if k.kind == KeywordKind::Devoid))
}

fn granted_devoid(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let text = block.trim();
    let lower = text.to_lowercase();
    if !lower.contains(" have devoid") && !lower.contains(" has devoid") {
        return None;
    }
    let mut abilities = parse_static(lower.trim_end_matches('.'), ctx)?;
    let mut found = false;
    for a in abilities.iter_mut() {
        let AbilityKind::Static(s) = &a.kind else {
            continue;
        };
        let mut s = s.clone();
        let StaticEffect::Continuous { mods, .. } = &mut s.effect else {
            continue;
        };
        if gives_devoid(mods) {
            mods.push(Modification::SetColors(ColorSet::NONE));
            found = true;
            *a = AbilityDef::new(AbilityKind::Static(s), text);
        }
    }
    found.then_some(abilities)
}

inventory::submit! { AbilityPattern { name: "[objects] have devoid (and are colorless)", priority: 100, parse: granted_devoid } }
