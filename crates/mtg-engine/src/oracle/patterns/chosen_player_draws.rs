//! The chosen player's draws (Booby Trap: "As ~ enters, choose an opponent and a card
//! name ...", then "The chosen player reveals each card they draw." and "When the chosen
//! player draws a card with the chosen name, sacrifice ~. If you do, ~ deals 10 damage to
//! that player."):
//!
//! - "[players] reveal(s) each card they draw" ([`GameRule::RevealsDrawnCards`]): each card
//!   is revealed as it's drawn (CR 701.20a);
//! - "[player] draws a card with the chosen name": the draw trigger (CR 121.1) qualified by
//!   the drawn card's name, as the card was drawn (it's revealed then, so its name is
//!   known; the trigger's ability resolves after the draws, Booby Trap's rulings).

use super::{StaticPattern, TriggerPattern};
use crate::ability::*;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

fn reveals_drawn(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let who = match end(l).trim() {
        "the chosen player reveals each card they draw" => {
            PlayerFilter::Ref(Box::new(PlayerRef::ChosenOpponent))
        }
        "you reveal each card you draw" => PlayerFilter::You,
        "each player reveals each card they draw" | "players reveal each card they draw" => {
            PlayerFilter::Any
        }
        "each opponent reveals each card they draw" => PlayerFilter::Opponent,
        _ => return None,
    };
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Rule(
            GameRule::RevealsDrawnCards(who),
        ))),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "[players] reveal each card they draw", priority: 100, parse: reveals_drawn } }

fn draws_chosen_name(t: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let head = end(t.trim()).strip_suffix(" draws a card with the chosen name")?;
    let who = match head {
        "the chosen player" => PlayerRel::Chosen,
        "a player" => PlayerRel::Any,
        "an opponent" => PlayerRel::Opponent,
        _ => return None,
    };
    Some((
        TriggerCond::Where {
            trigger: Box::new(TriggerCond::Draws { who }),
            // The drawn card as it was drawn, even in another player's hand: it was
            // revealed.
            cond: Condition::SelMatches(Sel::TriggerLki, Filter::ChosenName),
        },
        Sel::TriggerObject,
        PlayerRef::TriggerPlayer,
    ))
}

inventory::submit! { TriggerPattern { name: "[player] draws a card with the chosen name", priority: 100, parse: draws_chosen_name } }
