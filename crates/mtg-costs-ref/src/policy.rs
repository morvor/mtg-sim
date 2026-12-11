//! Decision points and how they are answered.
//!
//! Every choice the rules leave to the player while a cost is determined (CR 601.2f: the
//! order of cost reductions, the half of a hybrid symbol a reduction takes, 118.7e) or paid
//! (601.2g: which mana abilities to activate; 601.2h: which permanents to tap, sacrifice,
//! which cards to discard or exile, which mana pays which symbol) is a [`Decision`] whose
//! options are exactly the legal choices from which the payment can still be completed.
//! A [`Policy`] answers them: the first listed option, a script of choices (so a harness can
//! replay another implementation's choices), or a callback.

use std::collections::VecDeque;
use std::fmt;

use crate::mana::{Color, HybridHalf, ManaType};
use crate::model::{ManaUnit, ObjId};

/// A requirement bucket of a total mana cost that one mana (or one convoked creature,
/// improvised artifact or delved card) pays for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Bucket {
    Color(Color),
    Colorless,
    Snow,
    /// Generic mana that comes from X with "Spend only [colors] mana on X".
    RestrictedGeneric,
    Generic,
}

/// What a convoked creature pays for (CR 702.51a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ConvokePays {
    Color(Color),
    Generic,
}

/// What kind of decision is being made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionKind {
    /// CR 601.2f: "If multiple cost reductions apply, the player may apply them in any
    /// order." Asked only when the order can matter.
    ReductionOrder,
    /// CR 118.7e: which half of a hybrid symbol a reduction reduces by.
    ReductionHalf { reduction: usize },
    /// CR 601.2g: whether to activate this mana ability (and for which output).
    ManaAbility { source: ObjId, ability: usize },
    /// CR 702.51a: whether to tap this creature for convoke, and for what.
    Convoke { creature: ObjId },
    /// CR 702.126a: whether to tap this artifact for improvise.
    Improvise { artifact: ObjId },
    /// CR 601.2h: which object pays a non-mana cost (`cost` describes it).
    ChooseObject { cost: String, remaining: u32 },
    /// CR 702.66a: whether to exile this card for delve.
    Delve { card: ObjId },
    /// CR 118.3a: which mana in the pool pays for this bucket.
    SpendMana { bucket: Bucket },
}

/// One answer to a decision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    /// Apply the reduction with this index (in the order the reductions were collected).
    ApplyReduction(usize),
    ReductionHalf(HybridHalf),
    SkipManaAbility,
    ActivateManaAbility {
        source: ObjId,
        ability: usize,
        output: Vec<ManaType>,
    },
    SkipConvoke,
    Convoke {
        creature: ObjId,
        pays: ConvokePays,
    },
    SkipImprovise,
    Improvise {
        artifact: ObjId,
    },
    Object(ObjId),
    SkipDelve,
    Delve(ObjId),
    Spend {
        unit: ManaUnit,
        bucket: Bucket,
    },
}

/// A decision: its kind and the legal options, in a fixed order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Decision {
    pub kind: DecisionKind,
    pub options: Vec<Choice>,
}

/// A decision and the choice made. Decisions with a single option are recorded as forced
/// and never asked of the policy.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TraceEntry {
    pub decision: Decision,
    pub choice: Choice,
    pub forced: bool,
}

/// A callback answering decisions; `None` means "the first option".
pub type DecideFn<'a> = Box<dyn FnMut(&Decision) -> Option<Choice> + 'a>;

/// How decisions are answered.
pub enum Policy<'a> {
    /// The first listed option.
    First,
    /// Each asked decision takes the next scripted choice, which must be one of its
    /// options; once the script is used up, the first option.
    Scripted(VecDeque<Choice>),
    /// A callback; `None` means the first option.
    Callback(DecideFn<'a>),
}

/// A policy answered a decision with a choice that isn't legal there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IllegalChoice {
    pub decision: Decision,
    pub choice: Choice,
}

impl fmt::Display for IllegalChoice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "choice {:?} is not legal at {:?}",
            self.choice, self.decision
        )
    }
}

impl Policy<'_> {
    pub fn scripted(choices: impl IntoIterator<Item = Choice>) -> Policy<'static> {
        Policy::Scripted(choices.into_iter().collect())
    }

    /// Picks an option index for a decision with at least two options.
    pub fn decide(&mut self, d: &Decision) -> Result<usize, Box<IllegalChoice>> {
        let wanted = match self {
            Policy::First => None,
            Policy::Scripted(q) => q.pop_front(),
            Policy::Callback(f) => f(d),
        };
        match wanted {
            None => Ok(0),
            Some(c) => d.options.iter().position(|o| *o == c).ok_or_else(|| {
                Box::new(IllegalChoice {
                    decision: d.clone(),
                    choice: c,
                })
            }),
        }
    }
}
