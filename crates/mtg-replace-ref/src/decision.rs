//! Decision points. The reference never asks anyone: every choice the rules give a
//! player is recorded, and answered from a [`Policy`] (the first listed option, or a
//! scripted list of answers a harness replays from another engine).

use crate::event::Target;
use crate::model::*;
use serde::{Deserialize, Serialize};

/// One option of a decision.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OptionValue {
    Effect(EffectId),
    Object(ObjectId),
    Player(PlayerId),
    Target(Target),
    Amount(i64),
    Color(Color),
    Label(String),
    Yes,
    No,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionKind {
    /// Which replacement/prevention effect to apply next (CR 616.1). Options are
    /// effects, ordered by timestamp then id. For damage, the choice is also for the other
    /// damage dealt at the same time that the effect applies to (README reading 32); `about`
    /// is one source's damage to one recipient.
    ApplyEffect,
    /// Whether to apply an optional ("you may") part of an effect.
    Optional,
    /// Which object an entering permanent copies (`no` = copy nothing).
    CopyChoice,
    /// "As this enters, choose ..." (the label is in `about`).
    EnterChoice,
    /// Which objects to sacrifice / discard / move / exile.
    ChooseObjects,
    /// How much of a "prevent the next N damage" shield to spend on this damage when
    /// other damage dealt at the same time could use it (CR 615.7).
    ShieldAmount,
    /// Who makes a choice an object requires of a player who has left the game (CR 800.4g).
    ChoosePlayer,
    /// In which player's part of the counters several players put a fixed change ("plus one",
    /// "minus one", "one ... instead") is made (README reading 6). Options are the players
    /// whose parts it can be made in; `about` is the counters event.
    CounterPart,
    /// A target chosen as an effect applies ("deals 2 damage to any target instead").
    ChooseTarget,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Decision {
    /// 0-based position among the run's decisions.
    pub seq: usize,
    pub chooser: PlayerId,
    pub kind: DecisionKind,
    /// The rule giving the player this choice.
    pub rule: String,
    /// What it is about (the event, or the label of an "as enters" choice).
    pub about: String,
    pub options: Vec<OptionValue>,
    /// How many options to pick (inclusive bounds).
    pub min: usize,
    pub max: usize,
    /// The indices picked.
    pub chosen: Vec<usize>,
    /// The policy had no (valid) answer and the first listed option(s) were taken.
    pub defaulted: bool,
}

impl Decision {
    pub fn chosen_values(&self) -> Vec<&OptionValue> {
        self.chosen.iter().map(|&i| &self.options[i]).collect()
    }
}

/// An answer to one decision.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Answer {
    Index(usize),
    Indices(Vec<usize>),
    Value(OptionValue),
    Values(Vec<OptionValue>),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    /// Always the first listed option (for a multi-pick: the first `min`).
    #[default]
    FirstListed,
    /// Answers consumed in order, one per decision; when they run out or one is
    /// invalid, the first listed option is taken (and the decision marked defaulted).
    Scripted(Vec<Answer>),
}

impl Policy {
    pub(crate) fn answer(
        &self,
        next: &mut usize,
        options: &[OptionValue],
        min: usize,
        max: usize,
    ) -> (Vec<usize>, bool) {
        let first: Vec<usize> = (0..min.min(options.len())).collect();
        let Policy::Scripted(list) = self else {
            return (first, false);
        };
        let Some(ans) = list.get(*next) else {
            return (first, true);
        };
        *next += 1;
        let picked: Option<Vec<usize>> = match ans {
            Answer::Index(i) => Some(vec![*i]),
            Answer::Indices(v) => Some(v.clone()),
            Answer::Value(v) => options.iter().position(|o| o == v).map(|i| vec![i]),
            Answer::Values(vs) => vs
                .iter()
                .map(|v| options.iter().position(|o| o == v))
                .collect(),
        };
        match picked {
            Some(mut p) => {
                p.sort_unstable();
                p.dedup();
                if p.len() >= min && p.len() <= max && p.iter().all(|&i| i < options.len()) {
                    (p, false)
                } else {
                    (first, true)
                }
            }
            None => (first, true),
        }
    }
}
