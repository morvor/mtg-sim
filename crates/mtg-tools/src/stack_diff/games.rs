//! (c) Random games of target-heavy decks, every announcement, resolution with targets,
//! change of targets and copy compared.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! cards from the target-heavy pool: spells and permanents whose compiled abilities target
//! and divide, change targets or copy spells (redirection, copies), are modal, counter, or
//! that have ward, hexproof, shroud, protection or "can't be the target" abilities
//! (`MARKERS`). The agents are random agents, each game guarded by `crate::game_guard`.

use super::{Opts, Tally};
use crate::game_guard::{self, Progress, Reporting, Watched};
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::decision::Agent;
use mtg_engine::game::{Game, GameConfig};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Markers of target-heavy constructs in a card's compiled abilities (their JSON).
const MARKERS: [&str; 12] = [
    "\"ChangeTargets\"",
    "\"CopySpell",
    "\"divide\":{",
    "\"modal\":{",
    "\"Counter\"",
    "\"Ward\"",
    "\"Hexproof\"",
    "\"Shroud\"",
    "\"Protection\"",
    "CantBeTargeted",
    "\"together\":\"",
    "\"distinct_from\":[0",
];

/// Target-heavy cards (name, WUBRG color identity mask).
pub fn pool() -> &'static [(String, u8)] {
    static POOL: OnceLock<Vec<(String, u8)>> = OnceLock::new();
    POOL.get_or_init(|| {
        let db = CardDb::global();
        let mut v = Vec::new();
        for c in mtg_data::cards().iter() {
            if !c.is_playable_card() || !c.is_legal_somewhere() || !c.is_paper() {
                continue;
            }
            let tl = c.type_line.as_deref().unwrap_or("");
            let front = tl.split(" // ").next().unwrap_or(tl);
            if front.is_empty() || front.contains("Land") || c.cmc.unwrap_or(0.0) > 6.0 {
                continue;
            }
            let Some(def) = db.get(&c.name) else {
                continue;
            };
            if !def.is_fully_supported() || !target_heavy(&def) {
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
            v.push((c.name.clone(), mask));
        }
        v.sort();
        v
    })
}

fn target_heavy(def: &CardDef) -> bool {
    def.faces.iter().any(|f| {
        let j = serde_json::to_string(&f.chars.abilities).unwrap_or_default();
        MARKERS.iter().any(|m| j.contains(m))
    })
}

/// A random deck from the target-heavy pool.
pub fn deck(seed: u64) -> Vec<Arc<CardDef>> {
    const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut colors: Vec<usize> = (0..5).collect();
    colors.shuffle(&mut rng);
    colors.truncate(2);
    let mask = colors.iter().fold(0u8, |m, &c| m | 1 << c);
    let cards: Vec<&str> = pool()
        .iter()
        .filter(|(_, ci)| ci & !mask == 0)
        .map(|(n, _)| n.as_str())
        .collect();
    let db = CardDb::global();
    let mut deck: Vec<Arc<CardDef>> = (0..17)
        .map(|i| db.get(BASICS[colors[i % 2]]).expect("basic land"))
        .collect();
    let mut spells: Vec<Arc<CardDef>> = Vec::new();
    for _ in 0..3000 {
        if spells.len() == 12 || cards.is_empty() {
            break;
        }
        let name = cards[rng.gen_range(0..cards.len())];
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

/// Plays one game and compares every record of it.
pub fn game(seed: u64, turns: u32, opts: &Opts, progress: &Arc<Progress>) -> Tally {
    let mut t = Tally::default();
    let decks = vec![deck(seed.wrapping_mul(2)), deck(seed.wrapping_mul(2) + 1)];
    let agents: Vec<Box<dyn Agent>> = (0..2)
        .map(|i| {
            Box::new(Watched {
                inner: RandomAgent::new(seed ^ (0x57ac + i)),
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
    mtg_engine::stack_export::start();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = Game::new(config, decks, agents);
        g.run();
    }));
    let records = mtg_engine::stack_export::finish();
    if progress.stopped() {
        // The guard gave up on the game: nobody waits for its result.
        return Tally::default();
    }
    if r.is_err() {
        t.error(&format!("engine or export panicked (game {seed} aborted)"));
    }
    for (i, rec) in records.iter().enumerate() {
        let label = format!("seed {seed} record {i}");
        match crate::record_guard::catch(|| {
            let mut x = Tally::default();
            x.record(&label, rec, opts);
            x
        }) {
            Ok(x) => t.merge(x),
            Err(m) => t.error(&format!("comparison panicked ({label}): {m}")),
        }
    }
    t
}

/// Plays games `seed`..`seed + n`, each on a thread of its own given at most `limit`.
pub fn run(n: u64, seed: u64, jobs: usize, turns: u32, limit: Duration, opts: &Opts) -> Tally {
    eprintln!("target-heavy pool: {} cards", pool().len());
    let total = Mutex::new(Tally::default());
    let shared = Arc::new(opts.copy());
    let rep = Reporting {
        tool: "stack-diff",
        args: format!(" --turns {turns}"),
        dump: opts.dump.as_deref(),
        limit,
    };
    let not_played = game_guard::run_games(
        n,
        seed,
        jobs,
        limit,
        Some(256 << 20),
        Arc::new(move |s, progress| game(s, turns, &shared, &progress)),
        &|s, r| {
            let t = r.unwrap_or_else(|f| {
                let mut t = Tally::default();
                t.error(&rep.report(s, &f));
                t
            });
            if !opts.quiet {
                eprintln!("game {s}: {} records, {} disagree", t.records, t.disagreed);
            }
            total.lock().unwrap_or_else(|e| e.into_inner()).merge(t);
        },
    );
    let mut t = total.into_inner().unwrap_or_else(|e| e.into_inner());
    if not_played > 0 {
        t.error(&rep.not_played(not_played, n));
    }
    t
}
