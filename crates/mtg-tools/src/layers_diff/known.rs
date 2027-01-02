//! Disagreements explained by a registered reading where the engine and the reference
//! knowingly differ (docs/interpretations; the nversion-layers-2 report's table), or by a
//! named limitation of the harness. They are counted apart from unexplained disagreements,
//! so a run's "disagree" count is the signal.
//!
//! Each explanation is recognized by the exact shape of the difference the reading or
//! limitation produces, not by the board alone, so another disagreement on the same object
//! (another field, or the same field differing in another way) stays unexplained.
//! `mtg-tools layers-diff --show-known` prints every explained disagreement for audit.
//!
//! nversion-layers-3 removed the explanation "condition given as a constant evaluated at
//! the end" (abilities or P/T bonuses of effects whose condition the export gave as a
//! `false` constant): once the condition it was written for (Conditional Aerialist's "a
//! creature with power 4 or greater") was translated, it explained nothing real, and it
//! had hidden a translation bug of that round (a granted blitz built without its cost, so
//! its "blitz cost was paid" condition read false). Such a difference is now unexplained.

use super::Mismatch;
use mtg_layers_ref::ComputedState;
use serde_json::Value as J;

fn object<'a>(state: &'a J, id: &str) -> Option<&'a J> {
    state["objects"]
        .as_array()?
        .iter()
        .find(|o| o["id"].as_str() == Some(id))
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
/// abilities (and of the abilities those grant), those of the abilities copy effects give
/// ("except it has changeling" included) and the listed `static` effects (with the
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
            walk(&m["copy"]["values"]["abilities"], &mut out);
            walk(&m["copy"]["except"]["add_abilities"], &mut out);
        }
    }
    out
}

/// The register id of the reading (or the name of the harness limitation) that explains
/// this disagreement, if one does. `observed`: what the engine computed.
pub fn reading(
    state: &J,
    observed: &J,
    computed: &ComputedState,
    m: &Mismatch,
) -> Option<&'static str> {
    let o = object(state, &m.object)?;
    if text_shared_by_abilities(state, o, m) {
        return Some("harness: text shared by abilities compiled from one sentence");
    }
    if words_the_reference_keeps(state, computed, m) {
        return Some("harness: an irregular plural or a word within a word in a changed text");
    }
    let every_type = observed[&m.object]["all_creature_types"] == J::Bool(true);
    subtype_given_before_the_card_type(state, computed, o, every_type, m)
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

/// Harness limitation, not a reading: the reference changes an ability's text word by word,
/// knowing plurals in "-s" and "[type]walk"; the engine also changes an irregular plural
/// ("Elves") and a word within a word ("nonblack", "islandcycling"; CR 612.2). The text is only
/// for show: what the changed ability does is compared as well. Recognized when the engine's
/// texts are the reference's with those words changed too, by the text changes that the
/// reference itself applied to the object, in their order.
fn words_the_reference_keeps(state: &J, computed: &ComputedState, m: &Mismatch) -> bool {
    use mtg_engine::{oracle::render::plural, text_change::replace_words};
    if m.field != "abilities" {
        return false;
    }
    let changes = text_changes_applied(state, computed, &m.object);
    let (mut engine_only, reference_only) = differences(&list(&m.engine), &list(&m.reference));
    let mut changed: Vec<String> = reference_only
        .into_iter()
        .map(|text| {
            changes.iter().fold(text, |text, (from, to)| {
                let text = replace_words(&text, from, to);
                text.replace(&format!("{to}s").to_lowercase(), &plural(to).to_lowercase())
            })
        })
        .collect();
    engine_only.sort();
    changed.sort();
    !changes.is_empty() && !engine_only.is_empty() && engine_only == changed
}

