//! Runs something in our engine once for each way its players could decide, as far as a
//! budget allows: first with every default answer, then with one answer changed, then two...

use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::object::Zone;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex};

/// The most answers tried to one decision, and the most objects tried one by one.
const WIDTH: usize = 16;
const OBJECTS: usize = 48;
/// The most objects of which every set is tried, and every two.
const SETS: usize = 4;
const PAIRS: usize = 10;

#[derive(Default)]
struct Path {
    /// Which answer to each decision, in the order asked; the first once it runs out.
    picks: Vec<usize>,
    /// How many answers each decision asked had.
    widths: Vec<usize>,
}

struct Walker {
    path: Arc<Mutex<Path>>,
    /// Whether to try [`more`] answers.
    more: bool,
    /// The attack to declare.
    attack: Vec<(ObjectId, Entity)>,
}

impl Agent for Walker {
    fn name(&self) -> &str {
        "lands17"
    }
    fn decide(&mut self, g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        if let Decision::DeclareAttackers { .. } = d {
            return Answer::Attackers(self.attack.clone());
        }
        let mut answers = answers(d);
        if self.more {
            // (Of a library, from its top.)
            let library = |e: &Entity| match e {
                Entity::Object(x) => matches!(g.obj(*x).zone, Zone::Library(_)),
                _ => false,
            };
            let first = match answers.get(1) {
                Some(Answer::Entities(v)) => v.first().copied(),
                _ => None,
            };
            if first.as_ref().is_some_and(library) {
                answers[1..].reverse();
            }
            answers.extend(more(d));
        }
        let mut path = self.path.lock().unwrap();
        let at = path.widths.len();
        path.widths.push(answers.len());
        let pick = path.picks.get(at).copied().unwrap_or(0);
        answers.swap_remove(pick.min(answers.len() - 1))
    }
}

/// The answers worth trying to a decision, the default one first.
fn answers(d: &Decision) -> Vec<Answer> {
    let numbers = |min: i64, max: i64| (min..=max).take(WIDTH).map(Answer::Number);
    let entities = |of: &[Entity], min: u32, max: u32| {
        let (min, max) = (min as usize, (max as usize).min(of.len()));
        let mut v: Vec<Answer> = Vec::new();
        if min <= 1 && max >= 1 {
            v.extend((of.iter().take(OBJECTS)).map(|e| Answer::Entities(vec![*e])));
        }
        v.extend(
            (min.max(2)..=max)
                .take(WIDTH)
                .map(|n| Answer::Entities(of[..n].to_vec())),
        );
        if min == 0 {
            v.push(Answer::Entities(vec![]));
        }
        v
    };
    let mut v = match d {
        Decision::Priority { .. } => return vec![Answer::Action(Action::Pass)],
        Decision::Mulligan { .. } => return vec![Answer::Bool(false)],
        Decision::DeclareBlockers { .. } => return vec![Answer::Blockers(vec![])],
        Decision::OptionalCost {
            repeatable,
            min,
            max,
            ..
        } => match repeatable {
            true => numbers(
                i64::from(*min),
                i64::from(max.unwrap_or(4)).min(*min as i64 + 4),
            )
            .collect(),
            false => vec![Answer::Bool(false), Answer::Bool(true)],
        },
        Decision::YesNo { .. } => vec![Answer::Bool(false), Answer::Bool(true)],
        Decision::ChooseX { min, max, .. } | Decision::ChooseNumber { min, max, .. } => {
            numbers(*min, *max).collect()
        }
        Decision::ChooseCastingMethod { options, .. } | Decision::ChooseOption { options, .. } => {
            (0..options.len().min(WIDTH)).map(Answer::Index).collect()
        }
        Decision::ChoosePayment { options, .. } => {
            (0..options.len().min(WIDTH)).map(Answer::Index).collect()
        }
        Decision::ChooseModes {
            modes,
            min,
            max,
            available,
            combinations,
            ..
        } => {
            let open: Vec<usize> = match available.is_empty() {
                true => (0..modes.len()).collect(),
                false => available.clone(),
            };
            match combinations {
                Some(c) => c.iter().take(WIDTH).cloned().map(Answer::Indices).collect(),
                None => (1..1usize << open.len().min(6))
                    .map(|set| {
                        (0..open.len())
                            .filter(|i| set & (1 << i) != 0)
                            .map(|i| open[i])
                            .collect::<Vec<_>>()
                    })
                    .filter(|s| (*min..=*max).contains(&(s.len() as u32)))
                    .take(WIDTH * 2)
                    .map(Answer::Indices)
                    .collect(),
            }
        }
        Decision::ChooseTargets {
            candidates,
            min,
            max,
            ..
        }
        | Decision::ChooseEntities {
            candidates,
            min,
            max,
            ..
        } => entities(candidates, *min, *max),
        _ => vec![],
    };
    v.insert(0, Answer::Default);
    v
}

