//! The index of what people of Wizards' rules team answered on Bluesky:
//! `docs/wizards-answers/index.tsv` (who they are, statuses and terms:
//! `docs/wizards-answers/README.md`).
//!
//! ```text
//! post<TAB>date<TAB>who<TAB>cards<TAB>status<TAB>batch<TAB>ref<TAB>note
//! ```
//!
//! [`check`] is run by `cargo test -p mtg-data`; what it checks of every such index is in
//! [`crate::outside_index`].

use std::path::Path;

use crate::outside_index::{Needs, OutsideIndex, Row};

/// The index, relative to the repository root.
pub const INDEX: &str = "docs/wizards-answers/index.tsv";

/// The index's first line.
pub const HEADER: &str = "post\tdate\twho\tcards\tstatus\tbatch\tref\tnote";

/// Who answered; the README has their accounts.
pub const PEOPLE: &[&str] = &["Dunks", "Levine", "Tabak"];

const FORM: OutsideIndex = OutsideIndex {
    file: INDEX,
    header: HEADER,
    key: &["post", "cards", "note"],
    may_be_empty: &["batch"],
    statuses: &[
        ("open", Needs::Nothing),
        ("agrees", Needs::Test),
        ("covered", Needs::Test),
        ("differs", Needs::TestOrEntry),
        ("register", Needs::Entry),
        ("unsettled", Needs::Nothing),
        ("withdrawn", Needs::Nothing),
        ("outdated", Needs::Nothing),
        ("out-of-scope", Needs::Nothing),
    ],
};

/// Checks the index under `root` and returns the problems found: those every index can have,
/// and posts, dates and names not of their form, or an open row in no batch.
pub fn check(root: &Path) -> Vec<String> {
    FORM.check(root, row_problems)
}

fn row_problems(row: &Row) -> Vec<String> {
    let mut problems = Vec::new();
    for post in row.get("post").split(' ').filter(|p| !is_post(p)) {
        problems.push(format!("{post:?} is no post's id"));
    }
    let date = row.get("date");
    if !is_date(date) {
        problems.push(format!("{date:?} is no date"));
    }
    let who = row.get("who");
    if !PEOPLE.contains(&who) {
        problems.push(format!("{who:?} is none of the people of the README"));
    }
    let batch = row.get("batch");
    let numbered = batch.parse::<u32>().is_ok_and(|b| b > 0);
    if !(numbered || batch.is_empty() && row.get("status") != "open") {
        problems.push(format!("batch {batch:?}"));
    }
    problems
}

/// Whether `s` is the id of a post: 13 characters of base 32.
fn is_post(s: &str) -> bool {
    s.len() == 13 && s.bytes().all(|b| matches!(b, b'a'..=b'z' | b'2'..=b'7'))
}

/// Whether `s` has the form of a date, `2026-12-30`.
fn is_date(s: &str) -> bool {
    s.len() == 10
        && s.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}
