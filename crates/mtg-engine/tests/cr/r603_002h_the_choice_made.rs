//! CR 603.2h: "[Trigger condition], [effect]. Do this only once each turn." The ability
//! triggers only if its source's controller hasn't yet taken the indicated action that turn.
//! Choosing to do what "you may" offers, or paying for it, is taking the action, whatever the
//! instructions after it achieve ("Once you choose to create a token copy ...", Ondu
//! Spiritdancer's ruling): counters equal to 0, or a condition that doesn't hold, don't make
//! it untaken.

use crate::r614_audit_common::*;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Tokens `p` controls with this subtype.
fn tokens(t: &TestGame, p: PlayerId, subtype: &str) -> usize {
    t.g.battlefield
        .iter()
        .map(|o| t.obj_now(*o))
        .filter(|o| o.is_token() && o.controller == p && o.chars.has_subtype(subtype))
        .count()
}

#[test]
fn amzu_makes_one_insect_a_turn_though_it_gets_no_counters() {
    cr!("603.2h", "608.2c");
    ruling!(
        "Amzu, Swarm's Hunger",
        "If multiple cards leave your graveyard at the same time, Amzu, Swarm's Hunger's ability will trigger only once."
    );
    ruling!(
        "Ondu Spiritdancer",
        "Once you choose to create a token copy of an enchantment"
    );
    supported("Amzu, Swarm's Hunger");
    // "... you may create a 1/1 black and green Insect creature token, then put a number of
    // +1/+1 counters on it equal to the greatest mana value among those cards. Do this only
    // once each turn." Three Ornithopters (mana value 0) leave one by one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Amzu, Swarm's Hunger");
    for first_accepted in [false, true, true] {
        let card = t.graveyard(P0, "Ornithopter");
        t.answer_yes(P0, first_accepted);
        t.g.move_object(card, Zone::Exile, MoveCause::Effect, Some(P0));
        t.resolve_all();
        // Declining isn't taking the action: the next card leaving triggers it.
        let expected = usize::from(first_accepted);
        assert_eq!(tokens(&t, P0, "Insect"), expected, "{}", t.dump_log());
    }
}

#[test]
fn graha_tia_makes_one_hero_a_turn_for_spells_with_mana_value_0() {
    cr!("603.2h", "608.2c", "118.5");
    ruling!(
        "G'raha Tia, Scion Reborn",
        "Alternative costs, additional costs, and cost reductions don't change a spell's mana value."
    );
    supported("G'raha Tia, Scion Reborn");
    // "... you may pay X life, where X is that spell's mana value. If you do, create a 1/1
    // colorless Hero creature token and put X +1/+1 counters on it. Do this only once each
    // turn." Lotus Petal's mana value is 0: P0 pays 0 life and the Hero gets no counters.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "G'raha Tia, Scion Reborn");
    t.set_step(P0, Step::PrecombatMain);
    for _ in 0..3 {
        t.answer_yes(P0, true);
        let petal = t.hand(P0, "Lotus Petal");
        t.cast(P0, petal).go();
        t.resolve_all();
    }
    assert_eq!(tokens(&t, P0, "Hero"), 1, "{}", t.dump_log());
    assert_eq!(t.life(P0), 20);
}

#[test]
fn lucy_maclean_acts_once_a_turn_though_no_opponent_created_a_token() {
    cr!("603.2h", "608.2c");
    ruling!(
        "Ondu Spiritdancer",
        "Once you choose to create a token copy of an enchantment"
    );
    supported("Lucy MacLean, Positively Armed");
    supported("Raise the Alarm");
    // "Whenever a token enters, you may have target player other than its controller create a
    // token that's a copy of it, then you draw a card if an opponent created a token this
    // way. Do this only once each turn." P1's two Soldiers enter: both abilities trigger
    // and target P0, who gets a copy of the first and draws nothing. The second one does
    // nothing as it resolves, and P0's own Soldier doesn't trigger it.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lucy MacLean, Positively Armed");
    t.set_step(P1, Step::PrecombatMain);
    for _ in 0..6 {
        t.answer_yes(P0, true);
    }
    cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
    assert_eq!(tokens(&t, P1, "Soldier"), 2, "{}", t.dump_log());
    assert_eq!(tokens(&t, P0, "Soldier"), 1, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 0);
    cast_resolve(&mut t, P1, "Raise the Alarm", &[]);
    assert_eq!(tokens(&t, P1, "Soldier"), 4, "{}", t.dump_log());
    assert_eq!(tokens(&t, P0, "Soldier"), 1, "{}", t.dump_log());
    // With P0's own tokens the target is P1: an opponent created a token, so P0 draws.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lucy MacLean, Positively Armed");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    t.set_step(P0, Step::PrecombatMain);
    for _ in 0..6 {
        t.answer_yes(P0, true);
    }
    cast_resolve(&mut t, P0, "Raise the Alarm", &[]);
    assert_eq!(tokens(&t, P1, "Soldier"), 1, "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 1, "{}", t.dump_log());
}
