//! The indexes of others' rules questions (`docs/question-sets/`, `docs/rulesguru/`) agree
//! with the tests that cite them, the interpretation register and the batches.

use mtg_data::question_sets::*;

fn named(name: &str) -> &'static Source {
    source(name).unwrap()
}

#[test]
fn every_index_is_consistent() {
    let root = mtg_data::interpretations::repo_root();
    let problems = check(&root, &SOURCES.iter().collect::<Vec<_>>());
    assert!(
        problems.is_empty(),
        "problems with the question sets:\n{}",
        problems.join("\n")
    );
    assert!(load_index(&root, named("rulesguru")).len() > 1000);
    assert_eq!(load_index(&root, named("name-the-rule")).len(), 110);
    assert_eq!(load_index(&root, named("no-mercy")).len(), 64);
    for s in SOURCES {
        assert!(!load_index(&root, s).is_empty(), "{} has no index", s.name);
        assert_eq!(root.join(s.batch_file()).exists(), s.batches, "{}", s.name);
    }
}

#[test]
fn sources_have_names_and_folders_of_their_own() {
    let distinct = |of: fn(&Source) -> &'static str| {
        let set: std::collections::BTreeSet<_> = SOURCES.iter().map(of).collect();
        set.len() == SOURCES.len()
    };
    assert!(distinct(|s| s.name) && distinct(|s| s.folder));
}

#[test]
fn a_question_has_a_link_and_only_an_id_of_the_source_has_one() {
    let link = |name: &str, id: &str| (named(name).link)(id);
    assert_eq!(
        link("rulesguru", "1234").as_deref(),
        Some("https://rulesguru.org/?1234")
    );
    assert_eq!(
        link("name-the-rule", "sos-22").as_deref(),
        Some("https://blogs.magicjudges.org/nametherule/rules-quiz-sos/#question-22")
    );
    assert_eq!(
        link("no-mercy", "3-15").as_deref(),
        Some("https://blogs.magicjudges.org/ftw/2016/12/17/no-mercy-3/")
    );
    for (name, id) in [
        ("rulesguru", "x"),
        ("rulesguru", "+5"),
        ("rulesguru", "05"),
        ("rulesguru", ""),
        ("name-the-rule", "22"),
        ("name-the-rule", "sos-"),
        ("name-the-rule", "sos-01"),
        ("name-the-rule", "SOS-1"),
        ("name-the-rule", "-1"),
        ("no-mercy", "5-1"),
        ("no-mercy", "1"),
    ] {
        assert_eq!(link(name, id), None, "{name} {id:?}");
    }
}

#[test]
fn ids_sort_naturally() {
    let mut ids = vec!["tla-1", "spm-10", "10", "spm-9", "9", "2-1", "1-20", "1-3"];
    ids.sort_by_key(|id| natural_key(id));
    assert_eq!(
        ids,
        vec!["1-3", "1-20", "2-1", "9", "10", "spm-9", "spm-10", "tla-1"]
    );
}

#[test]
fn question_cites_rows_of_the_source_it_names() {
    mtg_data::question!("name-the-rule", "sos-22");
    mtg_data::question!("no-mercy", "1-7", "4-9");
    mtg_data::question!("rulesguru", "3");
    mtg_data::rulesguru!(2, 5);
    let message = |f: fn()| {
        *std::panic::catch_unwind(f)
            .unwrap_err()
            .downcast::<String>()
            .unwrap()
    };
    let no_row = message(|| {
        mtg_data::question!("no-mercy", "1-7", "1-21");
    });
    assert!(no_row.contains("question 1-21 has no row"), "{no_row}");
    // An id of another source.
    let other = message(|| {
        mtg_data::question!("name-the-rule", "1-7");
    });
    assert!(other.contains("question 1-7 has no row"), "{other}");
    let unknown = message(|| {
        mtg_data::question!("name-that-rule", "sos-22");
    });
    assert!(unknown.contains("unknown source"), "{unknown}");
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
    let (rows, problems) = parse_index(named("rulesguru"), text);
    assert_eq!(
        rows.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(),
        vec!["3", "5", "4"]
    );
    assert_eq!(rows[1].refs, vec!["tests/a.rs::t", "interp:x"]);
    assert_eq!(rows[1].note, "a note");
    assert_eq!(problems.len(), 3, "{problems:?}");
    assert!(problems[0].contains(":4: 4 is not in ascending order"));
    assert!(problems[1].contains(":5: \"x\" is not a question's id"));
    assert!(problems[2].contains(":6: 2 columns"));

    let text =
        "id\tstatus\tref\tnote\nspm-9\topen\t\t\nspm-10\topen\t\t\nspm-10\topen\t\t\n7\topen\t\t\n";
    let (rows, problems) = parse_index(named("name-the-rule"), text);
    assert_eq!(rows.len(), 3);
    assert_eq!(problems.len(), 2, "{problems:?}");
    assert!(problems[0].contains("name-the-rule/index.tsv:4: spm-10 is not in ascending order"));
    assert!(problems[1].contains(":5: \"7\" is not a question's id"));
}

