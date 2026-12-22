//! "Whenever you choose to put one or more cards on the bottom of your library while
//! scrying" (The Temporal Anchor): a player scried (CR 701.22a) and put one or more of the
//! cards on the bottom, reported by `scry_rules.rs` as
//! [`crate::scry_rules::SCRIED_TO_BOTTOM`] with how many (the event amount: "that many").

use super::TriggerPattern;
use crate::ability::*;

fn scry_bottom(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let t = crate::oracle::phrases::end(t.trim());
    let (who, r) = if let Some(r) = t.strip_prefix("you choose ") {
        (PlayerRel::You, r)
    } else if let Some(r) = t.strip_prefix("an opponent chooses ") {
        (PlayerRel::Opponent, r)
    } else if let Some(r) = t.strip_prefix("a player chooses ") {
        (PlayerRel::Any, r)
    } else {
        return None;
    };
    let lib = if who == PlayerRel::You {
        "your library"
    } else {
        "their library"
    };
    if r != format!("to put one or more cards on the bottom of {lib} while scrying") {
        return None;
    }
    Some((
        TriggerCond::PlayerAction {
            name: crate::scry_rules::SCRIED_TO_BOTTOM.into(),
            who,
        },
        Sel::None,
        PlayerRef::TriggerPlayer,
    ))
}

inventory::submit! { TriggerPattern { name: "[player] chooses to put one or more cards on the bottom of [their] library while scrying", priority: 100, parse: scry_bottom } }

/// "exile that many cards from the bottom of your library" in a triggered ability: the
/// triggering event's amount (the cards put on the bottom while scrying), from the bottom
/// up (CR 401.2).
fn exile_that_many_from_bottom(l: &str, b: &mut crate::oracle::effects::Builder) -> Option<Effect> {
    if crate::oracle::phrases::end(l) != "exile that many cards from the bottom of your library"
        || !b.in_trigger
    {
        return None;
    }
    b.it = Sel::Var(vars::IT);
    Some(Effect::Exile {
        what: Sel::BottomOfLibrary(PlayerRef::You, Value::EventAmount),
        face_down: false,
        link: false,
    })
}

inventory::submit! { super::EffectPattern { name: "exile that many cards from the bottom of your library", priority: 100, parse: exile_that_many_from_bottom } }
