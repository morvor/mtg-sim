//! The API boundary: bad input to `mtg_api` (answers, decklists, game setups, agent
//! processes, transcripts) is reported as an error, never a panic or a hang. Each test
//! feeds one class of bad input; most of them panicked, hung or failed silently before
//! they were handled (the test's comment says how), the others pin behaviour that was
//! already right.

mod common;

use mtg_api::agent::{Closed, ProtocolAgent, ProtocolOptions, Transport};
use mtg_api::decks::{parse_decklist, DeckError, MAX_CARDS, MAX_COPIES};
use mtg_api::replay::{random_answer, replay, Transcript};
use mtg_api::request::{AnswerSpec, OptionView, PresentOptions};
use mtg_api::session::{Seat, Session, SessionError};
use mtg_api::{prepare, ChildTransport, JsonAnswer, Request};
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::time::{Duration, Instant};

fn any_cards() -> ProtocolOptions {
    ProtocolOptions {
        min_card_tier: mtg_engine::card_tiers::Tier::Compiled,
        ..Default::default()
    }
}

fn two_decks() -> Vec<Vec<std::sync::Arc<CardDef>>> {
    vec![common::simple_deck(), common::simple_deck()]
}

fn start(
    config: GameConfig,
    decks: Vec<Vec<std::sync::Arc<CardDef>>>,
    seats: usize,
) -> Result<Session, DeckError> {
    Session::start(
        config,
        decks,
        (0..seats).map(|_| Seat::External).collect(),
        any_cards(),
    )
}

// --- Answers -------------------------------------------------------------------------

/// Malformed, truncated and mistyped JSON lines are parse errors (the decision is asked
/// again), whatever their shape.
#[test]
fn malformed_answer_json_is_an_error() {
    let deep = "[".repeat(100_000);
    let lines = [
        "",
        "   ",
        "null",
        "\"index\"",
        "42",
        "{",
        r#"{"index": "#,
        r#"{"index": 1"#,
        r#"{"index": "0"}"#,
        r#"{"index": -1}"#,
        r#"{"index": 1.5}"#,
        r#"{"index": 1e400}"#,
        r#"{"index": 18446744073709551616}"#,
        r#"{"number": 9223372036854775808}"#,
        r#"{"indices": [0, "1"]}"#,
        r#"{"split": [[0]]}"#,
        r#"{"split": [[0], [1], [2]]}"#,
        r#"{"bool": "yes"}"#,
        r#"{"version": -1, "index": 0}"#,
        r#"{"indx": 0}"#,
        "\u{0}\u{1}\u{2}",
        &deep,
    ];
    for l in lines {
        assert!(JsonAnswer::parse(l).is_err(), "{l:.40}");
    }
}

/// An answer is a JSON object. A JSON array was read as the answer's fields in the order
/// of the Rust struct's declaration (`[null, null, null, 0]` was `{"index": 0}` until
/// the `version` field was added before `index`, after which it was a version 0): an
/// undocumented form whose meaning moved with the struct.
#[test]
fn json_arrays_are_not_answers() {
    for l in [
        "[]",
        "[null, null, null, 0]",
        "[null, null, 0]",
        " [0] ",
        "[[0], [1]]",
    ] {
        let e = JsonAnswer::parse(l).unwrap_err();
        assert!(e.contains("JSON object"), "{l}: {e}");
    }
    assert_eq!(
        JsonAnswer::parse(" {\"index\": 0} "),
        Ok(JsonAnswer::index(0))
    );
}

fn divide_decision(recipients: Vec<Entity>) -> Decision {
    Decision::Divide {
        source: ObjectId(0),
        total: 3,
        recipients,
        min_each: 1,
    }
}

