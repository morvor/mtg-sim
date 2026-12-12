//! Players losing and leaving the game: the end of the game (CR 104.2a, 104.2c, 104.3f,
//! 104.4a, 104.4d) and what leaving removes in a multiplayer game (CR 104.5, 800.4a).

use crate::model::*;
use crate::query::*;
use crate::sba::{move_object, Batch};
use std::collections::BTreeSet;

/// `losers` lost the game simultaneously (their `PlayerLost` events are already performed).
/// Decide whether the game ends; otherwise they leave the game (CR 104.5, 800.4a). Returns
/// what leaving performed, as the events it is made of (see [`leave_game`]).
pub fn players_lose(state: &mut State, losers: &[PlayerId]) -> Vec<Batch> {
    let losers: BTreeSet<PlayerId> = losers.iter().copied().collect();
    for p in &mut state.players {
        if losers.contains(&p.id) {
            p.lost = true;
        }
    }
    let remaining: Vec<PlayerId> = state
        .players
        .iter()
        .filter(|p| !p.left_game && !losers.contains(&p.id))
        .map(|p| p.id)
        .collect();
    if remaining.is_empty() {
        // 104.4a / 104.4d: all remaining players (teams) lost simultaneously.
        for p in &mut state.players {
            if losers.contains(&p.id) {
                p.left_game = true;
            }
        }
        state.game_over = Some(GameOutcome {
            winners: Vec::new(),
            draw: true,
        });
        return Vec::new();
    }
    let teams: BTreeSet<(bool, u32)> = remaining.iter().map(|p| team_key(state, *p)).collect();
    if teams.len() == 1 {
        // 104.2a / 104.2c: every opponent has left the game. Each player on the winning team
        // wins, even one who had lost earlier (104.2c).
        let team = *teams.iter().next().unwrap();
        let winners: Vec<PlayerId> = state
            .players
            .iter()
            .filter(|p| team_key(state, p.id) == team)
            .map(|p| p.id)
            .collect();
        for p in &mut state.players {
            if losers.contains(&p.id) {
                p.left_game = true;
            }
        }
        state.game_over = Some(GameOutcome {
            winners,
            draw: false,
        });
        return Vec::new();
    }
    leave_game(state, &losers)
}

/// CR 800.4a for every player in `leavers` at once. Returns two events (reading 25), each with
/// the state just before it: the players leaving, with everything they own leaving the game,
/// control effects ending and their stack objects ceasing to exist; "then" the objects they
/// still control being exiled (omitted if there are none).
pub fn leave_game(state: &mut State, leavers: &BTreeSet<PlayerId>) -> Vec<Batch> {
    let lookback = state.clone();
    let mut out = Vec::new();
    let push = |out: &mut Vec<Performed>, event: Event| {
        out.push(Performed {
            rule: "800.4a".into(),
            event,
        })
    };
    for p in &mut state.players {
        if leavers.contains(&p.id) {
            p.left_game = true;
        }
    }
    for p in leavers {
        push(&mut out, Event::PlayerLeftGame { player: *p });
    }
    // 1. All objects they own leave the game (except in the ante zone, 800.4n).
    let owned: Vec<ObjId> = state
        .objects
        .iter()
        .filter(|o| leavers.contains(&o.owner) && o.zone != Zone::Ante)
        .map(|o| o.id)
        .collect();
    for id in &owned {
        if let Some(pos) = state.objects.iter().position(|o| o.id == *id) {
            let o = state.objects.remove(pos);
            push(
                &mut out,
                Event::LeftGameWithOwner {
                    object: *id,
                    lki: Box::new(o),
                },
            );
        }
    }
    // Spells those cards were on the stack as are gone with them.
    state
        .stack
        .retain(|s| !(s.kind == StackKind::Spell && owned.contains(&s.source)));
    // ... and effects giving them control of objects end.
    let reverted: Vec<(ObjId, PlayerId, PlayerId)> = state
        .objects
        .iter()
        .filter(|o| has_controller(o) && leavers.contains(&o.controller))
        .filter_map(|o| {
            let default = o.default_controller.unwrap_or(o.owner);
            (default != o.controller && !leavers.contains(&default)).then_some((
                o.id,
                o.controller,
                default,
            ))
        })
        .collect();
    for (id, from, to) in reverted {
        if let Some(o) = obj_mut(state, id) {
            o.controller = to;
            o.default_controller = None;
        }
        for s in state
            .stack
            .iter_mut()
            .filter(|s| s.kind == StackKind::Spell && s.source == id)
        {
            s.controller = to;
        }
        push(
            &mut out,
            Event::ControlReverted {
                object: id,
                from,
                to,
            },
        );
    }
    // 2. Objects on the stack not represented by cards that they control cease to exist.
    let mut i = 0;
    while i < state.stack.len() {
        let s = &state.stack[i];
        if leavers.contains(&s.controller) && s.kind != StackKind::Spell {
            let item = state.stack.remove(i);
            push(&mut out, Event::StackObjectCeasedToExist { index: i, item });
        } else {
            i += 1;
        }
    }
    // 701.3d: permanents attached to the objects that left, or to the players who left,
    // have become unattached.
    out.extend(crate::sba::detach_orphans(state, Some(&lookback)));
    let mut batches = vec![Batch {
        lookback,
        performed: std::mem::take(&mut out),
    }];
    let lookback = state.clone();
    // 3. Objects they still control are exiled. Only permanents and spells have controllers
    // (108.4): cards they own in the ante zone stay there (800.4n).
    let still: Vec<ObjId> = state
        .objects
        .iter()
        .filter(|o| has_controller(o) && leavers.contains(&o.controller))
        .map(|o| o.id)
        .collect();
    for id in still {
        state
            .stack
            .retain(|s| !(s.kind == StackKind::Spell && s.source == id));
        if let Some(e) = move_object(state, id, Zone::Exile, false) {
            push(&mut out, e);
        }
    }
    if !out.is_empty() {
        out.extend(crate::sba::detach_orphans(state, Some(&lookback)));
        batches.push(Batch {
            lookback,
            performed: out,
        });
    }
    batches
}

/// The object has a controller: it is a permanent or a spell (CR 108.4). Cards in other
/// zones (hand, library, graveyard, exile, ante) have none, whatever `controller` says.
fn has_controller(o: &Object) -> bool {
    matches!(o.zone, Zone::Battlefield | Zone::Stack)
}

/// Who receives priority when the loop ends: the player who would have, or, if they have
/// left the game, the next player in turn order still in it (CR 800.4a, 800.4j).
pub fn priority_holder(state: &State) -> Option<PlayerId> {
    let wanted = state.priority_player.unwrap_or(state.active_player);
    next_in_game_from(state, wanted)
}
