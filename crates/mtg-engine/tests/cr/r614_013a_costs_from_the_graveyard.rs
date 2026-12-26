//! CR 614.13a: "While applying an effect that modifies how a permanent enters the
//! battlefield, you may have to choose a number of objects that will also change zones. You
//! can't choose the object that will become that permanent or any other object entering or
//! leaving any zone at the same time that object is entering." So too for a cost paid as a
//! permanent enters that takes cards from the graveyard, whichever way it does: exiling some,
//! foraging (CR 701.61a) or collecting evidence (CR 701.59a). What such a cost sacrifices or
//! discards leaves as the permanent enters as well, so it can't be exiled from the graveyard
//! for the same cost.

use crate::r105_util::{card_from_text, card_with};
use crate::r609_common::replacement;
use mtg_engine::ability::*;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn moved(obj: ObjectId, to: Zone) -> MoveEv {
    MoveEv {
        obj,
        to,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(P0),
        etb: EtbInfo {
            controller: Some(P0),
            ..Default::default()
        },
        source: None,
    }
}

const GRAVEYARD: Zone = Zone::Graveyard(P0);

/// "As this creature enters, you may [`cost`]. If you do, it enters with two +1/+1 counters
/// on it." (`cost` as an activated ability's is written.)
fn as_it_enters(cost: &str) -> Ability {
    let text = format!("{cost}: You gain 1 life.");
    let def = card_from_text("Test Altar", "", "Enchantment", None, &text);
    let AbilityKind::Activated(a) = &def.faces[0].chars.abilities[0].kind else {
        panic!("{cost}: not an activated ability");
    };
    // "Any number of cards", chosen as the cost is paid (as Nethergoyf's escape cost has it;
    // for an activated ability it's an X to announce).
    let mut paid = a.cost.clone();
    for part in &mut paid.parts {
        if matches!(
            part,
            CostPart::Exile {
                count: Value::X,
                ..
            }
        ) {
            let set = Box::new(part.clone());
            *part = CostPart::AnyNumberOf { part: set, min: 1 };
        }
    }
    let effect = Effect::PayOptional {
        who: PlayerRef::You,
        cost: paid,
        then: Box::new(Effect::EnterWithCounters {
            kind: "+1/+1".into(),
            n: Value::Const(2),
        }),
        otherwise: Box::new(Effect::Noop),
    };
    replacement(
        ReplacementEvent::EntersBattlefield(Filter::Source),
        ReplacementAction::AsEnters(Box::new(effect)),
    )
}

/// P0 has the cards `at` as a creature with that ability enters, the first of them going to
/// its owner's hand at the same time (if `leaves`), and P0 choosing it for the cost if they
/// can, which they can't: what the cost took, by name (`None`: it wasn't paid). If it can't
/// be paid, P0 isn't asked and nothing moves.
fn taken<'a>(cost: &str, at: &[(&'a str, Zone)], leaves: bool) -> Option<Vec<&'a str>> {
    let mut t = TestGame::new(2);
    let put = |(name, zone): &(&str, Zone)| match zone {
        Zone::Battlefield => t.battlefield(P0, name),
        _ => t.graveyard(P0, name),
    };
    let cards: Vec<ObjectId> = at.iter().map(put).collect();
    let abilities = vec![as_it_enters(cost)];
    let def = card_with("Test Ooze", "", "Creature — Ooze", Some((2, 2)), abilities);
    let ooze = t.custom(P0, def, Zone::Hand(P0));
    t.answer_yes(P0, true);
    let chosen: Vec<Entity> = cards.iter().map(|c| Entity::Object(*c)).collect();
    t.answer_choose(P0, &chosen);
    let mut moves = vec![moved(ooze, Zone::Battlefield)];
    if leaves {
        moves.insert(0, moved(cards[0], Zone::Hand(P0)));
    }
    t.g.move_objects(moves);
    t.settle();
    let on = format!("{cost} with {at:?}, {leaves}");
    let ooze = t.named_on_battlefield("Test Ooze")[0];
    let counters = t.counters(ooze, "+1/+1");
    assert!(counters == 0 || counters == 2, "{on}");
    if leaves {
        assert_eq!(t.zone(cards[0]), Zone::Hand(P0), "{on}");
        for (_, d) in t.offered() {
            if let Decision::ChooseEntities { candidates, .. } = d {
                assert!(!candidates.contains(&Entity::Object(cards[0])), "{on}");
            }
        }
    }
    let there = cards.iter().zip(at).skip(usize::from(leaves));
    let moved = there.filter(|(card, (_, zone))| t.zone(**card) != *zone);
    let moved: Vec<&str> = moved.map(|(_, (name, _))| *name).collect();
    if counters == 0 {
        assert!(t.offered().is_empty(), "{on}: {:?}", t.offered());
        assert!(moved.is_empty(), "{on}: {moved:?}");
    }
    (counters == 2).then_some(moved)
}

