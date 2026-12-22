//! A clean-room reference implementation of replacement and prevention effects
//! (Comprehensive Rules 614–616), written from the rules text, card rulings and Oracle
//! text only, to be compared with `mtg-engine` (see README.md).
//!
//! The entry point is [`run`]: give it a game state, the effects that exist, and the
//! events that would happen; it returns the events that do happen, in order, with every
//! choice a player made along the way recorded as a [`Decision`]. Choices are answered
//! by a [`Policy`], so a harness can replay another engine's choices.

pub mod decision;
pub mod effect;
pub mod engine;
pub mod event;
pub mod model;

pub use decision::*;
pub use effect::*;
pub use engine::{
    describe, run, run_json, Application, Ignored, Input, Outcome, Prevented, Scheduled,
};
pub use event::*;
pub use model::*;
