//! The index of what people of Wizards' rules team answered (`docs/wizards-answers/`) is well
//! formed and names tests and register entries that exist.

use mtg_data::wizards_answers::*;

#[test]
fn wizards_answers_index_is_consistent() {
    let problems = check(&mtg_data::interpretations::repo_root());
    assert!(
        problems.is_empty(),
        "docs/wizards-answers problems:\n{}",
        problems.join("\n")
    );
}

/// The problems only this index can have are reported, and those of its statuses, in a
/// repository made for the purpose (`tests/other_engines.rs` has the shared ones).
#[test]
fn check_reports_every_problem() {
    let root = std::env::temp_dir().join(format!("mtg-wizards-answers-{}", std::process::id()));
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
    let good = [
        "3mst4m652l22f\t2026-08-11\tDunks\tA\topen\t1\t\tnote",
        "3mst4m652l22f\t2026-08-11\tDunks\tA\topen\t2\t\tanother of the same post",
        "3mst4m652l22f 3lkgn7a4yvc2a\t2026-08-11\tLevine\t-\tregister\t\tinterp:an-entry\tnote",
        "3mst4m652l22f\t2026-08-11\tTabak\t-\tagrees\t1\ttests/rulings/a.rs::good\tnote",
    ];
    write(INDEX, &format!("{HEADER}\n{}\n", good.join("\n")));
    assert_eq!(check(&root), Vec::<String>::new());

    let rows = [
        "3mst4m652l22\t2026-08-11\tDunks\tA\topen\t1\t\tnote",
        "3mst4m652l22f\tAug 11\tDunks\tA\topen\t1\t\tnote",
        "3mst4m652l22f\t2026-08-11\tSomeone\tE\topen\t1\t\tnote",
        "3mst4m652l22f\t2026-08-11\tDunks\tA\topen\t\t\tnote",
        "3mst4m652l22f\t2026-08-11\tDunks\tB\toutdated\tx\t\tnote",
        "3mst4m652l22f\t2026-08-11\tDunks\tC\tregister\t\t\tnote",
        "3mst4m652l22f\t2026-08-11\tDunks\tD\tdiffers\t1\t\tnote",
        "3mst4m652l22f\t2026-08-11\tDunks\t\twithdrawn\t\t\tnote",
    ];
    write(INDEX, &format!("{HEADER}\n{}\n", rows.join("\n")));
    let problems = check(&root);
    let expected = [
        ":2: \"3mst4m652l22\" is no post's id",
        ":3: \"Aug 11\" is no date",
        ":4: \"Someone\" is none of the people",
        ":5: batch \"\"",
        ":5: this entry is there twice",
        ":6: batch \"x\"",
        ":7: register, but names no entry",
        ":8: differs, but names no test or entry",
        ":9: an empty column",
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