fn paid(cost: &str, at: &[(&str, Zone)], leaves: bool) -> bool {
    taken(cost, at, leaves).is_some()
}

#[test]
fn what_leaves_along_with_an_entering_creature_isnt_foraged_or_evidence() {
    cr!("614.13a", "118.3", "701.59a", "701.59b", "701.61a");
    let bears = ("Grizzly Bears", GRAVEYARD);
    let shock = ("Shock", GRAVEYARD);
    let forest = ("Forest", GRAVEYARD);
    // Gingerbrute is an artifact creature and a Food.
    let food = ("Gingerbrute", Zone::Battlefield);
    // (The cost; what there is, too little once the first of them leaves; what else makes it
    // enough; and what the cost then takes.)
    let cases = [
        // Three cards, or a Food.
        (
            "Forage",
            vec![bears, shock, forest],
            forest,
            vec!["Shock", "Forest", "Forest"],
        ),
        ("Forage", vec![food], food, vec!["Gingerbrute"]),
        // The Bears have mana value 2, the Giant 4.
        (
            "Collect evidence 2",
            vec![bears, shock],
            ("Hill Giant", GRAVEYARD),
            vec!["Hill Giant"],
        ),
    ];
    for (cost, mut at, more, takes) in cases {
        assert!(paid(cost, &at, false), "{cost}: {at:?}");
        assert!(!paid(cost, &at, true), "{cost}: {at:?}");
        at.push(more);
        assert_eq!(taken(cost, &at, true), Some(takes), "{cost}: {at:?}");
    }
}

#[test]
fn a_set_of_cards_doesnt_include_one_leaving_along() {
    cr!("614.13a", "118.3");
    let cost = "Exile any number of cards from your graveyard with four or more card types \
                among them";
    let mut at = vec![
        ("Grizzly Bears", GRAVEYARD),
        ("Shock", GRAVEYARD),
        ("Divination", GRAVEYARD),
        ("Forest", GRAVEYARD),
    ];
    assert!(paid(cost, &at, false));
    assert!(!paid(cost, &at, true));
    at.push(("Hill Giant", GRAVEYARD));
    assert!(paid(cost, &at, true));
}

#[test]
fn what_a_cost_sacrifices_as_a_creature_enters_isnt_exiled_for_it_too() {
    cr!("614.13a", "118.3", "601.2h");
    interp!("what-moves-with-an-entering-permanent-isnt-used-for-its-entering");
    // Unlike for a spell or an ability (`r601_002h_parts_that_feed_a_graveyard_exile.rs`).
    let bears = ("Grizzly Bears", GRAVEYARD);
    for (cost, creature) in [
        (
            "Sacrifice a creature, Exile a creature card from your graveyard",
            "Hill Giant",
        ),
        // "Sacrifice this creature: Add {R}{R}."
        (
            "{R}{R}, Exile a creature card from your graveyard",
            "Reckless Barbarian",
        ),
    ] {
        let creature = (creature, Zone::Battlefield);
        assert!(!paid(cost, &[creature], false), "{cost}");
        assert!(paid(cost, &[creature, bears], false), "{cost}");
    }
}
