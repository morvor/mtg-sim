//! The complete and exact list of a player's legal priority actions.
//!
//! The engine's own [`Game::legal_actions`] is optimistic: it checks timing, targets and
//! (optimistically) costs, but an action it lists can still turn out to be impossible once
//! the player starts it (CR 734: such an action is reversed). This module tries each
//! listed action on a copy of the game, so that every action offered to an external agent
//! can really be taken (a spell with assist that only an opponent's mana pays for, if they
//! agree: CR 702.132a), and adds the actions the engine accepts at any time with priority
//! but doesn't list: activating mana abilities (CR 117.1d, 605.3a) and conceding
//! (CR 104.3a).

use mtg_engine::ability::AbilityKind;
use mtg_engine::agents::RandomAgent;
use mtg_engine::decision::{Action, Agent, Answer, Decision, PassiveAgent};
use mtg_engine::object::Zone;
use mtg_engine::types::Entity;
use mtg_engine::{Game, PlayerId};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

/// How many differently-seeded random choosers [`can_take`] tries after the default
/// chooser before deciding that an action can't be completed.
pub const RANDOM_TRIALS: u64 = 3;

/// How many of the candidates for the first target [`can_take`] tries.
pub const TARGETS_TRIED: usize = 40;

/// A copy of `g` that can be changed without affecting `g`: its agents are replaced (the
/// copy shares the original's otherwise, and they may be busy deciding) and it records no
/// events.
pub fn sandbox(g: &Game, agent: impl Fn(PlayerId) -> Box<dyn Agent>) -> Game {
    let mut copy = g.clone();
    copy.set_agents(
        (0..g.players.len())
            .map(|i| agent(PlayerId(i as u8)))
            .collect(),
    );
    copy.event_feed.disable();
    copy.logging = false;
    copy
}

/// A chooser for trying an action: the cheapest choices where the engine's default may
/// be too ambitious (X = 0, no optional costs, as few targets as allowed but at least
/// one), the engine's default otherwise.
pub(crate) struct CheapestAgent {
    /// Pay each optional cost as often as it can be paid, instead of as seldom: some spells
    /// have legal targets, or can be paid for, only then.
    pub(crate) optional_costs: bool,
}

impl Agent for CheapestAgent {
    fn decide(&mut self, _g: &Game, _p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::ChooseX { min, .. } => Answer::Number((*min).max(0)),
            Decision::OptionalCost {
                repeatable,
                min,
                max,
                ..
            } => {
                if *repeatable {
                    let n = max.filter(|_| self.optional_costs).unwrap_or(*min);
                    Answer::Number(i64::from(n))
                } else {
                    Answer::Bool(self.optional_costs || *min > 0)
                }
            }
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } => {
                let n = (*min).max(1).min(*max) as usize;
                if n > candidates.len() {
                    return Answer::Default;
                }
                Answer::Entities(candidates[..n].to_vec())
            }
            _ => Answer::Default,
        }
    }
}

/// The cheapest choices ([`CheapestAgent`]) but with one candidate or another as the first target
/// chosen: some costs depend on it ("Equip abilities you activate that target this creature cost
/// {2} less to activate.").
struct TargetingAgent {
    /// Which candidate to choose.
    nth: usize,
    /// How many there were, once asked.
    candidates: Arc<AtomicUsize>,
}

impl Agent for TargetingAgent {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        if let Decision::ChooseTargets {
            candidates,
            min: 0..=1,
            max: 1..,
            ..
        } = d
        {
            if self.candidates.load(Ordering::Relaxed) == 0 {
                self.candidates.store(candidates.len(), Ordering::Relaxed);
                if let Some(target) = candidates.get(self.nth) {
                    return Answer::Entities(vec![*target]);
                }
            }
        }
        let optional_costs = false;
        CheapestAgent { optional_costs }.decide(g, p, d)
    }
}

/// Has the player with the most mana help pay for a spell with assist, who pays what they
/// can (CR 702.132a); otherwise the cheapest choices.
pub(crate) struct AssistedAgent;

impl Agent for AssistedAgent {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        match d {
            Decision::ChooseEntities {
                prompt, candidates, ..
            } if prompt == mtg_engine::kw::assist::CHOOSE_HELPER => {
                let mana = |e: &&Entity| e.player().map(|q| g.max_mana_available(q));
                let most = candidates.iter().max_by_key(mana);
                Answer::Entities(most.into_iter().copied().collect())
            }
            Decision::ChooseNumber { prompt, max, .. }
                if prompt.starts_with(mtg_engine::kw::assist::PAY_HOW_MUCH) =>
            {
                Answer::Number(*max)
            }
            _ => CheapestAgent {
                optional_costs: false,
            }
            .decide(g, p, d),
        }
    }
}

