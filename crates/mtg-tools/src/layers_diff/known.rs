//! Disagreements explained by a registered reading where the engine and the reference
//! knowingly differ (docs/interpretations; the nversion-layers-2 report's table), or by a
//! named limitation of the harness. They are counted apart from unexplained disagreements,
//! so a run's "disagree" count is the signal.
//!
//! Each explanation is recognized by the exact shape of the difference the reading or
//! limitation produces, not by the board alone, so another disagreement on the same object
//! (another field, or the same field differing in another way) stays unexplained.
//! `mtg-tools layers-diff --show-known` prints every explained disagreement for audit.

use super::Mismatch;
use mtg_layers_ref::ComputedState;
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

/// A field's value as a list of lowercase strings.
fn list(v: &J) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str())
                .map(str::to_lowercase)
                .collect()
        })
        .unwrap_or_default()
}

/// The multiset differences `a − b` and `b − a`.
fn differences(a: &[String], b: &[String]) -> (Vec<String>, Vec<String>) {
    let mut only_b = b.to_vec();
    let mut only_a = Vec::new();
    for x in a {
        match only_b.iter().position(|y| y == x) {
            Some(i) => {
                only_b.remove(i);
            }
            None => only_a.push(x.clone()),
        }
    }
    (only_a, only_b)
}

/// The continuous effects of static abilities in the state: those of the objects' printed
/// abilities (and of the abilities those grant) and the listed `static` effects (with the
/// abilities they grant). `resolved`: also the listed resolved effects.
fn static_effects(state: &J, resolved: bool) -> Vec<&J> {
    fn walk<'a>(abilities: &'a J, out: &mut Vec<&'a J>) {
        for a in abilities.as_array().into_iter().flatten() {
            for e in a["effects"].as_array().into_iter().flatten() {
                out.push(e);
                for m in e["mods"].as_array().into_iter().flatten() {
                    walk(&m["add_abilities"], out);
                }
            }
        }
    }
    let mut out = Vec::new();
    for o in state["objects"].as_array().into_iter().flatten() {
        walk(&o["printed"]["abilities"], &mut out);
    }
    for e in state["effects"].as_array().into_iter().flatten() {
        if resolved || e["kind"] == "static" {
            out.push(e);
        }
        for m in e["mods"].as_array().into_iter().flatten() {
            walk(&m["add_abilities"], &mut out);
        }
    }
    out
}

/// The register id of the reading (or the name of the harness limitation) that explains
/// this disagreement, if one does.
pub fn reading(state: &J, computed: &ComputedState, m: &Mismatch) -> Option<&'static str> {
    let o = object(state, &m.object)?;
    if full_text_undefined_mana_cost(state, o, m) {
        return Some("full-text-undefined-mana-cost");
    }
    if text_shared_by_abilities(state, o, m) {
        return Some("harness: text shared by abilities compiled from one sentence");
    }
    if condition_constant_at_the_end(state, m) {
        return Some("harness: condition given as a constant evaluated at the end");
    }
    if subtype_given_before_the_card_type(state, computed, o, m) {
        return Some("subtype-gained-only-if-it-corresponds-as-the-effect-begins");
    }
    None
}

/// Volrath's Shapeshifter taking the full text of a card with no mana cost: the engine
/// keeps its own mana cost (the 2004 ruling, register `full-text-undefined-mana-cost`), the
/// reference takes none (612.6's words). Recognized when the engine's colors are exactly
/// the reference's plus those of the object's own mana cost.
fn full_text_undefined_mana_cost(state: &J, o: &J, m: &Mismatch) -> bool {
    if m.field != "colors"
        || !full_text_sources(state, o)
            .iter()
            .any(|x| x["printed"].get("mana_cost").is_none())
    {
        return false;
    }
    let own: Vec<String> = o["printed"]["mana_cost"]
        .as_str()
        .map(mtg_layers_ref::mana::colors)
        .unwrap_or_default()
        .iter()
        .filter_map(|c| serde_json::to_value(c).ok())
        .filter_map(|c| c.as_str().map(str::to_lowercase))
        .collect();
    let mut expected = list(&m.reference);
    for c in own {
        if !expected.contains(&c) {
            expected.push(c);
        }
    }
    expected.sort();
    let mut engine = list(&m.engine);
    engine.sort();
    engine != list(&m.reference) && engine == expected
}

