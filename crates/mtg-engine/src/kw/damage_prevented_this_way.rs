//! `Value::Custom` [`DAMAGE_PREVENTED_THIS_WAY`]: "for each 1 damage prevented this way",
//! read by a delayed triggered ability its spell created along with a prevention shield
//! ("Prevent the next 3 damage that would be dealt to target creature this turn. At the
//! beginning of the next end step, put a +0/+1 counter on that creature for each 1 damage
//! prevented this way.", Sacred Boon; Scars of the Veteran): the total damage the
//! prevention effects of the ability's source have prevented (CR 615.13: each
//! `Event::DamagePrevented` names the prevention effect's source), this turn and in the
//! turns kept before it. One delayed triggered ability puts all the counters (CR 603.7a:
//! it's created as the spell resolves), however many times the shield prevents damage.

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;

/// `Value::Custom`: the damage the prevention effects of the source have prevented.
pub const DAMAGE_PREVENTED_THIS_WAY: &str = "damage prevented by the source's prevention effects";

struct DamagePreventedThisWay;

impl KeywordRules for DamagePreventedThisWay {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_value(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<i64> {
        if name != DAMAGE_PREVENTED_THIS_WAY {
            return None;
        }
        let Some(src) = ctx.source else {
            return Some(0);
        };
        let events = g
            .past_turns
            .iter()
            .flat_map(|t| t.events.iter())
            .chain(g.turn_events.iter());
        Some(
            events
                .map(|e| match e {
                    Event::DamagePrevented {
                        amount,
                        by: Some(b),
                        ..
                    } if *b == src => i64::from(*amount),
                    _ => 0,
                })
                .sum(),
        )
    }
}

inventory::submit! { KeywordRegistration(&DamagePreventedThisWay) }
