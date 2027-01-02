//! "the player puts it onto the stack as a copy of the original spell" (Ertai's Meddling):
//! an exiled card is put onto the stack by a player as a copy of the spell it was, with the
//! choices made for that spell (CR 707.10: its targets, modes, X and the costs paid; the
//! cards spliced onto it, CR 702.47c). It isn't cast (Ertai's Meddling's rulings): nothing
//! that triggers on casting triggers, and nothing more can be spliced onto it. A copy of a
//! face-down spell has the face-down characteristics as its copiable values but is face up
//! (CR 707.2, 708.2; the ruling's "face up, 2/2, colorless, nameless creature"); a double-faced
//! card is a copy of the back face its spell had up (CR 202.3b).
//!
//! The wording is parsed in `oracle/patterns/delayed_spell_copy.rs`; the instruction's
//! referents are variables the exiling instruction stored ([`name`]).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::{Duration, Var};
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::{FaceState, Zone};
use crate::types::*;

/// `Effect::Custom` name prefix, followed by four variable numbers separated by `:`: the
/// exiled card, the original spell (as it last existed on the stack), the player who puts
/// it onto the stack, and the cards that were spliced onto the original spell.
pub const PUT_AS_COPY: &str = "put the card onto the stack as a copy of the original spell:";

/// The instruction for the card in `card`, the spell in `orig`, the player in `player` and
/// the spliced cards in `spliced`.
pub fn name(card: Var, orig: Var, player: Var, spliced: Var) -> String {
    format!("{PUT_AS_COPY}{card}:{orig}:{player}:{spliced}")
}

/// The variables of a [`PUT_AS_COPY`] instruction.
pub fn vars_of(name: &str) -> Option<[Var; 4]> {
    let v: Vec<Var> = name
        .strip_prefix(PUT_AS_COPY)?
        .split(':')
        .map(|x| x.parse().ok())
        .collect::<Option<_>>()?;
    v.try_into().ok()
}

fn objects(ctx: &Ctx, v: Var) -> Vec<ObjectId> {
    ctx.vars
        .get(&v)
        .into_iter()
        .flatten()
        .filter_map(|e| e.object())
        .collect()
}

pub struct PutOntoStackAsCopy;

impl KeywordRules for PutOntoStackAsCopy {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some([card, orig, player, spliced]) = vars_of(name) else {
            return false;
        };
        let p = ctx
            .vars
            .get(&player)
            .and_then(|v| v.iter().find_map(|e| e.player()));
        let (Some(card), Some(orig), Some(p)) = (
            objects(ctx, card).first().copied(),
            objects(ctx, orig).first().copied(),
            p,
        ) else {
            return true;
        };
        // "it": the card while it's still that card in exile (CR 400.7).
        if !g.is_live(card) || g.obj(card).zone != Zone::Exile {
            return true;
        }
        let spliced = objects(ctx, spliced);
        put_on_stack(g, card, orig, p, &spliced);
        true
    }
}

/// The card is put onto the stack by `p` as a copy of the original spell `orig` (its last
/// known information on the stack): the same choices, not cast.
fn put_on_stack(g: &mut Game, card: ObjectId, orig: ObjectId, p: PlayerId, spliced: &[ObjectId]) {
    let Some(mut info) = g.obj(orig).stack.clone() else {
        return;
    };
    crate::copy::not_cast(&mut info.cast);
    // (Added again below.)
    info.spliced.clear();
    if let Some(list) = g.zone_list_mut(Zone::Exile) {
        list.retain(|x| *x != card);
    }
    // What the spell had that the card, face up and with its front face up, hasn't: its
    // face-down characteristics or those of its back face.
    let (mut face, mut copied) = (g.obj(orig).face, g.obj(orig).face_down);
    if face == FaceState::Back {
        (face, copied) = (FaceState::Front, true);
    }
    let id = g.create_incarnation(card, Zone::Stack);
    {
        let o = &mut g.objects[id.0 as usize];
        o.zone = Zone::Stack;
        o.controller = p;
        o.base_controller = p;
        o.face = face;
        if let Some(d) = o.card.clone() {
            o.base = d.characteristics(o.face);
        }
        o.stack = Some(info);
    }
    g.stack.push(id);
    // The cards spliced onto the original spell were choices made while casting it: the
    // copy has their text too (CR 702.47c, 707.10).
    crate::splice::add_spliced_text(g, id, p, spliced);
    // A copy of a face-down spell has its face-down characteristics as its copiable values
    // (CR 707.2, 708.2) but is face up, and a copy of a back face isn't that of its card
    // (its mana value is 0, CR 202.3b): a copy effect on the card, which continues to apply to
    // the permanent it becomes (CR 400.7a).
    if copied {
        let values = Box::new(g.obj(orig).copiable.clone());
        let eid = g.new_effect_id();
        let timestamp = g.new_timestamp();
        let created_turn = g.turn.number;
        g.effects.push(crate::game::ContinuousEffect {
            id: eid,
            source: Some(id),
            controller: p,
            timestamp,
            duration: Duration::Permanent,
            affected: crate::game::Affected::Objects(vec![id]),
            mods: vec![],
            layer1: Some(crate::game::Layer1::Copy {
                values,
                exceptions: vec![],
            }),
            created_turn,
        });
    }
    g.emit(Event::ZoneChange {
        old: card,
        new: id,
        from: Zone::Exile,
        to: Zone::Stack,
        cause: MoveCause::Effect,
        by: Some(p),
        lookback: None,
    });
    g.dirty = true;
}

inventory::submit! { KeywordRegistration(&PutOntoStackAsCopy) }
