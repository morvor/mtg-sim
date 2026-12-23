//! A permanent destroyed or sacrificed was destroyed or sacrificed also when a replacement
//! effect has it moved by its own instructions ("instead exile that card and create a 2/2
//! black Zombie creature token", Kalitas, Traitor of Ghet), as when one only changes where
//! it goes (Rest in Peace): "this way" and costs find it. Found by the review of
//! research-settled-1, point 1: Fumigate, Disciple of Bolas and offering didn't count what
//! an opponent's Kalitas or The Darkness Crystal exiled.

use crate::r_residue_counters_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Effects that exile the creatures P1's opponents control instead of their dying.
const EXILERS: [&str; 3] = [
    "Rest in Peace",
    "Kalitas, Traitor of Ghet",
    "The Darkness Crystal",
];

fn game(exiler: &str) -> TestGame {
    supported(exiler);
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.battlefield(P1, exiler);
    t
}

#[test]
fn fumigate_counts_the_creatures_kalitas_exiles() {
    cr!("614.6", "701.8a", "608.2c");
    ruling!(
        "Fumigate",
        "Creatures destroyed this way count toward the life gained even if they're put into a zone other than a graveyard."
    );
    supported("Fumigate");
    // "Destroy all creatures. You gain 1 life for each creature destroyed this way." Two
    // creatures of P0's and three of P1's, the exiler (if it's a creature) among them. (Nathan
    // Long, NetRep, Apr 18, 2017, https://apps.magicjudges.org/forum/topic/34699/, on
    // Kalitas: "making the card go to exile instead of the graveyard doesn't mean the card
    // wasn't destroyed".)
    for exiler in EXILERS {
        let mut t = game(exiler);
        let mine = [
            t.battlefield(P0, "Grizzly Bears"),
            t.battlefield(P0, "Hill Giant"),
        ];
        let kalitas = !t
            .named_on_battlefield("Kalitas, Traitor of Ghet")
            .is_empty();
        for _ in 0..3 - kalitas as usize {
            t.battlefield(P1, "Walking Corpse");
        }
        cast_new(&mut t, P0, "Fumigate", &[]);
        t.resolve_all();
        for c in mine {
            assert_eq!(t.zone(c), Zone::Exile, "{exiler}");
        }
        assert_eq!(t.life(P0), 25, "{exiler}");
    }
}

#[test]
fn disciple_of_bolas_counts_the_power_of_a_sacrificed_creature_kalitas_exiles() {
    cr!("614.6", "701.21a", "608.2h");
    ruling!(
        "Disciple of Bolas",
        "The creature's power as it last existed on the battlefield is the amount of life you gain and the number of cards you draw."
    );
    supported("Disciple of Bolas");
    // "When this creature enters, sacrifice another creature. You gain X life and draw X
    // cards, where X is that creature's power."
    for exiler in EXILERS {
        let mut t = game(exiler);
        for _ in 0..4 {
            t.library_top(P0, "Forest");
        }
        let giant = t.battlefield(P0, "Hill Giant");
        cast_new(&mut t, P0, "Disciple of Bolas", &[]);
        t.resolve_all();
        assert_eq!(t.zone(giant), Zone::Exile, "{exiler}");
        assert_eq!(t.life(P0), 23, "{exiler}");
        assert_eq!(t.g.player(P0).hand.len(), 3, "{exiler}");
    }
}

#[test]
fn a_creature_kalitas_exiles_pays_for_an_offering() {
    cr!("614.6", "701.21a", "702.48b");
    supported("Patron of the Orochi");
    // Patron of the Orochi ({6}{G}{G}, Snake offering) with River Boa ({1}{G}) sacrificed.
    for exiler in EXILERS {
        let mut t = game(exiler);
        let boa = t.battlefield(P0, "River Boa");
        t.lands(P0, "Forest", 6);
        let patron = t.hand(P0, "Patron of the Orochi");
        t.answer(P0, DecisionKind::Entities, Answer::Entities(vec![obj(boa)]));
        t.cast(P0, patron)
            .method(CastMethod::Keyword(KeywordKind::Offering))
            .go();
        assert_eq!(t.zone(boa), Zone::Exile, "{exiler}");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Patron of the Orochi").len(), 1);
    }
}
