//! "a modular triggered ability" (Zabaz, the Glimmerwasp): whether the spell or ability
//! resolving is a triggered ability of a keyword, the one the keyword's rule defines
//! (modular's "When this permanent is put into a graveyard from the battlefield, you may
//! put a +1/+1 counter on target artifact creature for each +1/+1 counter on this
//! permanent", CR 702.43a). See `oracle::patterns::keyword_trigger_counters`.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::AbilityKind;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::StackKind;
use crate::oracle::patterns::keyword_trigger_counters::KEYWORD_TRIGGER_RESOLVING;

/// Whether an ability's text is that of keyword `k` ("Modular 1", "Modular—Sunburst"):
/// the abilities a keyword expands into keep the keyword's text.
fn is_keyword_text(text: &str, k: KeywordKind) -> bool {
    text.strip_prefix(k.name()).is_some_and(|r| {
        r.is_empty() || r.starts_with(' ') || r.starts_with('—') || r.starts_with(" —")
    })
}

/// Whether the resolving spell or ability is a triggered ability of keyword `k`.
pub fn keyword_trigger_resolving(g: &Game, k: KeywordKind) -> bool {
    g.resolving.and_then(|r| g.try_obj(r)).is_some_and(|o| {
        matches!(
            o.stack.as_deref().map(|s| &s.kind),
            Some(StackKind::Triggered { ability, .. })
                if matches!(ability.kind, AbilityKind::Triggered(_))
                    && is_keyword_text(&ability.text, k)
        )
    })
}

struct KeywordTriggerResolving;

impl KeywordRules for KeywordTriggerResolving {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_condition(&self, g: &Game, name: &str, _ctx: &Ctx) -> Option<bool> {
        let k = name.strip_prefix(KEYWORD_TRIGGER_RESOLVING)?;
        let k = KeywordKind::ALL.iter().copied().find(|x| x.name() == k)?;
        Some(keyword_trigger_resolving(g, k))
    }
}

inventory::submit! { KeywordRegistration(&KeywordTriggerResolving) }
