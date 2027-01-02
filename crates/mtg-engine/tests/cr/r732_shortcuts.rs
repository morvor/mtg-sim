//! CR 733: taking shortcuts, and loops.

use crate::r506_common::custom_card;
use crate::r601_audit_common::supported;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Decision;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::shortcuts::propose;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use mtg_engine::*;

/// The uid of the first activated ability of `src`.
fn ability_uid(t: &TestGame, src: ObjectId) -> u64 {
    t.g.obj(src)
        .chars
        .abilities
        .iter()
        .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .map(|a| a.uid)
        .expect("an activated ability")
}

/// P0's artifact "{0}: You gain 1 life."
fn life_pump(t: &mut TestGame, p: PlayerId) -> (ObjectId, Action) {
    let c = custom_card("Life Pump", "Artifact", None, "{0}: You gain 1 life.");
    let id = t.custom(p, c, Zone::Battlefield);
    let a = Action::Activate {
        source: id,
        ability: ability_uid(t, id),
    };
    (id, a)
}

#[test]
fn a_loop_repeated_by_a_shortcut() {
    cr!("733.1", "733.1b", "733.2", "733.2a", "733.2c");
    let mut t = TestGame::new(2);
    let (_, pump) = life_pump(&mut t, P0);
    // "I activate the Pump and we both pass, five times."
    let taken = propose(
        &mut t.g,
        P0,
        &[(P0, pump.clone()), (P0, Action::Pass), (P1, Action::Pass)],
        5,
    )
    .unwrap();
    assert_eq!(taken, 15);
    // P1 accepted; the game advanced to the ending point with every choice taken.
    assert_eq!(t.life(P0), 25);
    assert!(t.g.stack.is_empty());
    assert_eq!(t.g.turn.stage, Stage::Priority);
    assert_eq!(t.g.turn.priority, Some(P0));
    assert_eq!(t.g.turn.step, Step::PrecombatMain);
}

#[test]
fn a_shortcut_must_be_a_legal_sequence_of_choices() {
    cr!("733.2a");
    let mut t = TestGame::new(2);
    let (_, pump) = life_pump(&mut t, P0);
    // Only the player with priority may propose one.
    assert!(propose(&mut t.g, P1, &[(P1, Action::Pass)], 1).is_err());
    // Each choice must be one the player who has priority at that point may make: P1
    // doesn't get priority first.
    assert!(propose(&mut t.g, P0, &[(P1, Action::Pass)], 1).is_err());
    // P1 can't activate P0's artifact.
    assert!(propose(&mut t.g, P0, &[(P0, Action::Pass), (P1, pump.clone())], 1).is_err());
    // Nothing happened.
    assert_eq!(t.life(P0), 20);
    assert!(t.g.stack.is_empty());
    assert_eq!(t.g.turn.priority, Some(P0));
}

#[test]
fn another_player_may_shorten_the_shortcut() {
    cr!("733.2b", "733.2c");
    let mut t = TestGame::new(2);
    let (_, pump) = life_pump(&mut t, P0);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    // P1 names the ninth choice (their third pass) as a place they'll do something else:
    // the shortcut ends after eight choices.
    t.answer(P1, DecisionKind::Number, Answer::Number(8));
    let taken = propose(
        &mut t.g,
        P0,
        &[(P0, pump.clone()), (P0, Action::Pass), (P1, Action::Pass)],
        5,
    )
    .unwrap();
    assert_eq!(taken, 8);
    // Two activations resolved; the third is on the stack and P1 has priority.
    assert_eq!(t.life(P0), 22);
    assert_eq!(t.g.stack.len(), 1);
    assert_eq!(t.g.turn.priority, Some(P1));
    // P1 must make a different choice than proposed: passing isn't offered.
    t.answer(
        P1,
        DecisionKind::Priority,
        Answer::Action(Action::Cast {
            card: bolt,
            method: CastMethod::Normal,
        }),
    );
    t.answer_targets(P1, &[Entity::Player(P0)]);
    let asked = t.asked().len();
    t.g.advance();
    let offered = t.asked()[asked..]
        .iter()
        .find_map(|(p, d)| match d {
            Decision::Priority { actions } if *p == P1 => Some(actions.clone()),
            _ => None,
        })
        .unwrap();
    assert!(!offered.contains(&Action::Pass));
    assert_eq!(t.g.stack.len(), 2);
}

