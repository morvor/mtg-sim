//! Scratch (reviewer): dumps the compiled abilities of the pool.
use std::io::Write;

#[test]
fn scan() {
    let out = std::env::var("SCAN_OUT").unwrap();
    let mut w = std::io::BufWriter::new(std::fs::File::create(out).unwrap());
    for card in mtg_data::cards().iter() {
        if !card.is_playable_card() || card.out_of_scope_reason().is_some() { continue; }
        let def = mtg_engine::card::CardDef::from_scryfall(card);
        for (i, f) in def.faces.iter().enumerate() {
            for a in &f.chars.abilities {
                let j = serde_json::json!({"c": card.name, "f": i, "t": a.text.to_string(), "a": &**a});
                writeln!(w, "{j}").unwrap();
            }
        }
    }
}
