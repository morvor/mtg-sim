//! Multiplayer rules (CR 800–811): players leaving the game (CR 800.4), the limited range
//! of influence option ([`range`], CR 801), the attack options ([`attack`], CR 802, 803),
//! the deploy creatures option ([`deploy`], CR 804), setting up the variants and seating
//! the players ([`setup`], CR 806–811) and Grand Melee's turn markers ([`grand_melee`],
//! CR 807.4, 807.5). The shared team turns option (CR 805) is in [`crate::teams`].

pub mod attack;
pub mod departed;
pub mod deploy;
pub mod grand_melee;
pub mod range;
pub mod setup;
pub mod two_headed;

use crate::decision::Decision;
use crate::events::Event;
use crate::game::Game;
use crate::object::{ObjKind, Zone};
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Multiplayer bookkeeping, in `Game::multiplayer`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct MultiplayerState {
    /// Who sits in each seat: the participant index for each seat, when the game was
    /// created by [`setup::new_seated`] (CR 800.5). Empty otherwise.
    pub seats: Vec<usize>,
    /// Ranges of influence as of the beginning of the turn (CR 801.2c).
    pub range: range::RangeState,
    /// Grand Melee's turn markers and stacks (CR 807.4, 807.5).
    pub grand_melee: Option<grand_melee::GrandMelee>,
    /// Last known information about players who have left the game (CR 800.4i).
    pub departed: std::collections::BTreeMap<PlayerId, DepartedPlayer>,
    /// What players who may leave the game in the event happening now had as it began
    /// ([`departed::note`]).
    #[serde(default)]
    pub leaving: std::collections::BTreeMap<PlayerId, departed::Leaving>,
}

/// What a player had just before they left the game (CR 800.4i): how many cards in their
/// zones, the permanents they controlled and the cards in their graveyard.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct DepartedPlayer {
    pub hand: usize,
    pub library: usize,
    pub graveyard: usize,
    /// The permanents they controlled, as each last existed under their control.
    #[serde(default)]
    pub permanents: Vec<ObjectId>,
    #[serde(default)]
    pub graveyard_cards: Vec<ObjectId>,
    /// What was attached to them, as it was.
    #[serde(default)]
    pub attached: Vec<ObjectId>,
    /// Their next turn after leaving would have begun: what they did during their "last
    /// turn" can no longer be found (CR 800.4i; `history_query::last_turn_findable`).
    #[serde(default)]
    pub next_turn_would_have_begun: bool,
}

/// The number of cards in a player's hand, library or graveyard: for a player who has
/// left the game, as they last were before they left (CR 800.4i).
pub fn zone_size(g: &Game, p: PlayerId, zone: crate::ability::ZoneKind) -> usize {
    use crate::ability::ZoneKind;
    if let Some(d) = g.multiplayer.departed.get(&p) {
        return match zone {
            ZoneKind::Hand => d.hand,
            ZoneKind::Library => d.library,
            ZoneKind::Graveyard => d.graveyard,
            _ => 0,
        };
    }
    let pl = g.player(p);
    // Only cards count: a token briefly in a hand or graveyard (until the next
    // state-based action check, CR 111.7) isn't a card (CR 108.2b).
    let cards =
        |ids: &[crate::types::ObjectId]| ids.iter().filter(|o| g.obj(**o).is_card()).count();
    match zone {
        ZoneKind::Hand => cards(&pl.hand),
        ZoneKind::Library => cards(&pl.library),
        ZoneKind::Graveyard => cards(&pl.graveyard),
        _ => 0,
    }
}

/// Called as a (non-extra or extra) turn begins, with the players who left the game whose
/// turns would have begun before it or with it ([`departed_turns_beginning`]): their
/// effects lasting until their next turn end (CR 800.4m), and players within each player's
/// range of influence are determined (CR 801.2c).
pub fn turn_began(g: &mut Game, departed: &[PlayerId]) {
    for &q in departed {
        departed_players_turn_would_have_begun(g, q);
    }
    range::determine(g);
    // CR 807.4b: the turn markers are handed out as the first turn begins.
    grand_melee::ensure(g);
}

