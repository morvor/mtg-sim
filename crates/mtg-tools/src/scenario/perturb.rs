//! Whether a pass means something: a timeline that passes is played again with one thing it
//! says changed (a number off by one, tapped for untapped, a name left out of a list, an action
//! that is refused said to be done or the other way round), which must fail. What passes all the
//! same is something the runner doesn't compare.

use super::timeline::{Asked, Fact, Move, Outcome, Ref, Timeline, What};
use super::Step;
use std::collections::BTreeMap;

/// How often each kind of change was tried, and how often nothing noticed it.
pub type Tally = BTreeMap<String, (usize, usize)>;

/// `t` with one thing changed: what kind of thing it is, what was changed, and the result.
pub struct Changed {
    pub kind: String,
    pub what: String,
    pub timeline: Timeline,
}

/// Up to `most` ways to change `t`, spread over everything it says; `seed` says where to begin.
pub fn changes(t: &Timeline, most: usize, seed: usize) -> Vec<Changed> {
    let entries = t.entries.len();
    let all = entries + t.end.len();
    let mut out: Vec<Changed> = Vec::new();
    if all == 0 {
        return out;
    }
    // A step with no factor in common with the number of things visits each once.
    let step = (1 + seed % all..).find(|s| gcd(*s, all) == 1).unwrap_or(1);
    for k in 0..all {
        if out.len() == most {
            break;
        }
        let i = (seed + k * step) % all;
        let mut timeline = t.clone();
        let made = match i.checked_sub(entries) {
            Some(j) => {
                let was = &t.end[j];
                fact(was, t).map(|f| {
                    timeline.end[j] = f;
                    (kind(was), format!("{was:?}"))
                })
            }
            None => what(&t.entries[i].what, t).map(|(kind, w)| {
                timeline.entries[i].what = w;
                (kind, format!("{:?}", t.entries[i].what))
            }),
        };
        if let Some((kind, what)) = made {
            out.push(Changed {
                kind,
                what,
                timeline,
            });
        }
    }
    out
}

fn gcd(a: usize, b: usize) -> usize {
    match b {
        0 => a,
        _ => gcd(b, a % b),
    }
}

/// The name of a kind of fact.
fn kind(f: &Fact) -> String {
    let s = format!("{f:?}");
    let end = s.find(['(', ' ']).unwrap_or(s.len());
    s[..end].to_string()
}

fn what(w: &What, t: &Timeline) -> Option<(String, What)> {
    // (Passing may be refused, or not, for no reason a scenario is about.)
    let action = |m: &Move| {
        matches!(
            m,
            Move::PlayLand(..)
                | Move::Cast(..)
                | Move::Activate(..)
                | Move::ManaAbility(..)
                | Move::Special(..)
        )
    };
    Some(match w {
        What::Check(f) => (kind(f), What::Check(fact(f, t)?)),
        What::Do(m) if action(m) => ("an action refused".into(), What::Refuse(m.clone())),
        What::Refuse(m) if action(m) => ("a refusal done".into(), What::Do(m.clone())),
        _ => return None,
    })
}

