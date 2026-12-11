//! The requirement searches are exact (508.1d, 509.1c): on random small states, the maximum
//! `check_attackers` and `check_blockers` report for each declaration equals the most
//! requirements obeyed by any declaration that violates no restriction and pays no cost the
//! checked one doesn't, found by checking every declaration there is. This guards the
//! attack search's grouping of targets into classes (reading 3) and the block search's
//! costs keyed to attackers (reading 27).

use std::collections::BTreeSet;

use mtg_combat_ref::*;
use mtg_data::cr;

use crate::helpers::*;

/// A small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.below(xs.len() as u64) as usize]
    }
}

const OPPONENTS: [PlayerId; 3] = [P2, P3, P4];

fn random_targets(rng: &mut Rng, walkers: &[ObjectId]) -> Targets {
    let p = rng.pick(&OPPONENTS);
    let w = rng.pick(walkers);
    match rng.below(7) {
        0 => Targets::Player(p),
        1 => Targets::PlayerOtherThan(vec![p]),
        2 => Targets::Permanent(w),
        3 => Targets::Permanents(Filter::ControlledBy(p)),
        4 => Targets::AnyOf(vec![Targets::Player(p), Targets::Permanent(w)]),
        5 => Targets::AnyPlayer,
        _ => Targets::Not(Box::new(Targets::Player(p))),
    }
}

/// Player 1 attacks players 2 to 4, two planeswalkers and sometimes a battle, with two or
/// three creatures under random requirements, restrictions and (in some states) costs. A
/// state has either costs or requirements conditional on other attackers, not both: with
/// both, whether a creature "could join" an alternative depends on the costs the checked
/// declaration pays, which a check of the alternative alone can't see.
fn random_attack_state(rng: &mut Rng) -> State {
    let mut s = multiplayer(4);
    let mut walkers = vec![40, 41];
    add(
        &mut s,
        [
            planeswalker(40, rng.pick(&OPPONENTS), 3),
            planeswalker(41, rng.pick(&OPPONENTS), 3),
        ],
    );
    if rng.chance(40) {
        let p = rng.pick(&OPPONENTS);
        add(&mut s, [battle(50, p, p, 3)]);
        walkers.push(50);
    }
    let costs = rng.chance(40);
    let n = 2 + rng.below(2) as u32;
    for i in 0..n {
        let mut c = creature(10 + i, P1, 2, 2);
        if rng.chance(30) {
            c = c.with(Ability::AttacksEachCombatIfAble);
        }
        if rng.chance(35) {
            c = c.with(Ability::AttacksIfAble(random_targets(rng, &walkers)));
        }
        if rng.chance(25) {
            c.goaded_by = OPPONENTS
                .iter()
                .copied()
                .filter(|_| rng.chance(50))
                .collect();
        }
        if rng.chance(20) {
            c = c.with(Ability::CantAttackTargets(random_targets(rng, &walkers)));
        }
        if rng.chance(10) {
            c = c.with(Ability::CantAttackAlone);
        }
        if rng.chance(8) {
            c = c.with(Ability::CanOnlyAttackAlone);
        }
        if rng.chance(10) {
            c = c.with(Ability::CantAttackUnlessOthersAttack {
                filter: Filter::Any,
                at_least: 1,
            });
        }
        if costs {
            if rng.chance(25) {
                c = c.with(Ability::AttackCost(Cost::generic(rng.below(2) as u32)));
            }
        } else if rng.chance(25) {
            c = c.with(Ability::AttacksIfAnotherAttacks(Filter::Any));
        }
        if rng.chance(8) {
            c = c.tapped();
        }
        add(&mut s, [c]);
    }
    if rng.chance(15) {
        s.effects
            .push(Effect::MaxAttackers(1 + rng.below(2) as u32));
    }
    if rng.chance(25) {
        s.effects.push(Effect::MaxAttackersAgainst {
            player: rng.pick(&OPPONENTS),
            max: 1,
        });
    }
    if rng.chance(25) {
        s.effects.push(Effect::MaxAttackersAt {
            targets: random_targets(rng, &walkers),
            max: 1,
        });
    }
    if rng.chance(15) {
        s.effects.push(Effect::CantAttackTarget {
            creatures: Filter::Any,
            targets: random_targets(rng, &walkers),
        });
    }
    if rng.chance(25) {
        s.effects.push(Effect::AttackRequirement {
            creatures: Filter::Any,
            targets: random_targets(rng, &walkers),
        });
    }
    if rng.chance(25) {
        s.effects.push(Effect::PlayerMustAttack {
            player: P1,
            targets: random_targets(rng, &walkers),
        });
    }
    if costs {
        if rng.chance(40) {
            s.effects.push(tax(rng.pick(&OPPONENTS), rng.chance(50), 1));
        }
    } else if rng.chance(15) {
        s.effects.push(Effect::AttackRequirementIf {
            creatures: Filter::Any,
            if_attacks: Filter::Ids(vec![10]),
        });
    }
    s
}

