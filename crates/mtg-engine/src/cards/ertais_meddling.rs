//! Ertai's Meddling: "Target spell's controller exiles it with X delay counters on it." and
//! "At the beginning of each of that player's upkeeps, if that card is exiled, remove a
//! delay counter from it. If the card has no delay counters on it, the player puts it onto
//! the stack as a copy of the original spell." The card is put onto the stack (not cast)
//! with the original spell's choices (targets, modes, X, costs paid); a copy of a spell
//! ceases to exist when exiled (rulings).

use super::{spell, ManualAbility};
use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::linked_notes::{LinkKey, Noted, Record};
use crate::object::{EventInfo, ObjKind, Zone};
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::{Entity, ObjectId, PlayerId};

const EXILE: &str = "card:Ertai's Meddling:exile the spell with X delay counters";
const SCHEDULE: &str = "card:Ertai's Meddling:the delay";
const UPKEEP: &str = "card:Ertai's Meddling:that player's upkeep while it's exiled";
const TICK: &str = "card:Ertai's Meddling:remove a delay counter; at none, put it onto the stack";
const DELAY: &str = "delay";
/// Rows (spell, card spliced onto it), recorded as cards are spliced onto spells.
const SPLICED: &str = "card:Ertai's Meddling:cards spliced onto spells";
/// Rows (exiled card, card that was spliced onto the spell it was): the copy put back
/// onto the stack has their text too.
const DELAYED_SPLICES: &str = "card:Ertai's Meddling:cards spliced onto the delayed spell";
const EXILE_TEXT: &str = "Target spell's controller exiles it with X delay counters on it.";
const DELAY_TEXT: &str = "At the beginning of each of that player's upkeeps, if that card is exiled, remove a delay counter from it. If the card has no delay counters on it, the player puts it onto the stack as a copy of the original spell.";

inventory::submit! { ManualAbility {
    card: "Ertai's Meddling",
    face: 0,
    text: EXILE_TEXT,
    build: |_| {
        vec![spell(
            vec![TargetSpec::one(TargetKind::Spell(Filter::Spell), "target spell")],
            Effect::Custom(EXILE.into()),
            EXILE_TEXT,
        )]
    },
    reason: "exiles a spell with delay counters to be put back onto the stack later: only this card",
} }

inventory::submit! { ManualAbility {
    card: "Ertai's Meddling",
    face: 0,
    text: DELAY_TEXT,
    build: |_| vec![spell(vec![], Effect::Custom(SCHEDULE.into()), DELAY_TEXT)],
    reason: "puts the delayed card back onto the stack as a copy of the original spell: only this card",
} }

struct Rules;

/// Records (Meddling, exiled card, player, original spell).
fn rows_of(g: &Game, src: ObjectId) -> Vec<Record> {
    g.linked_notes
        .records(&LinkKey::rule(EXILE))
        .iter()
        .filter(|r| r[0] == Noted::Object(src))
        .cloned()
        .collect()
}

fn obj_at(r: &Record, i: usize) -> ObjectId {
    r[i].object().unwrap_or(ObjectId(0))
}

fn exiled(g: &Game, c: ObjectId) -> bool {
    g.is_live(c) && g.obj(c).zone == Zone::Exile
}

