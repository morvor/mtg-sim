//! The mana a player could have: what the mana abilities they can activate would leave in
//! their mana pool, each activated or not, in every order and with every choice (CR 605.3a,
//! 605.3b), tried on copies of the game.

use super::run::{same, Checked};
use mtg_api::legal::{mana_ability_actions, sandbox};
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::mana::{ManaRestriction, ManaType};
use mtg_engine::object::Zone;
use mtg_engine::types::{Entity, PlayerId};
use std::collections::{BTreeSet, HashSet};
use std::sync::{Arc, Mutex};

/// How many states of the game are looked at before giving up.
const MOST: usize = 12_000;

/// How much mana of each type ([`ManaType::ALL`]).
type Amounts = [u8; 6];

/// A chooser that follows `plan` (which of the answers to each question, in turn), takes the
/// first answer after it, and records how many each question had.
struct Follow {
    plan: Vec<usize>,
    asked: Arc<Mutex<Vec<usize>>>,
}

impl Agent for Follow {
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        let n = match d {
            Decision::YesNo { .. } => 2,
            Decision::ChooseOption { options, .. } => options.len(),
            Decision::ChoosePayment { options, .. } => options.len(),
            Decision::ChooseNumber { min, max, .. } | Decision::ChooseX { min, max, .. } => {
                (max - min).clamp(0, 30) as usize + 1
            }
            Decision::ChooseEntities {
                candidates,
                max: 1,
                min,
                ..
            } => candidates.len() + usize::from(*min == 0),
            _ => return Answer::Default,
        };
        if n == 0 {
            return Answer::Default;
        }
        let mut asked = self.asked.lock().unwrap_or_else(|e| e.into_inner());
        let i = self.plan.get(asked.len()).copied().unwrap_or(0);
        asked.push(n);
        match d {
            Decision::YesNo { .. } => Answer::Bool(i == 0),
            Decision::ChooseNumber { max, .. } | Decision::ChooseX { max, .. } => {
                Answer::Number(max - i as i64)
            }
            Decision::ChooseEntities { candidates, .. } => {
                let chosen: Vec<Entity> = candidates.get(i).copied().into_iter().collect();
                Answer::Entities(chosen)
            }
            _ => Answer::Index(i),
        }
    }
}

/// The mana an ability's cost takes, as far as it's printed.
fn mana_of(g: &Game, a: &Action) -> usize {
    let Action::Activate { source, ability } = a else {
        return 0;
    };
    let abilities = g.obj(*source).chars.abilities.iter();
    let mut costs = abilities.filter_map(|d| match &d.kind {
        AbilityKind::Activated(x) if d.uid == *ability => x.cost.mana.as_ref(),
        _ => None,
    });
    costs.next().map_or(0, |c| c.mana_value() as usize)
}

/// Which mana of a pool may pay for `n`: each way to take that many of it. (Our engine doesn't
/// ask: it takes what seems least useful.)
fn payments(pool: &Amounts, n: usize) -> Vec<Amounts> {
    let mut ways = vec![[0u8; 6]];
    for (i, most) in pool.iter().enumerate() {
        let more = |w: &Amounts| {
            let w = *w;
            (0..=*most).map(move |k| {
                let mut w = w;
                w[i] = k;
                w
            })
        };
        ways = ways.iter().flat_map(more).collect();
    }
    let size = |w: &Amounts| w.iter().map(|k| *k as usize).sum::<usize>();
    ways.retain(|w| size(w) == n);
    ways
}

/// Leaves only `these` of a player's mana to pay with, until `free`.
fn hold(g: &mut Game, p: PlayerId, these: &Amounts) {
    let mut left = *these;
    for m in &mut g.players[p.idx()].mana_pool.mana {
        let i = ManaType::ALL.iter().position(|t| *t == m.ty).unwrap_or(0);
        match left[i] {
            _ if m.restriction.is_some() => {}
            0 => m.restriction = Some(ManaRestriction::AnyOf(vec![])),
            _ => left[i] -= 1,
        }
    }
}

