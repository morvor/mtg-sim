//! Equinox (formerly hand-written; compiled by `src/oracle/patterns/counter_if_it_would_destroy.rs`).

use mtg_engine::events::Event;
use mtg_engine::testing::*;
use mtg_engine::*;

fn setup() -> (TestGame, ObjectId, ObjectId) {
    let mut t = TestGame::new(2);
    let land = t.battlefield(P0, "Plains");
    let eq = t.battlefield(P0, "Equinox");
    t.g.attach(eq, Entity::Object(land));
    t.g.recompute();
    t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
    (t, land, eq)
}

/// Whether `spell` was countered this turn.
fn countered(t: &TestGame, spell: ObjectId) -> bool {
    t.g.turn_events
        .iter()
        .any(|e| matches!(e, Event::Countered { what, .. } if *what == spell))
}

#[test]
fn counters_a_spell_that_would_destroy_your_land() {
    cr!("701.6a");
    ruling!(
        "Equinox",
        "determine whether the targeted spell would destroy a land if it resolved right then"
    );
    let (mut t, land, _) = setup();
    t.lands(P1, "Mountain", 3);
    let rain = t.hand(P1, "Stone Rain");
    let spell = t.cast(P1, rain).target(land).go();
    t.activate(P0, land, 1, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(land));
    assert!(t.in_graveyard(P1, "Stone Rain"));
}

#[test]
fn other_spells_arent_countered() {
    cr!("602.2b", "601.2c");
    ruling!(
        "Equinox",
        "The ability can target any spell, even one that would not destroy a land"
    );
    let (mut t, land, _) = setup();
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let spell = t.cast(P1, bolt).target(P0).go();
    t.activate(P0, land, 1, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
}

#[test]
fn a_destroy_all_lands_spell_is_countered() {
    cr!("701.6a");
    ruling!(
        "Equinox",
        "determine whether the targeted spell would destroy a land if it resolved right then"
    );
    let (mut t, land, _) = setup();
    // Armageddon: {3}{W}, "Destroy all lands."
    let mut theirs = t.lands(P1, "Mountain", 3);
    theirs.extend(t.lands(P1, "Plains", 1));
    let arm = t.hand(P1, "Armageddon");
    let spell = t.cast(P1, arm).go();
    t.activate(P0, land, 1, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(countered(&t, spell));
    assert!(t.in_graveyard(P1, "Armageddon"));
    // None of its effects occur: P1's lands stay too.
    assert!(t.on_battlefield(land));
    assert!(theirs.iter().all(|l| t.on_battlefield(*l)));
}

#[test]
fn a_spell_destroying_another_players_land_isnt_countered() {
    cr!("109.5");
    // P0 activates the ability: "a land you control" is a land P0 controls.
    let (mut t, land, _) = setup();
    let theirs = t.battlefield(P1, "Island");
    t.lands(P1, "Mountain", 3);
    let rain = t.hand(P1, "Stone Rain");
    let spell = t.cast(P1, rain).target(theirs).go();
    t.activate(P0, land, 1, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(!countered(&t, spell));
    assert!(!t.on_battlefield(theirs), "Stone Rain resolved");
}

#[test]
fn damage_that_would_destroy_an_animated_land_doesnt_count() {
    cr!("704.5g");
    ruling!(
        "Equinox",
        "Equinox will not counter a spell that deals damage to an animated land"
    );
    // The Plains is a 1/1 creature (animated); Shock would destroy it only through the
    // state-based action for lethal damage.
    let (mut t, land, _) = setup();
    t.g.objects[land.0 as usize]
        .base
        .card_types
        .insert(mtg_engine::types::CardType::Creature);
    t.g.objects[land.0 as usize].base.power = Some(1);
    t.g.objects[land.0 as usize].base.toughness = Some(1);
    t.g.recompute();
    t.lands(P1, "Mountain", 1);
    let shock = t.hand(P1, "Shock");
    let spell = t.cast(P1, shock).target(land).go();
    t.activate(P0, land, 1, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(land), "Shock wasn't countered");
}

#[test]
fn each_chosen_mode_is_checked_with_its_own_targets() {
    cr!("700.2", "601.2c");
    ruling!(
        "Equinox",
        "determine whether the targeted spell would destroy a land if it resolved right then"
    );
    // Casualties of War with its land and planeswalker modes, aimed at the enchanted Plains
    // and at P0's Jace: the land mode would destroy the Plains, so it's countered (each mode
    // is checked with its own target, not the last mode's).
    let (mut t, land, _) = setup();
    let jace = t.battlefield(P0, "Jace Beleren");
    t.g.add_counters(Entity::Object(jace), "loyalty", 3, None);
    t.lands(P1, "Forest", 3);
    t.lands(P1, "Swamp", 3);
    let cow = t.hand(P1, "Casualties of War");
    let spell = t
        .cast(P1, cow)
        .modes(&[3, 4])
        .target(land)
        .target(jace)
        .go();
    t.activate(P0, land, 1, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert!(countered(&t, spell));
    assert!(t.in_graveyard(P1, "Casualties of War"));
    assert!(t.on_battlefield(land), "Casualties of War was countered");
    assert!(t.on_battlefield(jace));
}