impl KeywordRules for Rules {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        match name {
            EXILE => {
                let (Some(src), Some(Entity::Object(spell))) =
                    (ctx.source, ctx.targets.first().and_then(|v| v.first()).copied())
                else {
                    return true;
                };
                let p = g.obj(spell).controller;
                let copy = g.obj(spell).kind == ObjKind::SpellCopy;
                let Some(card) = g.move_object_ev(MoveEv {
                    obj: spell,
                    to: Zone::Exile,
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Exile,
                    by: Some(p),
                    etb: EtbInfo::default(),
                    source: Some(src),
                }) else {
                    return true;
                };
                if copy || !exiled(g, card) {
                    return true;
                }
                // The cards spliced onto it were choices made while casting it, which a
                // copy of the spell has too (CR 702.47c, 707.10).
                let spliced: Vec<Noted> = g
                    .linked_notes
                    .records(&LinkKey::rule(SPLICED))
                    .iter()
                    .filter(|r| r[0] == Noted::Object(spell))
                    .map(|r| r[1].clone())
                    .collect();
                for c in spliced {
                    g.linked_notes
                        .push(LinkKey::rule(DELAYED_SPLICES), vec![Noted::Object(card), c]);
                }
                let x = ctx.x.max(0) as u32;
                if x > 0 {
                    g.put_counters(
                        Entity::Object(card),
                        DELAY,
                        x,
                        crate::event_causes::CounterPut {
                            source: Some(src),
                            by: Some(p),
                            origin: crate::events::CounterOrigin::Effect,
                        },
                    );
                }
                g.linked_notes.push(
                    LinkKey::rule(EXILE),
                    vec![
                        Noted::Object(src),
                        Noted::Object(card),
                        Noted::Player(p),
                        Noted::Object(spell),
                    ],
                );
                true
            }
            SCHEDULE => {
                super::delayed_for_rest_of_game(
                    g,
                    ctx,
                    TriggerCond::Custom(UPKEEP.into()),
                    Body::effect(Effect::Custom(TICK.into())),
                );
                true
            }
            TICK => {
                let (Some(src), Some(card)) = (ctx.source, ctx.event.as_ref().and_then(|e| e.object))
                else {
                    return true;
                };
                let Some(row) = rows_of(g, src).into_iter().find(|r| r[1] == Noted::Object(card)) else {
                    return true;
                };
                if !exiled(g, card) {
                    return true;
                }
                let Some(p) = row[2].player() else {
                    return true;
                };
                g.remove_counters_by(Entity::Object(card), DELAY, 1, Some(p));
                if g.obj(card).counter(DELAY) == 0 {
                    g.linked_notes.retain(&LinkKey::rule(EXILE), |r| *r != row);
                    put_back_on_stack(g, card, obj_at(&row, 3), p);
                }
                true
            }
            _ => false,
        }
    }
    /// Records (spell, spliced card) as cards are spliced onto spells.
    fn on_event(&self, g: &mut Game, ev: &Event) {
        if let Event::Custom {
            name,
            obj: Some(card),
            amount,
            ..
        } = ev
        {
            if name == crate::splice::SPLICED {
                // Spells that have left the stack are new objects (CR 400.7).
                let key = LinkKey::rule(SPLICED);
                let stale: Vec<Noted> = g
                    .linked_notes
                    .records(&key)
                    .iter()
                    .map(|r| r[0].clone())
                    .filter(|s| s.object().is_some_and(|o| !g.is_live(o)))
                    .collect();
                g.linked_notes.retain(&key, |r| !stale.contains(&r[0]));
                g.linked_notes.push(
                    key,
                    vec![Noted::Object(ObjectId(*amount as u32)), Noted::Object(*card)],
                );
            }
        }
    }
    fn custom_trigger(
        &self,
        g: &Game,
        name: &str,
        src: ObjectId,
        _ctl: PlayerId,
        ev: &Event,
    ) -> Option<Vec<EventInfo>> {
        if name != UPKEEP {
            return None;
        }
        let Event::StepBegan {
            step: crate::turn::Step::Upkeep,
            active,
        } = ev
        else {
            return Some(vec![]);
        };
        Some(
            rows_of(g, src)
                .into_iter()
                .filter(|r| r[2] == Noted::Player(*active) && exiled(g, obj_at(r, 1)))
                .map(|r| EventInfo {
                    object: Some(obj_at(&r, 1)),
                    player: Some(*active),
                    ..Default::default()
                })
                .collect(),
        )
    }
}

/// The card is put onto the stack by `p` as a copy of the original spell `orig` (its last
/// known information on the stack): the same choices, not cast.
fn put_back_on_stack(g: &mut Game, card: ObjectId, orig: ObjectId, p: PlayerId) {
    let Some(mut info) = g.obj(orig).stack.clone() else {
        return;
    };
    info.cast.was_cast = false;
    if let Some(list) = g.zone_list_mut(Zone::Exile) {
        list.retain(|x| *x != card);
    }
    let face = g.obj(orig).face;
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
    let key = LinkKey::rule(DELAYED_SPLICES);
    let spliced: Vec<ObjectId> = g
        .linked_notes
        .records(&key)
        .iter()
        .filter(|r| r[0] == Noted::Object(card))
        .filter_map(|r| r[1].object())
        .collect();
    g.linked_notes.retain(&key, |r| r[0] != Noted::Object(card));
    crate::splice::add_spliced_text(g, id, p, &spliced);
    // A copy of a face-down spell has its face-down characteristics as its copiable values
    // (CR 707.2, 708.2) but is face up: a copy effect on the card, which continues to
    // apply to the permanent it becomes (CR 400.7a).
    if g.obj(orig).face_down {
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

inventory::submit! { KeywordRegistration(&Rules) }
