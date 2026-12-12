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
    // Answers of the wrong kind were given to priority decisions (the recorder keeps what
    // the agent answered), and replaced by the engine's default: the game went on to its
    // end. (A transcript writes an action as one of these words.)
    let action = ["pass", "concede", "land ", "cast ", "activate ", "special "];
    let wrong_kind = lines
        .iter()
        .filter(|l| l.contains(": priority ["))
        .filter_map(|l| l.rsplit(" => ").next())
        .filter(|a| !action.iter().any(|k| a.starts_with(k)))
        .count();
    assert!(
        wrong_kind >= 5,
        "{wrong_kind} wrong answers to priority: {lines:#?}"
    );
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

/// A seeded agent's choices are its generator's own draws, whatever it draws (32- or
/// 64-bit numbers, bytes, a shuffle, a range of `u32`): a seed plays the game it played
/// before choices could come from bytes, so the seeds and repro commands of earlier
/// reports still play their games. (Until the review of coverage-fuzz-1 a 32-bit draw
/// took the top half of a 64-bit one, so every shuffle and `u32` range drew differently.)
#[test]
fn a_seeded_choice_source_draws_what_its_generator_draws() {
    use rand::seq::SliceRandom;
    use rand::{Rng, RngCore, SeedableRng};
    use rand_chacha::ChaCha8Rng;
    for seed in [0u64, 1, 42] {
        let mut a = ChaCha8Rng::seed_from_u64(seed);
        let mut b = ChoiceSource::Rng(ChaCha8Rng::seed_from_u64(seed));
        for i in 0..50 {
            assert_eq!(a.next_u32(), b.next_u32(), "seed {seed}, round {i}");
            assert_eq!(a.next_u64(), b.next_u64(), "seed {seed}, round {i}");
            let (mut x, mut y) = ([0u8; 7], [0u8; 7]);
            a.fill_bytes(&mut x);
            b.fill_bytes(&mut y);
            assert_eq!(x, y, "seed {seed}, round {i}");
            let mut v: Vec<u32> = (0..10).collect();
            let mut w = v.clone();
            v.shuffle(&mut a);
            w.shuffle(&mut b);
            assert_eq!(v, w, "seed {seed}, round {i}");
            assert_eq!(a.gen_range(0..17u32), b.gen_range(0..17u32));
            assert_eq!(a.gen_bool(0.3), b.gen_bool(0.3));
        }
    }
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

/// Every priority action naming an object the game has (live or not, in any zone: a
/// library, a hand, the battlefield, the stack, a graveyard, exile, the command zone, or an
/// object that has since moved), with any way of casting and any ability uid, is taken or
/// refused (`Game::perform_action`), never a panic; one naming an object the game never had
/// is refused, for callers that don't go through `Game::ask`. (The fuzz target's malformed
/// actions cast only the normal way.)
#[test]
fn priority_actions_naming_any_object_are_taken_or_refused() {
    use mtg_engine::decision::SpecialAction;
    use mtg_engine::keywords::KeywordKind;
    use mtg_engine::object::CastMethod;
    use mtg_engine::testing::*;
    use mtg_engine::turn::Step;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 3);
    t.lands(P0, "Island", 2);
    t.lands(P0, "Forest", 2);
    for name in [
        "Grizzly Bears",
        "Llanowar Elves",
        "Prodigal Pyromancer",
        "Helix Pinnacle",
        "Mishra's Factory",
        "Lotus Petal",
        "Kiki-Jiki, Mirror Breaker",
    ] {
        t.battlefield(P0, name);
    }
    for name in ["Jace, the Mind Sculptor", "Grizzly Bears"] {
        t.battlefield(P1, name);
    }
    for name in [
        "Fire // Ice",
        "Bonecrusher Giant // Stomp",
        "Rift Bolt",
        "Saw It Coming",
        "Valakut Awakening // Valakut Stoneforge",
        "Highway Robbery",
        "Ancestral Vision",
        "Forest",
        "Dryad Arbor",
        "Delver of Secrets // Insectile Aberration",
        "Brazen Borrower // Petty Theft",
    ] {
        t.hand(P0, name);
    }
    for name in ["Think Twice", "Unearth", "Akroma, Angel of Fury"] {
        t.graveyard(P0, name);
    }
    t.exile(P0, "Lightning Bolt");
    t.command(P0, "Lurrus of the Dream-Den");
    // A spell on the stack (its card's object in the hand is gone).
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    assert_eq!(t.stack_len(), 1);
    t.g.recompute();

    let n = t.g.objects.len() as u32;
    let methods = [
        CastMethod::Normal,
        CastMethod::Free,
        CastMethod::Keyword(KeywordKind::Flashback),
        CastMethod::Keyword(KeywordKind::Foretell),
        CastMethod::FaceDown(KeywordKind::Morph),
        CastMethod::Alternative(0),
        CastMethod::Alternative(u64::MAX),
        CastMethod::Half(0),
        CastMethod::Half(1),
        CastMethod::Half(2),
        CastMethod::Half(u8::MAX),
    ];
    let actions_naming = |g: &mtg_engine::Game, o: ObjectId| -> Vec<Action> {
        let mut uids: Vec<u64> = vec![0, u64::MAX];
        if let Some(x) = g.try_obj(o) {
            uids.extend(x.chars.abilities.iter().map(|a| a.uid));
        }
        let mut v = vec![Action::PlayLand { card: o }];
        v.extend(methods.iter().map(|m| Action::Cast {
            card: o,
            method: m.clone(),
        }));
        for u in &uids {
            v.push(Action::Activate {
                source: o,
                ability: *u,
            });
            v.push(Action::Special(SpecialAction::Static {
                source: o,
                ability: *u,
            }));
        }
        v.extend(
            [
                SpecialAction::TurnFaceUp { obj: o },
                SpecialAction::Suspend { card: o },
                SpecialAction::Foretell { card: o },
                SpecialAction::Plot { card: o },
                SpecialAction::CompanionToHand { card: o },
                SpecialAction::Other {
                    name: "turn face up".into(),
                    obj: Some(o),
                },
            ]
            .map(Action::Special),
        );
        v
    };
    let mut panicked = Vec::new();
    let mut taken = 0;
    for i in 0..n + 2 {
        let o = ObjectId(i);
        for a in actions_naming(&t.g, o) {
            for p in [P0, P1] {
                let mut g = t.g.clone();
                match catch_unwind(AssertUnwindSafe(|| g.perform_action(p, a.clone()))) {
                    Ok(Ok(())) => {
                        assert!(i < n, "{a:?} by {p:?} was taken");
                        taken += 1;
                    }
                    Ok(Err(_)) => {}
                    Err(_) => panicked.push(format!("{a:?} by {p:?}")),
                }
            }
        }
    }
    for a in [
        Action::Special(SpecialAction::Offer { id: 0 }),
        Action::Special(SpecialAction::Offer { id: u32::MAX }),
        Action::Special(SpecialAction::RollPlanarDie),
        Action::Special(SpecialAction::Other {
            name: String::new(),
            obj: None,
        }),
    ] {
        let mut g = t.g.clone();
        if catch_unwind(AssertUnwindSafe(|| g.perform_action(P0, a.clone()))).is_err() {
            panicked.push(format!("{a:?}"));
        }
    }
    // A player the game never had takes no action.
    for a in [Action::Pass, Action::Concede] {
        let mut g = t.g.clone();
        let r = catch_unwind(AssertUnwindSafe(|| {
            g.perform_action(PlayerId(2), a.clone())
        }));
        assert!(
            matches!(r, Ok(Err(_))),
            "{a:?} by a player the game never had"
        );
    }
    assert!(panicked.is_empty(), "panicked: {panicked:#?}");
    // Not vacuous: some of them are legal (casting Fire // Ice, activating abilities...).
    assert!(taken > 5, "{taken} taken");
}

