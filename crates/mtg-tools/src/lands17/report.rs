//! What `lands17` prints, and the tables `--report` writes.

use super::board::World;
use super::outcomes::{self, Did, Found};
use super::{combat, costs, Args, Results, Seen, Tally};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

fn percent(n: usize, of: usize) -> f64 {
    100.0 * n as f64 / of.max(1) as f64
}

/// The places kept, at most `n`.
fn places(world: &World, s: &Seen, n: usize, out: &mut String) {
    for k in s.first.iter().take(n) {
        let _ = writeln!(out, "      {}", costs::describe(world, &k.spot()));
    }
}

/// An amount paid for less than this part of a card's spells isn't looked for, unless every
/// amount is (`--min 1`).
const RARE: f64 = 0.02;
/// On how many of the boards an amount was seen on our engine is asked for it.
const PLACES: usize = 3;

/// An amount paid for a card that our engine doesn't reach.
#[derive(Debug)]
pub struct Unreached {
    pub card: u32,
    pub mana: u32,
    pub n: usize,
    pub of: usize,
    /// Seen often enough to be looked for.
    pub common: bool,
    /// How many of the boards kept explain it (our engine can charge it there).
    pub there: usize,
    pub kept: usize,
    pub ours: Vec<u32>,
}

impl Unreached {
    /// Whether the boards it was seen on explain it: most of those asked.
    pub fn explained(&self) -> bool {
        self.there * 2 >= self.kept
    }
}

/// Compares what was paid with what our engine can charge.
pub fn judge_costs(
    world: &World,
    r: &Results,
    jobs: usize,
    min: usize,
) -> (Vec<Unreached>, usize, usize, usize) {
    let cards: Vec<(&u32, &BTreeMap<u32, Seen>)> = r.paid.iter().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let out = std::sync::Mutex::new((Vec::new(), 0, 0, 0));
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            let b = std::thread::Builder::new().stack_size(64 << 20);
            let work = || loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((id, paid)) = cards.get(i) else {
                    break;
                };
                let c = world.card(**id);
                let of: usize = paid.values().map(|s| s.n).sum();
                if c.def.is_none() {
                    out.lock().unwrap().3 += of;
                    continue;
                }
                let rare = if min == 1 { 0.0 } else { RARE * of as f64 };
                let common = |s: &Seen| s.n >= min && s.n as f64 >= rare;
                let often = paid.iter().filter(|(_, s)| common(s)).map(|(n, _)| *n);
                let often: Vec<u32> = often.collect();
                let mut ours = costs::standard_amounts(&c, &often);
                costs::with_special_actions(&c, &mut ours);
                let mut found = Vec::new();
                let mut reached = 0;
                for (mana, s) in paid.iter() {
                    if ours.contains_key(mana) {
                        reached += s.n;
                        continue;
                    }
                    let mut there = 0;
                    if common(s) {
                        for k in s.first.iter().take(PLACES) {
                            let spot = k.spot();
                            let p = (0..2)
                                .find(|p| costs::sample(world, &spot, *p) == Some((**id, *mana)));
                            let Some(p) = p else { continue };
                            // With a target's ward paid for.
                            let mut all = vec![*mana];
                            let wards = costs::wards(world, &spot, p);
                            all.extend(wards.iter().filter_map(|w| mana.checked_sub(*w)));
                            if all.iter().any(|n| ours.contains_key(n)) {
                                there += 1;
                                continue;
                            }
                            let can = costs::amounts_there(world, &spot, p, &c, &all);
                            there += usize::from(all.iter().any(|n| can.contains_key(n)));
                        }
                    }
                    found.push(Unreached {
                        card: **id,
                        mana: *mana,
                        n: s.n,
                        of,
                        common: common(s),
                        there,
                        kept: s.first.len().min(PLACES),
                        ours: ours.keys().copied().collect(),
                    });
                }
                let mut o = out.lock().unwrap();
                o.0.extend(found);
                o.1 += of;
                o.2 += reached;
            };
            b.spawn_scoped(scope, work).expect("a thread");
        }
    });
    let mut out = out.into_inner().unwrap();
    out.0
        .sort_by_key(|u| (std::cmp::Reverse(u.n), u.card, u.mana));
    out
}

