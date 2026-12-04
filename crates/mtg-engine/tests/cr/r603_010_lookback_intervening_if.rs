//! CR 603.10, 603.10a, 603.4: whether an ability that looks back in time triggers is
//! determined from the game immediately before its trigger event, the check of its
//! intervening "if" included: a condition about the permanents on the battlefield sees
//! those that left in the event (`lookback-intervening-if-sees-the-board-before`). The
//! condition is checked again, against the game as it is then, as the ability resolves.

use mtg_engine::card::card;
use mtg_engine::testing::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

#[test]
fn attendant_of_vraska_dying_with_vraska_triggers_and_does_nothing() {
    cr!("603.10", "603.10a", "603.4");
    interp!("lookback-intervening-if-sees-the-board-before");
    ruling!(
        "Attendant of Vraska",
        "If you don’t control a Vraska planeswalker as Attendant of Vraska’s triggered ability resolves, possibly because Vraska left the battlefield at the same time as Attendant of Vraska, you won’t gain life."
    );
    for name in [
        "Attendant of Vraska",
        "Vraska, Golgari Queen",
        "Planar Cleansing",
    ] {
        supported(name);
    }
    // "When this creature dies, if you control a Vraska planeswalker, you gain life equal
    // to this creature's power." Planar Cleansing destroys the Attendant and Vraska at
    // once. P0 controlled a Vraska planeswalker immediately before, so the ability
    // triggers; as it resolves P0 controls none, and it does nothing (the ruling). With a
    // Vraska put onto the battlefield while the ability waits, P0 controls one as it
    // resolves and gains 3 life, the Attendant's power as it last existed.
    for vraska_in_response in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Vraska, Golgari Queen");
        t.battlefield(P0, "Attendant of Vraska");
        t.lands(P0, "Plains", 6);
        let cleansing = t.hand(P0, "Planar Cleansing");
        t.cast(P0, cleansing).go();
        t.resolve();
        assert!(t.in_graveyard(P0, "Attendant of Vraska"));
        assert!(t.in_graveyard(P0, "Vraska, Golgari Queen"));
        assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
        if vraska_in_response {
            t.battlefield(P0, "Vraska, Golgari Queen");
        }
        t.resolve_all();
        let gained = if vraska_in_response { 3 } else { 0 };
        assert_eq!(t.life(P0), 20 + gained, "{}", t.dump_log());
    }
}

#[test]
fn drizzt_compares_a_dying_elesh_norns_power_with_his_own_before_she_left() {
    cr!("603.10", "603.10a", "603.4");
    interp!("lookback-intervening-if-sees-the-board-before");
    ruling!(
        "Drizzt Do'Urden",
        "Drizzt's last ability checks his power both at the time the creature dies and at the time the ability resolves."
    );
    for name in ["Drizzt Do'Urden", "Elesh Norn, Grand Cenobite", "Murder"] {
        supported(name);
    }
    // "Whenever a creature dies, if it had power greater than Drizzt's power, put a number
    // of +1/+1 counters on Drizzt equal to the difference." Elesh Norn (4/7, "Other
    // creatures you control get +2/+2") makes Drizzt 5/5. She dies: immediately before
    // the event her power, 4, isn't greater than Drizzt's, 5 (603.10: "the appearance of
    // objects immediately prior to the event"), so the ability doesn't trigger, although
    // Drizzt is 3/3 once she has left.
    let mut t = TestGame::new(2);
    let d = t.battlefield(P0, "Drizzt Do'Urden");
    let norn = t.battlefield(P0, "Elesh Norn, Grand Cenobite");
    assert_eq!(t.pt(d).0, 5);
    t.lands(P0, "Swamp", 3);
    let murder = t.hand(P0, "Murder");
    t.cast(P0, murder).target(norn).go();
    t.resolve();
    assert!(t.in_graveyard(P0, "Elesh Norn, Grand Cenobite"));
    assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.counters(d, "+1/+1"), 0);
    assert_eq!(t.pt(d).0, 3);
}
