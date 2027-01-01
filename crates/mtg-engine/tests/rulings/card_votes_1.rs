//! Work item card-votes-1 (our compiled cards beside Forge's, mtgish's, Parun's and
//! phase.rs's structured ones): misreadings of ours that unrelated sources disagreed with,
//! each decided from the Oracle text and the rules (`docs/agents/reports/card-votes-1.md`).
//!
//! * "equipped creature" / "enchanted artifact" without an article, in a trigger, a cost or
//!   a cost modifier, is what this permanent is attached to, not any creature with some
//!   Equipment (CR 301.5f, 303.4m).
//! * "target creature and all white Auras you own attached to it": "you own" describes the
//!   Auras, not the creature.

use crate::r_s06_common::attach_new;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// P0 attacks P1 with a creature equipped with Short Sword while the named Equipment is on
/// a creature that stays home (`worn` false) or with the creature wearing it.
fn attacks_alone(equipment: &str, worn: bool) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    let home = t.battlefield(P0, "Hill Giant");
    let attacker = t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Short Sword", attacker);
    attach_new(&mut t, P0, equipment, if worn { attacker } else { home });
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(attacker, Entity::Player(P1))], &[]);
    (t, attacker)
}

#[test]
fn equipped_creature_attacking_alone_is_the_one_this_equipment_is_attached_to() {
    cr!("301.5a", "301.5f", "506.5");
    ruling!(
        "Sigil of Valor",
        "A creature attacks alone if it's the only creature declared as an attacker during the declare attackers step"
    );
    // Bilbo's Ring: "Whenever equipped creature attacks alone, you draw a card and you lose
    // 1 life."
    for (worn, life) in [(true, 19), (false, 20)] {
        let (t, _) = attacks_alone("Bilbo's Ring", worn);
        assert_eq!(t.life(P0), life, "worn: {worn}");
        assert_eq!(t.hand_size(P0), (20 - life) as usize, "worn: {worn}");
    }
    // Sigil of Valor: "..., it gets +1/+1 until end of turn for each other creature you
    // control." Short Sword gives +1/+1 already.
    for (worn, pt) in [(true, (4, 4)), (false, (3, 3))] {
        let (t, attacker) = attacks_alone("Sigil of Valor", worn);
        assert_eq!(t.pt(attacker), pt, "worn: {worn}");
    }
}

#[test]
fn equipped_creature_becoming_blocked_is_the_one_this_equipment_is_attached_to() {
    cr!("301.5f", "509.3d");
    ruling!(
        "Infiltration Lens",
        "If the equipped creature becomes blocked by multiple creatures"
    );
    for (worn, cards) in [(true, 2), (false, 0)] {
        let mut t = TestGame::new(2);
        let home = t.battlefield(P0, "Hill Giant");
        let attacker = t.battlefield(P0, "Grizzly Bears");
        let blocker = t.battlefield(P1, "Wall of Wood");
        attach_new(&mut t, P0, "Short Sword", attacker);
        let on = if worn { attacker } else { home };
        attach_new(&mut t, P0, "Infiltration Lens", on);
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer_yes(P0, true);
        t.attack(&[(attacker, Entity::Player(P1))], &[(blocker, attacker)]);
        assert_eq!(t.hand_size(P0), cards, "worn: {worn}");
    }
}

#[test]
fn enchanted_artifacts_abilities_are_those_of_the_one_this_aura_is_attached_to() {
    cr!("303.4b", "303.4m", "601.2f", "602.2b");
    // "Enchanted artifact's activated abilities cost {2} less to activate." Basalt
    // Monolith's "{3}: Untap this artifact" costs {1} under Power Artifact, and still {3}
    // when it's only under another Aura while Power Artifact is on another artifact.
    for on_monolith in [true, false] {
        let mut t = TestGame::new(2);
        let monolith = t.battlefield(P0, "Basalt Monolith");
        let other = t.battlefield(P0, "Ornithopter");
        attach_new(&mut t, P0, "Relic Ward", monolith);
        let on = if on_monolith { monolith } else { other };
        attach_new(&mut t, P0, "Power Artifact", on);
        t.lands(P0, "Island", 1);
        t.set_step(P0, Step::PrecombatMain);
        t.g.obj_mut(monolith).tapped = true;
        t.g.dirty = true;
        let r = t.activate(P0, monolith, 1, &[]);
        assert_eq!(r.is_ok(), on_monolith, "{r:?}");
    }
}

