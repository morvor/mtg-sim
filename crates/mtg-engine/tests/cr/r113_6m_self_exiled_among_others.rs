//! CR 113.6m: "An ability whose cost or effect specifies that it moves the object it's on
//! out of a particular zone functions only in that zone". Say Its Name's "Exile this card
//! and two other cards named Say Its Name from your graveyard: ..." names the card at the
//! head of a list of objects the cost exiles from the graveyard, so the ability functions in
//! the graveyard (found by forge-compare-2: compiled as a battlefield ability, it could never
//! be activated).

use mtg_engine::ability::{AbilityKind, FunctionZone};
use mtg_engine::card::card;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn say_its_name_functions_in_the_graveyard() {
    cr!("113.6m");
    let def = card("Say Its Name");
    let zones: Vec<FunctionZone> = def.faces[0]
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Activated(x) => Some(x.zone),
            _ => None,
        })
        .collect();
    assert_eq!(zones, vec![FunctionZone::Graveyard]);
}

#[test]
fn say_its_name_is_activated_from_the_graveyard_and_finds_altanak() {
    cr!("113.6m", "602.2");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let say = t.graveyard(P0, "Say Its Name");
    let second = t.graveyard(P0, "Say Its Name");
    let third = t.graveyard(P0, "Say Its Name");
    t.library_top(P0, "Altanak, the Thrice-Called");
    t.activate(P0, say, 0, &[])
        .expect("activated from the graveyard");
    // The cost exiled this card and the two others named Say Its Name.
    for c in [say, second, third] {
        assert_eq!(
            t.zone(c),
            Zone::Exile,
            "each copy was exiled as the cost was paid"
        );
    }
    assert!(!t.in_graveyard(P0, "Say Its Name"));
    t.resolve_all();
    let altanak = t.named_on_battlefield("Altanak, the Thrice-Called");
    assert_eq!(altanak.len(), 1);
    assert_eq!(t.obj_now(altanak[0]).controller, P0);
}

#[test]
fn say_its_name_needs_two_other_copies_in_the_graveyard() {
    cr!("113.6m", "602.2b");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let say = t.graveyard(P0, "Say Its Name");
    t.graveyard(P0, "Say Its Name");
    t.library_top(P0, "Altanak, the Thrice-Called");
    assert!(t.activate(P0, say, 0, &[]).is_err());
}
