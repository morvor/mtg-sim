//! CR 614.13a (reworded by the CR effective 2026-11-06): "You can’t choose the object that
//! will become that permanent or any other object entering or leaving any zone at the same
//! time that object is entering." That goes for the costs "as this enters" effects have a
//! player pay, and for a permanent entering only because a replacement effect put it onto
//! the battlefield instead of where the rest of its event goes (work item
//! engine-fixes-dec23).

use mtg_engine::ability::LibraryPosition;
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::events::MoveCause;
use mtg_engine::object::*;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn supported(name: &str) {
    let c = card(name);
    assert!(
        c.is_fully_supported(),
        "{name}: unsupported {:?}",
        c.unsupported_text()
    );
}

fn move_to(obj: ObjectId, to: Zone, p: PlayerId) -> MoveEv {
    MoveEv {
        obj,
        to,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(p),
        etb: EtbInfo {
            controller: (to == Zone::Battlefield).then_some(p),
            ..Default::default()
        },
        source: None,
    }
}

fn graveyard(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.g.player(p)
        .graveyard
        .iter()
        .map(|c| t.g.obj(*c).chars.name.to_string())
        .collect()
}

/// The candidates of each choice of objects P0 was asked for.
fn candidates(t: &TestGame) -> Vec<Vec<Entity>> {
    t.asked()
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if *p == P0 => Some(candidates.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn a_permanent_leaving_as_it_enters_cant_be_returned_for_rescuer_sphinx() {
    cr!("614.13a", "614.12a");
    ruling!(
        "Rescuer Sphinx",
        "If Rescuer Sphinx somehow enters the battlefield at the same time as another permanent, you can’t return that permanent. You may choose only permanents that are already on the battlefield."
    );
    supported("Rescuer Sphinx");
    // "As this creature enters, you may return a nonland permanent you control to its
    // owner's hand. If you do, this creature enters with a +1/+1 counter on it."
    let mut t = TestGame::new(2);
    let sphinx = t.hand(P0, "Rescuer Sphinx");
    let entering = t.hand(P0, "Bottle Gnomes");
    let leaving = t.battlefield(P0, "Memnite");
    let staying = t.battlefield(P0, "Ornithopter");
    let third = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(staying)]);
    t.g.move_objects(vec![
        move_to(sphinx, Zone::Battlefield, P0),
        move_to(leaving, Zone::Graveyard(P0), P0),
        move_to(entering, Zone::Battlefield, P0),
    ]);
    let mut asked = candidates(&t);
    asked[0].sort();
    assert_eq!(
        asked,
        vec![vec![Entity::Object(staying), Entity::Object(third)]],
        "{}",
        t.dump_log()
    );
    assert!(!t.on_battlefield(staying));
    let sphinx = t.named_on_battlefield("Rescuer Sphinx")[0];
    assert_eq!(t.counters(sphinx, "+1/+1"), 1);

    // With nothing but the permanent leaving, the cost can't be paid: it isn't offered.
    let mut t = TestGame::new(2);
    let sphinx = t.hand(P0, "Rescuer Sphinx");
    let leaving = t.battlefield(P0, "Memnite");
    t.answer_yes(P0, true);
    t.g.move_objects(vec![
        move_to(sphinx, Zone::Battlefield, P0),
        move_to(leaving, Zone::Graveyard(P0), P0),
    ]);
    let sphinx = t.named_on_battlefield("Rescuer Sphinx")[0];
    assert_eq!(t.counters(sphinx, "+1/+1"), 0, "{}", t.dump_log());
    assert_eq!(graveyard(&t, P0), vec!["Memnite"]);
}

