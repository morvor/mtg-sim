//! CR 113.2c: an object's abilities function independently of each other. A permanent with
//! several abilities about "the first [quality] spell you cast each turn" counts the spells
//! of each quality separately: a commander that has such an ability itself and gains
//! another from Acolyte of Bahamut ("Commander creatures you own have 'The first Dragon
//! spell you cast each turn costs {2} less to cast.'").

use crate::r105_util::{add_pool, pool_total};
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::*;

/// `P0`'s commander `name` and an Acolyte of Bahamut, on the battlefield.
fn commander_and_acolyte(name: &str) -> TestGame {
    let mut t = TestGame::with_config(
        2,
        GameConfig {
            variant: Variant::Commander,
            ..Default::default()
        },
    );
    let c = t.battlefield(P0, name);
    t.g.objects[c.0 as usize].is_commander = true;
    t.g.players[P0.idx()].commander_names.push(name.into());
    t.battlefield(P0, "Acolyte of Bahamut");
    t.settle();
    t
}

/// `P0` casts the real card `name`. Returns the mana spent and the abilities that triggered;
/// then everything resolves.
fn cast(t: &mut TestGame, name: &str) -> (usize, usize) {
    let c = t.hand(P0, name);
    for m in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        add_pool(t, P0, &[m; 10]);
    }
    let before = pool_total(t, P0);
    t.cast(P0, c).go();
    let spent = before - pool_total(t, P0);
    t.settle();
    let triggered = t.stack_len() - 1;
    t.resolve_all();
    (spent, triggered)
}

#[test]
fn a_cost_reduction_for_each_quality() {
    // Serah Farron: "The first legendary creature spell you cast each turn costs {2} less to
    // cast."
    cr!("113.2c", "601.2f", "601.2i");
    let mut t = commander_and_acolyte("Serah Farron");
    // Two Dragons that aren't legendary: only the first costs less.
    assert_eq!(cast(&mut t, "Shivan Dragon").0, 4);
    assert_eq!(cast(&mut t, "Shivan Dragon").0, 6);
    // The first legendary creature spell, though Dragons were cast before it.
    assert_eq!(cast(&mut t, "Kamahl, Pit Fighter").0, 4);
    assert_eq!(cast(&mut t, "Kamahl, Fist of Krosa").0, 6);

    // The other way around.
    let mut t = commander_and_acolyte("Serah Farron");
    assert_eq!(cast(&mut t, "Kamahl, Pit Fighter").0, 4);
    assert_eq!(cast(&mut t, "Shivan Dragon").0, 4);
    assert_eq!(cast(&mut t, "Kamahl, Fist of Krosa").0, 6);
    assert_eq!(cast(&mut t, "Shivan Dragon").0, 6);

    // A legendary Dragon is the first of both, and uses up both.
    let mut t = commander_and_acolyte("Serah Farron");
    assert_eq!(cast(&mut t, "Lathliss, Dragon Queen").0, 2);
    assert_eq!(cast(&mut t, "Kamahl, Pit Fighter").0, 6);
    assert_eq!(cast(&mut t, "Shivan Dragon").0, 6);
}

#[test]
fn a_keyword_and_a_cost_reduction() {
    // Elda, Conjurer of Spectacle: "The first nonlegendary creature spell you cast each turn
    // has demonstrate."
    cr!("113.2c", "601.2f", "702.144a");
    let mut t = commander_and_acolyte("Elda, Conjurer of Spectacle");
    assert_eq!(cast(&mut t, "Grizzly Bears"), (2, 1));
    // The first Dragon, but not the first nonlegendary creature.
    assert_eq!(cast(&mut t, "Shivan Dragon"), (4, 0));
    assert_eq!(cast(&mut t, "Shivan Dragon"), (6, 0));

    let mut t = commander_and_acolyte("Elda, Conjurer of Spectacle");
    assert_eq!(cast(&mut t, "Shivan Dragon"), (4, 1));
    assert_eq!(cast(&mut t, "Shivan Dragon"), (6, 0));
}
