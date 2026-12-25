//! What caused a life gain (CR 119.9, 614.1a): "If a spell or ability would cause its
//! controller to gain life, ..." (Rain of Gore). The life gain is caused by the spell or
//! ability resolving, or whose cost is being paid ([`Game::event_cause`]), when that spell
//! or ability's controller is the player gaining life: a mana ability's too (Pristine
//! Talisman), and lifelink's from damage it deals (CR 702.15b). Lifelink's from combat damage
//! isn't ("This does not apply to life gain caused by combat damage from a creature with
//! lifelink."), nor is other life that no spell or ability gives.

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;

/// `Condition::Custom`, evaluated with the life gain event: the spell or ability causing it
/// is controlled by the player who would gain life.
pub const RESOLVING_CONTROLLER: &str = "life gain caused by a spell or ability of its controller";

struct LifeGainCause;

impl KeywordRules for LifeGainCause {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name != RESOLVING_CONTROLLER {
            return None;
        }
        let player = ctx.event.as_ref().and_then(|e| e.player);
        Some(player.is_some() && g.event_cause().and_then(|c| c.by) == player)
    }
}

inventory::submit! { KeywordRegistration(&LifeGainCause) }
