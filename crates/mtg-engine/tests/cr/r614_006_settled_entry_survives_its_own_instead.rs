//! Item `research-settled-1`, point 2: a permanent whose own effect replaces its entering
//! ("If this artifact would enter, you may discard a land card instead. If you do, put this
//! artifact onto the battlefield.", Mox Diamond) still enters as what was settled before
//! that effect was applied had it enter: tapped, as a copy, with counters, under another
//! player's control (interpretation `settled-entry-survives-its-own-instead`).

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The options of each choice among replacement effects asked, in order.
fn orders(t: &TestGame) -> Vec<Vec<String>> {
    replacement_choices(t).into_iter().map(|(_, o)| o).collect()
}

/// P0 casts Mox Diamond, discarding a Forest for it, with `others` on the battlefield; P0
/// answers the choices among replacement effects with `picks`.
fn mox(others: &[(PlayerId, &str)], picks: &[usize]) -> (TestGame, ObjectId) {
    supported("Mox Diamond");
    let mut t = TestGame::new(2);
    for (p, c) in others {
        supported(c);
        t.battlefield(*p, c);
    }
    let land = t.hand(P0, "Forest");
    let mox = t.hand(P0, "Mox Diamond");
    for i in picks {
        t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
    }
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(land)]);
    t.cast(P0, mox).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Forest"));
    (t, mox)
}

#[test]
fn mox_diamond_enters_tapped_under_an_opponents_manglehorn_in_either_order() {
    cr!("614.6", "614.12", "616.1", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Mox Diamond",
        "If you don't discard a land card, Mox Diamond never enters."
    );
    // Manglehorn: "Artifacts your opponents control enter tapped."
    for first in [0, 1] {
        let (t, mox) = mox(&[(P1, "Manglehorn")], &[first]);
        let asked = orders(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert_eq!(asked[0].len(), 2, "{asked:?}");
        assert!(t.on_battlefield(mox));
        assert!(t.obj_now(mox).tapped, "{} first", asked[0][first]);
    }
}

#[test]
fn heart_of_yavimaya_enters_tapped_under_root_maze_unless_spelunking_untaps_it_after() {
    cr!("614.6", "614.12", "616.1", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Heart of Yavimaya",
        "You have to sacrifice a forest before this card is put onto the battlefield, and no matter how it is put onto the battlefield."
    );
    ruling!(
        "Spelunking",
        "you choose the order in which that ability's effect and Spelunking's effect apply."
    );
    supported("Heart of Yavimaya");
    let play = |others: &[&str], first: &[&str]| -> bool {
        // The options aren't known in advance: each choice's index is found by playing the
        // game up to it.
        let mut picks: Vec<usize> = Vec::new();
        loop {
            let mut t = TestGame::new(2);
            for c in others {
                supported(c);
                t.battlefield(P0, c);
            }
            let forest = t.battlefield(P0, "Forest");
            let heart = t.hand(P0, "Heart of Yavimaya");
            t.set_step(P0, Step::PrecombatMain);
            for i in &picks {
                t.answer(P0, DecisionKind::Replacement, Answer::Index(*i));
            }
            t.play_land(P0, heart).expect("played");
            t.settle();
            assert!(!t.g.is_live(forest), "sacrificed");
            assert!(t.on_battlefield(heart));
            let asked = orders(&t);
            match (asked.get(picks.len()), first.get(picks.len())) {
                (Some(options), Some(want)) => picks.push(option_index(options, want)),
                (None, None) => return t.obj_now(heart).tapped,
                (a, b) => panic!("{a:?} but {b:?}"),
            }
        }
    };
    // Root Maze: "Artifacts and lands enter tapped."
    assert!(play(&["Root Maze"], &["Root Maze"]));
    assert!(play(&["Root Maze"], &["Heart of Yavimaya"]));
    // With Spelunking ("Lands you control enter untapped."), the last of the two applied
    // decides, whenever Heart's own effect is applied.
    let both = ["Root Maze", "Spelunking"];
    for (first, tapped) in [
        (["Root Maze", "Heart of Yavimaya"], false),
        (["Root Maze", "Spelunking"], false),
        (["Heart of Yavimaya", "Root Maze"], false),
        (["Heart of Yavimaya", "Spelunking"], true),
        (["Spelunking", "Heart of Yavimaya"], true),
        (["Spelunking", "Root Maze"], true),
    ] {
        assert_eq!(play(&both, &first), tapped, "{first:?}");
    }
}

#[test]
fn vesuva_entering_as_a_copy_of_lotus_vale_enters_as_lotus_vale_or_not_at_all() {
    cr!("614.6", "614.12", "616.1c", "707.9");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Vesuva",
        "Any \"As [this land] enters the battlefield\" or \"[This land] enters the battlefield with\" abilities of the copied land will also work."
    );
    supported("Vesuva");
    // "You may have this land enter tapped as a copy of any land on the battlefield."
    for lands in [2, 0] {
        let mut t = TestGame::new(2);
        let vale = t.battlefield(P1, "Lotus Vale");
        t.lands(P0, "Forest", lands);
        let vesuva = t.hand(P0, "Vesuva");
        t.set_step(P0, Step::PrecombatMain);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(vale)]);
        t.play_land(P0, vesuva).expect("played");
        t.settle();
        assert_eq!(t.named_on_battlefield("Forest").len(), 0);
        if lands == 2 {
            assert!(t.on_battlefield(vesuva));
            assert_eq!(t.obj_now(vesuva).chars.name.as_str(), "Lotus Vale");
            assert!(t.obj_now(vesuva).tapped);
        } else {
            assert!(t.in_graveyard(P0, "Vesuva"));
        }
    }
}