/// The players who left the game whose next turns would have begun (CR 800.4k, 800.4m,
/// 702.26n) as a turn of `active` begins after a turn at `previous`'s place in the turn order
/// (for an extra turn, the place of the turn it was added after, CR 500.7):
/// - with shared team turns, each team takes turns (CR 805.4): the players of the active
///   team, and for a turn in the normal turn order, those seated between of a team with no
///   player left in the game;
/// - otherwise, for a turn in the normal turn order, those seated between (an extra turn is
///   added directly after the turn before it), except a player whose turn would have been
///   skipped: their next turn is the first one that isn't (CR 614.10a), and the skip is used
///   up (register `departed-players-next-turn`).
pub fn departed_turns_beginning(
    g: &mut Game,
    previous: Option<PlayerId>,
    active: PlayerId,
    extra: bool,
) -> Vec<PlayerId> {
    let mut between = match previous.filter(|_| !extra) {
        Some(prev) => left_players_seated_between(g, prev, active),
        None => Vec::new(),
    };
    // In Grand Melee, those whose turns would have begun as the marker passed over them or
    // once their wait was over aren't found again; those still waiting are (CR 807.4c,
    // 807.4d).
    let (begun, waiting) = grand_melee::take_departed(g);
    between.retain(|q| !begun.contains(q));
    for q in waiting {
        if !between.contains(&q) {
            between.push(q);
        }
    }
    if g.uses_shared_team_turns() {
        let team = g.player(active).team;
        let previous_team = previous.map(|p| g.player(p).team);
        let team_left = |t: u8| g.players.iter().all(|p| p.team != t || !p.in_game());
        let mut out: Vec<PlayerId> = g
            .players
            .iter()
            .filter(|p| p.team == team && !p.in_game())
            .map(|p| p.id)
            .collect();
        for q in between {
            let t = g.player(q).team;
            if t != team && Some(t) != previous_team && team_left(t) && !out.contains(&q) {
                out.push(q);
            }
        }
        return out;
    }
    between
        .into_iter()
        .filter(|q| !crate::skip::consume_turn_skip(g, *q))
        .collect()
}

/// CR 800.4k: an extra turn of `p`, who left the game (with shared team turns, with their
/// whole team: a team still in the game takes it, CR 805.8), would begin; it doesn't. Unless
/// it would have been skipped (CR 614.10a; register `departed-players-next-turn`), it was
/// their next turn (CR 500.7): their effects lasting until it end as it would have begun (CR
/// 800.4m). Returns whether it would have begun.
pub(crate) fn departed_extra_turn_would_have_begun(g: &mut Game, p: PlayerId) -> bool {
    if crate::skip::consume_turn_skip(g, p) || crate::skip::extra_turn_skipped(g, p) {
        return false;
    }
    departed_players_turn_would_have_begun(g, p);
    true
}

/// CR 800.4k, 800.4m: a turn of `q`, who left the game, would have begun (a normal turn in
/// the turn order, or an extra turn): their effects lasting until their next turn, or a point
/// in it, end, and what they did during their last turn can no longer be found (CR 800.4i).
pub(crate) fn departed_players_turn_would_have_begun(g: &mut Game, q: PlayerId) {
    end_at_departed_players_turn(g, q);
    g.expire_until_next_turn(q);
    // CR 800.4i: their "last turn" can no longer be found.
    if let Some(d) = g.multiplayer.departed.get_mut(&q) {
        d.next_turn_would_have_begun = true;
    }
}

/// CR 800.4m: the effects of a player who left the game that last until a specific point
/// in their next turn ("until the end of your next turn", "until your next upkeep",
/// "until end of combat on your next turn") last until that turn would have begun: they
/// end as it would have begun, rather than lasting through the turn being played then.
fn end_at_departed_players_turn(g: &mut Game, q: PlayerId) {
    use crate::ability::Duration;
    let ends = |d: &Duration, c: PlayerId| {
        c == q
            && matches!(
                d,
                Duration::UntilEndOfYourNextTurn
                    | Duration::UntilYourNextStep(_)
                    | Duration::UntilEndOfCombatOnYourNextTurn
                    | Duration::UntilEndOfYourNextStep(_)
            )
    };
    g.effects.retain(|e| !ends(&e.duration, e.controller));
    g.rule_effects.retain(|e| !ends(&e.duration, e.controller));
    g.player_effects
        .retain(|e| !ends(&e.duration, e.controller));
    g.replacements.retain(|e| !ends(&e.duration, e.controller));
    g.play_grants
        .retain(|e| !ends(&e.duration, e.duration_player()));
    g.dirty = true;
}

