//! Combat and rules-changing instructions about players and permanents the text named
//! earlier:
//!
//! * "for each of them, you may reselect which player or permanent that creature is
//!   attacking" after targeting several attacking creatures (Tuvok, Chief Tactical
//!   Officer; CR 508.7);
//! * "you may have the chosen creatures fight each other" (T'Pring, Never Parted; CR
//!   701.14);
//! * "they can't attack this turn" about a player (Peace in Our Time): a rule for that
//!   player, so it binds creatures they come to control later too (CR 611.2c);
//! * "until that player's next turn, they gain protection from everything and their life
//!   total can't change" (Teferi's Reproach), and "their life total can't change this turn";
//! * "for each Aura attached to you, attach it to an opponent of your choice" (The
//!   Unluckiest Planeswalker; CR 701.3).

use super::EffectPattern;
use crate::ability::*;
use crate::kw::attach_each::attach_each_to_player;
use crate::kw::reselect_attack::RESELECT_TARGET;
use crate::oracle::effects::{parse_clause, Builder};
use crate::oracle::phrases::{end, parse_object_phrase};

/// Whether `f` requires the object to be an attacking creature.
fn attacking_creature(f: &Filter) -> bool {
    fn has(f: &Filter, p: fn(&Filter) -> bool) -> bool {
        match f {
            Filter::And(v) => v.iter().any(|x| has(x, p)),
            x => p(x),
        }
    }
    has(f, |x| matches!(x, Filter::Attacking))
        && has(f, |x| {
            matches!(x, Filter::Type(crate::types::CardType::Creature))
        })
}

/// "for each of them, you may reselect which player or permanent that creature is
/// attacking": each attacking creature the text targeted, one at a time (CR 508.7).
fn reselect_for_each_of_them(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l)
        .strip_prefix("for each of them, ")
        .or_else(|| end(l).strip_prefix("for each of those creatures, "))?;
    if r != "you may reselect which player or permanent that creature is attacking" {
        return None;
    }
    let Sel::Target(slot) = b.it else {
        return None;
    };
    match &b.targets.get(slot as usize)?.what {
        TargetKind::Object(f) if attacking_creature(f) => {}
        _ => return None,
    }
    Some(Effect::Custom(format!("{RESELECT_TARGET}{slot}").into()))
}

inventory::submit! { EffectPattern { name: "combat 7: for each of them, you may reselect what it's attacking", priority: 100, parse: reselect_for_each_of_them } }

/// "[you may] have [two objects] fight each other": the sentence grammar reads "you may".
fn have_fight_each_other(l: &str, b: &mut Builder) -> Option<Effect> {
    super::choose_two_targets::fight_each_other(end(l).strip_prefix("have ")?, b)
}

inventory::submit! { EffectPattern { name: "combat 7: have [two objects] fight each other", priority: 80, parse: have_fight_each_other } }

/// Whether `raw` names several creatures or permanents before `clause` in the same
/// paragraph: "they" could be those ("Target opponent untaps all creatures they control.
/// They can't attack this turn."), whoever acted on them.
fn objects_named_before(raw: &str, clause: &str) -> bool {
    raw.lines().any(|p| {
        p.split_once(clause).is_some_and(|(before, _)| {
            before
                .split(|c: char| !c.is_alphabetic())
                .any(|w| matches!(w, "creatures" | "permanents" | "planeswalkers" | "tokens"))
        })
    })
}

/// The player "they" or "that player" names: a player other than you that the text named
/// earlier, and for "they" no group of objects it could mean instead.
fn named_player(b: &Builder, they: bool) -> Option<PlayerRef> {
    let who = b.it_player.clone();
    if matches!(who, PlayerRef::You)
        || super::oracle_hardening_referents::is_no_player_referent(&who)
        || (they && (b.group.is_some() || super::pronoun_groups::plural_referent(&b.it, b.ctx)))
    {
        return None;
    }
    Some(who)
}

/// "they can't attack this turn", "that player can't attack or block this turn": creatures
/// that player controls can't, whenever they came under their control: the effect changes
/// the rules, not the creatures (CR 611.2c, 508.1c, 509.1b).
fn player_cant_attack(l: &str, b: &mut Builder) -> Option<Effect> {
    let (they, r) = match end(l).strip_prefix("they can't ") {
        Some(r) => (true, r),
        None => (false, end(l).strip_prefix("that player can't ")?),
    };
    let restriction = match r {
        "attack this turn" => Restriction::CantAttack,
        "block this turn" => Restriction::CantBlock,
        "attack or block this turn" => Restriction::CantAttackOrBlock,
        _ => return None,
    };
    let who = named_player(b, they)?;
    if they && objects_named_before(&crate::oracle::raw_text().to_lowercase(), end(l)) {
        return None;
    }
    Some(Effect::AddRestriction {
        restriction: restriction(Filter::and(vec![
            Filter::creature(),
            Filter::ControlledByPlayer(Box::new(who)),
        ])),
        duration: Duration::EndOfTurn,
    })
}

inventory::submit! { EffectPattern { name: "combat 7: that player can't attack this turn", priority: 100, parse: player_cant_attack } }

/// Whether `e` only creates effects on the player performing it that last until that
/// player's next turn.
fn until_own_next_turn(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => !v.is_empty() && v.iter().all(until_own_next_turn),
        Effect::AddRestriction {
            restriction:
                Restriction::CantGainLife(PlayerFilter::You)
                | Restriction::CantLoseLife(PlayerFilter::You),
            duration: Duration::UntilYourNextTurn,
        }
        | Effect::AddPlayerEffect {
            who: PlayerRef::You,
            duration: Duration::UntilYourNextTurn,
            ..
        } => true,
        _ => false,
    }
}

