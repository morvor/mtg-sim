//! Copies of a scenario with one thing changed: a test that passes must fail so changed, or
//! leave more open. If it expects something else and doesn't, what it checks is never looked
//! at (`--altered`); if a player answers something else, or the game must refuse something
//! else, the answer makes no difference to what is checked (`--altered-answers`).

use crate::scenario::Scenario;
use serde_json::{json, Value as J};

/// A name nothing has. ("Nobody" is a card, and text in parentheses is none.)
const NOTHING: &str = "what isn't there";

/// A copy of the scenario for each of its checks that can be altered, or for each of its
/// answers and refusals, with what was altered.
pub fn copies(s: &Scenario, answers: bool) -> Vec<(String, Scenario)> {
    let Ok(whole) = serde_json::to_value(s) else {
        return vec![];
    };
    let mut at = Vec::new();
    checks(&whole, &mut String::new(), &mut at);
    at.retain(|(_, k)| matches!(k, What::Say | What::Refused) == answers);
    // Of one answer given many times in a row (a test of speed gives 599), the first and last ones.
    let said = |i: usize| match at.get(i)? {
        (path, What::Say) => whole.pointer(path),
        _ => None,
    };
    let amid =
        |i: usize| i >= 5 && said(i).is_some() && (i - 5..=i + 5).all(|j| said(j) == said(i));
    let by_hand = whole.to_string().contains("ByHand");
    let altered = at.iter().enumerate().filter(|(i, _)| !amid(*i));
    let altered = altered.filter_map(|(_, (path, kind))| {
        let v = whole.pointer(path)?;
        let now = match kind {
            What::Check => other_check(v)?,
            What::So => other_value(v),
            What::Mana => other_mana(by_hand.then(|| v.as_str())??)?,
            What::Text => json!(v.as_str().filter(|t| !t.is_empty()).map(|_| "")?),
            What::Say => other_answer(v)?,
            What::Refused => json!({ "seat": null, "what": { "Act": NOTHING } }),
        };
        let what = format!("{} -> {now}", whole.pointer(path)?);
        let mut copy = whole.clone();
        // (A card may be made up once for each of the same name.)
        let same =
            |(at, w): &&(String, What)| matches!(w, What::Text) && whole.pointer(at) == Some(v);
        match kind {
            What::Text => {
                for (at, _) in at.iter().filter(same) {
                    *copy.pointer_mut(at)? = now.clone();
                }
            }
            _ => *copy.pointer_mut(path)? = now,
        }
        Some((what, serde_json::from_value(copy).ok()?))
    });
    altered.collect()
}

/// What is altered.
enum What {
    Check,
    /// A value expected to be so, or not to be (code that isn't to be reached).
    So,
    /// The mana a player names as they pay by hand.
    Mana,
    /// What a made-up card does: nothing.
    Text,
    /// A player's answer.
    Say,
    /// What the game must refuse.
    Refused,
}

/// The places of the scenario where it says what is to happen.
fn checks(v: &J, path: &mut String, out: &mut Vec<(String, What)>) {
    let n = path.len();
    match v {
        J::Object(o) => {
            for (k, x) in o {
                *path += &format!("/{k}");
                if k == "If" && x.to_string().contains("\"Fail\"") {
                    out.push((format!("{path}/0"), What::So));
                }
                match k.as_str() {
                    "say" => {
                        out.push((path.clone(), What::Say));
                        checks(x, path, out);
                    }
                    "Refused" => out.push((path.clone(), What::Refused)),
                    "Check" => out.push((path.clone(), What::Check)),
                    "Expect" => out.push((format!("{path}/0"), What::So)),
                    "Pick" => out.push((format!("{path}/0"), What::Mana)),
                    "text" if path.contains("Define") => out.push((path.clone(), What::Text)),
                    _ => checks(x, path, out),
                }
                path.truncate(n);
            }
        }
        J::Array(v) => {
            for (i, x) in v.iter().enumerate() {
                *path += &format!("/{i}");
                checks(x, path, out);
                path.truncate(n);
            }
        }
        _ => {}
    }
}

/// Another answer: the contrary one, another number, or what has a name nothing has.
fn other_answer(a: &J) -> Option<J> {
    match a.as_str() {
        Some("Yes") => return Some(json!("No")),
        Some("No") => return Some(json!("Yes")),
        _ => {}
    }
    let (kind, v) = a.as_object()?.iter().next()?;
    let now = match kind.as_str() {
        "Number" => json!(v.as_i64()? + 1),
        "Pick" => json!([NOTHING]),
        "PickAmount" => json!([v[0], v[1].as_u64()? + 1]),
        "Coin" => json!(!v.as_bool()?),
        "Die" => json!(if v.as_u64()? == 1 { 2 } else { v.as_u64()? - 1 }),
        _ => return None,
    };
    Some(json!({ kind.as_str(): now }))
}

/// Another type of mana.
fn other_mana(m: &str) -> Option<J> {
    let all = ["White", "Blue", "Black", "Red", "Green", "Colorless"];
    let i = all.iter().position(|x| *x == m)?;
    Some(json!(all[(i + 1) % all.len()]))
}