/// The public calls below `perform_action` that take an action (`Game::play_land`,
/// `Game::cast_spell`, `Game::activate_ability`) refuse an object the game never had, an
/// object that has left its zone (CR 400.7: the card is a new object) and a player not in
/// the game, as `perform_action` does, rather than panicking (item ci-2); with a live
/// object and a player in the game they still act.
#[test]
fn the_public_action_calls_refuse_objects_and_players_that_dont_exist() {
    use mtg_engine::object::CastMethod;
    use mtg_engine::testing::*;
    use mtg_engine::turn::Step;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    mtg_engine::cr!("400.7");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 2);
    t.lands(P0, "Forest", 2);
    let pyromancer = t.battlefield(P0, "Prodigal Pyromancer");
    let doomed = t.battlefield(P1, "Grizzly Bears");
    let bears = t.hand(P0, "Grizzly Bears");
    let forest = t.hand(P0, "Forest");
    // A spell cast (its card's object in the hand is gone) and a creature destroyed (its
    // object on the battlefield is gone).
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    t.g.destroy(doomed, None);
    t.settle();
    assert!(!t.g.is_live(bolt) && !t.g.is_live(doomed));
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let n = t.g.objects.len() as u32;
    let uid = t.g.obj(pyromancer).chars.abilities[0].uid;
    let doomed_uid = t.g.obj(doomed).chars.abilities.first().map_or(0, |a| a.uid);

    // Each call, by each player (P2 and P255 aren't in the game) on each object, on a copy
    // of the game: Ok(true) taken, Ok(false) refused, Err a panic.
    let attempt = |p: PlayerId, o: ObjectId, u: u64| -> [Result<bool, ()>; 3] {
        let run = |f: &mut dyn FnMut(&mut mtg_engine::Game) -> bool| {
            let mut g = t.g.clone();
            catch_unwind(AssertUnwindSafe(|| f(&mut g))).map_err(|_| ())
        };
        [
            run(&mut |g| g.play_land(p, o).is_ok()),
            run(&mut |g| g.cast_spell(p, o, CastMethod::Normal).is_ok()),
            run(&mut |g| g.activate_ability(p, o, u).is_ok()),
        ]
    };
    let gone = [
        (bolt, 0),
        (doomed, doomed_uid),
        (ObjectId(n), uid),
        (ObjectId(n + 1), 0),
        (ObjectId(u32::MAX), u64::MAX),
    ];
    for (o, u) in gone {
        for p in [P0, P1, PlayerId(2), PlayerId(255)] {
            assert_eq!(attempt(p, o, u), [Ok(false); 3], "{o:?} by {p:?}");
        }
    }
    for (o, u) in [(pyromancer, uid), (bears, 0), (forest, 0)] {
        for p in [PlayerId(2), PlayerId(255)] {
            assert_eq!(attempt(p, o, u), [Ok(false); 3], "{o:?} by {p:?}");
        }
    }
    // Live objects named by a player in the game: taken.
    assert_eq!(attempt(P0, forest, 0)[0], Ok(true));
    assert_eq!(attempt(P0, bears, 0)[1], Ok(true));
    assert_eq!(attempt(P0, pyromancer, uid)[2], Ok(true));
}

