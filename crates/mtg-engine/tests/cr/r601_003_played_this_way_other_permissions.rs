//! A card played "this way" is one played with that permission (CR 400.7h, 400.7i, 601.3;
//! `permissions::played_this_way`), never one played with another permission: neither the
//! delayed triggered ability that comes with an effect's permission (Fires of Mount Doom)
//! nor the triggered ability of a static permission's source (Galea, Kindler of Hope)
//! triggers for it. Written for survivors of the November 2026 mutation run of
//! `permissions.rs` (docs/MUTATION.md).

use mtg_engine::testing::*;
use mtg_engine::*;

/// Kills `permissions.rs:74:28` (`Some(w) => *w != 0 && u.way as i64 == *w` with `||`).
/// The way an effect's permissions are given with is never 0 (`permissions::note_way`), so
/// the mutant takes every card played with any permission as played "this way": the land
/// played with Crucible of Worlds's permission would make Fires deal 2 damage to each
/// player (18/18 instead of 20/20).
#[test]
fn fires_of_mount_doom_ignores_a_land_played_with_another_permission() {
    cr!("400.7h", "400.7i", "603.7a");
    ruling!(
        "Fires of Mount Doom",
        "but don't play the exiled card this turn using that casting permission, Fires of Mount Doom won't deal damage to each player"
    );
    let mut t = TestGame::new(2);
    let fires = t.battlefield(P0, "Fires of Mount Doom");
    t.battlefield(P0, "Crucible of Worlds");
    t.lands(P0, "Mountain", 3);
    let thopter = t.library_top(P0, "Ornithopter");
    let mountain = t.graveyard(P0, "Mountain");
    t.activate(P0, fires, 0, &[]).unwrap();
    t.resolve_all();
    // The Mountain is played from the graveyard with Crucible of Worlds's permission.
    t.play_land(P0, mountain).unwrap();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    // The exiled Ornithopter is cast with Fires's: the delayed ability was still waiting.
    let thopter = t.g.current(thopter);
    t.cast(P0, thopter).go();
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (18, 18));
}

/// Kills `permissions.rs:75:28` and `75:50` (`None => u.way == 0 && u.source.is_some() &&
/// u.source == ctx.source` with the first or the second `&&` as `||`). A static
/// permission's use is recorded as way 0 with its source, so both mutants take a spell cast
/// with any static permission as cast "this way": Galea's ability would trigger for an
/// Equipment cast from the graveyard with Muldrotha's permission (two objects on the stack,
/// and the Equipment would enter attached to a creature).
#[test]
fn galea_ignores_an_equipment_cast_with_another_permission() {
    cr!("601.3", "603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Galea, Kindler of Hope");
    t.battlefield(P0, "Muldrotha, the Gravetide");
    t.lands(P0, "Plains", 1);
    let bs = t.graveyard(P0, "Bonesplitter");
    t.cast(P0, bs).go();
    t.settle();
    // Only the spell: Galea's ability didn't trigger.
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert!(t.on_battlefield(bs));
    assert_eq!(t.obj_now(bs).attached_to, None);
}

/// A permanent compiled from oracle text with the real compiler.
fn enchantment(name: &str, text: &str) -> mtg_engine::card::CardDef {
    use mtg_engine::oracle::{self, CompileContext};
    use mtg_engine::types::TypeLine;
    let tl = TypeLine::parse("Enchantment");
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: None,
        toughness: None,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new(name),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

/// Two static permissions of one source (a custom card: no printed card has two with a
/// "this way" rider): the rider of the first, printed in its paragraph, is linked to it and
/// refers only to spells cast with it (CR 607.2h, 603.11), so a creature spell cast from the
/// graveyard with the second doesn't trigger it, and one cast from the top of the library
/// with the first does.
#[test]
fn a_static_permissions_rider_ignores_another_static_permission_of_the_same_source() {
    cr!("607.2h", "603.11", "601.3", "603.2");
    let text = "You may cast creature spells from the top of your library. When you cast a creature spell this way, you gain 3 life.\nYou may cast creature spells from your graveyard.";
    let mut t = TestGame::new(2);
    t.custom(
        P0,
        enchantment("Two Doors", text),
        mtg_engine::object::Zone::Battlefield,
    );
    t.lands(P0, "Forest", 4);
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(bears)));
    assert_eq!(t.life(P0), 20, "cast with the second permission");
    let top = t.library_top(P0, "Grizzly Bears");
    t.cast(P0, top).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 23, "cast with the first");
}

/// Two static permissions of one source that share a link: a permission whose rider reads
/// something kept under link 0 (a chosen value, cards exiled with the source) keeps link 0
/// (`link_riders`), and so does another static permission of the source. The rider still
/// refers only to the permission printed in its paragraph (CR 607.2h): the use of a
/// permission records the permission ability itself (`PermissionUse::ability`). Here both
/// abilities of Two Doors are given link 0, as such a source's are: before, a creature
/// spell cast from the graveyard with the second permission triggered the first's rider.
#[test]
fn a_static_permissions_rider_ignores_another_static_permission_with_the_same_link() {
    cr!("607.2h", "603.11", "601.3", "603.2");
    let text = "You may cast creature spells from the top of your library. When you cast a creature spell this way, you gain 3 life.\nYou may cast creature spells from your graveyard.";
    let mut def = enchantment("Two Doors", text);
    for a in def.faces[0].chars.abilities.iter_mut() {
        *a = mtg_engine::ability::AbilityDef::with_link(a.kind.clone(), a.text.clone(), 0);
    }
    let mut t = TestGame::new(2);
    t.custom(P0, def, mtg_engine::object::Zone::Battlefield);
    t.lands(P0, "Forest", 4);
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(bears)));
    assert_eq!(t.life(P0), 20, "cast with the second permission");
    let top = t.library_top(P0, "Grizzly Bears");
    t.cast(P0, top).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 23, "cast with the first");
}

/// A permission whose rider reads a chosen value keeps link 0 (`link_riders`): compiled,
/// "As ~ enters, choose a creature type." and the permission of the chosen type, with its
/// rider, and another static permission, all with link 0; the rider ignores a spell cast
/// with the other permission (CR 607.2h).
#[test]
fn a_rider_reading_a_chosen_value_ignores_another_static_permission_of_the_source() {
    cr!("607.2h", "603.11", "601.3", "603.2");
    let text = "As Chosen Doors enters, choose a creature type.\nYou may cast creature spells of the chosen type from the top of your library. When you cast a creature spell this way, you gain 3 life.\nYou may cast creature spells from your graveyard.";
    let def = enchantment("Chosen Doors", text);
    assert!(
        def.faces[0].chars.abilities.iter().all(|a| a.link == 0),
        "{:#?}",
        def.faces[0].chars.abilities
    );
    let mut t = TestGame::new(2);
    let doors = t.custom(P0, def, mtg_engine::object::Zone::Battlefield);
    t.g.objects[doors.0 as usize].choices.creature_type = Some("Bear".into());
    t.lands(P0, "Forest", 4);
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.cast(P0, bears).go();
    t.resolve_all();
    assert!(t.on_battlefield(t.g.current(bears)));
    assert_eq!(t.life(P0), 20, "cast with the second permission");
    let top = t.library_top(P0, "Grizzly Bears");
    t.cast(P0, top).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 23, "cast with the first");
}
