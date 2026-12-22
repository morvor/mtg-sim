//! "You can't become the monarch this turn." (Jared Carthalion, True Heir; CR 726): a
//! player effect until end of turn. While it applies, an instruction to make that player
//! the monarch does nothing and the current monarch, if any, stays the monarch (Jared's
//! ruling).

use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

fn cant_become_monarch(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_suffix(" this turn")?;
    let who = r
        .strip_suffix(" can't become the monarch")
        .or_else(|| r.strip_suffix(" cannot become the monarch"))?;
    let who = match who {
        "you" => PlayerRef::You,
        "that player" => b.it_player.clone(),
        "each opponent" | "your opponents" => PlayerRef::EachOpponent,
        _ => return None,
    };
    if super::oracle_hardening_referents::is_no_player_referent(&who) {
        return None;
    }
    Some(Effect::AddPlayerEffect {
        who,
        effect: PlayerModification::Custom(crate::designations::CANT_BECOME_MONARCH.into()),
        duration: Duration::EndOfTurn,
    })
}

inventory::submit! { EffectPattern { name: "[player] can't become the monarch this turn", priority: 100, parse: cant_become_monarch } }