#[test]
fn sacrificing_enchanted_creature_is_sacrificing_the_one_this_aura_is_attached_to() {
    cr!("303.4m", "602.2b");
    ruling!(
        "Betrothed of Fire",
        "no one can activate the last ability"
    );
    // "Sacrifice enchanted creature: Creatures you control get +2/+0 until end of turn."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    attach_new(&mut t, P0, "Holy Strength", giant);
    let betrothed = attach_new(&mut t, P0, "Betrothed of Fire", bears);
    t.set_step(P0, Step::PrecombatMain);
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.activate(P0, betrothed, 1, &[]).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert!(t.on_battlefield(giant));
    assert_eq!(t.pt(giant), (6, 5), "Holy Strength and the ability");
    // On an opponent's creature nobody can activate it, whatever else its controller has.
    let mut t = TestGame::new(2);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    attach_new(&mut t, P0, "Holy Strength", giant);
    let betrothed = attach_new(&mut t, P0, "Betrothed of Fire", theirs);
    t.set_step(P0, Step::PrecombatMain);
    assert!(t.activate(P0, betrothed, 1, &[]).is_err());
}

#[test]
fn strong_back_cheapens_equip_abilities_that_target_its_own_creature_only() {
    cr!("303.4m", "601.2f", "702.6a");
    ruling!(
        "Strong Back",
        "reduce only the amount of generic mana in equip abilities that target the enchanted creature"
    );
    for own in [true, false] {
        let mut t = TestGame::new(2);
        let strong = t.battlefield(P0, "Grizzly Bears");
        let holy = t.battlefield(P0, "Hill Giant");
        attach_new(&mut t, P0, "Strong Back", strong);
        attach_new(&mut t, P0, "Holy Strength", holy);
        // Equip {3}.
        let gear = t.battlefield(P0, "Vulshok Battlegear");
        t.set_step(P0, Step::PrecombatMain);
        let target = if own { strong } else { holy };
        let r = t.activate(P0, gear, 0, &[Entity::Object(target)]);
        assert_eq!(r.is_ok(), own, "{r:?}");
    }
}

#[test]
fn word_of_undoing_returns_any_creature_with_the_white_auras_you_own() {
    cr!("108.3", "115.1a", "400.3");
    // "Return target creature and all white Auras you own attached to it to their owners'
    // hands.": the creature may be an opponent's; of the Auras, only white ones its caster
    // owns go to a hand.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    attach_new(&mut t, P0, "Pacifism", bears);
    attach_new(&mut t, P0, "Unholy Strength", bears);
    attach_new(&mut t, P1, "Holy Strength", bears);
    t.lands(P0, "Island", 1);
    let word = t.hand(P0, "Word of Undoing");
    t.set_step(P0, Step::PrecombatMain);
    t.cast(P0, word).target(bears).go();
    t.resolve_all();
    assert!(t.in_hand(P1, "Grizzly Bears"));
    assert!(t.in_hand(P0, "Pacifism"));
    assert!(t.in_graveyard(P0, "Unholy Strength"), "not white");
    assert!(t.in_graveyard(P1, "Holy Strength"), "not its caster's");
}

#[test]
fn vizier_of_deferment_leaves_a_creature_that_didnt_attack_alone_at_the_end_step() {
    cr!("400.7", "603.7c", "608.2c");
    ruling!(
        "Vizier of Deferment",
        "it will affect a creature only if that creature was declared as an attacker or blocker"
    );
    // "You may exile target creature if it attacked or blocked this turn. Return that card
    // ...": a creature that wasn't exiled isn't returned either, so it stays the same object.
    for (attacked, exile) in [(false, true), (true, false)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        if attacked {
            t.set_step(P1, Step::BeginningOfCombat);
            t.attack(&[(bears, Entity::Player(P0))], &[]);
        } else {
            t.set_step(P1, Step::PrecombatMain);
        }
        t.lands(P0, "Plains", 3);
        let vizier = t.hand(P0, "Vizier of Deferment");
        t.g.turn.priority = Some(P0);
        t.cast(P0, vizier).go();
        t.answer_targets(P0, &[Entity::Object(bears)]);
        t.answer_yes(P0, exile);
        t.resolve_all();
        assert!(t.on_battlefield(bears));
        t.advance_to(P1, Step::End);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Grizzly Bears"), vec![bears]);
    }
}
