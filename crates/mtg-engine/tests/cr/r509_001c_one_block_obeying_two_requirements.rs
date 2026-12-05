//! CR 509.1c: the declaration of blockers must obey as many requirements as possible. A
//! block can obey two requirements of one blocker at once ("blocks each combat if able" and
//! "blocks [that creature] if able"); the search for the most requirements obeyable counts
//! both when it judges what the blockers after the first could still obey (mutation-2
//! combat.rs sample, `2475:5`: counted as one, a declaration obeying two of three was
//! accepted).

use crate::r506_common::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_block_obeying_two_requirements_counts_both() {
    cr!("509.1c");
    ruling!(
        "Lure",
        "It just forces those creatures that are already able to block the creature to do so"
    );
    let mut t = TestGame::new(2);
    // "All creatures attack each combat if able. All creatures block each combat if able."
    t.battlefield(P1, "Grand Melee");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let angel = t.battlefield(P0, "Serra Angel");
    let lure = t.battlefield(P0, "Lure");
    t.g.attach(lure, Entity::Object(angel));
    // The Bears can block only the (unlured) Bears; the Spider (reach) both. Grand Melee
    // requires each to block; Lure requires the Spider, able to block the Angel, to block
    // it. Blocking the Bears with the Bears and the Angel with the Spider obeys all three.
    let b1 = t.battlefield(P1, "Grizzly Bears");
    let spider = t.battlefield(P1, "Giant Spider");
    declare(
        &mut t,
        &[(bears, Entity::Player(P1)), (angel, Entity::Player(P1))],
    );
    // P1 blocks with the Spider alone (two requirements obeyed): illegal.
    block(&mut t, P1, &[(spider, angel)]);
    go_to(&mut t, Step::DeclareBlockers);
    let c = t.g.combat.as_ref().unwrap();
    assert_eq!(c.blocking(spider), vec![angel]);
    assert_eq!(c.blocking(b1), vec![bears]);
}
