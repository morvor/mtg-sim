//! Permissions about paying for spells with mana created by resolved effects (CR 609.4b,
//! 605.3a; [`GameRule`]s read by `cast_rules.rs`):
//!
//! - "For one spell this turn, you may spend mana as though it were mana of any type to
//!   pay that spell's mana cost." ([`GameRule::SpendAnyTypeForOneSpell`]).
//! - "Until end of turn, you may tap lands you don't control for mana. Spend this mana
//!   only to cast spells." ([`GameRule::TapForManaOthers`]; the restriction is a followup
//!   sentence).

use super::{EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase, without_probe_card};

fn rule_until_end_of_turn(rule: GameRule) -> Effect {
    Effect::AddPlayerEffect {
        who: PlayerRef::You,
        effect: PlayerModification::Rule {
            rule,
            condition: None,
            once: false,
        },
        duration: Duration::EndOfTurn,
    }
}

/// "For one spell this turn, you may spend mana as though it were mana of any type to pay
/// that spell's mana cost."
fn one_spell_any_type(l: &str, _b: &mut Builder) -> Option<Effect> {
    (end(l).trim()
        == "for one spell this turn, you may spend mana as though it were mana of any type to pay that spell's mana cost")
        .then(|| rule_until_end_of_turn(GameRule::SpendAnyTypeForOneSpell))
}

/// "Until end of turn, you may tap lands you don't control for mana."
fn tap_others_for_mana(l: &str, _b: &mut Builder) -> Option<Effect> {
    let what = end(l)
        .trim()
        .strip_prefix("until end of turn, you may tap ")?
        .strip_suffix(" for mana")?;
    let (f, plural, tail) = parse_object_phrase(what)?;
    if !plural || !end(tail).trim().is_empty() {
        return None;
    }
    let what = Filter::and(vec![Filter::Permanent, without_probe_card(f)]);
    // Only other players' permanents: "you don't control".
    if !format!("{what:?}").contains("ControlledBy(NotYou)") {
        return None;
    }
    Some(rule_until_end_of_turn(GameRule::TapForManaOthers {
        what,
        spend: None,
    }))
}

/// "Spend this mana only to cast spells." after [`tap_others_for_mana`]: the restriction on
/// the mana tapped that way.
fn tapped_mana_restriction(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    let Effect::AddPlayerEffect {
        effect:
            PlayerModification::Rule {
                rule: GameRule::TapForManaOthers { spend, .. },
                ..
            },
        ..
    } = prev
    else {
        return false;
    };
    if spend.is_some() {
        return false;
    }
    let Some(r) = super::r106_mana::parse_restriction(l) else {
        return false;
    };
    *spend = Some(r);
    true
}

inventory::submit! { EffectPattern { name: "spend permissions: for one spell this turn, spend mana as though any type", priority: 100, parse: one_spell_any_type } }
inventory::submit! { EffectPattern { name: "spend permissions: until end of turn, you may tap lands you don't control for mana", priority: 100, parse: tap_others_for_mana } }
inventory::submit! { FollowupPattern { name: "spend permissions: spend the mana tapped from others' lands only ...", priority: 120, apply: tapped_mana_restriction } }