/// A [`sandbox`] to try an action in where payments are the default ones: no others are looked for.
fn trial(g: &Game, agent: impl Fn(PlayerId) -> Box<dyn Agent>) -> Game {
    let mut copy = sandbox(g, agent);
    copy.special.tried_out = true;
    copy
}

/// Whether `p` can take `action` now and complete it, if the others do their part: tried on a
/// copy of the game, first with the engine's default choices, then with the cheapest ones,
/// then with those and every optional cost paid, then with another player's help (assist),
/// then with a few random ones, then with the cheapest ones and each of the candidates for its
/// first target.
pub fn can_take(g: &Game, p: PlayerId, action: &Action) -> bool {
    match action {
        Action::Pass | Action::Concede => return true,
        _ => {}
    }
    let mut copy = trial(g, |_| Box::new(PassiveAgent));
    if copy.perform_action(p, action.clone()).is_ok() {
        return true;
    }
    for optional_costs in [false, true] {
        let mut copy = trial(g, |q| {
            if q == p {
                Box::new(CheapestAgent { optional_costs })
            } else {
                Box::new(PassiveAgent)
            }
        });
        if copy.perform_action(p, action.clone()).is_ok() {
            return true;
        }
    }
    let mut copy = trial(g, |_| Box::new(AssistedAgent));
    if copy.perform_action(p, action.clone()).is_ok() {
        return true;
    }
    let random = (1..=RANDOM_TRIALS).any(|seed| {
        let mut copy = sandbox(g, |q| Box::new(RandomAgent::new(seed * 31 + q.0 as u64)));
        copy.perform_action(p, action.clone()).is_ok()
    });
    if random {
        return true;
    }
    let mut most = TARGETS_TRIED;
    let mut nth = 0;
    while nth < most {
        let candidates = Arc::new(AtomicUsize::new(0));
        let mut copy = trial(g, |q| {
            if q == p {
                let candidates = candidates.clone();
                Box::new(TargetingAgent { nth, candidates })
            } else {
                Box::new(PassiveAgent)
            }
        });
        if copy.perform_action(p, action.clone()).is_ok() {
            return true;
        }
        most = most.min(candidates.load(Ordering::Relaxed));
        nth += 1;
    }
    false
}

/// The mana abilities `p` may activate now (CR 605.3a), as priority actions.
pub fn mana_ability_actions(g: &Game, p: PlayerId) -> Vec<Action> {
    let mut out = Vec::new();
    for (i, o) in g.objects.iter().enumerate() {
        let id = mtg_engine::ObjectId(i as u32);
        if o.zone == Zone::Nowhere || !g.is_live(id) {
            continue;
        }
        for a in &o.chars.abilities {
            let AbilityKind::Activated(act) = &a.kind else {
                continue;
            };
            if act.is_mana_ability && g.can_activate(p, id, a, act) {
                out.push(Action::Activate {
                    source: id,
                    ability: a.uid,
                });
            }
        }
    }
    out
}

/// What [`priority_options`] includes besides the engine's list.
#[derive(Clone, Debug)]
pub struct PriorityOptions {
    /// Drop listed actions that can't be completed (see [`can_take`]).
    pub verify: bool,
    /// Offer activating mana abilities.
    pub mana_abilities: bool,
    /// Offer conceding.
    pub concede: bool,
}

impl Default for PriorityOptions {
    fn default() -> Self {
        PriorityOptions {
            verify: true,
            mana_abilities: true,
            concede: true,
        }
    }
}

/// The priority actions to offer `p`, given the engine's list `listed` (from
/// `Decision::Priority`): pass first, then the listed actions that can be completed, then
/// mana abilities, then conceding.
pub fn priority_options(
    g: &Game,
    p: PlayerId,
    listed: &[Action],
    opts: &PriorityOptions,
) -> Vec<Action> {
    let mut out = vec![Action::Pass];
    for a in listed {
        if matches!(a, Action::Pass | Action::Concede) || out.contains(a) {
            continue;
        }
        if !opts.verify || can_take(g, p, a) {
            out.push(a.clone());
        }
    }
    if opts.mana_abilities {
        for a in mana_ability_actions(g, p) {
            if !out.contains(&a) && (!opts.verify || can_take(g, p, &a)) {
                out.push(a);
            }
        }
    }
    if opts.concede {
        out.push(Action::Concede);
    }
    out
}
