//! Command-line simulator: runs games between decks with built-in agents.
//!
//! Usage: mtg-sim [--games N] [--seed S] [--deck FILE]... [--players N] [--random-decks]
//!                [--only G] [--max-turns N] [--max-actions N] [--max-permanents N]
//!                [--slow SECS]
//!                [--timeout SECS] [--check N] [--log] [--agent SEAT=KIND]...
//!                [--transcript FILE] [--auto-pass] [--cards TIER] [--tiers FILE]
//!                [--random-pool FILE]
//!
//! A deck file lists "4 Lightning Bolt" lines; the cards after a "Sideboard" line are the
//! player's sideboard, from which a companion may be revealed as the game starts.
//!
//! `--random-decks` fuzzes the engine: each game gets new random decks of fully supported
//! cards for the players without a `--deck`. A panic doesn't stop the run: the game is
//! reported with the command that reproduces it (`--only G` replays game G of a run), and
//! the process exits with status 1 at the end. A game still going after `--slow` seconds
//! (random agents can pile up effects) is stopped and reported as slow. A game in which no
//! decision was made for `--timeout` seconds is reported as a hang and ends the run with
//! status 2. `--random-pool FILE` draws the random decks' spells only from the cards FILE
//! names (one per line), e.g. the cards with replacement or prevention effects that
//! `mtg-replace-compare pool` writes.
//!
//! `--cards verified|round-trip|compiled` (strict mode, `strict.rs`) sets the lowest card
//! tier a deck may hold (`docs/verified-cards.tsv`, or `--tiers FILE`): `verified` by
//! default for `--deck` files (also alongside `--random-decks`) and the default deck, which
//! are rejected before the first game if a card is below the bar. `--random-decks` keeps
//! every fully supported card for its random decks unless given `--cards`, and then draws
//! only cards at the bar.
//!
//! `--check N` runs the rules checks of `checks.rs` before every Nth priority decision (no
//! state-based action pending, CR 117.5; consistent zones; up-to-date characteristics;
//! damage only on creatures; life totals and counters that add up to the events), and
//! watches every event (the stack and mana pools empty as each step ends, damage gone as
//! each turn begins); a violation is reported like a panic. Fuzzing checks every 4th
//! decision unless told otherwise (`--check 0` turns it off).
//!
//! `mtg-sim --every-card ...` plays games built around every fully supported card in turn
//! (see `every_card.rs`). `mtg-sim --properties ...` checks the metamorphic properties of
//! `docs/PROPERTIES.md` over random games (see `properties.rs`).
//!
//! `--agent SEAT=KIND` chooses who plays a seat (0-based): `random` (the default),
//! `passive` (always lets the engine choose), or `cmd:COMMAND`, an external program
//! speaking the JSON protocol of `docs/AGENT_PROTOCOL.md` on its stdin and stdout, e.g.
//! `--agent 1=cmd:'python3 examples/random_client.py'`. `--transcript FILE` appends every
//! protocol line to FILE; `--auto-pass` passes priority for external agents that can only
//! pass. With an external agent the `--slow` and `--timeout` limits default to a day.
//! `--agent SEAT=replay:FILE` replays the answers seat SEAT gave in a transcript written
//! by `--transcript` (run with the same seed, decks and other agents): every request must
//! be the recorded one, or the game is reported as a rules violation.

use mtg_sim::checks;
mod coverage;
mod decks;
mod every_card;
mod exact;
mod exhaustive;
mod properties;
mod runner;
mod strict;

use decks::{default_deck, load_deck, random_deck_from, DeckList};
use mtg_engine::*;
use rand::rngs::StdRng;
use rand::SeedableRng;
use runner::{install_panic_hook, kind_of, play, AgentSpec, ExternalSettings, GameSpec, Outcome};
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

