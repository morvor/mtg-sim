//! `lands17`: compares our engine with MTG Arena on 17lands' public replay data.
//!
//! ```text
//! mtg-tools lands17 <replay_data csv.gz>... [--check costs|triggers|combat|outcomes]...
//!     [--every N] [--enough N] [--jobs N] [--min N] [--ids DIR] [--grp-map FILE]...
//!     [--card NAME] [--report DIR]
//! ```
//!
//! 17lands publishes, for millions of games recorded from Arena, what happened in each
//! half-turn: the cards cast, what attacked, blocked and died, the abilities that were on the
//! stack, the mana spent, and both boards at its end (<https://www.17lands.com/public_datasets>,
//! CC BY 4.0; `docs/17lands/README.md`). The order within a turn, targets, counters,
//! attachments, tapped permanents, choices and the permanents cast in the other player's turn
//! aren't told, so a game can't be replayed and no single half-turn shows a mistake. Each
//! check counts per card over many games (a few of them twice, as each player's record):
//!
//! * **costs** ([`costs`]): the mana paid for a spell, where the half-turn tells it, against
//!   every amount our engine can charge for the card.
//! * **triggers** ([`triggers`]): what happened, played in our engine, against the abilities
//!   listed.
//! * **combat** ([`combat`]): attacks and blocks our engine would refuse.
//! * **outcomes** ([`outcomes`]): what came of a half-turn in which little happened (life,
//!   permanents, cards in hand), against all that can come of it in our engine.
//!
//! Each check also prints how much it couldn't judge, and why. `--min N` leaves out what was
//! seen fewer times than N (3); `--min 1` also looks for every amount paid, however rare.
//!
//! Nothing read is about a person: the draft's id, its time and the player's rank and win rate
//! columns aren't looked at.

pub mod board;
mod combat;
mod costs;
pub mod csv;
mod explore;
pub mod ids;
mod outcomes;
mod report;
mod rows;
pub mod texts;
mod triggers;

#[cfg(test)]
mod tests;

use crate::arena::cards::CardMap;
use board::{Card, World};
use mtg_engine::card::{CardDef, Layout};
use rows::{Columns, HalfTurn};
use std::collections::BTreeMap;
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// A half-turn and what came before it.
pub struct Spot<'a> {
    /// The file and the game's number in it.
    pub at: String,
    pub before: &'a HalfTurn,
    pub now: &'a HalfTurn,
    /// Cards known to have gone to each graveyard (some will have left it).
    pub graveyards: [Vec<u32>; 2],
}

/// A half-turn kept to be looked at again.
#[derive(Clone, Debug)]
pub struct Kept {
    at: String,
    before: HalfTurn,
    now: HalfTurn,
    graveyards: [Vec<u32>; 2],
}

impl Kept {
    fn spot(&self) -> Spot<'_> {
        Spot {
            at: self.at.clone(),
            before: &self.before,
            now: &self.now,
            graveyards: self.graveyards.clone(),
        }
    }
}

/// How often something was seen, and the first times.
#[derive(Clone, Debug, Default)]
pub struct Seen {
    pub n: usize,
    pub first: Vec<Kept>,
}

/// How many half-turns are kept for each thing counted.
const KEPT: usize = 6;

impl Seen {
    fn add(&mut self, s: &Spot) {
        self.n += 1;
        if self.first.len() < KEPT {
            self.first.push(Kept {
                at: s.at.clone(),
                before: s.before.clone(),
                now: s.now.clone(),
                graveyards: s.graveyards.clone(),
            });
        }
    }
    fn merge(&mut self, o: Seen) {
        self.n += o.n;
        self.first.extend(o.first);
        self.first.truncate(KEPT);
    }
}

/// For each card, how often it did something, and how often our engine would have refused
/// it, by why.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub of: BTreeMap<u32, (usize, BTreeMap<String, Seen>)>,
}

impl Tally {
    /// `why`: empty when allowed.
    fn add(&mut self, card: &Card, why: &str, s: &Spot) {
        let e = self.of.entry(card.id).or_default();
        e.0 += 1;
        if !why.is_empty() {
            e.1.entry(why.to_string()).or_default().add(s);
        }
    }
    /// What isn't one card's: counted for each that took part (as an act of none).
    fn add_all(&mut self, world: &World, ids: impl Iterator<Item = u32>, why: &str, s: &Spot) {
        for id in ids.collect::<std::collections::BTreeSet<_>>() {
            let card = world.card(id);
            let e = self.of.entry(card.id).or_default();
            e.1.entry(why.to_string()).or_default().add(s);
        }
    }
    fn merge(&mut self, o: Tally) {
        for (id, (n, why)) in o.of {
            let e = self.of.entry(id).or_default();
            e.0 += n;
            for (w, s) in why {
                e.1.entry(w).or_default().merge(s);
            }
        }
    }
}