/// A game with "{0}: Tap target creature." for P0 and "{0}: Untap target creature." for
/// P1, and P1's Grizzly Bears. Agents: P0 taps the Bears whenever it can while they're
/// untapped; P1 untaps them whenever they're tapped.
struct Looper {
    rod: ObjectId,
    uid: u64,
    bears: ObjectId,
    tap: bool,
}

impl Agent for Looper {
    fn name(&self) -> &str {
        "looper"
    }
    fn decide(&mut self, g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::Priority { actions } => {
                let act = Action::Activate {
                    source: self.rod,
                    ability: self.uid,
                };
                let wants = g.stack.is_empty() && g.obj(self.bears).tapped != self.tap;
                if wants && actions.contains(&act) {
                    Answer::Action(act)
                } else {
                    Answer::Action(Action::Pass)
                }
            }
            Decision::ChooseTargets { .. } => Answer::Entities(vec![Entity::Object(self.bears)]),
            Decision::DeclareAttackers { .. } => Answer::Attackers(vec![]),
            Decision::DeclareBlockers { .. } => Answer::Blockers(vec![]),
            _ => Answer::Default,
        }
    }
}

#[test]
fn a_fragmented_loop_is_broken_by_the_active_player() {
    cr!("733.3");
    interp!("mandatory-loop-detection");
    let mut t = TestGame::new(2);
    let tapper = custom_card("Tapping Rod", "Artifact", None, "{0}: Tap target creature.");
    let untapper = custom_card(
        "Untapping Rod",
        "Artifact",
        None,
        "{0}: Untap target creature.",
    );
    let tap_rod = t.custom(P0, tapper, Zone::Battlefield);
    let untap_rod = t.custom(P1, untapper, Zone::Battlefield);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let (u0, u1) = (ability_uid(&t, tap_rod), ability_uid(&t, untap_rod));
    t.g.set_agent(
        P0,
        Box::new(Looper {
            rod: tap_rod,
            uid: u0,
            bears,
            tap: true,
        }),
    );
    t.g.set_agent(
        P1,
        Box::new(Looper {
            rod: untap_rod,
            uid: u1,
            bears,
            tap: false,
        }),
    );
    // Each player's independent actions bring back the same game state; after it
    // repeats, P0 (the active player) must make a different choice, and the game goes on.
    let ok =
        t.g.run_until(3000, |g| g.turn.step != Step::PrecombatMain || g.is_over());
    assert!(ok);
    assert_eq!(t.g.result, None);
    assert_eq!(t.g.turn.step, Step::BeginningOfCombat);
    assert!(t.g.actions_taken < 200);
}

/// "Whenever a creature dies, return that card to the battlefield under its owner's
/// control[ unless you pay {1}]." plus a 0/0 creature: a loop.
fn loop_game(t: &mut TestGame, text: &str) {
    let e = custom_card("Endless Return", "Enchantment", None, text);
    t.custom(P0, e, Zone::Battlefield);
    let z = custom_card("Hollow Husk", "Creature — Construct", Some((0, 0)), "");
    let husk = t.custom(P0, z, Zone::Graveyard(P0));
    t.g.move_object(
        husk,
        Zone::Battlefield,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    );
}

