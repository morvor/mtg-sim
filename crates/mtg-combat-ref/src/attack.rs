//! Declare attackers: legality of a proposed declaration (CR 508.1).

use std::collections::{BTreeMap, BTreeSet};

use crate::declare::{
    AttackDeclaration, CostPart, DeclarationCheck, DeclaredAttacker, Requirement,
    RequirementStatus, Violation, SEARCH_CAP,
};
use crate::error::CombatError;
use crate::model::{Ability, CardType, Effect, ObjectId, PlayerId, State, Target};

/// Who attacks and who defends this combat.
struct Ctx {
    attacking: Vec<PlayerId>,
    defending: Vec<PlayerId>,
}

fn ctx(state: &State) -> Result<Ctx, CombatError> {
    if state.player(state.active_player).is_none() {
        return Err(CombatError::InvalidState(format!(
            "active player {} is not in the game",
            state.active_player
        )));
    }
    Ok(Ctx {
        attacking: state.attacking_players(),
        defending: state.defending_players()?,
    })
}

/// Restrictions on one creature attacking, independent of the other attackers and of
/// what it attacks (508.1a, 508.1c).
fn creature_problems(state: &State, c: &Ctx, id: ObjectId) -> Result<Vec<Violation>, CombatError> {
    let p = state
        .permanent(id)
        .ok_or_else(|| CombatError::InvalidState(format!("no permanent {id}")))?;
    let mut v = vec![];
    if !c.attacking.contains(&p.controller) {
        v.push(Violation::NotControlledByDeclaringPlayer { creature: id });
    }
    if !p.is_creature() {
        v.push(Violation::NotACreature { creature: id });
    }
    if p.is(CardType::Battle) {
        v.push(Violation::IsBattle { creature: id });
    }
    if p.tapped {
        v.push(Violation::Tapped { creature: id });
    }
    if !p.controlled_since_turn_start && !p.has_ability(&Ability::Haste) {
        v.push(Violation::SummoningSick { creature: id });
    }
    if p.has_ability(&Ability::Defender) && !p.has_ability(&Ability::CanAttackAsThoughNoDefender) {
        v.push(Violation::Defender { creature: id });
    }
    if p.has_ability(&Ability::CantAttack) {
        v.push(Violation::CantAttack { creature: id });
    }
    for (i, e) in state.effects.iter().enumerate() {
        if let Effect::CantAttack(f) = e {
            if f.matches(p) {
                v.push(Violation::CantAttackByEffect {
                    creature: id,
                    effect: i,
                });
            }
        }
    }
    Ok(v)
}

fn target_problem(state: &State, c: &Ctx, id: ObjectId, target: Target) -> Option<Violation> {
    let controller = state.permanent(id)?.controller;
    state
        .attack_target_problem(controller, target, &c.defending)
        .map(|reason| Violation::InvalidAttackTarget {
            creature: id,
            target,
            reason,
        })
}

/// The cost to have `id` attack `target` (508.1h): its own "can't attack unless its
/// controller pays" abilities plus every attack-tax effect covering the target.
pub fn attack_cost(state: &State, id: ObjectId, target: Target) -> u32 {
    attack_cost_parts(state, id, target)
        .iter()
        .map(|(_, n)| n)
        .sum()
}

/// The separate costs that make up [`attack_cost`], each with its amount: every instance
/// of the creature's own "can't attack unless its controller pays" ability and every
/// attack-tax effect covering the target. Parts of zero are left out.
fn attack_cost_parts(state: &State, id: ObjectId, target: Target) -> Vec<(CostPart, u32)> {
    let Some(p) = state.permanent(id) else {
        return vec![];
    };
    let mut out = vec![];
    for (i, a) in p.abilities.iter().enumerate() {
        if let Ability::AttackCost(n) = a {
            out.push((CostPart::Own(i), *n));
        }
    }
    for (i, e) in state.effects.iter().enumerate() {
        if let Effect::AttackCost {
            player,
            planeswalkers,
            amount,
        } = e
        {
            let covered = match target {
                Target::Player(t) => t == *player,
                Target::Permanent(pw) => {
                    *planeswalkers
                        && state.permanent(pw).is_some_and(|x| {
                            x.is(CardType::Planeswalker) && x.controller == *player
                        })
                }
            };
            if covered {
                out.push((CostPart::Effect(i), *amount));
            }
        }
    }
    out.retain(|(_, n)| *n > 0);
    out
}

/// The costs a declaration pays, creature by creature (508.1h): a player is never required
/// to pay a cost to obey more requirements (508.1d), but a cost they pay anyway doesn't
/// excuse them from requirements, so the requirement maximum is taken over the declarations
/// that pay no cost this one doesn't.
type Paid = BTreeMap<ObjectId, BTreeSet<CostPart>>;

fn paid_by(state: &State, decl: &AttackDeclaration) -> Paid {
    let mut paid = Paid::new();
    for a in &decl.attackers {
        paid.entry(a.creature).or_insert_with(|| {
            attack_cost_parts(state, a.creature, a.target)
                .into_iter()
                .map(|(part, _)| part)
                .collect()
        });
    }
    paid
}

