//! The shared team turns option (CR 805; always used in Two-Headed Giant, CR 810.2):
//! teams take turns rather than players (CR 805.4). The engine represents a team's turn by
//! one of its players as `turn.active`; every player on that team is an active player for
//! the turn-based actions of the turn (untapping, drawing, playing lands, discarding).

use crate::ability::{Body, Var};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::ChosenMode;
use crate::types::*;

/// The variable holding which active player "the active player" refers to while an
/// ability's effect applies with shared team turns (CR 805.9).
pub const ACTIVE_PLAYER_VAR: Var = u16::MAX - 805;

/// The variable holding which attacking player "the attacking player" refers to while an
/// ability's effect applies with shared team turns (CR 805.10c).
pub const ATTACKING_PLAYER_VAR: Var = u16::MAX - 806;

/// The shared team turns option can be used only if the members of each team sit in
/// adjacent seats (CR 805.1).
pub fn teams_seated_together(g: &Game) -> bool {
    let teams: Vec<u8> = g.players.iter().map(|p| p.team).collect();
    crate::multiplayer::setup::teams_together(&teams)
}

/// CR 805.4d: with shared team turns, an ability that triggers at the beginning of "each
/// player's" or "each opponent's" step or phase triggers once for each appropriate player
/// on the active team if its trigger condition, effect or intervening "if" clause refers
/// to "that player" or similar. Given the matches already found for the step (for one
/// player), the matches for the other players on the active team.
pub fn more_step_trigger_infos(
    g: &Game,
    t: &crate::ability::TriggeredAbility,
    base: &Ctx,
    ev: &crate::events::Event,
    found: &[crate::object::EventInfo],
) -> Vec<crate::object::EventInfo> {
    use crate::ability::TriggerCond;
    let TriggerCond::BeginningOf { whose, .. } = &t.trigger else {
        return vec![];
    };
    if found.is_empty()
        || !matches!(ev, crate::events::Event::StepBegan { .. })
        || !g.uses_shared_team_turns()
    {
        return vec![];
    }
    let refers =
        |v: serde_json::Result<serde_json::Value>| v.is_ok_and(|j| refers_to_trigger_player(&j));
    if !refers(serde_json::to_value(&t.body)) && !refers(serde_json::to_value(&t.intervening_if)) {
        return vec![];
    }
    g.active_players()
        .into_iter()
        .filter(|p| {
            g.player(*p).in_game()
                && g.player_rel_matches(*whose, *p, base)
                && !found.iter().any(|i| i.player == Some(*p))
        })
        .map(|p| crate::object::EventInfo {
            player: Some(p),
            ..Default::default()
        })
        .collect()
}

/// Whether a serialized body or condition refers to the player of its trigger event
/// ("that player"), leaving out the abilities in it that have trigger events of their own:
/// a delayed triggered ability's ("until end of turn, ... whenever a player taps a
/// Mountain for mana, that player adds an additional {R}" is the player who tapped it,
/// Chaos Moon), the trigger of mana spent, and a triggered ability granted or given to a
/// token.
fn refers_to_trigger_player(v: &serde_json::Value) -> bool {
    use serde_json::Value as J;
    let named = |s: &str| s.starts_with("TriggerPlayer");
    match v {
        J::String(s) => named(s),
        J::Array(a) => a.iter().any(refers_to_trigger_player),
        J::Object(m) => m.iter().any(|(k, x)| match k.as_str() {
            "DelayedTrigger" | "Triggered" => false,
            "AddManaWithSpentTrigger" => x.get("add").is_some_and(refers_to_trigger_player),
            k => named(k) || refers_to_trigger_player(x),
        }),
        _ => false,
    }
}

