//! (c) Random games of combat-heavy decks, every combat decision point compared.
//!
//! Decks: two colors, 17 basic lands and 23 cards of 12 distinct fully supported paper
//! cards (at least 9 of them creatures) whose compiled abilities have combat keywords
//! (evasion, first strike, double strike, trample, deathtouch, banding, ...) or combat
//! restrictions, requirements and costs (`MARKERS`): the every-card sweep's pool restricted
//! to combat-heavy cards. The agents are random agents that also divide combat damage at
//! random (and sometimes illegally, which the engine must refuse).
//!
//! Options (nversion-combat-3), the default being the two-player games above, unchanged
//! seed for seed:
//! - `--players N` (3 or more): a free-for-all game (CR 806) with the attack multiple
//!   players option (802, 806.2b);
//! - `--2hg`: a Two-Headed Giant game (CR 810: two teams of two, shared team turns);
//! - `--mix requirements`: of each deck's 12 distinct cards, 4 with combat requirements
//!   or multi-block constructs (`REQUIREMENT_MARKERS`: Lure-like "must be blocked by all",
//!   "attacks/blocks each combat if able", goad, "must be blocked", "can't be blocked
//!   except by N", "can block an additional creature", "can't attack/block alone") and 3
//!   creatures with menace, banding, trample or deathtouch (`MULTI_BLOCK_MARKERS`);
//! - `--brawl`: the agents attack with most creatures (spread over every player and
//!   permanent they can attack) and declare varied blocks: several creatures on one
//!   attacker, creatures blocking several attackers when they can, or at random.

use super::{Opts, Tally};
use crate::game_guard::{self, Progress, Reporting, Watched};
use mtg_engine::agents::RandomAgent;
use mtg_engine::card::{CardDb, CardDef};
use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::{Game, GameConfig, Variant};
use mtg_engine::types::{ObjectId, PlayerId};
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

/// Markers of combat requirements (CR 508.1d, 509.1c) and of constructs that make several
/// creatures block one or one creature block several, for `--mix requirements`.
const REQUIREMENT_MARKERS: [&str; 15] = [
    "\"MustAttack\"",
    "\"MustAttackPlayer\"",
    "\"MustAttackObject\"",
    "\"MustBlock\"",
    "\"MustBeBlocked\"",
    "\"MustBeBlockedByAll\"",
    "\"MustBlockAttacker\"",
    "\"MustBeBlockedBy\"",
    "\"BlockerCountRequirement\"",
    "\"Goad\"",
    "\"Goaded\"",
    "\"MinBlockers\"",
    "\"ExtraBlocks\"",
    "\"CantBlockAlone\"",
    "\"CantAttackAlone\"",
];

/// Markers of the keywords that make blocking with several creatures matter (menace,
/// banding, trample, deathtouch), for `--mix requirements`.
const MULTI_BLOCK_MARKERS: [&str; 4] =
    ["\"Menace\"", "\"Banding\"", "\"Trample\"", "\"Deathtouch\""];

/// A card of the pools: name, WUBRG color identity mask, is a creature, has a requirement,
/// has a multi-block keyword (the last two only for mana value 4 or less, to be cast).
pub struct PoolCard {
    pub name: String,
    pub mask: u8,
    pub creature: bool,
    pub requirement: bool,
    pub multi_block: bool,
}

/// Combat-heavy cards.
pub fn pool() -> &'static [PoolCard] {
    static POOL: OnceLock<Vec<PoolCard>> = OnceLock::new();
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
            if !def.is_fully_supported() || !has_marker(&def, &MARKERS) {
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
            v.push(PoolCard {
                name: c.name.clone(),
                mask,
                creature: front.contains("Creature"),
                requirement: c.cmc.unwrap_or(0.0) <= 4.0 && has_marker(&def, &REQUIREMENT_MARKERS),
                multi_block: c.cmc.unwrap_or(0.0) <= 4.0 && has_marker(&def, &MULTI_BLOCK_MARKERS),
            });
        }
        v.sort_by(|a, b| a.name.cmp(&b.name));
        v
    })
}

fn has_marker(def: &CardDef, markers: &[&str]) -> bool {
    def.faces.iter().any(|f| {
        let j = serde_json::to_string(&f.chars.abilities).unwrap_or_default();
        markers.iter().any(|m| j.contains(m))
    })
}

/// Which cards the decks are built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    /// The combat-heavy pool.
    Default,
    /// Of the 12 distinct cards, 4 with requirements (and constructs making several
    /// creatures block one or one block several), 3 with menace, banding, trample or
    /// deathtouch.
    Requirements,
}