/// The names of ids, for a report.
pub fn names(world: &World, ids: impl IntoIterator<Item = u32>) -> String {
    (board::counts(ids).into_iter())
        .map(|(id, n)| match n {
            1 => world.card(id).name.clone(),
            n => format!("{n} {}", world.card(id).name),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Everything counted.
#[derive(Default)]
pub struct Results {
    pub games: usize,
    pub half_turns: usize,
    /// Attackers and blockers listed more often than they were there, and dropped.
    pub repeated: usize,
    /// All the spells cast that the columns tell of.
    pub spells: usize,
    pub paid: costs::Paid,
    pub triggers: triggers::Triggers,
    pub combat: combat::Tallies,
    pub outcomes: outcomes::Outcomes,
    /// Panics of a check, by message.
    pub panics: BTreeMap<String, usize>,
}

impl Results {
    fn merge(&mut self, o: Results) {
        self.games += o.games;
        self.half_turns += o.half_turns;
        self.repeated += o.repeated;
        self.spells += o.spells;
        for (id, by) in o.paid {
            let e = self.paid.entry(id).or_default();
            for (n, s) in by {
                e.entry(n).or_default().merge(s);
            }
        }
        self.triggers.merge(o.triggers);
        self.combat.merge(o.combat);
        self.outcomes.merge(o.outcomes);
        for (m, n) in o.panics {
            *self.panics.entry(m).or_default() += n;
        }
    }
}

/// The command line.
#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    files: Vec<PathBuf>,
    costs: bool,
    triggers: bool,
    combat: bool,
    outcomes: bool,
    /// Read one game of so many.
    every: usize,
    /// Half-turns played for each card in each file: with a triggered ability of it there
    /// (triggers), or in which it was cast (outcomes).
    enough: usize,
    jobs: usize,
    /// The fewest times something has to be seen to be reported. (1: also every amount paid,
    /// however small its part of the card's spells.)
    min: usize,
    ids: PathBuf,
    maps: Vec<PathBuf>,
    /// Show the half-turns kept of this card.
    card: Option<String>,
    report: Option<PathBuf>,
}

pub fn parse_args(args: &[String]) -> Option<Args> {
    let mut out = Args {
        files: vec![],
        costs: false,
        triggers: false,
        combat: false,
        outcomes: false,
        every: 1,
        enough: 10,
        jobs: 3,
        min: 3,
        ids: PathBuf::from("data/cache/17lands"),
        maps: vec![],
        card: None,
        report: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut number = || it.next()?.parse::<usize>().ok().filter(|n| *n > 0);
        match a.as_str() {
            "--every" => out.every = number()?,
            "--enough" => out.enough = number()?,
            "--jobs" => out.jobs = number()?,
            "--min" => out.min = number()?,
            "--ids" => out.ids = PathBuf::from(it.next()?),
            "--grp-map" => out.maps.push(PathBuf::from(it.next()?)),
            "--card" => out.card = Some(it.next()?.clone()),
            "--report" => out.report = Some(PathBuf::from(it.next()?)),
            "--check" => match it.next()?.as_str() {
                "costs" => out.costs = true,
                "triggers" => out.triggers = true,
                "combat" => out.combat = true,
                "outcomes" => out.outcomes = true,
                _ => return None,
            },
            a if a.starts_with("--") => return None,
            a => out.files.push(PathBuf::from(a)),
        }
    }
    let all = [
        &mut out.costs,
        &mut out.triggers,
        &mut out.combat,
        &mut out.outcomes,
    ];
    if all.iter().all(|x| !**x) {
        all.into_iter().for_each(|x| *x = true);
    }
    if out.maps.is_empty() {
        let scryfall = PathBuf::from("data/cache/arena-grp-map.tsv");
        out.maps.extend(Some(scryfall).filter(|p| p.exists()));
    }
    (!out.files.is_empty()).then_some(out)
}

/// Whether a player has a face-down permanent at either end of the half-turn. It may be any
/// of their cards: turned face up, or as the lists of what attacked and blocked name it.
fn face_down(s: &Spot, p: usize) -> bool {
    (s.before.board(p).chain(s.now.board(p))).any(|x| x == board::FACE_DOWN)
}

/// The graveyards after a half-turn, as far as the columns tell.
fn bury(world: &World, yards: &mut [Vec<u32>; 2], t: &HalfTurn) {
    // A token; an adventure, whose card is exiled (CR 716.3d); a prepared creature's spell,
    // which is a copy (CR 723.3c).
    let never = |id: u32| {
        let c = world.card(id);
        let apart = |d: &CardDef| matches!(d.layout, Layout::Adventure | Layout::Prepare);
        c.token || c.face > 0 && c.def.as_ref().is_some_and(|d| apart(d))
    };
    for (p, yard) in yards.iter_mut().enumerate() {
        let gone = (t.instants_cast[p].iter())
            .chain(&t.killed_combat[p])
            .chain(&t.killed_other[p])
            .chain(t.discarded.iter().filter(|_| p == t.active));
        yard.extend(gone.copied().filter(|x| !never(*x)));
    }
}

/// Checks one game.
pub fn check_game(world: &World, a: &Args, at: &str, g: &rows::Game, out: &mut Results) {
    let start = HalfTurn {
        life: [20.0, 20.0],
        ..Default::default()
    };
    let mut before = &start;
    let mut graveyards: [Vec<u32>; 2] = Default::default();
    out.games += 1;
    for (i, now) in g.turns.iter().enumerate() {
        out.half_turns += 1;
        let s = Spot {
            at: at.to_string(),
            before,
            now,
            graveyards: graveyards.clone(),
        };
        // A panic (of our engine on a board it doesn't expect) is counted, not the end.
        let part = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if a.costs {
                for p in 0..2 {
                    out.spells += now.cast(p).len();
                    if let Some((id, n)) = costs::sample(world, &s, p) {
                        let e = out.paid.entry(id).or_default();
                        e.entry(n).or_default().add(&s);
                    }
                }
            }
            if a.combat {
                combat::check(world, &s, &mut out.combat);
            }
            // (The last half-turn ended where the game did.)
            let over = i + 1 == g.turns.len() || now.life.iter().any(|n| *n <= 0.0);
            if a.triggers && !over {
                triggers::check(world, &s, &mut out.triggers, a.enough);
            }
            if a.outcomes && !over {
                outcomes::check(world, &s, &mut out.outcomes, a.enough);
            }
        }));
        if let Err(e) = part {
            let text = e.downcast_ref::<String>().cloned();
            let text = text.or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()));
            let text = text.unwrap_or_default();
            *out.panics.entry(format!("{text} ({at})")).or_default() += 1;
        }
        bury(world, &mut graveyards, now);
        before = now;
    }
}

