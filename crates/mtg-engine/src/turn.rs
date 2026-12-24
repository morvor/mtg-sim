//! Turn structure (CR 500–514), priority (CR 117), and the main game loop.

use crate::ability::*;
use crate::decision::Action;
use crate::events::Event;
use crate::game::*;
use crate::object::Zone;
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Steps of a turn (main phases are treated as steps without substeps).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Step {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    /// The first-strike combat damage step (CR 510.4).
    FirstStrikeDamage,
    CombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Phase {
    Beginning,
    PrecombatMain,
    Combat,
    PostcombatMain,
    Ending,
}

impl Step {
    pub fn phase(self) -> Phase {
        match self {
            Step::Untap | Step::Upkeep | Step::Draw => Phase::Beginning,
            Step::PrecombatMain => Phase::PrecombatMain,
            Step::BeginningOfCombat
            | Step::DeclareAttackers
            | Step::DeclareBlockers
            | Step::FirstStrikeDamage
            | Step::CombatDamage
            | Step::EndOfCombat => Phase::Combat,
            Step::PostcombatMain => Phase::PostcombatMain,
            Step::End | Step::Cleanup => Phase::Ending,
        }
    }
    pub fn is_main(self) -> bool {
        matches!(self, Step::PrecombatMain | Step::PostcombatMain)
    }
    pub fn is_combat(self) -> bool {
        self.phase() == Phase::Combat
    }
    pub fn trigger_step(self) -> TriggerStep {
        match self {
            Step::Untap => TriggerStep::Untap,
            Step::Upkeep => TriggerStep::Upkeep,
            Step::Draw => TriggerStep::Draw,
            Step::PrecombatMain => TriggerStep::PrecombatMain,
            Step::BeginningOfCombat => TriggerStep::BeginningOfCombat,
            Step::DeclareAttackers => TriggerStep::DeclareAttackers,
            Step::DeclareBlockers => TriggerStep::DeclareBlockers,
            Step::FirstStrikeDamage | Step::CombatDamage => TriggerStep::CombatDamage,
            Step::EndOfCombat => TriggerStep::EndOfCombat,
            Step::PostcombatMain => TriggerStep::PostcombatMain,
            Step::End => TriggerStep::End,
            Step::Cleanup => TriggerStep::Cleanup,
        }
    }
}

/// The step a [`TriggerStep`] names, for adding steps to a turn. An added main phase is
/// a postcombat main phase (CR 505.1a).
fn step_of(ts: TriggerStep) -> Option<Step> {
    Some(match ts {
        TriggerStep::Untap => Step::Untap,
        TriggerStep::Upkeep => Step::Upkeep,
        TriggerStep::Draw => Step::Draw,
        TriggerStep::PrecombatMain | TriggerStep::PostcombatMain => Step::PostcombatMain,
        TriggerStep::BeginningOfCombat => Step::BeginningOfCombat,
        TriggerStep::DeclareAttackers => Step::DeclareAttackers,
        TriggerStep::DeclareBlockers => Step::DeclareBlockers,
        TriggerStep::CombatDamage => Step::CombatDamage,
        TriggerStep::EndOfCombat => Step::EndOfCombat,
        TriggerStep::End => Step::End,
        TriggerStep::Cleanup => Step::Cleanup,
    })
}

/// Illegal actions in a row after which a player with priority is considered to pass
/// (a safeguard against agents that keep proposing illegal actions).
const MAX_ILLEGAL_ATTEMPTS: u32 = 3;

/// Where we are within the current step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stage {
    /// The step is about to begin (turn-based actions pending).
    Begin,
    /// Players are receiving priority.
    Priority,
    /// The step is ending.
    End,
    /// The game hasn't started.
    PreGame,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TurnState {
    pub number: u32,
    pub active: PlayerId,
    pub step: Step,
    pub stage: Stage,
    /// Remaining steps of this turn after the current one.
    pub schedule: Vec<Step>,
    pub priority: Option<PlayerId>,
    /// Consecutive passes with no action in between.
    pub passes: u32,
    pub main_phases: u32,
    pub combat_phases: u32,
    /// The starting player of the game.
    pub starting_player: PlayerId,
    /// Cleanup step granted priority (so another cleanup step follows, CR 514.3a).
    pub cleanup_priority: bool,
    /// Whether this is an extra turn.
    pub extra: bool,
    /// Upkeep steps seen this turn (CR 503.2).
    pub upkeeps: u32,
    /// The player whose turn it was last turn.
    pub previous_active: Option<PlayerId>,
    /// Steps that have begun this turn, in order (for combat timing windows, CR 506.8).
    #[serde(default)]
    pub step_log: Vec<Step>,
    /// (attacking player, attacked player) pairs for creatures declared as attackers this
    /// turn (CR 508.6: "has attacked [a player]").
    #[serde(default)]
    pub attacked_players: Vec<(PlayerId, PlayerId)>,
    /// Illegal actions the player with priority attempted in a row (CR 734.2).
    #[serde(default)]
    pub illegal_attempts: u32,
    /// The active player of the most recent turn that wasn't an extra turn: turn order
    /// resumes from that turn once the extra turns added after it are taken (CR 500.7).
    #[serde(default)]
    pub normal_active: Option<PlayerId>,
    /// Whether the draw step that the starting player skips in their first turn (CR
    /// 103.8a–b) has been skipped this turn: a draw step added later in that turn happens
    /// (register `first-turn-skips-one-draw-step`).
    #[serde(default)]
    pub first_draw_skipped: bool,
}

impl TurnState {
    pub fn new(active: PlayerId) -> TurnState {
        TurnState {
            number: 0,
            active,
            step: Step::Untap,
            stage: Stage::PreGame,
            schedule: vec![],
            priority: None,
            passes: 0,
            main_phases: 0,
            combat_phases: 0,
            starting_player: active,
            cleanup_priority: false,
            extra: false,
            upkeeps: 0,
            previous_active: None,
            step_log: vec![],
            attacked_players: vec![],
            illegal_attempts: 0,
            normal_active: None,
            first_draw_skipped: false,
        }
    }

    /// The player whose turn the next turn in the normal turn order follows: the active
    /// player, or after an extra turn, the active player of the turn the extra turns were
    /// added after (CR 500.7).
    pub fn turn_order_position(&self) -> PlayerId {
        if self.extra {
            self.normal_active.unwrap_or(self.active)
        } else {
            self.active
        }
    }

    pub fn default_schedule() -> Vec<Step> {
        vec![
            Step::Upkeep,
            Step::Draw,
            Step::PrecombatMain,
            Step::BeginningOfCombat,
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::CombatDamage,
            Step::EndOfCombat,
            Step::PostcombatMain,
            Step::End,
            Step::Cleanup,
        ]
    }
}

impl Game {
    // ------------------------------------------------------------------
    // Starting the game (CR 103)
    // ------------------------------------------------------------------

    /// Shuffles libraries, determines the starting player, draws opening hands, runs
    /// mulligans, and begins the first turn.
    pub fn start(&mut self) {
        let starting = self.pregame();
        // CR 103.8: the starting player takes their first turn.
        self.begin_turn(starting, false);
    }

    /// The procedure before the first turn (CR 103.1–103.7). Returns the starting player.
    pub fn pregame(&mut self) -> PlayerId {
        // CR 103.1: determine the starting player. While starting the game, the starting
        // player is considered the active player (CR 101.4e).
        let starting = crate::start::choose_starting_player(self);
        self.turn.starting_player = starting;
        self.turn.active = starting;
        // CR 103.2: sideboards, companions, commanders, sticker sheets and conspiracies;
        // then effects that make a player the starting player (CR 103.1c).
        crate::start::additional_steps(self);
        let starting = self.turn.starting_player;
        // CR 607.2n: actions taken before shuffling decks to start the game.
        crate::opening_hand::before_shuffle_actions(self);
        // CR 103.3: each player shuffles their deck, which becomes their library.
        for p in self.player_ids() {
            self.shuffle_library(p);
        }
        // CR 103.3a: supplementary planar decks are shuffled too.
        crate::planechase::shuffle_planar_decks(self);
        // CR 718.2, 103.3a: and Attraction decks.
        crate::attraction_cards::shuffle_attraction_decks(self);
        // And scheme decks.
        crate::variants::shuffle_scheme_decks(self);
        // CR 613.7i, 613.7j: vanguard and conspiracy card timestamps.
        crate::variants::begin_game(self);
        // CR 103.4, 119.1: each player's life total becomes their starting life total
        // (vanguard life modifiers are known now, CR 902.4).
        crate::life_totals::set_starting_life_totals(self);
        // CR 407.2: when playing for ante, each player antes a random card before any
        // cards are drawn.
        crate::ante::ante_at_start(self);
        crate::library::stack_starting_libraries(self);
        // CR 103.5: draw opening hands, then mulligans.
        for p in self.apnap() {
            for _ in 0..self.starting_hand_size(p) {
                self.draw_card_raw(p);
            }
        }
        if !self.config.skip_mulligans {
            crate::mulligan::run_mulligans(self);
        }
        // CR 103.6: actions with cards from opening hands.
        crate::opening_hand::opening_hand_actions(self);
        // CR 103.7, 901.5: the starting plane.
        crate::planechase::set_starting_plane(self);
        self.events.clear();
        // An opening-hand action may have made another player the starting player.
        if self.turn.starting_player != starting {
            return self.turn.starting_player;
        }
        starting
    }

    /// Runs the game until it ends. Returns the result.
    pub fn run(&mut self) -> GameResult {
        if self.turn.stage == Stage::PreGame {
            self.start();
        }
        while self.result.is_none() {
            self.advance();
            if self.turn.number > self.config.max_turns
                || self.actions_taken > self.config.max_actions
            {
                self.draw_game();
            }
        }
        self.result.clone().unwrap()
    }

    /// Begins a new turn for `active`.
    pub fn begin_turn(&mut self, active: PlayerId, extra: bool) {
        // The next turns of players who left the game that would have begun before this one
        // (seated between the ending turn's place in the turn order, after an extra turn the
        // place of the turn it was added after, CR 500.7, and this one) or with it (their
        // team's turn): their phased-out permanents phase in during this turn's untap step
        // (CR 702.26n), and their "until your next turn" effects end (CR 800.4m, below).
        let previous_position = (self.turn.number > 0).then(|| self.turn.turn_order_position());
        let departed =
            crate::multiplayer::departed_turns_beginning(self, previous_position, active, extra);
        crate::kw::phasing::turns_would_have_begun(self, &departed, active);
        self.turn.previous_active = if self.turn.number > 0 {
            Some(self.turn.active)
        } else {
            None
        };
        // For day/night (CR 502.2): the most spells a single player of the ending turn's
        // active team cast (with shared team turns, "no player on the team cast a spell"
        // and "any player on the team cast two or more", CR 502.2a).
        let last_spells = self
            .active_players()
            .into_iter()
            .map(|q| {
                self.history
                    .spells_cast
                    .iter()
                    .filter(|(p, _)| *p == q)
                    .count() as u32
            })
            .max()
            .unwrap_or(0);
        self.spells_cast_last_turn_by_active = last_spells;
        let ended = (self.turn.number > 0).then(|| self.active_players());
        self.turn.number =
            crate::multiplayer::grand_melee::next_turn_number(self).unwrap_or(self.turn.number + 1);
        self.end_delayed_triggers_of_past_turns();
        // An extra turn keeps the turn order where it was (CR 500.7).
        let position = self.turn.turn_order_position();
        self.turn.active = active;
        self.turn.extra = extra;
        self.turn.normal_active = Some(if extra { position } else { active });
        self.turn.step = Step::Untap;
        self.turn.stage = Stage::Begin;
        self.turn.schedule = TurnState::default_schedule();
        self.turn.priority = None;
        self.turn.passes = 0;
        self.turn.main_phases = 0;
        self.turn.combat_phases = 0;
        self.turn.upkeeps = 0;
        self.turn.cleanup_priority = false;
        self.turn.step_log.clear();
        self.turn.attacked_players.clear();
        self.turn.first_draw_skipped = false;
        self.last_turn_history = std::mem::take(&mut self.history);
        self.history.began_at = self.next_timestamp;
        let events = std::mem::take(&mut self.turn_events);
        self.game_events.extend(
            events
                .iter()
                .filter(|e| crate::turn_start::kept_for_game(e))
                .cloned(),
        );
        if let Some(players) = ended {
            crate::history_query::record_turn(self, players, events);
        }
        crate::turn_start::record(self);
        for p in self.active_players() {
            self.players[p.idx()].turns_taken += 1;
        }
        // Per-turn records start afresh (in Grand Melee, not those of players taking
        // another turn at the same time, CR 807.4).
        for i in 0..self.players.len() {
            if crate::multiplayer::grand_melee::resets_with_turn(self, PlayerId(i as u8), active) {
                let p = &mut self.players[i];
                p.lands_played_this_turn = 0;
                p.speed_increased_this_turn = false;
                p.mana_spent_this_turn = 0;
            }
        }
        for i in 0..self.objects.len() {
            let c = self.objects[i].controller;
            if crate::multiplayer::grand_melee::resets_with_turn(self, c, active) {
                let o = &mut self.objects[i];
                o.activations_this_turn.clear();
                o.loyalty_activations_this_turn.clear();
                o.triggers_this_turn.clear();
            }
        }
        // CR 302.6: permanents the active player (with shared team turns, each player on
        // the active team, CR 805.4a) has controlled continuously since the turn began are
        // no longer "summoning sick".
        let actives = self.active_players();
        let bf = self.battlefield.clone();
        for id in bf {
            if actives.contains(&self.obj(id).controller) {
                self.objects[id.0 as usize].summoning_sick = false;
            }
        }
        // Effects that last "until your next turn" end (CR 611.2b).
        for p in actives {
            self.expire_until_next_turn(p);
        }
        // "This turn and next turn": this is the next turn; they end with it.
        self.this_turn_and_next_turn_began();
        // Effects that apply "during [that player's] next turn" begin.
        crate::next_turn::turn_began(self);
        self.log(|g| format!("--- Turn {} ({}) ---", g.turn.number, active));
        // CR 724.1: player-controlling effects for this turn start (and last turn's end).
        crate::player_control::turn_began(self);
        // CR 800.4m, 801.2c: the effects of the players who left whose turns would have begun
        // end; ranges of influence.
        crate::multiplayer::turn_began(self, &departed);
        self.emit(Event::TurnBegan {
            active,
            number: self.turn.number,
        });
        self.dirty = true;
    }

    /// Advances the game by one unit: performs a step's turn-based actions, gives a
    /// player priority and performs their action, resolves the top of the stack, or
    /// moves to the next step.
    pub fn advance(&mut self) {
        if self.result.is_some() {
            return;
        }
        // CR 807.4: in Grand Melee, several turns proceed at once.
        if crate::multiplayer::grand_melee::advance(self) {
            return;
        }
        self.advance_unit();
    }

    /// Advances the turn being played by one unit (see [`Game::advance`]).
    pub(crate) fn advance_unit(&mut self) {
        match self.turn.stage {
            Stage::PreGame => self.start(),
            Stage::Begin => self.begin_step(),
            Stage::Priority => self.priority_round(),
            Stage::End => self.end_step(),
        }
    }

    fn step_has_priority(&self, step: Step) -> bool {
        !matches!(step, Step::Untap | Step::Cleanup)
    }

    fn begin_step(&mut self) {
        let step = self.turn.step;
        let active = self.turn.active;
        // CR 614.10: skip effects.
        if self.should_skip_step(step) {
            self.turn.stage = Stage::End;
            return;
        }
        self.expire_effects_at_step_begin(step);
        crate::step_durations::step_began(self, step.trigger_step());
        self.turn.step_log.push(step);
        crate::player_control::step_began(self, step);
        self.emit(Event::StepBegan { step, active });
        // CR 614.10b: an action a skip effect scheduled is the first thing that happens.
        crate::skip::run_step_start_actions(self);
        match step {
            Step::Untap => self.untap_step_actions(),
            Step::Upkeep => {
                self.turn.upkeeps += 1;
                // "Since the beginning of your last upkeep" (CR 702.30a).
                for p in self.active_players() {
                    let ts = self.new_timestamp();
                    let ups = &mut self.players[p.idx()].upkeeps_begun;
                    ups.push(ts);
                    if ups.len() > 2 {
                        ups.remove(0);
                    }
                }
            }
            Step::Draw => {
                // With shared team turns, each player on the active team draws
                // (CR 805.4b).
                for p in self.active_players() {
                    self.draw_cards(p, 1);
                }
                // "You draw a card during each opponent's draw step."
                crate::rule_statics::opponents_steps::extra_draws(self);
            }
            Step::PrecombatMain | Step::PostcombatMain => {
                self.turn.main_phases += 1;
                if step == Step::PrecombatMain && self.turn.main_phases == 1 {
                    self.precombat_main_actions();
                }
            }
            Step::BeginningOfCombat => {
                self.turn.combat_phases += 1;
                // "... during its controller's next combat phase".
                crate::next_turn::combat_began(self);
                crate::combat::begin_combat(self);
            }
            Step::DeclareAttackers => crate::combat::declare_attackers_step(self),
            Step::DeclareBlockers => crate::combat::declare_blockers_step(self),
            Step::FirstStrikeDamage => crate::combat::combat_damage_step(self, true),
            Step::CombatDamage => {
                let first_strike_happened =
                    self.combat.as_ref().is_some_and(|c| c.first_strike_step);
                crate::combat::combat_damage_step(self, false);
                let _ = first_strike_happened;
            }
            Step::EndOfCombat => {}
            Step::End => {}
            Step::Cleanup => self.cleanup_actions(),
        }
        self.flush_events();
        if self.step_has_priority(step) {
            self.turn.stage = Stage::Priority;
            self.turn.priority = Some(active);
            self.turn.passes = 0;
        } else if step == Step::Cleanup {
            // CR 514.3a: if SBAs or triggers happen, players get priority.
            let did_something = self.settle();
            if did_something || !self.stack.is_empty() {
                self.turn.cleanup_priority = true;
                self.turn.stage = Stage::Priority;
                self.turn.priority = Some(active);
                self.turn.passes = 0;
            } else {
                self.turn.stage = Stage::End;
            }
        } else {
            self.turn.stage = Stage::End;
        }
    }

    fn priority_round(&mut self) {
        // CR 117.5: SBAs and triggers before a player receives priority.
        self.settle();
        if self.result.is_some() {
            return;
        }
        let Some(p) = self.turn.priority else {
            self.turn.stage = Stage::End;
            return;
        };
        if !crate::multiplayer::grand_melee::gets_priority(self, p) {
            if crate::multiplayer::grand_melee::priority_players(self).is_empty() {
                // No one gets priority for this stack (CR 807.5a): as if everyone passed,
                // the top object resolves or the step ends (CR 800.4j).
                self.all_passed();
            } else {
                self.turn.priority = Some(crate::multiplayer::grand_melee::next_priority(self, p));
            }
            return;
        }
        // The player's choice, with shortcuts and loops (CR 733, 104.4b).
        let Some(action) = self.priority_decision(p) else {
            return;
        };
        self.take_action(p, action);
    }

    /// Performs a priority action for player `p` (used by the loop and by tests). A player
    /// id the game doesn't have takes none.
    pub fn take_action(&mut self, p: PlayerId, action: Action) {
        if p.idx() >= self.players.len() {
            return;
        }
        match action {
            Action::Pass => self.pass_priority(p),
            Action::Concede => {
                // CR 104.3a: a player can concede at any time.
                self.player_loses(p);
                self.turn.passes = 0;
                if self.turn.priority == Some(p) {
                    self.turn.priority = Some(self.next_player(p));
                }
            }
            other => {
                // CR 807.5b: with priority for several stacks, the player specifies the
                // stack as they announce the spell or ability.
                let chosen = crate::multiplayer::grand_melee::announce_stack(self, p, &other);
                let done = self.perform_action(p, other).is_ok();
                if let Some(c) = chosen {
                    crate::multiplayer::grand_melee::finish_announced(self, p, c, done);
                }
                if done {
                    // CR 117.3c: the player who acted receives priority again.
                    self.turn.passes = 0;
                    self.turn.priority = Some(p);
                    self.turn.illegal_attempts = 0;
                } else if self.turn.illegal_attempts + 1 < MAX_ILLEGAL_ATTEMPTS {
                    // CR 734.2: the illegal action was reversed (CR 734.1); the player who
                    // had priority retains it and may take another action or pass.
                    self.turn.illegal_attempts += 1;
                    self.turn.priority = Some(p);
                } else {
                    // An agent that keeps proposing illegal actions passes.
                    self.pass_priority(p);
                }
            }
        }
    }

    /// Player `p` passes priority (CR 117.3d). A player id the game doesn't have doesn't.
    pub fn pass_priority(&mut self, p: PlayerId) {
        if p.idx() >= self.players.len() {
            return;
        }
        self.turn.illegal_attempts = 0;
        self.turn.passes += 1;
        // CR 807.5a: in Grand Melee, only the players who get priority for this stack.
        let n = crate::multiplayer::grand_melee::priority_players(self).len() as u32;
        if self.turn.passes >= n {
            self.all_passed();
        } else {
            self.turn.priority = Some(crate::multiplayer::grand_melee::next_priority(self, p));
        }
    }

    /// CR 117.4: all players passed in succession: the top object on the stack resolves,
    /// or with an empty stack the step ends.
    fn all_passed(&mut self) {
        self.turn.passes = 0;
        if self.stack.is_empty() {
            self.turn.stage = Stage::End;
            self.turn.priority = None;
        } else {
            self.resolve_top();
            // CR 117.3b: the active player receives priority after resolution.
            self.turn.priority = Some(self.turn.active);
        }
    }

    fn end_step(&mut self) {
        let step = self.turn.step;
        // CR 500.5: effects lasting until end of step expire; mana empties.
        self.empty_mana_pools();
        if step == Step::DeclareAttackers && self.combat.as_ref().is_none_or(|c| !c.any_attackers) {
            // CR 508.8: if no creatures were declared as attackers or put onto the
            // battlefield attacking, skip this combat's declare blockers and combat damage
            // steps.
            while matches!(
                self.turn.schedule.first(),
                Some(Step::DeclareBlockers | Step::CombatDamage | Step::FirstStrikeDamage)
            ) {
                self.turn.schedule.remove(0);
            }
        }
        if step == Step::EndOfCombat {
            // CR 511.3 / 500.5a
            crate::combat::end_combat(self);
            let end_of_combat = |d: &Duration| matches!(d, Duration::EndOfCombat);
            if !crate::multiplayer::grand_melee::expire_this_turns(self, end_of_combat) {
                self.expire_effects(end_of_combat);
            }
        }
        if step == Step::Cleanup && self.turn.cleanup_priority {
            // CR 514.3a: another cleanup step.
            self.turn.cleanup_priority = false;
            self.turn.stage = Stage::Begin;
            return;
        }
        crate::step_durations::step_ended(self);
        let active = self.turn.active;
        self.emit(Event::StepEnded { step, active });
        self.flush_events();
        self.next_step();
    }

    fn next_step(&mut self) {
        // CR 807.4c: in Grand Melee, turn markers say whose turns come next.
        if self.turn.schedule.is_empty() && crate::multiplayer::grand_melee::turn_ended(self) {
            return;
        }
        if self.turn.schedule.is_empty() {
            // Next turn (CR 500.7: extra turns first, then the turn order resumes from
            // the turn they were added after). Skipped turns never begin (CR 614.10).
            let mut after = self.turn.turn_order_position();
            // Players who left the game whose extra turns would have begun: their phased-out
            // permanents phase in during the next untap step (CR 702.26n).
            let mut departed: Vec<PlayerId> = Vec::new();
            for _ in 0..1000 {
                if let Some(given) = self.extra_turns.pop() {
                    let at_start = crate::skip::take_extra_turn_actions(self, given);
                    // With shared team turns the extra turn is the team's (CR 805.8): a player
                    // of the team still in the game takes it.
                    let p = if self.player(given).in_game() || !self.uses_shared_team_turns() {
                        given
                    } else {
                        self.teammates(given).first().copied().unwrap_or(given)
                    };
                    if self.player(p).in_game() {
                        if crate::skip::consume_turn_skip(self, p)
                            || crate::skip::extra_turn_skipped(self, p)
                            || crate::skip::turn_begin_replaced(self, p)
                        {
                            continue;
                        }
                        crate::kw::phasing::turns_would_have_begun(self, &departed, p);
                        self.begin_turn(p, true);
                        for (mut ctx, e) in at_start {
                            crate::next_turn::exec_for_this_turn(self, &e, &mut ctx);
                        }
                        return;
                    }
                    // A departed player's extra turn doesn't begin (CR 800.4k), though unless
                    // it would have been skipped it was their next turn (CR 800.4m); the extra
                    // turns added before it come next (CR 500.7).
                    if crate::multiplayer::departed_extra_turn_would_have_begun(self, p) {
                        departed.push(p);
                    }
                    continue;
                }
                let next = self.next_turn_player(after);
                if crate::skip::consume_turn_skip(self, next)
                    || crate::skip::turn_begin_replaced(self, next)
                {
                    after = next;
                    continue;
                }
                crate::kw::phasing::turns_would_have_begun(self, &departed, next);
                self.begin_turn(next, false);
                return;
            }
            let next = self.next_turn_player(after);
            crate::kw::phasing::turns_would_have_begun(self, &departed, next);
            self.begin_turn(next, false);
            return;
        }
        let mut next = self.turn.schedule.remove(0);
        if next == Step::CombatDamage && self.dirty {
            self.recompute();
        }
        if next == Step::CombatDamage
            && self.combat.as_ref().is_some_and(|c| !c.first_strike_step)
            && crate::combat::any_first_strike(self)
        {
            // CR 510.4: first-strike damage step, then a regular one.
            self.turn.schedule.insert(0, Step::CombatDamage);
            next = Step::FirstStrikeDamage;
        }
        self.turn.step = next;
        self.turn.stage = Stage::Begin;
        self.turn.priority = None;
        self.turn.passes = 0;
        // Static abilities whose conditions depend on the step are re-evaluated.
        self.dirty = true;
    }

    /// Adds an additional combat phase (and main phase) after the current phase (CR 500.8).
    pub fn add_extra_combat(&mut self, with_main: bool) {
        let mut parts = vec![TurnPart::CombatPhase];
        if with_main {
            parts.push(TurnPart::MainPhase);
        }
        self.add_turn_parts(&parts, true);
    }

    /// Adds phases or steps to this turn directly after the current step, or after the
    /// current phase (CR 500.8, 500.9). The most recently added ones come first. A single
    /// step added after a phase makes up a new phase of its own; that phase's other steps
    /// are skipped (CR 500.10).
    pub fn add_turn_parts(&mut self, parts: &[TurnPart], after_phase: bool) {
        let mut steps: Vec<Step> = Vec::new();
        for part in parts {
            match part {
                TurnPart::BeginningPhase => {
                    steps.extend([Step::Untap, Step::Upkeep, Step::Draw]);
                }
                TurnPart::CombatPhase => steps.extend([
                    Step::BeginningOfCombat,
                    Step::DeclareAttackers,
                    Step::DeclareBlockers,
                    Step::CombatDamage,
                    Step::EndOfCombat,
                ]),
                // CR 505.1a: only the first main phase of a turn is a precombat main phase.
                TurnPart::MainPhase => steps.push(Step::PostcombatMain),
                TurnPart::Step(ts) => steps.extend(step_of(*ts)),
            }
        }
        let pos = if after_phase {
            self.current_phase_end()
        } else {
            0
        };
        let combats = steps
            .iter()
            .filter(|s| **s == Step::BeginningOfCombat)
            .count() as u32;
        if combats > 0 {
            let first = crate::kw::added_combat_phases::combat_number_at(self, pos);
            crate::next_turn::combats_inserted(self, first, combats);
        }
        for (i, s) in steps.into_iter().enumerate() {
            self.turn.schedule.insert(pos + i, s);
        }
    }

    /// Index in the schedule of the first step after the current phase. A step begins a
    /// new phase if it's of another phase, if it's the first step of its phase (untap,
    /// beginning of combat, a main phase), or if it comes earlier in the phase's normal
    /// order than the step before it.
    fn current_phase_end(&self) -> usize {
        let mut prev = self.turn.step;
        for (i, s) in self.turn.schedule.iter().enumerate() {
            let starts = s.phase() != prev.phase()
                || s.is_main()
                || matches!(s, Step::Untap | Step::BeginningOfCombat)
                || *s < prev;
            if starts {
                return i;
            }
            prev = *s;
        }
        self.turn.schedule.len()
    }

    fn should_skip_step(&mut self, step: Step) -> bool {
        let active = self.turn.active;
        // CR 103.8: in a two-player game the player who plays first skips the draw step of
        // their first turn (CR 103.8a); in other multiplayer games no one does
        // (CR 103.8c). Only that one draw step: the draw step of an additional beginning
        // phase later in the turn happens (register `first-turn-skips-one-draw-step`).
        if step == Step::Draw && self.first_turn_draw_skipped(active) {
            self.turn.first_draw_skipped = true;
            return true;
        }
        let kind = match step {
            Step::Untap => StepKind::Untap,
            Step::Upkeep => StepKind::Upkeep,
            Step::Draw => StepKind::Draw,
            // A main phase is a single step (CR 505).
            s if s.is_main() => StepKind::Main,
            Step::BeginningOfCombat => StepKind::Combat,
            Step::End => StepKind::End,
            _ => return false,
        };
        // CR 614.1b: static "skip" effects and "skip your next [step]" effects replace the
        // step with nothing. When both apply, the player chooses which one does (CR 616.1):
        // a "next" one that doesn't waits for the next step it can skip (CR 614.10a), and
        // one that does is used up (the static one then has no step to replace, 614.7).
        let mut next_used = false;
        if crate::skip::has_pending_skip(self, active, kind) {
            let mut options = crate::skip::static_skip_options(self, kind, active);
            if !options.is_empty() {
                let k = options.len();
                let step = crate::prompts::step(kind);
                options.push(format!("Skip your next {step} (waiting to apply)"));
                if let crate::decision::Answer::Index(i) = self.ask(
                    active,
                    crate::decision::Decision::ChooseReplacement { options },
                ) {
                    // With shared team turns, a skip of any player on the team (CR 805.8).
                    next_used = i == k && crate::skip::consume_skip(self, active, kind);
                }
            }
        }
        if next_used
            || crate::skip::static_skip(self, kind, active)
            || crate::skip::consume_skip(self, active, kind)
        {
            if kind == StepKind::Combat {
                // Skip the whole combat phase (only this one, not additional combat phases
                // later in the turn).
                while let Some(s) = self.turn.schedule.first().copied() {
                    if !s.is_combat() {
                        break;
                    }
                    self.turn.schedule.remove(0);
                    if s == Step::EndOfCombat {
                        break;
                    }
                }
            }
            return true;
        }
        false
    }

    /// Whether `active` skips the next draw step of this turn because it's the starting
    /// player's first turn (CR 103.8a–c) and that turn's draw step hasn't been skipped yet.
    pub fn first_turn_draw_skipped(&self, active: PlayerId) -> bool {
        // CR 103.8b: in Two-Headed Giant, the team who plays first skips it.
        let skips = self
            .config
            .starting_player_skips_draw
            .unwrap_or(self.is_two_player() || self.config.variant == Variant::TwoHeadedGiant);
        skips
            && active == self.turn.starting_player
            && self.turn.number == 1
            && !self.turn.extra
            && !self.turn.first_draw_skipped
    }

    fn untap_step_actions(&mut self) {
        // CR 502.1: phasing.
        for p in self.active_players() {
            crate::keyword_impls::phasing_untap_step(self, p);
        }
        // CR 502.2: day/night.
        if let Some(is_day) = self.day {
            if self.turn.number > 1 {
                let n = self.spells_cast_last_turn_by_active;
                if is_day && n == 0 {
                    self.set_day(false);
                } else if !is_day && n >= 2 {
                    self.set_day(true);
                }
            }
        }
        // CR 502.3: untap (each player on the active team, CR 805.4a).
        let actives = self.active_players();
        for &active in &actives {
            self.recompute();
            let mut to_untap: Vec<ObjectId> = self
                .permanents()
                .filter(|o| o.controller == active && o.tapped)
                .map(|o| o.id)
                .filter(|id| !self.doesnt_untap(*id))
                .collect();
            self.choose_untaps(active, &mut to_untap);
            self.limit_untaps(active, &mut to_untap);
            self.untap_during_others_untap_steps(&mut to_untap);
            crate::kw::untap_step(self, active, &mut to_untap);
            // A permanent that left as the others untap (returned "as you untap your
            // permanents", Undiscovered Paradise) is a new object, not untapped (CR 400.7).
            for id in self.all_present(to_untap) {
                self.untap(id);
            }
            // CR 701.43a: exertion lasts until its controller's next untap step.
            for id in self.battlefield.clone() {
                if self.obj(id).controller == active {
                    self.objects[id.0 as usize].exerted = false;
                }
            }
        }
        // With shared team turns, the team's untap step is each of its players' untap step
        // (CR 805.4): an effect lasting through one player's next untap step ends once the
        // whole team has untapped, as "creatures don't untap during target player's next
        // untap step" also keeps that player's teammates' creatures tapped.
        for active in actives {
            self.expire_through_next_untap_step(active);
        }
    }

    /// "Doesn't untap during its controller's next untap step": that untap step has now
    /// passed for the permanents the active player controls (and the effect no longer
    /// applies to objects that left the battlefield, CR 400.7). An effect on a group not
    /// locked to objects ("lands you control don't untap during your next untap step")
    /// lasts through its controller's next untap step, or through the next untap step of
    /// the player whose permanents it names ("creatures target player controls don't
    /// untap during that player's next untap step").
    fn expire_through_next_untap_step(&mut self, active: PlayerId) {
        let objects = &self.objects;
        let battlefield = &self.battlefield;
        for e in self.rule_effects.iter_mut() {
            if !matches!(e.duration, Duration::ThroughNextUntapStep) {
                continue;
            }
            if let Some(v) = e.objects.as_mut() {
                v.retain(|o| battlefield.contains(o) && objects[o.0 as usize].controller != active);
            }
        }
        // "During your next untap step": the effect's controller's untap step has passed.
        self.rule_effects.retain(|e| {
            !matches!(e.duration, Duration::ThroughYourNextUntapStep) || e.controller != active
        });
        self.rule_effects.retain(|e| {
            !matches!(e.duration, Duration::ThroughNextUntapStep)
                || match &e.objects {
                    Some(v) => !v.is_empty(),
                    None => {
                        untap_restricted_player(&e.restriction).unwrap_or(e.controller) != active
                    }
                }
        });
        // "During its controller's next two untap steps": one of them has now passed for
        // the objects the active player controls; they continue with one step fewer.
        let mut counted = Vec::new();
        let objects = &self.objects;
        let battlefield = &self.battlefield;
        for e in self.rule_effects.iter_mut() {
            let Duration::ThroughNextUntapSteps(n) = e.duration else {
                continue;
            };
            let less = if n > 2 {
                Duration::ThroughNextUntapSteps(n - 1)
            } else {
                Duration::ThroughNextUntapStep
            };
            match e.objects.as_mut() {
                Some(v) => {
                    v.retain(|o| battlefield.contains(o));
                    let (now, later): (Vec<ObjectId>, Vec<ObjectId>) = v
                        .iter()
                        .partition(|o| objects[o.0 as usize].controller == active);
                    *v = later;
                    if !now.is_empty() {
                        let mut c = e.clone();
                        c.duration = less;
                        c.objects = Some(now);
                        counted.push(c);
                    }
                }
                None => {
                    if untap_restricted_player(&e.restriction).unwrap_or(e.controller) == active {
                        e.duration = less;
                    }
                }
            }
        }
        for mut c in counted {
            c.id = self.new_effect_id();
            self.rule_effects.push(c);
        }
        self.rule_effects.retain(|e| {
            !matches!(e.duration, Duration::ThroughNextUntapSteps(_))
                || e.objects.as_ref().is_none_or(|v| !v.is_empty())
        });
        self.dirty = true;
    }

    pub fn set_day(&mut self, is_day: bool) {
        if self.day != Some(is_day) {
            let had_designation = self.day.is_some();
            self.day = Some(is_day);
            // CR 732.1a: "day becomes night"/"night becomes day" means losing one
            // designation and gaining the other; the game first becoming day or night
            // from neither isn't such a change.
            if had_designation {
                self.emit(Event::DayNightChanged { is_day });
            }
            crate::keyword_impls::day_night_changed(self);
        }
    }

    fn precombat_main_actions(&mut self) {
        let active = self.turn.active;
        // CR 505.3: archenemy sets a scheme in motion.
        if crate::life_totals::is_archenemy_game(self) {
            crate::variants::archenemy_main_phase(self, active);
        }
        // CR 505.4 / 715.3b: lore counters on Sagas (with shared team turns, those of each
        // player on the active team, CR 805.4a).
        let actives = self.active_players();
        self.recompute();
        let sagas: Vec<(ObjectId, PlayerId)> = self
            .permanents()
            .filter(|o| {
                actives.contains(&o.controller)
                    && o.chars.has_subtype("Saga")
                    && crate::saga::has_chapters(o)
            })
            .map(|o| (o.id, o.controller))
            .collect();
        for (s, active) in sagas {
            // CR 715.3c: the active player puts them, as a turn-based action (not an
            // effect).
            self.put_counters(
                Entity::Object(s),
                counters::LORE,
                1,
                crate::event_causes::CounterPut::rule(active),
            );
        }
        // CR 505.5: attractions.
        for p in actives {
            crate::variants::roll_to_visit_attractions(self, p);
        }
        // CR 122.1i, 729.1: the rad counter triggered ability.
        crate::counter_rules::rad_trigger(self);
    }

    fn cleanup_actions(&mut self) {
        // CR 514.1: discard to maximum hand size (each player on the active team).
        self.recompute();
        for active in self.active_players() {
            let Some(max) = self.player(active).max_hand_size else {
                continue;
            };
            let hand = self.player(active).hand.clone();
            let excess = hand.len() as i32 - max.max(0);
            if excess > 0 {
                let chosen = self.ask_objects(
                    active,
                    None,
                    "Discard down to maximum hand size",
                    hand,
                    excess as u32,
                    excess as u32,
                );
                for c in chosen {
                    self.discard(active, c, None);
                }
            }
        }
        // CR 514.2: remove damage; end "until end of turn" effects.
        crate::special_actions::end_of_turn(self);
        if self.dirty {
            self.recompute();
        }
        for id in self.battlefield.clone() {
            let keeps_damage = crate::kw::keeps_damage_in_cleanup(self, id);
            let o = &mut self.objects[id.0 as usize];
            if !keeps_damage {
                o.remove_all_damage();
            }
            // Saddled "until end of turn" (CR 702.171b).
            o.saddled = false;
        }
        // In Grand Melee, only the effects of this turn among those taken at the same time
        // (CR 807.4, 514.2).
        let this_turn = crate::multiplayer::grand_melee::current_turn_key(self);
        let end_of_turn = |d: &Duration| {
            matches!(
                d,
                Duration::EndOfTurn | Duration::ThisTurn | Duration::UntilEndOfTurnOrRoll(_)
            )
        };
        if !crate::multiplayer::grand_melee::expire_this_turns(self, end_of_turn) {
            self.expire_effects(end_of_turn);
        }
        // "Until end of turn, you don't lose this mana as steps and phases end": the pool
        // empties as this step ends (CR 106.4).
        for p in self.players.iter_mut() {
            for m in p.mana_pool.mana.iter_mut() {
                if this_turn.is_none_or(|n| m.turn == n) {
                    m.persistent = false;
                }
            }
        }
        // A "this turn" delayed triggered ability isn't an effect these end (CR 603.7b): it
        // lasts until the turn is over, so it triggers on what happens as they end ("When
        // you lose control of that Equipment this turn", Stolen Uniform ruling: also when
        // the control effect ends) and in the rest of the cleanup steps (CR 514.3a; register
        // `this-turn-delayed-triggers-end-with-until-end-of-turn-effects`,
        // `until-end-of-turn-whenever-abilities-last-the-turn`).
        if self.dirty {
            self.recompute();
        }
        self.flush_events();
        // CR 800.4c: an object whose default controller left the game is exiled as soon as
        // the effect giving another player control of it has ended (with the "until end of
        // turn" effects and abilities above), not as a state-based action: that alone gives
        // no one priority in this step, though an ability it triggers does (CR 514.3a).
        crate::multiplayer::exile_orphaned_objects(self);
        self.flush_events();
        self.dirty = true;
    }

    fn empty_mana_pools(&mut self) {
        // CR 500.5, 703.4q; effects that keep unspent mana or change what's lost
        // (`mana_abilities::empty_pool`).
        if self.dirty {
            self.recompute();
        }
        for p in self.player_ids() {
            crate::mana_abilities::empty_pool(self, p);
        }
    }

    /// Removes continuous effects whose duration matches.
    pub fn expire_effects(&mut self, pred: impl Fn(&Duration) -> bool) {
        // "Until end of combat on your next turn" ends with the first combat phase of that
        // turn (without one: `expire_effects_at_step_begin`), or at the latest with the turn.
        if pred(&Duration::EndOfCombat) || pred(&Duration::EndOfTurn) {
            crate::next_turn::expire_end_of_combat_on_next_turn(self);
        }
        self.effects.retain(|e| !pred(&e.duration));
        self.rule_effects.retain(|e| !pred(&e.duration));
        self.player_effects.retain(|e| !pred(&e.duration));
        self.replacements.retain(|e| !pred(&e.duration));
        // "You may play that card this turn" permissions end with the effect.
        self.play_grants.retain(|g| !pred(&g.duration));
        self.dirty = true;
    }

    /// Effects that last "this turn and next turn" now last until end of turn: the turn
    /// that began is their next turn, whoever's it is (Peace Talks' rulings).
    fn this_turn_and_next_turn_began(&mut self) {
        let next = |d: &mut Duration| {
            if matches!(d, Duration::ThisTurnAndNextTurn) {
                *d = Duration::EndOfTurn;
            }
        };
        self.effects.iter_mut().for_each(|e| next(&mut e.duration));
        self.rule_effects
            .iter_mut()
            .for_each(|e| next(&mut e.duration));
        self.player_effects
            .iter_mut()
            .for_each(|e| next(&mut e.duration));
        self.replacements
            .iter_mut()
            .for_each(|e| next(&mut e.duration));
    }

    /// Ends what lasts until `active`'s next turn, as that turn begins — or, for a player
    /// who left the game, as it would have begun (CR 800.4m).
    pub(crate) fn expire_until_next_turn(&mut self, active: PlayerId) {
        let until =
            |d: &Duration, c: PlayerId| matches!(d, Duration::UntilYourNextTurn) && c == active;
        // Goad lasts until the goading player's next turn (CR 701.15a).
        for o in self.objects.iter_mut() {
            o.goaded_by.retain(|p| *p != active);
        }
        self.play_grants
            .retain(|g| !until(&g.duration, g.duration_player()));
        // "Until the end of your next turn, you may play that card."
        let turn = self.turn.number;
        for g in self.play_grants.iter_mut() {
            if matches!(g.duration, Duration::UntilEndOfYourNextTurn)
                && g.duration_player() == active
                && g.turn < turn
            {
                g.duration = Duration::EndOfTurn;
                // It now ends with this turn (CR 807.4: in Grand Melee, among others).
                g.turn = turn;
            }
        }
        self.effects.retain(|e| !until(&e.duration, e.controller));
        self.rule_effects
            .retain(|e| !until(&e.duration, e.controller));
        self.player_effects
            .retain(|e| !until(&e.duration, e.controller));
        self.replacements
            .retain(|e| !until(&e.duration, e.controller));
        // "Until your next turn, whenever …" delayed triggered abilities.
        self.delayed_triggers.retain(|d| {
            !(matches!(d.trigger, crate::ability::TriggerCond::UntilYourNextTurn(_))
                && d.controller == active)
        });
        // "until the end of your next turn" becomes "until end of turn" once that turn starts.
        let turn = self.turn.number;
        for e in self.effects.iter_mut() {
            if matches!(e.duration, Duration::UntilEndOfYourNextTurn)
                && e.controller == active
                && e.created_turn < turn
            {
                e.duration = Duration::EndOfTurn;
            }
        }
        for e in self.rule_effects.iter_mut() {
            if matches!(e.duration, Duration::UntilEndOfYourNextTurn) && e.controller == active {
                e.duration = Duration::EndOfTurn;
            }
        }
        // ("Prevent all damage ... until the end of your next turn.")
        for e in self.replacements.iter_mut() {
            if matches!(e.duration, Duration::UntilEndOfYourNextTurn) && e.controller == active {
                e.duration = Duration::EndOfTurn;
            }
        }
        // "Until the end of your next turn, you may cast instant and sorcery spells from
        // among those exiled cards."
        for e in self.player_effects.iter_mut() {
            if matches!(e.duration, Duration::UntilEndOfYourNextTurn) && e.controller == active {
                e.duration = Duration::EndOfTurn;
            }
        }
        self.dirty = true;
    }

    /// CR 500.4: as a step begins, effects that last until that step of a player's turn
    /// ("until your next upkeep") expire. Every such effect was created before this step
    /// began, so the step is the "next" one for it.
    fn expire_effects_at_step_begin(&mut self, step: Step) {
        let ts = step.trigger_step();
        let actives = self.active_players();
        let until = |d: &Duration, c: PlayerId| {
            (matches!(d, Duration::UntilYourNextStep(s) if *s == ts) && actives.contains(&c))
                // "until the next end step": any player's.
                || matches!(d, Duration::UntilNextStep(s) if *s == ts)
        };
        self.effects.retain(|e| !until(&e.duration, e.controller));
        self.rule_effects
            .retain(|e| !until(&e.duration, e.controller));
        self.player_effects
            .retain(|e| !until(&e.duration, e.controller));
        self.replacements
            .retain(|e| !until(&e.duration, e.controller));
        self.play_grants
            .retain(|g| !until(&g.duration, g.duration_player()));
        // "Until end of combat on your next turn", in a turn whose combat was skipped: its
        // end would have been before this phase (register
        // `end-of-combat-on-your-next-turn-without-combat`).
        if matches!(step, Step::PostcombatMain | Step::End) {
            crate::next_turn::expire_end_of_combat_on_next_turn(self);
        }
        self.dirty = true;
    }

    // ------------------------------------------------------------------
    // Test/simulation conveniences
    // ------------------------------------------------------------------

    /// Advances until the predicate holds or the game ends. Returns false if the game
    /// ended or `max` iterations passed first.
    pub fn run_until(&mut self, max: usize, mut pred: impl FnMut(&Game) -> bool) -> bool {
        for _ in 0..max {
            if pred(self) {
                return true;
            }
            if self.result.is_some() {
                return false;
            }
            self.advance();
        }
        pred(self)
    }

    /// Whether `p` may act as a player with priority: they hold priority, or, with the
    /// shared team turns option, their team does (CR 117.6, 805.5a).
    pub fn has_priority(&self, p: PlayerId) -> bool {
        match self.turn.priority {
            Some(q) if q == p => true,
            Some(q) => crate::combat::shared_team_turns(self) && self.teammates(q).contains(&p),
            None => false,
        }
    }

    /// Whether the current step is a main phase of the active player with an empty stack
    /// (sorcery timing, CR 307.1).
    pub fn is_sorcery_timing(&self, p: PlayerId) -> bool {
        self.is_active_player(p) && self.turn.step.is_main() && self.stack.is_empty()
    }

    /// Checks whether the zone is a hand/library for hidden info purposes.
    pub fn is_hidden_zone(zone: Zone) -> bool {
        !zone.is_public()
    }
}

/// The player a "doesn't untap" restriction on a group of permanents is about, if its
/// filter names one ("creatures [that player] controls").
fn untap_restricted_player(r: &Restriction) -> Option<PlayerId> {
    // "Creatures don't untap during target player's next untap step": that player.
    if let Restriction::DoesntUntapDuringUntapStepOf { who, .. } = r {
        return match who {
            PlayerFilter::Is(p) => Some(*p),
            PlayerFilter::Or(v) => match v.as_slice() {
                [PlayerFilter::Is(p)] => Some(*p),
                _ => None,
            },
            _ => None,
        };
    }
    let Restriction::DoesntUntap(f) = r else {
        return None;
    };
    let parts = match f {
        Filter::And(v) => v.as_slice(),
        other => std::slice::from_ref(other),
    };
    parts.iter().find_map(|x| match x {
        Filter::ControllerMatches(pf) => match &**pf {
            PlayerFilter::Is(p) => Some(*p),
            PlayerFilter::Or(v) => match v.as_slice() {
                [PlayerFilter::Is(p)] => Some(*p),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    })
}
