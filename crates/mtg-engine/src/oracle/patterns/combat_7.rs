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
//!   total can't change" (Teferi's Reproach);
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
        // "..., they gain protection from everything and draw a card": something else they
        // do, not an instruction to you.
        let (first, then) = c.rsplit_once(" and ")?;
        effects.push(parse_clause(&timed(first), b).filter(until_own_next_turn)?);
        effects.push(parse_clause(then, b)?);
    }
    Some(Effect::AsPlayer {
        who,
        effect: Box::new(Effect::seq(effects)),
    })
}

inventory::submit! { EffectPattern { name: "combat 7: until that player's next turn, they gain [abilities] and their life total can't change", priority: 60, parse: until_that_players_next_turn } }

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
