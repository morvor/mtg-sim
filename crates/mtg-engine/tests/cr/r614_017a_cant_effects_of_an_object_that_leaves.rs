//! The "can't" effects that exist as an event is proposed apply to what a replacement effect
//! has happen instead, also when that moves the object they come from: "can't" effects
//! "follow similar rules" to replacement effects (CR 614.17) and "must exist before the
//! appropriate event occurs" (CR 614.17a), as replacement effects must (CR 614.4;
//! interpretation `cant-effects-exist-as-the-replaced-event-is-proposed`). Found by the
//! review of research-settled-1, point 1: Thalia, Heretic Cathar's effect applied to what
//! replaced her dying, Rampaging Ferocidon's didn't, or only in some orders.

use crate::r614_audit_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn no_life_is_gained_as_the_darkness_crystal_exiles_rampaging_ferocidon() {
    cr!("614.17", "614.17a", "614.6", "614.4");
    interp!("cant-effects-exist-as-the-replaced-event-is-proposed");
    supported("The Darkness Crystal");
    // P1's The Darkness Crystal: "If a nontoken creature an opponent controls would die,
    // instead exile it and you gain 2 life." P0's Rampaging Ferocidon and Giant Cindermaw:
    // "Players can't gain life."
    for hater in ["Rampaging Ferocidon", "Giant Cindermaw"] {
        supported(hater);
        // Dying alone.
        let mut t = TestGame::new(2);
        t.battlefield(P1, "The Darkness Crystal");
        let creature = t.battlefield(P0, hater);
        cast_resolve(&mut t, P0, "Murder", &[obj(creature)]);
        assert_eq!(t.zone(creature), Zone::Exile);
        assert_eq!(t.life(P1), 20, "{hater}");
        // Dying with another creature, whichever of the two events is replaced first.
        for first in [true, false] {
            let mut t = TestGame::new(2);
            t.battlefield(P1, "The Darkness Crystal");
            if first {
                t.battlefield(P0, hater);
            }
            t.battlefield(P0, "Grizzly Bears");
            if !first {
                t.battlefield(P0, hater);
            }
            cast_resolve(&mut t, P0, "Day of Judgment", &[]);
            assert!(t.in_exile(hater) && t.in_exile("Grizzly Bears"));
            assert_eq!(t.life(P1), 20, "{hater}, first: {first}");
        }
    }
    // Without it: 2 life for each creature.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "The Darkness Crystal");
    t.battlefield(P0, "Hill Giant");
    t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Day of Judgment", &[]);
    assert_eq!(t.life(P1), 24);
}

#[test]
fn life_gained_after_the_ferocidon_has_left_is_gained() {
    cr!("614.17a", "608.2c");
    interp!("cant-effects-exist-as-the-replaced-event-is-proposed");
    // P1 casts Lich's Caress on the Ferocidon: "Destroy target creature. You gain 3 life."
    // The 2 life of The Darkness Crystal is part of the event that takes the Ferocidon away;
    // the 3 life of the spell is gained afterward.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "The Darkness Crystal");
    let ferocidon = t.battlefield(P0, "Rampaging Ferocidon");
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    cast_resolve(&mut t, P1, "Lich's Caress", &[obj(ferocidon)]);
    assert_eq!(t.zone(ferocidon), Zone::Exile);
    assert_eq!(t.life(P1), 23);
    // Nor does a later replaced death find it.
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P1, "Murder", &[obj(bears)]);
    assert_eq!(t.life(P1), 25);
}

#[test]
fn ravenous_slime_gets_no_counters_as_it_exiles_blightbeetle() {
    cr!("614.17", "614.17a", "614.6");
    interp!("cant-effects-exist-as-the-replaced-event-is-proposed");
    ruling!(
        "Blightbeetle",
        "that player may apply that replacement effect"
    );
    supported("Ravenous Slime");
    supported("Blightbeetle");
    // P1's Ravenous Slime: "If a creature an opponent controls would die, instead exile it
    // and put a number of +1/+1 counters equal to that creature's power on this creature."
    // P0's Blightbeetle (1/1): "Creatures your opponents control can't have +1/+1 counters
    // put on them."
    let mut t = TestGame::new(2);
    let slime = t.battlefield(P1, "Ravenous Slime");
    let beetle = t.battlefield(P0, "Blightbeetle");
    cast_resolve(&mut t, P0, "Murder", &[obj(beetle)]);
    assert_eq!(t.zone(beetle), Zone::Exile);
    assert_eq!(t.counters(slime, "+1/+1"), 0);
    // Once it's gone, the next creature's power counts.
    let giant = t.battlefield(P0, "Hill Giant");
    cast_resolve(&mut t, P0, "Murder", &[obj(giant)]);
    assert_eq!(t.counters(slime, "+1/+1"), 3);
    // With a Hill Giant dying at the same time (Plague Wind: "Destroy all creatures you
    // don't control."), whichever of the two events is replaced first.
    for names in [
        ["Blightbeetle", "Hill Giant"],
        ["Hill Giant", "Blightbeetle"],
    ] {
        let mut t = TestGame::new(2);
        let slime = t.battlefield(P1, "Ravenous Slime");
        for n in names {
            t.battlefield(P0, n);
        }
        t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
        cast_resolve(&mut t, P1, "Plague Wind", &[]);
        assert!(t.in_exile("Blightbeetle") && t.in_exile("Hill Giant"));
        assert_eq!(t.counters(slime, "+1/+1"), 0, "{names:?}");
    }
}
