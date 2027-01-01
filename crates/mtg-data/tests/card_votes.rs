//! The index of the comparison with other programs' structured cards (`docs/card-votes/`) is
//! well formed and names tests and register entries that exist.

use mtg_data::card_votes::*;

#[test]
fn card_votes_index_is_consistent() {
    let problems = check(&mtg_data::interpretations::repo_root());
    assert!(
        problems.is_empty(),
        "docs/card-votes problems:\n{}",
        problems.join("\n")
    );
}

/// The problems only this index can have are reported (`tests/other_engines.rs` has the shared
/// ones).
#[test]
fn check_reports_every_problem() {
    let root = std::env::temp_dir().join(format!("mtg-card-votes-{}", std::process::id()));
    std::fs::create_dir_all(root.join("docs/card-votes")).unwrap();
    let write = |rows: &[&str]| {
        std::fs::write(
            root.join(INDEX),
            format!("{HEADER}\n{}\n", rows.join("\n")),
        )
        .unwrap();
    };
    write(&[
        "A\tA\t0\tflt\t+creature\tFMUP\trepresentation\t\tnote",
        "A\tA\t\tcount:triggered\t+triggered\tFP\tsources-wrong\t\tnote",
    ]);
    assert_eq!(check(&root), Vec::<String>::new());
    write(&[
        "A\tA\t0\tflt\t+creature\tPF\trepresentation\t\tnote",
        "B\tB\t0\tflt\t+creature\tF\trepresentation\t\tnote",
        "C\tC\tx\tflt\t+creature\tFP\trepresentation\t\tnote",
        "D\tD\t0\tflt\t+creature\tFP\tour-bug\t\tnote",
    ]);
    let problems = check(&root);
    let expected = [
        ":2: sources \"PF\"",
        ":3: sources \"F\"",
        ":4: ability \"x\"",
        ":5: our-bug, but names no test",
    ];
    for e in expected {
        assert!(
            problems.iter().any(|p| p.contains(e)),
            "nothing reports {e:?} in {problems:#?}"
        );
    }
    assert_eq!(problems.len(), expected.len(), "{problems:#?}");
    std::fs::remove_dir_all(&root).unwrap();
}
