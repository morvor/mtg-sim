//! Ertai's Meddling (`oracle/patterns/delayed_spell_copy.rs`): "Target spell's controller
//! exiles it with X delay counters on it." and "At the beginning of each of that player's
//! upkeeps, if that card is exiled, remove a delay counter from it. If the card has no delay
//! counters on it, the player puts it onto the stack as a copy of the original spell."

use super::*;
use crate::oracle::patterns::delayed_spell_copy::*;

impl Renderer<'_> {
    /// The exile by the spell's controller, with what it remembers.
    pub(crate) fn controller_exiles_spell(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [Effect::Store {
            var: o,
            sel: Sel::Target(0),
        }, Effect::Store { var: p, .. }, Effect::Store { var: s, .. }, Effect::AsPlayer {
            who: PlayerRef::Var(w),
            effect,
        }, Effect::Store {
            var: c,
            sel: Sel::Var(vars::IT),
        }, ..] = v
        else {
            return None;
        };
        if (*o, *p, *s, *w, *c)
            != (
                ORIGINAL_SPELL,
                SPELL_PLAYER,
                SPLICED_CARDS,
                SPELL_PLAYER,
                EXILED_SPELL_CARD,
            )
        {
            return None;
        }
        let Effect::Seq(steps) = effect.as_ref() else {
            return None;
        };
        let [Effect::Exile {
            what: Sel::Target(0),
            ..
        }, Effect::AddCounters { kind, n, .. }] = steps.as_slice()
        else {
            return None;
        };
        let t = self.target_phrase(0);
        if let Some(i) = self.introduced.get_mut(0) {
            *i = true;
        }
        let (c, _) = self.counted(n, &counter_name(kind));
        Some((format!("{t}'s controller exiles it with {c} on it"), 5))
    }

    /// The delayed triggered ability that puts the card back onto the stack.
    pub(crate) fn delayed_spell_copy(&mut self, e: &Effect) -> Option<String> {
        let Effect::DelayedTrigger { body, .. } = e else {
            return None;
        };
        let Effect::If { then, .. } = &body.effect else {
            return None;
        };
        let Effect::Seq(steps) = then.as_ref() else {
            return None;
        };
        let Some(Effect::RemoveCounters { kind: Some(k), .. }) = steps.first() else {
            return None;
        };
        // (The words are those of the whole effect.)
        let made = copy_once_counters_are_gone(k);
        if serde_json::to_value(e).ok()? != serde_json::to_value(made).ok()? {
            return None;
        }
        Some(format!(
            "at the beginning of each of that player's upkeeps, if that card is exiled, remove a {k} counter from it. If the card has no {k} counters on it, the player puts it onto the stack as a copy of the original spell"
        ))
    }
}