/// Restrictions that depend on the whole group of attackers (506.5, "no more than N",
/// 802.3a).
fn group_problems(state: &State, attacks: &[(ObjectId, Target)]) -> Vec<Violation> {
    let mut v = vec![];
    let n = attacks.len() as u32;
    for (id, _) in attacks {
        let Some(p) = state.permanent(*id) else {
            continue;
        };
        if n == 1 && p.has_ability(&Ability::CantAttackAlone) {
            v.push(Violation::CantAttackAlone { creature: *id });
        }
        if n > 1 && p.has_ability(&Ability::CanOnlyAttackAlone) {
            v.push(Violation::CanOnlyAttackAlone { creature: *id });
        }
    }
    for e in &state.effects {
        match e {
            Effect::MaxAttackers(max) if n > *max => v.push(Violation::TooManyAttackers {
                max: *max,
                declared: n,
            }),
            Effect::MaxAttackersAgainst { player, max } => {
                let k = attacks
                    .iter()
                    .filter(|(_, t)| *t == Target::Player(*player))
                    .count() as u32;
                if k > *max {
                    v.push(Violation::TooManyAttackersAgainst {
                        player: *player,
                        max: *max,
                        declared: k,
                    });
                }
            }
            _ => {}
        }
    }
    v
}

/// Every attack requirement in effect (508.1d): one per instance of "attacks each combat
/// if able" on a creature an attacking player controls.
fn requirements(state: &State, c: &Ctx) -> Vec<Requirement> {
    let mut out = vec![];
    for p in &state.permanents {
        if !c.attacking.contains(&p.controller) || !p.is_creature() {
            continue;
        }
        for a in &p.abilities {
            if *a == Ability::AttacksEachCombatIfAble {
                out.push(Requirement::Attacks { creature: p.id });
            }
        }
    }
    out
}

fn obeys(req: &Requirement, attacks: &[(ObjectId, Target)]) -> bool {
    match req {
        Requirement::Attacks { creature } => attacks.iter().any(|(c, _)| c == creature),
        _ => false,
    }
}

/// Band legality (508.1e, 702.22c-d).
fn band_problems(state: &State, decl: &AttackDeclaration) -> Vec<Violation> {
    let mut v = vec![];
    let mut seen = BTreeSet::new();
    for band in &decl.bands {
        let mut targets = BTreeSet::new();
        for id in band {
            if !seen.insert(*id) {
                v.push(Violation::BandMemberInTwoBands { creature: *id });
            }
            match decl.attackers.iter().find(|a| a.creature == *id) {
                Some(a) => {
                    targets.insert(a.target);
                }
                None => v.push(Violation::BandMemberNotAttacking { creature: *id }),
            }
        }
        if targets.len() > 1 {
            v.push(Violation::BandSplitTargets { band: band.clone() });
        }
        let members: Vec<_> = band.iter().filter_map(|id| state.permanent(*id)).collect();
        if members.len() != band.len() {
            continue;
        }
        // "one or more attacking creatures with banding and up to one attacking creature
        // without banding (even if it has 'bands with other')"
        let with = members.iter().filter(|m| m.banding()).count();
        let ordinary = with >= 1 && members.len() - with <= 1;
        // "one or more attacking [quality] creatures with 'bands with other [quality]' and
        // any number of other attacking [quality] creatures"
        let quality = members.iter().any(|m| {
            m.abilities.iter().any(|a| match a {
                Ability::BandsWithOther(q) => q.matches(m) && members.iter().all(|o| q.matches(o)),
                _ => false,
            })
        });
        if !ordinary && !quality {
            v.push(Violation::IllegalBand {
                band: band.clone(),
                reason: format!(
                    "{with} member(s) with banding and {} without, and no shared 'bands with other' quality",
                    members.len() - with
                ),
            });
        }
    }
    v
}

