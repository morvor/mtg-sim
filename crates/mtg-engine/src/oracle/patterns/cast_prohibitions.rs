//! Rule-modifying effects that prohibit casting spells or playing lands (CR 601.3, 305.1;
//! [`GameRule`]s read by `cast_rules.rs`, and restrictions):
//!
//! - "You may cast ~ from your graveyard, but not from anywhere else." (a permission and
//!   [`GameRule::CastOnlyFromOwn`]).
//! - "[Players] can't cast spells that share a color with the spell most recently cast
//!   this turn." ([`GameRule::CantCastSharingColorWithLastSpell`]).
//! - "You can cast only one more spell this turn." (a resolved effect,
//!   [`GameRule::OnlyMoreSpellsThisTurn`]).
//! - "A player who controls more permanents than each other player can't play lands or
//!   cast artifact, creature, or enchantment spells." (restrictions on the players a
//!   [`PlayerFilter::History`] picks out; "That player may sacrifice a permanent ... for
//!   that player to ignore this effect until end of turn" is `r116_special_actions`).

use super::{EffectPattern, StaticPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::{end, parse_number};
use crate::oracle::CompileContext;

fn stat(e: StaticEffect, zone: FunctionZone, text: &str) -> Ability {
    let mut s = StaticAbility::new(e);
    s.zone = zone;
    AbilityDef::new(AbilityKind::Static(s), text)
}

/// "You may cast ~ from your graveyard, but not from anywhere else.": the permission (the
/// compiled "You may cast ~ from your graveyard.") and a rule that functions in every zone
/// the card could be cast from (CR 604.6).
fn cast_only_from_own(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let head = end(l).trim().strip_suffix(", but not from anywhere else")?;
    let zone_word = head.strip_prefix("you may cast ~ from your ")?;
    let zone = match zone_word {
        "graveyard" => ZoneKind::Graveyard,
        _ => return None,
    };
    let mut v = crate::oracle::statics::parse_static(&format!("{head}."), ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    if !matches!(&a.kind, AbilityKind::Static(s) if matches!(&s.effect,
        StaticEffect::PlayPermission(p) if p.zone == zone && matches!(p.what, Filter::Source)))
    {
        return None;
    }
    v = v
        .into_iter()
        .map(|a| AbilityDef::new(a.kind.clone(), text))
        .collect();
    v.push(stat(
        StaticEffect::Rule(GameRule::CastOnlyFromOwn {
            what: Filter::Source,
            zone,
        }),
        FunctionZone::Anywhere,
        text,
    ));
    Some(v)
}

/// "[Players] can't cast spells that share a color with the spell most recently cast this
/// turn."
fn cant_cast_sharing_color(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let who = end(l).trim().strip_suffix(
        " can't cast spells that share a color with the spell most recently cast this turn",
    )?;
    let who = super::game_rules::players(who)?;
    Some(vec![stat(
        StaticEffect::Rule(GameRule::CantCastSharingColorWithLastSpell(who)),
        FunctionZone::Battlefield,
        text,
    )])
}

/// "A player who controls more [permanents] than each other player": no other player
/// controls as many (the player checked is the iterated player).
pub(crate) fn controls_more_than_each_other(f: Filter) -> PlayerFilter {
    let me = PlayerRef::Iterated;
    let mine = Filter::and(vec![
        f.clone(),
        Filter::ControllerMatches(Box::new(PlayerFilter::Ref(Box::new(me.clone())))),
    ]);
    let others = PlayerRef::Each(PlayerFilter::Not(Box::new(PlayerFilter::Ref(Box::new(me)))));
    PlayerFilter::History(Box::new(Condition::Not(Box::new(
        Condition::PlayerMatches(
            others,
            PlayerFilter::Controls(Box::new(f), Cmp::Ge, Box::new(Value::Count(mine))),
        ),
    ))))
}

/// "A player who controls more permanents than each other player can't play lands or cast
/// artifact, creature, or enchantment spells."
fn most_permanents_cant_play(l: &str, text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if ctx.is_spell() {
        return None;
    }
    let r = end(l).trim().strip_prefix("a player who controls more ")?;
    let (noun, r) = r.split_once(" than each other player can't ")?;
    let f = match noun {
        "permanents" => Filter::Permanent,
        _ => return None,
    };
    let who = controls_more_than_each_other(f);
    let (lands, spells) = match r.strip_prefix("play lands or cast ") {
        Some(s) => (true, s),
        None => (false, r.strip_prefix("cast ")?),
    };
    let what = super::cast_restrictions_more::spells(spells)?;
    let mut v = Vec::new();
    if lands {
        v.push(stat(
            StaticEffect::Restriction(Restriction::CantPlayLands(who.clone())),
            FunctionZone::Battlefield,
            text,
        ));
    }
    v.push(stat(
        StaticEffect::Restriction(Restriction::CantCast { who, what }),
        FunctionZone::Battlefield,
        text,
    ));
    Some(v)
}

/// "You can cast only one more spell this turn." (a resolved effect for the rest of the
/// turn).
fn only_more_spells(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).trim().strip_prefix("you can cast only ")?;
    let (Value::Const(n), r) = parse_number(r)? else {
        return None;
    };
    let ok = match n {
        1 => r == "more spell this turn",
        _ => r == "more spells this turn",
    };
    if !ok || n < 1 {
        return None;
    }
    Some(Effect::AddPlayerEffect {
        who: PlayerRef::You,
        effect: PlayerModification::Rule {
            rule: GameRule::OnlyMoreSpellsThisTurn {
                n: n as u32,
                after: 0,
            },
            condition: None,
            once: false,
        },
        duration: Duration::EndOfTurn,
    })
}

inventory::submit! { StaticPattern { name: "cast rules: cast ~ from your graveyard, but not from anywhere else", priority: 110, parse: cast_only_from_own } }
inventory::submit! { StaticPattern { name: "cast rules: can't cast spells sharing a color with the last spell", priority: 100, parse: cant_cast_sharing_color } }
inventory::submit! { StaticPattern { name: "cast rules: the player with the most permanents can't play lands or cast spells", priority: 100, parse: most_permanents_cant_play } }
inventory::submit! { EffectPattern { name: "cast rules: you can cast only N more spells this turn", priority: 100, parse: only_more_spells } }

const REVEALED_UNPLAYABLE: &str = ". Until that player's next turn, that player plays with that card revealed in their hand and can't play it.";

/// "If ~ would die, return it to its owner's hand instead. Until that player's next turn,
/// that player plays with that card revealed in their hand and can't play it." (Firestorm
/// Phoenix): the compiled replacement, then a rule for the card's owner about the card it
/// returned ([`GameRule::RevealedAndUnplayable`], locked onto that card).
fn returned_revealed_unplayable(block: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let block = block.trim();
    if block.contains('\n') {
        return None;
    }
    let head = block.strip_suffix(REVEALED_UNPLAYABLE)?;
    if !head.ends_with("return it to its owner's hand instead") {
        return None;
    }
    let v = crate::oracle::parse_ability(&format!("{head}."), ctx)?;
    let [a] = v.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let AbilityKind::Static(StaticAbility {
        effect: StaticEffect::Replacement(def),
        ..
    }) = &mut kind
    else {
        return None;
    };
    let it = || Box::new(Sel::Var(vars::IT));
    let rule = Effect::AddPlayerEffect {
        who: PlayerRef::OwnerOf(it()),
        effect: PlayerModification::Rule {
            rule: GameRule::RevealedAndUnplayable {
                what: Filter::In(it()),
                turns: 0,
            },
            condition: None,
            once: false,
        },
        duration: Duration::Permanent,
    };
    def.action = ReplacementAction::Then(Box::new(def.action.clone()), Box::new(rule));
    Some(vec![AbilityDef::new(kind, block)])
}

inventory::submit! { super::AbilityPattern { name: "until that player's next turn, that player plays with that card revealed in their hand and can't play it", priority: 60, parse: returned_revealed_unplayable } }
