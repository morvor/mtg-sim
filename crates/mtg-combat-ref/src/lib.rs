//! A clean-room reference implementation of Magic: The Gathering combat (CR 506-511 and
//! the combat keywords of CR 702), written from the Comprehensive Rules text alone, as an
//! oracle for differential testing of the engine.
//!
//! It is deliberately simple and explicit: requirement maximization (508.1d, 509.1c) is an
//! explicit search over alternative declarations, and damage assignment options can be
//! enumerated outright. See the README for the JSON input format, the API, the scope and
//! the readings taken where the rules are silent or ambiguous.
//!
//! - [`check_attackers`]: legality of a declaration of attackers (508.1).
//! - [`check_blockers`]: legality of a declaration of blockers (509.1).
//! - [`Combat`]: the combat in progress, built with [`Combat::from_attack`] and
//!   [`Combat::add_blocks`]; [`Combat::normalized`] applies removals from combat (506.4).
//! - [`has_first_strike_step`], [`participants`], [`damage_step`], [`run_combat_damage`]:
//!   combat damage (510), with choices made by a [`Policy`].

pub mod attack;
pub mod block;
pub mod combat;
pub mod cost;
pub mod damage;
pub mod declare;
pub mod error;
pub mod filter;
pub mod model;
pub mod players;
pub mod policy;
pub mod replace;
pub mod targets;

pub use attack::{attack_cost, attack_costs, check_attackers};
pub use block::{block_cost, block_costs, check_blockers};
pub use combat::{Combat, CombatAttacker, CombatBlocker, Removal};
pub use cost::{Cost, ManaSource, Objects, Resources};
pub use damage::{
    apply_step, damage_step, has_first_strike_step, legal_assignments, participants,
    run_combat_damage, validate, Assignment, AssignmentRequest, CombatDamage, DamageAmount,
    DamageEvent, DamageResult, DamageStep, LifeGain, NoDamage, NoDamageReason, OverPlaneswalker,
    Role, SourceAssignment, SourceOptions, StepResult,
};
pub use declare::{
    AttackDeclaration, BlockDeclaration, CostItem, CostPart, DeclarationCheck, DeclaredAttacker,
    DeclaredBlocker, Requirement, RequirementStatus, Violation, SEARCH_CAP,
};
pub use error::CombatError;
pub use model::{
    Ability, AbilityRef, CardType, Color, Effect, Filter, GameOptions, ObjectId, Permanent, Player,
    PlayerId, State, Target, Targets,
};
pub use policy::{Answer, DealtDamage, Decision, FirstLegal, Policy, Scripted};
pub use replace::{
    damage_choices, DamageEffectRef, DamageEffectsRequest, DamageOutcome, DamagePiece, ShieldState,
};
