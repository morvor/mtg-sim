//! The index of what other implementations got wrong (`docs/other-engines/`) names tests and
//! register entries that exist.

use mtg_data::other_engines::*;

#[test]
fn other_engines_index_is_consistent() {
    let problems = check(&mtg_data::interpretations::repo_root());
    assert!(
        problems.is_empty(),
        "docs/other-engines problems:\n{}",
        problems.join("\n")
    );
}

/// Each kind of problem is reported, in a repository made for the purpose.
#[test]
fn check_reports_every_problem() {
    let root = std::env::temp_dir().join(format!("mtg-other-engines-{}", std::process::id()));
    let write = |file: &str, text: &str| {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "crates/mtg-engine/tests/rulings/a.rs",
        "#[test]\nfn good() {}\n",
    );
    write("docs/interpretations/x.md", "## an-entry: Title\n");
    let good = "s\tl1\tA\tagrees\ttests/rulings/a.rs::good; interp:an-entry\tnote";
    write(
        INDEX,
        &format!("{HEADER}\n{good}\ns\tl2\tA\tout-of-scope\t\tnote\n"),
    );
    assert_eq!(check(&root), Vec::<String>::new());

    let rows = [
        good,
        good,
        "s\tl2\tA\tagrees\tinterp:an-entry\tnote",
        "s\tl3\tA\tcovered\ttests/rulings/a.rs::missing\tnote",
        "s\tl4\tA\tdiffers\t\tnote",
        "s\tl5\tA\tdiffers\tinterp:no-entry\tnote",
        "s\tl6\tA\topen\t\tnote",
        "s\tl7\tA\toutdated\t\t",
        "s\tl8\tA",
    ];
    write(INDEX, &format!("{HEADER}\n{}\n", rows.join("\n")));
    let problems = check(&root);
    let expected = [
        ":3: this entry is there twice",
        ":4: agrees, but names no test",
        ":5: there is no test tests/rulings/a.rs::missing",
        ":6: differs, but names no test or entry",
        ":7: the register has no entry \"no-entry\"",
        ":8: status \"open\"",
        ":9: an empty column",
        ":10: 3 columns",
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
