//! Pump spells and combat tricks: temporary changes to creatures made by resolving spells
//! and abilities (CR 611.2, layers 6 and 7, CR 613.1f, 613.4).
//!
//! - A leading duration applies to the whole sentence: "Until end of turn, target
//!   creature gets +1/+1 and another target creature gets -1/-1.", "Until your next turn,
//!   creatures you control get +1/+1 and gain lifelink."
//! - A list of predicates about one subject, in any order: "gains trample and gets
//!   +X/+X, where X is ...", "has base power and toughness 1/1 and gains flying", "loses
//!   all abilities and has base power and toughness 1/1", "gets +3/-3 and loses all
//!   creature types", "each get +1/+1 and gain \"When this creature dies, draw a
//!   card.\"". Quoted abilities are compiled recursively; "this creature" in them is the
//!   object that has the ability, and the ability belongs to it (CR 113.6, 613.1f). A
//!   quote that names the card itself is left unsupported (see
//!   `statics::quote_names_card`).
//! - One choice among alternatives, made by the controller as the effect is created:
//!   "gains your choice of flying, vigilance, or lifelink", "gets +1/-1 or -1/+1".
//! - "Switch target creature's power and toughness until end of turn" (layer 7d, CR
//!   613.4d).
//! - "Whenever ~ becomes blocked, it gets +1/+1 until end of turn for each creature
//!   blocking it [beyond the first]": "it" there is the source, so "creature blocking
//!   it" is a creature blocking the source.
//!
//! Values ("for each", "where X is") are determined once, as the effect is created
//! (CR 608.2h), and the affected set is locked in then (CR 611.2c) — the resolver does
//! both for [`Effect::Modify`].

use super::statics::{granted_abilities, mask_quotes};
use super::EffectPattern;
use crate::ability::*;
use crate::oracle::effects::{
    duration_suffix, in_your_graveyard, keyword_mods, object_ref, parse_clause, parse_pt_mod,
    Builder,
};
use crate::oracle::phrases::*;
use crate::oracle::statics::parse_value_phrase;
use crate::oracle::CompileContext;
use crate::types::*;

// ---------------------------------------------------------------------------
// Leading durations
// ---------------------------------------------------------------------------

const LEADING_DURATIONS: &[(&str, Duration)] = &[
    ("until end of turn, ", Duration::EndOfTurn),
    ("until your next turn, ", Duration::UntilYourNextTurn),
    ("until end of combat, ", Duration::EndOfCombat),
    (
        "until the end of your next turn, ",
        Duration::UntilEndOfYourNextTurn,
    ),
];

/// Gives each effect of `e` the duration `dur`. Only effects that create continuous
/// effects without a duration of their own qualify (a duration already written for the
/// same period is kept); anything else means the sentence isn't a plain "until ..., X".
fn with_duration(e: Effect, dur: &Duration) -> Option<Effect> {
    let same = |d: &Duration| {
        matches!(d, Duration::Permanent)
            // (The leading durations are all unit variants.)
            || std::mem::discriminant(d) == std::mem::discriminant(dur)
            || (matches!(dur, Duration::EndOfTurn) && matches!(d, Duration::ThisTurn))
    };
    Some(match e {
        Effect::Seq(v) => Effect::Seq(
            v.into_iter()
                .map(|x| with_duration(x, dur))
                .collect::<Option<Vec<_>>>()?,
        ),
        Effect::Modify {
            what,
            mods,
            duration,
        } if same(&duration) => Effect::Modify {
            what,
            mods,
            duration: dur.clone(),
        },
        Effect::AddRestriction {
            restriction,
            duration,
        } if same(&duration) => Effect::AddRestriction {
            restriction,
            duration: match duration {
                Duration::Permanent => dur.clone(),
                d => d,
            },
        },
        // The group a predicate list affects, recorded for "those creatures".
        e @ Effect::Store { .. } => e,
        _ => return None,
    })
}

