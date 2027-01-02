//! "That opponent" after an instruction that takes a permanent an opponent controls: the
//! player who controlled it before (CR 608.2c).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

fn obj(o: ObjectId) -> Entity {
    Entity::Object(o)
}

/// P0 with Rules of Acquisition: "Choose one — • Follow the 3rd Rule — Gain control of target
/// nonland permanent an opponent controls. That opponent draws three cards. • Follow the 98th
/// Rule — Target opponent gains control of target nonland permanent you control. If they do, you
/// draw three cards."
fn with_the_rules(players: usize) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(players);
    t.lands(P0, "Island", 5);
    let rules = t.hand(P0, "Rules of Acquisition");
    (t, rules)
}

fn hands(t: &TestGame) -> Vec<usize> {
    (0..t.g.players.len())
        .map(|i| t.hand_size(PlayerId(i as u8)))
        .collect()
}

#[test]
fn the_opponent_whose_permanent_is_taken_draws() {
    cr!("608.2c", "608.2h", "700.2");
    let (mut t, rules) = with_the_rules(3);
    let bears = t.battlefield(P2, "Grizzly Bears");
    let before = hands(&t);
    t.cast(P0, rules).modes(&[0]).target(bears).go();
    t.resolve_all();
    t.g.recompute();
    assert_eq!(t.g.obj(bears).controller, P0);
    assert_eq!(hands(&t), [before[0] - 1, before[1], before[2] + 3]);
}

#[test]
fn nobody_draws_if_the_first_modes_target_is_gone() {
    cr!("608.2b", "700.2");
    ruling!(
        "Rules of Acquisition",
        "If the first mode is chosen and the target permanent is an illegal target as Rules of Acquisition tries to resolve"
    );
    let (mut t, rules) = with_the_rules(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let before = hands(&t);
    t.cast(P0, rules).modes(&[0]).target(bears).go();
    t.g.destroy(bears, None);
    t.resolve_all();
    assert_eq!(t.zone(t.g.current(rules)), Zone::Graveyard(P0));
    assert_eq!(hands(&t), [before[0] - 1, before[1]]);
}

#[test]
fn you_draw_only_if_the_opponent_gains_control() {
    cr!("608.2b", "608.2c", "700.2");
    ruling!(
        "Rules of Acquisition",
        "If the second mode is chosen and one of the targets is an illegal target as Rules of Acquisition tries to resolve, the opponent won't gain control of the permanent."
    );
    for legal in [true, false] {
        let (mut t, rules) = with_the_rules(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let before = hands(&t);
        t.cast(P0, rules)
            .modes(&[1])
            .targets(&[Entity::Player(P1), obj(bears)])
            .go();
        if !legal {
            t.g.destroy(bears, None);
        }
        t.resolve_all();
        t.g.recompute();
        let drawn = if legal {
            assert_eq!(t.g.obj(bears).controller, P1);
            3
        } else {
            0
        };
        assert_eq!(hands(&t), [before[0] - 1 + drawn, before[1]], "{legal}");
    }
}
