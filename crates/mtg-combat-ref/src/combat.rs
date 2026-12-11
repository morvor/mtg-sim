//! The combat in progress: attacking and blocking creatures, bands, blocked status, and
//! removal from combat (CR 506.4, 508.1k, 509.1g-h, 702.22).

use serde::{Deserialize, Serialize};

use crate::declare::{AttackDeclaration, BlockDeclaration};
use crate::error::CombatError;
use crate::model::{Ability, CardType, ObjectId, PlayerId, State, Target};

/// An attacking creature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombatAttacker {
    pub id: ObjectId,
    /// What it's attacking now; `None` if that planeswalker or battle was removed from
    /// combat (506.4c).
    #[serde(default)]
    pub target: Option<Target>,
    /// What it was attacking before its target was removed from combat (needed by
    /// 702.19e). Defaults to `target`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_target: Option<Target>,
    /// Whether what it attacks (or attacked) is a planeswalker. Recorded as attackers are
    /// declared; needed by 702.19e once the planeswalker is gone. `None`: read from the
    /// state while the target is on the battlefield.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacked_planeswalker: Option<bool>,
    /// The defending player for this creature (508.5). Defaults to the player it attacks,
    /// the controller of the planeswalker or the protector of the battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defending_player: Option<PlayerId>,
    /// The controller of the planeswalker or battle it attacks, as attackers were declared:
    /// a change of controller removes that permanent from combat (506.4). Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_controller: Option<PlayerId>,
    /// Whether it's a blocked creature (509.1h). `None` before blockers are declared; read
    /// as "has a blocker" when needed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub blocked: Option<bool>,
    /// Its controller as it became an attacking creature; a change removes it from combat
    /// (506.4). Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<PlayerId>,
}

/// A blocking creature.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CombatBlocker {
    pub id: ObjectId,
    /// The attacking creatures it's blocking.
    pub blocking: Vec<ObjectId>,
    /// Its controller as it became a blocking creature (506.4). Optional.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub controller: Option<PlayerId>,
}

/// The combat in progress.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Combat {
    #[serde(default)]
    pub attackers: Vec<CombatAttacker>,
    #[serde(default)]
    pub blockers: Vec<CombatBlocker>,
    /// Attacking bands (702.22c).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bands: Vec<Vec<ObjectId>>,
}

/// Something removed from combat by [`Combat::normalized`], and why (506.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Removal {
    pub id: ObjectId,
    pub reason: String,
}

impl Combat {
    pub fn attacker(&self, id: ObjectId) -> Option<&CombatAttacker> {
        self.attackers.iter().find(|a| a.id == id)
    }
    pub fn blocker(&self, id: ObjectId) -> Option<&CombatBlocker> {
        self.blockers.iter().find(|b| b.id == id)
    }
    pub fn is_attacking(&self, id: ObjectId) -> bool {
        self.attacker(id).is_some()
    }
    /// The creatures currently blocking `attacker`.
    pub fn blockers_of(&self, attacker: ObjectId) -> Vec<ObjectId> {
        let mut v: Vec<ObjectId> = self
            .blockers
            .iter()
            .filter(|b| b.blocking.contains(&attacker))
            .map(|b| b.id)
            .collect();
        v.sort_unstable();
        v
    }
    /// Whether `attacker` is a blocked creature (509.1h: stays blocked even if all its
    /// blockers are removed from combat).
    pub fn is_blocked(&self, attacker: ObjectId) -> bool {
        match self.attacker(attacker) {
            Some(a) => a
                .blocked
                .unwrap_or_else(|| !self.blockers_of(attacker).is_empty()),
            None => false,
        }
    }
    /// The band `id` is in, if any.
    pub fn band_of(&self, id: ObjectId) -> Option<&Vec<ObjectId>> {
        self.bands.iter().find(|b| b.contains(&id))
    }

