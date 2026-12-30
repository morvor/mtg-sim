//! What happened: this game, this turn, this way (`docs/agents/items/cards7-history.md`; the
//! rules behind it: `kw/history_7.rs`, `random_acts.rs`). Trigger events and conditions:
//!
//! * "if you put two or more +1/+1 counters on creatures this way" (Guinan, Ancient Advisor);
//! * "a creature that you've put a counter on this turn" (La Forge, Thoughtful as Ever);
//! * "if this spell is the first spell you've cast this game" (First Contact);
//! * "if all cards exiled with ~ share a card type" (All Good Things...);
//! * "if you ... and haven't begun an extra turn this game" (H.M.S. Bounty);
//! * "put a creature card from that player's graveyard that was put there from their library
//!   this turn onto the battlefield" (The Weaver King);
//! * "whenever you lose exactly 1 life", "whenever a spell or ability you control causes you to
//!   lose exactly 1 life" (Sahir; the cause: `trigger_grammar_4::caused_event`);
//! * "whenever a source you control deals damage, if at least one permanent or player was dealt
//!   exactly 2 of that damage" (Matoc, Lavamancer);
//! * "whenever a spell or ability you control causes one or more cards to be exiled from an
//!   opponent's library, you may play those cards ..." (The Madcap Jester);
//! * "whenever you discard one or more cards at random, select one or more targets at random,
//!   ..., or roll one or more dice" (Chira, All In).
//!
//! The others are in `history_7_grants.rs`.

use super::{
    ConditionPattern, EffectPattern, FilterSuffixPattern, FollowupPattern, TriggerPattern,
};
use crate::ability::*;
use crate::kw::history_7 as h7;
use crate::oracle::effects::{parse_sentence, Builder};
use crate::oracle::phrases::{end, parse_number, parse_object_phrase};
use crate::oracle::statics::parse_condition_free;
use crate::oracle::triggers::parse_trigger_condition;
use crate::random_acts as random;
use crate::types::CardType;

type Parsed = (TriggerCond, Sel, PlayerRef);

/// "N or more": the number.
fn or_more(s: &str) -> Option<(i32, &str)> {
    let (n, rest) = parse_number(s)?;
    let rest = rest.trim_start().strip_prefix("or more ")?;
    Some((n.as_const()?, rest))
}

/// Whether what the filter describes is always a creature.
fn creatures(f: &Filter) -> bool {
    match f {
        Filter::Type(CardType::Creature) => true,
        Filter::And(v) => v.iter().any(creatures),
        _ => false,
    }
}

