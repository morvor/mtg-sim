//! CR 603.2d with "This ability triggers only once each turn": an effect that makes a
//! triggered ability trigger an additional time (Teysa Karlov) can't make such an ability
//! trigger twice in a turn. The engine already capped "This ability triggers only once." and
//! "only twice each turn" this way (Acrobatic Cheerleader's ruling, `trigger_limits.rs`) but
//! not "only once each turn": Vraan, Executioner Thane triggered twice with Teysa Karlov.
//! Found by nversion-settle-3's review (the clean-room settle reference's reading 26 takes
//! the cap).

use crate::r603_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Lethal damage marked on `id`.
fn lethal(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.objects[id.0 as usize].damage = n;
    t.g.dirty = true;
}

#[test]
fn teysa_karlov_doesnt_make_an_ability_that_triggers_only_once_each_turn_trigger_twice() {
    cr!("603.2d", "603.2c");
    interp!("once-each-turn-caps-additional-triggers");
    ruling!(
        "Teysa Karlov",
        "Teysa's effect doesn't copy the triggered ability; it just causes the ability to trigger twice."
    );
    supported("Vraan, Executioner Thane");
    supported("Teysa Karlov");
    let mut t = TestGame::new(2);
    // Vraan, Executioner Thane: "Whenever one or more other creatures you control die, each
    // opponent loses 2 life and you gain 2 life. This ability triggers only once each turn."
    t.battlefield(P0, "Vraan, Executioner Thane");
    // Teysa Karlov: "If a creature dying causes a triggered ability of a permanent you
    // control to trigger, that ability triggers an additional time."
    t.battlefield(P0, "Teysa Karlov");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    lethal(&mut t, bears, 2);
    t.settle();
    // A creature dying makes Vraan's ability trigger: once, not twice.
    assert_eq!(
        triggers_of(&t, "Vraan, Executioner Thane"),
        1,
        "{}",
        t.dump_log()
    );
    t.resolve_all();
    assert_eq!((t.g.player(P0).life, t.g.player(P1).life), (22, 18));
    // Another creature dies the same turn: it has triggered this turn, so it doesn't.
    lethal(&mut t, giant, 3);
    t.settle();
    assert_eq!(
        triggers_of(&t, "Vraan, Executioner Thane"),
        0,
        "{}",
        t.dump_log()
    );
}
