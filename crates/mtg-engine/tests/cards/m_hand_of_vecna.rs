//! Hand of Vecna (formerly hand-written; compiled by `src/oracle/patterns/either_subject.rs`).

use mtg_engine::card::{card, CardDef};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn vecna(t: &mut TestGame) -> ObjectId {
    let mut chars = card("Grizzly Bears").faces[0].chars.clone();
    chars.name = "Vecna".into();
    t.custom(P0, CardDef::custom(chars), Zone::Battlefield)
}

#[test]
fn equipped_creature_gets_the_bonus() {
    cr!("603.2", "611.2d");
    ruling!(
        "Hand of Vecna",
        "uses the number of cards in your hand as it resolves"
    );
    let mut t = TestGame::new(2);
    let hand = t.battlefield(P0, "Hand of Vecna");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(hand, Entity::Object(bear));
    for _ in 0..3 {
        t.hand(P0, "Island");
    }
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    // A fourth card in hand before it resolves counts ...
    t.hand(P0, "Island");
    t.resolve_all();
    assert_eq!(t.pt(bear), (6, 6));
    // ... and a fifth afterwards doesn't.
    t.hand(P0, "Island");
    assert_eq!(t.pt(bear), (6, 6));
}

#[test]
fn may_choose_a_creature_named_vecna_instead() {
    cr!("603.2");
    ruling!(
        "Hand of Vecna",
        "you choose which creature to apply the bonus to"
    );
    let mut t = TestGame::new(2);
    let hand = t.battlefield(P0, "Hand of Vecna");
    let bear = t.battlefield(P0, "Grizzly Bears");
    t.g.attach(hand, Entity::Object(bear));
    let v = vecna(&mut t);
    t.hand(P0, "Island");
    t.hand(P0, "Island");
    t.answer_choose(P0, &[Entity::Object(v)]);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.pt(v), (4, 4));
    assert_eq!(t.pt(bear), (2, 2));
}

#[test]
fn unattached_it_can_still_pump_vecna() {
    // Attached to nothing, it has no equipped creature: only Vecna can get the bonus.
    cr!("301.5a", "603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Hand of Vecna");
    let bear = t.battlefield(P0, "Grizzly Bears");
    let v = vecna(&mut t);
    t.hand(P0, "Island");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!(t.pt(v), (3, 3));
    assert_eq!(t.pt(bear), (2, 2));
}

/// The index among the activated abilities of the equip ability that costs life.
fn life_equip_index(t: &TestGame, id: ObjectId) -> usize {
    t.g.obj(id)
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            mtg_engine::ability::AbilityKind::Activated(act) => Some(act),
            _ => None,
        })
        .position(|act| {
            act.cost
                .parts
                .iter()
                .any(|p| matches!(p, mtg_engine::ability::CostPart::PayLife(_)))
        })
        .expect("the equip ability that costs life")
}

#[test]
fn equip_costs_a_life_for_each_card_in_hand() {
    // "Equip—Pay 1 life for each card in your hand.": the amount is the number of cards
    // in hand as the cost is paid (the compiler once read it as "Pay 1 life").
    cr!("601.2f", "602.2b", "702.6a");
    let mut t = TestGame::new(2);
    let hand = t.battlefield(P0, "Hand of Vecna");
    let bear = t.battlefield(P0, "Grizzly Bears");
    for _ in 0..3 {
        t.hand(P0, "Island");
    }
    let equip = life_equip_index(&t, hand);
    t.activate(P0, hand, equip, &[Entity::Object(bear)])
        .unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 17);
    assert_eq!(t.obj_now(hand).attached_to, Some(Entity::Object(bear)));
}
