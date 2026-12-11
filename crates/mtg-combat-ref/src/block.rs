//! Declare blockers: legality of a proposed declaration (CR 509.1).

use std::collections::BTreeSet;

use crate::combat::Combat;
use crate::declare::{
    BlockDeclaration, CostPart, DeclarationCheck, DeclaredBlocker, Requirement, RequirementStatus,
    Violation, SEARCH_CAP,
};
use crate::error::CombatError;
use crate::model::{Ability, CardType, Color, Effect, ObjectId, Permanent, PlayerId, State};

/// The players whose creatures this declaration may use (509.1a, 802.4, 805.10d).
pub(crate) fn declaring_players(
    state: &State,
    combat: &Combat,
    decl: &BlockDeclaration,
) -> Result<Vec<PlayerId>, CombatError> {
    let defending = state.defending_players()?;
    if let Some(p) = decl.player {
        if state.options.shared_team_turns {
            // 805.10d: the defending team has one combined block.
            return Ok(defending);
        }
        return Ok(vec![p]);
    }
    if state.options.shared_team_turns || defending.len() <= 1 {
        return Ok(defending);
    }
    // Several defending players and no player named: fine if only one is attacked.
    let attacked: BTreeSet<PlayerId> = combat
        .attackers
        .iter()
        .filter_map(|a| combat.defending_player(state, a.id))
        .collect();
    if attacked.len() <= 1 {
        return Ok(attacked.into_iter().collect());
    }
    Err(CombatError::InvalidState(
        "several defending players are attacked: each declares blockers separately (802.4); set `player`"
            .into(),
    ))
}

struct Ctx<'a> {
    state: &'a State,
    combat: &'a Combat,
    declaring: Vec<PlayerId>,
}

impl<'a> Ctx<'a> {
    fn perm(&self, id: ObjectId) -> Result<&'a Permanent, CombatError> {
        self.state
            .permanent(id)
            .ok_or_else(|| CombatError::InvalidState(format!("no permanent {id}")))
    }

    /// The attacking creatures these players' creatures may block (509.1a, 310.9c,
    /// 802.4a, 805.10d).
    fn relevant(&self, attacker: ObjectId) -> bool {
        self.combat
            .defending_player(self.state, attacker)
            .is_some_and(|d| self.declaring.contains(&d))
    }
}

/// Restrictions on one creature blocking at all (509.1a-b).
fn blocker_problems(c: &Ctx, id: ObjectId) -> Result<Vec<Violation>, CombatError> {
    let p = c.perm(id)?;
    let mut v = vec![];
    if !c.declaring.contains(&p.controller) {
        v.push(Violation::NotControlledByDeclaringPlayer { creature: id });
    }
    if !p.is_creature() {
        v.push(Violation::NotACreature { creature: id });
    }
    if p.is(CardType::Battle) {
        v.push(Violation::IsBattle { creature: id });
    }
    if p.tapped && !p.has_ability(&Ability::CanBlockAsThoughUntapped) {
        v.push(Violation::Tapped { creature: id });
    }
    if p.has_ability(&Ability::CantBlock) {
        v.push(Violation::CantBlock { creature: id });
    }
    for (i, e) in c.state.effects.iter().enumerate() {
        if let Effect::CantBlock(f) = e {
            if f.matches(p) {
                v.push(Violation::CantBlockByEffect {
                    creature: id,
                    effect: i,
                });
            }
        }
    }
    Ok(v)
}

fn shares_color(a: &Permanent, b: &Permanent) -> bool {
    a.colors.iter().any(|c| b.colors.contains(c))
}