/// Numbers whose sum overflows an i64 are rejected (they panicked in the sum, in debug
/// builds, and wrapped around to a "valid" total in release builds).
#[test]
fn overflowing_numbers_in_divide_answers_are_rejected() {
    let t = TestGame::new(3);
    let d = divide_decision(vec![Entity::Player(P0), Entity::Player(P1)]);
    let p = prepare(&t.g, P0, P0, &d, 1, &PresentOptions::default());
    for v in [vec![i64::MAX, i64::MAX], vec![i64::MAX, 2]] {
        let e = p
            .convert(&t.g, &JsonAnswer::numbers(v.clone()))
            .unwrap_err();
        assert!(e.contains("add up"), "{v:?}: {e}");
    }
    assert_eq!(
        p.convert(&t.g, &JsonAnswer::numbers(vec![2, 1])),
        Ok(Answer::Numbers(vec![2, 1]))
    );
    // Each at least 1, and wrapping around to exactly 3 (2^64 + 3): a release build
    // accepted it as a division of 3.
    let d = divide_decision(vec![
        Entity::Player(P0),
        Entity::Player(P1),
        Entity::Player(PlayerId(2)),
    ]);
    let p = prepare(&t.g, P0, P0, &d, 1, &PresentOptions::default());
    let v = vec![i64::MAX, i64::MAX, 5];
    assert_eq!(v.iter().fold(0i64, |a, x| a.wrapping_add(*x)), 3);
    let e = p.convert(&t.g, &JsonAnswer::numbers(v)).unwrap_err();
    assert!(e.contains("add up"), "{e}");
}

#[test]
fn overflowing_numbers_in_combat_damage_answers_are_rejected() {
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    let d = Decision::AssignCombatDamage {
        creature: wurm,
        amount: 6,
        recipients: vec![Entity::Object(a), Entity::Object(b)],
        lethal: vec![3, 2],
        trample: false,
        lethal_counting_later: None,
    };
    let p = prepare(&t.g, P0, P0, &d, 1, &PresentOptions::default());
    for v in [vec![i64::MAX, 1], vec![i64::MAX, i64::MAX]] {
        let e = p
            .convert(&t.g, &JsonAnswer::numbers(v.clone()))
            .unwrap_err();
        assert!(e.contains("add up"), "{v:?}: {e}");
    }
    assert!(p.convert(&t.g, &JsonAnswer::numbers(vec![4, 2])).is_ok());
}

/// Out-of-range indices, empty and oversized index lists, and answers of the wrong shape
/// are errors for every answer type.
#[test]
fn out_of_range_and_misshapen_answers_are_errors() {
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Hill Giant");
    let b = t.battlefield(P1, "Grizzly Bears");
    let decisions = [
        Decision::ChooseEntities {
            source: None,
            prompt: "Choose".into(),
            candidates: vec![Entity::Object(a), Entity::Object(b)],
            min: 1,
            max: 1,
        },
        Decision::Order {
            prompt: "Order".into(),
            items: vec!["x".into(), "y".into()],
        },
        Decision::Scry { cards: vec![a, b] },
        Decision::ChooseOption {
            source: None,
            prompt: "Pick".into(),
            options: vec!["one".into(), "two".into()],
        },
        Decision::ChooseNumber {
            source: None,
            prompt: "Number".into(),
            min: 0,
            max: 3,
        },
        Decision::YesNo {
            source: None,
            prompt: "Yes?".into(),
        },
    ];
    let bad = [
        JsonAnswer::index(usize::MAX),
        JsonAnswer::indices(vec![usize::MAX]),
        JsonAnswer::indices(vec![0; 10_000]),
        JsonAnswer::indices(vec![]),
        JsonAnswer::number(i64::MIN),
        JsonAnswer::number(i64::MAX),
        JsonAnswer::numbers(vec![i64::MIN; 3]),
        JsonAnswer::split(vec![usize::MAX], vec![]),
        JsonAnswer::split(vec![0, 0], vec![1]),
        JsonAnswer::text(""),
        JsonAnswer::text("\u{0}"),
        JsonAnswer::default(),
    ];
    for d in &decisions {
        let p = prepare(&t.g, P0, P0, d, 1, &PresentOptions::default());
        for ans in &bad {
            assert!(
                p.convert(&t.g, ans).is_err(),
                "{:?} accepted {ans:?}",
                p.request.kind
            );
        }
    }
}

