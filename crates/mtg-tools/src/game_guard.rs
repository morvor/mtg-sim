//! The per-game wall-clock guard of the comparison harnesses' random games (`layers-diff`,
//! `combat-diff` and `settle-diff` `--games`; work item harness-robustness-1).
//!
//! A hung game used to hold its worker until the CI job's timeout, which kills the job
//! with no summary and no artifact. Here each game runs on a thread of its own, and its
//! worker waits for the result at most `--game-timeout` seconds ([`DEFAULT_LIMIT_SECS`]
//! unless given). A game still running then is reported as a HANG: a `HANG:` line on
//! stdout with its seed, where its last decision was and the command that replays it, a
//! `hang_seed_<N>.json` in the `--dump` directory, and an error of the run (the summary
//! counts them, and the run exits 1); the worker goes on with the next game.
//!
//! A thread can't be killed in Rust, so a hung game's thread is left behind (detached):
//! nothing waits for it, and it ends with the process once the summary is printed. A game
//! that is only slow, still making decisions, is stopped cooperatively: its agents call
//! [`Progress::see`] at each decision, which unwinds the game (silently, with
//! `resume_unwind`) once the guard gave up on it, so its thread ends and stops using a
//! core. A game stuck inside one engine call (no decisions) keeps its thread busy until the
//! process exits. A cooperative deadline alone (checked in the game loop) wouldn't do: the
//! hangs met so far (docs/agents/items/mana-solver-x-color-hang.md) were inside one call.
//!
//! The test-only variable [`HANG_SEED_ENV`] (a comma-separated list of game seeds) makes
//! those games sleep at their first decision until the guard gives up on them, then unwind
//! as a slow game does, to check this machinery from the command line; the unit tests below
//! use [`hang_for_test`] instead.

