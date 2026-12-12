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

#[test]
fn a_merfolk_untapped_since_it_paid_is_still_destroyed() {
    cr!("602.2b");
    let mut t = TestGame::new(2);
    let wm = t.battlefield(P0, "Vodalian War Machine");
    let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
    t.answer_choose(P0, &[Entity::Object(m)]);
    t.activate(P0, wm, 1, &[]).unwrap();
    t.resolve_all();
    // "tapped this turn": it was, though it's untapped now.
    t.g.untap(m);
    assert!(!t.obj_now(m).tapped);
    t.g.destroy(wm, None);
    t.resolve_all();
    assert!(!t.on_battlefield(m));
}

#[test]
fn a_merfolk_that_left_and_returned_is_a_new_object() {
    cr!("400.7", "602.2b");
    let mut t = TestGame::new(2);
    let wm = t.battlefield(P0, "Vodalian War Machine");
    let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
    t.answer_choose(P0, &[Entity::Object(m)]);
    t.activate(P0, wm, 1, &[]).unwrap();
    t.resolve_all();
    // "Exile target creature you control, then return that card to the battlefield under
    // your control."
    t.lands(P0, "Plains", 1);
    let blink = t.hand(P0, "Cloudshift");
    t.cast(P0, blink).target(m).go();
    t.resolve_all();
    let back = t.g.current(m);
    assert!(back != m && t.on_battlefield(m));
    // Tapped again this turn, but not to pay for the War Machine's abilities.
    t.g.tap(back);
    t.g.destroy(wm, None);
    t.resolve_all();
    assert!(t.on_battlefield(m));
}

#[test]
fn merfolk_tapped_for_an_earlier_war_machine_object_survive() {
    cr!("400.7", "602.2b");
    let mut t = TestGame::new(2);
    let wm = t.battlefield(P0, "Vodalian War Machine");
    let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
    t.answer_choose(P0, &[Entity::Object(m)]);
    t.activate(P0, wm, 1, &[]).unwrap();
    t.resolve_all();
    // The War Machine leaves and returns: a new object, whose abilities nothing paid for.
    t.lands(P0, "Plains", 1);
    let blink = t.hand(P0, "Cloudshift");
    t.cast(P0, blink).target(wm).go();
    t.resolve_all();
    let wm2 = t.g.current(wm);
    assert!(wm2 != wm && t.on_battlefield(wm));
    t.g.destroy(wm2, None);
    t.resolve_all();
    assert!(!t.on_battlefield(wm));
    assert!(t.on_battlefield(m));
}
