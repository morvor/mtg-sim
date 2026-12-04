//! CR 608.2h: an effect that needs information from the object a trigger event was about
//! uses its last known information once that object has left the zone it was expected
//! in, also when it went to a hidden zone (a library, another player's hand), where
//! the ability can't find it (CR 400.7, 603.6).

use super::r603_audit_common::supported;
use super::r703_common::run_effect;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 controls Narci, Fable Singer and History of Benalia (owned by `owner`), whose
/// final chapter ability is on the stack; the Saga is then moved to `to`.
fn narci_with_saga_moved(owner: PlayerId, to: Zone) -> TestGame {
    supported("Narci, Fable Singer");
    supported("History of Benalia");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Narci, Fable Singer");
    let saga = t.battlefield(owner, "History of Benalia");
    if owner != P0 {
        run_effect(
            &mut t,
            P0,
            None,
            Effect::GainControl {
                what: Sel::Target(0),
                who: PlayerRef::You,
                duration: Duration::Permanent,
            },
            &[Entity::Object(saga)],
        );
    }
    t.g.objects[saga.0 as usize].counters.clear();
    t.g.add_counters(Entity::Object(saga), "lore", 2, None);
    t.resolve_all();
    t.g.add_counters(Entity::Object(saga), "lore", 1, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.move_object(saga, to, events::MoveCause::Effect, Some(P0))
        .unwrap();
    t.g.flush_events();
    t.resolve_all();
    // The chapter ability resolved all the same (CR 113.7a): P0's two Knights got +2/+1.
    let knights = t.named_on_battlefield("Knight Token");
    assert_eq!(knights.len(), 2, "{}", t.dump_log());
    for k in knights {
        assert_eq!(t.pt(k), (4, 3), "{}", t.dump_log());
    }
    t
}

#[test]
fn narci_reads_the_mana_value_of_a_saga_put_into_a_library() {
    cr!("608.2h", "113.7a", "714.2d");
    ruling!(
        "History of Benalia",
        "if the Saga gains or loses counters, or if it leaves the battlefield"
    );
    // The Saga is put on top of its owner's library while its final chapter ability is on
    // the stack. Narci's ability triggers as that ability resolves; X is the Saga's mana
    // value as it last existed on the battlefield, 3, though the card is now hidden.
    let t = narci_with_saga_moved(P0, Zone::Library(P0));
    assert_eq!((t.life(P0), t.life(P1)), (23, 17), "{}", t.dump_log());
}

#[test]
fn narci_reads_the_mana_value_of_a_stolen_saga_returned_to_its_owners_hand() {
    cr!("608.2h", "113.7a", "714.2d");
    // A Saga P0 controls and P1 owns is returned to P1's hand, hidden from P0.
    let t = narci_with_saga_moved(P1, Zone::Hand(P1));
    assert_eq!((t.life(P0), t.life(P1)), (23, 17), "{}", t.dump_log());
}
