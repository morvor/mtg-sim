//! The Oracle compiler target: a card made from the bytes, compiled
//! ([`CardDef::from_scryfall`], the path every real card takes) and rendered back to
//! text (the round-trip check of the card tiers).
//!
//! Input: a header byte (the layout, and whether the type line and name are read from
//! the input or picked from a list), the name and type line lines when read, a line for the
//! mana cost and one for power/toughness/loyalty, then the Oracle text (lossy UTF-8; a
//! line `//` separates the faces of a two-part card). Inputs longer than [`MAX_LEN`] are
//! ignored.
//!
//! Checked: no panic; the fuzzer's timeout catches a hang.

use crate::input::Input;
use mtg_data::scryfall::ScryfallCard;
use mtg_engine::card_tiers::round_trip_passes;
use mtg_engine::object::FaceState;
use mtg_engine::CardDef;
use serde_json::{json, Value};

pub const MAX_LEN: usize = 4096;

const TYPE_LINES: [&str; 16] = [
    "Creature — Human Wizard",
    "Instant",
    "Sorcery",
    "Enchantment — Aura",
    "Artifact — Equipment",
    "Legendary Planeswalker — Jace",
    "Land",
    "Battle — Siege",
    "Enchantment — Saga",
    "Kindred Instant — Elf",
    "Artifact — Vehicle",
    "Enchantment — Class",
    "Legendary Creature — Dragon",
    "Enchantment Creature — God",
    "Artifact",
    "Enchantment",
];

const NAMES: [&str; 4] = ["Fuzz Card", "Llanowar Elves", "Ob Nixilis, the Fallen", "X"];

const LAYOUTS: [&str; 8] = [
    "normal",
    "split",
    "transform",
    "modal_dfc",
    "adventure",
    "flip",
    "saga",
    "leveler",
];

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// The Scryfall card of `data`, as JSON.
pub fn card_json(data: &[u8]) -> Value {
    let mut input = Input::new(data);
    let h = input.u8();
    let layout = LAYOUTS[(h % 8) as usize];
    let name = if h & 0x08 != 0 {
        text(input.line().unwrap_or_default())
    } else {
        NAMES[((h >> 4) % 4) as usize].to_string()
    };
    let type_line = if h & 0x40 != 0 {
        text(input.line().unwrap_or_default())
    } else {
        TYPE_LINES[(input.u8() % 16) as usize].to_string()
    };
    let mana_cost = text(input.line().unwrap_or_default());
    let pt = text(input.line().unwrap_or_default());
    let mut pt = pt.split('/');
    let (power, toughness) = (pt.next().map(str::to_string), pt.next().map(str::to_string));
    let loyalty = power.clone();
    let oracle = text(input.rest());
    let parts: Vec<&str> = oracle.split("\n//\n").collect();
    let mut card = json!({
        "id": "fuzz",
        "oracle_id": "fuzz",
        "name": name,
        "layout": layout,
        "mana_cost": mana_cost,
        "type_line": type_line,
        "oracle_text": oracle,
        "power": power,
        "toughness": toughness,
        "loyalty": loyalty,
        "defense": toughness,
        "keywords": [],
        "legalities": {"vintage": "legal"},
        "games": ["paper"],
    });
    if parts.len() > 1 && layout != "normal" {
        let faces: Vec<Value> = parts
            .iter()
            .enumerate()
            .map(|(i, t)| {
                json!({
                    "name": format!("{name} {i}"),
                    "mana_cost": if i == 0 { mana_cost.clone() } else { String::new() },
                    "type_line": type_line,
                    "oracle_text": t,
                    "power": power,
                    "toughness": toughness,
                })
            })
            .collect();
        card["name"] = json!(faces
            .iter()
            .map(|f| f["name"].as_str().unwrap_or("").to_string())
            .collect::<Vec<_>>()
            .join(" // "));
        card["card_faces"] = json!(faces);
    }
    card
}

pub fn oracle(data: &[u8]) {
    if data.len() > MAX_LEN {
        return;
    }
    let data = data.to_vec();
    crate::with_big_stack(move || {
        let card: ScryfallCard =
            serde_json::from_value(card_json(&data)).expect("a valid Scryfall card");
        let def = CardDef::from_scryfall(&card);
        for f in [FaceState::Front, FaceState::Back, FaceState::Flipped] {
            let _ = def.characteristics(f);
        }
        let _ = round_trip_passes(&def);
    })
}
