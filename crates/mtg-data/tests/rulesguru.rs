//! The index of RulesGuru's questions (`docs/rulesguru/`) agrees with the tests that cite
//! them, the interpretation register and the batches.

use mtg_data::rulesguru::*;

#[test]
fn rulesguru_index_is_consistent() {
    let root = mtg_data::interpretations::repo_root();
    let problems = check(&root);
    assert!(
        problems.is_empty(),
        "docs/rulesguru problems:\n{}",
        problems.join("\n")
    );
    assert!(load_index(&root).len() > 1000, "the index is empty");
}

#[test]
fn a_citation_of_a_question_with_no_row_fails_the_test() {
    let missing = std::panic::catch_unwind(|| {
        mtg_data::rulesguru!(4_000_000_000);
    });
    let message = *missing.unwrap_err().downcast::<String>().unwrap();
    assert!(message.contains("has no row"), "{message}");
}

#[test]
fn index_rows_are_parsed_and_malformed_ones_reported() {
    let text = "id\tstatus\tref\tnote\n3\topen\t\t\n5\tagrees\ttests/a.rs::t; interp:x\ta note\n4\topen\t\t\nx\topen\t\t\n6\topen\n";
    let (rows, problems) = parse_index(text);
    assert_eq!(rows.iter().map(|q| q.id).collect::<Vec<_>>(), vec![3, 5, 4]);
    assert_eq!(rows[1].refs, vec!["tests/a.rs::t", "interp:x"]);
    assert_eq!(rows[1].note, "a note");
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems[0].contains(":4: 4 is not in ascending order"));
    assert!(problems[1].contains(":5: \"x\" is not a question's id"));
    assert!(problems[2].contains(":6: 2 columns"));
}

#[test]
fn citations_name_the_test_they_are_in() {
    let src = "#[test]\nfn one() {\n    // rulesguru!(9);\n    rulesguru!(1, 22);\n}\n\n#[test]\nfn two() {\n    rulesguru!(\n        3\n    );\n    rulesguru!(x);\n}\n";
    let (cites, problems) = citations_in("tests/a.rs", src);
    let found: Vec<(u32, &str, usize)> = cites
        .iter()
        .map(|c| (c.id, c.test.as_str(), c.line))
        .collect();
    assert_eq!(
        found,
        vec![
            (1, "tests/a.rs::one", 4),
            (22, "tests/a.rs::one", 4),
            (3, "tests/a.rs::two", 9),
        ]
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
}

/// Each kind of disagreement between the index, the tests, the register and the batches is
/// reported, in a repository made for the purpose.
#[test]
fn check_reports_every_disagreement() {
    let root = std::env::temp_dir().join(format!("mtg-rulesguru-{}", std::process::id()));
    let write = |file: &str, text: &str| {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let test_file = "crates/mtg-engine/tests/rulings/a.rs";
    write(
        test_file,
        "fn good() {\n    rulesguru!(1);\n}\n\nfn quiet() {}\n\nfn stray() {\n    rulesguru!(5, 99);\n}\n",
    );
    write("docs/interpretations/x.md", "## an-entry: Title\n");
    let test = |name: &str| format!("tests/rulings/a.rs::{name}");
    let index = |rows: &[String]| format!("{HEADER}\n{}\n", rows.join("\n"));
    let sound = index(&[
        format!("1\tagrees\t{}\tnote", test("good")),
        format!("2\tcovered\t{}\tnote", test("quiet")),
        "3\tdiffers\tinterp:an-entry\tnote".to_string(),
        "4\toutdated\t\tnote".to_string(),
        format!("5\tagrees\t{}\tnote", test("stray")),
        "6\topen\t\t".to_string(),
        format!("99\tagrees\t{}\tnote", test("stray")),
    ]);
    write(INDEX, &sound);
    write(BATCHES, "rg-01\t6\n");
    assert_eq!(check(&root), Vec::<String>::new());

    write(
        INDEX,
        &index(&[
            format!("1\tagrees\t{}\tnote", test("quiet")),
            "2\tcovered\tinterp:an-entry\tnote".to_string(),
            "3\tdiffers\tinterp:no-entry\tnote".to_string(),
            "4\toutdated\t\t".to_string(),
            "5\topen\t\t".to_string(),
            "6\topen\ttests/rulings/a.rs::good\t".to_string(),
            format!("7\tagrees\t{}\tnote", test("missing")),
            "8\tdone\t\tnote".to_string(),
            "9\tdiffers\t\tnote".to_string(),
        ]),
    );
    write(BATCHES, "rg-01\t6 1234\nrg-02\t6\n");
    let problems = check(&root);
    let expected = [
        "question 1 agrees, but no test it names cites it",
        "question 2 is covered and names no test",
        "question 3: the register has no entry \"no-entry\"",
        "question 4 is outdated and has no note",
        "question 6 is open but names a test or an entry",
        "question 7: there is no test tests/rulings/a.rs::missing",
        "question 7 agrees, but no test it names cites it",
        "question 8 has status \"done\"",
        "question 9 is differs and names no test or entry",
        "question 1 (agrees) doesn't name tests/rulings/a.rs::good, which cites it",
        "question 5 (open) doesn't name tests/rulings/a.rs::stray, which cites it",
        "rulesguru!(99) has no row",
        "rg-01 has 1234, which has no row",
        "6 is in rg-01 and in rg-02",
        "open question 5 is in no batch",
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
