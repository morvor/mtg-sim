//! Grammar of the constructs compile-manual-triggers-memory-2 compiled, on neutral
//! wordings (the cards' own wordings are tested in `m_<card>.rs`).

use mtg_engine::ability::*;

/// The abilities `text` compiles to on a card named "Neutral" with type line `tl`, or the
/// unsupported text.
fn compile(text: &str, tl: &str) -> Result<Vec<Ability>, Vec<String>> {
    let tl = mtg_engine::types::TypeLine::parse(tl);
    let ctx = mtg_engine::oracle::CompileContext {
        card_name: "Neutral",
        full_name: "Neutral",
        type_line: &tl,
        layout: mtg_engine::card::Layout::Normal,
        face_index: 0,
        keywords: &[],
        power: Some("2"),
        toughness: Some("2"),
    };
    let c = mtg_engine::oracle::compile(text, &ctx);
    if c.unsupported.is_empty() {
        Ok(c.abilities)
    } else {
        Err(c.unsupported)
    }
}

#[test]
fn attach_it_to_a_player_as_it_transforms() {
    let a = compile(
        "As this permanent transforms into Neutral, attach it to a player.",
        "Enchantment — Aura Curse",
    )
    .expect("compiles");
    let s = format!("{a:?}");
    assert!(s.contains("Transforms") && s.contains("Attach"), "{s}");
}
