//! Work item forge-compare-1 (the static comparison with Forge's card scripts): the cases
//! where the comparison found Forge deviating from the Oracle text or the rules, pinned on
//! our side. Each test is about our engine; Forge's behavior is only the reason the case
//! was looked at (`docs/agents/reports/forge-compare-1.md`).
//!
//! * An effect with no stated duration lasts until the end of the game (CR 611.2a), so a
//!   creature that "gains haste" or an artifact that "becomes a 3/3 artifact creature" with
//!   a delayed sacrifice keeps it when the sacrifice doesn't happen: Balduvian Atrocity,
//!   Emperor of Bones, Depthshaker Titan. (Forge ends these effects at end of turn.)
//! * A triggered ability with no intervening "if" triggers whether or not its instruction
//!   can do anything (CR 603.2, 609.3): Eiganjo Free-Riders, Sun Droplet. (Forge's scripts
//!   add a condition to the trigger.)
//! * "{T}, Sacrifice this artifact: ...": the {T} can't be paid by a tapped artifact
//!   (CR 107.5): Orzhov Locket. (Forge's cost leaves the {T} out.)

use crate::r_s01_common::supported;
use crate::r_s06_common::{activate_containing, has_kw};
use crate::r_s20_common::tap_for_mana;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// At P0's end step, P1 counters the delayed "sacrifice it at the beginning of the next end
/// step" trigger with Stifle; then the game plays on to P1's upkeep (through P0's cleanup
/// step, where "until end of turn" effects end, CR 514.2).
fn stifle_the_end_step_sacrifice(t: &mut TestGame) {
    supported("Stifle");
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1, "the delayed sacrifice trigger");
    let trigger = *t.g.stack.last().unwrap();
    t.lands(P1, "Island", 1);
    let stifle = t.hand(P1, "Stifle");
    t.cast(P1, stifle).target(trigger).go();
    t.resolve_all();
    assert_eq!(t.stack_len(), 0);
    t.advance_to(P1, Step::Upkeep);
}

#[test]
fn balduvian_atrocity_haste_lasts_when_the_sacrifice_doesnt_happen() {
    cr!("611.2a");
    // "When this creature enters, if it was kicked, return target creature card with mana
    // value 3 or less from your graveyard to the battlefield. It gains haste. Sacrifice it
    // at the beginning of the next end step."
    supported("Balduvian Atrocity");
    let mut t = TestGame::new(2);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let atrocity = t.hand(P0, "Balduvian Atrocity");
    t.lands(P0, "Swamp", 3);
    t.lands(P0, "Mountain", 1);
    t.answer_targets(P0, &[obj(bears)]);
    t.cast(P0, atrocity).kicked(true).go();
    t.resolve_all();
    let bears = t.g.current(bears);
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    assert!(has_kw(&t, bears, KeywordKind::Haste));
    stifle_the_end_step_sacrifice(&mut t);
    // No duration was stated: the haste outlasts the turn.
    assert!(t.on_battlefield(bears));
    assert!(has_kw(&t, bears, KeywordKind::Haste));
}

#[test]
fn emperor_of_bones_haste_lasts_when_the_sacrifice_doesnt_happen() {
    cr!("611.2a");
    // "At the beginning of combat on your turn, exile up to one target card from a
    // graveyard. {1}{B}: Adapt 2. Whenever one or more +1/+1 counters are put on this
    // creature, put a creature card exiled with this creature onto the battlefield under
    // your control with a finality counter on it. It gains haste. Sacrifice it at the
    // beginning of the next end step."
    supported("Emperor of Bones");
    let mut t = TestGame::new(2);
    let emperor = t.battlefield(P0, "Emperor of Bones");
    let bears = t.graveyard(P1, "Grizzly Bears");
    t.answer_targets(P0, &[obj(bears)]);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    t.lands(P0, "Swamp", 2);
    t.answer_choose(P0, &[obj(t.g.current(bears))]);
    activate_containing(&mut t, P0, emperor, "Adapt").expect("adapt");
    t.resolve_all();
    t.clear_answers();
    let bears = t.g.current(bears);
    assert!(t.on_battlefield(bears), "{}", t.dump_log());
    assert_eq!(t.obj_now(bears).controller, P0);
    assert!(has_kw(&t, bears, KeywordKind::Haste));
    stifle_the_end_step_sacrifice(&mut t);
    assert!(t.on_battlefield(bears));
    assert!(has_kw(&t, bears, KeywordKind::Haste));
}

