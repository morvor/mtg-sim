//! Ending the game (CR 104): winning, losing, and draws — including teams (CR 104.2c,
//! 104.3g, 104.4d, 104.4g), the Emperor variant (CR 104.2d, 104.3i, 104.4h), the limited
//! range of influence option (CR 104.3h, 104.4e, 104.4f) and loops of mandatory actions
//! (CR 104.4b).

use crate::ability::*;
use crate::events::Event;
use crate::game::{Game, GameResult, Variant};
use crate::replacement::ReplEvent;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

/// `Effect::Custom` name of "the game is a draw" (CR 104.4c).
pub const DRAW_EFFECT: &str = "game is a draw";

/// How many times the game state may repeat during a loop of mandatory actions before the
/// loop is recognized (CR 104.4b).
const LOOP_REPEATS: u32 = 3;

/// Priority passes in a row before repeated game states are looked for.
const LOOP_MIN_LEN: u32 = 8;

/// Game-ending bookkeeping.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EndState {
    /// Players for whom the game was a draw (CR 104.4e, 104.4f); they left the game.
    pub drew: BTreeSet<PlayerId>,
    /// Fingerprints of the game states seen at priority during the current stretch of
    /// mandatory actions (CR 104.4b), with how often each was seen.
    #[serde(skip)]
    pub loop_states: BTreeMap<u64, u32>,
    /// Objects (by controller) involved in the current stretch of mandatory actions.
    #[serde(skip)]
    pub loop_controllers: BTreeSet<PlayerId>,
    /// `actions_taken - forced_asks` as a player passed priority last (plus the decisions
    /// since that keep the stretch going), to notice other decisions.
    #[serde(skip)]
    pub loop_mark: u64,
    /// Priority passes in the current stretch of mandatory actions.
    #[serde(skip)]
    pub loop_len: u32,
    /// Decisions asked that had only one possible answer (a target or object choice with
    /// exactly as many candidates as must be chosen): not optional actions, so they don't
    /// interrupt a loop of mandatory actions (CR 104.4b).
    #[serde(skip)]
    pub forced_asks: u64,
    /// The instructions replacement and prevention effects left for after events that are
    /// being performed, to notice when they loop (CR 104.4b, 733.3).
    #[serde(skip)]
    pub followups: crate::followup_loops::FollowupLoop,
    /// A restart of the game requested by a resolving effect (CR 104.6, 728).
    #[serde(skip)]
    pub restart: Option<crate::restart::RestartRequest>,
    /// Players who lost while several players are losing at the same time (CR 104.4a):
    /// they leave the game together once all of them have lost (CR 800.4a).
    #[serde(default)]
    pub leaving: Vec<PlayerId>,
    /// Players who had left before this game began: a game restarted, or a subgame started,
    /// after they left (CR 728.1, 730.1). They never played it, so they haven't lost it.
    #[serde(default)]
    pub never_played: BTreeSet<PlayerId>,
    /// While what's done instead of parts of an event is done: the players who lose the game
    /// in it, once all of it is ([`Game::losing_last`]), with the record in the replacement
    /// log of the part they lose instead of.
    #[serde(skip)]
    pub losing_in_event: Option<Vec<(PlayerId, Option<u64>)>>,
}

/// Losses of the game, part of one event, that have been offered to the replacement
/// effects ([`Game::offer_losses`]).
#[derive(Default)]
pub(crate) struct Losses {
    /// Those that weren't replaced, still to happen ([`Game::perform_losses`]).
    events: Vec<ReplEvent>,
    /// What the effects applied to the others left for after the event
    /// ([`Game::finish_losses`]).
    after: Vec<(crate::eval::Ctx, Effect)>,
}

impl Losses {
    /// Whether the effects applied left something for after the event (CR 121.7).
    pub(crate) fn leave_instructions(&self) -> bool {
        !self.after.is_empty()
    }
}

/// The players who have lost the game being played: not those who lost the game it was
/// restarted from, which is another game (CR 728.1; "any player who left the game before it
/// was restarted with Karn's ability won't be involved in the new game", Karn Liberated's
/// ruling), or, in a subgame, the main one.
pub(crate) fn players_who_lost(g: &Game) -> usize {
    let lost = |p: &&crate::game::Player| p.has_lost && !g.end.never_played.contains(&p.id);
    g.players.iter().filter(lost).count()
}

impl Game {
    /// CR 100.1a: a game that begins with only two players.
    pub fn is_two_player(&self) -> bool {
        self.players.len() == 2
    }

    /// CR 100.1b: a game that begins with more than two players.
    pub fn is_multiplayer(&self) -> bool {
        self.players.len() > 2
    }

    /// Whether this is a multiplayer game between teams (CR 102.3): some team has more
    /// than one player.
    pub fn has_teams(&self) -> bool {
        let mut seen = BTreeSet::new();
        self.players.iter().any(|p| !seen.insert(p.team))
    }

