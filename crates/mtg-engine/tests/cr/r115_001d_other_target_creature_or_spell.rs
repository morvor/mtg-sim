//! CR 115.1d: "up to one other target creature or spell" (Aang, Swift Savior) describes
//! creature permanents as well as spells, under the qualifier the two alternatives share
//! ("other"): its compiled filter is `And([Or([creature, spell]), other])`.

use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

const AANG: &str = "Aang, Swift Savior // Aang and La, Ocean's Fury";

#[test]
fn aang_airbends_another_creature_on_the_battlefield() {
    cr!("115.1d", "603.3d", "701.65a");
    ruling!(
        "Aang, Swift Savior // Aang and La, Ocean's Fury",
        "To airbend one or more permanents and/or spells means to exile each of those objects."
    );
    // P1's Grizzly Bears is a legal target of Aang's enters ability ("airbend up to one
    // other target creature or spell"); Aang itself isn't (it's not "other").
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    let aang = t.enter(P0, AANG);
    t.settle();
    let candidates = t
        .asked()
        .into_iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { candidates, .. } => Some(candidates),
            _ => None,
        })
        .unwrap_or_else(|| panic!("{:?}\n{}", t.asked(), t.dump_log()));
    assert!(candidates.contains(&Entity::Object(bears)), "{candidates:?}");
    assert!(!candidates.contains(&Entity::Object(t.g.current(aang))));
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    let exiled = t.g.current(bears);
    assert_eq!(t.zone(exiled), Zone::Exile);
    assert!(t.on_battlefield(t.g.current(aang)));
}
