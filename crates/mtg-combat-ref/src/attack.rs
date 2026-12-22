//! Declare attackers: legality of a proposed declaration (CR 508.1).

use std::collections::{BTreeMap, BTreeSet};

use crate::cost::Cost;
use crate::declare::{
    cost_problems, AttackDeclaration, CostItem, CostPart, DeclarationCheck, DeclaredAttacker,
    Requirement, RequirementStatus, Violation, SEARCH_CAP,
};
use crate::error::CombatError;
use crate::model::{Ability, CardType, Effect, ObjectId, PlayerId, State, Target, Targets};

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

/// Everything that stops `id` attacking `target` in particular (506.2, 508.1b, 508.1c).
fn target_problems(state: &State, c: &Ctx, id: ObjectId, target: Target) -> Vec<Violation> {
    let Some(p) = state.permanent(id) else {
        return vec![];
    };
    let mut v = vec![];
    if let Some(reason) = state.attack_target_problem(p.controller, target, &c.defending) {
        v.push(Violation::InvalidAttackTarget {
            creature: id,
            target,
            reason,
        });
    }
    for a in &p.abilities {
        match a {
            Ability::CantAttackTargets(ts) if ts.contains(state, target) => {
                v.push(Violation::CantAttackTarget {
                    creature: id,
                    target,
                    effect: None,
                })
            }
            Ability::CantAttackPlayerAttackedThisTurn => {
                if let Target::Player(pl) = target {
                    if p.attacked_players_this_turn.contains(&pl) {
                        v.push(Violation::AlreadyAttackedPlayer {
                            creature: id,
                            player: pl,
                        });
                    }
                }
            }
            _ => {}
        }
    }
    for (i, e) in state.effects.iter().enumerate() {
        if let Effect::CantAttackTarget { creatures, targets } = e {
            if creatures.matches(p) && targets.contains(state, target) {
                v.push(Violation::CantAttackTarget {
                    creature: id,
                    target,
                    effect: Some(i),
                });
            }
        }
    }
    v
}

/// The cost to have `id` attack `target` (508.1h), in mana symbols (for costs of generic
/// mana alone, the generic mana): its own "can't attack unless its controller pays"
/// abilities plus every attack-tax effect covering it. See [`attack_costs`] for the parts.
pub fn attack_cost(state: &State, id: ObjectId, target: Target) -> u32 {
    Cost::sum(attack_cost_parts(state, id, target).iter().map(|(_, c)| c)).mana_symbols()
}

/// The separate costs to have `id` attack `target` (508.1h).
pub fn attack_costs(state: &State, id: ObjectId, target: Target) -> Vec<CostItem> {
    let player = state.permanent(id).map_or(0, |p| p.controller);
    attack_cost_parts(state, id, target)
        .into_iter()
        .map(|(part, cost)| CostItem {
            creature: id,
            player,
            target: Some(target),
            part,
            cost,
        })
        .collect()
}

