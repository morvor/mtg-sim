//! CR 701.24 Shuffle.
//!
//! * Shuffling specific objects into a library shuffles it even if none of them are where
//!   they're expected to be (CR 701.24c), and shuffling a set of objects shuffles it even
//!   if the set is empty (CR 701.24d): [`shuffle_into`], for `Effect::ShuffleInto` and
//!   `Effect::ShuffleIntoLibrary`.
//! * A library of zero or one cards is still shuffled: shuffle triggers trigger
//!   (CR 701.24e); each of several simultaneous shuffles triggers them (CR 701.24f).
//! * An object put into a certain position of a library at the same time that library is
//!   shuffled ends up in that position of the shuffled library (CR 701.24g):
//!   [`order_around_shuffles`].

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
        .map(|o| still_in_its_library(g, o))
        .filter(|o| matches!(g.obj(*o).zone, Zone::Library(_)))
        .collect();
    (moved, started.contains(&true))
}

/// The order to perform the (replaced) moves of a simultaneous zone change in, if some of
/// them shuffle libraries: the others first, then the shuffles, and last the moves that put
/// an object into a certain position of a library that's shuffled, so the result is a
/// shuffled library with the object in that position (CR 701.24g). A revealed card of the
/// library that another of them moves elsewhere isn't there any more to be shuffled and
/// become a new object (CR 701.20d). The order is otherwise kept.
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
    let when = |(_, e): &(usize, ReplEvent)| match e {
        ReplEvent::Move(m) => match m.to {
            Zone::Library(_) if m.pos == LibraryPosition::Shuffled => 1,
            Zone::Library(p) if shuffled.contains(&p) => 2,
            _ => 0,
        },
        _ => 0,
    };
    // (A stable sort.)
    finals.sort_by_key(when);
    let first = finals.iter().position(|f| when(f) == 2);
    (first.unwrap_or(finals.len()), shuffles)
}

/// CR 701.24g: after `library` was shuffled, puts the cards an effect put on top of it at the
/// same time (`placed`) back there, in order.
pub(crate) fn put_back_on_top(
    g: &mut Game,
    library: PlayerId,
    placed: &[(PlayerId, Vec<ObjectId>)],
) {
    for (_, cards) in placed.iter().filter(|(p, _)| *p == library) {
        crate::library::put_on_top(g, library, cards);
    }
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

/// The object the card `o` of a library is now, if it hasn't left that library: a new
/// object there if it was revealed and a move performed at the same time as its own shuffled
/// the library (CR 701.20d), but still what its move is about (two revealed cards that are
/// shuffled into their owner's library instead of being put into a graveyard: each is
/// shuffled in, CR 701.24f). See `zones::revealed_again` for instructions one after another.
pub fn still_in_its_library(g: &Game, o: ObjectId) -> ObjectId {
    let library = g.obj(o).zone;
    let mut now = o;
    while let Some(next) = g.obj(now).next {
        if !matches!(library, Zone::Library(_)) || g.obj(next).zone != library {
            return o;
        }
        now = next;
    }
    now
}
