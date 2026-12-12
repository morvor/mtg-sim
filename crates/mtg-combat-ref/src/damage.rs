//! The combat damage step (CR 510): which creatures assign combat damage in which step
//! (510.4, 702.4, 702.7), each one's assignment options (510.1a-d, 702.19 trample,
//! 702.2c deathtouch, 702.22j-k banding), validation of a player's total assignment
//! (510.1e), and the results of the damage dealt (510.2, 120.3, 702.15 lifelink).
//!
//! The damage dealt is the damage assigned as modified by the prevention and replacement
//! effects [`crate::replace`] models (protection, prevention, shields, doubling, "plus N"),
//! with the choices of order they leave to the affected players. Triggered abilities and
//! state-based actions are out of scope.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::combat::{Combat, Removal};
use crate::error::CombatError;
use crate::model::{Ability, CardType, Effect, ObjectId, Permanent, PlayerId, State, Target};
use crate::policy::{Answer, Decision, Policy};
use crate::replace::{damage_choices, DamageEffectsRequest, DamageOutcome, Dealt};

/// Which combat damage step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageStep {
    /// The only combat damage step: no attacking or blocking creature had first strike or
    /// double strike as the step began.
    Only,
    /// The first-strike combat damage step (510.4).
    FirstStrike,
    /// The second combat damage step after a first-strike one. `had_first_strike` lists
    /// the attacking and blocking creatures that had first strike or double strike as the
    /// first combat damage step began.
    Second { had_first_strike: Vec<ObjectId> },
}

/// Whether the combat damage step beginning now is a first-strike step (510.4): at least
/// one attacking or blocking creature has first strike or double strike.
pub fn has_first_strike_step(state: &State, combat: &Combat) -> bool {
    let (combat, _) = combat.normalized(state);
    in_combat(&combat).iter().any(|id| {
        state
            .permanent(*id)
            .is_some_and(|p| p.first_strike() || p.double_strike())
    })
}

fn in_combat(combat: &Combat) -> Vec<ObjectId> {
    let mut v: Vec<ObjectId> = combat.attackers.iter().map(|a| a.id).collect();
    v.extend(combat.blockers.iter().map(|b| b.id));
    v
}

/// The attacking and blocking creatures that assign combat damage in `step` (510.4,
/// 702.4b-d, 702.7b-c). The combat is normalized first (506.4).
pub fn participants(state: &State, combat: &Combat, step: &DamageStep) -> Vec<ObjectId> {
    let (combat, _) = combat.normalized(state);
    in_combat(&combat)
        .into_iter()
        .filter(|id| {
            let Some(p) = state.permanent(*id) else {
                return false;
            };
            match step {
                DamageStep::Only => true,
                DamageStep::FirstStrike => p.first_strike() || p.double_strike(),
                DamageStep::Second { had_first_strike } => {
                    !had_first_strike.contains(id) || p.double_strike()
                }
            }
        })
        .collect()
}

/// Whether the source is an attacking or a blocking creature.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Attacker,
    Blocker,
}

/// 702.19c: a creature with trample over planeswalkers attacking a planeswalker may assign
/// damage to that planeswalker's controller once the planeswalker is assigned damage at
/// least equal to its loyalty.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OverPlaneswalker {
    pub planeswalker: ObjectId,
    pub loyalty: i64,
    pub controller: PlayerId,
}

/// One creature's combat damage to assign, and its options.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceOptions {
    pub source: ObjectId,
    pub role: Role,
    pub controller: PlayerId,
    /// The player who assigns this creature's damage (its controller, or by 702.22j-k the
    /// other player).
    pub chooser: PlayerId,
    /// The combat damage to assign (510.1a), always > 0.
    pub amount: u32,
    /// Everything damage may be assigned to.
    pub recipients: Vec<Target>,
    /// For an attacking creature, the creatures blocking it. Damage to any recipient that
    /// isn't one of them (trample) is legal only if each of them is assigned lethal
    /// damage (702.19b).
    pub blockers: Vec<ObjectId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_planeswalker: Option<OverPlaneswalker>,
    pub deathtouch: bool,
    /// "as though it weren't blocked": all damage may instead go to this.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub as_though_unblocked: Option<Target>,
    /// Cunning Giant: instead of its normal assignment, all its damage may go to one of these
    /// (creatures its defending player controls).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternative_recipients: Vec<Target>,
    /// "as though it weren't blocked" while it's attacking nothing (the planeswalker or
    /// battle it attacked was removed from combat, 506.4c): an unblocked creature attacking
    /// nothing assigns no combat damage (510.1b), so it may instead assign none (an answer
    /// with `as_though_unblocked` and no damage).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_though_unblocked_assigns_nothing: bool,
}

impl SourceOptions {
    /// Whether there is exactly one possible assignment.
    pub fn forced(&self) -> bool {
        self.recipients.len() == 1
            && self.alternative_recipients.is_empty()
            && self.as_though_unblocked.is_none()
            && !self.as_though_unblocked_assigns_nothing
    }
}

/// Damage assigned to one recipient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DamageAmount {
    pub to: Target,
    pub amount: u32,
}

/// How one creature's combat damage is assigned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceAssignment {
    pub source: ObjectId,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub as_though_unblocked: bool,
    pub damage: Vec<DamageAmount>,
}

