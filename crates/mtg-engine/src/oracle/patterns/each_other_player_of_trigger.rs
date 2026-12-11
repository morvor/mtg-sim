//! "Whenever a player casts their first multicolored spell each turn, each other player
//! draws a card." (Zenith Chronicler): in an ability about a triggering player, "each other
//! player" is each player other than that player, not other than you
//! (`PlayerRef::EachOtherPlayer`, the reading of a sentence with no such player). The
//! ability is parsed as usual; [`rewrite`] (called from `triggers::parse_triggered_at`)
//! then rewrites its "each other player" to the players other than the triggering player,
//! when the trigger condition is about "a player" or "an opponent". Likewise "its owner
//! draws that many cards and each other player loses that much life" (Oft-Nabbed Goat):
//! each player other than the one the first half names ([`other_than_first`]).

use crate::ability::*;

fn replace(
    v: serde_json::Value,
    from: &serde_json::Value,
    to: &serde_json::Value,
    n: &mut usize,
) -> serde_json::Value {
    use serde_json::Value as J;
    if v == *from {
        *n += 1;
        return to.clone();
    }
    match v {
        J::Array(a) => J::Array(a.into_iter().map(|x| replace(x, from, to, n)).collect()),
        J::Object(m) => J::Object(
            m.into_iter()
                .map(|(k, x)| (k, replace(x, from, to, n)))
                .collect(),
        ),
        x => x,
    }
}

/// Rewrites a triggered ability's body when its trigger condition `cond` (lowercase) is
/// about a player ("whenever a player casts ...", "whenever an opponent draws ...") and its
/// effect text `eff` says "each other player" without naming you before it.
pub fn rewrite(body: &mut Body, cond: &str, eff: &str) {
    let about_a_player = [
        "whenever a player ",
        "when a player ",
        "whenever an opponent ",
        "when an opponent ",
        "whenever another player ",
    ]
    .iter()
    .any(|p| cond.starts_with(p));
    let e = eff.to_lowercase();
    let Some(at) = e.find("each other player") else {
        return;
    };
    // "..., you draw a card and each other player loses 1 life": "other" contrasts with
    // you, the player named just before it (what `EachOtherPlayer` already means).
    let you_first = e[..at]
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "you");
    if !about_a_player || you_first {
        return;
    }
    let (Ok(from), Ok(to), Ok(json)) = (
        serde_json::to_value(PlayerRef::EachOtherPlayer),
        serde_json::to_value(PlayerRef::Each(PlayerFilter::Not(Box::new(
            PlayerFilter::Ref(Box::new(PlayerRef::TriggerPlayer)),
        )))),
        serde_json::to_value(&body.effect),
    ) else {
        return;
    };
    let mut n = 0;
    let json = replace(json, &from, &to, &mut n);
    if n > 0 {
        if let Ok(e) = serde_json::from_value(json) {
            body.effect = e;
        }
    }
}

/// The second half `c` of "[player] [does A] and each other player [does B]", parsed as
/// `ec`, with "each other player" read as each player other than the one the first half
/// `ea` names, when that's a single player other than you.
pub fn other_than_first(ea: &Effect, c: &str, ec: Effect) -> Effect {
    if !c.starts_with("each other player ") {
        return ec;
    }
    let Ok(serde_json::Value::Object(m)) = serde_json::to_value(ea) else {
        return ec;
    };
    let Some(who) = m.values().next().and_then(|v| v.get("who")).cloned() else {
        return ec;
    };
    let Ok(first) = serde_json::from_value::<PlayerRef>(who) else {
        return ec;
    };
    if matches!(
        first,
        PlayerRef::You
            | PlayerRef::EachPlayer
            | PlayerRef::EachOpponent
            | PlayerRef::EachOtherPlayer
            | PlayerRef::Each(_)
            | PlayerRef::Iterated
            | PlayerRef::NoSinglePlayer
    ) {
        return ec;
    }
    let (Ok(from), Ok(to), Ok(json)) = (
        serde_json::to_value(PlayerRef::EachOtherPlayer),
        serde_json::to_value(PlayerRef::Each(PlayerFilter::Not(Box::new(
            PlayerFilter::Ref(Box::new(first)),
        )))),
        serde_json::to_value(&ec),
    ) else {
        return ec;
    };
    let mut n = 0;
    let json = replace(json, &from, &to, &mut n);
    if n == 0 {
        return ec;
    }
    serde_json::from_value(json).unwrap_or(ec)
}
