//! (b) Random games and (c) multiplayer and variant games, every settle loop compared.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! spells from the settle-heavy pool: cards whose abilities the settle loop reads (dies,
//! leaves-the-battlefield, sacrifice, loses-the-game and becomes-unattached triggers,
//! chapter abilities, state triggers, legend-rule exemptions, "can't lose", Teysa-style
//! additional triggers, regeneration, deathtouch, -1/-1 counters, indestructible) or whose
//! types the state-based actions read (legendary, world, Aura, Equipment, Saga,
//! planeswalker, battle).
//!
//! The variant rotates with the seed: two-player (two in six games), Free-for-All with four
//! players, Two-Headed Giant, Commander (two players, a legendary creature of the deck as
//! each commander), Archenemy (one against three, with a scheme deck) and Planechase (a
//! planar deck each). `--variant NAME` keeps one.

use super::{Opts, Tally};
use crate::game_guard::{self, Progress, Reporting, Watched};
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::decision::Agent;
use mtg_engine::game::{Game, GameConfig};
use mtg_engine::types::PlayerId;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde_json::Value as J;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

/// Markers of settle-relevant constructs in a card's compiled abilities (their JSON).
const MARKERS: [&str; 22] = [
    "\"Dies\"",
    "\"LeavesBattlefield\"",
    "\"Sacrificed\"",
    "\"YouSacrifice\"",
    "\"PlayerLoses\"",
    "\"BecomesUnattached\"",
    "chapter:",
    "\"State\"",
    "\"StateOf\"",
    "LegendRuleExempt",
    "CantLoseGame",
    "AdditionalTrigger",
    "\"Regenerate\"",
    "\"Deathtouch\"",
    "-1/-1",
    "\"Wither\"",
    "\"Infect\"",
    "\"Indestructible\"",
    "\"Persist\"",
    "\"Undying\"",
    "\"ZoneChange\"",
    "\"Toxic\"",
];

const TYPE_WORDS: [&str; 7] = [
    "Legendary",
    "World",
    "Aura",
    "Equipment",
    "Saga",
    "Planeswalker",
    "Battle",
];

struct Pool {
    /// (name, WUBRG color identity mask, legendary creature)
    cards: Vec<(String, u8, bool)>,
    planes: Vec<String>,
    schemes: Vec<String>,
}

fn mask_of(ci: &[String]) -> u8 {
    ci.iter().fold(0u8, |m, s| {
        m | match s.as_str() {
            "W" => 1,
            "U" => 2,
            "B" => 4,
            "R" => 8,
            "G" => 16,
            _ => 0,
        }
    })
}

fn pool() -> &'static Pool {
    static POOL: OnceLock<Pool> = OnceLock::new();
    POOL.get_or_init(|| {
        let db = CardDb::global();
        let mut p = Pool {
            cards: Vec::new(),
            planes: Vec::new(),
            schemes: Vec::new(),
        };
        for c in mtg_data::cards().iter() {
            if !c.is_paper() {
                continue;
            }
            let tl = c.type_line.as_deref().unwrap_or("");
            let front = tl.split(" // ").next().unwrap_or(tl);
            let Some(def) = db.get(&c.name) else {
                continue;
            };
            if !def.is_fully_supported() {
                continue;
            }
            let supplementary = front.starts_with("Plane ")
                || front.contains("Phenomenon")
                || front.contains("Scheme");
            if !supplementary && !c.is_legal_somewhere() {
                continue;
            }
            if front.starts_with("Plane ") || front.contains("Phenomenon") {
                p.planes.push(c.name.clone());
                continue;
            }
            if front.contains("Scheme") {
                p.schemes.push(c.name.clone());
                continue;
            }
            if !c.is_playable_card() {
                continue;
            }
            if front.is_empty() || front.contains("Land") || c.cmc.unwrap_or(0.0) > 6.0 {
                continue;
            }
            let typed = TYPE_WORDS.iter().any(|w| front.contains(w));
            if !typed && !settle_heavy(&def) {
                continue;
            }
            let legendary_creature = front.contains("Legendary") && front.contains("Creature");
            p.cards.push((
                c.name.clone(),
                mask_of(&c.color_identity),
                legendary_creature,
            ));
        }
        p.cards.sort();
        p.planes.sort();
        p.schemes.sort();
        p
    })
}

