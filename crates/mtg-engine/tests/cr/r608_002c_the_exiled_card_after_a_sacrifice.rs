//! CR 608.2c: a spell or ability's instructions are followed in the order written, and the rules
//! of English say what each refers to: "the exiled card" is the card an instruction exiled, even
//! after another instruction had a player sacrifice something.

use mtg_engine::decision::{Action, Answer};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn reno_and_rude_let_you_play_the_card_exiled_before_the_sacrifice() {
    // "Whenever Reno and Rude deals combat damage to a player, exile the top card of that
    // player's library. Then you may sacrifice another creature or artifact. If you do, you may
    // play the exiled card this turn, and mana of any type can be spent to cast it."
    cr!("608.2c", "118.14");
    for sacrifice in [true, false] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let reno = t.battlefield(P0, "Reno and Rude");
        let ring = t.battlefield(P0, "Sol Ring");
        let shock = t.library_top(P1, "Shock");
        t.g.deal_damage(reno, Entity::Player(P1), 3, true);
        t.settle();
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(sacrifice));
        t.resolve();
        assert_eq!(t.zone(ring) == Zone::Graveyard(P0), sacrifice);
        let shock = t.g.current(shock);
        assert_eq!(t.zone(shock), Zone::Exile);
        t.lands(P0, "Forest", 1);
        t.g.turn.priority = Some(P0);
        let castable =
            t.g.legal_actions(P0)
                .iter()
                .any(|a| matches!(a, Action::Cast { card, .. } if *card == shock));
        assert_eq!(castable, sacrifice, "with a Forest's mana");
        if sacrifice {
            t.cast(P0, shock).target(P1).go();
            t.resolve();
            assert_eq!(t.life(P1), 20 - 3 - 2);
        }
    }
}