use mtg_engine::decision::{Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::turn::Step;
use mtg_engine::types::PlayerId;
use serde_json::json;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The default of `--game-timeout`, in seconds: generous (the nightly games take well under
/// a second each on average, the slowest measured 8.3 s, a layers-diff game), well under the
/// jobs' 60-minute timeout.
pub const DEFAULT_LIMIT_SECS: u64 = 300;

/// Test-only: game seeds (comma-separated) made to sleep until the guard gives up on them.
pub const HANG_SEED_ENV: &str = "MTG_DIFF_TEST_HANG_SEEDS";

/// The value of `--game-timeout SECS`, or the default.
pub fn limit_from_args(args: &[String]) -> Duration {
    let secs = args
        .iter()
        .position(|a| a == "--game-timeout")
        .and_then(|i| args.get(i + 1))
        .map(|s| s.parse::<u64>().expect("--game-timeout SECS"))
        .unwrap_or(DEFAULT_LIMIT_SECS);
    Duration::from_secs(secs.max(1))
}

/// Where a game is: its last decision, and whether the guard gave up on it.
#[derive(Default)]
pub struct Progress {
    stop: AtomicBool,
    /// Test-only ([`HANG_SEED_ENV`]): the game sleeps at its first checkpoint until the
    /// guard gives up on it.
    hang: bool,
    last: Mutex<Option<Seen>>,
}

/// A game's last decision.
#[derive(Clone, Copy)]
struct Seen {
    decisions: u64,
    player: u8,
    turn: u32,
    step: Step,
    actions: u64,
}

/// The unwinding payload of a game stopped by the guard.
struct Stopped;

impl Progress {
    /// Called by the game's agents at each decision: notes where the game is, and unwinds
    /// the game once the guard gave up on it.
    pub fn see(&self, g: &Game, p: PlayerId) {
        // Plain values only (formatted when reported): this runs at every decision.
        if let Ok(mut last) = self.last.try_lock() {
            let n = last.map_or(0, |l| l.decisions);
            *last = Some(Seen {
                decisions: n + 1,
                player: p.0,
                turn: g.turn.number,
                step: g.turn.step,
                actions: g.actions_taken,
            });
        }
        self.checkpoint();
    }

    /// Unwinds the game if the guard gave up on it (for a game that is slow, not stuck).
    pub fn checkpoint(&self) {
        if self.hang {
            // Test-only: a game that never finishes, until the guard gives up on it.
            while !self.stop.load(Ordering::Relaxed) {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        if self.stop.load(Ordering::Relaxed) {
            std::panic::resume_unwind(Box::new(Stopped));
        }
    }

    fn last(&self) -> Option<String> {
        let l = (*self.last.lock().unwrap_or_else(|e| e.into_inner()))?;
        Some(format!(
            "decision {} (P{}, turn {}, {:?}, {} actions taken)",
            l.decisions, l.player, l.turn, l.step, l.actions
        ))
    }
}

/// An agent that tells the guard about each decision, then decides as `inner` does.
pub struct Watched<A: Agent> {
    pub inner: A,
    pub progress: Arc<Progress>,
}

impl<A: Agent> Agent for Watched<A> {
    fn name(&self) -> &str {
        self.inner.name()
    }

    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        self.progress.see(g, p);
        self.inner.decide(g, p, d)
    }
}

/// Game threads still running (finished, or stopped by the guard, they're gone).
static RUNNING: AtomicUsize = AtomicUsize::new(0);

/// The game threads still running, a hung one included.
#[cfg(test)]
pub fn running() -> usize {
    RUNNING.load(Ordering::SeqCst)
}

fn hang_seeds() -> &'static Mutex<Vec<u64>> {
    static SEEDS: OnceLock<Mutex<Vec<u64>>> = OnceLock::new();
    SEEDS.get_or_init(|| {
        Mutex::new(
            std::env::var(HANG_SEED_ENV)
                .unwrap_or_default()
                .split(',')
                .filter_map(|s| s.trim().parse().ok())
                .collect(),
        )
    })
}

/// Test-only: makes the game of `seed` sleep until the guard gives up on it.
#[cfg(test)]
pub fn hang_for_test(seed: u64) {
    hang_seeds().lock().unwrap().push(seed);
}

/// A game the guard didn't get a result of.
pub enum Failed {
    /// Still running after the limit: where it was last.
    Hang { last: Option<String> },
    /// Its thread ended without a result (a panic outside the game's own catch).
    Lost,
}

/// What a run needs to report a HANG.
pub struct Reporting<'a> {
    /// The harness's command name, for the reproduce command (`layers-diff`, ...).
    pub tool: &'a str,
    pub dump: Option<&'a str>,
    pub limit: Duration,
}

impl Reporting<'_> {
    /// Prints the HANG line, writes its dump, and returns the error to count (one key for
    /// every hang, so the summary's count is the number of hangs).
    pub fn report(&self, seed: u64, failed: &Failed) -> String {
        let secs = self.limit.as_secs();
        match failed {
            Failed::Hang { last } => {
                let at = last.as_deref().unwrap_or("before its first decision");
                let replay = format!(
                    "cargo run --release -p mtg-tools -- {} --games 1 --seed {seed}",
                    self.tool
                );
                println!(
                    "HANG: game {seed} still running after {secs} s (last seen: {at}); left \
                     behind (stopped at its next decision, if it makes one), the run goes on. \
                     Reproduce: {replay}"
                );
                if let Some(dir) = self.dump {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = std::fs::write(
                        format!("{dir}/hang_seed_{seed}.json"),
                        serde_json::to_string_pretty(&json!({
                            "hang": true,
                            "seed": seed,
                            "limit_secs": secs,
                            "last_seen": last,
                            "reproduce": replay,
                        }))
                        .unwrap_or_default(),
                    );
                }
                format!("HANG: game still running after {secs} s (--game-timeout; each named on a HANG line)")
            }
            Failed::Lost => {
                println!("LOST: game {seed}: its thread ended without a result");
                format!("game thread ended without a result (game {seed})")
            }
        }
    }
}

/// Plays games `seed`, `seed + 1`, ..., `seed + n - 1` with `jobs` workers, each game on
/// a thread of its own (with `stack` bytes of stack, or the default) given at most
/// `limit`; `done` gets each game's result or why there is none, as the games end.
pub fn run_games<T: Send + 'static>(
    n: u64,
    seed: u64,
    jobs: usize,
    limit: Duration,
    stack: Option<usize>,
    game: Arc<dyn Fn(u64, Arc<Progress>) -> T + Send + Sync>,
    done: &(dyn Fn(u64, Result<T, Failed>) + Sync),
) {
    let next = Mutex::new(0u64);
    let slowest = Mutex::new((Duration::ZERO, 0u64));
    std::thread::scope(|sc| {
        for _ in 0..jobs.max(1) {
            sc.spawn(|| loop {
                let i = {
                    let mut x = next.lock().unwrap_or_else(|e| e.into_inner());
                    if *x >= n {
                        return;
                    }
                    *x += 1;
                    *x - 1
                };
                let s = seed + i;
                let start = Instant::now();
                let r = play(s, limit, stack, game.clone());
                let took = start.elapsed();
                {
                    let mut w = slowest.lock().unwrap_or_else(|e| e.into_inner());
                    if r.is_ok() && took > w.0 {
                        *w = (took, s);
                    }
                }
                done(s, r);
            });
        }
    });
    let (took, s) = *slowest.lock().unwrap_or_else(|e| e.into_inner());
    if n > 0 {
        eprintln!(
            "slowest game: {s}, {:.1} s (--game-timeout {} s)",
            took.as_secs_f64(),
            limit.as_secs()
        );
    }
}