/// CR 805.9: an ability that refers to "the active player" refers to one specific active
/// player; its controller chooses which as its effect is applied. Likewise for "the
/// attacking player" (CR 805.10c, [`choose_attacking_player`]).
///
/// If the ability has a target the active player controls (Delirium's "target creature that
/// player controls", Arcum's Whistle), its controller made that choice with the target: the
/// active player is the one who controls it. `chosen` holds the targets.
pub fn choose_active_player(g: &mut Game, body: &Body, chosen: &[ChosenMode], ctx: &mut Ctx) {
    choose_attacking_player(g, body, ctx);
    if !g.uses_shared_team_turns() || ctx.vars.contains_key(&ACTIVE_PLAYER_VAR) {
        return;
    }
    let actives: Vec<PlayerId> = g
        .active_players()
        .into_iter()
        .filter(|p| g.player(*p).in_game())
        .collect();
    if actives.len() < 2 {
        return;
    }
    if !serde_json::to_value(body).is_ok_and(|j| refers_to_active_player(&j)) {
        return;
    }
    if let Some(p) = active_player_of_a_target(g, body, chosen, &actives) {
        ctx.set_var(ACTIVE_PLAYER_VAR, vec![Entity::Player(p)]);
        return;
    }
    let chosen = g
        .ask_entities(
            ctx.controller,
            ctx.source,
            "Choose the active player this refers to",
            actives.iter().map(|p| Entity::Player(*p)).collect(),
            1,
            1,
        )
        .first()
        .and_then(|e| e.player())
        .unwrap_or(actives[0]);
    ctx.set_var(ACTIVE_PLAYER_VAR, vec![Entity::Player(chosen)]);
}

/// Whether a serialized body refers to one active player ([`PlayerRef::ActivePlayer`]).
/// An effect "during that combat phase" waits for a phase added to this turn, whichever of
/// the active players it's said to be of: the phase is the team's (CR 805.8).
fn refers_to_active_player(v: &serde_json::Value) -> bool {
    use serde_json::Value as J;
    match v {
        J::String(s) => s == "ActivePlayer",
        J::Array(a) => a.iter().any(refers_to_active_player),
        J::Object(m) => {
            let added_phase = m.get("part").is_some_and(|p| p == "AddedCombatPhase");
            m.iter()
                .any(|(k, x)| !(added_phase && k == "who") && refers_to_active_player(x))
        }
        _ => false,
    }
}

/// The active player who controls a target that had to be one an active player controls.
fn active_player_of_a_target(
    g: &Game,
    body: &Body,
    chosen: &[ChosenMode],
    actives: &[PlayerId],
) -> Option<PlayerId> {
    chosen.iter().find_map(|cm| {
        let specs = match (cm.mode, &body.modal) {
            (Some(m), Some(modal)) => &modal.modes.get(m)?.targets,
            _ => &body.targets,
        };
        specs
            .iter()
            .zip(&cm.targets)
            .filter(|(spec, _)| {
                serde_json::to_value(&spec.what).is_ok_and(|j| refers_to_active_player(&j))
            })
            .flat_map(|(_, es)| es)
            .filter_map(|e| e.object())
            .map(|o| g.obj(o).controller)
            .find(|p| actives.contains(p))
    })
}

/// "At the beginning of enchanted player's upkeep", "... of the upkeep of enchanted
/// creature's controller", "... of the monarch's end step": the step of the player the
/// condition says must be an active player. That player is the "that player" of the ability,
/// whichever player of the active team they are (CR 805.4a).
pub fn named_step_player(
    g: &Game,
    trigger: &crate::ability::TriggerCond,
    cond: &crate::ability::Condition,
    ctx: &Ctx,
) -> Option<PlayerId> {
    use crate::ability::{Condition, PlayerFilter, PlayerRef, TriggerCond};
    if !matches!(trigger, TriggerCond::BeginningOf { .. }) {
        return None;
    }
    match cond {
        Condition::And(v) => v.iter().find_map(|c| named_step_player(g, trigger, c, ctx)),
        Condition::PlayerMatches(who, PlayerFilter::Active)
            if !matches!(who, PlayerRef::TriggerPlayer) =>
        {
            g.eval_players(who, ctx)
                .into_iter()
                .find(|p| g.is_active_player(*p))
        }
        _ => None,
    }
}

/// Whether `t` triggers at the beginning of the step of a player its condition names
/// ([`named_step_player`]).
pub fn names_step_player(t: &crate::ability::TriggerCond) -> bool {
    use crate::ability::{Condition, PlayerFilter, PlayerRef, TriggerCond};
    fn names(c: &Condition) -> bool {
        match c {
            Condition::And(v) => v.iter().any(names),
            Condition::PlayerMatches(who, PlayerFilter::Active) => {
                !matches!(who, PlayerRef::TriggerPlayer)
            }
            _ => false,
        }
    }
    matches!(t, TriggerCond::Where { trigger, cond }
        if matches!(trigger.as_ref(), TriggerCond::BeginningOf { .. }) && names(cond))
}

