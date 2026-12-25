//! Psychic Battle (formerly hand-written; compiled by `src/oracle/patterns/put_onto_stack.rs` and `src/oracle/patterns/change_chosen_targets.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn the_highest_reveal_may_change_the_targets() {
    cr!("115.7", "701.20a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    t.library_top(P0, "Grizzly Bears");
    t.library_top(P1, "Craw Wurm");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    // P1 revealed the greater mana value: they redirect the Bolt to P0.
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert_eq!(t.life(P1), 20);
}

#[test]
fn a_tie_leaves_the_targets() {
    cr!("115.7");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    t.library_top(P0, "Craw Wurm");
    t.library_top(P1, "Craw Wurm");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn a_player_with_an_empty_library_has_no_card_to_compare() {
    cr!("701.20a");
    ruling!(
        "Psychic Battle",
        "An empty library will have no card to reveal, so a player with an empty library has no card to compare. The effect looks for the highest cost card of the cards that actually are revealed."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    t.g.players[0].library.clear();
    // P1's land (mana value 0) is the only card revealed, so it's the greatest.
    t.library_top(P1, "Forest");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (17, 20));
}

#[test]
fn with_no_card_revealed_the_targets_stay() {
    cr!("701.20a");
    ruling!(
        "Psychic Battle",
        "An empty library will have no card to reveal, so a player with an empty library has no card to compare."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    t.g.players[0].library.clear();
    t.g.players[1].library.clear();
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    // Nobody may change the target.
    t.answer_targets(P0, &[Entity::Player(P0)]);
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 17));
}

#[test]
fn a_split_cards_mana_value_is_that_of_both_halves() {
    cr!("709.4b");
    ruling!(
        "Psychic Battle",
        "The mana value of a split card is determined by the combined mana cost of its two halves."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    // Fire // Ice ({1}{R} and {1}{U}: 4) beats Divination (3); either half alone wouldn't.
    t.library_top(P0, "Divination");
    t.library_top(P1, "Fire // Ice");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (17, 20));
}

/// Psychic Battle's abilities on the stack.
fn battles_on_stack(t: &TestGame) -> usize {
    t.g.stack
        .iter()
        .filter(|id| t.g.obj(**id).chars.name.starts_with("Psychic Battle"))
        .count()
}

#[test]
fn changing_targets_this_way_doesnt_trigger_it_again() {
    cr!("115.7", "603.2");
    interp!("choosing-targets-includes-changing-them");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    t.library_top(P0, "Grizzly Bears");
    t.library_top(P1, "Craw Wurm");
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.settle();
    assert_eq!(battles_on_stack(&t), 1);
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve();
    // The Bolt's target changed: no new Psychic Battle ability.
    assert_eq!(battles_on_stack(&t), 0);
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
}

#[test]
fn a_player_choosing_new_targets_with_another_effect_triggers_it() {
    cr!("115.7a", "603.2");
    interp!("choosing-targets-includes-changing-them");
    // Deflection: "Change the target of target spell with a single target." Casting it
    // (it has a target) triggers Psychic Battle; so does its changing the Bolt's target.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    // Tied reveals: no Psychic Battle ability changes anything.
    for _ in 0..3 {
        t.library_top(P0, "Craw Wurm");
        t.library_top(P1, "Craw Wurm");
    }
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert_eq!(battles_on_stack(&t), 0);
    t.lands(P1, "Island", 4);
    let deflection = t.hand(P1, "Deflection");
    t.g.turn.priority = Some(P1);
    t.cast(P1, deflection).target(spell).go();
    t.resolve();
    assert_eq!(battles_on_stack(&t), 0, "the one for Deflection resolved");
    // Deflection resolves: P1 changes the Bolt's target to P0.
    t.answer_targets(P1, &[Entity::Player(P0)]);
    t.resolve();
    assert_eq!(battles_on_stack(&t), 1, "a player chose new targets");
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
}

