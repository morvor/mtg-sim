//! CR 611.2f, 601.2f: "The next spell you cast this turn costs {1} less to cast." A card is
//! judged with that reduction before it's cast, but with it once: a spell that costs {2} more
//! than the player can pay isn't among the legal actions.

use mtg_engine::cr;
use mtg_engine::decision::Action;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;

/// Whether P0 could cast `card` now with one, two and three blue mana.
fn castable_for(t: &TestGame, card: ObjectId) -> [bool; 3] {
    [1, 2, 3].map(|n| {
        let mut g = t.g.clone();
        g.player_mut(P0).mana_pool.add_type(ManaType::U, n);
        g.turn.priority = Some(P0);
        g.recompute();
        g.legal_actions(P0)
            .iter()
            .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
    })
}

#[test]
fn the_next_spells_reduction_counts_once_before_its_cast() {
    cr!("601.2f", "611.2f");
    let mut t = TestGame::new(2);
    // "Whenever this creature attacks, the next spell you cast this turn costs {1} less to cast."
    let b = t.battlefield(P0, "Hardened Berserker");
    let d = t.hand(P0, "Divination");
    assert_eq!(castable_for(&t, d), [false, false, true]);
    t.attack(&[(b, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(castable_for(&t, d), [false, true, true]);
    // The next spell only.
    let m = t.hand(P0, "Memnite");
    t.cast(P0, m).go();
    t.resolve_all();
    assert_eq!(castable_for(&t, d), [false, false, true]);
}
