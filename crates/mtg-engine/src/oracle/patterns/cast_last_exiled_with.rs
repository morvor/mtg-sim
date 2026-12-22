//! "Spend this mana only to cast the last card exiled with ~." after an instruction that
//! adds mana (Ice Cauldron): a spending restriction to the spell cast as the card the
//! mana's source exiled most recently (`kw/last_exiled_with.rs`).

use super::FollowupPattern;
use crate::ability::*;
use crate::mana::{ManaRestriction, SpendFilter};
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

fn last_exiled_with(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(l).trim() != "spend this mana only to cast the last card exiled with ~" {
        return false;
    }
    let r = ManaRestriction::CastSpell(SpendFilter::new(Filter::Custom(
        crate::kw::last_exiled_with::LAST_EXILED_WITH.into(),
    )));
    let mut e = prev.clone();
    if !super::mana_restrictions::restrict(&mut e, &r) {
        return false;
    }
    *prev = e;
    true
}

inventory::submit! { FollowupPattern { name: "spend this mana only to cast the last card exiled with ~", priority: 95, apply: last_exiled_with } }
