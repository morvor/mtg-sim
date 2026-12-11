//! CR 702.103f with 704.3 and 704.5m: a bestowed Aura attached to an illegal object becomes
//! unattached and ceases to be bestowed "as an exception to rule 704.5m", so as a
//! state-based action: the check that puts the enchanted creature into the graveyard finds
//! the Aura still legally attached (704.3: the check looks at the game as it begins), and
//! the next check unattaches it. Found by nversion-settle-3's differential harness (the
//! engine unattached it in the same check as the creature died).

use crate::common_k702_011_017::assert_supported;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::bestow::is_bestowed;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn a_bestowed_aura_whose_creature_dies_is_unattached_by_the_next_check() {
    cr!("702.103f", "704.3", "704.5m");
    ruling!(
        "Boon Satyr",
        "Unlike other Auras, an Aura with bestow isn't put into its owner's graveyard if the enchanted creature leaves the battlefield or becomes an illegal creature for the Aura to enchant."
    );
    ruling!(
        "Nyxborn Rollicker",
        "Unlike other Auras, an Aura with bestow isn't put into its owner's graveyard if it becomes unattached."
    );
    assert_supported("Nyxborn Rollicker");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    // Nyxborn Rollicker ({R} 1/1, bestow {1}{R}, "Enchanted creature gets +1/+1.") cast
    // bestowed on the Bears.
    t.lands(P0, "Mountain", 2);
    let card = t.hand(P0, "Nyxborn Rollicker");
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Bestow))
        .target(bears)
        .go();
    t.resolve_all();
    let aura = t.g.current(card);
    assert!(is_bestowed(&t.g, aura));
    assert_eq!(t.pt(bears), (3, 3));
    // Lethal damage for the 3/3 Bears.
    t.g.objects[bears.0 as usize].damage = 3;
    t.g.dirty = true;
    // The first check puts the Bears into the graveyard; the Aura was legally attached as
    // the check began.
    assert!(t.g.check_sbas());
    assert_eq!(t.zone(bears), Zone::Graveyard(P0));
    assert!(is_bestowed(&t.g, aura), "{}", t.dump_log());
    assert!(!t.obj_now(aura).is_creature());
    // The next check unattaches it, and it ceases to be bestowed: a 1/1 enchantment
    // creature, still on the battlefield.
    assert!(t.g.check_sbas());
    t.g.recompute();
    assert!(!is_bestowed(&t.g, aura));
    assert_eq!(t.obj_now(aura).attached_to, None);
    assert!(t.obj_now(aura).is_creature());
    assert_eq!(t.pt(aura), (1, 1));
    assert_eq!(t.zone(aura), Zone::Battlefield);
}
