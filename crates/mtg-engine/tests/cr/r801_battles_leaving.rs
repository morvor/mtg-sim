//! CR 801.2d with CR 801.7a: with the limited range of influence option, a battle leaving the
//! battlefield (or phasing out) is within a player's range through its protector as well as
//! its controller, as one entering is (work item engine-fixes-dec23-4).

use super::r603_audit_common::supported;
use super::r800_common::*;
use mtg_engine::battle::protector;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

const BELENON: &str = "Invasion of Belenon // Belenon War Anthem";

/// A table of five with range 1: P1 and P4 are within P0's range, P2 and P3 aren't. P2
/// controls a battle that `by` protects.
fn table(by: PlayerId) -> (TestGame, ObjectId) {
    supported(BELENON);
    let mut t = ranged(5, 1);
    let battle = t.battlefield(P2, BELENON);
    set_protector(&mut t, battle, by);
    assert_eq!(protector(&t.g, battle), Some(by));
    (t, battle)
}

fn put(t: &mut TestGame, id: ObjectId, to: Zone) {
    t.g.move_object(id, to, MoveCause::Effect, None).unwrap();
    t.g.flush_events();
    t.resolve_all();
}

#[test]
fn a_battle_leaving_is_seen_through_its_protector_in_range() {
    cr!("801.2d", "801.7", "801.7a");
    interp!("entering-event-includes-its-controller-for-range");
    supported("Super Shredder");
    // P0's Super Shredder: "Whenever another permanent leaves the battlefield, put a +1/+1
    // counter on Super Shredder." P2's battle is within P0's range if P1 protects it, not if
    // P3 does; where the card goes (P2's hand or graveyard) doesn't matter.
    for (by, counters) in [(P1, 1), (P3, 0)] {
        for to in [Zone::Hand(P2), Zone::Graveyard(P2), Zone::Exile] {
            let (mut t, battle) = table(by);
            let shredder = t.battlefield(P0, "Super Shredder");
            put(&mut t, battle, to);
            let n = t.counters(shredder, "+1/+1");
            assert_eq!(n, counters, "{by:?} {to:?}: {}", t.dump_log());
        }
    }
    // Another permanent of P2's, with no protector, isn't seen.
    let (mut t, _) = table(P1);
    let shredder = t.battlefield(P0, "Super Shredder");
    let bears = bear(&mut t, P2);
    put(&mut t, bears, Zone::Graveyard(P2));
    assert_eq!(t.counters(shredder, "+1/+1"), 0, "{}", t.dump_log());
}

#[test]
fn a_battle_put_into_a_graveyard_or_a_hand_is_seen_through_its_protector() {
    cr!("801.2d", "801.7", "801.7a", "801.10");
    interp!("entering-event-includes-its-controller-for-range");
    interp!("leaving-event-owner-not-judged-for-range");
    // Last Laugh deals 1 damage to each creature and player in range, P2 not included.
    supported("Last Laugh");
    let (mut t, battle) = table(P1);
    t.battlefield(P0, "Last Laugh");
    t.battlefield(P0, "Hill Giant");
    put(&mut t, battle, Zone::Graveyard(P2));
    let lives = [P0, P1, P2, P3, P4].map(|p| t.life(p));
    assert_eq!(lives, [19, 19, 20, 20, 19], "{}", t.dump_log());
    // Kothophed: "Whenever a permanent owned by another player is put into a graveyard from
    // the battlefield, you draw a card and you lose 1 life."
    supported("Kothophed, Soul Hoarder");
    for (by, seen) in [(P1, 1), (P3, 0)] {
        let (mut t, battle) = table(by);
        t.battlefield(P0, "Kothophed, Soul Hoarder");
        t.library_top(P0, "Island");
        let hand = t.hand_size(P0);
        put(&mut t, battle, Zone::Graveyard(P2));
        assert_eq!(t.hand_size(P0), hand + seen, "{by:?}: {}", t.dump_log());
        assert_eq!(t.life(P0), 20 - seen as i32, "{by:?}: {}", t.dump_log());
    }
    // Liability and Warped Devotion trigger, but P2 is out of P0's range: nothing happens to
    // that player.
    for (name, to) in [
        ("Liability", Zone::Graveyard(P2)),
        ("Warped Devotion", Zone::Hand(P2)),
    ] {
        supported(name);
        let (mut t, battle) = table(P1);
        t.battlefield(P0, name);
        t.g.move_object(battle, to, MoveCause::Effect, None)
            .unwrap();
        t.g.flush_events();
        t.settle();
        assert_eq!(t.stack_len(), 1, "{name}: {}", t.dump_log());
        let hand = t.hand_size(P2);
        t.resolve_all();
        assert_eq!((t.life(P2), t.hand_size(P2)), (20, hand), "{name}");
    }
}

#[test]
fn a_leaving_event_naming_the_controller_includes_that_player() {
    cr!("801.7");
    interp!("entering-event-includes-its-controller-for-range");
    // "Whenever a permanent an opponent controls is put into a graveyard from the
    // battlefield" names P2, who is out of P0's range.
    supported("Sarulf, Realm Eater");
    let (mut t, battle) = table(P1);
    let sarulf = t.battlefield(P0, "Sarulf, Realm Eater");
    put(&mut t, battle, Zone::Graveyard(P2));
    assert_eq!(t.counters(sarulf, "+1/+1"), 0, "{}", t.dump_log());
    let bears = bear(&mut t, P1);
    put(&mut t, bears, Zone::Graveyard(P1));
    assert_eq!(t.counters(sarulf, "+1/+1"), 1, "{}", t.dump_log());
}

#[test]
fn a_battle_phasing_out_is_seen_through_its_protector() {
    cr!("801.2d", "801.7", "702.26b");
    interp!("entering-event-includes-its-controller-for-range");
    supported("The War Doctor");
    for (by, counters) in [(P1, 1), (P3, 0)] {
        let (mut t, battle) = table(by);
        let doctor = t.battlefield(P0, "The War Doctor");
        mtg_engine::keyword_impls::phase_out(&mut t.g, vec![battle]);
        t.g.flush_events();
        t.resolve_all();
        assert_eq!(
            t.counters(doctor, "time"),
            counters,
            "{by:?}: {}",
            t.dump_log()
        );
    }
}
