//! Rule-modifying effects created by resolving spells and abilities for a duration
//! ([`PlayerModification::Rule`], see `game_rules.rs`), and related one-shot wordings:
//!
//! - "Attacking doesn't cause creatures you control to tap this combat [if ~ is
//!   untapped]." (CR 508.1f)
//! - "[Spells you control] can't be countered by [blue or black spells] this turn[, and
//!   ...]." (CR 701.6)
//! - "The next time target creature adapts this turn, it adapts as though it had no +1/+1
//!   counters on it." (CR 701.46a; once)
//! - "For each planeswalker you control, you may activate one of its loyalty abilities once
//!   this turn as though none of its loyalty abilities have been activated this turn."
//!   (CR 606.3)
//! - "If a spell or ability that targets that creature would cause a source to deal damage
//!   to that creature this turn, prevent that damage." (CR 615; a prevention effect,
//!   `ReplacementEvent::DamageCausedByTargeting`)
//! - "This ability still resolves if its target becomes illegal." (a followup marking the
//!   body, [`Effect::ResolvesDespiteIllegalTargets`]: an exception to CR 608.2b)

use super::{EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::{object_ref, parse_clause, Builder};
use crate::oracle::phrases::{end, parse_object_phrase, parse_target};

fn rule_effect(rule: GameRule, condition: Option<Condition>, once: bool, d: Duration) -> Effect {
    Effect::AddPlayerEffect {
        who: PlayerRef::You,
        effect: PlayerModification::Rule {
            rule,
            condition,
            once,
        },
        duration: d,
    }
}

/// "Attacking doesn't cause creatures you control to tap this combat if ~ is untapped."
fn attack_without_tapping(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).trim().strip_prefix("attacking doesn't cause ")?;
    let (what, r) = r.split_once(" to tap this combat")?;
    let (f, plural, tail) = parse_object_phrase(what)?;
    if !plural || !end(tail).trim().is_empty() {
        return None;
    }
    let f = Filter::and(vec![
        Filter::Permanent,
        crate::oracle::phrases::without_probe_card(f),
    ]);
    let condition = match r {
        "" => None,
        // Untapped is a permanent's status (CR 110.5): once ~ has left the battlefield it
        // isn't untapped (register `rule-condition-source-left-battlefield`).
        " if ~ is untapped" => Some(Condition::SelMatches(
            Sel::This,
            Filter::And(vec![Filter::Permanent, Filter::Untapped]),
        )),
        _ => return None,
    };
    Some(rule_effect(
        GameRule::AttacksWithoutTapping(f),
        condition,
        false,
        Duration::EndOfCombat,
    ))
}

/// "Spells you control can't be countered by blue or black spells this turn", optionally
/// followed by ", and [another instruction]".
fn cant_be_countered_by(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l).trim();
    let i = l.find(" can't be countered by ")?;
    let (what, w_plural, tail) = parse_object_phrase(&l[..i])?;
    if !w_plural || !tail.trim().is_empty() {
        return None;
    }
    let rest = &l[i + " can't be countered by ".len()..];
    let j = rest.find(" this turn")?;
    let (by, b_plural, tail) = parse_object_phrase(&rest[..j])?;
    if !b_plural || !tail.trim().is_empty() {
        return None;
    }
    let after = &rest[j + " this turn".len()..];
    let first = rule_effect(
        GameRule::CantBeCounteredBy { what, by },
        None,
        false,
        Duration::EndOfTurn,
    );
    if after.is_empty() {
        return Some(first);
    }
    let more = after.strip_prefix(", and ")?;
    let second = parse_clause(more, b)?;
    Some(Effect::Seq(vec![first, second]))
}

