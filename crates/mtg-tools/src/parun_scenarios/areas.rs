//! Counts by what scenarios are about, told by their directory, or by the rule their name
//! begins with.

use crate::scenario::batch::Fate;
use std::collections::BTreeMap;

/// Area, its directories, its rules (the first three digits, from and to).
type Area = (&'static str, &'static [&'static str], &'static [(u32, u32)]);

const AREAS: &[Area] = &[
    (
        "layers (613)",
        &["projection", "text-change"],
        &[(612, 613)],
    ),
    (
        "replacement and prevention (614-616)",
        &[
            "replacement",
            "entry-replacement",
            "damage-replacement",
            "prevention",
        ],
        &[(614, 616)],
    ),
    ("copies (707)", &["copy"], &[(707, 707)]),
    (
        "combat (506-511)",
        &[
            "combat",
            "combat-cost",
            "combat-effect",
            "planeswalker-combat",
        ],
        &[(506, 511)],
    ),
    (
        "teams and multiplayer (800-811)",
        &["team", "alternating-teams", "range-of-influence", "emperor"],
        &[(800, 811)],
    ),
    (
        "casual variants (900-905)",
        &[
            "planechase",
            "archenemy",
            "commander",
            "vanguard",
            "conspiracy",
        ],
        &[(900, 905)],
    ),
];

/// The area of a scenario, by its path.
fn area(id: &str) -> &'static str {
    let (dir, name) = id.rsplit_once('/').unwrap_or(("", id));
    let rule = name
        .strip_prefix("cr-")
        .and_then(|r| r.get(..3)?.parse::<u32>().ok());
    let by_dir = AREAS.iter().find(|a| a.1.contains(&dir));
    let within = |a: &&Area| rule.is_some_and(|r| a.2.iter().any(|(x, y)| (*x..=*y).contains(&r)));
    match by_dir.or_else(|| AREAS.iter().find(within)) {
        Some(a) => a.0,
        None if dir.is_empty() => "others, one card each for the most part",
        None => "others, by subject",
    }
}

/// The counts as a table of the README's form.
pub fn table(fates: &BTreeMap<String, Fate>) -> String {
    let mut rows: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    for (id, f) in fates {
        for k in [area(id), "~all"] {
            let n = rows.entry(k).or_default();
            n[0] += 1;
            match f {
                Fate::Refused(_) => n[4] += 1,
                Fate::Failed(_) => n[3] += 1,
                Fate::Passed(open) => {
                    n[1] += 1;
                    n[2] += usize::from(!open.is_empty());
                }
            }
        }
    }
    let mut out = String::from(
        "| Area | Scenarios | Pass | of them open | Fail | Untranslated |\n|---|---|---|---|---|---|\n",
    );
    for (k, [all, pass, open, fail, un]) in rows {
        let k = k.trim_start_matches('~');
        out += &format!("| {k} | {all} | {pass} | {open} | {fail} | {un} |\n");
    }
    out
}