/// The check, of another number, name or answer.
fn other_check(c: &J) -> Option<J> {
    let mut c = c.clone();
    let (kind, v) = c.as_object_mut()?.iter_mut().next()?;
    match v {
        J::Array(v) if kind == "Life" => v[1] = json!(v[1].as_i64()? + 1),
        J::Number(n) => *v = json!(n.as_u64()? + 1),
        J::Object(o) if kind == "ManaToHave" => match o.get("size")?.as_u64() {
            Some(n) => drop(o.insert("size".into(), json!(n + 1))),
            None => drop(o.insert("options".into(), json!(["{C}".repeat(40)]))),
        },
        J::Object(o) => {
            let number = |k: &&&str| o.get(**k).is_some_and(J::is_i64);
            let flag = |k: &&&str| o.get(**k).is_some_and(J::is_boolean);
            if let Some(k) = ["n", "power"].iter().find(number) {
                o[*k] = json!(o[*k].as_i64()? + 1);
            } else if let Some(k) = ["is", "has", "tapped"].iter().find(flag) {
                o[*k] = json!(!o[*k].as_bool()?);
            } else {
                o.get_mut("names")?.as_array_mut()?.push(json!(NOTHING));
            }
        }
        _ => return None,
    }
    Some(c)
}

/// What is so only if `e` isn't: the same with another constant, if it's compared with one.
fn other_value(e: &J) -> J {
    let mut other = e.clone();
    if let Some([J::String(how), sides @ ..]) = other
        .get_mut("Compare")
        .and_then(J::as_array_mut)
        .map(Vec::as_mut_slice)
    {
        if how == "Same" {
            for s in sides {
                if let Some(n) = s.get("Int").and_then(J::as_i64) {
                    *s = json!({ "Int": n + 1 });
                    return other;
                }
                if let Some(t) = s.get("Text").and_then(J::as_str) {
                    *s = json!({ "Text": format!("not {t}") });
                    return other;
                }
            }
        }
    }
    json!({ "Not": e })
}

#[test]
fn an_altered_check_is_noticed() {
    use crate::scenario::run::play;
    let scenario = |turn: i64| -> Scenario {
        let run = json!({ "Run": { "turn": 1, "step": "PrecombatMain" } });
        let bear = json!({ "name": "Cub", "types": "Creature — Bear", "cost": "",
            "text": "This creature has base power and toughness 3/3.", "size": [1, 1] });
        let size = json!({ "seat": 0, "name": "Cub", "power": 3, "toughness": 3,
            "among": "Any", "base": false });
        let on = json!({ "Compare": ["Same", { "Game": "Turn" }, { "Int": turn }] });
        let tapped = json!({ "seat": null, "name": "Forest", "tapped": true, "n": 0 });
        serde_json::from_value(json!({
            "name": "test",
            "seats": [
                { "name": "Ann", "life": 20, "library": [] },
                { "name": "Bob", "life": 20, "library": [] },
            ],
            "library": { "card": "Plains", "count": 9 },
            "shuffle": false,
            "strict": false,
            "table": { "commander": false, "attack": "Left", "range": null },
            "ops": [
                { "Define": bear },
                { "Place": { "seat": 0, "zone": "Battlefield", "card": "Cub",
                    "tapped": false, "label": null } },
                run,
                { "Check": { "PowerToughness": size } },
                { "Check": { "Life": [0, 20] } },
                { "Check": { "Tapped": tapped } },
                { "Code": { "Expect": [on, "the turn"] } },
                { "Code": { "If": [{ "Not": on }, [{ "Fail": "another turn" }], []] } },
            ],
        }))
        .unwrap()
    };
    let failures = |s: &Scenario| play(s, Default::default()).unwrap().failures;
    assert_eq!(failures(&scenario(1)), Vec::<String>::new());
    let all = copies(&scenario(1), false);
    assert_eq!(all.len(), 6);
    for (what, s) in all {
        assert_eq!(failures(&s).len(), 1, "{what}");
    }
}

#[test]
fn an_altered_answer_is_noticed() {
    use crate::scenario::run::play;
    let place = |zone: &str, card: &str| {
        json!({ "Place": { "seat": 0, "zone": zone, "card": card, "tapped": false,
            "label": null } })
    };
    let act =
        |act: J| json!({ "Do": { "seat": 0, "turn": 1, "step": "PrecombatMain", "act": act } });
    let cast = |card: &str| {
        act(json!({ "Cast": { "card": card, "how": null, "targets": [], "when": null } }))
    };
    let resolve = act(json!({ "WaitStack": { "one": false } }));
    let answer =
        |queue: &str, say: J| json!({ "Answer": { "seat": 0, "queue": queue, "say": say } });
    let s: Scenario = serde_json::from_value(json!({
        "name": "test",
        "seats": [
            { "name": "Ann", "life": 20, "library": [] },
            { "name": "Bob", "life": 20, "library": [] },
        ],
        "library": { "card": "Plains", "count": 9 },
        "shuffle": false,
        "strict": true,
        "table": { "commander": false, "attack": "Left", "range": null },
        "ops": [
            place("Battlefield", "Forest"),
            place("Battlefield", "Mountain"),
            place("Battlefield", "Mountain"),
            place("Battlefield", "Mountain"),
            place("Hand", "Kavu Titan"),
            place("Hand", "Forked Bolt"),
            place("Hand", "Pithing Needle"),
            cast("Pithing Needle"),
            answer("Choice", json!({ "Pick": ["Forest"] })),
            resolve,
            cast("Forked Bolt"),
            answer("Target", json!({ "PickAmount": ["Ann", 1] })),
            answer("Target", json!({ "PickAmount": ["Bob", 1] })),
            resolve,
            cast("Kavu Titan"),
            { "Run": { "turn": 1, "step": "PrecombatMain" } },
            { "Refused": { "seat": 0, "what": { "Act": "Cast Kavu Titan" } } },
            { "Check": { "Life": [0, 19] } },
            { "Check": { "Life": [1, 19] } },
        ],
    }))
    .unwrap();
    let failures = |s: &Scenario| play(s, Default::default()).unwrap().failures;
    assert_eq!(failures(&s), Vec::<String>::new());
    let all = copies(&s, true);
    assert_eq!(all.len(), 4);
    for (what, s) in all {
        assert_ne!(failures(&s), Vec::<String>::new(), "{what}");
    }
}
