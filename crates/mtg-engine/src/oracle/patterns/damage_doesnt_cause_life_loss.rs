//! "Damage doesn't cause you to lose life." (Archon of Coronation, with the core "As long
//! as you're the monarch, ..." prefix; CR 120.3a, 614.1a)
//!
//! A replacement effect on the life loss that results from damage dealt to the player, not
//! on the damage: the damage is still dealt (lifelink, "deals combat damage to a player"
//! triggers, the monarch changing hands and commander damage still happen), and life lost
//! by other means isn't affected.

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

/// "damage doesn't cause [you | your opponents | each player] to lose life".
pub(crate) fn no_life_loss_from_damage(l: &str) -> Option<ReplacementDef> {
    let who = end(l)
        .strip_prefix("damage doesn't cause ")
        .or_else(|| end(l).strip_prefix("damage does not cause "))?
        .strip_suffix(" to lose life")?;
    let who = match who {
        "you" => PlayerFilter::You,
        "your opponents" => PlayerFilter::Opponent,
        "players" | "each player" => PlayerFilter::Any,
        _ => return None,
    };
    Some(ReplacementDef {
        event: ReplacementEvent::LifeLossFromDamage(who),
        action: ReplacementAction::Prevent,
        self_replacement: false,
        optional: false,
    })
}

fn s_no_life_loss(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let def = no_life_loss_from_damage(l)?;
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Replacement(def))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "damage doesn't cause [player] to lose life", priority: 70, parse: s_no_life_loss } }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wordings() {
        for (t, who) in [
            ("damage doesn't cause you to lose life", "You"),
            (
                "damage doesn't cause your opponents to lose life.",
                "Opponent",
            ),
            ("damage does not cause each player to lose life", "Any"),
        ] {
            let d = no_life_loss_from_damage(t).expect(t);
            assert!(
                matches!(&d.event, ReplacementEvent::LifeLossFromDamage(p) if format!("{p:?}") == who),
                "{t}"
            );
            assert!(matches!(d.action, ReplacementAction::Prevent));
        }
        assert!(no_life_loss_from_damage("damage doesn't cause you to lose the game").is_none());
        assert!(no_life_loss_from_damage("combat damage doesn't cause you to lose life").is_none());
    }
}
