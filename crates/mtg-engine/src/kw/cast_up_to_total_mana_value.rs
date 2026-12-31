//! "You may cast up to two instant and/or sorcery spells with total mana value 6 or less
//! from your graveyard and/or hand without paying their mana costs." (Invoke Calamity): as
//! the spell resolves, its controller casts the spells one after the other (CR 608.2g),
//! each for the alternative cost of nothing (CR 118.9; X is 0, CR 107.3b), ignoring
//! timing permissions. The types and mana values are those of the spells as they're cast
//! (CR 601.3e): one half of a split card, the back face of a modal double-faced card
//! (CR 709.3a, 712.8c). The one cast second is on top of the stack and resolves first
//! (CR 405.2). "Those spells" are the spells cast (`vars::IT`).
//!
//! "You may cast any number of spells from among cards exiled with this artifact with
//! total mana value X or less without paying their mana costs." (Rod of Absorption): any
//! number of them (`u32::MAX`), from the cards linked to the source (CR 607), with a total
//! of the ability's X (see [`effect_name_with`]).
//!
//! "Copy those cards. You may cast any number of spells with total mana value 6 or less
//! from among the copies without paying their mana costs." (Uldaros Theorix), "Copy those
//! exiled cards. You may cast up to three of the copies without paying their mana costs."
//! (Baron Helmut Zemo): the copies the previous instruction made (`vars::CREATED`, CR
//! 707.12), capped by a total, a count or both (see [`copies_effect_name`]); each copy is
//! cast or not individually (CR 707.12a), and those not cast cease to exist (CR 704.5e).
//!
//! A spell whose casting can't be completed (it has no legal target) is reversed (CR
//! 734.1): it isn't one of the spells the count allows, and it may be tried again once
//! another spell has been cast (CR 734.2).
//!
//! The effect is an `Effect::Custom` named by [`effect_name`]; the oracle phrase is parsed
//! in `oracle/patterns/r601_cast_up_to_total_mana_value.rs` (and, from among copies, in
//! `oracle/patterns/copies_7.rs`).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::{vars, Cost, ZoneKind};
use crate::casting::{mana_value_at_0, ways_to_cast_for, NamedWay};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::{CastMethod, Characteristics, Zone};
use crate::types::{CardType, Entity, ObjectId};

const PREFIX: &str = "cast spells with total mana value at most:";

/// The `Effect::Custom` name of "you may cast up to `n` [types] spells with total mana
/// value `total` or less from [zones] without paying their mana costs": `types` are the
/// card types any one of which each spell must have (none: any spell).
pub fn effect_name(n: u32, total: u32, zones: &[ZoneKind], types: &[CardType]) -> String {
    effect_name_with(n, Some(total), zones, types)
}

/// [`effect_name`] with the total the ability's X when `total` is `None`; `n` is
/// `u32::MAX` for "any number of spells"; `ZoneKind::Exile` names the cards exiled with
/// the source (linked to the ability, CR 607).
pub fn effect_name_with(
    n: u32,
    total: Option<u32>,
    zones: &[ZoneKind],
    types: &[CardType],
) -> String {
    let zones: Vec<&str> = zones
        .iter()
        .map(|z| match z {
            ZoneKind::Graveyard => "graveyard",
            ZoneKind::Exile => "linked",
            _ => "hand",
        })
        .collect();
    let types: Vec<String> = types.iter().map(|t| format!("{t:?}")).collect();
    let total = total.map_or("x".to_string(), |t| t.to_string());
    format!(
        "{PREFIX}{n}:{total}:{}:{}",
        zones.join(","),
        types.join(",")
    )
}

/// The source token of the copies the previous instruction made.
const COPIES: &str = "copies";

/// The `Effect::Custom` name of "you may cast up to `n` of the copies" (`total` `None`)
/// or "any number of spells with total mana value `total` or less from among the copies"
/// (`n` `u32::MAX`): the copies of cards the previous instruction made (`vars::CREATED`);
/// `types` as for [`effect_name`].
pub fn copies_effect_name(n: u32, total: Option<u32>, types: &[CardType]) -> String {
    let total = total.unwrap_or(u32::MAX);
    let types: Vec<String> = types.iter().map(|t| format!("{t:?}")).collect();
    format!("{PREFIX}{n}:{total}:{COPIES}:{}", types.join(","))
}

/// Where the spells are cast from.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    Hand,
    Graveyard,
    /// The cards exiled with the source (CR 607).
    Linked,
    /// The copies the previous instruction made (`vars::CREATED`).
    Copies,
}

type Parsed = (u32, Option<u32>, Vec<Source>, Vec<CardType>);

fn parse_name(name: &str) -> Option<Parsed> {
    let mut parts = name.strip_prefix(PREFIX)?.split(':');
    let n = parts.next()?.parse().ok()?;
    let total = match parts.next()? {
        "x" => None,
        t => Some(t.parse().ok()?),
    };
    let zones = parts
        .next()?
        .split(',')
        .map(|z| match z {
            "graveyard" => Source::Graveyard,
            "linked" => Source::Linked,
            COPIES => Source::Copies,
            _ => Source::Hand,
        })
        .collect();
    let types = parts
        .next()?
        .split(',')
        .filter(|t| !t.is_empty())
        .map(CardType::from_word)
        .collect::<Option<Vec<_>>>()?;
    Some((n, total, zones, types))
}

