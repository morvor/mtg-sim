//! CR 608.2d with 400.7: "you may exile it" and "you may return this card from your graveyard to
//! your hand" aren't offered once the object has left the zone it was in, so "if you do" and "when
//! you do" are false; what the ability can still find where the event put it (400.7e) is offered.
//! "Move any number of counters" is a number up to how many there are that can be moved. Found by
//! the review of item rulings-notes-1.

use crate::r603_audit_common::supported;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::*;

fn e(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// How many yes/no questions P0 has been asked since decision `from`.
fn questions(t: &TestGame, from: usize) -> usize {
    (t.asked()[from..].iter())
        .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// The numbers P0 has been asked for since decision `from`: the least and the most offered.
fn numbers(t: &TestGame, from: usize) -> Vec<(i64, i64)> {
    (t.asked()[from..].iter())
        .filter(|(p, _)| *p == P0)
        .filter_map(|(_, d)| match d {
            Decision::ChooseNumber { min, max, .. } => Some((*min, *max)),
            _ => None,
        })
        .collect()
}

/// Resolves the ability on top of the stack, P0 agreeing to what it offers; how many questions.
fn resolve_agreeing(t: &mut TestGame) -> usize {
    assert_eq!(t.stack_len(), 1);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.resolve();
    questions(t, from)
}

/// Puts a graveyard's card `id` into exile, as a response would.
fn exile_from_graveyard(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    assert!(matches!(t.zone(id), Zone::Graveyard(_)));
    t.g.exile_object(id, None).expect("exiled");
}

#[test]
fn you_may_return_this_card_isnt_offered_once_it_has_left() {
    cr!("608.2d", "400.7");
    interp!("impossible-choice-options-not-offered");
    // Squee, Goblin Nabob: "At the beginning of your upkeep, you may return this card from your
    // graveyard to your hand."
    supported("Squee, Goblin Nabob");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let squee = t.graveyard(P0, "Squee, Goblin Nabob");
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, squee);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        let now = t.g.current(squee);
        let want = if gone { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(now), want);
    }
    // Genju of the Spires: "When enchanted Mountain is put into a graveyard, you may return Genju
    // of the Spires from your graveyard to your hand." It was still on the battlefield when that
    // triggered: the ability finds the card it became.
    supported("Genju of the Spires");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let mountain = t.battlefield(P0, "Mountain");
        let genju = t.battlefield(P0, "Genju of the Spires");
        t.g.attach(genju, e(mountain));
        t.settle();
        t.g.destroy(mountain, None);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, genju);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        let now = t.g.current(genju);
        let want = if gone { Zone::Exile } else { Zone::Hand(P0) };
        assert_eq!(t.zone(now), want);
    }
}

#[test]
fn you_may_exile_it_isnt_offered_once_it_has_left_the_graveyard() {
    cr!("608.2d", "400.7", "400.7e", "118.12", "603.12");
    interp!("impossible-choice-options-not-offered");
    // Brenard, Ginger Sculptor: "Whenever another nontoken creature you control dies, you may exile
    // it. If you do, create a token that's a copy of that creature, except it's a 1/1 Food Golem
    // ..." (3/3 with Brenard's +2/+2).
    supported("Brenard, Ginger Sculptor");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Brenard, Ginger Sculptor");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.destroy(bears, None);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, bears);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        assert_eq!(
            t.named_on_battlefield("Grizzly Bears").len(),
            usize::from(!gone)
        );
    }
    // Sandbender Scavengers: "When this creature dies, you may exile it. When you do, return target
    // creature card with mana value less than or equal to this creature's power from your graveyard
    // to the battlefield."
    supported("Sandbender Scavengers");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let elves = t.graveyard(P0, "Llanowar Elves");
        let scavengers = t.battlefield(P0, "Sandbender Scavengers");
        t.g.destroy(scavengers, None);
        t.settle();
        if gone {
            exile_from_graveyard(&mut t, scavengers);
        }
        assert_eq!(resolve_agreeing(&mut t), usize::from(!gone));
        t.resolve_all();
        let now = t.g.current(elves);
        assert_eq!(t.on_battlefield(now), !gone);
    }
    // Containment Construct and Moonstone, Harsh Mistress: "Whenever you discard a card, you may
    // exile that card from your graveyard. If you do, [...] you may play that card."
    for name in ["Containment Construct", "Moonstone, Harsh Mistress"] {
        supported(name);
        for gone in [false, true] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            t.lands(P0, "Forest", 2);
            let bears = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, bears, None).expect("discarded");
            t.settle();
            if gone {
                exile_from_graveyard(&mut t, bears);
            }
            assert_eq!(resolve_agreeing(&mut t), usize::from(!gone), "{name}");
            let bears = t.g.current(bears);
            assert_eq!(t.zone(bears), Zone::Exile);
            t.g.turn.priority = Some(P0);
            let listed = (t.g.legal_actions(P0).iter())
                .any(|a| matches!(a, decision::Action::Cast { card, .. } if *card == bears));
            assert_eq!(listed, !gone, "{name}");
        }
    }
}

