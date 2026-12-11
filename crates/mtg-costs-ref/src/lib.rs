//! A clean-room reference model of determining and paying the total cost of spells and
//! activated abilities: CR 601.2b–h, 602.2, 605.3a, 606, 118, 107.3, 107.4, 202.2–202.3, and
//! the cost keywords convoke (702.51), delve (702.66), improvise (702.126), affinity
//! (702.41), emerge (702.119), kicker / multikicker (702.33), buyback (702.27), flashback
//! (702.34) and undaunted (702.125).
//!
//! Written only from the Comprehensive Rules, card rulings and Oracle text, independently of
//! the engine, so the two can be compared. See README.md for what it covers, what it leaves
//! out and the numbered readings it chose.
//!
//! Entry points:
//! - [`cost::spell_total_cost`] / [`activate::ability_total_cost`]: the total cost (CR
//!   601.2f) from the announced choices (601.2b), and the spell's mana value on the stack;
//! - [`pay::can_pay`], [`pay::payment_shapes`], [`pay::pay`]: whether the total cost can be
//!   paid, every legal payment shape, and paying it with a [`policy::Policy`] answering the
//!   decision points;
//! - [`cast::cast`] and [`activate::activate`]: the whole process;
//! - [`mana::mana_value`], [`mana::ManaCost::colors`]: CR 202.2–202.3.

pub mod activate;
pub mod cast;
pub mod cost;
pub mod mana;
pub mod model;
pub mod pay;
pub mod policy;

pub use activate::{
    ability_total_cost, activate, all_ability_total_costs, can_begin_activation, ActivatedAbility,
    ActivationError, Timing,
};
pub use cast::{cast, CastError, CastOutcome};
pub use cost::*;
pub use mana::{mana_value, mc, Color, HybridHalf, ManaCost, ManaType, ManaValueOf, Symbol};
pub use model::*;
pub use pay::{can_pay, pay, payment_shapes, PayError, Payment, PaymentShape, ShapeOptions};
pub use policy::{Bucket, Choice, ConvokePays, Decision, DecisionKind, Policy, TraceEntry};
