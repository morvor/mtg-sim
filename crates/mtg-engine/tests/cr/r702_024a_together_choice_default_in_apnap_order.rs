//! A default answer to the first question of a choice of objects that must go together
//! ("two cards from a single graveyard") takes the first candidates listed, and the
//! candidates are listed as the player completing the choice is asked them: by owner in
//! APNAP order, then creation order (register `together-choice-completed-by-the-player`),
//! so what it takes doesn't depend on seats. Found by the review of 749c39f: the first
//! question listed them in the caller's order, which follows seats.

use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The candidates of the first question to choose objects `p` was asked.
fn first_choice(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .filter(|(q, _)| *q == p)
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn night_soil_default_exiles_the_active_players_cards_whatever_the_seat() {
    // "{1}, Exile two creature cards from a single graveyard: Create a 1/1 green Saproling
    // creature token." Each graveyard has two creature cards (the other player's made
    // first); the active player activates it and answers the choice by default: the cards
    // of the first graveyard in APNAP order, their own, are exiled, in either seat.
    cr!("601.2h", "602.2b");
    interp!("together-choice-completed-by-the-player");
    for (me, other) in [(P0, P1), (P1, P0)] {
        let mut t = TestGame::new(2);
        t.set_step(me, Step::PrecombatMain);
        let theirs = [
            t.graveyard(other, "Savannah Lions"),
            t.graveyard(other, "Craw Wurm"),
        ];
        let mine = [
            t.graveyard(me, "Grizzly Bears"),
            t.graveyard(me, "Hill Giant"),
        ];
        let soil = t.battlefield(me, "Night Soil");
        t.battlefield(me, "Forest");
        t.activate(me, soil, 0, &[]).unwrap();
        let listed = first_choice(&t, me);
        assert_eq!(
            &listed[..2],
            &[Entity::Object(mine[0]), Entity::Object(mine[1])],
            "{me:?}: the active player's cards are listed first: {listed:?}"
        );
        for o in mine {
            assert_eq!(t.zone(t.g.current(o)), Zone::Exile, "{me:?}");
        }
        for o in theirs {
            assert_eq!(t.zone(o), Zone::Graveyard(other), "{me:?}");
        }
    }
}

#[test]
fn jotun_grunt_default_puts_the_active_players_cards_on_the_bottom_whatever_the_seat() {
    // "Cumulative upkeep—Put two cards from a single graveyard on the bottom of their
    // owner's library." Paid by default from the first graveyard in APNAP order: its
    // controller's, the active player, in either seat.
    cr!("702.24a");
    interp!("together-choice-completed-by-the-player");
    for (me, other) in [(P0, P1), (P1, P0)] {
        let mut t = TestGame::new(2);
        t.set_step(other, Step::Cleanup);
        let theirs = [
            t.graveyard(other, "Lightning Bolt"),
            t.graveyard(other, "Shock"),
        ];
        let mine = [
            t.graveyard(me, "Grizzly Bears"),
            t.graveyard(me, "Memnite"),
        ];
        let grunt = t.battlefield(me, "Jötun Grunt");
        t.answer_yes(me, true);
        t.advance_to(me, Step::Draw);
        assert!(t.on_battlefield(grunt), "{me:?}: {}", t.dump_log());
        for o in mine {
            assert_eq!(
                t.zone(t.g.current(o)),
                Zone::Library(me),
                "{me:?}: {}",
                t.dump_log()
            );
        }
        for o in theirs {
            assert_eq!(t.zone(o), Zone::Graveyard(other), "{me:?}");
        }
    }
}
