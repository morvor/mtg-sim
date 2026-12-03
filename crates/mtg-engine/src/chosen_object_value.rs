//! [`crate::ability::Value::OfChosen`]: "the [characteristic] of a [object]" naming one object picked from
//! several ("the mana value of a commander you own on the battlefield or in the command
//! zone", Stinging Study). Its controller chooses the object as the effect resolves (CR
//! 608.2d: "If an effect of a spell or ability offers any choices other than choices
//! already made as part of casting the spell, activating the ability, or otherwise putting
//! the spell or ability on the stack, the player announces these while applying the
//! effect."; with two commanders, CR 702.124e: "If an effect refers to your commander
//! while you have two commanders, it refers to either one."), and the value is a
//! characteristic of that object. Stinging
//! Study's ruling (2021-04-16): "If you own multiple commanders on the battlefield and/or in
//! the command zone, you choose one of them as Stinging Study resolves to determine the
//! value of X." Decided by the user, Nov 10 (interpretation `a-commander-you-own-is-chosen`).
//!
//! Values are evaluated without changing the game ([`Game::eval_value`]), so the choice is
//! made first, by the instruction that defines X ("where X is ...", the shape every such
//! card has: [`crate::ability::Effect::StoreValue`], [`crate::ability::Effect::SetX`]), which calls [`choose`]; the chosen
//! object is kept in the resolution's context under the value's `store`. Evaluated before
//! the choice is made (a preview, or a value no instruction chose for), the value is that
//! of the first candidate, the default answer (policy `default-first-listed-choice`).
//!
//! Each value is its own choice: "Draw X cards, where X is the power of a creature you
//! control. Then you gain X life, where X is the toughness of a creature you control." asks
//! twice, and the creatures may differ (each "a creature" is an object of its own, CR
//! 608.2d's choices made as each instruction is applied). [`number_and_hoist`], a pass over
//! a face's compiled abilities, gives each value a store of its own numbered by its
//! position in the ability (the same from one compile to the next, unlike a counter kept
//! while parsing, which would count parse attempts that were dropped), and puts a choice
//! before each instruction that evaluates such a value itself ("deals damage equal to the
//! power of a creature you control", a value compiled into its instruction): a
//! [`crate::ability::Effect::StoreValue`] of the value under its own store
//! ([`is_choice_marker`]), which the renderer words as the "where X is" it amounts to.
//! Register entry
//! `of-chosen-values-chosen-separately`.

use crate::ability::{vars, Ability, AbilityDef, Effect, Filter, Value, Var};
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;

/// The value of `of` for the object chosen for `store`, or for the first candidate while
/// none is chosen; 0 with no candidate.
pub fn eval(g: &Game, filter: &Filter, of: &Value, store: Var, ctx: &Ctx) -> i64 {
    let chosen = ctx
        .vars
        .get(&store)
        .and_then(|v| v.iter().find_map(|e| e.object()))
        .or_else(|| g.objects_matching(filter, ctx).first().copied());
    chosen.map_or(0, |o| g.eval_value(of, &crate::relational::testing(ctx, o)))
}

/// Makes the choices of the [`crate::ability::Value::OfChosen`] values in `v` that aren't made yet: the
/// controller chooses one of the objects each value's filter matches now (the answer is
/// validated by the choice itself; the default is the first candidate), and the choice is
/// kept in `ctx.vars` under the value's `store`. A value with no candidate gets no choice
/// (it evaluates to 0).
pub fn choose(g: &mut Game, v: &Value, ctx: &mut Ctx) {
    for (filter, store) in of_chosen(v) {
        if ctx.vars.contains_key(&store) {
            continue;
        }
        let cands = g.objects_matching(&filter, ctx);
        if cands.is_empty() {
            continue;
        }
        let picked = crate::zones::choose_objects(
            g,
            ctx.controller,
            ctx.source,
            "Choose the object whose characteristic is used",
            cands,
            1,
            1,
        );
        ctx.vars
            .insert(store, picked.into_iter().map(Entity::Object).collect());
    }
}

