//! Object qualities and instructions for cards5-choices-players' choice grammar:
//!
//! - "other spells and/or abilities" (Boltbender): a spell or ability on the stack other
//!   than the one resolving;
//! - "You choose the name of a nonland card revealed this way." (Alhammarret, High
//!   Arbiter, after "each opponent reveals their hand"): the controller chooses one of the
//!   names of those cards, kept as the source's chosen name (CR 607.2d); with no such
//!   card, no name is chosen (CR 607.5a).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::Sel;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::types::*;

/// `Filter::Custom` name: the same object, still on the battlefield ("the chosen
/// permanents are still on the battlefield": not one that left, CR 400.7).
pub const STILL_ON_BATTLEFIELD: &str = "choices5:still on the battlefield";

/// `Effect::Custom` name: "choose a card type shared among two exiled cards used to craft
/// it" (Eye of Ojer Taq // Apex Observatory): a card type every exiled card used to craft
/// the source has (CR 702.167c), kept as the source's chosen card type (CR 607.2d); none
/// if they share none.
pub const CHOOSE_TYPE_SHARED_BY_CRAFT_MATERIALS: &str =
    "choices5:choose a card type shared among the exiled cards used to craft it";

/// `Condition::Custom` name: the card the last exile of the top card exiled
/// (`vars::DUG`) has the same name as another of the cards kept in
/// `oracle::patterns::loops_5::EXILED_BY_PASSES` (Tainted Pact).
pub const SAME_NAME_AS_ANOTHER_EXILED: &str =
    "choices5:has the same name as another card exiled this way";
/// `Condition::Custom` name: two of the cards kept in
/// `oracle::patterns::loops_5::EXILED_BY_PASSES` have the same name.
pub const TWO_EXILED_SHARE_A_NAME: &str = "choices5:two cards exiled this way have the same name";

/// `Effect::Custom` name prefix: adds what the previous instruction affected (as it is now,
/// e.g. the cards it exiled) to the variable whose number follows.
pub const KEEP_AFFECTED: &str = "choices5:keep what was just affected:";

/// The instruction keeping what the previous one affected in `var`.
pub fn keep_affected(var: crate::ability::Var) -> crate::ability::Effect {
    crate::ability::Effect::Custom(format!("{KEEP_AFFECTED}{var}").into())
}

/// `Condition::Custom` name: the player being iterated over is neither a player the spell
/// that caused the ability to trigger ("that spell") targets nor the controller of a
/// permanent it targets ("for each other opponent", Zevlor, Elturel Exile).
pub const NOT_THAT_SPELLS_TARGET_PLAYER: &str = "choices5:not the player that spell targets";
/// `Effect::Custom` name: you choose the iterated player or a permanent they control that
/// spell could target, and copy that spell, the copy targeting it (CR 707.10c).
pub const COPY_TARGETING_PLAYER_OR_PERMANENT: &str =
    "choices5:choose that player or a permanent they control; copy that spell targeting it";
/// `Effect::Custom` name: after [`COPY_TARGETING_PLAYER_OR_PERMANENT`] for each of the
/// players, the copies it made are one copy event: the copies an effect adds to it
/// (Twinning Staff) are made now, once (`copy::additional_copies`), and all of them, which
/// are put onto the stack at the same time, are put there in the order their controller
/// chooses (CR 405.3).
pub const ORDER_COPIES_MADE: &str = "choices5:order the copies made for each player";
/// The copies [`COPY_TARGETING_PLAYER_OR_PERMANENT`] made, over the players.
pub const COPIES_MADE: crate::ability::Var = crate::ability::vars::USER + 9544;

/// `Condition::Custom` name: the player being iterated over is a defending player (CR
/// 506.2, 802.2: with several, each of them).
pub const IS_DEFENDING_PLAYER: &str = "choices5:is a defending player";

/// `Filter::Custom` name: an object the spell that caused the ability to trigger ("that
/// spell") could target (CR 115.1, 707.10c): a legal target for each of its instances of
/// the word "target".
pub const THAT_SPELL_COULD_TARGET: &str = "choices5:that spell could target";

/// `Filter::Custom` name: not the resolving spell or ability itself.
pub const NOT_RESOLVING: &str = "choices5:not the resolving spell or ability";

/// `Effect::Custom` name prefix: choose the name of one of the cards (a JSON `Sel`
/// follows) for the source.
pub const NAME_AMONG: &str = "choices5:choose the name of one of:";