#[test]
fn citations_name_the_test_they_are_in() {
    let src = "#[test]\nfn one() {\n    // rulesguru!(9);\n    rulesguru!(1, 22);\n}\n\n#[test]\nfn two() {\n    rulesguru!(\n        3\n    );\n    rulesguru!(x);\n}\n";
    let (cites, problems) = citations_in("tests/a.rs", src);
    assert!(cites.iter().all(|c| c.source == "rulesguru"));
    let found: Vec<(&str, &str, usize)> = cites
        .iter()
        .map(|c| (c.id.as_str(), c.test.as_str(), c.line))
        .collect();
    assert_eq!(
        found,
        vec![
            ("1", "tests/a.rs::one", 4),
            ("22", "tests/a.rs::one", 4),
            ("3", "tests/a.rs::two", 9),
        ]
    );
    assert_eq!(problems.len(), 1, "{problems:?}");
}

#[test]
fn citations_name_their_source() {
    let src = "fn one() {\n    question!(\"name-the-rule\", \"sos-22\", \"spm-1\");\n    question!(\n        \"no-mercy\",\n        \"1-7\"\n    );\n    question!(\"rulesguru\", \"8\");\n    rulesguru!(9);\n    question!(\"elsewhere\", \"1\");\n    question!(\"no-mercy\", \"sos-22\");\n    question!(\"no-mercy\");\n    question!(NAME, \"1\");\n}\n";
    let (mut cites, problems) = citations_in("tests/a.rs", src);
    cites.sort_by_key(|c| c.line);
    let found: Vec<(&str, &str, usize)> = cites
        .iter()
        .map(|c| (c.source, c.id.as_str(), c.line))
        .collect();
    assert_eq!(
        found,
        vec![
            ("name-the-rule", "sos-22", 2),
            ("name-the-rule", "spm-1", 2),
            ("no-mercy", "1-7", 3),
            ("rulesguru", "8", 7),
            ("rulesguru", "9", 8),
        ]
    );
    let lines: Vec<&str> = problems
        .iter()
        .map(|p| p.split(':').nth(1).unwrap())
        .collect();
    assert_eq!(lines, vec!["9", "10", "11", "12"], "{problems:?}");
}

/// Each kind of disagreement between the index, the tests, the register and the batches is
/// reported, in a repository made for the purpose.
#[test]
fn check_reports_every_disagreement() {
    let root = std::env::temp_dir().join(format!("mtg-questions-{}", std::process::id()));
    let rulesguru = named("rulesguru");
    let (index_file, batch_file) = (rulesguru.index(), rulesguru.batch_file());
    let check = |root: &std::path::Path| check(root, &[rulesguru]);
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
    write(&index_file, &sound);
    write(&batch_file, "rg-01\t6\n");
    assert_eq!(check(&root), Vec::<String>::new());

    write(
        &index_file,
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
    write(&batch_file, "rg-01\t6 1234\nrg-02\t6\n");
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
        "rulesguru question 99 has no row",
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

/// The sources are checked apart from each other: a citation counts for the source it
/// names, and only a source with batches needs its open questions in one.
#[test]
fn check_keeps_the_sources_apart() {
    let root = std::env::temp_dir().join(format!("mtg-question-sets-{}", std::process::id()));
    let write = |file: &str, text: &str| {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    let names = ["rulesguru", "name-the-rule", "no-mercy"].map(named);
    let [guru, quizzes, no_mercy] = names;
    write(
        "crates/mtg-engine/tests/rulings/a.rs",
        "fn good() {\n    question!(\"name-the-rule\", \"spm-9\", \"spm-10\");\n    question!(\"rulesguru\", \"3\");\n}\n",
    );
    let good = "tests/rulings/a.rs::good";
    let row = |id: &str| format!("{id}\tagrees\t{good}\tnote\n");
    let index = |rows: &str| format!("{HEADER}\n{rows}");
    write(&guru.index(), &index(&row("3")));
    let sound = row("spm-9") + &row("spm-10") + "tla-1\topen\t\t\n";
    write(&quizzes.index(), &index(&sound));
    write(&no_mercy.index(), &index("1-1\topen\t\t\n"));
    assert_eq!(check(&root, &names), Vec::<String>::new());

    // The citation of one source's question doesn't cover another's, and is missing there.
    write(&no_mercy.index(), &index(&row("1-1")));
    write(&quizzes.index(), &index(&row("spm-9")));
    let problems = check(&root, &names);
    let expected = [
        "docs/question-sets/no-mercy/index.tsv:2: question 1-1 agrees, but no test it names cites it",
        "name-the-rule question spm-10 has no row in docs/question-sets/name-the-rule/index.tsv",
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