    /// Every player on `p`'s team, including `p` and players who have left the game, in
    /// seat order.
    pub fn team_members(&self, p: PlayerId) -> Vec<PlayerId> {
        let team = self.player(p).team;
        self.players
            .iter()
            .filter(|q| q.team == team)
            .map(|q| q.id)
            .collect()
    }

    /// The emperor of `p`'s team in the Emperor variant (CR 809.2): the player seated in
    /// the middle of the team.
    pub fn emperor_of(&self, p: PlayerId) -> Option<PlayerId> {
        if self.config.variant != Variant::Emperor {
            return None;
        }
        let members = self.team_members(p);
        let n = self.players.len();
        // Teams sit together; start from the member whose right neighbor isn't on the team.
        let team = self.player(p).team;
        let first = members
            .iter()
            .copied()
            .find(|q| self.players[(q.idx() + n - 1) % n].team != team)
            .unwrap_or(members[0]);
        let ordered: Vec<PlayerId> = (0..members.len())
            .map(|i| PlayerId(((first.idx() + i) % n) as u8))
            .collect();
        ordered.get((ordered.len().max(1) - 1) / 2).copied()
    }

    /// Whether `p` is an emperor (CR 809.2).
    pub fn is_emperor(&self, p: PlayerId) -> bool {
        self.emperor_of(p) == Some(p)
    }

    /// A player's range of influence (CR 801.2), `None` if unlimited. In the Emperor
    /// variant it's 2 for emperors and 1 for generals unless the game sets one (CR 809.3a);
    /// see [`crate::multiplayer::range::range_of`].
    pub fn range_of_influence(&self, p: PlayerId) -> Option<u32> {
        crate::multiplayer::range::range_of(self, p)
    }

    /// Players still in the game within `p`'s range of influence, including `p`
    /// (CR 801.2, 801.2b).
    pub fn players_in_range(&self, p: PlayerId) -> Vec<PlayerId> {
        self.players_in_game()
            .into_iter()
            .filter(|q| crate::combat::within_range(self, p, *q))
            .collect()
    }

    /// Whether an effect says `p` (or, in Two-Headed Giant, a teammate) can't win the game
    /// (CR 101.2, 810.8a).
    pub fn cant_win_game(&self, p: PlayerId) -> bool {
        self.team_scope(p)
            .into_iter()
            .any(|q| self.player_restricted(q, |r| matches!(r, Restriction::CantWinGame(_))))
    }

    /// Whether an effect says `p` (or, in Two-Headed Giant, a teammate) can't lose the
    /// game (CR 101.2, 810.8a).
    pub fn cant_lose_game(&self, p: PlayerId) -> bool {
        self.team_scope(p).into_iter().any(|q| {
            self.player_restricted(q, |r| matches!(r, Restriction::CantLoseGame(_)))
                || self
                    .player(q)
                    .has_mod(|m| matches!(m, PlayerModification::CantLoseGame))
        })
    }

    /// The players whose "can't win/lose" effects apply to `p`: in Two-Headed Giant, the
    /// whole team (CR 810.8a).
    fn team_scope(&self, p: PlayerId) -> Vec<PlayerId> {
        if self.config.variant == Variant::TwoHeadedGiant {
            self.team_members(p)
        } else {
            vec![p]
        }
    }

    /// A player would lose the game because of a state-based action or an effect
    /// (CR 104.3b–e). Conceding doesn't go through here (CR 104.3a).
    pub fn lose_game(&mut self, p: PlayerId) {
        self.lose_game_simultaneously(&[p]);
    }

    /// In Two-Headed Giant a player losing is their team losing (CR 810.8a), so a
    /// replacement effect on "you would lose the game" controlled by either teammate
    /// applies to it: the event is offered as the loss of the teammate whose replacement
    /// effect applies (the player themselves first).
    fn team_loss_replacer(&mut self, p: PlayerId) -> PlayerId {
        if self.config.variant != Variant::TwoHeadedGiant
            || !self
                .applicable_replacements(&ReplEvent::LoseGame { player: p })
                .is_empty()
        {
            return p;
        }
        for q in self.team_members(p) {
            if q != p
                && self.player(q).in_game()
                && !self
                    .applicable_replacements(&ReplEvent::LoseGame { player: q })
                    .is_empty()
            {
                return q;
            }
        }
        p
    }

    /// Several players would lose the game at the same time (CR 104.4a), in one event: the
    /// losses that aren't replaced happen, then what the replacement effects left for after
    /// it ("instead draw seven cards", CR 121.7).
    pub fn lose_game_simultaneously(&mut self, ps: &[PlayerId]) {
        if let Some(losing) = &mut self.end.losing_in_event {
            let of = crate::replace_log::doing_instead_of();
            losing.extend(ps.iter().map(|p| (*p, of)));
            return;
        }
        // (The replacement log: the losses are a batch, what their replacement effects
        // left for after it follows from it.)
        let log = crate::replace_log::batch_begin();
        let mut losses = self.offer_losses(ps);
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        self.perform_losses(&mut losses);
        self.finish_losses(losses);
        crate::replace_log::followup_end(self, log);
    }

