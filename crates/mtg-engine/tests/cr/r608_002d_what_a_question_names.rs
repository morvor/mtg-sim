//! CR 608.2d: the question a player is asked names what they decide in the words of the card.

use crate::r614_audit_common::cast_resolve;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The questions `p` was asked.
fn asked(t: &TestGame, p: PlayerId) -> Vec<String> {
    let of = |(q, d)| match d {
        Decision::YesNo { prompt, .. } | Decision::ChooseEntities { prompt, .. } if q == p => {
            Some(prompt.to_string())
        }
        _ => None,
    };
    t.asked().into_iter().filter_map(of).collect()
}

fn main_phase(players: usize) -> TestGame {
    let mut t = TestGame::new(players);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Change of Plans: "You may have any number of them phase out." asks once: which of them.
#[test]
fn any_number_of_the_targets_are_named() {
    cr!("608.2d");
    for (creatures, question) in [
        (
            vec!["Mistform Wall", "Grizzly Bears"],
            "You may have any number of Mistform Wall and Grizzly Bears phase out",
        ),
        (
            vec!["Grizzly Bears"],
            "You may have Grizzly Bears phase out",
        ),
    ] {
        let mut t = main_phase(2);
        let creatures: Vec<ObjectId> = creatures.iter().map(|n| t.battlefield(P0, n)).collect();
        t.lands(P0, "Island", creatures.len() + 2);
        for _ in 0..4 {
            t.library_top(P0, "Island");
        }
        let c = t.hand(P0, "Change of Plans");
        let targets: Vec<Entity> = creatures.iter().map(|c| (*c).into()).collect();
        t.cast(P0, c).targets(&targets).x(targets.len() as i64).go();
        t.resolve_all();
        let mut asked = asked(&t, P0);
        asked.retain(|q| q.contains("phase"));
        assert_eq!(asked, [question]);
        // By default, none.
        assert!(creatures.iter().all(|o| !t.obj_now(*o).phased_out));
    }
}

/// Several players choose, and what's then done is about all that was chosen: Stronghold
/// Gambit, Order of Succession, Winnowing.
#[test]
fn what_is_done_with_all_that_players_choose_is_about_those_chosen() {
    cr!("608.2d", "101.4");
    let mut t = main_phase(2);
    for p in [P0, P1] {
        t.hand(p, "Grizzly Bears");
        t.hand(p, "Grizzly Bears");
        t.hand(p, "Hill Giant");
    }
    cast_resolve(&mut t, P0, "Stronghold Gambit", &[]);
    let gambit = "Choose a card in your hand. Return each creature card chosen this way with \
                  the lowest mana value to the battlefield under its owner's control";
    for p in [P0, P1] {
        assert_eq!(asked(&t, p), [gambit]);
    }

    let board = || {
        let mut t = main_phase(3);
        for p in [P0, P1, P2] {
            t.battlefield(p, "Grizzly Bears");
            t.battlefield(p, "Hill Giant");
        }
        t
    };
    let mut t = board();
    cast_resolve(&mut t, P0, "Order of Succession", &[]);
    for (p, next) in [(P0, "P1"), (P1, "P2"), (P2, "P0")] {
        let order = format!(
            "Choose a creature {next} controls on the battlefield. Each player gains control \
             of the chosen permanent the next player in the chosen direction controls"
        );
        assert_eq!(asked(&t, p), [order]);
    }

    let mut t = board();
    cast_resolve(&mut t, P0, "Winnowing", &[]);
    let asked = asked(&t, P0);
    for (i, whose) in ["you control", "P1 controls", "P2 controls"]
        .iter()
        .enumerate()
    {
        let winnowing = format!(
            "Choose a creature {whose} on the battlefield. Each player sacrifices each other \
             creature they control that doesn't share a creature type with the chosen \
             permanent they control"
        );
        assert_eq!(asked[asked.len() - 3 + i], winnowing);
    }
}

/// Obzedat, Ghost Council returns "under its owner's control", whoever exiles it.
#[test]
fn what_will_be_returned_has_an_owner() {
    cr!("608.2d");
    for owner in [P0, P1] {
        let mut t = main_phase(2);
        let obzedat = t.battlefield(owner, "Obzedat, Ghost Council");
        if owner == P1 {
            cast_resolve(&mut t, P0, "Act of Treason", &[obzedat.into()]);
        }
        t.answer_yes(P0, true);
        t.advance_to(P0, Step::End);
        t.settle();
        t.resolve_all();
        assert_eq!(
            asked(&t, P0),
            [
                "You may exile Obzedat, Ghost Council. If you do, at the beginning of your next \
                 upkeep, return it to the battlefield under its owner's control. It gains haste."
            ]
        );
    }
}

/// Mizzix, Replica Rider: "If the copy is a permanent spell, it gains haste and ...".
#[test]
fn a_copy_that_may_be_a_permanent_spell_is_called_the_copy() {
    cr!("608.2d", "707.10f");
    let mut t = main_phase(2);
    t.battlefield(P0, "Mizzix, Replica Rider");
    t.battlefield(P0, "Walking Corpse");
    t.lands(P0, "Mountain", 3);
    t.lands(P0, "Swamp", 1);
    let crawler = t.graveyard(P0, "Gravecrawler");
    t.g.recompute();
    let method = t.g.cast_options(P0, crawler)[0].method.clone();
    t.cast(P0, crawler).method(method).go();
    t.answer_yes(P0, true);
    t.settle();
    t.resolve();
    assert_eq!(
        asked(&t, P0),
        [
            "Pay {1}{U/R}? If you do, copy Gravecrawler. You may choose new targets for the copy. \
             If the copy is a permanent spell, it gains haste and gains \"At the beginning of your \
             end step, sacrifice this permanent.\""
        ]
    );
}

/// Mox Diamond is put onto the battlefield from the stack, not returned to it.
#[test]
fn a_permanent_spell_is_put_onto_the_battlefield() {
    cr!("608.2d", "614.1a");
    let mut t = main_phase(2);
    t.hand(P0, "Forest");
    t.hand(P0, "Island");
    let mox = t.hand(P0, "Mox Diamond");
    t.cast(P0, mox).go();
    t.resolve_all();
    assert_eq!(
        asked(&t, P0)[0],
        "Discard a land card? If you do, put Mox Diamond onto the battlefield. If you don't, put \
         it into its owner's graveyard"
    );
}
