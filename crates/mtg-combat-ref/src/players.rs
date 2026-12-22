//! Who attacks whom: opponents, teams, defending players, range of influence
//! (CR 506.2, 801, 802, 805).

use crate::error::CombatError;
use crate::model::{CardType, ObjectId, PlayerId, State, Target};

impl State {
    /// Whether two players are opponents (different players not on the same team).
    pub fn opponents(&self, a: PlayerId, b: PlayerId) -> bool {
        if a == b {
            return false;
        }
        match (
            self.player(a).and_then(|p| p.team),
            self.player(b).and_then(|p| p.team),
        ) {
            (Some(x), Some(y)) => x != y,
            _ => true,
        }
    }

    fn seat(&self, p: PlayerId) -> Option<usize> {
        self.players.iter().position(|x| x.id == p)
    }

    /// Whether `other` is within `who`'s range of influence (801.2: measured in seats;
    /// 801.2b: a player is always within their own).
    pub fn in_range(&self, who: PlayerId, other: PlayerId) -> bool {
        if who == other {
            return true;
        }
        let Some(range) = self.player(who).and_then(|p| p.range_of_influence) else {
            return true;
        };
        match (self.seat(who), self.seat(other)) {
            (Some(i), Some(j)) => {
                let n = self.players.len();
                let d = i.abs_diff(j);
                d.min(n - d) as u32 <= range
            }
            _ => false,
        }
    }

    /// 809.3c: with `attack_adjacent_only`, whether `other` is seated immediately next to
    /// `who`.
    fn adjacent_ok(&self, who: PlayerId, other: PlayerId) -> bool {
        if !self.options.attack_adjacent_only {
            return true;
        }
        match (self.seat(who), self.seat(other)) {
            (Some(i), Some(j)) => {
                let n = self.players.len();
                let d = i.abs_diff(j);
                d.min(n - d) == 1
            }
            _ => false,
        }
    }

    /// The attacking players: the active player, or the active team (805.10a).
    pub fn attacking_players(&self) -> Vec<PlayerId> {
        let ap = self.active_player;
        if self.options.shared_team_turns {
            self.players
                .iter()
                .filter(|p| p.id == ap || !self.opponents(ap, p.id))
                .map(|p| p.id)
                .collect()
        } else {
            vec![ap]
        }
    }

    /// The defending players during this combat (506.2, 506.2a, 802.2, 805.10a).
    pub fn defending_players(&self) -> Result<Vec<PlayerId>, CombatError> {
        let ap = self.active_player;
        let opps: Vec<PlayerId> = self
            .players
            .iter()
            .filter(|p| self.opponents(ap, p.id))
            .map(|p| p.id)
            .collect();
        if self.options.attack_left || self.options.attack_right {
            // 803.1: the neighbor in that direction, if an opponent; else nobody.
            let n = self.players.len();
            let Some(i) = self.seat(ap) else {
                return Ok(vec![]);
            };
            if n < 2 {
                return Ok(vec![]);
            }
            let j = if self.options.attack_left {
                (i + 1) % n
            } else {
                (i + n - 1) % n
            };
            let p = self.players[j].id;
            return Ok(if opps.contains(&p) { vec![p] } else { vec![] });
        }
        if self.options.shared_team_turns || self.options.attack_multiple_players {
            return Ok(opps);
        }
        if let Some(d) = self.options.defending_player {
            if !opps.contains(&d) {
                return Err(CombatError::InvalidState(format!(
                    "chosen defending player {d} is not an opponent of the active player"
                )));
            }
            return Ok(vec![d]);
        }
        match opps.as_slice() {
            [one] => Ok(vec![*one]),
            [] => Ok(vec![]),
            _ => Err(CombatError::InvalidState(
                "several opponents: set options.defending_player (506.2a) or a multiplayer option"
                    .into(),
            )),
        }
    }

    /// The player who is "defending" against a creature attacking `target` (508.5): the
    /// player, the planeswalker's controller, or the battle's protector.
    pub fn defender_of(&self, target: Target) -> Option<PlayerId> {
        match target {
            Target::Player(p) => Some(p),
            Target::Permanent(id) => {
                let p = self.permanent(id)?;
                if p.is(CardType::Battle) {
                    p.protector
                } else if p.is(CardType::Planeswalker) {
                    Some(p.controller)
                } else {
                    None
                }
            }
        }
    }

