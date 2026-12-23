//! Exemptions from the legend rule (CR 704.5j): "The "legend rule" doesn't apply." (Mirror
//! Gallery), "The "legend rule" doesn't apply to tokens you control." (Cadric, Soul
//! Kindler). A permanent a static ability exempts isn't counted when the legend rule
//! looks for legendary permanents with the same name controlled by the same player.
//!
//! And the groups the rule applies to ([`same_name_groups`]): one for each name.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::{ObjectId, PlayerId};

/// `PlayerModification::Custom` name: the legend rule doesn't apply to permanents the
/// player controls (for the effect's duration).
pub const NOT_FOR_YOUR_PERMANENTS: &str = "legend rule doesn't apply to permanents you control";

/// Whether an active static ability exempts the permanent `id` from the legend rule.
pub fn exempt(g: &Game, id: ObjectId) -> bool {
    // "The "legend rule" doesn't apply to permanents you control this turn." (Hall of
    // Echoes): an effect on the permanent's controller.
    let controller = g.obj(id).controller;
    if g.player(controller)
        .has_mod(|m| matches!(m, PlayerModification::Custom(n) if n == NOT_FOR_YOUR_PERMANENTS))
    {
        return true;
    }
    g.statics.other.iter().any(|(src, ctl, e)| match e {
        StaticEffect::LegendRuleExempt(f) => {
            let ctx = Ctx::new(Some(*src), *ctl);
            g.matches(id, f, &ctx)
        }
        _ => false,
    })
}

/// The legendary permanents among `perms` (those on the battlefield, in order) the legend
/// rule finds with the same name controlled by the same player (CR 704.5j), by name: for each
/// name two or more of a player's legendary permanents have, that player, the name and those
/// permanents. "The same name" (CR 201.2a) joins permanents only through a name they all have
/// (register `legend-rule-groups-shared-names-transitively`), so a permanent with several names (Spy Kit's, CR
/// 612.7; interchangeable names, CR 201.3a) can be in several groups; names the same
/// permanents share are one group.
pub(crate) fn same_name_groups(
    g: &Game,
    perms: &[ObjectId],
) -> Vec<(PlayerId, String, Vec<ObjectId>)> {
    let mut by_player: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    for &id in perms {
        let o = g.obj(id);
        if !o.chars.is_legendary() || !o.chars.has_a_name() || exempt(g, id) {
            continue;
        }
        match by_player.iter_mut().find(|(p, _)| *p == o.controller) {
            Some((_, v)) => v.push(id),
            None => by_player.push((o.controller, vec![id])),
        }
    }
    let mut out: Vec<(PlayerId, String, Vec<ObjectId>)> = Vec::new();
    for (p, ids) in by_player {
        let chars = |id: &ObjectId| &g.obj(*id).chars;
        let mut add = |name: &str, sharing: Vec<ObjectId>| {
            if sharing.len() > 1 && !out.iter().any(|(q, _, v)| *q == p && *v == sharing) {
                out.push((p, name.to_string(), sharing));
            }
        };
        for id in &ids {
            for n in chars(id).names() {
                let sharing = ids.iter().copied().filter(|x| chars(x).has_name(n));
                add(n, sharing.collect());
            }
        }
        // Two objects with "all names of nonlegendary creature cards" (CR 612.7) also share
        // names none of the others has.
        let all: Vec<ObjectId> = ids
            .iter()
            .copied()
            .filter(|x| chars(x).all_creature_names)
            .collect();
        if let Some(first) = all.first().copied() {
            add(&chars(&first).name, all);
        }
    }
    // The players choose in APNAP order (CR 101.4), each in the order the last permanent of
    // each group is found.
    let turn_order = g.apnap();
    let place = |id: &ObjectId| perms.iter().position(|x| x == id);
    out.sort_by_key(|(p, _, v)| {
        (
            turn_order.iter().position(|q| q == p),
            v.last().and_then(place),
        )
    });
    out
}
