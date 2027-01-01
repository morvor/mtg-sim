//! Runs something in our engine once for each way its players could decide, as far as a
//! budget allows: first with every default answer, then with one answer changed, then two...

use mtg_engine::decision::{Action, Agent, Answer, Decision};
use mtg_engine::game::Game;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::*;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

/// The most answers tried to one decision, and the most objects tried one by one.
const WIDTH: usize = 16;
const OBJECTS: usize = 48;

#[derive(Default)]
struct Path {
    /// Which answer to each decision, in the order asked; the first once it runs out.
    picks: Vec<usize>,
    /// How many answers each decision asked had.
    widths: Vec<usize>,
}

struct Walker {
    path: Arc<Mutex<Path>>,
    /// The attack to declare.
    attack: Vec<(ObjectId, Entity)>,
}

impl Agent for Walker {
    fn name(&self) -> &str {
        "lands17"
    }
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        if let Decision::DeclareAttackers { .. } = d {
            return Answer::Attackers(self.attack.clone());
        }
        let mut answers = answers(d);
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

fn set_walkers(g: &mut Game, path: &Arc<Mutex<Path>>, attack: &[(ObjectId, Entity)]) {
    let walker = || Walker {
        path: path.clone(),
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
    set_walkers(&mut g, &Arc::default(), &attack);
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
    set_walkers(&mut g, &Arc::default(), &attack);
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
        set_walkers(&mut g, &path, &[]);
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
