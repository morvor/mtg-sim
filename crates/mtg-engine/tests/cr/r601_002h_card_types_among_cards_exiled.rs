//! CR 118.3, 601.2b, 601.2h: a cost that exiles any number of cards with a number of card types
//! among them (Nethergoyf's escape) with a large graveyard: whether it can be paid is found
//! without trying every set of cards, and by default no more cards than needed are exiled.

use mtg_engine::card::card;
use mtg_engine::decision::Action;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const GOYF: &str = "Nethergoyf";

fn board(graveyard: &[(&str, usize)]) -> (TestGame, ObjectId) {
    let c = card(GOYF);
    assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.lands(P0, "Swamp", 3);
    for (name, n) in graveyard {
        for _ in 0..*n {
            t.graveyard(P0, name);
        }
    }
    let goyf = t.graveyard(P0, GOYF);
    (t, goyf)
}

fn can_escape(t: &mut TestGame, goyf: ObjectId) -> bool {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let actions = t.g.legal_actions(P0);
    actions.iter().any(
        |a| matches!(a, Action::Cast { card, method, .. } if *card == goyf && *method == CastMethod::Keyword(KeywordKind::Escape)),
    )
}

#[test]
fn the_fewest_cards_with_enough_types_among_hundreds() {
    // "Escape—{2}{B}, Exile any number of other cards from your graveyard with four or more
    // card types among them."
    cr!("118.3", "601.2b", "601.2h", "702.138a");
    ruling!("Nethergoyf", "counts card types, not cards");
    // Each graveyard, and how many cards of each name are exiled by default (`None`: it can't be cast).
    type Exiled<'a> = Option<&'a [(&'a str, usize)]>;
    let cases: [(&[(&str, usize)], Exiled); 5] = [
        // Three card types among 120 cards.
        (
            &[("Forest", 60), ("Shock", 40), ("Grizzly Bears", 20)],
            None,
        ),
        // A fourth, the last card.
        (
            &[
                ("Forest", 60),
                ("Shock", 40),
                ("Grizzly Bears", 20),
                ("Duress", 1),
            ],
            Some(&[
                ("Forest", 1),
                ("Shock", 1),
                ("Grizzly Bears", 1),
                ("Duress", 1),
            ]),
        ),
        // Cards with two types: two cards that have four between them.
        (
            &[
                ("Shock", 40),
                ("Dryad Arbor", 1),
                ("Forest", 40),
                ("Mind Stone", 5),
                ("Bitterblossom", 1),
            ],
            Some(&[
                ("Shock", 0),
                ("Dryad Arbor", 1),
                ("Forest", 0),
                ("Mind Stone", 0),
                ("Bitterblossom", 1),
            ]),
        ),
        // Every card has the same two types.
        (&[("Ornithopter", 100)], None),
        // Too few cards.
        (&[("Dryad Arbor", 1)], None),
    ];
    for (graveyard, exiled) in cases {
        let (mut t, goyf) = board(graveyard);
        assert_eq!(can_escape(&mut t, goyf), exiled.is_some(), "{graveyard:?}");
        let cast = t
            .cast(P0, goyf)
            .method(CastMethod::Keyword(KeywordKind::Escape))
            .try_go();
        assert_eq!(cast.is_ok(), exiled.is_some(), "{graveyard:?}");
        for (name, n) in exiled.unwrap_or_default() {
            let exile = t.g.exile.iter().filter(|o| t.obj(**o).chars.name == *name);
            assert_eq!(exile.count(), *n, "{name} of {graveyard:?}");
        }
    }
}