#[test]
fn a_loop_of_only_mandatory_actions_is_a_draw() {
    cr!("733.4");
    interp!("mandatory-loop-detection");
    let mut t = TestGame::new(2);
    loop_game(
        &mut t,
        "Whenever a creature dies, return that card to the battlefield under its owner's control.",
    );
    t.g.run_until(2000, |g| g.is_over());
    assert_eq!(t.g.result, Some(GameResult::Draw));
}

#[test]
fn no_player_is_forced_to_end_a_loop() {
    cr!("733.5");
    interp!("mandatory-loop-detection");
    let mut t = TestGame::new(2);
    loop_game(
        &mut t,
        "Whenever a creature dies, return that card to the battlefield under its owner's control.",
    );
    // P1 could end the loop by destroying the enchantment, but can't be made to.
    t.lands(P1, "Forest", 2);
    t.hand(P1, "Naturalize");
    t.g.run_until(4000, |g| g.is_over());
    assert_eq!(t.g.result, Some(GameResult::Draw));
    assert!(t.g.actions_taken < 500, "recognized quickly");
}

/// Tries to play `land`, a permanent, `tries` times before each pass.
struct Stubborn {
    land: ObjectId,
    tries: u32,
    tried: u32,
}

impl Agent for Stubborn {
    fn decide(&mut self, _game: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::Priority { .. } if self.tried < self.tries => {
                self.tried += 1;
                Answer::Action(Action::PlayLand { card: self.land })
            }
            Decision::Priority { .. } => {
                self.tried = 0;
                Answer::Action(Action::Pass)
            }
            _ => Answer::Default,
        }
    }
}

/// An illegal action is reversed, and the player may take another one or pass (734.1, 734.2): it
/// ends no loop of mandatory actions, however many are tried. (With one at every priority the
/// engine never found the loop: review of the property tests' third item.)
#[test]
fn illegal_actions_dont_end_a_loop_of_mandatory_actions() {
    cr!("104.4b", "733.4", "734.1", "734.2");
    interp!("mandatory-loop-detection");
    // (A player who tries too many in a row passes.)
    for tries in [1, 2, 1000] {
        let mut t = TestGame::new(2);
        loop_game(
            &mut t,
            "Whenever a creature dies, return that card to the battlefield under its owner's control.",
        );
        for p in [P0, P1] {
            let land = t.battlefield(p, "Forest");
            let agent = Stubborn {
                land,
                tries,
                tried: 0,
            };
            t.g.set_agent(p, Box::new(agent));
        }
        t.g.run_until(4000, |g| g.is_over());
        assert_eq!(t.g.result, Some(GameResult::Draw), "{tries} at a time");
        assert!(
            t.g.actions_taken < 200,
            "recognized quickly: {tries} at a time"
        );
    }
}

/// A player who could act may try an illegal action in the middle of the loop, or end the
/// stretch of mandatory actions with a legal one: then it's a loop once it goes on without them.
#[test]
fn a_loop_is_found_after_an_illegal_action_and_after_a_legal_one() {
    cr!("104.4b", "733.4", "733.5", "734.1");
    interp!("mandatory-loop-detection");
    let run = |fifth: fn(ObjectId, ObjectId) -> Action| {
        let mut t = TestGame::new(2);
        loop_game(
            &mut t,
            "Whenever a creature dies, return that card to the battlefield under its owner's control.",
        );
        t.lands(P1, "Mountain", 1);
        let bolt = t.hand(P1, "Lightning Bolt");
        let theirs = t.battlefield(P0, "Forest");
        for _ in 0..4 {
            t.answer(P1, DecisionKind::Priority, Answer::Action(Action::Pass));
        }
        let action = Answer::Action(fifth(bolt, theirs));
        t.answer(P1, DecisionKind::Priority, action);
        t.answer_targets(P1, &[Entity::Player(P0)]);
        t.g.run_until(4000, |g| g.is_over());
        assert_eq!(t.g.result, Some(GameResult::Draw));
        (t.life(P0), t.g.actions_taken)
    };
    let (life, without) = run(|_, _| Action::Pass);
    assert_eq!(life, 20);
    // The illegal attempt is one decision more.
    let (life, illegal) = run(|_, theirs| Action::PlayLand { card: theirs });
    assert_eq!((life, illegal), (20, without + 1));
    // The spell starts it over.
    let (life, legal) = run(|bolt, _| Action::Cast {
        card: bolt,
        method: CastMethod::Normal,
    });
    assert_eq!(life, 17);
    assert!(
        legal > without + 5 && legal < 100,
        "{legal} against {without}"
    );
}

