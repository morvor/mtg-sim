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
//! What can't be cast for another reason isn't a choice, and nothing is offered without one (CR
//! 608.2d).
//!
//! The effect is an `Effect::Custom` named by [`effect_name`]; the oracle phrase is parsed
//! in `oracle/patterns/r601_cast_up_to_total_mana_value.rs` (and, from among copies, in
//! `oracle/patterns/copies_7.rs`).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::{vars, ZoneKind};
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Zone;
use crate::types::{CardType, Entity, ObjectId};
use smol_str::SmolStr;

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

/// The greatest total mana value the spells may have as the instruction begins.
fn most(total: Option<u32>, ctx: &Ctx) -> u32 {
    total.unwrap_or(ctx.x.max(0) as u32)
}

/// The copies the previous instruction made.
fn copies_made(ctx: &Ctx) -> Vec<ObjectId> {
    let made = ctx.vars.get(&vars::CREATED).into_iter().flatten();
    made.filter_map(|e| e.object()).collect()
}

/// A card, the spell it would be cast as, how, and that spell's mana value.
type Way = (ObjectId, SmolStr, CastOption, u32);

/// The spells of one of the `types` with mana value `left` or less that the controller could begin
/// to cast now from `zones` (the `copies` among them) for free, and how: nothing prohibits it and
/// its additional costs can be paid (CR 601.3, 608.2g; no spell can be cast while one with split
/// second is on the stack, CR 702.61a, including one cast just now). With `targets`, it also has a
/// legal target now: that of a card that's chosen is judged as it's cast, but without a spell that
/// can be cast first there's nothing to offer.
fn ways(
    g: &Game,
    zones: &[Source],
    types: &[CardType],
    left: u32,
    copies: &[ObjectId],
    targets: bool,
    ctx: &Ctx,
) -> Vec<Way> {
    let p = ctx.controller;
    let there = |z: &Source| -> Vec<ObjectId> {
        match z {
            Source::Graveyard => g.player(p).graveyard.clone(),
            Source::Hand => g.player(p).hand.clone(),
            // The copies that still exist (CR 704.5e).
            Source::Copies => (copies.iter().copied()).filter(|o| g.is_live(*o)).collect(),
            // The cards exiled with the source that are still in exile.
            Source::Linked => {
                let linked = g.eval_sel(&crate::ability::Sel::Linked, ctx).into_iter();
                let exiled = |o: &ObjectId| g.is_live(*o) && g.obj(*o).zone == Zone::Exile;
                linked.filter_map(|e| e.object()).filter(exiled).collect()
            }
        }
    };
    let mut out = Vec::new();
    for card in zones.iter().flat_map(there) {
        for (label, opt) in crate::casting::free_cast_options(g, p, card, |mv| mv <= left) {
            let chars = g.option_characteristics(card, &opt);
            let of_type = types.is_empty() || types.iter().any(|t| chars.card_types.contains(*t));
            if of_type && g.can_begin_cast_checking(p, card, &opt, targets) {
                let cost = chars.mana_cost.as_ref();
                let mv = cost.map_or(0, |m| m.mana_value_with_x(0));
                out.push((card, label, opt, mv));
            }
        }
    }
    out
}

pub struct CastUpToTotalManaValue;

impl KeywordRules for CastUpToTotalManaValue {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some((n, total, zones, types)) = parse_name(name) else {
            return false;
        };
        let p = ctx.controller;
        let mut left = most(total, ctx);
        // No total: only a count ("up to three of the copies").
        let capped = left != u32::MAX;
        // The copies, as the instruction begins (the spells cast don't change them).
        let copies = copies_made(ctx);
        let mut cast: Vec<Entity> = Vec::new();
        let mut used: Vec<ObjectId> = Vec::new();
        // The ways to cast a card tried since the last spell was cast whose casting couldn't
        // be completed (no legal target, say): reversed (CR 734.1), not one of the `n`, and
        // not offered again until another spell is cast, which may give them a target
        // (CR 734.2).
        let mut tried: Vec<(ObjectId, SmolStr)> = Vec::new();
        while (cast.len() as u64) < u64::from(n) {
            g.recompute();
            let mut options = ways(g, &zones, &types, left, &copies, false, ctx);
            options.retain(|(card, label, ..)| {
                !used.contains(card) && !tried.iter().any(|(c, l)| c == card && l == label)
            });
            let mut castable: Vec<ObjectId> = Vec::new();
            for (card, ..) in &options {
                if !castable.contains(card) {
                    castable.push(*card);
                }
            }
            // Choosing none (the default) is casting no more: it's "up to".
            let prompt = if capped {
                format!(
                    "Cast a spell with mana value {left} or less without paying its mana cost (or none)"
                )
            } else {
                "Cast a spell without paying its mana cost (or none)".to_string()
            };
            let Some(card) = g
                .ask_objects(p, ctx.source, &prompt, castable, 0, 1)
                .into_iter()
                .next()
            else {
                break;
            };
            let mut ways: Vec<_> = options
                .into_iter()
                .filter(|(c, ..)| *c == card)
                .map(|(_, label, opt, mv)| (label, opt, mv))
                .collect();
            if ways.is_empty() {
                break;
            }
            let i = if ways.len() > 1 {
                let labels = ways
                    .iter()
                    .map(|(label, ..)| format!("Cast {label}"))
                    .collect();
                g.ask_option(p, Some(card), "Choose which spell to cast", labels)
            } else {
                0
            };
            let (label, opt, mv) = ways.swap_remove(i.min(ways.len() - 1));
            match g.cast_with_option(p, card, opt) {
                Ok(spell) => {
                    used.push(card);
                    left = left.saturating_sub(mv);
                    cast.push(Entity::Object(spell));
                    tried.clear();
                }
                Err(_) => tried.push((card, label)),
            }
        }
        ctx.prev_happened = !cast.is_empty();
        // CR 400.7h: other parts of the effect can find the spells cast this way.
        ctx.set_var(vars::IT, cast);
        true
    }

    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        let (n, total, zones, types) = parse_name(name)?;
        let (left, copies) = (most(total, ctx), copies_made(ctx));
        Some(n > 0 && !ways(g, &zones, &types, left, &copies, true, ctx).is_empty())
    }
}

inventory::submit! { KeywordRegistration(&CastUpToTotalManaValue) }