fn costs_report(world: &World, a: &Args, r: &Results, shown: usize, out: &mut String) {
    let (unreached, samples, reached, unknown) = judge_costs(world, r, a.jobs, a.min);
    let _ = writeln!(
        out,
        "== costs: {samples} of {} spells, those whose cost the half-turn tells, of {} cards; \
         {reached} ({:.2}%) an amount our engine charges on the standard boards; {unknown} of \
         cards not known here",
        r.spells,
        r.paid.len(),
        percent(reached, samples)
    );
    let few: usize = unreached.iter().filter(|u| !u.common).map(|u| u.n).sum();
    let (explained, open): (Vec<_>, Vec<_>) =
        (unreached.iter().filter(|u| u.common)).partition(|u| u.explained());
    // The data has no mana for some spells that were paid for, above all expensive ones of the
    // user's: those apart, at the end.
    let (none, open): (Vec<_>, Vec<_>) = open.into_iter().partition(|u| u.mana == 0);
    let rare = match a.min {
        1 => String::new(),
        n => format!(
            "{few} spells of amounts too rare to look for (fewer than {n} times, or less than \
             2% of the card's); "
        ),
    };
    let _ = writeln!(
        out,
        "  other amounts: {rare}{} amounts ({} spells) charged on the board they were seen on; \
         {} cards ({} spells) with no mana told, which our engine can't cast for nothing; {} \
         amounts ({} spells) not reached:",
        explained.len(),
        explained.iter().map(|u| u.n).sum::<usize>(),
        none.len(),
        none.iter().map(|u| u.n).sum::<usize>(),
        open.len(),
        open.iter().map(|u| u.n).sum::<usize>()
    );
    let open: Vec<_> = open.into_iter().chain(none).collect();
    for (i, u) in open.iter().enumerate() {
        let c = world.card(u.card);
        let _ = writeln!(
            out,
            "  {} ({}): {} mana x{} of {} ({:.1}%); ours {:?}; on its boards {}/{}",
            c.name,
            u.card,
            u.mana,
            u.n,
            u.of,
            percent(u.n, u.of),
            u.ours,
            u.there,
            u.kept
        );
        if i < shown {
            places(world, &r.paid[&u.card][&u.mana], 1, out);
        }
    }
}