/// One player's announcement of how the creatures they assign for assign their combat
/// damage.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub sources: Vec<SourceAssignment>,
}

impl Assignment {
    /// Builds an assignment from `(source, [(recipient, amount)])` pairs.
    pub fn of(items: &[(ObjectId, &[(Target, u32)])]) -> Assignment {
        Assignment {
            sources: items
                .iter()
                .map(|(s, d)| SourceAssignment {
                    source: *s,
                    as_though_unblocked: false,
                    damage: d
                        .iter()
                        .map(|(to, amount)| DamageAmount {
                            to: *to,
                            amount: *amount,
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    /// The damage assigned by `source` to `to`.
    pub fn amount(&self, source: ObjectId, to: Target) -> u32 {
        self.sources
            .iter()
            .filter(|s| s.source == source)
            .flat_map(|s| s.damage.iter())
            .filter(|d| d.to == to)
            .map(|d| d.amount)
            .sum()
    }
}

/// A decision: one player (under shared team turns, one team: 805.10f) announces how each
/// creature they assign for assigns its combat damage (510.1, 510.1e: the total is
/// checked).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssignmentRequest {
    pub step: DamageStep,
    /// The announcing player: the first of `players`.
    pub chooser: PlayerId,
    /// The players announcing together: `chooser` alone, or under shared team turns the
    /// whole team, in APNAP order. Each source's own `chooser` says whose choice it is.
    pub players: Vec<PlayerId>,
    /// Sorted by source id.
    pub sources: Vec<SourceOptions>,
    /// Damage already announced this step by players who announced earlier; counted when
    /// checking lethal damage for trample (702.19b) and loyalty (702.19c).
    pub prior: Vec<SourceAssignment>,
    /// A legal answer: the first-legal policy's.
    pub default: Assignment,
}

/// Why an attacking or blocking creature assigns no combat damage this step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoDamageReason {
    /// 510.1a: it would assign 0 or less.
    NoPower,
    /// "assigns no combat damage"
    AssignsNoCombatDamage,
    /// 510.1b: unblocked but attacking nothing.
    NotAttackingAnything,
    /// 510.1c: blocked, no creatures blocking it now, and no trample.
    NoBlockers,
    /// 510.1d: blocking, but no creatures it blocks remain.
    BlockingNothing,
    /// 800.4e: unblocked, attacking a player who has left the game (not among the state's
    /// players): combat damage isn't assigned to that player.
    PlayerLeftTheGame,
}

/// A creature that assigns no combat damage this step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct NoDamage {
    pub source: ObjectId,
    pub reason: NoDamageReason,
}

/// A result of damage (120.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DamageResult {
    /// 120.3a
    LifeLoss { player: PlayerId, amount: u32 },
    /// 120.3b (infect)
    PoisonFromInfect { player: PlayerId, amount: u32 },
    /// 120.3g (toxic: the total toxic value, per combat damage event to a player)
    PoisonFromToxic { player: PlayerId, amount: u32 },
    /// 120.3c (`amount` is the damage; no more counters than the planeswalker has are
    /// removed)
    LoyaltyRemoved { permanent: ObjectId, amount: u32 },
    /// 120.3h (as above, for defense counters)
    DefenseRemoved { permanent: ObjectId, amount: u32 },
    /// 120.3d (wither/infect)
    MinusCounters { permanent: ObjectId, amount: u32 },
    /// 120.3e
    DamageMarked { permanent: ObjectId, amount: u32 },
}

/// Combat damage dealt by one source to one recipient.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DamageEvent {
    pub source: ObjectId,
    pub to: Target,
    /// The damage dealt (after prevention and replacement effects).
    pub amount: u32,
    /// The combat damage assigned (before them).
    pub assigned: u32,
    pub deathtouch: bool,
    pub results: Vec<DamageResult>,
}

/// Life gained because of lifelink: one event per source (702.15b, 702.15e).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifeGain {
    pub source: ObjectId,
    pub player: PlayerId,
    pub amount: u32,
}

/// What happened in one combat damage step.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StepResult {
    pub step: DamageStep,
    /// Removals from combat the state implied as the step began (506.4).
    pub removed_from_combat: Vec<Removal>,
    /// The creatures that assign combat damage in this step (whether or not they end up
    /// with any to assign).
    pub participants: Vec<ObjectId>,
    pub no_damage: Vec<NoDamage>,
    /// Each decision asked and the (validated, completed) answer.
    pub decisions: Vec<(AssignmentRequest, Assignment)>,
    /// For each recipient some prevention or replacement effect applied to: the choice
    /// (every legal outcome) and the outcome taken (asked of the policy only when there were
    /// several), in the order the choices are made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub damage_effects: Vec<(DamageEffectsRequest, DamageOutcome)>,
    /// All combat damage dealt simultaneously (510.2).
    pub events: Vec<DamageEvent>,
    pub life_gained: Vec<LifeGain>,
}

fn perm(state: &State, id: ObjectId) -> Result<&Permanent, CombatError> {
    state
        .permanent(id)
        .ok_or_else(|| CombatError::InvalidState(format!("no permanent {id}")))
}