/// `keyword_impls::perform_special_action` (public; `perform_action` checks its action
/// first) refuses a special action naming an object the game never had or one that has
/// left its zone (CR 400.7), or taken by a player not in the game, with the same Illegal
/// result as `play_land`, `cast_spell` and `activate_ability`, rather than panicking (item
/// coverage-fuzz-2; ci-2 found it). The other public calls that take a player's action or
/// set up a player (`take_action`, `pass_priority`, `legal_actions`,
/// `activatable_abilities`, `designate_commander`, `add_to_sideboard`) do nothing for a
/// player not in the game. A live object named by a player in the game still acts.
#[test]
fn special_actions_and_the_other_public_calls_refuse_what_doesnt_exist() {
    use mtg_engine::decision::SpecialAction;
    use mtg_engine::keyword_impls::perform_special_action;
    use mtg_engine::object::CastMethod;
    use mtg_engine::testing::*;
    use mtg_engine::turn::Step;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    mtg_engine::cr!("400.7", "116.2h", "702.143a");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 3);
    let foretold = t.hand(P0, "Saw It Coming");
    let doomed = t.battlefield(P1, "Grizzly Bears");
    let bolt = t.hand(P0, "Lightning Bolt");
    t.lands(P0, "Mountain", 1);
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    t.g.destroy(doomed, None);
    t.settle();
    assert!(!t.g.is_live(bolt) && !t.g.is_live(doomed));
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    let n = t.g.objects.len() as u32;
    let kinds = |o: ObjectId| {
        vec![
            SpecialAction::TurnFaceUp { obj: o },
            SpecialAction::Suspend { card: o },
            SpecialAction::Foretell { card: o },
            SpecialAction::Plot { card: o },
            SpecialAction::CompanionToHand { card: o },
            SpecialAction::Static {
                source: o,
                ability: 0,
            },
            SpecialAction::Other {
                name: format!("{}0", mtg_engine::rooms::UNLOCK_ACTION),
                obj: Some(o),
            },
        ]
    };
    // On a copy of the game: Ok(true) taken, Ok(false) refused, Err a panic.
    let run = |f: &mut dyn FnMut(&mut mtg_engine::Game) -> bool| {
        let mut g = t.g.clone();
        catch_unwind(AssertUnwindSafe(|| f(&mut g))).map_err(|_| ())
    };
    let absent = [PlayerId(2), PlayerId(255)];
    for o in [
        bolt,
        doomed,
        ObjectId(n),
        ObjectId(n + 1),
        ObjectId(u32::MAX),
    ] {
        for p in [P0, P1, PlayerId(2), PlayerId(255)] {
            for sa in kinds(o) {
                let r = run(&mut |g| perform_special_action(g, p, sa.clone()).is_ok());
                assert_eq!(r, Ok(false), "{sa:?} by {p:?}");
            }
        }
    }
    for p in absent {
        for sa in kinds(foretold)
            .into_iter()
            .chain([SpecialAction::Offer { id: 0 }, SpecialAction::RollPlanarDie])
        {
            let r = run(&mut |g| perform_special_action(g, p, sa.clone()).is_ok());
            assert_eq!(r, Ok(false), "{sa:?} by {p:?}");
        }
        // The other calls: no panic, and nothing done.
        let before = format!("{:?}", (t.g.turn.priority, t.g.turn.passes));
        for action in [
            Action::Pass,
            Action::Concede,
            Action::PlayLand { card: foretold },
            Action::Cast {
                card: foretold,
                method: CastMethod::Normal,
            },
            Action::Special(SpecialAction::Foretell { card: foretold }),
        ] {
            let r = run(&mut |g| {
                g.take_action(p, action.clone());
                format!("{:?}", (g.turn.priority, g.turn.passes)) == before
                    && g.players.iter().all(|pl| !pl.has_lost)
                    && g.is_live(foretold)
            });
            assert_eq!(r, Ok(true), "take_action {action:?} by {p:?}");
        }
        let r = run(&mut |g| {
            g.pass_priority(p);
            format!("{:?}", (g.turn.priority, g.turn.passes)) == before
        });
        assert_eq!(r, Ok(true), "pass_priority by {p:?}");
        assert_eq!(run(&mut |g| g.legal_actions(p).is_empty()), Ok(true));
        assert_eq!(
            run(&mut |g| mtg_engine::keyword_impls::special_actions(g, p).is_empty()),
            Ok(true)
        );
        assert_eq!(
            run(&mut |g| g.activatable_abilities(p).is_empty()),
            Ok(true)
        );
        assert_eq!(
            run(&mut |g| !g.designate_commander(p, "Saw It Coming")),
            Ok(true)
        );
        assert_eq!(
            run(&mut |g| g
                .add_to_sideboard(p, vec![mtg_engine::card::card("Lightning Bolt")])
                .is_empty()),
            Ok(true)
        );
    }
    // A live card foretold by its owner: taken (CR 702.143a: a special action, paying {2}).
    let r = run(&mut |g| {
        perform_special_action(g, P0, SpecialAction::Foretell { card: foretold }).is_ok()
    });
    assert_eq!(r, Ok(true));
}

