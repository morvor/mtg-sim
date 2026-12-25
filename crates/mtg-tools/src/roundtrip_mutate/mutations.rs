//! The changes of one node of a compiled ability, as JSON.
//!
//! Nothing here knows the ability language's types: a changed form that isn't an ability
//! doesn't read back as one and is dropped, and forms that read back alike count once.

use serde_json::{json, Map, Value as J};
use std::collections::BTreeSet;

/// Names of which each may stand where another does (unit variants of one type, or of
/// several that share names).
const GROUPS: &[&[&str]] = &[
    // Objects.
    &[
        "This",
        "TriggerObject",
        "TriggerLki",
        "TriggerOtherObject",
        "TriggerObjects",
        "AttachedTo",
        "Linked",
        "TriggerSpell",
        "AllTargets",
    ],
    // Players.
    &[
        "You",
        "EachOpponent",
        "EachPlayer",
        "EachOtherPlayer",
        "TriggerPlayer",
        "ActivePlayer",
        "DefendingPlayer",
        "AttackingPlayer",
        "Owner",
        "Iterated",
        "ChosenOpponent",
    ],
    // Whose, in a filter or a trigger condition.
    &[
        "You",
        "Opponent",
        "Any",
        "NotYou",
        "TriggerPlayer",
        "Defending",
        "Active",
        "Iterated",
    ],
    &["Eq", "Ne", "Lt", "Le", "Gt", "Ge"],
    // Zones, and places in a library.
    &[
        "Battlefield",
        "Graveyard",
        "Hand",
        "Library",
        "Exile",
        "Stack",
        "Command",
    ],
    &["Top", "Bottom", "BottomRandom", "Shuffled"],
    &["No", "After", "Before"],
    // Qualities.
    &[
        "Any",
        "Permanent",
        "Spell",
        "Card",
        "Token",
        "Tapped",
        "Untapped",
        "Attacking",
        "Blocking",
        "Blocked",
        "Unblocked",
        "Enchanted",
        "Equipped",
        "Modified",
        "FaceDown",
        "Other",
        "Source",
        "PermanentCard",
        "Colorless",
        "Monocolored",
        "Multicolored",
        "Historic",
        "Commander",
        "Copy",
        "DiedThisTurn",
        "EnteredThisTurn",
    ],
    // Durations.
    &[
        "EndOfTurn",
        "Permanent",
        "UntilYourNextTurn",
        "UntilEndOfYourNextTurn",
        "ThisTurn",
        "EndOfCombat",
        "WhileSourceOnBattlefield",
        "WhileYouControlSource",
        "UntilSourceLeavesBattlefield",
    ],
    // When: a step, and when an ability can be activated.
    &[
        "Upkeep",
        "Draw",
        "PrecombatMain",
        "BeginningOfCombat",
        "EndOfCombat",
        "PostcombatMain",
        "End",
    ],
    &[
        "Instant",
        "Sorcery",
        "YourTurn",
        "OpponentsTurn",
        "YourUpkeep",
        "Combat",
    ],
    // Who chooses the modes.
    &["Controller", "Opponent", "Random"],
    // Conditions.
    &[
        "Always",
        "Never",
        "YourTurn",
        "NotYourTurn",
        "PrevHappened",
        "WasCast",
        "PrevAffectedAny",
    ],
    &["White", "Blue", "Black", "Red", "Green"],
    &[
        "Artifact",
        "Creature",
        "Enchantment",
        "Land",
        "Planeswalker",
        "Instant",
        "Sorcery",
        "Battle",
    ],
    &["Power", "Toughness", "PowerOrToughness", "ManaValue"],
    &[
        "CardTypes",
        "CreatureTypes",
        "Colors",
        "ManaValues",
        "Names",
    ],
    &["Max", "Min", "Sum"],
    // Numbers.
    &["EventAmount", "X", "Prev", "TimesResolvedThisTurn"],
    &["Events", "Amount", "Players"],
];

/// Qualities that a description is given one of, which its text doesn't have.
fn more_qualities() -> [J; 7] {
    [
        json!("Other"),
        json!("Tapped"),
        json!("Token"),
        json!({"Not": "Token"}),
        json!({"ControlledBy": "You"}),
        json!({"OwnedBy": "You"}),
        json!({"InZone": "Graveyard"}),
    ]
}