#[test]
fn depthshaker_titan_artifacts_stay_creatures_when_the_sacrifice_doesnt_happen() {
    cr!("611.2a");
    // "When this creature enters, any number of target noncreature artifacts you control
    // become 3/3 artifact creatures. Sacrifice them at the beginning of the next end step."
    supported("Depthshaker Titan");
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P0, "Mind Stone");
    t.answer_targets(P0, &[obj(stone)]);
    t.enter(P0, "Depthshaker Titan");
    t.resolve_all();
    assert!(t.obj_now(stone).chars.is(CardType::Creature));
    assert_eq!(t.pt(stone), (3, 3));
    stifle_the_end_step_sacrifice(&mut t);
    // No duration was stated: still a 3/3 artifact creature on the next turn.
    assert!(t.on_battlefield(stone));
    t.g.recompute();
    assert!(t.obj_now(stone).chars.is(CardType::Creature));
    assert_eq!(t.pt(stone), (3, 3));
}

#[test]
fn eiganjo_free_riders_triggers_with_no_white_creature_to_return() {
    cr!("603.2", "609.3");
    // "At the beginning of your upkeep, return a white creature you control to its owner's
    // hand." has no intervening "if": it triggers even when there's no white creature,
    // and then does nothing. Darkest Hour ("All creatures are black.") leaves none.
    supported("Eiganjo Free-Riders");
    supported("Darkest Hour");
    let mut t = TestGame::new(2);
    let riders = t.battlefield(P0, "Eiganjo Free-Riders");
    t.battlefield(P0, "Darkest Hour");
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1, "the upkeep trigger");
    t.resolve_all();
    assert!(t.on_battlefield(riders));
    // Without Darkest Hour, the Free-Riders is a white creature P0 controls: returned.
    let mut t = TestGame::new(2);
    let riders = t.battlefield(P0, "Eiganjo Free-Riders");
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(riders));
    assert!(t.in_hand(P0, "Eiganjo Free-Riders"));
}

#[test]
fn sun_droplet_triggers_each_upkeep_with_or_without_charge_counters() {
    cr!("603.2", "603.4", "609.3");
    // "At the beginning of each upkeep, you may remove a charge counter from this
    // artifact. If you do, you gain 1 life." has no intervening "if": it triggers with no
    // charge counter on it too (and gains nothing then).
    supported("Sun Droplet");
    let mut t = TestGame::new(2);
    let droplet = t.battlefield(P0, "Sun Droplet");
    t.advance_to(P1, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1, "the upkeep trigger");
    t.answer_yes(P0, true);
    t.resolve_all();
    t.clear_answers();
    assert_eq!(t.life(P0), 20);
    // With two charge counters: one is removed, 1 life gained.
    let id = t.g.current(droplet);
    t.g.add_counters(Entity::Object(id), "charge", 2, None);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    assert_eq!(t.counters(droplet, "charge"), 1);
}

#[test]
fn orzhov_locket_tapped_for_mana_cant_pay_its_draw_abilitys_tap_cost() {
    cr!("107.5", "118.3");
    // "{T}: Add {W} or {B}. {W/B}{W/B}{W/B}{W/B}, {T}, Sacrifice this artifact: Draw two
    // cards."
    supported("Orzhov Locket");
    let mut t = TestGame::new(2);
    let locket = t.battlefield(P0, "Orzhov Locket");
    t.lands(P0, "Plains", 4);
    assert!(tap_for_mana(&mut t, P0, locket, "Add"));
    assert!(activate_containing(&mut t, P0, locket, "Draw two").is_err());
    assert!(t.on_battlefield(locket));
    // Untapped, it can.
    let mut t = TestGame::new(2);
    let locket = t.battlefield(P0, "Orzhov Locket");
    t.lands(P0, "Plains", 4);
    let hand = t.hand_size(P0);
    activate_containing(&mut t, P0, locket, "Draw two").expect("activate");
    t.resolve_all();
    assert!(!t.on_battlefield(locket));
    assert_eq!(t.hand_size(P0), hand + 2);
}
