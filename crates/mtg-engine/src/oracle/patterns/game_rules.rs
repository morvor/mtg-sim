//! Rule-modifying static abilities ([`GameRule`], [`StaticEffect::Rule`]; see
//! `game_rules.rs`), and the replacement effects of the same family that change one
//! event of the rules (copying a spell, countering a spell, rolling dice):
//!
//! - "[~ / permanents] can't be attacked" (also "... can't be attacked and has "..."").
//! - "Lethal damage dealt to [creatures] is determined by their power rather than their
//!   toughness."
//! - "~ can't be destroyed by lethal damage unless lethal damage dealt by a single source
//!   is marked on it."
//! - "All damage is dealt to you as though its source had infect."
//! - "[Colors] permanents and spells are colorless sources of damage."
//! - "[Kind] counters can't be removed from [permanents]."
//! - "[Planeswalkers] aren't put into their owners' graveyards for having 0 loyalty."
//! - "Rather than pay {2} for each previous time you've cast ~ from the command zone this
//!   game, pay N life that many times." (functions everywhere).
//! - "You draw cards from the bottom of your library rather than the top."
//! - "If damage dealt to [a planeswalker] would result in all loyalty counters on it being
//!   removed, instead all but one of those counters are removed."
//! - "[Each opponent] can't venture into the dungeon more than once each turn."
//! - "If ~'s power is negative, [it] assigns combat damage as though [its] power were
//!   positive."
//! - "~ can't be the target of spells that can target only [Walls] or of abilities that
//!   can target only [Walls]."
//! - "If you would copy a spell one or more times, instead copy it that many times plus an
//!   additional time. You may choose new targets for the additional copy." (a replacement
//!   of copying, `ReplacementEvent::CopySpell`).
//! - "If a spell or ability you control would counter a spell, instead exile that spell and
//!   you may play that card without paying its mana cost." (a replacement of countering,
//!   `ReplacementEvent::Countered`).
//! - "If you would roll one or more six-sided dice, instead roll them and you may exchange
//!   one result with ~'s base power or base toughness." (`DiceStatic::ExchangeWithBasePT`).

use super::StaticPattern;
use crate::ability::*;
use crate::oracle::phrases::{end, parse_object_phrase, subtype_word};
use crate::oracle::CompileContext;
use crate::types::Color;

fn rule(r: GameRule, text: &str) -> Vec<Ability> {
    vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(StaticEffect::Rule(r))),
        text,
    )]
}

fn static_ability(e: StaticEffect, text: &str) -> Vec<Ability> {
    vec![AbilityDef::new(
        AbilityKind::Static(StaticAbility::new(e)),
        text,
    )]
}

/// A whole object phrase naming permanents ("~", "creatures you control", "planeswalkers
/// you control", "permanents your opponents control"); singular phrases with an article
/// too ("a planeswalker you control").
pub(crate) fn objects(s: &str) -> Option<Filter> {
    let s = s.trim();
    if s == "~" {
        return Some(Filter::Source);
    }
    let s = s
        .strip_prefix("a ")
        .or_else(|| s.strip_prefix("an "))
        .unwrap_or(s);
    let (f, _, tail) = parse_object_phrase(s)?;
    if !end(tail).trim().is_empty() {
        return None;
    }
    Some(Filter::and(vec![
        Filter::Permanent,
        crate::oracle::phrases::without_probe_card(f),
    ]))
}

/// A player phrase as the subject of a rule: "you", "each opponent", "your opponents",
/// "each player", "players".
pub(crate) fn players(s: &str) -> Option<PlayerFilter> {
    Some(match s.trim() {
        "you" => PlayerFilter::You,
        "each opponent" | "your opponents" => PlayerFilter::Opponent,
        "each player" | "players" => PlayerFilter::Any,
        _ => return None,
    })
}

fn not_spell(ctx: &CompileContext) -> Option<()> {
    (!ctx.is_spell()).then_some(())
}

/// "[~ / permanents] can't be attacked", and "~ can't be attacked and has "[ability]""
/// (The Aetherspark, after "As long as ~ is attached to a creature, ").
fn cant_be_attacked(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let l = end(l).trim();
    if let Some(i) = l.find(" can't be attacked and has \"") {
        let subject = &l[..i];
        let f = objects(subject)?;
        // The granted ability, from the original text (its case matters).
        let lower = text.to_lowercase();
        let j = lower.find(" can't be attacked and has \"")?;
        let granted = &text[j + " can't be attacked and has ".len()..];
        let mut v = crate::oracle::statics::parse_static(&format!("~ has {granted}"), ctx)?;
        if v.iter()
            .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
        {
            return None;
        }
        v.insert(0, rule(GameRule::CantBeAttacked(f), text).remove(0));
        return Some(v);
    }
    let subject = l.strip_suffix(" can't be attacked")?;
    Some(rule(GameRule::CantBeAttacked(objects(subject)?), text))
}