/// What an empty field may hold.
const FILLS: &[&str] = &[
    "Battlefield",
    "Graveyard",
    "Hand",
    "Exile",
    "Library",
    "You",
    "TriggerPlayer",
    "Any",
    "Other",
    "PrevHappened",
    "EndOfTurn",
    "This",
    "Once",
    "+1/+1",
];

/// A quality, which can be negated; anything else is tried as an option ("you may").
const QUALITIES: &[&str] = &[
    "And",
    "Or",
    "Type",
    "Subtype",
    "Supertype",
    "Color",
    "ControlledBy",
    "OwnedBy",
    "InZone",
    "Compare",
];

/// The changes of the node `j`; `vars` are the variables the ability uses.
pub fn of_node(j: &J, vars: &BTreeSet<u64>) -> Vec<J> {
    let mut out: Vec<J> = Vec::new();
    match j {
        J::String(s) => {
            let s = s.as_str();
            for g in GROUPS.iter().filter(|g| g.contains(&s)) {
                out.extend(g.iter().filter(|x| **x != s).map(|x| json!(x)));
            }
            if matches!(
                s,
                "This" | "TriggerObject" | "TriggerObjects" | "TriggerLki"
            ) {
                out.extend([json!({"Target": 0}), json!({"Target": 1})]);
                out.extend(vars.iter().map(|v| json!({"Var": v})));
            }
            if matches!(s, "You" | "TriggerPlayer" | "EachOpponent" | "Iterated") {
                out.extend([
                    json!({"Target": 0}),
                    json!({"ControllerOf": {"Target": 0}}),
                    json!({"OwnerOf": {"Target": 0}}),
                    json!({"ControllerOf": "TriggerObject"}),
                ]);
            }
            out.push(json!({"Not": s}));
        }
        J::Bool(b) => out.push(json!(!b)),
        J::Number(n) => {
            if let Some(n) = n.as_i64() {
                out.push(json!(n + 1));
                if n > 0 {
                    out.push(json!(n - 1));
                }
            }
        }
        J::Array(v) => {
            for i in 0..v.len() {
                let mut w = v.clone();
                w.remove(i);
                out.push(J::Array(w));
            }
            for i in 1..v.len() {
                let mut w = v.clone();
                w.swap(i - 1, i);
                out.push(J::Array(w));
            }
        }
        J::Object(m) if m.len() == 1 => {
            let Some((k, x)) = m.iter().next() else {
                return out;
            };
            of_variant(k, x, vars, &mut out);
            out.push(if QUALITIES.contains(&k.as_str()) {
                json!({ "Not": j })
            } else {
                json!({"May": {"who": "You", "effect": j}})
            });
        }
        J::Object(_) => {}
        J::Null => {
            out.extend(FILLS.iter().map(|z| json!(z)));
            out.extend([
                json!(1),
                json!({"Const": 1}),
                json!({"Target": 0}),
                json!({"OwnerOf": {"Target": 0}}),
            ]);
        }
    }
    if is_description(j) {
        let all = match j.get("And") {
            Some(J::Array(v)) => v.clone(),
            _ => vec![j.clone()],
        };
        out.extend(more_qualities().map(|q| {
            let mut all = all.clone();
            all.push(q);
            json!({ "And": all })
        }));
    }
    if !j.is_null() {
        out.push(J::Null);
    }
    out
}

/// Whether the node can be the description of a class of objects.
fn is_description(j: &J) -> bool {
    match j {
        J::String(s) => ["Any", "Card", "Permanent", "Spell", "Token"].contains(&s.as_str()),
        J::Object(m) => m.len() == 1 && m.keys().all(|k| QUALITIES.contains(&k.as_str())),
        _ => false,
    }
}

