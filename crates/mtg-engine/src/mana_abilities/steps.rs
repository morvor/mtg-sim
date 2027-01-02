//! How long payments are looked for where many are planned to choose among
//! ([`super::payments::each_payment`], [`super::price::at_the_least`]): each search for one has a
//! bound of its own ([`super::STEPS_FOR_LESS`]), and here is one for all of them.

use crate::game::Game;
use crate::types::PlayerId;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;

/// How many more symbols may be tried for the payments being planned, on whichever copy of the
/// game each of them is (`SpecialState::steps_left`).
#[derive(Clone, Debug, Default)]
pub struct StepsLeft(Arc<Left>);

#[derive(Debug, Default)]
struct Left {
    steps: AtomicUsize,
    /// A search was given up for lack of them.
    cut_short: AtomicBool,
}

/// How many permanents a player has where a search takes as many steps as is said; with more,
/// each step takes longer, as does each search beside its steps, and there are fewer.
const USUAL_BOARD: usize = 20;

impl StepsLeft {
    /// `n` of them, or fewer if `p` has many permanents.
    pub(super) fn new(g: &Game, p: PlayerId, n: usize) -> StepsLeft {
        let permanents = g.permanents().filter(|o| o.controller == p).count();
        let of_usual = |n: usize| n * USUAL_BOARD / permanents.max(USUAL_BOARD);
        StepsLeft::of(of_usual(of_usual(n)))
    }

    fn of(n: usize) -> StepsLeft {
        let steps = AtomicUsize::new(n);
        let cut_short = AtomicBool::default();
        StepsLeft(Arc::new(Left { steps, cut_short }))
    }

    /// At most `n` of them, for one search among several.
    pub(super) fn some(&self, n: usize) -> StepsLeft {
        StepsLeft::of(n.min(self.left()))
    }

    pub(super) fn left(&self) -> usize {
        self.0.steps.load(Relaxed)
    }

    /// `n` were taken by a search, given up for lack of more (`cut_short`) or not.
    pub(super) fn take(&self, n: usize, cut_short: bool) {
        self.0.steps.store(self.left().saturating_sub(n), Relaxed);
        self.0.cut_short.fetch_or(cut_short, Relaxed);
    }

    /// Whether a search was given up since this was last asked.
    pub(super) fn was_cut_short(&self) -> bool {
        self.0.cut_short.swap(false, Relaxed)
    }
}
