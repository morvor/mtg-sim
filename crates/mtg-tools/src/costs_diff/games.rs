//! (c) Random games of cost-heavy decks, every spell cast and ability activated compared.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! cards whose compiled abilities change or extend costs (cost changes, convoke, delve,
//! improvise, affinity, kicker, buyback, flashback, undaunted, additional costs, ...), whose
//! mana costs have hybrid, Phyrexian, snow or X symbols, or that make mana (`MARKERS`,
//! `cost_heavy`). The agents are random agents.

use super::{Opts, Tally};
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::decision::Agent;
use mtg_engine::game::{Game, GameConfig};
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::sync::{Arc, Mutex, OnceLock};

/// Markers of cost constructs in a card's compiled abilities (their JSON).
const MARKERS: [&str; 18] = [
    "\"CostModifier\"",
    "\"Convoke\"",
    "\"Delve\"",
    "\"Improvise\"",
    "\"Affinity\"",
    "\"Kicker\"",
    "\"Multikicker\"",
    "\"Buyback\"",
    "\"Flashback\"",
    "\"Undaunted\"",
    "\"AdditionalCost\"",
    "\"OptionalAdditionalCost\"",
    "\"AlternativeCost\"",
    "\"PayLife\"",
    "\"SacrificeSelf\"",
    "\"AddMana\"",
    "\"TapUntapped\"",
    "\"MinimumSpellCost\"",
];

/// Cost-heavy cards (name, WUBRG color identity mask).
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
            let cost = c.mana_cost.as_deref().unwrap_or("");
            let symbols = cost.contains('/') || cost.contains("{X}") || cost.contains("{S}");
            if !def.is_fully_supported() || !(symbols || cost_heavy(&def)) {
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

fn cost_heavy(def: &CardDef) -> bool {
    def.faces.iter().any(|f| {
        let j = serde_json::to_string(&f.chars.abilities).unwrap_or_default();
        MARKERS.iter().any(|m| j.contains(m))
    })
}

/// A random deck from the cost-heavy pool.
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

/// Plays one game and compares every cost record of it.
pub fn game(seed: u64, turns: u32, opts: &Opts) -> Tally {
    let mut t = Tally::default();
    let decks = vec![deck(seed.wrapping_mul(2)), deck(seed.wrapping_mul(2) + 1)];
    let agents: Vec<Box<dyn Agent>> = (0..2)
        .map(|i| Box::new(RandomAgent::new(seed ^ (0x1234 + i))) as Box<dyn Agent>)
        .collect();
    let config = GameConfig {
        seed,
        max_turns: turns,
        max_actions: 3000,
        ..Default::default()
    };
    mtg_engine::costs_export::start();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = Game::new(config, decks, agents);
        g.run();
    }));
    let records = mtg_engine::costs_export::finish();
    if r.is_err() {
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

pub fn run(n: u64, seed: u64, jobs: usize, turns: u32, opts: &Opts) -> Tally {
    eprintln!("cost-heavy pool: {} cards", pool().len());
    let next = Arc::new(Mutex::new(0u64));
    let total = Arc::new(Mutex::new(Tally::default()));
    std::thread::scope(|sc| {
        for _ in 0..jobs.max(1) {
            let next = next.clone();
            let total = total.clone();
            sc.spawn(move || loop {
                let i = {
                    let mut x = next.lock().unwrap();
                    if *x >= n {
                        return;
                    }
                    *x += 1;
                    *x - 1
                };
                let t = game(seed + i, turns, opts);
                if !opts.quiet {
                    eprintln!(
                        "game {}: {} compared, {} disagree",
                        seed + i,
                        t.total_compared(),
                        t.disagreed
                    );
                }
                total.lock().unwrap().merge(t);
            });
        }
    });
    let mut t = total.lock().unwrap();
    std::mem::take(&mut *t)
}
