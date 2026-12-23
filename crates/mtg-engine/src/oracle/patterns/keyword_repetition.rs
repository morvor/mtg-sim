//! An instruction repeated for a list of keywords: "put a flying counter on any creature
//! you control if a creature card in your graveyard has flying. Repeat this process for
//! first strike, double strike, ... and vigilance. Then put a +1/+1 counter on ~ for each
//! counter put on a creature this way." (Kathril, Aspect Warper). The repeated sentence
//! is expanded once per keyword (each a separate instruction, CR 608.2c) and the
//! counters put this way are counted (CR 122.1b keyword counters).

use super::{AbilityPattern, ConditionPattern};
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::phrases::{end, parse_object_phrase};
use crate::oracle::CompileContext;

/// "a creature card in your graveyard has flying": at least one such card has the keyword.
fn card_in_graveyard_has(s: &str) -> Option<Condition> {
    let s = end(s);
    let r = s.strip_prefix("a ").or_else(|| s.strip_prefix("an "))?;
    let (obj, kw) = r.rsplit_once(" has ")?;
    let kind = KeywordKind::from_name(kw)?;
    let obj = obj.strip_suffix(" in your graveyard")?;
    let (f, false, tail) = parse_object_phrase(obj)? else {
        return None;
    };
    if !end(tail).is_empty() {
        return None;
    }
    Some(Condition::Exists(Filter::and(vec![
        f,
        Filter::Card,
        Filter::InZone(ZoneKind::Graveyard),
        Filter::OwnedBy(PlayerRel::You),
        Filter::HasKeyword(kind),
    ])))
}

inventory::submit! { ConditionPattern { name: "a [card] in your graveyard has [keyword]", priority: 50, parse: card_in_graveyard_has } }

/// The keywords of "repeat this process for first strike, double strike, and vigilance".
fn keyword_list(s: &str) -> Option<Vec<String>> {
    let s = end(s);
    let mut out = Vec::new();
    for part in s.split(", ") {
        let part = part.strip_prefix("and ").unwrap_or(part).trim();
        KeywordKind::from_name(part)?;
        out.push(part.to_string());
    }
    (out.len() >= 2).then_some(out)
}

/// Splits `l` at the whole-word occurrences of `word`, for substituting another keyword.
fn substitute(l: &str, word: &str, with: &str) -> Option<String> {
    let mut out = String::new();
    let mut rest = l;
    let mut n = 0;
    while let Some(i) = rest.find(word) {
        let before_ok = i == 0 || !rest.as_bytes()[i - 1].is_ascii_alphanumeric();
        let after = &rest[i + word.len()..];
        let after_ok = !after.starts_with(|c: char| c.is_ascii_alphanumeric());
        out.push_str(&rest[..i]);
        if before_ok && after_ok {
            out.push_str(with);
            n += 1;
        } else {
            out.push_str(word);
        }
        rest = after;
    }
    out.push_str(rest);
    (n >= 2).then_some(out)
}

