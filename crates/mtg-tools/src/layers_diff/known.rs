//! Disagreements explained by a registered reading where the engine and the reference
//! knowingly differ (docs/interpretations; the nversion-layers-2 report's table). They are
//! counted apart from unexplained disagreements, so a run's "disagree" count is the signal.

use super::Mismatch;
use serde_json::Value as J;

fn object<'a>(state: &'a J, id: &str) -> Option<&'a J> {
    state["objects"]
        .as_array()?
        .iter()
        .find(|o| o["id"].as_str() == Some(id))
}

/// The objects whose "full text" the object's own abilities give it (612.6).
fn full_text_sources<'a>(state: &'a J, o: &'a J) -> Vec<&'a J> {
    let mut out = Vec::new();
    for a in o["printed"]["abilities"].as_array().into_iter().flatten() {
        for e in a["effects"].as_array().into_iter().flatten() {
            for m in e["mods"].as_array().into_iter().flatten() {
                if let Some(of) = m["full_text"]["of"].as_str() {
                    if let Some(x) = object(state, of) {
                        out.push(x);
                    }
                }
            }
        }
    }
    out
}

/// The register id of the reading that explains this disagreement, if one does.
pub fn reading(state: &J, m: &Mismatch) -> Option<&'static str> {
    let o = object(state, &m.object)?;
    // Volrath's Shapeshifter taking the full text of a card with no mana cost: the engine
    // keeps its own mana cost (the 2004 ruling), the reference takes none (612.6's words),
    // so their colors differ.
    if (m.field == "colors" || m.field == "copiable.colors")
        && full_text_sources(state, o)
            .iter()
            .any(|x| x["printed"].get("mana_cost").is_none())
    {
        return Some("full-text-undefined-mana-cost");
    }
    // Harness limitation, not a reading: one sentence compiled into several abilities that
    // share its text (Naked Singularity's five land-type replacements, a "protection from
    // white and from black" pair); a text change rewrites the words of the one ability whose
    // compiled form has the word, while the reference rewrites every ability whose name has
    // it. Same number of abilities on both sides, on an object a text change affects.
    if m.field == "abilities"
        && m.engine.as_array().map(Vec::len) == m.reference.as_array().map(Vec::len)
        && text_changed(state, &m.object)
    {
        return Some("harness: text shared by abilities compiled from one sentence");
    }
    // Harness limitation: a condition the reference can't evaluate is given as a constant
    // this engine evaluates on the final characteristics; one that held as the effect
    // started and stopped holding later in the computation (reading 2, register
    // `started-effect-continues-after-its-condition-stops`) reads false at the end.
    if matches!(m.field.as_str(), "abilities" | "power" | "toughness")
        && o["printed"].to_string().contains("{\"const\":false}")
    {
        return Some("harness: condition given as a constant evaluated at the end");
    }
    // A static ability's subtypes (or every creature type) given to an object while it
    // lacked the card type, which a later effect in layer 4 gives it: the engine checks
    // 205.3d at the end of layer 4 for static abilities, the reference as the subtype is
    // added. Recognized by the engine having more (creature) types than the reference on an
    // object that wasn't a creature throughout layer 4.
    if (m.field == "all_creature_types" && m.engine == J::Bool(true))
        || (m.field == "subtypes" && superset(&m.engine, &m.reference))
    {
        let printed_creature = o["printed"]["card_types"]
            .as_array()
            .is_some_and(|v| v.iter().any(|t| t == "creature"));
        if !printed_creature || removes_creature_somewhere(state) {
            return Some("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
        }
    }
    None
}

fn superset(a: &J, b: &J) -> bool {
    let (Some(a), Some(b)) = (a.as_array(), b.as_array()) else {
        return false;
    };
    a.len() > b.len() && b.iter().all(|x| a.contains(x))
}

/// Whether some effect in the state removes the creature card type ("isn't a creature",
/// setting card types).
fn removes_creature_somewhere(state: &J) -> bool {
    let text = state.to_string();
    text.contains("\"remove_card_types\":[\"creature\"") || text.contains("\"set_card_types\"")
}

/// Whether a resolved text-changing effect affects the object.
fn text_changed(state: &J, id: &str) -> bool {
    state["effects"].as_array().into_iter().flatten().any(|e| {
        e["mods"]
            .as_array()
            .into_iter()
            .flatten()
            .any(|m| m.get("text_swap").is_some())
            && e["affects"]["objects"]
                .as_array()
                .is_some_and(|v| v.iter().any(|x| x.as_str() == Some(id)))
    })
}
