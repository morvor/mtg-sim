//! The most mana one spell or ability makes at a time: a limit of the engine's, which holds
//! every unit of mana on its own while effects that multiply mana multiply each other.

use super::r105_util::*;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_land_among_any_number_of_multipliers_can_be_tapped() {
    cr!("106.12b");
    ruling!(
        "Nyxbloom Ancient",
        "The effects of multiple Nyxbloom Ancients are cumulative."
    );
    interp!("mana-made-at-once-capped");
    // "If you tap a permanent for mana, it produces three times as much of that mana instead."
    // Ten of them make 3¹⁰ {G} of a Forest's; an eleventh would make more than 2¹⁶.
    for (ancients, made) in [
        (2, 9),
        (9, 19_683),
        (10, 59_049),
        (11, 59_049),
        (30, 59_049),
    ] {
        let mut t = TestGame::new(2);
        for _ in 0..ancients {
            t.battlefield(P0, "Nyxbloom Ancient");
        }
        let forest = t.battlefield(P0, "Forest");
        t.activate(P0, forest, 0, &[]).unwrap();
        assert_eq!(pool_count(&t, P0, ManaType::G), made, "{ancients}");
    }
    // Paying for a spell looks at all the mana the player could make.
    let mut t = TestGame::new(2);
    for _ in 0..30 {
        t.battlefield(P0, "Nyxbloom Ancient");
    }
    t.lands(P0, "Forest", 1);
    let bears = t.hand(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    assert_eq!(pool_total(&t, P0), 59_047);
}

#[test]
fn mana_equal_to_a_huge_number_is_capped() {
    cr!("107.1", "106.12b");
    interp!("mana-made-at-once-capped");
    // Viridian Joiner: "{T}: Add an amount of {G} equal to this creature's power."
    let joiner = |counters, reflection| {
        let mut t = TestGame::new(2);
        let joiner = t.battlefield(P0, "Viridian Joiner");
        if reflection {
            t.battlefield(P0, "Mana Reflection");
        }
        t.g.add_counters(Entity::Object(joiner), "+1/+1", counters, None);
        t.activate(P0, joiner, 0, &[]).unwrap();
        pool_total(&t, P0)
    };
    assert_eq!(joiner(65_535, false), 65_536);
    assert_eq!(joiner(65_536, false), 65_536);
    assert_eq!(joiner(2_000_000_000, false), 65_536);
    // Mana Reflection: "... it produces twice as much of that mana instead."
    assert_eq!(joiner(32_767, true), 65_536);
    assert_eq!(joiner(2_000_000_000, true), 65_536);
    // Doubling Cube: "{3}, {T}: Double the amount of each type of unspent mana you have."
    let mut t = TestGame::new(2);
    t.g.players[0].mana_pool.add_type(ManaType::G, 70_003);
    let cube = t.battlefield(P0, "Doubling Cube");
    t.activate(P0, cube, 0, &[]).unwrap();
    assert_eq!(pool_total(&t, P0), 70_000 + 65_536);
}
