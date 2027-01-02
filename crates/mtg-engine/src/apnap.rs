//! Choices several players make at the same time (CR 101.4, "APNAP order"): the active
//! player chooses first, then each nonactive player in turn order, then the actions happen
//! simultaneously. Each player knows the choices made before theirs (CR 101.4b), except
//! that cards chosen in a hidden zone stay face down (CR 101.4a) — agents can read the
//! choices made so far from [`Game::known_apnap_choices`] while deciding.

use crate::ability::LibraryPosition;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::*;
use serde::{Deserialize, Serialize};

/// A choice a player made as part of simultaneous choices (CR 101.4).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ApnapChoice {
    pub player: PlayerId,
    /// What was chosen.
    pub chosen: Vec<ObjectId>,
    /// Chosen in a hidden zone (a hand or library): the cards stay face down as they're
    /// chosen (CR 101.4a).
    pub hidden: bool,
}

impl Game {
    /// Puts entities into an order that depends on turn order, not on seats: players in
    /// APNAP order (CR 101.4), then objects grouped by their owners in APNAP order, each
    /// owner's in the order they were created. Used before choosing among them at random,
    /// so the chances don't depend on where players sit.
    pub fn sort_apnap(&self, v: &mut [Entity]) {
        let order = self.player_ids_apnap();
        let rank = |p: PlayerId| order.iter().position(|q| *q == p).unwrap_or(order.len());
        v.sort_by_key(|e| match e {
            Entity::Player(p) => (0, rank(*p), 0),
            Entity::Object(o) => (1, rank(self.obj(*o).owner), o.0),
        });
    }

    /// Objects in the order of [`Game::sort_apnap`].
    pub fn sort_objects_apnap(&self, v: &mut [ObjectId]) {
        let order = self.player_ids_apnap();
        let rank = |p: PlayerId| order.iter().position(|q| *q == p).unwrap_or(order.len());
        v.sort_by_key(|o| (rank(self.obj(*o).owner), o.0));
    }

    /// Every player, in turn order from the active player (players who left included).
    fn player_ids_apnap(&self) -> Vec<PlayerId> {
        let n = self.players.len();
        (0..n)
            .map(|i| self.seat_in_turn_order(self.turn.active, i))
            .collect()
    }

    /// Makes simultaneous choices in APNAP order (CR 101.4): each request is one player's
    /// choice; `choose` makes it and returns any further choices it causes. The next
    /// choice is always the outstanding one of the player earliest in APNAP order, so if a
    /// nonactive player's choice makes the active player (or a nonactive player earlier in
    /// turn order) have to choose, APNAP order restarts for all outstanding choices
    /// (CR 101.4d). Requests of the same player keep their order.
    pub fn apnap_round<T>(
        &mut self,
        requests: Vec<(PlayerId, T)>,
        mut choose: impl FnMut(&mut Game, PlayerId, T) -> Vec<(PlayerId, T)>,
    ) {
        let order = self.pregame_order_or_apnap();
        let pos = |p: PlayerId| order.iter().position(|x| *x == p).unwrap_or(usize::MAX);
        let mut outstanding: Vec<(PlayerId, T)> = requests;
        while !outstanding.is_empty() {
            let i = (0..outstanding.len())
                .min_by_key(|i| (pos(outstanding[*i].0), *i))
                .unwrap_or(0);
            let (p, data) = outstanding.remove(i);
            let more = choose(self, p, data);
            outstanding.extend(more);
        }
    }

    /// APNAP order for simultaneous choices: with shared team turns the active team's
    /// players first, then each other team in turn order (CR 805.6).
    pub(crate) fn pregame_order_or_apnap(&self) -> Vec<PlayerId> {
        let mut order = self.pregame_order();
        // Players who have left the game make no choices, but keep them last so a request
        // for them is still handled.
        for p in self.player_ids() {
            if !order.contains(&p) {
                order.push(p);
            }
        }
        order
    }

    /// Records a player's choice among simultaneous choices, for players choosing later
    /// (CR 101.4b). A round of choices starts at `apnap_choices.len()`.
    pub fn record_apnap_choice(&mut self, player: PlayerId, chosen: Vec<ObjectId>) {
        let hidden = chosen
            .iter()
            .any(|o| matches!(self.obj(*o).zone, Zone::Hand(_) | Zone::Library(_)));
        self.apnap_choices.push(ApnapChoice {
            player,
            chosen,
            hidden,
        });
    }

