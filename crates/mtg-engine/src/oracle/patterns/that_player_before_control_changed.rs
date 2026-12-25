//! "Gain control of target nonland permanent an opponent controls. That opponent draws three
//! cards." (Rules of Acquisition): "that opponent" is the player the first instruction names,
//! who controlled the permanent until it was followed (CR 608.2c). Its controller is you by
//! then, so the player is noted before control changes. ("Its controller" after such an
//! instruction is whoever controls it then, CR 608.2h.)

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

/// Who controlled the permanent before the instruction changed that.
pub const BEFORE: Var = vars::USER + 14_017;

fn that_player_who_lost_control(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let Effect::GainControl { what, .. } = prev else {
        return false;
    };
    let who = PlayerRef::ControllerOf(Box::new(what.clone()));
    if !["that player", "that opponent"]
        .iter()
        .any(|p| l.contains(p))
        || l.contains("controller")
        || format!("{:?}", b.it_player) != format!("{who:?}")
    {
        return false;
    }
    let saved = std::mem::replace(&mut b.it_player, PlayerRef::Var(BEFORE));
    let Some(then) = crate::oracle::effects::parse_clause(l, b) else {
        b.it_player = saved;
        return false;
    };
    let note = Effect::Store {
        var: BEFORE,
        sel: Sel::Players(who),
    };
    *prev = Effect::seq(vec![note, std::mem::take(prev), then]);
    true
}

inventory::submit! { FollowupPattern { name: "that player, who controlled what the previous instruction gained control of", priority: 60, apply: that_player_who_lost_control } }
