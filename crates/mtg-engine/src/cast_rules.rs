//! Rules about casting spells and playing cards that rule-modifying effects change
//! ([`GameRule`]s of the casting / playing / paying family; see `game_rules.rs` for how
//! they're collected): the queries the engine makes of them where it determines a spell's
//! total cost (CR 601.2f), checks whether a spell may be cast or a land played (CR 601.3,
//! 305.1), and so on.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::mana::ManaCost;
use crate::object::{Characteristics, Zone};
use crate::types::{ObjectId, PlayerId};

/// The context an active rule's spell filter is checked in for `card`, a spell being cast
/// or a card considered for casting (it counts as on the stack, CR 601.2a).
fn spell_ctx(g: &Game, r: &crate::game_rules::ActiveRule, p: PlayerId, card: ObjectId) -> Ctx {
    let mut ctx = r.ctx();
    if g.obj(card).zone != Zone::Stack {
        ctx.casting_card = Some(card);
    }
    ctx.event = Some(crate::object::EventInfo {
        object: Some(card),
        spell: Some(card),
        player: Some(p),
        ..Default::default()
    });
    ctx
}

/// Whether `card`, cast by `p` with the characteristics `chars` (face down if
/// `face_down`), is a spell `f` (relative to the active rule `r`) describes.
fn spell_matches(
    g: &Game,
    r: &crate::game_rules::ActiveRule,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    face_down: bool,
    f: &Filter,
) -> bool {
    let ctx = spell_ctx(g, r, p, card);
    crate::casting::matches_with_chars_as(
        g,
        card,
        chars,
        face_down,
        &crate::casting::as_spell_filter(f),
        &ctx,
    )
}

/// Raises the mana in `cost`, the total cost of `card` cast by `p`, to the greatest
/// minimum an active [`GameRule::MinimumSpellCost`] sets for it, with generic mana. Applied
/// after every other increase and reduction (CR 601.2f; Trinisphere's ruling: "Finally,
/// apply Trinisphere's effect"); X counts as its chosen value (the cost has it by now).
pub fn raise_to_minimum(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    face_down: bool,
    cost: &mut Cost,
) {
    let min = crate::game_rules::active(g)
        .filter_map(|r| match &r.rule {
            GameRule::MinimumSpellCost { what, mana }
                if spell_matches(g, r, p, card, chars, face_down, what) =>
            {
                Some(*mana)
            }
            _ => None,
        })
        .max()
        .unwrap_or(0);
    let have = cost.mana.as_ref().map_or(0, |m| m.mana_value());
    if have < min {
        cost.mana
            .get_or_insert_with(ManaCost::default)
            .add(&ManaCost::generic(min - have));
    }
}

/// The zone `card` is being cast from by `p` (on the stack while its proposal is checked:
/// where it was cast from), and whether that zone is `p`'s own.
fn cast_from(g: &Game, p: PlayerId, card: ObjectId) -> (Option<ZoneKind>, bool) {
    let o = g.obj(card);
    match o.zone {
        Zone::Stack => {
            let from = o.stack.as_deref().and_then(|si| si.cast.from);
            // A card in a graveyard, library or hand is in its owner's.
            (from, o.owner == p)
        }
        z => (
            z.kind(),
            match z {
                Zone::Hand(q) | Zone::Library(q) | Zone::Graveyard(q) => q == p,
                _ => o.owner == p,
            },
        ),
    }
}

/// Whether `card` may be cast by `p` only from a zone it isn't being cast from
/// ([`GameRule::CastOnlyFromOwn`]: "from your graveyard, but not from anywhere else").
fn not_from_own(g: &Game, p: PlayerId, card: ObjectId, zone: ZoneKind) -> bool {
    let (from, own) = cast_from(g, p, card);
    !(from == Some(zone) && own)
}

/// Rule-modifying effects that prohibit `p` from casting `card` with the characteristics
/// `chars` (CR 601.3): checked with the other prohibitions as the spell is proposed and
/// once the proposal is complete (`Game::cast_prohibited_by_effects`).
pub fn cast_prohibited(g: &Game, p: PlayerId, card: ObjectId, chars: &Characteristics) -> bool {
    // The card's own rules about where it may be cast from, wherever it is (CR 113.6).
    let own = chars.abilities.iter().any(|a| match &a.kind {
        AbilityKind::Static(s) => matches!(&s.effect,
            StaticEffect::Rule(GameRule::CastOnlyFromOwn { what: Filter::Source, zone })
                if not_from_own(g, p, card, *zone)),
        _ => false,
    });
    if own {
        return true;
    }
    let face_down = g.obj(card).face_down;
    crate::game_rules::active(g).any(|r| match &r.rule {
        GameRule::CastOnlyFromOwn { what, zone } => {
            !matches!(what, Filter::Source)
                && spell_matches(g, r, p, card, chars, face_down, what)
                && not_from_own(g, p, card, *zone)
        }
        GameRule::CantCastSharingColorWithLastSpell(who) => {
            g.player_filter_matches(who, p, &r.ctx())
                && g.history
                    .last_spell_colors
                    .is_some_and(|c| c.0 & chars.colors.0 != 0)
        }
        GameRule::OnlyMoreSpellsThisTurn { n, after } => {
            r.player == p
                && g.history
                    .spells_cast
                    .iter()
                    .skip(*after as usize)
                    .filter(|(q, _)| *q == p)
                    .count() as u32
                    >= *n
        }
        _ => false,
    })
}