/// Puts Psychic Battle onto the battlefield with tied reveals (no ability of it changes
/// anything), and P0's Lightning Bolt aimed at P1 on the stack, its Psychic Battle ability
/// resolved.
fn tied_battle_with_bolt() -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    for _ in 0..4 {
        t.library_top(P0, "Craw Wurm");
        t.library_top(P1, "Craw Wurm");
    }
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert_eq!(battles_on_stack(&t), 0);
    (t, spell)
}

#[test]
fn a_copy_that_keeps_the_originals_targets_doesnt_trigger_it() {
    cr!("707.10", "707.10c");
    interp!("choosing-targets-includes-changing-them");
    // Twincast: "Copy target instant or sorcery spell. You may choose new targets for the
    // copy." The copy's target is the Bolt's, copied: no player chose it.
    let (mut t, spell) = tied_battle_with_bolt();
    t.lands(P0, "Island", 2);
    let twincast = t.hand(P0, "Twincast");
    t.cast(P0, twincast).target(spell).go();
    t.settle();
    assert_eq!(battles_on_stack(&t), 1, "Twincast has a target");
    t.resolve();
    t.answer_yes(P0, false);
    t.resolve();
    assert_eq!(t.stack_len(), 2, "the Bolt and its copy");
    assert_eq!(battles_on_stack(&t), 0);
    t.resolve_all();
    assert_eq!(t.life(P1), 14);
}

#[test]
fn choosing_new_targets_for_a_copy_triggers_it() {
    cr!("707.10c", "115.7d");
    interp!("choosing-targets-includes-changing-them");
    let (mut t, spell) = tied_battle_with_bolt();
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Island", 2);
    let twincast = t.hand(P0, "Twincast");
    t.cast(P0, twincast).target(spell).go();
    t.resolve();
    // Twincast resolves: P0 chooses the Bears as the copy's new target.
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.resolve();
    assert_eq!(
        battles_on_stack(&t),
        1,
        "a player chose a new target for the copy"
    );
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.life(P1), 17);
}

#[test]
fn changing_a_target_to_the_one_the_effect_names_triggers_it() {
    cr!("115.7b", "603.2");
    interp!("changing-a-target-to-a-named-one-is-choosing-it");
    // Spellskite: "{U/P}: Change a target of target spell or ability to this creature."
    // Activating it chooses a target (the Bolt). As it resolves, P0 changes the Bolt's
    // target, which is choosing a new one, although the effect names it.
    let (mut t, spell) = tied_battle_with_bolt();
    let skite = t.battlefield(P0, "Spellskite");
    t.lands(P0, "Island", 1);
    t.activate(P0, skite, 0, &[Entity::Object(spell)]).unwrap();
    t.settle();
    assert_eq!(battles_on_stack(&t), 1, "Spellskite's ability has a target");
    t.resolve();
    assert_eq!(battles_on_stack(&t), 0);
    assert_eq!(t.stack_len(), 2, "the Bolt and Spellskite's ability");
    t.resolve();
    assert_eq!(battles_on_stack(&t), 1, "P0 changed the Bolt's target");
    assert_eq!(t.stack_len(), 2, "the Bolt and Psychic Battle's ability");
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.g.obj(t.g.current(skite)).damage, 3);
}

#[test]
fn a_target_change_that_changes_nothing_doesnt_trigger_it() {
    cr!("115.7a", "115.7b", "603.2");
    interp!("changing-a-target-to-a-named-one-is-choosing-it");
    // The Bolt already targets Spellskite, so its ability changes nothing.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Psychic Battle");
    for _ in 0..4 {
        t.library_top(P0, "Craw Wurm");
        t.library_top(P1, "Craw Wurm");
    }
    let skite = t.battlefield(P0, "Spellskite");
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Island", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let spell = t.cast(P0, bolt).target(skite).go();
    t.resolve();
    t.activate(P0, skite, 0, &[Entity::Object(spell)]).unwrap();
    t.settle();
    assert_eq!(battles_on_stack(&t), 1, "Spellskite's ability has a target");
    t.resolve();
    t.resolve();
    assert_eq!(battles_on_stack(&t), 0, "no target changed");
    assert_eq!(t.stack_len(), 1, "only the Bolt");
    t.resolve_all();
    assert_eq!(t.g.obj(t.g.current(skite)).damage, 3);
}
