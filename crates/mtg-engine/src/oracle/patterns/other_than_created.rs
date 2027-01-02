//! "Create a token that's a copy of it, except it's a Nightmare in addition to its other
//! types. Then exile all other Nightmare tokens you control." (Abyssal Harvester), "Create
//! a 2/2 colorless Wizard Soldier creature token named Cadet, then put a +1/+1 counter on
//! each other Wizard token you control." (Command the Stage): right after an instruction
//! that creates tokens, "all other [tokens]" are the tokens other than the ones just
//! created, not other than the ability's source (which the source, not being one of those
//! tokens, would leave meaningless). Only for a class of tokens:
//! "all other nontoken creatures" can't mean other than new tokens, so it keeps its usual
//! sense (other than the source).

use super::FollowupPattern;
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::*;

/// Whether only tokens match `f` ("Nightmare tokens you control"), as opposed to a
/// filter that merely mentions tokens ("nontoken creatures").
fn only_tokens(f: &Filter) -> bool {
    match f {
        Filter::Token => true,
        Filter::And(v) => v.iter().any(only_tokens),
        Filter::Or(v) => !v.is_empty() && v.iter().all(only_tokens),
        _ => false,
    }
}

/// `e` with "other", in each description that only tokens match, read as "other than the
/// tokens just created"; `None` if it has none.
fn other_than_created(e: &Effect) -> Option<Effect> {
    use serde_json::Value as J;
    fn walk(v: J, changed: &mut bool) -> J {
        let v = match v {
            // An ability given to an object has an "other" of its own.
            J::Object(m) if m.contains_key("kind") && m.contains_key("text") => J::Object(m),
            J::Object(m) => J::Object(m.into_iter().map(|(k, x)| (k, walk(x, changed))).collect()),
            J::Array(a) => J::Array(a.into_iter().map(|x| walk(x, changed)).collect()),
            v => v,
        };
        if v.get("And").is_none() {
            return v;
        }
        let Ok(Filter::And(mut parts)) = serde_json::from_value(v.clone()) else {
            return v;
        };
        let n = parts.len();
        parts.retain(|p| !matches!(p, Filter::Other));
        if parts.len() == n || !parts.iter().any(only_tokens) {
            return v;
        }
        *changed = true;
        parts.push(Filter::not(Filter::In(Box::new(Sel::Var(vars::CREATED)))));
        serde_json::to_value(Filter::And(parts)).unwrap_or(v)
    }
    let mut changed = false;
    let json = walk(serde_json::to_value(e).ok()?, &mut changed);
    changed.then(|| serde_json::from_value(json).ok()).flatten()
}

/// "Exile all other Nightmare tokens you control", "put a +1/+1 counter on each other
/// Wizard token you control", after an instruction that creates tokens.
fn f_other_tokens(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let l = end(l);
    let l = l.strip_prefix("then ").unwrap_or(l);
    if ![" all other ", " each other "]
        .iter()
        .any(|w| l.contains(w))
    {
        return false;
    }
    // "Create a 1/1 ... token and a Food token": `vars::CREATED` would hold only the last
    // kind, so "other" than both can't be said with it.
    if super::tokens_copies_create::last_create(prev).is_none()
        || super::tokens_copies_create::several_kinds(prev)
    {
        return false;
    }
    let targets = b.targets.len();
    // (What a pattern that doesn't apply changed in `b` is undone by its caller.)
    let Some(e) = parse_clause(l, b).filter(|_| b.targets.len() == targets) else {
        return false;
    };
    let Some(e) = other_than_created(&e) else {
        return false;
    };
    let old = std::mem::replace(prev, Effect::Noop);
    *prev = Effect::seq(vec![old, e]);
    true
}

inventory::submit! { FollowupPattern { name: "token grammar: all other tokens after creating tokens", priority: 60, apply: f_other_tokens } }

#[cfg(test)]
mod tests {
    use crate::ability::*;
    use crate::oracle::{compile, CompileContext};
    use crate::types::TypeLine;

    /// The filters of the "all [objects]" the compiled text exiles or destroys.
    fn removal_filters(text: &str) -> Vec<Filter> {
        let tl = TypeLine::parse("Creature — Demon Warlock");
        let ctx = CompileContext {
            card_name: "Test",
            full_name: "Test",
            type_line: &tl,
            layout: crate::card::Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: Some("3"),
            toughness: Some("3"),
        };
        let c = compile(text, &ctx);
        assert!(c.unsupported.is_empty(), "{text}: {:?}", c.unsupported);
        let json = serde_json::to_value(&c.abilities).unwrap();
        let mut out = Vec::new();
        fn walk(v: &serde_json::Value, out: &mut Vec<Filter>) {
            match v {
                serde_json::Value::Object(m) => {
                    for (k, x) in m {
                        if matches!(k.as_str(), "Exile" | "Destroy") {
                            if let Some(f) = x.get("what").and_then(|w| w.get("All")) {
                                out.push(serde_json::from_value(f.clone()).unwrap());
                            }
                        }
                        walk(x, out);
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
                _ => {}
            }
        }
        walk(&json, &mut out);
        out
    }

    fn mentions(f: &Filter, what: &Filter) -> bool {
        serde_json::to_string(f).is_ok_and(|s| s.contains(&serde_json::to_string(what).unwrap()))
    }

    #[test]
    fn other_than_the_tokens_just_created() {
        let not_created = Filter::not(Filter::In(Box::new(Sel::Var(vars::CREATED))));
        // A class of tokens: other than the new token.
        let f = removal_filters(
            "{T}: Create a 1/1 black Nightmare creature token. Then exile all other Nightmare tokens you control.",
        );
        assert_eq!(f.len(), 1);
        assert!(mentions(&f[0], &not_created) && !mentions(&f[0], &Filter::Other));
        // "Each other", in another instruction of the same sentence.
        let f = removal_filters(
            "{T}: Create a 1/1 black Nightmare creature token, then destroy each other Nightmare token you control.",
        );
        assert_eq!(f.len(), 1);
        assert!(mentions(&f[0], &not_created) && !mentions(&f[0], &Filter::Other));
        // "Nontoken" creatures can't be other than the new token: other than the source.
        let f = removal_filters(
            "{T}: Create a 1/1 black Nightmare creature token. Then destroy all other nontoken creatures.",
        );
        assert_eq!(f.len(), 1);
        assert!(!mentions(&f[0], &not_created), "{:?}", f[0]);
    }
}
