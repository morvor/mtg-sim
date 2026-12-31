//! The index of what other implementations got wrong: `docs/other-engines/index.tsv`
//! (sources, statuses and terms: `docs/other-engines/README.md`).
//!
//! ```text
//! source<TAB>link<TAB>cards<TAB>status<TAB>ref<TAB>note
//! ```
//!
//! [`check`] is run by `cargo test -p mtg-data`; what it checks is in [`crate::outside_index`].

use std::path::Path;

use crate::outside_index::{Needs, OutsideIndex};

/// The index, relative to the repository root.
pub const INDEX: &str = "docs/other-engines/index.tsv";

/// The index's first line.
pub const HEADER: &str = "source\tlink\tcards\tstatus\tref\tnote";

const FORM: OutsideIndex = OutsideIndex {
    file: INDEX,
    header: HEADER,
    key: &["source", "link", "cards"],
    may_be_empty: &[],
    statuses: &[
        ("agrees", Needs::Test),
        ("covered", Needs::Test),
        ("differs", Needs::TestOrEntry),
        ("outdated", Needs::Nothing),
        ("out-of-scope", Needs::Nothing),
    ],
};

/// Checks the index under `root` and returns the problems found.
pub fn check(root: &Path) -> Vec<String> {
    FORM.check(root, |_| Vec::new())
}
