//! A token entering the battlefield is still being created: "To create one or more tokens
//! ..., put the specified number of tokens ... onto the battlefield." (CR 701.7a). The
//! replacement pipeline handles the creation first and then each token's entry, the event
//! contained within it (CR 616.1g). An effect that changes under whose control a token
//! enters (Gather Specimens) can make one applicable that changes under whose control each
//! token would be created (Crafty Cutpurse), which wasn't as the creation was proposed (CR
//! 616.1f, 616.2). It's applied to the entry then, unless it was applied to the creation
//! (CR 614.5). Register `entering-control-change-changes-whose-control-its-created-under`.

use crate::ability::*;
use crate::game::Game;
use crate::replacement::*;
use crate::types::*;
use std::sync::Arc;

/// The creation an entering token is part of.
#[derive(Clone, Debug)]
pub struct TokenCreation {
    /// The token it creates.
    pub spec: Box<TokenCreate>,
    pub source: Option<ObjectId>,
    /// The effects applied (or declined) as the creation was replaced.
    pub applied: Vec<ReplKey>,
}

/// The effects that would change under whose control the entering token of `m` is created,
/// were it to enter as the effects applied so far have it, and that apply to neither the
/// creation nor the entry yet (`applied`).
pub(crate) fn control_changes(g: &Game, m: &MoveEv, applied: &[ReplKey]) -> Vec<Candidate> {
    let changes = |d: &ReplacementDef| {
        matches!(d.action, ReplacementAction::EnterUnderControl(_))
            && matches!(
                d.event,
                ReplacementEvent::CreateTokens(_) | ReplacementEvent::CreateTokensMatching { .. }
            )
    };
    let Some(creation) = &m.etb.creation else {
        return Vec::new();
    };
    // (Few games have such an effect at all.)
    if !g.replacements.iter().any(|r| changes(&r.def))
        && !g.statics.replacements.iter().any(|r| changes(&r.4))
    {
        return Vec::new();
    }
    let created = ReplEvent::CreateTokens {
        controller: g.entering_controller(m),
        spec: creation.spec.clone(),
        count: 1,
        source: creation.source,
    };
    let done: Vec<ReplKey> = applied.iter().chain(&creation.applied).copied().collect();
    let mut found = g.replacement_candidates(&created, &done, CandScope::All);
    found.retain(|c| changes(&c.def));
    found
}

impl Game {
    /// Performs `f`, which puts the tokens of a creation onto the battlefield or prepares
    /// their entries, with `creation` noted for them ([`EtbInfo::creation`]).
    pub(crate) fn with_creation<T>(
        &mut self,
        creation: TokenCreation,
        f: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let outer = self.token_creation.replace(Arc::new(creation));
        let out = f(self);
        self.token_creation = outer;
        out
    }
}