/// The combat damage a creature assigns (510.1a and "assigns combat damage equal to its
/// toughness"), if positive.
fn damage_amount(p: &Permanent) -> Result<u32, NoDamageReason> {
    if p.has_ability(&Ability::AssignsNoCombatDamage) {
        return Err(NoDamageReason::AssignsNoCombatDamage);
    }
    let n = if p.has_ability(&Ability::AssignsDamageEqualToToughness) {
        p.toughness
    } else {
        p.power
    };
    if n <= 0 {
        Err(NoDamageReason::NoPower)
    } else {
        Ok(n as u32)
    }
}

/// 702.22j/k: whether a group of creatures (the blockers of an attacker, or the attackers a
/// blocker blocks) lets the other player assign: one has banding, or one has "bands with
/// other [quality]", has the quality, and another one has it too. Returns the member that
/// does it.
fn banding_member(state: &State, group: &[ObjectId]) -> Option<ObjectId> {
    let members: Vec<&Permanent> = group.iter().filter_map(|id| state.permanent(*id)).collect();
    if let Some(m) = members.iter().find(|m| m.banding()) {
        return Some(m.id);
    }
    members.iter().find_map(|m| {
        m.abilities.iter().find_map(|a| match a {
            Ability::BandsWithOther(q) if q.matches(m) => members
                .iter()
                .any(|o| o.id != m.id && q.matches(o))
                .then_some(m.id),
            _ => None,
        })
    })
}

fn attacked_planeswalker(state: &State, t: Option<Target>) -> Option<&Permanent> {
    match t {
        Some(Target::Permanent(id)) => state.permanent(id).filter(|p| p.is(CardType::Planeswalker)),
        _ => None,
    }
}

/// The options of one participant, or why it assigns no damage, with the player who makes
/// its assignment: by 510.1 its controller; by 702.22j-k the other player; for a creature
/// attacking a player who has Defensive Formation's effect, that player.
fn source_options(
    state: &State,
    combat: &Combat,
    id: ObjectId,
) -> Result<Result<SourceOptions, NoDamageReason>, CombatError> {
    let mut r = base_source_options(state, combat, id)?;
    if let (Ok(o), Some(a)) = (&mut r, combat.attacker(id)) {
        for e in &state.effects {
            if let Effect::AssignsAttackersDamage { player } = e {
                if a.target == Some(Target::Player(*player)) {
                    o.chooser = *player;
                }
            }
        }
    }
    Ok(r)
}

