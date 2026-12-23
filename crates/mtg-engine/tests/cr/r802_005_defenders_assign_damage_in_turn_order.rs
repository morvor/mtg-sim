//! CR 802.5: "Combat damage is assigned in APNAP order." With several defending players, all
//! that one of them assigns (an attacker's damage too, with banding, CR 702.22j) comes before
//! what the next one does.

use mtg_engine::decision::Decision;
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Two defending players: P1's Palace Guard blocks two Hill Giants, and P2's Benalish
/// Hero (banding) and Grizzly Bears block Craw Wurm. P1 assigns the Guard's damage before P2
/// assigns the Wurm's (CR 703.4k: "each player in APNAP order announces"; 101.4, 802.5).
#[test]
fn defending_players_assign_combat_damage_in_turn_order() {
    cr!("703.4k", "802.5", "101.4");
    let p2 = PlayerId(2);
    let mut t = TestGame::with_config(
        3,
        GameConfig {
            attack_multiple_players: true,
            ..Default::default()
        },
    );
    let g1 = t.battlefield(P0, "Hill Giant");
    let g2 = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let guard = t.battlefield(P1, "Palace Guard");
    let hero = t.battlefield(p2, "Benalish Hero");
    let bears = t.battlefield(p2, "Grizzly Bears");
    let blocks = [
        (P1, vec![(guard, g1), (guard, g2)]),
        (p2, vec![(hero, wurm), (bears, wurm)]),
    ];
    for (p, b) in blocks {
        t.answer(p, DecisionKind::Blockers, Answer::Blockers(b));
    }
    let attack = [
        (g1, Entity::Player(P1)),
        (g2, Entity::Player(P1)),
        (wurm, Entity::Player(p2)),
    ];
    t.attack(&attack, &[]);
    let order: Vec<PlayerId> = t
        .asked()
        .into_iter()
        .filter(|(_, d)| matches!(d, Decision::AssignCombatDamage { .. }))
        .map(|(p, _)| p)
        .collect();
    assert_eq!(order, [P1, p2]);
}
