//! CR 113.6b: the eminence ability of Sahir, Visitor in Darkness: "Eminence — At the beginning
//! of your upkeep, Sahir deals 1 damage to you. This ability triggers only if Sahir is in the
//! command zone or on the battlefield." Unlike the other eminence abilities it has no
//! intervening "if" clause (CR 603.4): where Sahir is matters only as it triggers.
//!
//! The tests use a creature with this ability alone, and Sahir's is compared with it.

use crate::r703_common::oracle_card;
use mtg_engine::ability::{AbilityKind, FunctionZone, Modification, StaticEffect};
use mtg_engine::card::{card, CardDef};
use mtg_engine::events::MoveCause;
use mtg_engine::game::GameConfig;
use mtg_engine::object::Zone;
use mtg_engine::oracle::render::compare::check_card;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;
use std::sync::Arc;

const EMINENCE: &str = "Eminence — At the beginning of your upkeep, ~ deals 1 damage to you. This ability triggers only if ~ is in the command zone or on the battlefield.";

fn visitor() -> Arc<CardDef> {
    Arc::new(oracle_card(
        "Test Visitor",
        "Legendary Creature — Human Wizard",
        "{1}{B}{B}",
        Some((3, 3)),
        &EMINENCE.replace('~', "Test Visitor"),
    ))
}

/// A Commander game with the creature in `zone`, owned by P0, their commander.
fn setup(zone: Zone) -> (TestGame, ObjectId) {
    let mut t = TestGame::with_config(2, GameConfig::commander_game());
    let c = t.place_def(P0, visitor(), zone);
    t.g.objects[c.0 as usize].is_commander = true;
    t.g.players[0].commander_names.push("Test Visitor".into());
    (t, c)
}

fn move_to(t: &mut TestGame, id: ObjectId, zone: Zone) {
    let id = t.g.current(id);
    // (Its owner leaves it there rather than in the command zone.)
    t.answer_yes(P0, false);
    t.g.move_object(id, zone, MoveCause::Effect, None);
    t.settle();
    assert_eq!(t.zone(id), zone);
}

/// To `p`'s next upkeep: how many abilities are on the stack.
fn upkeep(t: &mut TestGame, p: PlayerId) -> usize {
    t.advance_to(p, Step::Upkeep);
    t.settle();
    t.stack_len()
}

#[test]
fn sahirs_eminence_ability_is_the_one_tested_here() {
    cr!("113.6b", "207.2c");
    let sahir = card("Sahir, Visitor in Darkness");
    assert!(
        !sahir
            .unsupported_text()
            .iter()
            .any(|t| t.contains("Eminence")),
        "{:?}",
        sahir.unsupported_text()
    );
    let triggered = |c: &CardDef| {
        let a = c.faces[0].chars.abilities[0].clone();
        match &a.kind {
            AbilityKind::Triggered(t) => t.clone(),
            k => panic!("{k:?}"),
        }
    };
    let ability = triggered(&sahir);
    assert_eq!(ability.zone, FunctionZone::BattlefieldOrCommand);
    assert!(ability.intervening_if.is_none());
    assert_eq!(
        format!("{ability:?}"),
        format!("{:?}", triggered(&visitor()))
    );
    // Its words come back from the compiled form.
    let r = check_card(&visitor());
    assert!(r.pass, "{r:?}");
}

#[test]
fn it_triggers_from_the_command_zone_and_the_battlefield_only() {
    cr!("113.6b");
    for (zone, triggers) in [
        (Zone::Command, true),
        (Zone::Battlefield, true),
        (Zone::Graveyard(P0), false),
        (Zone::Exile, false),
        (Zone::Hand(P0), false),
        (Zone::Library(P0), false),
    ] {
        let (mut t, _) = setup(zone);
        // Only in its controller's upkeep.
        assert_eq!(upkeep(&mut t, P1), 0, "{zone:?}");
        assert_eq!(upkeep(&mut t, P0), usize::from(triggers), "{zone:?}");
        t.resolve_all();
        let life = t.life(P0);
        assert_eq!(
            (life, t.life(P1)),
            (40 - i32::from(triggers), 40),
            "{zone:?}"
        );
    }
}

