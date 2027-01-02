//! CR 614.12: how a replacement effect applies to an entering permanent goes by that permanent
//! "as it would exist on the battlefield", not by the card it is where it comes from.

use crate::r613_audit_common::cast_resolve;
use mtg_engine::testing::*;
use mtg_engine::*;

/// "Each other Vehicle and creature you control enters with an additional +1/+1 counter on it if
/// its mana value is 4 or less. Otherwise, it enters with three ..." (Thunderous Velocipede): a
/// manifested card is a 2/2 creature without a mana cost there.
#[test]
fn a_manifested_card_enters_with_the_counters_for_mana_value_0() {
    cr!("614.12", "202.3a", "701.40a", "708.2a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderous Velocipede");
    t.library_top(P0, "Craw Wurm");
    cast_resolve(&mut t, P0, "Soul Summons", &[]);
    let down = |o: &ObjectId| t.obj(*o).face_down;
    let manifested: Vec<ObjectId> = t.g.battlefield.iter().copied().filter(down).collect();
    assert_eq!(manifested.len(), 1);
    assert_eq!(t.g.mana_value_of(manifested[0]), 0);
    assert_eq!(t.counters(manifested[0], "+1/+1"), 1);
    assert_eq!(t.pt(manifested[0]), (3, 3));
    let wurm = t.enter(P0, "Craw Wurm");
    assert_eq!(t.g.mana_value_of(wurm), 6);
    assert_eq!(t.counters(wurm, "+1/+1"), 3);
}
