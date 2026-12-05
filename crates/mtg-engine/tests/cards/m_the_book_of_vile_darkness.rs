//! The Book of Vile Darkness (formerly hand-written; compiled by
//! `src/oracle/patterns/token_abilities_of_exiled.rs` and `cost_parts.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn vecna_gets_the_triggered_abilities_of_the_exiled_cards() {
    cr!("111.1", "603.6a");
    ruling!(
        "The Book of Vile Darkness",
        "will gain the triggered ability printed on Hand of Vecna and the two triggered abilities"
    );
    ruling!(
        "The Book of Vile Darkness",
        "any enters-the-battlefield triggered abilities it gains"
    );
    interp!("cost-exiled-cards-include-the-source");
    let mut t = TestGame::new(2);
    let book = t.battlefield(P0, "The Book of Vile Darkness");
    t.battlefield(P0, "Eye of Vecna");
    t.battlefield(P0, "Hand of Vecna");
    t.library_top(P0, "Island");
    t.activate(P0, book, 0, &[]).unwrap();
    t.resolve_all();
    let vecna = t.named_on_battlefield("Vecna")[0];
    assert_eq!(t.pt(vecna), (8, 8));
    assert!(t.in_exile("Eye of Vecna") && t.in_exile("Hand of Vecna"));
    assert!(t.in_exile("The Book of Vile Darkness"));
    let triggered = t
        .obj(vecna)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, ability::AbilityKind::Triggered(_)))
        .count();
    // The Book's, the Eye's two and the Hand's.
    assert_eq!(triggered, 4);
    // The Eye's enters trigger: draw a card and lose 2 life.
    assert_eq!(t.life(P0), 18);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn vecna_has_the_books_own_triggered_ability_too() {
    cr!("400.7j", "603.4");
    interp!("cost-exiled-cards-include-the-source");
    // The cost exiled the Book with the Eye and the Hand: "the exiled cards" are all three,
    // so Vecna makes the Zombie at P0's end step (P0 lost 2 life to the Eye's enters
    // trigger this turn), though the Book itself is in exile.
    let mut t = TestGame::new(2);
    let book = t.battlefield(P0, "The Book of Vile Darkness");
    t.battlefield(P0, "Eye of Vecna");
    t.battlefield(P0, "Hand of Vecna");
    t.library_top(P0, "Island");
    t.activate(P0, book, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
    assert!(t.in_exile("The Book of Vile Darkness"));
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Zombie Token").len() + t.named_on_battlefield("Zombie").len(),
        1
    );
}

#[test]
fn needs_both_artifacts() {
    cr!("602.2b");
    let mut t = TestGame::new(2);
    let book = t.battlefield(P0, "The Book of Vile Darkness");
    t.battlefield(P0, "Eye of Vecna");
    assert!(t.activate(P0, book, 0, &[]).is_err());
}

#[test]
fn a_zombie_at_your_end_step_if_you_lost_two_life_this_turn() {
    cr!("603.4");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Book of Vile Darkness");
    t.set_step(P0, mtg_engine::turn::Step::PrecombatMain);
    t.g.lose_life(P0, 2);
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Zombie Token").len() + t.named_on_battlefield("Zombie").len(),
        1
    );
    // Next turn, losing only 1 life: no Zombie.
    t.advance_to(P1, mtg_engine::turn::Step::Upkeep);
    t.advance_to(P0, mtg_engine::turn::Step::PrecombatMain);
    t.g.lose_life(P0, 1);
    t.advance_to(P0, mtg_engine::turn::Step::End);
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Zombie Token").len() + t.named_on_battlefield("Zombie").len(),
        1
    );
}

#[test]
fn a_copy_of_vecna_has_the_gained_triggered_abilities_too() {
    cr!("707.2", "111.3", "603.6a");
    ruling!(
        "The Book of Vile Darkness",
        "the triggered abilities that Vecna gains are part of its copiable values"
    );
    // A token copy of Vecna has the abilities its definition gave it: the Eye's enters
    // trigger makes P0 draw and lose 2 life again (the legend rule then keeps one Vecna).
    let mut t = TestGame::new(2);
    let book = t.battlefield(P0, "The Book of Vile Darkness");
    t.battlefield(P0, "Eye of Vecna");
    t.battlefield(P0, "Hand of Vecna");
    t.lands(P0, "Island", 3);
    let cc = t.hand(P0, "Cackling Counterpart");
    for _ in 0..3 {
        t.library_top(P0, "Island");
    }
    t.activate(P0, book, 0, &[]).unwrap();
    t.resolve_all();
    let vecna = t.named_on_battlefield("Vecna")[0];
    assert_eq!(t.life(P0), 18);
    let hand = t.hand_size(P0);
    t.cast(P0, cc).target(vecna).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 16);
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(t.named_on_battlefield("Vecna").len(), 1);
}