/// The players "the attacking player" can refer to for an ability (CR 506.2, 805.10c),
/// in seat order with the player representing the turn first. Without shared team turns,
/// the active player. With them, it's one specific attacking player: if the ability is an
/// ability of a blocking creature, or refers to one (the creature whose blocking or
/// damage triggered it), the controller of the attacking creature that blocking creature
/// is blocking (or was, as it last existed, if it left the battlefield); several when it
/// blocks creatures of different attacking players. Otherwise every attacking player.
/// Each blocking creature determines its own (an ability that triggers for each blocker
/// sees its own creature in its event). In an ability that triggers whenever a player
/// attacks (someone), it is the player whose attack made it trigger (CR 508.3d-e).
pub fn attacking_player_candidates(g: &Game, ctx: &Ctx) -> Vec<PlayerId> {
    if !g.uses_shared_team_turns() {
        return vec![g.turn.active];
    }
    if let Some(p) = ctx.event.as_ref().and_then(|e| e.attacking_player) {
        return vec![p];
    }
    let attacking: Vec<PlayerId> = crate::combat::attacking_players(g)
        .into_iter()
        .filter(|p| g.player(*p).in_game())
        .collect();
    let Some(combat) = g.combat.as_ref() else {
        return attacking;
    };
    // The blocking creature the ability belongs to or refers to.
    let blocked_by = |b: ObjectId| -> Vec<ObjectId> {
        if g.is_live(b) {
            combat.blocking(b)
        } else {
            combat
                .block_history
                .iter()
                .filter(|(x, _)| *x == b)
                .map(|(_, a)| *a)
                .collect()
        }
    };
    let referred = ctx
        .event
        .as_ref()
        .and_then(|e| e.object)
        .into_iter()
        .chain(ctx.source);
    for b in referred {
        let blocked = blocked_by(b);
        if blocked.is_empty() {
            continue;
        }
        let controllers: Vec<PlayerId> = attacking
            .iter()
            .copied()
            .filter(|p| blocked.iter().any(|a| g.obj(*a).controller == *p))
            .collect();
        if !controllers.is_empty() {
            return controllers;
        }
    }
    attacking
}

/// CR 805.10c: an ability that refers to "the attacking player" refers to one specific
/// attacking player; if several could be meant, its controller chooses one as its effect
/// is applied.
pub fn choose_attacking_player(g: &mut Game, body: &Body, ctx: &mut Ctx) {
    if !g.uses_shared_team_turns() || ctx.vars.contains_key(&ATTACKING_PLAYER_VAR) {
        return;
    }
    // `PlayerRef::AttackingPlayer`, a bare string; `Filter::AttackingPlayer(..)` ("attacking
    // [a player]"), a key, refers to no attacking player.
    let name = "\"AttackingPlayer\"";
    let mentions = serde_json::to_string(body).is_ok_and(|j| {
        j.match_indices(name)
            .any(|(i, _)| !j[i + name.len()..].starts_with(':'))
    });
    if !mentions {
        return;
    }
    let candidates = attacking_player_candidates(g, ctx);
    let chosen = choose_one_attacking_player(g, ctx.controller, ctx.source, &candidates);
    if let Some(p) = chosen {
        ctx.set_var(ATTACKING_PLAYER_VAR, vec![Entity::Player(p)]);
    }
}

/// The attacking player `controller` chooses among `candidates` for their spell or
/// ability (CR 805.10c's last sentence); no choice if there's only one.
pub fn choose_one_attacking_player(
    g: &mut Game,
    controller: PlayerId,
    source: Option<ObjectId>,
    candidates: &[PlayerId],
) -> Option<PlayerId> {
    if candidates.len() < 2 {
        return candidates.first().copied();
    }
    g.ask_entities(
        controller,
        source,
        "Choose the attacking player this refers to",
        candidates.iter().map(|p| Entity::Player(*p)).collect(),
        1,
        1,
    )
    .first()
    .and_then(|e| e.player())
    .filter(|p| candidates.contains(p))
    .or(Some(candidates[0]))
}

impl Game {
    /// Whether the game uses the shared team turns option (CR 805).
    pub fn uses_shared_team_turns(&self) -> bool {
        crate::combat::shared_team_turns(self)
    }

