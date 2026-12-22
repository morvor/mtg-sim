//! A player who can't be attacked ([`GameRule::PlayersCantBeAttacked`]; CR 508.1b-c):
//!
//! - static: "You can't be attacked." (Personal Decoy), "[players] can't be attacked except
//!   by [creatures]";
//! - for a duration, as a resolving spell or ability's effect: "Until your next turn, you
//!   can't be attacked except by creatures with flying and/or islandwalk." (Island
//!   Sanctuary's instruction), "Until your next turn, target player can't be attacked."
//!   (a rule for a player other than "you", rendered for that player).

use super::{EffectPattern, StaticPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase, parse_player};
use crate::oracle::CompileContext;

/// "can't be attacked" or "can't be attacked except by [creatures]" (a plural phrase:
/// "creatures with flying and/or islandwalk").
pub(crate) fn predicate(r: &str) -> Option<Option<Filter>> {
    let r = r.trim().strip_prefix("can't be attacked")?;
    if r.is_empty() {
        return Some(None);
    }
    let what = end(r.strip_prefix(" except by ")?).trim();
    // "creatures with flying and/or islandwalk": creatures with any of the qualities.
    if let Some(quals) = what.strip_prefix("creatures with ") {
        let parts: Vec<&str> = quals.split(" and/or ").collect();
        if parts.len() > 1 {
            let mut any = Vec::new();
            for q in parts {
                let phrase = format!("creatures with {q}");
                let (f, _, tail) = parse_object_phrase(&phrase)?;
                if !tail.trim().is_empty() {
                    return None;
                }
                let Filter::And(v) = f else {
                    return None;
                };
                let [Filter::Type(crate::types::CardType::Creature), x] = v.as_slice() else {
                    return None;
                };
                any.push(x.clone());
            }
            return Some(Some(Filter::And(vec![
                Filter::Type(crate::types::CardType::Creature),
                Filter::Or(any),
            ])));
        }
    }
    let (f, plural, tail) = parse_object_phrase(what)?;
    if !plural || !end(tail).trim().is_empty() {
        return None;
    }
    Some(Some(crate::oracle::phrases::without_probe_card(f)))
}

/// "You can't be attacked [except by ...]", "Each opponent can't be attacked ...".
fn static_rule(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let l = end(l).trim();
    let i = l.find(" can't be attacked")?;
    let who = super::game_rules::players(&l[..i])?;
    let except = predicate(&l[i..])?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Rule(
            GameRule::PlayersCantBeAttacked { who, except },
        ))),
        text,
    )])
}

/// "Until your next turn, [you / target player] can't be attacked [except by ...]".
fn until_next_turn(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).trim().strip_prefix("until your next turn, ")?;
    let (who, spec, r) = parse_player(r)?;
    let except = predicate(r)?;
    let who = match spec {
        Some(spec) => {
            if !matches!(who, PlayerRef::Target(0)) {
                return None;
            }
            let text = spec.text.clone();
            PlayerRef::Target(b.add_target(spec, &text))
        }
        None if matches!(who, PlayerRef::You) => who,
        None => return None,
    };
    Some(Effect::AddPlayerEffect {
        who,
        effect: PlayerModification::Rule {
            rule: GameRule::PlayersCantBeAttacked {
                who: PlayerFilter::You,
                except,
            },
            condition: None,
            once: false,
        },
        duration: Duration::UntilYourNextTurn,
    })
}

inventory::submit! { StaticPattern { name: "game rule: [players] can't be attacked [except by creatures ...]", priority: 100, parse: static_rule } }
inventory::submit! { EffectPattern { name: "game rule: until your next turn, [player] can't be attacked [except by ...]", priority: 100, parse: until_next_turn } }