    /// Ends a round of simultaneous choices once the actions have happened.
    pub fn end_apnap_choices(&mut self, from: usize) {
        self.apnap_choices.truncate(from);
    }

    /// The choices made so far in the current round of simultaneous choices, as `viewer`
    /// knows them: public choices are known (CR 101.4b); a card another player chose in a
    /// hidden zone remains face down, so only the fact that they chose is known
    /// (CR 101.4a).
    pub fn known_apnap_choices(&self, viewer: PlayerId) -> Vec<(PlayerId, Option<Vec<ObjectId>>)> {
        self.apnap_choices
            .iter()
            .map(|c| {
                let visible = !c.hidden || c.player == viewer;
                (c.player, visible.then(|| c.chosen.clone()))
            })
            .collect()
    }

    /// Sacrifices several permanents at the same time (CR 101.4, 701.21a): they leave the
    /// battlefield in one simultaneous event, so leaves-the-battlefield abilities of each
    /// see the others (CR 603.10a). Returns (sacrificed object, new object) pairs.
    pub fn sacrifice_simultaneously(
        &mut self,
        what: &[(ObjectId, PlayerId)],
    ) -> Vec<(ObjectId, ObjectId)> {
        let (ok, moves) = self.sacrifice_moves(what);
        if let Some(r) = crate::entry_actions::sacrificed(self, &ok) {
            return r;
        }
        let res = self.move_objects(moves);
        self.note_sacrificed(&ok);
        ok.iter()
            .zip(res)
            .filter_map(|((o, _), new)| new.map(|n| (*o, n)))
            .collect()
    }

    /// Those of the permanents `what` that the players can sacrifice, and the moves that
    /// sacrifice them.
    pub(crate) fn sacrifice_moves(
        &mut self,
        what: &[(ObjectId, PlayerId)],
    ) -> (Vec<(ObjectId, PlayerId)>, Vec<MoveEv>) {
        if self.dirty {
            self.recompute();
        }
        // A phased-out permanent can't be sacrificed (CR 702.26b): "sacrifice it" names it
        // in vain, and nothing records a sacrifice.
        let ok: Vec<(ObjectId, PlayerId)> = what
            .iter()
            .copied()
            .filter(|(o, by)| {
                self.is_live(*o)
                    && self.obj(*o).zone == Zone::Battlefield
                    && !crate::kw::phasing::is_phased_out(self, *o)
                    && self.obj(*o).controller == *by
                    && !self.cant_be_sacrificed(*o)
            })
            .collect();
        let moves: Vec<MoveEv> = ok
            .iter()
            .map(|(o, by)| MoveEv {
                obj: *o,
                to: Zone::Graveyard(self.obj(*o).owner),
                pos: LibraryPosition::Top,
                cause: MoveCause::Sacrifice,
                by: Some(*by),
                etb: EtbInfo::default(),
                source: None,
            })
            .collect();
        (ok, moves)
    }

    /// Records that the players sacrificed these permanents.
    pub(crate) fn note_sacrificed(&mut self, what: &[(ObjectId, PlayerId)]) {
        for (o, by) in what {
            self.history.sacrificed.push((*by, *o));
            self.emit(Event::Sacrificed {
                obj: *o,
                player: *by,
            });
        }
    }
}

/// The permanents the players kept with the latest
/// [`crate::ability::Effect::KeepAndSacrificeRest`] ("each player puts a vow counter on a
/// creature they control and sacrifices the rest": the creatures that get the counters).
pub const KEPT: crate::ability::Var = crate::ability::vars::USER + 41024;

/// The player who makes each player's choices of the next
/// [`crate::ability::Effect::KeepAndSacrificeRest`] ("you choose the permanents for each
/// player instead", Mythos of Snapdax), if not each player for themselves.
pub const KEEP_CHOOSER: crate::ability::Var = crate::ability::vars::USER + 41025;

