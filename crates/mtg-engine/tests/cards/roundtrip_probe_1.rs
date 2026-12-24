//! Parser bugs the round trip's probe found (`mtg-tools roundtrip --probe`,
//! docs/ROUNDTRIP.md, "The probe").

use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The cards by name among the targets P0 was last offered.
fn offered(t: &TestGame) -> Vec<String> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .unwrap_or_default()
        .into_iter()
        .filter_map(|e| match e {
            Entity::Object(o) => Some(t.g.obj(o).chars.name.to_string()),
            _ => None,
        })
        .collect()
}

fn dies(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    t.settle();
}

#[test]
fn pucas_covenant_cant_return_the_creature_that_died() {
    cr!("115.1");
    interp!("another-target-than-the-triggering-object");
    // "Whenever a creature you control with a counter on it dies, you may return another
    // target permanent card with mana value less than or equal to the number of counters on
    // that creature from your graveyard to your hand."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Puca's Covenant");
    let giant = t.battlefield(P0, "Hill Giant");
    t.g.add_counters(Entity::Object(giant), "+1/+1", 4, None);
    t.answer_yes(P0, true);
    dies(&mut t, giant);
    assert_eq!(t.stack_len(), 0, "no other permanent card to target");
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Hill Giant"));
    // Another card can be returned, even one with the same name.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Puca's Covenant");
    let giant = t.battlefield(P0, "Hill Giant");
    t.graveyard(P0, "Hill Giant");
    t.graveyard(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(giant), "+1/+1", 4, None);
    t.answer_yes(P0, true);
    dies(&mut t, giant);
    let mut names = offered(&t);
    names.sort();
    assert_eq!(names, ["Grizzly Bears", "Hill Giant"]);
    t.resolve_all();
    assert_eq!(t.graveyard_size(P0), 2);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn illicit_masquerade_returns_another_creature_card() {
    cr!("115.1");
    interp!("another-target-than-the-triggering-object");
    // "Whenever a creature you control with an impostor counter on it dies, exile it. Return
    // up to one other target creature card from your graveyard to the battlefield."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Illicit Masquerade");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(giant), "impostor", 1, None);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    dies(&mut t, giant);
    assert_eq!(offered(&t), ["Grizzly Bears"]);
    t.resolve_all();
    assert!(t.in_exile("Hill Giant"));
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

#[test]
fn colfenor_cant_return_a_creature_that_died_with_a_counter() {
    cr!("115.1", "603.10a");
    ruling!(
        "Colfenor, the Last Yew",
        "Colfenor's last ability can't target the creature card whose death caused the ability to trigger"
    );
    // The Hill Giant died with toughness 4, so its own card (toughness 3) has lesser
    // toughness; it's still not "other".
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Colfenor, the Last Yew");
    let giant = t.battlefield(P0, "Hill Giant");
    t.graveyard(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(giant), "+1/+1", 1, None);
    dies(&mut t, giant);
    assert_eq!(offered(&t), ["Grizzly Bears"]);
}

#[test]
fn jackdaw_savior_can_return_itself_for_a_creature_that_died_with_it() {
    cr!("115.1", "603.10a");
    ruling!(
        "Jackdaw Savior",
        "If Jackdaw Savior and another creature you control with flying die at the same time"
    );
    // "Whenever ~ or another creature you control with flying dies, return another target
    // creature card with lesser mana value from your graveyard to the battlefield.": for the
    // Serra Angel (5), the Savior (3) is another card; for the Savior, the Angel costs more.
    let mut t = TestGame::new(2);
    let savior = t.battlefield(P0, "Jackdaw Savior");
    let angel = t.battlefield(P0, "Serra Angel");
    t.g.destroy_all(vec![savior, angel], None, false);
    t.settle();
    assert_eq!(offered(&t), ["Jackdaw Savior"]);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Jackdaw Savior").len(), 1);
    assert!(t.in_graveyard(P0, "Serra Angel"));
}

#[test]
fn blade_of_shared_souls_copies_a_creature_other_than_the_equipped_one() {
    cr!("115.1", "603.3d");
    interp!("another-target-than-the-triggering-object");
    // "Whenever ~ becomes attached to a creature, for as long as ~ remains attached to it,
    // you may have that creature become a copy of another target creature you control."
    let equip = |t: &mut TestGame, bears: ObjectId| {
        let blade = t.battlefield(P0, "Blade of Shared Souls");
        t.g.attach(blade, Entity::Object(bears));
        t.settle();
    };
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    equip(&mut t, bears);
    assert_eq!(t.stack_len(), 0, "no other creature to target");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Hill Giant");
    equip(&mut t, bears);
    assert_eq!(offered(&t), ["Hill Giant"]);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 2);
}

#[test]
fn don_and_leo_return_both_permanents() {
    cr!("400.7", "603.3d");
    ruling!(
        "Don & Leo, Problem Solvers",
        "Once a permanent exiled this way returns, it's considered a new object with no relation to the object that it was."
    );
    // "At the beginning of your end step, exile up to one target artifact you control and up
    // to one target creature you control. Then return them to the battlefield under their
    // owners' control.": both come back, each to its own owner.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Don & Leo, Problem Solvers");
    let ring = t.battlefield(P1, "Sol Ring");
    let aura = t.battlefield(P0, "Steal Artifact");
    t.g.attach(aura, Entity::Object(ring));
    t.settle();
    assert_eq!(t.obj_now(ring).controller, P0);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.add_counters(Entity::Object(bears), "+1/+1", 1, None);
    t.answer_targets(P0, &[Entity::Object(ring)]);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(
        !t.g.is_live(ring) && !t.g.is_live(bears),
        "both were exiled"
    );
    let back = t.named_on_battlefield("Sol Ring");
    assert_eq!(back.len(), 1, "the artifact returns too");
    assert_eq!(t.obj_now(back[0]).controller, P1);
    let back = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(back.len(), 1);
    assert_eq!(t.obj_now(back[0]).controller, P0);
    assert_eq!(t.pt(back[0]), (2, 2), "a new object without the counter");
}

#[test]
fn arm_the_cathars_gives_every_target_vigilance() {
    cr!("611.2c", "115.3");
    // "Until end of turn, target creature gets +3/+3, up to one other target creature gets
    // +2/+2, and up to one other target creature gets +1/+1. Those creatures gain vigilance
    // until end of turn."
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    let c = t.battlefield(P0, "Serra Angel");
    let d = t.battlefield(P0, "Elvish Visionary");
    t.lands(P0, "Plains", 3);
    let s = t.hand(P0, "Arm the Cathars");
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, s).target(a).target(b).target(c).go();
    t.resolve_all();
    let vigilant = |t: &TestGame, id| t.obj_now(id).has_keyword(KeywordKind::Vigilance);
    assert!(vigilant(&t, a) && vigilant(&t, b) && vigilant(&t, c));
    assert!(!vigilant(&t, d));
    // With one target only that creature.
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Grizzly Bears");
    let b = t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Plains", 3);
    let s = t.hand(P0, "Arm the Cathars");
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, s).targets(&[Entity::Object(a)]).go();
    t.resolve_all();
    assert!(vigilant(&t, a) && !vigilant(&t, b));
}
