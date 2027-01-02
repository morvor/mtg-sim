//! Primitive game actions. Each goes through the replacement pipeline (where the rules
//! say it can be replaced) and emits events.

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, LookbackSnapshot, MoveCause};
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::library::Arrangement;
use crate::mill_rules::Milled;
use crate::object::*;
use crate::replacement::*;
use crate::types::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Counters damage causes to be put (recipient, kind, number, source), gathered while
/// simultaneous damage is dealt (see `Game::put_batched_damage_counters`).
pub(crate) type DamageCounters = (Entity, &'static str, u32, ObjectId);

/// Results of damage dealt at the same time that are gathered over all of it and then
/// happen at once (CR 120.4c): the counters it causes to be put, and the life each player
/// loses (their total, in the order they were first dealt damage).
#[derive(Default)]
pub(crate) struct DamageResults {
    counters: Vec<DamageCounters>,
    life: Vec<(PlayerId, u32)>,
}

impl Game {
    // ------------------------------------------------------------------
    // Zone changes (CR 400.7)
    // ------------------------------------------------------------------

    /// Moves an object to a zone (replacement effects apply). Returns the new object id
    /// if it ended up in *some* zone.
    pub fn move_object(
        &mut self,
        obj: ObjectId,
        to: Zone,
        cause: MoveCause,
        by: Option<PlayerId>,
    ) -> Option<ObjectId> {
        self.move_objects(vec![MoveEv {
            obj,
            to,
            pos: LibraryPosition::Top,
            cause,
            by,
            etb: EtbInfo::default(),
            source: None,
        }])
        .into_iter()
        .next()
        .flatten()
    }

    pub fn move_object_ev(&mut self, m: MoveEv) -> Option<ObjectId> {
        self.move_objects(vec![m]).into_iter().next().flatten()
    }

    /// Moves several objects simultaneously. Returns, for each proposed move, the new id
    /// of that object after the (possibly replaced) move, also if instructions that replaced
    /// the move moved it.
    pub fn move_objects(&mut self, moves: Vec<MoveEv>) -> Vec<Option<ObjectId>> {
        self.move_objects_started(moves).0
    }

    /// [`Game::move_objects`], and for each proposed move whether it was started: whether the
    /// object could begin to move, even if a replacement effect then put it somewhere else
    /// or replaced the move with nothing ("If [a player] does" asks this, "regardless of what
    /// events actually occurred", CR 118.12). Not a token that has left the battlefield
    /// (CR 111.8), an object no longer where it was (CR 400.7), an Aura with nothing to
    /// enchant (CR 303.4g), or an object a "can't" effect keeps where it is.
    pub(crate) fn move_objects_started(
        &mut self,
        moves: Vec<MoveEv>,
    ) -> (Vec<Option<ObjectId>>, Vec<bool>) {
        self.move_objects_arranging(moves, Vec::new())
    }

    /// [`Game::move_objects_started`], and cards put in positions of the library they're in at
    /// the same time ("put any number of them into your graveyard and the rest on top of your
    /// library in any order"): they end up there also if that library is shuffled at the same
    /// time, because of one of the moves or as one of the arrangements (CR 701.24g).
    pub(crate) fn move_objects_arranging(
        &mut self,
        moves: Vec<MoveEv>,
        mut arranged: Vec<Arrangement>,
    ) -> (Vec<Option<ObjectId>>, Vec<bool>) {
        arranged.sort_by_key(|a| a.pos != LibraryPosition::Shuffled);
        if moves.is_empty() && !arranged.is_empty() {
            for a in arranged {
                crate::one_move::arrange(self, a);
            }
            return (Vec::new(), Vec::new());
        }
        for m in &moves {
            // (Or a newly created object that hasn't been put anywhere yet, `can_move`.)
            if !self.is_new_object(m.obj) {
                self.assert_live(m.obj, "move");
            }
        }
        if self.dirty {
            self.recompute();
        }
        // CR 400.3: objects go to their owner's library, hand, or graveyard.
        let moves: Vec<MoveEv> = moves
            .into_iter()
            .map(|mut m| {
                m.to = crate::zones::owners_zone(self, m.obj, m.to);
                m
            })
            .collect();
        // CR 400.6: an object a state-based action is moving at the same time.
        let mut moves = crate::zones::contradictory_moves(self, moves);
        // The objects one instruction moves to several places move together (`one_move.rs`),
        // and what an effect being applied to how a permanent enters has players move moves
        // as the permanent enters (`entry_actions.rs`).
        let recorded = crate::one_move::recorded(self, &moves)
            .or_else(|| crate::entry_actions::moved(self, &moves));
        if let Some(recorded) = recorded {
            for a in arranged {
                crate::one_move::arrange(self, a);
            }
            let started = recorded.iter().map(|o| o.is_some()).collect();
            return (recorded, started);
        }
        crate::repeat_process::moving(self, &moves);
        crate::one_move::own_entries(self, &moves);
        // Apply replacement effects to each move individually.
        let mut finals: Vec<(usize, ReplEvent)> = Vec::new();
        let mut started = vec![false; moves.len()];
        // CR 614.13a, 614.13b: while effects that modify how these objects enter are
        // applied, the objects entering simultaneously can't be chosen or moved by them.
        let prev_entering = std::mem::replace(
            &mut self.entering,
            moves
                .iter()
                .filter(|m| m.to == Zone::Battlefield)
                .map(|m| m.obj)
                .collect(),
        );
        // CR 614.13a: so can't the objects leaving their zones at the same time.
        let leaving_together: Vec<ObjectId> = moves
            .iter()
            .filter(|m| m.to != Zone::Battlefield)
            .map(|m| m.obj)
            .collect();
        let prev_leaving_together =
            std::mem::replace(&mut self.zones.leaving_together, leaving_together);
        let prev_recording = self.zones.recording_entry.take();
        let prev_entry_actions = std::mem::take(&mut self.zones.entry_actions);
        let prev_entry_payments = std::mem::take(&mut self.zones.entry_payments);
        let prev_batch_uses = std::mem::replace(&mut self.zones.entry_batch_uses, Some(vec![]));
        let prev_texts = self.zones.texts_as_they_enter.replace(vec![]);
        let prev_waiting = self.zones.instead_waiting.replace(vec![]);
        // CR 614.4: the static replacement effects that exist as these events are proposed
        // apply to all of them (`ZoneState::batch_statics`); those of an enclosing batch
        // when these are part of its events.
        let prev_batch_statics = self.open_batch_statics(moves.len() > 1);
        // CR 616.1: when several players choose among replacement effects for
        // simultaneous events, they do so in APNAP order.
        let apnap = self.apnap();
        let choosing_order = |g: &Game, moves: &[MoveEv]| -> Vec<usize> {
            let mut order: Vec<usize> = (0..moves.len()).collect();
            order.sort_by_cached_key(|i| {
                // The player who chooses for that move (an entering permanent's would-be
                // controller, `entering-would-be-controller-chooses`).
                let p = g.affected_player(&ReplEvent::Move(moves[*i].clone()));
                apnap.iter().position(|x| *x == p).unwrap_or(usize::MAX)
            });
            order
        };
        let mut order = choosing_order(self, &moves);
        let log = crate::replace_log::batch_begin();
        // CR 616.1b: the effects that change under whose control objects entering together
        // would enter apply before any other, so before the order of the others is chosen, by
        // the player they now would enter under (`entry-order-chosen-before-control-changes`).
        let mut changed: Vec<Option<crate::replacement::ControllerChanged>> =
            moves.iter().map(|_| None).collect();
        if self.entering.len() > 1 {
            for i in &order {
                let m = &mut moves[*i];
                if m.to == Zone::Battlefield
                    && self.can_move(m.obj)
                    && !self.cant_enter(m)
                    && !self.move_forbidden(m)
                {
                    changed[*i] = self.replace_entering_controller(m);
                }
            }
            if changed.iter().any(|c| c.is_some()) {
                order = choosing_order(self, &moves);
            }
        }
        // CR 616.1f–g: a player's permanents entering together have their replacement
        // effects applied in the order that player chooses, where it can matter; which
        // effects apply to each is determined as the event is proposed (CR 614.12).
        // (Tokens that are alike are worked out once: `alike_tokens.rs`.)
        let mut alike = crate::alike_tokens::AlikeTokens::new(self, &moves);
        let mut chosen =
            crate::entry_replacement_order::EntryOrder::new(self, &moves, &order, &changed, &alike);
        for slot in order {
            let i = chosen.pick(self, &moves, slot);
            let m = &moves[i];
            if let Some(mv) = alike.as_the_first(self, i, m) {
                started[i] |= !crate::multiplayer::stays_in_zone(self, &mv);
                finals.push((i, ReplEvent::Move(mv)));
                continue;
            }
            if !self.can_move(m.obj) {
                continue;
            }
            let (worked_out, unmodified) = (finals.len(), chosen.unmodified(i));
            // CR 614.17d: a "can't enter" effect stops the event; it isn't replaced
            // (CR 614.17c).
            if m.to == Zone::Battlefield && self.cant_enter(m) || self.move_forbidden(m) {
                continue;
            }
            let ev = ReplEvent::Move(m.clone());
            let replaced = self.replace_entering(ev, chosen.snapshot(i), changed[i].take());
            // (Replaced with nothing.)
            started[i] |= replaced.is_empty();
            for e in replaced {
                // An object that can't enter the battlefield stays where it is. This also
                // covers moves a replacement effect redirected to the battlefield, and
                // entries a replacement modified (CR 614.17d: check the permanent as it
                // would exist, taking those replacements into account).
                let e = match e {
                    ReplEvent::Move(mut mv) => {
                        mv.to = crate::zones::owners_zone(self, mv.obj, mv.to);
                        if mv.to == Zone::Battlefield && self.cant_enter(&mv)
                            || self.move_forbidden(&mv)
                        {
                            continue;
                        }
                        // What it enters attached to (CR 301.5e, 303.4f–i, 310.10). An Aura
                        // with nothing it can enchant stays where it is.
                        if mv.to == Zone::Battlefield
                            && !crate::attach::entry_attachment(self, &mut mv)
                        {
                            for e in crate::attach::aura_left_on_stack(self, &mv) {
                                finals.push((i, e));
                            }
                            continue;
                        }
                        // CR 800.4b, 800.4d.
                        started[i] |= !crate::multiplayer::stays_in_zone(self, &mv);
                        crate::text_change::settle_exchanges(self, &mut mv);
                        ReplEvent::Move(mv)
                    }
                    other => {
                        started[i] = true;
                        other
                    }
                };
                finals.push((i, e));
            }
            // What an object that won't enter would have used is there for the others.
            if !crate::entry_actions::enters(&finals[worked_out..], m.obj)
                && !crate::entry_actions::enters(&finals[..worked_out], m.obj)
            {
                crate::entry_actions::doesnt_enter(self, m.obj);
            }
            if unmodified {
                alike.note(self, i, m, &finals[worked_out..]);
            }
        }
        self.zones.entry_batch_uses = prev_batch_uses;
        self.zones.texts_as_they_enter = prev_texts;
        // What some of these events were replaced with, besides or instead of a zone change,
        // happens with them, once they have (below), and the effects that existed before them
        // apply to it, whatever leaves (CR 614.4, 614.6).
        let instead =
            std::mem::replace(&mut self.zones.instead_waiting, prev_waiting).unwrap_or_default();
        let statics = (!instead.is_empty()).then(|| {
            let batch = self.open_batch_statics(true);
            self.keep_before();
            std::mem::replace(&mut self.zones.batch_statics, batch)
        });
        let log = crate::replace_log::batch_end(&log);
        // How they enter is worked out, with every other object still where it is: what
        // that has players do is done now, as they enter (`entry_actions.rs`).
        // CR 614.12b: the life and energy chosen to be paid for objects entering at the same
        // time are paid once all the choices have been made.
        let payments = std::mem::replace(&mut self.zones.entry_payments, prev_entry_payments);
        let acts = std::mem::replace(&mut self.zones.entry_actions, prev_entry_actions);
        // It's all part of their entering: no trigger check happens in the middle (see
        // `trigger_timing`).
        self.atomically(|g| {
            // (The instructions effects left for after the objects enter wait for it.)
            g.rider_scope(|g| crate::entry_costs::pay_deferred(g, payments));
            // Permanents sacrificed as these objects enter (devour), cards exiled, ... all
            // move at the same time, before any of them enters (CR 702.82a).
            g.rider_scope(|g| crate::entry_actions::perform(g, acts, &mut finals));
        });
        self.zones.leaving_together = prev_leaving_together;
        self.zones.recording_entry = prev_recording;
        let before = (self.zones.batch_statics.as_ref()).and_then(|b| b.before.clone());
        self.close_batch_statics(prev_batch_statics);
        let kept = statics.as_ref().and_then(|s| s.as_ref()?.before.clone());
        let outer_kept = kept
            .is_some()
            .then(|| std::mem::replace(&mut self.zones.performing_before, kept));
        // CR 613.7m: objects entering the battlefield simultaneously get timestamps in
        // APNAP order.
        self.order_simultaneous_entries(&mut finals);
        // CR 401.4, 404.3: the owner arranges cards put into a library position or a
        // graveyard at the same time (for "in any order", the player the effect instructs).
        crate::zones::order_simultaneous(self, &mut finals);
        crate::shuffle_rules::owners_shuffle_once(&mut finals);
        // CR 701.24c, 701.24g: libraries shuffled though another effect moves the object
        // somewhere else, and positions in a library that's shuffled at the same time.
        let (positioned, mut shuffles) =
            crate::shuffle_rules::positions_after_shuffles(&mut finals);
        // Look back in time for leaves-the-battlefield triggers and other zone-change
        // triggers that look back (CR 603.10a): leaving the battlefield, a graveyard, or
        // the stack, or a public object being put into a hand or library.
        let leaving = finals.iter().any(|(_, e)| match e {
            ReplEvent::Move(m) => {
                let from = self.obj(m.obj).zone;
                from != m.to
                    && (matches!(from, Zone::Battlefield | Zone::Graveyard(_) | Zone::Stack)
                        || (from.is_public()
                            && from != Zone::Nowhere
                            && matches!(m.to, Zone::Hand(_) | Zone::Library(_))))
            }
            _ => false,
        });
        let lookback = leaving.then(|| match &before {
            Some(b) => b.lookback.clone(),
            None => Arc::new(self.lookback_snapshot()),
        });
        let mut out: Vec<Option<ObjectId>> = vec![None; moves.len()];
        let entering: Vec<ObjectId> = finals
            .iter()
            .filter_map(|(_, e)| match e {
                ReplEvent::Move(m) if m.to == Zone::Battlefield => Some(m.obj),
                _ => None,
            })
            .collect();
        self.entering = entering;
        // CR 406.4: cards exiled face down together form a pile.
        let face_down_exiles: Vec<(usize, Option<ObjectId>)> = finals
            .iter()
            .filter_map(|(i, e)| match e {
                ReplEvent::Move(m) if m.to == Zone::Exile && m.etb.face_down.is_some() => {
                    Some((*i, m.etb.exiled_with.or(m.source)))
                }
                _ => None,
            })
            .collect();
        // Each permanent leaving with others, as it was before any of them left (CR 603.10,
        // 608.2h), whichever of them the moves below take first: an Aura or Equipment leaving
        // at the same time was still attached to it (it was enchanted or equipped), it was
        // attacking or blocking alone (CR 506.5) and part of its blocks, and it had what the
        // others' abilities gave it (the ice counter Draugr Necromancer has one exiled with
        // makes the game compute characteristics without that one). If part of the event has
        // happened already, as it was before that ([`Game::keep_before`]).
        let mut were: BTreeMap<ObjectId, (GameObject, LeftBattlefield)> = BTreeMap::new();
        for (_, e) in &finals {
            let ReplEvent::Move(m) = e else { continue };
            let leaves = m.to != Zone::Battlefield
                && self.obj(m.obj).zone == Zone::Battlefield
                && self.is_live(m.obj);
            if !leaves || finals.len() == 1 && before.is_none() {
                continue;
            }
            let was = match before.as_ref().and_then(|b| b.permanent(m.obj)) {
                Some(was) => was.clone(),
                None => (self.obj(m.obj).clone(), self.battlefield_status(m.obj)),
            };
            were.insert(m.obj, was);
        }
        crate::replace_log::batch_performed(&log);
        self.zones.moving_together += 1;
        let just_enters: Vec<bool> = (finals.iter())
            .map(|(i, e)| alike.just_enters(*i, e))
            .collect();
        for (n, (i, e)) in finals.into_iter().enumerate() {
            if n == positioned {
                for (library, by) in shuffles.drain(..) {
                    self.shuffle_library_by(library, by);
                }
            }
            match e {
                ReplEvent::Move(mut m) => {
                    self.zones.more_just_enter = matches!(just_enters[n..], [true, true, ..]);
                    let was = were.remove(&m.obj);
                    m.obj = crate::shuffle_rules::still_in_its_library(self, m.obj);
                    let r = match was {
                        Some(was) if self.is_live(m.obj) => self.leave_as(was, m, lookback.clone()),
                        _ => self.perform_move(m, lookback.clone()),
                    };
                    self.zones.more_just_enter = false;
                    if out[i].is_none() {
                        out[i] = r;
                    }
                }
                other => self.execute_repl_event(other),
            }
        }
        for (library, by) in shuffles {
            self.shuffle_library_by(library, by);
        }
        for a in &arranged {
            crate::library::arrange(self, a);
        }
        self.zones.moving_together -= 1;
        // CR 205.3d, 611.2e: a permanent an effect says is a Zombie as it enters is one only
        // if it's a creature then.
        if self.zones.moving_together == 0 {
            crate::subtype_gain::lock_as_entered(self);
        }
        // An object moved by the instructions that replaced its move (CR 614.6) is what they
        // made of it (a creature was destroyed all the same, Fumigate's ruling); so is a melded
        // or merged commander split up as it goes to the command zone (CR 903.9c,
        // [`crate::commander_rules::command_zone_instead`]).
        for (i, m) in moves.iter().enumerate() {
            if out[i].is_none() && started[i] {
                out[i] = self.obj(m.obj).next;
            }
        }
        self.entering = prev_entering;
        crate::zones::face_down_exiled(
            self,
            face_down_exiles
                .into_iter()
                .filter_map(|(i, src)| out[i].map(|o| (o, src)))
                .collect(),
        );
        if let Some(outer_kept) = outer_kept {
            self.zones.performing_before = outer_kept;
        }
        if let Some(statics) = statics.flatten() {
            let outer = self.zones.batch_statics.replace(statics);
            self.do_waiting_instead(instead);
            self.close_batch_statics(outer);
        }
        self.run_post_replacement_effects();
        self.recompute();
        let entered: Vec<ObjectId> = out.iter().flatten().copied().collect();
        self.entered_simultaneously(&entered);
        crate::replace_log::followup_end(self, log);
        (out, started)
    }

    /// Whether a "can't enter the battlefield" effect from a static ability applies to an
    /// object as it currently exists. Moves use [`Game::cant_enter`], which checks the
    /// object as it would exist on the battlefield (CR 614.17d).
    pub fn cant_enter_battlefield(&self, obj: ObjectId) -> bool {
        self.cant_enter_from_its_zone(obj)
            || self.cant_effects().iter().any(|(s, c, r)| match r {
                Restriction::CantEnterBattlefield(f) | Restriction::CantEnter(f) => {
                    self.matches(obj, f, &Ctx::new(Some(*s), *c))
                }
                _ => false,
            })
    }

    /// Whether "[cards] in [zones] can't enter the battlefield" stops the object from
    /// entering: the card is checked as it exists in its current zone, before it would
    /// move (Kunoros, Hound of Athreos; Grafdigger's Cage).
    pub fn cant_enter_from_its_zone(&self, obj: ObjectId) -> bool {
        match self.obj(obj).zone.kind() {
            Some(zone) => self.cant_enter_from(obj, zone),
            None => false,
        }
    }

    /// Whether "[cards] in [zones] can't enter the battlefield" stops `obj`, as it
    /// currently exists, from entering from `zone`.
    pub(crate) fn cant_enter_from(&self, obj: ObjectId, zone: ZoneKind) -> bool {
        let check = |r: &Restriction, ctx: &Ctx| match r {
            Restriction::CantEnterFrom { what, zones } => {
                zones.contains(&zone) && self.matches(obj, what, ctx)
            }
            _ => false,
        };
        self.cant_effects()
            .iter()
            .any(|(s, c, r)| check(r, &Ctx::new(Some(*s), *c)))
            || self.rule_effects.iter().any(|e| {
                e.objects.as_ref().is_none_or(|v| v.contains(&obj))
                    && check(&e.restriction, &Ctx::new(e.source, e.controller))
            })
    }

    /// Zone changes the rules forbid outright; the object stays where it is. Instant and
    /// sorcery cards (and token copies of them) can't enter the battlefield unless they
    /// enter face down (CR 110.4, 111.5, 708.2), and nontraditional cards can't be brought
    /// into the game from outside it (CR 108.5) — a dungeon card only by venturing into
    /// the dungeon (CR 309.2a, 309.2d).
    pub fn move_forbidden(&self, mv: &MoveEv) -> bool {
        let o = self.obj(mv.obj);
        // CR 712.11a: a card that isn't a double-faced card put onto the battlefield
        // transformed stays in its current zone.
        if mv.to == Zone::Battlefield
            && mv.etb.transformed
            && mv.etb.face_down.is_none()
            && !crate::transform_rules::can_enter_transformed(self, mv.obj)
        {
            return true;
        }
        if mv.to == Zone::Battlefield && mv.etb.face_down.is_none() {
            let face = if mv.etb.transformed {
                Some(FaceState::Back)
            } else {
                mv.etb.face
            };
            let types = match (face, &o.card) {
                (Some(f), Some(card)) if o.kind == ObjKind::Card => {
                    card.characteristics(f).card_types
                }
                // CR 701.27j, 701.28h: nor does a copy of a double-faced spell (the engine
                // has made it a token already; for the rules it's still a spell copy, CR
                // 608.3f) entering transformed or converted when the card it copies has an
                // instant or sorcery back face; it's put into its owner's graveyard instead,
                // where it ceases to exist (CR 704.5e).
                (Some(FaceState::Back), Some(card))
                    if mv.etb.transformed
                        && card.layout.is_double_faced()
                        && card.faces.len() > 1 =>
                {
                    card.characteristics(FaceState::Back).card_types
                }
                _ => o.chars.card_types,
            };
            if types.contains(CardType::Instant) || types.contains(CardType::Sorcery) {
                return true;
            }
        }
        if matches!(o.zone, Zone::Outside(_)) && !matches!(mv.to, Zone::Outside(_)) {
            if let Some(card) = &o.card {
                let venture = mv.cause == MoveCause::Venture
                    && mv.to == Zone::Command
                    && card.front().chars.card_types.contains(CardType::Dungeon);
                if crate::variants::is_nontraditional(card) && !venture {
                    return true;
                }
            }
        }
        // CR 702.26b: a phased-out permanent can't be affected by anything.
        if crate::kw::phasing::move_forbidden(self, mv) {
            return true;
        }
        // CR 400.4b, 407.3, 407.4: the command zone and the ante zone; CR 309.2c, 315.3:
        // dungeon and conspiracy cards.
        crate::zones::move_forbidden(self, mv) || crate::variants::stays_in_command_zone(self, mv)
    }

    /// Whether an object can be moved to a zone: it's a current object in some zone, or a
    /// newly created object (a token or card) that hasn't been put anywhere yet.
    pub fn can_move(&self, id: ObjectId) -> bool {
        let o = self.obj(id);
        // A token that has left the battlefield stays where it is (CR 111.8). (A copy of a
        // permanent spell on the stack becomes a token as it resolves, CR 111.13.)
        if o.kind == ObjKind::Token
            && !matches!(o.zone, Zone::Battlefield | Zone::Nowhere | Zone::Stack)
        {
            return false;
        }
        self.is_live(id) || self.is_new_object(id)
    }

    /// Whether `id` is a newly created object (a token or card) that hasn't been put
    /// anywhere yet. (Not what only stands for a card, `GameObject::stand_in`.)
    pub(crate) fn is_new_object(&self, id: ObjectId) -> bool {
        let o = self.obj(id);
        o.zone == Zone::Nowhere
            && o.stand_in.is_none()
            && o.next.is_none()
            && o.prev.is_none()
            && o.kind != ObjKind::StackAbility
    }

    /// The player a permanent enters the battlefield under the control of with this move by
    /// default: for a permanent spell, the player who put it onto the stack, though an effect
    /// that gave another player control of it goes on applying to the permanent (CR 110.2b;
    /// [`Game::entering_controller`]).
    pub fn entry_controller(&self, m: &MoveEv) -> PlayerId {
        let o = self.obj(m.obj);
        m.etb
            .controller
            .or(if o.zone == Zone::Stack {
                Some(o.controller)
            } else {
                None
            })
            .or(m.by)
            .unwrap_or(o.owner)
    }

    /// Reorders simultaneous moves onto the battlefield so they receive timestamps in
    /// APNAP order (CR 613.7m): each player's objects in the order that player chooses,
    /// the active player's first. Other moves keep their places.
    fn order_simultaneous_entries(&mut self, finals: &mut [(usize, ReplEvent)]) {
        let slots: Vec<usize> = finals
            .iter()
            .enumerate()
            .filter(|(_, (_, e))| matches!(e, ReplEvent::Move(m) if m.to == Zone::Battlefield))
            .map(|(i, _)| i)
            .collect();
        if slots.len() < 2 {
            return;
        }
        let mut entries: Vec<Option<(usize, ReplEvent)>> =
            slots.iter().map(|i| Some(finals[*i].clone())).collect();
        let controller = |g: &Game, e: &ReplEvent| match e {
            ReplEvent::Move(m) => g.entering_controller(m),
            _ => g.turn.active,
        };
        // Each player's objects are listed (and, by default, given timestamps) in an order
        // that doesn't depend on seats, as `sort_objects_apnap` orders them: by owner in
        // APNAP order, then in creation order. Not in the order the moves were proposed,
        // which can follow object ids across owners.
        let moved = |e: &Option<(usize, ReplEvent)>| match e {
            Some((_, ReplEvent::Move(m))) => Some(m.obj),
            _ => None,
        };
        let mut seat_free: Vec<ObjectId> = entries.iter().filter_map(moved).collect();
        self.sort_objects_apnap(&mut seat_free);
        let seat_free: BTreeMap<ObjectId, usize> = seat_free
            .into_iter()
            .enumerate()
            .map(|(i, o)| (o, i))
            .collect();
        let key = |e: &Option<(usize, ReplEvent)>| moved(e).and_then(|o| seat_free.get(&o));
        let mut ordered: Vec<(usize, ReplEvent)> = Vec::new();
        for p in self.apnap() {
            let mut mine: Vec<usize> = entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.as_ref().is_some_and(|(_, ev)| controller(self, ev) == p))
                .map(|(k, _)| k)
                .collect();
            mine.sort_by_key(|k| key(&entries[*k]));
            let order: Vec<usize> = if mine.len() >= 2 {
                let names = mine
                    .iter()
                    .map(|k| match &entries[*k] {
                        Some((_, ReplEvent::Move(m))) => self.describe(m.obj),
                        _ => String::new(),
                    })
                    .collect();
                self.ask_order(
                    p,
                    "Order objects entering the battlefield (first = oldest)",
                    names,
                )
            } else {
                (0..mine.len()).collect()
            };
            for i in order {
                if let Some(e) = entries[mine[i]].take() {
                    ordered.push(e);
                }
            }
        }
        ordered.extend(entries.into_iter().flatten());
        for (k, i) in slots.iter().enumerate() {
            finals[*i] = ordered[k].clone();
        }
    }

    /// Snapshot of the triggered abilities that function right now, with their sources and
    /// controllers, for abilities that look back in time (CR 603.10).
    pub fn lookback_snapshot(&self) -> LookbackSnapshot {
        let sources = self.current_trigger_sources();
        // How the permanents look now, for an intervening "if" checked as an ability that
        // looks back triggers (CR 603.10: "the appearance of objects immediately prior to
        // the event"); only when there's such a condition to check: a functioning
        // triggered ability, or a delayed one, that can look back and has one (cloning
        // every permanent at every zone change that can be looked back at would be wasted
        // on the far more common "When this enters, if ..." and "At the beginning of ...,
        // if ...").
        // (Also for a trigger condition of such an ability that reads other permanents:
        // Kraven the Hunter's "a creature an opponent controls with the greatest power among
        // creatures that player controls dies", `lookback_reads`.)
        use crate::lookback_reads::reads_other_permanents;
        use crate::triggers::{delayed_intervening, may_look_back};
        let appearance = (sources.iter().any(|(_, _, a)| {
            matches!(&a.kind, crate::ability::AbilityKind::Triggered(t)
                if may_look_back(&t.trigger)
                    && (t.intervening_if.is_some() || reads_other_permanents(&t.trigger)))
        }) || self.delayed_triggers.iter().any(|d| {
            delayed_intervening(&d.trigger, &d.body).is_some_and(|(t, _)| may_look_back(&t))
                || (may_look_back(&d.trigger) && reads_other_permanents(&d.trigger))
        }))
        .then(|| Arc::new(self.permanents().cloned().collect::<Vec<_>>()));
        LookbackSnapshot {
            appearance,
            sources,
            additional_triggers: self
                .statics
                .other
                .iter()
                .filter(|(_, _, e)| matches!(e, StaticEffect::AdditionalTrigger { .. }))
                .cloned()
                .collect(),
            trigger_suppressions: crate::kw::torpor::snapshot(self),
        }
    }

    /// The status of permanent `id` now, kept as its last known information when it leaves
    /// the battlefield (CR 603.10a, 608.2h): combat, what's attached to it, whether it's
    /// attached to something, its blocks. A phased-out one's is what it was as it phased out
    /// (CR 702.26b).
    pub(crate) fn battlefield_status(&self, id: ObjectId) -> LeftBattlefield {
        let o = self.obj(id);
        if let (true, Some(l)) = (o.phased_out, o.left_battlefield.as_deref()) {
            return l.clone();
        }
        let attachments = self.attachments_of(Entity::Object(id));
        let has = |s: &str| {
            attachments
                .iter()
                .any(|a| self.obj(*a).chars.has_subtype(s))
        };
        LeftBattlefield {
            attacking: self.is_attacking(id),
            blocking: self.is_blocking(id),
            blocked: self.combat.as_ref().is_some_and(|c| c.is_blocked(id)),
            enchanted: has("Aura"),
            equipped: has("Equipment"),
            attached: self.obj(id).attached_to.is_some_and(|a| match a {
                Entity::Player(_) => true,
                // A permanent, or a card in the zone the Aura's enchant ability names
                // (Spellweaver Volute).
                Entity::Object(x) => {
                    self.is_live(x) && crate::attach::can_be_attached_where_it_is(self, id, x)
                }
            }),
            alone: crate::combat::alone_status(self, id),
            blocks: self
                .combat
                .as_ref()
                .map(|c| {
                    c.blockers
                        .iter()
                        .flat_map(|b| b.blocking.iter().map(move |a| (b.id, *a)))
                        .filter(|(b, a)| *b == id || *a == id)
                        .collect()
                })
                .unwrap_or_default(),
            attachments,
        }
    }

    /// Performs the zone change `m` of a permanent, which leaves the battlefield as `was`
    /// (CR 608.2h), as it was before the event the zone change is a part of.
    fn leave_as(
        &mut self,
        (was, status): (GameObject, LeftBattlefield),
        m: MoveEv,
        lookback: Option<Arc<LookbackSnapshot>>,
    ) -> Option<ObjectId> {
        let id = m.obj;
        let o = &mut self.objects[id.0 as usize];
        // (The cards exiled with it in the same event are among those exiled with it.)
        let linked = std::mem::take(&mut o.linked);
        *o = GameObject { linked, ..was };
        let new = self.perform_move(m, lookback);
        if let Some(left) = &mut self.objects[id.0 as usize].left_battlefield {
            **left = status;
        }
        new
    }

    /// Performs a (final, already-replaced) zone change.
    pub(crate) fn perform_move(
        &mut self,
        m: MoveEv,
        lookback: Option<Arc<LookbackSnapshot>>,
    ) -> Option<ObjectId> {
        // "As this enters" choices are part of the move: no trigger check happens in the
        // middle of it (see `trigger_timing`).
        let from = self.obj(m.obj).zone;
        let to = self.atomically(|g| g.perform_move_now(m, lookback));
        if let Zone::Outside(p) = from {
            crate::limited_basics::stock(self, p);
        }
        to
    }

    fn perform_move_now(
        &mut self,
        mut m: MoveEv,
        lookback: Option<Arc<LookbackSnapshot>>,
    ) -> Option<ObjectId> {
        let old_id = m.obj;
        if !self.can_move(old_id) {
            return None;
        }
        // CR 800.4b, 800.4d: not onto the battlefield or stack under the control of (or
        // owned by) a player who has left the game.
        if crate::multiplayer::stays_in_zone(self, &m) {
            return None;
        }
        let from = self.obj(old_id).zone;
        let kind = self.obj(old_id).kind;
        if kind == ObjKind::StackAbility {
            self.remove_from_stack(old_id);
            return None;
        }
        // CR 708.9: a face-down permanent or spell is revealed as it leaves.
        crate::facedown::moving(self, old_id, m.to);
        if let Some(list) = self.zone_list_mut(from) {
            list.retain(|x| *x != old_id);
        }
        if from == Zone::Battlefield {
            // Last known information about its status (CR 603.10a, 608.2h). Permanents
            // leaving together get the status each had before any of them left
            // (`Game::leave_as`).
            let status = self.battlefield_status(old_id);
            self.objects[old_id.0 as usize].left_battlefield = Some(Box::new(status));
            crate::combat::remove_from_combat(self, old_id);
            // Unpair soulbond partners.
            if let Some(p) = self.obj(old_id).paired_with {
                self.objects[p.0 as usize].paired_with = None;
            }
        }
        if from == Zone::Exile && kind == ObjKind::CardCopy {
            crate::designations::prepared_copy_left_exile(self, old_id);
        }
        // Who'll control the permanent it becomes, by default and as it is.
        let default_controller = self.entry_controller(&m);
        let entering_controller = self.entering_controller(&m);
        let old_was_creature = self.obj(old_id).is_creature();
        // An Aura, Equipment, or Fortification leaving the battlefield becomes unattached.
        let was_attached_to = if from == Zone::Battlefield {
            self.obj(old_id).attached_to
        } else {
            None
        };
        let new_id = self.create_incarnation(old_id, m.to);
        self.objects[new_id.0 as usize].moved_by = m.by;
        // CR 704.6d: a commander put into a graveyard or exile since the last check.
        if self.obj(new_id).is_commander && matches!(m.to, Zone::Graveyard(_) | Zone::Exile) {
            self.commander_moved_since_last_sba.insert(new_id);
        }
        if from == Zone::Stack && m.to == Zone::Battlefield {
            // Effects of resolved spells and abilities that changed a permanent spell
            // continue to apply to the permanent it becomes (CR 112.4, 110.2b, 400.7a).
            // (Prevention effects for damage from it follow it through `Filter::Objects`,
            // CR 400.7c.) So do static abilities' grants of abilities that function on the
            // battlefield (CR 400.7b), not the others (`Game::stack_only_effects`).
            for e in self.effects.iter_mut() {
                if self.stack_only_effects.contains(&e.id) {
                    continue;
                }
                if let Affected::Objects(v) = &mut e.affected {
                    for x in v.iter_mut().filter(|x| **x == old_id) {
                        *x = new_id;
                    }
                }
            }
        }
        if m.to == Zone::Battlefield {
            // Choices made as it entered (CR 614.12a) or while it was cast are the
            // permanent's choices (CR 607.2d), still linked to the abilities that made
            // them.
            crate::acquired_links::entered(self, old_id, new_id);
            let ch = self.obj(old_id).choices.clone();
            let linked = self.obj(old_id).linked_choices.clone();
            let n = &mut self.objects[new_id.0 as usize];
            n.choices = ch;
            for (link, c) in linked {
                n.linked_choices.entry(link).or_insert(c);
            }
            // So are the cards exiled with it as it entered ("As this creature enters,
            // exile a creature card from your graveyard", CR 607.2b, 614.12).
            let n = &mut self.objects[new_id.0 as usize];
            for (link, o) in m.etb.exiled_as_it_entered.iter() {
                let v = n.linked.entry(*link).or_default();
                if !v.contains(o) {
                    v.push(*o);
                }
            }
            // So are the objects noted as it entered ("As this creature enters, choose
            // another creature you control", see `linked_notes`).
            crate::linked_notes::carry(self, old_id, new_id);
        }
        {
            let face = m.etb.face;
            let n = &mut self.objects[new_id.0 as usize];
            n.zone = m.to;
            // A permanent put onto the battlefield flipped is flipped (CR 110.5b), a card
            // that isn't a flip card too, and one that also enters transformed (daybound at
            // night): its status, CR 110.5c, which a copy effect makes relevant (CR 707.3).
            if face == Some(FaceState::Flipped) && m.to == Zone::Battlefield {
                n.flipped = true;
            }
            if let Some(f) = face {
                n.face = f;
            }
            if m.etb.transformed {
                n.face = FaceState::Back;
            }
            // Only a flip card has its alternative characteristics (CR 710.2), and only on
            // the battlefield; any other card has its normal ones.
            if n.face == FaceState::Flipped {
                let flip_card = n
                    .card
                    .as_ref()
                    .is_some_and(|c| c.layout == crate::card::Layout::Flip && c.faces.len() > 1);
                if !(flip_card && m.to == Zone::Battlefield) {
                    n.face = FaceState::Front;
                }
            }
            if let Some(card) = n.card.clone() {
                n.base = card.characteristics(n.face);
            }
        }
        // CR 701.24c: the library an effect would have shuffled it into is shuffled even
        // though another effect moves it somewhere else, before it's put into a position of
        // that library (CR 701.24g). (`move_objects` does so for all the objects it moves.)
        if let Some((library, by)) = m.etb.still_shuffled {
            self.shuffle_library_by(library, by);
        }
        match m.to {
            Zone::Battlefield => {
                let controller = entering_controller;
                {
                    let n = &mut self.objects[new_id.0 as usize];
                    n.controller = controller;
                    n.base_controller = default_controller;
                    n.tapped = m.etb.tapped;
                    n.summoning_sick = true;
                    n.cast = m.etb.cast.clone().map(Box::new);
                    if let Some(k) = m.etb.face_down {
                        n.face_down = true;
                        n.choices.text =
                            Some(m.etb.face_down_way.clone().unwrap_or(k.name().into()));
                    }
                    if let Some(to) = m.etb.attach_to {
                        n.attached_to = Some(to);
                        n.attached_since = n.timestamp;
                    }
                }
                // The copy effects it enters with, and the effects its "as this enters"
                // abilities created as it entered, which apply to the permanent from whatever
                // zone it entered (CR 614.1c, 614.12; `EtbInfo::entry_effects`).
                let copy_effect = m
                    .etb
                    .copy_of
                    .map(|_| m.etb.copy_effect.unwrap_or_else(|| self.new_effect_id()));
                m.etb.copy_effect = copy_effect;
                for (mut e, later) in m.etb.entry_effects(self, old_id, new_id, controller) {
                    if e.id == 0 {
                        e.id = self.new_effect_id();
                    }
                    e.timestamp = if later {
                        self.new_timestamp()
                    } else {
                        self.obj(new_id).timestamp
                    };
                    self.effects.push(e);
                }
                self.battlefield.push(new_id);
                if from == Zone::Stack {
                    // A text change made to a permanent spell continues to apply to the
                    // permanent it becomes (Sleight of Mind rulings).
                    for e in self.effects.iter_mut() {
                        if e.mods
                            .iter()
                            .any(|x| matches!(x, Modification::ChangeText { .. }))
                            || self.carried_effects.contains(&e.id)
                        {
                            if let Affected::Objects(v) = &mut e.affected {
                                if v.contains(&old_id) {
                                    v.push(new_id);
                                }
                            }
                        }
                    }
                }
                if let Some(EntersAs {
                    source,
                    controller: ctl,
                    mods,
                    only_if,
                }) = m.etb.with_mods.clone()
                {
                    // CR 611.2e, 613.7n. Characteristics listed for a permanent put onto
                    // the battlefield face down are its face-down characteristics: they
                    // stop applying as it's turned face up (CR 708.2a, 708.8).
                    let id = self.new_effect_id();
                    let ts = self.new_timestamp();
                    let first = self.effects.len();
                    self.effects.push(ContinuousEffect {
                        id,
                        source,
                        controller: ctl,
                        timestamp: ts,
                        duration: if m.etb.face_down.is_some() {
                            Duration::WhileFaceDown
                        } else {
                            Duration::Permanent
                        },
                        affected: Affected::Objects(vec![new_id]),
                        mods,
                        layer1: None,
                        created_turn: self.turn.number,
                    });
                    // A subtype it can't have as it enters (Rise from the Grave returning a
                    // God that isn't a creature) is never gained (CR 205.3d; looked at once all
                    // that enters with it is there: `subtype_gain::lock_as_entered`). An
                    // ability it can't have isn't added at all (CR 113.11: Valkyrie's Call's
                    // "It has flying" for a creature that can't have flying, `kw/cant_have.rs`).
                    self.zones.entered_as.push((id, only_if));
                    crate::kw::cant_have::drop_ungrantable_keywords(self, first);
                }
                if self.zones.more_just_enter {
                    self.dirty = true;
                } else {
                    self.recompute();
                    if m.etb.attach_to.is_some() {
                        crate::kw::became_attached(self, new_id);
                        if self.dirty {
                            self.recompute();
                        }
                    }
                }
                // Counters it enters with (CR 122.6): worked out as the event of its entering
                // was replaced (`entering_counters.rs`). A move that didn't go through the
                // pipeline has them worked out now, from the permanent.
                if !m.etb.counters_settled {
                    let mut here = m.clone();
                    here.obj = new_id;
                    here.etb.controller = Some(controller);
                    for mut c in self.entry_counter_effects(&here, &[]).intrinsic {
                        self.choose_entering_lore(&mut c, &here);
                        if let ReplacementAction::EnterWithCounters(k, Value::Const(n)) =
                            c.def.action
                        {
                            m.etb.counters.push((k, n as u32));
                        }
                    }
                }
                // Copy exceptions that are additional effects or conditional
                // (CR 707.9e–707.9g).
                let copy_extras = crate::copy_rules::apply_copy_extras(
                    self,
                    new_id,
                    copy_effect,
                    m.etb.copy_of,
                    &m.etb.copy_extras,
                );
                // CR 122.6a: its controller puts them on it, unless the effect has another
                // player put them (tribute's chosen opponent).
                let given = crate::entering_counters::merged(
                    m.etb
                        .counters
                        .iter()
                        .map(|(k, n)| (k.clone(), *n, controller))
                        .chain(m.etb.counters_by.iter().cloned()),
                );
                // One event for each kind, whoever puts them (`counters_together.rs`).
                let mut kinds: Vec<CounterKind> = Vec::new();
                for (kind, ..) in &given {
                    if !kinds.contains(kind) {
                        kinds.push(kind.clone());
                    }
                }
                for kind in kinds {
                    let of_kind = given.iter().filter(|x| x.0 == kind).map(|x| {
                        let how = crate::event_causes::CounterPut {
                            source: None,
                            by: Some(x.2),
                            origin: crate::events::CounterOrigin::Effect,
                        };
                        (how, x.1)
                    });
                    let Some(ev) = ReplEvent::counters(
                        Entity::Object(new_id),
                        kind.clone(),
                        of_kind.collect(),
                    ) else {
                        continue;
                    };
                    let replaced = if m.etb.counters_settled {
                        vec![ev]
                    } else {
                        self.replace(ev)
                    };
                    for e in replaced {
                        let (ReplEvent::AddCounters { target, kind, .. }
                        | ReplEvent::AddCountersTogether { target, kind, .. }) = &e
                        else {
                            continue;
                        };
                        let parts = e.counter_parts();
                        let n = crate::replacement::event_amount(&e).unwrap_or(0);
                        if *target == Entity::Object(new_id) {
                            let ts = self.new_timestamp();
                            let ob = &mut self.objects[new_id.0 as usize];
                            *ob.counters.entry(kind.clone()).or_insert(0) += n;
                            ob.counter_timestamps.insert(kind.clone(), ts);
                            // Its characteristics can depend on its counters.
                            self.dirty = true;
                            // Counters it's given as it enters are "put" on it (CR 122.6),
                            // e.g. a Saga's first lore counter triggers chapter I (715.3a).
                            if n > 0 {
                                self.history.counters_put =
                                    self.history.counters_put.saturating_add(n);
                                self.emit(Event::counters_added(
                                    *target,
                                    kind.clone(),
                                    &parts,
                                    None,
                                ));
                            }
                        }
                    }
                }
                // CR 310.9a: as a battle enters, its controller chooses its protector.
                crate::battle::choose_protector_as_it_enters(self, new_id);
                // "As this enters" effects (CR 614.1c). They're part of the event of its
                // entering (CR 603.6d), like the counters it was given above, so that its own
                // abilities see both ("Whenever a +1/+1 counter is put on ~").
                self.batch_hold += 1;
                for (mut c, e) in m.etb.as_enters.clone().into_iter().chain(copy_extras) {
                    c.source = Some(new_id);
                    c.controller = controller;
                    let before = self.effects.len();
                    self.exec(&e, &mut c);
                    crate::layers::as_enters_copiable(self, new_id, before);
                }
                self.batch_hold -= 1;
                if let Some(eid) = copy_effect {
                    // CR 607.2d, 707.9: choices made as it entered by the abilities it has
                    // through the copy effect belong to those abilities as copied.
                    let n = &mut self.objects[new_id.0 as usize];
                    let copied: Vec<(u16, crate::object::Choices)> = n
                        .linked_choices
                        .iter()
                        .map(|(k, c)| (crate::layers::copied_link(*k, eid), c.clone()))
                        .collect();
                    for (k, c) in copied {
                        n.linked_choices.entry(k).or_insert(c);
                    }
                    self.dirty = true;
                }
                if let Some(target) = m.etb.attacking {
                    crate::combat::put_onto_battlefield_attacking(self, new_id, target);
                }
                if let Some(attacker) = m.etb.blocking {
                    crate::combat::put_onto_battlefield_blocking(self, new_id, attacker);
                }
            }
            // CR 111.6, 111.7: a token isn't a card. One put into a library stays in that
            // zone until it ceases to exist, but it isn't among the library's cards: it's
            // never revealed, drawn or counted as one (the library is still shuffled).
            Zone::Library(p) if self.objects[new_id.0 as usize].kind == ObjKind::Token => {
                if m.pos == LibraryPosition::Shuffled && !m.etb.shuffled_along {
                    self.shuffle_library_by(p, shuffled_by(&m, p));
                }
            }
            Zone::Library(p) => {
                let lib = &mut self.players[p.idx()].library;
                match m.pos {
                    LibraryPosition::Top => lib.push(new_id),
                    LibraryPosition::Bottom | LibraryPosition::BottomRandom => {
                        lib.insert(0, new_id)
                    }
                    LibraryPosition::FromTop(n) => {
                        let idx = lib.len().saturating_sub(n as usize);
                        lib.insert(idx, new_id);
                    }
                    LibraryPosition::Shuffled => {
                        lib.push(new_id);
                        if m.etb.shuffled_along {
                            self.randomize_library(p);
                        } else {
                            self.shuffle_library_by(p, shuffled_by(&m, p));
                        }
                    }
                }
            }
            Zone::Exile => {
                if m.etb.face_down.is_some() {
                    self.objects[new_id.0 as usize].face_down = true;
                }
                self.exile.push(new_id);
            }
            Zone::Nowhere => {}
            other => {
                if let Some(list) = self.zone_list_mut(other) {
                    list.push(new_id);
                }
            }
        }
        // Linked exile (CR 607): remember cards exiled by a source — also by a source
        // that has left its zone (sacrificed to pay the ability's cost): the ability's
        // later instructions ("At the beginning of the next end step, return the exiled
        // cards ...") still find them through its last known information.
        if let (Some(src), Zone::Exile) = (m.etb.exiled_with.or(m.source), m.to) {
            if self.try_obj(src).is_some() {
                let link = m.etb.link.unwrap_or(self.current_link);
                self.objects[src.0 as usize]
                    .linked
                    .entry(link)
                    .or_default()
                    .push(new_id);
            }
        }
        // Counters it's given as it moves to another zone ("exile it with three time
        // counters on it", see `destinations.rs`); a permanent's are put on it as it
        // enters, above.
        if m.to != Zone::Battlefield && !m.etb.counters.is_empty() {
            let how = crate::event_causes::CounterPut {
                source: m.etb.exiled_with.or(m.source),
                by: m.by,
                origin: crate::events::CounterOrigin::Effect,
            };
            for (k, n) in m.etb.counters.clone() {
                self.put_counters(Entity::Object(new_id), &k, n, how);
            }
        }
        if m.to == Zone::Battlefield && self.obj(new_id).zone == Zone::Battlefield {
            self.history.permanents_entered.push(EnteredPermanent {
                controller: self.obj(new_id).controller,
                id: new_id,
                as_entered: None,
            });
        }
        if from == Zone::Battlefield {
            self.history.permanents_left.push(old_id);
            if old_was_creature && matches!(m.to, Zone::Graveyard(_)) {
                self.history.creatures_died.push(old_id);
            }
        }
        if matches!(from, Zone::Graveyard(_)) {
            *self
                .history
                .cards_left_graveyard
                .entry(self.obj(old_id).owner)
                .or_insert(0) += 1;
        }
        self.dirty = true;
        self.log(|g| {
            format!(
                "{} moves {:?} -> {:?} ({:?})",
                g.describe(old_id),
                from,
                m.to,
                m.cause
            )
        });
        self.emit(Event::ZoneChange {
            old: old_id,
            new: new_id,
            from,
            to: m.to,
            cause: m.cause,
            by: m.by,
            lookback,
        });
        // Where in the library it went, for every player to know (Tolarian Contempt's
        // ruling; `zones::library_position_event`).
        if let Zone::Library(p) = m.to {
            // CR 401.7: the bottom, if the library had too few cards.
            let pos = match m.pos {
                LibraryPosition::FromTop(n) if self.player(p).library.len() <= n as usize => {
                    LibraryPosition::Bottom
                }
                pos => pos,
            };
            if let Some(e) = crate::zones::library_position_event(p, new_id, pos) {
                self.emit(e);
            }
        }
        if m.to == Zone::Battlefield {
            // A permanent entering the battlefield attached to an object or player becomes
            // attached to it (CR 303.4a, 603.2e): "whenever an Aura becomes attached"
            // triggers (Brood Keeper's rulings).
            if let Some(to) = m.etb.attach_to {
                if self.obj(new_id).attached_to == Some(to) {
                    self.emit(Event::Attached { obj: new_id, to });
                }
            }
        }
        if let Some(host) = was_attached_to {
            // CR 603.10c: looks back in time (to the snapshot taken for this move).
            self.emit(Event::Unattached {
                obj: old_id,
                from: host,
            });
        }
        if from == Zone::Battlefield {
            // CR 731.3: the other components of a merged or melded permanent.
            crate::merge::after_leaving(self, old_id, new_id, &m);
        }
        Some(new_id)
    }

    /// Executes a final (post-replacement) event of any kind.
    pub fn execute_repl_event(&mut self, e: ReplEvent) {
        match e {
            // Performed by the keyword action itself (see `Game::replace_action`).
            ReplEvent::Action { .. } => {}
            ReplEvent::Move(m) => {
                self.perform_move(m, None);
            }
            ReplEvent::Damage {
                source,
                target,
                amount,
                combat,
            } => self.perform_damage(source, target, amount, combat, &mut None),
            ReplEvent::Draw { player } => {
                self.perform_draw(player);
            }
            ReplEvent::GainLife { player, amount } => self.perform_gain_life(player, amount),
            ReplEvent::LoseLife {
                player,
                amount,
                from_damage,
            } => {
                // What a player loses to damage, the rules cause (CR 120.3a).
                let rules = crate::event_causes::Performing::RULES;
                let outer = from_damage.then(|| self.perform(Some(rules)));
                self.perform_lose_life(player, amount);
                if let Some(outer) = outer {
                    self.perform(outer);
                }
            }
            ReplEvent::AddCounters {
                target, ref kind, ..
            }
            | ReplEvent::AddCountersTogether {
                target, ref kind, ..
            } => {
                let kind = kind.clone();
                self.perform_add_counters(target, kind, &e.counter_parts())
            }
            ReplEvent::CreateTokens {
                creator,
                controller,
                spec,
                count,
                ..
            } => {
                self.perform_create_tokens(creator, controller, &spec, count);
            }
            ReplEvent::Destroy { obj, source, by } => {
                let owner = self.obj(obj).owner;
                // The move to the graveyard is itself subject to replacement effects
                // ("if it would die, exile it instead"), as in `destroy_all`.
                if self
                    .move_object_ev(MoveEv {
                        obj,
                        to: Zone::Graveyard(owner),
                        pos: LibraryPosition::Top,
                        cause: MoveCause::Destroy,
                        by: None,
                        etb: EtbInfo::default(),
                        source,
                    })
                    .is_some()
                {
                    self.emit(Event::Destroyed {
                        obj,
                        cause: source,
                        by,
                    });
                }
            }
            ReplEvent::LoseGame { player } => self.player_loses(player),
        }
    }

    /// Runs the instructions replacement effects left for after their modified events, in
    /// the order they were queued: the order the effects were applied (interpretation
    /// `rider-order`). Instructions queued while one runs come before the rest.
    ///
    /// While the events of one simultaneous event are held together (a "deals A and B"
    /// damage instruction, an instruction each player performs at the same time), they
    /// wait: they take place after the whole event (CR 615.5: "the rest of the effect takes
    /// place immediately afterward"), when the event's owner releases the hold and runs
    /// them.
    pub(crate) fn run_post_replacement_effects(&mut self) {
        if self.batch_hold == 0 {
            self.run_post_replacement_effects_now();
        }
    }

    /// Runs `f`, the events an event still being modified causes (a replacement effect's
    /// "instead" instructions or "As this enters" choices; the counters damage causes,
    /// `put_damage_counters`), with what replacement effects have left so far for after that
    /// event, or for the events at the same time as it (`ZoneState::instead_waiting`), set
    /// aside: each belongs to the event it modifies (CR 614.6,
    /// 616.1), so the events caused meanwhile run only the ones they leave themselves.
    /// Land Equilibrium, applied first to Heart of Yavimaya's entering, has its player
    /// sacrifice a land after Heart enters, not when Heart's Forest is sacrificed.
    /// Instructions `f`'s events leave but can't run yet (inside a held simultaneous
    /// event) stay queued, after the ones set aside. Performing a modified event isn't a
    /// scope: the events performing one causes (the move of a destruction, the counters a
    /// card is exiled with) run the instructions waiting so far, which no card was found
    /// to have waiting for an event not yet done.
    pub(crate) fn rider_scope<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let outer = std::mem::replace(&mut self.rider_floor, self.post_replacement_effects.len());
        let waiting = self.zones.instead_waiting.take();
        let life = std::mem::take(&mut self.event_life);
        let r = f(self);
        self.event_life = life;
        self.zones.instead_waiting = waiting;
        self.rider_floor = outer.min(self.post_replacement_effects.len());
        r
    }

    /// [`Game::run_post_replacement_effects`], even inside a held simultaneous event.
    /// Only the instructions left by the events of the current [`Game::rider_scope`] run:
    /// those of an event still being modified wait for it.
    pub(crate) fn run_post_replacement_effects_now(&mut self) {
        // They come after the event (CR 121.7, 615.5), so the effects there by then apply to
        // them, not those kept for the event (`Game::open_batch_statics`): a Nefarious Lich
        // that Lich's Mirror shuffled into the library doesn't replace the life gained as
        // "your life total becomes 20".
        let statics = self.zones.batch_statics.take();
        let performing = self.zones.performing_before.take();
        let waiting = self.post_replacement_effects.len() > self.rider_floor;
        let kept = performing.is_some() || statics.as_ref().is_some_and(|b| b.before.is_some());
        self.dirty |= kept && waiting;
        let log = crate::replace_log::post_begin();
        crate::followup_loops::run(self);
        crate::replace_log::followup_end(self, log);
        self.zones.batch_statics = statics;
        self.zones.performing_before = performing;
        if kept && waiting {
            self.recompute();
        }
    }

    // ------------------------------------------------------------------
    // Drawing (CR 121)
    // ------------------------------------------------------------------

    /// Draws without replacement effects (used for opening hands, CR 103.4). A player
    /// with fewer cards in their library than their opening hand attempted to draw from an
    /// empty library, and loses the next time state-based actions are checked (CR 704.5b,
    /// 728.3, 730.3).
    pub fn draw_card_raw(&mut self, p: PlayerId) -> Option<ObjectId> {
        let Some(top) = self.players[p.idx()].library.pop() else {
            self.players[p.idx()].drew_from_empty_library = true;
            return None;
        };
        let new = self.create_incarnation(top, Zone::Hand(p));
        self.objects[new.0 as usize].zone = Zone::Hand(p);
        self.players[p.idx()].hand.push(new);
        self.dirty = true;
        Some(new)
    }

    /// Draws `n` cards one at a time (CR 121.2). Returns the cards drawn.
    pub fn draw_cards(&mut self, p: PlayerId, n: u32) -> Vec<ObjectId> {
        // CR 121.2a: effects referring to the number of cards drawn apply first.
        if let Some(out) = crate::draw_rules::replace_multiple_draws(self, p, n) {
            self.run_post_replacement_effects();
            return out;
        }
        let mut out = Vec::new();
        for _ in 0..n {
            if !self.player(p).in_game() {
                break;
            }
            if self.draw_restricted(p) {
                break;
            }
            // The draw a replacement effect's instructions have in place of this one ("... Then
            // draw a card.") is still the same time the player would draw a card (CR 616.1f):
            // the first of them, if there are several.
            let outer = self.history.draw_being_replaced.replace(p);
            if outer != Some(p) {
                *self.history.draws_proposed.entry(p).or_insert(0) += 1;
            }
            // CR 614.11b: cards drawn because a replacement effect replaced the draw aren't
            // the card this draw drew.
            for e in self.replace(ReplEvent::Draw { player: p }) {
                match e {
                    ReplEvent::Draw { player } if player == p => {
                        if let Some(c) = self.perform_draw(player) {
                            out.push(c);
                        }
                    }
                    other => self.execute_repl_event(other),
                }
            }
            self.history.draw_being_replaced = outer.filter(|q| *q != p);
        }
        self.run_post_replacement_effects();
        out
    }

    /// CR 121.2b: "can't draw more than N cards each turn" applies to individual draws.
    fn draw_restricted(&self, p: PlayerId) -> bool {
        crate::draw_rules::draws_left(self, p) == Some(0)
    }

    fn perform_draw(&mut self, p: PlayerId) -> Option<ObjectId> {
        // The top card, or the bottom card for a player who draws from the bottom.
        let lib = &self.players[p.idx()].library;
        let next = if crate::game_rules::draws_from_bottom(self, p) {
            lib.first()
        } else {
            lib.last()
        };
        let Some(top) = next.copied() else {
            // CR 121.4 / 704.5b
            self.players[p.idx()].drew_from_empty_library = true;
            return None;
        };
        let new = self.perform_move(
            MoveEv {
                obj: top,
                to: Zone::Hand(p),
                pos: LibraryPosition::Top,
                cause: MoveCause::Draw,
                by: Some(p),
                etb: EtbInfo::default(),
                source: None,
            },
            None,
        )?;
        let nth = {
            let c = self.history.cards_drawn.entry(p).or_insert(0);
            *c += 1;
            *c
        };
        self.history.drawn.push(new);
        self.emit(Event::Drew {
            player: p,
            card: new,
            nth,
        });
        // "As you draw it" abilities (CR 121.8, 121.9).
        crate::draw_rules::card_drawn(self, p, new, nth);
        Some(new)
    }

    // ------------------------------------------------------------------
    // Discard / mill
    // ------------------------------------------------------------------

    /// Discards a specific card from a player's hand (CR 701.9).
    pub fn discard(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        source: Option<ObjectId>,
    ) -> Option<ObjectId> {
        self.discard_together(&[(p, card)], source)
            .into_iter()
            .next()
            .flatten()
    }

    /// Discards cards from players' hands at the same time (CR 701.9a): the cards one
    /// instruction has players discard move together, so the owner arranges those put
    /// into the same graveyard, or into the same position in a library instead (CR 404.3,
    /// 401.4; Library of Leng's ruling). Returns, for each `(player, card)`, the card's
    /// new object, or what stands for it if it was put into a hidden zone
    /// ([`crate::discard_rules::known`]).
    pub fn discard_together(
        &mut self,
        cards: &[(PlayerId, ObjectId)],
        source: Option<ObjectId>,
    ) -> Vec<Option<ObjectId>> {
        let mut out = vec![None; cards.len()];
        // The player whose spell or ability makes them discard: none when discarding pays a
        // cost of casting a spell or activating an ability. "Spells and abilities your
        // opponents control can't cause you to discard cards."
        let cause = crate::rule_statics::caused_actions::discard_cause(self, source);
        let mut moves = Vec::new();
        let mut moved = Vec::new();
        for (i, &(p, card)) in cards.iter().enumerate() {
            if self.obj(card).zone != Zone::Hand(p)
                || crate::rule_statics::caused_actions::discard_forbidden(self, p, cause)
            {
                continue;
            }
            moves.push(MoveEv {
                obj: card,
                to: Zone::Graveyard(self.obj(card).owner),
                pos: LibraryPosition::Top,
                cause: MoveCause::Discard,
                by: Some(p),
                etb: EtbInfo::default(),
                source,
            });
            moved.push(i);
        }
        if moves.is_empty() {
            return out;
        }
        if let Some(recorded) = crate::entry_actions::discarded(self, &moves, cause) {
            for (i, card) in moved.into_iter().zip(recorded) {
                out[i] = card;
            }
            return out;
        }
        let shown: Vec<bool> = moves
            .iter()
            .map(|m| crate::reveal::is_revealed(self, m.obj))
            .collect();
        let since = self.events.len();
        let news = self.move_objects(moves);
        for ((i, new), shown) in moved.into_iter().zip(news).zip(shown) {
            // The card is discarded even if a replacement effect puts it elsewhere
            // (madness).
            let Some(card) = new else {
                continue;
            };
            let known = crate::discard_rules::known(self, cards[i].1, card, shown, since);
            self.emit(Event::Discarded {
                player: cards[i].0,
                card,
                known,
                by: cause,
            });
            out[i] = Some(known);
        }
        out
    }

    /// Mills `n` cards (CR 701.17): puts the top N cards into the graveyard simultaneously.
    /// The milled cards an effect can find where they went (CR 701.17c).
    pub fn mill(&mut self, p: PlayerId, n: u32) -> Vec<ObjectId> {
        self.mill_seen(p, n).found
    }

    /// [`Game::mill`], and the milled cards that a replacement effect revealed and put into a
    /// hidden zone (Darksteel Colossus shuffled into the library, Wheel of Sun and Moon), as
    /// they last existed in the library: every player saw what they are, so an effect can
    /// ask whether cards of some color, type or name were milled, but can't find the cards to
    /// do anything with them or to read their mana value ([`crate::zones::milled_out_of_sight`];
    /// register `milled-card-revealed-into-a-hidden-zone-still-counts`).
    pub fn mill_seen(&mut self, p: PlayerId, n: u32) -> Milled {
        self.mill_together(&[(p, n)]).pop().unwrap_or_default()
    }

    /// Several players mill at the same time ("each opponent mills two cards", CR 608.2f):
    /// each one's number is offered to the replacement effects, in the order given (APNAP order),
    /// then all the cards are put into the graveyards at once. What each milled, as
    /// [`Game::mill_seen`] returns it.
    pub(crate) fn mill_together(&mut self, mills: &[(PlayerId, u32)]) -> Vec<Milled> {
        // CR 701.17d: replacement effects may change how many cards are milled.
        let log = crate::replace_log::batch_begin();
        let kind = crate::ability::ReplaceableAction::Mill;
        let counts: Vec<u32> = mills
            .iter()
            // (Milling no cards isn't "would mill one or more cards", Bruvac the Grandiloquent
            // and The Water Crystal.)
            .map(|(p, n)| match n {
                0 => 0,
                _ => self.replace_action(kind, *p, None, *n).unwrap_or(0),
            })
            .collect();
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        let mut moves: Vec<MoveEv> = Vec::new();
        // The part each move belongs to.
        let mut parts: Vec<usize> = Vec::new();
        for (i, ((p, _), n)) in mills.iter().zip(&counts).enumerate() {
            // CR 614.13b: cards entering the battlefield from the library aren't milled. (Nor
            // those another part has the same player mill.)
            let lib: Vec<ObjectId> = self.players[p.idx()]
                .library
                .iter()
                .copied()
                .filter(|c| !self.entering.contains(c) && !moves.iter().any(|m| m.obj == *c))
                .collect();
            let k = (*n as usize).min(lib.len());
            for c in lib[lib.len() - k..].iter().rev() {
                moves.push(MoveEv {
                    obj: *c,
                    to: Zone::Graveyard(*p),
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Mill,
                    by: Some(*p),
                    etb: EtbInfo::default(),
                    source: None,
                });
                parts.push(i);
            }
        }
        let top: Vec<ObjectId> = moves.iter().map(|m| m.obj).collect();
        let before = self.events.len();
        let moved = self.move_objects(moves);
        let mut out = vec![Milled::default(); mills.len()];
        for (new, i) in moved.into_iter().zip(parts) {
            let Some(c) = new else { continue };
            match self.obj(c).zone {
                // Revealed and put into a hidden zone.
                Zone::Library(_) | Zone::Hand(_) => {
                    let seen = self.obj(c).prev.filter(|c| {
                        top.contains(c)
                            && self.events[before.min(self.events.len())..]
                                .iter()
                                .any(|e| crate::reveal::is_reveal_of(e, *c))
                    });
                    out[i].seen.extend(seen);
                }
                Zone::Outside(_) | Zone::Nowhere => {}
                // CR 701.17c: a milled card is found in the zone it moved to, if that's a
                // public zone (it may have been exiled instead of put into the graveyard).
                _ => out[i].found.push(c),
            }
        }
        // Those revealed and put into a hidden zone were milled too ("whenever an opponent
        // mills one or more cards").
        for ((player, _), m) in mills.iter().zip(&out) {
            let cards: Vec<ObjectId> = m.found.iter().chain(&m.seen).copied().collect();
            if !cards.is_empty() {
                self.emit(Event::Milled {
                    player: *player,
                    cards,
                });
            }
        }
        crate::replace_log::followup_end(self, log);
        out
    }

    // ------------------------------------------------------------------
    // Tap / untap (CR 701.26)
    // ------------------------------------------------------------------

    pub fn tap(&mut self, obj: ObjectId) -> bool {
        self.tap_ex(obj, false)
    }

    pub fn tap_ex(&mut self, obj: ObjectId, for_mana: bool) -> bool {
        self.tap_with(obj, for_mana, None, false)
    }

    /// Taps a permanent, recording who tapped it ("whenever you tap an untapped creature
    /// an opponent controls") and whether it's being declared as an attacker (CR 508.1f).
    pub fn tap_with(
        &mut self,
        obj: ObjectId,
        for_mana: bool,
        by: Option<PlayerId>,
        attacking: bool,
    ) -> bool {
        self.assert_live(obj, "tap");
        let o = self.obj(obj);
        // Only a permanent: an object that has left the battlefield keeps its zone as
        // last known information, but it's no longer there to tap (CR 400.7); a phased-out
        // permanent can't be affected (CR 702.26b).
        if !self.is_in_zone(obj, Zone::Battlefield) || o.tapped || o.phased_out {
            return false;
        }
        crate::kw::before_tap(self, obj);
        self.objects[obj.0 as usize].tapped = true;
        self.dirty = true;
        self.emit(Event::Tapped {
            obj,
            for_mana,
            by,
            attacking,
        });
        true
    }

    pub fn untap(&mut self, obj: ObjectId) -> bool {
        self.assert_live(obj, "untap");
        let o = self.obj(obj);
        // A phased-out permanent can't be affected (CR 702.26b): it stays tapped.
        if !self.is_in_zone(obj, Zone::Battlefield) || !o.tapped || o.phased_out {
            return false;
        }
        // "can't become untapped": nothing replaces what can't happen (CR 614.17c).
        if crate::prohibitions::object_cant(self, obj, ObjectAction::Untapped) {
            return false;
        }
        // CR 122.1d: a stun counter's replacement effect.
        if crate::counter_rules::stun_instead_of_untap(self, obj) {
            return false;
        }
        self.objects[obj.0 as usize].tapped = false;
        self.dirty = true;
        self.emit(Event::Untapped { obj });
        true
    }

    /// Whether a permanent doesn't untap during its controller's untap step (CR 502.3).
    pub fn doesnt_untap(&self, obj: ObjectId) -> bool {
        // CR 701.43a: an exerted permanent doesn't untap during its controller's next
        // untap step.
        if crate::kwa::exert::keeps_tapped(self, obj) {
            return true;
        }
        self.statics.restrictions.iter().any(|(s, c, r)| match r {
            Restriction::DoesntUntap(f) => self.matches(obj, f, &Ctx::new(Some(*s), *c)),
            _ => false,
        }) || self.rule_effects.iter().any(|e| match &e.restriction {
            Restriction::DoesntUntap(f) => {
                e.objects.as_ref().is_none_or(|v| v.contains(&obj))
                    // "During your next untap step": only in its controller's untap step.
                    && (!matches!(e.duration, Duration::ThroughYourNextUntapStep)
                        || self.obj(obj).controller == e.controller)
                    && self.matches(obj, f, &Ctx::new(e.source, e.controller))
            }
            _ => false,
        }) || crate::untap_choice::kept_tapped_this_untap_step(self, obj)
    }

    // ------------------------------------------------------------------
    // Destroy / sacrifice / exile
    // ------------------------------------------------------------------

    /// Destroys a permanent (CR 701.8) by the spell or ability `source` (its controller's).
    /// Returns true if it left the battlefield.
    pub fn destroy(&mut self, obj: ObjectId, source: Option<ObjectId>) -> bool {
        let cause = crate::event_causes::Cause::of_source(self, source);
        self.destroy_by(obj, cause)
    }

    /// Destroys a permanent (CR 701.8); `cause` is the spell or ability doing it (none for
    /// a state-based action). Returns true if it left the battlefield.
    pub fn destroy_by(&mut self, obj: ObjectId, cause: crate::event_causes::Cause) -> bool {
        self.assert_live(obj, "destroy");
        if self.dirty {
            self.recompute();
        }
        // A phased-out permanent can't be destroyed (CR 702.26b): no destruction event, so
        // no replacement of one either (its regeneration shield isn't used).
        if !self.is_live(obj) || self.obj(obj).zone != Zone::Battlefield || self.obj(obj).phased_out
        {
            return false;
        }
        // CR 702.12b: indestructible permanents can't be destroyed.
        if self.obj(obj).has_keyword(KeywordKind::Indestructible) {
            return false;
        }
        let log = crate::replace_log::batch_begin();
        let evs = self.replace(ReplEvent::Destroy {
            obj,
            source: cause.obj,
            by: cause.by,
        });
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        for e in evs {
            self.execute_repl_event(e);
        }
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        self.recompute();
        !self.is_live(obj)
    }

    /// Destroys several permanents simultaneously ("destroy all creatures") by the spell or
    /// ability `source` (its controller's).
    pub fn destroy_all(
        &mut self,
        objs: Vec<ObjectId>,
        source: Option<ObjectId>,
        no_regen: bool,
    ) -> Vec<ObjectId> {
        let cause = crate::event_causes::Cause::of_source(self, source);
        self.destroy_all_by(objs, cause, no_regen)
    }

    /// Destroys several permanents simultaneously; `cause` is the spell or ability doing it
    /// (CR 701.8b).
    pub fn destroy_all_by(
        &mut self,
        objs: Vec<ObjectId>,
        cause: crate::event_causes::Cause,
        no_regen: bool,
    ) -> Vec<ObjectId> {
        let barred = if no_regen { objs.clone() } else { vec![] };
        self.destroy_all_barring(objs, cause, &barred)
    }

    /// As [`Game::destroy_all_by`]; those of the permanents that are among `barred` can't be
    /// regenerated.
    pub fn destroy_all_barring(
        &mut self,
        objs: Vec<ObjectId>,
        cause: crate::event_causes::Cause,
        barred: &[ObjectId],
    ) -> Vec<ObjectId> {
        if self.dirty {
            self.recompute();
        }
        let (source, by) = (cause.obj, cause.by);
        let mut moves = Vec::new();
        let mut causes: Vec<(Option<ObjectId>, Option<PlayerId>)> = Vec::new();
        // "If it would be destroyed, exile it instead": with the others, below.
        let mut elsewhere: Vec<ReplEvent> = Vec::new();
        for obj in &objs {
            self.assert_live(*obj, "destroy");
        }
        // CR 614.4: the static replacement effects that exist as the destructions are
        // proposed apply to all of them and to the zone changes they become (umbra armor's
        // "destroy this Aura instead" carried out for one of them: the Aura's effects still
        // apply to the others), as in `move_objects`.
        let prev_batch_statics = self.open_batch_statics(objs.len() > 1);
        let outer_regenerated = self.zones.regenerated_instead.replace(Vec::new());
        let prev_waiting = self.zones.instead_waiting.replace(vec![]);
        let log = crate::replace_log::batch_begin();
        let mut order: Vec<usize> = (0..objs.len()).collect();
        self.sort_by_affected_controller(&mut order, |i| objs[*i]);
        let mut slots: Vec<usize> = Vec::new();
        for slot in order {
            let obj = objs[slot];
            // (One may leave as an earlier one's destruction is replaced: "destroy this
            // Aura instead", CR 702.89a.)
            // Not a phased-out permanent (CR 702.26b; see `destroy_by`).
            if !self.is_live(obj)
                || self.obj(obj).zone != Zone::Battlefield
                || self.obj(obj).phased_out
            {
                continue;
            }
            if self.obj(obj).has_keyword(KeywordKind::Indestructible) {
                continue;
            }
            let evs = if barred.contains(&obj) {
                // CR 701.19c: "can't be regenerated" makes regeneration shields not
                // apply; other replacement effects still do.
                let mut skip = self.repl_context.last().cloned().unwrap_or_default();
                skip.extend(self.regeneration_keys());
                self.repl_context.push(skip);
                let r = self.replace(ReplEvent::Destroy { obj, source, by });
                self.repl_context.pop();
                r
            } else {
                self.replace(ReplEvent::Destroy { obj, source, by })
            };
            for e in evs {
                match e {
                    ReplEvent::Destroy { obj, source, by } => {
                        let owner = self.obj(obj).owner;
                        slots.push(slot);
                        causes.push((source, by));
                        moves.push(MoveEv {
                            obj,
                            to: Zone::Graveyard(owner),
                            pos: LibraryPosition::Top,
                            cause: MoveCause::Destroy,
                            by: None,
                            etb: EtbInfo::default(),
                            source,
                        });
                    }
                    other => elsewhere.push(other),
                }
            }
        }
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        // (They're moved in the order given; only the choices above were made in APNAP order.)
        let mut destroyed: Vec<_> = slots
            .into_iter()
            .zip(moves.into_iter().zip(causes))
            .collect();
        destroyed.sort_by_key(|(slot, _)| *slot);
        let (moves, causes): (Vec<_>, Vec<_>) = destroyed.into_iter().map(|(_, x)| x).unzip();
        let regenerated = std::mem::replace(&mut self.zones.regenerated_instead, outer_regenerated)
            .unwrap_or_default();
        let instead =
            std::mem::replace(&mut self.zones.instead_waiting, prev_waiting).unwrap_or_default();
        let ids: Vec<ObjectId> = moves.iter().map(|m| m.obj).collect();
        if !(instead.is_empty() && elsewhere.is_empty()) {
            self.keep_before();
        }
        // What some of the destructions were replaced with happens with the zone changes of
        // the others (CR 614.6, 701.19a), which left as they were before it; what comes after
        // the event waits for both (CR 615.5).
        self.batch_hold += 1;
        let res = self.move_objects(moves);
        for e in elsewhere {
            self.execute_repl_event(e);
        }
        for id in regenerated {
            if self.is_live(id) {
                self.regenerate_now(id);
            }
        }
        self.do_waiting_instead(instead);
        self.batch_hold -= 1;
        self.close_batch_statics(prev_batch_statics);
        for ((old, new), (cause, by)) in ids.iter().zip(res.iter()).zip(causes) {
            if new.is_some() {
                self.emit(Event::Destroyed {
                    obj: *old,
                    cause,
                    by,
                });
            }
        }
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        res.into_iter().flatten().collect()
    }

    /// Sorts what simultaneous events happen to (each one's permanent: `obj`) by its
    /// controller, in APNAP order: where several players choose among replacement effects for
    /// events that happen at the same time, they choose in that order (CR 101.4, 616.1). One
    /// player's keep their order.
    pub(crate) fn sort_by_affected_controller<T>(
        &self,
        items: &mut [T],
        obj: impl Fn(&T) -> ObjectId,
    ) {
        let apnap = self.apnap();
        items.sort_by_key(|x| {
            let p = self.obj(obj(x)).controller;
            apnap.iter().position(|q| *q == p).unwrap_or(usize::MAX)
        });
    }

    /// Keys of all regeneration replacement effects (shields and static regeneration).
    pub(crate) fn regeneration_keys(&self) -> Vec<ReplKey> {
        let regen = |d: &ReplacementDef| matches!(d.action, ReplacementAction::Regenerate);
        let mut keys: Vec<ReplKey> = self
            .replacements
            .iter()
            .filter(|r| regen(&r.def))
            .map(|r| ReplKey::Instance(r.id))
            .collect();
        keys.extend(
            self.statics
                .replacements
                .iter()
                .filter(|(_, _, _, _, d)| regen(d))
                .map(|(s, _, _, a, _)| ReplKey::Static(*s, a.uid)),
        );
        keys
    }

    /// Sacrifices a permanent (CR 701.21). Only the controller can sacrifice.
    pub fn sacrifice(&mut self, obj: ObjectId, by: PlayerId) -> Option<ObjectId> {
        self.assert_live(obj, "sacrifice");
        if self.dirty {
            self.recompute();
        }
        let o = self.obj(obj);
        if !self.is_live(obj) || o.zone != Zone::Battlefield || o.controller != by {
            return None;
        }
        if self.cant_be_sacrificed(obj) {
            return None;
        }
        let owner = o.owner;
        let new = self.move_object_ev(MoveEv {
            obj,
            to: Zone::Graveyard(owner),
            pos: LibraryPosition::Top,
            cause: MoveCause::Sacrifice,
            by: Some(by),
            etb: EtbInfo::default(),
            source: None,
        });
        self.history.sacrificed.push((by, obj));
        self.emit(Event::Sacrificed { obj, player: by });
        new
    }

    /// Whether a static ability or a resolved effect ("You can't sacrifice those
    /// creatures this turn") says the object can't be sacrificed.
    pub fn cant_be_sacrificed(&self, obj: ObjectId) -> bool {
        self.restricted_obj(obj, |r| match r {
            Restriction::CantBeSacrificed(f) => Some(f),
            _ => None,
        })
    }

    /// Exiles an object (CR 701.13).
    pub fn exile_object(&mut self, obj: ObjectId, source: Option<ObjectId>) -> Option<ObjectId> {
        self.move_object_ev(MoveEv {
            obj,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: MoveCause::Exile,
            by: None,
            etb: EtbInfo::default(),
            source,
        })
    }

    // ------------------------------------------------------------------
    // Counters (CR 122)
    // ------------------------------------------------------------------

    /// Puts counters on an object or player by the effect of the spell or ability `source`
    /// (its controller puts them, CR 122.6a). Returns the number actually placed.
    pub fn add_counters(
        &mut self,
        target: Entity,
        kind: &str,
        n: u32,
        source: Option<ObjectId>,
    ) -> u32 {
        let mut how = crate::event_causes::CounterPut::by_source(self, source);
        // Not put by a spell or ability: a permanent's controller puts them, as for the
        // counters it enters with (CR 122.6a).
        if how.by.is_none() {
            if let Entity::Object(o) = target {
                if self.obj(o).zone == Zone::Battlefield {
                    how.by = Some(self.obj(o).controller);
                }
            }
        }
        self.put_counters(target, kind, n, how)
    }

    /// Puts counters on an object or player: `how` says who puts them and whether by an
    /// effect, as a cost, as the result of damage, or by a game rule (CR 122.6). Returns
    /// the number actually placed.
    pub fn put_counters(
        &mut self,
        target: Entity,
        kind: &str,
        n: u32,
        how: crate::event_causes::CounterPut,
    ) -> u32 {
        let placed = self.put_counters_together(target, kind, vec![(how, n)]);
        placed.iter().fold(0, |a, p| a.saturating_add(p.1))
    }

    /// Puts counters of one kind on an object or player at once, each player theirs, as one
    /// event (`counters_together.rs`). Returns the parts of what was actually placed.
    pub(crate) fn put_counters_together(
        &mut self,
        target: Entity,
        kind: &str,
        parts: Vec<(crate::event_causes::CounterPut, u32)>,
    ) -> Vec<(crate::event_causes::CounterPut, u32)> {
        if let Some(o) = target.object() {
            self.assert_live(o, "put counters");
        }
        // An object that has left its zone is a new object (CR 400.7): nothing is put on
        // it, so "if you do" sees no counters put (Thought Gorger).
        if target.object().is_some_and(|o| !self.is_live(o)) {
            return vec![];
        }
        let Some(ev) = ReplEvent::counters(target, kind.into(), parts) else {
            return vec![];
        };
        // A phased-out permanent can't be affected by anything (CR 702.26b): Out of Time
        // that phased itself out gets no time counters.
        if target
            .object()
            .is_some_and(|o| self.obj(o).zone == Zone::Battlefield && self.obj(o).phased_out)
        {
            return vec![];
        }
        if self.dirty {
            self.recompute();
        }
        // "You can't get poison counters" (with shared poison counters, for the team,
        // CR 810.10c).
        if crate::multiplayer::two_headed::cant_get_counters(self, target, kind) {
            return vec![];
        }
        let mut placed = Vec::new();
        // (The replacement log: a batch of its own, so that the game afterwards is logged.)
        let log = crate::replace_log::batch_begin();
        let evs = self.replace(ev);
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        for e in evs {
            placed.extend(e.counter_parts());
            self.execute_repl_event(e);
        }
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        placed
    }

    /// Whether `n` counters of a kind could begin to be put on `target`
    /// ([`Game::put_counters`]): it's there, and no "can't" effect stops it. A replacement
    /// effect may still change how many are put, even to none (CR 118.12).
    pub(crate) fn can_put_counters(
        &mut self,
        target: Entity,
        kind: &str,
        n: u32,
        how: crate::event_causes::CounterPut,
    ) -> bool {
        if self.dirty {
            self.recompute();
        }
        let here = target.object().is_none_or(|o| {
            self.is_live(o) && !(self.obj(o).zone == Zone::Battlefield && self.obj(o).phased_out)
        });
        n > 0
            && here
            && !crate::multiplayer::two_headed::cant_get_counters(self, target, kind)
            && !self.would_be_prevented(&ReplEvent::AddCounters {
                target,
                kind: kind.into(),
                n,
                source: how.source,
                by: how.by,
                origin: how.origin,
            })
    }

    fn perform_add_counters(
        &mut self,
        target: Entity,
        kind: CounterKind,
        parts: &[(crate::event_causes::CounterPut, u32)],
    ) {
        let n = parts.iter().fold(0u32, |a, p| a.saturating_add(p.1));
        if n == 0 {
            return;
        }
        let mut as_put = None;
        match target {
            Entity::Object(o) => {
                if !self.is_live(o) {
                    return;
                }
                as_put = crate::event_causes::AsPut::of(self, o);
                // CR 613.7c: every counter of this kind gets the new counter's timestamp.
                let ts = self.new_timestamp();
                let ob = &mut self.objects[o.0 as usize];
                let has = ob.counters.entry(kind.clone()).or_insert(0);
                *has = has.saturating_add(n);
                ob.counter_timestamps.insert(kind.clone(), ts);
            }
            Entity::Player(p) => {
                let has = self.players[p.idx()]
                    .counters
                    .entry(kind.clone())
                    .or_insert(0);
                *has = has.saturating_add(n);
            }
        }
        self.history.counters_put = self.history.counters_put.saturating_add(n);
        self.dirty = true;
        self.emit(Event::counters_added(target, kind, parts, as_put));
    }

    /// Removes up to `n` counters of a kind. Returns the number removed.
    pub fn remove_counters(&mut self, target: Entity, kind: &str, n: u32) -> u32 {
        self.remove_counters_by(target, kind, n, None)
    }

    /// Removes up to `n` counters of a kind; `by` is the player removing them (the
    /// controller of the effect, or the player paying a cost). Returns the number removed.
    pub fn remove_counters_by(
        &mut self,
        target: Entity,
        kind: &str,
        n: u32,
        by: Option<PlayerId>,
    ) -> u32 {
        if let Some(o) = target.object() {
            self.assert_live(o, "remove counters");
        }
        // CR 810.10b: a player losing poison counters in Two-Headed Giant: the team does.
        if let Some(k) =
            crate::multiplayer::two_headed::remove_team_poison(self, target, kind, n, by)
        {
            return k;
        }
        // "[Counters] can't be removed from ..." (see `game_rules::counters_cant_be_removed`).
        if crate::game_rules::counters_cant_be_removed(self, target, kind) {
            return 0;
        }
        let have = match target {
            // An object that has left its zone is a new object (CR 400.7); counters can't
            // be removed from its last known information.
            Entity::Object(o) if !self.is_live(o) => 0,
            // Counters remain on a phased-out permanent (CR 702.26b, 702.26d): a vanishing
            // trigger it phased out in response to removes nothing.
            Entity::Object(o) if crate::kw::phasing::is_phased_out(self, o) => 0,
            Entity::Object(o) => self.obj(o).counter(kind),
            Entity::Player(p) => self.player(p).counter(kind),
        };
        if let Some(k) = crate::entry_actions::counters_removed(self, target, kind, have, n, by) {
            return k;
        }
        let k = have.min(n);
        if k == 0 {
            return 0;
        }
        match target {
            Entity::Object(o) => {
                let c = self.objects[o.0 as usize].counters.get_mut(kind).unwrap();
                *c -= k;
                if *c == 0 {
                    self.objects[o.0 as usize].counters.remove(kind);
                }
            }
            Entity::Player(p) => {
                let c = self.players[p.idx()].counters.get_mut(kind).unwrap();
                *c -= k;
                if *c == 0 {
                    self.players[p.idx()].counters.remove(kind);
                }
            }
        }
        self.dirty = true;
        self.emit(Event::CountersRemoved {
            target,
            kind: kind.into(),
            n: k,
            by,
        });
        k
    }

    // ------------------------------------------------------------------
    // Life (CR 119)
    // ------------------------------------------------------------------

    pub fn gain_life(&mut self, p: PlayerId, n: u32) -> u32 {
        if n == 0 || !self.player(p).in_game() {
            return 0;
        }
        if self.cant_gain_life(p) {
            // CR 614.17c: an event that can't happen can be replaced only by a
            // self-replacement effect.
            for e in self.replace_self_only(ReplEvent::GainLife {
                player: p,
                amount: n,
            }) {
                if !matches!(e, ReplEvent::GainLife { .. }) {
                    self.execute_repl_event(e);
                }
            }
            self.run_post_replacement_effects();
            return 0;
        }
        let before = self.player(p).life;
        // (The replacement log: a batch of its own, so that the game afterwards is logged.)
        let log = crate::replace_log::batch_begin();
        let evs = self.replace_life_change(ReplEvent::GainLife {
            player: p,
            amount: n,
        });
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        for e in evs {
            self.execute_repl_event(e);
        }
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        (i64::from(self.player(p).life) - i64::from(before)).clamp(0, i64::from(u32::MAX)) as u32
    }

    /// [`Game::replace`] for a gain or loss of life that's an event of its own: an effect that
    /// looks at all that the event does to a life total has nothing else to look at, and what it
    /// replaces is that event only ([`crate::life_totals::EventLife`]).
    fn replace_life_change(&mut self, ev: ReplEvent) -> Vec<ReplEvent> {
        let outer = std::mem::take(&mut self.event_life);
        let evs = self.replace(ev);
        self.event_life = outer;
        evs
    }

    fn perform_gain_life(&mut self, p: PlayerId, n: u32) {
        if n == 0 || self.cant_gain_life(p) {
            return;
        }
        // Life totals are 32-bit numbers: a gain stops at the largest (register
        // `life-totals-and-life-stakes-bounded`).
        let life = &mut self.players[p.idx()].life;
        *life = life.saturating_add(i32::try_from(n).unwrap_or(i32::MAX));
        crate::life_totals::share_team_life(self, p);
        let gained = self.history.life_gained.entry(p).or_insert(0);
        *gained = gained.saturating_add(n);
        // Life totals feed conditional statics and P/T-defining values (CR 611.3a).
        self.dirty = true;
        self.emit(Event::LifeGained {
            player: p,
            amount: n,
        });
    }

    pub fn lose_life(&mut self, p: PlayerId, n: u32) -> u32 {
        if n == 0 || !self.player(p).in_game() || self.cant_lose_life(p) {
            return 0;
        }
        let before = self.player(p).life;
        // (The replacement log: a batch of its own, so that the game afterwards is logged.)
        let log = crate::replace_log::batch_begin();
        let evs = self.replace_life_change(ReplEvent::LoseLife {
            player: p,
            amount: n,
            from_damage: false,
        });
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        crate::costs_export::losing_life(p, n, &evs);
        for e in evs {
            self.execute_repl_event(e);
        }
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        (i64::from(before) - i64::from(self.player(p).life)).clamp(0, i64::from(u32::MAX)) as u32
    }

    fn perform_lose_life(&mut self, p: PlayerId, n: u32) {
        if n == 0 || self.cant_lose_life(p) {
            return;
        }
        // A loss stops at the smallest 32-bit number (register
        // `life-totals-and-life-stakes-bounded`).
        let life = &mut self.players[p.idx()].life;
        *life = life.saturating_sub(i32::try_from(n).unwrap_or(i32::MAX));
        crate::life_totals::share_team_life(self, p);
        let lost = self.history.life_lost.entry(p).or_insert(0);
        *lost = lost.saturating_add(n);
        self.dirty = true;
        self.emit(Event::LifeLost {
            player: p,
            amount: n,
        });
    }

    /// Paying life (CR 119.4): a player can pay life only if their life total is at least
    /// that amount; paying 0 is always possible.
    pub fn can_pay_life(&self, p: PlayerId, n: u32) -> bool {
        n == 0 || (self.player(p).life >= n as i32 && !self.cant_lose_life(p))
    }

    pub fn pay_life(&mut self, p: PlayerId, n: u32) -> bool {
        if !self.can_pay_life(p, n) {
            return false;
        }
        if n > 0 && !crate::kw::pay_life_instead(self, p, n) {
            // The payment is subtracted from the life total: the player loses that much life
            // (CR 119.4), which effects that replace losing life apply to. The cost is paid
            // whatever they do (CR 118.11).
            crate::replace_log::paying(|| self.lose_life(p, n));
            crate::costs_export::life_paid(p, n);
            // "Whenever you pay life" (CR 119.4).
            self.emit(Event::Custom {
                name: crate::life_totals::PAID_LIFE.into(),
                player: Some(p),
                obj: None,
                amount: n as i32,
            });
        }
        true
    }

    /// Whether `p` can't gain life — in Two-Headed Giant, if an effect says a player on
    /// their team can't (CR 810.9g).
    pub fn cant_gain_life(&self, p: PlayerId) -> bool {
        crate::life_totals::life_scope(self, p)
            .into_iter()
            .any(|q| self.player_restricted(q, |r| matches!(r, Restriction::CantGainLife(_))))
    }

    /// Whether `p` can't lose life — in Two-Headed Giant, if an effect says a player on
    /// their team can't (CR 810.9h).
    pub fn cant_lose_life(&self, p: PlayerId) -> bool {
        crate::life_totals::life_scope(self, p)
            .into_iter()
            .any(|q| self.player_restricted(q, |r| matches!(r, Restriction::CantLoseLife(_))))
    }

    /// Checks player-filter restrictions from statics and resolved rule effects.
    pub fn player_restricted(&self, p: PlayerId, which: impl Fn(&Restriction) -> bool) -> bool {
        let check = |r: &Restriction, ctx: &Ctx| -> bool {
            if !which(r) {
                return false;
            }
            match r {
                Restriction::CantGainLife(f)
                | Restriction::CantLoseLife(f)
                | Restriction::CantLoseGame(f)
                | Restriction::CantWinGame(f)
                | Restriction::CantSearch(f)
                | Restriction::SorcerySpeedOnly(f)
                | Restriction::CantPlayLands(f)
                | Restriction::MaxDrawsPerTurn(f, _)
                | Restriction::MaxSpellsPerTurn(f, _) => self.player_filter_matches(f, p, ctx),
                _ => false,
            }
        };
        self.cant_effects()
            .iter()
            .any(|(s, c, r)| check(r, &Ctx::new(Some(*s), *c)))
            || self
                .rule_effects
                .iter()
                .any(|e| check(&e.restriction, &Ctx::new(e.source, e.controller)))
    }

    // ------------------------------------------------------------------
    // Damage (CR 120)
    // ------------------------------------------------------------------

    /// Deals damage from a source to a single recipient.
    pub fn deal_damage(&mut self, source: ObjectId, target: Entity, amount: u32, combat: bool) {
        self.deal_damage_batch(vec![(source, target, amount)], combat);
    }

    /// Deals several damage events simultaneously (e.g. combat damage, CR 510.2).
    pub fn deal_damage_batch(&mut self, events: Vec<(ObjectId, Entity, u32)>, combat: bool) {
        self.deal_damage_events(events, combat, true);
    }

    /// [`Game::deal_damage_batch`]. Unless `finish`, the instructions prevention and
    /// replacement effects leave for after the damage are left waiting for the caller to
    /// perform (`followup_loops::run`).
    pub(crate) fn deal_damage_events(
        &mut self,
        events: Vec<(ObjectId, Entity, u32)>,
        combat: bool,
        finish: bool,
    ) {
        // The source may have left: it deals the damage as it last existed (CR 608.2h).
        // The recipient is the object as it is now.
        for (_, t, _) in &events {
            if let Some(o) = t.object() {
                self.assert_live(o, "deal damage to");
            }
        }
        if self.dirty {
            self.recompute();
        }
        // CR 120.8 / 614.7a: 0 damage isn't dealt. All that a source would deal to one
        // recipient at the same time is one event ("4 damage to any target and 2 damage to
        // you", targeting yourself: 6 damage, of which Urza's Armor prevents 1; register
        // `one-source-one-recipient-at-once-is-one-damage-event`).
        let mut proposed: Vec<(ObjectId, Entity, u32)> = Vec::new();
        for (s, t, a) in events {
            if a == 0 || !self.valid_damage_recipient(t) {
                continue;
            }
            match proposed.iter_mut().find(|e| e.0 == s && e.1 == t) {
                Some(e) => e.2 += a,
                None => proposed.push((s, t, a)),
            }
        }
        let mut events = proposed;
        // Replacement effects that change the source or recipient first ("if it would deal
        // damage or be dealt damage, instead it's turned face up and ...").
        if !events.is_empty() {
            crate::kw::before_damage(self, &events);
            if self.dirty {
                self.recompute();
            }
        }
        // CR 616.1: players choose among replacement effects for simultaneous events in
        // APNAP order.
        let apnap = self.apnap();
        events.sort_by_key(|(_, t, _)| {
            let p = match t {
                Entity::Player(p) => *p,
                Entity::Object(o) => self.obj(*o).controller,
            };
            apnap.iter().position(|x| *x == p).unwrap_or(usize::MAX)
        });
        let log = crate::replace_log::batch_begin();
        // CR 615.7: which simultaneous damage a prevention shield prevents.
        crate::prevention::order_for_shields(self, &mut events, combat);
        let first_event = self.events.len();
        let outer = self.prevention_followups.replace(vec![]);
        let outer_shared = std::mem::take(&mut self.prevented_per_source);
        let outer_division = std::mem::take(&mut self.per_source_division);
        self.divide_per_source_prevention(&events, combat);
        crate::prevention::divide_shields(self, &events, combat);
        let prev_batch_uses = std::mem::replace(&mut self.zones.damage_batch_uses, Some(vec![]));
        let prev_waiting = self.zones.instead_waiting.replace(vec![]);
        // CR 614.4: the static replacement effects that exist as this damage is proposed
        // apply to all of it and to its results (CR 120.3), also once a replacement of one
        // part has carried out instructions moving their source (Dralnu, Lich Lord's
        // "sacrifice that many permanents instead": they're sacrificed at the same time as
        // the damage is dealt, Dralnu's ruling), as in `move_objects`.
        let prev_batch_statics = self.open_batch_statics(events.len() > 1);
        let proposed = events.into_iter().map(|(s, t, a)| ReplEvent::Damage {
            source: s,
            target: t,
            amount: a,
            combat,
        });
        let finals = self.replace_damage(proposed.collect());
        self.zones.damage_batch_uses = prev_batch_uses;
        let mut instead =
            std::mem::replace(&mut self.zones.instead_waiting, prev_waiting).unwrap_or_default();
        if !instead.is_empty() {
            self.keep_before();
        }
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        let followups = std::mem::replace(&mut self.prevention_followups, outer);
        self.prevented_per_source = outer_shared;
        self.per_source_division = outer_division;
        let mut followups = followups.unwrap_or_default();
        let prevention_gains = crate::life_totals::take_prevention_gains(self, &mut followups);
        let followups = crate::prevention::in_order(self, followups);
        self.post_replacement_effects.extend(followups);
        crate::prevention::merge_prevention_events(self, first_event);
        // Damage a source would deal to one recipient that redirection effects split
        // (CR 614.9) and brought back together is still dealt at once, as one event.
        let finals = merge_damage_events(finals);
        // CR 120.10: what would be excess damage, as the damage is about to be dealt.
        let excess_before = crate::excess_damage::thresholds_before(
            self,
            &crate::excess_damage::damage_events(&finals),
        );
        let mut dealt: Vec<(ObjectId, Entity, u32)> = Vec::new();
        // CR 702.15e: each source with lifelink causes one life gain event, even if it
        // dealt damage to several recipients at once.
        let mut lifelink_gains: Vec<(ObjectId, PlayerId, u32)> = Vec::new();
        // The counters this damage causes to be put (infect, wither) and the life players
        // lose to it, afterwards.
        let mut results = Some(DamageResults::default());
        // "As long as you have 0 or less life, all damage is dealt to you as though its
        // source had infect": all of this damage is dealt at once, so whether it applies is
        // determined from the life totals before any of it is dealt (register
        // `as-though-infect-checked-once-for-simultaneous-damage`), not again after each
        // recipient's part (a life loss marks the rules for recomputing).
        let as_infect: Vec<PlayerId> = self
            .player_ids()
            .into_iter()
            .filter(|p| crate::game_rules::damage_as_though_infect(self, *p))
            .collect();
        let outer_as_infect = self.zones.damage_batch_as_infect.replace(as_infect);
        // Its results, and what some of it was replaced with, are one event (CR 120.4, 510.2):
        // the draws an effect has happen instead of the life gained for lifelink come after
        // all of it (CR 121.7), as does what a prevention effect does as well (CR 615.5).
        self.batch_hold += 1;
        let outer_losing = self.begin_losing_together();
        for e in finals {
            match e {
                ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                } => {
                    if self.valid_damage_recipient(target) && amount > 0 {
                        self.perform_damage(source, target, amount, combat, &mut results);
                        dealt.push((source, target, amount));
                        // CR 120.3f, 702.15b: lifelink — damage causes the source's
                        // controller (its owner if it has none) to gain that much life.
                        // The source's last known information is used if it has left its
                        // zone (702.15c), whatever zone it deals damage from (702.15d).
                        if self.obj(source).has_keyword(KeywordKind::Lifelink) {
                            let who = self.obj(source).controller;
                            match lifelink_gains.iter_mut().find(|(s, _, _)| *s == source) {
                                Some(g) => g.2 += amount,
                                None => lifelink_gains.push((source, who, amount)),
                            }
                        }
                    }
                }
                other => self.execute_repl_event(other),
            }
        }
        let results = results.unwrap_or_default();
        // CR 120.3a, 120.4c: all the damage dealt to a player at the same time makes them
        // lose life once, the total (register `damage-life-loss-per-source`; life gained is
        // an event for each source, CR 119.9, 702.15e).
        let mut life: Vec<(PlayerId, i64)> = (lifelink_gains
            .into_iter()
            .map(|(_, p, n)| (p, i64::from(n))))
        .collect();
        life.extend(prevention_gains);
        let gains = life.len();
        life.extend(results.life.into_iter().map(|(p, n)| (p, -i64::from(n))));
        let changes = self.offer_life_changes(&life, true);
        let (gained, lost): (Vec<_>, Vec<_>) =
            (changes.events.into_iter()).partition(|(i, _)| *i < gains);
        for (_, e) in lost {
            self.execute_repl_event(e);
        }
        self.zones.damage_batch_as_infect = outer_as_infect;
        if combat {
            crate::combat_export::combat_damage_dealt(&dealt);
        }
        // CR 702.164c: toxic's poison counters are put with the others the damage causes, one
        // event for each player given them (register
        // `infect-and-toxic-poison-counters-are-separate-events`), with a part for each player
        // giving them.
        let mut counters = results.counters;
        counters.extend(crate::keyword_impls::toxic_counters(self, &dealt, combat));
        self.put_batched_damage_counters(counters);
        crate::excess_damage::record_excess(self, &excess_before, &dealt, combat);
        for (_, e) in gained {
            self.execute_repl_event(e);
        }
        // What some of it was replaced with (CR 510.2, 614.6). A permanent sacrificed so was
        // still dealt the damage, and dealt its own, though its abilities won't trigger on
        // that (rulings on Dralnu, Lich Lord).
        instead.extend(changes.instead.into_iter().map(|(_, i)| i));
        self.do_waiting_instead(instead);
        self.batch_hold -= 1;
        self.close_batch_statics(prev_batch_statics);
        self.end_losing_together(outer_losing);
        if finish {
            self.run_post_replacement_effects();
        }
        crate::replace_log::followup_end(self, log);
        self.recompute();
    }

    /// The life a player loses to the damage dealt to them at the same time (CR 120.3a), a
    /// life loss that can be replaced (CR 120.4c).
    fn lose_life_from_damage(&mut self, player: PlayerId, amount: u32) {
        let lost = self.offer_life_changes(&[(player, -i64::from(amount))], true);
        for (_, e) in lost.events {
            self.execute_repl_event(e);
        }
        self.do_waiting_instead(lost.instead.into_iter().map(|(_, i)| i).collect());
    }

    /// Applies the results of damage (CR 120.3). Lifelink is handled by the caller. The
    /// counters damage from a source with infect or wither causes to be put, and the life a
    /// player loses, are gathered in `batch` when it's `Some` (see [`DamageResults`]), and
    /// happen at once otherwise.
    pub(crate) fn perform_damage(
        &mut self,
        source: ObjectId,
        target: Entity,
        amount: u32,
        combat: bool,
        batch: &mut Option<DamageResults>,
    ) {
        let src = self.obj(source).clone();
        let infect = src.has_keyword(KeywordKind::Infect);
        let wither = crate::kw::wither::deals_damage_with_wither(self, &src);
        let deathtouch = src.has_keyword(KeywordKind::Deathtouch);
        match target {
            Entity::Player(p) => {
                // As determined for all the damage dealt at the same time (see
                // `Game::deal_damage_batch`).
                let as_infect = match &self.zones.damage_batch_as_infect {
                    Some(v) => v.contains(&p),
                    None => crate::game_rules::damage_as_though_infect(self, p),
                };
                if infect || as_infect {
                    // CR 120.3b; the counters can be modified by replacement effects
                    // (CR 120.4c).
                    self.damage_counters(
                        batch,
                        Entity::Player(p),
                        counters::POISON,
                        amount,
                        source,
                    );
                } else {
                    // CR 120.3a
                    match batch {
                        Some(r) => match r.life.iter_mut().find(|(q, _)| *q == p) {
                            Some((_, n)) => *n = n.saturating_add(amount),
                            None => r.life.push((p, amount)),
                        },
                        None => self.lose_life_from_damage(p, amount),
                    }
                }
                let dealt = self.history.damage_dealt_to_players.entry(p).or_insert(0);
                *dealt = dealt.saturating_add(amount);
                if combat && src.is_commander {
                    // CR 903.10a
                    let key = crate::commander_rules::commander_damage_key(self, source);
                    *self.players[p.idx()]
                        .commander_damage
                        .entry(key)
                        .or_insert(0) += amount;
                }
            }
            Entity::Object(o) => {
                let obj = self.obj(o).clone();
                if obj.is(CardType::Planeswalker) {
                    // CR 120.3c (unless a replacement effect changes how many).
                    let n = crate::game_rules::loyalty_removed_by_damage(self, o, amount);
                    self.remove_counters(Entity::Object(o), counters::LOYALTY, n);
                }
                if obj.is(CardType::Battle) {
                    // CR 120.3h
                    self.remove_counters(Entity::Object(o), counters::DEFENSE, amount);
                }
                if obj.is_creature() {
                    if wither || infect {
                        // CR 120.3d, 120.4c
                        self.damage_counters(
                            batch,
                            Entity::Object(o),
                            counters::MINUS1,
                            amount,
                            source,
                        );
                    } else {
                        // CR 120.3e
                        self.objects[o.0 as usize].mark_damage(source, amount);
                    }
                    if deathtouch {
                        self.objects[o.0 as usize].deathtouch_damage = true;
                    }
                }
                self.history.objects_dealt_damage.insert(o);
                self.history.damage_by_source.insert((source, o));
            }
        }
        self.dirty = true;
        self.log(|g| {
            format!(
                "{} deals {} damage to {:?}",
                g.describe(source),
                amount,
                target
            )
        });
        self.emit(Event::Damage {
            source,
            target,
            amount,
            combat,
        });
        crate::keyword_impls::after_damage(self, source, target, amount, combat);
    }

    /// Counters damage causes to be put: gathered in `batch`, or put now without one.
    fn damage_counters(
        &mut self,
        batch: &mut Option<DamageResults>,
        target: Entity,
        kind: &'static str,
        n: u32,
        source: ObjectId,
    ) {
        match batch {
            Some(r) => r.counters.push((target, kind, n, source)),
            None => self.put_damage_counters(target, kind, &[(source, n)]),
        }
    }

    /// Puts the counters that damage dealt at the same time caused (CR 510.2, 120.3b,
    /// 120.3d, 120.3g): those of one kind on the same recipient are put at once, as one
    /// event, so a replacement effect modifying "one or more -1/-1 counters" applies to
    /// them once (Vizier of Remedies ruling: "If multiple creatures with wither and/or
    /// infect deal damage to a creature at once, Vizier of Remedies causes only one
    /// counter fewer to be put on that creature."). The event has a part for each player who
    /// puts some (`counters_together.rs`), for which the first of their sources dealing such
    /// damage stands as the source.
    fn put_batched_damage_counters(&mut self, batch: Vec<DamageCounters>) {
        type Sources = Vec<(ObjectId, u32)>;
        let mut events: Vec<(Entity, &'static str, Sources)> = vec![];
        for (target, kind, n, source) in batch {
            match events.iter_mut().find(|e| (e.0, e.1) == (target, kind)) {
                Some(e) => e.2.push((source, n)),
                None => events.push((target, kind, vec![(source, n)])),
            }
        }
        for (target, kind, from) in events {
            self.put_damage_counters(target, kind, &from);
        }
    }

    /// Counters that are the result of damage (infect, wither and toxic, CR 120.3b, 120.3d,
    /// 120.3g) dealt `from` sources, how many for each, as modified by replacement effects
    /// that interact with them (CR 120.4c).
    fn put_damage_counters(&mut self, target: Entity, kind: &str, from: &[(ObjectId, u32)]) {
        // "You can't get poison counters" stops infect damage's counters too, as it does
        // other counters (`put_counters`; Melira, Sylvok Outcast).
        if self.dirty {
            self.recompute();
        }
        if crate::multiplayer::two_headed::cant_get_counters(self, target, kind) {
            return;
        }
        // The source's controller puts them, and not by an effect (CR 702.80a, 702.90b–c).
        let of = |(s, n): &(ObjectId, u32)| (crate::event_causes::CounterPut::damage(self, *s), *n);
        let Some(ev) = ReplEvent::counters(target, kind.into(), from.iter().map(of).collect())
        else {
            return;
        };
        // What a replacement effect does right after the modified event ("..., and you
        // can't get additional poison counters this turn", Melira, the Living Cure) is
        // done before the damage's next counters (another recipient's), as
        // `put_counters` does it; what the damage itself left to do still waits for it.
        self.rider_scope(|g| {
            for e in g.replace(ev) {
                g.execute_repl_event(e);
            }
            g.run_post_replacement_effects_now();
        });
    }

    // ------------------------------------------------------------------
    // Tokens (CR 111)
    // ------------------------------------------------------------------

    /// `creator` creates `count` tokens (CR 111.2: it owns them, and they enter under its
    /// control unless an effect changes that). Returns the ids of tokens created.
    pub fn create_tokens(
        &mut self,
        creator: PlayerId,
        spec: TokenCreate,
        count: u32,
        source: Option<ObjectId>,
    ) -> Vec<ObjectId> {
        if count == 0 {
            return vec![];
        }
        if self.dirty {
            self.recompute();
        }
        let before = self.objects.len();
        let log = crate::replace_log::batch_begin();
        let outer = std::mem::take(&mut self.creation_choices);
        let evs = self.replace(ReplEvent::CreateTokens {
            creator,
            controller: creator,
            spec: Box::new(spec),
            count,
            source,
            by_effect: !self.tokens_as_cost,
        });
        self.creation_choices = outer;
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        // Tokens of every kind the creation became enter the battlefield at the same time.
        let mut moves = Vec::new();
        for e in evs {
            self.to_enter(e, &mut moves);
        }
        self.enter_tokens(moves);
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        self.recompute();
        (before..self.objects.len())
            .map(|i| ObjectId(i as u32))
            .filter(|id| {
                let o = self.obj(*id);
                o.kind == ObjKind::Token && o.zone == Zone::Battlefield && o.next.is_none()
            })
            .collect()
    }

    /// Creates `count` tokens that enter the battlefield attached to `to` (`None`: an
    /// undefined object or player). An Aura token that can't legally be attached to it
    /// isn't created; any other token enters unattached (CR 303.4g–i, 301.5e).
    pub fn create_tokens_attached(
        &mut self,
        creator: PlayerId,
        spec: TokenCreate,
        count: u32,
        source: Option<ObjectId>,
        to: Option<Entity>,
    ) -> Vec<ObjectId> {
        let prev = self.token_attach.replace(to);
        let out = self.create_tokens(creator, spec, count, source);
        self.token_attach = prev;
        out
    }

    /// Creates tokens for several players at the same time: "each friend creates a token
    /// that's a copy of a creature they control", once all of them have chosen (CR 101.4).
    /// Each creation is subject to replacement effects (CR 614.1), then all the tokens enter
    /// the battlefield in one simultaneous event, so none of them affects how the others
    /// enter (CR 614.12). Returns, for each creation, the tokens it made.
    pub(crate) fn create_tokens_together(
        &mut self,
        batch: Vec<(PlayerId, TokenCreate, u32, Option<ObjectId>)>,
    ) -> Vec<Vec<ObjectId>> {
        self.create_tokens_in_groups(batch, &[])
    }

    /// [`Game::create_tokens_together`], where only creations in the same group (`groups`,
    /// one for each entry of `batch`; group 0 if missing) can be combined.
    pub(crate) fn create_tokens_in_groups(
        &mut self,
        batch: Vec<(PlayerId, TokenCreate, u32, Option<ObjectId>)>,
        groups: &[usize],
    ) -> Vec<Vec<ObjectId>> {
        if self.dirty {
            self.recompute();
        }
        let mut out = vec![Vec::new(); batch.len()];
        let mut moves = Vec::new();
        let mut made_by = Vec::new();
        // The same tokens for the same player are one creation (one "for each"
        // instruction's tokens: `for_each_events`); so are different tokens (token copies
        // of several objects), which the pipeline replaces kind by kind, the effects that
        // add a number of tokens once (`Game::replace_later_token_kind`): the creation
        // events of the earlier kinds of each creation, and what they became.
        type CreationKey = (PlayerId, Option<ObjectId>, usize);
        let mut earlier_kinds: Vec<(CreationKey, Vec<ReplEvent>)> = Vec::new();
        // The choices made for each creation (`Game::creation_choices`).
        let mut choices: Vec<crate::replacement::CreationChoices> = Vec::new();
        let log = crate::replace_log::batch_begin();
        for (creator, spec, count, source, parts) in
            crate::for_each_events::merge_creations(batch, groups)
        {
            if count == 0 {
                continue;
            }
            let start = moves.len();
            let group = parts
                .first()
                .and_then(|(i, _)| groups.get(*i))
                .copied()
                .unwrap_or(0);
            let ev = ReplEvent::CreateTokens {
                creator,
                controller: creator,
                spec: Box::new(spec),
                count,
                source,
                by_effect: !self.tokens_as_cost,
            };
            let key: CreationKey = (creator, source, group);
            let k = match earlier_kinds.iter().position(|(c, _)| *c == key) {
                Some(k) => k,
                None => {
                    earlier_kinds.push((key, Vec::new()));
                    choices.push(Default::default());
                    earlier_kinds.len() - 1
                }
            };
            std::mem::swap(&mut self.creation_choices, &mut choices[k]);
            let replaced = if earlier_kinds[k].1.is_empty() {
                self.replace(ev.clone())
            } else {
                let earlier = earlier_kinds[k].1.clone();
                self.replace_later_token_kind(ev.clone(), &earlier)
            };
            std::mem::swap(&mut self.creation_choices, &mut choices[k]);
            earlier_kinds[k].1.push(ev);
            earlier_kinds[k].1.extend(
                replaced
                    .iter()
                    .filter(|e| matches!(e, ReplEvent::CreateTokens { .. }))
                    .cloned(),
            );
            for e in replaced {
                self.to_enter(e, &mut moves);
            }
            made_by.extend(crate::for_each_events::credit(&parts, moves.len() - start));
        }
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        let entered = self.enter_tokens(moves);
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        self.recompute();
        for (i, new) in made_by.into_iter().zip(entered) {
            if let Some(id) = new {
                let o = self.obj(id);
                if o.kind == ObjKind::Token && o.zone == Zone::Battlefield && o.next.is_none() {
                    out[i].push(id);
                }
            }
        }
        out
    }

    /// Adds the tokens of a creation event, its replacement effects applied, to those about to
    /// enter the battlefield together; what a creation was replaced with that isn't one happens
    /// now.
    fn to_enter(&mut self, e: ReplEvent, moves: &mut Vec<(PlayerId, MoveEv)>) {
        match e {
            ReplEvent::CreateTokens {
                creator,
                controller,
                spec,
                count,
                ..
            } => {
                for _ in 0..count {
                    moves.push((creator, self.token_entry(creator, controller, &spec)));
                }
            }
            e => self.execute_repl_event(e),
        }
    }

    /// Creates `count` tokens: they enter the battlefield at the same time, so their
    /// controller orders their timestamps (CR 613.7m) — which decides, for example, which
    /// of several Roles attached at once is kept (CR 303.7a).
    fn perform_create_tokens(
        &mut self,
        creator: PlayerId,
        controller: PlayerId,
        spec: &TokenCreate,
        count: u32,
    ) {
        let moves: Vec<(PlayerId, MoveEv)> = (0..count)
            .map(|_| (creator, self.token_entry(creator, controller, spec)))
            .collect();
        self.enter_tokens(moves);
    }

    /// Puts new tokens onto the battlefield in one simultaneous event and records their
    /// creation, each by the player beside it. Returns, for each move, the token on the
    /// battlefield (if it got there).
    fn enter_tokens(&mut self, moves: Vec<(PlayerId, MoveEv)>) -> Vec<Option<ObjectId>> {
        let (creators, moves): (Vec<PlayerId>, Vec<MoveEv>) = moves.into_iter().unzip();
        let mut entered = self.move_objects(moves);
        // To create a token is to put it onto the battlefield (CR 701.7a): one put somewhere
        // else instead (a copy of Primeval Spawn, exiled) isn't created.
        for new in &mut entered {
            *new = new.filter(|o| self.obj(*o).zone == Zone::Battlefield);
        }
        for (creator, new) in creators.into_iter().zip(&entered) {
            if let Some(new) = *new {
                *self.history.tokens_created.entry(creator).or_insert(0) += 1;
                self.emit(Event::TokenCreated { obj: new, creator });
            }
        }
        entered
    }

    /// A new token object for `spec`, which `creator` creates and so owns (CR 111.2), and
    /// its move onto the battlefield under `controller`'s control.
    fn token_entry(
        &mut self,
        creator: PlayerId,
        controller: PlayerId,
        spec: &TokenCreate,
    ) -> MoveEv {
        let tok = self.create_token_object(spec.chars.clone(), creator);
        // (A merged permanent isn't double-faced, and so neither is a copy of it: CR 731.2i.)
        let merged = |o: ObjectId| !self.obj(o).merged_with.is_empty();
        let single_faced = spec.copy_of.is_some_and(merged);
        let card = spec.card.as_ref();
        if let Some(card) = card.filter(|c| !(single_faced && c.layout.is_double_faced())) {
            self.objects[tok.0 as usize].card = Some(card.clone());
        }
        let mut etb = EtbInfo {
            tapped: spec.tapped,
            controller: Some(controller),
            attach_to: self.token_attach.flatten(),
            attach_specified: self.token_attach.is_some(),
            counters: self.token_counters.clone(),
            ..Default::default()
        };
        if let Some(src) = spec.copy_of {
            // CR 707.8a: a double-faced token enters with the same face up as what it copies.
            etb.face = crate::copy_rules::double_faced_copy_face(self, src);
            if crate::copy_rules::has_values_of_its_faces(self, src) {
                // Each face's characteristics come from the same face of the card, with the
                // changes both faces of what it copies have and the copy effect's exceptions.
                let mods = &spec.copy_exceptions;
                etb.before_copy = crate::copy_rules::face_effects(self, src, tok, mods);
            } else {
                etb.copy_of = Some(src);
                etb.copy_exceptions = spec.copy_exceptions.clone();
                // Its copiable values are fixed as the token is created (CR 111.10, 707.2c).
                etb.copy_values = Some((src, Box::new(self.obj(src).copiable.clone())));
                etb.copy_effect = Some(self.new_effect_id());
            }
        }
        etb.attacking = spec.attacking;
        // CR 508.4: each token's controller chooses what it attacks as it's created.
        let options = (spec.attacking)
            .and_then(|at| (self.token_attack_options.iter()).find(|o| o.contains(&at)))
            .cloned()
            .unwrap_or_default();
        if options.len() > 1 {
            etb.attacking = self
                .ask_entities(
                    controller,
                    spec.copy_of,
                    "Choose what the token is attacking",
                    options,
                    1,
                    1,
                )
                .first()
                .copied()
                .or(spec.attacking);
        }
        MoveEv {
            obj: tok,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(creator),
            etb,
            source: None,
        }
    }

    // ------------------------------------------------------------------
    // Attaching (CR 701.3)
    // ------------------------------------------------------------------

    /// Attaches `obj` to `to`. Returns false if it couldn't be attached.
    pub fn attach(&mut self, obj: ObjectId, to: Entity) -> bool {
        self.attach_checked(obj, to, false)
    }

    /// Attaches `obj` to `to` as though `to` were a creature ("equip planeswalker",
    /// CR 702.6e). Returns false if it couldn't be attached.
    pub fn attach_as_creature(&mut self, obj: ObjectId, to: Entity) -> bool {
        self.attach_checked(obj, to, true)
    }

    fn attach_checked(&mut self, obj: ObjectId, to: Entity, as_creature: bool) -> bool {
        self.assert_live(obj, "attach");
        if let Some(o) = to.object() {
            self.assert_live(o, "attach to");
        }
        if self.dirty {
            self.recompute();
        }
        let attaches = self.can_become_attached(obj, to, as_creature);
        if attaches {
            self.become_attached(obj, to);
        }
        attaches
    }

    /// Attaches each of the objects to the object or player beside it, all at the same time
    /// (CR 701.3; Reckless Crew's ruling: "All Equipment you decide to attach to tokens become
    /// attached at the same time."). Whether each can be attached is judged before any of them
    /// is (as for Auras returned together, Retether's ruling), so an Equipment that gives
    /// protection from white doesn't keep out a white Aura attached with it: a state-based
    /// action deals with the Aura afterwards (CR 704.5m).
    ///
    /// They receive their new timestamps (CR 613.7e) in APNAP order, each player's in the
    /// order that player chooses (CR 613.7m): which of two Roles one player controls is kept,
    /// for example (CR 704.5z; the Role rulings: "that player chooses which one to keep").
    /// An object given twice is attached to the first it's given with. Returns the objects
    /// that became attached.
    pub fn attach_together(&mut self, pairs: Vec<(ObjectId, Entity)>) -> Vec<ObjectId> {
        if self.dirty {
            self.recompute();
        }
        let mut attaching: Vec<(ObjectId, Entity)> = Vec::new();
        for (obj, to) in pairs {
            self.assert_live(obj, "attach");
            if let Some(o) = to.object() {
                self.assert_live(o, "attach to");
            }
            if attaching.iter().all(|(o, _)| *o != obj) && self.can_become_attached(obj, to, false)
            {
                attaching.push((obj, to));
            }
        }
        let mut ordered: Vec<(ObjectId, Entity)> = Vec::new();
        for p in self.apnap() {
            let mine: Vec<(ObjectId, Entity)> = attaching
                .iter()
                .copied()
                .filter(|(o, _)| self.obj(*o).controller == p)
                .collect();
            let order: Vec<usize> = if mine.len() >= 2 {
                let names = mine.iter().map(|(o, _)| self.describe(*o)).collect();
                self.ask_order(p, "Order objects becoming attached (first = oldest)", names)
            } else {
                (0..mine.len()).collect()
            };
            ordered.extend(order.into_iter().map(|i| mine[i]));
        }
        for (obj, to) in &ordered {
            self.become_attached(*obj, *to);
        }
        let attached: Vec<ObjectId> = ordered.into_iter().map(|(obj, _)| obj).collect();
        crate::attach::attached_simultaneously(self, &attached);
        attached
    }

    /// Whether `obj` would become attached to `to` if it were attached to it now (CR 701.3).
    fn can_become_attached(&self, obj: ObjectId, to: Entity, as_creature: bool) -> bool {
        let o = self.obj(obj);
        self.is_live(obj)
            && o.zone == Zone::Battlefield
            // CR 702.26b: a phased-out permanent is treated as though it doesn't exist; an
            // effect can't attach it (Robe of Stars phased out in response to its equip).
            && !o.phased_out
            // CR 701.3b: already attached — nothing happens.
            && o.attached_to != Some(to)
            && crate::attach::can_attach_as(self, obj, to, as_creature)
    }

    fn become_attached(&mut self, obj: ObjectId, to: Entity) {
        if let Some(prev) = self.obj(obj).attached_to {
            self.emit(Event::Unattached { obj, from: prev });
        }
        let ts = self.new_timestamp();
        let o = &mut self.objects[obj.0 as usize];
        o.attached_to = Some(to);
        o.last_attached_to = None;
        o.unattached_while = None;
        // CR 613.7e: new timestamp when attached.
        o.timestamp = ts;
        o.attached_since = ts;
        self.dirty = true;
        crate::kw::became_attached(self, obj);
        self.emit(Event::Attached { obj, to });
    }

    pub fn unattach(&mut self, obj: ObjectId) {
        self.assert_live(obj, "unattach");
        if let Some(prev) = self.obj(obj).attached_to {
            // Remembered only when it became unattached because what it was attached to
            // left the battlefield (CR 701.3d, `attach::detach_orphans`): "Equipment
            // attached to that creature" then means those attached to it as it last existed
            // there (CR 608.2h). One unattached earlier wasn't attached to it then.
            let host_left = matches!(prev, Entity::Object(h) if !self.is_live(h));
            self.objects[obj.0 as usize].attached_to = None;
            self.objects[obj.0 as usize].last_attached_to = host_left.then_some(prev);
            self.objects[obj.0 as usize].unattached_while = self.resolving.filter(|_| host_left);
            self.dirty = true;
            self.emit(Event::Unattached { obj, from: prev });
            crate::kw::became_unattached(self, obj);
        }
    }

    /// `obj` is no longer attached to anything, though nothing triggers on it: it phased in
    /// after what it was attached to had gone (CR 702.26i-j).
    pub(crate) fn unattach_quietly(&mut self, obj: ObjectId) {
        let o = &mut self.objects[obj.0 as usize];
        o.attached_to = None;
        o.last_attached_to = None;
        o.unattached_while = None;
        self.dirty = true;
        crate::kw::became_unattached(self, obj);
    }

    // ------------------------------------------------------------------
    // Mana
    // ------------------------------------------------------------------

    pub fn add_mana(
        &mut self,
        p: PlayerId,
        mana: Vec<crate::mana::Mana>,
        source: Option<ObjectId>,
    ) {
        for m in mana {
            self.players[p.idx()].mana_pool.add(m);
        }
        // Statics may count unspent mana (CR 106.4; see `kw/unspent_mana_value.rs`).
        self.dirty = true;
        self.emit(Event::ManaAdded { player: p, source });
        // CR 106.12a: "tapped for mana" is reported once the whole mana ability has
        // resolved, with all the mana it produced (see `Game::activate_ability`).
    }
}