/// The words (from, to) of the text changes the reference applied to the object, in order.
fn text_changes_applied(state: &J, computed: &ComputedState, id: &str) -> Vec<(String, String)> {
    let word = |w: &J| {
        let w = w.get("color").or_else(|| w.get("subtype"));
        w.and_then(J::as_str).unwrap_or_default().to_string()
    };
    let mut out = Vec::new();
    for step in &computed.trace {
        if step.layer != "3" || !step.objects.iter().any(|o| o == id) {
            continue;
        }
        // A listed effect, or a static ability's ("object:ability name").
        let listed = state["effects"].as_array().into_iter().flatten();
        let mut effects: Vec<&J> = listed.filter(|e| e["id"] == step.effect.as_str()).collect();
        if let Some((source, name)) = step.effect.split_once(':') {
            let abilities = object(state, source).map(|o| &o["printed"]["abilities"]);
            for a in abilities.and_then(J::as_array).into_iter().flatten() {
                if a["name"] == name {
                    effects.extend(a["effects"].as_array().into_iter().flatten());
                }
            }
        }
        for e in effects {
            for x in e["mods"].as_array().into_iter().flatten() {
                if let Some(swap) = x.get("text_swap") {
                    out.push((word(&swap["from"]), word(&swap["to"])));
                }
            }
        }
    }
    out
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

/// Creature types (or every creature type) given to an object while it lacked the creature
/// card type, which a later effect in layer 4 gives it: the engine checks 205.3d at the end
/// of layer 4, the reference as the subtype is added (its reading 11). The registered reading
/// is `subtype-gained-only-if-it-corresponds-as-the-effect-begins`, whatever gives them:
/// * a static ability ("Static abilities and characteristic-defining abilities aren't affected
///   (205.3d is applied to them continuously, as before)");
/// * a resolved effect, one that says what a permanent it returned "is" included ("keeps
///   following 205.3d continuously": the object was a creature as the effect began, or the
///   engine wouldn't have those types in the effect).
///
/// Recognized when the engine has only extra creature types (or is every creature type: then
/// the ones the object has besides aren't compared, and only the reference shows them), the
/// object is a creature at the end for the reference too, it wasn't one throughout layer 4
/// (not printed as one, or some effect removes the creature card type), and an effect in the
/// state gives those creature types: a static ability's, or a resolved one on that object.
fn subtype_given_before_the_card_type(
    state: &J,
    computed: &ComputedState,
    o: &J,
    every_type: bool,
    m: &Mismatch,
) -> Option<&'static str> {
    let extra: Vec<String> = match m.field.as_str() {
        "all_creature_types" if m.engine == J::Bool(true) => vec![],
        "subtypes" => {
            let (engine_only, reference_only) = differences(&list(&m.engine), &list(&m.reference));
            let creature_types =
                |v: &[String]| !v.is_empty() && v.iter().all(|s| super::is_creature_type(s));
            if every_type && engine_only.is_empty() && creature_types(&reference_only) {
                vec![]
            } else if reference_only.is_empty() && creature_types(&engine_only) {
                engine_only
            } else {
                return None;
            }
        }
        _ => return None,
    };
    let creature_at_the_end = computed
        .get(&m.object)
        .is_some_and(|c| c.is(mtg_layers_ref::model::CardType::Creature));
    if !creature_at_the_end {
        return None;
    }
    let printed_creature = o["printed"]["card_types"]
        .as_array()
        .is_some_and(|v| v.iter().any(|t| t == "creature"));
    if printed_creature && !removes_creature_somewhere(state) {
        return None;
    }
    let gives_them = |e: &J| {
        e["mods"].as_array().into_iter().flatten().any(|x| {
            if extra.is_empty() {
                x == "all_creature_types"
            } else {
                let given = list(&x["add_types"]["subtypes"]);
                extra.iter().all(|s| given.contains(s))
            }
        })
    };
    let mut effects = state["effects"].as_array().into_iter().flatten();
    let resolved = effects.any(|e| {
        e["kind"] != "static"
            && list(&e["affects"]["objects"]).contains(&m.object.to_lowercase())
            && gives_them(e)
    });
    (resolved || static_effects(state, false).into_iter().any(gives_them))
        .then_some("subtype-gained-only-if-it-corresponds-as-the-effect-begins")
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
                "reading 11: every creature type given to a noncreature",
                "subtype-gained-only-if-it-corresponds-as-the-effect-begins",
            ),
            (
                "reading 11: a creature land made an Angel, animated again",
                "subtype-gained-only-if-it-corresponds-as-the-effect-begins",
            ),
            (
                "reading 11: a God returned as a Zombie, animated by Opalescence",
                "subtype-gained-only-if-it-corresponds-as-the-effect-begins",
            ),
            (
                "reading 11: a land that has changeling as a copy, animated",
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

    /// Boards on which the engine follows readings the user changed on Dec 23, as the
    /// reference does: nothing to explain.
    #[test]
    fn the_engine_and_the_reference_agree_on_readings_changed_since() {
        for label in [
            "Volrath's Shapeshifter on Dryad Arbor",
            "Angry Mob and Gaea's Liege under an older Godhead of Awe",
            "Bludgeon Brawl and other artifact types",
        ] {
            let (state, observed) = board(label);
            let out = compare(&state, &observed).unwrap();
            assert!(out.mismatches.is_empty(), "{label}: {:?}", out.mismatches);
            assert!(out.known.is_empty(), "{label}: {:?}", out.known);
        }
    }

    /// The Shapeshifter keeping its own mana cost's blue (the engine's reading until Dec 23,
    /// register `full-text-undefined-mana-cost`) isn't explained away.
    #[test]
    fn color_differences_on_the_shapeshifter_are_not_explained() {
        let (state, mut observed) = board("Volrath's Shapeshifter on Dryad Arbor");
        let id = id_named(&observed, "Dryad Arbor");
        observed[&id]["colors"] = json!(["blue", "green"]);
        let out = compare(&state, &observed).unwrap();
        assert!(out.known.is_empty(), "{:?}", out.known);
        assert_eq!(out.mismatches.len(), 1);
    }

    /// What an effect with a `false` constant condition gives, which the engine has and the
    /// reference doesn't, isn't explained away (it was, as "condition given as a constant
    /// evaluated at the end", until nversion-layers-3's review).
    #[test]
    fn abilities_of_an_effect_with_a_false_constant_condition_are_not_explained() {
        let (mut state, mut observed) = board("Necrotic Ooze and Mirror Box");
        let bear = id_named(&observed, "Grizzly Bears");
        let o = state["objects"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|o| o["id"] == bear.as_str())
            .unwrap();
        o["printed"]["abilities"]
            .as_array_mut()
            .unwrap()
            .push(json!({
                "name": "As long as it's your turn, this creature has flying.",
                "effects": [{
                    "affects": "source",
                    "condition": { "const": false },
                    "mods": [{ "add_abilities": [{ "name": "Flying" }] }]
                }]
            }));
        let abilities = observed[&bear]["abilities"].as_array_mut().unwrap();
        abilities.push(json!(
            "As long as it's your turn, this creature has flying."
        ));
        abilities.push(json!("Flying"));
        let out = compare(&state, &observed).unwrap();
        assert!(out.known.is_empty(), "{:?}", out.known);
        assert!(out
            .mismatches
            .iter()
            .any(|m| m.object == bear && m.field == "abilities"));
    }

    /// Boards on which the engine's text of an ability has a changed irregular plural or a changed
    /// word within a word, which the reference's text keeps.
    fn reworded(card: &str, spell: &str, words: [usize; 2]) -> (J, J) {
        use mtg_engine::decision::Answer;
        use mtg_engine::testing::*;
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, card);
        t.lands(P0, "Island", 1);
        for i in words {
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
        }
        let spell = t.hand(P0, spell);
        t.cast(P0, spell).target(c).go();
        t.resolve_all();
        t.g.recompute();
        let x = mtg_engine::layers_export::export(&t.g).expect("exported");
        (x.state, x.observed)
    }

    #[test]
    fn changed_words_the_reference_keeps_in_a_text_are_explained() {
        use mtg_engine::text_change::color_words;
        use mtg_engine::types::subtype_lists;
        let harness = "harness: an irregular plural or a word within a word in a changed text";
        // Goblin King's own type is offered first; the word changed isn't offered again.
        let types = subtype_lists().creature.iter();
        let elf = types.filter(|s| *s != "Goblin").position(|s| s == "Elf");
        let colors = color_words();
        let black = colors.iter().position(|x| x == "black").unwrap();
        let mut others = colors.iter().filter(|x| *x != "black");
        let green = others.position(|x| x == "green");
        for (card, spell, words, text) in [
            (
                "Goblin King",
                "Artificial Evolution",
                [0, elf.unwrap()],
                "Other Elves get +1/+1 and have mountainwalk.",
            ),
            (
                "Ascendant Evincar",
                "Sleight of Mind",
                [black, green.unwrap()],
                "Nongreen creatures get -1/-1.",
            ),
        ] {
            let (state, mut observed) = reworded(card, spell, words);
            let id = id_named(&observed, card);
            let out = compare(&state, &observed).unwrap();
            assert!(out.mismatches.is_empty(), "{card}: {:?}", out.mismatches);
            assert!(out.known.iter().all(|(_, r)| *r == harness), "{card}");
            assert!(!out.known.is_empty(), "{card}");
            // Another text than the changed one isn't explained.
            let abilities = observed[&id]["abilities"].as_array_mut().unwrap();
            let own = abilities.iter_mut().find(|a| **a == text).unwrap();
            *own = json!(text.replace("+1/+1", "+2/+2").replace("-1/-1", "-2/-2"));
            let out = compare(&state, &observed).unwrap();
            assert!(out.known.is_empty(), "{card}: {:?}", out.known);
            assert_eq!(out.mismatches.len(), 1, "{card}");
        }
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
