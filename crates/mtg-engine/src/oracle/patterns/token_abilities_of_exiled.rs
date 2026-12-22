//! "Create Vecna, a legendary 8/8 black Zombie God creature token with indestructible and
//! all triggered abilities of the exiled cards." (The Book of Vile Darkness): a token whose
//! definition includes the triggered abilities the cards its cost exiled have in exile
//! (CR 111.3, 400.7j; its rulings: the abilities come from the exiled cards and the token's
//! enters triggers trigger). Compiled as the token with a static ability granting the
//! abilities of [`crate::zones::COST_EXILED`], which `tokens::token_characteristics_in`
//! replaces with those abilities as the token is created (`abilities_of_exiled`).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::end;

const TAIL: &str = " and all triggered abilities of the exiled cards";

/// The token's ability that stands for "all triggered abilities of the exiled cards".
pub fn abilities_of_exiled(which: AbilitySelection) -> Ability {
    AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected: Filter::Source,
            mods: vec![Modification::AddAbilitiesOf {
                // The cards the cost exiled, the source among them when "Exile ~" exiled
                // it (CR 400.7j).
                from: Box::new(Sel::Matching(
                    Box::new(Sel::Union(vec![
                        Sel::Var(crate::zones::COST_MOVED_SELF),
                        Sel::Var(crate::zones::COST_EXILED),
                    ])),
                    Filter::InZone(ZoneKind::Exile),
                )),
                which,
                terms: GainedTerms::default(),
            }],
        })),
        "all triggered abilities of the exiled cards",
    )
}

/// Whether `a` is the ability [`abilities_of_exiled`] makes for triggered abilities.
pub fn is_abilities_of_exiled(a: &Ability) -> bool {
    let b = abilities_of_exiled(AbilitySelection {
        activated: false,
        triggered: true,
        only: None,
        except: None,
    });
    format!("{:?}", a.kind) == format!("{:?}", b.kind)
}

fn create_with_abilities_of_exiled(l: &str, b: &mut Builder) -> Option<Effect> {
    let head = end(l).strip_suffix(TAIL)?;
    // "The exiled cards" are the cards the cost exiled (`zones::cost_exiled_text`).
    if !matches!(b.it, Sel::Var(v) if v == crate::zones::COST_EXILED) {
        return None;
    }
    let mut e = parse_clause(head, b)?;
    let Effect::CreateToken { spec, .. } = &mut e else {
        return None;
    };
    spec.abilities.push(abilities_of_exiled(AbilitySelection {
        activated: false,
        triggered: true,
        only: None,
        except: None,
    }));
    Some(e)
}

inventory::submit! { EffectPattern { name: "create [token] with ... and all triggered abilities of the exiled cards", priority: 200, parse: create_with_abilities_of_exiled } }