/// The separate costs to have `id` attack `target`, each with its value: every instance of
/// the creature's own "can't attack unless" ability and every attack-tax effect covering the
/// creature and the target, including costs of {0}.
fn attack_cost_parts(state: &State, id: ObjectId, target: Target) -> Vec<(CostPart, Cost)> {
    let Some(p) = state.permanent(id) else {
        return vec![];
    };
    let mut out = vec![];
    for (i, a) in p.abilities.iter().enumerate() {
        if let Ability::AttackCost(c) = a {
            out.push((CostPart::Own(i), c.clone()));
        }
    }
    for (i, e) in state.effects.iter().enumerate() {
        if let Effect::AttackCost {
            player,
            planeswalkers,
            targets,
            creatures,
            amount,
        } = e
        {
            if !creatures.matches(p) {
                continue;
            }
            let by_player = player.is_some_and(|player| match target {
                Target::Player(t) => t == player,
                Target::Permanent(pw) => {
                    *planeswalkers
                        && state
                            .permanent(pw)
                            .is_some_and(|x| x.is(CardType::Planeswalker) && x.controller == player)
                }
            });
            let by_targets = targets
                .as_ref()
                .is_some_and(|ts| ts.contains(state, target));
            let everything = player.is_none() && targets.is_none();
            if by_player || by_targets || everything {
                out.push((CostPart::Effect(i), amount.clone()));
            }
        }
    }
    // A cost of {0} is still a cost: the player may choose not to pay it (War Tax and War
    // Cadence rulings), so it excuses requirements like any other (reading 26).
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

/// The targets some attack-count restriction names: two of them can't be swapped in the
/// requirement search.
fn counted_targets(state: &State) -> BTreeSet<Target> {
    state
        .effects
        .iter()
        .filter_map(|e| match e {
            Effect::MaxAttackersAgainst { player, .. } => Some(Target::Player(*player)),
            _ => None,
        })
        .collect()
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
        for a in &p.abilities {
            if let Ability::CantAttackUnlessOthersAttack { filter, at_least } = a {
                let others = attacks
                    .iter()
                    .filter(|(o, _)| o != id)
                    .filter(|(o, _)| state.permanent(*o).is_some_and(|x| filter.matches(x)))
                    .count() as u32;
                if others < *at_least {
                    v.push(Violation::CantAttackUnlessOthersAttack { creature: *id });
                }
            }
        }
    }
    for (i, e) in state.effects.iter().enumerate() {
        match e {
            Effect::MaxAttackersAt { targets, max } => {
                let k = attacks
                    .iter()
                    .filter(|(_, t)| targets.contains(state, *t))
                    .count() as u32;
                if k > *max {
                    v.push(Violation::TooManyAttackersAt {
                        effect: i,
                        max: *max,
                        declared: k,
                    });
                }
            }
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

/// Every attack requirement in effect (508.1d), each instance once: "attacks each combat if
/// able" and "attacks [targets] if able" on a creature an attacking player controls, the
/// two requirements of each distinct player who goaded it (701.15b-d), the requirements
/// effects put on matching creatures, and the player-level "must attack [targets] with at
/// least one creature" (Trove of Temptation) for each attacking player it names.
fn requirements(state: &State, c: &Ctx) -> Vec<Requirement> {
    let mut out = vec![];
    let push = |out: &mut Vec<Requirement>, creature: ObjectId, targets: &Targets| {
        out.push(match targets {
            Targets::Any => Requirement::Attacks { creature },
            t => Requirement::AttacksTarget {
                creature,
                targets: t.clone(),
            },
        })
    };
    for p in &state.permanents {
        if !c.attacking.contains(&p.controller) || !p.is_creature() {
            continue;
        }
        for a in &p.abilities {
            match a {
                Ability::AttacksEachCombatIfAble => push(&mut out, p.id, &Targets::Any),
                Ability::AttacksIfAble(t) => push(&mut out, p.id, t),
                Ability::AttacksIfAnotherAttacks(f) => out.push(Requirement::AttacksIf {
                    creature: p.id,
                    if_attacks: f.clone(),
                }),
                _ => {}
            }
        }
        // 701.15d: the same player goading it again creates no additional requirements.
        let goaders: BTreeSet<PlayerId> = p.goaded_by.iter().copied().collect();
        for g in goaders {
            push(&mut out, p.id, &Targets::Any);
            push(&mut out, p.id, &Targets::PlayerOtherThan(vec![g]));
        }
        for e in &state.effects {
            match e {
                Effect::AttackRequirement { creatures, targets } if creatures.matches(p) => {
                    push(&mut out, p.id, targets)
                }
                Effect::AttackRequirementIf {
                    creatures,
                    if_attacks,
                } if creatures.matches(p) => out.push(Requirement::AttacksIf {
                    creature: p.id,
                    if_attacks: if_attacks.clone(),
                }),
                _ => {}
            }
        }
    }
    for e in &state.effects {
        if let Effect::PlayerMustAttack { player, targets } = e {
            if c.attacking.contains(player) {
                out.push(Requirement::PlayerAttacks {
                    player: *player,
                    targets: targets.clone(),
                });
            }
        }
    }
    out
}

/// What a declaration is judged against: the state, who attacks, and the costs the checked
/// declaration pays (508.1d: no other cost is required).
struct Judge<'a> {
    state: &'a State,
    c: &'a Ctx,
    paid: &'a Paid,
}

impl Judge<'_> {
    /// Whether attacking `t` with `id` costs nothing beyond what the checked declaration
    /// pays.
    fn covered(&self, id: ObjectId, t: Target) -> bool {
        attack_cost_parts(self.state, id, t)
            .iter()
            .all(|(part, _)| self.paid.get(&id).is_some_and(|s| s.contains(part)))
    }

    /// The targets `id` may attack without violating a restriction on it alone and without a
    /// cost beyond what the checked declaration pays (none if it can't attack at all).
    fn options(&self, id: ObjectId, targets: &[Target]) -> Vec<Target> {
        if !creature_problems(self.state, self.c, id).is_ok_and(|v| v.is_empty()) {
            return vec![];
        }
        targets
            .iter()
            .copied()
            .filter(|t| {
                target_problems(self.state, self.c, id, *t).is_empty() && self.covered(id, *t)
            })
            .collect()
    }

    /// Whether `id`, not attacking in `attacks`, could join it: it attacks some target it may
    /// attack and the group restrictions still hold (reading 24).
    fn could_join(&self, id: ObjectId, attacks: &[(ObjectId, Target)]) -> bool {
        let targets = possible_targets(self.state, self.c);
        self.options(id, &targets).into_iter().any(|t| {
            let mut more = attacks.to_vec();
            more.push((id, t));
            group_problems(self.state, &more).is_empty()
        })
    }

    fn obeys(&self, req: &Requirement, attacks: &[(ObjectId, Target)]) -> bool {
        let state = self.state;
        match req {
            Requirement::Attacks { creature } => attacks.iter().any(|(c, _)| c == creature),
            Requirement::AttacksTarget { creature, targets } => attacks
                .iter()
                .any(|(c, t)| c == creature && targets.contains(state, *t)),
            Requirement::PlayerAttacks { player, targets } => attacks.iter().any(|(c, t)| {
                state.permanent(*c).is_some_and(|p| p.controller == *player)
                    && targets.contains(state, *t)
            }),
            Requirement::AttacksIf {
                creature,
                if_attacks,
            } => {
                let attacking = attacks.iter().any(|(c, _)| c == creature);
                let condition = attacks.iter().any(|(o, _)| {
                    o != creature && state.permanent(*o).is_some_and(|p| if_attacks.matches(p))
                });
                attacking || !condition || !self.could_join(*creature, attacks)
            }
            _ => false,
        }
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
        v.extend(target_problems(state, &c, a.creature, a.target));
    }
    let attacks: Vec<(ObjectId, Target)> = decl
        .attackers
        .iter()
        .map(|a| (a.creature, a.target))
        .collect();
    v.extend(group_problems(state, &attacks));
    v.extend(band_problems(state, decl));

    let mut seen_cost = BTreeSet::new();
    let costs: Vec<CostItem> = attacks
        .iter()
        .filter(|(c, _)| seen_cost.insert(*c))
        .flat_map(|(c, t)| attack_costs(state, *c, *t))
        .collect();
    let declared: BTreeSet<ObjectId> = attacks.iter().map(|(c, _)| *c).collect();
    let tapped_by_attacking: BTreeSet<ObjectId> = declared
        .iter()
        .copied()
        .filter(|c| !state.has_ability(*c, &Ability::Vigilance))
        .collect();
    v.extend(cost_problems(
        state,
        &costs,
        decl.max_payable,
        &decl.resources,
        &declared,
        &tapped_by_attacking,
    ));

    let reqs = requirements(state, &c);
    let paid = paid_by(state, decl);
    let judge = Judge {
        state,
        c: &c,
        paid: &paid,
    };
    let statuses: Vec<RequirementStatus> = reqs
        .iter()
        .map(|r| RequirementStatus {
            requirement: r.clone(),
            obeyed: judge.obeys(r, &attacks),
        })
        .collect();
    let obeyed = statuses.iter().filter(|s| s.obeyed).count() as u32;
    let (max, witness) = maximize(&judge, &reqs)?;
    if obeyed < max {
        v.push(Violation::AttackRequirementsNotMaximized {
            obeyed,
            max,
            witness,
        });
    }
    Ok(DeclarationCheck::finish(v, statuses, max, costs))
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
/// and pays no cost beyond `paid`, by explicit search over every creature's options (not
/// attacking, or attacking each target it may attack without a cost beyond `paid`).
///
/// For one creature, two targets that nothing can tell apart are interchangeable, so only one
/// of them is kept: the targets are told apart by whether each requirement's target set
/// contains them, by every target an attack-count restriction names ("no more than N
/// creatures can attack [player]") and by whether each "no more than N creatures can attack
/// [targets]" set contains them; restrictions on what that creature may attack and the
/// costs are applied before (a target it can't attack, or only by paying a cost the checked
/// declaration doesn't pay, isn't an option). Swapping one such target for another in a
/// declaration changes no requirement's status and no restriction's verdict, so the maximum
/// is exact.
fn maximize(
    judge: &Judge,
    reqs: &[Requirement],
) -> Result<(u32, Vec<DeclaredAttacker>), CombatError> {
    let (state, c) = (judge.state, judge.c);
    if reqs.is_empty() {
        // Nothing to obey: every declaration obeys the maximum, 0.
        return Ok((0, vec![]));
    }
    let counted: BTreeSet<Target> = counted_targets(state);
    let mut sets: Vec<&Targets> = reqs
        .iter()
        .filter_map(|r| match r {
            Requirement::AttacksTarget { targets, .. }
            | Requirement::PlayerAttacks { targets, .. } => Some(targets),
            _ => None,
        })
        .collect();
    sets.extend(state.effects.iter().filter_map(|e| match e {
        Effect::MaxAttackersAt { targets, .. } => Some(targets),
        _ => None,
    }));
    let class = |t: &Target| -> (Option<Target>, Vec<bool>) {
        (
            counted.contains(t).then_some(*t),
            sets.iter().map(|s| s.contains(state, *t)).collect(),
        )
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
        for t in judge.options(p.id, &targets) {
            if classes.insert(class(&t)) {
                opts.push(Some(t));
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
        judge,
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
    judge: &Judge,
    reqs: &[Requirement],
    options: &[(ObjectId, Vec<Option<Target>>)],
    i: usize,
    current: &mut Vec<(ObjectId, Target)>,
    best: &mut (u32, Vec<(ObjectId, Target)>),
    found: &mut bool,
) {
    if i == options.len() {
        if !group_problems(judge.state, current).is_empty() {
            return;
        }
        let n = reqs.iter().filter(|r| judge.obeys(r, current)).count() as u32;
        if !*found || n > best.0 {
            *best = (n, current.clone());
            *found = true;
        }
        return;
    }
    let (id, opts) = &options[i];
    for o in opts {
        match o {
            None => search(judge, reqs, options, i + 1, current, best, found),
            Some(t) => {
                current.push((*id, *t));
                search(judge, reqs, options, i + 1, current, best, found);
                current.pop();
            }
        }
    }
}