/// "If you put two or more +1/+1 counters on creatures this way, [effect]" after an
/// instruction to put such counters on creatures: how many counters it put in all, whatever
/// replacement effects made of them, not on how many creatures.
fn if_you_put_counters(l: &str, prev: &mut Effect, b: &mut Builder) -> bool {
    let Some(r) = end(l).strip_prefix("if you put ") else {
        return false;
    };
    let Some((n, r)) = or_more(r) else {
        return false;
    };
    let put = match &*prev {
        Effect::Seq(v) => v.last(),
        e => Some(e),
    };
    let Some(Effect::AddCounters {
        what: Sel::All(f),
        kind,
        ..
    }) = put
    else {
        return false;
    };
    let Some(eff) = r.strip_prefix(&format!("{kind} counters on creatures this way, ")) else {
        return false;
    };
    if n < 1 || !creatures(f) {
        return false;
    }
    let saved = b.targets.len();
    let Some(then) = parse_sentence(eff, b) else {
        b.targets.truncate(saved);
        return false;
    };
    let how_many = crate::kw::counters_put_this_way::HOW_MANY;
    let old = std::mem::take(prev);
    *prev = Effect::seq(vec![
        old,
        Effect::If {
            cond: Condition::Compare(Value::Var(how_many), Cmp::Ge, Value::c(n)),
            then: Box::new(then),
            otherwise: Box::new(Effect::Noop),
        },
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "history 7: if you put N or more [kind] counters on creatures this way", priority: 90, apply: if_you_put_counters } }

/// "[objects] that you've put a counter on this turn": you put a counter on it, on this object
/// (CR 122.6, 400.7), whoever controlled it then. Counters it entered with included.
fn you_put_a_counter_on<'a>(t: &'a str, _so_far: &Filter) -> Option<(Filter, &'a str)> {
    let r = t.strip_prefix("that you've put ")?;
    let (what, rest) = r.split_once(" on this turn")?;
    if !(rest.is_empty() || rest.starts_with([' ', ',', '.', ';'])) {
        return None;
    }
    let kind = match what {
        "a counter" | "one or more counters" => None,
        _ => {
            let k = what
                .strip_prefix("a ")
                .or_else(|| what.strip_prefix("an "))
                .and_then(|x| x.strip_suffix(" counter"))
                .or_else(|| {
                    what.strip_prefix("one or more ")
                        .and_then(|x| x.strip_suffix(" counters"))
                })?;
            if k.is_empty() || k.contains(' ') {
                return None;
            }
            Some(k.into())
        }
    };
    let put = TriggerCond::CountersPutBy {
        who: PlayerRel::You,
        on_objects: Some(Filter::In(Box::new(Sel::Var(vars::TESTED)))),
        on_players: None,
        kind,
        each: false,
    };
    let times = Value::EventsThisTurn(Box::new(put), Tally::Events);
    let f = Filter::History(Box::new(Condition::Compare(times, Cmp::Ge, Value::c(1))));
    Some((f, rest))
}

inventory::submit! { FilterSuffixPattern { name: "history 7: [objects] that you've put a counter on this turn", priority: 910, parse: you_put_a_counter_on } }

/// The conditions on the game's history.
fn history(c: &str) -> Option<Condition> {
    let c = end(c);
    let custom = |n: &str| Some(Condition::Custom(n.into()));
    match c {
        "this spell is the first spell you've cast this game"
        | "~ is the first spell you've cast this game" => return custom(h7::FIRST_SPELL_THIS_GAME),
        "all cards exiled with ~ share a card type"
        | "all cards exiled with this saga share a card type" => {
            return custom(h7::SHARE_A_CARD_TYPE)
        }
        "you've begun an extra turn this game" => return custom(h7::BEGUN_AN_EXTRA_TURN),
        "you haven't begun an extra turn this game" => {
            return Some(Condition::Not(Box::new(custom(h7::BEGUN_AN_EXTRA_TURN)?)))
        }
        _ => {}
    }
    // "you control a Whale and haven't begun an extra turn this game"
    let a = c.strip_suffix(" and haven't begun an extra turn this game")?;
    if !a.starts_with("you ") {
        return None;
    }
    let first = parse_condition_free(a)?;
    let second = history("you haven't begun an extra turn this game")?;
    Some(Condition::And(vec![first, second]))
}

/// "at least one permanent or player was dealt exactly 2 of that damage", as the condition of
/// an ability that triggers on a source dealing damage.
pub(crate) fn of_that_damage(c: &str, trigger: &TriggerCond) -> Option<Condition> {
    fn damage(t: &TriggerCond) -> bool {
        match t {
            TriggerCond::DealsDamage { .. } => true,
            TriggerCond::Batched { trigger, .. } | TriggerCond::Where { trigger, .. } => {
                damage(trigger)
            }
            _ => false,
        }
    }
    let n = end(c).strip_prefix("at least one permanent or player was dealt exactly ")?;
    let (n, r) = parse_number(n)?;
    if r.trim_start() != "of that damage" || !damage(trigger) {
        return None;
    }
    let n = u32::try_from(n.as_const()?).ok().filter(|n| *n > 0)?;
    Some(h7::dealt_of_that_damage(n))
}