fn free(g: &mut Game, p: PlayerId) {
    for m in &mut g.players[p.idx()].mana_pool.mana {
        if matches!(&m.restriction, Some(ManaRestriction::AnyOf(v)) if v.is_empty()) {
            m.restriction = None;
        }
    }
}

/// The next plan after one whose questions had `asked` answers each.
fn next(plan: &[usize], asked: &[usize]) -> Option<Vec<usize>> {
    let mut plan: Vec<usize> = (0..asked.len())
        .map(|i| plan.get(i).copied().unwrap_or(0))
        .collect();
    while let Some(last) = plan.pop() {
        if last + 1 < asked[plan.len()] {
            plan.push(last + 1);
            return Some(plan);
        }
    }
    None
}

fn in_pool(g: &Game, p: PlayerId) -> Option<Amounts> {
    let mut n = [0u8; 6];
    for m in &g.player(p).mana_pool.mana {
        // (Mana only some things can be paid with isn't a player's to spend as they like.)
        if m.restriction.is_some() {
            return None;
        }
        let i = ManaType::ALL.iter().position(|t| *t == m.ty)?;
        n[i] = n[i].saturating_add(1);
    }
    Some(n)
}

/// An object as [`key`] tells it apart.
fn look(g: &Game, id: mtg_engine::ObjectId) -> String {
    let o = g.obj(id);
    let (zone, counters, by) = (o.zone, &o.counters, o.controller);
    format!("{}{zone:?}{}{counters:?}{by:?}", o.chars.name, o.tapped)
}

/// What tells two mana abilities apart: the object they're of and which of its abilities.
fn which(g: &Game, a: &Action) -> Option<(String, usize)> {
    let Action::Activate { source, ability } = a else {
        return None;
    };
    let mut abilities = g.obj(*source).chars.abilities.iter();
    let n = abilities.position(|d| d.uid == *ability)?;
    Some((look(g, *source), n))
}

/// What tells two states apart: everything mana abilities change, objects that are alike
/// being the same.
fn key(g: &Game, p: PlayerId) -> String {
    let pool = &g.player(p).mana_pool.mana;
    let mut pool: Vec<String> = pool
        .iter()
        .map(|m| format!("{:?}{}{}", m.ty, m.snow, m.restriction.is_some()))
        .collect();
    pool.sort();
    let objects = g.objects.iter().enumerate();
    let mut all: Vec<String> = objects
        .filter(|(i, o)| {
            o.zone != Zone::Nowhere
                && !matches!(o.zone, Zone::Library(_))
                && g.is_live(mtg_engine::ObjectId(*i as u32))
        })
        .map(|(i, _)| look(g, mtg_engine::ObjectId(i as u32)))
        .collect();
    all.sort();
    format!("{pool:?}{}{all:?}", g.player(p).life)
}

