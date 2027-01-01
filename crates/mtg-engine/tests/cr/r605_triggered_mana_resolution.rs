//! CR 605.4a: a triggered mana ability resolves immediately after the mana ability that
//! triggered it — and it counts as having resolved this turn, like an ability that
//! resolves from the stack.

use crate::r506_common::{bf, custom_card, declare, go_to, to_combat};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::triggers::turn_keys;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_triggered_mana_ability_resolves_immediately_and_is_counted() {
    cr!("605.4a");
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    let aura = t.battlefield(P0, "Wild Growth");
    assert!(t.g.attach(aura, Entity::Object(forest)));
    t.g.recompute();
    // "Whenever enchanted land is tapped for mana, its controller adds an additional {G}."
    let uid = t.g.obj(aura).chars.abilities[1].uid;
    t.activate(P0, forest, 0, &[]).unwrap();
    assert_eq!(t.g.players[0].mana_pool.count(ManaType::G), 2);
    assert_eq!(t.stack_len(), 0);
    assert_eq!(
        t.g.obj(aura)
            .triggers_this_turn
            .get(&(uid | turn_keys::RESOLVED)),
        Some(&1)
    );
}

/// "Until end of turn, you don't lose this mana as steps and phases end" says how long the mana
/// lasts: an ability that triggers as a land is tapped for mana and adds such mana is a mana
/// ability like any other, one that triggers as a creature attacks isn't. (No card has the first;
/// Qo'noS Quartermaster has the second.)
#[test]
fn a_triggered_ability_that_adds_lasting_mana_is_a_mana_ability() {
    cr!("605.1b", "605.4a", "500.5");
    const LASTING: &str = "Until end of turn, you don't lose this mana as steps and phases end.";
    for (when, on_the_stack) in [
        (
            "Whenever you tap a land for mana, add an additional {G}.",
            false,
        ),
        ("Whenever a creature you control attacks, add {G}.", true),
    ] {
        let mut t = TestGame::new(2);
        let text = format!("{when} {LASTING}");
        bf(
            &mut t,
            P0,
            custom_card("Test Growth", "Enchantment", None, &text),
        );
        let bears = t.battlefield(P0, "Grizzly Bears");
        let forest = t.battlefield(P0, "Forest");
        let green = |t: &TestGame| t.g.players[0].mana_pool.count(ManaType::G);
        if on_the_stack {
            to_combat(&mut t, P0);
            declare(&mut t, &[(bears, Entity::Player(P1))]);
            go_to(&mut t, Step::DeclareAttackers);
            t.settle();
            assert_eq!((t.stack_len(), green(&t)), (1, 0));
            t.resolve_all();
            assert_eq!(green(&t), 1);
        } else {
            t.activate(P0, forest, 0, &[]).unwrap();
            assert_eq!((t.stack_len(), green(&t)), (0, 2));
        }
        // The land's own mana is gone with the phase.
        t.advance_to(P0, Step::End);
        assert_eq!(green(&t), 1, "{when}");
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(green(&t), 0, "{when}");
    }
}