#[test]
fn a_loop_with_a_declined_unless_payment_continues_as_though_mandatory() {
    cr!("733.6");
    interp!("mandatory-loop-detection");
    let mut t = TestGame::new(2);
    loop_game(
        &mut t,
        "Whenever a creature dies, return that card to the battlefield under its owner's control unless you pay {1}.",
    );
    // P0 could pay {1} each time, but declines.
    t.lands(P0, "Wastes", 3);
    t.g.run_until(4000, |g| g.is_over());
    assert_eq!(t.g.result, Some(GameResult::Draw));
    assert!(t.g.actions_taken < 500, "recognized quickly");
}

/// P1's and P2's independent actions, a loop: P1 taps P2's Grizzly Bears, P2 untaps them.
/// The Bears.
fn tap_and_untap(t: &mut TestGame) -> ObjectId {
    let tapper = custom_card("Tapping Rod", "Artifact", None, "{0}: Tap target creature.");
    let untapper = custom_card(
        "Untapping Rod",
        "Artifact",
        None,
        "{0}: Untap target creature.",
    );
    let tap_rod = t.custom(P1, tapper, Zone::Battlefield);
    let untap_rod = t.custom(P2, untapper, Zone::Battlefield);
    let bears = t.battlefield(P2, "Grizzly Bears");
    let (u1, u2) = (ability_uid(t, tap_rod), ability_uid(t, untap_rod));
    t.g.set_agent(
        P1,
        Box::new(Looper {
            rod: tap_rod,
            uid: u1,
            bears,
            tap: true,
        }),
    );
    t.g.set_agent(
        P2,
        Box::new(Looper {
            rod: untap_rod,
            uid: u2,
            bears,
            tap: false,
        }),
    );
    bears
}

/// An active player who tries an illegal action at every priority, which is reversed (734.1), is
/// no more involved in the loop than one who passes: P1 must make a different choice. (The engine
/// took the attempts for actions, and P0 for the player who had to: review of the property tests'
/// third item.)
#[test]
fn illegal_actions_dont_involve_a_player_in_a_fragmented_loop() {
    cr!("733.3", "734.1");
    interp!("mandatory-loop-detection");
    for tries in [1, 1000] {
        let mut t = TestGame::new(3);
        tap_and_untap(&mut t);
        let land = t.battlefield(P0, "Forest");
        let agent = Stubborn {
            land,
            tries,
            tried: 0,
        };
        t.g.set_agent(P0, Box::new(agent));
        t.g.run_until(3000, |g| g.turn.step != Step::PrecombatMain || g.is_over());
        assert_eq!(t.g.result, None, "{tries} at a time");
        assert_eq!(t.g.turn.step, Step::BeginningOfCombat, "{tries} at a time");
        assert!(t.g.actions_taken < 200, "{tries} at a time");
    }
}

/// Taps and untaps the Bears with two rods in turn, `left` more times.
struct Alone {
    tap: (ObjectId, u64),
    untap: (ObjectId, u64),
    bears: ObjectId,
    left: std::sync::Arc<std::sync::atomic::AtomicU32>,
}

