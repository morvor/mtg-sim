//! The loop that runs each time a player would receive priority (CR 117.5, 704.3, 603.3b):
//! state-based actions are performed as single events, repeated until none are performed;
//! then waiting triggered abilities are put on the stack in APNAP order; and the whole
//! repeats until no state-based actions are performed and no abilities are waiting.

use crate::leave::priority_holder;
use crate::model::*;
use crate::policy::{DecisionRecord, Policy};
use crate::sba;
use crate::triggers::{self, Placement};
use serde::{Deserialize, Serialize};

/// One entry of the loop's log, in order.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LogEntry {
    /// One check of state-based actions that performed something (CR 704.3): every event
    /// performed simultaneously, then (if players left the game) what leaving performed.
    Check {
        number: usize,
        performed: Vec<Performed>,
    },
    /// Triggered abilities that triggered (from input events, from what a check performed,
    /// or state triggers), in the order listed.
    Triggered { triggers: Vec<PendingTrigger> },
    /// One player putting abilities on the stack (CR 603.3b).
    PutOnStack { placement: Placement },
    /// Abilities not put on the stack (CR 800.4d).
    NotPut { performed: Vec<Performed> },
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct SettleResult {
    pub log: Vec<LogEntry>,
    pub decisions: Vec<DecisionRecord>,
    /// The player who receives priority; `None` if the game is over, or in a cleanup step
    /// where the first check performed nothing and no abilities were waiting (CR 704.3,
    /// 514.3a).
    pub priority: Option<PlayerId>,
    /// In a cleanup step: whether players get priority and another cleanup step follows
    /// (CR 514.3a).
    pub cleanup_repeats: bool,
    pub game_over: Option<GameOutcome>,
    /// Number of state-based-action checks made (including the final empty one).
    pub checks: usize,
    /// Set if the loop didn't finish within the iteration limit (CR 104.4b loops aren't
    /// modeled).
    pub error: Option<String>,
}

pub const MAX_ITERATIONS: usize = 10_000;

/// Run the loop on `state` until a player would receive priority (or the game ends).
pub fn settle(state: &mut State, policy: &mut dyn Policy) -> SettleResult {
    let mut res = SettleResult::default();
    let mut anything = !state.pending_triggers.is_empty();

    // Events that happened before the loop: check the model's triggered abilities.
    let input = std::mem::take(&mut state.events);
    if !input.is_empty() {
        let lookback = lookback_for_input(state, &input);
        let t = triggers::detect(&lookback, state, &input);
        let t = triggers::once_each_turn(&lookback, state, t);
        if !t.is_empty() {
            anything = true;
            state.pending_triggers.extend(t.iter().cloned());
            res.log.push(LogEntry::Triggered { triggers: t });
        }
    }
    // The state the loop starts from is a game state too: state triggers whose condition
    // holds in it have triggered (CR 603.8), even if the first check changes that state
    // (a loss replaced by Lich's Mirror setting the life total, control reverting when a
    // player leaves the game).
    let st = detect_state(state);
    if !st.is_empty() {
        anything = true;
        state.pending_triggers.extend(st.iter().cloned());
        res.log.push(LogEntry::Triggered { triggers: st });
    }

    for _ in 0..MAX_ITERATIONS {
        let batches = sba::check(state, policy, &mut res.decisions);
        res.checks += 1;
        let performed_any = !batches.is_empty();
        if performed_any {
            anything = true;
            let mut all = Vec::new();
            let mut new_triggers = Vec::new();
            for b in &batches {
                let events: Vec<Event> = b.performed.iter().map(|p| p.event.clone()).collect();
                let t = triggers::detect(&b.lookback, state, &events);
                new_triggers.extend(triggers::once_each_turn(&b.lookback, state, t));
                all.extend(b.performed.iter().cloned());
            }
            res.log.push(LogEntry::Check {
                number: res.checks,
                performed: all,
            });
            if !new_triggers.is_empty() {
                state.pending_triggers.extend(new_triggers.iter().cloned());
                res.log.push(LogEntry::Triggered {
                    triggers: new_triggers,
                });
            }
        }
        if state.game_over.is_some() {
            res.game_over = state.game_over.clone();
            return res;
        }
        let st = detect_state(state);
        if !st.is_empty() {
            anything = true;
            state.pending_triggers.extend(st.iter().cloned());
            res.log.push(LogEntry::Triggered { triggers: st });
        }
        if performed_any {
            continue;
        }
        if state.pending_triggers.is_empty() {
            res.priority = if state.cleanup_step && !anything {
                None
            } else {
                priority_holder(state)
            };
            res.cleanup_repeats = state.cleanup_step && anything;
            return res;
        }
        let (placements, dropped) = triggers::put_on_stack(state, policy, &mut res.decisions);
        if !dropped.is_empty() {
            res.log.push(LogEntry::NotPut { performed: dropped });
        }
        for p in placements {
            res.log.push(LogEntry::PutOnStack { placement: p });
        }
    }
    res.error = Some(format!(
        "the loop didn't end within {MAX_ITERATIONS} iterations"
    ));
    res
}

/// State triggers (CR 603.8), with "only once each turn" applied.
fn detect_state(state: &mut State) -> Vec<PendingTrigger> {
    let st = triggers::detect_state(state);
    if st.is_empty() {
        return st;
    }
    let lookback = state.clone();
    triggers::once_each_turn(&lookback, state, st)
}

/// For input events: the current state, without the objects the events' zone changes made,
/// plus the last known information of objects the events say left the battlefield, as phased-in permanents (so their own leaves-the-
/// battlefield abilities and those of other objects that left at the same time see them).
fn lookback_for_input(state: &State, events: &[Event]) -> State {
    let mut lb = state.clone();
    // Objects the events created by moving something didn't exist before them (400.7): a
    // card put into a graveyard by the same event doesn't see it (reading 28).
    for e in events {
        if let Event::ZoneChange { new_id, .. } = e {
            lb.objects.retain(|o| o.id != *new_id);
        }
    }
    for e in events {
        let lki = match e {
            Event::ZoneChange {
                from: Zone::Battlefield,
                lki,
                ..
            } => lki,
            Event::LeftGameWithOwner { lki, .. } if lki.zone == Zone::Battlefield => lki,
            _ => continue,
        };
        lb.objects.retain(|o| o.id != lki.id);
        lb.objects.push((**lki).clone());
    }
    lb
}

/// One state-based-action check only (CR 704.3), without the loop: returns the events
/// performed together (and what players leaving the game performed) and the triggered
/// abilities they triggered, which are added to the state's waiting abilities.
pub fn check_once(state: &mut State, policy: &mut dyn Policy) -> SettleResult {
    let mut res = SettleResult::default();
    let batches = sba::check(state, policy, &mut res.decisions);
    res.checks = 1;
    let mut all = Vec::new();
    let mut new_triggers = Vec::new();
    for b in &batches {
        let events: Vec<Event> = b.performed.iter().map(|p| p.event.clone()).collect();
        let t = triggers::detect(&b.lookback, state, &events);
        new_triggers.extend(triggers::once_each_turn(&b.lookback, state, t));
        all.extend(b.performed.iter().cloned());
    }
    if !all.is_empty() {
        res.log.push(LogEntry::Check {
            number: 1,
            performed: all,
        });
    }
    if !new_triggers.is_empty() {
        state.pending_triggers.extend(new_triggers.iter().cloned());
        res.log.push(LogEntry::Triggered {
            triggers: new_triggers,
        });
    }
    res.game_over = state.game_over.clone();
    res
}
