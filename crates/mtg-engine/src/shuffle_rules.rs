//! CR 701.24 Shuffle.
//!
//! * Shuffling specific objects into a library shuffles it even if none of them are where
//!   they're expected to be (CR 701.24c), and shuffling a set of objects shuffles it even
//!   if the set is empty (CR 701.24d): [`shuffle_into`], for `Effect::ShuffleInto` and
//!   `Effect::ShuffleIntoLibrary`.
//! * A library of zero or one cards is still shuffled: shuffle triggers trigger
//!   (CR 701.24e); each of several simultaneous shuffles triggers them (CR 701.24f).
//! * An object put into a certain position of a library at the same time that library is
//!   shuffled ends up in that position of the shuffled library (CR 701.24g).

use crate::ability::LibraryPosition;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{EtbInfo, MoveEv, ReplEvent};
use crate::types::{ObjectId, PlayerId};

/// Shuffles objects into their owners' libraries (CR 701.24): they're put into those
/// libraries at the same time, then each of those libraries and each of `libraries` is
/// shuffled once — even if some or none of the objects could be put there, or there are
/// none (CR 701.24c, 701.24d). Returns the objects now in a library. Also whether any of
/// them was started on its way there (`Game::move_objects_started`, CR 118.12).
///
/// `by`: the player who shuffles them, when the instruction names one other than each
/// library's owner ("Shuffle Green Sun's Zenith into its owner's library" is performed by
/// its controller, CR 608.2c, even in an opponent's library: Green Sun's Zenith's ruling,
/// "That opponent then shuffles Green Sun's Zenith into your library. You won't shuffle any
/// library in this case."); `None` when each owner shuffles their own ("[player] shuffles
/// ... into their library").
pub fn shuffle_into(
    g: &mut Game,
    objs: &[ObjectId],
    mut libraries: Vec<PlayerId>,
    ctx: &Ctx,
    by: Option<PlayerId>,
) -> (Vec<ObjectId>, bool) {
    for o in objs {
        let owner = g.obj(*o).owner;
        if !libraries.contains(&owner) {
            libraries.push(owner);
        }
    }
    let moves: Vec<MoveEv> = objs
        .iter()
        .filter(|o| g.is_live(**o))
        .map(|o| MoveEv {
            obj: *o,
            to: Zone::Library(g.obj(*o).owner),
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(ctx.controller),
            etb: EtbInfo {
                then_shuffled: true,
                ..Default::default()
            },
            source: ctx.source,
        })
        .collect();
    let (moved, started) = g.move_objects_started(moves);
    for p in libraries {
        g.shuffle_library_by(p, by.unwrap_or(p));
    }
    let moved = moved
        .into_iter()
        .flatten()
        .filter(|o| matches!(g.obj(*o).zone, Zone::Library(_)))
        .collect();
    (moved, started.contains(&true))
}

/// CR 701.24g: of the (replaced) moves of a simultaneous zone change, those that put an
/// object into a position of a library that's shuffled at the same time are performed
/// after the shuffles, so the result is a shuffled library with the object in that
/// position. Those that shuffle an object into a library are performed after the moves that
/// take others out of it: a card put into a graveyard at the same time isn't shuffled, which
/// would make it a new object if it's revealed (CR 701.20d; Cavalier of Thorns with Darksteel
/// Colossus among the five cards). The order of the other moves is kept.
///
/// A library is shuffled by the moves that shuffle an object into it, and because of an
/// object an effect would have shuffled into it and another effect moves somewhere else
/// (CR 701.24c, [`EtbInfo::still_shuffled`]; also into a position of the same library:
/// Darksteel Colossus under Nephalia Academy). Returns the first of the moves to perform
/// after the shuffles, and the shuffles of the second kind (the library, and who shuffles
/// it), taken from the moves.
pub(crate) fn positions_after_shuffles(
    finals: &mut [(usize, ReplEvent)],
) -> (usize, Vec<(PlayerId, PlayerId)>) {
    let mut shuffles: Vec<(PlayerId, PlayerId)> = Vec::new();
    let mut shuffled: Vec<PlayerId> = Vec::new();
    for (_, e) in finals.iter_mut() {
        let ReplEvent::Move(m) = e else { continue };
        if let Some((library, by)) = m.etb.still_shuffled.take() {
            shuffles.push((library, by));
            shuffled.push(library);
        }
        if let (Zone::Library(p), LibraryPosition::Shuffled) = (m.to, m.pos) {
            shuffled.push(p);
        }
    }
    const POSITIONED: u8 = 2;
    let turn = |(_, e): &(usize, ReplEvent)| match e {
        ReplEvent::Move(m) => match m.to {
            Zone::Library(_) if m.pos == LibraryPosition::Shuffled => 1,
            Zone::Library(p) if shuffled.contains(&p) => POSITIONED,
            _ => 0,
        },
        _ => 0,
    };
    // A stable sort: the moves of each kind stay in their order.
    finals.sort_by_key(turn);
    let first = finals
        .iter()
        .position(|e| turn(e) == POSITIONED)
        .unwrap_or(finals.len());
    (first, shuffles)
}

/// "If one or more creatures would enter from exile ..., their owners shuffle them into their
/// libraries instead" (Don't Blink): each owner shuffles all of theirs among a simultaneous
/// zone change's objects into their library at once, so that library is shuffled once (CR
/// 701.24a), also for a commander among them put into the command zone instead (CR 701.24c).
pub(crate) fn owners_shuffle_once(finals: &mut [(usize, ReplEvent)]) {
    let mut shuffled: Vec<PlayerId> = Vec::new();
    for (_, e) in finals {
        let ReplEvent::Move(m) = e else { continue };
        if !m.etb.owners_shuffle {
            continue;
        }
        let library = match (m.to, m.pos, m.etb.still_shuffled) {
            (Zone::Library(p), LibraryPosition::Shuffled, _) | (_, _, Some((p, _))) => p,
            _ => continue,
        };
        if shuffled.contains(&library) {
            m.etb.shuffled_along = true;
            m.etb.still_shuffled = None;
        } else {
            shuffled.push(library);
        }
    }
}