    /// Runs `f`, which does what's done instead of parts of an event (CR 614.6). The players
    /// who lose the game in that ("If you can't, you lose the game.", Nefarious Lich) lose it
    /// together (CR 104.4a) once the rest of it is done, each of them once, however many of
    /// the parts have them lose: as when a check of state-based actions has several reasons
    /// to, "a single Lich's Mirror will replace all of them. You'll do what Lich's Mirror says
    /// just once" (its ruling of 2008-10-01). So whichever part is done first, none finds
    /// what replaces a loss done already (register
    /// `replacing-instructions-run-as-the-effect-applies`): the cards exiled, milled or
    /// sacrificed instead of damage aren't among those Lich's Mirror shuffles.
    pub(crate) fn losing_last<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        if self.end.losing_in_event.is_some() {
            return f(self);
        }
        self.end.losing_in_event = Some(vec![]);
        let r = f(self);
        let losing = self.end.losing_in_event.take().unwrap_or_default();
        if let Some((_, of)) = losing.first() {
            let outer = crate::replace_log::instead_of(*of);
            let ps: Vec<PlayerId> = losing.iter().map(|(p, _)| *p).collect();
            self.lose_game_simultaneously(&ps);
            crate::replace_log::instead_of(outer);
        }
        r
    }

    /// Offers the losses of the game of `ps`, which would happen at the same time, to the
    /// replacement effects (CR 614), in APNAP order (CR 101.4, 616.1). "Can't lose" effects
    /// win (CR 101.2) and, like the static replacement effects, are those that exist as the
    /// losses are proposed (CR 614.4): what replaces one of them ("instead shuffle ... all
    /// permanents you own into your library", Lich's Mirror) doesn't take the others'
    /// Platinum Angel or Mirror from them. In Two-Headed Giant a team loses once, however
    /// many of its players would lose (CR 810.8a): its other players lose with it.
    ///
    /// The losses that aren't replaced happen with the rest of the event they're part of
    /// ([`Game::perform_losses`]): for state-based actions, the whole check (CR 704.3).
    pub(crate) fn offer_losses(&mut self, ps: &[PlayerId]) -> Losses {
        let order = self.apnap();
        let mut losers: Vec<PlayerId> = Vec::new();
        for p in order {
            let same_team = |q: &PlayerId| {
                self.config.variant == Variant::TwoHeadedGiant
                    && self.player(*q).team == self.player(p).team
            };
            if ps.contains(&p)
                && self.result.is_none()
                && self.player(p).in_game()
                && !self.cant_lose_game(p)
                && !losers.iter().any(same_team)
            {
                losers.push(p);
            }
        }
        if losers.is_empty() {
            return Losses::default();
        }
        let queued = self.post_replacement_effects.len();
        self.batch_hold += 1;
        let prev_statics = self.open_batch_statics(losers.len() > 1);
        let mut events = Vec::new();
        for p in losers {
            let player = self.team_loss_replacer(p);
            events.extend(self.replace(ReplEvent::LoseGame { player }));
        }
        self.close_batch_statics(prev_statics);
        self.batch_hold -= 1;
        Losses {
            events,
            after: self.instructions_queued_since(queued),
        }
    }

    /// The losses that weren't replaced happen, at the same time: the result is decided
    /// only once all of these players have lost (CR 104.4a).
    pub(crate) fn perform_losses(&mut self, losses: &mut Losses) {
        let queued = self.post_replacement_effects.len();
        self.batch_hold += 1;
        let outer = self.begin_losing_together();
        for e in std::mem::take(&mut losses.events) {
            self.execute_repl_event(e);
        }
        self.batch_hold -= 1;
        losses.after.extend(self.instructions_queued_since(queued));
        self.end_losing_together(outer);
    }

    /// The players who lose the game from here on until [`Game::end_losing_together`],
    /// which is given what this returns, lose at the same time, in one event: the result is
    /// decided (CR 104.4a), and they leave the game (CR 800.4a), once all of it has
    /// happened. So the game is a draw if Flame Rift would deal 4 damage to each player and
    /// neither can exile that many cards from their graveyard for their Nefarious Lich.
    pub(crate) fn begin_losing_together(&mut self) -> bool {
        std::mem::replace(&mut self.losing_simultaneously, true)
    }

    pub(crate) fn end_losing_together(&mut self, outer: bool) {
        self.losing_simultaneously = outer;
        if !outer {
            self.finish_leaving();
            self.check_game_over();
        }
    }

    /// Does what the replacement effects applied to losses of the game left for after the
    /// event those are part of (CR 121.7: the draws wait for the parts of the event that
    /// weren't replaced, the other players' losses and, for state-based actions, the rest
    /// of the check, CR 704.3), unless the game is over: "you win the game as soon as
    /// everyone else has lost the game" (Stunning Reversal's ruling).
    pub(crate) fn finish_losses(&mut self, losses: Losses) {
        if self.result.is_some() || losses.after.is_empty() {
            return;
        }
        // An event of its own, after the losses' (CR 121.7).
        self.end_event_batch();
        self.post_replacement_effects.extend(losses.after);
        self.run_post_replacement_effects();
    }

    /// Takes the instructions replacement effects left for after an event since there were
    /// `queued` of them.
    fn instructions_queued_since(&mut self, queued: usize) -> Vec<(crate::eval::Ctx, Effect)> {
        let queued = queued.min(self.post_replacement_effects.len());
        self.post_replacement_effects.split_off(queued)
    }

    /// The players who lost at the same time, or for whom the game is a draw at the same time
    /// (CR 104.5), leave the game together (CR 800.4a): their objects leave unless the game
    /// is over, with no other team left to play on (CR 104.2a, 104.4a) —
    /// whatever the seats of the players who leave.
    pub(crate) fn finish_leaving(&mut self) {
        if self.end.leaving.is_empty() {
            return;
        }
        // CR 603.10f: abilities that trigger when a player loses the game look back to before
        // the whole event, so all of it is checked at once, before any of their objects leave.
        self.flush_events();
        let leaving = std::mem::take(&mut self.end.leaving);
        // CR 800.4a, 800.4i: they leave together, so each had what they had before any did.
        crate::multiplayer::departed::note(self, &leaving);
        for p in &leaving {
            self.players[p.idx()].left_game = true;
        }
        let teams: BTreeSet<u8> = self
            .players_in_game()
            .iter()
            .map(|p| self.player(*p).team)
            .collect();
        for p in leaving {
            if teams.len() <= 1 {
                crate::facedown::reveal_all(self, Some(p));
            } else {
                self.after_player_leaves(p);
            }
        }
    }

    /// Players win the game at the same time because of an effect (CR 104.2b). A player who
    /// can't win doesn't (CR 101.2). With the limited range of influence option, each
    /// winner's opponents within their range of influence lose instead (CR 104.3h,
    /// 801.14). Otherwise the winners' teams win and everyone else loses; a player who
    /// would both win and lose at once loses (CR 104.3f).
    pub fn players_win(&mut self, ps: &[PlayerId]) {
        if self.result.is_some() {
            return;
        }
        let winners: Vec<PlayerId> = ps
            .iter()
            .copied()
            .filter(|p| self.player(*p).in_game() && !self.cant_win_game(*p))
            .collect();
        if winners.is_empty() {
            return;
        }
        let limited = winners
            .iter()
            .any(|p| self.range_of_influence(*p).is_some());
        if limited {
            let mut losers: Vec<PlayerId> = Vec::new();
            for &w in &winners {
                for q in self.players_in_range(w) {
                    if self.are_opponents(w, q) && !losers.contains(&q) {
                        losers.push(q);
                    }
                }
            }
            self.lose_game_simultaneously(&losers);
            return;
        }
        let win_teams: BTreeSet<u8> = winners.iter().map(|p| self.player(*p).team).collect();
        // Each winner's opponents lose; a winner who is also an opponent of another winner
        // both wins and loses, so loses (CR 104.3f).
        let losers: Vec<PlayerId> = self
            .players_in_game()
            .into_iter()
            .filter(|q| win_teams.iter().any(|t| *t != self.player(*q).team))
            .collect();
        // (Within losses being gathered to happen together, those go on.)
        let outer = self.begin_losing_together();
        for &q in &losers {
            self.players[q.idx()].has_lost = true;
            self.emit(Event::PlayerLost { player: q });
        }
        self.losing_simultaneously = outer;
        self.check_game_over();
    }

    /// CR 104.2a, 104.2c: the game ends when only one team is left (a team with at least
    /// one player still in the game whose opponents have all left wins; each player on that
    /// team wins, even one who had lost), or when no player is left (a draw, CR 104.4a,
    /// 104.4d). In the Emperor variant a team wins with its emperor (CR 104.2d).
    pub fn decide_game_over(&mut self) {
        if self.result.is_some() {
            return;
        }
        let remaining = self.players_in_game();
        let teams: BTreeSet<u8> = remaining.iter().map(|p| self.player(*p).team).collect();
        if remaining.is_empty() {
            self.result = Some(GameResult::Draw);
        } else if teams.len() == 1 {
            let winners: Vec<PlayerId> = self
                .team_members(remaining[0])
                .into_iter()
                .filter(|p| !self.end.drew.contains(p))
                .collect();
            for p in &winners {
                self.players[p.idx()].has_won = true;
            }
            self.result = Some(GameResult::Win(winners));
        }
    }

    /// Extra losses when a player loses: in the Emperor variant, a team loses the game if
    /// its emperor loses (CR 104.3i, 809.5b).
    pub(crate) fn on_player_lost(&mut self, p: PlayerId) {
        // CR 810.8a, 810.8b: in Two-Headed Giant, players lose only as a team.
        let mates = crate::multiplayer::two_headed::teammates_losing_with(self, p);
        if !mates.is_empty() {
            let was = self.losing_simultaneously;
            self.losing_simultaneously = true;
            for q in mates {
                self.player_loses(q);
            }
            self.losing_simultaneously = was;
        }
        if self.is_emperor(p) {
            let generals: Vec<PlayerId> = self
                .team_members(p)
                .into_iter()
                .filter(|q| *q != p && self.player(*q).in_game())
                .collect();
            let was = self.losing_simultaneously;
            self.losing_simultaneously = true;
            for q in generals {
                self.player_loses(q);
            }
            self.losing_simultaneously = was;
        }
    }

    /// The effect of a spell or ability controlled by `controller` states that the game is
    /// a draw (CR 104.4c). With the limited range of influence option the game is a draw
    /// only for the controller and the players within their range of influence, who leave
    /// the game (CR 104.4e, 801.15).
    pub fn game_is_a_draw(&mut self, controller: PlayerId) {
        if self.result.is_some() {
            return;
        }
        if self.range_of_influence(controller).is_some() && self.is_multiplayer() {
            let ps = self.players_in_range(controller);
            self.draw_for(&ps);
        } else {
            self.draw_game();
        }
    }

    /// The game is a draw for these players (CR 104.4e, 104.4f): they leave the game
    /// (CR 104.5). In the Emperor variant the game is a draw for a team if it's a draw for
    /// its emperor (CR 104.4h). A team for which the game is a draw for all remaining
    /// players has drawn (CR 104.4g).
    pub fn draw_for(&mut self, ps: &[PlayerId]) {
        let mut all: Vec<PlayerId> = Vec::new();
        for &p in ps {
            if !self.player(p).in_game() || all.contains(&p) {
                continue;
            }
            all.push(p);
            if self.is_emperor(p) {
                for q in self.team_members(p) {
                    if self.player(q).in_game() && !all.contains(&q) {
                        all.push(q);
                    }
                }
            }
        }
        // Everyone left: the game is a draw.
        if self.players_in_game().iter().all(|p| all.contains(p)) {
            self.draw_game();
            return;
        }
        crate::multiplayer::departed::note(self, &all);
        for &p in &all {
            self.end.drew.insert(p);
            self.log(|_g| format!("the game is a draw for {p}"));
            self.end.leaving.push(p);
        }
        if !self.losing_simultaneously {
            self.finish_leaving();
            self.check_game_over();
        }
    }

    /// In a tournament, a judge's penalty makes a player lose the game (CR 104.3k). Like
    /// conceding, this isn't stopped by effects that say the player can't lose.
    pub fn game_loss_penalty(&mut self, p: PlayerId) {
        self.log(|_g| format!("{p} receives a game loss penalty"));
        self.player_loses(p);
    }

    /// In a tournament, all players in the game may agree to an intentional draw
    /// (CR 104.4i): each player still in the game is asked, and the game is a draw only if
    /// all of them agree. Returns whether it was.
    pub fn propose_intentional_draw(&mut self) -> bool {
        if self.result.is_some() {
            return false;
        }
        // A decision called for by the tournament rules: a player controlling another
        // player can't make it for them (CR 724.5b).
        for p in self.apnap() {
            let agree = crate::player_control::own_decisions(self, |g| {
                g.ask_yes_no(p, None, "Agree to an intentional draw?", false)
            });
            if !agree {
                return false;
            }
        }
        self.draw_game();
        true
    }

    /// Whether the game was a draw for `p` (CR 104.4).
    pub fn drew_game(&self, p: PlayerId) -> bool {
        self.end.drew.contains(&p) || self.result == Some(GameResult::Draw)
    }

    // ------------------------------------------------------------------
    // Loops of mandatory actions (CR 104.4b, 104.4f)
    // ------------------------------------------------------------------

    /// Called when a player passes priority, whatever else they could do: no player can be
    /// forced to take an action that would end a loop (CR 733.5). If something is on the stack,
    /// and no other decision was made since the last pass, the game is inside a stretch of
    /// mandatory actions. If the game state then repeats, the game has entered a loop of
    /// mandatory actions with no way to stop it: the game is a draw (CR 104.4b) — with the
    /// limited range of influence option, only for the players controlling objects involved in
    /// the loop and those within their ranges of influence (CR 104.4f, 801.16). Returns true if
    /// the loop ended the game for someone.
    pub(crate) fn check_mandatory_loop(&mut self) -> bool {
        // Any other decision since the last pass was an optional action, or the stretch of
        // mandatory actions ended. Decisions with a single possible answer aren't choices.
        let choices = self.choices_asked();
        let interrupted = choices != self.end.loop_mark;
        self.end.loop_mark = choices;
        if interrupted || self.stack.is_empty() {
            self.end_mandatory_stretch();
        }
        if self.stack.is_empty() {
            return false;
        }
        for s in self.stack.clone() {
            let c = self.obj(s).controller;
            self.end.loop_controllers.insert(c);
        }
        // Ordinary stretches of passing are short; only look for repeated states in long
        // ones.
        self.end.loop_len += 1;
        if self.end.loop_len < LOOP_MIN_LEN {
            return false;
        }
        let fp = self.loop_fingerprint();
        let n = self.end.loop_states.entry(fp).or_insert(0);
        *n += 1;
        if *n < LOOP_REPEATS {
            return false;
        }
        self.end.loop_states.clear();
        let involved = std::mem::take(&mut self.end.loop_controllers);
        // (Whoever receives priority next hasn't tried an illegal action.)
        self.turn.illegal_attempts = 0;
        self.loop_is_a_draw(involved);
        true
    }

    /// A player did something other than pass: the stretch of mandatory actions is over
    /// (CR 104.4b).
    pub(crate) fn end_mandatory_stretch(&mut self) {
        self.end.loop_states.clear();
        self.end.loop_controllers.clear();
        self.end.loop_len = 0;
    }

    /// The decisions asked so far, but those with a single possible answer.
    pub(crate) fn choices_asked(&self) -> u64 {
        self.actions_taken - self.end.forced_asks
    }

    /// The decisions asked since there were `before` of them ([`Game::choices_asked`]) were
    /// part of an illegal action, reversed as a whole (CR 734.1): they don't interrupt a
    /// stretch of mandatory actions.
    pub(crate) fn reversed_choices(&mut self, before: u64) {
        let asked = self.choices_asked().saturating_sub(before);
        self.end.loop_mark += asked;
    }

    /// The game entered a loop of mandatory actions in which objects controlled by
    /// `involved` are involved: it's a draw (CR 104.4b) — with the limited range of
    /// influence option, only for those players and those within their ranges of influence
    /// (CR 104.4f, 801.16).
    pub(crate) fn loop_is_a_draw(&mut self, involved: BTreeSet<PlayerId>) {
        self.log(|_g| "a loop of mandatory actions".to_string());
        let limited = involved
            .iter()
            .any(|p| self.range_of_influence(*p).is_some())
            && self.is_multiplayer();
        if limited {
            let mut ps: Vec<PlayerId> = Vec::new();
            for p in involved {
                for q in self.players_in_range(p) {
                    if !ps.contains(&q) {
                        ps.push(q);
                    }
                }
            }
            self.draw_for(&ps);
        } else {
            self.draw_game();
        }
    }

    /// Notes a decision about to be asked: one with a single possible answer (choosing
    /// exactly as many targets or objects as there are candidates) is no optional action
    /// for [`Game::check_mandatory_loop`].
    pub(crate) fn note_forced_decision(&mut self, d: &crate::decision::Decision) {
        if single_answer(d) {
            self.end.forced_asks += 1;
        }
    }

    /// An object as [`Game::loop_fingerprint`] sees it: its characteristics and status,
    /// not its id.
    fn loop_object_key(&self, id: ObjectId) -> String {
        let o = self.obj(id);
        let pt = if o.is_creature() {
            (o.power(), o.toughness())
        } else {
            (0, 0)
        };
        // Its abilities, types and colors: what the continuous effects on it add up to
        // (see the distinct effects in `loop_fingerprint`).
        let mut abilities: Vec<&str> = o.chars.abilities.iter().map(|a| a.text.as_str()).collect();
        abilities.sort_unstable();
        format!(
            "{}|{:?}|{:?}|{:?}|{:?}|{:?}|{}|{}|{}|{:?}|{}|{:?}|{:?}|{:?}",
            o.chars.name,
            abilities,
            o.chars.card_types,
            o.chars.subtypes,
            o.chars.supertypes,
            o.chars.colors,
            o.controller.0,
            o.tapped,
            o.damage,
            o.counters,
            o.face_down,
            pt,
            // Object ids change with every zone change (CR 400.7), so only whether it's
            // attached.
            o.attached_to.is_some(),
            o.stack.as_ref().map(|s| s.x)
        )
    }

    /// A fingerprint of the game state that doesn't depend on object ids (which change with
    /// every zone change, CR 400.7), for recognizing repeated states.
    ///
    /// It depends only on the game, so two runs of one game, or a game and its clone, see
    /// the same states: abilities are described by their text or contents without their
    /// uids, and mana riders without their ids, which come from a counter shared by the
    /// whole process (`next_ability_uid`). An ability or a mana rider created anew each time
    /// around with the same contents leaves the same game state (CR 733.3).
    pub(crate) fn loop_fingerprint(&self) -> u64 {
        crate::ability::without_ability_uids(|| self.loop_fingerprint_inner())
    }

    /// `s` (the debug text of an effect's modifications, or of a mana pool) with the object
    /// ids in it replaced by what those objects are ([`Game::loop_object_key`]) and the
    /// links effects hand out (`link: N` from 0x8000 on, `ability_grants.rs`) renamed in
    /// order of first appearance: an object that changes zones each time around is a new
    /// object (CR 400.7), and abilities gained anew get new links (CR 607.5), yet the game
    /// state is the same (CR 733.3).
    fn loop_canon_ids(&self, s: &str) -> String {
        use std::sync::OnceLock;
        static IDS: OnceLock<regex::Regex> = OnceLock::new();
        let re = IDS.get_or_init(|| {
            regex::Regex::new(r"ObjectId\((\d+)\)|\blink: (\d+)").expect("a valid pattern")
        });
        let mut links: Vec<String> = Vec::new();
        re.replace_all(s, |c: &regex::Captures| {
            if let Some(n) = c.get(1) {
                let key = n
                    .as_str()
                    .parse::<u32>()
                    .ok()
                    .map(ObjectId)
                    .filter(|o| (o.0 as usize) < self.objects.len())
                    .map_or_else(|| "?".to_string(), |o| self.loop_object_key(o));
                return format!("Object[{key}]");
            }
            let n = &c[2];
            if n.parse::<u32>().is_ok_and(|v| v < 0x8000) {
                return c[0].to_string();
            }
            let k = links.iter().position(|l| l == n).unwrap_or_else(|| {
                links.push(n.to_string());
                links.len() - 1
            });
            format!("link: L{k}")
        })
        .into_owned()
    }

    fn loop_fingerprint_inner(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        // Everything that could make a repetition end on its own must be part of the
        // fingerprint (a creature shrinking each time around isn't a loop).
        let obj = |id: ObjectId| self.loop_object_key(id);
        let sorted = |ids: &[ObjectId]| {
            let mut v: Vec<String> = ids.iter().map(|i| obj(*i)).collect();
            v.sort();
            v
        };
        self.turn.number.hash(&mut h);
        format!("{:?}", self.turn.step).hash(&mut h);
        self.turn.priority.map(|p| p.0).hash(&mut h);
        // Effects that pile up each time around. Identical continuous effects count once:
        // an effect created again each time around that only overrides the same earlier
        // effects ("{0}: This creature gains flying" answered by "{0}: Target creature
        // loses flying") returns the game to an earlier state (CR 733.3); what the effects
        // add up to is part of each object's fingerprint.
        // Their sources and the objects they affect are described as objects, not by id:
        // an effect created anew each time around by an object that changed zones
        // (a new object each time, CR 400.7) is the same effect.
        let distinct_effects: std::collections::BTreeSet<String> = self
            .effects
            .iter()
            .map(|e| {
                let affected = match &e.affected {
                    crate::game::Affected::Objects(ids) => format!("{:?}", sorted(ids)),
                    f => format!("{f:?}"),
                };
                let mods = self.loop_canon_ids(&format!("{:?}|{:?}", e.mods, e.layer1));
                format!(
                    "{:?}|{}|{:?}|{}|{}|{}",
                    e.source.map(obj),
                    e.controller.0,
                    e.duration,
                    affected,
                    mods,
                    e.created_turn
                )
            })
            .collect();
        (
            distinct_effects,
            self.rule_effects.len(),
            self.player_effects.len(),
            self.replacements.len(),
            self.delayed_triggers.len(),
            self.history.spells_cast.len(),
        )
            .hash(&mut h);
        for p in &self.players {
            p.life.hash(&mut h);
            p.in_game().hash(&mut h);
            format!("{:?}", p.counters).hash(&mut h);
            let mut pool = p.mana_pool.clone();
            for m in &mut pool.mana {
                if let Some(r) = m.rider.as_mut() {
                    r.id = 0;
                }
            }
            self.loop_canon_ids(&format!("{pool:?}")).hash(&mut h);
            p.library.len().hash(&mut h);
            sorted(&p.hand).hash(&mut h);
            sorted(&p.graveyard).hash(&mut h);
        }
        sorted(&self.battlefield).hash(&mut h);
        sorted(&self.exile).hash(&mut h);
        sorted(&self.command).hash(&mut h);
        // Who is the monarch and who has the initiative (CR 726, 727).
        (self.monarch.map(|p| p.0), self.initiative.map(|p| p.0)).hash(&mut h);
        for s in &self.stack {
            obj(*s).hash(&mut h);
        }
        h.finish()
    }

    /// The settle loop (CR 117.5) couldn't finish: state-based actions and triggered
    /// abilities keep happening with no player ever receiving priority, a loop of
    /// mandatory actions (CR 104.4b).
    pub(crate) fn endless_settle_loop(&mut self) {
        self.log(|_g| "a loop of mandatory state-based actions".to_string());
        self.draw_game();
    }
}

