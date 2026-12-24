//! Loops of prevention effects with the limited range of influence option.

use crate::r614_audit_common::{cast_resolve, supported};
use mtg_engine::game::{GameConfig, GameResult};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn game(n: usize, p1_planeswalker: bool) -> TestGame {
    supported("Comeuppance");
    let mut t = TestGame::with_config(
        n,
        GameConfig {
            range_of_influence: Some(1),
            ..Default::default()
        },
    );
    t.set_step(P0, Step::PrecombatMain);
    let mut targets = vec![Entity::Player(P1)];
    if p1_planeswalker {
        let jace = t.battlefield(P1, "Jace Beleren");
        t.g.obj_mut(jace).counters.insert("loyalty".into(), 5);
        targets.push(Entity::Object(jace));
        cast_resolve(&mut t, P1, "Comeuppance", &[]);
    }
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    if p1_planeswalker {
        t.answer(P1, DecisionKind::Replacement, Answer::Index(0));
        t.answer(P1, DecisionKind::Replacement, Answer::Index(1));
    }
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Forked Bolt");
    t.cast(P0, bolt).targets(&targets).go();
    t.resolve_all();
    t.settle();
    t
}

#[test]
fn loop_with_limited_range() {
    cr!("104.4f", "733.4");
    interp!("prevention-followup-loops");
    for walker in [false, true] {
        let t = game(6, walker);
        let left: Vec<bool> = t.g.players.iter().map(|p| !p.in_game()).collect();
        assert_eq!(t.g.result, None);
        assert_eq!(left, [true, true, true, false, false, true]);
        let t = game(5, walker);
        assert_eq!(t.g.result, Some(GameResult::Win(vec![PlayerId(3)])));
    }
}
