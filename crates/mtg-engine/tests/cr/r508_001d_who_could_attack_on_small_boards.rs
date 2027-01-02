//! CR 508.1c–d: on random small boards, the creatures the engine notes as able to attack when
//! attackers are declared (Season of the Witch: "except for creatures that couldn't attack")
//! are exactly those in some legal declaration that requires no cost, found here by trying
//! every one; once some creature attacks, those in some legal declaration with the attackers
//! declared in which no other one requires a cost.

use mtg_engine::combat::{attack_declaration_legal, attack_options, attack_requires_cost};
use mtg_engine::decision::Answer;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::collections::BTreeSet;

/// P0's creatures.
const CREATURES: [&str; 10] = [
    "Grizzly Bears",
    "Hill Giant",
    // "This creature attacks each combat if able."
    "Crazed Goblin",
    // "If a creature you control attacks, this creature also attacks if able."
    "Ekundu Cyclops",
    // "If this creature attacks, all creatures you control attack if able."
    "Viashino Bey",
    // "This creature can't attack or block alone."
    "Mogg Flunkies",
    // "This creature can't attack unless at least two other creatures attack."
    "Orcish Conscripts",
    // "This creature can't attack unless a black or green creature also attacks."
    "Scarred Puma",
    // "This creature can only attack alone."
    "Master of Cruelties",
    // "This creature can't attack or block unless you pay {2}."
    "Qal Sisma Behemoth",
];

/// What the other players control, each with the odds (one in that many) that a player does.
const OTHERS: [(&str, u64); 6] = [
    // "If a creature an opponent controls attacks, all creatures that opponent controls
    // attack if able."
    ("War's Toll", 4),
    // "No more than one creature can attack each combat."
    ("Silent Arbiter", 8),
    // "No more than two creatures can attack you each combat."
    ("Crawlspace", 3),
    // "If a creature with a magnet counter on it attacks, all creatures with magnet counters
    // on them attack if able."
    ("Magnetic Web", 4),
    // "Each opponent must attack you or a planeswalker you control with at least one creature
    // each combat if able."
    ("Trove of Temptation", 6),
    // "Creatures can't attack you unless their controller pays {2} for each creature they
    // control that's attacking you."
    ("Propaganda", 5),
];

/// A small deterministic generator (xorshift).
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) % n
    }
}

/// A board of `seed` as P0's combat begins, and what's on it.
fn board(seed: u64) -> (TestGame, String) {
    let mut r = Rng(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1);
    for _ in 0..4 {
        r.below(2);
    }
    let players = 2 + r.below(2) as usize;
    let config = GameConfig {
        attack_multiple_players: true,
        ..Default::default()
    };
    let mut t = TestGame::with_config(players, config);
    let mut on = format!("seed {seed}");
    for p in &[P1, P2][..players - 1] {
        for (name, odds) in OTHERS {
            if r.below(odds) == 0 {
                t.battlefield(*p, name);
                on += &format!(", {p:?}'s {name}");
            }
        }
    }
    let creatures = 2 + r.below(if players == 2 { 5 } else { 3 });
    for _ in 0..creatures {
        let name = CREATURES[r.below(CREATURES.len() as u64) as usize];
        let id = t.battlefield(P0, name);
        on += &format!(", {name}");
        let o = &mut t.g.objects[id.0 as usize];
        if r.below(3) == 0 {
            o.counters.insert("magnet".into(), 1);
            on += " (magnet)";
        }
        if players > 2 && r.below(5) == 0 {
            // CR 701.15b.
            o.goaded_by = vec![P1];
            on += " (goaded by P1)";
        }
    }
    t.g.dirty = true;
    t.set_step(P0, Step::BeginningOfCombat);
    t.g.recompute();
    (t, on)
}

#[test]
fn the_creatures_that_could_attack_are_those_in_some_legal_declaration() {
    cr!("508.1c", "508.1d");
    interp!("could-attack-is-an-attack-option-as-attackers-are-declared");
    interp!("could-attack-if-its-cost-to-attack-could-be-paid");
    let from_env = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let first = from_env("MTG_ATTACK_SEED").unwrap_or(1);
    let boards = from_env("MTG_ATTACK_BOARDS").unwrap_or(100);
    let (mut could, mut couldnt) = (0, 0);
    let (mut attacks, mut left_out) = (0, 0);
    // The last two are boards on which shorter searches missed a creature.
    for seed in (first..first + boards).chain([17_536, 901_616]) {
        let (t, on) = board(seed);
        let options = attack_options(&t.g);
        let mut all: Vec<Vec<(ObjectId, Entity)>> = vec![vec![]];
        for (c, targets) in &options {
            let attacking = all.iter().flat_map(|d| {
                let with = |t: &Entity| [&d[..], &[(*c, *t)]].concat();
                targets.iter().map(with).collect::<Vec<_>>()
            });
            let attacking: Vec<_> = attacking.collect();
            all.extend(attacking);
        }
        all.retain(|d| attack_declaration_legal(&t.g, &options, d));
        let free: BTreeSet<ObjectId> = all
            .iter()
            .filter(|d| !attack_requires_cost(&t.g, d))
            .flat_map(|d| d.iter().map(|(c, _)| *c))
            .collect();
        // No attack, if that's legal, and two others.
        let mut r = Rng(seed.wrapping_mul(0x2545_f491_4f6c_dd1d) | 1);
        let mut made: Vec<&Vec<(ObjectId, Entity)>> = all.iter().filter(|d| d.is_empty()).collect();
        made.extend((0..2).map(|_| &all[r.below(all.len() as u64) as usize]));
        for made in made {
            let expected: BTreeSet<ObjectId> = if made.is_empty() {
                free.clone()
            } else {
                let joined = all.iter().filter(|d| made.iter().all(|a| d.contains(a)));
                let others = joined.map(|d| -> Vec<(ObjectId, Entity)> {
                    d.iter().filter(|a| !made.contains(a)).copied().collect()
                });
                others
                    .filter(|d| !attack_requires_cost(&t.g, d))
                    .flatten()
                    .chain(made.iter().copied())
                    .map(|(c, _)| c)
                    .collect()
            };
            let (mut t, _) = board(seed);
            t.lands(P0, "Forest", 30);
            t.answer(P0, DecisionKind::Attackers, Answer::Attackers(made.clone()));
            t.advance_to(P0, Step::DeclareAttackers);
            let declared = t.g.combat.as_ref().map(|c| c.declared_attackers.clone());
            assert_eq!(declared.as_ref(), Some(made), "{on}");
            let noted: BTreeSet<ObjectId> = t.g.history.could_attack.iter().copied().collect();
            assert_eq!(noted, expected, "{on}, attacking with {made:?}");
            if made.is_empty() {
                could += expected.len();
                couldnt += options.len() - expected.len();
            } else {
                attacks += 1;
                left_out += free.difference(&expected).count();
            }
        }
    }
    eprintln!(
        "{boards} boards, {could} creatures that could attack, {couldnt} that couldn't; \
         {attacks} attacks, {left_out} creatures that couldn't have joined them"
    );
    assert!(could > 0 && couldnt > 0 && left_out > 0);
}