/// The player who shuffles `library` as `m` shuffles an object into it: a resolving spell
/// shuffled into its owner's library is shuffled in by its controller, who performs its
/// move (CR 721.3d: "As an Omen spell resolves, its controller shuffles it into its owner's
/// library instead of putting it into its owner's graveyard as it resolves."; register
/// `shuffle-into-owners-library-by-the-instructions-player`), and an object a replacement
/// effect shuffles in instead by the player who follows that effect's instruction
/// ([`crate::replacement::EtbInfo::shuffled_by`]); another player's library is then not
/// shuffled by its owner (`Event::ShuffledByAnother`). Otherwise the library's owner.
pub(crate) fn shuffled_by(m: &MoveEv, library: PlayerId) -> PlayerId {
    if let Some(p) = m.etb.shuffled_by {
        return p;
    }
    match (m.cause, m.by) {
        (MoveCause::Resolve, Some(by)) => by,
        _ => library,
    }
}

/// Merges simultaneous damage events with the same source, recipient, and kind (combat or
/// noncombat) into one, keeping the order of first occurrence.
fn merge_damage_events(events: Vec<ReplEvent>) -> Vec<ReplEvent> {
    let mut out: Vec<ReplEvent> = Vec::with_capacity(events.len());
    for e in events {
        if let ReplEvent::Damage {
            source,
            target,
            amount,
            combat,
        } = &e
        {
            let same = out.iter_mut().find_map(|x| match x {
                ReplEvent::Damage {
                    source: s,
                    target: t,
                    amount: a,
                    combat: c,
                } if s == source && t == target && c == combat => Some(a),
                _ => None,
            });
            if let Some(a) = same {
                *a += *amount;
                continue;
            }
        }
        out.push(e);
    }
    out
}
