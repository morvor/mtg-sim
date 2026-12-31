//! Oracle patterns for merged and melded permanents: "Whenever this creature mutates"
//! (CR 702.140d) and "if you both own and control [this] and a creature named [partner],
//! exile them, then meld them into [result]" (CR 701.42a).

use super::{AbilityPattern, ConditionPattern, EffectPattern, TriggerPattern};
use crate::ability::*;
use crate::merge::{
    MELD_ATTACKING_PAIR, MELD_EFFECT, MELD_ENTERS_ATTACKING, MELD_PAIR_CONDITION, MUTATES_SELF,
};
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;
use smol_str::SmolStr;
use std::sync::Arc;

fn mutates_trigger(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    match end(r) {
        "~ mutates" | "this creature mutates" => Some((
            TriggerCond::Custom(SmolStr::new(MUTATES_SELF)),
            Sel::This,
            PlayerRef::You,
        )),
        _ => None,
    }
}

/// The card called `name` in the text of a meld ability (lowercase, "~" for this card's short
/// name, spaces written "_" by [`meld_block`]), as its name is written on it.
fn card_called(name: &str) -> Option<&'static str> {
    let this = crate::oracle::card_name();
    let short = this.split(',').next()?;
    let name = name.replace('_', " ").replace('~', short);
    Some(mtg_data::cards().by_name(&name)?.name.as_str())
}

/// "a creature named [name]", with the name as it's written on the card.
fn partner(phrase: &str) -> Option<String> {
    let (kind, name) = phrase.split_once(" named ")?;
    Some(format!("{kind} named {}", card_called(name)?))
}

/// "exile this and [its meld partner], then meld them into [result]" (after [`meld_block`]).
fn meld_into(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("exile this and ")?;
    let (with, result) = r.split_once(", then meld them into ")?;
    let (with, result) = (partner(with)?, card_called(result)?);
    Some(Effect::Custom(
        format!("{MELD_EFFECT}{with}|{result}").into(),
    ))
}

/// "you both own and control this and [its meld partner]" (after [`meld_block`]).
fn own_and_control_pair(c: &str) -> Option<Condition> {
    let with = end(c).strip_prefix("you both own and control this and ")?;
    let with = partner(with)?;
    Some(Condition::Custom(
        format!("{MELD_PAIR_CONDITION}{with}").into(),
    ))
}

/// "…if [condition and] you both own and control [this] and a creature named [partner],
/// [you may pay … If you do,] exile them, then meld them into [result]." The names may
/// contain commas and "and", so each is written as one word before the ability is parsed, and
/// "them" as the two it means; a condition joined to it with "and" is parsed apart.
fn meld_block(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let text = block.trim();
    // ASCII lowercasing keeps byte offsets the same as in `text`.
    let lower = text.to_ascii_lowercase();
    let meld = ", exile them, then meld them into ";
    let m = lower.find(meld)?;
    let own = "you both own and control ";
    let mut i = lower[..m].find(own)?;
    let named = lower[i..m].find(" named ")? + i;
    // The partner's name ends where the rest of the ability continues.
    let j = [", exile them", ", you may pay "]
        .iter()
        .filter_map(|p| lower[named..].find(p).map(|k| k + named))
        .min()?;
    // "~ and a creature named [partner]".
    let (_, with) = text[i + own.len()..j].split_once(" and ")?;
    let (kind, name) = with.split_once(" named ")?;
    let with = format!("{kind} named {}", name.replace(' ', "_"));
    // The result's name ends its sentence.
    let after = m + meld.len();
    let k = lower[after..]
        .find(". ")
        .map_or(text.len(), |k| k + after + 1);
    let result = text[after..k].trim_end_matches('.').replace(' ', "_");
    // "if [condition] and you both own and control …".
    let mut extra = None;
    if lower[..i].ends_with(" and ") {
        let if_at = lower[..i].rfind("if ")?;
        let cond = &lower[if_at + 3..i - 5];
        extra = Some(crate::oracle::statics::parse_condition(cond, ctx)?);
        i = if_at + 3;
    }
    let rewritten = format!(
        "{}{own}this and {with}{}, exile this and {with}, then meld them into {result}.{}",
        &text[..i],
        &text[j..m],
        &text[k..],
    );
    let mut out = crate::oracle::parse_ability(&rewritten, ctx)?;
    for a in out.iter_mut() {
        let a = Arc::make_mut(a);
        a.text = text.to_string();
        if let (Some(extra), AbilityKind::Triggered(t)) = (&extra, &mut a.kind) {
            let c = t.intervening_if.take()?;
            t.intervening_if = Some(Condition::And(vec![extra.clone(), c]));
        }
    }
    Some(out)
}

inventory::submit! { TriggerPattern { name: "this creature mutates", priority: 0, parse: mutates_trigger } }
inventory::submit! { EffectPattern { name: "exile them, then meld them", priority: 0, parse: meld_into } }
inventory::submit! { ConditionPattern { name: "you both own and control this and its meld partner", priority: 0, parse: own_and_control_pair } }
inventory::submit! { AbilityPattern { name: "meld pair abilities", priority: 0, parse: meld_block } }

/// "If ~ and a creature named [partner] are attacking, and you both own and control them,
/// exile them, then meld them into [result]" (Mishra, Claimed by Gix).
fn meld_attacking_pair(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l.trim()).strip_prefix("if ~ and ")?;
    let (with, rest) = r.split_once(" are attacking, and you both own and control them, ")?;
    let result = rest.strip_prefix("exile them, then meld them into ")?;
    let (with, result) = (partner(with)?, card_called(result)?);
    Some(Effect::Custom(
        format!("{MELD_ATTACKING_PAIR}{with}|{result}").into(),
    ))
}

inventory::submit! { EffectPattern { name: "if ~ and its meld partner are attacking, meld them", priority: 0, parse: meld_attacking_pair } }

/// "It enters tapped and attacking." after [`meld_attacking_pair`].
fn meld_enters_attacking(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(l.trim()) != "it enters tapped and attacking" {
        return false;
    }
    fn last(e: &mut Effect) -> Option<&mut SmolStr> {
        match e {
            Effect::Seq(v) => v.last_mut().and_then(last),
            Effect::Custom(n) if n.starts_with(MELD_ATTACKING_PAIR) => Some(n),
            _ => None,
        }
    }
    let Some(n) = last(prev) else {
        return false;
    };
    *n = format!("{n}{MELD_ENTERS_ATTACKING}").into();
    true
}

inventory::submit! { super::FollowupPattern { name: "the melded permanent enters tapped and attacking", priority: 0, apply: meld_enters_attacking } }
