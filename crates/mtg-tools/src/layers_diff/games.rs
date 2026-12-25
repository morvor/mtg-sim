//! (b) Random games of layer-heavy decks, compared at each priority pass.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! spells whose compiled abilities generate layer effects (lords and anthems, type-, color-,
//! text-, control- and ability-changing statics and spells, copy effects, P/T setting),
//! the every-card sweep's pool restricted to layer-heavy cards.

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

/// Markers of layer-relevant constructs in a card's compiled abilities (their JSON).
const MARKERS: [&str; 23] = [
    "\"Continuous\"",
    "\"Copy\"",
    "CopyOf",
    "BecomeCopy",
    "\"SetTypes\"",
    "\"AddTypes\"",
    "\"RemoveTypes\"",
    "\"AddSubtypes\"",
    "\"SetSubtypes\"",
    "\"ChangeText\"",
    "\"SetController\"",
    "RemoveAllAbilities",
    "SetBasicLandType",
    "\"SetPT\"",
    "\"CdaPT\"",
    "AllCreatureTypes",
    "FullTextOf",
    "\"SetColors\"",
    "\"AddColors\"",
    "\"SetName\"",
    "\"SwitchPT\"",
    "\"RemoveKeyword\"",
    "\"AddAbility\"",
];

/// Layer-heavy nonland cards (name, WUBRG color identity mask).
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
            if !def.is_fully_supported() || !layer_heavy(&def) {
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

fn layer_heavy(def: &CardDef) -> bool {
    def.faces.iter().any(|f| {
        let j = serde_json::to_string(&f.chars.abilities).unwrap_or_default();
        MARKERS.iter().any(|m| j.contains(m))
    })
}

/// A random deck from the layer-heavy pool.
pub fn deck(seed: u64) -> Vec<Arc<CardDef>> {
    const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut colors: Vec<usize> = (0..5).collect();
    colors.shuffle(&mut rng);
    colors.truncate(2);
    let mask = colors.iter().fold(0u8, |m, &c| m | 1 << c);
    let candidates: Vec<&str> = pool()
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
        if spells.len() == 12 || candidates.is_empty() {
            break;
        }
        let name = candidates[rng.gen_range(0..candidates.len())];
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

/// A random agent that snapshots the game at each of its priority decisions.
struct Snapshotter {
    inner: RandomAgent,
    shared: Arc<Mutex<Shared>>,
}

struct Shared {
    tally: Tally,
    seed: u64,
    last: Option<(u64, u32, usize, usize, usize)>,
    opts: Opts,
}

impl Agent for Snapshotter {
    fn name(&self) -> &str {
        "layers-diff"
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if matches!(d, Decision::Priority { .. }) {
            snapshot(g, &self.shared);
        }
        self.inner.decide(g, p, d)
    }
}

fn snapshot(g: &Game, shared: &Arc<Mutex<Shared>>) {
    let mut s = shared.lock().unwrap_or_else(|e| e.into_inner());
    let key = (
        g.actions_taken,
        g.turn.number,
        g.battlefield.len(),
        g.stack.len(),
        g.effects.len(),
    );
    if s.last == Some(key) {
        return;
    }
    s.last = Some(key);
    let label = format!(
        "seed {} turn {} {:?} action {}",
        s.seed, g.turn.number, g.turn.step, g.actions_taken
    );
    // A panic while recomputing or exporting is an error of the run (it fails), not a
    // skipped state.
    let exported = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let fresh;
        let g = if g.dirty {
            let mut c = g.clone();
            c.recompute();
            fresh = c;
            &fresh
        } else {
            g
        };
        if !mtg_engine::layers_export::layer_relevant(g) {
            return None;
        }
        Some(mtg_engine::layers_export::export(g))
    }));
    match exported {
        Err(_) => s.tally.error(&format!("export panicked ({label})")),
        Ok(None) => {}
        Ok(Some(Err(r))) => s.tally.skip(&r),
        Ok(Some(Ok(x))) => {
            let Shared { tally, opts, .. } = &mut *s;
            tally.record(&label, &x.state, &x.observed, opts);
        }
    }
}

/// Plays one game and compares every priority pass of it (its agents report each decision
/// to `progress`, the wall-clock guard's, `crate::game_guard`).
pub fn game(seed: u64, turns: u32, opts: &Opts, progress: &Arc<Progress>) -> Tally {
    let shared = Arc::new(Mutex::new(Shared {
        tally: Tally::default(),
        seed,
        last: None,
        opts: opts.clone(),
    }));
    let decks = vec![deck(seed.wrapping_mul(2)), deck(seed.wrapping_mul(2) + 1)];
    let agents: Vec<Box<dyn Agent>> = (0..2)
        .map(|i| {
            Box::new(Watched {
                inner: Snapshotter {
                    inner: RandomAgent::new(seed ^ (0x1234 + i)),
                    shared: shared.clone(),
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
    let mut g = Game::new(config, decks, agents);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        g.run();
    }));
    drop(g);
    if progress.stopped() {
        // The guard gave up on the game: nobody waits for its result.
        return Tally::default();
    }
    let mut s = match Arc::try_unwrap(shared) {
        Ok(m) => m.into_inner().unwrap_or_else(|e| e.into_inner()),
        Err(a) => {
            let mut s = a.lock().unwrap_or_else(|e| e.into_inner());
            let t = std::mem::take(&mut s.tally);
            return t;
        }
    };
    if r.is_err() {
        // An engine bug the random-deck fuzzer would also find; the run fails on it.
        s.tally
            .error(&format!("engine panicked (game {seed} aborted)"));
    }
    s.tally
}

/// Plays games `seed`..`seed + n`, each on a thread of its own given at most `limit`
/// (a game still running then is a HANG: reported, counted as an error, and left behind).
pub fn run(n: u64, seed: u64, jobs: usize, turns: u32, limit: Duration, opts: &Opts) -> Tally {
    eprintln!("layer-heavy pool: {} cards", pool().len());
    let total = Mutex::new(Tally::default());
    let shared = Arc::new(opts.clone());
    let rep = Reporting {
        tool: "layers-diff",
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
                    t.compared, t.disagreed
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