/// "Target creature you control gets +3/+3 and other creatures you control get +1/+1":
/// "other" there means other than the subject named before it in the same sentence, not
/// other than the source (which is the resolving spell). `prev` is the latest subject
/// seen (`None` for the source itself, where "other" already means "not the source").
fn other_than_previous_subject(e: &mut Effect, prev: &mut Option<Sel>) {
    fn rewrite(f: &mut Filter, prev: &Sel) {
        let not_prev = || Filter::Not(Box::new(Filter::In(Box::new(prev.clone()))));
        match f {
            Filter::Other => *f = not_prev(),
            Filter::And(v) => {
                for x in v.iter_mut().filter(|x| matches!(x, Filter::Other)) {
                    *x = not_prev();
                }
            }
            _ => {}
        }
    }
    match e {
        Effect::Seq(v) => {
            for x in v {
                other_than_previous_subject(x, prev);
            }
        }
        Effect::Store {
            sel: Sel::All(f), ..
        } => {
            if let Some(p) = prev {
                rewrite(f, p);
            }
        }
        Effect::Modify { what, .. } => {
            if let (Sel::All(f), Some(p)) = (&mut *what, &*prev) {
                rewrite(f, p);
            }
            *prev = match what {
                Sel::This => None,
                w => Some(w.clone()),
            };
        }
        _ => {}
    }
}

/// "until end of turn, [clause]", "until your next turn, [clause]" (CR 611.2a).
fn leading_duration(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (dur, rest) = LEADING_DURATIONS
        .iter()
        .find_map(|(p, d)| l.strip_prefix(p).map(|r| (d.clone(), r)))?;
    // "until end of turn, whenever ..." (a delayed trigger) and "until end of turn, you
    // may ..." (a permission) are other patterns' business: only continuous effects on
    // objects qualify here.
    let mut e = with_duration(parse_clause(rest, b)?, &dur)?;
    other_than_previous_subject(&mut e, &mut None);
    Some(e)
}

inventory::submit! { EffectPattern { name: "pump: leading duration", priority: 90, parse: leading_duration } }

/// Whether `second`, the half of a sentence after its "and", creates a continuous effect
/// with no duration although the first half opens with one ("Until end of turn, target
/// creature gains hexproof and you gain hexproof."): that duration is the whole
/// sentence's, so the second half can't be read on its own, as an effect for the rest of
/// the game (CR 611.2a).
pub(crate) fn outlasts_leading_duration(first: &str, second: &Effect) -> bool {
    fn endless(e: &Effect) -> bool {
        match e {
            Effect::Seq(v) => v.iter().any(endless),
            Effect::AsPlayer { effect, .. }
            | Effect::ForEachPlayer { effect, .. }
            | Effect::May { effect, .. } => endless(effect),
            e => crate::duration_windows::duration_of(e)
                .is_some_and(|d| matches!(d, Duration::Permanent)),
        }
    }
    first.starts_with("until ") && first.contains(", ") && endless(second)
}

// ---------------------------------------------------------------------------
// Predicate lists
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Verb {
    /// "gets +N/+N"
    Get,
    /// "gains [keywords and quoted abilities]"
    Gain,
    /// "has base power and toughness N/N"
    BasePt,
    /// "has base power N" (layer 7b, setting only the power)
    BasePower,
    /// "has base toughness N" (layer 7b, setting only the toughness)
    BaseToughness,
    /// "becomes a Dinosaur in addition to its other creature types" (layer 4)
    BecomesCreatureType,
    /// "loses all abilities"
    LoseAll,
    /// "loses all land types and abilities" (layers 4 and 6)
    LoseLandTypesAndAbilities,
    /// "loses all creature types" (layer 4, CR 613.1d)
    LoseCreatureTypes,
}

