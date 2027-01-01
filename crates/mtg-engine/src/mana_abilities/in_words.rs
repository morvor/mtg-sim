//! The payments offered to a player ([`super::payments`]) in words: what each costs.

use super::as_made::{attached, combat_role, How, Part, Thing, What};
use super::later::Later;
use super::*;
use crate::decision::PaymentOption;
use crate::oracle::render::join_list;
use std::sync::Arc;

/// The most permanents named where the player chooses some of them.
const MAX_NAMED: usize = 5;

/// Payments that cost `each`, as options for `p`: what each costs in words, the life and damage,
/// and the objects taken.
pub(super) fn options(g: &Game, p: PlayerId, each: &[&[Part]]) -> Vec<PaymentOption> {
    let names = names(g, each.iter().flat_map(|parts| parts.iter()));
    let option = |parts: &&[Part]| {
        let hurts = |x: &&Part| matches!(x.what, What::Harm { .. } | What::Life);
        let (life, others): (Vec<&Part>, Vec<&Part>) = parts.iter().partition(hurts);
        let text = life.iter().chain(&others).map(|x| in_words(p, x, &names));
        let mut takes: Vec<ObjectId> = Vec::new();
        for x in &others {
            match &x.what {
                What::Does { how, to } if to.len() == 1 && how.is_done_to_it() => {
                    takes.extend(to[0].id.filter(|id| !takes.contains(id)));
                }
                _ => {}
            }
        }
        PaymentOption {
            text: join_list(&text.collect::<Vec<String>>(), "and"),
            life: life.iter().map(|x| x.n).sum(),
            takes,
        }
    };
    each.iter().map(option).collect()
}

/// Whether the cards `to`, one of which is taken, are named: not those of a hand or graveyard.
fn are_named(to: &[Thing]) -> bool {
    to.len() == 1 || to[0].from == Zone::Battlefield
}

/// How the objects of `parts` are named, by what they are ([`Thing`]): with what tells those of
/// one name apart, if they're taken from the same zone.
fn names<'a>(g: &Game, parts: impl Iterator<Item = &'a Part>) -> Vec<(Arc<str>, String)> {
    let mut things: Vec<&Thing> = Vec::new();
    for x in parts {
        let What::Does { to, .. } = &x.what else {
            continue;
        };
        for t in to.iter().filter(|_| are_named(to)) {
            if !things.contains(&t) {
                things.push(t);
            }
        }
    }
    let traits = |t: &Thing| t.id.map_or(Vec::new(), |id| traits(g, id));
    let named = |t: &&Thing| {
        let own = t.name.clone();
        let alike = |x: &&&Thing| (&x.name, x.from) == (&own, t.from);
        let alike: Vec<&&Thing> = things.iter().filter(alike).collect();
        if alike.len() < 2 {
            return own;
        }
        let each: Vec<Vec<String>> = alike.iter().map(|x| traits(x)).collect();
        let apart = |of: &[String]| {
            let some = of.iter().filter(|w| !each.iter().all(|v| v.contains(w)));
            some.cloned().collect::<Vec<String>>()
        };
        let mine = apart(&traits(t));
        let same = each.iter().filter(|v| apart(v) == mine).count();
        match (mine.is_empty(), same, t.id) {
            (true, 1, _) => own,
            (_, 1, _) => format!("{own} ({})", mine.join(", ")),
            (_, _, Some(id)) => format!("{own} (object {})", id.0),
            (_, _, None) => own,
        }
    };
    things.iter().map(|t| (t.key.clone(), named(t))).collect()
}

/// What may tell an object from another of the same name.
fn traits(g: &Game, id: ObjectId) -> Vec<String> {
    let o = g.obj(id);
    let mut out: Vec<String> = Vec::new();
    let mut say = |when: bool, what: &str| out.extend(when.then(|| what.to_string()));
    say(o.is_token(), "a token");
    say(o.is_commander, "your commander");
    say(o.tapped, "tapped");
    let role = combat_role(g, id);
    say(role == Some(true), "attacking");
    say(role == Some(false), "blocking");
    say(o.damage > 0, "damaged");
    say(o.is_creature() && o.summoning_sick, "new this turn");
    let counters = o.counters.iter().filter(|(_, n)| **n > 0);
    out.extend(counters.map(|(kind, n)| match n {
        1 => format!("with a {kind} counter"),
        n => format!("with {n} {kind} counters"),
    }));
    let with = attached(g, id).map(|a| format!("with {} attached", a.chars.name));
    out.extend(with);
    if let (Some(n), Some(t)) = (o.chars.power, o.chars.toughness) {
        out.push(format!("{n}/{t}"));
    }
    out
}

