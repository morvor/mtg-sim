//! (c) Random games of combat-heavy decks, every combat decision point compared.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! cards (at least 9 of them creatures) whose compiled abilities have combat keywords
//! (evasion, first strike, double strike, trample, deathtouch, banding, ...) or combat
//! restrictions, requirements and costs (`MARKERS`): the every-card sweep's pool restricted
//! to combat-heavy cards. The agents are random agents that also divide combat damage at
//! random (and sometimes illegally, which the engine must refuse).

use super::{Opts, Tally};
use crate::game_guard::{self, Progress, Reporting, Watched};
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::{Game, GameConfig};
use mtg_engine::types::PlayerId;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Markers of combat-relevant constructs in a card's compiled abilities (their JSON).
const MARKERS: [&str; 44] = [
    "\"Flying\"",
    "\"Reach\"",
    "\"Trample\"",
    "\"FirstStrike\"",
    "\"DoubleStrike\"",
    "\"Deathtouch\"",
    "\"Menace\"",
    "\"Lifelink\"",
    "\"Banding\"",
    "\"Defender\"",
    "\"Fear\"",
    "\"Intimidate\"",
    "\"Skulk\"",
    "\"Shadow\"",
    "\"Horsemanship\"",
    "\"Landwalk\"",
    "\"Protection\"",
    "\"Infect\"",
    "\"Wither\"",
    "\"Toxic\"",
    "\"Vigilance\"",
    "\"MustAttack\"",
    "\"MustBlock\"",
    "\"MustBeBlocked\"",
    "\"CantBeBlocked\"",
    "\"CantBeBlockedBy\"",
    "\"CantBlock\"",
    "\"CantAttack\"",
    "\"CantAttackOrBlock\"",
    "\"MaxAttackers\"",
    "\"MaxBlockers\"",
    "\"AttackCost\"",
    "\"BlockCost\"",
    "\"MinBlockers\"",
    "\"ExtraBlocks\"",
    "\"MustBeBlockedByAll\"",
    "\"CanBlockOnly\"",
    "\"CantAttackAlone\"",
    "\"CantBlockAlone\"",
    "\"DamageByToughness\"",
    "\"AssignsNoCombatDamage\"",
    "\"MaxBlockedBy\"",
    "\"AttackOnlyAlone\"",
    "\"MustBlockAttacker\"",
];

/// Combat-heavy cards (name, WUBRG color identity mask, is a creature).
pub fn pool() -> &'static [(String, u8, bool)] {
    static POOL: OnceLock<Vec<(String, u8, bool)>> = OnceLock::new();
    POOL.get_or_init(|| {
        let db = CardDb::global();
        let mut v = Vec::new();
        for c in mtg_data::cards().iter() {
            if !c.is_playable_card() || !c.is_legal_somewhere() || !c.is_paper() {
                continue;
            }
            let tl = c.type_line.as_deref().unwrap_or("");
            let front = tl.split(" // ").next().unwrap_or(tl);
            if front.is_empty() || front.contains("Land") || c.cmc.unwrap_or(0.0) > 5.0 {
                continue;
            }
            let Some(def) = db.get(&c.name) else {
                continue;
            };
            if !def.is_fully_supported() || !combat_heavy(&def) {
                continue;
            }
            let mask = c.color_identity.iter().fold(0u8, |m, s| {
                m | match s.as_str() {
                    "W" => 1,
                    "U" => 2,
                    "B" => 4,
                    "R" => 8,
                    "G" => 16,
                    _ => 0,
                }
            });
            v.push((c.name.clone(), mask, front.contains("Creature")));
        }
        v.sort();
        v
    })
}

fn combat_heavy(def: &CardDef) -> bool {
    def.faces.iter().any(|f| {
        let j = serde_json::to_string(&f.chars.abilities).unwrap_or_default();
        MARKERS.iter().any(|m| j.contains(m))
    })
}