#[test]
fn where_it_is_as_the_ability_resolves_does_not_matter() {
    // It isn't an intervening "if" clause: only an "if" that directly follows the trigger
    // condition is checked again (CR 603.4), and the creature deals the damage by its last
    // known information (CR 113.7a).
    cr!("603.4", "113.7a", "608.2h");
    for from in [Zone::Command, Zone::Battlefield] {
        for to in [Zone::Hand(P0), Zone::Graveyard(P0), Zone::Exile] {
            let (mut t, c) = setup(from);
            assert_eq!(upkeep(&mut t, P0), 1);
            move_to(&mut t, c, to);
            t.resolve_all();
            assert_eq!(t.life(P0), 39, "{from:?} to {to:?}");
        }
    }
    // It has lifelink by its last known information too: 1 life lost, 1 gained.
    let (mut t, c) = setup(Zone::Battlefield);
    let link = t.battlefield(P0, "Basilisk Collar");
    t.g.attach(link, Entity::Object(c));
    t.g.recompute();
    assert_eq!(upkeep(&mut t, P0), 1);
    move_to(&mut t, c, Zone::Graveyard(P0));
    t.resolve_all();
    assert_eq!(t.life(P0), 40);
    // By contrast, Arahbo's "if Arahbo is in the command zone or on the battlefield" is
    // checked again: `tests/rulings/r_s05_eminence.rs`.
}

#[test]
fn its_controller_is_dealt_the_damage() {
    // On the battlefield that's whoever controls it (CR 109.5).
    cr!("109.5");
    let (mut t, c) = setup(Zone::Battlefield);
    t.lands(P1, "Island", 4);
    t.set_step(P1, Step::PrecombatMain);
    let magic = t.hand(P1, "Control Magic");
    t.cast(P1, magic).target(c).go();
    t.resolve_all();
    assert_eq!(t.obj_now(c).controller, P1);
    assert_eq!(upkeep(&mut t, P0), 0);
    assert_eq!(upkeep(&mut t, P1), 1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (40, 39));
}

#[test]
fn a_phased_out_one_does_not_trigger() {
    // P0 has two upkeep steps (Paradox Haze); it phases out during the first one.
    cr!("702.26b", "113.6b");
    for (phases_out, life) in [(false, 38), (true, 39)] {
        let (mut t, c) = setup(Zone::Battlefield);
        let haze = t.battlefield(P0, "Paradox Haze");
        t.g.objects[haze.0 as usize].attached_to = Some(Entity::Player(P0));
        assert_eq!(upkeep(&mut t, P0), 2, "the Haze's ability and its own");
        t.resolve_all();
        assert_eq!(t.life(P0), 39);
        if phases_out {
            t.lands(P0, "Island", 2);
            let ripple = t.hand(P0, "Reality Ripple");
            t.cast(P0, ripple).target(c).go();
            t.resolve_all();
            assert!(t.obj_now(c).phased_out);
        }
        t.advance_to(P0, Step::Draw);
        assert_eq!(t.life(P0), life);
    }
}

