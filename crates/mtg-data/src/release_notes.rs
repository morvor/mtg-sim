//! The card notes of Wizards' release notes that Scryfall's rulings lack:
//! `docs/release-notes/` (its README says how it is made and used).
//!
//! The notes' text stays out of the repository: `index.tsv` has a hash of each text, the
//! cards it is about, its batch and its status, and `notes.tsv` each document's date and
//! link. Tests cite a note with [`release_note!`](crate::release_note!).
//!
//! ```text
//! id<TAB>notes<TAB>batch<TAB>status<TAB>reason<TAB>cards
//! 1a2b3c4d<TAB>msh<TAB>N01<TAB>open<TAB><TAB>Card; Other Card
//! ```

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::OnceLock;

use crate::interpretations::repo_root;

/// The index, relative to the repository root.
pub const INDEX: &str = "docs/release-notes/index.tsv";

/// The documents (`key<TAB>date<TAB>url`), relative to the repository root.
pub const NOTES: &str = "docs/release-notes/notes.tsv";

/// One note Scryfall lacks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The first 8 hex digits of the SHA-256 of the text, as `scripts/release_notes.py`
    /// normalizes it.
    pub id: String,
    /// The document's key in [`NOTES`].
    pub notes: String,
    pub batch: String,
    /// `open` (whether a test cites it is read from the tests) or `exempt`.
    pub status: String,
    /// Why it is exempt.
    pub reason: String,
    pub cards: Vec<String>,
}

/// Parses the index against the documents' keys; the second value is what's wrong with it.
pub fn parse_index(text: &str, documents: &BTreeSet<String>) -> (Vec<Note>, Vec<String>) {
    let mut out: Vec<Note> = Vec::new();
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for (i, l) in text.lines().enumerate().skip(1) {
        let at = format!("{INDEX}:{}", i + 1);
        let cols: Vec<&str> = l.split('\t').collect();
        let &[id, notes, batch, status, reason, cards] = cols.as_slice() else {
            problems.push(format!("{at}: {} columns, expected 6", cols.len()));
            continue;
        };
        if id.len() != 8 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
            problems.push(format!("{at}: {id:?} is not an id"));
        }
        if !seen.insert(id) {
            problems.push(format!("{at}: {id} is there twice"));
        }
        if !documents.contains(notes) {
            problems.push(format!("{at}: {NOTES} has no {notes:?}"));
        }
        match status {
            "open" if reason.is_empty() => {}
            "exempt" if !reason.is_empty() => {}
            _ => problems.push(format!(
                "{at}: expected `open` without a reason or `exempt` with one"
            )),
        }
        out.push(Note {
            id: id.to_string(),
            notes: notes.to_string(),
            batch: batch.to_string(),
            status: status.to_string(),
            reason: reason.to_string(),
            cards: cards.split("; ").map(str::to_string).collect(),
        });
    }
    (out, problems)
}

/// Loads the index under `root`, with the problems found in it.
pub fn load(root: &Path) -> (Vec<Note>, Vec<String>) {
    let read = |f: &str| std::fs::read_to_string(root.join(f)).unwrap_or_default();
    let documents = read(NOTES)
        .lines()
        .skip(1)
        .filter_map(|l| l.split('\t').next().map(str::to_string))
        .collect();
    parse_index(&read(INDEX), &documents)
}

static INDEXED: OnceLock<Vec<Note>> = OnceLock::new();

/// Asserts that the index has note `id`, about `card`. Used by the
/// [`release_note!`](crate::release_note!) citation macro.
pub fn assert_release_note_exists(card: &str, id: &str) {
    let index = INDEXED.get_or_init(|| load(&repo_root()).0);
    let Some(note) = index.iter().find(|n| n.id == id) else {
        panic!(
            "cited release note {id} ({card}) has no row in {INDEX}; if Scryfall has the text \
             now, cite it with ruling!"
        );
    };
    assert!(
        note.cards.iter().any(|c| c == card),
        "release note {id} is about {:?}, not {card:?}",
        note.cards
    );
}
