//! "{T}: Choose target artifact a player controls and target artifact card in that
//! player's graveyard. If both targets are still legal as this ability resolves, that
//! player simultaneously sacrifices the artifact and returns the artifact card to the
//! battlefield." (Goblin Welder): two targets, the card in the graveyard of the player who
//! controls the permanent ([`TargetGroup::SameController`]); if either target is illegal
//! as the ability resolves, nothing happens (its ruling), and otherwise the sacrifice and
//! the return are one simultaneous event (CR 701.21a, 400.6) by that player
//! ([`SWAP`]).

use super::AbilityPattern;
use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::object::Zone;
use crate::oracle::phrases::parse_object_phrase;
use crate::oracle::CompileContext;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::{CardType, Entity};

/// [`Effect::Custom`]: target 0's controller simultaneously sacrifices it and returns
/// target 1 (a card in their graveyard) to the battlefield, if both targets are legal.
pub const SWAP: &str = "swap: that player sacrifices target 0 and returns target 1";

/// "[noun] card" → the noun's filter as a card in a graveyard.
fn noun(s: &str) -> Option<Filter> {
    let (f, false, tail) = parse_object_phrase(s)? else {
        return None;
    };
    tail.trim().is_empty().then_some(f)
}

fn swap(text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (cost, rest) = text.split_once(": Choose target ")?;
    let lower = rest.to_lowercase();
    let (perm, r) = lower.split_once(" a player controls and target ")?;
    let (card, r) = r.split_once(" card in that player's graveyard. ")?;
    let expected = format!(
        "if both targets are still legal as this ability resolves, that player simultaneously sacrifices the {perm} and returns the {card} card to the battlefield."
    );
    if r != expected {
        return None;
    }
    let (cost, false) = crate::oracle::costs::parse_cost(cost)? else {
        return None;
    };
    let pf = noun(perm)?;
    let cf = noun(&format!("{card} card"))?;
    // Only permanents: "a player controls".
    if !matches!(
        &pf,
        Filter::Type(
            CardType::Artifact | CardType::Creature | CardType::Enchantment | CardType::Land
        )
    ) {
        return None;
    }
    let permanent = TargetSpec::object(pf, &format!("target {perm} a player controls"));
    let mut graveyard = TargetSpec::object(
        Filter::and(vec![cf, Filter::InZone(ZoneKind::Graveyard)]),
        &format!("target {card} card in that player's graveyard"),
    );
    graveyard.related_to = Some((0, TargetGroup::SameController));
    let body = Body::simple(vec![permanent, graveyard], Effect::Custom(SWAP.into()));
    let _ = ctx;
    Some(vec![AbilityDef::new(
        AbilityKind::Activated(ActivatedAbility::new(cost, body)),
        text,
    )])
}

inventory::submit! { AbilityPattern { name: "choose target [permanent] a player controls and target [card] in that player's graveyard ... simultaneously sacrifices ... and returns", priority: 100, parse: swap } }

struct Swap;

impl KeywordRules for Swap {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != SWAP {
            return false;
        }
        // Both targets must still be legal (illegal ones aren't in the targets now).
        let one = |i: usize| ctx.targets.get(i).and_then(|v| v.first()).copied();
        let (Some(Entity::Object(perm)), Some(Entity::Object(card))) = (one(0), one(1)) else {
            return true;
        };
        let p = g.obj(perm).controller;
        if g.obj(card).zone != Zone::Graveyard(p) {
            return true;
        }
        let mut moves = vec![MoveEv {
            obj: card,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Return,
            by: Some(p),
            etb: EtbInfo {
                controller: Some(p),
                ..Default::default()
            },
            source: ctx.source,
        }];
        let sacrificed = !g.cant_be_sacrificed(perm);
        if sacrificed {
            moves.insert(
                0,
                MoveEv {
                    obj: perm,
                    to: Zone::Graveyard(g.obj(perm).owner),
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Sacrifice,
                    by: Some(p),
                    etb: EtbInfo::default(),
                    source: None,
                },
            );
        }
        g.move_objects(moves);
        if sacrificed {
            g.history.sacrificed.push((p, perm));
            g.emit(Event::Sacrificed {
                obj: perm,
                player: p,
            });
        }
        true
    }
}

inventory::submit! { KeywordRegistration(&Swap) }