/// A random deck from the combat-heavy pool.
pub fn deck(seed: u64) -> Vec<Arc<CardDef>> {
    const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut colors: Vec<usize> = (0..5).collect();
    colors.shuffle(&mut rng);
    colors.truncate(2);
    let mask = colors.iter().fold(0u8, |m, &c| m | 1 << c);
    let fits = |ci: u8| ci & !mask == 0;
    let creatures: Vec<&str> = pool()
        .iter()
        .filter(|(_, ci, cr)| fits(*ci) && *cr)
        .map(|(n, _, _)| n.as_str())
        .collect();
    let others: Vec<&str> = pool()
        .iter()
        .filter(|(_, ci, cr)| fits(*ci) && !*cr)
        .map(|(n, _, _)| n.as_str())
        .collect();
    let db = CardDb::global();
    let mut deck: Vec<Arc<CardDef>> = (0..17)
        .map(|i| db.get(BASICS[colors[i % 2]]).expect("basic land"))
        .collect();
    let mut spells: Vec<Arc<CardDef>> = Vec::new();
    for _ in 0..3000 {
        if spells.len() == 12 {
            break;
        }
        let from = if spells.len() < 9 || others.is_empty() {
            &creatures
        } else {
            &others
        };
        if from.is_empty() {
            break;
        }
        let name = from[rng.gen_range(0..from.len())];
        if spells.iter().any(|d| d.name.eq_ignore_ascii_case(name)) {
            continue;
        }
        if let Some(d) = db.get(name) {
            spells.push(d);
        }
    }
    for i in 0..23 {
        if let Some(s) = spells.get(i % spells.len().max(1)) {
            deck.push(s.clone());
        }
    }
    deck
}

/// A random agent that also divides combat damage at random.
struct Divider {
    inner: RandomAgent,
    rng: ChaCha8Rng,
}

impl Agent for Divider {
    fn name(&self) -> &str {
        "combat-diff"
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if let Decision::AssignCombatDamage {
            amount, recipients, ..
        } = d
        {
            if recipients.is_empty() || self.rng.gen_bool(0.4) {
                return Answer::Default;
            }
            let n = recipients.len();
            let mut v = vec![0i64; n];
            for _ in 0..*amount {
                v[self.rng.gen_range(0..n)] += 1;
            }
            // Now and then an answer that doesn't add up, which the engine must refuse.
            if self.rng.gen_bool(0.05) {
                v[0] += 1;
            }
            return Answer::Numbers(v);
        }
        self.inner.decide(g, p, d)
    }
}

/// Plays one game and compares every combat decision point of it (its agents report each
/// decision to `progress`, the wall-clock guard's, `crate::game_guard`).
pub fn game(seed: u64, turns: u32, opts: &Opts, progress: &Arc<Progress>) -> Tally {
    let mut t = Tally::default();
    let decks = vec![deck(seed.wrapping_mul(2)), deck(seed.wrapping_mul(2) + 1)];
    let agents: Vec<Box<dyn Agent>> = (0..2)
        .map(|i| {
            Box::new(Watched {
                inner: Divider {
                    inner: RandomAgent::new(seed ^ (0x1234 + i)),
                    rng: ChaCha8Rng::seed_from_u64(seed ^ (0x9876 + i)),
                },
                progress: progress.clone(),
            }) as Box<dyn Agent>
        })
        .collect();
    let config = GameConfig {
        seed,
        max_turns: turns,
        max_actions: 3000,
        ..Default::default()
    };
    mtg_engine::combat_export::start(6, seed);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = Game::new(config, decks, agents);
        g.run();
    }));
    let records = mtg_engine::combat_export::finish();
    if r.is_err() {
        // An engine bug the random-deck fuzzer would also find; the run fails on it.
        t.error(&format!("engine or export panicked (game {seed} aborted)"));
    }
    for (i, rec) in records.iter().enumerate() {
        let label = format!("seed {seed} record {i}");
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut x = Tally::default();
            x.record(&label, rec, opts);
            x
        }));
        match r {
            Ok(x) => t.merge(x),
            Err(_) => t.error(&format!("reference panicked ({label})")),
        }
    }
    t
}

/// Plays games `seed`..`seed + n`, each on a thread of its own given at most `limit`
/// (a game still running then is a HANG: reported, counted as an error, and left behind).
pub fn run(n: u64, seed: u64, jobs: usize, turns: u32, limit: Duration, opts: &Opts) -> Tally {
    eprintln!("combat-heavy pool: {} cards", pool().len());
    let total = Mutex::new(Tally::default());
    let shared = Arc::new(opts.clone());
    let rep = Reporting {
        tool: "combat-diff",
        dump: opts.dump.as_deref(),
        limit,
    };
    game_guard::run_games(
        n,
        seed,
        jobs,
        limit,
        None,
        Arc::new(move |s, progress| game(s, turns, &shared, &progress)),
        &|s, r| {
            let t = r.unwrap_or_else(|f| {
                let mut t = Tally::default();
                t.error(&rep.report(s, &f));
                t
            });
            if !opts.quiet {
                eprintln!(
                    "game {s}: {} compared, {} disagree",
                    t.total_compared(),
                    t.disagreed
                );
            }
            total.lock().unwrap_or_else(|e| e.into_inner()).merge(t);
        },
    );
    total.into_inner().unwrap_or_else(|e| e.into_inner())
}
