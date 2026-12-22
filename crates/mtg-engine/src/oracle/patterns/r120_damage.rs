//! Oracle patterns for excess damage (CR 120.4a, 120.10) and for choosing a source of
//! damage (CR 120.7, 609.7).

use super::{AbilityPattern, EffectPattern, TriggerPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_object_phrase};
use crate::oracle::CompileContext;
use crate::types::Color;

/// Rewrites the damage effects of a body so their excess is dealt to `excess_to` (or, with
/// `None`, to the controller of the object dealt damage).
fn with_excess(e: Effect, excess_to: &Option<Sel>) -> Option<Effect> {
    match e {
        Effect::DealDamage { source, amount, to } => Some(Effect::DealDamageExcess {
            excess_to: excess_to
                .clone()
                .unwrap_or_else(|| Sel::Players(PlayerRef::ControllerOf(Box::new(to.clone())))),
            source,
            amount,
            to,
        }),
        Effect::Seq(v) => {
            let mut found = false;
            let mut out = Vec::new();
            for x in v {
                match (found, x) {
                    (false, x @ Effect::DealDamage { .. }) => {
                        found = true;
                        out.push(with_excess(x, excess_to)?);
                    }
                    (_, x) => out.push(x),
                }
            }
            found.then_some(Effect::Seq(out))
        }
        _ => None,
    }
}

/// "[~ deals N damage to target creature.] Excess damage is dealt to that creature's
/// controller instead." (CR 120.4a).
fn excess_to_controller(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = block.trim();
    let rest = [
        " Excess damage is dealt to that creature's controller instead.",
        " Excess damage is dealt to that permanent's controller instead.",
        " Excess damage is dealt to its controller instead.",
    ]
    .iter()
    .find_map(|s| t.strip_suffix(s))?;
    let mut out = Vec::new();
    for a in crate::oracle::parse_ability(rest, ctx)? {
        let kind = match a.kind.clone() {
            AbilityKind::Spell(mut s) => {
                let excess_to = Sel::Players(PlayerRef::ControllerOf(Box::new(Sel::Target(0))));
                s.body.effect = with_excess(s.body.effect, &Some(excess_to))?;
                AbilityKind::Spell(s)
            }
            // "Whenever ~ attacks, it deals damage equal to its power to up to one other
            // target creature. Excess damage is dealt to that creature's controller
            // instead." (Ravenous Tyrannosaurus): the damaged creature's controller.
            AbilityKind::Triggered(mut tr) => {
                tr.body.effect = with_excess(tr.body.effect, &None)?;
                AbilityKind::Triggered(tr)
            }
            AbilityKind::Activated(mut act) => {
                act.body.effect = with_excess(act.body.effect, &None)?;
                AbilityKind::Activated(act)
            }
            _ => return None,
        };
        out.push(AbilityDef::with_link(kind, t, a.link));
    }
    Some(out)
}

/// "Target creature you control deals damage equal to its power to target creature you
/// don't control. If the creature you control has trample, excess damage is dealt to that
/// creature's controller instead." (Ram Through): the excess goes to the damaged
/// creature's controller only if the source has the keyword as the spell resolves
/// (CR 120.4a, 608.2c).
fn conditional_excess_to_controller(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let t = block.trim();
    let (rest, cond) = t.split_once(" If the creature you control has ")?;
    let kw =
        cond.strip_suffix(", excess damage is dealt to that creature's controller instead.")?;
    let kw = crate::keywords::KeywordKind::from_name(kw)?;
    let [a] = &crate::oracle::parse_ability(rest, ctx)?[..] else {
        return None;
    };
    let AbilityKind::Spell(mut s) = a.kind.clone() else {
        return None;
    };
    // The single damage event: from a target creature you control to another target.
    let Effect::DealDamage { source, amount, to } = s.body.effect.clone() else {
        return None;
    };
    let (Sel::Target(src_slot), Sel::Target(_)) = (&source, &to) else {
        return None;
    };
    if s.body.targets.get(*src_slot as usize)?.text != "target creature you control" {
        return None;
    }
    let excess = Effect::DealDamageExcess {
        source: source.clone(),
        amount: amount.clone(),
        to: to.clone(),
        excess_to: Sel::Players(PlayerRef::ControllerOf(Box::new(to.clone()))),
    };
    s.body.effect = Effect::If {
        cond: Condition::SelMatches(source.clone(), Filter::HasKeyword(kw)),
        then: Box::new(excess),
        otherwise: Box::new(Effect::DealDamage { source, amount, to }),
    };
    Some(vec![AbilityDef::with_link(
        AbilityKind::Spell(s),
        t,
        a.link,
    )])
}