impl Agent for Alone {
    fn decide(&mut self, game: &Game, _p: PlayerId, d: &Decision) -> Answer {
        use std::sync::atomic::Ordering::Relaxed;
        match d {
            Decision::Priority { actions } => {
                let tapped = game.obj(self.bears).tapped;
                let (source, ability) = if tapped { self.untap } else { self.tap };
                let next = Action::Activate { source, ability };
                let left = self.left.load(Relaxed);
                if left == 0 || !game.stack.is_empty() || !actions.contains(&next) {
                    return Answer::Action(Action::Pass);
                }
                self.left.store(left - 1, Relaxed);
                Answer::Action(next)
            }
            Decision::ChooseTargets { .. } => Answer::Entities(vec![Entity::Object(self.bears)]),
            _ => Answer::Default,
        }
    }
}

/// The actions of one player alone make no fragmented loop, whatever illegal ones another player
/// tries meanwhile: P1 repeats theirs as often as they like. (The engine counted the attempts and
/// made P1 stop at the third repetition.)
#[test]
fn illegal_actions_dont_fragment_another_players_loop() {
    cr!("733.3", "734.1");
    interp!("mandatory-loop-detection");
    for tries in [0, 1, 1000] {
        let mut t = TestGame::new(2);
        let rod = |t: &mut TestGame, name, text| {
            let rod = t.custom(
                P1,
                custom_card(name, "Artifact", None, text),
                Zone::Battlefield,
            );
            (rod, ability_uid(t, rod))
        };
        let tap = rod(&mut t, "Tapping Rod", "{0}: Tap target creature.");
        let untap = rod(&mut t, "Untapping Rod", "{0}: Untap target creature.");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let left = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(20));
        let alone = Alone {
            tap,
            untap,
            bears,
            left: left.clone(),
        };
        t.g.set_agent(P1, Box::new(alone));
        let land = t.battlefield(P0, "Forest");
        let agent = Stubborn {
            land,
            tries,
            tried: 0,
        };
        t.g.set_agent(P0, Box::new(agent));
        t.g.run_until(3000, |g| g.turn.step != Step::PrecombatMain || g.is_over());
        assert_eq!(t.g.result, None, "{tries} at a time");
        let left = left.load(std::sync::atomic::Ordering::Relaxed);
        assert_eq!(left, 0, "{tries} at a time");
    }
}

#[test]
fn a_fragmented_loop_is_broken_by_the_first_player_in_turn_order_involved_in_it() {
    cr!("733.3", "733.5");
    interp!("mandatory-loop-detection");
    let mut t = TestGame::new(3);
    let bears = tap_and_untap(&mut t);
    // The active player acted earlier this step (played a land), then only passes while
    // P1 and P2 loop. P0 could cast Lightning Bolt, but isn't forced to: P1, the first
    // player in turn order involved in the loop, must make a different choice.
    let mountain = t.hand(P0, "Mountain");
    t.hand(P0, "Lightning Bolt");
    t.answer(
        P0,
        DecisionKind::Priority,
        Answer::Action(Action::PlayLand { card: mountain }),
    );
    let ok =
        t.g.run_until(3000, |g| g.turn.step != Step::PrecombatMain || g.is_over());
    assert!(ok);
    assert_eq!(t.g.result, None);
    assert_eq!(t.g.turn.step, Step::BeginningOfCombat);
    assert!(t.on_battlefield(mountain) || t.named_on_battlefield("Mountain").len() == 1);
    assert!(t.in_hand(P0, "Lightning Bolt"));
    // P1 stopped tapping the Bears.
    assert!(!t.g.obj(bears).tapped);
    assert!(t.g.actions_taken < 300);
}

