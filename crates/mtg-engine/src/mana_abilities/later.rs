//! What the effect of a mana ability does to its own permanent for later that the player would
//! rather it didn't: a price of its mana, as what its cost takes is ([`super::price`],
//! [`super::as_made`]; register `automatic-mana-payment`).

use super::price;
use crate::ability::*;
use crate::object::GameObject;
use crate::types::*;

/// What becomes of the permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Later {
    /// "This land doesn't untap during your next untap step." (Thalakos Lowlands), or it gets a
    /// counter that has it not untap (Veldt).
    StaysTapped,
    /// "During your next untap step, as you untap your permanents, return this land to its owner's
    /// hand." (Undiscovered Paradise)
    Returns,
    /// "An opponent gains control of this land at the beginning of the next end step." (Rainbow
    /// Vale)
    GivenAway,
}

impl Later {
    /// How dear that is.
    pub fn rank(self) -> u8 {
        match self {
            Later::StaysTapped | Later::Returns => price::TAKES_OTHERWISE,
            Later::GivenAway => price::GIVES_UP,
        }
    }
}

/// What `effect`, of a mana ability of `o`, has become of `o`.
pub(super) fn of(o: &GameObject, effect: &Effect) -> Option<Later> {
    match effect {
        Effect::Seq(v) => v.iter().find_map(|e| of(o, e)),
        Effect::AddRestriction {
            restriction: Restriction::DoesntUntap(Filter::In(what)),
            ..
        } if matches!(**what, Sel::This) => Some(Later::StaysTapped),
        Effect::AddCounters {
            what: Sel::This,
            kind,
            ..
        } if keeps_tapped(o, kind) => Some(Later::StaysTapped),
        Effect::DuringNext {
            part: NextTurnPart::UntapStep,
            effect,
            ..
        } => match &**effect {
            Effect::Move {
                what: Sel::This,
                to,
            } if to.zone == ZoneKind::Hand => Some(Later::Returns),
            _ => None,
        },
        Effect::DelayedTrigger { body, .. } => gives_away(&body.effect).then_some(Later::GivenAway),
        _ => None,
    }
}

/// Whether `o` doesn't untap while it has a counter of that kind.
fn keeps_tapped(o: &GameObject, kind: &CounterKind) -> bool {
    let has_one = |c: &Condition| match c {
        Condition::Compare(Value::CountersOn(on, Some(k)), Cmp::Ge, Value::Const(1)) => {
            matches!(**on, Sel::This) && k == kind
        }
        _ => false,
    };
    let stays = |e: &StaticEffect| {
        matches!(
            e,
            StaticEffect::Restriction(Restriction::DoesntUntap(Filter::Source))
        )
    };
    o.chars.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Static(s) => stays(&s.effect) && s.condition.as_ref().is_some_and(has_one),
        _ => false,
    })
}

/// Whether `effect` has another player gain control of something for good.
fn gives_away(effect: &Effect) -> bool {
    match effect {
        Effect::Seq(v) => v.iter().any(gives_away),
        Effect::GainControl {
            who,
            duration: Duration::Permanent,
            ..
        } => !matches!(who, PlayerRef::You),
        _ => false,
    }
}
