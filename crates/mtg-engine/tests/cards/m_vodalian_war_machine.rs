//! Vodalian War Machine (compiled: `Filter::TappedToPayForAbilitiesOf`).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn destroys_the_merfolk_tapped_to_pay_for_its_abilities() {
    cr!("602.2b");
    let mut t = TestGame::new(2);
    let wm = t.battlefield(P0, "Vodalian War Machine");
    let used = t.battlefield(P0, "Merfolk of the Pearl Trident");
    let idle = t.battlefield(P0, "Merfolk of the Pearl Trident");
    // "Tap an untapped Merfolk you control: This creature gets +2/+1 until end of turn."
    t.answer_choose(P0, &[Entity::Object(used)]);
    t.activate(P0, wm, 1, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(used).tapped);
    t.g.destroy(wm, None);
    t.resolve_all();
    assert!(!t.on_battlefield(used));
    assert!(t.on_battlefield(idle));
}

#[test]
fn merfolk_tapped_on_an_earlier_turn_or_otherwise_survive() {
    cr!("602.2b");
    let mut t = TestGame::new(2);
    let wm = t.battlefield(P0, "Vodalian War Machine");
    let earlier = t.battlefield(P0, "Merfolk of the Pearl Trident");
    let other = t.battlefield(P0, "Merfolk of the Pearl Trident");
    t.answer_choose(P0, &[Entity::Object(earlier)]);
    t.activate(P0, wm, 1, &[]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(earlier).tapped);
    // Next turn: the Merfolk tapped last turn doesn't count; one tapped by attacking
    // wasn't tapped to pay for its abilities.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.attack(&[(other, Entity::Player(P1))], &[]);
    assert!(t.obj_now(other).tapped);
    t.g.destroy(wm, None);
    t.resolve_all();
    assert!(t.on_battlefield(earlier));
    assert!(t.on_battlefield(other));
}

#[test]
fn tapping_a_merfolk_lets_it_attack_despite_defender() {
    cr!("702.3b", "602.2b");
    let mut t = TestGame::new(2);
    let wm = t.battlefield(P0, "Vodalian War Machine");
    let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
    let m2 = t.battlefield(P0, "Merfolk of the Pearl Trident");
    t.answer_choose(P0, &[Entity::Object(m)]);
    t.activate(P0, wm, 0, &[]).unwrap();
    t.resolve_all();
    // (It's 0/4: +2/+1 so that its attack shows.)
    t.answer_choose(P0, &[Entity::Object(m2)]);
    t.activate(P0, wm, 1, &[]).unwrap();
    t.resolve_all();
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(wm, Entity::Player(P1))], &[]);
    assert_eq!(t.life(P1), 18);
}