fn base_source_options(
    state: &State,
    combat: &Combat,
    id: ObjectId,
) -> Result<Result<SourceOptions, NoDamageReason>, CombatError> {
    let p = perm(state, id)?;
    let amount = match damage_amount(p) {
        Ok(n) => n,
        Err(r) => return Ok(Err(r)),
    };
    let base = SourceOptions {
        source: id,
        role: Role::Attacker,
        controller: p.controller,
        chooser: p.controller,
        amount,
        recipients: vec![],
        blockers: vec![],
        over_planeswalker: None,
        deathtouch: p.deathtouch(),
        alternative_recipients: vec![],
        as_though_unblocked: None,
        as_though_unblocked_assigns_nothing: false,
    };
    // 800.4e: combat damage isn't assigned to a player who has left the game.
    let in_game = |t: &Target| match t {
        Target::Player(pl) => state.player(*pl).is_some(),
        Target::Permanent(_) => true,
    };
    if let Some(a) = combat.attacker(id) {
        let top = p.trample_over_planeswalkers();
        let trample = p.trample() || top;
        let blockers = combat.blockers_of(id);
        let over = |t: Option<Target>| {
            attacked_planeswalker(state, t)
                .filter(|_| top)
                .map(|pw| OverPlaneswalker {
                    planeswalker: pw.id,
                    loyalty: pw.loyalty,
                    controller: pw.controller,
                })
        };
        // 702.19e: trample over planeswalkers, attacking a planeswalker removed from combat.
        // Whether it was attacking a planeswalker: as recorded, or else (unknown) assumed
        // when the removed target isn't on the battlefield as a non-planeswalker battle.
        let was_pw = match (a.attacked_planeswalker, a.original_target) {
            (Some(b), _) => b,
            (None, Some(Target::Permanent(o))) => !state
                .permanent(o)
                .is_some_and(|x| x.is(CardType::Battle) && !x.is(CardType::Planeswalker)),
            _ => false,
        };
        let removed_pw_defender = if top && a.target.is_none() && was_pw {
            combat.defending_player(state, id).map(Target::Player)
        } else {
            None
        };
        // Outmaneuver: a blocked creature that must assign as though unblocked assigns as an
        // unblocked one (its rulings: to the planeswalker it attacks; even with no blockers).
        if !combat.is_blocked(id) || p.has_ability(&Ability::AssignsAsThoughUnblocked) {
            let mut o = base;
            if !combat.is_blocked(id)
                && p.has_ability(&Ability::MayAssignToDefendingPlayersCreature)
            {
                if let Some(d) = combat.defending_player(state, id) {
                    o.alternative_recipients = state
                        .permanents
                        .iter()
                        .filter(|x| x.controller == d && x.is_creature())
                        .map(|x| Target::Permanent(x.id))
                        .collect();
                }
            }
            let alternatives = !o.alternative_recipients.is_empty();
            match a.target {
                Some(t) if !in_game(&t) => return Ok(Err(NoDamageReason::PlayerLeftTheGame)),
                Some(t) => {
                    o.recipients.push(t);
                    if let Some(op) = over(a.target) {
                        o.recipients.push(Target::Player(op.controller));
                        o.over_planeswalker = Some(op);
                    }
                }
                None => match removed_pw_defender {
                    Some(d) if !in_game(&d) && !alternatives => {
                        return Ok(Err(NoDamageReason::PlayerLeftTheGame))
                    }
                    Some(d) if in_game(&d) => o.recipients.push(d),
                    // Attacking nothing: no normal assignment (510.1b), but Cunning Giant's
                    // alternative stays (reading 29).
                    _ if alternatives => {}
                    _ => return Ok(Err(NoDamageReason::NotAttackingAnything)),
                },
            }
            return Ok(Ok(o));
        }
        let mut o = base;
        o.blockers = blockers.clone();
        if p.has_ability(&Ability::MayAssignAsThoughUnblocked) {
            match a.target.or(removed_pw_defender) {
                Some(t) if in_game(&t) => o.as_though_unblocked = Some(t),
                // As an unblocked creature it would assign no combat damage (510.1b,
                // 800.4e).
                _ => o.as_though_unblocked_assigns_nothing = true,
            }
        }
        if let Some(b) = banding_member(state, &blockers) {
            // 702.22j: the defending player divides it among the creatures blocking it. The
            // defending player for this attacker (508.5, 805.10e) controls the banding
            // blocker, or is its teammate under shared team turns.
            o.chooser = match combat.defending_player(state, id) {
                Some(d) => d,
                None => perm(state, b)?.controller,
            };
            o.recipients = blockers.iter().map(|b| Target::Permanent(*b)).collect();
        } else {
            o.recipients = blockers.iter().map(|b| Target::Permanent(*b)).collect();
            if trample {
                // An attacked planeswalker that is also one of its blockers (a creature
                // planeswalker) is one recipient.
                let push = |o: &mut SourceOptions, t: Target| {
                    if in_game(&t) && !o.recipients.contains(&t) {
                        o.recipients.push(t);
                    }
                };
                match a.target {
                    Some(t) => {
                        push(&mut o, t);
                        if let Some(op) = over(a.target) {
                            push(&mut o, Target::Player(op.controller));
                            o.over_planeswalker = Some(op);
                        }
                    }
                    None => {
                        if let Some(d) = removed_pw_defender {
                            push(&mut o, d);
                        }
                    }
                }
            }
        }
        if o.recipients.is_empty() && o.as_though_unblocked.is_none() {
            return Ok(Err(NoDamageReason::NoBlockers));
        }
        return Ok(Ok(o));
    }
    if let Some(b) = combat.blocker(id) {
        let blocking: Vec<ObjectId> = b
            .blocking
            .iter()
            .copied()
            .filter(|a| combat.is_attacking(*a))
            .collect();
        if blocking.is_empty() {
            return Ok(Err(NoDamageReason::BlockingNothing));
        }
        let mut o = base;
        o.role = Role::Blocker;
        if let Some(a) = banding_member(state, &blocking) {
            // 702.22k: the active player divides it among the creatures it's blocking.
            o.chooser = perm(state, a)?.controller;
        }
        o.recipients = blocking.iter().map(|a| Target::Permanent(*a)).collect();
        return Ok(Ok(o));
    }
    Err(CombatError::InvalidState(format!(
        "{id} is neither attacking nor blocking"
    )))
}

/// Damage totals over a set of assignments: what each recipient is assigned, and which
/// creatures are assigned damage by a source with deathtouch.
struct Totals {
    to: BTreeMap<Target, u64>,
    deathtouch_to: Vec<ObjectId>,
}

fn totals<'a>(state: &State, all: impl Iterator<Item = &'a SourceAssignment>) -> Totals {
    let mut t = Totals {
        to: BTreeMap::new(),
        deathtouch_to: vec![],
    };
    for s in all {
        let dt = state.permanent(s.source).is_some_and(|p| p.deathtouch());
        for d in &s.damage {
            *t.to.entry(d.to).or_default() += d.amount as u64;
            if dt && d.amount > 0 {
                if let Target::Permanent(x) = d.to {
                    t.deathtouch_to.push(x);
                }
            }
        }
    }
    t
}

impl Totals {
    fn get(&self, t: Target) -> u64 {
        self.to.get(&t).copied().unwrap_or(0)
    }
    /// 702.19b, 702.2c: whether a creature is assigned lethal damage, counting damage
    /// already marked and all damage assigned to it this step.
    fn lethal(&self, state: &State, creature: ObjectId) -> bool {
        if self.deathtouch_to.contains(&creature) {
            return true;
        }
        match state.permanent(creature) {
            Some(p) => p.damage + self.get(Target::Permanent(creature)) as i64 >= p.toughness,
            None => true,
        }
    }
    /// How much more damage a creature needs to be assigned lethal damage, given a source
    /// with or without deathtouch.
    fn lethal_need(&self, state: &State, creature: ObjectId, deathtouch: bool) -> u64 {
        if self.lethal(state, creature) {
            return 0;
        }
        if deathtouch {
            return 1;
        }
        match state.permanent(creature) {
            Some(p) => (p.toughness - p.damage - self.get(Target::Permanent(creature)) as i64)
                .max(0) as u64,
            None => 0,
        }
    }
}

