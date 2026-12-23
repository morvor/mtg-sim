//! Season of the Witch: a creature that can't attack without companions could have attacked
//! only if they could have attacked too (CR 508.1c).

use crate::combat2_common::supported;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0 controls `creatures` and doesn't attack; which of them are on the battlefield after
/// the end step's trigger.
fn survivors(creatures: &[&str], also: impl FnOnce(&mut TestGame)) -> Vec<bool> {
    supported("Season of the Witch");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Season of the Witch");
    let ids: Vec<ObjectId> = creatures
        .iter()
        .map(|c| {
            supported(c);
            t.battlefield(P0, c)
        })
        .collect();
    also(&mut t);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    ids.iter().map(|c| t.on_battlefield(*c)).collect()
}

#[test]
fn a_creature_that_cant_attack_alone_couldnt_attack_without_a_companion() {
    cr!("508.1a", "508.1c");
    ruling!(
        "Season of the Witch",
        "A creature won’t be destroyed if it was unable to attack that turn"
    );
    ruling!(
        "Ember Beast",
        "two Ember Beasts can attack or block together"
    );
    // Alone, or with a creature that couldn't attack either (defender).
    assert_eq!(survivors(&["Mogg Flunkies"], |_| ()), [true]);
    assert_eq!(
        survivors(&["Ember Beast", "Wall of Stone"], |_| ()),
        [true, true]
    );
    // With a creature that could attack, or another that can't attack alone.
    assert_eq!(
        survivors(&["Mogg Flunkies", "Grizzly Bears"], |_| ()),
        [false, false]
    );
    assert_eq!(
        survivors(&["Ember Beast", "Mogg Flunkies"], |_| ()),
        [false, false]
    );
    // Silent Arbiter: "No more than one creature can attack each combat."
    assert_eq!(
        survivors(&["Mogg Flunkies", "Grizzly Bears"], |t| {
            t.battlefield(P1, "Silent Arbiter");
        }),
        [true, false]
    );
}

#[test]
fn a_creature_that_needs_two_others_couldnt_attack_with_one() {
    cr!("508.1c");
    assert_eq!(
        survivors(&["Orcish Conscripts", "Grizzly Bears"], |_| ()),
        [true, false]
    );
    assert_eq!(
        survivors(
            &["Orcish Conscripts", "Grizzly Bears", "Hill Giant"],
            |_| ()
        ),
        [false, false, false]
    );
    // Mogg Flunkies can attack with the other two.
    assert_eq!(
        survivors(
            &["Orcish Conscripts", "Mogg Flunkies", "Hill Giant"],
            |_| ()
        ),
        [false, false, false]
    );
    assert_eq!(
        survivors(&["Orcish Conscripts", "Orcish Conscripts"], |_| ()),
        [true, true]
    );
}

#[test]
fn a_creature_that_needs_a_black_or_green_attacker_couldnt_attack_without_one() {
    cr!("508.1c");
    assert_eq!(
        survivors(&["Scarred Puma", "Hill Giant"], |_| ()),
        [true, false]
    );
    assert_eq!(
        survivors(&["Scarred Puma", "Hill Giant", "Grizzly Bears"], |_| ()),
        [false, false, false]
    );
}