/// The verb starting at `s` (a word boundary), and the text after it.
fn verb_at(s: &str) -> Option<(Verb, &str)> {
    for (p, v) in [
        // "gets an additional +1/+1" (after an earlier bonus): P/T changes add up
        // (CR 613.4c).
        ("gets an additional ", Verb::Get),
        ("get an additional ", Verb::Get),
        ("gets ", Verb::Get),
        ("get ", Verb::Get),
        ("gains ", Verb::Gain),
        ("gain ", Verb::Gain),
        ("has base power and toughness ", Verb::BasePt),
        ("have base power and toughness ", Verb::BasePt),
        ("has base power ", Verb::BasePower),
        ("have base power ", Verb::BasePower),
        ("has base toughness ", Verb::BaseToughness),
        ("have base toughness ", Verb::BaseToughness),
        ("becomes a ", Verb::BecomesCreatureType),
        ("becomes an ", Verb::BecomesCreatureType),
        ("become ", Verb::BecomesCreatureType),
        (
            "loses all land types and abilities",
            Verb::LoseLandTypesAndAbilities,
        ),
        (
            "lose all land types and abilities",
            Verb::LoseLandTypesAndAbilities,
        ),
        ("loses all abilities", Verb::LoseAll),
        ("lose all abilities", Verb::LoseAll),
        ("loses all creature types", Verb::LoseCreatureTypes),
        ("lose all creature types", Verb::LoseCreatureTypes),
    ] {
        if let Some(r) = s.strip_prefix(p) {
            if v == Verb::Get && !r.starts_with(['+', '-']) {
                return None;
            }
            if v == Verb::BecomesCreatureType
                && !r.contains(" in addition to its other creature types")
                && !r.contains(" in addition to their other creature types")
            {
                return None;
            }
            if matches!(
                v,
                Verb::LoseAll | Verb::LoseCreatureTypes | Verb::LoseLandTypesAndAbilities
            ) && !(r.is_empty() || r.starts_with([',', ' ']))
            {
                return None;
            }
            return Some((v, r));
        }
    }
    None
}

/// Splits "gets +1/+1, gains flying, and gains \"#0\"" into its predicates. Each new
/// predicate starts with a verb after a connector ("," / "and" / ", and"). The text
/// must start with a verb.
fn split_predicates(s: &str) -> Option<Vec<(Verb, String)>> {
    let s = s.trim();
    let (mut verb, r) = verb_at(s)?;
    let mut body_start = s.len() - r.len();
    let mut out: Vec<(Verb, String)> = Vec::new();
    let mut i = body_start;
    while i < s.len() {
        let rest = &s[i..];
        let conn = [", and ", ", ", " and "]
            .into_iter()
            .find(|c| rest.starts_with(c));
        if let Some((v, r)) = conn.and_then(|c| verb_at(&rest[c.len()..])) {
            out.push((verb, s[body_start..i].trim().to_string()));
            verb = v;
            body_start = s.len() - r.len();
            i = body_start;
            continue;
        }
        i += rest.chars().next().map_or(1, char::len_utf8);
    }
    out.push((verb, s[body_start..].trim().to_string()));
    Some(out)
}

/// Splits a grant list at ", and ", ", ", " and " (quotes are masked), keeping
/// "protection from X and from Y" together.
fn grant_items(s: &str) -> Vec<String> {
    let mut v: Vec<&str> = vec![s];
    for sep in [", and ", ", ", " and "] {
        v = v
            .into_iter()
            .flat_map(|p| p.split(sep))
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
    }
    let mut items: Vec<String> = Vec::new();
    for item in v {
        match items.last_mut() {
            Some(last) if item.starts_with("from ") && last.starts_with("protection from ") => {
                last.push_str(" and ");
                last.push_str(item);
            }
            _ => items.push(item.to_string()),
        }
    }
    items
}

fn grants(
    body: &str,
    quotes: &[String],
    hint: CardType,
    ctx: &CompileContext,
) -> Option<Vec<Modification>> {
    let mut out = Vec::new();
    for item in grant_items(body) {
        if let Some(k) = item
            .strip_prefix("\"#")
            .and_then(|x| x.strip_suffix('"'))
            .and_then(|x| x.parse::<usize>().ok())
        {
            let text = crate::oracle::normalize(&crate::oracle::raw_text(), ctx);
            for a in granted_abilities(quotes.get(k)?, &text, hint, ctx)? {
                out.push(Modification::AddAbility(a));
            }
        } else if item == "all creature types" {
            // CR 205.3m: every creature type (layer 4).
            out.push(Modification::AllCreatureTypes);
        } else {
            if item.contains('"') {
                return None;
            }
            out.extend(keyword_mods(&item)?);
        }
    }
    (!out.is_empty()).then_some(out)
}

