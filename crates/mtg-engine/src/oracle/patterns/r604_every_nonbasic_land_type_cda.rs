//! "This land is every nonbasic land type." (Planar Nexus): a characteristic-defining
//! ability (CR 604.3a: it defines the object's subtypes, is printed on the card it affects,
//! affects nothing else and isn't conditional), so it functions in every zone (CR 604.3,
//! 113.6a) — the card is a Gate, a Desert, a Cave, ... in the library, the hand and the
//! graveyard too — and applies first in layer 4 (CR 613.3). The land types are those of
//! CR 205.3i other than the basic ones (`statics::type_predicate_mods`).

use super::AbilityPattern;
use crate::ability::*;
use crate::oracle::CompileContext;
use crate::types::CardType;

fn every_nonbasic_land_type_cda(block: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = block.trim();
    let l = t.to_lowercase();
    if l.trim_end_matches(['.', ' ']) != "~ is every nonbasic land type" {
        return None;
    }
    let subj = super::statics::Subject {
        filter: Filter::Source,
        it: Some(Sel::This),
        hint: CardType::Land,
        lands: true,
        creatures: false,
    };
    let mods = super::statics::type_predicate_mods("every nonbasic land type", &subj)?;
    let mut s = StaticAbility::new(StaticEffect::Continuous {
        affected: Filter::Source,
        mods,
    });
    s.is_cda = true;
    s.zone = FunctionZone::Anywhere;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), t)])
}

inventory::submit! { AbilityPattern { name: "r604.3: ~ is every nonbasic land type (a CDA)", priority: 100, parse: every_nonbasic_land_type_cda } }
