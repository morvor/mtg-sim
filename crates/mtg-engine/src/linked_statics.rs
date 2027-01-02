//! What the static abilities of copies say of a choice, or of the cards exiled with their source.
//!
//! [`crate::game::ActiveStatics`] lists the restrictions, cost changes and other rules that static
//! abilities make, each with its source but without its ability's link. Those who read them look up
//! "the chosen name" and "the exiled card" under no link, where printed abilities have them (CR
//! 607.2a, 607.2d). The abilities of a copy, and those an object acquires from another, have a link
//! of their own (CR 607.5, 707.7), under which the choice was made and the card exiled: in what
//! they do, that takes the place of the words as they're collected, which is done anew each time
//! characteristics are computed. If nothing was chosen or exiled for them, there's nothing (CR
//! 607.5a), whatever was for abilities the object had before.

use crate::ability::*;
use crate::choices::CHOSEN_NAMES;
use crate::eval::Ctx;
use crate::game::Game;
use crate::kw::spell_cost_grammar::{colors_it_is, CHOSEN_COLORS_IT_IS};
use serde_json::{json, Value as J};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// What the static ability `a` does (`effect`), with what's linked to it in place if it has a link
/// of its own and refers to anything. `ctx` is its source's, with that link. None if it does
/// nothing: there's no "nearest opponent in the chosen direction" if no direction was chosen.
pub(crate) fn with_linked<'a>(
    g: &Game,
    a: &AbilityDef,
    effect: &'a StaticEffect,
    ctx: &Ctx,
) -> Option<Cow<'a, StaticEffect>> {
    // The effects that refer to something, as data, by their ability's uid.
    static REFERRING: OnceLock<Mutex<HashMap<u64, Option<J>>>> = OnceLock::new();
    if ctx.link == 0 {
        return Some(Cow::Borrowed(effect));
    }
    let data = {
        let known = REFERRING.get_or_init(Default::default);
        let mut known = known.lock().unwrap_or_else(|e| e.into_inner());
        let data = || serde_json::to_value(effect).ok().filter(refers);
        known.entry(a.uid).or_insert_with(data).clone()
    };
    let Some(mut data) = data else {
        return Some(Cow::Borrowed(effect));
    };
    put_in(&mut data, g, ctx);
    serde_json::from_value(data).ok().map(Cow::Owned)
}

/// A reference to something linked: a filter ("of the chosen type", "exiled with ~"), the names
/// two players chose (Null Chamber), how many of the chosen colors a spell is (Seal of the
/// Guildpact), a player or a direction.
enum Linked {
    Objects(Filter),
    ChosenNames,
    ChosenColorsItIs,
    ChosenPlayer,
    ChosenDirection,
}

/// The reference `v` is, if it's one.
fn reference(v: &J) -> Option<Linked> {
    let filter = match v {
        J::String(s) => matches!(
            s.as_str(),
            "ChosenColor"
                | "ChosenType"
                | "ChosenName"
                | "ChosenCardType"
                | "LinkedChosenColor"
                | "LinkedChosenCreatureType"
                | "ManaValueOfChosenQuality"
        ),
        J::Object(m) if m.len() == 1 => {
            let (kind, of) = m.iter().next()?;
            match (kind.as_str(), of) {
                ("Ref", J::String(who)) if who == "ChosenOpponent" => {
                    return Some(Linked::ChosenPlayer)
                }
                ("side", J::String(side)) if side == "Chosen" => {
                    return Some(Linked::ChosenDirection)
                }
                ("Custom", J::String(name)) => {
                    return match name.as_str() {
                        CHOSEN_NAMES => Some(Linked::ChosenNames),
                        CHOSEN_COLORS_IT_IS => Some(Linked::ChosenColorsItIs),
                        _ => None,
                    }
                }
                ("In", J::String(which)) => matches!(which.as_str(), "Linked" | "LinkedNoted"),
                ("ControlledBy", J::String(who)) => who == "Chosen",
                ("ManaValue" | "Power" | "Toughness", J::Array(cmp)) => {
                    cmp.get(1).is_some_and(|n| n == "Chosen")
                }
                _ => false,
            }
        }
        _ => false,
    };
    let filter = filter.then(|| serde_json::from_value(v.clone()).ok())?;
    filter.map(Linked::Objects)
}

fn refers(v: &J) -> bool {
    reference(v).is_some()
        || match v {
            J::Object(m) => m.values().any(refers),
            J::Array(a) => a.iter().any(refers),
            _ => false,
        }
}

/// Puts what's linked in place of each reference in `v`.
fn put_in(v: &mut J, g: &Game, ctx: &Ctx) {
    let found = match reference(v) {
        Some(Linked::Objects(Filter::In(which))) => {
            serde_json::to_value(Filter::Objects(g.eval_sel_objects(&which, ctx)))
        }
        Some(Linked::Objects(mut f)) => {
            crate::choices::lock_filter(g, &mut f, ctx);
            serde_json::to_value(f)
        }
        Some(Linked::ChosenNames) => {
            let chosen = g.source_choices(ctx).map(|c| c.list.clone());
            let named = chosen.unwrap_or_default().into_iter().map(Filter::Named);
            serde_json::to_value(Filter::Or(named.collect()))
        }
        Some(Linked::ChosenColorsItIs) => {
            let chosen = g.source_choices(ctx).and_then(|c| c.colors);
            serde_json::to_value(colors_it_is(chosen.unwrap_or_default()))
        }
        Some(Linked::ChosenPlayer) => {
            let chosen = g.source_choices(ctx).and_then(|c| c.player);
            let nobody = || PlayerFilter::Not(Box::new(PlayerFilter::Any));
            serde_json::to_value(chosen.map_or_else(nobody, PlayerFilter::Is))
        }
        // (Data without a side is no effect at all.)
        Some(Linked::ChosenDirection) => {
            let chosen = g.source_choices(ctx).and_then(crate::seats::chosen_side);
            Ok(chosen.map_or(J::Null, |side| json!({ "side": side })))
        }
        None => {
            match v {
                J::Object(m) => m.values_mut().for_each(|x| put_in(x, g, ctx)),
                J::Array(a) => a.iter_mut().for_each(|x| put_in(x, g, ctx)),
                _ => {}
            }
            return;
        }
    };
    *v = found.unwrap_or(J::Null);
}
