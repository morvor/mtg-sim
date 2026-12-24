//! Cards looked at that became new objects because the top card of the library is revealed
//! (Courser of Kruphix, CR 401.6): one kept on top while another shuffles itself into the
//! library (CR 701.24g) stays there, and one of "the rest" is still one of them.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The name of the top card of `p`'s library.
fn top_name(t: &TestGame, p: PlayerId) -> String {
    let top = *t.g.player(p).library.last().unwrap();
    t.obj(top).chars.name.to_string()
}

#[test]
fn a_card_put_back_on_top_stays_there_when_it_was_revealed_on_top_before() {
    cr!("701.24g", "401.6");
    for courser in [false, true] {
        for seed in 0..4 {
            let mut t = TestGame::new(2);
            for _ in 0..seed {
                t.g.shuffle_library(P1);
            }
            for name in ["Grizzly Bears", "Hill Giant"] {
                t.library_top(P0, name);
            }
            if courser {
                supported("Courser of Kruphix");
                t.battlefield(P0, "Courser of Kruphix");
            }
            let colossus = t.battlefield(P0, "Darksteel Colossus");
            t.set_step(P1, Step::PrecombatMain);
            // "Put target creature on top of its owner's library": Hill Giant, revealed
            // until now with Courser of Kruphix, is second from the top.
            cast_resolve(&mut t, P1, "Griptide", &[Entity::Object(colossus)]);
            assert_eq!(top_name(&t, P0), "Darksteel Colossus");
            // "Look at the top three cards of target player's library. Put one back and the
            // rest into that player's graveyard."
            let giant = t.g.player(P0).library[t.library_size(P0) - 2];
            t.answer(
                P1,
                DecisionKind::Modes,
                mtg_engine::decision::Answer::Indices(vec![2]),
            );
            t.answer_choose(P1, &[Entity::Object(giant)]);
            cast_resolve(&mut t, P1, "Dimir Charm", &[Entity::Player(P0)]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"), "{}", t.dump_log());
            assert!(!t.in_graveyard(P0, "Darksteel Colossus"));
            assert_eq!(
                top_name(&t, P0),
                "Hill Giant",
                "Courser of Kruphix: {courser}, seed {seed}\n{}",
                t.dump_log()
            );
        }
    }
}

#[test]
fn the_rest_go_to_the_graveyard_though_one_is_revealed_on_top_again() {
    cr!("401.6", "608.2c");
    supported("Courser of Kruphix");
    for courser in [false, true] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Hill Giant");
        t.library_top(P0, "Craw Wurm");
        if courser {
            t.battlefield(P0, "Courser of Kruphix");
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.set_step(P0, Step::PrecombatMain);
        // Craw Wurm is no longer the top card.
        cast_resolve(&mut t, P1, "Griptide", &[Entity::Object(bears)]);
        let bears = t.g.current(bears);
        t.answer_choose(P0, &[Entity::Object(bears)]);
        cast_resolve(&mut t, P0, "Strategic Planning", &[]);
        assert!(
            t.in_hand(P0, "Grizzly Bears"),
            "Courser of Kruphix: {courser}"
        );
        assert!(
            t.in_graveyard(P0, "Hill Giant"),
            "Courser of Kruphix: {courser}"
        );
        assert!(
            t.in_graveyard(P0, "Craw Wurm"),
            "Courser of Kruphix: {courser}\n{}",
            t.dump_log()
        );
    }
}
