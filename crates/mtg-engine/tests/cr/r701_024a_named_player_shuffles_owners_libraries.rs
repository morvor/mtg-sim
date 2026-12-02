//! CR 701.24a, 608.2c: "Then they shuffle each nonland permanent they control into its
//! owner's library" (Teferi, Temporal Pilgrim) is the named player's instruction: they
//! shuffle every library they shuffle a permanent into, another owner's included, and
//! that owner doesn't shuffle their library (register
//! `shuffle-into-owners-library-by-the-instructions-player`).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn teferi_temporal_pilgrims_target_opponent_shuffles_another_owners_library() {
    cr!("701.24a", "608.2c", "603.2");
    interp!("shuffle-into-owners-library-by-the-instructions-player");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let teferi = t.battlefield(P0, "Teferi, Temporal Pilgrim");
    t.g.obj_mut(teferi).counters.insert("loyalty".into(), 12);
    // Psychogenic Probe: "Whenever a spell or ability causes a player to shuffle their
    // library, this artifact deals 2 damage to that player."
    t.battlefield(P0, "Psychogenic Probe");
    // P1 controls their own Grizzly Bears and P0's Llanowar Elves, and a Forest.
    let bears = t.battlefield(P1, "Grizzly Bears");
    let elves = t.battlefield(P1, "Llanowar Elves");
    t.g.obj_mut(elves).owner = P0;
    t.g.dirty = true;
    let forest = t.battlefield(P1, "Forest");
    t.library_top(P0, "Island");
    t.library_top(P1, "Island");
    // P1 returns the Forest, then shuffles the Bears and the Elves away.
    t.answer_choose(P1, &[Entity::Object(forest)]);
    t.activate(P0, teferi, 2, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert!(t.in_hand(P1, "Forest"), "{}", t.dump_log());
    assert!(matches!(t.zone(t.g.current(bears)), Zone::Library(p) if p == P1));
    assert!(matches!(t.zone(t.g.current(elves)), Zone::Library(p) if p == P0));
    // P1 shuffled their own library (2 damage) and P0's, which isn't theirs: P0 didn't
    // shuffle a library, so the Probe deals P0 no damage.
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
}