    /// The players whose turn it is: the active player, or with shared team turns every
    /// player still in the game on the active team (CR 805.4a), in seat order.
    pub fn active_players(&self) -> Vec<PlayerId> {
        let a = self.turn.active;
        if !self.uses_shared_team_turns() {
            return vec![a];
        }
        let team = self.player(a).team;
        let mut v: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|p| p.team == team && (p.in_game() || p.id == a))
            .map(|p| p.id)
            .collect();
        // The player representing the turn first.
        v.retain(|p| *p != a);
        v.insert(0, a);
        v
    }

    /// Whether it's `p`'s turn: `p` is the active player or, with shared team turns, on the
    /// active team (CR 805.4a).
    pub fn is_active_player(&self, p: PlayerId) -> bool {
        p == self.turn.active
            || (self.uses_shared_team_turns()
                && self.player(p).team == self.player(self.turn.active).team
                && self.player(p).in_game())
    }

    /// Whether it's the turn of an opponent of `p` (CR 102.3: not of a teammate, in a game
    /// between teams whose players take turns of their own) within `p`'s range of influence
    /// (CR 801.11).
    pub fn is_opponents_turn(&self, p: PlayerId) -> bool {
        let active = self.turn.active;
        self.are_opponents(p, active)
            && crate::multiplayer::range::sees_player(self, p, None, active)
    }

    /// Who takes the turn after `after`'s: the next player in turn order still in the game
    /// or, with shared team turns, the first player of the next team in turn order
    /// (CR 805.4).
    pub fn next_turn_player(&self, after: PlayerId) -> PlayerId {
        if !self.uses_shared_team_turns() {
            return self.next_player(after);
        }
        let n = self.players.len();
        let team = self.player(after).team;
        for i in 1..=n {
            let q = self.seat_in_turn_order(after, i);
            if self.player(q).in_game() && self.player(q).team != team {
                return q;
            }
        }
        self.next_player(after)
    }

    /// Each team's primary player (CR 805.2), in the order the teams first appear in seat
    /// order: the team's representative, who takes the team's turns and makes the team's
    /// choices when its players can't agree.
    pub fn team_representatives(&self) -> Vec<PlayerId> {
        let mut seen = Vec::new();
        let mut out = Vec::new();
        for p in &self.players {
            if !seen.contains(&p.team) {
                seen.push(p.team);
                out.push(self.primary_player(p.id));
            }
        }
        out
    }

    /// The primary player of `p`'s team (CR 805.2): the player seated in the team's
    /// rightmost seat from its perspective.
    pub fn primary_player(&self, p: PlayerId) -> PlayerId {
        crate::multiplayer::setup::primary_player(self, p)
    }

    /// Groups of players who put their triggered abilities on the stack together, in
    /// order, each with the player who chooses the order: every player on their own in
    /// APNAP order (CR 603.3b) or, with shared team turns, the active team's players, then
    /// each nonactive team's in turn order, each team ordering all of its members'
    /// abilities as it likes — its primary player deciding (CR 805.7, 805.2).
    pub fn trigger_groups(&self) -> Vec<(PlayerId, Vec<PlayerId>)> {
        let order = self.apnap();
        if !self.uses_shared_team_turns() {
            return order.into_iter().map(|p| (p, vec![p])).collect();
        }
        let mut groups: Vec<(PlayerId, Vec<PlayerId>)> = Vec::new();
        for p in order {
            let team = self.player(p).team;
            match groups
                .iter_mut()
                .find(|(c, _)| self.player(*c).team == team)
            {
                Some((_, v)) => v.push(p),
                None => groups.push((p, vec![p])),
            }
        }
        for (chooser, members) in groups.iter_mut() {
            let primary = self.primary_player(members[0]);
            if members.contains(&primary) {
                *chooser = primary;
            }
        }
        groups
    }

    /// The order in which players act while starting the game: the starting player, who is
    /// the active player, then the others in turn order (CR 101.4e, 103.5, 103.6). With
    /// shared team turns, every player on the starting team first, then the players on
    /// each other team in turn order (CR 103.5d, 103.6c).
    pub fn pregame_order(&self) -> Vec<PlayerId> {
        let order = self.apnap();
        if !self.uses_shared_team_turns() {
            return order;
        }
        let mut teams: Vec<u8> = Vec::new();
        for p in &order {
            let t = self.player(*p).team;
            if !teams.contains(&t) {
                teams.push(t);
            }
        }
        teams
            .into_iter()
            .flat_map(|t| {
                order
                    .iter()
                    .copied()
                    .filter(move |p| self.player(*p).team == t)
            })
            .collect()
    }
}
