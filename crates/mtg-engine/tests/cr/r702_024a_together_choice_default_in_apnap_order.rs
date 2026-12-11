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
fn night_soil_default_with_three_players_follows_turn_order_from_the_active_player() {
    // Three players, P1 active (APNAP order P1, P2, P0) with no creature card in their
    // graveyard; P0's two creature cards were made before P2's. The default answer takes
    // P2's, the first graveyard in APNAP order, not P0's (the lower seat and the lower
    // object ids).
    cr!("601.2h", "602.2b");
    interp!("together-choice-completed-by-the-player");
    let mut t = TestGame::new(3);
    t.set_step(P1, Step::PrecombatMain);
    let p0s = [
        t.graveyard(P0, "Savannah Lions"),
        t.graveyard(P0, "Craw Wurm"),
    ];
    let p2s = [
        t.graveyard(P2, "Grizzly Bears"),
        t.graveyard(P2, "Hill Giant"),
    ];
    let soil = t.battlefield(P1, "Night Soil");
    t.battlefield(P1, "Forest");
    t.activate(P1, soil, 0, &[]).unwrap();
    let listed = first_choice(&t, P1);
    assert_eq!(
        listed,
        vec![
            Entity::Object(p2s[0]),
            Entity::Object(p2s[1]),
            Entity::Object(p0s[0]),
            Entity::Object(p0s[1]),
        ],
        "listed by owner in APNAP order (P2 before P0), then creation order"
    );
    for o in p2s {
        assert_eq!(t.zone(t.g.current(o)), Zone::Exile);
    }
    for o in p0s {
        assert_eq!(t.zone(o), Zone::Graveyard(P0));
    }
}

#[test]
fn fabrication_foundry_default_exiles_the_active_players_own_artifact_whatever_the_seat() {
    // "{2}{W}, {T}, Exile one or more other artifacts you control with total mana value X:
    // Return target artifact card with mana value X or less from your graveyard to the
    // battlefield." (a cost over a set of objects that must have a relationship, paid by
    // `cost_sets.rs`). With X = 1, the active player controls their own Bonesplitter and
    // one their opponent owns (Steal Artifact), made first; the default answer exiles the
    // first one listed by owner in APNAP order: their own, in either seat.
    cr!("601.2h", "602.2b");
    interp!("together-choice-completed-by-the-player");
    for (me, other) in [(P0, P1), (P1, P0)] {
        let mut t = TestGame::new(2);
        t.set_step(me, Step::PrecombatMain);
        let theirs = t.battlefield(other, "Bonesplitter");
        let steal = t.battlefield(me, "Steal Artifact");
        t.g.attach(steal, Entity::Object(theirs));
        t.g.recompute();
        assert_eq!(t.g.obj(theirs).controller, me, "{me:?} controls it");
        let mine = t.battlefield(me, "Bonesplitter");
        let foundry = t.battlefield(me, "Fabrication Foundry");
        t.lands(me, "Plains", 3);
        let thopter = t.graveyard(me, "Ornithopter");
        t.answer(me, DecisionKind::X, Answer::Number(1));
        t.activate(me, foundry, 1, &[Entity::Object(thopter)])
            .unwrap();
        let listed = first_choice(&t, me);
        assert_eq!(
            listed,
            vec![Entity::Object(mine), Entity::Object(theirs)],
            "{me:?}: listed by owner in APNAP order"
        );
        assert_eq!(t.zone(t.g.current(mine)), Zone::Exile, "{me:?}");
        assert!(t.on_battlefield(theirs), "{me:?}");
        t.resolve_all();
        assert!(t.on_battlefield(t.g.current(thopter)), "{me:?}");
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
        let mine = [t.graveyard(me, "Grizzly Bears"), t.graveyard(me, "Memnite")];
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
