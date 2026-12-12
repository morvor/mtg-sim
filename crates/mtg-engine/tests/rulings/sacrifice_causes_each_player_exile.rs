//! "Each player exiles ..." performed as one simultaneous move (simultaneous.rs, CR 608.2f)
//! makes the same checks as a single "exile": The Master, Multiplied's "Triggered abilities
//! you control can't cause you to sacrifice or exile creature tokens you control." stops
//! the part of it that would exile its controller's creature tokens (CR 101.2: the "can't"
//! effect takes precedence; GI16 L4).

use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

fn compiled(
    name: &str,
    type_line: &str,
    text: &str,
    pt: Option<&str>,
) -> mtg_engine::card::CardDef {
    use mtg_engine::oracle::{self, CompileContext};
    let tl = TypeLine::parse(type_line);
    let ctx = CompileContext {
        card_name: name,
        full_name: name,
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: pt,
        toughness: pt,
    };
    let compiled = oracle::compile(text, &ctx);
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    let (p, _) = mtg_engine::card::parse_pt(pt);
    mtg_engine::card::CardDef::custom(mtg_engine::object::Characteristics {
        name: smol_str::SmolStr::new(name),
        mana_cost: mtg_engine::mana::ManaCost::parse("{0}"),
        card_types: tl.card_types,
        subtypes: tl.subtypes.iter().cloned().collect(),
        power: p,
        toughness: p,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    })
}

fn cast(t: &mut TestGame, p: PlayerId, def: mtg_engine::card::CardDef) {
    let card = t.custom(p, def, Zone::Hand(p));
    t.g.turn.priority = Some(p);
    t.cast(p, card).go();
    t.resolve_all();
}

fn soldiers(t: &TestGame, p: PlayerId) -> usize {
    t.named_on_battlefield("Soldier Token")
        .into_iter()
        .chain(t.named_on_battlefield("Soldier"))
        .filter(|o| t.obj_now(*o).controller == p)
        .count()
}

#[test]
fn your_triggered_abilitys_each_player_exile_spares_your_creature_tokens() {
    cr!("101.2", "701.13a", "608.2f");
    ruling!("The Master, Multiplied", "the part of myriad that makes you exile the creature tokens at end of combat is a triggered ability");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "The Master, Multiplied");
    let token = "Create a 1/1 white Soldier creature token.";
    cast(&mut t, P0, compiled("Muster", "Instant", token, None));
    cast(&mut t, P1, compiled("Muster", "Instant", token, None));
    assert_eq!((soldiers(&t, P0), soldiers(&t, P1)), (1, 1));
    // P0's triggered ability has each player exile their creature tokens: P1's is exiled,
    // P0's isn't (The Master, Multiplied).
    cast(
        &mut t,
        P0,
        compiled(
            "Token Purger",
            "Creature — Human",
            "When this creature enters, each player exiles all creature tokens they control.",
            Some("1"),
        ),
    );
    assert_eq!((soldiers(&t, P0), soldiers(&t, P1)), (1, 0));
}
