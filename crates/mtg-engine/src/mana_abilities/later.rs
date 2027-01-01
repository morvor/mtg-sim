//! What comes later of activating a permanent's mana ability that the player would rather didn't,
//! by the ability's effect or as the permanent is tapped for it: a price of its mana, as what its
//! cost takes is ([`super::price`], [`super::as_made`]; register
//! `what-stays-pays-before-a-treasure`).

use super::{as_tapped, price, TapHarm};
use crate::ability::*;
use crate::game::Game;
use crate::object::GameObject;
use crate::types::*;

/// What becomes of the permanent, or what it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Later {
    /// "This land doesn't untap during your next untap step." (Thalakos Lowlands), it gets a
    /// counter that has it not untap (Veldt), it doesn't untap anyway ("This artifact doesn't untap
    /// during your untap step.", Mana Vault; Back to Basics), or an ability that triggers as it's
    /// tapped says so ("... that land doesn't untap during its controller's next untap step.",
    /// Vorinclex, Voice of Hunger).
    StaysTapped,
    /// "During your next untap step, as you untap your permanents, return this land to its owner's
    /// hand." (Undiscovered Paradise)
    Returns,
    /// "Whenever you tap this land for mana, target opponent creates a 1/1 colorless Spirit creature
    /// token." (Forbidden Orchard)
    HelpsOpponent,
    /// "An opponent gains control of this land at the beginning of the next end step." (Rainbow
    /// Vale)
    GivenAway,
    /// "When enchanted land becomes tapped, destroy it." (Blight)
    Destroyed,
}

impl Later {
    /// How dear that is.
    pub fn rank(self) -> u8 {
        match self {
            Later::StaysTapped | Later::Returns | Later::HelpsOpponent => price::TAKES_OTHERWISE,
            Later::GivenAway | Later::Destroyed => price::GIVES_UP,
        }
    }
}

/// What becomes of `o` as `p` activates its mana ability `act`, with the triggered abilities
/// `harms` ([`super::tap_harms`]): the dearest of that, and what it does for an opponent.
pub(super) fn of(
    g: &Game,
    p: PlayerId,
    o: &GameObject,
    act: &ActivatedAbility,
    harms: &[TapHarm],
) -> Vec<Later> {
    let taps = act.cost.has_tap();
    let triggered = harms.iter().filter(|_| taps).filter_map(|h| {
        let later = by_trigger(&h.3.body.effect)?;
        // (It's an opponent of the ability's controller who gets it.)
        let is_cost = later != Later::HelpsOpponent || h.1 == p;
        as_tapped(g, p, o.id, h, true).filter(|_| is_cost)?;
        Some(later)
    });
    let stays = (taps && g.doesnt_untap(o.id)).then_some(Later::StaysTapped);
    let each = by_effect(o, &act.body.effect).into_iter().chain(stays);
    let (mut out, own): (Vec<Later>, Vec<Later>) =
        (each.chain(triggered)).partition(|later| *later == Later::HelpsOpponent);
    out.extend(own.into_iter().max_by_key(|later| later.rank()));
    out
}

/// What the `effect` of an ability that triggers on a permanent becoming tapped, or being tapped for
/// mana, has become of it, or gives an opponent of the ability's controller. (Not what else it does:
/// cards milled, poison counters, life another player gains.)
pub(super) fn by_trigger(effect: &Effect) -> Option<Later> {
    let it = |what: &Sel| matches!(what, Sel::TriggerObject);
    match effect {
        Effect::Seq(v) => v.iter().find_map(by_trigger),
        Effect::Destroy { what, .. } if it(what) => Some(Later::Destroyed),
        Effect::AddRestriction {
            restriction: Restriction::DoesntUntap(Filter::In(what)),
            ..
        } if it(what) => Some(Later::StaysTapped),
        Effect::CreateToken {
            controller: PlayerRef::Target(_) | PlayerRef::ChosenOpponent | PlayerRef::EachOpponent,
            ..
        } => Some(Later::HelpsOpponent),
        _ => None,
    }
}

/// What `effect`, of a mana ability of `o`, has become of `o`.
fn by_effect(o: &GameObject, effect: &Effect) -> Option<Later> {
    match effect {
        Effect::Seq(v) => v.iter().find_map(|e| by_effect(o, e)),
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
