//! "Controlled continuously since the beginning of the turn" (CR 302.6) at its boundary: a
//! creature that came under its controller's control as the first thing in the turn to
//! get a timestamp hasn't been controlled since the turn began. Eon Hub skips the upkeep
//! and Necropotence the draw step, so Dryad Arbor, played as a land (no spell on the stack
//! first), is that first thing; Keldon Twilight doesn't let its controller sacrifice it.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_land_creature_played_first_in_the_turn_wasnt_controlled_since_the_turn_began() {
    cr!("302.6", "614.10");
    ruling!("Eon Hub", "The upkeep step is skipped entirely.");
    ruling!(
        "Dryad Arbor",
        "Dryad Arbor is played as a land. It doesn't use the stack"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Keldon Twilight");
    t.battlefield(P0, "Eon Hub");
    t.battlefield(P1, "Necropotence");
    let old = t.battlefield(P1, "Grizzly Bears");
    let arbor = t.hand(P1, "Dryad Arbor");
    let elves = t.hand(P1, "Llanowar Elves");
    let hand = t.hand_size(P1);
    t.advance_to(P1, Step::PrecombatMain);
    // The upkeep and the draw step were skipped (CR 614.10): the turn went from the untap
    // step to the main phase, and P1 drew no card.
    assert_eq!(t.g.turn.upkeeps, 0);
    assert_eq!(t.g.turn.step_log, vec![Step::Untap, Step::PrecombatMain]);
    assert_eq!(t.hand_size(P1), hand);
    t.play_land(P1, arbor).unwrap();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.player(P1).lands_played_this_turn, 1);
    let arbor = t.g.current(arbor);
    // Nothing had a timestamp in this turn before the Arbor entered (the untap step had
    // nothing to do).
    assert_eq!(t.obj_now(arbor).control_since, t.g.history.began_at);
    // It hasn't been under P1's control since the turn began (CR 302.6): it can't be
    // tapped for {G}, P1's only mana, to cast Llanowar Elves.
    assert!(t.cast(P1, elves).try_go().is_err());
    assert!(t.in_hand(P1, "Llanowar Elves"));
    // Nor sacrificed to Keldon Twilight ("a creature ... that they controlled since the
    // beginning of the turn"), though P1 would rather sacrifice it: the Bears are.
    t.answer_choose(P1, &[Entity::Object(arbor)]);
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(arbor));
    assert!(!t.on_battlefield(old));
}