inventory::submit! { ConditionPattern { name: "history 7: this game's history and the trigger event's", priority: 100, parse: history } }

/// "put a [creature] card from [a graveyard] that was put there from their library this turn
/// onto the battlefield [...]": the choice among those cards.
fn put_there_onto_the_battlefield(l: &str, b: &mut Builder) -> Option<Effect> {
    const PUT_THERE: &str = " that was put there from ";
    let l = end(l);
    if !l.starts_with("put a") {
        return None;
    }
    let (head, r) = l.split_once(PUT_THERE)?;
    let r = r
        .strip_prefix("their library this turn ")
        // After "for each opponent,": the same words with "that player's".
        .or_else(|| r.strip_prefix("that player's library this turn "))
        .or_else(|| r.strip_prefix("a library this turn "))?;
    if !r.starts_with("onto the battlefield") || !head.ends_with(" graveyard") {
        return None;
    }
    let mut e = parse_sentence(&format!("{head} {r}"), b)?;
    let Effect::Move { what, .. } = &mut e else {
        return None;
    };
    let Sel::Choose { filter, .. } = what else {
        return None;
    };
    if filter.zone() != Some(ZoneKind::Graveyard) {
        return None;
    }
    let there = crate::kw::hand_graveyard_actions::PUT_THERE_THIS_TURN;
    let f = std::mem::replace(filter, Filter::Any);
    *filter = Filter::and(vec![f, Filter::Custom(format!("{there}library").into())]);
    Some(e)
}

inventory::submit! { EffectPattern { name: "history 7: put a card that was put there from their library this turn onto the battlefield", priority: 110, parse: put_there_onto_the_battlefield } }

/// "you lose exactly 1 life", "an opponent loses 3 or more life": one loss of that much.
fn loses_exactly(t: &str) -> Option<Parsed> {
    let t = end(t);
    let (who, x) = t
        .split_once(" lose ")
        .filter(|(w, _)| *w == "you")
        .or_else(|| t.split_once(" loses "))?;
    let (cmp, n, r) = super::trigger_grammar_4::amount(x)?;
    if r.trim_start() != "life" {
        return None;
    }
    let verb = if who == "you" { "lose" } else { "loses" };
    let (c, it, p) = parse_trigger_condition(&format!("whenever {who} {verb} life"))?;
    if !matches!(c, TriggerCond::LosesLife { .. }) {
        return None;
    }
    let cond = Condition::Compare(Value::EventAmount, cmp, Value::c(n));
    let c = TriggerCond::Where {
        trigger: Box::new(c),
        cond,
    };
    Some((c, it, p))
}

inventory::submit! { TriggerPattern { name: "history 7: [player] loses exactly N life", priority: 60, parse: loses_exactly } }

/// "a spell or ability you control causes one or more cards to be exiled from an opponent's
/// library": the cards of one library exiled at the same time (CR 603.2c), by an instruction,
/// a cost, or what a replacement effect made of either (CR 614.6).
fn exiled_from_a_library(t: &str) -> Option<Parsed> {
    let t = end(t);
    let (cause, r) = t.split_once(" causes one or more ")?;
    let cause = super::trigger_grammar_4::cause(cause)?;
    let (what, whose) = r.split_once(" to be exiled from ")?;
    let (f, true, tail) = parse_object_phrase(what)? else {
        return None;
    };
    if !end(tail).is_empty() || f.zone().is_some() {
        return None;
    }
    let owner = match whose {
        "an opponent's library" => PlayerRel::Opponent,
        "a player's library" => PlayerRel::Any,
        "your library" => PlayerRel::You,
        _ => return None,
    };
    let c = TriggerCond::Where {
        trigger: Box::new(TriggerCond::ZoneChange {
            filter: Filter::and(vec![f, Filter::OwnedBy(owner)]),
            from: Some(ZoneKind::Library),
            to: Some(ZoneKind::Exile),
        }),
        cond: cause,
    };
    let c = TriggerCond::Batched {
        trigger: Box::new(c),
        per: BatchPer::Player,
    };
    Some((c, Sel::TriggerObjects, PlayerRef::TriggerPlayer))
}