/// The changes of a variant `k` with the payload `x`.
fn of_variant(k: &str, x: &J, vars: &BTreeSet<u64>, out: &mut Vec<J>) {
    match k {
        "And" => out.push(json!({ "Or": x })),
        "Or" => out.push(json!({ "And": x })),
        "Not" => out.push(x.clone()),
        "Min" => out.push(json!({ "Max": x })),
        "Max" => out.push(json!({ "Min": x })),
        "Target" => {
            for t in [
                "This",
                "TriggerObject",
                "AllTargets",
                "You",
                "TriggerPlayer",
            ] {
                out.push(json!(t));
            }
        }
        "Var" => {
            let others = vars.iter().filter(|v| Some(**v) != x.as_u64());
            out.extend(others.map(|v| json!({ "Var": v })));
            for t in [
                "This",
                "TriggerObject",
                "TriggerObjects",
                "You",
                "TriggerPlayer",
                "Iterated",
            ] {
                out.push(json!(t));
            }
            out.push(json!({"Target": 0}));
        }
        "ControllerOf" => out.extend([
            json!({ "OwnerOf": x }),
            json!("You"),
            json!("TriggerPlayer"),
        ]),
        "OwnerOf" => out.extend([json!({ "ControllerOf": x }), json!("You")]),
        "Matching" => {
            if let Some([what, filter]) = x.as_array().map(Vec::as_slice) {
                out.extend([what.clone(), json!({ "All": filter })]);
            }
        }
        "May" => out.extend(x.get("effect").cloned()),
        "If" => {
            if let (Some(a), Some(b)) = (x.get("then"), x.get("otherwise")) {
                let mut y = x.clone();
                y["then"] = b.clone();
                y["otherwise"] = a.clone();
                out.extend([json!({ "If": y }), a.clone()]);
            }
        }
        _ => {}
    }
}

/// The same form for abilities that mean the same: qualities, costs and types in any order,
/// fields that mean nothing where they stand at their defaults, "all the targets" as the
/// target when there is one, without what is noted and never read, and without the ids that
/// only tell abilities apart.
pub fn canonical(ability: &J) -> J {
    let one_target = most_targets(ability) == 1;
    let mut j = canonical_node(ability);
    source_of_event(&mut j);
    if one_target {
        one_for_all(&mut j);
    }
    let mut read = BTreeSet::new();
    if variables_read(ability, &mut read) {
        forget_unread(&mut j, &read);
    }
    j
}

/// "When ~ enters, ...": the object of the event is the source.
fn source_of_event(j: &mut J) {
    fn of_source(t: &J) -> bool {
        if let Some(v) = t.get("AnyOf").and_then(J::as_array) {
            return v.iter().all(of_source);
        }
        let Some((_, x)) = t
            .as_object()
            .filter(|m| m.len() == 1)
            .and_then(|m| m.iter().next())
        else {
            return false;
        };
        x == "Source"
            || ["filter", "source"]
                .iter()
                .any(|f| x.get(f).is_some_and(|x| x == "Source"))
    }
    fn itself(j: &mut J) {
        match j {
            J::String(s) if s == "TriggerObject" || s == "TriggerLki" => *j = json!("This"),
            J::Array(v) => v.iter_mut().for_each(itself),
            J::Object(m) => m.values_mut().for_each(itself),
            _ => {}
        }
    }
    let Some(t) = j.pointer_mut("/kind/Triggered") else {
        return;
    };
    if t.get("trigger").is_some_and(of_source) {
        for part in ["body", "intervening_if"] {
            t.get_mut(part).into_iter().for_each(itself);
        }
    }
}

/// Collects the variables read; whether they are all there are (a hook can read others).
fn variables_read(j: &J, read: &mut BTreeSet<u64>) -> bool {
    match j {
        J::Array(v) => v.iter().fold(true, |all, x| variables_read(x, read) && all),
        J::Object(m) => {
            read.extend(m.get("Var").and_then(J::as_u64));
            m.iter().fold(!m.contains_key("Custom"), |all, (_, x)| {
                variables_read(x, read) && all
            })
        }
        _ => true,
    }
}

/// Drops what is noted under variables that nothing reads (those from 10 on: the engine
/// itself reads the first ones).
fn forget_unread(j: &mut J, read: &BTreeSet<u64>) {
    match j {
        J::Array(v) => v.iter_mut().for_each(|x| forget_unread(x, read)),
        J::Object(m) => {
            for k in ["Store", "StoreValue"] {
                if let Some(s) = m.get_mut(k) {
                    let var = s.get("var").and_then(J::as_u64);
                    if var.is_some_and(|v| v >= 10 && !read.contains(&v)) {
                        *s = J::Null;
                    }
                }
            }
            m.values_mut().for_each(|x| forget_unread(x, read));
        }
        _ => {}
    }
}

