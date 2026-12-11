//! Agents that answer badly: malformed answers (`AgentState::invalid_rate`, see
//! `mtg_engine::properties::choices::malformed`), which the engine must replace with its
//! defaults, and choices read from bytes (`GameSetup::choice_bytes`, the fuzzing harness
//! `crates/mtg-fuzz`), which become the engine's defaults once the bytes run out.

use super::common::*;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::properties::*;
use mtg_engine::{Entity, ObjectId, PlayerId};
use std::sync::Arc;

fn setup_with(seed: u64) -> GameSetup {
    let mut s = setup(vec![red_green(), white_blue()], seed);
    s.max_turns = 10;
    s.max_actions = 1000;
    s
}

#[test]
fn games_with_malformed_answers_play_out_the_same_way_twice() {
    for seed in [5, 6] {
        let mut s = setup_with(seed);
        s.invalid_rate = 0.3;
        let r = determinism(&s).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
        assert!(r.decisions > 100, "seed {seed}: {} decisions", r.decisions);
    }
}

#[test]
fn malformed_answers_are_recorded_and_the_game_goes_on() {
    let mut s = setup_with(7);
    s.invalid_rate = 0.5;
    let mut run = build(&s, 0, Recording::default());
    run.finish();
    let lines = run.lines();
    // Answers of the wrong kind or with things that aren't options were given (and
    // replaced by the engine's defaults: the game went on to its end).
    assert!(lines.iter().any(|l| l.ends_with("=> Default")), "{lines:?}");
    assert!(run.game.result.is_some());
}

#[test]
fn choices_from_bytes_become_the_engines_defaults_when_the_bytes_run_out() {
    let mut s = setup_with(8);
    let bytes: Vec<u8> = (0..60u32).map(|i| (i * 37 % 256) as u8).collect();
    s.choice_bytes = Some((Arc::from(bytes.as_slice()), false));
    let mut run = build(&s, 0, Recording::default());
    run.finish();
    let lines = run.lines();
    assert!(lines.len() > 40, "{} decisions", lines.len());
    // Each agent reads every other byte: 30 bytes each, a few decisions' worth.
    let tail = &lines[lines.len() - 10..];
    assert!(tail.iter().all(|l| l.ends_with("=> Default")), "{tail:#?}");
    // The same bytes, the same game.
    determinism(&s).unwrap();
}

#[test]
fn seat_symmetry_holds_with_choices_from_bytes() {
    let mut s = setup_with(9);
    let bytes: Vec<u8> = (0..400u32).map(|i| (i * 101 % 251) as u8).collect();
    // Out of bytes, the agents carry on with their seeded generators (the engine's
    // defaults may depend on seats).
    s.choice_bytes = Some((Arc::from(bytes.as_slice()), true));
    seat_symmetry(&s, 1).unwrap();
}

/// An agent naming objects and players that don't exist (ids past the game's).
struct Nonexistent(u32);

impl mtg_engine::decision::Agent for Nonexistent {
    fn decide(&mut self, g: &mtg_engine::Game, _p: PlayerId, d: &Decision) -> Answer {
        use mtg_engine::decision::SpecialAction;
        self.0 += 1;
        let gone = ObjectId(g.objects.len() as u32 + 3);
        let nobody = PlayerId(g.players.len() as u8 + 1);
        match d {
            Decision::Priority { .. } => Answer::Action(match self.0 % 5 {
                0 => Action::Special(SpecialAction::TurnFaceUp { obj: gone }),
                1 => Action::Cast {
                    card: gone,
                    method: Default::default(),
                },
                2 => Action::Activate {
                    source: gone,
                    ability: 1,
                },
                3 => Action::PlayLand { card: gone },
                _ => Action::Pass,
            }),
            Decision::DeclareAttackers { .. } => {
                Answer::Attackers(vec![(gone, Entity::Player(nobody))])
            }
            Decision::DeclareBlockers { .. } => Answer::Blockers(vec![(gone, gone)]),
            Decision::Scry { .. } | Decision::Surveil { .. } => Answer::Split(vec![gone], vec![]),
            _ => Answer::Entities(vec![Entity::Object(gone), Entity::Player(nobody)]),
        }
    }
}

/// Found by fuzzing (`crates/mtg-fuzz/seeds/game/crash-nonexistent-object`): turning face
/// up an object id the game never had panicked. `Game::ask` replaces an answer naming an
/// object or player that doesn't exist with the default, for every decision.
#[test]
fn answers_naming_objects_or_players_that_dont_exist_become_the_default() {
    use mtg_engine::decision::SpecialAction;
    use mtg_engine::testing::*;
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let gone = ObjectId(t.g.objects.len() as u32 + 5);
    let pass = || Decision::Priority {
        actions: vec![Action::Pass],
    };
    for a in [
        Action::Special(SpecialAction::TurnFaceUp { obj: gone }),
        Action::Cast {
            card: gone,
            method: Default::default(),
        },
        Action::Activate {
            source: gone,
            ability: 0,
        },
    ] {
        t.answer(P0, DecisionKind::Priority, Answer::Action(a));
        assert_eq!(t.g.ask(P0, pass()), Answer::Default);
    }
    t.answer(
        P0,
        DecisionKind::Any,
        Answer::Entities(vec![Entity::Player(PlayerId(5))]),
    );
    assert_eq!(t.g.ask(P0, pass()), Answer::Default);
    // Objects that exist are left for the caller to check against the options.
    let a = Answer::Action(Action::Activate {
        source: bears,
        ability: 0,
    });
    t.answer(P0, DecisionKind::Priority, a.clone());
    assert_eq!(t.g.ask(P0, pass()), a);

    // Whole games of such answers play out.
    for seed in [1, 2] {
        let config = mtg_engine::GameConfig {
            seed,
            max_turns: 5,
            max_actions: 500,
            ..Default::default()
        };
        let agents: Vec<Box<dyn mtg_engine::decision::Agent>> =
            vec![Box::new(Nonexistent(0)), Box::new(Nonexistent(2))];
        let mut g = mtg_engine::Game::new(config, vec![red_green(), white_blue()], agents);
        g.run();
        assert!(g.result.is_some());
    }
}