fn mentions_x(v: &Value) -> bool {
    match v {
        Value::X => true,
        Value::Diff(a, b) => mentions_x(a) || mentions_x(b),
        _ => false,
    }
}

fn subst_x(v: Value, with: &Value) -> Value {
    match v {
        Value::X => with.clone(),
        Value::Diff(a, b) => Value::Diff(Box::new(subst_x(*a, with)), Box::new(subst_x(*b, with))),
        other => other,
    }
}

/// "for each [thing] [beyond the first]": how many there are. `subject` is what gets the
/// bonus: "target attacking creature gets +1/+1 for each other attacking creature"
/// counts creatures other than that one (for the source, "other" already means that).
fn for_each_count(s: &str, subject: &Sel, b: &mut Builder) -> Option<Value> {
    let s = s.trim();
    let (s, beyond_first) = match s.strip_suffix(" beyond the first") {
        Some(r) => (r, true),
        None => (s, false),
    };
    let (s, other_than) = match s.strip_prefix("other ") {
        Some(r) if !matches!(subject, Sel::This) => {
            // Only a single object can be excluded from one count (each member of a
            // group would need its own).
            let single = match subject {
                Sel::Target(slot) => b
                    .targets
                    .get(*slot as usize)
                    .is_some_and(|t| t.max.as_const() == Some(1)),
                Sel::TriggerObject => true,
                _ => false,
            };
            if !single {
                return None;
            }
            (r, Some(subject.clone()))
        }
        _ => (s, None),
    };
    let v = if s == "basic land type among lands you control" && other_than.is_none() {
        // Domain (CR 207.2c).
        Value::Domain
    } else {
        let (v, rest) = parse_value_phrase(&format!("the number of {s}"), b)?;
        if !end(&rest).trim().is_empty() {
            return None;
        }
        match (v, other_than) {
            (v, None) => v,
            (Value::Count(f), Some(o)) => Value::Count(Filter::and(vec![
                f,
                Filter::Not(Box::new(Filter::In(Box::new(o)))),
            ])),
            _ => return None,
        }
    };
    Some(if beyond_first {
        Value::Max(
            Box::new(Value::Diff(Box::new(v), Box::new(Value::c(1)))),
            Box::new(Value::c(0)),
        )
    } else {
        v
    })
}

/// A duration written between a P/T change and its "for each" ("gets +1/+1 until end
/// of turn for each creature blocking it").
fn inner_duration(s: &str) -> (Option<Duration>, &str) {
    for (p, d) in [
        ("until end of turn ", Duration::EndOfTurn),
        ("until your next turn ", Duration::UntilYourNextTurn),
        ("until end of combat ", Duration::EndOfCombat),
    ] {
        if let Some(r) = s.strip_prefix(p) {
            return (Some(d), r);
        }
    }
    (None, s)
}

