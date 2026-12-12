//! A clean-room reference model of targets and resolution, written only from the
//! Comprehensive Rules (data/comprehensive-rules.txt), Scryfall rulings and Oracle text:
//! legal targets and announcing them (CR 115, 601.2c–d, 602.2b, 603.3d), resolving with
//! illegal targets (608.2b–c, 608.3), countering (701.6), changing targets (115.7) and
//! copies choosing new targets (707.10c, 707.10e). See README.md for what it covers and
//! the readings it chose.

pub mod cards;
mod change;
pub mod game;
pub mod model;
mod resolve;

pub use game::{o, p, Announcement, DecisionKind, DecisionRecord, Game, Policy};
pub use model::*;
