//! "For each Aura and Equipment you control, you may attach it to a creature you control."
//! (Inventory Management): each of those permanents, one at a time, may become attached
//! to an object its controller chooses among those it could legally be attached to
//! (CR 701.3a–b). The oracle pattern is in `oracle/patterns/a701_attach_each.rs`.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

/// The variable holding the permanent being attached (see [`attach_each`]).
pub const ATTACHING: Var = vars::USER + 1703;
/// `Filter::Custom`: an object the permanent in [`ATTACHING`] could legally be attached to.
pub const CAN_ATTACH_IT: &str = "attach each: can attach it";

/// "For each [what], [you may] attach it to [a to]": for each permanent in `what`, its
/// controller (the ability's controller) chooses an object matching `to` it could legally
/// be attached to, and attaches it.
pub fn attach_each(what: Filter, to: Filter, optional: bool) -> Effect {
    let attach = Effect::Attach {
        what: Sel::Var(ATTACHING),
        to: Sel::Choose {
            chooser: PlayerRef::You,
            filter: Filter::and(vec![
                to,
                Filter::InZone(ZoneKind::Battlefield),
                Filter::Custom(CAN_ATTACH_IT.into()),
            ]),
            count: Value::c(1),
            up_to: false,
            store: None,
        },
    };
    Effect::ForEach {
        sel: Sel::All(Filter::and(vec![
            what,
            Filter::InZone(ZoneKind::Battlefield),
        ])),
        var: ATTACHING,
        effect: Box::new(if optional {
            Effect::May {
                who: PlayerRef::You,
                effect: Box::new(attach),
            }
        } else {
            attach
        }),
    }
}

/// `Effect::Custom` name prefix: attach each permanent in [`ATTACHING`] to a player of the
/// controller's choice, followed by the kind of player ("opponent" or "player").
pub const ATTACH_TO_PLAYER: &str = "attach each to a player:";

/// "For each [what], attach it to an opponent of your choice" (The Unluckiest
/// Planeswalker): the ability's controller chooses for each Aura, whoever controls it, an
/// opponent it could legally enchant (CR 303.4a, 701.3a); then all of them move at the same
/// time (CR 608.2f). The choices aren't targets. An Aura no opponent could be enchanted by
/// stays where it is (CR 701.3b).
pub fn attach_each_to_player(what: Filter, to: PlayerFilter) -> Option<Effect> {
    let to = match to {
        PlayerFilter::Opponent => "opponent",
        PlayerFilter::Any => "player",
        _ => return None,
    };
    Some(Effect::Seq(vec![
        Effect::Store {
            var: ATTACHING,
            sel: Sel::All(Filter::and(vec![
                what,
                Filter::InZone(ZoneKind::Battlefield),
            ])),
        },
        Effect::Custom(format!("{ATTACH_TO_PLAYER}{to}").into()),
    ]))
}

fn attach_to_chosen_players(g: &mut Game, opponents: bool, ctx: &mut Ctx) {
    let auras: Vec<ObjectId> = ctx
        .vars
        .get(&ATTACHING)
        .map(|v| v.iter().filter_map(|e| e.object()).collect())
        .unwrap_or_default();
    let mut moves = Vec::new();
    for aura in g.all_present(auras) {
        let legal: Vec<Entity> = g
            .apnap()
            .into_iter()
            .filter(|p| !opponents || g.are_opponents(ctx.controller, *p))
            .map(Entity::Player)
            .filter(|p| crate::attach::can_attach(g, aura, *p))
            .collect();
        let chosen = if legal.len() > 1 {
            let prompt = format!("Choose a player to attach {} to", g.describe(aura));
            g.ask_entities(ctx.controller, Some(aura), &prompt, legal.clone(), 1, 1)
                .into_iter()
                .find(|c| legal.contains(c))
        } else {
            None
        };
        if let Some(p) = chosen.or(legal.first().copied()) {
            moves.push((aura, p));
        }
    }
    let attached = g.attach_together(moves);
    ctx.prev_happened = !attached.is_empty();
}

pub struct AttachEach;

impl KeywordRules for AttachEach {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(to) = name.strip_prefix(ATTACH_TO_PLAYER) else {
            return false;
        };
        attach_to_chosen_players(g, to == "opponent", ctx);
        true
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        if name != CAN_ATTACH_IT {
            return None;
        }
        let it = ctx.vars.get(&ATTACHING).and_then(|v| v.first().copied());
        Some(match it {
            Some(Entity::Object(o)) => {
                o != id && crate::attach::can_attach(g, o, Entity::Object(id))
            }
            _ => false,
        })
    }
}

inventory::submit! { KeywordRegistration(&AttachEach) }