/// "When ~ enters, [sentence about flying]. Repeat this process for [keywords]. [rest]",
/// "As ~ enters, [instruction]. It enters with a flying counter on it if [...] has flying.
/// The same is true for [keywords]." (Indominus Rex, Alpha): the sentence before the list
/// once for each keyword, then the rest.
fn repeat_this_process(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let lower = block.to_lowercase();
    if lower.contains('"') {
        return None;
    }
    let (head, tail) = lower
        .split_once(". repeat this process for ")
        .or_else(|| lower.split_once(". the same is true for "))?;
    let (list, rest) = tail.split_once(". ").unwrap_or((tail, ""));
    let kws = keyword_list(list)?;
    // The sentences before the repeated one, and the trigger or "as ~ enters" prefix of a
    // one-sentence head.
    let (before, base_sentence) = match head.rsplit_once(". ") {
        Some((b, s)) => (format!("{b}."), s.to_string()),
        None => {
            let (prefix, s) = head.split_once(", ")?;
            if !(prefix.starts_with("when") || prefix.starts_with("as ")) {
                return None;
            }
            (format!("{prefix},"), s.to_string())
        }
    };
    if !(before.starts_with("when") || before.starts_with("as ")) {
        return None;
    }
    // "on any creature you control": one creature you choose.
    let first = base_sentence.replace(
        " on any creature you control ",
        " on a creature you control ",
    );
    let first = first.as_str();
    // The keyword the sentence is about: the one it names (at least) twice.
    let base = ["flying", "first strike", "deathtouch"]
        .into_iter()
        .find(|k| substitute(first, k, k).is_some())?;
    let mut text = format!("{before} {first}.");
    for k in &kws {
        text.push(' ');
        text.push_str(&substitute(first, base, k)?);
        text.push('.');
    }
    let trigger = head.split_once(", ")?.0;
    // "Then put a +1/+1 counter on ~ for each counter put on a creature this way."
    let rest = end(rest);
    let per_counter = match rest
        .strip_prefix("then ")
        .unwrap_or(rest)
        .strip_suffix(" for each counter put on a creature this way")
    {
        Some(head) => {
            let one = crate::oracle::parse_ability(&format!("{trigger}, {head}."), ctx)?;
            let [a] = one.as_slice() else {
                return None;
            };
            let AbilityKind::Triggered(t) = &a.kind else {
                return None;
            };
            let Effect::AddCounters {
                what,
                kind,
                n: Value::Const(1),
            } = &t.body.effect
            else {
                return None;
            };
            Some((what.clone(), kind.clone()))
        }
        None if rest.is_empty() => None,
        None => {
            text.push(' ');
            text.push_str(rest);
            text.push('.');
            None
        }
    };
    let mut abilities = crate::oracle::parse_ability(&text, ctx)?;
    if abilities.len() != 1 || matches!(abilities[0].kind, AbilityKind::Unsupported(_)) {
        return None;
    }
    let a = std::sync::Arc::make_mut(&mut abilities[0]);
    a.text = block.into();
    // "It enters with a hexproof counter on it if a card discarded this way has hexproof"
    // (Indominus Rex, Alpha): a counter of each variant (`variant_entry_counters`).
    if let AbilityKind::Static(StaticAbility {
        effect:
            StaticEffect::Replacement(ReplacementDef {
                action: ReplacementAction::AsEnters(e),
                ..
            }),
        ..
    }) = &mut a.kind
    {
        variant_entry_counters(e);
    }
    if let Some((what, kind)) = per_counter {
        let AbilityKind::Triggered(t) = &mut a.kind else {
            return None;
        };
        let mut counted = std::mem::take(&mut t.body.effect);
        if count_counters_put(&mut counted) < 2 {
            return None;
        }
        variant_counters(&mut counted);
        t.body.effect = Effect::seq(vec![
            Effect::StoreValue {
                var: PUT_THIS_WAY,
                value: Value::c(0),
            },
            counted,
            Effect::AddCounters {
                what,
                kind,
                n: Value::Var(PUT_THIS_WAY),
            },
        ]);
    }
    Some(abilities)
}

inventory::submit! { AbilityPattern { name: "repeat this process for [keywords]", priority: 120, parse: repeat_this_process } }

/// The number of counters "put on a creature this way".
pub const PUT_THIS_WAY: Var = vars::USER + 5106;

/// The keyword counters' keywords that have variants (CR 122.1b): "hexproof from white"
/// (CR 702.11d) and trample over planeswalkers (CR 702.19c).
const WITH_VARIANTS: [KeywordKind; 2] = [KeywordKind::Hexproof, KeywordKind::Trample];

/// The keyword with variants "if [cards] have [keyword]" asks for, if it's one.
fn with_variants(f: &[Filter]) -> Option<KeywordKind> {
    WITH_VARIANTS.into_iter().find(|k| {
        f.iter()
            .any(|x| matches!(x, Filter::HasKeyword(y) if y == k))
    })
}

/// "If that creature has trample and ~ doesn't, put a trample counter on ~" ("Do the same
/// for ...", Super-Adaptoid): for a keyword with variants, a counter of each variant the
/// creature has (CR 702.1c; [`crate::kw::keyword_variant_counters`]).
pub(super) fn variant_counters_on_this(e: &mut Effect) {
    let (cond, then) = match e {
        Effect::Seq(v) => return v.iter_mut().for_each(variant_counters_on_this),
        Effect::If { cond, then, .. } => (cond, then),
        _ => return,
    };
    let Condition::And(conds) = cond else { return };
    let has = conds.iter().find_map(|c| match c {
        Condition::SelMatches(from, f) => {
            with_variants(std::slice::from_ref(f)).map(|k| (from.clone(), k))
        }
        _ => None,
    });
    let Some((from, keyword)) = has else { return };
    let name = keyword.name().to_lowercase();
    if !matches!(&**then, Effect::AddCounters { what: Sel::This, kind, n: Value::Const(1) }
        if *kind == name)
    {
        return;
    }
    use crate::kw::keyword_variant_counters::{VARIANT_COUNTERS_ON_THIS, VARIANT_SOURCES};
    **then = Effect::seq(vec![
        Effect::Store {
            var: VARIANT_SOURCES,
            sel: from,
        },
        Effect::Custom(format!("{VARIANT_COUNTERS_ON_THIS}{name}").into()),
    ]);
}

