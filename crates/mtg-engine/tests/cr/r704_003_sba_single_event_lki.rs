//! CR 704.3: the state-based actions of one check are performed "simultaneously as a single
//! event", so a permanent that leaves the battlefield in the check has the last known
//! information it had before any of them (CR 704.8: "that permanent's last known
//! information is derived from the game state before any of those state-based actions were
//! performed"; GI19): not after a player's speed became 1 (704.5aa) or after another
//! permanent was regenerated (701.19a) in the same check.
//! Custom cards: no printed card's characteristics show the difference.

use crate::r105_util::card_from_text;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

/// P0's watcher: "Whenever a creature you control dies, you gain life equal to its power."
fn watcher(t: &mut TestGame) {
    let w = card_from_text(
        "Power Ledger",
        "{0}",
        "Enchantment",
        None,
        "Whenever a creature you control dies, you gain life equal to its power.",
    );
    t.custom(P0, w, Zone::Battlefield);
}

#[test]
fn a_creature_dying_as_its_controllers_speed_starts_has_its_power_from_before() {
    cr!("704.3", "704.8", "704.5aa", "704.5g");
    // A */2 "Start your engines! ~'s power is equal to your speed." with 2 damage dies in
    // the check that starts P0's speed: its power as it died was 0 (no speed yet), so P0
    // gains no life (not 1).
    let mut t = TestGame::new(2);
    watcher(&mut t);
    let text = "Start your engines!\nLate Racer's power is equal to your speed.";
    let tl = mtg_engine::types::TypeLine::parse("Creature — Human");
    let ctx = mtg_engine::oracle::CompileContext {
        card_name: "Late Racer",
        full_name: "Late Racer",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: Some("*"),
        toughness: Some("2"),
    };
    let compiled = mtg_engine::oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    let racer = mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new("Late Racer"),
        card_types: tl.card_types,
        power: Some(0),
        toughness: Some(2),
        abilities: compiled.abilities,
        ..Default::default()
    });
    let r = t.custom(P0, racer, Zone::Battlefield);
    t.g.recompute();
    assert_eq!(t.pt(r).0, 0);
    t.g.objects[r.0 as usize].damage = 2;
    t.settle();
    t.resolve_all();
    assert!(!t.on_battlefield(r));
    assert_eq!(t.g.player(P0).speed, Some(1));
    assert_eq!(t.life(P0), 20);
}

#[test]
fn a_creature_dying_as_another_is_regenerated_has_its_power_from_before() {
    cr!("704.3", "704.8", "704.5g", "701.19a");
    let mut t = TestGame::new(2);
    watcher(&mut t);
    // A 0/1 "As long as this creature is untapped, other creatures you control get +2/+0."
    // with a regeneration shield, and Grizzly Bears (2/2), both with lethal damage: the
    // check destroys both; the regeneration taps the first, but the Bears' power as it
    // died was 4 (the first was untapped): P0 gains 4 life, not 2.
    let keeper = card_from_text(
        "Rallying Keeper",
        "{0}",
        "Creature — Human",
        Some((0, 1)),
        "As long as this creature is untapped, other creatures you control get +2/+0.\n{0}: Regenerate this creature.",
    );
    let k = t.custom(P0, keeper, Zone::Battlefield);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.turn.priority = Some(P0);
    t.activate(P0, k, 0, &[]).unwrap();
    t.resolve_all();
    t.g.objects[k.0 as usize].damage = 1;
    t.g.objects[bears.0 as usize].damage = 2;
    t.settle();
    t.resolve_all();
    assert!(t.on_battlefield(k) && t.obj_now(k).tapped, "regenerated");
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.life(P0), 24);
}