/// Players who have left the game seated after `after` and before `next` in turn order:
/// their turns would have begun in between (CR 800.4k, 800.4m).
pub fn left_players_seated_between(g: &Game, after: PlayerId, next: PlayerId) -> Vec<PlayerId> {
    let n = g.players.len();
    let mut out = Vec::new();
    if n == 0 {
        return out;
    }
    for k in 1..n {
        let q = g.seat_in_turn_order(after, k);
        if q == next {
            break;
        }
        if !g.player(q).in_game() {
            out.push(q);
        }
    }
    out
}

/// CR 800.4a: when a player leaves the game, all objects owned by that player leave the
/// game and any effects which give that player control of any objects or players end.
/// Then objects that player controlled on the stack that aren't represented by cards
/// cease to exist, and any other objects they still control are exiled. This isn't a
/// state-based action; it happens as soon as the player leaves. Objects they own in the
/// ante zone stay (CR 800.4n). Other effects created by that player's spells and
/// abilities continue to apply (CR 800.4m).
pub fn remove_player_objects(g: &mut Game, p: PlayerId) {
    // CR 901.6, 901.10, 901.14b: planar cards and the planar controller.
    let planar = crate::planechase::player_leaving(g, p);
    // CR 800.4i: remember what the player had as they left.
    let info = departed::noted(g, p);
    g.multiplayer.departed.insert(p, info);
    // Objects owned by the player leave the game — except in the ante zone (CR 800.4n). An
    // ability on the stack has no owner: one that another player controls exists there
    // independently of its source (CR 113.7a), which may leave.
    let owned: Vec<ObjectId> = g
        .objects
        .iter()
        .filter(|o| {
            o.owner == p
                && o.kind != ObjKind::StackAbility
                && o.next.is_none()
                && !matches!(o.zone, Zone::Nowhere | Zone::Ante)
        })
        .map(|o| o.id)
        .collect();
    // CR 603.6c: a phased-in permanent leaving the game because its owner left triggers
    // leaves-the-battlefield abilities (which look back in time, CR 603.10a).
    let lookback = std::sync::Arc::new(g.lookback_snapshot());
    // Each permanent as it was before any of them left (CR 608.2h), as for permanents that
    // leave the battlefield for another zone.
    let last: Vec<(ObjectId, crate::object::LeftBattlefield)> = owned
        .iter()
        .filter(|id| g.obj(**id).zone == Zone::Battlefield)
        .map(|id| (*id, g.battlefield_status(*id)))
        .collect();
    for (id, status) in last {
        g.objects[id.0 as usize].left_battlefield = Some(Box::new(status));
    }
    for id in owned {
        let zone = g.obj(id).zone;
        if zone == Zone::Stack {
            grand_melee::take_off_stacks(g, id);
        } else if let Some(list) = g.zone_list_mut(zone) {
            list.retain(|x| *x != id);
        }
        g.objects[id.0 as usize].zone = Zone::Nowhere;
        // CR 506.4: a permanent leaving the battlefield is removed from combat (leaving the
        // game is leaving the battlefield, CR 603.6c).
        if zone == Zone::Battlefield {
            crate::combat::remove_from_combat(g, id);
        }
        if zone == Zone::Battlefield && !g.obj(id).phased_out {
            g.history.permanents_left.push(id);
            g.emit(Event::ZoneChange {
                old: id,
                new: id,
                from: Zone::Battlefield,
                to: Zone::Nowhere,
                cause: crate::events::MoveCause::Other,
                by: None,
                lookback: Some(lookback.clone()),
            });
        }
    }
    // Effects that give the player control of objects end (CR 800.4a).
    let gives_control = |mods: &[crate::ability::Modification]| {
        mods.iter().any(|m| {
            matches!(m, crate::ability::Modification::SetController(
                crate::ability::PlayerRef::Player(q)) if *q == p)
        })
    };
    g.effects.retain(|e| !gives_control(&e.mods));
    // (Such as one that would have creatures enter under that player's control, Gather
    // Specimens.)
    let mut replacements = std::mem::take(&mut g.replacements);
    replacements.retain(|r| {
        let ctx = crate::eval::Ctx::new(r.source, r.controller);
        !matches!(&r.def.action, crate::ability::ReplacementAction::EnterUnderControl(q)
            if g.eval_player(q, &ctx) == Some(p))
    });
    g.replacements = replacements;
    // ... and effects that give them control of players (CR 800.4a, 800.4b).
    g.player_control.active.retain(|e| e.controller != p);
    g.player_control.pending.retain(|e| e.controller != p);
    // Triggered abilities they would control are never put on the stack (CR 800.4d). Those
    // that have triggered did trigger (CR 603.2): abilities that trigger on an ability
    // triggering see them (an opponent's Aboleth Spawn copies one).
    g.delayed_triggers.retain(|d| d.controller != p);
    let (gone, waiting): (Vec<_>, Vec<_>) = std::mem::take(&mut g.pending_triggers)
        .into_iter()
        .partition(|t| t.controller == p);
    g.pending_triggers = waiting;
    for t in gone {
        g.trigger_not_put_on_stack(t);
    }
    // With those control effects gone, control reverts to each object's default
    // controller (CR 110.2b) before checking what the player still controls.
    g.recompute();
    crate::kw::phasing::controller_left(g, p);
    // Spells and abilities the player controls on the stack that aren't represented by
    // cards cease to exist (copies of spells, activated and triggered abilities), on every
    // stack (CR 807.5).
    let others = grand_melee::other_stacks(g);
    let on_stacks: Vec<ObjectId> = g.stack.iter().copied().chain(others).collect();
    let stack: Vec<ObjectId> = on_stacks
        .iter()
        .copied()
        .filter(|s| g.obj(*s).controller == p && g.obj(*s).kind != ObjKind::Card)
        .collect();
    for s in stack {
        grand_melee::take_off_stacks(g, s);
        g.objects[s.0 as usize].zone = Zone::Nowhere;
        // A permanent they had taken control of triggers for its next controller (CR 603.8).
        g.state_trigger_gone(s);
    }
    // Any other objects the player still controls are exiled (CR 800.4a): permanents, and
    // spells represented by cards they don't own.
    let controlled: Vec<ObjectId> = g
        .battlefield
        .iter()
        .chain(on_stacks.iter())
        .copied()
        .filter(|id| g.obj(*id).controller == p && g.obj(*id).zone != Zone::Nowhere)
        .collect();
    for id in controlled {
        exile_by_rule(g, id);
        if !g.is_live(id) {
            grand_melee::take_off_stacks(g, id);
        }
    }
    // CR 726.4, 727.4: the monarch or the player with the initiative leaving passes the
    // designation to the active player (or the next player in turn order).
    crate::monarch_initiative::player_left(g, p);
    if let Some(c) = g.combat.as_mut() {
        c.defending_players.retain(|x| *x != p);
    }
    grand_melee::player_left(g, p);
    // CR 901.10: if a face-up planar card left the game, the planar controller
    // planeswalks.
    crate::planechase::player_left(g, p, planar);
    g.dirty = true;
}

