//! CR 701.9a, 404.3: the cards one instruction has a player discard are discarded at the
//! same time, so their owner arranges those that go to the same graveyard.

use crate::a701_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn cards_discarded_together_go_to_the_graveyard_in_the_order_their_owner_chooses() {
    cr!("701.9a", "404.3");
    supported("Mind Rot");
    let mut tops = vec![];
    for order in [vec![0usize, 1], vec![1, 0]] {
        let mut t = TestGame::new(2);
        t.hand(P0, "Grizzly Bears");
        t.hand(P0, "Hill Giant");
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Swamp", 3);
        let rot = t.hand(P1, "Mind Rot");
        t.answer(P0, DecisionKind::Order, Answer::Indices(order));
        let from = t.asked().len();
        t.cast(P1, rot).target(Entity::Player(P0)).go();
        t.resolve_all();
        // One choice of order, by the cards' owner.
        let orders: Vec<PlayerId> = t.asked()[from..]
            .iter()
            .filter(|(_, d)| matches!(d, Decision::Order { .. }))
            .map(|(p, _)| *p)
            .collect();
        assert_eq!(orders, vec![P0]);
        let gy = &t.g.player(P0).graveyard;
        assert_eq!(gy.len(), 2);
        tops.push(t.g.obj(*gy.last().unwrap()).chars.name.clone());
    }
    // Either card can end up on top.
    assert_ne!(tops[0], tops[1]);
}

/// Cards several players choose to discard at the same time are set aside, then "revealed and
/// discarded at once": Library of Leng puts one on top of the library that everyone has seen, so
/// what it was counts (CR 701.9c is about one that wasn't revealed).
#[test]
fn cards_set_aside_by_several_players_are_revealed_as_they_are_discarded() {
    cr!("701.9c", "101.4a");
    ruling!(
        "Creeping Dread",
        "all of those cards are revealed and discarded at once"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Creeping Dread");
    t.battlefield(P1, "Library of Leng");
    t.hand(P0, "Hill Giant");
    t.hand(P0, "Shock");
    t.hand(P1, "Grizzly Bears");
    t.hand(P1, "Island");
    let choose = |t: &TestGame, p: PlayerId, name: &str| {
        let hand = &t.g.player(p).hand;
        *hand.iter().find(|c| t.obj(**c).chars.name == name).unwrap()
    };
    let (giant, bears) = (
        choose(&t, P0, "Hill Giant"),
        choose(&t, P1, "Grizzly Bears"),
    );
    t.answer(
        P0,
        DecisionKind::Entities,
        Answer::Entities(vec![Entity::Object(giant)]),
    );
    t.answer(
        P1,
        DecisionKind::Entities,
        Answer::Entities(vec![Entity::Object(bears)]),
    );
    t.answer_yes(P1, true);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.resolve_all();
    let top = *t.g.player(P1).library.last().unwrap();
    assert_eq!(t.obj(top).chars.name.as_str(), "Grizzly Bears");
    assert_eq!(t.life(P1), 17, "{}", t.dump_log());
}
