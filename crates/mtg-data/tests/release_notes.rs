//! The index of the release notes Scryfall's rulings lack (`docs/release-notes/`) is well
//! formed, and citations of it are checked.

use mtg_data::release_notes::*;

#[test]
fn release_note_index_is_well_formed() {
    let (index, problems) = load(&mtg_data::interpretations::repo_root());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for n in &index {
        for c in &n.cards {
            assert!(mtg_data::cards().by_name(c).is_some(), "{}: {c:?}", n.id);
        }
    }
}

#[test]
fn a_citation_names_a_row_and_one_of_its_cards() {
    let (index, _) = load(&mtg_data::interpretations::repo_root());
    if let Some(n) = index.first() {
        assert_release_note_exists(&n.cards[0], &n.id);
        let other = std::panic::catch_unwind(|| assert_release_note_exists("No Such Card", &n.id));
        assert!(other.is_err());
    }
    let missing = std::panic::catch_unwind(|| mtg_data::release_note!("Shock", "00000000"));
    let message = *missing.unwrap_err().downcast::<String>().unwrap();
    assert!(message.contains("has no row"), "{message}");
}

#[test]
fn malformed_rows_are_reported() {
    let documents = ["msh".to_string()].into();
    let text = "id\tnotes\tbatch\tstatus\treason\tcards\n\
                1a2b3c4d\tmsh\tN01\topen\t\tA; B\n\
                1a2b3c4d\tmsh\tN01\texempt\twhy\tA\n\
                xyz\tmsh\tN01\topen\t\tA\n\
                11111111\ttrk\tN01\topen\t\tA\n\
                22222222\tmsh\tN01\texempt\t\tA\n\
                33333333\tmsh\n";
    let (rows, problems) = parse_index(text, &documents);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0].cards, vec!["A", "B"]);
    let expected = ["twice", "\"xyz\"", "no \"trk\"", "with one", "2 columns"];
    assert_eq!(problems.len(), expected.len(), "{problems:#?}");
    for (p, e) in problems.iter().zip(expected) {
        assert!(p.contains(e), "{p}: {e}");
    }
}
