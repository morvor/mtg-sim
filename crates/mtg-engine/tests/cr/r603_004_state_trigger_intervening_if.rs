//! CR 603.4 with 603.8: a state trigger with an intervening "if" clause triggers only if that
//! condition is true as the game state matches its trigger condition. The Urza's block
//! enchantments ("When an opponent has 10 or less life, if this permanent is an enchantment,
//! it becomes a 3/2 Jackal creature.") trigger once; after the ability has made the permanent
//! a creature it's no longer an enchantment, so the ability doesn't trigger again while the
//! game state still matches. Found by nversion-settle-3's differential harness (the engine
//! checked the clause only on resolution, so the ability triggered again each time it left
//! the stack, and was removed on resolution, forever).

use crate::r603_audit_common::*;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Puts `name` on P0's battlefield, makes its trigger condition true with `setup`, and
/// checks that it triggers once, becomes a creature (not an enchantment) and doesn't
/// trigger again while the condition still holds.
fn becomes_a_creature_once(
    name: &str,
    pt: (i32, i32),
    setup: impl Fn(&mut TestGame),
) -> (TestGame, ObjectId) {
    supported(name);
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, name);
    setup(&mut t);
    t.settle();
    assert_eq!(triggers_of(&t, name), 1, "{name}: {}", t.dump_log());
    t.resolve();
    let o = t.obj_now(id);
    assert!(
        o.is(CardType::Creature) && !o.is(CardType::Enchantment),
        "{name}"
    );
    assert_eq!(t.pt(id), pt, "{name}");
    // The condition still holds, but the permanent isn't an enchantment: the ability
    // doesn't trigger (603.4).
    t.settle();
    assert_eq!(t.stack_len(), 0, "{name}: {}", t.dump_log());
    (t, id)
}

#[test]
fn a_state_trigger_doesnt_trigger_while_its_intervening_if_is_false() {
    cr!("603.4", "603.8");
    ruling!(
        "Lurking Jackals",
        "Once it becomes a creature, it is no longer an enchantment."
    );
    ruling!(
        "Lurking Jackals",
        "Once it becomes a creature, it will not change back into an enchantment if your opponent's life total goes back above 10."
    );
    ruling!(
        "Hidden Predators",
        "When it turns into a creature, it is no longer an enchantment."
    );
    ruling!(
        "Veiled Crocodile",
        "When it turns into a creature, it is no longer an enchantment."
    );
    ruling!(
        "Opal Avenger",
        "When it turns into a creature, it is no longer an enchantment."
    );
    // "When an opponent has 10 or less life, if this permanent is an enchantment, it becomes
    // a 3/2 Jackal creature."
    let (mut t, jackals) =
        becomes_a_creature_once("Lurking Jackals", (3, 2), |t| t.g.players[1].life = 10);
    // The opponent's life total goes back above 10: it stays a creature (the effect has no
    // duration), and it isn't an enchantment again.
    t.g.players[1].life = 20;
    t.settle();
    let o = t.obj_now(jackals);
    assert!(o.is(CardType::Creature) && !o.is(CardType::Enchantment));
    assert_eq!(t.pt(jackals), (3, 2));
    // "When an opponent controls a creature with power 4 or greater, ..." (Craw Wurm, 6/4).
    becomes_a_creature_once("Hidden Predators", (4, 4), |t| {
        t.battlefield(P1, "Craw Wurm");
    });
    // "When a player has no cards in hand, ..." (both hands are empty).
    becomes_a_creature_once("Veiled Crocodile", (4, 4), |_| {});
    // "When you have 10 or less life, ..."
    becomes_a_creature_once("Opal Avenger", (3, 5), |t| t.g.players[0].life = 10);
}