/// The sets of `of` things, by what is in them: all of them, or those of two.
fn sets(of: usize) -> Vec<Vec<usize>> {
    match of {
        0..=SETS => (0..1usize << of)
            .map(|set| (0..of).filter(|i| set & (1 << i) != 0).collect())
            .collect(),
        _ if of <= PAIRS => (0..of)
            .flat_map(|i| (i + 1..of).map(move |j| vec![i, j]))
            .collect(),
        _ => vec![],
    }
}

/// The ways to divide an amount among `of`, each getting at least `least`.
fn shares(total: i64, of: usize, least: i64) -> Vec<Vec<i64>> {
    if of <= 1 {
        return vec![vec![total]; of];
    }
    (least..=total - least * (of as i64 - 1))
        .flat_map(|first| {
            let rest = shares(total - first, of - 1, least).into_iter();
            rest.map(move |v| [vec![first], v].concat())
        })
        .collect()
}

/// The modes that can be chosen when one can be chosen again: how many, or how much they
/// cost in pawprints.
fn again(modes: &[String], open: &[usize], n: (u32, u32), budget: Option<u32>) -> Vec<Vec<usize>> {
    let cost = |i: usize| match budget {
        Some(_) => modes[i].matches("{P}").count().max(1) as u32,
        None => 1,
    };
    let most = budget.unwrap_or(n.1);
    let mut out: Vec<Vec<usize>> = vec![];
    let mut some = vec![(vec![], 0)];
    while let Some((set, spent)) = some.pop() {
        let last = set.last().copied().unwrap_or(0);
        for i in open.iter().copied().filter(|i| *i >= last) {
            if spent + cost(i) <= most && out.len() < 64 {
                let next = [set.clone(), vec![i]].concat();
                if next.len() as u32 >= n.0 {
                    out.push(next.clone());
                }
                some.push((next, spent + cost(i)));
            }
        }
    }
    out
}