/// Declining "you may pay 2 life. If you do, draw a card" (Erebos, Bleak-Hearted, which
/// compiles to a payment that does nothing either way followed by "if you do") isn't
/// declining the [B] of "[A] unless [B]" (733.6): paying is an optional action, and a loop
/// in which it's declined each time around isn't a draw. (Erebos isn't a creature here,
/// its devotion being 1; its ability triggers all the same, or the loop would be one of
/// mandatory actions and a draw.)
#[test]
fn a_loop_with_a_declined_if_you_do_payment_isnt_a_draw() {
    cr!("104.4b");
    ruling!(
        "Erebos, Bleak-Hearted",
        "The abilities of Gods function as long as"
    );
    interp!("mandatory-loop-detection");
    supported("Erebos, Bleak-Hearted");
    let mut t = TestGame::new(2);
    // P1's turn: P1's trigger goes on the stack first and P0's on top of it (APNAP), so
    // Erebos's resolves before the Husk returns, the same way each time around (neither
    // player has two triggers to order).
    t.set_step(P1, Step::PrecombatMain);
    let e = custom_card(
        "Endless Return",
        "Enchantment",
        None,
        "Whenever a creature dies, return that card to the battlefield under its owner's control.",
    );
    t.custom(P1, e, Zone::Battlefield);
    let erebos = t.battlefield(P0, "Erebos, Bleak-Hearted");
    let z = custom_card("Hollow Husk", "Creature — Construct", Some((0, 0)), "");
    let husk = t.custom(P0, z, Zone::Graveyard(P0));
    t.g.move_object(
        husk,
        Zone::Battlefield,
        mtg_engine::events::MoveCause::Effect,
        Some(P0),
    );
    assert!(!t.obj_now(erebos).chars.is(CardType::Creature));
    t.g.run_until(1500, |g| g.is_over());
    assert_eq!(
        t.g.result, None,
        "no draw: the loop contains an optional action"
    );
    assert_eq!(t.life(P0), 20, "P0 declined to pay each time");
    assert!(
        t.g.actions_taken > 500,
        "the loop went on past where a mandatory one ends"
    );
}

/// "You may pay {1}. If you don't, [A]" is read as "[A] unless you pay {1}" (733.6): a
/// loop in which the payment is declined each time around continues as though [A] were
/// mandatory, and the game is a draw. Also when the text names who may pay ("its owner
/// may pay {1}. If that player doesn't, ...", the form of Mind Whip and Tidal Flats).
#[test]
fn a_loop_with_a_declined_if_you_dont_payment_is_a_draw() {
    cr!("733.6");
    interp!("if-you-dont-pay-as-unless-in-loops");
    for text in [
        "Whenever a creature dies, you may pay {1}. If you don't, return that card to the battlefield under its owner's control.",
        "Whenever a creature dies, its owner may pay {1}. If that player doesn't, return that card to the battlefield under its owner's control.",
    ] {
        let mut t = TestGame::new(2);
        loop_game(&mut t, text);
        // P0 could pay {1} each time, but declines.
        t.lands(P0, "Wastes", 3);
        t.g.run_until(4000, |g| g.is_over());
        assert_eq!(t.g.result, Some(GameResult::Draw), "{text}");
        assert!(t.g.actions_taken < 500, "recognized quickly: {text}");
    }
}

#[test]
fn a_loop_with_a_declined_payment_that_isnt_an_unless_isnt_a_draw() {
    // Unlike the [B] of "[A] unless [B]" (733.6), the payment of "if any player pays {1},
    // [A]" is an optional action: both players declining it each time around keeps the
    // loop from being one of mandatory actions only.
    cr!("104.4b", "733.4");
    interp!("mandatory-loop-detection");
    let mut t = TestGame::new(2);
    loop_game(
        &mut t,
        "Whenever a creature dies, return that card to the battlefield under its owner's control. Then if any player pays {1}, you gain 1 life.",
    );
    // Either player could pay {1} each time, but both decline.
    t.lands(P0, "Wastes", 3);
    t.lands(P1, "Wastes", 3);
    t.g.run_until(1500, |g| g.is_over());
    assert_eq!(
        t.g.result, None,
        "no draw: the loop contains an optional action"
    );
    assert_eq!(t.life(P0), 20, "nobody paid");
    assert!(
        t.g.actions_taken > 500,
        "the loop went on past where a mandatory one ends"
    );
}