/// The most kinds of targets any part of the ability has.
fn most_targets(j: &J) -> usize {
    match j {
        J::Array(v) => v.iter().map(most_targets).max().unwrap_or(0),
        J::Object(m) => m
            .iter()
            .map(|(k, x)| match x {
                J::Array(v) if k == "targets" => v.len().max(most_targets(x)),
                _ => most_targets(x),
            })
            .max()
            .unwrap_or(0),
        _ => 0,
    }
}

fn one_for_all(j: &mut J) {
    match j {
        J::String(s) if s == "AllTargets" => *j = json!({"Target": 0}),
        J::Array(v) => v.iter_mut().for_each(one_for_all),
        J::Object(m) => m.values_mut().for_each(one_for_all),
        _ => {}
    }
}

fn canonical_node(j: &J) -> J {
    match j {
        J::Array(v) => J::Array(v.iter().map(canonical_node).collect()),
        J::Object(m) => {
            if let Some(J::String(name)) = m.get("Custom") {
                let mut name = name.clone();
                for (at, x) in super::parameters(&name).into_iter().rev() {
                    name.replace_range(at, &canonical_node(&x).to_string());
                }
                return json!({ "Custom": name });
            }
            if let (1, Some((k, J::Array(v)))) = (m.len(), m.iter().next()) {
                if k == "And" || k == "Or" {
                    return qualities(k, v);
                }
                if k == "Mul" && v.contains(&json!({"Const": 0})) {
                    return json!({"Const": 0});
                }
                // (Either of several events, and products and sums, in any order.)
                if ["AnyOf", "Mul", "Sum"].contains(&k.as_str()) {
                    let mut v: Vec<J> = v.iter().map(canonical_node).collect();
                    v.sort_by_key(J::to_string);
                    return json!({ k: v });
                }
                // At most none is none.
                if let ("Compare" | "Controls", [n, op, zero]) = (k.as_str(), v.as_slice()) {
                    if op == "Le" && *zero == json!({"Const": 0}) {
                        return json!({ k: [canonical_node(n), "Eq", zero] });
                    }
                }
            }
            let mut m: Map<String, J> = m
                .iter()
                .filter(|(k, _)| *k != "uid")
                .map(|(k, x)| (k.clone(), canonical_node(x)))
                .collect();
            meaningless(&mut m);
            in_any_order(&mut m);
            J::Object(m)
        }
        // "Any number": the compiler writes 99 or 999.
        J::Number(n) if n.as_i64().is_some_and(|n| n >= 90) => json!(99),
        _ => j.clone(),
    }
}

/// Writes the one player an instruction is for as "you".
fn each_is_you(j: &mut J) {
    match j {
        J::String(s) if s == "Iterated" => *j = json!("You"),
        J::Array(v) => v.iter_mut().for_each(each_is_you),
        J::Object(m) => {
            for (k, x) in m {
                if k != "ForEachPlayer" && k != "ForEach" {
                    each_is_you(x);
                }
            }
        }
        _ => {}
    }
}

/// Sets fields that mean nothing where they stand to one value.
fn meaningless(m: &mut Map<String, J>) {
    // "For each player" of whom there is one: you.
    if let Some(e) = m.get_mut("ForEachPlayer").filter(|e| e["who"] == "You") {
        e.get_mut("effect").into_iter().for_each(each_is_you);
    }
    // Where something is put: a battlefield's fields and a library's.
    if let (Some(zone), true) = (m.get("zone").cloned(), m.contains_key("arranged_by")) {
        if zone != "Battlefield" {
            neutral(m, &["controller", "attached_to"], J::Null);
            let states = ["tapped", "attacking", "flipped", "transformed"];
            neutral(m, &states, json!(false));
            // (A card is put face down into exile, a hand has no counters.)
            if zone != "Exile" {
                neutral(m, &["face_down", "noted_counters"], json!(false));
            }
        }
        if zone != "Library" {
            neutral(m, &["arranged_by"], J::Null);
            neutral(m, &["position"], json!("Top"));
        }
        // What an effect puts onto the battlefield comes in under its controller's control
        // unless it says otherwise (CR 110.2a).
        if m.get("controller").is_some_and(|c| c == "You") {
            neutral(m, &["controller"], J::Null);
        }
        return;
    }
    // "Look at the top N cards" and takes none: the steps that follow say what happens.
    if m.contains_key("take_to") && m.get("take") == Some(&json!({"Const": 0})) {
        neutral(m, &["take_to", "filter", "take_up_to"], J::Null);
    }
    // "Reveal the top card" and all of them are taken: there is no rest.
    if m.contains_key("rest_to") && m.get("n").is_some_and(|n| Some(n) == m.get("take")) {
        neutral(m, &["rest_to"], J::Null);
    }
    // {0} is no mana (CR 118.5).
    if m.get("symbols") == Some(&json!([{"Generic": 0}])) {
        m.insert("symbols".into(), json!([]));
    }
    if m.get("mana") == Some(&json!({"symbols": []})) {
        m.insert("mana".into(), J::Null);
    }
    // One target is together with itself, and other than the targets before it.
    if m.contains_key("per_player") && m.get("max") == Some(&json!({"Const": 1})) {
        neutral(m, &["together"], J::Null);
    }
    if m.contains_key("per_player") && m.get("divide") == Some(&J::Null) {
        neutral(m, &["divide_up_to"], json!(false));
    }
}

