//! Last known information about a player who has left the game (CR 800.4i): "If an effect
//! requires information about a specific player, the effect uses the current information
//! about that player if they are still in the game; otherwise, the effect uses the last
//! known information about that player before they left the game." So "for each artifact
//! that player controls" counts the artifacts they controlled just before they left, and "if
//! defending player controls no black permanents" looks at those permanents, though none of
//! them is on the battlefield under that player's control now (CR 800.4a).
//!
//! What a player had is noted as the event that makes them lose or leave begins
//! ([`note`]): a creature destroyed by the same check of state-based actions was still theirs
//! (CR 704.3: a single event), and so was one they had taken control of from a player who
//! leaves at the same time. It's used once they have left ([`noted`]).

use super::{zone_size, DepartedPlayer};
use crate::ability::{Filter, PlayerRef, PlayerRel, ZoneKind};
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::{GameObject, Zone};
use crate::types::*;
use serde::{Deserialize, Serialize};

/// What a player who is about to leave the game has.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Leaving {
    info: DepartedPlayer,
    /// Permanents they control but don't own, as they are now: those stay in the game under
    /// another player's control, or are exiled (CR 800.4a), and may change.
    not_owned: Vec<GameObject>,
}

/// Notes what each of the players `ps` has, as the event in which they'd leave the game
/// begins. What was noted for a player earlier in the event stays.
pub(crate) fn note(g: &mut Game, ps: &[PlayerId]) {
    for &p in ps {
        if g.multiplayer.leaving.contains_key(&p) || g.multiplayer.departed.contains_key(&p) {
            continue;
        }
        if g.dirty {
            g.recompute();
        }
        let theirs = |o: &&GameObject| o.controller == p;
        let (owned, not_owned): (Vec<_>, Vec<_>) =
            g.permanents().filter(theirs).partition(|o| o.owner == p);
        let owned = owned.into_iter().map(|o| o.id).collect();
        let not_owned = not_owned
            .into_iter()
            .map(|o| {
                let mut o = o.clone();
                o.left_battlefield = Some(Box::new(g.battlefield_status(o.id)));
                o
            })
            .collect();
        let graveyard = &g.player(p).graveyard;
        let info = DepartedPlayer {
            hand: zone_size(g, p, ZoneKind::Hand),
            library: zone_size(g, p, ZoneKind::Library),
            graveyard: zone_size(g, p, ZoneKind::Graveyard),
            permanents: owned,
            graveyard_cards: graveyard.clone(),
            next_turn_would_have_begun: false,
        };
        g.multiplayer
            .leaving
            .insert(p, Leaving { info, not_owned });
    }
}

/// The event [`note`] noted players for is over: those who are still in the game aren't
/// leaving it (what replaced their loss kept them in it).
pub(crate) fn forget(g: &mut Game) {
    g.multiplayer.leaving.clear();
}

/// `p` leaves the game: what they had, as it was noted, or as it is.
pub(super) fn noted(g: &mut Game, p: PlayerId) -> DepartedPlayer {
    note(g, &[p]);
    let Some(Leaving {
        mut info,
        not_owned,
    }) = g.multiplayer.leaving.remove(&p)
    else {
        return DepartedPlayer::default();
    };
    // Objects in no zone that nothing refers to but this: how those permanents last were
    // under `p`'s control.
    for mut o in not_owned {
        o.id = ObjectId(g.objects.len() as u32);
        o.zone = Zone::Nowhere;
        info.permanents.push(o.id);
        g.objects.push(o);
    }
    info
}

/// The players who have left the game that `f` names as whose objects it's about ("that
/// player controls", "in that player's graveyard").
fn named(g: &Game, f: &Filter, ctx: &Ctx, out: &mut Vec<PlayerId>) {
    let found = match f {
        Filter::And(v) => {
            for f in v {
                named(g, f, ctx, out);
            }
            return;
        }
        // (Whom `eval_players` leaves out once they have left the game.)
        Filter::ControlledByPlayer(PlayerRef::Player(p))
        | Filter::OwnedByPlayer(PlayerRef::Player(p)) => vec![*p],
        Filter::ControlledByPlayer(r) | Filter::OwnedByPlayer(r) => g.eval_players(r, ctx),
        Filter::ControlledBy(rel @ (PlayerRel::Target(_) | PlayerRel::TargetOrController(_)))
        | Filter::OwnedBy(rel @ (PlayerRel::Target(_) | PlayerRel::TargetOrController(_))) => g
            .player_ids()
            .into_iter()
            .filter(|p| g.player_rel_matches(*rel, *p, ctx))
            .collect(),
        _ => return,
    };
    for p in found {
        if g.multiplayer.departed.contains_key(&p) && !out.contains(&p) {
            out.push(p);
        }
    }
}

/// `f` without the zone it names: a card that was in a graveyard is in no zone now.
fn anywhere(f: &Filter) -> Filter {
    match f {
        Filter::And(v) => Filter::And(v.iter().map(anywhere).collect()),
        Filter::InZone(_) => Filter::Any,
        f => f.clone(),
    }
}

/// The objects matching `f` that a player it names had as they left the game (CR 800.4i),
/// each as it last existed under their control or in their graveyard. None if every player
/// it names is still in the game.
pub(crate) fn objects(g: &Game, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
    if g.multiplayer.departed.is_empty() {
        return vec![];
    }
    let mut players = Vec::new();
    named(g, f, ctx, &mut players);
    let mut out: Vec<ObjectId> = Vec::new();
    for p in players {
        let d = &g.multiplayer.departed[&p];
        let had = match f.zone() {
            None | Some(ZoneKind::Battlefield) => &d.permanents,
            Some(ZoneKind::Graveyard) => &d.graveyard_cards,
            _ => continue,
        };
        // As they last existed: the filter names a player who was there then.
        let f = with_player(f, p, ctx, g);
        out.extend(had.iter().filter(|o| g.matches(**o, &f, ctx)));
    }
    out
}

/// `f` with what names the player `p` who has left as whose objects it's about left out, as
/// all the objects judged were theirs.
fn with_player(f: &Filter, p: PlayerId, ctx: &Ctx, g: &Game) -> Filter {
    let f = anywhere(f);
    fn go(f: Filter, p: PlayerId, ctx: &Ctx, g: &Game) -> Filter {
        match f {
            Filter::And(v) => Filter::And(v.into_iter().map(|f| go(f, p, ctx, g)).collect()),
            f => {
                let mut who = Vec::new();
                named(g, &f, ctx, &mut who);
                if who.contains(&p) {
                    Filter::Any
                } else {
                    f
                }
            }
        }
    }
    go(f, p, ctx, g)
}

/// The cards matching `f` in the graveyard of `p`, who has left the game, as they left it.
pub(crate) fn graveyard<'a>(
    g: &'a Game,
    p: PlayerId,
) -> Option<impl Iterator<Item = ObjectId> + 'a> {
    let d = g.multiplayer.departed.get(&p)?;
    Some(d.graveyard_cards.iter().copied())
}
