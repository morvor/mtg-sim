//! CR 700.2a: a player who can't choose as many modes as a modal ability needs, each with
//! legal targets, can't activate it: it isn't among their legal actions
//! (leftovers-dec23-1; found by item diff-triage-1).

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Whether `source`'s modal activated ability is among `P0`'s legal actions.
fn offered(t: &mut TestGame, source: ObjectId) -> bool {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let modal = |a: &&mtg_engine::ability::Ability| matches!(&a.kind, AbilityKind::Activated(act) if act.body.modal.is_some());
    let ability =
        t.g.obj(source)
            .chars
            .abilities
            .iter()
            .find(modal)
            .unwrap()
            .uid;
    t.g.legal_actions(P0)
        .contains(&Action::Activate { source, ability })
}

/// Phoenix Down: "{1}{W}, {T}, Exile this artifact: Choose one — • Return target creature
/// card with mana value 4 or less from your graveyard to the battlefield tapped. • Exile
/// target Skeleton, Spirit, or Zombie."
#[test]
fn an_ability_none_of_whose_modes_has_a_target_isnt_listed() {
    cr!("700.2a", "601.2c", "602.2b");
    interp!("castability-is-optimistic");
    ruling!(
        "Phoenix Down",
        "If a card in your graveyard has {X} in its mana cost, X is 0"
    );
    supported("Phoenix Down");
    let down = |t: &mut TestGame| {
        t.lands(P0, "Plains", 2);
        t.battlefield(P0, "Phoenix Down")
    };
    let mut t = main_phase();
    let d = down(&mut t);
    // Nothing for either mode: too great a mana value, an opponent's graveyard, no Zombie.
    t.graveyard(P0, "Craw Wurm");
    t.graveyard(P1, "Grizzly Bears");
    t.battlefield(P1, "Grizzly Bears");
    assert!(!offered(&mut t, d));
    // An attempt changes nothing.
    assert!(t.activate(P0, d, 0, &[]).is_err());
    assert!(t.on_battlefield(d) && untapped_lands(&t, P0) == 2);
    // A target for the first mode ({X}{X} is 0 there), or for the second.
    let mut t = main_phase();
    let d = down(&mut t);
    let walker = t.graveyard(P0, "Hangarback Walker");
    assert!(offered(&mut t, d));
    t.activate(P0, d, 0, &[walker.into()]).unwrap();
    let mut t = main_phase();
    let d = down(&mut t);
    let zombie = t.battlefield(P1, "Walking Corpse");
    assert!(offered(&mut t, d));
    t.activate(P0, d, 0, &[zombie.into()]).unwrap();
    t.resolve();
    assert!(t.in_exile("Walking Corpse"));
}

/// Survivor's Med Kit: "{1}, {T}: Choose one that hasn't been chosen — • Stimpak — Draw a
/// card. • Fancy Lads Snack Cakes — Create a Food token. • RadAway — Target player loses all
/// rad counters. Sacrifice this artifact." Once each has been chosen none is left; the third
/// counts though it never resolved.
#[test]
fn a_mode_chosen_before_doesnt_count() {
    cr!("700.2a", "602.2b");
    supported("Survivor's Med Kit");
    let mut t = main_phase();
    let kit = t.battlefield(P0, "Survivor's Med Kit");
    for i in 0..3 {
        assert!(offered_with_mana(&mut t, kit), "{i}");
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
        if i == 2 {
            t.activate(P0, kit, 0, &[P1.into()]).unwrap();
            // As though countered.
            t.g.stack.clear();
        } else {
            t.activate(P0, kit, 0, &[]).unwrap();
            t.resolve();
        }
        t.g.untap(kit);
    }
    assert!(t.on_battlefield(kit));
    assert!(!offered_with_mana(&mut t, kit));
}

fn offered_with_mana(t: &mut TestGame, source: ObjectId) -> bool {
    add_mana(t, P0, ManaType::C, 1);
    offered(t, source)
}

/// Kargan Intimidator: "{1}: Choose one that hasn't been chosen this turn —": each of two
/// tracks its own modes, and all are back the next turn.
#[test]
fn modes_not_chosen_this_turn() {
    cr!("700.2a", "602.2b");
    ruling!(
        "Kargan Intimidator",
        "track which modes have been chosen each turn for each one's ability separately"
    );
    let mut t = main_phase();
    let a = t.battlefield(P0, "Kargan Intimidator");
    let b = t.battlefield(P0, "Kargan Intimidator");
    for i in 0..3 {
        assert!(offered_with_mana(&mut t, a));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
        let targets: &[Entity] = if i == 0 { &[] } else { &[Entity::Object(a)] };
        t.activate(P0, a, 0, targets).unwrap();
        t.resolve();
    }
    assert!(!offered_with_mana(&mut t, a));
    assert!(offered_with_mana(&mut t, b));
    t.g.turn.number += 1;
    assert!(offered_with_mana(&mut t, a));
}

/// Atalya, Samite Master: "{X}, {T}: Choose one — • Prevent the next X damage that would be
/// dealt to target creature this turn. ... • You gain X life. ...": listed when only the
/// second mode can be chosen.
#[test]
fn a_mode_without_targets_is_enough() {
    cr!("700.2a", "602.2b", "601.2b");
    supported("Atalya, Samite Master");
    let mut t = main_phase();
    let atalya = t.battlefield(P0, "Atalya, Samite Master");
    // No creature can be targeted: Atalya has shroud.
    let boots = t.battlefield(P0, "Lightning Greaves");
    t.g.attach(boots, Entity::Object(atalya));
    t.lands(P0, "Plains", 2);
    assert!(offered(&mut t, atalya));
    let life = t.life(P0);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    t.activate(P0, atalya, 0, &[]).unwrap();
    t.resolve();
    assert_eq!(t.life(P0), life + 2);
}

/// A mode whose targets depend on the X of the cost (a made-up ability: no card has one)
/// counts for the values of X that can be paid, and the X announced by default is one that
/// leaves a mode to choose.
#[test]
fn a_mode_whose_target_depends_on_x_counts_for_the_values_that_can_be_paid() {
    cr!("700.2a", "601.2b", "601.2c", "602.2b", "107.3a");
    interp!("castability-is-optimistic");
    interp!("default-numbers");
    let text = "{X}, {T}: Choose one —\n• Destroy target creature with mana value X.\n• Destroy target artifact with mana value X.";
    let device = card_from_text("Test Device", "{2}", "Enchantment", None, text);
    // Grizzly Bears has mana value 2.
    for (lands, listed) in [(1, false), (2, true), (4, true)] {
        let mut t = main_phase();
        let device = t.custom(P0, device.clone(), Zone::Battlefield);
        t.lands(P0, "Swamp", lands);
        let bears = t.battlefield(P1, "Grizzly Bears");
        assert_eq!(offered(&mut t, device), listed, "{lands} lands");
        assert_eq!(t.activate(P0, device, 0, &[]).is_ok(), listed);
        t.resolve_all();
        assert_eq!(t.on_battlefield(bears), !listed);
        assert_eq!(untapped_lands(&t, P0), lands - if listed { 2 } else { 0 });
    }
}