/// Exiles an object because a player left the game (CR 800.4a, 800.4c). This applies to
/// phased-out permanents too (CR 702.26n).
fn exile_by_rule(g: &mut Game, id: ObjectId) {
    g.move_object_ev(crate::replacement::MoveEv {
        obj: id,
        to: Zone::Exile,
        pos: crate::ability::LibraryPosition::Top,
        cause: crate::events::MoveCause::PlayerLeft,
        by: None,
        etb: Default::default(),
        source: None,
    });
}

/// CR 800.4c: if an effect giving a player still in the game control of an object ends,
/// no other effect gives control of it to another player in the game, and the player who
/// controls it by default has left the game, the object is exiled. Not a state-based
/// action: it happens as soon as the control-changing effect ends (checked whenever the
/// game settles, and in the cleanup step as the "until end of turn" effects end). Returns
/// true if anything was exiled.
pub fn exile_orphaned_objects(g: &mut Game) -> bool {
    if g.players.iter().all(|p| p.in_game()) || g.players_in_game().len() <= 1 {
        return false;
    }
    if g.dirty {
        g.recompute();
    }
    let orphans: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| !g.player(g.obj(*id).controller).in_game())
        .collect();
    for id in &orphans {
        exile_by_rule(g, *id);
    }
    !orphans.is_empty()
}