/// Merges duplicate recipients and drops zero amounts.
fn canonical(s: &SourceAssignment) -> SourceAssignment {
    let mut damage: Vec<DamageAmount> = vec![];
    for d in &s.damage {
        if d.amount == 0 {
            continue;
        }
        match damage.iter_mut().find(|x| x.to == d.to) {
            Some(x) => x.amount += d.amount,
            None => damage.push(d.clone()),
        }
    }
    SourceAssignment {
        source: s.source,
        as_though_unblocked: s.as_though_unblocked,
        damage,
    }
}

/// Completes an answer: sources with exactly one possible assignment may be omitted; the
/// result lists every source of the request in order, canonicalized.
fn complete(request: &AssignmentRequest, answer: &Assignment) -> Result<Assignment, String> {
    for s in &answer.sources {
        if !request.sources.iter().any(|o| o.source == s.source) {
            return Err(format!(
                "source {} isn't one this decision assigns for",
                s.source
            ));
        }
        if answer
            .sources
            .iter()
            .filter(|x| x.source == s.source)
            .count()
            > 1
        {
            return Err(format!("source {} is assigned twice", s.source));
        }
    }
    let mut out = vec![];
    for o in &request.sources {
        match answer.sources.iter().find(|s| s.source == o.source) {
            Some(s) => out.push(canonical(s)),
            None if o.forced() => out.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: false,
                damage: vec![DamageAmount {
                    to: o.recipients[0],
                    amount: o.amount,
                }],
            }),
            None => return Err(format!("no assignment for source {}", o.source)),
        }
    }
    Ok(Assignment { sources: out })
}

/// Checks a player's total damage assignment against 510.1 and 702.19 (510.1e).
/// `answer` may omit forced sources. Returns the completed assignment.
pub fn validate(
    state: &State,
    request: &AssignmentRequest,
    answer: &Assignment,
) -> Result<Assignment, String> {
    let full = complete(request, answer)?;
    let t = totals(state, request.prior.iter().chain(full.sources.iter()));
    for (o, s) in request.sources.iter().zip(full.sources.iter()) {
        // Cunning Giant: all of its damage to one creature defending player controls.
        if !s.as_though_unblocked
            && s.damage.len() == 1
            && s.damage[0].amount == o.amount
            && o.alternative_recipients.contains(&s.damage[0].to)
        {
            continue;
        }
        if s.as_though_unblocked && o.as_though_unblocked.is_none() {
            if !o.as_though_unblocked_assigns_nothing {
                return Err(format!(
                    "source {} can't assign damage as though it weren't blocked",
                    o.source
                ));
            }
            // 510.1b: unblocked and attacking nothing, it assigns no combat damage.
            if !s.damage.is_empty() {
                return Err(format!(
                    "source {} assigning as though unblocked while attacking nothing assigns no damage (510.1b)",
                    o.source
                ));
            }
            continue;
        }
        // 510.1c: a blocked creature with no creatures blocking it any more assigns no
        // combat damage unless it assigns as though it weren't blocked (a choice).
        if o.recipients.is_empty() && !s.as_though_unblocked {
            if !s.damage.is_empty() {
                return Err(format!(
                    "source {} has no creatures blocking it: it assigns no combat damage unless as though unblocked (510.1c)",
                    o.source
                ));
            }
            continue;
        }
        let sum: u64 = s.damage.iter().map(|d| d.amount as u64).sum();
        if sum != o.amount as u64 {
            return Err(format!(
                "source {} must assign exactly {} damage (510.1a), not {sum}",
                o.source, o.amount
            ));
        }
        if s.as_though_unblocked {
            let Some(target) = o.as_though_unblocked else {
                return Err(format!(
                    "source {} can't assign damage as though it weren't blocked",
                    o.source
                ));
            };
            if s.damage.iter().any(|d| d.to != target) {
                return Err(format!(
                    "source {} assigning as though unblocked assigns all its damage to {:?}",
                    o.source, target
                ));
            }
            continue;
        }
        for d in &s.damage {
            if !o.recipients.contains(&d.to) {
                return Err(format!(
                    "source {} can't assign damage to {:?} (510.1b-d, 702.19)",
                    o.source, d.to
                ));
            }
        }
        let beyond_blockers = s.damage.iter().any(|d| match d.to {
            Target::Permanent(x) => !o.blockers.contains(&x),
            Target::Player(_) => true,
        });
        if beyond_blockers {
            if let Some(b) = o.blockers.iter().find(|b| !t.lethal(state, **b)) {
                return Err(format!(
                    "source {} assigns damage beyond its blockers but blocker {b} isn't assigned lethal damage (702.19b)",
                    o.source
                ));
            }
        }
        if let Some(op) = &o.over_planeswalker {
            let to_controller = s
                .damage
                .iter()
                .any(|d| d.to == Target::Player(op.controller));
            let assigned = t.get(Target::Permanent(op.planeswalker)) as i64;
            if to_controller && assigned < op.loyalty {
                return Err(format!(
                    "source {} assigns damage to planeswalker {}'s controller before it's assigned damage equal to its loyalty {} (702.19c)",
                    o.source, op.planeswalker, op.loyalty
                ));
            }
        }
    }
    Ok(full)
}

