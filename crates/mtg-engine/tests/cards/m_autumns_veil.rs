//! Autumn's Veil (compiled; was hand-written): a rule for the rest of the turn
//! (`GameRule::CantBeCounteredBy`) and a targeting restriction.

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn spells_you_control_cant_be_countered_by_blue_spells() {
    cr!("701.6a");
    ruling!("Autumn's Veil", "the part of their effect that would counter the spell you control simply won’t do anything");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve();
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(P1).go();
    t.lands(P1, "Island", 2);
    let cs = t.hand(P1, "Counterspell");
    t.cast(P1, cs).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn spells_of_other_colors_can_still_counter_them() {
    cr!("701.6a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve();
    // A white counterspell isn't blue or black.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(P1).go();
    t.lands(P1, "Plains", 1);
    let tithe = t.hand(P1, "Mana Tithe");
    t.cast(P1, tithe).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
}

#[test]
fn creatures_you_control_cant_be_targeted_by_black_spells() {
    cr!("601.2c", "101.2");
    ruling!(
        "Autumn's Veil",
        "no new blue or black spell may be cast that turn targeting a creature you control"
    );
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve();
    t.lands(P1, "Swamp", 2);
    let blade = t.hand(P1, "Doom Blade");
    assert!(t.cast(P1, blade).target(bear).try_go().is_err());
}

#[test]
fn the_rule_ends_with_the_turn() {
    cr!("701.6a", "611.2a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve();
    t.advance_to(P1, Step::Upkeep);
    // On the next turn a blue spell counters it.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.g.turn.priority = Some(P0);
    let spell = t.cast(P0, bolt).target(P1).go();
    t.lands(P1, "Island", 2);
    let cs = t.hand(P1, "Counterspell");
    t.g.turn.priority = Some(P1);
    t.cast(P1, cs).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
}

#[test]
fn spells_and_creatures_you_control_only_later_in_the_turn_are_covered() {
    cr!("701.6a", "601.2c", "101.2", "611.2c");
    ruling!(
        "Autumn's Veil",
        "affects any spells and creatures you happen to control"
    );
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve();
    // A creature that wasn't on the battlefield as it resolved can't be the target of a
    // black spell (it's the only creature: no legal target) ...
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.lands(P1, "Swamp", 2);
    let blade = t.hand(P1, "Doom Blade");
    t.g.turn.priority = Some(P1);
    assert!(t.cast(P1, blade).target(bear).try_go().is_err());
    t.clear_answers();
    // (one P1 controls can be).
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.cast(P1, blade).target(theirs).go();
    t.resolve();
    assert!(!t.on_battlefield(theirs));
    // ... and a spell cast afterwards can't be countered by a blue spell.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.g.turn.priority = Some(P0);
    let spell = t.cast(P0, bolt).target(P1).go();
    t.lands(P1, "Island", 2);
    let cs = t.hand(P1, "Counterspell");
    t.g.turn.priority = Some(P1);
    t.cast(P1, cs).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(t.on_battlefield(bear));
}

#[test]
fn opponents_spells_can_still_be_countered() {
    cr!("701.6a");
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let veil = t.hand(P0, "Autumn's Veil");
    t.cast(P0, veil).go();
    t.resolve();
    // P1's spell isn't one P0 controls: P0's Counterspell counters it.
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.g.turn.priority = Some(P1);
    let spell = t.cast(P1, bolt).target(P0).go();
    t.lands(P0, "Island", 2);
    let cs = t.hand(P0, "Counterspell");
    t.g.turn.priority = Some(P0);
    t.cast(P0, cs).target(spell).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
}