#[test]
fn any_number_of_counters_goes_up_to_how_many_can_be_moved() {
    cr!("122.5", "107.1c", "608.2d");
    interp!("impossible-choice-options-not-offered");
    interp!("questions-only-for-a-choice");
    // Forgotten Ancient: "At the beginning of your upkeep, you may move any number of +1/+1 counters
    // from this creature onto other creatures." Melira's Keepers "can't have counters put on it":
    // it's not asked about; nor is a creature once no counters are left.
    supported("Forgotten Ancient");
    supported("Melira's Keepers");
    for (first, asked) in [(1, vec![(0, 3), (0, 2)]), (3, vec![(0, 3)])] {
        let mut t = TestGame::new(2);
        let ancient = t.battlefield(P0, "Forgotten Ancient");
        t.g.add_counters(e(ancient), PLUS1, 3, None);
        let keepers = t.battlefield(P0, "Melira's Keepers");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Number, Answer::Number(first));
        t.answer(P0, DecisionKind::Number, Answer::Number(1));
        assert_eq!(resolve_agreeing(&mut t), 1);
        assert_eq!(numbers(&t, from), asked);
        assert_eq!(t.counters(keepers, PLUS1), 0);
        let mut got = [t.counters(bears, PLUS1), t.counters(giant, PLUS1)];
        got.sort();
        let want = if first == 1 { [1, 1] } else { [0, 3] };
        assert_eq!(got, want);
        assert_eq!(t.counters(ancient, PLUS1), 3 - got[0] - got[1]);
    }
    // Aetherborn Marauder: "When this creature enters, move any number of +1/+1 counters from other
    // permanents you control onto this creature." Only those that have some are asked about.
    supported("Aetherborn Marauder");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(e(bears), PLUS1, 2, None);
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Number, Answer::Number(2));
    let marauder = t.enter(P0, "Aetherborn Marauder");
    t.resolve_all();
    assert_eq!(numbers(&t, from), [(0, 2)]);
    assert_eq!(t.counters(marauder, PLUS1), 2);
    // Resourceful Defense: "{4}{W}: Move any number of counters from target permanent you control
    // onto a second target permanent you control." How many of each kind.
    supported("Resourceful Defense");
    let mut t = TestGame::new(2);
    let defense = t.battlefield(P0, "Resourceful Defense");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.add_counters(e(bears), PLUS1, 2, None);
    t.g.add_counters(e(bears), "flying", 1, None);
    t.lands(P0, "Plains", 5);
    let from = t.asked().len();
    t.activate(P0, defense, 0, &[e(bears), e(giant)])
        .expect("activated");
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.answer(P0, DecisionKind::Number, Answer::Number(1));
    t.resolve();
    let asked = numbers(&t, from);
    let mut offered: Vec<i64> = asked.into_iter().map(|(_, most)| most).collect();
    offered.sort();
    assert_eq!(offered, [1, 2]);
    for kind in [PLUS1, "flying"] {
        assert_eq!(t.counters(giant, kind), 1, "{kind}");
    }
    assert_eq!(t.counters(bears, PLUS1), 1);
    assert_eq!(t.counters(bears, "flying"), 0);
}