#[test]
fn a_land_card_entering_with_mox_diamond_cant_be_discarded_for_it() {
    cr!("614.13a", "614.1a");
    supported("Mox Diamond");
    // "If this artifact would enter, you may discard a land card instead. If you do, put this
    // artifact onto the battlefield. If you don't, put it into its owner's graveyard."
    let mut t = TestGame::new(2);
    let mox = t.hand(P0, "Mox Diamond");
    let forest = t.hand(P0, "Forest");
    t.answer_yes(P0, true);
    t.g.move_objects(vec![
        move_to(mox, Zone::Battlefield, P0),
        move_to(forest, Zone::Battlefield, P0),
    ]);
    assert_eq!(
        t.named_on_battlefield("Forest").len(),
        1,
        "{}",
        t.dump_log()
    );
    assert!(t.named_on_battlefield("Mox Diamond").is_empty());
    assert_eq!(graveyard(&t, P0), vec!["Mox Diamond"]);
}

#[test]
fn grifters_blade_may_choose_a_creature_leaving_as_it_enters() {
    // Choosing the creature it enters attached to moves nothing: only the entering objects
    // are kept out of it.
    cr!("614.13a", "301.5e");
    interp!("as-enters-choices-that-move-nothing-may-take-leaving-objects");
    ruling!(
        "Grifter's Blade",
        "If you don't control a creature Grifter's Blade could be attached to, it simply enters unattached."
    );
    supported("Grifter's Blade");
    let mut t = TestGame::new(2);
    let blade = t.hand(P0, "Grifter's Blade");
    let entering = t.hand(P0, "Bottle Gnomes");
    let leaving = t.battlefield(P0, "Memnite");
    let staying = t.battlefield(P0, "Grizzly Bears");
    t.answer_choose(P0, &[Entity::Object(leaving)]);
    t.g.move_objects(vec![
        move_to(leaving, Zone::Graveyard(P0), P0),
        move_to(blade, Zone::Battlefield, P0),
        move_to(entering, Zone::Battlefield, P0),
    ]);
    let mut asked = candidates(&t);
    asked[0].sort();
    assert_eq!(
        asked,
        vec![vec![Entity::Object(leaving), Entity::Object(staying)]],
        "{}",
        t.dump_log()
    );
    t.settle();
    // The creature has left: the Blade is on the battlefield unattached.
    let blade = t.named_on_battlefield("Grifter's Blade")[0];
    assert_eq!(t.obj_now(blade).attached_to, None);
}

#[test]
fn a_card_discarded_with_one_that_enters_instead_cant_be_chosen_as_it_enters() {
    // Loxodon Smiter's ability ("If a spell or ability an opponent controls causes you to
    // discard this card, put it onto the battlefield instead of putting it into your
    // graveyard.") on a creature with a cost to pay as it enters. No card has both.
    cr!("614.13a", "614.6");
    supported("Mind Rot");
    let hound = |t: &mut TestGame| {
        let c = crate::r506_common::custom_card(
            "Hoarding Hound",
            "Creature — Dog",
            Some((2, 2)),
            "As this creature enters, you may discard a card. If you do, this creature enters with a +1/+1 counter on it.\nIf a spell or ability an opponent controls causes you to discard this card, put it onto the battlefield instead of putting it into your graveyard.",
        );
        assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
        t.custom(P0, c, Zone::Hand(P0))
    };
    for third in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        let hound = hound(&mut t);
        let bears = t.hand(P0, "Grizzly Bears");
        let elves = third.then(|| t.hand(P0, "Llanowar Elves"));
        // Mind Rot: "Target player discards two cards."
        let rot = t.hand(P1, "Mind Rot");
        t.lands(P1, "Swamp", 3);
        if third {
            t.answer_choose(P0, &[Entity::Object(hound), Entity::Object(bears)]);
        }
        t.answer_yes(P0, true);
        t.cast(P1, rot).target(P0).go();
        let from = candidates(&t).len();
        t.resolve();
        let entered = t.named_on_battlefield("Hoarding Hound");
        assert_eq!(entered.len(), 1, "{}", t.dump_log());
        assert_eq!(
            t.counters(entered[0], "+1/+1"),
            third as u32,
            "{}",
            t.dump_log()
        );
        assert_eq!(t.hand_size(P0), 0);
        if let Some(elves) = elves {
            let asked = candidates(&t);
            // Any choice made after choosing what to discard is among the Elves alone.
            for c in &asked[from + 1..] {
                assert_eq!(*c, vec![Entity::Object(elves)]);
            }
        }
    }
}