/// Restrictions on `blocker` blocking `attacker` (509.1a, 509.1b: evasion abilities are
/// cumulative, so every one is checked).
fn pair_problems(
    c: &Ctx,
    blocker: ObjectId,
    attacker: ObjectId,
) -> Result<Vec<Violation>, CombatError> {
    let mut v = vec![];
    if !c.combat.is_attacking(attacker) {
        v.push(Violation::NotBlockable {
            blocker,
            attacker,
            reason: "not an attacking creature".into(),
        });
        return Ok(v);
    }
    let b = c.perm(blocker)?;
    let a = c.perm(attacker)?;
    let defender = c.combat.defending_player(c.state, attacker);
    let may = match defender {
        Some(d) if d == b.controller => true,
        // 805.10d: any defending team member may block creatures attacking the team.
        Some(d) => c.state.options.shared_team_turns && c.declaring.contains(&d),
        None => false,
    };
    if !may {
        v.push(Violation::NotBlockable {
            blocker,
            attacker,
            reason: "it isn't attacking the blocker's controller, a planeswalker they control or a battle they protect".into(),
        });
    }
    let (a, b) = as_though(c.state, a, b);
    let (a, b) = (&a, &b);
    let has = |p: &Permanent, x: Ability| p.has_ability(&x);
    if has(a, Ability::Flying) && !has(b, Ability::Flying) && !has(b, Ability::Reach) {
        v.push(Violation::Flying { attacker, blocker });
    }
    if has(a, Ability::Shadow) != has(b, Ability::Shadow) {
        v.push(Violation::Shadow { attacker, blocker });
    }
    if has(a, Ability::Horsemanship) && !has(b, Ability::Horsemanship) {
        v.push(Violation::Horsemanship { attacker, blocker });
    }
    let artifact_creature = b.is(CardType::Artifact) && b.is_creature();
    if has(a, Ability::Fear) && !artifact_creature && !b.colors.contains(&Color::Black) {
        v.push(Violation::Fear { attacker, blocker });
    }
    if has(a, Ability::Intimidate) && !artifact_creature && !shares_color(a, b) {
        v.push(Violation::Intimidate { attacker, blocker });
    }
    if has(a, Ability::Skulk) && b.power > a.power {
        v.push(Violation::Skulk { attacker, blocker });
    }
    for ab in &a.abilities {
        match ab {
            Ability::Landwalk(f) => {
                if let Some(d) = defender {
                    if let Some(land) = c
                        .state
                        .lands_of(d)
                        .find(|l| c.state.permanent(*l).is_some_and(|l| f.matches(l)))
                    {
                        v.push(Violation::Landwalk {
                            attacker,
                            blocker,
                            land,
                        });
                    }
                }
            }
            Ability::Protection(f) if f.matches(b) => {
                v.push(Violation::Protection { attacker, blocker })
            }
            Ability::CantBeBlocked => v.push(Violation::CantBeBlocked { attacker, blocker }),
            Ability::CantBeBlockedExceptBy(f) if !f.matches(b) => {
                v.push(Violation::CantBeBlockedExceptBy { attacker, blocker })
            }
            Ability::CantBeBlockedBy(f) if f.matches(b) => {
                v.push(Violation::CantBeBlockedBy { attacker, blocker })
            }
            _ => {}
        }
    }
    for ab in &b.abilities {
        if let Ability::CanBlockOnly(f) = ab {
            if !f.matches(a) {
                v.push(Violation::CanBlockOnly { attacker, blocker });
            }
        }
    }
    Ok(v)
}

/// The attacker and blocker as the blocking restrictions see them for this pair: the
/// attacker without the abilities the blocker may block "as though they didn't have" (its
/// own abilities, and effects such as Quagmire), and the blocker with the abilities it may
/// block the attacker "as though it had" (Dragon Hunter, Heartwood Dryad). Filters are
/// evaluated on the real permanents.
fn as_though(state: &State, a: &Permanent, b: &Permanent) -> (Permanent, Permanent) {
    let mut lacking = vec![];
    let mut had = vec![];
    for ab in &b.abilities {
        match ab {
            Ability::CanBlockAsThoughLacking { ability, attackers } if attackers.matches(a) => {
                lacking.push(ability.clone())
            }
            Ability::CanBlockAsThoughHad { ability, attackers } if attackers.matches(a) => {
                had.push((**ability).clone())
            }
            _ => {}
        }
    }
    for e in &state.effects {
        if let Effect::BlockableAsThoughLacking {
            ability,
            attackers,
            blockers,
        } = e
        {
            if attackers.matches(a) && blockers.matches(b) {
                lacking.push(ability.clone());
            }
        }
    }
    let mut a2 = a.clone();
    a2.abilities
        .retain(|x| !lacking.iter().any(|r| r.matches(x)));
    let mut b2 = b.clone();
    b2.abilities.extend(had);
    (a2, b2)
}

/// How many creatures a creature can block (509.1a: one; "can block an additional N" is
/// cumulative; `None` = any number).
fn capacity(p: &Permanent) -> Option<u32> {
    if p.has_ability(&Ability::CanBlockAnyNumber) {
        return None;
    }
    Some(
        1 + p
            .abilities
            .iter()
            .map(|a| match a {
                Ability::CanBlockAdditional(n) => *n,
                _ => 0,
            })
            .sum::<u32>(),
    )
}