/// Runs a named custom effect from this module, if it is one. Returns true if handled.
pub fn custom_effect(g: &mut Game, name: &str, ctx: &crate::eval::Ctx) -> bool {
    if name == DRAW_EFFECT {
        g.game_is_a_draw(ctx.controller);
        return true;
    }
    false
}

/// Called as a decision is asked for: a choice the rules demand of a player — the targets
/// of an ability that has to have targets, the order of simultaneous triggered abilities
/// — is part of the mandatory actions around it, so it doesn't interrupt a stretch of
/// them (CR 104.4b, 733.5: no player can be forced to end a loop, and choosing what the
/// looping objects call for doesn't end it), as long as its options can't make a
/// difference: a fixed number of targets among candidates that are alike, the order of
/// identical triggered abilities. Choosing between different targets or triggers could be
/// the way to stop the loop (CR 104.4b: "with no way to stop"; CR 733.5 lets a player be
/// made to take an action an object involved in the loop calls for), so like any other
/// decision it interrupts the stretch.
pub(crate) fn note_decision(g: &mut Game, d: &crate::decision::Decision) {
    use crate::decision::Decision;
    // `loop_mark` counts the decisions other than those with a single possible answer
    // (see `check_mandatory_loop`); those are left out of the count already.
    if g.end.loop_mark != g.actions_taken - g.end.forced_asks || single_answer(d) {
        return;
    }
    let required = match d {
        Decision::ChooseTargets {
            candidates,
            min,
            max,
            ..
        } => *min >= 1 && min == max && alike(g, candidates),
        Decision::Order { items, .. } => items.iter().all(|i| *i == items[0]),
        _ => false,
    };
    if required {
        g.end.loop_mark += 1;
    }
}

