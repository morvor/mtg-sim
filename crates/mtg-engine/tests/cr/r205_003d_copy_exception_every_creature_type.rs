//! CR 205.3d, 707.9b: a copy exception that makes the copy every creature type ("... except
//! it's every creature type") becomes part of the copiable values only if the copy is a
//! creature (or a kindred) in them; a copy that isn't can't gain creature types
//! (`layers.rs`, `drop_ungainable_subtypes`).
//!
//! No card in the pool has that exception as a characteristic change: "except it has
//! changeling" (Omni-Changeling, Moritte of the Frost) gives the keyword, whose
//! characteristic-defining ability applies in layer 4. The tests hand-build an
//! Omni-Changeling whose exception is the layer-1 change itself.

use mtg_engine::ability::{AbilityDef, AbilityKind, Filter, LibraryPosition};
use mtg_engine::card::{card, CardDef};
use mtg_engine::eval::Ctx;
use mtg_engine::object::Zone;
use mtg_engine::replacement::{EtbInfo, MoveEv};
use mtg_engine::testing::*;
use mtg_engine::types::CardType;
use mtg_engine::*;
use serde_json::Value as J;
use smol_str::SmolStr;
use std::sync::Arc;

/// Omni-Changeling with its copy exception ("except it has changeling": the keyword and its
/// characteristic-defining ability) replaced by "every creature type" as a copy exception.
fn hand_built_omni_changeling() -> CardDef {
    let mut def = (*card("Omni-Changeling")).clone();
    let mut replaced = 0;
    for a in def.faces[0].chars.abilities.iter_mut() {
        let mut v = serde_json::to_value(&**a).unwrap();
        if let Some(ex) =
            v.pointer_mut("/kind/Static/effect/Replacement/action/AsEnters/EnterCopyExceptions")
        {
            assert_eq!(ex.as_array().map(Vec::len), Some(2), "{ex}");
            *ex = J::Array(vec![J::String("AllCreatureTypes".into())]);
            replaced += 1;
        }
        let x: AbilityDef = serde_json::from_value(v).unwrap();
        *a = Arc::new(x);
    }
    assert_eq!(replaced, 1);
    def
}

/// Puts the hand-built card onto the battlefield through a real zone change (its "enter
/// as a copy" replacement effect applies), as `TestGame::enter` does for a named card.
fn enter_custom(t: &mut TestGame, def: CardDef) -> ObjectId {
    let id = t.custom(P0, def, Zone::Hand(P0));
    t.g.move_object_ev(MoveEv {
        obj: id,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: events::MoveCause::Effect,
        by: Some(P0),
        etb: EtbInfo {
            controller: Some(P0),
            ..Default::default()
        },
        source: None,
    })
    .expect("enters the battlefield")
}

fn is_a(t: &TestGame, id: ObjectId, subtype: &str) -> bool {
    t.g.matches(
        t.g.current(id),
        &Filter::Subtype(SmolStr::new(subtype)),
        &Ctx::new(None, P0),
    )
}

#[test]
fn a_creature_copy_is_every_creature_type_by_its_copy_exception() {
    cr!("707.9b", "205.3m");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    let copy = enter_custom(&mut t, hand_built_omni_changeling());
    t.g.recompute();
    let c = &t.obj_now(copy).chars;
    assert_eq!(c.name.as_str(), "Grizzly Bears");
    // Its own changeling ability wasn't copied: only the exception makes it every
    // creature type.
    assert!(
        !c.abilities
            .iter()
            .any(|a| matches!(a.kind, AbilityKind::Keyword(_))),
        "{:?}",
        c.abilities
    );
    assert!(c.all_creature_types);
    assert!(is_a(&t, copy, "Goblin"));
    assert!(is_a(&t, copy, "Bear"));
}

#[test]
fn a_noncreature_copy_cant_gain_every_creature_type_by_its_copy_exception() {
    cr!("205.3d", "707.9b", "707.2");
    ruling!(
        "Omni-Changeling",
        "or any non-copy effects that have changed its power, toughness, types, color, and so on"
    );
    let mut t = TestGame::new(2);
    let factory = t.battlefield(P0, "Mishra's Factory");
    t.lands(P0, "Wastes", 1);
    let i =
        t.g.obj(factory)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .position(|a| a.text.starts_with("{1}:"))
            .expect("the Factory's animation ability");
    t.activate(P0, factory, i, &[]).unwrap();
    t.resolve();
    assert!(t.obj_now(factory).chars.is(CardType::Creature));
    // A creature on the battlefield, so the hand-built Omni-Changeling may copy it; its
    // copiable values are those of the land Mishra's Factory (the animation isn't copied,
    // CR 707.2).
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(factory)]);
    let copy = enter_custom(&mut t, hand_built_omni_changeling());
    t.g.recompute();
    let c = &t.obj_now(copy).chars;
    assert_eq!(c.name.as_str(), "Mishra's Factory");
    assert!(c.is(CardType::Land));
    assert!(!c.is(CardType::Creature));
    assert!(!c.all_creature_types, "a land can't gain creature types");
    assert!(!is_a(&t, copy, "Goblin"));
    // The copy's own Factory ability makes it an Assembly-Worker creature, and the
    // creature types it never gained stay gone: the final set of values became its
    // copiable values (CR 707.9b), as Glasspool Mimic's ruling has it for a copy of an
    // animated land ("it won't be a Shapeshifter Rogue, even if it becomes a creature
    // later", `tests/rulings/r_p021_noncreature_copies.rs`).
    t.lands(P0, "Wastes", 1);
    let i =
        t.g.obj(copy)
            .chars
            .abilities
            .iter()
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .position(|a| a.text.starts_with("{1}:"))
            .expect("the copy's animation ability");
    t.activate(P0, copy, i, &[]).unwrap();
    t.resolve();
    assert!(t.obj_now(copy).chars.is(CardType::Creature));
    assert!(is_a(&t, copy, "Assembly-Worker"));
    assert!(!t.obj_now(copy).chars.all_creature_types);
    assert!(!is_a(&t, copy, "Goblin"));
}