/// The keywords of the list that have variants ("hexproof from white"): a counter of each
/// variant the cards have is put (Kathril's ruling, 2020-06-23: "If cards in your
/// graveyard have multiple hexproof abilities (such as hexproof, hexproof from white, and
/// hexproof from black), a counter of each variant kind will be put onto a creature.";
/// CR 122.1b, 702.1c; `kw/keyword_variant_counters.rs`). Rewrites each counted "if [cards]
/// have hexproof, put a hexproof counter on a creature you control", and the same for
/// trample.
fn variant_counters(e: &mut Effect) {
    match e {
        Effect::Seq(v) => v.iter_mut().for_each(variant_counters),
        Effect::If {
            cond: Condition::Exists(Filter::And(f)),
            then,
            otherwise,
        } if matches!(**otherwise, Effect::Noop)
            && with_variants(f).is_some_and(|k| matches!(&**then, Effect::Seq(v) if matches!(v.first(),
                Some(Effect::AddCounters { kind, what: Sel::Choose { .. }, .. }) if *kind == k.name().to_lowercase()))) =>
        {
            let keyword = with_variants(f).map_or(String::new(), |k| k.name().to_lowercase());
            let sources = Filter::And(f.clone());
            *e = Effect::seq(vec![
                Effect::Store {
                    var: crate::kw::keyword_variant_counters::VARIANT_SOURCES,
                    sel: Sel::All(sources),
                },
                Effect::Custom(
                    format!(
                        "{}{keyword}",
                        crate::kw::keyword_variant_counters::VARIANT_COUNTERS
                    )
                    .into(),
                ),
            ]);
        }
        _ => {}
    }
}

/// "It enters with a hexproof counter on it if a card discarded this way has hexproof"
/// (Indominus Rex, Alpha's list): it enters with a counter of each variant of hexproof the
/// cards have (CR 122.1b; `kw/keyword_variant_counters.rs`). Kathril's ruling on its own
/// list (2020-06-23: "If cards in your graveyard have multiple hexproof abilities (such as
/// hexproof, hexproof from white, and hexproof from black), a counter of each variant kind
/// will be put onto a creature.") applied by analogy (register
/// `keyword-counter-of-each-variant`). Rewrites each "if [cards] have hexproof, enter with a
/// hexproof counter", and the same for trample.
fn variant_entry_counters(e: &mut Effect) {
    match e {
        Effect::Seq(v) => v.iter_mut().for_each(variant_entry_counters),
        Effect::If {
            cond: Condition::Exists(Filter::And(f)),
            then,
            otherwise,
        } if matches!(**otherwise, Effect::Noop)
            && with_variants(f).is_some_and(|k| matches!(&**then,
                Effect::EnterWithCounters { kind, n: Value::Const(1) } if *kind == k.name().to_lowercase())) =>
        {
            let keyword = with_variants(f).map_or(String::new(), |k| k.name().to_lowercase());
            let sources = Filter::And(f.clone());
            *e = Effect::seq(vec![
                Effect::Store {
                    var: crate::kw::keyword_variant_counters::VARIANT_SOURCES,
                    sel: Sel::All(sources),
                },
                Effect::Custom(
                    format!(
                        "{}{keyword}",
                        crate::kw::keyword_variant_counters::VARIANT_ENTRY_COUNTERS
                    )
                    .into(),
                ),
            ]);
        }
        _ => {}
    }
}

/// Makes each "if [condition], put a counter on [a creature]" of `e` also count the
/// counter it puts; how many instructions were counted.
fn count_counters_put(e: &mut Effect) -> usize {
    match e {
        Effect::Seq(v) => v.iter_mut().map(count_counters_put).sum(),
        Effect::If { then, .. } if matches!(**then, Effect::AddCounters { .. }) => {
            let Effect::AddCounters { what, kind, n } = std::mem::take(&mut **then) else {
                return 0;
            };
            let chosen = matches!(what, Sel::Choose { .. });
            **then = Effect::seq(vec![
                Effect::AddCounters {
                    what: what.clone(),
                    kind,
                    n: n.clone(),
                },
                Effect::StoreValue {
                    var: PUT_THIS_WAY,
                    value: Value::Sum(vec![
                        Value::Var(PUT_THIS_WAY),
                        if chosen {
                            // On the one creature chosen, if there was one.
                            Value::If(
                                Box::new(Condition::Exists(Filter::and(vec![
                                    Filter::Type(crate::types::CardType::Creature),
                                    Filter::ControlledBy(PlayerRel::You),
                                    Filter::InZone(ZoneKind::Battlefield),
                                ]))),
                                Box::new(n),
                                Box::new(Value::c(0)),
                            )
                        } else {
                            n
                        },
                    ]),
                },
            ]);
            1
        }
        _ => 0,
    }
}

/// "a card discarded this way has flying": one of the cards the earlier instruction
/// discarded has the keyword, as it is wherever it is (in the graveyard, or, for "as this
/// creature enters, discard ...", still in the hand: how it enters is worked out before the
/// cards are discarded, `entry_actions.rs`).
fn discarded_this_way_has(s: &str) -> Option<Condition> {
    let r = end(s).strip_prefix("a card discarded this way has ")?;
    let kind = KeywordKind::from_name(r)?;
    Some(Condition::Exists(Filter::and(vec![
        Filter::Card,
        Filter::In(Box::new(Sel::Var(crate::discard_rules::DISCARDED))),
        Filter::HasKeyword(kind),
    ])))
}

inventory::submit! { ConditionPattern { name: "a card discarded this way has [keyword]", priority: 50, parse: discarded_this_way_has } }
