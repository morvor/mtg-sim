//! CR 700.17: facing a dilemma — choosing one or more modes for a spell or ability.
//! (Seven of Nine is legal in no format yet, so it stays unsupported in the card pool,
//! docs/DEFERRED.md, but `TestGame` plays it.)

use crate::r700_common::*;
use mtg_engine::ability::*;
use mtg_engine::eval::Ctx;
use mtg_engine::kw::dilemma;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const SEVEN: &str = "Seven of Nine";

fn dilemmas(t: &mut TestGame, p: PlayerId) -> i64 {
    t.g.eval_value(
        &dilemma::dilemmas_this_turn(PlayerRel::You),
        &Ctx::new(None, p),
    )
}

fn faced(t: &mut TestGame, p: PlayerId) -> bool {
    t.g.eval_cond(
        &dilemma::faced_this_turn(PlayerRel::You),
        &Ctx::new(None, p),
    )
}

#[test]
fn whenever_you_choose_modes_you_face_a_dilemma() {
    cr!("700.17");
    // Seven of Nine: "Whenever you face a dilemma, draw a card."
    supported(SEVEN);
    supported("Boros Charm");
    let seven = mtg_engine::card::card(SEVEN);
    let lines = mtg_engine::oracle::render::render_card(&seven)[0]
        .lines
        .clone();
    assert!(
        lines
            .iter()
            .any(|l| l.starts_with("Whenever you face a dilemma, draw a card")),
        "{lines:?}"
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    assert!(!faced(&mut t, P0));
    // A spell that isn't modal: no dilemma.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    let hand = t.hand_size(P0);
    t.cast(P0, bolt).targets(&[Entity::Player(P1)]).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand - 1);
    assert_eq!(dilemmas(&mut t, P0), 0);
    // Boros Charm ("Choose one — ..."): P0 chooses a mode, faces a dilemma and draws.
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Plains", 1);
    let charm = t.hand(P0, "Boros Charm");
    let hand = t.hand_size(P0);
    let spell = t
        .cast(P0, charm)
        .modes(&[0])
        .targets(&[Entity::Player(P1)])
        .go();
    // The trigger goes on the stack above the spell.
    t.settle();
    assert_eq!(t.stack_len(), 2);
    assert_eq!(t.g.stack[0], spell);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(t.life(P1), 20 - 3 - 4);
    assert!(faced(&mut t, P0));
    assert_eq!(dilemmas(&mut t, P0), 1);
    assert_eq!(dilemmas(&mut t, P1), 0);
    // A second modal spell: a second dilemma this turn.
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Plains", 1);
    let charm = t.hand(P0, "Boros Charm");
    t.cast(P0, charm)
        .modes(&[0])
        .targets(&[Entity::Player(P1)])
        .go();
    t.resolve_all();
    assert_eq!(dilemmas(&mut t, P0), 2);
}

#[test]
fn choosing_several_modes_for_one_spell_is_one_dilemma() {
    cr!("700.17");
    supported("Fiery Confluence");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    t.lands(P0, "Mountain", 4);
    let conf = t.hand(P0, "Fiery Confluence");
    let hand = t.hand_size(P0);
    // "Choose three. You may choose the same mode more than once."
    t.cast(P0, conf).modes(&[1, 1, 1]).go();
    t.resolve_all();
    // One card drawn, one dilemma.
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(dilemmas(&mut t, P0), 1);
}

#[test]
fn the_player_who_chooses_the_modes_faces_the_dilemma() {
    cr!("700.17", "700.2e");
    // Library of Lat-Nam: "An opponent chooses one — ...". P1 chooses, so P1 faces the
    // dilemma: P1's Seven of Nine draws, P0's doesn't.
    supported("Library of Lat-Nam");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    t.battlefield(P1, SEVEN);
    t.lands(P0, "Island", 5);
    let lib = t.hand(P0, "Library of Lat-Nam");
    t.answer(P1, DecisionKind::Modes, Answer::Indices(vec![0]));
    let (h0, h1) = (t.hand_size(P0), t.hand_size(P1));
    t.cast(P0, lib).go();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), h0 - 1);
    assert_eq!(t.hand_size(P1), h1 + 1);
    assert_eq!(dilemmas(&mut t, P1), 1);
    assert_eq!(dilemmas(&mut t, P0), 0);
}