/// The first-legal policy's answer: each source in id order assigns lethal damage to the
/// creatures it may assign to (in id order), then any excess to what it's attacking
/// (trample; with trample over planeswalkers, the planeswalker up to its loyalty first,
/// then its controller), or else to the first creature.
fn default_assignment(
    state: &State,
    sources: &[SourceOptions],
    prior: &[SourceAssignment],
) -> Assignment {
    let mut done: Vec<SourceAssignment> = vec![];
    for o in sources {
        let mut damage: Vec<DamageAmount> = vec![];
        let mut remaining = o.amount as u64;
        let give = |damage: &mut Vec<DamageAmount>, to: Target, n: u64| {
            if n > 0 {
                damage.push(DamageAmount {
                    to,
                    amount: n as u32,
                });
            }
        };
        let mut as_though = false;
        if o.forced() {
            give(&mut damage, o.recipients[0], remaining);
        } else if o.recipients.is_empty() {
            // Only "as though it weren't blocked" is possible.
            if let Some(t) = o.as_though_unblocked {
                as_though = true;
                give(&mut damage, t, remaining);
            }
        } else {
            let creatures: Vec<ObjectId> = o
                .recipients
                .iter()
                .filter_map(|r| match r {
                    Target::Permanent(x) if o.role == Role::Blocker || o.blockers.contains(x) => {
                        Some(*x)
                    }
                    _ => None,
                })
                .collect();
            let t = totals(state, prior.iter().chain(done.iter()));
            for c in &creatures {
                let n = t.lethal_need(state, *c, o.deathtouch).min(remaining);
                give(&mut damage, Target::Permanent(*c), n);
                remaining -= n;
            }
            let others: Vec<Target> = o
                .recipients
                .iter()
                .copied()
                .filter(|r| match r {
                    Target::Permanent(x) => !creatures.contains(x),
                    Target::Player(_) => true,
                })
                .collect();
            if remaining > 0 {
                if let Some(op) = &o.over_planeswalker {
                    let pw = Target::Permanent(op.planeswalker);
                    let need = (op.loyalty - t.get(pw) as i64).max(0) as u64;
                    let n = need.min(remaining);
                    give(&mut damage, pw, n);
                    remaining -= n;
                    give(&mut damage, Target::Player(op.controller), remaining);
                } else if let Some(first) = others.first() {
                    give(&mut damage, *first, remaining);
                } else if let Some(c) = creatures.first() {
                    give(&mut damage, Target::Permanent(*c), remaining);
                }
            }
        }
        done.push(canonical(&SourceAssignment {
            source: o.source,
            as_though_unblocked: as_though,
            damage,
        }));
    }
    Assignment { sources: done }
}

/// All legal answers to a request, by explicit enumeration (each source's damage divided
/// every possible way among its recipients, plus "as though it weren't blocked"), checked
/// with [`validate`]. Errors if there are more than `cap` combinations to try.
pub fn legal_assignments(
    state: &State,
    request: &AssignmentRequest,
    cap: u128,
) -> Result<Vec<Assignment>, CombatError> {
    let mut per_source: Vec<Vec<SourceAssignment>> = vec![];
    let mut size: u128 = 1;
    for o in &request.sources {
        let mut opts = vec![];
        for split in compositions(o.amount, o.recipients.len()) {
            opts.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: false,
                damage: o
                    .recipients
                    .iter()
                    .zip(split)
                    .filter(|(_, n)| *n > 0)
                    .map(|(to, amount)| DamageAmount { to: *to, amount })
                    .collect(),
            });
        }
        for t in &o.alternative_recipients {
            opts.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: false,
                damage: vec![DamageAmount {
                    to: *t,
                    amount: o.amount,
                }],
            });
        }
        if let Some(t) = o.as_though_unblocked {
            opts.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: true,
                damage: vec![DamageAmount {
                    to: t,
                    amount: o.amount,
                }],
            });
        } else if o.as_though_unblocked_assigns_nothing {
            opts.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: true,
                damage: vec![],
            });
        }
        if o.recipients.is_empty() {
            // Not assigning as though unblocked, with no creatures blocking it: nothing.
            opts.push(SourceAssignment {
                source: o.source,
                as_though_unblocked: false,
                damage: vec![],
            });
        }
        size = size.saturating_mul(opts.len() as u128);
        if size > cap {
            return Err(CombatError::SearchTooLarge { size, cap });
        }
        per_source.push(opts);
    }
    let mut out = vec![];
    let mut idx = vec![0usize; per_source.len()];
    loop {
        let a = Assignment {
            sources: per_source
                .iter()
                .zip(idx.iter())
                .map(|(o, i)| o[*i].clone())
                .collect(),
        };
        if validate(state, request, &a).is_ok() {
            out.push(a);
        }
        // Next combination.
        let mut k = 0;
        loop {
            if k == idx.len() {
                return Ok(out);
            }
            idx[k] += 1;
            if idx[k] < per_source[k].len() {
                break;
            }
            idx[k] = 0;
            k += 1;
        }
    }
}

/// Every way to split `n` into `k` non-negative parts.
fn compositions(n: u32, k: usize) -> Vec<Vec<u32>> {
    if k == 0 {
        return if n == 0 { vec![vec![]] } else { vec![] };
    }
    if k == 1 {
        return vec![vec![n]];
    }
    let mut out = vec![];
    for first in 0..=n {
        for mut rest in compositions(n - first, k - 1) {
            rest.insert(0, first);
            out.push(rest);
        }
    }
    out
}