/// The instruction choosing a name among `cards`.
pub fn name_among(cards: &Sel) -> Option<crate::ability::Effect> {
    let json = serde_json::to_string(cards).ok()?;
    Some(crate::ability::Effect::Custom(
        format!("{NAME_AMONG}{json}").into(),
    ))
}

/// The cards a [`NAME_AMONG`] instruction chooses a name among.
pub fn name_among_cards(name: &str) -> Option<Sel> {
    serde_json::from_str(name.strip_prefix(NAME_AMONG)?).ok()
}

pub struct Choices5Filters;

impl KeywordRules for Choices5Filters {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if let Some(var) = name
            .strip_prefix(KEEP_AFFECTED)
            .and_then(|v| v.parse::<crate::ability::Var>().ok())
        {
            let mut kept = ctx.vars.get(&var).cloned().unwrap_or_default();
            for e in ctx.prev_affected.clone() {
                if !kept.contains(&e) {
                    kept.push(e);
                }
            }
            ctx.set_var(var, kept);
            return true;
        }
        if name == COPY_TARGETING_PLAYER_OR_PERMANENT {
            let spell = ctx.event.as_ref().and_then(|e| e.spell.or(e.object));
            let (Some(spell), Some(p)) = (spell, ctx.iter_player) else {
                return true;
            };
            // A spell countered (or otherwise gone) by now is still copied, as it last
            // existed on the stack (CR 707.10; Zevlor's ruling): `copy_with_target`
            // checks that it can be.
            let mut cands: Vec<Entity> = vec![Entity::Player(p)];
            cands.extend(
                g.permanents()
                    .filter(|o| o.controller == p)
                    .map(|o| Entity::Object(o.id))
                    .collect::<Vec<_>>(),
            );
            cands.retain(|e| crate::copy_rules::legal_for_each_target(g, spell, *e));
            if cands.is_empty() {
                return true;
            }
            let pick = g.ask_entities(
                ctx.controller,
                ctx.source,
                "Choose the copy's target",
                cands.clone(),
                1,
                1,
            );
            let Some(t) = pick.first().copied().or(cands.first().copied()) else {
                return true;
            };
            let copy = crate::copy_rules::copy_with_target(g, spell, ctx.controller, vec![t]);
            if let Some(copy) = copy {
                // The copies an effect adds come once, with all of them
                // (`ORDER_COPIES_MADE`).
                let mut made = ctx.vars.get(&COPIES_MADE).cloned().unwrap_or_default();
                made.push(Entity::Object(copy));
                ctx.set_var(COPIES_MADE, made);
            }
            return true;
        }
        if name == ORDER_COPIES_MADE {
            let mut copies: Vec<ObjectId> = ctx
                .vars
                .get(&COPIES_MADE)
                .map(|v| v.iter().filter_map(|e| e.object()).collect())
                .unwrap_or_default();
            // One copy event for all the players: "for each other opponent, ..., copy
            // that spell" copies it one or more times (`copy::additional_copies`).
            let spell = ctx.event.as_ref().and_then(|e| e.spell.or(e.object));
            if let (Some(spell), false) = (spell, copies.is_empty()) {
                copies.extend(crate::copy::additional_copies(g, spell, ctx.controller));
            }
            crate::copy::order_copies(g, ctx.controller, &copies);
            return true;
        }
        if name == CHOOSE_TYPE_SHARED_BY_CRAFT_MATERIALS {
            choose_type_shared_by_materials(g, ctx);
            return true;
        }
        let Some(cards) = name_among_cards(name) else {
            return false;
        };
        let Some(src) = ctx.source else {
            return true;
        };
        let mut names: Vec<String> = Vec::new();
        for id in g.resolve_objects(&cards, ctx) {
            let n = g.obj(id).chars.name.to_string();
            if !n.is_empty() && !names.contains(&n) {
                names.push(n);
            }
        }
        names.sort();
        if names.is_empty() {
            return true;
        }
        let i = g.ask_option(
            ctx.controller,
            Some(src),
            "Choose a card name",
            names.clone(),
        );
        let n: smol_str::SmolStr = names.get(i).unwrap_or(&names[0]).into();
        g.objects[src.0 as usize].choices.card_name = Some(n.clone());
        crate::choices::own_choice(ctx, |then| then.card_name = Some(n));
        g.dirty = true;
        true
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        let exiled = || -> Vec<ObjectId> {
            ctx.vars
                .get(&crate::oracle::patterns::loops_5::EXILED_BY_PASSES)
                .map(|v| v.iter().filter_map(|e| e.object()).collect())
                .unwrap_or_default()
        };
        // Names, as cards have them (CR 201.2; a nameless object shares none).
        let named = |id: ObjectId| -> Option<smol_str::SmolStr> {
            let n = g.obj(id).chars.name.clone();
            (!n.is_empty()).then_some(n)
        };
        if name == NOT_THAT_SPELLS_TARGET_PLAYER {
            let Some(p) = ctx.iter_player else {
                return Some(false);
            };
            let spell = ctx.event.as_ref().and_then(|e| e.spell.or(e.object));
            let targets: Vec<Entity> = spell
                .and_then(|s| g.obj(s).stack.as_deref())
                .map(|si| {
                    si.chosen
                        .iter()
                        .flat_map(|m| m.targets.iter().flatten().copied())
                        .collect()
                })
                .unwrap_or_default();
            let named = targets.iter().any(|t| match t {
                Entity::Player(q) => *q == p,
                Entity::Object(o) => g.obj(*o).controller == p,
            });
            return Some(!named);
        }
        match name {
            SAME_NAME_AS_ANOTHER_EXILED => {
                let it: Vec<ObjectId> = ctx
                    .vars
                    .get(&crate::ability::vars::DUG)
                    .map(|v| v.iter().filter_map(|e| e.object()).collect())
                    .unwrap_or_default();
                let all = exiled();
                return Some(it.iter().any(|x| {
                    named(*x).is_some_and(|n| {
                        all.iter().any(|y| y != x && named(*y).as_ref() == Some(&n))
                    })
                }));
            }
            TWO_EXILED_SHARE_A_NAME => {
                let all = exiled();
                return Some(all.iter().enumerate().any(|(i, x)| {
                    named(*x).is_some_and(|n| {
                        all[i + 1..].iter().any(|y| named(*y).as_ref() == Some(&n))
                    })
                }));
            }
            _ => {}
        }
        (name == IS_DEFENDING_PLAYER).then(|| {
            ctx.iter_player.is_some_and(|p| {
                g.combat
                    .as_ref()
                    .is_some_and(|c| c.defending_players.contains(&p))
            })
        })
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
        match name {
            NOT_RESOLVING => Some(ctx.stack_obj != Some(id)),
            THAT_SPELL_COULD_TARGET => Some(
                ctx.event
                    .as_ref()
                    .and_then(|e| e.spell.or(e.object))
                    .is_some_and(|s| {
                        g.is_live(s)
                            && crate::copy_rules::legal_for_each_target(g, s, Entity::Object(id))
                    }),
            ),
            STILL_ON_BATTLEFIELD => {
                Some(g.is_live(id) && g.obj(id).zone == crate::object::Zone::Battlefield)
            }
            _ => None,
        }
    }
}