/// A random deck of the mix (`Mix::Default`: the combat-heavy pool, as before the mixes).
pub fn deck_of(seed: u64, mix: Mix) -> Vec<Arc<CardDef>> {
    const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    let mut colors: Vec<usize> = (0..5).collect();
    colors.shuffle(&mut rng);
    colors.truncate(2);
    let mask = colors.iter().fold(0u8, |m, &c| m | 1 << c);
    let fits = |ci: u8| ci & !mask == 0;
    let creatures: Vec<&str> = pool()
        .iter()
        .filter(|c| fits(c.mask) && c.creature)
        .map(|c| c.name.as_str())
        .collect();
    let others: Vec<&str> = pool()
        .iter()
        .filter(|c| fits(c.mask) && !c.creature)
        .map(|c| c.name.as_str())
        .collect();
    let required: Vec<&str> = pool()
        .iter()
        .filter(|c| fits(c.mask) && c.requirement)
        .map(|c| c.name.as_str())
        .collect();
    let multi: Vec<&str> = pool()
        .iter()
        .filter(|c| fits(c.mask) && c.multi_block && c.creature)
        .map(|c| c.name.as_str())
        .collect();
    let db = CardDb::global();
    let mut deck: Vec<Arc<CardDef>> = (0..17)
        .map(|i| db.get(BASICS[colors[i % 2]]).expect("basic land"))
        .collect();
    let mut spells: Vec<Arc<CardDef>> = Vec::new();
    let mut n_creatures = 0;
    for _ in 0..3000 {
        if spells.len() == 12 {
            break;
        }
        let from = if mix == Mix::Requirements && spells.len() < 4 && !required.is_empty() {
            &required
        } else if mix == Mix::Requirements && spells.len() < 7 && !multi.is_empty() {
            &multi
        } else if (mix == Mix::Default && spells.len() < 9)
            || (mix == Mix::Requirements && n_creatures < 9)
            || others.is_empty()
        {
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
            if pool().iter().any(|c| c.name == name && c.creature) {
                n_creatures += 1;
            }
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

/// The games' settings.
#[derive(Clone, Copy, Debug)]
pub struct Setup {
    /// Players (2: the default two-player game; more: free-for-all, attacking multiple
    /// players).
    pub players: usize,
    /// Two-Headed Giant (four players in two teams; `players` is ignored).
    pub two_headed_giant: bool,
    pub mix: Mix,
    /// The agents' attack and block declarations: `Brawler`'s instead of the random agent's.
    pub brawl: bool,
    pub turns: u32,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            players: 2,
            two_headed_giant: false,
            mix: Mix::Default,
            brawl: false,
            turns: 14,
        }
    }
}

impl Setup {
    pub fn seats(&self) -> usize {
        if self.two_headed_giant {
            4
        } else {
            self.players.max(2)
        }
    }

    /// The options that give these settings (for the command that replays a game).
    pub fn args(&self) -> String {
        let mut a = String::new();
        if self.two_headed_giant {
            a.push_str(" --2hg");
        } else if self.players != 2 {
            a.push_str(&format!(" --players {}", self.players));
        }
        if self.mix == Mix::Requirements {
            a.push_str(" --mix requirements");
        }
        if self.brawl {
            a.push_str(" --brawl");
        }
        a.push_str(&format!(" --turns {}", self.turns));
        a
    }

    pub fn describe(&self) -> String {
        let v = if self.two_headed_giant {
            "Two-Headed Giant".to_string()
        } else if self.players > 2 {
            format!(
                "{}-player free-for-all (attack multiple players)",
                self.players
            )
        } else {
            "two players".to_string()
        };
        format!(
            "{v}, {} decks, {} agents, {} turns",
            match self.mix {
                Mix::Default => "combat-heavy",
                Mix::Requirements => "requirement-mix",
            },
            if self.brawl { "brawling" } else { "random" },
            self.turns
        )
    }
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

/// [`Divider`] with varied attack and block declarations: most creatures attack, spread
/// over what they can attack; blocks gang up on one attacker, use creatures that can
/// block several attackers on several, or are random. An illegal declaration is replaced
/// by the engine with a legal one (CR 508.1, 509.1), so these needn't be legal.
struct Brawler {
    inner: Divider,
    rng: ChaCha8Rng,
}

impl Agent for Brawler {
    fn name(&self) -> &str {
        "combat-diff-brawler"
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::DeclareAttackers { options } => {
                let all = self.rng.gen_bool(0.2);
                let mut v = Vec::new();
                for (a, ts) in options {
                    if all || self.rng.gen_bool(0.75) {
                        if let Some(t) = ts.choose(&mut self.rng) {
                            v.push((*a, *t));
                        }
                    }
                }
                Answer::Attackers(v)
            }
            Decision::DeclareBlockers { options } => {
                let mut attackers: Vec<ObjectId> = options
                    .iter()
                    .flat_map(|(_, a)| a.iter().copied())
                    .collect();
                attackers.sort_unstable();
                attackers.dedup();
                let mut v: Vec<(ObjectId, ObjectId)> = Vec::new();
                let mode = self.rng.gen_range(0..10);
                if mode < 4 && !attackers.is_empty() {
                    // Gang up on one attacker.
                    let a = attackers[self.rng.gen_range(0..attackers.len())];
                    for (b, atts) in options {
                        if atts.contains(&a) && self.rng.gen_bool(0.85) {
                            v.push((*b, a));
                        } else if self.rng.gen_bool(0.3) {
                            if let Some(x) = atts.choose(&mut self.rng) {
                                v.push((*b, *x));
                            }
                        }
                    }
                } else if mode < 7 {
                    // Each creature blocks as many attackers as it can.
                    for (b, atts) in options {
                        if !self.rng.gen_bool(0.7) {
                            continue;
                        }
                        let max = g.max_blocks(*b).unwrap_or(u32::MAX) as usize;
                        let mut a = atts.clone();
                        a.shuffle(&mut self.rng);
                        let n = if self.rng.gen_bool(0.15) {
                            a.len()
                        } else {
                            a.len().min(max.max(1))
                        };
                        v.extend(a.into_iter().take(n).map(|x| (*b, x)));
                    }
                } else {
                    for (b, atts) in options {
                        if self.rng.gen_bool(0.6) {
                            if let Some(a) = atts.choose(&mut self.rng) {
                                v.push((*b, *a));
                            }
                        }
                    }
                }
                Answer::Blockers(v)
            }
            _ => self.inner.decide(g, p, d),
        }
    }
}

/// Plays one game and compares every combat decision point of it (its agents report each
/// decision to `progress`, the wall-clock guard's, `crate::game_guard`).
pub fn game(seed: u64, setup: &Setup, opts: &Opts, progress: &Arc<Progress>) -> Tally {
    let mut t = Tally::default();
    let n = setup.seats();
    let decks: Vec<_> = (0..n as u64)
        .map(|i| deck_of(seed.wrapping_mul(n as u64) + i, setup.mix))
        .collect();
    let agents: Vec<Box<dyn Agent>> = (0..n as u64)
        .map(|i| {
            let d = Divider {
                inner: RandomAgent::new(seed ^ (0x1234 + i)),
                rng: ChaCha8Rng::seed_from_u64(seed ^ (0x9876 + i)),
            };
            let progress = progress.clone();
            if setup.brawl {
                Box::new(Watched {
                    inner: Brawler {
                        inner: d,
                        rng: ChaCha8Rng::seed_from_u64(seed ^ (0x5555 + i)),
                    },
                    progress,
                }) as Box<dyn Agent>
            } else {
                Box::new(Watched { inner: d, progress }) as Box<dyn Agent>
            }
        })
        .collect();
    let mut config = GameConfig {
        seed,
        max_turns: setup.turns,
        max_actions: 1500 * n as u64,
        ..Default::default()
    };
    if setup.two_headed_giant {
        config.variant = Variant::TwoHeadedGiant;
        config.teams = Some(vec![0, 0, 1, 1]);
    } else if n > 2 {
        config.variant = Variant::FreeForAll;
        config.attack_multiple_players = true;
    }
    mtg_engine::combat_export::start(6, seed);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut g = Game::new(config, decks, agents);
        g.run();
    }));
    let records = mtg_engine::combat_export::finish();
    if progress.stopped() {
        // The guard gave up on the game: nobody waits for its result.
        return Tally::default();
    }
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
pub fn run(n: u64, seed: u64, jobs: usize, setup: &Setup, limit: Duration, opts: &Opts) -> Tally {
    eprintln!(
        "combat-heavy pool: {} cards ({} with requirements); {}",
        pool().len(),
        pool().iter().filter(|c| c.requirement).count(),
        setup.describe()
    );
    let total = Mutex::new(Tally::default());
    let shared = Arc::new(opts.clone());
    let setup = *setup;
    let rep = Reporting {
        tool: "combat-diff",
        args: setup.args(),
        dump: opts.dump.as_deref(),
        limit,
    };
    let not_played = game_guard::run_games(
        n,
        seed,
        jobs,
        limit,
        None,
        Arc::new(move |s, progress| game(s, &setup, &shared, &progress)),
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