/// CR 800.4b: an object that would be put onto the battlefield or onto the stack under
/// the control of a player who has left the game remains in its current zone (and a
/// token that would be created under such a player's control isn't created, CR 800.4b,
/// 800.4d).
pub fn stays_in_zone(g: &Game, m: &crate::replacement::MoveEv) -> bool {
    if !matches!(m.to, Zone::Battlefield | Zone::Stack) {
        return false;
    }
    let owner = g.obj(m.obj).owner;
    !g.player(g.entering_controller(m)).in_game() || !g.player(owner).in_game()
}

/// Whether a player who has left the game can't pay a cost: a cost that an object
/// requires a player who has left the game to pay (or choose whether to pay) isn't paid
/// (CR 800.4f).
pub fn cant_pay(g: &Game, p: PlayerId) -> bool {
    !g.player(p).in_game() && g.players.len() > 2
}

/// The source object of a decision, if it's asked on behalf of one.
fn decision_source(d: &Decision) -> Option<ObjectId> {
    match d {
        Decision::ChooseModes { source, .. }
        | Decision::ChooseX { source, .. }
        | Decision::OptionalCost { source, .. }
        | Decision::Divide { source, .. }
        | Decision::ChooseTargets { source, .. } => Some(*source),
        Decision::YesNo { source, .. }
        | Decision::ChooseEntities { source, .. }
        | Decision::ChooseOption { source, .. }
        | Decision::ChooseNumber { source, .. }
        | Decision::NameCard { source, .. } => *source,
        _ => None,
    }
}

/// Who makes a choice that a player who has left the game would make (CR 800.4g,
/// 800.4h). If an object requires it, the object's controller chooses another player to
/// make it — another opponent if the original chooser was their opponent and there is
/// one (CR 800.4g). If a rule requires it, the next player in turn order makes it
/// (CR 800.4h). Returns `p` itself if they're still in the game.
pub fn substitute_chooser(g: &mut Game, p: PlayerId, d: &Decision) -> PlayerId {
    if g.player(p).in_game() || g.result.is_some() || g.players_in_game().is_empty() {
        return p;
    }
    let Some(src) = decision_source(d).filter(|s| g.try_obj(*s).is_some()) else {
        // CR 800.4h: the next player in turn order who's still in the game.
        return g.next_player(p);
    };
    let controller = g.obj(src).controller;
    if !g.player(controller).in_game() {
        return g.next_player(p);
    }
    let others: Vec<PlayerId> = g
        .players_in_game()
        .into_iter()
        .filter(|q| *q != p)
        .collect();
    let opponents: Vec<PlayerId> = others
        .iter()
        .copied()
        .filter(|q| g.are_opponents(controller, *q))
        .collect();
    let cands = if g.are_opponents(controller, p) && !opponents.is_empty() {
        opponents
    } else {
        others
    };
    if cands.len() <= 1 {
        return cands.first().copied().unwrap_or(controller);
    }
    g.ask_entities(
        controller,
        Some(src),
        "Choose the player who makes the choice in place of a player who left the game",
        cands.iter().map(|q| Entity::Player(*q)).collect(),
        1,
        1,
    )
    .first()
    .and_then(|e| e.player())
    .unwrap_or(cands[0])
}