/// Something that is false when `f` is true.
fn fact(f: &Fact, t: &Timeline) -> Option<Fact> {
    let n = t.board.players.len();
    let other = |p: &usize| (p + 1) % n;
    let maybe = |p: &Option<usize>| match p {
        Some(_) => None,
        None => Some(0),
    };
    let less = |v: &Vec<String>, more: &str| {
        let mut v = v.clone();
        if v.pop().is_none() {
            v.push(more.to_string());
        }
        v
    };
    let fewer = |v: &Vec<Ref>| {
        let mut v = v.clone();
        if v.pop().is_none() {
            v.push(Ref::Id(0));
        }
        v
    };
    let letters = |s: &str| match s.is_empty() {
        true => "W".to_string(),
        false => s[1..].to_string(),
    };
    Some(match f {
        Fact::Life(p, l) => Fact::Life(*p, l + 1),
        Fact::Count(p, z, name, c) => Fact::Count(*p, *z, name.clone(), c + 1),
        Fact::Damage(o, d) => Fact::Damage(o.clone(), d + 1),
        Fact::Tapped(o, b) => Fact::Tapped(o.clone(), !b),
        Fact::Counters(o, k, c) => Fact::Counters(o.clone(), k.clone(), c + 1),
        Fact::PlayerCounters(p, k, c) => Fact::PlayerCounters(*p, k.clone(), c + 1),
        Fact::PowerToughness(o, Some((p, x))) if x % 2 == 0 => {
            Fact::PowerToughness(o.clone(), Some((p + 1, *x)))
        }
        Fact::PowerToughness(o, Some((p, x))) => Fact::PowerToughness(o.clone(), Some((*p, x + 1))),
        Fact::PowerToughness(o, None) => Fact::PowerToughness(o.clone(), Some((1, 1))),
        Fact::ManaValue(o, m) => Fact::ManaValue(o.clone(), m + 1),
        Fact::Types(o, v) => Fact::Types(o.clone(), less(v, "Artifact")),
        Fact::Subtypes(o, v) => Fact::Subtypes(o.clone(), less(v, "Goblin")),
        Fact::Supertypes(o, v) => Fact::Supertypes(o.clone(), less(v, "Legendary")),
        Fact::Names(o, v) => Fact::Names(o.clone(), less(v, "Forest")),
        Fact::Colors(o, s) => Fact::Colors(o.clone(), letters(s)),
        Fact::Keyword(o, k, c) => Fact::Keyword(o.clone(), k.clone(), c + 1),
        Fact::Controller(o, p) => Fact::Controller(o.clone(), maybe(p)),
        Fact::Owner(o, p) => Fact::Owner(o.clone(), other(p)),
        Fact::Attached(o, Some(_)) => Fact::Attached(o.clone(), None),
        Fact::Attached(o, None) => Fact::Attached(o.clone(), Some(Ref::Seat(0))),
        Fact::Attackers(v) => {
            let mut v = v.clone();
            if v.pop().is_none() {
                v.push((Ref::Id(0), Ref::Seat(0)));
            }
            Fact::Attackers(v)
        }
        Fact::Blockers(o, None) => Fact::Blockers(o.clone(), Some(vec![Ref::Id(0)])),
        Fact::Blockers(o, Some(v)) => Fact::Blockers(o.clone(), Some(fewer(v))),
        Fact::Defenders(v) => {
            let mut v = v.clone();
            if v.pop().is_none() {
                v.push(0);
            }
            Fact::Defenders(v)
        }
        Fact::Monarch(p) => Fact::Monarch(maybe(p)),
        Fact::Initiative(p) => Fact::Initiative(maybe(p)),
        Fact::Stack(v) => Fact::Stack(fewer(v)),
        Fact::Zone(p, z, v) => Fact::Zone(*p, *z, fewer(v)),
        Fact::ManaPool(p, m) => Fact::ManaPool(*p, letters(m)),
        Fact::Active(p) => Fact::Active(other(p)),
        Fact::Priority(p) => Fact::Priority(maybe(p)),
        Fact::Step(Step::Upkeep) => Fact::Step(Step::Draw),
        Fact::Step(_) => Fact::Step(Step::Upkeep),
        Fact::Speed(p, s) => Fact::Speed(*p, Some(s.unwrap_or(0) + 1)),
        Fact::Day(d) => Fact::Day(Some(!d.unwrap_or(false))),
        Fact::RingBearer(o, p) => Fact::RingBearer(o.clone(), maybe(p)),
        Fact::Protector(o, p) => Fact::Protector(o.clone(), maybe(p)),
        Fact::PlayerDesignations(p, v) => {
            Fact::PlayerDesignations(*p, less(v, "CitysBlessing"))
        }
        Fact::Designations(o, v) => Fact::Designations(o.clone(), less(v, "Monstrous")),
        Fact::Result(None) => Fact::Result(Some(Outcome::Drawn)),
        Fact::Result(Some(_)) => Fact::Result(None),
        Fact::Offered(p, v) => {
            let mut v = v.clone();
            // (That a player may pass goes without saying.)
            let i = v.iter().rposition(|o| o.what != "Pass")?;
            v.remove(i);
            Fact::Offered(*p, v)
        }
        Fact::Question(Asked::Among { of, least, most }) => Fact::Question(Asked::Among {
            of: fewer(of),
            least: *least,
            most: *most,
        }),
        Fact::Question(Asked::Attackers(v)) => Fact::Question(Asked::Attackers(fewer(v))),
        Fact::Question(Asked::Blockers(v)) => {
            let mut v = v.clone();
            v.pop()?;
            Fact::Question(Asked::Blockers(v))
        }
        Fact::Question(Asked::YesNo) => return None,
        Fact::Question(Asked::Modes { of, least, most }) => Fact::Question(Asked::Modes {
            of: of.clone(),
            least: *least,
            most: most + 1,
        }),
        Fact::Question(Asked::Number { least, most }) => Fact::Question(Asked::Number {
            least: least + 1,
            most: *most,
        }),
    })
}

/// The tally as a table, and its totals.
pub fn table(tally: &Tally) -> String {
    let mut out = String::from("changes tried  unnoticed  of what\n");
    let (mut a, mut b) = (0, 0);
    for (k, (n, un)) in tally {
        out += &format!("{n:>13}  {un:>9}  {k}\n");
        a += n;
        b += un;
    }
    out + &format!("{a:>13}  {b:>9}  in all\n")
}
