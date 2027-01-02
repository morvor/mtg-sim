//! Effects that name no player and no object ("No more than one creature can attack each
//! combat.", "Damage can't be prevented.") affect, like any other, only players and objects
//! within the range of influence of the player whose effect it is (CR 801.10).

use super::r603_audit_common::supported;
use mtg_engine::combat::{
    attack_declaration_legal, attack_options, block_declaration_legal, block_options,
};
use mtg_engine::game::GameConfig;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Four players, each of whom can affect only those next to them: P2 is out of P0's range.
fn range_of_one_seat() -> TestGame {
    TestGame::with_config(
        4,
        GameConfig {
            range_of_influence: Some(1),
            ..GameConfig::free_for_all()
        },
    )
}

/// The players to the left and right of `p`.
fn next_to(p: PlayerId) -> [PlayerId; 2] {
    [1, 3].map(|i| PlayerId((p.0 + i) % 4))
}

#[test]
fn a_limit_on_attackers_limits_the_creatures_in_range() {
    cr!("801.10", "801.2d", "508.1c");
    supported("Silent Arbiter");
    for p in [P0, P1, P2, P3] {
        let mut t = range_of_one_seat();
        t.battlefield(P0, "Silent Arbiter");
        let bears = [(); 2].map(|_| t.battlefield(p, "Grizzly Bears"));
        t.set_step(p, Step::BeginningOfCombat);
        t.g.recompute();
        let options = attack_options(&t.g);
        let of = |n: usize| {
            let at = next_to(p).map(Entity::Player);
            let decl: Vec<_> = bears.into_iter().zip(at).take(n).collect();
            attack_declaration_legal(&t.g, &options, &decl)
        };
        assert!(of(1), "{p}");
        assert_eq!(of(2), p == P2, "{p}");
    }
}

#[test]
fn a_limit_on_blockers_limits_the_creatures_in_range() {
    cr!("801.10", "801.2d", "509.1b");
    for p in [P1, P2, P3] {
        let mut t = range_of_one_seat();
        t.battlefield(P0, "Silent Arbiter");
        let bears = [(); 2].map(|_| t.battlefield(p, "Grizzly Bears"));
        // (One creature attacks, which the Arbiter allows.)
        let by = next_to(p)[0];
        let giant = t.battlefield(by, "Hill Giant");
        t.set_step(by, Step::BeginningOfCombat);
        let attack = vec![(giant, Entity::Player(p))];
        t.answer(by, DecisionKind::Attackers, Answer::Attackers(attack));
        t.advance_to(by, Step::DeclareAttackers);
        let options = block_options(&t.g, &[p]);
        let of = |n: usize| {
            let decl: Vec<_> = bears.into_iter().take(n).map(|b| (b, giant)).collect();
            block_declaration_legal(&t.g, &options, &decl)
        };
        assert!(of(1), "{p}");
        assert_eq!(of(2), p == P2, "{p}");
    }
}

/// Damage that an effect of P0's says can't be prevented is damage from a source in P0's range
/// to a recipient in it.
#[test]
fn unpreventable_damage_is_between_a_source_and_a_recipient_in_range() {
    cr!("801.10", "801.13b", "615.12");
    interp!("unpreventable-damage-within-range");
    for name in ["Leyline of Punishment", "Samite Healer"] {
        supported(name);
    }
    for (by, to, prevented) in [
        (P0, P1, false),
        (P1, P0, false),
        (P3, P0, false),
        // The recipient is out of range, or the source.
        (P3, P2, true),
        (P2, P1, true),
    ] {
        let mut t = range_of_one_seat();
        t.battlefield(P0, "Leyline of Punishment");
        let healer = t.battlefield(to, "Samite Healer");
        t.lands(by, "Mountain", 1);
        let bolt = t.hand(by, "Lightning Bolt");
        t.set_step(by, Step::PrecombatMain);
        // "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
        t.activate(to, healer, 0, &[Entity::Player(to)]).unwrap();
        t.resolve_all();
        t.cast(by, bolt).target(to).go();
        t.resolve_all();
        let dealt = if prevented { 2 } else { 3 };
        assert_eq!(t.life(to), 20 - dealt, "{by} to {to}");
    }
}