#[test]
fn phyrexian_metamorph_entering_as_a_copy_of_mox_diamond_enters_as_mox_diamond() {
    cr!("614.6", "614.12", "616.1c", "707.9");
    interp!("settled-entry-survives-its-own-instead");
    ruling!(
        "Phyrexian Metamorph",
        "Any \"as [this] enters\" or \"[this] enters with\" abilities of the chosen permanent will also work."
    );
    supported("Phyrexian Metamorph");
    let mut t = TestGame::new(2);
    let mox = t.battlefield(P1, "Mox Diamond");
    let land = t.hand(P0, "Forest");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(mox)]);
    t.answer_choose(P0, &[obj(land)]);
    let meta = cast_resolve(&mut t, P0, "Phyrexian Metamorph", &[]);
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(t.on_battlefield(meta));
    assert_eq!(t.obj_now(meta).chars.name.as_str(), "Mox Diamond");
}

#[test]
fn mox_diamond_entering_as_a_creature_keeps_the_counter_grumgully_gave_it() {
    cr!("614.6", "614.12", "616.1", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    // March of the Machines makes Mox Diamond a 0/0 creature; Grumgully, the Generous:
    // "Each other non-Human creature you control enters with an additional +1/+1 counter on
    // it."
    for first in [0, 1] {
        let (t, mox) = mox(
            &[
                (P0, "March of the Machines"),
                (P0, "Grumgully, the Generous"),
            ],
            &[first],
        );
        let asked = orders(&t);
        assert_eq!(asked.len(), 1, "{asked:?}");
        assert!(t.on_battlefield(mox), "{} first", asked[0][first]);
        assert_eq!(plus_counters(&t, mox), 1);
        assert_eq!(t.pt(t.g.current(mox)), (1, 1));
    }
}

#[test]
fn a_mox_diamond_gather_specimens_takes_enters_under_its_casters_control() {
    cr!("614.6", "614.12", "616.1b", "616.1f");
    interp!("settled-entry-survives-its-own-instead");
    supported("Gather Specimens");
    // "If a creature would enter under an opponent's control this turn, it enters under your
    // control instead." It's applied first (CR 616.1b); P0, who would control Mox Diamond,
    // is then the one who may discard a land card.
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P1, "March of the Machines");
    t.battlefield(P0, "Grumgully, the Generous");
    cast_resolve(&mut t, P0, "Gather Specimens", &[]);
    t.set_step(P1, Step::PrecombatMain);
    t.hand(P1, "Swamp");
    let forest = t.hand(P0, "Forest");
    let mox = t.hand(P1, "Mox Diamond");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(forest)]);
    t.cast(P1, mox).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(t.in_hand(P1, "Swamp"));
    assert!(t.on_battlefield(mox));
    assert_eq!(t.obj_now(mox).controller, P0);
}
