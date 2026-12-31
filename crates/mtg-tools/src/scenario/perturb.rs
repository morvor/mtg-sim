//! Whether a pass means something: a timeline that passes is played again with one thing it
//! says changed.
//!
//! What it says is true is made false (a number off by one, tapped for untapped, a name left out
//! of a list, an action that is refused said to be done or the other way round), which must
//! fail: what passes all the same is something the runner doesn't compare.
//!
//! What its players do is changed too (a move or an answer left out, another target, no for
//! yes). That mostly fails, as something is asked that nobody answers, can't be done, or comes
//! out otherwise; what passes all the same is something nobody asks for here (the pass leaves it
//! open then), or something no check of the timeline depends on.

use super::timeline::{Asked, Choices, Fact, Move, Outcome, Piece, Ref, Said, Timeline, What};
use super::Step;
use std::collections::BTreeMap;

/// How often each kind of change was tried, how often it passed leaving more open than before,
/// and how often nothing noticed it.
pub type Tally = BTreeMap<String, (usize, usize, usize)>;

/// `t` with one thing changed: what kind of thing it is, what was changed, and the result.
pub struct Changed {
    pub kind: String,
    pub what: String,
    pub timeline: Timeline,
}

/// Up to `most` ways to change `t`, spread over everything it says; `seed` says where to begin.
pub fn changes(t: &Timeline, most: usize, seed: usize) -> Vec<Changed> {
    let mut all: Vec<(String, Change)> = Vec::new();
    for (i, e) in t.entries.iter().enumerate() {
        let of = what(&e.what, t).into_iter();
        all.extend(of.map(|(kind, w)| (kind, Change::Entry(i, w))));
    }
    for (j, f) in t.end.iter().enumerate() {
        all.extend(fact(f, t).map(|x| (kind(f), Change::End(j, x))));
    }
    let n = all.len();
    if n == 0 {
        return vec![];
    }
    // A step with no factor in common with the number of changes makes each once.
    let step = (1 + seed % n..).find(|s| gcd(*s, n) == 1).unwrap_or(1);
    let chosen = (0..n.min(most)).map(|k| &all[(seed + k * step) % n]);
    chosen
        .map(|(kind, c)| {
            let mut timeline = t.clone();
            let what = match c {
                Change::Entry(i, w) => {
                    match w {
                        Some(w) => timeline.entries[*i].what = w.clone(),
                        None => drop(timeline.entries.remove(*i)),
                    }
                    format!("{:?}", t.entries[*i].what)
                }
                Change::End(j, f) => {
                    timeline.end[*j] = f.clone();
                    format!("{:?}", t.end[*j])
                }
            };
            let kind = kind.clone();
            Changed {
                kind,
                what,
                timeline,
            }
        })
        .collect()
}