/// Every way to choose one of `options` (or nothing) for each of `items`.
fn every_choice<T: Clone>(items: &[ObjectId], options: &[T]) -> Vec<Vec<(ObjectId, T)>> {
    let mut out: Vec<Vec<(ObjectId, T)>> = vec![vec![]];
    for &i in items {
        let mut next = vec![];
        for d in &out {
            next.push(d.clone());
            for o in options {
                let mut e = d.clone();
                e.push((i, o.clone()));
                next.push(e);
            }
        }
        out = next;
    }
    out
}

/// What the brute force needs of one declaration's check: whether it breaks a restriction,
/// how many requirements it obeys, and the costs it pays.
struct Seen {
    restricted: bool,
    obeyed: u32,
    costs: BTreeSet<(ObjectId, CostPart)>,
}

fn seen(chk: &DeclarationCheck) -> Seen {
    Seen {
        restricted: chk.violations.iter().any(|v| {
            !matches!(
                v,
                Violation::AttackRequirementsNotMaximized { .. }
                    | Violation::BlockRequirementsNotMaximized { .. }
            )
        }),
        obeyed: chk.obeyed,
        costs: chk.costs.iter().map(|c| (c.creature, c.part)).collect(),
    }
}

/// The most requirements any restriction-respecting declaration paying no cost beyond
/// `paid` obeys.
fn brute_max(all: &[Seen], paid: &BTreeSet<(ObjectId, CostPart)>) -> u32 {
    all.iter()
        .filter(|d| !d.restricted && d.costs.is_subset(paid))
        .map(|d| d.obeyed)
        .max()
        .unwrap_or(0)
}

#[test]
fn attack_requirement_search_is_exact() {
    cr!("508.1c", "508.1d", "701.15b", "802.3a");
    let mut rng = Rng(0x5EED_0001);
    let mut with_requirements = 0;
    for round in 0..120 {
        let s = random_attack_state(&mut rng);
        let creatures: Vec<ObjectId> = s
            .permanents
            .iter()
            .filter(|p| p.is_creature())
            .map(|p| p.id)
            .collect();
        let mut targets = vec![pl(P2), pl(P3), pl(P4)];
        targets.extend(
            s.permanents
                .iter()
                .filter(|p| !p.is_creature())
                .map(|p| pm(p.id)),
        );
        let decls: Vec<AttackDeclaration> = every_choice(&creatures, &targets)
            .iter()
            .map(|d| attack(d))
            .collect();
        let checks: Vec<DeclarationCheck> = decls.iter().map(|d| check_attack(&s, d)).collect();
        let all: Vec<Seen> = checks.iter().map(seen).collect();
        if !checks[0].requirements.is_empty() {
            with_requirements += 1;
        }
        for (d, chk) in decls.iter().zip(&checks) {
            let me = seen(chk);
            let max = brute_max(&all, &me.costs);
            assert_eq!(
                chk.max_obeyable, max,
                "round {round}: {d:?} in {s:?}: search {} vs brute force {max}",
                chk.max_obeyable
            );
            assert_eq!(
                chk.legal,
                !me.restricted && me.obeyed >= max,
                "round {round}: {d:?}"
            );
            // The witness is a restriction-respecting declaration paying no more, obeying
            // the maximum.
            if let Some(Violation::AttackRequirementsNotMaximized { witness, .. }) = chk
                .violations
                .iter()
                .find(|v| matches!(v, Violation::AttackRequirementsNotMaximized { .. }))
            {
                let w = AttackDeclaration {
                    attackers: witness.clone(),
                    ..AttackDeclaration::default()
                };
                let wc = seen(&check_attack(&s, &w));
                assert!(
                    !wc.restricted && wc.costs.is_subset(&me.costs),
                    "round {round}"
                );
                assert_eq!(wc.obeyed, max, "round {round}");
            }
        }
    }
    assert!(with_requirements > 60, "{with_requirements}");
}

