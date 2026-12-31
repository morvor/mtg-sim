//! State-based actions (CR 704) and the priority-time "settle" loop (CR 117.5, 704.3).

use crate::ability::*;
use crate::events::MoveCause;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::replacement::*;
use crate::types::*;
use std::collections::{BTreeMap, BTreeSet};

impl Game {
    /// Performs state-based actions and puts triggered abilities on the stack until
    /// neither happens (CR 704.3, 117.5). Returns true if anything happened.
    pub fn settle(&mut self) -> bool {
        // The differential harness's recording (`settle_export.rs`; off unless enabled).
        let rec = crate::settle_export::begin(self);
        let did = self.settle_loop();
        crate::settle_export::end(self, rec, did);
        did
    }

    fn settle_loop(&mut self) -> bool {
        let mut did = false;
        let mut settled = false;
        for i in 0..1000 {
            // CR 800.4c: objects whose default controller left the game are exiled once
            // the effects giving others control of them end.
            did |= crate::multiplayer::exile_orphaned_objects(self);
            self.flush_events();
            if i == 0 && self.result.is_none() {
                // CR 603.8: the state the loop starts from is a game state too, and what the
                // first check changes doesn't undo a triggering (Emperor Crocodile, when a
                // cost sacrificed Ambush Commander and a bestowed Aura on a Forest is about
                // to become a creature). What was attached to an object moved since (a
                // cost, a resolution's last instruction) became unattached as it left (CR
                // 701.3d): the state triggers see it so.
                if crate::attach::detach_orphans(self) {
                    self.flush_events();
                }
                let before = crate::settle_export::pending_orders(self);
                self.check_state_triggers();
                crate::settle_export::after_state_triggers_start(self, &before);
            }
            crate::settle_export::loop_top(self);
            if self.result.is_some() {
                return did;
            }
            let performed = self.check_sbas();
            crate::settle_export::after_check(self, performed);
            if performed {
                did = true;
                // CR 603.8: a state trigger triggers "as soon as the game state matches the
                // condition" — also in the state between two checks (Emperor Crocodile, when
                // the check that kills Ambush Commander leaves a bestowed Aura on a Forest
                // that's no longer a creature, until the next check makes the Aura one).
                if self.result.is_none() {
                    self.check_state_triggers();
                    crate::settle_export::after_state_triggers_between(self);
                }
                continue;
            }
            self.check_state_triggers();
            crate::settle_export::after_state_triggers(self);
            if !self.pending_triggers.is_empty() {
                self.put_triggers_on_stack();
                crate::settle_export::after_placement(self);
                did = true;
                continue;
            }
            settled = true;
            break;
        }
        if !settled && self.result.is_none() {
            // CR 104.4b: state-based actions keep happening forever.
            self.endless_settle_loop();
        }
        did
    }