/// "[subject] [each] PREDICATE (, | and | , and) PREDICATE ... [duration] [, where X is
/// VALUE]".
fn predicate_list(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (masked, quotes) = mask_quotes(l)?;
    // In "Whenever ~ becomes blocked, it gets ... for each creature blocking it", "it"
    // is the source.
    let masked = if matches!(b.it, Sel::This) {
        masked.replace("blocking it", "blocking ~")
    } else {
        masked
    };
    let (main, where_text) = match masked.split_once(", where x is ") {
        Some((m, w)) => (m.to_string(), Some(w.to_string())),
        None => (masked.clone(), None),
    };
    let (mut dur, main) = duration_suffix(&main);
    let main = main.to_string();
    let hint = if main
        .split_whitespace()
        .any(|w| matches!(w, "land" | "lands"))
    {
        CardType::Land
    } else {
        CardType::Creature
    };
    let (mut what, rest) = object_ref(&main, b)?;
    let rest = rest.trim();
    let rest = rest.strip_prefix("each ").unwrap_or(rest);
    let preds = split_predicates(rest)?;
    // The value of X, parsed after the subject ("its power" names the subject).
    let x = match &where_text {
        Some(w) => {
            let w = match w.strip_prefix("that creature's ") {
                Some(r) if !matches!(b.it, Sel::This | Sel::None) => format!("its {r}"),
                _ => w.clone(),
            };
            let (v, rest) = parse_value_phrase(&w, b)?;
            if !end(&rest).trim().is_empty() {
                return None;
            }
            Some(v)
        }
        None => None,
    };
    let mut used_x = false;
    let mut mods = Vec::new();
    // "gets +1/-1 or -1/+1", "gains your choice of flying or lifelink": the controller
    // chooses one alternative as the effect is created (at most one such choice).
    let mut choice: Option<Vec<(String, Modification)>> = None;
    for (verb, body) in &preds {
        match verb {
            Verb::Get => {
                let mut sub_x = |p: Value, t: Value| match &x {
                    Some(x) if mentions_x(&p) || mentions_x(&t) => {
                        used_x = true;
                        // CR 107.1b: a negative X uses 0 instead.
                        let x = Value::Max(Box::new(x.clone()), Box::new(Value::c(0)));
                        (subst_x(p, &x), subst_x(t, &x))
                    }
                    _ => (p, t),
                };
                let (p, t, tail) = parse_pt_mod(body)?;
                let (p, t) = sub_x(p, t);
                let tail = tail.trim();
                if let Some(alt) = tail.strip_prefix("or ") {
                    let (p2, t2, rest) = parse_pt_mod(alt)?;
                    if !rest.trim().is_empty() || choice.is_some() {
                        return None;
                    }
                    let (p2, t2) = sub_x(p2, t2);
                    let first = body[..body.len() - tail.len()].trim().to_string();
                    choice = Some(vec![
                        (first, Modification::ModifyPT(p, t)),
                        (alt.trim().to_string(), Modification::ModifyPT(p2, t2)),
                    ]);
                    continue;
                }
                let (p, t) = if tail.is_empty() {
                    (p, t)
                } else {
                    let (d, tail) = inner_duration(tail);
                    if let Some(d) = d {
                        if !matches!(dur, Duration::Permanent) {
                            return None;
                        }
                        dur = d;
                    }
                    let f = tail.strip_prefix("for each ")?;
                    let n = for_each_count(f, &what, b)?;
                    let (Some(pc), Some(tc)) = (p.as_const(), t.as_const()) else {
                        return None;
                    };
                    (
                        Value::Mul(Box::new(Value::c(pc)), Box::new(n.clone())),
                        Value::Mul(Box::new(Value::c(tc)), Box::new(n)),
                    )
                };
                mods.push(Modification::ModifyPT(p, t));
            }
            Verb::Gain => {
                if let Some(list) = body.strip_prefix("your choice of ") {
                    if choice.is_some() {
                        return None;
                    }
                    choice = Some(keyword_choice(list)?);
                    continue;
                }
                mods.extend(grants(body, &quotes, hint, b.ctx)?);
            }
            Verb::BasePt => {
                // Layer 7b (CR 613.4b).
                let (p, t) = body.split_once('/')?;
                // X is the "where X is" value, or else the spell's X. (Setting a value
                // may use a negative number, CR 107.1b.)
                let mut val = |s: &str| -> Option<Value> {
                    if s == "x" {
                        used_x = true;
                        Some(x.clone().unwrap_or(Value::X))
                    } else {
                        Some(Value::c(s.parse().ok()?))
                    }
                };
                let pv = val(p)?;
                let tv = val(t)?;
                mods.push(Modification::SetPT(Some(pv), Some(tv)));
            }
            Verb::BasePower => {
                // Layer 7b (CR 613.4b): only the power is set.
                let pv = if body == "x" {
                    used_x = true;
                    x.clone().unwrap_or(Value::X)
                } else {
                    Value::c(body.parse().ok()?)
                };
                mods.push(Modification::SetPT(Some(pv), None));
            }
            Verb::BaseToughness => {
                // Layer 7b (CR 613.4b): only the toughness is set.
                let tv = if body == "x" {
                    used_x = true;
                    x.clone().unwrap_or(Value::X)
                } else {
                    Value::c(body.parse().ok()?)
                };
                mods.push(Modification::SetPT(None, Some(tv)));
            }
            Verb::BecomesCreatureType => {
                // Layer 4 (CR 613.1d): one creature type added.
                let t = body
                    .strip_suffix(" in addition to its other creature types")
                    .or_else(|| body.strip_suffix(" in addition to their other creature types"))?;
                // (The text may be lowercased here: "dinosaur" names the Dinosaur type.)
                let t = t.trim();
                let t = t
                    .strip_prefix("a ")
                    .or_else(|| t.strip_prefix("an "))
                    .unwrap_or(t);
                let t = crate::types::creature_type_from_word(t)?;
                mods.push(Modification::AddSubtypes(vec![t.into()]));
            }
            Verb::LoseAll => {
                if !body.is_empty() {
                    return None;
                }
                mods.push(Modification::RemoveAllAbilities);
            }
            Verb::LoseLandTypesAndAbilities => {
                // CR 205.3i, 305.7: its land subtypes (layer 4) and its abilities (layer 6).
                if !body.is_empty() {
                    return None;
                }
                mods.push(Modification::Custom {
                    name: crate::kw::grant_filters::LOSE_ALL_LAND_TYPES.into(),
                    layer: Layer::L4Type,
                });
                mods.push(Modification::RemoveAllAbilities);
            }
            Verb::LoseCreatureTypes => {
                if !body.is_empty() {
                    return None;
                }
                mods.push(Modification::RemoveAllCreatureTypes);
            }
        }
    }
    if where_text.is_some() && !used_x {
        return None;
    }
    // A group's members are fixed as the effect begins (CR 611.2c); "those creatures" in
    // a later instruction are those members ("Each creature with mana value X or less
    // loses all abilities until end of turn. Destroy those creatures.").
    let group = if matches!(what, Sel::All(_)) {
        b.it = Sel::Var(vars::IT);
        Some(std::mem::replace(&mut what, Sel::Var(vars::IT)))
    } else {
        None
    };
    let bind = |e: Effect| match &group {
        Some(sel) => Effect::seq(vec![
            Effect::Store {
                var: vars::IT,
                sel: sel.clone(),
            },
            e,
        ]),
        None => e,
    };
    if let Some(options) = choice {
        return Some(bind(Effect::ChooseOne {
            who: PlayerRef::You,
            options: options
                .into_iter()
                .map(|(label, m)| {
                    let mut all = mods.clone();
                    all.push(m);
                    (
                        label,
                        Effect::Modify {
                            what: what.clone(),
                            mods: all,
                            duration: dur.clone(),
                        },
                    )
                })
                .collect(),
        }));
    }
    if mods.is_empty() {
        return None;
    }
    Some(bind(Effect::Modify {
        what,
        mods,
        duration: dur,
    }))
}

