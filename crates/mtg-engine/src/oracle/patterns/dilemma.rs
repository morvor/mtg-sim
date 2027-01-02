//! Facing a dilemma (CR 700.17, `kw/dilemma.rs`): "Whenever you face a dilemma" (Seven of
//! Nine), "whenever a player/an opponent faces a dilemma", the condition "if you've faced a
//! dilemma this turn" ("if you faced ...", The Caretaker), and the count "for each dilemma
//! you've faced this turn" (Captain Benjamin Sisko).

use super::{ConditionPattern, TriggerPattern};
use crate::ability::*;
use crate::kw::dilemma;
use crate::oracle::phrases::*;

/// "[player] face(s) a dilemma".
fn faces_a_dilemma(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let who = match end(r) {
        "you face a dilemma" => PlayerRel::You,
        "a player faces a dilemma" => PlayerRel::Any,
        "an opponent faces a dilemma" => PlayerRel::Opponent,
        _ => return None,
    };
    Some((
        dilemma::trigger(who),
        Sel::TriggerObject,
        PlayerRef::TriggerPlayer,
    ))
}

inventory::submit! { TriggerPattern { name: "700.17 face a dilemma", priority: 60, parse: faces_a_dilemma } }

/// "you've faced a dilemma this turn" / "you haven't faced a dilemma this turn".
fn faced_a_dilemma(c: &str) -> Option<Condition> {
    Some(match end(c) {
        "you've faced a dilemma this turn"
        | "you have faced a dilemma this turn"
        | "you faced a dilemma this turn" => dilemma::faced_this_turn(PlayerRel::You),
        "you haven't faced a dilemma this turn"
        | "you have not faced a dilemma this turn"
        | "you didn't face a dilemma this turn" => {
            Condition::Not(Box::new(dilemma::faced_this_turn(PlayerRel::You)))
        }
        _ => return None,
    })
}

inventory::submit! { ConditionPattern { name: "700.17 faced a dilemma this turn", priority: 60, parse: faced_a_dilemma } }

/// "dilemma(s) you've faced this turn" ("the number of ...", "for each ..."): the spells and
/// abilities you chose one or more modes for this turn (CR 700.17), and the rest.
pub(crate) fn count_phrase(r: &str) -> Option<(Value, &str)> {
    let r = strip(r, "dilemmas").or_else(|| strip(r, "dilemma"))?;
    ["you've faced this turn", "you faced this turn"]
        .iter()
        .find_map(|p| strip(r, p))
        .map(|rest| (dilemma::dilemmas_this_turn(PlayerRel::You), rest))
}
