//! Chaos Mutation ("Exile any number of target creatures controlled by different players.
//! ..."): as it resolves, "controlled by different players" is checked among every target
//! chosen, one that has left the battlefield included, by its last known information
//! (register `dependent-target-checked-against-an-illegal-target`, decided). The clean-room
//! stack reference ignores a target that left (its reading 1); this is the difference the
//! nversion-stack-2 comparison counts apart under that entry.

use mtg_engine::mana::ManaType;

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn lots(t: &mut TestGame, p: PlayerId) {
    for ty in [ManaType::U, ManaType::B, ManaType::R, ManaType::C] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 4);
    }
}

#[test]
fn a_target_that_left_still_counts_for_controlled_by_different_players() {
    cr!("608.2b");
    ruling!(
        "Chaos Mutation",
        "no two targets may be controlled by the same player"
    );
    interp!("dependent-target-checked-against-an-illegal-target");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    t.set_step(P0, Step::PrecombatMain);
    lots(&mut t, P0);
    let cm = t.hand(P0, "Chaos Mutation");
    let _cm = t
        .cast(P0, cm)
        .targets(&[Entity::Object(bears), Entity::Object(giant)])
        .go();
    // In response P1 gains control of the Bears (Ray of Command), then destroys them
    // (Murder): the Bears were last controlled by P1, as the Giant is.
    lots(&mut t, P1);
    let murder = t.hand(P1, "Murder");
    t.cast(P1, murder).target(bears).go();
    let ray = t.hand(P1, "Ray of Command");
    t.cast(P1, ray).target(bears).go();
    t.resolve(); // Ray of Command
    t.resolve(); // Murder
    assert!(!t.on_battlefield(bears));
    // Chaos Mutation: the Giant and the Bears' last known information share a controller,
    // so the Giant is illegal too, every target is illegal, and the spell doesn't resolve.
    // (Ray of Command's "when you lose control of the creature" trigger resolves first.)
    t.resolve_all();
    assert!(t.on_battlefield(giant));
    assert!(t.in_graveyard(P0, "Chaos Mutation"));
}