    /// The defending player for an attacking creature (508.5).
    pub fn defending_player(&self, state: &State, attacker: ObjectId) -> Option<PlayerId> {
        let a = self.attacker(attacker)?;
        a.defending_player.or_else(|| {
            a.target
                .or(a.original_target)
                .and_then(|t| state.defender_of(t))
        })
    }

    /// The combat after a declaration of attackers (508.1k): each declared creature
    /// becomes an attacking creature, with its target, defending player and band. The
    /// declaration should have been checked with [`crate::check_attackers`].
    pub fn from_attack(state: &State, decl: &AttackDeclaration) -> Result<Combat, CombatError> {
        let mut c = Combat::default();
        for a in &decl.attackers {
            let p = state
                .permanent(a.creature)
                .ok_or_else(|| CombatError::InvalidState(format!("no permanent {}", a.creature)))?;
            c.attackers.push(CombatAttacker {
                id: a.creature,
                target: Some(a.target),
                original_target: None,
                attacked_planeswalker: Some(match a.target {
                    Target::Permanent(t) => state
                        .permanent(t)
                        .is_some_and(|x| x.is(CardType::Planeswalker)),
                    Target::Player(_) => false,
                }),
                defending_player: state.defender_of(a.target),
                target_controller: match a.target {
                    Target::Permanent(t) => state.permanent(t).map(|x| x.controller),
                    Target::Player(_) => None,
                },
                blocked: None,
                controller: Some(p.controller),
            });
        }
        c.bands = decl.bands.clone();
        Ok(c)
    }

    /// Adds a declaration of blockers (509.1g-h): each declared creature becomes a blocking
    /// creature blocking the attackers chosen for it and, by 702.22h, every other member
    /// of their bands; every attacker the declaring player(s) could have blocked becomes
    /// blocked or unblocked. The declaration should have been checked with
    /// [`crate::check_blockers`].
    pub fn add_blocks(
        &mut self,
        state: &State,
        decl: &BlockDeclaration,
    ) -> Result<(), CombatError> {
        let declaring = crate::block::declaring_players(state, self, decl)?;
        for b in &decl.blockers {
            let p = state
                .permanent(b.creature)
                .ok_or_else(|| CombatError::InvalidState(format!("no permanent {}", b.creature)))?;
            let mut blocking: Vec<ObjectId> = vec![];
            for a in &b.attackers {
                let members = match self.band_of(*a) {
                    Some(band) => band.clone(),
                    None => vec![*a],
                };
                for m in members {
                    if self.is_attacking(m) && !blocking.contains(&m) {
                        blocking.push(m);
                    }
                }
            }
            self.blockers.push(CombatBlocker {
                id: b.creature,
                blocking,
                controller: Some(p.controller),
            });
        }
        let ids: Vec<ObjectId> = self.attackers.iter().map(|a| a.id).collect();
        for id in ids {
            let relevant = self
                .defending_player(state, id)
                .is_some_and(|d| declaring.contains(&d));
            if relevant {
                let blocked = !self.blockers_of(id).is_empty();
                if let Some(a) = self.attackers.iter_mut().find(|a| a.id == id) {
                    a.blocked = Some(blocked);
                }
            }
        }
        Ok(())
    }

    /// Removes a creature from combat (506.4): it stops being attacking/blocking; blockers
    /// stop blocking it (the attackers they blocked stay blocked, 509.1h); 702.22f it leaves
    /// its band. A removed planeswalker or battle stops being attacked (506.4c).
    pub fn remove(&mut self, id: ObjectId) {
        // Freeze blocked status before blockers change.
        let ids: Vec<ObjectId> = self.attackers.iter().map(|a| a.id).collect();
        for a in ids {
            let b = self.is_blocked(a);
            if let Some(x) = self.attackers.iter_mut().find(|x| x.id == a) {
                if x.blocked.is_none() && b {
                    x.blocked = Some(true);
                }
            }
        }
        self.attackers.retain(|a| a.id != id);
        self.blockers.retain(|b| b.id != id);
        for b in &mut self.blockers {
            b.blocking.retain(|a| *a != id);
        }
        for band in &mut self.bands {
            band.retain(|m| *m != id);
        }
        self.bands.retain(|b| !b.is_empty());
        for a in &mut self.attackers {
            if a.target == Some(Target::Permanent(id)) {
                a.original_target = a.original_target.or(a.target);
                a.target = None;
            }
        }
    }

