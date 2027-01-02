//! Eminence (an ability word, CR 207.2c): "[Trigger], if ~ is in the command zone or on
//! the battlefield, [effect]." The ability states the zones it functions in (CR 113.6b),
//! so it's compiled as a triggered ability that functions anywhere with that intervening
//! "if" clause (CR 603.4). See `kw/eminence.rs`.
//!
//! "[Triggered ability]. This ability triggers only if ~ is in the command zone or on the
//! battlefield." (Sahir, Visitor in Darkness) states the same zones, but not between the
//! trigger condition and the effect: it's no intervening "if" clause (CR 603.4), so where ~ is
//! matters only as the ability triggers. If ~ has left by the time it resolves, the ability
//! still does what it says (CR 113.7a, 608.2h).

use super::AbilityPattern;
use crate::ability::*;
use crate::kw::eminence::IN_COMMAND_ZONE_OR_ON_BATTLEFIELD;
use crate::oracle::CompileContext;
use smol_str::SmolStr;

const CONDITION: &str = "if ~ is in the command zone or on the battlefield, ";

fn eminence(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = block.trim();
    if !(t.starts_with("When ") || t.starts_with("Whenever ") || t.starts_with("At ")) {
        return None;
    }
    // The clause follows the trigger condition's comma, in lowercase.
    let i = t.find(CONDITION)?;
    // The rest of the ability without the clause about where ~ is.
    let rest = format!("{}{}", &t[..i], &t[i + CONDITION.len()..]);
    let mut ability = crate::oracle::triggers::parse_triggered(&rest, ctx)?;
    let a = std::sync::Arc::make_mut(&mut ability);
    let AbilityKind::Triggered(tr) = &mut a.kind else {
        return None;
    };
    let zones = Condition::Custom(SmolStr::new(IN_COMMAND_ZONE_OR_ON_BATTLEFIELD));
    tr.intervening_if = Some(match tr.intervening_if.take() {
        Some(c) => Condition::And(vec![zones, c]),
        None => zones,
    });
    tr.zone = FunctionZone::Anywhere;
    a.text = t.into();
    Some(vec![ability])
}

/// The sentence that says from which zones the ability triggers.
const TRIGGERS_ONLY_IF: [&str; 2] = [
    " This ability triggers only if ~ is in the command zone or on the battlefield.",
    " This ability triggers only if ~ is on the battlefield or in the command zone.",
];

fn triggers_only_if(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = block.trim();
    let rest = TRIGGERS_ONLY_IF.iter().find_map(|s| t.strip_suffix(s))?;
    if !(rest.starts_with("When ") || rest.starts_with("Whenever ") || rest.starts_with("At ")) {
        return None;
    }
    let mut ability = crate::oracle::triggers::parse_triggered(rest, ctx)?;
    let a = std::sync::Arc::make_mut(&mut ability);
    let AbilityKind::Triggered(tr) = &mut a.kind else {
        return None;
    };
    // (Not an ability that already functions somewhere else.)
    if tr.zone != FunctionZone::Battlefield {
        return None;
    }
    tr.zone = FunctionZone::BattlefieldOrCommand;
    a.text = t.into();
    Some(vec![ability])
}

inventory::submit! { AbilityPattern { name: "this ability triggers only if ~ is in the command zone or on the battlefield", priority: 60, parse: triggers_only_if } }

inventory::submit! { AbilityPattern { name: "eminence", priority: 60, parse: eminence } }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::card::Layout;
    use crate::types::TypeLine;

    fn compile(block: &str) -> Option<TriggeredAbility> {
        let tl = TypeLine::parse("Legendary Creature — Human");
        let ctx = CompileContext {
            card_name: "Test",
            full_name: "Test",
            type_line: &tl,
            layout: Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: Some("3"),
            toughness: Some("3"),
        };
        let mut v = triggers_only_if(block, &ctx)?;
        assert_eq!(v.len(), 1);
        match &v.remove(0).kind {
            AbilityKind::Triggered(t) => Some(t.clone()),
            k => panic!("{k:?}"),
        }
    }

    const UPKEEP: &str = "At the beginning of your upkeep, ~ deals 1 damage to you.";

    #[test]
    fn the_zones_an_ability_triggers_in() {
        for s in TRIGGERS_ONLY_IF {
            let t = compile(&format!("{UPKEEP}{s}")).unwrap();
            assert_eq!(t.zone, FunctionZone::BattlefieldOrCommand);
            assert!(t.intervening_if.is_none());
        }
        // Another "if" clause stays what it is.
        let t = compile(&format!(
            "At the beginning of your upkeep, if you control an artifact, draw a card.{}",
            TRIGGERS_ONLY_IF[0]
        ))
        .unwrap();
        assert!(t.intervening_if.is_some());
    }

    #[test]
    fn other_sentences_are_refused() {
        for s in [
            // Other zones, or another object.
            " This ability triggers only if ~ is in the command zone.",
            " This ability triggers only if ~ is in the command zone or in your graveyard.",
            " This ability triggers only if your commander is in the command zone or on the battlefield.",
            // A limit that isn't about zones as well.
            " This ability triggers only if ~ is in the command zone or on the battlefield and only once each turn.",
            "",
        ] {
            assert!(compile(&format!("{UPKEEP}{s}")).is_none(), "{s}");
        }
        // Not a triggered ability; one that triggers from somewhere else.
        for head in [
            "{T}: Draw a card.",
            "When ~ is put into your graveyard from your library, draw a card.",
        ] {
            assert!(
                compile(&format!("{head}{}", TRIGGERS_ONLY_IF[0])).is_none(),
                "{head}"
            );
        }
    }
}
