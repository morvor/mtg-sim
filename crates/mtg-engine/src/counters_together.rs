//! Counters of one kind that several players put on one permanent or player at the same time
//! (CR 122.6, 122.6a): wither or infect damage dealt at once by sources of different players
//! (CR 120.3b, 120.3d), counters each player puts on what they chose (Eye of Doom), and a
//! creature entering with counters of its controller's and of the opponent who paid its
//! tribute (CR 702.104a; `entering_counters.rs`).
//!
//! They're one event with a part for each player ([`ReplEvent::AddCountersTogether`], and
//! `shares` of [`Event::CountersAdded`]; register
//! `damage-counters-put-by-different-players-one-event`):
//!
//! - a replacement effect applies to the event once (CR 614.5), to the parts it applies to:
//!   one that asks who puts the counters (Vorinclex, Monstrous Raider) to those players';
//! - one that multiplies the number, or takes a share of it, changes each of those parts; one
//!   that adds or takes away a fixed number does so once: the player affected (CR 616.1)
//!   chooses which player's part (`entering-counter-addition-goes-to-the-controllers-part`);
//! - the counters of the parts it applied to are now put by an effect, that replacement
//!   effect (CR 614.16, [`ReplEvent::counters_put_by_an_effect`]);
//! - an ability that triggers whenever counters are put triggers once for the event; one that
//!   asks who puts them, for each such player's part.

use crate::ability::*;
use crate::eval::Ctx;
use crate::event_causes::CounterPut;
use crate::events::{CounterOrigin, CounterShare, Event};
use crate::game::Game;
use crate::replacement::{event_amount, Candidate, ReplEvent, ReplKey};
use crate::types::*;

/// How the question which player's part a change is made to begins.
pub const CHOOSE_PART: &str = "Choose the player whose counters";

/// How an effect changes the number of counters of one kind in one event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Change {
    /// Each part on its own: "twice that many", "half that many, rounded down".
    EachPart,
    /// "That many plus N", once.
    Plus(u32),
    /// "That many minus N", once.
    Minus(u32),
    /// "Instead you get one poison counter": that many in all.
    Become(u32),
}

impl Change {
    /// Whether it matters which of `parts` (at least two) gets or gives up the counters.
    fn needs_a_choice(self, parts: &[u32]) -> bool {
        let total: u32 = parts.iter().fold(0, |a, n| a.saturating_add(*n));
        match self {
            Change::EachPart => false,
            Change::Plus(d) => d > 0,
            Change::Minus(d) => d > 0 && d < total,
            Change::Become(k) => k > 0 && k != total,
        }
    }

    /// The numbers of the parts as this changes them, made to the `chosen` one first: what's
    /// more than it has is taken from the others, and it's the last to lose any when only so
    /// many remain.
    pub(crate) fn apply(self, parts: &mut [u32], chosen: usize) {
        fn take(parts: &mut [u32], order: impl Iterator<Item = usize>, mut d: u32) {
            for i in order {
                let n = parts[i].min(d);
                parts[i] -= n;
                d -= n;
            }
        }
        let total: u32 = parts.iter().fold(0, |a, n| a.saturating_add(*n));
        let len = parts.len();
        match self {
            Change::EachPart => {}
            Change::Plus(d) => parts[chosen] = parts[chosen].saturating_add(d),
            Change::Minus(d) => {
                let others = (0..len).filter(|i| *i != chosen);
                take(parts, std::iter::once(chosen).chain(others), d);
            }
            Change::Become(k) if k >= total => {
                parts[chosen] = parts[chosen].saturating_add(k - total)
            }
            Change::Become(k) => {
                let others = (0..len).filter(|i| *i != chosen);
                take(
                    parts,
                    others.chain(std::iter::once(chosen)),
                    total.saturating_sub(k),
                );
            }
        }
    }
}

/// An effect's own change to the event, without what follows it ("..., and you can't get
/// additional poison counters this turn").
pub(crate) fn own_change(action: &ReplacementAction) -> &ReplacementAction {
    match action {
        ReplacementAction::Then(inner, _) => own_change(inner),
        a => a,
    }
}

impl ReplEvent {
    /// Counters whose number a replacement effect changed are put by an effect, that one, even
    /// if the original event wasn't one (they were put as a cost, or as the result of damage):
    /// "if an effect would put one or more counters" applies to them from then on (CR 614.16;
    /// register `counters-a-replacement-effect-changed-are-put-by-an-effect`).
    pub(crate) fn counters_put_by_an_effect(mut self) -> ReplEvent {
        if let ReplEvent::AddCounters { origin, .. } = &mut self {
            *origin = CounterOrigin::Effect;
        }
        self
    }

