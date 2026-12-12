//! The corpus-biased pool of random decks: the fully supported cards whose abilities
//! create or are replacement or prevention effects (static replacement abilities, "the
//! next time ..." and "this turn" shields, regeneration, self-replacements, shield
//! counters), so that `mtg-sim --random-decks --random-pool FILE` puts such cards
//! together and its games yield groups the comparison can use.

use mtg_engine::CardDb;

/// Constructs of our ability language that are, or create, replacement and prevention
/// effects (CR 614, 615).
const MARKERS: &[&str] = &[
    "\"Replacement\"",
    "\"AddReplacement\"",
    "\"SelfReplace\"",
    "\"PreventDamage\"",
    "\"Regenerate\"",
    "\"Shield\"",
];

/// The names, sorted, of the nonland paper cards legal somewhere with mana value at most
/// 7 (the cards `mtg-sim`'s random decks draw from) that are fully supported and have such
/// an effect.
pub fn cards() -> Vec<String> {
    let db = CardDb::global();
    let mut out: Vec<String> = Vec::new();
    for c in mtg_data::cards().iter() {
        if !c.is_playable_card() || !c.is_legal_somewhere() || !c.is_paper() {
            continue;
        }
        let front = c.type_line.as_deref().unwrap_or("");
        let front = front.split(" // ").next().unwrap_or(front);
        if front.is_empty() || front.contains("Land") || c.cmc.unwrap_or(0.0) > 7.0 {
            continue;
        }
        let Some(def) = db.get(&c.name) else { continue };
        if !def.is_fully_supported() {
            continue;
        }
        let has = def.faces.iter().any(|f| {
            f.chars.abilities.iter().any(|a| {
                let j = serde_json::to_string(a.as_ref()).unwrap_or_default();
                MARKERS.iter().any(|m| j.contains(m))
            })
        });
        if has && !out.contains(&c.name) {
            out.push(c.name.clone());
        }
    }
    out.sort();
    out
}