    /// Whether a creature controlled by `attacker` may attack `target` (506.2, 506.3,
    /// 508.1b, 310.9b, 801.3, 802.3). Returns the reason it may not.
    pub fn attack_target_problem(
        &self,
        attacker: PlayerId,
        target: Target,
        defending: &[PlayerId],
    ) -> Option<String> {
        match target {
            Target::Player(p) => {
                if self.player(p).is_none() {
                    return Some(format!("player {p} is not in the game"));
                }
                if !defending.contains(&p) {
                    return Some(format!("player {p} is not a defending player"));
                }
                if !self.in_range(attacker, p) {
                    return Some(format!("player {p} is outside the range of influence"));
                }
                if !self.adjacent_ok(attacker, p) {
                    return Some(format!(
                        "player {p} isn't seated next to the attacking player"
                    ));
                }
                None
            }
            Target::Permanent(id) => {
                let Some(perm) = self.permanent(id) else {
                    return Some(format!("permanent {id} is not on the battlefield"));
                };
                let mut problems = vec![];
                if perm.is(CardType::Planeswalker) {
                    let c = perm.controller;
                    if defending.contains(&c)
                        && self.in_range(attacker, c)
                        && self.adjacent_ok(attacker, c)
                    {
                        return None;
                    }
                    problems.push(format!(
                        "planeswalker {id} isn't controlled by a defending player in range"
                    ));
                }
                if perm.is(CardType::Battle) {
                    match perm.protector {
                        Some(pr)
                            if defending.contains(&pr)
                                && self.in_range(attacker, pr)
                                && self.adjacent_ok(attacker, pr) =>
                        {
                            return None
                        }
                        _ => problems.push(format!(
                            "battle {id} isn't protected by a defending player in range"
                        )),
                    }
                }
                if problems.is_empty() {
                    Some(format!(
                        "permanent {id} is neither a planeswalker nor a battle"
                    ))
                } else {
                    Some(problems.join("; "))
                }
            }
        }
    }

    /// APNAP order (101.4, 802.5): the active player first, then the others in turn order;
    /// under shared team turns the whole active team first (805.6).
    pub fn apnap_order(&self) -> Vec<PlayerId> {
        let ap = self.active_player;
        let n = self.players.len();
        let start = self.seat(ap).unwrap_or(0);
        let in_turn_order: Vec<PlayerId> =
            (0..n).map(|i| self.players[(start + i) % n].id).collect();
        if !self.options.shared_team_turns {
            return in_turn_order;
        }
        let mut out: Vec<PlayerId> = in_turn_order
            .iter()
            .copied()
            .filter(|p| *p == ap || !self.opponents(ap, *p))
            .collect();
        let rest: Vec<PlayerId> = in_turn_order
            .iter()
            .copied()
            .filter(|p| !out.contains(p))
            .collect();
        out.extend(rest);
        out
    }

    /// Who announces combat damage assignments together, in order (510.1, 802.5): each
    /// player in APNAP order; under shared team turns each team as one (805.10f: the active
    /// team announces for every attacking creature, then the defending team for every
    /// blocking creature), the active team first, then the other teams in turn order.
    pub fn announcement_groups(&self) -> Vec<Vec<PlayerId>> {
        let mut groups: Vec<Vec<PlayerId>> = vec![];
        for p in self.apnap_order() {
            let team = self.player(p).and_then(|x| x.team);
            let existing = if self.options.shared_team_turns && team.is_some() {
                groups
                    .iter()
                    .position(|g| self.player(g[0]).and_then(|x| x.team) == team)
            } else {
                None
            };
            match existing {
                Some(i) => groups[i].push(p),
                None => groups.push(vec![p]),
            }
        }
        groups
    }

    /// The lands the player controls.
    pub fn lands_of(&self, player: PlayerId) -> impl Iterator<Item = ObjectId> + '_ {
        self.permanents
            .iter()
            .filter(move |p| p.controller == player && p.is(CardType::Land))
            .map(|p| p.id)
    }
}