    /// `put`, the counters of one kind that are put on `target` at the same time, as one
    /// event with a part for each player putting some (the first of that player's standing
    /// for them); `None` if there are none.
    pub(crate) fn counters(
        target: Entity,
        kind: CounterKind,
        put: Vec<(CounterPut, u32)>,
    ) -> Option<ReplEvent> {
        let mut parts: Vec<(CounterPut, u32)> = Vec::with_capacity(put.len());
        for (how, n) in put.into_iter().filter(|(_, n)| *n > 0) {
            match parts.iter_mut().find(|p| p.0.by == how.by) {
                Some(p) => p.1 = p.1.saturating_add(n),
                None => parts.push((how, n)),
            }
        }
        if parts.len() > 1 {
            return Some(ReplEvent::AddCountersTogether {
                target,
                kind,
                parts,
            });
        }
        let (how, n) = parts.pop()?;
        Some(ReplEvent::AddCounters {
            target,
            kind,
            n,
            source: how.source,
            by: how.by,
            origin: how.origin,
        })
    }

    /// The parts of an event of putting counters: what each player puts.
    pub(crate) fn counter_parts(&self) -> Vec<(CounterPut, u32)> {
        match self {
            ReplEvent::AddCounters {
                n,
                source,
                by,
                origin,
                ..
            } => vec![(
                CounterPut {
                    source: *source,
                    by: *by,
                    origin: *origin,
                },
                *n,
            )],
            ReplEvent::AddCountersTogether { parts, .. } => parts.clone(),
            _ => vec![],
        }
    }

    /// An event with parts of different players as an event for each of them; another one as
    /// it is.
    pub(crate) fn apart(&self) -> Vec<ReplEvent> {
        match self {
            ReplEvent::AddCountersTogether {
                target,
                kind,
                parts,
            } => parts
                .iter()
                .filter_map(|p| ReplEvent::counters(*target, kind.clone(), vec![*p]))
                .collect(),
            ev => vec![ev.clone()],
        }
    }
}

impl Event {
    /// Who put the counters of [`Event::CountersAdded`], and how many each.
    pub fn counters_put(&self) -> Vec<CounterShare> {
        match self {
            Event::CountersAdded {
                n,
                by,
                origin,
                shares,
                ..
            } => match shares.is_empty() {
                true => vec![CounterShare {
                    by: *by,
                    origin: *origin,
                    n: *n,
                }],
                false => shares.clone(),
            },
            _ => vec![],
        }
    }

    /// The event of `parts` having been put.
    pub(crate) fn counters_added(
        target: Entity,
        kind: CounterKind,
        parts: &[(CounterPut, u32)],
        as_put: Option<std::sync::Arc<crate::event_causes::AsPut>>,
    ) -> Event {
        let one = match parts {
            [(how, _)] => *how,
            _ => CounterPut {
                source: None,
                by: None,
                origin: parts.first().map_or_else(Default::default, |p| p.0.origin),
            },
        };
        let share = |(how, n): &(CounterPut, u32)| CounterShare {
            by: how.by,
            origin: how.origin,
            n: *n,
        };
        Event::CountersAdded {
            target,
            kind,
            n: parts.iter().fold(0, |a, p| a.saturating_add(p.1)),
            by: one.by,
            origin: one.origin,
            shares: match parts.len() {
                0 | 1 => vec![],
                _ => parts.iter().map(share).collect(),
            },
            as_put,
        }
    }
}

impl Game {
    /// How `action` changes the number of counters of one event, `whole` (all the parts it
    /// applies to together); `None` if it does something else to it.
    pub(crate) fn change_to_counters(
        &self,
        action: &ReplacementAction,
        ctx: &Ctx,
        whole: &ReplEvent,
    ) -> Option<Change> {
        let of_the_event =
            |v: &Value| serde_json::to_string(v).is_ok_and(|j| j.contains("\"EventAmount\""));
        let mut c = ctx.clone();
        c.event = Some(crate::replacement::event_info_of(whole));
        let number = |v: &Value| self.eval_value(v, &c).max(0) as u32;
        Some(match own_change(action) {
            ReplacementAction::Multiply(_) => Change::EachPart,
            ReplacementAction::Subtract(Value::Diff(a, b))
                if matches!(a.as_ref(), Value::EventAmount) && !of_the_event(b) =>
            {
                Change::Become(number(b))
            }
            ReplacementAction::Add(v) | ReplacementAction::Subtract(v) if of_the_event(v) => {
                Change::EachPart
            }
            ReplacementAction::Add(v) => Change::Plus(number(v)),
            ReplacementAction::Subtract(v) => Change::Minus(number(v)),
            _ => return None,
        })
    }