fn settle_heavy(def: &CardDef) -> bool {
    def.faces.iter().any(|f| {
        let j = serde_json::to_string(&f.chars.abilities).unwrap_or_default();
        MARKERS.iter().any(|m| j.contains(m))
    })
}

/// A random deck (and a commander for it, if `commander`).
fn deck(rng: &mut ChaCha8Rng, commander: bool) -> (Vec<Arc<CardDef>>, Option<String>) {
    const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let mut colors: Vec<usize> = (0..5).collect();
    colors.shuffle(rng);
    colors.truncate(2);
    let mask = colors.iter().fold(0u8, |m, &c| m | 1 << c);
    let candidates: Vec<&(String, u8, bool)> = pool()
        .cards
        .iter()
        .filter(|(_, ci, _)| ci & !mask == 0)
        .collect();
    let db = CardDb::global();
    let mut out: Vec<Arc<CardDef>> = (0..17)
        .map(|i| db.get(BASICS[colors[i % 2]]).expect("basic land"))
        .collect();
    let mut cmd = None;
    if commander {
        let legends: Vec<&&(String, u8, bool)> = candidates.iter().filter(|c| c.2).collect();
        if let Some(c) = legends.choose(rng) {
            cmd = Some(c.0.clone());
        }
    }
    let mut spells: Vec<Arc<CardDef>> = Vec::new();
    for _ in 0..3000 {
        if spells.len() == 12 || candidates.is_empty() {
            break;
        }
        let name = &candidates[rng.gen_range(0..candidates.len())].0;
        if spells.iter().any(|d| d.name.eq_ignore_ascii_case(name)) || Some(name) == cmd.as_ref() {
            continue;
        }
        if let Some(d) = db.get(name) {
            spells.push(d);
        }
    }
    for i in 0..23 {
        if let Some(s) = spells.get(i % spells.len().max(1)) {
            out.push(s.clone());
        }
    }
    if let Some(c) = &cmd {
        if let Some(d) = db.get(c) {
            out.push(d);
        }
    }
    (out, cmd)
}

pub const VARIANTS: [&str; 7] = [
    "two-player",
    "two-player",
    "free-for-all",
    "two-headed-giant",
    "commander",
    "archenemy",
    "planechase",
];