/// The cost for a creature to block (509.1d): its own "can't block unless" costs plus
/// every "creatures can't block unless their controller pays" effect.
pub fn block_cost(state: &State, id: ObjectId) -> u32 {
    block_cost_parts(state, id).iter().map(|(_, n)| n).sum()
}

/// The separate costs that make up [`block_cost`], each with its amount. None of them
/// depends on which attacker the creature blocks, so a declaration that blocks with a
/// creature pays all of them. Parts of zero are left out.
fn block_cost_parts(state: &State, id: ObjectId) -> Vec<(CostPart, u32)> {
    let mut out = vec![];
    if let Some(p) = state.permanent(id) {
        for (i, a) in p.abilities.iter().enumerate() {
            if let Ability::BlockCost(n) = a {
                out.push((CostPart::Own(i), *n));
            }
        }
    }
    for (i, e) in state.effects.iter().enumerate() {
        if let Effect::BlockCost { amount } = e {
            out.push((CostPart::Effect(i), *amount));
        }
    }
    out.retain(|(_, n)| *n > 0);
    out
}

/// Restrictions that depend on the whole set of blocks (menace and other counts, "can't
/// block alone", "no more than N can block", "all creatures block it").
fn group_problems(c: &Ctx, blocks: &[(ObjectId, Vec<ObjectId>)]) -> Vec<Violation> {
    let mut v = vec![];
    let n = blocks.len() as u32;
    for (b, attackers) in blocks {
        let Some(p) = c.state.permanent(*b) else {
            continue;
        };
        if n == 1 && p.has_ability(&Ability::CantBlockAlone) {
            v.push(Violation::CantBlockAlone { creature: *b });
        }
        for a in &p.abilities {
            if let Ability::CantBlockUnlessOthersBlock { filter, at_least } = a {
                let others = blocks
                    .iter()
                    .filter(|(o, _)| o != b)
                    .filter(|(o, _)| c.state.permanent(*o).is_some_and(|x| filter.matches(x)))
                    .count() as u32;
                if others < *at_least {
                    v.push(Violation::CantBlockUnlessOthersBlock { creature: *b });
                }
            }
        }
        if let Some(cap) = capacity(p) {
            if attackers.len() as u32 > cap {
                v.push(Violation::TooManyAttackersBlocked {
                    blocker: *b,
                    max: cap,
                    declared: attackers.len() as u32,
                });
            }
        }
    }
    for e in &c.state.effects {
        if let Effect::MaxBlockers(max) = e {
            if n > *max {
                v.push(Violation::TooManyBlockers {
                    max: *max,
                    declared: n,
                });
            }
        }
    }
    let mut attacked: Vec<ObjectId> = blocks.iter().flat_map(|(_, a)| a.clone()).collect();
    attacked.sort_unstable();
    attacked.dedup();
    for a in attacked {
        let Some(ap) = c.state.permanent(a) else {
            continue;
        };
        let blockers: Vec<ObjectId> = blocks
            .iter()
            .filter(|(_, x)| x.contains(&a))
            .map(|(b, _)| *b)
            .collect();
        let k = blockers.len() as u32;
        let mut min = 0u32;
        let menace = ap.has_ability(&Ability::Menace);
        if menace {
            min = 2;
        }
        for ab in &ap.abilities {
            match ab {
                Ability::MinBlockers(m) => min = min.max(*m),
                Ability::MaxBlockers(m) if k > *m => v.push(Violation::MaxBlockers {
                    attacker: a,
                    max: *m,
                    blockers: k,
                }),
                _ => {}
            }
        }
        if k < min {
            if menace && min == 2 {
                v.push(Violation::Menace {
                    attacker: a,
                    blockers: k,
                });
            } else {
                v.push(Violation::MinBlockers {
                    attacker: a,
                    min,
                    blockers: k,
                });
            }
        }
        if ap.has_ability(&Ability::CantBeBlockedUnlessAllBlock) {
            if let Some(d) = c.combat.defending_player(c.state, a) {
                let missing: Vec<ObjectId> = c
                    .state
                    .permanents
                    .iter()
                    .filter(|p| p.controller == d && p.is_creature() && !blockers.contains(&p.id))
                    .map(|p| p.id)
                    .collect();
                if !missing.is_empty() {
                    v.push(Violation::NotAllCreaturesBlock {
                        attacker: a,
                        missing,
                    });
                }
            }
        }
    }
    v
}

