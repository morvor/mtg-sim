//! When triggered abilities trigger (CR 603.2, 603.10, 608.2c).
//!
//! An ability triggers as soon as its trigger event occurs (CR 603.2), and whether an
//! event matches, and what the objects involved look like, is determined from the game
//! immediately after the event (CR 603.10; leaves-the-battlefield and the other
//! exceptions look back to immediately before it). A resolving spell or ability performs
//! its instructions one after another (CR 608.2c), so the events of one instruction are
//! checked for triggers before the next instruction happens: "Create a 1/1 token. Put
//! three +1/+1 counters on it." makes the token enter as a 1/1, and "whenever a creature
//! with power 4 or greater enters" doesn't trigger.
//!
//! Events are queued in [`Game::events`] and checked by [`Game::flush_events`]. The
//! effect interpreter calls [`Game::action_boundary`] before each instruction (and the
//! stack calls it once a spell's or ability's instructions are done), which checks the
//! events queued so far — unless an action is still in progress: an atomic effect
//! (destroying, creating tokens, moving objects, ...), a zone move, or the application of
//! replacement effects. Their nested instructions ("as this enters, choose ...", the
//! "instead" part of a replacement effect) are part of that action: checking in the
//! middle would show triggers a half-done action, and a check splits the "one or more"
//! batch (CR 603.2c) at that point.
//!
//! Every instruction, nested ones included, ends the current batch of simultaneous events
//! ([`Game::end_event_batch`]) unless the code performing one event holds it together
//! ([`Game::batch_hold`]): what an effect has happen instead of one of several simultaneous
//! events ("instead exile it and create a 2/2 black Zombie creature token", as all
//! creatures are destroyed) is part of that event (CR 614.6), so it's carried out in the
//! batch of the others (`Game::do_instead`, [`Game::do_waiting_instead`]).
//!
//! State triggers trigger "as soon as the game state matches the condition" (CR 603.8), so
//! they're looked for at the same moments, in the state the action made, even if the next one
//! changes it ([`Game::momentary_state`]).
//!
//! An atomic action that itself consists of steps the rules perform one after another
//! (amass: create an Army, then put counters on it, CR 701.47a; connive: draw, then discard,
//! CR 701.50a) calls [`Game::sequential_step`] between them. Conversely, code that performs several
//! instructions as one simultaneous event (each player doing something at the same time)
//! runs them inside [`Game::atomically`], so that no trigger check happens between them.

use crate::ability::{vars, Effect, KeywordAction};
use crate::game::Game;

/// Bookkeeping for when trigger events are checked.
#[derive(Debug, Default)]
pub struct TriggerTiming {
    /// Actions in progress whose events must be checked together: atomic effects, zone
    /// moves, replacement effects being applied.
    pub(crate) atomic: u32,
    /// Set while [`Game::flush_events`] runs: events emitted while triggers are being
    /// detected (by a triggered mana ability resolving right away, CR 605.4a) are checked
    /// once this check is done instead of in the middle of it.
    pub(crate) flushing: bool,
    /// Set while triggers are detected for an event if nothing has happened since they were for
    /// the event before it: every object is as it was (thousands of tokens entering at once are
    /// as many events).
    pub(crate) same_board: bool,
}

impl Clone for TriggerTiming {
    /// A copy of the game made while triggers are being detected (a sandbox copy made when
    /// a player is asked a decision then) checks its own events: it isn't in the middle of
    /// that check. The actions in progress are kept: a copy restored as a snapshot
    /// continues them.
    fn clone(&self) -> Self {
        TriggerTiming {
            atomic: self.atomic,
            flushing: false,
            same_board: false,
        }
    }
}

