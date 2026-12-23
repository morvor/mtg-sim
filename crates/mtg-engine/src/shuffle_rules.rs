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
/// none (CR 701.24c, 701.24d). Returns the objects now in a library.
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
) -> Vec<ObjectId> {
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
            etb: EtbInfo::default(),
            source: ctx.source,
        })
        .collect();
    let moved: Vec<ObjectId> = g.move_objects(moves).into_iter().flatten().collect();
    for p in libraries {
        g.shuffle_library_by(p, by.unwrap_or(p));
    }
    moved
        .into_iter()
        .filter(|o| matches!(g.obj(*o).zone, Zone::Library(_)))
        .collect()
}

/// The order to perform the (replaced) moves of a simultaneous zone change in, if some of
/// them shuffle objects into libraries: the others first, then the shuffles, and last the
/// moves that put an object into a certain position of a library that's shuffled, so the
/// result is a shuffled library with the object in that position (CR 701.24g). A revealed
/// card of the library that another of them moves elsewhere isn't there any more to be
/// shuffled and become a new object (CR 701.20d). The order is otherwise kept.
pub fn order_around_shuffles(finals: &mut [(usize, ReplEvent)]) {
    let shuffled: Vec<PlayerId> = finals
        .iter()
        .filter_map(|(_, e)| match e {
            ReplEvent::Move(m) if matches!(m.pos, LibraryPosition::Shuffled) => match m.to {
                Zone::Library(p) => Some(p),
                _ => None,
            },
            _ => None,
        })
        .collect();
    if shuffled.is_empty() {
        return;
    }
    // (A stable sort.)
    finals.sort_by_key(|(_, e)| match e {
        ReplEvent::Move(m) => match m.to {
            Zone::Library(_) if matches!(m.pos, LibraryPosition::Shuffled) => 1,
            Zone::Library(p) if shuffled.contains(&p) => 2,
            _ => 0,
        },
        _ => 0,
    });
}

/// The object the card `o` is now, if a move performed at the same time as its own has
/// shuffled the library it's in: a new object there if it was revealed (CR 701.20d), but
/// still what its move is about (two revealed cards that are shuffled into their owner's
/// library instead of being put into a graveyard: each is shuffled in, CR 701.24f).
pub fn after_simultaneous_shuffle(g: &Game, o: ObjectId) -> ObjectId {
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
