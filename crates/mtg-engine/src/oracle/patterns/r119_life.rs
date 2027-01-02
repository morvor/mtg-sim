//! Oracle patterns for life totals (CR 119): setting a life total ("Target player's life
//! total becomes 20", CR 119.5), exchanging life totals (CR 119.7, 119.8), and "Your life
//! total can't change" (as a static ability, or for a duration: "Until your next turn,
//! your life total can't change and you gain protection from everything.").

use super::{EffectPattern, StaticPattern};
use crate::ability::*;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::{end, parse_number, parse_player};
use crate::oracle::CompileContext;

/// A player phrase used as the subject of a sentence, adding a target slot for "target
/// player"/"target opponent".
fn subject(s: &str, b: &mut Builder) -> Option<PlayerRef> {
    // "that player": the player the text named earlier ("If target player has ..., exchange
    // life totals with that player").
    if s.trim() == "that player" {
        use super::oracle_hardening_referents::is_no_player_referent;
        if !is_no_player_referent(&b.it_player) && !matches!(b.it_player, PlayerRef::You) {
            return Some(b.it_player.clone());
        }
    }
    let phrase = format!("{} ", s.trim());
    let (r, spec, rest) = parse_player(&phrase)?;
    if !rest.trim().is_empty() {
        return None;
    }
    Some(match spec {
        Some(spec) => {
            let text = spec.text.clone();
            let slot = b.add_target(spec, &text);
            b.it_player = PlayerRef::Target(slot);
            PlayerRef::Target(slot)
        }
        None => r,
    })
}

/// "[player]'s life total becomes N", "your life total becomes N".
fn set_life(l: &str, b: &mut Builder) -> Option<Effect> {
    let (who, n) = if let Some(n) = l
        .strip_prefix("your life total becomes ")
        .or_else(|| l.strip_prefix("have your life total become "))
    {
        (PlayerRef::You, n)
    } else if let Some(n) = l.strip_prefix("each player's life total becomes ") {
        (PlayerRef::EachPlayer, n)
    } else {
        let (p, n) = l.split_once("'s life total becomes ")?;
        (subject(p, b)?, n)
    };
    if let Some((n, rest)) = parse_number(n) {
        if end(rest).is_empty() {
            return Some(Effect::SetLife { who, n });
        }
    }
    // "the total toughness of creatures you control" (Loxodon Lifechanter).
    let (n, rest) = crate::oracle::statics::parse_value_phrase(n, b)?;
    if !end(&rest).is_empty() {
        return None;
    }
    Some(Effect::SetLife { who, n })
}

/// "two target players exchange life totals", "exchange life totals with target player".
fn exchange_life(l: &str, b: &mut Builder) -> Option<Effect> {
    if l == "two target players exchange life totals" {
        let a = b.add_target(
            TargetSpec::player(PlayerFilter::Any, "target player"),
            "target player",
        );
        let mut second = TargetSpec::player(PlayerFilter::Any, "target player");
        second.distinct_from = vec![a];
        let c = b.add_target(second, "another target player");
        return Some(Effect::ExchangeLifeTotals {
            a: PlayerRef::Target(a),
            b: PlayerRef::Target(c),
        });
    }
    let r = l.strip_prefix("exchange life totals with ")?;
    let other = subject(r, b)?;
    Some(Effect::ExchangeLifeTotals {
        a: PlayerRef::You,
        b: other,
    })
}

/// "Your life total can't change": you can neither gain nor lose life.
fn life_cant_change(l: &str, text: &str, _ctx: &CompileContext) -> Option<Vec<Ability>> {
    let who = match l {
        "your life total can't change" => PlayerFilter::You,
        "players' life totals can't change" => PlayerFilter::Any,
        _ => return None,
    };
    Some(
        [
            Restriction::CantGainLife(who.clone()),
            Restriction::CantLoseLife(who),
        ]
        .into_iter()
        .map(|r| {
            AbilityDef::new(
                AbilityKind::Static(StaticAbility::new(StaticEffect::Restriction(r))),
                text,
            )
        })
        .collect(),
    )
}

/// "[Until your next turn, ]your life total can't change[ and you gain protection from
/// everything]" (Teferi's Protection, Flare of Fortitude): you can neither gain nor lose
/// life (CR 119.7, 119.8) for as long as stated, and the rest of the sentence lasts as
/// long; with no duration stated, for the rest of the game (CR 611.2a). The parts can come
/// in the other order ("Until your next turn, you gain protection from everything and your
/// life total can't change."), and the duration last ("Your life total can't change this
/// turn."). A leading duration over a longer sentence ("Until end of turn, your life total
/// can't change, and permanents you control gain hexproof and indestructible.") is the
/// "leading duration" pattern's: it gives the duration to each part, which this parses
/// without one.
fn life_cant_change_for(l: &str, b: &mut Builder) -> Option<Effect> {
    const CANT_CHANGE: &str = "your life total can't change";
    let l = end(l);
    let durations = [
        (Duration::UntilYourNextTurn, "until your next turn"),
        (Duration::EndOfTurn, "until end of turn"),
        (Duration::EndOfTurn, "this turn"),
    ];
    let leading = durations.iter().find_map(|(d, t)| {
        let r = l.strip_prefix(t)?.strip_prefix(", ")?;
        Some((d.clone(), format!(" {t}"), r))
    });
    let trailing = || {
        durations.iter().find_map(|(d, t)| {
            let r = l.strip_suffix(t)?.strip_suffix(' ')?;
            (r == CANT_CHANGE).then(|| (d.clone(), String::new(), r))
        })
    };
    let (duration, text, r) =
        leading
            .or_else(trailing)
            .unwrap_or((Duration::Permanent, String::new(), l));
    let life = [
        Restriction::CantGainLife(PlayerFilter::You),
        Restriction::CantLoseLife(PlayerFilter::You),
    ]
    .into_iter()
    .map(|restriction| Effect::AddRestriction {
        restriction,
        duration: duration.clone(),
    });
    let mut effects: Vec<Effect> = Vec::new();
    if let Some(rest) = r.strip_prefix(CANT_CHANGE) {
        effects.extend(life);
        if !rest.is_empty() {
            let rest = rest.strip_prefix(" and ")?;
            effects.push(parse_clause(&format!("{rest}{text}"), b)?);
        }
    } else {
        let first = r
            .strip_suffix(CANT_CHANGE)
            .and_then(|r| r.strip_suffix(" and "))
            .filter(|_| !text.is_empty())?;
        effects.push(parse_clause(&format!("{first}{text}"), b)?);
        effects.extend(life);
    }
    Some(Effect::seq(effects))
}

inventory::submit! { EffectPattern { name: "life total becomes", priority: 0, parse: set_life } }
inventory::submit! { EffectPattern { name: "your life total can't change [for a duration]", priority: 0, parse: life_cant_change_for } }
inventory::submit! { EffectPattern { name: "exchange life totals", priority: 0, parse: exchange_life } }
inventory::submit! { StaticPattern { name: "life total can't change", priority: 0, parse: life_cant_change } }
