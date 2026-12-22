//! The game target: decks and every decision's answer from the bytes.
//!
//! Input: a header byte (the number of players, which property to check), a 4-byte seed,
//! each player's deck ([`crate::decks::deck`]), then the agents' choices: the agent of
//! deck `i` reads every `n`th byte from byte `i` of the rest
//! ([`mtg_engine::properties::ByteChoices`]); when its bytes run out it answers with the
//! engine's defaults.
//!
//! The agents are the property checks' agents ([`mtg_engine::properties::PropertyAgent`]),
//! choosing by seat-independent keys; they also try actions that aren't legal at priority
//! and give malformed answers (out of range, the wrong kind, things that aren't options,
//! [`mtg_engine::decision::Answer::Default`]) to any decision, which the engine must
//! replace with its defaults (`Game::ask`).
//!
//! The game is checked as it's played: the simulator's rules checks (`mtg_sim::checks`:
//! no state-based action pending when a player gets priority, consistent zones, up-to-date
//! characteristics, damage only on creatures, life and counters that add up to the
//! events, the stack and mana pools empty as steps end, damage gone as turns begin), and
//! the property the header picks: rollback identity (every reversed action left the game
//! as it was, CR 734.1), checked in that game, or, in a shorter game of the same input,
//! determinism, snapshot equivalence or seat symmetry (`docs/PROPERTIES.md`).
//!
//! A second input format, marked by a first byte [`V2`], widens what the games reach (the
//! first format's inputs, the committed seeds among them, read as before): a header picks
//! the variant (a two-player game, a free-for-all of three or four players, CR 806, or a
//! Commander game of two to four players, with the Brawl option or not, CR 903), decks
//! drawn from cards with rare mechanics ([`crate::decks::rare_pool`]), and a
//! starting board for each player (permanents on the battlefield before the first turn).
//! See [`parse_v2`].

use crate::decks::DeckKind;
use crate::input::Input;
use mtg_engine::decision::Agent;
use mtg_engine::game::{GameConfig, Variant};
use mtg_engine::properties::{self, GameSetup, PropertyAgent, Recording};
use mtg_sim::checks::{self, CheckingAgent, Ledger, Violation};
use std::sync::{Arc, Mutex};

/// Limits of the checked game.
pub const MAX_TURNS: u32 = 8;
pub const MAX_ACTIONS: u64 = 600;
/// The rules checks run before every `CHECK_EVERY`th priority decision (they copy the
/// game, and would take most of the time if run at every one).
pub const CHECK_EVERY: u32 = 4;
/// Limits of the games played for a property (each is played two or three times).
pub const PROPERTY_TURNS: u32 = 4;
pub const PROPERTY_ACTIONS: u64 = 250;

/// The property checked after the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Property {
    Determinism,
    /// After this many units of play.
    Snapshot(u64),
    SeatSymmetry,
    /// Rollback identity, checked in the game itself.
    Rollback,
}

/// What an input asks for.
pub struct GameInput {
    pub setup: GameSetup,
    pub property: Property,
}

/// The first byte of an input of the second format ([`parse_v2`]). No committed seed of
/// the first format starts with it.
pub const V2: u8 = 0xF5;

/// The most permanents a player's starting board can have, by the header's two bits.
pub const BOARD_SIZES: [usize; 4] = [0, 3, 6, 10];

/// Reads a game from `data`: of the second format if it starts with [`V2`].
pub fn parse(data: &[u8]) -> GameInput {
    if data.first() == Some(&V2) {
        return parse_v2(&data[1..]);
    }
    let mut input = Input::new(data);
    let h = input.u8();
    let players = if h % 8 == 7 { 3 } else { 2 };
    let property = match (h >> 3) % 4 {
        0 => Property::Determinism,
        1 => Property::Snapshot((h >> 5) as u64 * 8),
        2 => Property::SeatSymmetry,
        _ => Property::Rollback,
    };
    let seed = input.u32() as u64;
    let decks = (0..players)
        .map(|_| crate::decks::deck(&mut input))
        .collect();
    let mut setup = GameSetup::new(decks, seed);
    setup.max_turns = MAX_TURNS;
    setup.max_actions = MAX_ACTIONS;
    setup.illegal_rate = 0.05;
    setup.invalid_rate = 0.05;
    setup.choice_bytes = Some((Arc::from(input.rest()), false));
    GameInput { setup, property }
}