/// The casting queries a caller outside `Game::ask` can name anything in (`cast_options`,
/// `can_begin_cast`, `permitted_cards`): what doesn't exist gets nothing, as the action
/// calls refuse it (`check_actor_and_object`), rather than a panic; what exists is
/// answered as before.
#[test]
fn casting_queries_refuse_what_doesnt_exist() {
    use mtg_engine::testing::*;
    use mtg_engine::turn::Step;
    use std::panic::{catch_unwind, AssertUnwindSafe};
    mtg_engine::cr!("400.7");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 2);
    let bolt = t.hand(P0, "Lightning Bolt");
    let shock = t.hand(P0, "Shock");
    // A permission to play the top card of one's library (CR 601.3).
    t.battlefield(P0, "Future Sight");
    let top = t.library_top(P0, "Grizzly Bears");
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert!(!t.g.is_live(bolt));
    t.g.turn.priority = Some(P0);
    t.g.recompute();
    // A live card in its owner's hand: a way to cast it, which can begin.
    let ways = t.g.cast_options(P0, shock);
    assert!(!ways.is_empty());
    assert!(ways.iter().any(|w| t.g.can_begin_cast(P0, shock, w)));
    let way = ways[0].clone();
    let n = t.g.objects.len() as u32;
    let g = &t.g;
    let ask = |f: &dyn Fn() -> bool| catch_unwind(AssertUnwindSafe(f)).map_err(|_| ());
    for o in [bolt, ObjectId(n), ObjectId(n + 1), ObjectId(u32::MAX)] {
        for p in [P0, P1, PlayerId(2), PlayerId(255)] {
            assert_eq!(
                ask(&|| g.cast_options(p, o).is_empty()),
                Ok(true),
                "{o:?} {p:?}"
            );
            assert_eq!(
                ask(&|| !g.can_begin_cast(p, o, &way)),
                Ok(true),
                "{o:?} {p:?}"
            );
        }
    }
    assert_eq!(g.permitted_cards(P0), vec![top]);
    assert!(g.permitted_cards(P1).is_empty());
    // The permission as though it were for any player, or for opponents: the queries
    // about a player the game doesn't have still get nothing.
    let mut any = t.g.clone();
    any.statics.play_permissions[0].2.who = mtg_engine::ability::PlayerRel::Any;
    let mut opponents = t.g.clone();
    opponents.statics.play_permissions[0].2.who = mtg_engine::ability::PlayerRel::Opponent;
    assert_eq!(any.permitted_cards(P1), opponents.permitted_cards(P1));
    assert_eq!(any.permitted_cards(P1).len(), 1);
    for p in [PlayerId(2), PlayerId(255)] {
        assert_eq!(ask(&|| g.cast_options(p, shock).is_empty()), Ok(true));
        assert_eq!(ask(&|| !g.can_begin_cast(p, shock, &way)), Ok(true));
        for g in [g, &any, &opponents] {
            assert_eq!(ask(&|| g.permitted_cards(p).is_empty()), Ok(true), "{p:?}");
        }
    }
}
