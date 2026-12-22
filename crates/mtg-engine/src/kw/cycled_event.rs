//! "... and it wasn't cycled" (Abandoned Sarcophagus): a condition on a zone-change event
//! (a replacement's `ReplacementEvent::Where`) that the card is being cycled: discarded to
//! pay the activation cost of a cycling ability of its own while that ability is being
//! activated (CR 702.29c: "When you cycle this card" means "When you discard this card to
//! pay an activation cost of a cycling ability."; typecycling abilities are cycling
//! abilities, CR 702.29f, derived under the same name, `kw::cycling::CYCLING`). A card
//! discarded to pay the cost of another ability of its own isn't cycled. Parsed in
//! `oracle/patterns/cast_cycled_replacement.rs`.

use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};

/// `Condition::Custom`: the card the event moves is being discarded to pay the cost of its
/// own cycling ability (it's being cycled).
pub const CYCLED: &str = "event: the card is being cycled";

struct Cycled;

impl KeywordRules for Cycled {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name != CYCLED {
            return None;
        }
        let Some(ev) = &ctx.event else {
            return Some(false);
        };
        let Some(card) = ev.object else {
            return Some(false);
        };
        // The ability being activated (the innermost, CR 602.2) is a cycling ability of
        // the card, and the discard pays its cost.
        let cycling = g.special.activating.last().is_some_and(|&(_, src, uid)| {
            src == card
                && g.try_obj(src).is_some_and(|o| {
                    o.chars
                        .abilities
                        .iter()
                        .any(|a| a.uid == uid && a.text == crate::kw::cycling::CYCLING)
                })
        });
        Some(ev.cause == Some(MoveCause::Discard) && ev.other == Some(card) && cycling)
    }
}

inventory::submit! { KeywordRegistration(&Cycled) }