/// Prints the decks, the command that replays the game and the tail of its log.
pub fn report(decks: &[DeckList], repro: &str, log: &[String], tail: usize) {
    for (p, d) in decks.iter().enumerate() {
        println!("  deck {}: {}", p + 1, d.summary());
    }
    println!("  reproduce: {repro}");
    for l in &log[log.len().saturating_sub(tail)..] {
        println!("    {l}");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--every-card") {
        every_card::run(&args[1..]);
        return;
    }
    if args.iter().any(|a| a == "--properties") {
        properties::run(&args[1..]);
        return;
    }
    let mut games = 100u64;
    let mut seed = 1u64;
    let mut deck_files: Vec<String> = Vec::new();
    let mut players = 0usize;
    let mut random = false;
    let mut only: Option<u64> = None;
    let mut max_turns = 100u32;
    let mut max_actions = GameConfig::default().max_actions;
    let mut max_permanents = runner::MAX_PERMANENTS;
    let mut slow = 60u64;
    let mut timeout = 60u64;
    let mut check: Option<u32> = None;
    let mut log = false;
    let mut random_pool: Option<std::collections::HashSet<String>> = None;
    let mut random_pool_file: Option<String> = None;
    let mut specs: Vec<AgentSpec> = Vec::new();
    let mut external = ExternalSettings::default();
    let mut slow_set = false;
    let mut timeout_set = false;
    let mut strict = strict::Strict::default();
    let mut i = 1;
    let value = |i: usize, what: &str| -> String {
        args.get(i + 1)
            .cloned()
            .unwrap_or_else(|| panic!("{} needs a value", what))
    };
    while i < args.len() {
        if strict.parse_arg(&args, i) {
            i += 2;
            continue;
        }
        match args[i].as_str() {
            "--games" => games = value(i, "--games").parse().expect("--games N"),
            "--seed" => seed = value(i, "--seed").parse().expect("--seed S"),
            "--deck" => deck_files.push(value(i, "--deck")),
            "--players" => players = value(i, "--players").parse().expect("--players N"),
            "--only" => only = Some(value(i, "--only").parse().expect("--only G")),
            "--max-turns" => max_turns = value(i, "--max-turns").parse().expect("--max-turns N"),
            "--max-actions" => {
                max_actions = value(i, "--max-actions").parse().expect("--max-actions N")
            }
            "--max-permanents" => {
                max_permanents = value(i, "--max-permanents")
                    .parse()
                    .expect("--max-permanents N")
            }
            "--check" => check = Some(value(i, "--check").parse().expect("--check N")),
            "--slow" => {
                slow = value(i, "--slow").parse().expect("--slow SECS");
                slow_set = true;
            }
            "--timeout" => {
                timeout = value(i, "--timeout").parse().expect("--timeout SECS");
                timeout_set = true;
            }
            "--agent" => {
                let v = value(i, "--agent");
                let (seat, kind) = v.split_once('=').expect("--agent SEAT=KIND");
                let seat: usize = seat.trim().parse().expect("--agent SEAT=KIND");
                if specs.len() <= seat {
                    specs.resize(seat + 1, AgentSpec::Random);
                }
                specs[seat] = AgentSpec::parse(kind.trim());
            }
            "--transcript" => external.transcript = Some(value(i, "--transcript")),
            "--auto-pass" => {
                external.auto_pass = true;
                i -= 1;
            }
            "--random-pool" => {
                let f = value(i, "--random-pool");
                let text =
                    std::fs::read_to_string(&f).unwrap_or_else(|e| panic!("can't read {f}: {e}"));
                random_pool = Some(
                    text.lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty() && !l.starts_with('#'))
                        .map(String::from)
                        .collect(),
                );
                random_pool_file = Some(f);
            }
            "--random-decks" => {
                random = true;
                i -= 1;
            }
            "--log" => {
                log = true;
                i -= 1;
            }
            other => panic!("unknown argument {other}"),
        }
        i += 2;
    }
    let players = players.max(deck_files.len()).max(specs.len()).max(2);
    if specs
        .iter()
        .any(|s| matches!(s, AgentSpec::Command(_) | AgentSpec::Replay(_)))
    {
        // External agents (a language model, a person) may take their time.
        if !slow_set {
            slow = 86_400;
        }
        if !timeout_set {
            timeout = 86_400;
        }
    }
    let check = check.unwrap_or(if random { 4 } else { 0 });
    let fixed: Vec<DeckList> = deck_files.iter().map(|f| load_deck(f)).collect();
    // Strict mode: `--deck` files and the default deck default to verified cards; the
    // random decks of fuzzing keep the whole pool unless given `--cards`.
    let random_bar = strict.bar(None);
    let deck_bar = strict.cards.unwrap_or(card_tiers::Tier::Verified);
    let table = strict.table();
    let default = default_deck();
    {
        let mut decks: Vec<(String, &DeckList)> = deck_files
            .iter()
            .zip(&fixed)
            .map(|(f, d)| (format!("--deck {f}"), d))
            .collect();
        if !random && fixed.len() < players {
            decks.push(("the default deck".into(), &default));
        }
        strict::enforce(&table, &decks, deck_bar);
    }
    install_panic_hook();

    let start = Instant::now();
    let mut wins = vec![0u64; players];
    let (mut played, mut draws, mut turns, mut finished) = (0u64, 0u64, 0u64, 0u64);
    let mut slow_games: Vec<u64> = Vec::new();
    let mut violations: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let mut panics: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    let range = match only {
        Some(g) => g..g + 1,
        None => 0..games,
    };
    for gi in range {
        let s = seed.wrapping_mul(1_000_003).wrapping_add(gi);
        let mut deck_rng = StdRng::seed_from_u64(s ^ 0x5eed_dec5);
        let decks: Vec<DeckList> = (0..players)
            .map(|p| match fixed.get(p) {
                Some(d) => d.clone(),
                None if random => random_deck_from(
                    &mut deck_rng,
                    random_bar.map(|b| (&table, b)),
                    random_pool.as_ref(),
                ),
                None => default.clone(),
            })
            .collect();
        let config = GameConfig {
            seed: s,
            max_turns,
            max_actions,
            max_permanents: Some(max_permanents),
            ..Default::default()
        };
        let repro = format!(
            "mtg-sim --seed {seed} --only {gi} --players {players}{}{}{}{} --max-turns {max_turns} --log",
            if random {
                match &random_pool_file {
                    Some(f) => format!(" --random-decks --random-pool {f}"),
                    None => " --random-decks".to_string(),
                }
            } else {
                String::new()
            },
            strict.repro_args(),
            deck_files
                .iter()
                .map(|f| format!(" --deck {f}"))
                .collect::<String>(),
            specs
                .iter()
                .enumerate()
                .map(|(p, s)| match s {
                    AgentSpec::Random => String::new(),
                    AgentSpec::Passive => format!(" --agent {p}=passive"),
                    AgentSpec::Command(c) => format!(" --agent {p}=cmd:'{c}'"),
                    AgentSpec::Replay(f) => format!(" --agent {p}=replay:{f}"),
                })
                .collect::<String>()
        );
        // A panic mid-game needs the log to be useful, so fuzzing always records it.
        let logging = log || random;
        let spec = GameSpec {
            config,
            decks: decks.clone(),
            specs: specs.clone(),
            external: external.clone(),
            agent_seed: s.wrapping_mul(7),
            logging,
            check,
            commanders: vec![],
            draft: Default::default(),
            focus: None,
            usage: None,
            exact: None,
        };
        let Some(outcome) = play(
            spec,
            Duration::from_secs(slow),
            Duration::from_secs(timeout),
        ) else {
            println!("HANG: game {gi} (seed {s}): no decision for {timeout}s");
            report(&decks, &repro, &[], 0);
            std::process::exit(2);
        };
        let (outcome, found) = outcome;
        played += 1;
        if let Some(first) = found.first() {
            println!(
                "RULES: game {gi} (seed {s}): {} violation(s); first on turn {}: {}",
                found.len(),
                first.turn,
                first.what
            );
            report(&decks, &repro, &[], 0);
            // Group by the kind of violation, without object numbers.
            violations.entry(kind_of(&first.what)).or_default().push(gi);
        }
        match outcome {
            Outcome::Finished {
                result,
                turns: t,
                log: lines,
            } => {
                finished += 1;
                turns += t as u64;
                match result {
                    GameResult::Win(ws) => {
                        for w in ws {
                            wins[w.idx()] += 1;
                        }
                    }
                    GameResult::Draw => draws += 1,
                }
                if log {
                    for l in lines {
                        println!("{l}");
                    }
                }
            }
            Outcome::Slow { turn, log: lines } => {
                println!("SLOW: game {gi} (seed {s}) stopped after {slow}s, on turn {turn}");
                report(&decks, &repro, &lines, if log { lines.len() } else { 8 });
                slow_games.push(gi);
            }
            Outcome::Panicked {
                message,
                turn,
                log: lines,
            } => {
                println!("PANIC: game {gi} (seed {s}), turn {turn}: {message}");
                report(&decks, &repro, &lines, if log { lines.len() } else { 12 });
                let place = message.lines().next().unwrap_or("").to_string();
                panics.entry(place).or_default().push(gi);
            }
        }
    }
    let el = start.elapsed();
    println!(
        "{played} games in {:.2?} ({:.1} games/s)",
        el,
        played as f64 / el.as_secs_f64()
    );
    for (i, w) in wins.iter().enumerate() {
        println!(
            "  player {}: {} wins ({:.1}%)",
            i + 1,
            w,
            100.0 * *w as f64 / played.max(1) as f64
        );
    }
    println!("  draws: {draws}");
    println!("  avg turns: {:.1}", turns as f64 / finished.max(1) as f64);
    if !slow_games.is_empty() {
        println!(
            "  slow (stopped): {} games {:?}",
            slow_games.len(),
            slow_games
        );
    }
    if !violations.is_empty() {
        println!(
            "  rules violations: {} games, {} kinds",
            violations.values().map(Vec::len).sum::<usize>(),
            violations.len()
        );
        for (kind, gs) in &violations {
            println!("    {} x {kind} (games {:?})", gs.len(), gs);
        }
    }
    if !panics.is_empty() || !violations.is_empty() {
        println!(
            "  panics: {} games, {} places",
            panics.values().map(Vec::len).sum::<usize>(),
            panics.len()
        );
        for (place, gs) in &panics {
            println!("    {} x {place} (games {:?})", gs.len(), gs);
        }
        std::process::exit(1);
    }
}
