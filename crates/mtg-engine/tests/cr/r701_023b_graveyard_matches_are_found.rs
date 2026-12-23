//! CR 701.23b: a player may leave cards with a stated quality unfound only in a hidden zone,
//! so a matching card in a graveyard they search is found, or another in its place
//! (register `graveyard-match-must-be-found`).

use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(c.is_fully_supported(), "{name}: {:?}", c.unsupported_text());
}

/// The choices P0's searches offered: how many cards, the fewest and the most to find.
fn searches(t: &TestGame) -> Vec<(usize, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                prompt,
                candidates,
                min,
                max,
                ..
            } if p == P0 && prompt.starts_with("Search") => Some((candidates.len(), min, max)),
            _ => None,
        })
        .collect()
}

/// P0 casts `name` with `lands`, choosing no card in each of `n` searches.
fn cast_finding_nothing(t: &mut TestGame, name: &str, lands: &[(&str, usize)], n: usize) {
    supported(name);
    for (land, k) in lands {
        t.lands(P0, land, *k);
    }
    let c = t.hand(P0, name);
    for _ in 0..n {
        t.answer_choose(P0, &[]);
    }
    t.cast(P0, c).go();
    t.resolve_all();
}

#[test]
fn each_card_a_search_lists_is_found_if_its_in_the_graveyard() {
    cr!("701.23a", "701.23b", "400.2");
    interp!("graveyard-match-must-be-found");
    // "Search your library and graveyard for a card named Forest, a card named Brambleweft
    // Behemoth, and a card named Nissa, Genesis Mage. Reveal those cards, put them into
    // your hand, then shuffle."
    let n = "Nissa's Encouragement";
    let [forest, behemoth, nissa] = ["Forest", "Brambleweft Behemoth", "Nissa, Genesis Mage"];
    let mut t = TestGame::new(2);
    let f = t.graveyard(P0, forest);
    let b = t.library_top(P0, behemoth);
    let g = t.graveyard(P0, nissa);
    let l = t.library_top(P0, nissa);
    // Not P0's graveyard.
    let theirs = t.graveyard(P1, behemoth);
    cast_finding_nothing(&mut t, n, &[("Snow-Covered Forest", 5)], 3);
    assert_eq!(searches(&t), vec![(1, 1, 1), (1, 0, 1), (2, 1, 1)]);
    assert_eq!(t.zone(f), Zone::Hand(P0));
    assert_eq!(t.zone(b), Zone::Library(P0), "left in the library");
    assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
    // One Nissa was found, not both.
    let found = [g, l].map(|i| t.zone(i) == Zone::Hand(P0));
    assert!(found[0] != found[1]);
    // The one in the library instead.
    let mut t = TestGame::new(2);
    let g = t.graveyard(P0, nissa);
    let l = t.library_top(P0, nissa);
    t.answer_choose(P0, &[Entity::Object(l)]);
    cast_finding_nothing(&mut t, n, &[("Snow-Covered Forest", 5)], 0);
    assert_eq!(t.zone(l), Zone::Hand(P0));
    assert_eq!(t.zone(g), Zone::Graveyard(P0));
    // All of them in the library: P0 may find none.
    ruling!(
        "Nissa's Encouragement",
        "You could even find none, but that wouldn’t be very encouraging."
    );
    let mut t = TestGame::new(2);
    let ids = [forest, behemoth, nissa].map(|c| t.library_top(P0, c));
    cast_finding_nothing(&mut t, n, &[("Snow-Covered Forest", 5)], 3);
    assert_eq!(searches(&t), vec![(1, 0, 1); 3]);
    assert!(ids.iter().all(|i| t.zone(*i) == Zone::Library(P0)));
}

#[test]
fn a_card_in_a_hand_may_be_left_but_not_one_in_the_graveyard() {
    cr!("701.23a", "701.23b", "400.2");
    interp!("graveyard-match-must-be-found");
    // "When Kassandra enters, search your graveyard, hand, and library for a card named The
    // Spear of Leonidas, put it onto the battlefield, then shuffle."
    let spear = "The Spear of Leonidas";
    supported("Kassandra, Eagle Bearer");
    supported(spear);
    for (zone, found) in [("graveyard", true), ("hand", false), ("library", false)] {
        let mut t = TestGame::new(2);
        match zone {
            "graveyard" => t.graveyard(P0, spear),
            "hand" => t.hand(P0, spear),
            _ => t.library_top(P0, spear),
        };
        t.answer_choose(P0, &[]);
        t.enter(P0, "Kassandra, Eagle Bearer");
        t.settle();
        t.resolve_all();
        assert_eq!(searches(&t), vec![(1, found as u32, 1)], "{zone}");
        assert_eq!(!t.named_on_battlefield(spear).is_empty(), found, "{zone}");
    }
}

#[test]
fn and_or_a_graveyard_searched_alone_gives_up_its_card() {
    cr!("701.23a", "701.23b", "400.2");
    interp!("graveyard-match-must-be-found");
    ruling!(
        "Arachnus Spinner",
        "you don't have to find a card named Arachnus Web, even if one is there."
    );
    // Finale of Devastation, {X}{G}{G}: "Search your library and/or graveyard for a creature
    // card with mana value X or less and put it onto the battlefield." X is 2.
    let n = "Finale of Devastation";
    supported(n);
    for library_too in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 4);
        let bears = t.graveyard(P0, "Grizzly Bears");
        let giant = t.graveyard(P0, "Hill Giant");
        let elves = t.library_top(P0, "Llanowar Elves");
        let c = t.hand(P0, n);
        t.answer_yes(P0, library_too);
        t.answer_choose(P0, &[]);
        t.cast(P0, c).x(2).go();
        t.resolve_all();
        let (offered, to) = if library_too {
            ((2, 0, 1), Zone::Graveyard(P0))
        } else {
            ((1, 1, 1), Zone::Battlefield)
        };
        assert_eq!(searches(&t), vec![offered], "library too: {library_too}");
        assert_eq!(t.zone(t.g.current(bears)), to, "library too: {library_too}");
        assert_eq!(t.zone(giant), Zone::Graveyard(P0), "mana value 4");
        assert_eq!(t.zone(elves), Zone::Library(P0));
    }
    // Nothing in the graveyard matches: nothing is found, and there's nothing to choose.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 4);
    let giant = t.graveyard(P0, "Hill Giant");
    let c = t.hand(P0, n);
    t.answer_yes(P0, false);
    t.cast(P0, c).x(2).go();
    t.resolve_all();
    assert_eq!(searches(&t), vec![]);
    assert_eq!(t.zone(giant), Zone::Graveyard(P0));
}