/// Plays one game on a thread of its own and waits for it at most `limit`.
fn play<T: Send + 'static>(
    seed: u64,
    limit: Duration,
    stack: Option<usize>,
    game: Arc<dyn Fn(u64, Arc<Progress>) -> T + Send + Sync>,
) -> Result<T, Failed> {
    let (tx, rx) = mpsc::channel();
    let progress = Arc::new(Progress {
        hang: hang_seeds()
            .lock()
            .map(|v| v.contains(&seed))
            .unwrap_or(false),
        ..Default::default()
    });
    let p2 = progress.clone();
    let mut b = std::thread::Builder::new();
    if let Some(s) = stack {
        b = b.stack_size(s);
    }
    RUNNING.fetch_add(1, Ordering::SeqCst);
    let spawned = b.spawn(move || {
        struct Leaving;
        impl Drop for Leaving {
            fn drop(&mut self) {
                RUNNING.fetch_sub(1, Ordering::SeqCst);
            }
        }
        let _leaving = Leaving;
        // The guard's own unwinding (Stopped) ends here; a result nobody waits for any
        // more is dropped.
        if let Ok(r) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| game(seed, p2))) {
            let _ = tx.send(r);
        }
    });
    if spawned.is_err() {
        RUNNING.fetch_sub(1, Ordering::SeqCst);
        return Err(Failed::Lost);
    }
    match rx.recv_timeout(limit) {
        Ok(r) => Ok(r),
        Err(RecvTimeoutError::Disconnected) => Err(Failed::Lost),
        Err(RecvTimeoutError::Timeout) => {
            progress.stop.store(true, Ordering::Relaxed);
            Err(Failed::Hang {
                last: progress.last(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A game that sleeps (the test switch) and one that is slow but makes decisions are
    /// both reported as hangs; the other games' results all arrive, the run ends soon after
    /// the limit, and both stopped games' threads end.
    #[test]
    fn a_hung_game_is_reported_and_the_run_goes_on() {
        const SEED: u64 = 7_700_000;
        hang_for_test(SEED + 1);
        let limit = Duration::from_millis(500);
        let game: Arc<dyn Fn(u64, Arc<Progress>) -> u64 + Send + Sync> =
            Arc::new(move |s, progress| {
                // A decision (the test switch makes SEED + 1 sleep at it).
                progress.checkpoint();
                if s == SEED + 3 {
                    // Slow, but making decisions: stopped at the first one after the limit.
                    loop {
                        progress.checkpoint();
                        std::thread::sleep(Duration::from_millis(10));
                    }
                }
                s * 2
            });
        let got = Mutex::new(Vec::new());
        let hung = Mutex::new(Vec::new());
        let errors = Mutex::new(Vec::new());
        let rep = Reporting {
            tool: "layers-diff",
            dump: None,
            limit,
        };
        let start = Instant::now();
        run_games(6, SEED, 2, limit, None, game, &|s, r| match r {
            Ok(v) => got.lock().unwrap().push((s, v)),
            Err(f) => {
                errors.lock().unwrap().push(rep.report(s, &f));
                hung.lock().unwrap().push(s);
            }
        });
        let took = start.elapsed();
        let mut got = got.into_inner().unwrap();
        got.sort();
        let mut hung = hung.into_inner().unwrap();
        hung.sort();
        assert_eq!(hung, vec![SEED + 1, SEED + 3]);
        let finished: Vec<u64> = got.iter().map(|(s, _)| *s).collect();
        assert_eq!(finished, vec![SEED, SEED + 2, SEED + 4, SEED + 5]);
        assert!(got.iter().all(|(s, v)| *v == s * 2));
        // One key for every hang: the summary's count is the number of hangs.
        let errors = errors.into_inner().unwrap();
        assert_eq!(errors.len(), 2);
        assert_eq!(errors[0], errors[1]);
        assert!(errors[0].starts_with("HANG"));
        assert!(took < Duration::from_secs(20), "the run took {took:?}");
        // Both stopped games' threads end (the sleeping one and the slow one).
        let wait = Instant::now();
        while running() > 0 && wait.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(running(), 0);
    }
}