/// Reads a file, game by game.
fn read_file(world: &World, a: &Args, path: &Path) -> Result<Results, String> {
    let err = |e: std::io::Error| format!("{}: {e}", path.display());
    let file = std::fs::File::open(path).map_err(err)?;
    let text: Box<dyn std::io::Read> = match path.extension().is_some_and(|x| x == "gz") {
        true => Box::new(flate2::read::MultiGzDecoder::new(file)),
        false => Box::new(file),
    };
    let mut r = csv::Reader::new(BufReader::with_capacity(1 << 20, text));
    let columns = match r.read().map_err(err)? {
        Some(h) => Columns::new(&h),
        None => None,
    };
    let columns = columns.ok_or(format!("{}: not replay data", path.display()))?;
    let name = (path.file_name().map(|n| n.to_string_lossy().to_string())).unwrap_or_default();
    let name = name
        .trim_start_matches("replay_data_public.")
        .trim_end_matches(".csv.gz");
    let mut out = Results::default();
    let mut n = 0;
    while let Some(row) = r.read().map_err(err)? {
        n += 1;
        if n % a.every == 0 {
            let mut g = columns.game(&row);
            let mut before = HalfTurn::default();
            for t in &mut g.turns {
                t.map_cards(|id| world.one(id));
                // A card that's no creature among the creatures is face down.
                for x in t.creatures.iter_mut().flatten() {
                    if !world.card(*x).may_be_creature() {
                        *x = board::FACE_DOWN;
                    }
                }
                out.repeated += t.drop_repeated(&before);
                before = t.clone();
            }
            check_game(world, a, &format!("{name} #{n}"), &g, &mut out);
        }
    }
    Ok(out)
}

pub fn run(args: &[String]) {
    let Some(a) = parse_args(args) else {
        eprintln!(
            "usage: mtg-tools lands17 <replay_data csv.gz>... \
             [--check costs|triggers|combat|outcomes]... [--every N] [--enough N] [--jobs N] \
             [--min N] [--ids DIR] [--grp-map FILE]... [--card NAME] [--report DIR]"
        );
        std::process::exit(2);
    };
    let mut map = CardMap::with_scryfall();
    let lists = ["cards.csv", "abilities.csv"].map(|f| a.ids.join(f));
    for f in a.maps.iter().chain(&lists) {
        match map.load(f) {
            Ok(n) => println!("{}: {n}", f.display()),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
    }
    let world = World::new(map);
    let done = Mutex::new(BTreeMap::new());
    let next = Mutex::new(a.files.iter().enumerate());
    let failed = Mutex::new(false);
    std::thread::scope(|scope| {
        for _ in 0..a.jobs {
            // Our engine recurses deeply.
            let worker = || loop {
                let Some((i, f)) = next.lock().unwrap().next() else {
                    break;
                };
                let began = std::time::Instant::now();
                match read_file(&world, &a, f) {
                    Ok(r) => {
                        println!(
                            "{}: {} games, {} half-turns ({} s)",
                            f.display(),
                            r.games,
                            r.half_turns,
                            began.elapsed().as_secs()
                        );
                        done.lock().unwrap().insert(i, r);
                    }
                    Err(e) => {
                        eprintln!("{e}");
                        *failed.lock().unwrap() = true;
                    }
                }
            };
            let b = std::thread::Builder::new().stack_size(64 << 20);
            b.spawn_scoped(scope, worker).expect("a thread");
        }
    });
    // In the files' order, whichever was read first: the same report every time.
    let mut total = Results::default();
    (done.into_inner().unwrap().into_values()).for_each(|r| total.merge(r));
    report::print(&world, &a, &total);
    if failed.into_inner().unwrap() {
        std::process::exit(1);
    }
}
