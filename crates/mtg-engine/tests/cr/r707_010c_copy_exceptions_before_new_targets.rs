//! CR 707.9b, 707.10c: a copy effect's exceptions ("except that the copy is red", Fork) are
//! part of the copy's copiable values as it's created, so the copy's new targets are chosen
//! with them: Fork's red copy can't be given a new target with protection from red
//! (702.16b). (The engine made the copy red only after its new targets were chosen; found by
//! the differential harness against the clean-room stack reference, nversion-stack-2.)

use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn lots(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ] {
        t.g.players[p.idx()].mana_pool.add_type(ty, 3);
    }
}

#[test]
fn forks_red_copy_chooses_new_targets_as_a_red_spell() {
    cr!("707.9b", "707.10c", "702.16b");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let paladin = t.battlefield(P0, "Paladin en-Vec");
    let elves = t.battlefield(P0, "Llanowar Elves");
    t.set_step(P1, Step::PrecombatMain);
    lots(&mut t, P1);
    let growth = t.hand(P1, "Giant Growth");
    let growth = t.cast(P1, growth).target(bears).go();
    lots(&mut t, P0);
    let fork = t.hand(P0, "Fork");
    t.cast(P0, fork).target(growth).go();
    // Choose new targets for the copy: Paladin en-Vec (protection from black and from red)
    // isn't offered; the Elves are.
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Object(paladin)]);
    t.resolve();
    let offered = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseTargets { candidates, .. } if q == P0 => Some(candidates),
            _ => None,
        })
        .expect("new targets offered");
    assert!(offered.contains(&Entity::Object(elves)), "{offered:?}");
    assert!(!offered.contains(&Entity::Object(paladin)), "{offered:?}");
    // The copy (red) kept the Bears as its target.
    t.resolve_all();
    assert_eq!(t.pt(bears), (8, 8));
    assert_eq!(t.pt(paladin), (2, 2));
}
