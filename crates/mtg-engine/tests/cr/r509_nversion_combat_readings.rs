//! The clean-room combat reference's debatable readings 4 and 5 (crates/mtg-combat-ref
//! README), which the engine shares (work item nversion-combat-2): requirements in a band
//! are judged on the declared pairs (register `band-requirements-on-declared-pairs`), and
//! another attacker's deathtouch damage counts as lethal damage for a trampler
//! (`marked-deathtouch-damage-isnt-lethal-for-trample`).

use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::*;

fn blockers_of(t: &TestGame, a: ObjectId) -> Vec<ObjectId> {
    t.g.combat
        .as_ref()
        .map(|c| c.blockers_of(a))
        .unwrap_or_default()
}

/// Benalish Hero (banding) attacks in a band with Serra Angel (flying) enchanted with Lure.
/// P1's Grizzly Bears proposes `blocks`.
fn lured_band(block_hero: bool) -> (TestGame, ObjectId, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Benalish Hero");
    let angel = t.battlefield(P0, "Serra Angel");
    let lure = t.battlefield(P0, "Lure");
    t.g.attach(lure, Entity::Object(angel));
    t.g.dirty = true;
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(angel)]);
    let blocks = if block_hero { vec![(bears, hero)] } else { vec![] };
    t.attack(
        &[(hero, Entity::Player(P1)), (angel, Entity::Player(P1))],
        &blocks,
    );
    (t, hero, angel, bears)
}

#[test]
fn a_lured_flyer_in_a_band_puts_no_requirement_on_a_creature_that_cant_block_it() {
    cr!("509.1c", "702.22h");
    interp!("band-requirements-on-declared-pairs");
    ruling!(
        "Benalish Hero",
        "The band can be blocked by any creature that could block a single creature in the band"
    );
    // Not blocking is legal: the Bears can't be declared to block the flying Angel.
    let (t, hero, angel, _) = lured_band(false);
    assert!(blockers_of(&t, hero).is_empty());
    assert!(blockers_of(&t, angel).is_empty());
    // Blocking the Hero is legal too, and blocks the Angel along with it.
    let (t, hero, angel, bears) = lured_band(true);
    assert_eq!(blockers_of(&t, hero), vec![bears]);
    assert_eq!(blockers_of(&t, angel), vec![bears]);
}

#[test]
fn another_attackers_deathtouch_damage_is_lethal_damage_for_trample() {
    cr!("702.19b", "702.2c");
    interp!("marked-deathtouch-damage-isnt-lethal-for-trample");
    let mut t = TestGame::new(2);
    // Vampire Nighthawk (2/3 flying, deathtouch, lifelink) and Ghor-Clan Rampager (4/4
    // trample), both blocked by Palace Guard (1/4, blocks any number of creatures).
    let hawk = t.battlefield(P0, "Vampire Nighthawk");
    let rampager = t.battlefield(P0, "Ghor-Clan Rampager");
    let guard = t.battlefield(P1, "Palace Guard");
    // The Nighthawk assigns its 2 deathtouch damage to the Guard: the Rampager may assign
    // all 4 to the player.
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![0, 4]));
    t.attack(
        &[(hawk, Entity::Player(P1)), (rampager, Entity::Player(P1))],
        &[(guard, hawk), (guard, rampager)],
    );
    assert_eq!(t.life(P1), 16);
    t.settle();
    assert!(!t.on_battlefield(guard));
}