/// Plays one game and compares every settle loop of it (its agents report each decision to
/// `progress`, the wall-clock guard's, `crate::game_guard`).
pub fn game(
    seed: u64,
    turns: u32,
    only: Option<&str>,
    opts: &Opts,
    progress: &Arc<Progress>,
) -> Tally {
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let variant = only.unwrap_or(VARIANTS[(seed % VARIANTS.len() as u64) as usize]);
    let db = CardDb::global();
    let (players, mut config) = match variant {
        "free-for-all" => (4, GameConfig::free_for_all()),
        "two-headed-giant" => (4, GameConfig::two_headed_giant(vec![0, 1, 0, 1])),
        "commander" => (2, GameConfig::commander_game()),
        "archenemy" => (4, GameConfig::archenemy_game(vec![0, 1, 1, 1])),
        "planechase" => (2, GameConfig::planechase_game()),
        _ => (2, GameConfig::default()),
    };
    config.seed = seed;
    config.max_turns = turns;
    config.max_actions = 3000;
    let mut decks = Vec::new();
    let mut commanders = Vec::new();
    for p in 0..players {
        let (mut d, cmd) = deck(&mut rng, variant == "commander");
        if variant == "archenemy" && p == 0 {
            let mut schemes: Vec<&String> = pool().schemes.iter().collect();
            schemes.shuffle(&mut rng);
            for s in schemes.into_iter().take(10) {
                if let Some(c) = db.get(s) {
                    d.push(c.clone());
                    d.push(c);
                }
            }
        }
        if variant == "planechase" {
            let mut planes: Vec<&String> = pool().planes.iter().collect();
            planes.shuffle(&mut rng);
            for s in planes.into_iter().take(10) {
                if let Some(c) = db.get(s) {
                    d.push(c);
                }
            }
        }
        decks.push(d);
        commanders.push(cmd);
    }
    let agents: Vec<Box<dyn Agent>> = (0..players)
        .map(|i| {
            Box::new(Watched {
                inner: RandomAgent::new(seed ^ (0x5e77 + i as u64)),
                progress: progress.clone(),
            }) as Box<dyn Agent>
        })
        .collect();
    let tally = Arc::new(Mutex::new(Tally::default()));
    let records: Arc<Mutex<Vec<J>>> = Arc::default();
    {
        let records = records.clone();
        mtg_engine::settle_export::set_sink(Some(Box::new(move |r: J| {
            if r["eventful"] == true {
                records.lock().unwrap_or_else(|e| e.into_inner()).push(r);
            }
        })));
    }
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = Game::new(config, decks, agents);
        for (i, c) in commanders.iter().enumerate() {
            if let Some(c) = c {
                g.designate_commander(PlayerId(i as u8), c);
            }
        }
        g.run();
    }));
    mtg_engine::settle_export::set_sink(None);
    if progress.stopped() {
        // The guard gave up on the game: nobody waits for its result.
        return Tally::default();
    }
    let mut t = std::mem::take(&mut *tally.lock().unwrap_or_else(|e| e.into_inner()));
    let recs = std::mem::take(&mut *records.lock().unwrap_or_else(|e| e.into_inner()));
    for (i, rec) in recs.iter().enumerate() {
        if rec["eventful"] != true {
            continue;
        }
        let label = format!(
            "seed {seed} {variant} turn {} settle {i}",
            rec["turn"].as_u64().unwrap_or(0)
        );
        let compared = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut one = Tally::default();
            one.record(&label, rec, opts);
            one
        }));
        match compared {
            Ok(one) => t.merge(one),
            Err(_) => t.error(&format!("comparison panicked ({label})")),
        }
    }
    if r.is_err() {
        t.error(&format!("engine panicked (game {seed} aborted)"));
    }
    t
}

/// Plays games `seed`..`seed + n`, each on a thread of its own given at most `limit`
/// (a game still running then is a HANG: reported, counted as an error, and left behind).
pub fn run(
    n: u64,
    seed: u64,
    jobs: usize,
    turns: u32,
    only: Option<&str>,
    limit: Duration,
    opts: &Opts,
) -> Tally {
    let p = pool();
    eprintln!(
        "settle-heavy pool: {} cards, {} planes, {} schemes",
        p.cards.len(),
        p.planes.len(),
        p.schemes.len()
    );
    let total = Mutex::new(Tally::default());
    let shared = Arc::new(opts.copy());
    let rep = Reporting {
        tool: "settle-diff",
        args: match only {
            Some(v) => format!(" --turns {turns} --variant {v}"),
            None => format!(" --turns {turns}"),
        },
        dump: opts.dump.as_deref(),
        limit,
    };
    let only = only.map(String::from);
    let not_played = game_guard::run_games(
        n,
        seed,
        jobs,
        limit,
        Some(256 << 20),
        Arc::new(move |s, progress| game(s, turns, only.as_deref(), &shared, &progress)),
        &|s, r| {
            let t = r.unwrap_or_else(|f| {
                let mut t = Tally::default();
                t.error(&rep.report(s, &f));
                t
            });
            if !opts.quiet {
                eprintln!("game {s}: {} loops, {} disagree", t.records, t.disagreed);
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