fn triggers_report(world: &World, a: &Args, r: &Results, shown: usize, out: &mut String) {
    let t = &r.triggers;
    let sum = |f: fn(&super::triggers::Ours) -> usize| t.ours.values().map(f).sum::<usize>();
    let _ = writeln!(
        out,
        "== triggers: {} half-turns played; {} abilities of ours due {} times: {} listed, {} \
         perhaps (an ability without a text was listed), {} not; {} abilities of ours ({} \
         times) without an id in Arena's list",
        t.half_turns,
        t.ours.len(),
        sum(|o| o.due),
        sum(|o| o.listed),
        sum(|o| o.perhaps),
        sum(|o| o.missing.n),
        t.no_id.len(),
        t.no_id.values().sum::<usize>()
    );
    let _ = writeln!(
        out,
        "  not listed of what triggers as a permanent enters, by file: {}",
        (t.plain.iter())
            .map(|(f, (due, not))| format!("{f} {:.0}%", percent(*not, *due)))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(
        out,
        "  not listed though nothing else of the player's could have triggered, and with \
         others: {}",
        (t.company.iter())
            .map(|(f, [a, b, c, d])| format!(
                "{f} {b}/{a} ({:.1}%) {d}/{c} ({:.1}%)",
                percent(*b, *a),
                percent(*d, *c)
            ))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let _ = writeln!(
        out,
        "  not judged: {}",
        (t.not_judged.iter())
            .map(|(why, (n, here))| match why.starts_with("listed") {
                true => format!("{n} {why} ({here} of them triggered here too)"),
                false => format!("{n} {why} ({here} of them listed)"),
            })
            .collect::<Vec<_>>()
            .join("; ")
    );
    let mut missing: Vec<_> = t
        .ours
        .iter()
        .filter(|(_, o)| o.missing.n >= a.min)
        .collect();
    // First those missing when nothing else triggered; what is never listed last.
    missing.sort_by_key(|(k, o)| {
        let share = 1000 * o.missing.n / o.due.max(1);
        (
            o.listed + o.perhaps == 0,
            o.alone.1 == 0,
            std::cmp::Reverse(share),
            (*k).clone(),
        )
    });
    let never = missing.iter().filter(|(_, o)| o.listed + o.perhaps == 0);
    let _ = writeln!(
        out,
        "  triggered here, not listed ({}, the last {} never):",
        missing.len(),
        never.count()
    );
    for (i, ((id, key), o)) in missing.iter().enumerate() {
        let _ = writeln!(
            out,
            "  {} ({id}): {}/{} ({:.0}%; alone {}/{}; {:.1} expected, {}) {:?}: {key:?}; ids {:?}",
            world.card(*id).name,
            o.missing.n,
            o.due,
            percent(o.missing.n, o.due),
            o.alone.1,
            o.alone.0,
            o.expected(&t.plain),
            (o.files.keys())
                .map(|f| f.split('.').next().unwrap_or(f))
                .collect::<Vec<_>>()
                .join(" "),
            o.at,
            world.ability_ids(key)
        );
        if i < shown {
            places(world, &o.missing, 1, out);
        }
    }
    let mut extra: Vec<_> = (t.theirs.iter())
        .filter(|(_, o)| o.unexplained.n >= a.min)
        .collect();
    extra.sort_by_key(|(k, o)| {
        let share = 1000 * o.unexplained.n / o.listed.max(1);
        (std::cmp::Reverse(share), (*k).clone())
    });
    let _ = writeln!(
        out,
        "  listed {} times with a card there that has it, {} times not triggered by what was \
         played here ({} abilities):",
        t.theirs.values().map(|o| o.listed).sum::<usize>(),
        t.theirs.values().map(|o| o.unexplained.n).sum::<usize>(),
        extra.len()
    );
    for (i, ((id, key, ability), o)) in extra.iter().enumerate() {
        let _ = writeln!(
            out,
            "  {} ({id}): {}/{} ({:.0}%){}: {key:?}; id {ability}",
            world.card(*id).name,
            o.unexplained.n,
            o.listed,
            percent(o.unexplained.n, o.listed),
            // What it asks for may not be told.
            if super::triggers::untold(key) {
                " conditional"
            } else {
                ""
            }
        );
        if i < shown {
            places(world, &o.unexplained, 1, out);
        }
    }
    let mut no_id: Vec<_> = t.no_id.iter().filter(|(_, n)| **n >= a.min).collect();
    no_id.sort_by_key(|(k, n)| (std::cmp::Reverse(**n), (*k).clone()));
    let _ = writeln!(out, "  without an id ({}):", no_id.len());
    for ((id, key), n) in no_id {
        let _ = writeln!(out, "  {} ({id}): x{n}: {key:?}", world.card(*id).name);
    }
}

fn tally_report(world: &World, a: &Args, t: &Tally, what: &str, shown: usize, out: &mut String) {
    let acts: usize = t.of.values().map(|x| x.0).sum();
    let mut by_why: BTreeMap<&str, (usize, BTreeSet<u32>)> = BTreeMap::new();
    for (id, (_, why)) in &t.of {
        for (w, s) in why {
            let e = by_why.entry(w).or_default();
            e.0 += s.n;
            e.1.insert(*id);
        }
    }
    let _ = writeln!(out, "== {what}: {acts} creatures of {} cards", t.of.len());
    for (w, (n, cards)) in &by_why {
        let _ = writeln!(out, "  {w}: {n} ({} cards)", cards.len());
    }
    let mut all: Vec<_> = (t.of.iter())
        .flat_map(|(id, (n, why))| why.iter().map(move |(w, s)| (*id, *n, w, s)))
        .filter(|(id, _, w, s)| {
            let apart = [combat::UNKNOWN, combat::HIDDEN, combat::ANIMATED];
            // What another card may explain is only worth a look when it is often so.
            let often = !w.starts_with(combat::PERHAPS);
            let n = t.of[id].0;
            s.n >= a.min && !apart.contains(&w.as_str()) && (often || s.n * 20 >= n)
        })
        .collect();
    all.sort_by_key(|(id, n, w, s)| {
        let perhaps = w.starts_with(combat::PERHAPS);
        let share = std::cmp::Reverse(1000 * s.n / (*n).max(1));
        (perhaps, share, *id, *w)
    });
    for (i, (id, n, w, s)) in all.iter().enumerate() {
        let _ = writeln!(
            out,
            "  {} ({id}): {w}: {}/{n} ({:.1}%)",
            world.card(*id).name,
            s.n,
            percent(s.n, *n)
        );
        if i < shown {
            places(world, s, 1, out);
        }
    }
}

/// The first half-turn in which each thing was different, and what ours comes to there.
fn outcomes_kept(world: &World, f: &Found, out: &mut String) {
    for (what, (s, ours)) in &f.other {
        let _ = writeln!(out, "    {what}: {}", s.n);
        places(world, s, 1, out);
        let _ = writeln!(out, "      ours: {ours}");
    }
}

fn outcomes_report(world: &World, a: &Args, r: &Results, shown: usize, out: &mut String) {
    let all = &r.outcomes.of;
    let line = |of: &[&Found]| {
        let sum = |f: fn(&Found) -> usize| of.iter().map(|x| f(x)).sum::<usize>();
        let (played, same) = (sum(Found::played), sum(|f| f.same));
        format!(
            "{} quiet half-turns; {played} played, {same} ({:.2}%) came to what one of our ways \
             comes to; {} not possible here for the mana told; {} with something not known here",
            sum(|f| f.quiet),
            percent(same, played),
            sum(|f| f.impossible.n),
            sum(|f| f.unknown)
        )
    };
    let _ = writeln!(
        out,
        "== outcomes: {}",
        line(&all.values().collect::<Vec<_>>())
    );
    let kinds: [(&str, fn(&Did) -> bool); 4] = [
        ("a card cast", |d| matches!(d, Did::Cast(_))),
        ("an ability activated", |d| matches!(d, Did::Activated(_))),
        ("only triggered abilities", |d| {
            matches!(d, Did::Triggered(_))
        }),
        ("nothing at all", |d| *d == Did::Nothing),
    ];
    for (what, is) in kinds {
        let of: Vec<&Found> = (all.iter().filter(|(d, _)| is(d)))
            .map(|(_, f)| f)
            .collect();
        let _ = writeln!(out, "  {what} ({} kinds): {}", of.len(), line(&of));
    }
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for (what, (s, _)) in all.values().flat_map(|f| &f.other) {
        *by.entry(what).or_default() += s.n;
    }
    let by = by.iter().map(|(what, n)| format!("{what} {n}"));
    let _ = writeln!(
        out,
        "  none of our ways comes to the same: {}",
        by.collect::<Vec<_>>().join("; ")
    );
    // Now and then it is what the half-turn doesn't tell. Often, it may be our engine.
    let mut often: Vec<_> = (all.iter())
        .filter(|(_, f)| f.differ() >= a.min && f.differ() * 4 >= f.played())
        .collect();
    often.sort_by_key(|(did, f)| {
        let share = 1000 * f.differ() / f.played();
        (std::cmp::Reverse(share), **did)
    });
    let _ = writeln!(out, "  in a quarter of them or more ({}):", often.len());
    for (i, (did, f)) in often.iter().enumerate() {
        let _ = writeln!(
            out,
            "  {}: {}/{} ({:.0}%)",
            outcomes::describe(world, **did),
            f.differ(),
            f.played(),
            percent(f.differ(), f.played())
        );
        if i < shown {
            outcomes_kept(world, f, out);
        }
    }
    let mut never: Vec<_> = (all.iter())
        .filter(|(_, f)| f.impossible.n >= a.min && f.impossible.n * 4 >= f.played())
        .collect();
    never.sort_by_key(|(did, f)| (std::cmp::Reverse(f.impossible.n), **did));
    let _ = writeln!(out, "  often not possible here ({}):", never.len());
    for (i, (did, f)) in never.iter().enumerate() {
        let what = outcomes::describe(world, **did);
        let all = f.impossible.n + f.played();
        let _ = writeln!(out, "  {what}: {}/{all}", f.impossible.n);
        if i < shown {
            places(world, &f.impossible, 1, out);
        }
    }
}

/// Everything kept about one card.
fn card_report(world: &World, name: &str, r: &Results, out: &mut String) {
    let is = |id: u32| world.card(id).name == name;
    for (id, paid) in r.paid.iter().filter(|(id, _)| is(**id)) {
        let c = world.card(*id);
        let _ = writeln!(out, "{name} ({id}) costs ours {:?}", {
            costs::standard_amounts(&c, &[])
        });
        for (mana, s) in paid {
            let _ = writeln!(out, "    {mana} mana x{}", s.n);
            places(world, s, 2, out);
        }
    }
    for ((id, key), o) in r.triggers.ours.iter().filter(|((id, _), _)| is(*id)) {
        let _ = writeln!(
            out,
            "{name} ({id}): due {}, listed {}, not {} {:?}: {key:?}",
            o.due, o.listed, o.missing.n, o.at
        );
        places(world, &o.missing, 8, out);
    }
    for ((id, key, n), o) in r.triggers.theirs.iter().filter(|((id, ..), _)| is(*id)) {
        let _ = writeln!(
            out,
            "{name} ({id}): id {n} listed {}, not triggered here {}: {key:?}",
            o.listed, o.unexplained.n
        );
        places(world, &o.unexplained, 8, out);
    }
    for (did, f) in &r.outcomes.of {
        if matches!(did, Did::Cast(id) if is(*id)) {
            let _ = writeln!(
                out,
                "{} cast in {} quiet half-turns: {} of {} came to the same",
                outcomes::describe(world, *did),
                f.quiet,
                f.same,
                f.played()
            );
            outcomes_kept(world, f, out);
        }
    }
    for (what, t) in [
        ("attack", &r.combat.attacks),
        ("rule for attack", &r.combat.rules),
        ("block", &r.combat.blocks),
    ] {
        for (id, (n, why)) in t.of.iter().filter(|(id, _)| is(**id)) {
            let _ = writeln!(out, "{name} ({id}) {what}s: {n}");
            for (w, s) in why {
                let _ = writeln!(out, "    {w}: {}", s.n);
                places(world, s, 8, out);
            }
        }
    }
}

pub fn print(world: &World, a: &Args, r: &Results) {
    println!(
        "== {} games, {} half-turns; {} attackers and blockers listed again, and dropped",
        r.games, r.half_turns, r.repeated
    );
    let mut out = String::new();
    if let Some(name) = &a.card {
        card_report(world, name, r, &mut out);
        print!("{out}");
        return;
    }
    let shown = if a.report.is_some() { usize::MAX } else { 0 };
    let write = |name: &str, text: String| {
        let Some(dir) = &a.report else {
            print!("{text}");
            return;
        };
        let f = dir.join(format!("{name}.txt"));
        let wrote = std::fs::create_dir_all(dir).and_then(|_| std::fs::write(&f, &text));
        if let Err(e) = wrote {
            eprintln!("{}: {e}", f.display());
        }
        for l in text.lines().filter(|l| l.starts_with("==")) {
            println!("{l}");
        }
    };
    if a.triggers {
        let mut o = String::new();
        triggers_report(world, a, r, shown, &mut o);
        write("triggers", o);
    }
    if a.combat {
        let mut o = String::new();
        let t = &r.combat;
        tally_report(world, a, &t.attacks, "attacks", shown, &mut o);
        tally_report(world, a, &t.rules, "rules for attacks", shown, &mut o);
        tally_report(world, a, &t.blocks, "blocks", shown, &mut o);
        for (why, n) in &t.not_judged {
            let _ = writeln!(o, "== creatures in blocks not judged, {why}: {n}");
        }
        write("combat", o);
    }
    if a.costs {
        let mut o = String::new();
        costs_report(world, a, r, shown, &mut o);
        write("costs", o);
    }
    if a.outcomes {
        let mut o = String::new();
        outcomes_report(world, a, r, shown, &mut o);
        write("outcomes", o);
    }
    if !r.panics.is_empty() {
        println!("== panics");
        for (m, n) in &r.panics {
            println!("  x{n} {m}");
        }
    }
    let odd = world.unknown();
    println!("== card ids not known here: {}", odd.len());
    let mut by: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
    for (id, _, why) in &odd {
        by.entry(why).or_default().push(*id);
    }
    for (why, ids) in by {
        println!("  {}: {why}", ids.len());
    }
    if let Some(dir) = &a.report {
        let all = odd
            .iter()
            .map(|(id, name, why)| format!("{id}: {name}: {why}\n"));
        let _ = std::fs::write(dir.join("unknown.txt"), all.collect::<String>());
    }
}
