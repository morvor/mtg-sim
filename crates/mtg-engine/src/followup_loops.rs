//! Loops of the instructions prevention and replacement effects leave for after an event
//! (CR 615.5), all inside one resolution or one damage event.
//!
//! "If damage is prevented this way, ~ deals that much damage to ...": the rest of the
//! prevention effect takes place immediately, as an event of its own, which another
//! prevention effect can prevent and answer in the same way (two Comeuppances, one on each
//! side; two Channel Harms targeting each other's creatures). No player receives priority
//! meanwhile, so neither [`Game::check_mandatory_loop`] nor the settle loop's limit sees
//! such a loop. Each instruction performed while another of them is being performed is
//! recorded here ([`FollowupLoop`]) with the game state it began in and the choices to go on
//! the players made; when the same instruction begins in the same state again:
//!
//! * if no player chose to go on ("you may have ~ deal that much damage"), the loop is one
//!   of mandatory actions and the game is a draw (CR 104.4b, 733.4; with the limited range
//!   of influence option, for the players involved and those in their ranges, 104.4f);
//! * otherwise the active player, or the first player in turn order who chose to go on, must
//!   choose differently (CR 733.3): the answer to that player's next "you may" is no.
//!
//! See register `prevention-followup-loops`.

use crate::ability::Effect;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;
use std::collections::BTreeSet;
use std::hash::{Hash, Hasher};

/// How often the same instruction begins in the same game state before it's a loop. Unlike
/// the states `game_end` compares, this one holds everything the next round depends on
/// (what the instruction knows, the shields left, the random numbers to come), so the
/// second time is enough; and each round is a deeper call, so the stack is short.
const REPEATS: usize = 2;

/// Nested instructions before repeated states are looked for: most chains end on their own
/// before this.
const MIN_LEN: usize = 2;

/// One instruction being performed.
#[derive(Clone, Debug)]
struct Performed {
    /// The instruction and the game state it began in, once the chain is long enough.
    state: Option<u64>,
    /// Whose instruction it is.
    controller: PlayerId,
    /// The players who answered yes to a "you may" while performing it (not counting the
    /// instructions performed during it).
    chose: BTreeSet<PlayerId>,
}

/// The instructions being performed, each one caused by performing the one before.
#[derive(Clone, Debug, Default)]
pub struct FollowupLoop {
    chain: Vec<Performed>,
    /// The player who must choose not to go on (CR 733.3).
    breaker: Option<PlayerId>,
}

/// Performs `e`, an instruction a replacement or prevention effect left for after the event
/// it modified, unless a loop ends the game first.
pub(crate) fn perform(g: &mut Game, e: &Effect, ctx: &mut Ctx) {
    let outer = g.end.followups.chain.len();
    if !begin(g, e, ctx) {
        return;
    }
    g.exec(e, ctx);
    g.end.followups.chain.truncate(outer);
    if g.end.followups.chain.is_empty() {
        g.end.followups.breaker = None;
    }
}

/// Records that `e` begins. False if it's the start of another round of a loop that ended
/// the game (for its controller, at least): then it isn't performed.
fn begin(g: &mut Game, e: &Effect, ctx: &Ctx) -> bool {
    if g.is_over() {
        return false;
    }
    let state = (g.end.followups.chain.len() >= MIN_LEN).then(|| state_of(g, e, ctx));
    let chain = &g.end.followups.chain;
    let seen: Vec<usize> = (0..chain.len())
        .filter(|i| state.is_some() && chain[*i].state == state)
        .collect();
    if seen.len() + 1 >= REPEATS {
        let round = &chain[seen[seen.len() - 1]..];
        let chose: BTreeSet<PlayerId> = round.iter().flat_map(|p| p.chose.clone()).collect();
        let involved: BTreeSet<PlayerId> = round.iter().map(|p| p.controller).collect();
        // CR 733.3: the active player, or the first player in turn order involved.
        match g.apnap().into_iter().find(|p| chose.contains(p)) {
            Some(p) => g.end.followups.breaker = Some(p),
            None => {
                g.loop_is_a_draw(involved);
                return false;
            }
        }
    }
    g.end.followups.chain.push(Performed {
        state,
        controller: ctx.controller,
        chose: BTreeSet::new(),
    });
    true
}

/// The game state, with what the state at priority doesn't tell apart: the instruction and
/// what it knows (the damage prevented, its source), what's left of the replacement and
/// prevention effects (a shield that shrinks each time around ends the chain on its own),
/// and the random numbers used (a round that flips a coin may end differently).
fn state_of(g: &mut Game, e: &Effect, ctx: &Ctx) -> u64 {
    if g.dirty {
        g.recompute();
    }
    let mut h = std::collections::hash_map::DefaultHasher::new();
    g.loop_fingerprint().hash(&mut h);
    g.rng.get_word_pos().hash(&mut h);
    crate::ability::without_ability_uids(|| {
        format!("{e:?}|{ctx:?}|{:?}", g.replacements).hash(&mut h);
    });
    h.finish()
}

/// Whether `p` may not choose to go on with the loop (CR 733.3): their "you may" is answered
/// no without asking.
pub(crate) fn must_stop(g: &mut Game, p: PlayerId) -> bool {
    let stop = g.end.followups.breaker == Some(p);
    if stop {
        g.end.followups.breaker = None;
        g.log(|_| format!("{p} must choose differently to end a loop"));
    }
    stop
}

/// `p` answered yes to a "you may".
pub(crate) fn chose_to(g: &mut Game, p: PlayerId) {
    if let Some(last) = g.end.followups.chain.last_mut() {
        last.chose.insert(p);
    }
}
