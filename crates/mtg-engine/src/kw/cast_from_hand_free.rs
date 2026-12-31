//! "You may cast a spell with mana value N or less from your hand without paying its mana
//! cost." (the Expertise cycle): as the spell resolves, its controller may cast a card
//! from their hand without paying its mana cost (an alternative cost, CR 118.9), ignoring
//! timing permissions, if the spell it would become has mana value N or less. The
//! permission looks only at the characteristics of the spell as it would be cast
//! (CR 601.3e): one half of a split card or one door of a Room, each judged by its own
//! mana value (CR 709.3a), with any X in its mana cost 0 (CR 107.3b).
//!
//! The effect is an `Effect::Custom` named by [`effect_name`]; the oracle phrase is parsed
//! in `oracle/patterns/r601_cast_from_hand_free.rs`.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::vars;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::{Entity, ObjectId};

const PREFIX: &str = "cast from hand free with mana value at most:";
const PREFIX_TARGET: &str = "cast from hand free with mana value at most that of target:";

/// The `Effect::Custom` name of "you may cast a spell with mana value `max` or less from
/// your hand without paying its mana cost".
pub fn effect_name(max: u32) -> String {
    format!("{PREFIX}{max}")
}

/// The `Effect::Custom` name of "you may cast a spell with equal or lesser mana value
/// from your hand without paying its mana cost" (Reinterpret): at most the mana value of
/// the object chosen in target slot `slot` (as it last existed, if it's gone).
pub fn effect_name_target(slot: u8) -> String {
    format!("{PREFIX_TARGET}{slot}")
}

pub struct CastFromHandFree;

impl KeywordRules for CastFromHandFree {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(max) = greatest(g, name, ctx) else {
            return false;
        };
        if let Some(max) = max {
            cast_from_hand(g, ctx, max);
        }
        true
    }

    /// "You may cast a spell ... from your hand": not if none could be cast (CR 608.2d).
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        let max = greatest(g, name, ctx)?;
        let any = |max| offers(g, ctx, max).iter().any(|(_, ways)| !ways.is_empty());
        Some(max.is_some_and(any))
    }
}

/// The greatest mana value the instruction `name` allows: `None` if it isn't one of these,
/// `Some(None)` if it refers to an object that was never there.
fn greatest(g: &Game, name: &str, ctx: &Ctx) -> Option<Option<u32>> {
    if let Some(slot) = name.strip_prefix(PREFIX_TARGET) {
        let slot: usize = slot.parse().ok()?;
        let target = ctx.targets.get(slot);
        let target = target.and_then(|t| t.iter().find_map(|e| e.object()));
        // The spell may have left the stack: its last known mana value.
        return Some(target.map(|o| g.mana_value_of(o)));
    }
    Some(Some(name.strip_prefix(PREFIX)?.parse().ok()?))
}

/// The cards in the controller's hand with the ways each could be cast as a spell with mana
/// value `max` or less (none for a card that can't).
fn offers(g: &Game, ctx: &Ctx, max: u32) -> Vec<(ObjectId, Vec<crate::casting::NamedWay>)> {
    let p = ctx.controller;
    let hand = g.player(p).hand.iter().copied();
    let ways = |c| crate::casting::free_cast_options(g, p, c, |mv| mv <= max);
    hand.map(|c| (c, ways(c))).collect()
}

/// The controller may cast a card from their hand as a spell with mana value `max` or
/// less without paying its mana cost: they choose a card (or none), then, if it could be
/// cast as more than one such spell (each half of a split card, each door of a Room),
/// which one. "If you do" after it asks whether a spell was cast.
fn cast_from_hand(g: &mut Game, ctx: &mut Ctx, max: u32) {
    ctx.prev_happened = false;
    g.recompute();
    let offers = offers(g, ctx, max);
    // Choosing none (the default) is declining: it's "you may".
    let prompt =
        format!("Cast a spell with mana value {max} or less from your hand for free (or none)");
    let p = ctx.controller;
    if let Some(spell) = crate::spell_choice::cast_one_of(g, p, ctx.source, &prompt, offers) {
        ctx.prev_happened = true;
        // CR 400.7h: other parts of the effect can find the spell cast this way.
        ctx.set_var(vars::IT, vec![Entity::Object(spell)]);
    }
}

inventory::submit! { KeywordRegistration(&CastFromHandFree) }