/// The filters and stores of the `OfChosen` values anywhere in `v`.
fn of_chosen(v: &Value) -> Vec<(Filter, Var)> {
    fn walk(j: &serde_json::Value, out: &mut Vec<(Filter, Var)>) {
        match j {
            serde_json::Value::Object(m) => {
                if let Some(c) = m.get("OfChosen") {
                    if let (Some(f), Some(s)) =
                        (c.get("filter"), c.get("store").and_then(|s| s.as_u64()))
                    {
                        if let Ok(f) = serde_json::from_value::<Filter>(f.clone()) {
                            out.push((f, s as Var));
                        }
                    }
                }
                m.values().for_each(|x| walk(x, out));
            }
            serde_json::Value::Array(a) => a.iter().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    let Ok(j) = serde_json::to_value(v) else {
        return vec![];
    };
    let mut out = Vec::new();
    walk(&j, &mut out);
    out
}

/// How many values of an ability get stores of their own; later ones share the last.
const STORES: Var = 16;

/// Whether `e` is the choice [`number_and_hoist`] puts before an instruction that evaluates
/// an `OfChosen` value itself (a `StoreValue` of the value under the value's own store).
pub fn is_choice_marker(e: &Effect) -> bool {
    matches!(e, Effect::StoreValue { var, value: Value::OfChosen { store, .. } } if var == store)
}

/// Whether the block `text` may hold an `OfChosen` value ("the power of a creature you
/// control"): a cheap test before the abilities are serialized.
fn may_hold(text: &str) -> bool {
    let t = text.to_lowercase();
    t.contains(" of a ") || t.contains(" of an ")
}

/// The pass over a face's compiled abilities described in the module docs: each `OfChosen`
/// value gets the store `CHOSEN_FOR_VALUE + k`, `k` its position in the ability, and an
/// instruction that evaluates one that no instruction defining X chose ([`choose`]) gets
/// a choice put before it.
pub fn number_and_hoist(abilities: &mut [Ability]) {
    for a in abilities.iter_mut() {
        if !may_hold(&a.text) {
            continue;
        }
        let Ok(mut j) = serde_json::to_value(a.as_ref()) else {
            continue;
        };
        let mut k = 0;
        if !number(&mut j, &mut k) {
            continue;
        }
        hoist(&mut j, false);
        if let Ok(new) = serde_json::from_value::<AbilityDef>(j) {
            *a = std::sync::Arc::new(new);
        }
    }
}

type J = serde_json::Value;

/// Numbers the stores of the `OfChosen` values in `j`, in order; whether there was one.
fn number(j: &mut J, k: &mut Var) -> bool {
    let mut any = false;
    match j {
        J::Object(m) => {
            if let Some(J::Object(c)) = m.get_mut("OfChosen") {
                if c.contains_key("store") {
                    c.insert(
                        "store".into(),
                        J::from(vars::CHOSEN_FOR_VALUE + (*k).min(STORES - 1)),
                    );
                    *k += 1;
                    any = true;
                }
            }
            for v in m.values_mut() {
                any |= number(v, k);
            }
        }
        J::Array(a) => {
            for v in a.iter_mut() {
                any |= number(v, k);
            }
        }
        _ => {}
    }
    any
}

/// The keys of object `m` whose values are instructions: the elements of a sequence, the
/// branches of an "if", the effect of a body (an object with targets).
fn effect_keys(m: &serde_json::Map<String, J>) -> Vec<String> {
    let mut out = Vec::new();
    if m.contains_key("effect") && m.contains_key("targets") {
        out.push("effect".to_string());
    }
    out
}

/// Puts the choices before the instructions in `j` (an instruction itself if `at_effect`).
fn hoist(j: &mut J, at_effect: bool) {
    match j {
        J::Object(m) => {
            let effect_keys = effect_keys(m);
            for (key, v) in m.iter_mut() {
                match (key.as_str(), v) {
                    ("Seq", J::Array(a)) => a.iter_mut().for_each(|x| hoist(x, true)),
                    ("If", J::Object(i)) => {
                        for (b, x) in i.iter_mut() {
                            hoist(x, matches!(b.as_str(), "then" | "otherwise"));
                        }
                    }
                    (key, v) => hoist(v, effect_keys.iter().any(|k| k == key)),
                }
            }
        }
        J::Array(a) => a.iter_mut().for_each(|x| hoist(x, false)),
        _ => {}
    }
    if !at_effect {
        return;
    }
    if let J::Object(m) = &*j {
        if ["Seq", "StoreValue", "SetX"]
            .iter()
            .any(|k| m.contains_key(*k))
        {
            return;
        }
    }
    let mut found = Vec::new();
    direct(j, &mut found);
    if found.is_empty() {
        return;
    }
    let mut seq: Vec<J> = found
        .into_iter()
        .map(|c| {
            let store = c
                .get("OfChosen")
                .and_then(|o| o.get("store"))
                .cloned()
                .unwrap_or(J::Null);
            serde_json::json!({ "StoreValue": { "var": store, "value": c } })
        })
        .collect();
    seq.push(std::mem::take(j));
    *j = serde_json::json!({ "Seq": seq });
}

/// The `OfChosen` values in instruction `j` that it evaluates itself: not those of the
/// instructions it holds (a sequence's, an "if"'s branches, a body's).
fn direct(j: &J, out: &mut Vec<J>) {
    match j {
        J::Object(m) => {
            if m.contains_key("OfChosen") {
                out.push(j.clone());
                return;
            }
            let effect_keys = effect_keys(m);
            for (key, v) in m {
                match (key.as_str(), v) {
                    ("Seq", J::Array(_)) => {}
                    ("If", J::Object(i)) => {
                        if let Some(c) = i.get("cond") {
                            direct(c, out);
                        }
                    }
                    (key, _) if effect_keys.iter().any(|k| k == key) => {}
                    (_, v) => direct(v, out),
                }
            }
        }
        J::Array(a) => a.iter().for_each(|x| direct(x, out)),
        _ => {}
    }
}
