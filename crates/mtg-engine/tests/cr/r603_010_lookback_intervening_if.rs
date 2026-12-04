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