#[test]
fn modes_chosen_at_random_and_modal_activated_abilities() {
    cr!("700.17", "700.2a");
    interp!("who-faces-a-dilemma");
    // A modal activated ability counts like a modal spell, and so does one whose mode its
    // controller chooses at random.
    let chooser = oracle_card(
        "Two Roads",
        "Artifact",
        "{0}",
        None,
        "{1}: Choose one —\n• You gain 1 life.\n• You gain 2 life.\n{2}: Choose one at random —\n• You gain 1 life.\n• You gain 2 life.",
    );
    assert!(
        chooser.is_fully_supported(),
        "{:?}",
        chooser.unsupported_text()
    );
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    let roads = t.custom(P0, chooser, Zone::Battlefield);
    t.lands(P0, "Plains", 3);
    let hand = t.hand_size(P0);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    t.activate(P0, roads, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    assert_eq!(dilemmas(&mut t, P0), 1);
    t.activate(P0, roads, 1, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
    assert_eq!(dilemmas(&mut t, P0), 2);
    assert_eq!(dilemmas(&mut t, P1), 0);
    assert!(matches!(t.life(P0), 23 | 24), "{}", t.life(P0));
}

#[test]
fn modal_triggered_abilities_are_dilemmas_as_they_go_on_the_stack() {
    cr!("700.17", "700.2b");
    interp!("who-faces-a-dilemma");
    ruling!(
        "Umaro, Raging Yeti",
        "As you put Umaro's triggered ability on the stack, you choose a mode at random."
    );
    // The Mightstone and Weakstone: "When The Mightstone and Weakstone enters, choose one —
    // • Draw two cards. • Target creature gets -5/-5 until end of turn." Its controller
    // chooses the mode as the trigger is put on the stack: a dilemma before it resolves.
    supported("The Mightstone and Weakstone");
    supported("Umaro, Raging Yeti");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    let hand = t.hand_size(P0);
    t.enter(P0, "The Mightstone and Weakstone");
    t.settle();
    assert_eq!(dilemmas(&mut t, P0), 1);
    t.resolve_all();
    // Two cards from the trigger, one from Seven of Nine.
    assert_eq!(t.hand_size(P0), hand + 3);
    // Umaro, Raging Yeti: "At the beginning of combat on your turn, choose one at random
    // — ...". Its controller chooses the mode, at random: a dilemma too.
    t.battlefield(P0, "Umaro, Raging Yeti");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(dilemmas(&mut t, P0), 2);
    assert_eq!(dilemmas(&mut t, P1), 0);
}

#[test]
fn faced_a_dilemma_this_turn_resets_each_turn() {
    cr!("700.17");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Plains", 1);
    let charm = t.hand(P0, "Boros Charm");
    t.cast(P0, charm)
        .modes(&[0])
        .targets(&[Entity::Player(P1)])
        .go();
    t.resolve_all();
    assert!(faced(&mut t, P0));
    t.g.begin_turn(P1, false);
    assert!(!faced(&mut t, P0));
    // The Oracle wording compiles: "if you've faced a dilemma this turn".
    let c = oracle_card(
        "Dilemma Reader",
        "Creature — Human",
        "{1}",
        Some((1, 1)),
        "At the beginning of your end step, if you've faced a dilemma this turn, draw a card.",
    );
    assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
}

#[test]
fn a_triggered_ability_removed_after_its_modes_were_chosen_is_a_dilemma() {
    cr!("700.17", "700.2b", "603.3d", "601.7a");
    interp!("who-faces-a-dilemma");
    // "When this artifact enters, choose one — • Destroy target creature of an opponent's
    // choice they control. • You gain 1 life." with three players: P1 controls a creature
    // and P2 doesn't, so P0 can choose the first mode. P0 then has P2 choose the target;
    // P2 can't, and the ability is removed from the stack. P0 chose a mode all the same:
    // P0's Seven of Nine draws a card. (With P1 choosing, the ability stays and the same
    // happens.)
    let gate = oracle_card(
        "Two Fates",
        "Artifact",
        "{0}",
        None,
        "When this artifact enters, choose one —\n• Destroy target creature of an opponent's choice they control.\n• You gain 1 life.",
    );
    assert!(gate.is_fully_supported(), "{:?}", gate.unsupported_text());
    for (chooser, stays) in [(P1, true), (P2, false)] {
        let mut t = TestGame::new(3);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, SEVEN);
        t.library_top(P0, "Island");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let artifact = t.custom(P0, gate.clone(), Zone::Hand(P0));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
        t.answer_choose(P0, &[Entity::Player(chooser)]);
        t.cast(P0, artifact).go();
        t.resolve();
        let hand = t.hand_size(P0);
        t.settle();
        // Seven of Nine's trigger, and the modal ability if it wasn't removed.
        assert_eq!(t.stack_len(), 1 + usize::from(stays), "{chooser}");
        t.resolve_all();
        assert_eq!(t.on_battlefield(bears), !stays, "{chooser}");
        assert_eq!(t.life(P0), 20, "{chooser}");
        assert_eq!(dilemmas(&mut t, P0), 1, "{chooser}");
        assert_eq!(t.hand_size(P0), hand + 1, "{chooser}");
    }
}

#[test]
fn nobody_faces_a_dilemma_for_a_copy() {
    cr!("700.17", "700.2g");
    interp!("who-faces-a-dilemma");
    // Boros Charm copied by Reverberate ("Copy target instant or sorcery spell. You may
    // choose new targets for the copy."): the copy's mode is copied, not chosen.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    t.battlefield(P1, SEVEN);
    t.lands(P0, "Mountain", 1);
    t.lands(P0, "Plains", 1);
    t.lands(P1, "Mountain", 2);
    let charm = t.hand(P0, "Boros Charm");
    let copier = t.hand(P1, "Reverberate");
    let hand = (t.hand_size(P0), t.hand_size(P1));
    let spell = t
        .cast(P0, charm)
        .modes(&[0])
        .targets(&[Entity::Player(P1)])
        .go();
    t.g.turn.priority = Some(P1);
    t.cast(P1, copier).targets(&[Entity::Object(spell)]).go();
    t.resolve_all();
    // The spell and its copy each dealt 4 damage.
    assert_eq!(t.life(P0) + t.life(P1), 32);
    assert_eq!((dilemmas(&mut t, P0), dilemmas(&mut t, P1)), (1, 0));
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (hand.0, hand.1 - 1));
}

#[test]
fn a_reversed_modal_spell_is_no_dilemma() {
    cr!("700.17", "734.1");
    interp!("who-faces-a-dilemma");
    // P0 proposes Boros Charm, chooses its mode and target, and can't pay for it: the
    // whole action is reversed, and nothing triggers.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P0, SEVEN);
    let charm = t.hand(P0, "Boros Charm");
    let hand = t.hand_size(P0);
    let result = t
        .cast(P0, charm)
        .modes(&[0])
        .targets(&[Entity::Player(P1)])
        .try_go();
    assert!(result.is_err());
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(dilemmas(&mut t, P0), 0);
    assert!(!faced(&mut t, P0));
}