/// Reads a game of the second format (after the [`V2`] byte):
///
/// * a byte: the property (bits 0–1: determinism, snapshot equivalence, seat symmetry,
///   rollback identity), where the snapshot is taken (bits 2–4, × 8 units of play),
///   rare-mechanics decks (bit 5: [`crate::decks::rare_pool`]), and the most permanents of
///   each starting board (bits 6–7: [`BOARD_SIZES`]);
/// * a byte: the variant (bits 0–1: a two-player game; a free-for-all, CR 806; a
///   Commander game, CR 903; a Commander game with the Brawl option, CR 903.12), the
///   number of players of a multiplayer game (bits 2–3: 3 or 4 in a free-for-all, 2 to 4
///   in Commander), and in a game of more than two, the attack multiple players option
///   (bit 4 switches it from the variant's default, CR 802) and the limited range of
///   influence option (bits 5–6: none, 1 or 2, CR 801);
/// * the 4-byte seed;
/// * each player's deck ([`crate::decks::deck_of`]: a Commander deck starts with its
///   commander), then each player's starting board ([`crate::decks::board`]);
/// * the agents' choices, as in the first format.
pub fn parse_v2(data: &[u8]) -> GameInput {
    let mut input = Input::new(data);
    let h = input.u8();
    let property = match h % 4 {
        0 => Property::Determinism,
        1 => Property::Snapshot(((h >> 2) % 8) as u64 * 8),
        2 => Property::SeatSymmetry,
        _ => Property::Rollback,
    };
    let rare = h & 0x20 != 0;
    let board_max = BOARD_SIZES[(h >> 6) as usize];
    let v = input.u8();
    let more = ((v >> 2) % 4) as usize;
    let (mut config, players, commander) = match v % 4 {
        0 => (GameConfig::default(), 2, None),
        1 => (
            GameConfig {
                variant: Variant::FreeForAll,
                ..GameConfig::default()
            },
            3 + more % 2,
            None,
        ),
        2 => (GameConfig::commander_game(), 2 + more % 3, Some(false)),
        _ => (GameConfig::brawl_game(), 2 + more % 3, Some(true)),
    };
    if players > 2 {
        if v & 0x10 != 0 {
            config.attack_multiple_players = !config.attack_multiple_players;
        }
        config.range_of_influence = match (v >> 5) % 4 {
            1 => Some(1),
            2 => Some(2),
            _ => None,
        };
    }
    let seed = input.u32() as u64;
    let kind = DeckKind { rare, commander };
    let decks: Vec<crate::decks::Deck> = (0..players)
        .map(|_| crate::decks::deck_of(&mut input, kind))
        .collect();
    let boards = decks
        .iter()
        .map(|d| crate::decks::board(&mut input, d, board_max))
        .collect();
    let commanders = decks
        .iter()
        .map(|d| d.commander.iter().cloned().collect())
        .collect();
    let mut setup = GameSetup::new(decks.into_iter().map(|d| d.cards).collect(), seed);
    setup.config = config;
    setup.commanders = commanders;
    setup.boards = boards;
    setup.max_turns = MAX_TURNS;
    setup.max_actions = MAX_ACTIONS;
    setup.illegal_rate = 0.05;
    setup.invalid_rate = 0.05;
    setup.choice_bytes = Some((Arc::from(input.rest()), false));
    GameInput { setup, property }
}

/// The game target.
pub fn game(data: &[u8]) {
    let data = data.to_vec();
    crate::with_big_stack(move || {
        let g = parse(&data);
        if let Err(e) = check(&g) {
            panic!("{e}");
        }
    })
}

/// The cheaper game target, `game_fast`: the same input as [`game`], and the same checked
/// game (the rules checks; rollback identity when the header picks it, since it's checked
/// in that game), without the shorter games played again for the other properties
/// (determinism, snapshots, seat symmetry), which take most of [`game`]'s time. More
/// executions a second for the checks of a single game; [`game`] remains the target for
/// the properties.
pub fn game_fast(data: &[u8]) {
    let data = data.to_vec();
    crate::with_big_stack(move || {
        let g = parse(&data);
        if let Err(e) = play_checked(&g.setup, g.property == Property::Rollback) {
            panic!("{e}");
        }
    })
}

/// Plays the game of `g` with every check, then checks its property.
pub fn check(g: &GameInput) -> Result<(), String> {
    play_checked(&g.setup, g.property == Property::Rollback)?;
    let mut s = g.setup.clone();
    s.max_turns = PROPERTY_TURNS;
    s.max_actions = PROPERTY_ACTIONS;
    match g.property {
        Property::Determinism => properties::determinism(&s).map(|_| ()),
        Property::Snapshot(at) => properties::snapshot_equivalence(&s, at).map(|_| ()),
        Property::SeatSymmetry => {
            // The engine's defaults may depend on seats (the first legal targets, in the
            // order of object ids), so the agents give no malformed answers and carry on
            // with their seeded generators when the bytes run out.
            s.invalid_rate = 0.0;
            if let Some((_, then_random)) = s.choice_bytes.as_mut() {
                *then_random = true;
            }
            properties::seat_symmetry(&s, 1).map(|_| ())
        }
        Property::Rollback => Ok(()),
    }
}

/// Plays the game of `setup` with the rules checks, and the rollback check if
/// `rollbacks` (it copies the game as each action begins, and prints it whole as one is
/// reversed).
pub fn play_checked(setup: &GameSetup, rollbacks: bool) -> Result<(), String> {
    let mut run = properties::build(
        setup,
        0,
        Recording {
            check_rollbacks: rollbacks,
            ..Default::default()
        },
    );
    let violations: Arc<Mutex<Vec<Violation>>> = Arc::default();
    let ledger: Arc<Mutex<Ledger>> = Arc::default();
    let agents: Vec<Box<dyn Agent>> = run
        .agents
        .iter()
        .map(|s| {
            let a = PropertyAgent::new(s.clone(), run.recorder.clone());
            Box::new(
                CheckingAgent::new(a, CHECK_EVERY, violations.clone()).with_ledger(ledger.clone()),
            ) as Box<dyn Agent>
        })
        .collect();
    run.game.set_agents(agents);
    run.game.observer = Some(checks::observer(ledger.clone(), None));
    let mut first = true;
    loop {
        let more = run.step();
        if first {
            ledger.lock().unwrap().baseline(&run.game);
            first = false;
        }
        let g = &run.game;
        if let Some(what) = checks::zone_consistency(g).or_else(|| checks::misplaced_damage(g)) {
            return Err(format!("turn {}: {what}", g.turn.number));
        }
        if !more {
            break;
        }
    }
    let mut found = violations.lock().unwrap().clone();
    found.extend(ledger.lock().unwrap().violations.iter().cloned());
    if let Some(v) = found.first() {
        return Err(format!(
            "rules check: turn {}: {} ({} violation(s))",
            v.turn,
            v.what,
            found.len()
        ));
    }
    if let Some(v) = run.recorder.lock().unwrap().violations.first() {
        return Err(format!("rollback identity: {v}"));
    }
    Ok(())
}
