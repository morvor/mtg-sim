//! (c) Random games of cost-heavy decks, every spell cast and ability activated compared.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! cards whose compiled abilities change or extend costs (cost changes, convoke, delve,
//! improvise, affinity, kicker, buyback, flashback, undaunted, additional costs, ...), whose
//! mana costs have hybrid, Phyrexian, snow or X symbols, or that make mana (`MARKERS`,
//! `cost_heavy`). The agents are random agents.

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

/// The unit tests' pool: these cards, those of them the filter of [`pool`] keeps (the whole
/// pool takes minutes to build in a debug build).
#[cfg(test)]
const TEST_CARDS: [&str; 14] = [
    "Llanowar Elves",
    "Birds of Paradise",
    "Frogmite",
    "Myr Enforcer",
    "Thoughtcast",
    "Treasure Cruise",
    "Stoke the Flames",
    "Gitaxian Probe",
    "Kitchen Finks",
    "Fireball",
    "Mind Spring",
    "Gut Shot",
    "Dismember",
    "Ghostfire Blade",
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
            #[cfg(test)]
            if !TEST_CARDS.contains(&c.name.as_str()) {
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

/// Plays one game and compares every cost record of it (its agents report each decision to
/// `progress`, the wall-clock guard's, `crate::game_guard`).
pub fn game(seed: u64, turns: u32, opts: &Opts, progress: &Arc<Progress>) -> Tally {
    let mut t = Tally::default();
    let decks = vec![deck(seed.wrapping_mul(2)), deck(seed.wrapping_mul(2) + 1)];
    let agents: Vec<Box<dyn Agent>> = (0..2)
        .map(|i| {
            Box::new(Watched {
                inner: RandomAgent::new(seed ^ (0x1234 + i)),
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
    mtg_engine::costs_export::start();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = Game::new(config, decks, agents);
        g.run();
    }));
    let records = mtg_engine::costs_export::finish();
    if progress.stopped() {
        // The guard gave up on the game: nobody waits for its result.
        return Tally::default();
    }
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

/// Plays games `seed`..`seed + n`, each on a thread of its own given at most `limit`
/// (a game still running then is a HANG: reported, counted as an error, and left behind).
pub fn run(n: u64, seed: u64, jobs: usize, turns: u32, limit: Duration, opts: &Opts) -> Tally {
    eprintln!("cost-heavy pool: {} cards", pool().len());
    let total = Mutex::new(Tally::default());
    let shared = Arc::new(opts.clone());
    let rep = Reporting {
        tool: "costs-diff",
        args: format!(" --turns {turns}"),
        dump: opts.dump.as_deref(),
        limit,
    };
    let not_played = game_guard::run_games(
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
    let mut t = total.into_inner().unwrap_or_else(|e| e.into_inner());
    if not_played > 0 {
        t.error(&rep.not_played(not_played, n));
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `costs-diff --games` plays each game under the wall-clock guard: a game that makes no
    /// progress (the test switch makes it sleep at its first decision) is a HANG, an error of
    /// the run with a dump naming the command that replays it, and the other games are
    /// still played and compared. (The unit tests' pool is `TEST_CARDS`; a game of a debug
    /// build takes well under the 10 s limit.)
    #[test]
    fn a_hung_costs_game_is_reported_and_the_run_goes_on() {
        const SEED: u64 = 8_100_000;
        assert!(pool().len() >= 10, "the test pool: {:?}", pool());
        crate::game_guard::hang_for_test(SEED + 1);
        let dump =
            std::env::temp_dir().join(format!("mtg-tools-costs-hang-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dump);
        let opts = Opts {
            show: 0,
            dump: Some(dump.to_string_lossy().into_owned()),
            quiet: true,
            show_known: false,
        };
        let t = run(3, SEED, 2, 4, Duration::from_secs(10), &opts);
        let hangs: Vec<(&String, &usize)> = t
            .errors
            .iter()
            .filter(|(k, _)| k.starts_with("HANG"))
            .collect();
        assert_eq!(hangs.len(), 1, "errors: {:?}", t.errors);
        assert_eq!(*hangs[0].1, 1, "one game hung");
        assert_eq!(t.errors.len(), 1, "no other error: {:?}", t.errors);
        // The two other games were played and compared (cost-heavy decks cast spells within
        // four turns).
        assert!(t.total_compared() > 0, "nothing compared");
        let text = std::fs::read_to_string(dump.join(format!("hang_seed_{}.json", SEED + 1)))
            .expect("the hang's dump");
        let v: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert_eq!(
            v["reproduce"],
            format!(
                "cargo run --release -p mtg-tools -- costs-diff --games 1 --seed {} --turns 4",
                SEED + 1
            )
        );
        let _ = std::fs::remove_dir_all(&dump);
    }
}
