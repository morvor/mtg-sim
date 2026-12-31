//! "You may cast an artifact spell from your hand or graveyard by paying life equal to its
//! mana value rather than paying its mana cost." (Anrakyr the Traveller): as the ability
//! resolves, its controller may cast one card of that kind from those zones (CR 608.2g),
//! ignoring timing permissions, for an alternative cost (CR 118.9) of life equal to the
//! mana value of the spell it would become (CR 601.3e; X is 0, CR 107.3b). That is the
//! only way to cast it this way: not for its mana cost, nor for another alternative cost
//! (CR 118.9a); additional costs such as kicker may be paid, and mandatory ones must be.
//! Life can be paid only by a player whose life total is at least that amount (CR 119.4).
//!
//! The effect is an `Effect::Custom` named by [`effect_name`]; the oracle phrase is parsed
//! in `oracle/patterns/r601_cast_paying_life.rs`.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::{vars, Cost, CostPart, Value, ZoneKind};
use crate::casting::NamedWay;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::{CastMethod, Characteristics};
use crate::types::{CardType, Entity, ObjectId, PlayerId};

const PREFIX: &str = "cast paying life equal to its mana value:";
/// The `CastMethod::Alternative` id of paying life equal to the spell's mana value.
pub const PAY_LIFE_METHOD: u64 = 0x11FE_0118_0009;

/// The `Effect::Custom` name of "you may cast a[n] [kind] spell from [zones] by paying
/// life equal to its mana value rather than paying its mana cost": `kind` is a card type
/// or `None` for any spell.
pub fn effect_name(zones: &[ZoneKind], kind: Option<CardType>) -> String {
    let zones: Vec<&str> = zones
        .iter()
        .map(|z| match z {
            ZoneKind::Graveyard => "graveyard",
            _ => "hand",
        })
        .collect();
    let kind = kind.map(|k| format!("{k:?}")).unwrap_or_default();
    format!("{PREFIX}{}:{kind}", zones.join(","))
}

fn parse_name(name: &str) -> Option<(Vec<ZoneKind>, Option<CardType>)> {
    let (zones, kind) = name.strip_prefix(PREFIX)?.split_once(':')?;
    let zones = zones
        .split(',')
        .map(|z| match z {
            "graveyard" => ZoneKind::Graveyard,
            _ => ZoneKind::Hand,
        })
        .collect();
    let kind = if kind.is_empty() {
        None
    } else {
        Some(CardType::from_word(kind)?)
    };
    Some((zones, kind))
}

pub struct CastPayingLife;

impl KeywordRules for CastPayingLife {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some((zones, kind)) = parse_name(name) else {
            return false;
        };
        cast_paying_life(g, ctx, &zones, kind);
        true
    }

    /// "You may cast ... by paying life": not if no such spell could be cast (CR 608.2d).
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        let (zones, kind) = parse_name(name)?;
        let offers = offers(g, ctx, &zones, kind);
        Some(offers.iter().any(|(_, ways)| !ways.is_empty()))
    }
}

/// The ways `p` could cast `card` as a spell that `ok` allows by paying life equal to the
/// spell's mana value (each face's, or the prototyped spell's, own: CR 601.3e).
pub fn ways_paying_life(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    method: u64,
    ok: impl Fn(&Characteristics) -> bool,
) -> Vec<NamedWay> {
    let life = |c: &Characteristics| {
        let life = Value::c(crate::casting::mana_value_at_0(c) as i32);
        ok(c).then(|| Cost::free().with(CostPart::PayLife(life)))
    };
    let method = CastMethod::Alternative(method);
    crate::casting::ways_to_cast_for(g, p, card, true, method, life)
}

/// The cards in `zones` with the ways each could be cast as a spell of type `kind` (none for a
/// card that can't).
fn offers(
    g: &Game,
    ctx: &Ctx,
    zones: &[ZoneKind],
    kind: Option<CardType>,
) -> Vec<(ObjectId, Vec<NamedWay>)> {
    let p = ctx.controller;
    let mut cards: Vec<ObjectId> = Vec::new();
    for z in zones {
        match z {
            ZoneKind::Graveyard => cards.extend(g.player(p).graveyard.iter().copied()),
            _ => cards.extend(g.player(p).hand.iter().copied()),
        }
    }
    let ok = |c: &Characteristics| kind.is_none_or(|k| c.card_types.contains(k));
    let ways = |c| ways_paying_life(g, p, c, PAY_LIFE_METHOD, ok);
    cards.into_iter().map(|c| (c, ways(c))).collect()
}

fn cast_paying_life(g: &mut Game, ctx: &mut Ctx, zones: &[ZoneKind], kind: Option<CardType>) {
    ctx.prev_happened = false;
    g.recompute();
    let offers = offers(g, ctx, zones, kind);
    // Choosing none (the default) is declining: it's "you may".
    let prompt = "Cast a spell by paying life equal to its mana value (or none)";
    let p = ctx.controller;
    if let Some(spell) = crate::spell_choice::cast_one_of(g, p, ctx.source, prompt, offers) {
        ctx.prev_happened = true;
        // CR 400.7h: other parts of the effect can find the spell cast this way.
        ctx.set_var(vars::IT, vec![Entity::Object(spell)]);
    }
}

inventory::submit! { KeywordRegistration(&CastPayingLife) }
