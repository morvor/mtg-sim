//! Evaluating [`Targets`]: sets of players and permanents.

use crate::model::{State, Target, Targets};

impl Targets {
    /// Whether the player or permanent is in the set.
    pub fn contains(&self, state: &State, t: Target) -> bool {
        match self {
            Targets::Any => true,
            Targets::AnyPlayer => matches!(t, Target::Player(_)),
            Targets::Player(p) => t == Target::Player(*p),
            Targets::Players(ps) => matches!(t, Target::Player(p) if ps.contains(&p)),
            Targets::PlayerOtherThan(ps) => matches!(t, Target::Player(p) if !ps.contains(&p)),
            Targets::Permanent(id) => t == Target::Permanent(*id),
            Targets::Permanents(f) => match t {
                Target::Permanent(id) => state.permanent(id).is_some_and(|p| f.matches(p)),
                Target::Player(_) => false,
            },
            Targets::AnyOf(ts) => ts.iter().any(|x| x.contains(state, t)),
            Targets::Not(x) => !x.contains(state, t),
        }
    }
}