/// Every blocking requirement in effect (509.1c).
fn requirements(c: &Ctx) -> Vec<Requirement> {
    let mut out = vec![];
    let mine: Vec<&Permanent> = c
        .state
        .permanents
        .iter()
        .filter(|p| c.declaring.contains(&p.controller) && p.is_creature())
        .collect();
    for p in &mine {
        for a in &p.abilities {
            match a {
                Ability::BlocksEachCombatIfAble => out.push(Requirement::Blocks { creature: p.id }),
                Ability::MustBlockIfAble(att) => out.push(Requirement::BlocksAttacker {
                    creature: p.id,
                    attacker: *att,
                }),
                _ => {}
            }
        }
    }
    for att in &c.combat.attackers {
        if !c.relevant(att.id) {
            continue;
        }
        let Some(ap) = c.state.permanent(att.id) else {
            continue;
        };
        for a in &ap.abilities {
            match a {
                Ability::AllAbleMustBlock => {
                    for p in &mine {
                        out.push(Requirement::BlocksAttacker {
                            creature: p.id,
                            attacker: att.id,
                        });
                    }
                }
                Ability::MustBeBlockedIfAble => {
                    out.push(Requirement::IsBlocked { attacker: att.id })
                }
                _ => {}
            }
        }
    }
    out
}

fn obeys(req: &Requirement, blocks: &[(ObjectId, Vec<ObjectId>)]) -> bool {
    match req {
        Requirement::Blocks { creature } => blocks.iter().any(|(b, _)| b == creature),
        Requirement::BlocksAttacker { creature, attacker } => blocks
            .iter()
            .any(|(b, a)| b == creature && a.contains(attacker)),
        Requirement::IsBlocked { attacker } => blocks.iter().any(|(_, a)| a.contains(attacker)),
        Requirement::Attacks { .. }
        | Requirement::AttacksIf { .. }
        | Requirement::AttacksTarget { .. }
        | Requirement::PlayerAttacks { .. } => false,
    }
}

/// Checks a proposed declaration of blockers against CR 509.1: 509.1a (who can block
/// what), 509.1b (restrictions, including evasion), 509.1c (requirements, maximized over
/// every restriction-respecting declaration that pays no cost this one doesn't: a
/// creature whose cost to block is paid must still block what it's required to) and
/// 509.1d (total cost against `max_payable`). `combat` holds the attacking creatures.
pub fn check_blockers(
    state: &State,
    combat: &Combat,
    decl: &BlockDeclaration,
) -> Result<DeclarationCheck, CombatError> {
    let c = Ctx {
        state,
        combat,
        declaring: declaring_players(state, combat, decl)?,
    };
    let mut v = vec![];
    let mut seen = BTreeSet::new();
    for b in &decl.blockers {
        if !seen.insert(b.creature) {
            v.push(Violation::DeclaredTwice {
                creature: b.creature,
            });
        }
        v.extend(blocker_problems(&c, b.creature)?);
        if b.attackers.is_empty() {
            v.push(Violation::BlocksNothing {
                blocker: b.creature,
            });
        }
        let mut seen_a = BTreeSet::new();
        for a in &b.attackers {
            if !seen_a.insert(*a) {
                v.push(Violation::BlocksSameAttackerTwice {
                    blocker: b.creature,
                    attacker: *a,
                });
            }
            v.extend(pair_problems(&c, b.creature, *a)?);
        }
    }
    let blocks: Vec<(ObjectId, Vec<ObjectId>)> = decl
        .blockers
        .iter()
        .map(|b| (b.creature, b.attackers.clone()))
        .collect();
    v.extend(group_problems(&c, &blocks));

    let total_cost: u32 = decl
        .blockers
        .iter()
        .map(|b| block_cost(state, b.creature))
        .sum();
    if let Some(max) = decl.max_payable {
        if total_cost > max {
            v.push(Violation::CostUnaffordable {
                total: total_cost,
                max_payable: max,
            });
        }
    }

    let reqs = requirements(&c);
    let statuses: Vec<RequirementStatus> = reqs
        .iter()
        .map(|r| RequirementStatus {
            requirement: r.clone(),
            obeyed: obeys(r, &blocks),
        })
        .collect();
    let obeyed = statuses.iter().filter(|s| s.obeyed).count() as u32;
    let paid: BTreeSet<ObjectId> = decl.blockers.iter().map(|b| b.creature).collect();
    let (max, witness) = maximize(&c, &reqs, &paid)?;
    if obeyed < max {
        v.push(Violation::BlockRequirementsNotMaximized {
            obeyed,
            max,
            witness,
        });
    }
    Ok(DeclarationCheck::finish(v, statuses, max, total_cost))
}

