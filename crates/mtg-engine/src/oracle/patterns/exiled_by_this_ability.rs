//! "The exiled card" of an ability that exiles a card itself is the card it has exiled this
//! time, as it resolves or for its cost (CR 400.7j), not also those it exiled before that are
//! still in exile: "{3}: Exile target creature card from a graveyard. When you do, put X +1/+1
//! counters on target Symbiote, where X is the exiled card's toughness." (Venom, Deadly
//! Devourer), "You may exile an instant or sorcery card with mana value X or less from among
//! them. ... You may cast the exiled card without paying its mana cost." (Keldon Flamesage),
//! "Exile a spell you control: ... a card with mana value equal to 1 plus the exiled spell's
//! mana value." (Synthesis Pod). Token copies of it are read so too (`tokens_copies_copy`).
//! Interpretations `the-card-an-ability-exiled-this-time` and, for a cost,
//! `token-copy-of-a-card-the-cost-exiled`.
//!
//! The phrase parsers read "the exiled card" as the cards exiled with the permanent
//! ([`Sel::Linked`]), which it is in an ability linked to another one (CR 607.2a, 607.3).
//! [`apply`], run on a face's compiled abilities, changes that in an activated or triggered
//! ability whose text exiles something before it names it: each of its instructions that
//! exile is followed by a [`Effect::Store`] adding what it exiled to [`EXILED_NOW`], and
//! "the exiled card" is that, here and in the reflexive and delayed triggered abilities it
//! creates, which keep the variables. "Cards exiled with ~" are all of them, and a spell
//! resolves only once.

use crate::ability::*;
use crate::zones::COST_EXILED;
use serde_json::Value as J;

/// What the instructions of the ability have exiled so far as it resolves.
pub const EXILED_NOW: Var = vars::USER + 63_200;

/// How a text names what it exiled.
const NAMES: [&str; 5] = [
    "the exiled card",
    "the exiled creature card",
    "the exiled permanent",
    "the exiled spell",
    "the card you exiled",
];

/// Changes the abilities (see the module docs), those quoted in them included.
pub(crate) fn apply(abilities: &mut [Ability]) {
    for a in abilities.iter_mut() {
        if let Some(new) = mapped(a, own) {
            *a = new;
        }
    }
}

/// `a` as the phrase parsers read it, without what [`apply`] changed: for the renderer,
/// which writes both alike.
pub(crate) fn undone(a: &Ability) -> Ability {
    mapped(a, undo).unwrap_or_else(|| a.clone())
}

/// `a` with `f` applied to each ability in it, the innermost first, if its text names
/// something exiled and `f` changes one.
fn mapped(a: &Ability, f: fn(&mut J) -> bool) -> Option<Ability> {
    fn walk(v: &mut J, f: fn(&mut J) -> bool) -> bool {
        let mut changed = false;
        match v {
            J::Array(a) => a.iter_mut().for_each(|x| changed |= walk(x, f)),
            J::Object(m) => m.values_mut().for_each(|x| changed |= walk(x, f)),
            _ => {}
        }
        if is_ability(v) {
            changed |= f(v);
        }
        changed
    }
    first_name(&a.text.to_lowercase())?;
    let mut json = serde_json::to_value(a.as_ref()).ok()?;
    if !walk(&mut json, f) {
        return None;
    }
    let new = serde_json::from_value::<AbilityDef>(json).ok()?;
    Some(std::sync::Arc::new(new))
}

/// Whether `v` is an [`AbilityDef`].
fn is_ability(v: &J) -> bool {
    v.get("kind").is_some() && v.get("text").is_some_and(J::is_string)
}

fn first_name(text: &str) -> Option<usize> {
    NAMES.iter().filter_map(|n| text.find(n)).min()
}

fn says_exile(text: &str) -> bool {
    text.split(|c: char| !c.is_alphabetic())
        .any(|w| w == "exile" || w == "exiles")
}

/// The change to one ability (see the module docs).
fn own(a: &mut J) -> bool {
    let text = a["text"].as_str().unwrap_or_default().to_lowercase();
    let Some(before) = first_name(&text).map(|i| &text[..i]) else {
        return false;
    };
    if text.contains("exiled with ") || !says_exile(before) {
        return false;
    }
    let kind = &mut a["kind"];
    let Some(key) = ["Activated", "Triggered"]
        .into_iter()
        .find(|k| kind.get(k).is_some())
    else {
        return false;
    };
    let instructions = match before.split_once(": ") {
        Some((_, effect)) if key == "Activated" => effect,
        _ => before,
    };
    let effect = &mut kind[key]["body"]["effect"];
    let Ok(e) = serde_json::from_value::<Effect>(effect.clone()) else {
        return false;
    };
    let mut records = 0;
    let steps = if says_exile(instructions) {
        recorded(e, &mut records)
    } else {
        // Its cost exiled it.
        records += 1;
        let mut steps = vec![record(COST_EXILED)];
        match e {
            Effect::Seq(v) => steps.extend(v),
            e => steps.push(e),
        }
        vec![Effect::Seq(steps)]
    };
    let Ok(mut new) = serde_json::to_value(one(steps)) else {
        return false;
    };
    if records == 0 || !name(&mut new, false) {
        return false;
    }
    *effect = new;
    true
}