/// "Lethal damage dealt to [creatures] is determined by their power rather than their
/// toughness." (CR 704.5g, 120.4a).
fn lethal_by_power(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let what = end(l)
        .trim()
        .strip_prefix("lethal damage dealt to ")?
        .strip_suffix(" is determined by their power rather than their toughness")?;
    Some(rule(GameRule::LethalDamageByPower(objects(what)?), text))
}

/// "~ can't be destroyed by lethal damage unless lethal damage dealt by a single source is
/// marked on it." (an exception to CR 704.5g).
fn lethal_from_one_source(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let what = end(l).trim().strip_suffix(
        " can't be destroyed by lethal damage unless lethal damage dealt by a single source is marked on it",
    )?;
    Some(rule(
        GameRule::LethalDamageOnlyFromOneSource(objects(what)?),
        text,
    ))
}

/// "All damage is dealt to you as though its source had infect." (CR 120.3b, 702.90b).
fn damage_as_though_infect(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let who = end(l)
        .trim()
        .strip_prefix("all damage is dealt to ")?
        .strip_suffix(" as though its source had infect")?;
    Some(rule(GameRule::DamageAsThoughInfect(players(who)?), text))
}

/// "[color], [color], and/or [color]" color words joined by "or" or "and/or".
fn colors(s: &str) -> Option<Vec<Color>> {
    let s = s
        .replace(" and/or ", ", ")
        .replace(" or ", ", ")
        .replace(",,", ",");
    let v: Option<Vec<Color>> = s.split(", ").map(|w| Color::from_word(w.trim())).collect();
    v.filter(|v| !v.is_empty())
}

/// "Black and/or red permanents and spells are colorless sources of damage." (the objects
/// are colorless as sources of damage, CR 702.16e).
fn colorless_sources(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let what = end(l)
        .trim()
        .strip_suffix(" are colorless sources of damage")?;
    let (cs, kinds) = what
        .strip_suffix(" permanents and spells")
        .map(|c| (c, vec![Filter::Permanent, Filter::Spell]))
        .or_else(|| {
            what.strip_suffix(" permanents")
                .map(|c| (c, vec![Filter::Permanent]))
        })
        .or_else(|| {
            what.strip_suffix(" spells")
                .map(|c| (c, vec![Filter::Spell]))
        })?;
    let cs = colors(cs)?;
    let color = match cs.as_slice() {
        [c] => Filter::Color(*c),
        _ => Filter::Or(cs.into_iter().map(Filter::Color).collect()),
    };
    let kind = match kinds.as_slice() {
        [k] => k.clone(),
        _ => Filter::Or(kinds),
    };
    Some(rule(
        GameRule::ColorlessDamageSources(Filter::And(vec![color, kind])),
        text,
    ))
}

/// "[Kind] counters can't be removed from [permanents]." (CR 122).
fn counters_stay(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let l = end(l).trim();
    let (kind, rest) = crate::oracle::costs::counter_kind(l)?;
    let what = rest
        .trim_start()
        .strip_prefix("counters can't be removed from ")?;
    Some(rule(
        GameRule::CountersCantBeRemoved {
            kind,
            from: objects(what)?,
        },
        text,
    ))
}

/// "[Planeswalkers] aren't put into their owners' graveyards for having 0 loyalty."
/// (an exception to CR 704.5i).
fn survives_zero_loyalty(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let what = end(l)
        .trim()
        .strip_suffix(" aren't put into their owners' graveyards for having 0 loyalty")?;
    Some(rule(GameRule::SurvivesZeroLoyalty(objects(what)?), text))
}

