//! CR 701.17 Mill.
//!
//! * A player mills as many cards as they can (CR 701.17b); a player can't choose to mill
//!   more cards than their library has, or pay such a cost (see `draw_rules::can_choose`
//!   and the mill cost part).
//! * The milled cards are found wherever they went from the library, if that's a public
//!   zone (CR 701.17c): "the milled card" can be a card exiled instead.
//! * Replacement effects can change how many cards are milled ("If an opponent would mill
//!   one or more cards, they mill twice that many cards instead."); information about "the
//!   milled card" then comes from each of them, summed for a value (CR 701.17d). They go
//!   through the replacement pipeline (`Game::replace_action`).

use crate::ability::vars;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;

/// The cards a player milled.
#[derive(Clone, Debug, Default)]
pub struct Milled {
    /// Those an effect can find where they went (CR 701.17c).
    pub found: Vec<ObjectId>,
    /// Those a replacement effect revealed and put into a hidden zone, as they last existed in
    /// the library.
    pub seen: Vec<ObjectId>,
}

/// Records what milling `k` cards each did ("that many", "the milled cards", "when you do"),
/// for the players who milled `parts`.
pub(crate) fn note(ctx: &mut Ctx, k: u32, parts: Vec<Milled>) {
    // "Mill three cards. When you do, ...": only if each player milled that many (CR 701.17b;
    // Wick's Patrol's ruling).
    ctx.prev_happened = k > 0 && (parts.iter()).all(|m| (m.found.len() + m.seen.len()) as u32 >= k);
    let (mut all, mut unfindable) = (Vec::new(), Vec::new());
    for m in parts {
        all.extend(m.found);
        // "If two cards that share a color were milled this way" asks about these too, as they
        // last existed, but nothing can move them or read their mana value (CR 701.17c,
        // `zones::milled_out_of_sight`; register
        // `milled-card-revealed-into-a-hidden-zone-still-counts`).
        unfindable.extend(m.seen);
    }
    // "From among them", "the milled cards" (`dig_steps.rs`).
    crate::dig_steps::set_dug(ctx, all.iter().map(|o| Entity::Object(*o)).collect());
    all.extend(unfindable);
    ctx.set_prev_value(all.len() as i64);
    ctx.set_var(vars::IT, all.into_iter().map(Entity::Object).collect());
}

/// `Condition::Custom`: "if two cards that share all their card types were milled this
/// way" (Demonic Covenant): the milled cards (`vars::IT`, CR 701.17c) are two with the same
/// set of card types (CR 205.2a; supertypes and subtypes don't count).
pub const TWO_MILLED_SHARE_ALL_TYPES: &str = "mill:two milled cards share all their card types";
/// `Condition::Custom`: "if two cards that share a card type were milled this way" (The
/// Tale of Tamiyo).
pub const TWO_MILLED_SHARE_A_TYPE: &str = "mill:two milled cards share a card type";

/// `Condition::Custom` conditions of this module.
pub fn custom_condition(g: &Game, name: &str, ctx: &crate::eval::Ctx) -> Option<bool> {
    if name != TWO_MILLED_SHARE_ALL_TYPES && name != TWO_MILLED_SHARE_A_TYPE {
        return None;
    }
    let milled: Vec<ObjectId> = ctx
        .vars
        .get(&crate::ability::vars::IT)
        .map(|v| v.iter().filter_map(|e| e.object()).collect())
        .unwrap_or_default();
    let [a, b] = milled.as_slice() else {
        return Some(false);
    };
    let (ta, tb) = (g.obj(*a).chars.card_types, g.obj(*b).chars.card_types);
    Some(if name == TWO_MILLED_SHARE_ALL_TYPES {
        ta == tb
    } else {
        ta.intersects(tb)
    })
}