    /// Applies the removals from combat that the state implies (506.4): attacking or
    /// blocking creatures that left the battlefield, stopped being creatures, became
    /// battles or changed controller; attacked planeswalkers or battles that left, stopped
    /// being planeswalkers/battles (506.4e), changed controller (as recorded in
    /// `target_controller`) or whose controller/protector is no longer the attacker's
    /// defending player. Returns the new combat and what was removed.
    pub fn normalized(&self, state: &State) -> (Combat, Vec<Removal>) {
        let mut c = self.clone();
        // Record defending players before targets can be removed.
        let ids: Vec<ObjectId> = c.attackers.iter().map(|a| a.id).collect();
        for id in &ids {
            let d = c.defending_player(state, *id);
            if let Some(a) = c.attackers.iter_mut().find(|a| a.id == *id) {
                a.defending_player = d;
                if a.attacked_planeswalker.is_none() {
                    if let Some(Target::Permanent(t)) = a.target {
                        if let Some(p) = state.permanent(t) {
                            a.attacked_planeswalker = Some(p.is(CardType::Planeswalker));
                        }
                    }
                }
            }
        }
        let mut removed = vec![];
        let creature_problem = |id: ObjectId, recorded: Option<PlayerId>| -> Option<String> {
            match state.permanent(id) {
                None => Some("left the battlefield".into()),
                Some(p) if !p.is_creature() => Some("stopped being a creature".into()),
                Some(p) if p.is(CardType::Battle) => Some("became a battle".into()),
                Some(p) if recorded.is_some_and(|r| r != p.controller) => {
                    Some("its controller changed".into())
                }
                _ => None,
            }
        };
        let mut gone = vec![];
        for a in &c.attackers {
            if let Some(r) = creature_problem(a.id, a.controller) {
                gone.push((a.id, r));
            }
        }
        for b in &c.blockers {
            if let Some(r) = creature_problem(b.id, b.controller) {
                gone.push((b.id, r));
            }
        }
        // Attacked planeswalkers and battles.
        let mut targets: Vec<(ObjectId, Option<PlayerId>, Option<PlayerId>)> = vec![];
        for a in &c.attackers {
            if let Some(Target::Permanent(t)) = a.target {
                targets.push((t, a.defending_player, a.target_controller));
            }
        }
        for (t, defender, recorded) in targets {
            let reason = match state.permanent(t) {
                None => Some("left the battlefield".to_string()),
                Some(p) if recorded.is_some_and(|r| r != p.controller) => {
                    Some("its controller changed".to_string())
                }
                Some(p) => {
                    let pw_ok =
                        p.is(CardType::Planeswalker) && defender.is_none_or(|d| d == p.controller);
                    let battle_ok =
                        p.is(CardType::Battle) && defender.is_none_or(|d| p.protector == Some(d));
                    if pw_ok || battle_ok {
                        None
                    } else if !p.is(CardType::Planeswalker) && !p.is(CardType::Battle) {
                        Some("stopped being a planeswalker or battle".to_string())
                    } else {
                        Some("its controller or protector changed".to_string())
                    }
                }
            };
            if let Some(r) = reason {
                if !gone.iter().any(|(g, _)| *g == t) {
                    gone.push((t, r));
                }
            }
        }
        for (id, reason) in gone {
            c.remove(id);
            removed.push(Removal { id, reason });
        }
        (c, removed)
    }
}

impl State {
    /// Whether a permanent has an ability (convenience for callers holding an id).
    pub fn has_ability(&self, id: ObjectId, a: &Ability) -> bool {
        self.permanent(id).is_some_and(|p| p.has_ability(a))
    }
}