/// Builds the decisions of one combat damage step, asks the policy, validates the answers
/// and computes the damage dealt. `combat` is first normalized against `state`
/// ([`Combat::normalized`], 506.4).
pub fn damage_step(
    state: &State,
    combat: &Combat,
    step: DamageStep,
    policy: &mut dyn Policy,
) -> Result<StepResult, CombatError> {
    let (combat, removed) = combat.normalized(state);
    for b in &combat.blockers {
        perm(state, b.id)?;
    }
    let parts = participants(state, &combat, &step);
    let mut no_damage = vec![];
    let mut options: Vec<SourceOptions> = vec![];
    for id in &parts {
        match source_options(state, &combat, *id)? {
            Ok(o) => options.push(o),
            Err(reason) => no_damage.push(NoDamage {
                source: *id,
                reason,
            }),
        }
    }
    options.sort_by_key(|o| o.source);
    let mut decisions = vec![];
    let mut announced: Vec<SourceAssignment> = vec![];
    let mut answers: Vec<SourceAssignment> = vec![];
    for players in state.announcement_groups() {
        let mine: Vec<SourceOptions> = options
            .iter()
            .filter(|o| players.contains(&o.chooser))
            .cloned()
            .collect();
        if mine.is_empty() {
            continue;
        }
        let default = default_assignment(state, &mine, &announced);
        let request = AssignmentRequest {
            step: step.clone(),
            chooser: players[0],
            players,
            sources: mine,
            prior: announced.clone(),
            default,
        };
        let index = decisions.len();
        let decision = Decision::AssignCombatDamage(request.clone());
        let answer = policy
            .decide(index, &decision)
            .map_err(CombatError::PolicyFailed)?;
        let Answer::AssignCombatDamage(answer) = answer else {
            return Err(CombatError::IllegalAnswer {
                decision: index,
                reason: "expected a combat damage assignment".into(),
            });
        };
        let full =
            validate(state, &request, &answer).map_err(|reason| CombatError::IllegalAnswer {
                decision: index,
                reason,
            })?;
        announced.extend(full.sources.iter().cloned());
        answers.extend(full.sources.iter().cloned());
        decisions.push((request, full));
    }
    for o in &options {
        if !answers.iter().any(|a| a.source == o.source) {
            return Err(CombatError::InvalidState(format!(
                "chooser {} of source {} is not a player in the game",
                o.chooser, o.source
            )));
        }
    }
    answers.sort_by_key(|a| a.source);
    // 510.2, 120.4b, 616.1: the damage is dealt as modified by prevention and replacement
    // effects, each affected player choosing how they apply, in APNAP order.
    let mut dealt = Dealt::new();
    let mut shields = BTreeMap::new();
    let mut damage_effects = vec![];
    // Decisions are numbered as they're asked; a choice with one outcome isn't asked.
    let mut asked = decisions.len();
    for req in damage_choices(state, &answers)? {
        let outcome = if req.outcomes.len() == 1 {
            req.outcomes[0].clone()
        } else {
            let index = asked;
            asked += 1;
            let decision = Decision::ApplyDamageEffects(req.clone());
            match policy
                .decide(index, &decision)
                .map_err(CombatError::PolicyFailed)?
            {
                Answer::ApplyDamageEffects(o) if req.outcomes.contains(&o) => o,
                other => {
                    return Err(CombatError::IllegalAnswer {
                        decision: index,
                        reason: format!("not one of the legal outcomes: {other:?}"),
                    })
                }
            }
        };
        crate::replace::record(&req, &outcome, &mut dealt, &mut shields);
        damage_effects.push((req, outcome));
    }
    let (events, life_gained) = deal(state, &answers, &dealt);
    Ok(StepResult {
        step,
        removed_from_combat: removed,
        participants: parts,
        no_damage,
        decisions,
        damage_effects,
        events,
        life_gained,
    })
}