/// Harness limitation, not a reading: one sentence compiled into several abilities that
/// share its text (Naked Singularity's five land-type replacements); a text change rewrites
/// the words of the abilities whose compiled form has the word, while the reference
/// rewrites every ability whose name has it. Recognized when a resolved text change affects
/// the object and the two differ only in that: as many abilities on each side, each of the
/// engine's a text several of the object's printed abilities share, each of the reference's
/// a changed text (not printed) that the engine gives one of those abilities too.
fn text_shared_by_abilities(state: &J, o: &J, m: &Mismatch) -> bool {
    if m.field != "abilities" || !text_changed(state, &m.object) {
        return false;
    }
    let printed: Vec<String> = o["printed"]["abilities"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|a| a["name"].as_str().map(str::to_lowercase))
        .collect();
    let count = |v: &[String], n: &String| v.iter().filter(|x| *x == n).count();
    let engine = list(&m.engine);
    let (engine_only, reference_only) = differences(&engine, &list(&m.reference));
    !engine_only.is_empty()
        && engine_only.len() == reference_only.len()
        && engine_only
            .iter()
            .all(|n| count(&printed, n) > 1 && count(&engine_only, n) < count(&printed, n))
        && reference_only
            .iter()
            .all(|n| count(&printed, n) == 0 && engine.contains(n))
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

/// Harness limitation: a condition the reference can't evaluate is given as a constant this
/// engine evaluates on the final characteristics; one that held as its effect started and
/// stopped holding later in the computation (reading 2, register
/// `started-effect-continues-after-its-condition-stops`) reads false at the end, so the
/// engine has what that effect gives and the reference doesn't. Recognized when the engine
/// has more and the difference is exactly what effects with a `false` constant condition
/// give: abilities they add, or a power/toughness bonus that some of their fixed P/T
/// modifications add up to.
fn condition_constant_at_the_end(state: &J, m: &Mismatch) -> bool {
    let effects: Vec<&J> = static_effects(state, false)
        .into_iter()
        .filter(|e| e["condition"] == serde_json::json!({ "const": false }))
        .collect();
    if effects.is_empty() {
        return false;
    }
    let mods = || {
        effects
            .iter()
            .flat_map(|e| e["mods"].as_array().into_iter().flatten())
    };
    match m.field.as_str() {
        "abilities" => {
            let (engine_only, reference_only) = differences(&list(&m.engine), &list(&m.reference));
            let granted: Vec<String> = mods()
                .flat_map(|x| x["add_abilities"].as_array().into_iter().flatten())
                .filter_map(|a| a["name"].as_str().map(str::to_lowercase))
                .collect();
            reference_only.is_empty()
                && !engine_only.is_empty()
                && engine_only.iter().all(|n| granted.contains(n))
        }
        "power" | "toughness" => {
            let (Some(e), Some(r)) = (m.engine.as_i64(), m.reference.as_i64()) else {
                return false;
            };
            let bonuses: Vec<i64> = mods()
                .filter_map(|x| x["modify_pt"][m.field.as_str()].as_i64())
                .collect();
            // Some nonempty subset of the bonuses adds up to the difference.
            let n = bonuses.len().min(12);
            (1u32..1 << n).any(|mask| {
                (0..n)
                    .filter(|i| mask & (1 << i) != 0)
                    .map(|i| bonuses[i])
                    .sum::<i64>()
                    == e - r
            })
        }
        _ => false,
    }
}

/// A static ability's creature types (or every creature type) given to an object while it
/// lacked the creature card type, which a later effect in layer 4 gives it: the engine
/// checks 205.3d at the end of layer 4 for static abilities (register
/// `subtype-gained-only-if-it-corresponds-as-the-effect-begins`: "Static abilities and
/// characteristic-defining abilities aren't affected (205.3d is applied to them
/// continuously, as before)"), the reference as the subtype is added (its reading 11).
/// Recognized when the engine has only extra creature types (or is every creature type), the
/// object is a creature at the end for the reference too, it wasn't one throughout layer 4
/// (not printed as one, or some effect removes the creature card type), and a static
/// ability's effect in the state gives those creature types.
fn subtype_given_before_the_card_type(
    state: &J,
    computed: &ComputedState,
    o: &J,
    m: &Mismatch,
) -> bool {
    let extra: Vec<String> = match m.field.as_str() {
        "all_creature_types" if m.engine == J::Bool(true) => vec![],
        "subtypes" => {
            let (engine_only, reference_only) = differences(&list(&m.engine), &list(&m.reference));
            if !reference_only.is_empty()
                || engine_only.is_empty()
                || !engine_only
                    .iter()
                    .all(|s| mtg_engine::types::is_creature_type(&super::capital(s)))
            {
                return false;
            }
            engine_only
        }
        _ => return false,
    };
    let creature_at_the_end = computed
        .get(&m.object)
        .is_some_and(|c| c.is(mtg_layers_ref::model::CardType::Creature));
    if !creature_at_the_end {
        return false;
    }
    let printed_creature = o["printed"]["card_types"]
        .as_array()
        .is_some_and(|v| v.iter().any(|t| t == "creature"));
    if printed_creature && !removes_creature_somewhere(state) {
        return false;
    }
    static_effects(state, false).iter().any(|e| {
        e["mods"].as_array().into_iter().flatten().any(|x| {
            if extra.is_empty() {
                x == "all_creature_types"
            } else {
                let given = list(&x["add_types"]["subtypes"]);
                extra.iter().all(|s| given.contains(s))
            }
        })
    })
}

/// Whether some effect in the state removes the creature card type ("isn't a creature",
/// setting card types).
fn removes_creature_somewhere(state: &J) -> bool {
    let text = state.to_string();
    text.contains("\"remove_card_types\":[\"creature\"") || text.contains("\"set_card_types\"")
}

#[cfg(test)]
mod tests {
    use super::super::{compare, stress};
    use serde_json::{json, Value as J};

    /// The exported state and observed values of a stress board.
    fn board(label: &str) -> (J, J) {
        let (_, build) = stress::boards()
            .into_iter()
            .find(|(l, _)| *l == label)
            .expect("stress board");
        let mut t = mtg_engine::testing::TestGame::new(2);
        build(&mut t);
        t.g.recompute();
        let x = mtg_engine::layers_export::export(&t.g).expect("exported");
        (x.state, x.observed)
    }

    fn id_named(observed: &J, name: &str) -> String {
        observed
            .as_object()
            .unwrap()
            .iter()
            .find(|(_, o)| o["name"] == name)
            .map(|(k, _)| k.clone())
            .expect("object")
    }

    /// Each reading explains its own board.
    #[test]
    fn the_readings_explain_their_boards() {
        for (label, id) in [
            (
                "Volrath's Shapeshifter on Dryad Arbor",
                "full-text-undefined-mana-cost",
            ),
            (
                "reading 11: every creature type given to a noncreature",
                "subtype-gained-only-if-it-corresponds-as-the-effect-begins",
            ),
        ] {
            let (state, observed) = board(label);
            let out = compare(&state, &observed).unwrap();
            assert!(out.mismatches.is_empty(), "{label}: {:?}", out.mismatches);
            assert!(!out.known.is_empty() && out.known.iter().all(|(_, r)| *r == id));
        }
    }

    /// The engine's earlier dependency-loop order (Blood Moon before Prismatic Omen, then Life
    /// and Limb: every basic land type) is not explained away as a subtype reading: the
    /// extra subtypes are land types.
    #[test]
    fn extra_land_types_are_not_explained() {
        let (state, mut observed) =
            board("reading 5b: a dependency loop waits for an effect outside it");
        let trop = id_named(&observed, "Tropical Island");
        observed[&trop]["subtypes"] = json!([
            "Forest",
            "Island",
            "Mountain",
            "Plains",
            "Saproling",
            "Swamp"
        ]);
        let out = compare(&state, &observed).unwrap();
        assert!(out.known.is_empty(), "{:?}", out.known);
        assert!(out
            .mismatches
            .iter()
            .any(|m| m.object == trop && m.field == "subtypes"));
    }

    /// Volrath's Shapeshifter's colors differing otherwise than by its own mana cost's.
    #[test]
    fn other_color_differences_on_the_shapeshifter_are_not_explained() {
        let (state, mut observed) = board("Volrath's Shapeshifter on Dryad Arbor");
        let id = id_named(&observed, "Dryad Arbor");
        observed[&id]["colors"] = json!(["blue"]);
        let out = compare(&state, &observed).unwrap();
        assert!(out.known.is_empty(), "{:?}", out.known);
        assert_eq!(out.mismatches.len(), 1);
    }

    /// Heliod with every creature type is explained; an extra noncreature subtype isn't.
    #[test]
    fn only_creature_types_are_explained_by_the_subtype_reading() {
        let label = "reading 11: every creature type given to a noncreature";
        let (state, mut observed) = board(label);
        let id = id_named(&observed, "Heliod, God of the Sun");
        observed[&id]["subtypes"] = json!(["Aura"]);
        let out = compare(&state, &observed).unwrap();
        assert!(out
            .mismatches
            .iter()
            .any(|m| m.object == id && m.field == "subtypes"));
    }
}