/// What the player does at once, said after what they gain ("they gain protection from
/// everything and draw a card"): the verb alone, whose subject is still that player. An
/// instruction to someone else ("and you draw a card") is another clause, and what other
/// objects get for that long ("and creatures they control gain hexproof") isn't read.
fn also_does(then: &str, b: &mut Builder) -> Option<Effect> {
    let then = then.strip_prefix("they ").unwrap_or(then);
    if !["discard ", "draw ", "gain ", "lose ", "mill "]
        .iter()
        .any(|v| then.starts_with(v))
    {
        return None;
    }
    // A number, not one counted from a player the words would mean differently for the
    // player performing it ("draw a card for each creature you control").
    parse_clause(then, b).filter(|e| {
        matches!(
            e,
            Effect::Draw {
                who: PlayerRef::You,
                n: Value::Const(_)
            } | Effect::GainLife {
                who: PlayerRef::You,
                n: Value::Const(_)
            } | Effect::LoseLife {
                who: PlayerRef::You,
                n: Value::Const(_)
            } | Effect::Mill {
                who: PlayerRef::You,
                n: Value::Const(_)
            } | Effect::Discard {
                who: PlayerRef::You,
                n: Value::Const(_),
                random: false,
                filter: Filter::Any,
            }
        )
    })
}

/// "until that player's next turn, they gain protection from everything and their life
/// total can't change": effects on that player that end as their next turn begins (the
/// same instruction for "you", performed for that player). The parts can come in either
/// order.
fn until_that_players_next_turn(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("until that player's next turn, ")?;
    let who = named_player(b, false)?;
    // The clauses: each names the player again, so "and" within a list of what they gain
    // ("protection from everything and hexproof") doesn't split.
    let mut clauses: Vec<String> = Vec::new();
    for part in r.split(" and ") {
        let part = part.trim();
        let own = [
            ("they gain ", "you gain "),
            ("that player gains ", "you gain "),
            ("their life total ", "your life total "),
            ("that player's life total ", "your life total "),
        ]
        .iter()
        .find_map(|(p, q)| part.strip_prefix(p).map(|x| format!("{q}{x}")));
        match (own, clauses.last_mut()) {
            (Some(c), _) => clauses.push(c),
            (None, Some(last)) if last.starts_with("you gain ") => {
                last.push_str(" and ");
                last.push_str(part);
            }
            _ => return None,
        }
    }
    let mut effects = Vec::new();
    for c in clauses {
        let timed = |c: &str| match c.starts_with("you gain ") {
            true => format!("{c} until your next turn"),
            false => format!("until your next turn, {c}"),
        };
        if let Some(e) = parse_clause(&timed(&c), b).filter(until_own_next_turn) {
            effects.push(e);
            continue;
        }
        let (first, then) = c.rsplit_once(" and ")?;
        effects.push(parse_clause(&timed(first), b).filter(until_own_next_turn)?);
        effects.push(also_does(then, b)?);
    }
    Some(Effect::AsPlayer {
        who,
        effect: Box::new(Effect::seq(effects)),
    })
}

inventory::submit! { EffectPattern { name: "combat 7: until that player's next turn, they gain [abilities] and their life total can't change", priority: 60, parse: until_that_players_next_turn } }

/// "their life total can't change this turn", "until end of turn, that player's life total
/// can't change": the same instruction for "you", performed for the player the text named
/// (CR 119.7, 119.8).
fn that_players_life_cant_change(l: &str, b: &mut Builder) -> Option<Effect> {
    let l = end(l);
    let whose = |s: &str| {
        ["their", "that player's"]
            .iter()
            .any(|w| s.strip_suffix(" life total can't change") == Some(*w))
    };
    let this_turn = match l.strip_prefix("until end of turn, ") {
        Some(r) => whose(r),
        None => [" this turn", " until end of turn"]
            .iter()
            .any(|d| l.strip_suffix(d).is_some_and(whose)),
    };
    if !this_turn {
        return None;
    }
    let who = named_player(b, false)?;
    let effect = parse_clause("until end of turn, your life total can't change", b)?;
    Some(Effect::AsPlayer {
        who,
        effect: Box::new(effect),
    })
}

inventory::submit! { EffectPattern { name: "combat 7: that player's life total can't change this turn", priority: 100, parse: that_players_life_cant_change } }

/// "for each [Aura attached to you], attach it to an opponent of your choice".
fn attach_each_to_an_opponent(l: &str, _b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("for each ")?;
    let (what, rest) = r.split_once(", attach it to ")?;
    let to = match rest {
        "an opponent of your choice" => PlayerFilter::Opponent,
        "a player of your choice" => PlayerFilter::Any,
        _ => return None,
    };
    let (f, plural, tail) = parse_object_phrase(what)?;
    // Only an Aura can be attached to a player (CR 303.4, 301.5, 301.6).
    let aura = match &f {
        Filter::Subtype(s) => s.as_str() == "Aura",
        Filter::And(v) => v
            .iter()
            .any(|x| matches!(x, Filter::Subtype(s) if s.as_str() == "Aura")),
        _ => false,
    };
    if plural || !aura || !end(tail).is_empty() {
        return None;
    }
    attach_each_to_player(f, to)
}

inventory::submit! { EffectPattern { name: "combat 7: for each Aura attached to you, attach it to an opponent of your choice", priority: 90, parse: attach_each_to_an_opponent } }
