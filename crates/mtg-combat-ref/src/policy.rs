//! Decision points and the policies that answer them.
//!
//! The reference asks a [`Policy`] at each decision point. [`FirstLegal`] answers with the
//! request's default (always legal); [`Scripted`] replays a list of answers (e.g. the
//! choices a game engine made) and the reference validates each one, failing with
//! [`crate::CombatError::IllegalAnswer`] if it breaks the rules.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::damage::{Assignment, AssignmentRequest};
use crate::model::{ObjectId, Target};
use crate::replace::{DamageEffectsRequest, DamageOutcome};

/// A decision point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Decision {
    /// A player announces how the creatures they assign for assign their combat damage
    /// (510.1; banding may make them the other player's creatures, 702.22j-k). One per
    /// player per combat damage step, in APNAP order; under shared team turns one per team,
    /// the active team first (805.10f).
    AssignCombatDamage(AssignmentRequest),
    /// The player dealt damage, or the controller of the permanent dealt damage, chooses how
    /// the replacement and prevention effects apply to it (616.1, 615.7): one of the listed
    /// outcomes. Asked only when there is more than one, after all assignments of the step,
    /// in APNAP order of the choosers.
    ApplyDamageEffects(DamageEffectsRequest),
}

/// An answer to a decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    AssignCombatDamage(Assignment),
    /// One of the request's outcomes.
    ApplyDamageEffects(DamageOutcome),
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
            Decision::ApplyDamageEffects(r) => {
                Ok(Answer::ApplyDamageEffects(r.outcomes[0].clone()))
            }
        }
    }
}

/// Combat damage a source dealt to a recipient (what a harness saw an engine deal).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DealtDamage {
    pub source: ObjectId,
    pub to: Target,
    pub amount: u32,
}

/// Replays answers in order. When the script runs out it fails, or, with
/// `fallback_to_first_legal`, answers with the default.
///
/// A damage-effects decision is answered from `dealt` when it's given: with the first
/// outcome that deals exactly the listed damage (unlisted pairs: 0), failing if none does
/// (the damage isn't a legal result). Otherwise it takes the next answer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Scripted {
    pub answers: VecDeque<Answer>,
    #[serde(default)]
    pub fallback_to_first_legal: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dealt: Vec<DealtDamage>,
    /// The decisions asked so far, for inspection.
    #[serde(skip)]
    pub asked: Vec<Decision>,
}

impl Scripted {
    pub fn new(answers: impl IntoIterator<Item = Answer>) -> Scripted {
        Scripted {
            answers: answers.into_iter().collect(),
            fallback_to_first_legal: false,
            dealt: vec![],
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
        if let Decision::ApplyDamageEffects(r) = decision {
            if !self.dealt.is_empty() {
                let wanted = |source: ObjectId| {
                    self.dealt
                        .iter()
                        .filter(|d| d.source == source && d.to == r.recipient)
                        .map(|d| d.amount)
                        .sum::<u32>()
                };
                return r
                    .outcomes
                    .iter()
                    .find(|o| {
                        r.pieces
                            .iter()
                            .zip(o.dealt.iter())
                            .all(|(p, d)| wanted(p.source) == *d)
                    })
                    .map(|o| Answer::ApplyDamageEffects(o.clone()))
                    .ok_or_else(|| {
                        format!(
                            "no legal outcome for the damage to {:?} matches the scripted damage",
                            r.recipient
                        )
                    });
            }
        }
        match self.answers.pop_front() {
            Some(a) => Ok(a),
            None if self.fallback_to_first_legal => FirstLegal.decide(index, decision),
            None => Err(format!("the script has no answer for decision {index}")),
        }
    }
}