/// Player 1 attacks player 2 with two or three creatures; player 2 has two or three potential
/// blockers, some able to block two creatures, under random evasion, requirements and costs.
fn random_block_state(rng: &mut Rng) -> State {
    let mut s = game();
    let n_attackers = 2 + rng.below(2) as u32;
    for i in 0..n_attackers {
        let mut a = creature(10 + i, P1, 1 + rng.below(4) as i64, 3);
        if rng.chance(15) {
            a = a.with(Ability::Flying);
        }
        if rng.chance(15) {
            a = a.with(Ability::Menace);
        }
        if rng.chance(10) {
            a = a.with(Ability::MaxBlockers(1));
        }
        if rng.chance(25) {
            a = a.with(Ability::MustBeBlockedIfAble);
        }
        if rng.chance(15) {
            a = a.with(Ability::AllAbleMustBlock);
        }
        if rng.chance(30) {
            let filter = if rng.chance(50) {
                Filter::Any
            } else {
                Filter::Subtype("Eldrazi".into())
            };
            let at_least = 1 + rng.below(2) as u32;
            let at_most = rng.chance(30).then_some(at_least);
            a = a.with(Ability::MustBeBlockedBy {
                filter,
                at_least,
                at_most,
            });
        }
        if rng.chance(15) {
            a = a.with(Ability::BlockersPay(Cost::generic(rng.below(2) as u32)));
        }
        add(&mut s, [a]);
    }
    let n_blockers = 2 + rng.below(2) as u32;
    for i in 0..n_blockers {
        let mut b = creature(20 + i, P2, 2, 2);
        if rng.chance(20) {
            b = b.with(Ability::Reach);
        }
        if rng.chance(40) {
            b = b.sub("Eldrazi");
        }
        if rng.chance(25) {
            b = b.with(Ability::BlocksEachCombatIfAble);
        }
        if rng.chance(20) {
            b = b.with(Ability::MustBlockIfAble(
                10 + rng.below(n_attackers as u64) as u32,
            ));
        }
        if rng.chance(25) {
            b = b.with(Ability::CanBlockAdditional(1));
        }
        if rng.chance(8) {
            b = b.with(Ability::CantBlockAlone);
        }
        if rng.chance(8) {
            b = b.with(Ability::CantBlockUnlessOthersBlock {
                filter: Filter::Any,
                at_least: 1,
            });
        }
        if rng.chance(15) {
            b = b.with(Ability::BlockCost(Cost::generic(rng.below(2) as u32)));
        }
        if rng.chance(15) {
            b = b.with(Ability::BlockCostAgainst {
                attackers: Filter::PowerAtLeast(3),
                cost: 1.into(),
            });
        }
        if rng.chance(15) {
            b = b.with(Ability::CanBlockAsThoughLacking {
                ability: AbilityRef::Exact(Box::new(Ability::Flying)),
                attackers: Filter::Any,
            });
        }
        if rng.chance(10) {
            b = b.tapped();
            if rng.chance(50) {
                b = b.with(Ability::CanBlockAsThoughUntapped);
            }
        }
        add(&mut s, [b]);
    }
    if rng.chance(15) {
        s.effects.push(Effect::MaxBlockers(1 + rng.below(2) as u32));
    }
    if rng.chance(20) {
        s.effects.push(Effect::BlockCost {
            amount: Cost::generic(rng.below(2) as u32),
            blockers: Filter::Any,
            attackers: Filter::PowerAtLeast(2),
        });
    }
    if rng.chance(10) {
        s.effects.push(Effect::BlockableAsThoughLacking {
            ability: AbilityRef::Name("menace".into()),
            attackers: Filter::Any,
            blockers: Filter::Subtype("Eldrazi".into()),
        });
    }
    s
}

#[test]
fn block_requirement_search_is_exact() {
    cr!("509.1b", "509.1c", "509.1d");
    let mut rng = Rng(0x5EED_0002);
    let mut with_requirements = 0;
    for round in 0..120 {
        let s = random_block_state(&mut rng);
        let attackers: Vec<ObjectId> = s
            .permanents
            .iter()
            .filter(|p| p.controller == P1)
            .map(|p| p.id)
            .collect();
        let blockers: Vec<ObjectId> = s
            .permanents
            .iter()
            .filter(|p| p.controller == P2)
            .map(|p| p.id)
            .collect();
        let c = combat_after(&s, &attack_p2(&attackers));
        // Every set of one or two attackers a blocker could be declared to block.
        let mut sets: Vec<Vec<ObjectId>> = attackers.iter().map(|a| vec![*a]).collect();
        for (i, a) in attackers.iter().enumerate() {
            for b in &attackers[i + 1..] {
                sets.push(vec![*a, *b]);
            }
        }
        let decls: Vec<BlockDeclaration> = every_choice(&blockers, &sets)
            .into_iter()
            .map(|d| BlockDeclaration {
                blockers: d
                    .into_iter()
                    .map(|(creature, attackers)| DeclaredBlocker {
                        creature,
                        attackers,
                    })
                    .collect(),
                ..BlockDeclaration::default()
            })
            .collect();
        let checks: Vec<DeclarationCheck> = decls.iter().map(|d| check_block(&s, &c, d)).collect();
        let all: Vec<Seen> = checks.iter().map(seen).collect();
        if !checks[0].requirements.is_empty() {
            with_requirements += 1;
        }
        for (d, chk) in decls.iter().zip(&checks) {
            let me = seen(chk);
            let max = brute_max(&all, &me.costs);
            assert_eq!(
                chk.max_obeyable, max,
                "round {round}: {d:?} in {s:?}: search {} vs brute force {max}",
                chk.max_obeyable
            );
            assert_eq!(
                chk.legal,
                !me.restricted && me.obeyed >= max,
                "round {round}: {d:?}"
            );
        }
    }
    assert!(with_requirements > 60, "{with_requirements}");
}
