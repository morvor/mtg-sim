//! CR 701.63: endure.

use crate::a701_028_071_common::*;
use mtg_engine::ability::*;
use mtg_engine::events::MoveCause;
use mtg_engine::kwa::endure::ENDURED;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn spirits(t: &TestGame) -> Vec<ObjectId> {
    t.g.permanents()
        .filter(|o| o.is_token() && o.chars.has_subtype("Spirit"))
        .map(|o| o.id)
        .collect()
}

#[test]
fn endure_puts_counters_on_it_or_creates_a_spirit() {
    cr!("701.63a");
    ruling!(
        "Warden of the Grove",
        "You choose whether to put +1/+1 counters on the creature or create a Spirit token as the ability that includes the endure instruction is resolving."
    );
    supported("Fortress Kin-Guard");
    // "When this creature enters, it endures 1."
    let mut t = TestGame::new(2);
    option(&mut t, P0, 0);
    let guard = t.enter(P0, "Fortress Kin-Guard");
    t.resolve_all();
    assert_eq!(t.counters(guard, "+1/+1"), 1);
    assert!(spirits(&t).is_empty());
    // Or an N/N white Spirit creature token.
    let mut t = TestGame::new(2);
    option(&mut t, P0, 1);
    let guard = t.enter(P0, "Fortress Kin-Guard");
    t.resolve_all();
    assert_eq!(t.counters(guard, "+1/+1"), 0);
    let s = spirits(&t);
    assert_eq!(s.len(), 1);
    assert_eq!(t.pt(s[0]), (1, 1));
    assert_eq!(t.obj(s[0]).chars.colors, ColorSet::single(Color::White));
    assert_eq!(t.obj(s[0]).controller, P0);
    // Bigger N: a 3/3.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    option(&mut t, P0, 1);
    run(
        &mut t,
        P0,
        Some(bears),
        ka(KeywordAction::Endure, Sel::This, 3),
        &[],
    );
    assert_eq!(t.pt(spirits(&t)[0]), (3, 3));
}

#[test]
fn a_permanent_that_left_endures_by_creating_a_spirit() {
    cr!("701.63a");
    ruling!(
        "Warden of the Grove",
        "if the creature is no longer on the battlefield), you’ll just create a Spirit token."
    );
    let mut t = TestGame::new(2);
    let guard = t.enter(P0, "Fortress Kin-Guard");
    t.settle();
    t.g.move_object(guard, Zone::Hand(P0), MoveCause::Effect, None);
    option(&mut t, P0, 0);
    t.resolve_all();
    let s = spirits(&t);
    assert_eq!(s.len(), 1);
    assert_eq!(t.obj(s[0]).controller, P0);
}

#[test]
fn enduring_zero_does_nothing() {
    cr!("701.63b");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    option(&mut t, P0, 1);
    run(
        &mut t,
        P0,
        Some(bears),
        ka(KeywordAction::Endure, Sel::This, 0),
        &[],
    );
    assert!(spirits(&t).is_empty());
    assert_eq!(t.counters(bears, "+1/+1"), 0);
    assert!(custom_events(&t, ENDURED).is_empty());
    // The choice wasn't even asked.
    assert!(t
        .asked()
        .iter()
        .all(|(_, d)| !matches!(d, Decision::ChooseOption { .. })));
}

/// Another way in which counters can't be put on it: nothing's asked, and the token is created.
#[test]
fn a_permanent_that_cant_have_counters_endures_by_creating_a_spirit() {
    cr!("701.63a", "608.2d", "614.17");
    interp!("impossible-choice-options-not-offered");
    ruling!(
        "Warden of the Grove",
        "If you can’t put +1/+1 counters on the creature for any reason as an endure ability resolves"
    );
    ruling!(
        "Blightbeetle",
        "If a resolving spell or ability says that a player may put +1/+1 counters on that creature, that player can’t choose to do so."
    );
    // Dusyut Earthcarver: "When this creature enters, it endures 3."
    supported("Dusyut Earthcarver");
    supported("Blightbeetle");
    supported("Solemnity");
    // Blightbeetle: "Creatures your opponents control can't have +1/+1 counters put on them."
    for (owner, name, can) in [
        (P1, "Hill Giant", true),
        (P0, "Blightbeetle", true),
        (P1, "Blightbeetle", false),
        (P1, "Solemnity", false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(owner, name);
        let carver = t.enter(P0, "Dusyut Earthcarver");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        let from = t.asked().len();
        if can {
            option(&mut t, P0, 0);
        }
        t.resolve();
        let asked = (t.asked()[from..].iter())
            .filter(|(p, d)| *p == P0 && matches!(d, Decision::ChooseOption { .. }))
            .count();
        assert_eq!(asked, usize::from(can), "{owner:?} {name}");
        assert_eq!(t.counters(carver, "+1/+1"), if can { 3 } else { 0 });
        let s: Vec<_> = spirits(&t).into_iter().map(|s| t.pt(s)).collect();
        assert_eq!(
            s,
            if can { vec![] } else { vec![(3, 3)] },
            "{owner:?} {name}"
        );
    }
}