inventory::submit! { AbilityPattern { name: "conditional excess damage to controller", priority: 0, parse: conditional_excess_to_controller } }

/// "[objects] is dealt excess [noncombat] damage" (CR 120.10).
fn dealt_excess(r: &str) -> Option<(TriggerCond, Sel, PlayerRef)> {
    let r = end(r);
    let (what, noncombat_only) =
        if let Some(w) = r.strip_suffix(" is dealt excess noncombat damage") {
            (w, true)
        } else {
            (r.strip_suffix(" is dealt excess damage")?, false)
        };
    let what = what
        .strip_prefix("a ")
        .or_else(|| what.strip_prefix("an "))
        .unwrap_or(what);
    let (filter, _, tail) = parse_object_phrase(what)?;
    if !end(tail).is_empty() {
        return None;
    }
    Some((
        TriggerCond::DealtExcessDamage {
            filter,
            noncombat_only,
        },
        Sel::TriggerObject,
        PlayerRef::TriggerPlayer,
    ))
}

/// "the next time a [red] source of your choice would deal damage to you this turn,
/// prevent that damage" (CR 120.7, 609.7a): the player chooses a source of damage as the
/// effect resolves; the shield applies to the next damage that source would deal to them.
fn next_time_source_of_your_choice(l: &str, _b: &mut Builder) -> Option<Effect> {
    let rest = end(l).strip_prefix("the next time ")?;
    let (quality, rest) = rest.split_once(
        "source of your choice would deal damage to you this turn, prevent that damage",
    )?;
    if !end(rest).is_empty() {
        return None;
    }
    let quality = quality.trim();
    let quality = quality
        .strip_prefix("a ")
        .or_else(|| quality.strip_prefix("an "))
        .unwrap_or(quality)
        .trim();
    let color = |w: &str| {
        Some(match w {
            "white" => Color::White,
            "blue" => Color::Blue,
            "black" => Color::Black,
            "red" => Color::Red,
            "green" => Color::Green,
            _ => return None,
        })
    };
    let filter = if quality.is_empty() {
        Filter::Any
    } else if let Some(c) = color(quality) {
        Filter::Color(c)
    } else {
        let (f, _, tail) = parse_object_phrase(quality)?;
        if !end(tail).is_empty() {
            return None;
        }
        f
    };
    const SOURCE: Var = vars::USER + 90;
    Some(Effect::seq(vec![
        Effect::ChooseSource {
            who: PlayerRef::You,
            filter: filter.clone(),
            var: SOURCE,
        },
        Effect::AddReplacement {
            def: ReplacementDef {
                event: ReplacementEvent::Damage {
                    source: Filter::and(vec![Filter::In(Box::new(Sel::Var(SOURCE))), filter]),
                    to_players: Some(PlayerFilter::You),
                    to_objects: None,
                    combat_only: false,
                },
                action: ReplacementAction::Prevent,
                self_replacement: false,
                optional: false,
            },
            duration: Duration::EndOfTurn,
            uses: Some(1),
        },
    ]))
}

inventory::submit! { AbilityPattern { name: "excess damage to controller", priority: 0, parse: excess_to_controller } }
inventory::submit! { EffectPattern { name: "next time a source of your choice", priority: 0, parse: next_time_source_of_your_choice } }
inventory::submit! { TriggerPattern { name: "dealt excess damage", priority: 0, parse: dealt_excess } }
