//! One-shot procedures (`Effect::Procedure`), copy exceptions, text changes and
//! turn-structure replacements compiled from neutral wordings (custom cards, not the cards
//! the wordings come from): the grammar of `oracle/patterns/procedures.rs` and its
//! neighbours with other numbers, objects, steps and conditions than the printed cards
//! use. Each checks the compiled ability, its wording back, and, where cheap, its
//! behaviour in a game.

use super::r600_common::compile_def;
use mtg_engine::ability::*;
use mtg_engine::card::CardDef;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The compiled definition of a custom card with `text`, none of it unsupported.
fn compiled(name: &str, type_line: &str, text: &str) -> CardDef {
    let def = compile_def(name, type_line, "{1}", text);
    assert!(
        !def.faces[0]
            .chars
            .abilities
            .iter()
            .any(|a| matches!(a.kind, AbilityKind::Unsupported(_))),
        "{text}: {:?}",
        def.faces[0].chars.abilities
    );
    def
}

/// Whether the compiler doesn't understand `text`.
fn not_compiled(name: &str, type_line: &str, text: &str) -> bool {
    let def = compile_def(name, type_line, "{1}", text);
    def.faces[0]
        .chars
        .abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
}

/// The abilities' AST, for checking what they compiled to.
fn ast(def: &CardDef) -> String {
    format!("{:?}", def.faces[0].chars.abilities)
}

/// The rendered lines of the definition, with no gaps.
fn rendered(def: &CardDef) -> String {
    let faces = mtg_engine::oracle::render::render_card(def);
    assert!(faces[0].gaps.is_empty(), "{:?}", faces[0].gaps);
    faces[0].lines.join("\n")
}

#[test]
fn toggling_tapped_and_untapped_permanents_of_other_types() {
    cr!("701.26a", "701.26b", "603.2");
    let def = compiled(
        "Tidal Hourglass",
        "Enchantment",
        "At the beginning of each player's upkeep, that player simultaneously untaps each tapped creature and land they control and taps each untapped creature and land they control.",
    );
    assert!(ast(&def).contains("ToggleTapped { who: TriggerPlayer, kinds: [Creature, Land] }"));
    assert!(rendered(&def).contains(
        "simultaneously untaps each tapped creature and land they control and taps each untapped creature and land they control"
    ));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let forest = t.battlefield(P1, "Forest");
    let bears = t.battlefield(P1, "Grizzly Bears");
    // An artifact isn't among them.
    let stone = t.battlefield(P1, "Millstone");
    t.set_step(P0, Step::End);
    t.advance_to(P1, Step::Upkeep);
    // Tapped after P1's untap step, before the trigger resolves.
    t.g.tap(forest);
    t.g.tap(stone);
    t.resolve_all();
    assert!(!t.obj_now(forest).tapped);
    assert!(t.obj_now(bears).tapped);
    assert!(t.obj_now(stone).tapped);
}

#[test]
fn all_phased_out_permanents_phase_in_and_permanents_with_phasing_phase_out() {
    cr!("702.26b", "702.26c");
    let def = compiled(
        "Tidal Shift",
        "Instant",
        "Simultaneously, all phased-out permanents phase in and all permanents with phasing phase out.",
    );
    assert!(ast(&def).contains("PhaseInAndOut { kind: None }"));
    assert!(rendered(&def).contains("all phased-out permanents phase in and all permanents"));
    // A phased-out artifact phases in; a creature with phasing phases out.
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P1, "Millstone");
    t.g.objects[stone.0 as usize].phased_out = true;
    t.g.objects[stone.0 as usize].phased_out_under = Some(P1);
    let phaser = t.battlefield(P1, "Breezekeeper");
    t.g.recompute();
    t.lands(P0, "Island", 1);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, s).go();
    t.resolve();
    assert!(!t.obj_now(stone).phased_out);
    assert!(t.obj_now(phaser).phased_out);
}

#[test]
fn choosing_one_at_a_time_with_another_bonus() {
    cr!("603.2", "613.4c");
    let def = compiled(
        "Marching Order",
        "Enchantment",
        "At the beginning of combat on your turn, choose creatures you control one at a time until each creature you control has been chosen. Each of those creatures gets +2/+0 until end of turn for each creature chosen before it.",
    );
    assert!(
        rendered(&def).contains("gets +2/+0 until end of turn for each creature chosen before it")
    );
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    // Hill Giant first, then Grizzly Bears.
    t.answer(P0, DecisionKind::Order, Answer::Indices(vec![1, 0]));
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.pt(b), (3, 3));
    assert_eq!(t.pt(a), (4, 2));
}