pub struct CastUpToTotalManaValue;

impl KeywordRules for CastUpToTotalManaValue {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some((n, total, sources, types)) = parse_name(name) else {
            return false;
        };
        let p = ctx.controller;
        let mut left = total.unwrap_or(ctx.x.max(0) as u32);
        // No total: only a count ("up to three of the copies").
        let capped = left != u32::MAX;
        let mut cast: Vec<Entity> = Vec::new();
        let mut used: Vec<ObjectId> = Vec::new();
        // The ways to cast a card tried since the last spell was cast whose casting couldn't
        // be completed (no legal target, say): reversed (CR 734.1), not one of the `n`, and
        // not offered again until another spell is cast, which may give them a target
        // (CR 734.2).
        let mut tried: Vec<(ObjectId, smol_str::SmolStr)> = Vec::new();
        while (cast.len() as u64) < u64::from(n) {
            g.recompute();
            let mut offers = offers(g, ctx, &sources, &types, left);
            offers.retain(|(card, _)| !used.contains(card));
            for (card, ways) in &mut offers {
                ways.retain(|(name, _)| !tried.iter().any(|(c, n)| c == card && n == name));
            }
            offers.retain(|(_, ways)| !ways.is_empty());
            // Choosing none (the default) is casting no more: it's "up to".
            let prompt = if capped {
                format!(
                    "Cast a spell with mana value {left} or less without paying its mana cost (or none)"
                )
            } else {
                "Cast a spell without paying its mana cost (or none)".to_string()
            };
            let castable = offers.iter().map(|(card, _)| *card).collect();
            let chosen = g.ask_objects(p, ctx.source, &prompt, castable, 0, 1);
            let of = |card: &ObjectId| offers.iter().find(|(c, _)| c == card).cloned();
            let Some((card, mut ways)) = chosen.first().and_then(of) else {
                break;
            };
            let i = if ways.len() > 1 {
                let labels = ways.iter().map(|(name, _)| format!("Cast {name}"));
                let labels = labels.collect();
                g.ask_option(p, Some(card), "Choose which spell to cast", labels)
            } else {
                0
            };
            let (name, way) = ways.swap_remove(i.min(ways.len() - 1));
            let mv = crate::casting::mana_value_as(g, card, &way);
            match g.cast_with_option(p, card, way) {
                Ok(spell) => {
                    used.push(card);
                    left = left.saturating_sub(mv);
                    cast.push(Entity::Object(spell));
                    tried.clear();
                }
                Err(_) => tried.push((card, name)),
            }
        }
        ctx.prev_happened = !cast.is_empty();
        // CR 400.7h: other parts of the effect can find the spells cast this way.
        ctx.set_var(vars::IT, cast);
        true
    }

    /// "You may cast up to two ... spells": not if none could be cast (CR 608.2d).
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        let (_, total, sources, types) = parse_name(name)?;
        let left = total.unwrap_or(ctx.x.max(0) as u32);
        let offers = offers(g, ctx, &sources, &types, left);
        Some(offers.iter().any(|(_, ways)| !ways.is_empty()))
    }
}

/// The cards the spells may be cast from, with the ways each could be cast now as a spell of
/// one of `types` (if any are named) with mana value `left` or less (none for a card that
/// can't). Their targets are judged as they're cast: a card that has none yet may be tried.
fn offers(
    g: &Game,
    ctx: &Ctx,
    sources: &[Source],
    types: &[CardType],
    left: u32,
) -> Vec<(ObjectId, Vec<NamedWay>)> {
    let p = ctx.controller;
    let mut cards: Vec<ObjectId> = Vec::new();
    for source in sources {
        match source {
            Source::Graveyard => cards.extend(g.player(p).graveyard.iter().copied()),
            Source::Hand => cards.extend(g.player(p).hand.iter().copied()),
            // The copies that still exist (CR 704.5e); the spells cast don't change them.
            Source::Copies => {
                let copies = ctx.var_objects(vars::CREATED);
                cards.extend(copies.into_iter().filter(|o| g.is_live(*o)))
            }
            // The cards exiled with the source that are still in exile.
            Source::Linked => {
                let linked = g.eval_sel(&crate::ability::Sel::Linked, ctx);
                let linked = linked.into_iter().filter_map(|e| e.object());
                let there = |o: &ObjectId| g.is_live(*o) && g.obj(*o).zone == Zone::Exile;
                cards.extend(linked.filter(there))
            }
        }
    }
    // The types and mana value of each spell alone, as it would be on the stack (CR 601.3e).
    let cost = |c: &Characteristics| {
        let of_type = types.is_empty() || types.iter().any(|t| c.card_types.contains(*t));
        (of_type && mana_value_at_0(c) <= left).then(Cost::free)
    };
    let ways = |c| ways_to_cast_for(g, p, c, false, CastMethod::Free, cost);
    cards.into_iter().map(|c| (c, ways(c))).collect()
}

inventory::submit! { KeywordRegistration(&CastUpToTotalManaValue) }
