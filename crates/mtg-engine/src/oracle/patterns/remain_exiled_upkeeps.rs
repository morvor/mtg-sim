//! "[Exile all permanents.] For as long as any of those cards remain exiled, at the
//! beginning of each player's upkeep, that player returns one of the exiled cards they own
//! to the battlefield." (Dimensional Breach): a delayed triggered ability with a duration
//! (CR 603.7b, [`TriggerCond::ForAsLongAs`]) that ends once none of the cards the exile
//! instruction exiled is still in exile (each a new object once it leaves, CR 400.7); each
//! upkeep, the active player chooses one of those cards they own and puts it onto the
//! battlefield under their control (its rulings: "Each player chooses which one of their
//! exiled cards to return during each of their upkeeps"; a card that can't legally be put
//! onto the battlefield can't be chosen, `attach::only_enterable`).

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

/// The cards the exile instruction exiled.
pub const EXILED: Var = vars::USER + 9763;

/// The exiled cards still in exile.
pub fn still_exiled() -> Filter {
    Filter::and(vec![
        Filter::In(Box::new(Sel::Var(EXILED))),
        Filter::InZone(ZoneKind::Exile),
    ])
}

/// The delayed ability's trigger condition.
pub fn each_upkeep_while_exiled() -> TriggerCond {
    TriggerCond::ForAsLongAs(
        Box::new(TriggerCond::BeginningOf {
            step: TriggerStep::Upkeep,
            whose: PlayerRel::Any,
        }),
        Condition::Exists(still_exiled()),
    )
}

/// "that player returns one of the exiled cards they own to the battlefield".
pub fn return_one() -> Effect {
    Effect::AsPlayer {
        who: PlayerRef::TriggerPlayer,
        effect: Box::new(Effect::Move {
            what: Sel::Choose {
                chooser: PlayerRef::You,
                filter: Filter::and(vec![still_exiled(), Filter::OwnedBy(PlayerRel::You)]),
                count: Value::c(1),
                up_to: false,
                store: None,
            },
            to: Destination::battlefield().under_your_control(),
        }),
    }
}

fn while_exiled_each_upkeep(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(l)
        != "for as long as any of those cards remain exiled, at the beginning of each player's upkeep, that player returns one of the exiled cards they own to the battlefield"
    {
        return false;
    }
    if !matches!(
        prev,
        Effect::Exile {
            face_down: false,
            ..
        }
    ) {
        return false;
    }
    let old = std::mem::take(prev);
    *prev = Effect::Seq(vec![
        old,
        Effect::Store {
            var: EXILED,
            sel: Sel::Var(vars::IT),
        },
        Effect::DelayedTrigger {
            trigger: each_upkeep_while_exiled(),
            body: Box::new(Body::effect(return_one())),
            once: false,
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "for as long as any of those cards remain exiled, at the beginning of each player's upkeep, that player returns one of the exiled cards they own to the battlefield", priority: 50, apply: while_exiled_each_upkeep } }
