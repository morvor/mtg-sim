//! The interpretation register (`docs/interpretations/`) is well formed and every entry is
//! pinned by a test that cites it.

#[test]
fn interpretation_register_is_consistent() {
    let root = mtg_data::interpretations::repo_root();
    let problems = mtg_data::interpretations::check(&root);
    assert!(
        problems.is_empty(),
        "interpretation register problems:\n{}",
        problems.join("\n")
    );
}

#[test]
fn register_parser_reads_fields() {
    let text = "# Area\n\n## some-id: A title\n- Kind: Policy\n- Status: provisional\n- Rules: CR 1\n\n## other: B\n- Kind: deviation\n";
    let e = mtg_data::interpretations::parse_file(std::path::Path::new("x/area.md"), text);
    assert_eq!(e.len(), 2);
    assert_eq!(e[0].id, "some-id");
    assert_eq!(e[0].title, "A title");
    assert_eq!(e[0].kind, "policy");
    assert_eq!(e[0].status, "provisional");
    assert_eq!(e[0].area, "area");
    assert_eq!(e[1].kind, "deviation");
    assert!(e[1].status.is_empty());
}

#[test]
fn entries_no_current_rule_settles_are_listed_in_the_index() {
    let e = mtg_data::interpretations::parse_file(
        std::path::Path::new("combat.md"),
        "## a-b: A\n- Status: decided\n- Unresolvable: 1.1 and 1.2 disagree\n\n\
         ## c-d: C\n- Status: decided\n",
    );
    assert_eq!(e[0].fields["Unresolvable"], "1.1 and 1.2 disagree");
    let index = mtg_data::interpretations::render_index(&e);
    let section = index
        .split("## Unresolvable by the current rules")
        .nth(1)
        .and_then(|s| s.split("## All entries").next())
        .expect("the index has the section");
    assert!(section.contains("- **a-b**"), "{section}");
    assert!(section.contains("Open: 1.1 and 1.2 disagree"), "{section}");
    assert!(!section.contains("c-d"), "{section}");
}

/// An `Unresolvable` line is optional, but one that is there says something: checked on a
/// register made for the purpose.
#[test]
fn an_empty_unresolvable_line_is_reported() {
    let root = std::env::temp_dir().join(format!("mtg-interpretations-{}", std::process::id()));
    let write = |file: &str, text: &str| {
        let path = root.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write(
        "crates/x/tests/a.rs",
        "fn t() {\n    interp!(\"a-b\");\n}\n",
    );
    let problems = |unresolvable: &str| {
        let entry = format!(
            "## a-b: Title\n- Kind: interpretation\n- Status: decided\n{unresolvable}- Rules: r\n\
             - Question: q\n- Decision: d\n- Alternatives: a\n- Why: w\n- Affects: c\n\
             - Code: c\n- Tests: t\n"
        );
        write("docs/interpretations/x.md", &entry);
        mtg_data::interpretations::check(&root)
    };
    let sound = Vec::<String>::new();
    assert_eq!(problems(""), sound);
    assert_eq!(problems("- Unresolvable: 1.1 and 1.2 disagree\n"), sound);
    let empty = problems("- Unresolvable:\n");
    assert_eq!(empty.len(), 1, "{empty:#?}");
    assert!(
        empty[0].contains("\"a-b\" has an empty `- Unresolvable:` line"),
        "{empty:#?}"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

#[test]
fn citations_are_found_across_lines_and_outside_comments() {
    let src = "fn t() {\r\n    interp!(\"a-b\");\r\n    // interp!(\"commented\")\r\n    interp!(\r\n        \"c\",\r\n        \"d\", // two ids\r\n    );\r\n    let s = \"http://x\"; interp!(\"e\");\r\n}\r\n";
    let found = mtg_data::interpretations::citations_in(src);
    let ids: Vec<(usize, Vec<String>)> = found;
    assert_eq!(
        ids,
        vec![
            (2, vec!["a-b".to_string()]),
            (4, vec!["c".to_string(), "d".to_string()]),
            (8, vec!["e".to_string()]),
        ]
    );
}

#[test]
fn register_parser_handles_crlf_and_a_byte_order_mark() {
    let text = "\u{feff}## crlf-id: Title\r\n- Kind: interpretation\r\n- Status: decided\r\n";
    let e = mtg_data::interpretations::parse_file(std::path::Path::new("a.md"), text);
    assert_eq!(e.len(), 1);
    assert_eq!(e[0].id, "crlf-id");
    assert_eq!(e[0].title, "Title");
    assert_eq!(e[0].kind, "interpretation");
    assert_eq!(e[0].status, "decided");
}

#[test]
fn interpretations_index_is_current() {
    let root = mtg_data::interpretations::repo_root();
    let entries = mtg_data::interpretations::load(&root.join("docs/interpretations"));
    let index = mtg_data::interpretations::render_index(&entries);
    let current = std::fs::read_to_string(root.join("docs/INTERPRETATIONS.md"))
        .unwrap_or_default()
        .replace("\r\n", "\n");
    assert!(
        current == index,
        "docs/INTERPRETATIONS.md is out of date: run \
         `cargo run --release -p mtg-tools -- interpretations --write`"
    );
}
