//! "For each player who controlled a permanent destroyed this way, search your library for a basic
//! land card or a Desert card. Put those cards onto the battlefield tapped, then shuffle."
//! (Shai-Hulud) when nothing was destroyed: there's no player to search for, so no search, but the
//! library is shuffled (register `for-each-search-with-none-to-search-for`).

use crate::r603_audit_common::supported;
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn shai_hulud_searches_nothing_but_shuffles_if_nothing_was_destroyed() {
    cr!("608.2f", "609.3", "701.24a", "702.12b");
    interp!("for-each-search-with-none-to-search-for");
    for c in ["Shai-Hulud", "Ob Nixilis, Unshackled", "Cosi's Trickster"] {
        supported(c);
    }
    // Ob Nixilis, Unshackled: "Whenever an opponent searches their library, that player sacrifices
    // a creature of their choice and loses 10 life." Cosi's Trickster: "Whenever an opponent
    // shuffles their library, you may put a +1/+1 counter on this creature."
    // (What P1 controls, the lands P0 finds.)
    for (theirs, searches) in [
        (None, false),
        (Some("Darksteel Ingot"), false),
        (Some("Bonesplitter"), true),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Ob Nixilis, Unshackled");
        let trickster = t.battlefield(P1, "Cosi's Trickster");
        if let Some(c) = theirs {
            t.battlefield(P1, c);
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        let forest = t.library_top(P0, "Forest");
        t.answer_choose_moved(P0, &[Entity::Object(bears)]);
        t.answer_yes(P1, true);
        t.enter(P0, "Shai-Hulud");
        t.settle();
        t.resolve_all();
        let what = format!("{theirs:?}");
        assert_eq!(t.life(P0), if searches { 10 } else { 20 }, "{what}");
        let creatures = ["Grizzly Bears", "Shai-Hulud"].map(|c| t.named_on_battlefield(c).len());
        let sacrificed = 2 - creatures.iter().sum::<usize>();
        assert_eq!(sacrificed, usize::from(searches), "{what}");
        assert_eq!(t.on_battlefield(forest), searches, "{what}");
        assert_eq!(t.counters(trickster, "+1/+1"), 1, "shuffled, {what}");
    }
}