/// More answers to a decision, for whoever knows what they want it to come to ([`seek`]).
fn more(d: &Decision) -> Vec<Answer> {
    match d {
        Decision::ChooseTargets {
            candidates: of,
            min,
            max,
            ..
        }
        | Decision::ChooseEntities {
            candidates: of,
            min,
            max,
            ..
        } => (sets(of.len()).into_iter())
            .filter(|s| s.len() > 1 && (*min..=*max).contains(&(s.len() as u32)))
            .map(|s| Answer::Entities(s.into_iter().map(|i| of[i]).collect()))
            .collect(),
        Decision::ChooseModes {
            modes,
            min,
            max,
            allow_repeat: true,
            available,
            pawprint_budget,
            ..
        } => (again(modes, available, (*min, *max), *pawprint_budget).into_iter())
            .map(Answer::Indices)
            .collect(),
        Decision::Divide {
            total,
            recipients,
            min_each,
            ..
        } if recipients.len() <= SETS => {
            let (total, least) = (i64::from(*total), i64::from(*min_each));
            let shares = shares(total, recipients.len(), least).into_iter();
            shares.take(64).map(Answer::Numbers).collect()
        }
        Decision::Scry { cards } | Decision::Surveil { cards } if cards.len() <= SETS => {
            let (all, those) = (0..cards.len(), |v: Vec<usize>| {
                v.into_iter().map(|i| cards[i]).collect::<Vec<_>>()
            });
            let split = |away: Vec<usize>| {
                let top = all.clone().filter(|i| !away.contains(i)).collect();
                Answer::Split(those(top), those(away))
            };
            sets(cards.len()).into_iter().skip(1).map(split).collect()
        }
        Decision::Order { items, .. } if items.len() > 1 => {
            vec![Answer::Indices((0..items.len()).rev().collect())]
        }
        Decision::ChooseReplacement { options } => {
            (1..options.len().min(WIDTH)).map(Answer::Index).collect()
        }
        _ => vec![],
    }
}

fn set_walkers(g: &mut Game, path: &Arc<Mutex<Path>>, attack: &[(ObjectId, Entity)], more: bool) {
    let walker = || Walker {
        path: path.clone(),
        more,
        attack: attack.to_vec(),
    };
    let agents = (0..g.players.len()).map(|_| Box::new(walker()) as Box<dyn Agent>);
    let agents = agents.collect();
    g.set_agents(agents);
}

/// Goes from the beginning of combat to the declare attackers step, where `attack` is
/// declared, on a copy of a game, and hands the game to `see`.
pub fn with_attack(g: &Game, attack: Vec<(ObjectId, Entity)>, see: impl FnOnce(&Game)) {
    let mut g = g.clone();
    set_walkers(&mut g, &Arc::default(), &attack, false);
    g.run_until(30, |g| {
        g.turn.step == Step::DeclareAttackers && g.turn.stage == Stage::Priority
    });
    g.settle();
    see(&g);
}

/// Goes from a main phase through combat, where `attack` is declared, to the end step, and
/// hands the game to `see` at each step where something may trigger.
pub fn through_turn(g: &Game, attack: Vec<(ObjectId, Entity)>, mut see: impl FnMut(&Game)) {
    let mut g = g.clone();
    set_walkers(&mut g, &Arc::default(), &attack, false);
    for step in [Step::BeginningOfCombat, Step::DeclareAttackers, Step::End] {
        g.run_until(60, |g| {
            g.turn.step == step && g.turn.stage == Stage::Priority
        });
        g.settle();
        see(&g);
    }
}

/// Runs `act` on copies of a game, at most `budget` times, and hands each result to `see`
/// with the game it left; `see` returns false to stop.
pub fn explore<T>(
    g: &Game,
    budget: usize,
    act: impl Fn(&mut Game) -> T,
    mut see: impl FnMut(&Game, T) -> bool,
) {
    let mut todo: VecDeque<Vec<usize>> = VecDeque::from([vec![]]);
    for _ in 0..budget {
        let Some(picks) = todo.pop_front() else {
            return;
        };
        let given = picks.len();
        let path = Arc::new(Mutex::new(Path {
            picks: picks.clone(),
            widths: vec![],
        }));
        let mut g = g.clone();
        set_walkers(&mut g, &path, &[], false);
        let out = act(&mut g);
        if !see(&g, out) {
            return;
        }
        let widths = &path.lock().unwrap().widths;
        // Each run once: changes are only made after the last one made.
        for at in given..widths.len() {
            for pick in 1..widths[at] {
                if todo.len() + 1 >= budget {
                    break;
                }
                let mut next = picks.clone();
                next.resize(at, 0);
                next.push(pick);
                todo.push_back(next);
            }
        }
    }
}

