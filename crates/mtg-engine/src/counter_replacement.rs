//! Replacement effects of countering a spell (CR 701.6, 614.1a): "If a spell or ability
//! you control would counter a spell, instead exile that spell and you may play that card
//! without paying its mana cost." (Guile; `ReplacementEvent::Countered` with
//! `ReplacementAction::Instead`).
//!
//! The counter event itself is replaced: a spell that can't be countered isn't affected
//! (it wouldn't be countered), the spell is never countered (no "countered" event), and
//! the instruction is performed with the spell as the event's object ("that spell"); the
//! countering spell or ability goes on resolving (Guile's rulings). Countering by a game
//! rule (CR 608.2b) isn't countering by a spell or ability. Only the static abilities of
//! permanents apply; the first one that applies replaces the event (CR 616.1: after it,
//! the spell isn't countered, so none of the others can apply).

use crate::ability::*;
use crate::eval::Ctx;
use crate::event_causes::Cause;
use crate::game::Game;
use crate::object::EventInfo;
use crate::types::*;

/// Applies a replacement effect to the spell `spell` being countered by `cause`. Returns
/// whether the counter event was replaced.
pub fn replace(g: &mut Game, spell: ObjectId, cause: Cause) -> bool {
    let Some(obj) = cause.obj else {
        return false;
    };
    let Some(by) = cause.by.or_else(|| g.try_obj(obj).map(|o| o.controller)) else {
        return false;
    };
    let found = g
        .statics
        .replacements
        .iter()
        .filter_map(|(s, c, _, a, d)| match (&d.event, &d.action) {
            (ReplacementEvent::Countered { what, by: who }, ReplacementAction::Instead(e)) => {
                let ctx = Ctx::new(Some(*s), *c);
                (g.matches(spell, what, &ctx) && g.player_filter_matches(who, by, &ctx))
                    .then(|| (*s, *c, (**e).clone(), a.clone()))
            }
            _ => None,
        })
        .next();
    let Some((src, ctl, effect, ability)) = found else {
        return false;
    };
    crate::structure::record(&ability, &g.obj(src).chars.name, "static");
    g.log(|g| {
        format!(
            "{} replaces countering {}",
            g.describe(src),
            g.describe(spell)
        )
    });
    let mut ctx = Ctx::new(Some(src), ctl);
    ctx.event = Some(EventInfo {
        object: Some(spell),
        player: Some(g.obj(spell).controller),
        ..Default::default()
    });
    g.exec(&effect, &mut ctx);
    true
}
