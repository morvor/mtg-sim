//! CR 115.3, 601.2c: "Up to two target creatures you control each deal damage equal to their
//! power to another target creature" (Band Together) with one creature that could be either:
//! a choice for the first instance of "target" that leaves the second without a legal target
//! isn't offered, so the spell can be cast with the creature as the other target. (Only
//! single-target instances were narrowed that way; found by the differential harness against
//! the clean-room stack reference, nversion-stack-2.)

use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn band_together_with_a_single_creature_targets_it_as_the_other_creature() {
    cr!("115.3", "601.2c");
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    for ty in [ManaType::G, ManaType::C] {
        t.g.players[0].mana_pool.add_type(ty, 3);
    }
    let spell = t.hand(P0, "Band Together");
    // The player asks for the Bears in both places: the first isn't a legal choice.
    let s = t
        .cast(P0, spell)
        .targets(&[Entity::Object(bear)])
        .targets(&[Entity::Object(bear)])
        .try_go();
    assert!(s.is_ok(), "{s:?}");
    // The first instance has no choice left to offer (it isn't asked), the second is.
    let asked: Vec<(String, Vec<Entity>)> = t
        .asked()
        .into_iter()
        .filter_map(|(_, d)| match d {
            Decision::ChooseTargets {
                text, candidates, ..
            } => Some((text, candidates)),
            _ => None,
        })
        .collect();
    assert!(
        asked
            .iter()
            .all(|(text, c)| text.starts_with("another") || !c.contains(&Entity::Object(bear))),
        "{asked:?}"
    );
    let s = s.unwrap();
    let targets: Vec<Vec<Entity>> = t.obj(s).stack.as_deref().unwrap().chosen[0].targets.clone();
    assert_eq!(targets, vec![vec![], vec![Entity::Object(bear)]]);
}
