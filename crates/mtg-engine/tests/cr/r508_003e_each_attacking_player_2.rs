//! Who attacked, with shared team turns (CR 508.3e, 805.10): Curse of Chaos, Curse of Inertia,
//! Ellie, Trouble in Pairs, Struggle for Project Purity.

use crate::r506_common::*;
use crate::r601_audit_common::supported;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn thg() -> TestGame {
    TestGame::with_config(4, GameConfig::two_headed_giant(vec![0, 0, 1, 1]))
}

/// P0's creatures attack `first`, P1's `second`; returns how many abilities triggered.
fn attack(t: &mut TestGame, first: &[Entity], second: &[Entity]) -> usize {
    let mut v = vec![];
    for (p, targets) in [(P0, first), (P1, second)] {
        for e in targets {
            v.push((t.battlefield(p, "Raging Goblin"), *e));
        }
    }
    t.set_step(P0, Step::BeginningOfCombat);
    declare(t, &v);
    go_to(t, Step::DeclareAttackers);
    t.settle();
    t.stack_len()
}

fn hand(t: &TestGame, p: PlayerId) -> usize {
    t.g.player(p).hand.len()
}

const E2: Entity = Entity::Player(P2);
const E3: Entity = Entity::Player(P3);

#[test]
fn curse_of_chaos_and_curse_of_inertia() {
    cr!("508.3e", "805.10");
    // "Whenever a player attacks enchanted player with one or more creatures, that attacking
    // player may discard a card. If the player does, they draw a card."
    supported("Curse of Chaos");
    supported("Curse of Inertia");
    let run = |first: &[Entity], second: &[Entity]| {
        let mut t = thg();
        let curse = t.battlefield(P3, "Curse of Chaos");
        t.g.attach(curse, E2);
        for p in [P0, P1, P2, P3] {
            t.hand(p, "Grizzly Bears");
        }
        for p in [P0, P1] {
            for _ in 0..3 {
                t.answer_yes(p, true);
            }
        }
        let n = attack(&mut t, first, second);
        t.resolve_all();
        let discarded: Vec<PlayerId> = [P0, P1, P2, P3]
            .into_iter()
            .filter(|p| t.in_graveyard(*p, "Grizzly Bears"))
            .collect();
        (n, discarded)
    };
    assert_eq!(run(&[E2, E2], &[E3]), (1, vec![P0]));
    assert_eq!(run(&[E3], &[E2, E2]), (1, vec![P1]));
    assert_eq!(run(&[E2], &[E2, E2]), (2, vec![P0, P1]));
    assert_eq!(run(&[E3], &[E3]), (0, vec![]));

    let mut t = thg();
    let curse = t.battlefield(P3, "Curse of Inertia");
    t.g.attach(curse, E2);
    let land = t.battlefield(P3, "Forest");
    t.answer_targets(P1, &[Entity::Object(land)]);
    t.answer_yes(P1, true);
    assert_eq!(attack(&mut t, &[E3], &[E2]), 1);
    t.resolve_all();
    let asked: Vec<PlayerId> = t
        .asked()
        .iter()
        .filter(|(_, d)| {
            matches!(
                d,
                mtg_engine::decision::Decision::ChooseTargets { .. }
                    | mtg_engine::decision::Decision::YesNo { .. }
            )
        })
        .map(|(p, _)| *p)
        .collect();
    assert!(asked.iter().all(|p| *p == P1), "{asked:?}");
}

#[test]
fn ellie_and_trouble_in_pairs() {
    cr!("508.3e", "805.10");
    // "Whenever a player attacks one of your opponents, that attacking player creates a
    // tapped ... token ... that's attacking that opponent."
    supported("Ellie, Brick Master");
    let run = |first: &[Entity], second: &[Entity]| {
        let mut t = thg();
        t.battlefield(P0, "Ellie, Brick Master");
        let n = attack(&mut t, first, second);
        t.resolve_all();
        let mut tokens: Vec<(PlayerId, Option<Entity>)> = attacking(&t)
            .into_iter()
            .filter(|(o, _)| t.obj(*o).chars.name == "Cordyceps Infected")
            .map(|(o, e)| (t.obj(o).controller, e))
            .collect();
        tokens.sort_by_key(|(p, e)| (*p, format!("{e:?}")));
        (n, tokens)
    };
    assert_eq!(run(&[E2, E2], &[]), (1, vec![(P0, Some(E2))]));
    assert_eq!(run(&[], &[E3, E3]), (1, vec![(P1, Some(E3))]));
    assert_eq!(
        run(&[E2, E3], &[E3]),
        (3, vec![(P0, Some(E2)), (P0, Some(E3)), (P1, Some(E3))])
    );

    // "Whenever an opponent attacks you with two or more creatures, ... you draw a card."
    supported("Trouble in Pairs");
    let run = |first: &[Entity], second: &[Entity]| {
        let mut t = thg();
        t.battlefield(P2, "Trouble in Pairs");
        t.library_top(P2, "Forest");
        t.library_top(P2, "Forest");
        let n = attack(&mut t, first, second);
        let before = hand(&t, P2);
        t.resolve_all();
        (n, hand(&t, P2) - before)
    };
    assert_eq!(run(&[E2], &[E2]), (0, 0));
    assert_eq!(run(&[E2], &[E2, E2]), (1, 1));
    assert_eq!(run(&[E2, E2], &[E2, E2]), (2, 2));
    assert_eq!(run(&[E3, E3], &[E3]), (0, 0));
}

#[test]
fn struggle_for_project_purity() {
    cr!("508.3e", "805.10");
    // "Enclave — Whenever a player attacks you with one or more creatures, that player gets
    // twice that many rad counters."
    supported("Struggle for Project Purity");
    let run = |first: &[Entity], second: &[Entity]| {
        let mut t = thg();
        t.answer(P2, DecisionKind::Option, Answer::Index(1));
        t.enter(P2, "Struggle for Project Purity");
        let n = attack(&mut t, first, second);
        t.resolve_all();
        let rads = [P0, P1, P2, P3].map(|p| {
            t.g.player(p)
                .counters
                .get("rad")
                .copied()
                .unwrap_or_default()
        });
        (n, rads)
    };
    assert_eq!(run(&[E2], &[E3]), (1, [2, 0, 0, 0]));
    assert_eq!(run(&[E3], &[E2, E2]), (1, [0, 4, 0, 0]));
    assert_eq!(run(&[E2], &[E2, E2]), (2, [2, 4, 0, 0]));
}