/// The reverse of [`own`].
fn undo(a: &mut J) -> bool {
    let kind = &mut a["kind"];
    without_records(kind) && unname(kind)
}

/// What only asks for information about the card, which it gives also once it has left exile
/// (CR 608.2h); an instruction does something only to a card still there.
const INFORMATION: [&str; 4] = [
    "PowerOf",
    "ToughnessOf",
    "ManaValueOf",
    "SharesCreatureType",
];

/// "The exiled card" as the phrase parsers read it, and the selection it filters by.
fn linked() -> (J, J) {
    let there = Filter::and(vec![
        Filter::In(Box::new(Sel::Linked)),
        Filter::InZone(ZoneKind::Exile),
    ]);
    let json = |s: Sel| serde_json::to_value(s).unwrap_or_default();
    (json(Sel::All(there)), json(Sel::Linked))
}

/// What the ability has exiled.
fn exiled_now() -> J {
    serde_json::to_value(Sel::Var(EXILED_NOW)).unwrap_or_default()
}

/// Makes "the exiled card" what the ability exiled, not in the abilities quoted in `v`.
fn name(v: &mut J, information: bool) -> bool {
    if is_ability(v) {
        return false;
    }
    let (card, linked) = linked();
    if information && *v == card {
        *v = exiled_now();
        return true;
    }
    let mut changed = false;
    match v {
        J::Array(a) => a.iter_mut().for_each(|x| changed |= name(x, information)),
        J::Object(m) => {
            for (k, x) in m.iter_mut() {
                if k == "In" && *x == linked {
                    *x = exiled_now();
                    changed = true;
                } else {
                    changed |= name(x, information || INFORMATION.contains(&k.as_str()));
                }
            }
        }
        _ => {}
    }
    changed
}

/// The reverse of [`name`].
fn unname(v: &mut J) -> bool {
    if is_ability(v) {
        return false;
    }
    let now = exiled_now();
    if *v == now {
        *v = linked().0;
        return true;
    }
    let mut changed = false;
    match v {
        J::Array(a) => a.iter_mut().for_each(|x| changed |= unname(x)),
        J::Object(m) => {
            for (k, x) in m.iter_mut() {
                if k == "In" && *x == now {
                    *x = linked().1;
                    changed = true;
                } else {
                    changed |= unname(x);
                }
            }
        }
        _ => {}
    }
    changed
}

/// `e` with each instruction that exiles followed by the record of what it exiled.
fn recorded(e: Effect, records: &mut usize) -> Vec<Effect> {
    let mut inside = |e: Box<Effect>| Box::new(one(recorded(*e, records)));
    vec![match e {
        Effect::Seq(v) => Effect::Seq(v.into_iter().flat_map(|e| recorded(e, records)).collect()),
        Effect::May { who, effect } => Effect::May {
            who,
            effect: inside(effect),
        },
        Effect::If {
            cond,
            then,
            otherwise,
        } => Effect::If {
            cond,
            then: inside(then),
            otherwise: inside(otherwise),
        },
        Effect::AsPlayer { who, effect } => Effect::AsPlayer {
            who,
            effect: inside(effect),
        },
        e if exiles(&e) => {
            *records += 1;
            return vec![e, record(vars::IT)];
        }
        e => e,
    }]
}

/// Adds what an instruction or the cost exiled to [`EXILED_NOW`].
fn record(exiled: Var) -> Effect {
    Effect::Store {
        var: EXILED_NOW,
        sel: Sel::Union(vec![Sel::Var(EXILED_NOW), Sel::Var(exiled)]),
    }
}

fn one(mut v: Vec<Effect>) -> Effect {
    if v.len() == 1 {
        v.remove(0)
    } else {
        Effect::Seq(v)
    }
}

/// Whether `e` is an instruction that exiles objects and leaves them in [`vars::IT`].
fn exiles(e: &Effect) -> bool {
    match e {
        Effect::Exile { .. } | Effect::ExileUntil { .. } => true,
        Effect::Move { to, .. }
        | Effect::Search { to, .. }
        | Effect::RevealUntil { found_to: to, .. }
        | Effect::Dig { take_to: to, .. } => to.zone == ZoneKind::Exile,
        Effect::DigStep(step) => {
            matches!(&**step, DigStep::Take { to, .. } if to.zone == ZoneKind::Exile)
        }
        _ => false,
    }
}

/// Removes the records [`own`] added.
fn without_records(v: &mut J) -> bool {
    fn walk(v: &mut J) -> bool {
        let mut changed = false;
        match v {
            J::Array(a) => a.iter_mut().for_each(|x| changed |= walk(x)),
            J::Object(m) => m.values_mut().for_each(|x| changed |= walk(x)),
            _ => {}
        }
        if let Some(J::Array(steps)) = v.get_mut("Seq") {
            let n = steps.len();
            steps.retain(|s| {
                s.get("Store").and_then(|s| s["var"].as_u64()) != Some(EXILED_NOW.into())
            });
            if steps.len() < n {
                changed = true;
                if steps.len() == 1 {
                    *v = steps.remove(0);
                }
            }
        }
        changed
    }
    walk(v)
}