/// The entry at that place replaced or left out, or the fact at the end replaced.
enum Change {
    Entry(usize, Option<What>),
    End(usize, Fact),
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

/// The ways to change an entry, each with its name; nothing: it's left out.
fn what(w: &What, t: &Timeline) -> Vec<(String, Option<What>)> {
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
    match w {
        What::Check(f) => fact(f, t)
            .map(|x| (kind(f), Some(What::Check(x))))
            .into_iter()
            .collect(),
        What::Do(m) if action(m) => {
            let refused = ("an action refused".into(), Some(What::Refuse(m.clone())));
            let mut out = vec![refused, ("an action left out".into(), None)];
            out.extend(chosen(m, t).map(|m| ("another target".into(), Some(What::Do(m)))));
            out
        }
        What::Refuse(m) if action(m) => {
            vec![("a refusal done".into(), Some(What::Do(m.clone())))]
        }
        What::Do(Move::Pass | Move::Concede) | What::Refuse(_) => vec![],
        What::Do(m) => {
            let mut out = vec![("an answer left out".into(), None)];
            out.extend(other(m, t).map(|m| ("another answer".into(), Some(What::Do(m)))));
            out
        }
    }
}

/// The action with another of its targets.
fn chosen(m: &Move, t: &Timeline) -> Option<Move> {
    let mut m = m.clone();
    let (Move::PlayLand(_, c)
    | Move::Cast(_, c)
    | Move::Activate(_, _, c)
    | Move::ManaAbility(_, _, c)
    | Move::Special(_, _, c)) = &mut m
    else {
        return None;
    };
    let Choices { targets, slots, .. } = c;
    let slots = slots.iter_mut().map(|(_, v)| v);
    let mut all = targets.iter_mut().chain(slots).flatten();
    all.any(|r| retarget(r, t)).then_some(m)
}

/// Another player for a player, for an object another one of the same zone as the game begins.
fn retarget(r: &mut Ref, t: &Timeline) -> bool {
    let players = &t.board.players;
    let Ref::Label(l) = &*r else { return false };
    if let Some(i) = players.iter().position(|p| p.name == *l) {
        *r = Ref::Label(players[(i + 1) % players.len()].name.clone());
        return players.len() > 1;
    }
    let zones: [fn(&super::timeline::Player) -> &Vec<Piece>; 4] = [
        |p| &p.battlefield,
        |p| &p.graveyard,
        |p| &p.hand,
        |p| &p.exile,
    ];
    for of in zones {
        let all: Vec<&String> = players
            .iter()
            .flat_map(of)
            .filter_map(|p| p.label.as_ref())
            .collect();
        if let Some(i) = all.iter().position(|x| *x == l) {
            let next = all[(i + 1) % all.len()].clone();
            *r = Ref::Label(next);
            return all.len() > 1;
        }
    }
    false
}

/// Another answer to the same question.
fn other(m: &Move, t: &Timeline) -> Option<Move> {
    let fewer = |v: &Vec<Ref>| {
        let mut v = v.clone();
        v.pop().map(|_| v)
    };
    Some(match m {
        Move::Attack(v) => Move::Attack(fewer(v)?),
        Move::Block(v) => {
            let mut v = v.clone();
            v.pop()?;
            Move::Block(v)
        }
        Move::AttackTarget(r) => {
            let mut r = r.clone();
            retarget(&mut r, t).then_some(())?;
            Move::AttackTarget(r)
        }
        Move::Targets(slots) => {
            let mut slots = slots.clone();
            let mut all = slots.iter_mut().flat_map(|(_, v)| v);
            all.any(|r| retarget(r, t)).then_some(())?;
            Move::Targets(slots)
        }
        Move::Pay(b, c) => Move::Pay(!b, c.clone()),
        Move::Say(topic, said) => {
            let said = match said {
                Said::Yes => Said::No,
                Said::No => Said::Yes,
                Said::Number(n) => Said::Number(n + 1),
                Said::Pick(v) => Said::Pick(fewer(v)?),
                Said::Split(a, b) if a != b => Said::Split(b.clone(), a.clone()),
                Said::Ordered(v) if v.len() > 1 => Said::Ordered(v.iter().rev().cloned().collect()),
                Said::Places(p, v) if v.len() == 1 => {
                    Said::Places(p.clone(), vec![usize::from(v[0] == 0)])
                }
                Said::Indices(v) if v.len() == 1 => Said::Indices(vec![usize::from(v[0] == 0)]),
                _ => return None,
            };
            Move::Say(*topic, said)
        }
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
        Fact::PlayerDesignations(p, v) => Fact::PlayerDesignations(*p, less(v, "CitysBlessing")),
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
    let mut out = String::from("changes tried  left open  unnoticed  of what\n");
    let (mut a, mut b, mut c) = (0, 0, 0);
    for (k, (n, open, un)) in tally {
        out += &format!("{n:>13}  {open:>9}  {un:>9}  {k}\n");
        a += n;
        b += open;
        c += un;
    }
    out + &format!("{a:>13}  {b:>9}  {c:>9}  in all\n")
}
