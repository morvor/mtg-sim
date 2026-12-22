//! "until end of turn, each other creature you control gets +1/+1 if it has flying, +1/+1
//! if it has first strike, and so on for double strike, deathtouch, haste, hexproof,
//! indestructible, lifelink, menace, protection, reach, trample, vigilance, and partner."
//! (Akroma, Vision of Ixidor): the bonus is the sum, for each listed keyword the creature
//! has, of the bonus (Akroma's ruling: "A creature with more than one of the listed
//! keyword gets +1/+1 for each"), however many instances or variants of the keyword it has
//! ("protection" is protection from anything; "partner" is partner, partner—[text] and
//! partner with [name], CR 702.124n). Each creature's bonus is fixed as the ability
//! resolves (CR 608.2h, 611.2c; the ruling "Gaining or losing keywords after that time
//! won't cause a creature to grow or shrink").

use super::EffectPattern;
use crate::ability::*;
use crate::keywords::KeywordKind;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::*;

/// 1 if the creature the effect is applied to has the keyword, else 0.
pub fn has_keyword_value(k: KeywordKind) -> Value {
    Value::If(
        Box::new(Condition::SelMatches(
            Sel::Var(vars::AFFECTED),
            Filter::HasKeyword(k),
        )),
        Box::new(Value::Const(1)),
        Box::new(Value::Const(0)),
    )
}

/// "flying, first strike, ..., and partner": keyword names.
fn keyword_list(s: &str) -> Option<Vec<KeywordKind>> {
    let s = s.replace(", and ", ", ").replace(" and ", ", ");
    s.split(", ")
        .map(|w| KeywordKind::from_name(w.trim()))
        .collect()
}

fn bonus_per_keyword(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let (head, rest) = l.split_once(" gets ")?;
    // "+1/+1 if it has flying, +1/+1 if it has first strike, and so on for [list]"
    let (bonus, r) = rest.split_once(" if it has ")?;
    let (first, r) = r.split_once(", ")?;
    let (bonus2, r) = r.split_once(" if it has ")?;
    let (second, list) = r.split_once(", and so on for ")?;
    if bonus != bonus2 {
        return None;
    }
    let (p, t) = bonus.strip_prefix('+')?.split_once("/+")?;
    let (p, t) = (p.parse::<i32>().ok()?, t.parse::<i32>().ok()?);
    let mut kinds = vec![
        KeywordKind::from_name(first)?,
        KeywordKind::from_name(second)?,
    ];
    kinds.extend(keyword_list(list)?);
    let before = b.targets.len();
    let e = crate::oracle::effects::parse_clause(&format!("{head} gets {bonus}"), b);
    let Some(Effect::Modify {
        what,
        mods,
        duration,
    }) = e
    else {
        b.targets.truncate(before);
        return None;
    };
    if !matches!(mods.as_slice(), [Modification::ModifyPT(Value::Const(x), Value::Const(y))] if *x == p && *y == t)
    {
        b.targets.truncate(before);
        return None;
    }
    let count = Value::Sum(kinds.into_iter().map(has_keyword_value).collect());
    let times = |n: i32| match n {
        1 => count.clone(),
        n => Value::Mul(Box::new(Value::Const(n)), Box::new(count.clone())),
    };
    Some(Effect::Modify {
        what,
        mods: vec![Modification::ModifyPT(times(p), times(t))],
        duration,
    })
}

inventory::submit! { EffectPattern { name: "[objects] gets +N/+N if it has [keyword], ... and so on for [keywords]", priority: 100, parse: bonus_per_keyword } }