/// An answer may carry the protocol `version` it's written for; a version the engine
/// doesn't speak is an error naming the engine's version, not a panic or a silent
/// misreading.
#[test]
fn answers_with_an_unsupported_version_are_rejected() {
    let t = TestGame::new(2);
    let d = Decision::YesNo {
        source: None,
        prompt: "Yes?".into(),
    };
    let p = prepare(&t.g, P0, P0, &d, 1, &PresentOptions::default());
    let ok = JsonAnswer::parse(r#"{"version": 1, "bool": true}"#).unwrap();
    assert_eq!(p.convert(&t.g, &ok), Ok(Answer::Bool(true)));
    for v in [0, 2, u32::MAX] {
        let a = JsonAnswer::parse(&format!(r#"{{"version": {v}, "bool": true}}"#)).unwrap();
        let e = p.convert(&t.g, &a).unwrap_err();
        assert!(e.contains("version 1"), "{e}");
    }
}

/// `prepare` and `observe` for a seat the game doesn't have.
#[test]
fn requests_for_a_seat_outside_the_game_dont_panic() {
    let t = TestGame::new(2);
    let d = Decision::YesNo {
        source: None,
        prompt: "Yes?".into(),
    };
    let p = prepare(
        &t.g,
        PlayerId(9),
        PlayerId(9),
        &d,
        1,
        &PresentOptions::default(),
    );
    assert_eq!(p.request.seat, 9);
    let o = mtg_api::observe(&t.g, Some(PlayerId(200)));
    assert_eq!(o.players.len(), 2);
}

/// `random_answer` (a public helper) on requests no engine sends: nothing to divide
/// among, an unbounded number from the largest minimum.
#[test]
fn random_answers_to_degenerate_requests_dont_panic() {
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    let mut req = Request {
        answer: AnswerSpec::Divide {
            total: 5,
            min_each: 1,
        },
        ..Default::default()
    };
    let _ = random_answer(&req, &mut rng);
    req.answer = AnswerSpec::Number {
        min: i64::MAX,
        max: None,
    };
    assert_eq!(random_answer(&req, &mut rng).number, Some(i64::MAX));
    req.answer = AnswerSpec::AssignDamage {
        total: 3,
        trample: true,
    };
    let _ = random_answer(&req, &mut rng);
    // Any number of picks with repeats, each costing all of the budget: the picks were
    // collected into a vector of up to four billion entries (aborting the process), and
    // the costs summed past u32::MAX (a panic).
    req.options = (0..2)
        .map(|i| OptionView {
            index: i,
            cost: Some(u32::MAX),
            ..Default::default()
        })
        .collect();
    for min in [0, u32::MAX] {
        req.answer = AnswerSpec::ChooseMany {
            min,
            max: u32::MAX,
            distinct: false,
            budget: Some(u32::MAX),
            combinations: None,
        };
        let a = random_answer(&req, &mut rng);
        assert!(a.indices.unwrap().len() <= 1, "one pick spends the budget");
        req.answer = AnswerSpec::ChooseMany {
            min,
            max: u32::MAX,
            distinct: false,
            budget: None,
            combinations: None,
        };
        let a = random_answer(&req, &mut rng);
        assert!(a.indices.unwrap().len() <= 4096);
    }
}

// --- Decklists and game setups -------------------------------------------------------

/// A card count too large to hold (or to parse) is an error; it panicked with "capacity
/// overflow", or ran the process out of memory.
#[test]
fn huge_card_counts_in_decklists_are_errors() {
    for line in [
        "18446744073709551615 Forest",
        "99999999999999999999999 Forest",
        &format!("{} Forest", MAX_COPIES + 1),
        "1000000000x Forest",
    ] {
        assert!(
            matches!(
                parse_decklist(line),
                Err(DeckError::BadCount { line: 1, .. })
            ),
            "{line}"
        );
    }
    assert_eq!(parse_decklist("4x Forest").unwrap().main.len(), 4);
    // Many lines of the most copies each: no more than MAX_CARDS in all (sideboard
    // included), whichever line passes it.
    let many = format!("{MAX_COPIES} Forest\n").repeat(1000);
    assert_eq!(
        parse_decklist(&many).err(),
        Some(DeckError::TooManyCards {
            line: MAX_CARDS / MAX_COPIES + 1
        })
    );
    let side = format!("{} Forest\nSideboard\n1 Island\n", MAX_CARDS);
    assert!(matches!(
        parse_decklist(&side),
        Err(DeckError::TooManyCards { line: 3 })
    ));
    assert_eq!(
        parse_decklist(&format!("{} Forest\n", MAX_CARDS))
            .unwrap()
            .main
            .len(),
        MAX_CARDS
    );
    assert!(parse_decklist("0 Forest").unwrap().main.is_empty());
    assert!(matches!(
        parse_decklist("4 No Such Card Anywhere"),
        Err(DeckError::UnknownCard { line: 1, .. })
    ));
    // Empty and comment-only decklists are empty decks.
    assert!(parse_decklist("").unwrap().main.is_empty());
    assert!(parse_decklist("# nothing\n// here\n")
        .unwrap()
        .main
        .is_empty());
}

/// No decks: the game thread panicked ("a game needs at least one player") and the
/// session ended silently.
#[test]
fn a_session_without_decks_is_an_error() {
    let e = start(GameConfig::default(), vec![], 0).err().unwrap();
    assert!(matches!(e, DeckError::Setup(_)), "{e}");
}

/// Seats and decks must pair up (extra seats were ignored and missing ones played
/// passively, without a word).
#[test]
fn a_session_needs_one_seat_per_deck() {
    for seats in [0, 1, 3] {
        let e = start(GameConfig::default(), two_decks(), seats)
            .err()
            .unwrap();
        assert!(matches!(e, DeckError::Setup(_)), "{seats}: {e}");
    }
}

/// A starting player or first-turn chooser the game doesn't have.
#[test]
fn a_session_with_an_absent_starting_player_is_an_error() {
    for config in [
        GameConfig {
            starting_player: Some(PlayerId(5)),
            ..Default::default()
        },
        GameConfig {
            first_turn_chooser: Some(PlayerId(2)),
            ..Default::default()
        },
    ] {
        let e = start(config, two_decks(), 2).err().unwrap();
        assert!(matches!(e, DeckError::Setup(_)), "{e}");
    }
}

/// Empty decks are a legal (if short) game: each player loses on their first draw.
#[test]
fn a_session_with_empty_decks_ends() {
    let mut s = start(
        GameConfig {
            seed: 1,
            ..Default::default()
        },
        vec![vec![], vec![]],
        2,
    )
    .unwrap();
    let mut n = 0;
    while let Some(r) = s.next() {
        s.answer(PlayerId(r.seat), JsonAnswer::default_choice())
            .unwrap();
        n += 1;
        assert!(n < 1000);
    }
    assert!(s.result().is_some());
    assert_eq!(s.failure(), None);
}

/// Replaying with no decks returned no divergence after panicking in `Game::new`.
#[test]
fn replaying_without_decks_is_an_error() {
    let (turns, d) = replay(
        GameConfig::default(),
        vec![],
        &Transcript::parse(">0 {}\n<0 {}\n"),
        any_cards(),
    );
    assert_eq!(turns, 0);
    assert!(d[0].contains("invalid game setup"), "{d:?}");
}

/// The hidden-information checks (`mtg-sim --properties --property hidden`) with no
/// decks, or a starting player outside the game: `Game::new` panicked ("a game needs at
/// least one player"), as did the turn order.
#[test]
fn hidden_information_checks_of_bad_setups_are_errors() {
    let e = mtg_api::hidden::check_game(GameConfig::default(), vec![], 1, 1).unwrap_err();
    assert!(e.contains("invalid game setup"), "{e}");
    let e = mtg_api::hidden::check_start(&GameConfig::default(), &[], 1).unwrap_err();
    assert!(e.contains("invalid game setup"), "{e}");
    let late = GameConfig {
        starting_player: Some(PlayerId(7)),
        ..Default::default()
    };
    let e = mtg_api::hidden::check_game(late.clone(), two_decks(), 1, 1).unwrap_err();
    assert!(e.contains("starting_player"), "{e}");
    let e = mtg_api::hidden::check_start(&late, &two_decks(), 1).unwrap_err();
    assert!(e.contains("starting_player"), "{e}");
}

/// Garbage transcripts parse to what they can.
#[test]
fn garbage_transcripts_parse() {
    let t = Transcript::parse(">\n<\n>x y\n>999 {}\n<0\n>0 {\"a\":1}\n<0 not json\n\u{1F600}\n");
    assert_eq!(t.seats[&0].exchanges.len(), 1);
}

// --- The session's answer protocol ---------------------------------------------------

/// Answering when nothing is pending, twice, for a seat that doesn't exist, or after the
/// game: each an error, the game unharmed.
#[test]
fn session_answers_out_of_turn_are_errors() {
    let mut s = start(
        GameConfig {
            seed: 4,
            max_turns: 3,
            ..Default::default()
        },
        two_decks(),
        2,
    )
    .unwrap();
    assert_eq!(
        s.answer(P0, JsonAnswer::index(0)),
        Err(SessionError::NothingPending)
    );
    let r = s.next().unwrap();
    let seat = PlayerId(r.seat);
    assert!(matches!(
        s.answer(PlayerId(250), JsonAnswer::index(0)),
        Err(SessionError::WrongSeat { .. })
    ));
    s.answer(seat, JsonAnswer::default_choice()).unwrap();
    assert_eq!(
        s.answer(seat, JsonAnswer::default_choice()),
        Err(SessionError::NothingPending)
    );
    while let Some(r) = s.next() {
        s.answer(PlayerId(r.seat), JsonAnswer::default_choice())
            .unwrap();
    }
    assert_eq!(
        s.answer(seat, JsonAnswer::index(0)),
        Err(SessionError::GameOver)
    );
    assert_eq!(s.answer_json(seat, "\u{FFFD}"), Err(SessionError::GameOver));
}

/// An engine failure in the game thread ends the session with the reason instead of
/// passing for a game that ended without a result.
#[test]
fn an_engine_failure_is_reported_by_the_session() {
    let mut s = Session::start_with(
        GameConfig::default(),
        two_decks(),
        vec![Seat::External, Seat::External],
        any_cards(),
        |_| panic!("deliberate failure in setup"),
    )
    .unwrap();
    assert!(s.next().is_none());
    assert!(s.is_over());
    assert!(s.result().is_none());
    let f = s.failure().unwrap();
    assert!(f.contains("deliberate failure"), "{f}");
    assert_eq!(
        s.answer(P0, JsonAnswer::index(0)),
        Err(SessionError::GameOver)
    );
}

// --- Agent processes -----------------------------------------------------------------

fn sh(script: &str) -> ChildTransport {
    let mut c = std::process::Command::new("sh");
    c.arg("-c").arg(script);
    ChildTransport::spawn_command(&mut c, P0).unwrap()
}

fn priority(t: &mut TestGame) -> Decision {
    Decision::Priority {
        actions: t.g.legal_actions(P0),
    }
}

/// Asks one priority decision of an agent process.
fn ask(script: &str, timeout: Option<Duration>) -> (Answer, ProtocolAgent<ChildTransport>) {
    let mut t = TestGame::new(2);
    let conn = sh(script);
    conn.set_timeout(timeout);
    let mut agent = ProtocolAgent::new(
        P0,
        conn,
        ProtocolOptions {
            max_retries: 2,
            ..Default::default()
        },
    );
    let d = priority(&mut t);
    let a = agent.decide(&t.g, P0, &d);
    (a, agent)
}

#[test]
fn an_agent_process_that_exits_gets_defaults() {
    if cfg!(windows) {
        return;
    }
    let (a, agent) = ask("exit 0", None);
    assert_eq!(a, Answer::Default);
    assert!(agent.closed().is_some());
}

/// Garbage lines are invalid answers; the agent is asked again until its retries run out.
#[test]
fn an_agent_process_writing_garbage_gets_errors_then_defaults() {
    if cfg!(windows) {
        return;
    }
    let (a, agent) = ask("while read l; do echo 'garbage {'; done", None);
    assert_eq!(a, Answer::Default);
    assert_eq!(agent.stats.invalid_answers, 3);
    assert!(agent.closed().is_none());
}

/// A line that isn't UTF-8 closed the connection ("stream did not contain valid
/// UTF-8"); it's an invalid answer like any other, and the next line is read.
#[test]
fn a_non_utf8_answer_line_is_an_invalid_answer() {
    if cfg!(windows) {
        return;
    }
    let (a, agent) = ask(
        r#"read l; printf '\377\376\n'; read l; echo '{"index": 0}'; cat >/dev/null"#,
        None,
    );
    assert_eq!(a, Answer::Action(Action::Pass));
    assert_eq!(agent.stats.invalid_answers, 1);
    assert!(agent.closed().is_none());
}

/// An agent that never answers blocked the game forever; with a timeout it's stopped and
/// the engine plays the seat's defaults.
#[test]
fn an_agent_process_that_never_answers_times_out() {
    if cfg!(windows) {
        return;
    }
    let start = Instant::now();
    // `exec`: the shell becomes `sleep`, so stopping the agent stops `sleep` (a `sleep`
    // the shell forked would outlive it, holding this process's stderr for 30 s).
    let (a, agent) = ask("exec sleep 30", Some(Duration::from_millis(300)));
    assert_eq!(a, Answer::Default);
    let c: &Closed = agent.closed().unwrap();
    assert!(c.0.contains("didn't answer"), "{c:?}");
    assert!(start.elapsed() < Duration::from_secs(10));
}

/// An endless line (no newline) grew without bound; a line longer than the limit is cut
/// off there and rejected as an invalid answer, even a valid answer padded with JSON
/// whitespace, and the next line is read. The default limit (16 MiB) takes that answer.
#[test]
fn an_overlong_answer_line_is_rejected() {
    if cfg!(windows) {
        return;
    }
    // `{"index": 0}` with 5,000 spaces inside, then a short answer.
    let script = r#"read l; printf '{"index":'; head -c 5000 /dev/zero | tr '\0' ' '; echo '0}'; read l; echo '{"index": 0}'; exec cat >/dev/null"#;
    for (limit, invalid) in [(Some(1000), 1), (None, 0)] {
        let mut t = TestGame::new(2);
        let mut c = std::process::Command::new("sh");
        c.arg("-c").arg(script);
        let conn = match limit {
            Some(n) => ChildTransport::spawn_command_with(&mut c, P0, n),
            None => ChildTransport::spawn_command(&mut c, P0),
        }
        .unwrap();
        let mut agent = ProtocolAgent::new(P0, conn, ProtocolOptions::default());
        let d = priority(&mut t);
        let a = agent.decide(&t.g, P0, &d);
        assert_eq!(a, Answer::Action(Action::Pass));
        assert_eq!(agent.stats.invalid_answers, invalid, "limit {limit:?}");
    }
}

/// A transport that has closed is never asked again (every later decision is the
/// engine's default), and a closed transport's game-over message isn't sent.
#[test]
fn a_closed_agent_is_not_asked_again() {
    struct Gone(u32);
    impl Transport for Gone {
        fn ask(&mut self, _: &Request) -> Result<Result<JsonAnswer, String>, Closed> {
            self.0 += 1;
            Err(Closed("gone".into()))
        }
    }
    let mut t = TestGame::new(2);
    let mut agent = ProtocolAgent::new(P0, Gone(0), ProtocolOptions::default());
    let d = priority(&mut t);
    for _ in 0..3 {
        assert_eq!(agent.decide(&t.g, P0, &d), Answer::Default);
    }
    assert_eq!(agent.transport.0, 1);
    agent.game_over(&t.g);
}