    /// Checks and performs all applicable state-based actions simultaneously (CR 704.3).
    /// Returns true if any were performed.
    pub fn check_sbas(&mut self) -> bool {
        self.sba_checks += 1;
        if self.dirty {
            self.recompute();
        }
        // CR 701.3d: what was attached to an object a spell, an ability or a cost moved (or
        // to a player who left the game) became unattached then; the check sees it so. It
        // isn't a state-based action, but it changed the game: the check is repeated (as
        // for one, CR 704.3), which also processes the "becomes unattached" triggers.
        let detached = crate::attach::detach_orphans(self);
        // Static abilities that make something happen any time the game is in some state
        // (e.g. ascend, CR 702.131b), before state-based actions change that state.
        crate::kw::static_state_checks(self);
        if self.dirty {
            self.recompute();
        }
        let mut performed = detached;

        // --- Player losses (704.5a–c, 704.6a–c) -----------------------------
        let two_headed = self.config.variant == Variant::TwoHeadedGiant;
        let mut losers: BTreeSet<PlayerId> = BTreeSet::new();
        for p in self.players_in_game() {
            let pl = self.player(p);
            if !two_headed && pl.life <= 0 && !crate::life_totals::ignores_zero_life(self, p) {
                losers.insert(p); // 704.5a
            }
            if pl.drew_from_empty_library {
                losers.insert(p); // 704.5b
            }
            if !two_headed && pl.poison() >= 10 {
                losers.insert(p); // 704.5c
            }
            // Brawl games don't use this state-based action (CR 903.12h).
            if self.config.variant == Variant::Commander
                && !self.config.brawl
                && pl
                    .commander_damage
                    .values()
                    .any(|d| *d >= self.config.commander_damage_limit)
            {
                losers.insert(p); // 704.6c
            }
        }
        if two_headed {
            // 704.6a/b: team life and poison.
            let teams: BTreeSet<u8> = self
                .players_in_game()
                .iter()
                .map(|p| self.player(*p).team)
                .collect();
            for t in teams {
                let members: Vec<PlayerId> = self
                    .players_in_game()
                    .into_iter()
                    .filter(|p| self.player(*p).team == t)
                    .collect();
                let life = members.first().map(|p| self.player(*p).life).unwrap_or(1);
                // CR 810.10: each player gets poison counters individually; they're shared
                // by the team. CR 810.11: five more are needed for each player a team has
                // beyond the second.
                let poison: u32 = members.iter().map(|p| self.player(*p).poison()).sum();
                let team_size = self
                    .player_ids()
                    .into_iter()
                    .filter(|p| self.player(*p).team == t)
                    .count() as u32;
                let lethal_poison = 15 + 5 * team_size.saturating_sub(2);
                let life_loss =
                    life <= 0 && !crate::life_totals::team_ignores_zero_life(self, &members);
                if life_loss || poison >= lethal_poison {
                    losers.extend(members);
                }
            }
        }
        for p in self.players.iter_mut() {
            p.drew_from_empty_library = false;
        }
        // A player who can't lose the game doesn't (CR 101.2); that isn't an action
        // performed.
        losers.retain(|p| !self.cant_lose_game(*p));

        // --- Objects ------------------------------------------------------------
        let mut to_graveyard: Vec<ObjectId> = Vec::new(); // put into graveyard (not destroyed)
        let mut to_destroy: Vec<ObjectId> = Vec::new(); // destroyed (regeneration applies)
        let mut cease: Vec<ObjectId> = Vec::new();
        let mut unattach: Vec<ObjectId> = Vec::new();
        let mut counter_removals: Vec<(ObjectId, CounterKind, u32)> = Vec::new();
        let mut sacrifice: Vec<ObjectId> = Vec::new();

        // 704.5d: tokens outside the battlefield cease to exist.
        // 704.5e: copies of spells off the stack / copies of cards off stack & battlefield.
        for (i, o) in self.objects.iter().enumerate() {
            if o.next.is_some() || o.zone == Zone::Nowhere {
                continue;
            }
            let id = ObjectId(i as u32);
            match o.kind {
                ObjKind::Token if o.zone != Zone::Battlefield => cease.push(id),
                ObjKind::SpellCopy if o.zone != Zone::Stack => cease.push(id),
                // CR 723.3c: a prepared permanent's prepare-spell copy stays in exile.
                ObjKind::CardCopy
                    if !matches!(o.zone, Zone::Stack | Zone::Battlefield)
                        && !(o.zone == Zone::Exile
                            && crate::designations::is_prepared_copy(self, id)) =>
                {
                    cease.push(id)
                }
                _ => {}
            }
        }

        let perms: Vec<ObjectId> = self.permanent_ids();
        for &id in &perms {
            let o = self.obj(id);
            if o.is_creature() {
                let t = o.toughness();
                if t <= 0 {
                    to_graveyard.push(id); // 704.5f
                } else if o.damage > 0
                    && o.damage as i32 >= crate::game_rules::lethal_damage_basis(self, id)
                    && !crate::game_rules::survives_lethal_damage(self, id)
                {
                    to_destroy.push(id); // 704.5g
                } else if o.deathtouch_damage {
                    to_destroy.push(id); // 704.5h
                }
            }
            if o.is(CardType::Planeswalker)
                && o.loyalty() <= 0
                && !crate::game_rules::keeps_zero_loyalty_planeswalker(self, id)
            {
                to_graveyard.push(id); // 704.5i
            }
        }

        // "since the last time state-based actions were checked" (704.5h)
        for &id in &perms {
            self.objects[id.0 as usize].deathtouch_damage = false;
        }
        // Indestructible permanents can't be destroyed (702.12b); lethal damage stays marked.
        to_destroy.retain(|id| !self.obj(*id).has_keyword(KeywordKind::Indestructible));

        // 704.5j: legend rule. Permanents have the same name if they have at least one
        // name in common (CR 201.2a), e.g. interchangeable names (CR 201.3a). For each name,
        // the player keeps one of the permanents with it; a permanent not kept for every
        // name it shares goes (register `legend-rule-groups-shared-names-transitively`).
        let mut not_kept: Vec<ObjectId> = Vec::new();
        for (p, name, mut ids) in crate::legend_rule::same_name_groups(self, &perms) {
            // Those already going for another name last: keeping one of them would keep
            // nothing.
            ids.sort_by_key(|id| not_kept.contains(id));
            let keep = self.ask_objects(
                p,
                None,
                &format!("Legend rule: choose the {name} to keep"),
                ids.clone(),
                1,
                1,
            );
            let keep = keep.first().copied().unwrap_or(ids[0]);
            for id in ids {
                if id != keep && !not_kept.contains(&id) {
                    not_kept.push(id);
                }
            }
        }
        to_graveyard.extend(not_kept);

        // 704.5k: world rule.
        let worlds: Vec<ObjectId> = perms
            .iter()
            .copied()
            .filter(|id| self.obj(*id).chars.has_supertype(Supertype::World))
            .collect();
        if worlds.len() > 1 {
            for id in &worlds {
                // CR 801.12: with limited ranges of influence, only the other world
                // permanents within its controller's range count.
                let considered = crate::multiplayer::range::worlds_considered(self, *id, &worlds);
                if considered.len() < 2 {
                    continue;
                }
                let newest = considered
                    .iter()
                    .map(|id| self.obj(*id).world_since.unwrap_or(0))
                    .max()
                    .unwrap_or(0);
                let newest_ids: Vec<ObjectId> = considered
                    .iter()
                    .copied()
                    .filter(|id| self.obj(*id).world_since.unwrap_or(0) == newest)
                    .collect();
                if newest_ids.len() > 1 || !newest_ids.contains(id) {
                    to_graveyard.push(*id);
                }
            }
        }

        // 704.5m/n/p: attachments.
        for &id in &perms {
            let o = self.obj(id);
            let is_aura = o.chars.has_subtype("Aura");
            let is_equipment = o.chars.has_subtype("Equipment");
            let is_fortification = o.chars.has_subtype("Fortification");
            if is_aura && o.chars.is(CardType::Enchantment) {
                // E.g. a bestowed Aura (CR 702.103f): see the keyword's own SBA.
                if crate::kw::keeps_unattached_aura(self, id) {
                    continue;
                }
                match o.attached_to {
                    None => to_graveyard.push(id),
                    // CR 303.4d, 310.10: an Aura that's also a creature or a battle becomes
                    // unattached (704.5p), then is put into its owner's graveyard (704.5m).
                    Some(_) if o.is_creature() || o.is(CardType::Battle) => unattach.push(id),
                    Some(t) => {
                        if !crate::attach::legal_aura_attachment(self, id, t) {
                            to_graveyard.push(id);
                        } else if !crate::attach::legal_attachment(self, id, t)
                            && t.object()
                                .is_none_or(|h| self.obj(h).zone == Zone::Battlefield)
                        {
                            // 704.5n: an Aura that's also an Equipment or Fortification,
                            // attached to a player or a permanent it can't equip or fortify,
                            // becomes unattached (then 704.5m puts it into the graveyard).
                            // Not one attached to a card in another zone its enchant ability
                            // names (Animate Dead): that isn't a permanent (register
                            // `aura-equipment-legal-as-each-subtype`).
                            unattach.push(id);
                        }
                    }
                }
            } else if (is_equipment || is_fortification)
                && !o.is_creature()
                && !o.is(CardType::Battle)
            {
                if let Some(t) = o.attached_to {
                    if !crate::attach::legal_attachment(self, id, t) {
                        unattach.push(id);
                    }
                }
            } else if o.attached_to.is_some() {
                // 704.5p: creatures/battles, and other permanents that aren't
                // Auras/Equipment/Fortifications, become unattached.
                if o.is_creature()
                    || o.is(CardType::Battle)
                    || !(is_aura || is_equipment || is_fortification)
                {
                    unattach.push(id);
                }
            }
        }

        // 704.5q: +1/+1 and -1/-1 counters annihilate.
        for &id in &perms {
            let o = self.obj(id);
            let plus = o.counter(counters::PLUS1);
            let minus = o.counter(counters::MINUS1);
            let n = plus.min(minus);
            if n > 0 {
                counter_removals.push((id, counters::PLUS1.into(), n));
                counter_removals.push((id, counters::MINUS1.into(), n));
            }
        }

        // 704.5r: "can't have more than N counters".
        for &id in &perms {
            for (kind, max) in crate::custom::counter_limits(self, id) {
                let have = self.obj(id).counter(&kind);
                if have > max {
                    counter_removals.push((id, kind, have - max));
                }
            }
        }

        // 704.5s: Sagas.
        for &id in &perms {
            let o = self.obj(id);
            if o.chars.has_subtype("Saga") {
                if let Some(final_ch) = crate::saga::final_chapter(o) {
                    // Only its chapter abilities keep it (not other triggered abilities).
                    // A Saga that can't be sacrificed stays; nothing happens (CR 701.21a).
                    if o.counter(counters::LORE) >= final_ch
                        && !self.is_source_of_stack_trigger_where(id, crate::saga::is_chapter)
                        && !self.cant_be_sacrificed(id)
                    {
                        sacrifice.push(id);
                    }
                }
            }
        }

        // 704.5t: dungeons.
        let dungeon_done = crate::variants::dungeon_sba(self);
        performed |= dungeon_done;

        // 704.5u (space sculptor) and other keyword-defined SBAs.
        performed |= crate::kw::state_based_actions(self);

        // 704.5v/w: battles with defense 0.
        for &id in &perms {
            let o = self.obj(id);
            if o.is(CardType::Battle) && o.defense() <= 0 {
                if o.chars.has_subtype("Siege") {
                    if !self.is_source_of_stack_trigger(id) {
                        to_graveyard.push(id);
                    }
                } else {
                    to_graveyard.push(id);
                }
            }
        }
        // 704.5x/y: battle protectors.
        performed |= crate::battle::protector_sba(self, &mut to_graveyard);

        // 704.5z: roles.
        let mut roles: BTreeMap<(ObjectId, PlayerId), Vec<ObjectId>> = BTreeMap::new();
        for &id in &perms {
            let o = self.obj(id);
            if o.chars.has_subtype("Role") {
                if let Some(Entity::Object(t)) = o.attached_to {
                    roles.entry((t, o.controller)).or_default().push(id);
                }
            }
        }
        for (_, mut ids) in roles {
            if ids.len() > 1 {
                ids.sort_by_key(|id| self.obj(*id).timestamp);
                ids.pop();
                to_graveyard.extend(ids);
            }
        }

        // 704.5aa: start your engines! The speed is set with the check's other actions,
        // after its zone changes, so a permanent leaving in the same check keeps its last
        // known information from before (CR 704.3: "a single event").
        let mut speed_starts: Vec<PlayerId> = Vec::new();
        for &id in &perms {
            let o = self.obj(id);
            if o.has_keyword(KeywordKind::StartYourEngines) {
                let p = o.controller;
                if self.player(p).speed.is_none() && !speed_starts.contains(&p) {
                    speed_starts.push(p);
                    performed = true;
                }
            }
        }

        // 704.6d: commanders in graveyard/exile may go to the command zone.
        let mut commander_moves: Vec<ObjectId> = Vec::new();
        if self.config.variant == Variant::Commander {
            for (i, o) in self.objects.iter().enumerate() {
                if o.is_commander
                    && o.next.is_none()
                    && matches!(o.zone, Zone::Graveyard(_) | Zone::Exile)
                    && self
                        .commander_moved_since_last_sba
                        .contains(&ObjectId(i as u32))
                {
                    commander_moves.push(ObjectId(i as u32));
                }
            }
        }
        self.commander_moved_since_last_sba.clear();

        // 704.6e/f: archenemy and planechase, performed with the check's zone changes,
        // after them (below): a permanent leaving in the same check keeps its last known
        // information from before a new plane's effects (CR 704.3: a single event).

        // --- Perform everything simultaneously ---------------------------------
        to_graveyard.sort();
        to_graveyard.dedup();
        to_destroy.retain(|id| !to_graveyard.contains(id));
        to_destroy.sort();
        to_destroy.dedup();

        let any = !losers.is_empty()
            || !to_graveyard.is_empty()
            || !to_destroy.is_empty()
            || !cease.is_empty()
            || !unattach.is_empty()
            || !counter_removals.is_empty()
            || !sacrifice.is_empty()
            || !commander_moves.is_empty();
        if !any {
            start_speeds(self, &speed_starts);
            performed |= crate::variants::variant_sbas(self);
            return crate::kw::state_based_actions_after_moves(self) || performed;
        }

        for id in cease {
            let zone = self.obj(id).zone;
            if let Some(list) = self.zone_list_mut(zone) {
                list.retain(|x| *x != id);
            }
            let o = &mut self.objects[id.0 as usize];
            o.ceased_in = o.zone.kind();
            o.zone = Zone::Nowhere;
            self.dirty = true;
        }
        // What replacement effects leave for after the check's events ("instead draw that
        // many cards") waits until all of them have happened (CR 121.7, 615.5, 704.3).
        self.batch_hold += 1;
        let mut moves: Vec<MoveEv> = Vec::new();
        for id in &to_graveyard {
            let owner = self.obj(*id).owner;
            moves.push(MoveEv {
                obj: *id,
                to: Zone::Graveyard(owner),
                pos: LibraryPosition::Top,
                cause: MoveCause::StateBased,
                by: None,
                etb: EtbInfo::default(),
                source: None,
            });
        }
        // What replacement effects do instead of destroying a permanent (regenerating it, CR
        // 701.19; destroying an Aura with umbra armor) happens with the check's zone changes,
        // after them, so the permanents leaving keep their last known information from before
        // (CR 704.3).
        let mut instead: Vec<ReplEvent> = Vec::new();
        // CR 614.4: the static replacement effects that exist as the check's events are
        // proposed apply to all of them (umbra armor's "destroy this Aura instead" for one
        // destruction doesn't take the Aura's effects from the others, nor does Lich's
        // Mirror's shuffle for a loss of the game take Leyline of the Void's from the
        // creatures dying in the same check), as in `move_objects`.
        let replaced_first = !to_destroy.is_empty() || !losers.is_empty();
        let events =
            to_destroy.len() + moves.len() + sacrifice.len() + commander_moves.len() + losers.len();
        let prev_batch_statics = replaced_first.then(|| self.open_batch_statics(events > 1));
        let outer_regenerated = self.zones.regenerated_instead.replace(Vec::new());
        let prev_waiting = self.zones.instead_waiting.replace(Vec::new());
        // (The replacement log: the destructions and the losses of the game are a batch,
        // the check's moves follow.)
        let log = if replaced_first {
            crate::replace_log::batch_begin()
        } else {
            None
        };
        // CR 616.1: the players choose among replacement effects in APNAP order. (The
        // permanents are moved in the order found.)
        let mut in_apnap_order = to_destroy.clone();
        self.sort_by_affected_controller(&mut in_apnap_order, |id| *id);
        let destroyed_from = moves.len();
        for id in &in_apnap_order {
            // Lethal damage destroys it: no spell or ability does (CR 701.8b, 704.5g–h).
            for e in self.replace(ReplEvent::Destroy {
                obj: *id,
                source: None,
                by: None,
            }) {
                match e {
                    ReplEvent::Destroy { obj, .. } => {
                        let owner = self.obj(obj).owner;
                        moves.push(MoveEv {
                            obj,
                            to: Zone::Graveyard(owner),
                            pos: LibraryPosition::Top,
                            cause: MoveCause::Destroy,
                            by: None,
                            etb: EtbInfo::default(),
                            source: None,
                        });
                    }
                    other => instead.push(other),
                }
            }
        }
        moves[destroyed_from..].sort_by_key(|m| to_destroy.iter().position(|o| *o == m.obj));
        let regenerated = std::mem::replace(&mut self.zones.regenerated_instead, outer_regenerated)
            .unwrap_or_default();
        let waiting =
            std::mem::replace(&mut self.zones.instead_waiting, prev_waiting).unwrap_or_default();
        if !(waiting.is_empty() && instead.is_empty()) {
            self.keep_before();
        }
        for id in &sacrifice {
            let owner = self.obj(*id).owner;
            let ctl = self.obj(*id).controller;
            moves.push(MoveEv {
                obj: *id,
                to: Zone::Graveyard(owner),
                pos: LibraryPosition::Top,
                cause: MoveCause::Sacrifice,
                by: Some(ctl),
                etb: EtbInfo::default(),
                source: None,
            });
        }
        // Their owners decide in APNAP order (CR 101.4).
        let apnap = self.apnap();
        commander_moves.sort_by_key(|id| {
            let owner = self.obj(*id).owner;
            apnap.iter().position(|q| *q == owner).unwrap_or(usize::MAX)
        });
        for id in commander_moves {
            let owner = self.obj(id).owner;
            if self.ask_yes_no(
                owner,
                Some(id),
                "Move your commander to the command zone?",
                true,
            ) {
                moves.push(MoveEv {
                    obj: id,
                    to: Zone::Command,
                    pos: LibraryPosition::Top,
                    cause: MoveCause::Commander,
                    by: Some(owner),
                    etb: EtbInfo::default(),
                    source: None,
                });
            }
        }
        // CR 704.3, 400.6: the losses of the game are offered to the replacement effects
        // with the game as it is, before the check's other actions move anything ("instead
        // exile this creature"); an object both would move moves as its controller chooses.
        // Those that aren't replaced happen below.
        let mut losses = crate::game_end::Losses::default();
        if !losers.is_empty() {
            let losers: Vec<PlayerId> = losers.into_iter().collect();
            crate::multiplayer::departed::note(self, &losers);
            self.zones.sba_moves = moves.clone();
            self.zones.sba_instead_moves = crate::zones::moved_instead(self, &waiting);
            losses = self.offer_losses(&losers);
            self.zones.sba_moves.clear();
            self.zones.sba_instead_moves.clear();
            // An object the replacement moved instead wasn't destroyed or sacrificed.
            let chosen = std::mem::take(&mut self.zones.sba_moves_chosen);
            let moved_instead = |g: &Game, id: &ObjectId| !g.is_live(*id) && !chosen.contains(id);
            to_destroy.retain(|id| !moved_instead(self, id));
            sacrifice.retain(|id| !moved_instead(self, id));
        }
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        if !moves.is_empty() {
            let sac_ids: Vec<(ObjectId, PlayerId)> = sacrifice
                .iter()
                .map(|id| (*id, self.obj(*id).controller))
                .collect();
            let destroyed: Vec<ObjectId> = to_destroy.clone();
            // An object a replaced loss moved (where the state-based action would have, if
            // its controller chose that, CR 400.6) is a new object: not moved again (CR
            // 400.7).
            let moves: Vec<MoveEv> = moves.into_iter().filter(|m| self.is_live(m.obj)).collect();
            let res = self.move_objects(moves);
            let _ = res;
            for (id, p) in sac_ids {
                self.history.sacrificed.push((p, id));
                self.emit(crate::events::Event::Sacrificed { obj: id, player: p });
            }
            for id in destroyed {
                if !self.is_live(id) {
                    self.emit(crate::events::Event::Destroyed {
                        obj: id,
                        cause: None,
                        by: None,
                    });
                }
            }
        }
        for e in instead {
            self.execute_repl_event(e);
        }
        for id in regenerated {
            if self.is_live(id) {
                self.regenerate_now(id);
            }
        }
        self.do_waiting_instead(waiting);
        if let Some(prev) = prev_batch_statics {
            self.close_batch_statics(prev);
        }
        // (What was left for after the check follows from it, below.)
        let followed =
            losses.leave_instructions() || self.post_replacement_effects.len() > self.rider_floor;
        if !followed {
            crate::replace_log::followup_end(self, log);
        }
        start_speeds(self, &speed_starts);
        crate::variants::variant_sbas(self);
        // Unattaching and removing counters happen at the same time as the zone changes
        // above. They're done afterward so that the last known information of a
        // permanent that left is from before any of these actions (CR 704.8); a
        // permanent that left the battlefield needs neither. So are the keywords' own
        // state-based actions that change other permanents.
        crate::kw::state_based_actions_after_moves(self);
        for id in unattach {
            if self.is_live(id) {
                self.unattach(id);
            }
        }
        for (id, k, n) in counter_removals {
            if self.is_live(id) && self.obj(id).zone == Zone::Battlefield {
                self.remove_counters(Entity::Object(id), &k, n);
            }
        }

        // Players who lose at the same time lose simultaneously (CR 104.4a, 704.3).
        self.perform_losses(&mut losses);
        crate::multiplayer::departed::forget(self);
        // What was attached to the permanents this check moved, to the objects that left
        // the game with a player who lost, or to that player, became unattached as they left
        // (CR 701.3d, 800.4a): in this check, not by a state-based action of the next one.
        crate::attach::detach_orphans(self);
        // What the replacement effects applied to this event left for after it ("When it
        // regenerates this way, ..."), now that it's done (register `rider-order`), even
        // when no zone change ran them: a permanent regenerating alone, or along with one
        // its umbra armor saved, whose Aura's destruction leaves them waiting for this
        // event (`Game::rider_scope`).
        self.batch_hold -= 1;
        if self.result.is_none() {
            self.run_post_replacement_effects();
        }
        // "... instead draw seven cards": the draws come after the check's other actions,
        // the parts of the event that weren't replaced (CR 121.7, 704.3).
        self.finish_losses(losses);
        if followed {
            crate::replace_log::followup_end(self, log);
        }
        self.recompute();
        true
    }