/// "flying, vigilance, or lifelink", "double strike or trample": one keyword each.
fn keyword_choice(list: &str) -> Option<Vec<(String, Modification)>> {
    let items: Vec<&str> = list
        .split(", or ")
        .flat_map(|p| p.split(" or "))
        .flat_map(|p| p.split(", "))
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if items.len() < 2 {
        return None;
    }
    items
        .into_iter()
        .map(|k| {
            let mut m = keyword_mods(k)?;
            (m.len() == 1).then(|| (k.to_string(), m.remove(0)))
        })
        .collect()
}

inventory::submit! { EffectPattern { name: "pump: predicate list", priority: 95, parse: predicate_list } }

// ---------------------------------------------------------------------------
// Switching power and toughness
// ---------------------------------------------------------------------------

/// "switch target creature's power and toughness until end of turn", "switch the power
/// and toughness of each of up to two target creatures until end of turn", "switch each
/// creature's power and toughness until end of turn" (CR 613.4d).
fn switch_pt(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("switch ")?;
    let (dur, r) = duration_suffix(r);
    let subject = if let Some(s) = r.strip_suffix("'s power and toughness") {
        s.to_string()
    } else if let Some(s) = r.strip_prefix("the power and toughness of ") {
        s.strip_prefix("each of ").unwrap_or(s).to_string()
    } else {
        return None;
    };
    let (what, rest) = object_ref(&subject, b)?;
    if !rest.trim().is_empty() {
        return None;
    }
    Some(Effect::Modify {
        what,
        mods: vec![Modification::SwitchPT],
        duration: dur,
    })
}