#[test]
fn an_ability_about_creatures_dying_looks_back() {
    // "Whenever a creature dies, ...": on the battlefield it dies with two others and sees all
    // three (CR 603.10a: it still existed right before that); in the command zone it sees the
    // two; in a graveyard none. Whether they're destroyed as a spell resolves or as state-based
    // actions are performed.
    cr!("113.6b", "603.10a", "704.5g");
    let text = "Whenever a creature dies, Test Mourner deals 1 damage to you. This ability triggers only if Test Mourner is in the command zone or on the battlefield.";
    let mourner = Arc::new(oracle_card(
        "Test Mourner",
        "Legendary Creature — Human",
        "{1}{B}{B}",
        Some((3, 3)),
        text,
    ));
    for (zone, deaths) in [
        (Zone::Battlefield, 3),
        (Zone::Command, 2),
        (Zone::Graveyard(P0), 0),
    ] {
        for (sweep, land, lands) in [
            ("Wrath of God", "Plains", 4),
            ("Sweltering Suns", "Mountain", 3),
        ] {
            let mut t = TestGame::with_config(2, GameConfig::commander_game());
            t.place_def(P0, mourner.clone(), zone);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            t.lands(P1, land, lands);
            let sweep = t.hand(P1, sweep);
            t.cast(P1, sweep).go();
            t.resolve_all();
            assert_eq!(t.life(P0), 40 - deaths, "{zone:?}");
        }
    }
}

#[test]
fn an_ability_about_its_own_phasing_out_looks_back() {
    // Teferi's Imp's "Whenever this creature phases out, discard a card" (CR 603.10b), with the
    // zones the ability triggers from.
    cr!("113.6b", "603.10b");
    let def = oracle_card(
        "Test Imp",
        "Legendary Creature — Imp",
        "{2}{U}",
        Some((1, 1)),
        "Whenever Test Imp phases out, Test Imp deals 1 damage to you. This ability triggers only if Test Imp is in the command zone or on the battlefield.",
    );
    let mut t = TestGame::with_config(2, GameConfig::commander_game());
    let imp = t.custom(P0, def, Zone::Battlefield);
    t.lands(P0, "Island", 2);
    let ripple = t.hand(P0, "Reality Ripple");
    t.cast(P0, ripple).target(imp).go();
    t.resolve_all();
    assert!(t.obj_now(imp).phased_out);
    assert_eq!(t.life(P0), 39);
}

#[test]
fn a_copy_has_the_ability_and_a_creature_without_abilities_does_not() {
    cr!("113.6b", "707.2", "613.1f");
    // P1's Clone as a copy of it: each deals 1 damage to its own controller.
    let (mut t, c) = setup(Zone::Battlefield);
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Island", 4);
    let clone = t.hand(P1, "Clone");
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[Entity::Object(c)]);
    t.cast(P1, clone).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Test Visitor").len(), 2);
    for (p, life) in [(P0, (39, 40)), (P1, (39, 39))] {
        assert_eq!(upkeep(&mut t, p), 1);
        t.resolve_all();
        assert_eq!((t.life(P0), t.life(P1)), life);
    }
    // Humility: creatures lose all abilities, but a card in the command zone keeps its own.
    for (zone, triggers) in [(Zone::Battlefield, 0), (Zone::Command, 1)] {
        let (mut t, _) = setup(zone);
        t.battlefield(P1, "Humility");
        assert_eq!(upkeep(&mut t, P0), triggers, "{zone:?}");
    }
}

#[test]
fn a_spell_given_the_ability_keeps_it_as_a_permanent() {
    // It functions on the battlefield, so it continues to apply to the permanent the spell
    // becomes. (Chief Engineer's "Artifact spells you cast have ...", with this ability in place
    // of convoke.)
    cr!("113.6b", "400.7b");
    let mut giver = (*card("Chief Engineer")).clone();
    let ability = Arc::make_mut(&mut giver.faces[0].chars.abilities[0]);
    let AbilityKind::Static(s) = &mut ability.kind else {
        panic!("{ability:?}");
    };
    let StaticEffect::Continuous { mods, .. } = &mut s.effect else {
        panic!("{s:?}");
    };
    let given = visitor().faces[0].chars.abilities[0].clone();
    *mods = vec![Modification::AddAbility(given)];
    let mut t = TestGame::new(2);
    t.place_def(P0, Arc::new(giver), Zone::Battlefield);
    let memnite = t.hand(P0, "Memnite");
    t.cast(P0, memnite).go();
    t.resolve_all();
    assert_eq!(upkeep(&mut t, P0), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 19);
}
