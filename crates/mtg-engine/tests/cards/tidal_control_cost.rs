//! Tidal Control: "Pay 2 life or {2}: Counter target red or green spell. Any player may
//! activate this ability." The cost is either payment, chosen as it's paid (the compiler
//! once read it as "Pay 2 life" alone, then as unsupported).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn pays_life_when_it_cant_pay_mana() {
    cr!("118.3", "601.2h", "602.2b");
    let mut t = TestGame::new(2);
    let tc = t.battlefield(P0, "Tidal Control");
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.cast(P1, bolt).target(P0).go();
    let spell = t.g.stack.last().copied().expect("the bolt");
    t.activate(P0, tc, 0, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
}

#[test]
fn may_pay_mana_instead() {
    cr!("601.2h", "602.2b");
    let mut t = TestGame::new(2);
    let tc = t.battlefield(P0, "Tidal Control");
    t.lands(P0, "Island", 2);
    t.lands(P1, "Mountain", 1);
    let bolt = t.hand(P1, "Lightning Bolt");
    t.cast(P1, bolt).target(P0).go();
    let spell = t.g.stack.last().copied().expect("the bolt");
    // The second option: {2}.
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.activate(P0, tc, 0, &[Entity::Object(spell)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
}
