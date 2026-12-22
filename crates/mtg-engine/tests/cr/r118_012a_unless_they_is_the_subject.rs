//! CR 118.12a: "[Do something] unless [a player does something else]" means "[A player may
//! do something else]. If [that player doesn't], [do something]." In "that source's
//! controller loses 2 life unless they pay {1}" (Elesh Norn), "they" is the clause's subject,
//! the source's controller, who is offered the payment. (Found by the review of
//! forge-compare-2: the trigger condition names two events, so it has no single player, and
//! "they" was read as that missing player: no one was offered the payment and the source's
//! controller always lost 2 life.)

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn elesh_norn_the_sources_controller_may_pay_1() {
    cr!("118.12a", "608.2c");
    ruling!(
        "Elesh Norn // The Argent Etchings",
        "Each of those abilities will cause that opponent to lose 2 life unless they pay {1}."
    );
    for (to_creature, pays) in [(false, true), (false, false), (true, true), (true, false)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Elesh Norn // The Argent Etchings");
        let giant = t.battlefield(P0, "Hill Giant");
        t.set_step(P1, Step::PrecombatMain);
        let lands = t.lands(P1, "Mountain", 2);
        let shock = t.hand(P1, "Shock");
        t.answer_yes(P1, pays);
        let target = if to_creature {
            Entity::Object(giant)
        } else {
            Entity::Player(P0)
        };
        t.cast(P1, shock).target(target).go();
        t.resolve_all();
        let case = format!("damage to a creature: {to_creature}, pays: {pays}");
        assert_eq!(t.life(P0), if to_creature { 20 } else { 18 }, "{case}");
        // The source's controller chose whether to pay {1} (with the other Mountain).
        assert_eq!(t.life(P1), if pays { 20 } else { 18 }, "{case}");
        assert_eq!(
            lands.iter().filter(|l| t.obj_now(**l).tapped).count(),
            if pays { 2 } else { 1 },
            "{case}"
        );
    }
}