/// "Rather than pay {2} for each previous time you've cast ~ from the command zone this
/// game, pay N life that many times." (CR 903.8): functions wherever the card is, as it's
/// cast from the command zone.
fn commander_tax_in_life(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let n = end(l)
        .trim()
        .strip_prefix(
            "rather than pay {2} for each previous time you've cast ~ from the command zone this game, pay ",
        )?
        .strip_suffix(" life that many times")?;
    let life: u32 = n.parse().ok()?;
    let mut s = StaticAbility::new(StaticEffect::Rule(GameRule::CommanderTaxInLife { life }));
    s.zone = FunctionZone::Anywhere;
    Some(vec![AbilityDef::new(AbilityKind::Static(s), text)])
}

/// "You draw cards from the bottom of your library rather than the top." (CR 121.1).
fn draw_from_bottom(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let who = match end(l).trim() {
        "you draw cards from the bottom of your library rather than the top" => PlayerFilter::You,
        "each player draws cards from the bottom of their library rather than the top"
        | "players draw cards from the bottom of their libraries rather than the top" => {
            PlayerFilter::Any
        }
        "your opponents draw cards from the bottom of their libraries rather than the top" => {
            PlayerFilter::Opponent
        }
        _ => return None,
    };
    Some(rule(GameRule::DrawFromBottom(who), text))
}

/// "If damage dealt to [a planeswalker] would result in all loyalty counters on it being
/// removed, instead all but one of those counters are removed." (CR 120.3c, 614.1).
fn last_loyalty(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let what = end(l)
        .trim()
        .strip_prefix("if damage dealt to ")?
        .strip_suffix(
            " would result in all loyalty counters on it being removed, instead all but one of those counters are removed",
        )?;
    Some(rule(GameRule::DamageLeavesOneLoyalty(objects(what)?), text))
}

/// "[Each opponent] can't venture into the dungeon more than [once/twice] each turn."
/// (CR 701.49).
fn venture_limit(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let l = end(l).trim();
    let i = l.find(" can't venture into the dungeon more than ")?;
    let who = players(&l[..i])?;
    let max = match l[i..]
        .strip_prefix(" can't venture into the dungeon more than ")?
        .strip_suffix(" each turn")?
    {
        "once" => 1,
        "twice" => 2,
        _ => return None,
    };
    Some(rule(GameRule::MaxVenturesPerTurn { who, max }, text))
}

/// "If ~'s power is negative, [it/he/she] assigns combat damage as though [its/his/her]
/// power were positive." (CR 510.1a).
fn negative_power(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let r = end(l).trim().strip_prefix("if ~'s power is negative, ")?;
    let ok = ["it", "he", "she", "they", "~"].iter().any(|subj| {
        ["its", "his", "her", "their", "~'s"].iter().any(|poss| {
            let verb = if *subj == "they" { "assign" } else { "assigns" };
            r == format!("{subj} {verb} combat damage as though {poss} power were positive")
        })
    });
    ok.then(|| {
        rule(
            GameRule::NegativePowerAssignsAsPositive(Filter::Source),
            text,
        )
    })
}

/// "~ can't be the target of spells that can target only Walls or of abilities that can
/// target only Walls." (CR 115.4).
fn cant_be_targeted_by_only(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let l = end(l).trim();
    let i = l.find(" can't be the target of spells that can target only ")?;
    let what = objects(&l[..i])?;
    let rest = &l[i + " can't be the target of spells that can target only ".len()..];
    let (a, b) = rest.split_once(" or of abilities that can target only ")?;
    if a != b {
        return None;
    }
    let only = Filter::Subtype(subtype_word(a.strip_suffix('s')?)?);
    Some(rule(GameRule::CantBeTargetedByOnly { what, only }, text))
}

/// "If you would copy a spell one or more times, instead copy it that many times plus an
/// additional time. You may choose new targets for the additional copy." (CR 707.10,
/// 614.1a).
fn copy_additional(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let r = end(l).trim().strip_prefix("if ")?;
    let (who, r) = r.split_once(
        " would copy a spell one or more times, instead copy it that many times plus ",
    )?;
    let who = players(who)?;
    let n = match r {
        "an additional time. you may choose new targets for the additional copy" => 1,
        "an additional time. you may choose new targets for the copy" => 1,
        _ => return None,
    };
    Some(static_ability(
        StaticEffect::Replacement(ReplacementDef {
            event: ReplacementEvent::CopySpell(who),
            action: ReplacementAction::Add(Value::c(n)),
            self_replacement: false,
            optional: false,
        }),
        text,
    ))
}