/// All subsets of `items` with at most `k` elements (`None`: any size), smallest first.
fn subsets(items: &[ObjectId], k: Option<u32>) -> Vec<Vec<ObjectId>> {
    let max = k.map_or(items.len(), |k| (k as usize).min(items.len()));
    let mut out = vec![vec![]];
    for &x in items {
        let mut more = vec![];
        for s in &out {
            if s.len() < max {
                let mut t = s.clone();
                t.push(x);
                more.push(t);
            }
        }
        out.extend(more);
    }
    out.sort_by_key(|s| s.len());
    out
}

fn binomial_sum(m: usize, k: usize) -> u128 {
    let mut total: u128 = 0;
    let mut c: u128 = 1;
    for i in 0..=k.min(m) {
        if i > 0 {
            c = c * (m - i + 1) as u128 / i as u128;
        }
        total = total.saturating_add(c);
    }
    total
}

/// 509.1c: the most requirements obeyable without violating a restriction and without
/// paying a cost to block with any creature not in `paid` (the creatures the checked
/// declaration blocks with, whose costs it pays), by explicit search over every blocker's
/// possible sets of blocked attackers.
fn maximize(
    c: &Ctx,
    reqs: &[Requirement],
    paid: &BTreeSet<ObjectId>,
) -> Result<(u32, Vec<DeclaredBlocker>), CombatError> {
    if reqs.is_empty() {
        // Nothing to obey: every declaration obeys the maximum, 0.
        return Ok((0, vec![]));
    }
    let attackers: Vec<ObjectId> = c
        .combat
        .attackers
        .iter()
        .map(|a| a.id)
        .filter(|a| c.relevant(*a))
        .collect();
    let mut options: Vec<(ObjectId, Vec<Vec<ObjectId>>)> = vec![];
    let mut size: u128 = 1;
    for p in &c.state.permanents {
        if !c.declaring.contains(&p.controller) || !p.is_creature() {
            continue;
        }
        if !blocker_problems(c, p.id)?.is_empty()
            || (!paid.contains(&p.id) && !block_cost_parts(c.state, p.id).is_empty())
        {
            continue;
        }
        let mut can: Vec<ObjectId> = vec![];
        for a in &attackers {
            if pair_problems(c, p.id, *a)?.is_empty() {
                can.push(*a);
            }
        }
        if can.is_empty() {
            continue;
        }
        let cap = capacity(p);
        let n = binomial_sum(can.len(), cap.map_or(can.len(), |k| k as usize));
        size = size.saturating_mul(n);
        if size > SEARCH_CAP {
            return Err(CombatError::SearchTooLarge {
                size,
                cap: SEARCH_CAP,
            });
        }
        options.push((p.id, subsets(&can, cap)));
    }
    let mut best: Option<(u32, Blocks)> = None;
    let mut current = vec![];
    search(c, reqs, &options, 0, &mut current, &mut best);
    let (n, w) = best.unwrap_or((0, vec![]));
    Ok((
        n,
        w.into_iter()
            .map(|(creature, attackers)| DeclaredBlocker {
                creature,
                attackers,
            })
            .collect(),
    ))
}

type Blocks = Vec<(ObjectId, Vec<ObjectId>)>;

fn search(
    c: &Ctx,
    reqs: &[Requirement],
    options: &[(ObjectId, Vec<Vec<ObjectId>>)],
    i: usize,
    current: &mut Blocks,
    best: &mut Option<(u32, Blocks)>,
) {
    if i == options.len() {
        if !group_problems(c, current).is_empty() {
            return;
        }
        let n = reqs.iter().filter(|r| obeys(r, current)).count() as u32;
        if best.as_ref().is_none_or(|(b, _)| n > *b) {
            *best = Some((n, current.clone()));
        }
        return;
    }
    let (id, opts) = &options[i];
    for o in opts {
        if o.is_empty() {
            search(c, reqs, options, i + 1, current, best);
        } else {
            current.push((*id, o.clone()));
            search(c, reqs, options, i + 1, current, best);
            current.pop();
        }
    }
}