fn neutral(m: &mut Map<String, J>, fields: &[&str], to: J) {
    for f in fields {
        if let Some(x) = m.get_mut(*f) {
            *x = to.clone();
        }
    }
}

/// Sorts the lists whose order means nothing.
fn in_any_order(m: &mut Map<String, J>) {
    for k in [
        "card_types",
        "subtypes",
        "supertypes",
        "AddTypes",
        "AddSubtypes",
    ] {
        if let Some(J::Array(v)) = m.get_mut(k) {
            v.sort_by_key(J::to_string);
        }
    }
    // The parts of a cost are paid in any order (CR 601.2h).
    if let Some(J::Array(v)) = m.get_mut("parts") {
        v.sort_by_key(J::to_string);
    }
    // What an effect does in different layers is applied in the layers' order (CR 613.1).
    if let Some(J::Array(v)) = m.get_mut("mods") {
        v.sort_by_key(|x| {
            let name = x.as_object().and_then(|o| o.keys().next().cloned());
            let name = name
                .or_else(|| x.as_str().map(String::from))
                .unwrap_or_default();
            match name.as_str() {
                n if n.contains("Type") => 4,
                n if n.contains("Color") => 5,
                n if n.contains("PT") || n.contains("Power") => 7,
                _ => 6,
            }
        });
    }
}

fn qualities(k: &str, v: &[J]) -> J {
    let mut all: Vec<J> = Vec::new();
    for x in v.iter().map(canonical_node) {
        match x.get(k).and_then(J::as_array) {
            Some(inner) => all.extend(inner.iter().cloned()),
            None => all.push(x),
        }
    }
    if k == "And" {
        // (Where a filter says, a permanent is on the battlefield, and in a graveyard, hand
        // or library there are only cards: tokens cease to exist there, CR 111.7.)
        let in_zone = |z: &str| all.contains(&json!({ "InZone": z }));
        let implied = if in_zone("Battlefield") {
            Some("Permanent")
        } else if ["Graveyard", "Hand", "Library"].iter().any(|z| in_zone(z)) {
            Some("Card")
        } else {
            None
        };
        all.retain(|x| x != "Any" && x != "Always" && x.as_str() != implied.or(Some("Any")));
        // What each of the alternatives says already, as "~ or another creature you control"
        // does (the source is controlled by "you", CR 109.5).
        let says = |one: &J, q: &J| {
            let all = one.get("And").and_then(J::as_array);
            one == q
                || all.is_some_and(|a| a.contains(q))
                || one == "Source" && *q == json!({"ControlledBy": "You"})
        };
        let either: Vec<Vec<J>> = all
            .iter()
            .filter_map(|x| x.get("Or")?.as_array().cloned())
            .filter(|v| !v.is_empty())
            .collect();
        all.retain(|q| !either.iter().any(|v| v.iter().all(|one| says(one, q))));
        // A card in a graveyard, hand, library or exile has no controller: its owner is asked
        // for instead (CR 108.4a).
        if ["Exile", "Graveyard", "Hand", "Library"]
            .iter()
            .any(|z| all.contains(&json!({ "InZone": z })))
        {
            let owners: Vec<J> = all
                .iter()
                .filter_map(|x| x.get("OwnedBy").cloned())
                .collect();
            all.retain(|x| !x.get("ControlledBy").is_some_and(|c| owners.contains(c)));
        }
    }
    all.sort_by_key(J::to_string);
    all.dedup();
    match all.len() {
        1 => all.remove(0),
        _ => json!({ k: all }),
    }
}
