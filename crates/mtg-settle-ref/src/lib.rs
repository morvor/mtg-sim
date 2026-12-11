//! # mtg-settle-ref
//!
//! A clean-room reference for the cycle that runs each time a player would receive
//! priority: state-based actions (CR 704) performed simultaneously and repeated until none
//! apply, then waiting triggered abilities put on the stack in APNAP order (CR 603.3b,
//! 101.4), then the check repeated (CR 117.5, 704.3); with players leaving multiplayer games
//! (CR 800.4) and the end of the game (CR 104).
//!
//! Written from the Comprehensive Rules, card rulings and Oracle text only, with its own
//! small model ([`model`]); it doesn't depend on `mtg-engine`. It exists to be compared with
//! the engine's settle loop (see the README).
//!
//! Entry points: [`settle::settle`] (the whole loop), [`settle::check_once`] (one check),
//! [`settle_json`] (both, from JSON).

pub mod leave;
pub mod model;
pub mod policy;
pub mod query;
pub mod sba;
pub mod settle;
pub mod triggers;

pub use model::*;
pub use policy::{Answer, Decision, DecisionRecord, FirstListed, Policy, Scripted};
pub use settle::{check_once, settle, LogEntry, SettleResult};

use serde::{Deserialize, Serialize};

/// What to run on a JSON input.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// The whole loop (CR 117.5).
    #[default]
    Settle,
    /// One state-based-action check (CR 704.3).
    Check,
}

/// The JSON input: a state, what to run, and scripted answers to the decisions in the order
/// they are asked (missing or invalid answers take the first listed option).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Input {
    pub mode: Mode,
    pub state: State,
    pub answers: Vec<Answer>,
}

/// The JSON output: the final state and the result.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Output {
    pub state: State,
    pub result: SettleResult,
}

pub fn run(input: Input) -> Output {
    let mut state = input.state;
    let mut policy = Scripted::new(input.answers);
    let result = match input.mode {
        Mode::Settle => settle(&mut state, &mut policy),
        Mode::Check => check_once(&mut state, &mut policy),
    };
    Output { state, result }
}

/// [`run`] on JSON text.
pub fn settle_json(input: &str) -> Result<String, String> {
    let input: Input = serde_json::from_str(input).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&run(input)).map_err(|e| e.to_string())
}
