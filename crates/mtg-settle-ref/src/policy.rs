//! Decision points: the choices players make during the loop, and policies that make them.
//!
//! Every decision is asked through [`ask`], which validates the policy's answer, falls back
//! to the first listed option when the answer is missing or invalid, and records the
//! decision so a harness can replay another engine's choices or compare them.

use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// A choice a player has to make.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Decision {
    /// CR 704.5j: `player` chooses which of `options` (legendary permanents named `name`)
    /// to keep.
    LegendRule {
        player: PlayerId,
        name: String,
        options: Vec<ObjId>,
    },
    /// CR 704.5z with the Witch's Mark ruling: Roles attached at the same time; `player`
    /// chooses which to keep.
    RoleToKeep {
        player: PlayerId,
        attached_to: ObjId,
        options: Vec<ObjId>,
    },
    /// CR 704.5x, 704.5y: `player` (the battle's controller) chooses its protector.
    Protector {
        player: PlayerId,
        battle: ObjId,
        options: Vec<PlayerId>,
    },
    /// CR 704.5u: `player` chooses a sector for `object`.
    Sector { player: PlayerId, object: ObjId },
    /// CR 704.6d: `player` may put commander `object` into the command zone.
    CommanderToCommandZone { player: PlayerId, object: ObjId },
    /// CR 616.1, 701.19: `object`, which `player` controls, would be destroyed and both a
    /// static "regenerate it" ability (701.19b) and a regeneration shield (701.19a) could
    /// replace that; `yes` applies the static ability (the shield stays), `no` uses a shield.
    RegenerationReplacement { player: PlayerId, object: ObjId },
    /// CR 616.1, 704.7: `player` (or their team, 810.8a) would lose the game and several
    /// "if you would lose the game, instead" effects apply; they choose one (answer `index`
    /// into `options`).
    LossReplacement {
        player: PlayerId,
        options: Vec<LossReplacementRef>,
    },
    /// CR 603.3b: `player` puts `triggers` on the stack in an order of their choice.
    /// `part` is 1 or 2 (abilities that trigger on another ability triggering). With shared
    /// team turns (CR 805.7) `player` is the first player in APNAP order of a team, and
    /// `triggers` are all the abilities that team's players control.
    TriggerOrder {
        player: PlayerId,
        part: u8,
        triggers: Vec<PendingTrigger>,
    },
}

impl Decision {
    pub fn player(&self) -> PlayerId {
        match self {
            Decision::LegendRule { player, .. }
            | Decision::RoleToKeep { player, .. }
            | Decision::Protector { player, .. }
            | Decision::Sector { player, .. }
            | Decision::CommanderToCommandZone { player, .. }
            | Decision::RegenerationReplacement { player, .. }
            | Decision::LossReplacement { player, .. }
            | Decision::TriggerOrder { player, .. } => *player,
        }
    }

    /// The first listed option: the default answer.
    pub fn first_listed(&self) -> Answer {
        match self {
            Decision::LegendRule { options, .. } | Decision::RoleToKeep { options, .. } => {
                Answer::Object { id: options[0] }
            }
            Decision::Protector { options, .. } => Answer::Player { id: options[0] },
            Decision::Sector { .. } => Answer::Sector {
                sector: Sector::Alpha,
            },
            Decision::CommanderToCommandZone { .. } | Decision::RegenerationReplacement { .. } => {
                Answer::Yes { yes: true }
            }
            Decision::TriggerOrder { triggers, .. } => Answer::Order {
                order: (0..triggers.len()).collect(),
            },
            Decision::LossReplacement { .. } => Answer::Index { index: 0 },
        }
    }

    pub fn is_valid(&self, a: &Answer) -> bool {
        match (self, a) {
            (Decision::LegendRule { options, .. }, Answer::Object { id })
            | (Decision::RoleToKeep { options, .. }, Answer::Object { id }) => options.contains(id),
            (Decision::Protector { options, .. }, Answer::Player { id }) => options.contains(id),
            (Decision::Sector { .. }, Answer::Sector { .. }) => true,
            (Decision::CommanderToCommandZone { .. }, Answer::Yes { .. }) => true,
            (Decision::RegenerationReplacement { .. }, Answer::Yes { .. }) => true,
            (Decision::LossReplacement { options, .. }, Answer::Index { index }) => {
                *index < options.len()
            }
            (Decision::TriggerOrder { triggers, .. }, Answer::Order { order }) => {
                let mut sorted = order.clone();
                sorted.sort_unstable();
                sorted == (0..triggers.len()).collect::<Vec<_>>()
            }
            _ => false,
        }
    }
}

/// An answer to a [`Decision`].
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Answer {
    Object {
        id: ObjId,
    },
    Player {
        id: PlayerId,
    },
    Sector {
        sector: Sector,
    },
    Yes {
        yes: bool,
    },
    /// Indices into the decision's `triggers`, in the order they are put on the stack: the
    /// first index goes on the stack first (ends up lowest), the last ends up on top.
    Order {
        order: Vec<usize>,
    },
    /// An index into the decision's options.
    Index {
        index: usize,
    },
}

/// A decision as asked, the answer used, and whether the policy's answer was replaced by
/// the first listed option.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct DecisionRecord {
    pub decision: Decision,
    pub answer: Answer,
    pub fallback: bool,
}

pub trait Policy {
    /// Answer a decision; `None` (or an invalid answer) means the first listed option.
    fn decide(&mut self, decision: &Decision) -> Option<Answer>;
}

/// Always the first listed option.
#[derive(Default, Clone, Debug)]
pub struct FirstListed;

impl Policy for FirstListed {
    fn decide(&mut self, _: &Decision) -> Option<Answer> {
        None
    }
}

/// Answers taken in order from a script; when the script runs out, the first listed option.
#[derive(Default, Clone, Debug)]
pub struct Scripted {
    pub answers: VecDeque<Answer>,
}

impl Scripted {
    pub fn new(answers: impl IntoIterator<Item = Answer>) -> Self {
        Scripted {
            answers: answers.into_iter().collect(),
        }
    }
}

impl Policy for Scripted {
    fn decide(&mut self, _: &Decision) -> Option<Answer> {
        self.answers.pop_front()
    }
}

/// Ask `policy`, validate, record.
pub fn ask(policy: &mut dyn Policy, log: &mut Vec<DecisionRecord>, decision: Decision) -> Answer {
    let given = policy.decide(&decision);
    let (answer, fallback) = match given {
        Some(a) if decision.is_valid(&a) => (a, false),
        _ => (decision.first_listed(), true),
    };
    log.push(DecisionRecord {
        decision,
        answer: answer.clone(),
        fallback,
    });
    answer
}
