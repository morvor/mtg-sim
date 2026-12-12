//! "[Exile ... until ~ leaves the battlefield.] When an exiled card enters under your
//! control this way, put two +1/+1 counters on it." (Lagrella, the Magpie): a delayed
//! triggered ability (CR 603.7) set up as the exile instruction resolves, for the cards it
//! exiled coming back to the battlefield under your control (CR 610.3c: they return under
//! their owners' control; Lagrella's rulings: "This way refers to cards entering the
//! battlefield as a result of Lagrella leaving the battlefield": the "until" effect's
//! return, `kw/until_returns.rs`, not another effect putting one of those cards onto the
//! battlefield). Like any delayed
//! triggered ability without a stated duration, it triggers only once (CR 603.7b).

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

/// The cards the exile instruction exiled, for the delayed ability.
pub const EXILED_THIS_WAY: Var = vars::USER + 9762;

/// The delayed ability's trigger condition: one of the cards exiled this way enters the
/// battlefield from exile under your control.
pub fn enters_this_way() -> TriggerCond {
    TriggerCond::Where {
        trigger: Box::new(TriggerCond::ZoneChange {
            filter: Filter::ControlledBy(PlayerRel::You),
            from: Some(ZoneKind::Exile),
            to: Some(ZoneKind::Battlefield),
        }),
        // One of the cards exiled this way that the "until" effect returned (not another
        // effect putting it onto the battlefield, see `kw/until_returns.rs`).
        cond: Condition::SelMatches(
            Sel::TriggerLki,
            Filter::And(vec![
                Filter::In(Box::new(Sel::Var(EXILED_THIS_WAY))),
                Filter::Custom(crate::until::RETURNED_BY_UNTIL.into()),
            ]),
        ),
    }
}

fn when_enters_this_way(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(text) =
        end(l).strip_prefix("when an exiled card enters under your control this way, ")
    else {
        return false;
    };
    if !matches!(prev, Effect::ExileUntil { .. }) {
        return false;
    }
    let Some(body) = super::r600_triggers::reflexive_body_about(text, b, Sel::TriggerObject) else {
        return false;
    };
    let old = std::mem::take(prev);
    *prev = Effect::Seq(vec![
        old,
        Effect::Store {
            var: EXILED_THIS_WAY,
            sel: Sel::Var(vars::IT),
        },
        Effect::DelayedTrigger {
            trigger: enters_this_way(),
            body: Box::new(body),
            once: true,
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "when an exiled card enters under your control this way, [effect]", priority: 50, apply: when_enters_this_way } }
