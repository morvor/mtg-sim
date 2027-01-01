//! The most tokens one creation makes: a limit of the engine's, not of the rules (register
//! `tokens-made-at-once-capped`). Each token is an object of its own, and what multiplies tokens
//! multiplies with the others, so thirty Doubling Seasons would make 2³⁰ of one.
//!
//! It's applied as the replacement effects of the creation have been applied
//! (`Game::replace_rec`): the events the creation became count towards it together
//! ([`crate::replacement::CreationChoices`]), in the order they were made, and once they have
//! come to that many the rest make none.

use crate::ability::Value;
use crate::eval::Ctx;
use crate::game::Game;

/// The most tokens one creation makes.
pub const MAX_TOKENS: u32 = 1 << 14;

/// The number of tokens the value `n` says to create (before any replacement effect).
pub(crate) fn amount_created(g: &Game, n: &Value, ctx: &Ctx) -> u32 {
    g.eval_value(n, ctx).clamp(0, u32::MAX as i64) as u32
}

/// Of `count` more tokens, those a creation makes that has made `made`; counts them.
pub(crate) fn within_limit(made: &mut u32, count: u32) -> u32 {
    let n = count.min(MAX_TOKENS.saturating_sub(*made));
    *made += n;
    n
}