/// Executes [`crate::ability::Effect::KeepAndSacrificeRest`] (CR 101.4, 101.4c).
pub fn keep_and_sacrifice_rest(
    g: &mut Game,
    who: &crate::ability::PlayerRef,
    among: &crate::ability::Filter,
    keep: &[crate::ability::Filter],
    up_to: bool,
    counter: Option<&str>,
    ctx: &mut crate::eval::Ctx,
) {
    let players = g.eval_players(who, ctx);
    let round = g.apnap_choices.len();
    let mut sacrifice: Vec<(ObjectId, PlayerId)> = Vec::new();
    let mut all_kept: Vec<(ObjectId, PlayerId)> = Vec::new();
    let requests = players.into_iter().map(|p| (p, ())).collect();
    let rctx: &crate::eval::Ctx = ctx;
    g.apnap_round(requests, |g, p, ()| {
        let ctx = rctx;
        let mut pctx = ctx.clone();
        pctx.iter_player = Some(p);
        let mine: Vec<ObjectId> = g
            .battlefield
            .clone()
            .into_iter()
            .filter(|o| g.obj(*o).controller == p && g.matches(*o, among, &pctx))
            .collect();
        // CR 101.4c: the choices are made in the order specified. A permanent with more
        // than one of the listed types may be chosen for each of them.
        let mut kept: Vec<ObjectId> = Vec::new();
        let mut picked_for: Vec<Option<ObjectId>> = Vec::new();
        for (i, f) in keep.iter().enumerate() {
            // The same description again ("three lands") is another permanent.
            let again: Vec<ObjectId> = keep[..i]
                .iter()
                .zip(&picked_for)
                .filter(|(g2, _)| format!("{g2:?}") == format!("{f:?}"))
                .filter_map(|(_, o)| *o)
                .collect();
            let cands: Vec<ObjectId> = mine
                .iter()
                .copied()
                .filter(|o| g.matches(*o, f, &pctx) && !again.contains(o))
                // Only one that can have the counter can be chosen for it (register
                // `counter-choice-excludes-what-cant-have-them`).
                .filter(|o| {
                    counter.is_none_or(|k| !crate::counter_rules::counters_prevented(g, *o, k))
                })
                .collect();
            let min = if up_to { 0 } else { 1 };
            // "You choose the permanents for each player": your choices must still be
            // legal (Mythos of Snapdax rulings).
            let chooser = ctx
                .vars
                .get(&KEEP_CHOOSER)
                .and_then(|v| v.iter().find_map(|e| e.player()))
                .unwrap_or(p);
            let pick = g.ask_objects(
                chooser,
                ctx.source,
                "Choose a permanent to keep",
                cands,
                min,
                1,
            );
            picked_for.push(pick.first().copied());
            for o in pick {
                if !kept.contains(&o) {
                    kept.push(o);
                }
            }
        }
        g.record_apnap_choice(p, kept.clone());
        all_kept.extend(kept.iter().map(|o| (*o, p)));
        sacrifice.extend(
            mine.into_iter()
                .filter(|o| !kept.contains(o))
                .map(|o| (o, p)),
        );
        vec![]
    });
    // The counters come first, at the same time for all the players, each of whom puts
    // their own (CR 608.2e, 122.6): a permanent among "the rest" still affects them
    // (Vorinclex, Monstrous Raider), and its abilities trigger (CR 603.2).
    if let Some(kind) = counter {
        for (o, p) in &all_kept {
            let how = crate::event_causes::CounterPut::by_player(*p, ctx);
            g.put_counters(Entity::Object(*o), kind, 1, how);
        }
        g.sequential_step();
        if g.dirty {
            g.recompute();
        }
    }
    // What makes them sacrifice (CR 701.21; see `rule_statics::sacrifice_causes`).
    let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
    sacrifice.retain(|(o, _)| !g.sacrifice_forbidden(*o, cause.as_ref()));
    let res = g.sacrifice_simultaneously(&sacrifice);
    g.end_apnap_choices(round);
    ctx.set_var(
        KEPT,
        all_kept
            .into_iter()
            .map(|(o, _)| Entity::Object(o))
            .collect(),
    );
    ctx.set_prev_value(res.len() as i64);
    ctx.prev_happened = !res.is_empty();
}