/// Whether `candidates` are objects in one zone that the loop detection can't tell apart
/// (the same characteristics and status, `Game::loop_object_key`) and that hold the same
/// cards (the objects linked to them, CR 607, such as the cards exiled with them):
/// whichever of them is chosen, the game state is the same, and so is what comes back
/// when it leaves.
fn alike(g: &Game, candidates: &[Entity]) -> bool {
    let key = |e: &Entity| {
        e.object().map(|o| {
            let obj = g.obj(o);
            let mut held: Vec<String> = obj
                .linked
                .values()
                .flatten()
                .filter(|l| g.is_live(**l))
                .map(|l| g.loop_object_key(*l))
                .collect();
            held.sort();
            (obj.zone, g.loop_object_key(o), held)
        })
    };
    match candidates.split_first() {
        Some((first, rest)) => {
            let k = key(first);
            k.is_some() && rest.iter().all(|e| key(e) == k)
        }
        None => false,
    }
}

/// A decision with a single possible answer: choosing exactly as many targets or objects
/// as there are candidates.
fn single_answer(d: &crate::decision::Decision) -> bool {
    use crate::decision::Decision;
    match d {
        Decision::ChooseTargets {
            candidates,
            min,
            max,
            ..
        }
        | Decision::ChooseEntities {
            candidates,
            min,
            max,
            ..
        } => *min == *max && candidates.len() == *min as usize,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use crate::testing::*;

    /// The loop watch's fingerprint sees the command zone, the monarch and the initiative
    /// (CR 733.3: a loop is a repetition of the same game state; a dungeon's progress, a
    /// command-zone object or who is the monarch can make a repetition end).
    #[test]
    fn the_loop_fingerprint_sees_the_command_zone_the_monarch_and_the_initiative() {
        let mut t = TestGame::new(2);
        let base = t.g.loop_fingerprint();
        t.g.monarch = Some(P1);
        let monarch = t.g.loop_fingerprint();
        assert_ne!(base, monarch);
        t.g.initiative = Some(P0);
        let initiative = t.g.loop_fingerprint();
        assert_ne!(monarch, initiative);
        t.command(P0, "Grizzly Bears");
        assert_ne!(initiative, t.g.loop_fingerprint());
    }

    /// An effect naming an object in its modifications, created anew each time around with
    /// a new object (CR 400.7) that is the same as the last one's, leaves the same game
    /// state (CR 733.3): the loop watch describes the objects an effect names, not their
    /// ids, and renames the links effects hand out (CR 607.5).
    #[test]
    fn the_loop_fingerprint_names_the_objects_in_an_effect_by_what_they_are() {
        mtg_data::cr!("733.3", "400.7", "607.5");
        use crate::ability::{Duration, Filter, Modification};
        use crate::game::{Affected, ContinuousEffect};
        let mut t = TestGame::new(2);
        let a = t.battlefield(P0, "Grizzly Bears");
        let b = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let effect = |o: crate::types::ObjectId, link: u16| ContinuousEffect {
            id: 1,
            source: None,
            controller: P0,
            timestamp: 1,
            duration: Duration::EndOfTurn,
            affected: Affected::Objects(vec![]),
            mods: vec![
                Modification::AddKeywordsOf {
                    kinds: vec![],
                    from: Filter::Objects(vec![o]),
                },
                // An ability the effect gives, with the link it handed out.
                Modification::AddAbility(crate::ability::AbilityDef::with_link(
                    crate::ability::AbilityKind::Unsupported("gained".into()),
                    "gained",
                    link,
                )),
            ],
            layer1: None,
            created_turn: 1,
        };
        let with = |t: &mut TestGame, e: ContinuousEffect| {
            t.g.effects.push(e);
            let fp = t.g.loop_fingerprint();
            t.g.effects.pop();
            fp
        };
        let fa = with(&mut t, effect(a, 0));
        assert_eq!(fa, with(&mut t, effect(b, 0)));
        assert_ne!(fa, with(&mut t, effect(giant, 0)));
        // Links from 0x8000 on are renamed in order of appearance; a card's own aren't.
        assert_eq!(
            with(&mut t, effect(a, 0xC001)),
            with(&mut t, effect(a, 0xC008))
        );
        assert_ne!(with(&mut t, effect(a, 5)), with(&mut t, effect(a, 6)));
    }
}
