//! "Each noncreature, non-Equipment artifact is an Equipment with equip {X} and "Equipped
//! creature gets +X/+0", where X is that artifact's mana value." (Bludgeon Brawl): each
//! affected permanent gets a subtype that replaces its other subtypes of that set (CR
//! 205.1a, layer 4: it doesn't say "in addition to its other types", so a Treasure is no
//! longer one; register `equipment-replaces-other-artifact-types`), a keyword whose {X} is defined for it (CR 702.1b, 107.3; layer 6) and a quoted ability
//! (layer 6) whose X is the same value measured by that permanent (the object that has the
//! ability, `Sel::This` inside it). It keeps its card types, its subtypes of other sets and
//! its abilities.

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::*;
use crate::oracle::CompileContext;

/// `v` with every X replaced by `x`.
fn subst_x(v: &Value, x: &Value) -> Value {
    match v {
        Value::X => x.clone(),
        Value::Mul(a, b) => Value::Mul(Box::new(subst_x(a, x)), Box::new(subst_x(b, x))),
        Value::Sum(vs) => Value::Sum(vs.iter().map(|y| subst_x(y, x)).collect()),
        other => other.clone(),
    }
}

/// The quoted static ability with its X (in "gets +X/+0") being `x`.
fn quoted_with_x(a: &Ability, x: &Value) -> Option<Ability> {
    let AbilityKind::Static(s) = &a.kind else {
        return None;
    };
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return None;
    };
    let mut found = false;
    let mods = mods
        .iter()
        .map(|m| match m {
            Modification::ModifyPT(p, t) => {
                found |= matches!(p, Value::X) || matches!(t, Value::X);
                Some(Modification::ModifyPT(subst_x(p, x), subst_x(t, x)))
            }
            Modification::SetPT(..) => None,
            other => (!format!("{other:?}").contains('X')).then(|| other.clone()),
        })
        .collect::<Option<Vec<_>>>()?;
    if !found {
        return None;
    }
    let mut s2 = s.clone();
    s2.effect = StaticEffect::Continuous {
        affected: affected.clone(),
        mods,
    };
    Some(AbilityDef::new(AbilityKind::Static(s2), a.text.clone()))
}

/// "each [objects] is a[n] [subtype] with [keyword {X}] and "[ability]", where x is that
/// [noun]'s mana value".
fn becomes_type_with_x(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let r = end(l).strip_prefix("each ")?;
    let (head, noun) = r.rsplit_once(", where x is that ")?;
    let noun = noun.strip_suffix("'s mana value")?;
    let (group, rest) = head
        .split_once(" is an ")
        .or_else(|| head.split_once(" is a "))?;
    let (f, plural, tail) = parse_object_phrase(group)?;
    if plural || !end(tail).is_empty() || !group.ends_with(noun) {
        return None;
    }
    let (sub, rest) = rest.split_once(" with ")?;
    let subtype = subtype_word(sub)?;
    let (kw_text, quoted) = rest.split_once(" and \"")?;
    quoted.strip_suffix('"')?;
    // The keyword and the quoted ability in the original case.
    let orig = text.trim_end().trim_end_matches('.');
    let (_, orig_rest) = orig.split_once(" with ")?;
    let (orig_kw, orig_quoted) = orig_rest.split_once(" and \"")?;
    let orig_quoted = orig_quoted.split_once('"')?.0;
    let orig_quoted = orig_quoted.trim_end_matches(',');
    if orig_kw.to_lowercase() != kw_text || !kw_text.ends_with("{x}") {
        return None;
    }
    let kws = crate::oracle::keywords::parse_keyword_line(orig_kw, ctx)?;
    let [kw] = kws.as_slice() else { return None };
    let AbilityKind::Keyword(kw) = &kw.kind else {
        return None;
    };
    let granted = crate::oracle::parse_ability(&format!("{orig_quoted}."), ctx)?;
    let [granted] = granted.as_slice() else {
        return None;
    };
    let granted = quoted_with_x(granted, &Value::ManaValueOf(Box::new(Sel::This)))?;
    let mods = vec![
        Modification::SetSubtypes(vec![subtype.as_str().into()]),
        Modification::AddKeywordX(
            kw.clone(),
            Value::ManaValueOf(Box::new(Sel::Var(vars::AFFECTED))),
        ),
        Modification::AddAbility(granted),
    ];
    Some(vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Continuous {
            affected: f,
            mods,
        })),
        text,
    )])
}

inventory::submit! { StaticPattern { name: "each [objects] is a [subtype] with [keyword {X}] and \"[ability]\", where X is its mana value", priority: 70, parse: becomes_type_with_x } }