/// 510.2, 120.3: the combat damage dealt and its results.
fn deal(
    state: &State,
    answers: &[SourceAssignment],
    modified: &Dealt,
) -> (Vec<DamageEvent>, Vec<LifeGain>) {
    let mut events = vec![];
    let mut gains = vec![];
    for a in answers {
        let Some(src) = state.permanent(a.source) else {
            continue;
        };
        let infect = src.has_ability(&Ability::Infect);
        let wither = src.has_ability(&Ability::Wither);
        let mut total = 0u32;
        for d in &a.damage {
            let assigned = d.amount;
            let amount = modified.get(&(a.source, d.to)).copied().unwrap_or(assigned);
            // 614.7a, 615.6: damage that's all prevented isn't dealt.
            if amount == 0 {
                continue;
            }
            let d = DamageAmount { to: d.to, amount };
            total += d.amount;
            let mut results = vec![];
            match d.to {
                Target::Player(p) => {
                    if infect {
                        results.push(DamageResult::PoisonFromInfect {
                            player: p,
                            amount: d.amount,
                        });
                    } else {
                        results.push(DamageResult::LifeLoss {
                            player: p,
                            amount: d.amount,
                        });
                    }
                    let toxic = src.toxic_total();
                    if toxic > 0 {
                        results.push(DamageResult::PoisonFromToxic {
                            player: p,
                            amount: toxic,
                        });
                    }
                }
                Target::Permanent(x) => {
                    if let Some(r) = state.permanent(x) {
                        if r.is(CardType::Planeswalker) {
                            results.push(DamageResult::LoyaltyRemoved {
                                permanent: x,
                                amount: d.amount,
                            });
                        }
                        if r.is(CardType::Battle) {
                            results.push(DamageResult::DefenseRemoved {
                                permanent: x,
                                amount: d.amount,
                            });
                        }
                        if r.is_creature() {
                            if infect || wither {
                                results.push(DamageResult::MinusCounters {
                                    permanent: x,
                                    amount: d.amount,
                                });
                            } else {
                                results.push(DamageResult::DamageMarked {
                                    permanent: x,
                                    amount: d.amount,
                                });
                            }
                        }
                    }
                }
            }
            events.push(DamageEvent {
                source: a.source,
                to: d.to,
                amount: d.amount,
                assigned,
                deathtouch: src.deathtouch(),
                results,
            });
        }
        if total > 0 && src.has_ability(&Ability::Lifelink) {
            gains.push(LifeGain {
                source: a.source,
                player: src.controller,
                amount: total,
            });
        }
    }
    (events, gains)
}

/// The state after a step's damage: life, poison, loyalty and defense (never below 0: they
/// count counters), marked damage, -1/-1 counters (as lowered power and toughness) and
/// deathtouch marks. No state-based actions are performed.
pub fn apply_step(state: &State, result: &StepResult) -> State {
    let mut s = state.clone();
    for e in &result.events {
        for r in &e.results {
            match r {
                DamageResult::LifeLoss { player, amount } => {
                    if let Some(p) = s.player_mut(*player) {
                        p.life -= *amount as i64;
                    }
                }
                DamageResult::PoisonFromInfect { player, amount }
                | DamageResult::PoisonFromToxic { player, amount } => {
                    if let Some(p) = s.player_mut(*player) {
                        p.poison += *amount as i64;
                    }
                }
                // Loyalty and defense are numbers of counters (306.5c, 310.4c): removing
                // more than there are leaves none.
                DamageResult::LoyaltyRemoved { permanent, amount } => {
                    if let Some(p) = s.permanent_mut(*permanent) {
                        p.loyalty = (p.loyalty - *amount as i64).max(0);
                    }
                }
                DamageResult::DefenseRemoved { permanent, amount } => {
                    if let Some(p) = s.permanent_mut(*permanent) {
                        p.defense = (p.defense - *amount as i64).max(0);
                    }
                }
                DamageResult::MinusCounters { permanent, amount } => {
                    if let Some(p) = s.permanent_mut(*permanent) {
                        p.power -= *amount as i64;
                        p.toughness -= *amount as i64;
                    }
                }
                DamageResult::DamageMarked { permanent, amount } => {
                    if let Some(p) = s.permanent_mut(*permanent) {
                        p.damage += *amount as i64;
                    }
                }
            }
        }
        if e.deathtouch {
            if let Target::Permanent(x) = e.to {
                if let Some(p) = s.permanent_mut(x) {
                    if p.is_creature() {
                        p.deathtouch_damage = true;
                    }
                }
            }
        }
    }
    for g in &result.life_gained {
        if let Some(p) = s.player_mut(g.player) {
            p.life += g.amount as i64;
        }
    }
    // What the prevention shields have left (615.7).
    for (req, outcome) in &result.damage_effects {
        for (sh, left) in req.shields.iter().zip(outcome.shields_left.iter()) {
            if let Some(Effect::PreventionShield { amount, .. }) = s.effects.get_mut(sh.effect) {
                *amount = *left;
            }
        }
    }
    s
}

/// The whole combat damage phase: one step, or a first-strike step and a second step
/// (510.4). Between the steps, `between` may change the state and combat (a harness
/// performs state-based actions there; the reference performs none).
pub fn run_combat_damage(
    state: &State,
    combat: &Combat,
    policy: &mut dyn Policy,
    between: &mut dyn FnMut(&mut State, &mut Combat),
) -> Result<CombatDamage, CombatError> {
    let mut steps = vec![];
    if has_first_strike_step(state, combat) {
        let (c0, _) = combat.normalized(state);
        let had = participants(state, &c0, &DamageStep::FirstStrike);
        let first = damage_step(state, combat, DamageStep::FirstStrike, policy)?;
        let mut s = apply_step(state, &first);
        let mut c = combat.clone();
        steps.push(first);
        between(&mut s, &mut c);
        let second = damage_step(
            &s,
            &c,
            DamageStep::Second {
                had_first_strike: had,
            },
            policy,
        )?;
        let s2 = apply_step(&s, &second);
        steps.push(second);
        Ok(CombatDamage { steps, state: s2 })
    } else {
        let only = damage_step(state, combat, DamageStep::Only, policy)?;
        let s = apply_step(state, &only);
        steps.push(only);
        Ok(CombatDamage { steps, state: s })
    }
}

/// The result of [`run_combat_damage`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CombatDamage {
    pub steps: Vec<StepResult>,
    /// The state after all combat damage (no state-based actions).
    pub state: State,
}
