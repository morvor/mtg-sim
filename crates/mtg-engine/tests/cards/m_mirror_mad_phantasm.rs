//! Mirror-Mad Phantasm (formerly hand-written; compiled by `src/oracle/patterns/owner_shuffles_and_reveals.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

/// The names of the cards P0 revealed, in order (the log's "P0 reveals [name] #[id]").
fn revealed(t: &TestGame) -> Vec<String> {
    t.dump_log()
        .lines()
        .filter_map(|l| l.split_once("P0 reveals ")?.1.rsplit_once(" #"))
        .map(|(name, _)| name.to_string())
        .collect()
}

#[test]
fn it_returns_and_mills_the_cards_revealed_before_it() {
    cr!("701.20a");
    let mut t = TestGame::new(2);
    let phantasm = t.battlefield(P0, "Mirror-Mad Phantasm");
    for _ in 0..5 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Island", 2);
    let lib = t.g.players[0].library.len();
    t.activate(P0, phantasm, 0, &[]).unwrap();
    t.resolve_all();
    let back = t.named_on_battlefield("Mirror-Mad Phantasm");
    assert_eq!(back.len(), 1);
    assert_ne!(back[0], phantasm);
    let milled = t.g.players[0].graveyard.len();
    assert_eq!(t.g.players[0].library.len() + milled, lib);
    let seen = revealed(&t);
    assert_eq!(seen.last().map(String::as_str), Some("Mirror-Mad Phantasm"));
    assert_eq!(seen.len(), milled + 1);
}

#[test]
fn another_creature_with_its_ability_reveals_until_a_card_named_mirror_mad_phantasm() {
    // Necrotic Ooze has the ability while a Mirror-Mad Phantasm card is in a graveyard. The
    // Ooze's owner shuffles the Ooze in ("~" in "~'s owner shuffles it" is the object that
    // has the ability, CR 201.5b), then reveals until a card named Mirror-Mad Phantasm, not
    // one named Necrotic Ooze: the Phantasm from the library enters, the Ooze doesn't.
    cr!("201.5b", "701.20a");
    ruling!(
        "Mirror-Mad Phantasm",
        "its owner reveals cards until they reveal a card named Mirror-Mad Phantasm"
    );
    let mut t = TestGame::new(2);
    t.graveyard(P1, "Mirror-Mad Phantasm");
    let ooze = t.battlefield(P0, "Necrotic Ooze");
    t.library_top(P0, "Mirror-Mad Phantasm");
    for _ in 0..3 {
        t.library_top(P0, "Island");
    }
    t.lands(P0, "Island", 2);
    t.activate(P0, ooze, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.named_on_battlefield("Necrotic Ooze").is_empty());
    let back = t.named_on_battlefield("Mirror-Mad Phantasm");
    assert_eq!(back.len(), 1);
    assert_eq!(t.g.obj(back[0]).owner, P0);
    assert_eq!(t.g.obj(back[0]).controller, P0);
    assert!(t.in_graveyard(P1, "Mirror-Mad Phantasm"));
    // It's the last card revealed; the others are in P0's graveyard.
    let seen = revealed(&t);
    assert_eq!(seen.last().map(String::as_str), Some("Mirror-Mad Phantasm"));
    assert_eq!(seen.len(), t.graveyard_size(P0) + 1);
}