/// Checks a proposed declaration of attackers against CR 508.1: 508.1a (who can attack),
/// 508.1b (what they attack), 508.1c (restrictions), 508.1d (requirements, maximized over
/// every restriction-respecting declaration that pays no cost this one doesn't), 508.1e
/// (bands) and 508.1h (total cost against `max_payable`).
pub fn check_attackers(
    state: &State,
    decl: &AttackDeclaration,
) -> Result<DeclarationCheck, CombatError> {
    let c = ctx(state)?;
    let mut v = vec![];
    let mut seen = BTreeSet::new();
    for a in &decl.attackers {
        if !seen.insert(a.creature) {
            v.push(Violation::DeclaredTwice {
                creature: a.creature,
            });
        }
        v.extend(creature_problems(state, &c, a.creature)?);
        if let Some(t) = target_problem(state, &c, a.creature, a.target) {
            v.push(t);
        }
    }
    let attacks: Vec<(ObjectId, Target)> = decl
        .attackers
        .iter()
        .map(|a| (a.creature, a.target))
        .collect();
    v.extend(group_problems(state, &attacks));
    v.extend(band_problems(state, decl));

    let total_cost: u32 = attacks
        .iter()
        .map(|(c, t)| attack_cost(state, *c, *t))
        .sum();
    if let Some(max) = decl.max_payable {
        if total_cost > max {
            v.push(Violation::CostUnaffordable {
                total: total_cost,
                max_payable: max,
            });
        }
    }

    let reqs = requirements(state, &c);
    let statuses: Vec<RequirementStatus> = reqs
        .iter()
        .map(|r| RequirementStatus {
            requirement: r.clone(),
            obeyed: obeys(r, &attacks),
        })
        .collect();
    let obeyed = statuses.iter().filter(|s| s.obeyed).count() as u32;
    let (max, witness) = maximize(state, &c, &reqs, &paid_by(state, decl))?;
    if obeyed < max {
        v.push(Violation::AttackRequirementsNotMaximized {
            obeyed,
            max,
            witness,
        });
    }
    Ok(DeclarationCheck::finish(v, statuses, max, total_cost))
}

/// Every player, planeswalker and battle that could be attacked.
fn possible_targets(state: &State, c: &Ctx) -> Vec<Target> {
    let mut out: Vec<Target> = c.defending.iter().map(|p| Target::Player(*p)).collect();
    for p in &state.permanents {
        if p.is(CardType::Planeswalker) || p.is(CardType::Battle) {
            out.push(Target::Permanent(p.id));
        }
    }
    out
}

/// 508.1d: the most requirements obeyable by a declaration that violates no restriction
/// and pays no cost beyond `paid`, by explicit search. Targets are collapsed into the
/// classes the group restrictions can tell apart (each player some "no more than N can
/// attack [player]" effect names, and everything else), keeping one representative of each.
fn maximize(
    state: &State,
    c: &Ctx,
    reqs: &[Requirement],
    paid: &Paid,
) -> Result<(u32, Vec<DeclaredAttacker>), CombatError> {
    if reqs.is_empty() {
        // Nothing to obey: every declaration obeys the maximum, 0.
        return Ok((0, vec![]));
    }
    let counted: BTreeSet<PlayerId> = state
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::MaxAttackersAgainst { player, .. } => Some(*player),
            _ => None,
        })
        .collect();
    let class = |t: &Target| match t {
        Target::Player(p) if counted.contains(p) => Some(*p),
        _ => None,
    };
    let targets = possible_targets(state, c);
    let mut options: Vec<(ObjectId, Vec<Option<Target>>)> = vec![];
    let mut size: u128 = 1;
    for p in &state.permanents {
        if !c.attacking.contains(&p.controller) {
            continue;
        }
        if !creature_problems(state, c, p.id)?.is_empty() {
            continue;
        }
        let mut opts: Vec<Option<Target>> = vec![None];
        let mut classes = BTreeSet::new();
        let covered = |t: &Target| {
            attack_cost_parts(state, p.id, *t)
                .iter()
                .all(|(part, _)| paid.get(&p.id).is_some_and(|s| s.contains(part)))
        };
        for t in &targets {
            if target_problem(state, c, p.id, *t).is_none()
                && covered(t)
                && classes.insert(class(t))
            {
                opts.push(Some(*t));
            }
        }
        if opts.len() > 1 {
            size = size.saturating_mul(opts.len() as u128);
            options.push((p.id, opts));
        }
    }
    if size > SEARCH_CAP {
        return Err(CombatError::SearchTooLarge {
            size,
            cap: SEARCH_CAP,
        });
    }
    let mut best: (u32, Vec<(ObjectId, Target)>) = (0, vec![]);
    let mut found = false;
    let mut current: Vec<(ObjectId, Target)> = vec![];
    search(
        state,
        reqs,
        &options,
        0,
        &mut current,
        &mut best,
        &mut found,
    );
    let witness = best
        .1
        .into_iter()
        .map(|(creature, target)| DeclaredAttacker { creature, target })
        .collect();
    Ok((best.0, witness))
}

fn search(
    state: &State,
    reqs: &[Requirement],
    options: &[(ObjectId, Vec<Option<Target>>)],
    i: usize,
    current: &mut Vec<(ObjectId, Target)>,
    best: &mut (u32, Vec<(ObjectId, Target)>),
    found: &mut bool,
) {
    if i == options.len() {
        if !group_problems(state, current).is_empty() {
            return;
        }
        let n = reqs.iter().filter(|r| obeys(r, current)).count() as u32;
        if !*found || n > best.0 {
            *best = (n, current.clone());
            *found = true;
        }
        return;
    }
    let (id, opts) = &options[i];
    for o in opts {
        match o {
            None => search(state, reqs, options, i + 1, current, best, found),
            Some(t) => {
                current.push((*id, *t));
                search(state, reqs, options, i + 1, current, best, found);
                current.pop();
            }
        }
    }
}
