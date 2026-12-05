//! "[Target creature phases out until ~ leaves the battlefield.] Tap that creature as it
//! phases in this way." (Oubliette): the creature phases in tapped when the "until" event
//! happens (CR 610.4, 702.26); it doesn't become tapped (its rulings), and a creature
//! that phases in another way isn't tapped ([`Effect::PhaseOutUntil`]'s `tapped`).

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

fn phase_in_tapped(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(l) != "tap that creature as it phases in this way" {
        return false;
    }
    match prev {
        Effect::PhaseOutUntil { tapped, .. } if !*tapped => {
            *tapped = true;
            true
        }
        _ => false,
    }
}

inventory::submit! { FollowupPattern { name: "tap that creature as it phases in this way", priority: 50, apply: phase_in_tapped } }
