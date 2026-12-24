//! "If ~ would enter, sacrifice two untapped lands instead. If you do, put ~ onto the
//! battlefield." (Lotus Vale, Scorched Ruins) and "Sacrifice two Swamps. If you can't, ..."
//! (Infernal Denizen, Lich): what "if you do" and "if you can't" refer to is a cost (CR
//! 118.12), paid only if all of it can be (CR 118.3). This counts the permanents that can be
//! sacrificed for it (`oracle/patterns/replacement_bodies.rs`, `conditions_this_way.rs`).

use super::{KeywordRegistration, KeywordRules};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::oracle::patterns::replacement_bodies::CAN_BE_SACRIFICED;
use crate::types::*;

pub struct WholeSacrifice;

impl KeywordRules for WholeSacrifice {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        if name != CAN_BE_SACRIFICED {
            return None;
        }
        let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
        Some(
            g.obj(id).controller == ctx.controller
                && !g.sacrifice_forbidden(id, cause.as_ref())
                // CR 614.13a: nothing entering or leaving a zone at the same time.
                && !crate::zones::changing_zones_with_entering(g, id),
        )
    }
}

inventory::submit! { KeywordRegistration(&WholeSacrifice) }
