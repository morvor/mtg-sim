//! Abandoned Sarcophagus (compiled; was hand-written): a zone-change replacement for
//! cards with cycling unless they're being cycled (`kw/cycled_event.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn cards_with_cycling_are_exiled_unless_cycled() {
    cr!("702.29b", "702.29c", "614.1a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Abandoned Sarcophagus");
    // A creature with cycling dies: exiled (it has the ability on the battlefield too).
    let c = t.battlefield(P0, "Desert Cerodon");
    t.g.destroy(c, None);
    t.settle();
    assert!(t.in_exile("Desert Cerodon"));
    assert!(!t.in_graveyard(P0, "Desert Cerodon"));
    // Another one is cycled: it goes to the graveyard.
    t.lands(P0, "Mountain", 1);
    let c = t.hand(P0, "Desert Cerodon");
    t.activate(P0, c, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Desert Cerodon"));
    // A card without cycling goes to the graveyard.
    let b = t.battlefield(P0, "Grizzly Bears");
    t.g.destroy(b, None);
    t.settle();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
}

#[test]
fn a_cycled_card_goes_to_the_graveyard() {
    cr!("702.29c");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Abandoned Sarcophagus");
    t.lands(P0, "Mountain", 1);
    let c = t.hand(P0, "Desert Cerodon");
    t.activate(P0, c, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Desert Cerodon"));
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn a_card_with_cycling_discarded_otherwise_is_exiled() {
    cr!("701.9a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Abandoned Sarcophagus");
    t.hand(P0, "Desert Cerodon");
    t.lands(P0, "Swamp", 3);
    let rot = t.hand(P0, "Mind Rot");
    t.cast(P0, rot).target(P0).go();
    t.resolve();
    assert!(t.in_exile("Desert Cerodon"));
}

/// A custom creature card with cycling and another ability whose cost discards it (no
/// printed card has both), compiled from its text.
fn cycler_with_another_discard_ability() -> mtg_engine::card::CardDef {
    use mtg_engine::object::Characteristics;
    use mtg_engine::oracle::{self, CompileContext};
    use mtg_engine::types::TypeLine;
    let text = "Cycling {1}\nDiscard this card: You gain 1 life.";
    let tl = TypeLine::parse("Creature — Bear");
    let ctx = CompileContext {
        card_name: "Cycling Bear",
        full_name: "Cycling Bear",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &["Cycling".to_string()],
        power: Some("2"),
        toughness: Some("2"),
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    mtg_engine::card::CardDef::custom(Characteristics {
        name: "Cycling Bear".into(),
        card_types: tl.card_types,
        subtypes: tl.subtypes.into_iter().collect(),
        abilities: compiled.abilities,
        power: Some(2),
        toughness: Some(2),
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

/// The index, among the card's activated abilities, of the one whose text contains `s`.
fn activated_index(t: &mut TestGame, card: ObjectId, s: &str) -> usize {
    t.g.recompute();
    t.g.obj(card)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
        .position(|a| a.text.contains(s))
        .unwrap_or_else(|| panic!("no activated ability with {s:?}"))
}

#[test]
fn a_card_discarded_to_pay_another_of_its_own_abilities_wasnt_cycled() {
    // "When you cycle this card" means "When you discard this card to pay an activation
    // cost of a cycling ability.": discarding it for its other ability isn't cycling it,
    // so it's exiled; discarding it for its cycling ability is (latent before
    // register-sweep-3: any ability of its own counted).
    cr!("702.29c", "702.29a", "614.1a");
    ruling!(
        "Abandoned Sarcophagus",
        "exiles them if they weren't discarded for their cycling variant's ability"
    );
    let def = cycler_with_another_discard_ability();
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Abandoned Sarcophagus");
    let c = t.custom(P0, def.clone(), mtg_engine::object::Zone::Hand(P0));
    let i = activated_index(&mut t, c, "You gain 1 life");
    t.activate(P0, c, i, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P0), 21);
    assert!(t.in_exile("Cycling Bear"), "{}", t.dump_log());
    // Cycled: it goes to the graveyard.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Abandoned Sarcophagus");
    t.lands(P0, "Wastes", 1);
    let c = t.custom(P0, def, mtg_engine::object::Zone::Hand(P0));
    let i = activated_index(&mut t, c, "Cycling");
    t.activate(P0, c, i, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Cycling Bear"), "{}", t.dump_log());
    assert_eq!(t.hand_size(P0), 1);
}
