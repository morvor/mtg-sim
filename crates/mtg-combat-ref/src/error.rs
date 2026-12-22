//! Errors: malformed input, searches over the size cap, and policy answers that aren't
//! legal. (An illegal declaration is not an error: the check functions report it.)

use serde::{Deserialize, Serialize};

/// An error from the reference.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CombatError {
    /// The state or combat refers to something that doesn't exist, or is inconsistent.
    InvalidState(String),
    /// The explicit search over alternative declarations or damage assignments would
    /// exceed the documented cap.
    SearchTooLarge { size: u128, cap: u128 },
    /// A policy failed to answer (e.g. a scripted policy ran out of answers).
    PolicyFailed(String),
    /// A policy answered a decision with an assignment that breaks the rules.
    IllegalAnswer { decision: usize, reason: String },
}

impl std::fmt::Display for CombatError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CombatError::InvalidState(s) => write!(f, "invalid state: {s}"),
            CombatError::SearchTooLarge { size, cap } => {
                write!(
                    f,
                    "search over {size} alternatives exceeds the cap of {cap}"
                )
            }
            CombatError::PolicyFailed(s) => write!(f, "policy failed: {s}"),
            CombatError::IllegalAnswer { decision, reason } => {
                write!(f, "illegal answer to decision {decision}: {reason}")
            }
        }
    }
}

impl std::error::Error for CombatError {}
