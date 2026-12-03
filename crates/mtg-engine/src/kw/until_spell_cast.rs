//! [`Duration::UntilSpellCast`]: effects that last "until a player casts a creature spell"
//! (Soul Sculptor) end as a matching spell becomes cast (CR 601.2i; Soul Sculptor's
//! rulings: it's an enchantment with no abilities only until then).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::Duration;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;

struct UntilSpellCast;

impl KeywordRules for UntilSpellCast {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn on_event(&self, g: &mut Game, ev: &Event) {
        let Event::SpellCast { spell, player, .. } = ev else {
            return;
        };
        let mut filters: Vec<crate::ability::Filter> = Vec::new();
        for d in g
            .effects
            .iter()
            .map(|e| &e.duration)
            .chain(g.rule_effects.iter().map(|e| &e.duration))
            .chain(g.player_effects.iter().map(|e| &e.duration))
            .chain(g.replacements.iter().map(|e| &e.duration))
        {
            if let Duration::UntilSpellCast(f) = d {
                if !filters.iter().any(|x| format!("{x:?}") == format!("{f:?}")) {
                    filters.push(f.clone());
                }
            }
        }
        if filters.is_empty() {
            return;
        }
        let ctx = Ctx::new(None, *player);
        let ended: Vec<String> = filters
            .iter()
            .filter(|f| g.matches(*spell, f, &ctx))
            .map(|f| format!("{f:?}"))
            .collect();
        if !ended.is_empty() {
            g.expire_effects(|d| {
                matches!(d, Duration::UntilSpellCast(f) if ended.contains(&format!("{f:?}")))
            });
        }
    }
}

inventory::submit! { KeywordRegistration(&UntilSpellCast) }
