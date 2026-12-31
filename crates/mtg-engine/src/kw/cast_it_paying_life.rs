//! "You may cast that card by paying life equal to the spell's mana value rather than
//! paying its mana cost." (Bismuth Mindrender, after "that player exiles cards from the top
//! of their library until they exile a nonland card"): as the ability resolves, its
//! controller may cast the card (CR 608.2g) for an alternative cost (CR 118.9) of life
//! equal to the mana value of the spell it would become (CR 601.3e; X is 0, CR 107.3b).
//! That's the only way to cast it this way — not for its mana cost nor for another
//! alternative cost (CR 118.9a); additional costs may (or, if mandatory, must) be paid.
//! Life can be paid only by a player whose life total is at least that amount (CR 119.4).
//! The card is `vars::IT` ("you may" is the `Effect::May` around it); the oracle phrase is
//! parsed in
//! `oracle/patterns/cast_it_paying_life.rs`.

use super::cast_paying_life::ways_paying_life;
use super::{KeywordRegistration, KeywordRules};
use crate::ability::vars;
use crate::casting::NamedWay;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::{Entity, ObjectId};

/// The `Effect::Custom` name.
pub const CAST_IT_PAYING_LIFE: &str = "cast that card paying life equal to its mana value";
/// The `CastMethod::Alternative` id of paying life equal to the spell's mana value.
const PAY_LIFE_METHOD: u64 = 0x11FE_0118_0019;

pub struct CastItPayingLife;

impl KeywordRules for CastItPayingLife {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != CAST_IT_PAYING_LIFE {
            return false;
        }
        ctx.prev_happened = false;
        g.recompute();
        let Some((card, ways)) = offer(g, ctx) else {
            return true;
        };
        let p = ctx.controller;
        let spell = crate::casting::cast_in_one_of(g, p, card, ways, "Choose which spell to cast");
        if let Ok(spell) = spell {
            ctx.prev_happened = true;
            // CR 400.7h: other parts of the effect can find the spell cast this way.
            ctx.set_var(vars::IT, vec![Entity::Object(spell)]);
        }
        true
    }

    /// "You may cast that card by paying life": not if it couldn't be cast (CR 608.2d).
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        (name == CAST_IT_PAYING_LIFE)
            .then(|| offer(g, ctx).is_some_and(|(_, ways)| !ways.is_empty()))
    }
}

/// The card, with the ways the controller could cast it (none if they can't).
fn offer(g: &Game, ctx: &Ctx) -> Option<(ObjectId, Vec<NamedWay>)> {
    let cards = ctx.var_objects(vars::IT);
    let card = cards.into_iter().find(|c| g.is_live(*c))?;
    let ways = ways_paying_life(g, ctx.controller, card, PAY_LIFE_METHOD, |_| true);
    Some((card, ways))
}

inventory::submit! { KeywordRegistration(&CastItPayingLife) }