inventory::submit! { TriggerPattern { name: "history 7: [a spell or ability] causes one or more cards to be exiled from a library", priority: 110, parse: exiled_from_a_library } }

/// "you may play those cards until the end of your next turn" where those are the exiled cards
/// the ability triggered on.
fn may_play_those(l: &str, b: &mut Builder) -> Option<Effect> {
    let r = end(l).strip_prefix("you may play those cards ")?;
    let duration = match r {
        "this turn" => Duration::EndOfTurn,
        "until the end of your next turn" => Duration::UntilEndOfYourNextTurn,
        "for as long as they remain exiled" => Duration::Permanent,
        _ => return None,
    };
    if !b.in_trigger || !matches!(b.it, Sel::TriggerObjects) {
        return None;
    }
    Some(Effect::GrantPlayPermission {
        who: PlayerRef::You,
        what: Sel::Matching(
            Box::new(Sel::TriggerObjects),
            Filter::InZone(ZoneKind::Exile),
        ),
        duration,
        free: false,
    })
}

inventory::submit! { EffectPattern { name: "history 7: you may play those cards (the trigger's)", priority: 100, parse: may_play_those } }

/// The players of "you", "an opponent", "a player" and what follows, as if said of "you".
fn subject(t: &str) -> Option<(PlayerRel, String)> {
    if let Some(r) = t.strip_prefix("you ") {
        return Some((PlayerRel::You, r.to_string()));
    }
    let (who, r) = if let Some(r) = t.strip_prefix("an opponent ") {
        (PlayerRel::Opponent, r)
    } else {
        (PlayerRel::Any, t.strip_prefix("a player ")?)
    };
    let (verb, rest) = r.split_once(' ')?;
    Some((who, format!("{} {rest}", verb.strip_suffix('s')?)))
}

/// What's done at random, or with coins, "one or more" at a time: one event for each
/// instruction.
fn at_random(t: &str) -> Option<Parsed> {
    let (who, act) = subject(end(t))?;
    let c = match act.as_str() {
        "discard one or more cards at random" => random::trigger(random::DISCARDED_AT_RANDOM, who),
        "select one or more targets at random" | "choose one or more targets at random" => {
            random::trigger(random::TARGETS_AT_RANDOM, who)
        }
        "choose one or more modes at random" | "select one or more modes at random" => {
            random::trigger(random::MODES_AT_RANDOM, who)
        }
        "flip one or more coins" => TriggerCond::Batched {
            trigger: Box::new(TriggerCond::FlipCoin(who)),
            per: BatchPer::Batch,
        },
        _ => return None,
    };
    Some((c, Sel::None, PlayerRef::TriggerPlayer))
}

inventory::submit! { TriggerPattern { name: "history 7: [player] does something at random", priority: 110, parse: at_random } }

/// "you [A], [B], [C], or [D]": any of those events, each worded on its own as something you
/// do ("one or more" at a time).
fn any_of_what_you_do(t: &str) -> Option<Parsed> {
    let r = end(t).strip_prefix("you ")?;
    let mut parts: Vec<&str> = r.split(", ").collect();
    let last = parts.pop()?.strip_prefix("or ")?;
    parts.push(last);
    if parts.len() < 3 || !parts.iter().all(|p| p.contains(" one or more ")) {
        return None;
    }
    let mut any = Vec::new();
    for p in parts {
        any.push(parse_trigger_condition(&format!("whenever you {p}"))?.0);
    }
    Some((TriggerCond::AnyOf(any), Sel::None, PlayerRef::You))
}

inventory::submit! { TriggerPattern { name: "history 7: you do one or more of several things", priority: 100, parse: any_of_what_you_do } }