#[test]
fn tapping_creatures_to_save_one_permanent_each() {
    cr!("701.8a", "701.26a");
    let def = compiled(
        "Forest Raid",
        "Enchantment",
        "Sacrifice a Goblin: Each player may tap any number of untapped green creatures they control. For each creature tapped this way, that player chooses up to one Forest. Then destroy all Forests that weren't chosen this way by any player.",
    );
    assert!(
        rendered(&def).contains("that player chooses up to one Forest. Then destroy all Forests")
    );
    let mut t = TestGame::new(2);
    let raid = t.custom(P0, def, Zone::Battlefield);
    let goblin = t.battlefield(P0, "Raging Goblin");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let forests = t.lands(P1, "Forest", 2);
    t.answer_choose(P0, &[Entity::Object(goblin)]);
    t.answer_choose(P1, &[Entity::Object(bears)]);
    t.answer_choose(P1, &[Entity::Object(forests[1])]);
    t.activate(P0, raid, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(bears).tapped);
    assert!(!t.on_battlefield(forests[0]));
    assert!(t.on_battlefield(forests[1]));
}

#[test]
fn redealing_with_other_card_types() {
    cr!("701.24a");
    let def = compiled(
        "Shuffle Up",
        "Sorcery",
        "Each player shuffles all permanents they own into their library, then reveals that many cards from the top of their library. Each player puts all creature and land cards revealed this way onto the battlefield, then does the same for artifact cards, then puts all cards revealed this way that weren't put onto the battlefield on the bottom of their library.",
    );
    assert!(ast(&def).contains("Redeal { first: [Creature, Land], then: [Artifact] }"));
    assert!(rendered(&def).contains("puts all creature and land cards revealed this way"));
    // P0's three permanents (its Island too) are shuffled into its empty library and come
    // back: the creature and the land, then the artifact.
    let mut t = TestGame::new(2);
    for p in [P0, P1] {
        t.g.players[p.idx()].library.clear();
    }
    let bears = t.battlefield(P0, "Grizzly Bears");
    let stone = t.battlefield(P0, "Millstone");
    t.lands(P0, "Island", 1);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, s).go();
    t.resolve();
    for name in ["Grizzly Bears", "Millstone", "Island"] {
        assert_eq!(t.named_on_battlefield(name).len(), 1, "{name}");
    }
    // New objects: they went through the library.
    assert_ne!(t.named_on_battlefield("Grizzly Bears")[0], bears);
    assert_ne!(t.named_on_battlefield("Millstone")[0], stone);
    assert_eq!(t.library_size(P0), 0);
}

#[test]
fn color_pairs_and_other_numbers() {
    cr!("105.1");
    let def = compiled(
        "Pair Seer",
        "Creature — Wizard",
        "When this creature enters, reveal the top five cards of your library. For each color pair, choose a card that's exactly those colors from among them. Put the chosen cards into your hand and the rest on the bottom of your library in a random order.",
    );
    assert!(ast(&def).contains("ColorPairPicks { n: 5 }"));
    // Of the top five, the one card that's exactly two colors goes to the hand.
    let mut t = TestGame::new(2);
    for name in [
        "Lightning Helix",
        "Shock",
        "Grizzly Bears",
        "Savannah Lions",
        "Island",
    ] {
        t.library_top(P0, name);
    }
    t.lands(P0, "Island", 1);
    let seer = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, seer).go();
    t.resolve_all();
    assert!(t.in_hand(P0, "Lightning Helix"));
    assert!(!t.in_hand(P0, "Shock"));
    assert_eq!(t.hand_size(P0), 1);
    let def = compiled(
        "Costly Library",
        "Enchantment",
        "At the beginning of your draw step, you may draw three additional cards. If you do, choose three cards in your hand drawn this turn. For each of those cards, pay 2 life or put the card on top of your library.",
    );
    assert!(ast(&def).contains("PayLifeOrPutBack { n: 3, life: 2 }"));
    assert!(rendered(&def).contains("pay 2 life or put the card on top of your library"));
}

#[test]
fn two_different_players_get_two_gifts() {
    cr!("608.2c");
    let def = compiled(
        "Two Gifts",
        "Sorcery",
        "Choose a player. They draw a card. Choose a second player to create a Treasure token.",
    );
    assert!(rendered(&def).contains(
        "Choose a player. They draw a card. Choose a second player to create a Treasure token"
    ));
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 1);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer_choose(P0, &[Entity::Player(P0)]);
    t.cast(P0, s).go();
    t.resolve();
    assert_eq!(t.hand_size(P1), 1);
    let treasures =
        t.g.permanents_controlled_by(P0)
            .into_iter()
            .filter(|&o| t.g.obj(o).chars.subtypes.iter().any(|s| s == "Treasure"))
            .count();
    assert_eq!(treasures, 1);
}

#[test]
fn the_highest_life_total_wins_and_a_tie_wins_nobody_without_the_draw_sentence() {
    // This card, unlike Celestial Convergence, doesn't say what happens in a tie, and there's
    // no default (609.5): nobody is "the player with the highest life total".
    cr!("104.2b", "609.5");
    interp!("highest-life-total-tie-is-part-of-the-win");
    let def = compiled(
        "Life Contest",
        "Sorcery",
        "The player with the highest life total wins the game.",
    );
    assert!(ast(&def).contains("HighestLifeTotalWins { tie_is_draw: false }"));
    for (p1_life, result) in [(20, None), (25, Some(GameResult::Win(vec![P1])))] {
        let mut t = TestGame::new(2);
        t.g.players[1].life = p1_life;
        t.lands(P0, "Island", 1);
        let s = t.custom(P0, def.clone(), Zone::Hand(P0));
        t.cast(P0, s).go();
        t.resolve();
        assert_eq!(t.g.result, result);
    }
}