/// "The next time target creature adapts this turn, it adapts as though it had no +1/+1
/// counters on it."
fn next_adapt(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).trim().strip_prefix("the next time ")?;
    let (who, r) =
        r.split_once(" adapts this turn, it adapts as though it had no +1/+1 counters on it")?;
    if !r.is_empty() {
        return None;
    }
    let what = if who.starts_with("target ") {
        let (spec, tail) = parse_target(who)?;
        if !tail.trim().is_empty() {
            return None;
        }
        let slot = b.add_target(spec, who);
        Sel::Target(slot)
    } else {
        let (sel, tail) = object_ref(who, b)?;
        if !tail.trim().is_empty() {
            return None;
        }
        sel
    };
    Some(rule_effect(
        GameRule::AdaptsAsThoughNoCounters(Filter::In(Box::new(what))),
        None,
        true,
        Duration::EndOfTurn,
    ))
}

/// "For each planeswalker you control, you may activate one of its loyalty abilities once
/// this turn as though none of its loyalty abilities have been activated this turn."
fn extra_loyalty_activation(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).trim().strip_prefix("for each ")?;
    let (what, r) = r.split_once(", ")?;
    if r != "you may activate one of its loyalty abilities once this turn as though none of its loyalty abilities have been activated this turn" {
        return None;
    }
    let (f, _, tail) = parse_object_phrase(what)?;
    if !tail.trim().is_empty() {
        return None;
    }
    let f = Filter::and(vec![
        Filter::Permanent,
        crate::oracle::phrases::without_probe_card(f),
    ]);
    Some(rule_effect(
        GameRule::ExtraLoyaltyActivation(f),
        None,
        false,
        Duration::EndOfTurn,
    ))
}

/// "If a spell or ability that targets that creature would cause a source to deal damage
/// to that creature this turn, prevent that damage."
fn prevent_targeting_damage(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l)
        .trim()
        .strip_prefix("if a spell or ability that targets ")?;
    let (who, r) = r.split_once(" would cause a source to deal damage to ")?;
    let (again, r) = r.split_once(" this turn, prevent that damage")?;
    if who != again || !r.is_empty() {
        return None;
    }
    let (sel, tail) = object_ref(who, b)?;
    if !tail.trim().is_empty() {
        return None;
    }
    Some(Effect::AddReplacement {
        def: ReplacementDef {
            event: ReplacementEvent::DamageCausedByTargeting(Filter::In(Box::new(sel))),
            action: ReplacementAction::Prevent,
            self_replacement: false,
            optional: false,
        },
        duration: Duration::EndOfTurn,
        uses: None,
    })
}

/// "This ability still resolves if its target becomes illegal." (also "This spell ...",
/// "... if its targets become illegal").
fn still_resolves(s: &str, e: &mut Effect, _b: &mut Builder) -> bool {
    if !matches!(
        end(s).trim(),
        "this ability still resolves if its target becomes illegal"
            | "this ability still resolves if its targets become illegal"
            | "this spell still resolves if its target becomes illegal"
            | "this spell still resolves if its targets become illegal"
    ) {
        return false;
    }
    let prev = std::mem::take(e);
    *e = Effect::Seq(vec![prev, Effect::ResolvesDespiteIllegalTargets]);
    true
}

inventory::submit! { EffectPattern { name: "game rule: attacking doesn't cause creatures to tap this combat", priority: 100, parse: attack_without_tapping } }
inventory::submit! { EffectPattern { name: "game rule: can't be countered by [spells] this turn", priority: 100, parse: cant_be_countered_by } }
inventory::submit! { EffectPattern { name: "game rule: the next time it adapts, as though no counters", priority: 100, parse: next_adapt } }
inventory::submit! { EffectPattern { name: "game rule: one more loyalty activation this turn", priority: 100, parse: extra_loyalty_activation } }
inventory::submit! { EffectPattern { name: "prevention: damage caused by spells and abilities that target it", priority: 100, parse: prevent_targeting_damage } }
inventory::submit! { FollowupPattern { name: "this ability still resolves if its target becomes illegal", priority: 100, apply: still_resolves } }