    /// Permanents that entered the battlefield in one simultaneous event have had the
    /// world supertype for the same amount of time (CR 704.5k's tie), and have been attached
    /// for the same amount of time (CR 702.16p's "already attached").
    pub(crate) fn entered_simultaneously(&mut self, ids: &[ObjectId]) {
        let worlds: Vec<ObjectId> = ids
            .iter()
            .copied()
            .filter(|id| self.obj(*id).zone == Zone::Battlefield)
            .filter(|id| self.obj(*id).world_since.is_some())
            .collect();
        if let Some(first) = worlds
            .iter()
            .filter_map(|id| self.obj(*id).world_since)
            .min()
        {
            for id in worlds {
                self.objects[id.0 as usize].world_since = Some(first);
            }
        }
        crate::attach::attached_simultaneously(self, ids);
    }

    /// Whether the object is the source of a triggered ability that has triggered but not
    /// yet left the stack (CR 704.5s, 704.5v).
    pub fn is_source_of_stack_trigger(&self, id: ObjectId) -> bool {
        self.is_source_of_stack_trigger_where(id, |_| true)
    }

    /// Whether the object is the source of a triggered ability matching `which` that has
    /// triggered but not yet left the stack (a Saga's chapter abilities, CR 704.5s).
    pub fn is_source_of_stack_trigger_where(
        &self,
        id: ObjectId,
        which: impl Fn(&Ability) -> bool,
    ) -> bool {
        self.pending_triggers
            .iter()
            .any(|t| t.source == id && which(&t.ability)) || self.stack.iter().any(|s| {
            matches!(
                self.obj(*s).stack.as_deref().map(|x| &x.kind),
                Some(StackKind::Triggered { source, ability }) if *source == id && which(ability)
            )
        })
    }
}

/// CR 704.5aa: the players' speed becomes 1; effects that use it apply anew (CR 611.3a).
fn start_speeds(g: &mut Game, players: &[PlayerId]) {
    for p in players {
        if g.player(*p).speed.is_none() {
            g.players[p.idx()].speed = Some(1);
            g.dirty = true;
        }
    }
}