/// Whether an effect only sequences, chooses between, or repeats other instructions
/// (CR 608.2c) rather than performing an action itself: the instructions inside it are
/// separate actions, each checked for triggers when it's done.
pub fn is_sequencing(e: &Effect) -> bool {
    match e {
        Effect::Seq(v) => return !happens_together(v),
        // A villainous choice is between instructions, all of them performed for one player
        // before the next faces it (CR 701.55a, 701.55d): the token one player chose to give
        // entered while the next still had the creature they sacrifice.
        Effect::KeywordActionEx(s) => return s.action == KeywordAction::VillainousChoice,
        Effect::Procedure(p) => return p.is_sequence(),
        _ => {}
    }
    matches!(
        e,
        Effect::Noop
            | Effect::If { .. }
            | Effect::May { .. }
            | Effect::PayOptional { .. }
            | Effect::PayAnyNumberOfTimes { .. }
            | Effect::ForEach { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::InTurnOrder { .. }
            | Effect::ChooseForEachPlayer { .. }
            | Effect::AsPlayer { .. }
            | Effect::Repeat { .. }
            | Effect::RepeatProcess { .. }
            | Effect::RepeatThisProcess
            | Effect::ChooseOne { .. }
            | Effect::Store { .. }
            | Effect::StoreValue { .. }
            | Effect::Note { .. }
            | Effect::SetX { .. }
            | Effect::SelfReplace { .. }
            // A roll and its results table (CR 706.3a, 706.3b): the roll is done before the
            // row's instructions, each an instruction of its own ("Return those cards to
            // the battlefield ..., then exile them again": the returned creatures' enters
            // abilities trigger, Lae'zel's Acrobatics' rulings).
            | Effect::RollDice(_)
            // A coin flip and what winning, losing, heads or tails does (CR 705.2): the flip is
            // done before those instructions ("Flip a coin. If you win the flip, destroy all
            // creatures with power 2 or less.": a creature with "whenever a player wins a coin
            // flip" was still there when the flip was won).
            | Effect::FlipCoins(_)
    )
}

/// Whether a sequence is "create a [token] and a [token]": one instruction that the
/// compiler splits into one creation per kind. The tokens enter at the same time, as one
/// event (CR 603.2c, 608.2c): one batch, checked for triggers once they've all entered.
pub fn creates_tokens_together(v: &[Effect]) -> bool {
    v.len() > 1
        && v.iter().all(|e| {
            matches!(
                e,
                Effect::CreateToken { .. }
                    | Effect::CreateTokenWithPT { .. }
                    | Effect::CreateTokenCopy { .. }
                    | Effect::CreateTokenAttached { .. }
            )
        })
}

/// Whether a sequence is "~ deals 3 damage to target player and 3 damage to target
/// creature": one instruction (one "deals") that the compiler splits into one damage
/// effect per recipient. The source deals all that damage at the same time, as one event
/// (CR 603.2c, 608.2c): a "whenever [a source] deals damage" ability triggers once. What the
/// compiler records for the sentence's later parts ("... and 5 minus X damage to that
/// creature's controller, where X is the chosen number", Liquid Fire) doesn't split it,
/// unless the record is about the damage itself, which has to be dealt first.
pub fn deals_damage_together(v: &[Effect]) -> bool {
    let records = |e: &Effect| {
        matches!(
            e,
            Effect::Store { .. } | Effect::StoreValue { .. } | Effect::SetX { .. }
        )
    };
    let deals = |e: &&Effect| matches!(e, Effect::DealDamage { .. });
    if v.iter().filter(deals).count() < 2 || !v.iter().all(|e| deals(&e) || records(e)) {
        return false;
    }
    // `Sel` has no equality; its debug form identifies it.
    let mut sources = v.iter().filter_map(|e| match e {
        Effect::DealDamage { source, .. } => Some(format!("{source:?}")),
        _ => None,
    });
    let first = sources.next();
    sources.all(|s| Some(s) == first)
        && !v.iter().any(|e| match e {
            Effect::Store { sel, .. } => about_a_result(&format!("{sel:?}")),
            Effect::StoreValue { value, .. } | Effect::SetX { value } => {
                about_a_result(&format!("{value:?}"))
            }
            _ => false,
        })
}

/// Whether a sequence is "put a +1/+1 counter and a flying counter on target creature" or "put
/// a +1/+1 counter on that creature and a +1/+1 counter on ~": one instruction (one "put")
/// that the compiler splits into one effect for each kind of counter and each object. The
/// counters are put at the same time, as one event (CR 603.2c, 608.2c, 608.2f; interpretation
/// `counters-of-several-kinds-put-at-once`; `for_each_events::put_counters_together`): a
/// "whenever you put one or more counters" ability triggers once for each object, and one
/// about counters put "on one or more Heroes" once.
pub fn puts_counters_together(v: &[Effect]) -> bool {
    v.len() > 1 && v.iter().all(|e| matches!(e, Effect::AddCounters { .. }))
}

/// Whether what a sequence records (in debug form) can be the result of the damage dealt just
/// before it.
fn about_a_result(record: &str) -> bool {
    record.contains("Prev")
        || [vars::DAMAGED, vars::DAMAGED_PLAYERS, vars::EXCESS]
            .iter()
            .any(|v| record.contains(&format!("Var({v})")))
}

/// The instructions of several sentences (or spell abilities), in order. Separate
/// sentences are separate instructions (CR 608.2c): "~ deals 2 damage to any target. ~
/// deals 2 damage to you." deals damage twice, while one sentence's "~ deals 3 damage to A
/// and 3 damage to B" deals it once, as one event ([`deals_damage_together`]; Blaze
/// Commando's ruling counts "the number of times the word 'deals' appears"). Such a
/// sentence stays a sequence of its own, and sentences that each deal damage from the same
/// source are kept apart, so none is merged with its neighbours into one damage event. The
/// same goes for creating tokens and putting counters ([`happens_together`]).
pub fn join_instructions(effects: Vec<Effect>) -> Effect {
    if effects.len() < 2 {
        return Effect::seq(effects);
    }
    let mut out = Vec::new();
    for e in effects {
        match e {
            Effect::Seq(v) if happens_together(&v) => out.push(Effect::Seq(v)),
            e => match Effect::seq(vec![e]) {
                Effect::Seq(v) => out.extend(v),
                Effect::Noop => {}
                e => out.push(e),
            },
        }
    }
    if happens_together(&out) {
        out = out.into_iter().map(|e| Effect::Seq(vec![e])).collect();
    }
    let mut out = keep_apart(out);
    match out.len() {
        0 => Effect::Noop,
        1 => out.pop().expect("one element"),
        _ => Effect::Seq(out),
    }
}

/// One instruction (one "create", "put" or "deal") the compiler split into `parts`: one
/// sequence, also when a part is one ("put a +1/+1 counter and a lifelink counter on that
/// creature and a +1/+1 counter and a lifelink counter on ~", Arwen, Mortal Queen).
pub fn one_instruction(parts: Vec<Effect>) -> Effect {
    let flat: Vec<Effect> = parts
        .iter()
        .flat_map(|e| match e {
            Effect::Seq(v) => v.clone(),
            e => vec![e.clone()],
        })
        .collect();
    match happens_together(&flat) {
        true => Effect::Seq(flat),
        false => Effect::seq(parts),
    }
}

/// The elements of a sequence, with those kept in sequences of their own only so that they
/// aren't taken for one instruction ([`join_instructions`]) unwrapped where they wouldn't be.
pub fn keep_apart(v: Vec<Effect>) -> Vec<Effect> {
    let alone = |e: &Effect| matches!(e, Effect::Seq(i) if i.len() == 1);
    if !v.iter().any(alone) {
        return v;
    }
    let plain: Vec<Effect> = v
        .iter()
        .map(|e| match e {
            Effect::Seq(i) if i.len() == 1 => i[0].clone(),
            e => e.clone(),
        })
        .collect();
    match happens_together(&plain) {
        true => v,
        false => plain,
    }
}

/// An element of a sequence once `strip` has dropped what it only recorded: what's left of
/// one that was a sequence of its own stays apart ([`keep_apart`]).
pub fn stripped(e: Effect, strip: impl Fn(Effect) -> Effect) -> Effect {
    let own = matches!(e, Effect::Seq(_));
    match strip(e) {
        e @ (Effect::Seq(_) | Effect::Noop) => e,
        e if own => Effect::Seq(vec![e]),
        e => e,
    }
}

/// Whether an element of a sequence only remembers something for the instructions after it,
/// so it neither does nor fails to do anything.
pub fn is_bookkeeping(e: &Effect) -> bool {
    matches!(
        e,
        Effect::Noop
            | Effect::Store { .. }
            | Effect::StoreValue { .. }
            | Effect::Note { .. }
            | Effect::SetX { .. }
    )
}

/// Whether the elements of a sequence are one instruction, one simultaneous event (see
/// [`creates_tokens_together`], [`deals_damage_together`] and [`puts_counters_together`]).
pub fn happens_together(v: &[Effect]) -> bool {
    creates_tokens_together(v) || deals_damage_together(v) || puts_counters_together(v)
}

impl Game {
    /// An action is complete (CR 603.2, 608.2c): its events form their own batch for
    /// "one or more" triggers, and, unless a larger action is still in progress, they're
    /// checked for triggers now, with the game as it is right after them (CR 603.10). So is
    /// that game state itself (CR 603.8).
    pub fn action_boundary(&mut self) {
        let done = self.timing.atomic == 0;
        if done {
            self.state_after_action();
        }
        self.end_event_batch();
        if done {
            self.flush_events();
        }
    }

    /// Between the steps of an atomic action that the rules perform one after another
    /// (CR 701.47a: amass creates the Army token, then puts counters on it): the events of
    /// the steps so far are checked for triggers, and the game state they made for state
    /// triggers, if this action is the only one in progress.
    pub fn sequential_step(&mut self) {
        let done = self.timing.atomic <= 1;
        if done {
            self.state_after_action();
        }
        self.end_event_batch();
        if done {
            self.flush_events();
        }
    }

    /// The game state an action made is one that state triggers see (CR 603.8, "as soon as the
    /// game state matches the condition"), whatever the next action makes of it: between two
    /// modes of a spell, between a payment and "If you do", between a spell's last instruction
    /// and its being put into a graveyard (CR 608.2n).
    fn state_after_action(&mut self) {
        let changed = self.dirty || !self.events.is_empty();
        if changed && !self.timing.flushing {
            self.momentary_state();
        }
    }

    /// Between the cards of a process that moves cards one at a time ("exile cards from
    /// the top of your library until ...", cascade, discover): each card's move is an
    /// event of its own, so "whenever one or more cards are put into exile" triggers once
    /// per card (Laelia, the Blade Reforged's rulings, CR 603.2c), even though the whole
    /// process is one instruction (whose events otherwise form one batch).
    pub fn one_at_a_time_step(&mut self) {
        let hold = std::mem::replace(&mut self.batch_hold, 0);
        self.sequential_step();
        self.batch_hold = hold;
    }

    /// Runs `f` as one atomic action: no trigger check happens inside it (see the module
    /// documentation).
    pub fn atomically<R>(&mut self, f: impl FnOnce(&mut Game) -> R) -> R {
        // Restored rather than decremented: `f` may restore a snapshot of the game.
        let depth = self.timing.atomic;
        self.timing.atomic = depth + 1;
        let r = f(self);
        self.timing.atomic = depth;
        r
    }
}

#[cfg(test)]
mod tests {
    use super::TriggerTiming;

    /// A snapshot of the game taken in the middle of an atomic action (a spell cast while
    /// an effect resolves, rolled back when the cast turns out to be illegal) still counts
    /// the actions in progress once it's restored, so no trigger check happens in the
    /// middle of them; only the "being detected right now" flag is the original's own.
    #[test]
    fn a_copy_keeps_the_actions_in_progress_but_not_the_check_in_progress() {
        let t = TriggerTiming {
            atomic: 2,
            flushing: true,
            same_board: true,
        };
        let c = t.clone();
        assert_eq!(c.atomic, 2);
        assert!(!c.flushing && !c.same_board);
    }
}