/// Every amount of mana `p` could have, those with mana of limited use left out.
fn amounts(g: &Game, p: PlayerId) -> Result<HashSet<Amounts>, String> {
    let asked = Arc::new(Mutex::new(vec![]));
    let copy = |g: &Game, plan: &[usize]| {
        let mut c = sandbox(g, |_| {
            Box::new(Follow {
                plan: plan.to_vec(),
                asked: asked.clone(),
            })
        });
        c.turn.priority = Some(p);
        c
    };
    let mut seen = HashSet::from([key(g, p)]);
    let mut left = vec![copy(g, &[])];
    let mut found = HashSet::new();
    while let Some(g) = left.pop() {
        found.extend(in_pool(&g, p));
        let mut alike = HashSet::new();
        // (One of several lands that are alike is as good as the others.)
        let mut tried = HashSet::new();
        for a in mana_ability_actions(&g, p) {
            if which(&g, &a).is_some_and(|w| !tried.insert(w)) {
                continue;
            }
            let cost = mana_of(&g, &a);
            let ways = match in_pool(&g, p) {
                Some(pool) if cost > 0 => payments(&pool, cost),
                _ => vec![[u8::MAX; 6]],
            };
            let plans = ways.into_iter().map(|w| (w, vec![]));
            let mut plans: Vec<(Amounts, Vec<usize>)> = plans.collect();
            while let Some((way, now)) = plans.pop() {
                if let Ok(mut asked) = asked.lock() {
                    asked.clear();
                }
                let mut c = copy(&g, &now);
                hold(&mut c, p, &way);
                let done = c.perform_action(p, a.clone()).is_ok();
                free(&mut c, p);
                if done {
                    c.settle();
                }
                let asked = asked.lock().map(|a| a.clone()).unwrap_or_default();
                plans.extend(next(&now, &asked).map(|n| (way, n)));
                if done {
                    let k = key(&c, p);
                    if alike.insert(k.clone()) && seen.insert(k) {
                        left.push(c);
                    }
                }
                if seen.len() > MOST {
                    return Err("too many ways to have mana to look at".into());
                }
            }
        }
    }
    Ok(found)
}

fn within(a: &Amounts, b: &Amounts) -> bool {
    a.iter().zip(b).all(|(a, b)| a <= b)
}

fn text(a: &Amounts) -> String {
    let of = |(t, n): (&ManaType, &u8)| format!("{{{t:?}}}").repeat(*n as usize);
    let s: String = ManaType::ALL.iter().zip(a).map(of).collect();
    if s.is_empty() {
        return "no mana".into();
    }
    s
}

/// The amounts a text says, `{Any}` being a mana of each color in turn.
pub fn said(s: &str) -> Option<BTreeSet<[u8; 6]>> {
    let mut all = BTreeSet::from([[0u8; 6]]);
    let mut rest = s.trim();
    while !rest.is_empty() {
        let (one, more) = rest.strip_prefix('{')?.split_once('}')?;
        rest = more;
        let of: Vec<usize> = match one {
            "Any" => (0..5).collect(),
            _ => vec![ManaType::ALL.iter().position(|t| format!("{t:?}") == one)?],
        };
        let add = |a: &Amounts| {
            let a = *a;
            of.clone().into_iter().map(move |i| {
                let mut a = a;
                a[i] += 1;
                a
            })
        };
        all = all.iter().flat_map(add).collect();
    }
    Some(all)
}

/// Whether `p` could have each of `options`, and, where `size` says how many ways there are to
/// have as much as possible, that there are no more: none but those, if all of them are said.
pub fn check(g: &Game, p: PlayerId, options: &[String], size: Option<u32>) -> Checked {
    let found = amounts(g, p)?;
    let most: BTreeSet<Amounts> = found
        .iter()
        .filter(|a| !found.iter().any(|b| b != *a && within(a, b)))
        .filter(|a| a.iter().any(|n| *n > 0))
        .copied()
        .collect();
    let list = |v: &BTreeSet<Amounts>| v.iter().map(text).collect::<Vec<_>>().join(", ");
    let mut all = BTreeSet::new();
    for o in options {
        let of = said(o).ok_or_else(|| format!("the mana {o}"))?;
        if let Some(no) = of.iter().find(|a| !found.contains(*a)) {
            let (no, can) = (text(no), list(&most));
            return Err(format!("{p} mana to have: expected {no}, could: {can}"));
        }
        all.extend(of);
    }
    match size {
        Some(n) if n as usize == options.len() => {
            let more = |a: &&Amounts| !all.iter().any(|b| within(a, b));
            match most.iter().find(more) {
                Some(a) => Err(format!("{p} could also have {}", text(a))),
                None => Ok(()),
            }
        }
        Some(n) => same(format!("{p} ways to have mana"), n, most.len() as u32),
        None => Ok(()),
    }
}