/// A part of what a payment costs, for `p`: "1 damage from Caves of Koilos".
fn in_words(p: PlayerId, x: &Part, names: &[(Arc<str>, String)]) -> String {
    let n = x.n;
    let of = |t: &Thing| {
        let known = names.iter().find(|(key, _)| *key == t.key);
        let name = known.map_or(&t.name, |(_, name)| name);
        match t.from == Zone::Battlefield && t.controller != p {
            true => format!("{}'s {name}", t.controller),
            false => name.clone(),
        }
    };
    let (how, to) = match &x.what {
        What::Life => return format!("pay {n} life"),
        What::Energy => return format!("pay {n} energy"),
        What::FromLibrary => {
            return match n {
                1 => "exile the top card of your library".into(),
                n => format!("exile the top {n} cards of your library"),
            }
        }
        What::Evidence(of) => {
            return match n {
                1 => format!("collect evidence {of}"),
                n => format!("collect evidence {of} {n} times"),
            }
        }
        What::Harm { by, damage } => {
            let what = match damage {
                true => format!("{n} damage"),
                false => format!("lose {n} life"),
            };
            return match (by, damage) {
                (Some(by), true) => format!("{what} from {by}"),
                (Some(by), false) => format!("{what} to {by}"),
                (None, _) => what,
            };
        }
        What::Does { how, to } => (how, to),
    };
    let counters = |kind: &CounterKind| match n {
        1 => format!("a {kind} counter"),
        n => format!("{n} {kind} counters"),
    };
    let one = &to[0];
    let each = match n {
        1 => of(one),
        n => format!("{n} × {}", of(one)),
    };
    let verb = match how {
        How::Sacrifice => "sacrifice",
        How::Exile => "exile",
        How::Discard => "discard",
        How::Tap => "tap",
        How::Untap => "untap",
        How::Remove(kind) => return format!("remove {} from {}", counters(kind), of(one)),
        How::Put(kind) => return format!("put {} on {}", counters(kind), of(one)),
        How::Later(Later::StaysTapped) => {
            return format!("leave {each} tapped in your next untap step");
        }
        How::Later(Later::Returns) => {
            return format!("return {each} to its owner's hand in your next untap step");
        }
        How::Later(Later::GivenAway) => {
            return format!("give an opponent {each} at the beginning of the next end step");
        }
        How::Later(Later::Destroyed) => return format!("have {each} destroyed"),
        How::Later(Later::HelpsOpponent) => {
            let tokens = match n {
                1 => "a token".to_string(),
                n => format!("{n} tokens"),
            };
            return format!("give an opponent {tokens} for {}", of(one));
        }
    };
    let from = match (one.from, how) {
        (Zone::Hand(_), How::Discard) | (Zone::Battlefield, _) => "",
        (Zone::Hand(_), _) => " from your hand",
        _ => " from your graveyard",
    };
    if to.len() == 1 {
        return format!("{verb} {each}{from}");
    }
    if !are_named(to) {
        return match n {
            1 => format!("{verb} a card{from}"),
            n => format!("{verb} {n} cards{from}"),
        };
    }
    let few = match n {
        1 => "one".to_string(),
        n => n.to_string(),
    };
    let mut each: Vec<String> = Vec::new();
    for name in to.iter().map(of) {
        if !each.contains(&name) {
            each.push(name);
        }
    }
    let many: usize = to.iter().map(|t| t.many).sum();
    match each.len() > MAX_NAMED {
        true => format!("{verb} {few} of {many} permanents"),
        false => format!("{verb} {few} of {}", join_list(&each, "and")),
    }
}
