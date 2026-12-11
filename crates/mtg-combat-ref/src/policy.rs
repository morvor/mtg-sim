//! Decision points and the policies that answer them.
//!
//! The reference asks a [`Policy`] at each decision point. [`FirstLegal`] answers with the
//! request's default (always legal); [`Scripted`] replays a list of answers (e.g. the
//! choices a game engine made) and the reference validates each one, failing with
//! [`crate::CombatError::IllegalAnswer`] if it breaks the rules.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::damage::{Assignment, AssignmentRequest};

/// A decision point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// A player announces how the creatures they assign for assign their combat damage
    /// (510.1; banding may make them the other player's creatures, 702.22j-k). One per
    /// player per combat damage step, in APNAP order; under shared team turns one per team,
    /// the active team first (805.10f).
    AssignCombatDamage(AssignmentRequest),
}

/// An answer to a decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    AssignCombatDamage(Assignment),
}

/// Something that makes the players' choices.
pub trait Policy {
    /// Answers the `index`-th decision of the current step.
    fn decide(&mut self, index: usize, decision: &Decision) -> Result<Answer, String>;
}

/// Answers every decision with its default, which is always legal.
#[derive(Clone, Debug, Default)]
pub struct FirstLegal;

impl Policy for FirstLegal {
    fn decide(&mut self, _index: usize, decision: &Decision) -> Result<Answer, String> {
        match decision {
            Decision::AssignCombatDamage(r) => Ok(Answer::AssignCombatDamage(r.default.clone())),
        }
    }
}

/// Replays answers in order. When the script runs out it fails, or, with
/// `fallback_to_first_legal`, answers with the default.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Scripted {
    pub answers: VecDeque<Answer>,
    #[serde(default)]
    pub fallback_to_first_legal: bool,
    /// The decisions asked so far, for inspection.
    #[serde(skip)]
    pub asked: Vec<Decision>,
}

impl Scripted {
    pub fn new(answers: impl IntoIterator<Item = Answer>) -> Scripted {
        Scripted {
            answers: answers.into_iter().collect(),
            fallback_to_first_legal: false,
            asked: vec![],
        }
    }
    /// A script of damage assignments.
    pub fn assignments(answers: impl IntoIterator<Item = Assignment>) -> Scripted {
        Scripted::new(answers.into_iter().map(Answer::AssignCombatDamage))
    }
}

impl Policy for Scripted {
    fn decide(&mut self, index: usize, decision: &Decision) -> Result<Answer, String> {
        self.asked.push(decision.clone());
        match self.answers.pop_front() {
            Some(a) => Ok(a),
            None if self.fallback_to_first_legal => FirstLegal.decide(index, decision),
            None => Err(format!("the script has no answer for decision {index}")),
        }
    }
}