inventory::submit! { EffectPattern { name: "pump: switch power and toughness", priority: 100, parse: switch_pt } }

// ---------------------------------------------------------------------------
// "When this creature dies, return it to the battlefield ..."
// ---------------------------------------------------------------------------

/// "with a +1/+1 counter on it", "with two +1/+1 counters on it".
fn with_counters_on_it(s: &str) -> Option<Vec<(CounterKind, Value)>> {
    super::levels_classes_sagas_transformed::with_counters_on_it(s)
}

/// "return it to the battlefield [tapped] under its owner's control [with a +1/+1
/// counter on it]", "return that card to the battlefield under your control": a specific
/// object named earlier (the creature that died, a target card) returns (CR 400.7e: a
/// dies trigger finds the card in the graveyard). The player who puts it onto the
/// battlefield controls it unless the effect says otherwise (CR 110.2a); counters it
/// enters with are placed as it enters (CR 122.6).
fn return_to_battlefield(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("return ")?;
    let names_source = r.starts_with('~');
    let (mut what, tail) = object_ref(r, b)?;
    // What returns must be findable where it is: the source, the object of a dies
    // trigger (CR 400.7e), or a target card in a graveyard. (A permanent exiled earlier
    // in the same effect is a new object in exile, CR 400.7; that's another pattern's.)
    // A pronoun means the source only in the source's own triggered ability ("When ~
    // dies, return it ..."); elsewhere the source is only the default referent, and
    // "return that card" names an object handled earlier that isn't tracked ("You may
    // sacrifice a creature. If you do, return that card ...").
    let ok = match &what {
        Sel::This => names_source || b.in_trigger,
        Sel::TriggerObject | Sel::TriggerLki => true,
        Sel::Target(slot) => b.targets.get(*slot as usize).is_some_and(
            |t| matches!(&t.what, TargetKind::Object(f) if f.zone() == Some(ZoneKind::Graveyard)),
        ),
        _ => false,
    };
    if !ok {
        return None;
    }
    let mut tail = tail.trim();
    if let Some(r) = tail.strip_prefix("from your graveyard") {
        what = in_your_graveyard(what);
        tail = r.trim_start();
    }
    let mut t = tail.strip_prefix("to the battlefield")?.trim_start();
    let mut d = Destination::battlefield().under_your_control();
    loop {
        if let Some(x) = t.strip_prefix("tapped") {
            d.tapped = true;
            t = x.trim_start();
        } else if let Some(x) = t.strip_prefix("under your control") {
            t = x.trim_start();
        } else if let Some(x) = t
            .strip_prefix("under its owner's control")
            .or_else(|| t.strip_prefix("under their owner's control"))
            .or_else(|| t.strip_prefix("under their owners' control"))
        {
            d.controller = Some(PlayerRef::OwnerOf(Box::new(what.clone())));
            t = x.trim_start();
        } else if let Some(x) = t.strip_prefix("with ") {
            d.with_counters = with_counters_on_it(x)?;
            t = "";
        } else {
            break;
        }
    }
    if !t.is_empty() {
        return None;
    }
    // "It deals 2 damage to each opponent." afterwards: the permanent it became.
    b.it = Sel::Var(vars::IT);
    Some(Effect::Move { what, to: d })
}

inventory::submit! { EffectPattern { name: "pump: return it to the battlefield under its owner's control", priority: 100, parse: return_to_battlefield } }