    /// Which of the parts (who puts them, how many) of the counters put on `target` `change`
    /// is made to: `chooser`, the player affected, chooses (CR 616.1).
    pub(crate) fn choose_counters_part(
        &mut self,
        chooser: PlayerId,
        source: Option<ObjectId>,
        (target, kind): (Entity, &CounterKind),
        change: Change,
        parts: &[(PlayerId, u32)],
    ) -> usize {
        let numbers: Vec<u32> = parts.iter().map(|p| p.1).collect();
        if parts.len() < 2 || !change.needs_a_choice(&numbers) {
            return 0;
        }
        let what = match change {
            Change::Plus(1) => "are one more".to_string(),
            Change::Plus(d) => format!("are {d} more"),
            Change::Minus(1) => "are one fewer".to_string(),
            Change::Minus(d) => format!("are {d} fewer"),
            Change::Become(k) => format!("are the {k} put"),
            Change::EachPart => String::new(),
        };
        let name = |e: Entity| crate::prompts::entity(self, chooser, e);
        let from = |p: &(PlayerId, u32)| format!("{} from {}", p.1, name(Entity::Player(p.0)));
        let from: Vec<String> = parts.iter().map(from).collect();
        let prompt = format!(
            "{CHOOSE_PART} ({kind}) on {} {what}: {}",
            name(target),
            from.join(", ")
        );
        let players = parts.iter().map(|p| Entity::Player(p.0)).collect();
        self.ask_entities(chooser, source, &prompt, players, 1, 1)
            .first()
            .and_then(|e| e.player())
            .and_then(|p| parts.iter().position(|x| x.0 == p))
            .unwrap_or(0)
    }

    /// Applies `c` to counters several players put at once: to the parts it applies to, once
    /// (CR 614.5).
    pub(crate) fn modify_counters_together(
        &mut self,
        c: &Candidate,
        ev: ReplEvent,
        applied: &[ReplKey],
    ) -> Vec<ReplEvent> {
        let ReplEvent::AddCountersTogether {
            target,
            kind,
            parts,
        } = &ev
        else {
            return self.apply_replacement(c, ev, applied);
        };
        let one = |p: (CounterPut, u32)| ReplEvent::counters(*target, kind.clone(), vec![p]);
        let (mut theirs, rest): (Vec<_>, Vec<_>) = parts
            .iter()
            .copied()
            .partition(|p| one(*p).is_some_and(|e| self.still_modifies(c, &e)));
        let total = theirs.iter().fold(0u32, |a, p| a.saturating_add(p.1));
        let Some(whole) = theirs.first().and_then(|p| one((p.0, total))) else {
            return vec![ev];
        };
        let mut ctx = Ctx::new(c.source, c.controller);
        ctx.link = c.link;
        let change = self.change_to_counters(&c.def.action, &ctx, &whole);
        // What follows the modified event, and a limited use, is for the event as a whole.
        let instead = self.apply_replacement(c, whole, applied);
        let put = |parts: Vec<(CounterPut, u32)>| ReplEvent::counters(*target, kind.clone(), parts);
        let Some(change) = change else {
            return put(rest).into_iter().chain(instead).collect();
        };
        if change == Change::EachPart {
            for p in theirs.iter_mut() {
                let n = one(*p)
                    .and_then(|e| self.modified_amount(own_change(&c.def.action), &ctx, e))
                    .and_then(|e| event_amount(&e));
                p.1 = n.unwrap_or(p.1);
            }
        } else {
            let chooser = self.affected_player(&ev);
            let who: Vec<(PlayerId, u32)> = theirs
                .iter()
                .map(|p| (p.0.by.unwrap_or(chooser), p.1))
                .collect();
            let on = (*target, kind);
            let chosen = self.choose_counters_part(chooser, c.source, on, change, &who);
            let mut numbers: Vec<u32> = theirs.iter().map(|p| p.1).collect();
            change.apply(&mut numbers, chosen);
            for (p, n) in theirs.iter_mut().zip(numbers) {
                p.1 = n;
            }
        }
        // In the order they were in. (What the effect applied to is put by an effect now.)
        let after = parts.iter().map(|p| {
            let changed = theirs.iter().find(|q| q.0 == p.0);
            changed.map_or(*p, |(how, n)| {
                let origin = CounterOrigin::Effect;
                (CounterPut { origin, ..*how }, *n)
            })
        });
        put(after.collect()).into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::Change;

    #[test]
    fn a_fixed_change_is_made_once() {
        let after = |c: Change, mut parts: Vec<u32>, chosen| {
            c.apply(&mut parts, chosen);
            parts
        };
        assert_eq!(after(Change::Plus(1), vec![2, 3], 1), [2, 4]);
        assert_eq!(after(Change::Minus(1), vec![2, 3], 0), [1, 3]);
        assert_eq!(after(Change::Minus(3), vec![2, 3, 1], 0), [0, 2, 1]);
        assert_eq!(after(Change::Become(1), vec![2, 3, 1], 1), [0, 1, 0]);
        assert_eq!(after(Change::Become(4), vec![2, 1], 0), [3, 1]);
    }
}