#[test]
fn a_turn_skipped_while_a_condition_holds() {
    cr!("614.10", "614.10b");
    let def = compiled(
        "Lazy Hourglass",
        "Artifact",
        "If you would begin your turn while ~ is untapped, you may skip that turn instead. If you do, you gain 2 life.",
    );
    assert!(ast(&def).contains("Where { event: SkipStep { step: Turn, whose: You }"));
    assert!(rendered(&def).contains("you may skip that turn instead"));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    t.set_step(P1, Step::PrecombatMain);
    let turns = t.g.player(P0).turns_taken;
    t.answer_yes(P0, true);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.g.player(P0).turns_taken, turns);
    // The life is gained as the next turn that actually happens begins.
    assert_eq!(t.life(P0), 22);
}

#[test]
fn an_opponent_chooses_other_steps_to_skip_each_instance_of() {
    cr!("614.1b", "614.10");
    let def = compiled(
        "Step Thief",
        "Enchantment",
        "At the beginning of each opponent's upkeep, that player chooses draw step, combat phase, or end step. The player skips each instance of the chosen step or phase this turn.",
    );
    assert!(rendered(&def).contains("chooses draw step, combat phase, or end step"));
    let mut t = TestGame::new(2);
    t.custom(P0, def, Zone::Battlefield);
    t.set_step(P0, Step::End);
    t.answer(P1, DecisionKind::Option, Answer::Index(2));
    // P1's end step would gain them 1 life.
    let watch = compiled(
        "End Watch",
        "Enchantment",
        "At the beginning of your end step, you gain 1 life.",
    );
    t.custom(P1, watch, Zone::Battlefield);
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    t.advance_to(P1, Step::PostcombatMain);
    assert!(t.g.turn.step_log.contains(&Step::Draw));
    t.advance_to(P0, Step::Upkeep);
    // The end step was skipped: nothing triggered there.
    assert_eq!(t.life(P1), 20);
}

#[test]
fn text_changes_to_the_chosen_color_word_of_permanents_only() {
    cr!("612.2");
    let def = compiled(
        "Permanent Swirl",
        "Enchantment",
        "As ~ enters, choose a color word.\nAll instances of color words in the text of permanents are changed to the chosen color word.",
    );
    assert!(ast(&def).contains("ColorWordsToChosen"));
    let r = rendered(&def);
    assert!(r.contains("choose a color word"));
    assert!(r.contains("in the text of permanents are changed"));
}

#[test]
fn reversing_turn_order_as_a_spell() {
    cr!("101.4");
    let def = compiled("Backspin", "Sorcery", "Reverse the game's turn order.");
    assert!(ast(&def).contains("ReverseTurnOrder"));
    let mut t = TestGame::new(3);
    t.lands(P0, "Island", 1);
    let s = t.custom(P0, def, Zone::Hand(P0));
    t.cast(P0, s).go();
    t.resolve();
    // APNAP order now goes the other way around the table.
    assert_eq!(t.g.apnap(), vec![P0, P2, P1]);
}

#[test]
fn wordings_the_engine_doesnt_implement_stay_unsupported() {
    cr!("608.2c");
    // Six cards: the alternating picks take four and the last goes to your hand.
    assert!(not_compiled(
        "Six Memories",
        "Sorcery",
        "Reveal the top six cards of your library. Put one of them into your hand. Then choose an opponent. They put one on the bottom of your library. Then you put one into your hand. Then they put one on the bottom of your library. Put the other into your hand.",
    ));
    // A token keeps no color of its own.
    assert!(not_compiled(
        "Pale Copy",
        "Sorcery",
        "Create a token that's a copy of target creature, except it doesn't copy that creature's color.",
    ));
    // Lining up creatures with nothing done for each of them.
    assert!(not_compiled(
        "Line Up",
        "Sorcery",
        "Choose creatures you control one at a time until each creature you control has been chosen.",
    ));
    // A chosen player's instruction that speaks of "you": performed by them, "you" would
    // be them, not the spell's controller.
    assert!(not_compiled(
        "Shared Gifts",
        "Sorcery",
        "Choose a player. They draw a card for each creature you control. Choose a second player to create a Treasure token.",
    ));
    // "That player or that planeswalker's controller" after damage to any target: the
    // target may be a creature, which is neither.
    assert!(not_compiled(
        "Wild Gambit",
        "Sorcery",
        "Wild Gambit deals 3 damage to any target. That player or that planeswalker's controller may choose a creature they control and have Wild Gambit deal that damage to it instead.",
    ));
}