/// Runs `act` on copies of a game, at most `budget` times, to have it come to something:
/// `act` says how far from it it came, or that it's no use. In turn the way that came nearest
/// is changed next and the one not changed for longest. Whether one came to it.
pub fn seek(g: &Game, budget: usize, mut act: impl FnMut(&mut Game) -> Option<usize>) -> bool {
    // In the order found, with how far the way came that they change.
    let mut todo: BTreeMap<usize, (usize, Vec<usize>)> = BTreeMap::from([(0, (0, vec![]))]);
    let mut n = 0;
    for run in 0..budget {
        let nearest = || todo.iter().min_by_key(|(_, (far, _))| *far);
        let next = match run % 2 {
            0 => todo.iter().next(),
            _ => nearest(),
        };
        let Some(next) = next.map(|(n, _)| *n) else {
            return false;
        };
        let (_, picks) = todo.remove(&next).unwrap_or_default();
        let given = picks.len();
        let path = Arc::new(Mutex::new(Path {
            picks: picks.clone(),
            widths: vec![],
        }));
        let mut g = g.clone();
        set_walkers(&mut g, &path, &[], true);
        let Some(far) = act(&mut g) else {
            return false;
        };
        if far == 0 {
            return true;
        }
        let widths = &path.lock().unwrap().widths;
        for at in given..widths.len() {
            for pick in 1..widths[at] {
                let mut next = picks.clone();
                next.resize(at, 0);
                next.push(pick);
                n += 1;
                todo.insert(n, (far, next));
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use mtg_engine::testing::{TestGame, P0};

    #[test]
    fn the_ways_to_divide_and_to_choose_again() {
        assert_eq!(sets(2), [vec![], vec![0], vec![1], vec![0, 1]]);
        assert_eq!(sets(5).len(), 10);
        assert!(sets(11).is_empty());
        assert_eq!(shares(3, 2, 1), [[1, 2], [2, 1]]);
        assert_eq!(shares(2, 3, 0).len(), 6);
        assert_eq!(shares(4, 1, 1), [[4]]);
        let modes = ["a", "b"].map(String::from);
        let sorted = |mut v: Vec<Vec<usize>>| {
            v.sort();
            v
        };
        let thrice = sorted(again(&modes, &[0, 1], (3, 3), None));
        assert_eq!(
            thrice,
            [vec![0, 0, 0], vec![0, 0, 1], vec![0, 1, 1], vec![1, 1, 1]]
        );
        // Five pawprints, of two modes for one and for three.
        let modes = ["{P} a", "{P}{P}{P} b"].map(String::from);
        let paws = sorted(again(&modes, &[0, 1], (0, 5), Some(5)));
        assert!(paws.contains(&vec![0, 0, 1]) && paws.contains(&vec![0; 5]));
        assert!(!paws.contains(&vec![1, 1]));
    }

    #[test]
    fn a_way_that_comes_near_doesnt_keep_it_from_the_others() {
        let number = |g: &mut Game, max| {
            let prompt = String::new();
            let ask = Decision::ChooseNumber {
                source: None,
                prompt,
                min: 0,
                max,
            };
            match g.ask(P0, ask) {
                Answer::Number(n) => n,
                _ => 0,
            }
        };
        let g = TestGame::new(2).g.clone();
        // 1 comes near, and then leaves many ways to change; 7 is it.
        let only_by = |it: i64| {
            seek(&g, 40, |g| match number(g, 7) {
                n if n == it => Some(0),
                1 => {
                    (0..4).for_each(|_| _ = number(g, 15));
                    Some(1)
                }
                _ => Some(5),
            })
        };
        assert!(only_by(7));
        assert!(!only_by(8));
        // And what is near is found sooner than in turn (after 257 runs).
        let deep = seek(&g, 60, |g| {
            let off: i64 = (0..3).map(|_| (number(g, 5) - 3).abs()).sum();
            Some(off as usize)
        });
        assert!(deep);
    }
}
