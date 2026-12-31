//! Sagas (CR 715). Chapter abilities are triggered abilities with the trigger
//! `TriggerCond::Custom("chapter:N")`, which trigger when lore counters are put on the
//! Saga bringing the count from below N to at least N (CR 715.2b, 715.2c).
//!
//! * A Saga enters with a lore counter (CR 715.3a); one with read ahead enters with the
//!   number of lore counters its controller chooses, and its chapter abilities trigger
//!   the turn it entered only for exactly that many counters (CR 715.3b, 702.155).
//! * Its controller puts a lore counter on it as their precombat main phase begins
//!   (CR 715.3c, `turn.rs`), and sacrifices it once it has as many lore counters as its
//!   final chapter number and no chapter ability of it is on the stack (CR 715.4,
//!   `sba.rs`).

use crate::ability::*;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::GameObject;
use crate::types::*;

pub fn chapter_numbers(o: &GameObject) -> Vec<u32> {
    let mut v = Vec::new();
    for a in &o.chars.abilities {
        if let AbilityKind::Triggered(t) = &a.kind {
            if let TriggerCond::Custom(name) = &t.trigger {
                if let Some(n) = name.strip_prefix("chapter:") {
                    for part in n.split(',') {
                        if let Ok(k) = part.trim().parse::<u32>() {
                            v.push(k);
                        }
                    }
                }
            }
        }
    }
    v
}

/// Whether the ability is a chapter ability (CR 715.2).
pub fn is_chapter(a: &Ability) -> bool {
    matches!(&a.kind, AbilityKind::Triggered(t)
        if matches!(&t.trigger, TriggerCond::Custom(name) if name.starts_with("chapter:")))
}

pub fn has_chapters(o: &GameObject) -> bool {
    !chapter_numbers(o).is_empty()
}

/// The final chapter number: the greatest value among its chapter abilities, `None` (0)
/// if it somehow has none (CR 715.2d).
pub fn final_chapter(o: &GameObject) -> Option<u32> {
    chapter_numbers(o).into_iter().max()
}

/// Whether `ability`, an ability of the Saga `saga` that triggered, is its final chapter
/// ability (CR 715.2e). "I, II, III—[Effect]" is three chapter abilities (CR 715.2c): it's
/// the one of the chapter that triggered it.
pub fn is_final_chapter_ability(g: &Game, saga: ObjectId, ability: ObjectId) -> bool {
    let Some(si) = g.obj(ability).stack.as_deref() else {
        return false;
    };
    let crate::object::StackKind::Triggered { ability: a, .. } = &si.kind else {
        return false;
    };
    let chapter = si.event.as_ref().map(|e| e.amount as u32);
    is_chapter(a) && chapter.is_some() && chapter == final_chapter(g.obj(saga))
}

/// Whether the Saga has read ahead (CR 702.155).
pub fn has_read_ahead(o: &GameObject) -> bool {
    o.chars.has_keyword(KeywordKind::ReadAhead)
}

/// The lore counters a permanent enters with ([`entering_lore`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnteringLore {
    /// A Saga without read ahead: one (CR 715.3a).
    One,
    /// One with read ahead: from one to its final chapter number, as the player who controls
    /// it chooses (CR 715.3b, 702.155b).
    ReadAhead { chooser: PlayerId, max: u32 },
}

impl EnteringLore {
    pub fn choose(self, g: &mut Game, id: ObjectId) -> u32 {
        match self {
            EnteringLore::One => 1,
            EnteringLore::ReadAhead { chooser, max } => g.ask_number(
                chooser,
                Some(id),
                "Read ahead: choose a number of lore counters",
                1,
                max as i64,
            ) as u32,
        }
    }
}

/// The lore counters the permanent `id` enters with, as it exists on the battlefield (or
/// would, CR 614.12): `None` for anything but a Saga.
pub fn entering_lore(g: &Game, id: ObjectId) -> Option<EnteringLore> {
    let o = g.obj(id);
    if !o.chars.has_subtype("Saga") || o.face_down {
        return None;
    }
    Some(if has_read_ahead(o) {
        EnteringLore::ReadAhead {
            chooser: o.controller,
            max: final_chapter(o).unwrap_or(0).max(1),
        }
    } else {
        EnteringLore::One
    })
}

/// CR 702.155a: a chapter ability of a Saga with read ahead can't trigger the turn the
/// Saga entered the battlefield unless it has exactly `lore` = N lore counters.
pub fn chapter_may_trigger(g: &Game, saga: ObjectId, n: u32, lore: u32) -> bool {
    let o = g.obj(saga);
    !(has_read_ahead(o) && o.entered_turn == g.turn.number) || lore == n
}