/// "If a spell or ability you control would counter a spell, instead exile that spell and
/// you may play that card without paying its mana cost." (CR 701.6, 614.1a).
fn counter_instead_exile(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let r = end(l).trim().strip_prefix("if a spell or ability ")?;
    let (who, r) = r.split_once(" would counter a spell, instead ")?;
    let by = match who {
        "you control" => PlayerFilter::You,
        "an opponent controls" => PlayerFilter::Opponent,
        _ => return None,
    };
    let (free, verb) = match r {
        "exile that spell and you may play that card without paying its mana cost" => {
            (true, "play")
        }
        "exile that spell and you may cast that card without paying its mana cost" => {
            (true, "cast")
        }
        _ => return None,
    };
    let then = if verb == "play" {
        Effect::PlayCard {
            who: PlayerRef::You,
            what: Sel::Var(vars::IT),
            free,
            optional: true,
        }
    } else {
        Effect::CastCard {
            who: PlayerRef::You,
            what: Sel::Var(vars::IT),
            free,
            optional: true,
        }
    };
    Some(static_ability(
        StaticEffect::Replacement(ReplacementDef {
            event: ReplacementEvent::Countered {
                what: Filter::Spell,
                by,
            },
            action: ReplacementAction::Instead(Box::new(Effect::Seq(vec![
                Effect::Exile {
                    what: Sel::TriggerObject,
                    face_down: false,
                    link: false,
                },
                then,
            ]))),
            self_replacement: false,
            optional: false,
        }),
        text,
    ))
}

/// "six-sided" → 6.
fn sided(w: &str) -> Option<u32> {
    Some(match w {
        "four-sided" => 4,
        "six-sided" => 6,
        "eight-sided" => 8,
        "ten-sided" => 10,
        "twelve-sided" => 12,
        "twenty-sided" => 20,
        _ => return None,
    })
}

/// "If you would roll one or more six-sided dice, instead roll them and you may exchange
/// one result with ~'s base power or base toughness." (CR 706, 208.4b).
fn exchange_die_result(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    not_spell(ctx)?;
    let r = end(l)
        .trim()
        .strip_prefix("if you would roll one or more ")?;
    let (kind, r) = r.split_once(' ')?;
    let sides = sided(kind)?;
    if r != "dice, instead roll them and you may exchange one result with ~'s base power or base toughness" {
        return None;
    }
    Some(static_ability(
        StaticEffect::Dice(crate::dice::DiceStatic::ExchangeWithBasePT {
            who: PlayerRel::You,
            sides,
        }),
        text,
    ))
}

inventory::submit! { StaticPattern { name: "game rule: can't be attacked", priority: 100, parse: cant_be_attacked } }
inventory::submit! { StaticPattern { name: "game rule: lethal damage by power", priority: 100, parse: lethal_by_power } }
inventory::submit! { StaticPattern { name: "game rule: lethal damage from a single source", priority: 100, parse: lethal_from_one_source } }
inventory::submit! { StaticPattern { name: "game rule: damage as though its source had infect", priority: 100, parse: damage_as_though_infect } }
inventory::submit! { StaticPattern { name: "game rule: colorless sources of damage", priority: 100, parse: colorless_sources } }
inventory::submit! { StaticPattern { name: "game rule: counters can't be removed", priority: 100, parse: counters_stay } }
inventory::submit! { StaticPattern { name: "game rule: survives 0 loyalty", priority: 100, parse: survives_zero_loyalty } }
inventory::submit! { StaticPattern { name: "game rule: commander tax in life", priority: 100, parse: commander_tax_in_life } }
inventory::submit! { StaticPattern { name: "game rule: draw from the bottom", priority: 100, parse: draw_from_bottom } }
inventory::submit! { StaticPattern { name: "game rule: damage leaves the last loyalty counter", priority: 100, parse: last_loyalty } }
inventory::submit! { StaticPattern { name: "game rule: venture limit", priority: 100, parse: venture_limit } }
inventory::submit! { StaticPattern { name: "game rule: negative power assigns as positive", priority: 100, parse: negative_power } }
inventory::submit! { StaticPattern { name: "game rule: can't be targeted by only-[subtype] spells", priority: 100, parse: cant_be_targeted_by_only } }
inventory::submit! { StaticPattern { name: "replacement: copy a spell an additional time", priority: 100, parse: copy_additional } }
inventory::submit! { StaticPattern { name: "replacement: countering a spell exiles it instead", priority: 100, parse: counter_instead_exile } }
inventory::submit! { StaticPattern { name: "dice: exchange a result with base power or toughness", priority: 100, parse: exchange_die_result } }