inventory::submit! { KeywordRegistration(&Choices5Filters) }

/// [`CHOOSE_TYPE_SHARED_BY_CRAFT_MATERIALS`]. As the permanent enters, the cards its craft
/// cost exiled are those kept for it (`kw::craft::CRAFT_LINK`), still in exile.
fn choose_type_shared_by_materials(g: &mut Game, ctx: &Ctx) {
    use crate::types::CardType;
    let Some(src) = ctx.source else {
        return;
    };
    // The materials are kept for the crafted permanent once it's on the battlefield; as
    // it enters, they're those kept for the permanent the craft ability exiled (the object
    // it came from, CR 400.7).
    let mut at = Some(src);
    let mut kept = None;
    for _ in 0..4 {
        let Some(id) = at else { break };
        if let Some(v) = g.obj(id).linked.get(&crate::kw::craft::CRAFT_LINK) {
            kept = Some(v.clone());
            break;
        }
        at = g.obj(id).prev;
    }
    let materials: Vec<ObjectId> = kept
        .unwrap_or_default()
        .into_iter()
        .filter(|id| {
            g.is_live(*id)
                && g.obj(*id).zone == crate::object::Zone::Exile
                && g.obj(*id).kind == crate::object::ObjKind::Card
        })
        .collect();
    if materials.is_empty() {
        return;
    }
    let shared: Vec<CardType> = CardType::ALL
        .iter()
        .copied()
        .filter(|t| {
            materials
                .iter()
                .all(|m| g.obj(*m).chars.card_types.contains(*t))
        })
        .collect();
    if shared.is_empty() {
        return;
    }
    let opts: Vec<String> = shared.iter().map(|t| t.word().to_string()).collect();
    let i = g.ask_option(ctx.controller, Some(src), "Choose a card type", opts);
    let t = shared.get(i).copied().unwrap_or(shared[0]);
    g.objects[src.0 as usize].choices.card_type = Some(t);
    g.dirty = true;
}
