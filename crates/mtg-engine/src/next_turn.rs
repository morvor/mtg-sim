//! Effects that apply only during a player's next turn or next combat phase ("During
//! target opponent's next turn, creatures that player controls attack Gideon Jura if
//! able.", "that creature can't attack during its controller's next turn", "Target
//! opponent skips all combat phases of their next turn.", "target creature an opponent
//! controls attacks during its controller's next combat phase if able").
//!
//! The resolving spell or ability creates the effect (CR 611.2a), but it applies only
//! during that turn (Gideon Jura's rulings: it "applies during each combat phase of the
//! affected player's next turn" and "doesn't lock in what it applies to"). The engine
//! keeps the effect waiting with the context it was created with (its targets and
//! choices) and creates it, lasting "this turn" (or until end of combat), as that turn
//! (or combat phase) begins. Only rule-modifying effects (restrictions, requirements and
//! skips, CR 613.11, 614.10) are created this way, so the later timestamp changes nothing
//! (see the interpretation `next-turn-effects-start-with-the-turn`).
//!
//! "During its controller's next turn" waits for the next turn of whoever controls the
//! object then: if it changes controllers first, the effect applies during its new
//! controller's next turn (Gideon, Battle-Forged's rulings).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;
use serde::{Deserialize, Serialize};

/// Whose next turn an effect waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Whose {
    Player(PlayerId),
    /// Whoever controls the object as that turn begins.
    ControllerOf(ObjectId),
}

/// An effect waiting for a player's next turn or combat phase.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Scheduled {
    /// The player whose turn (combat phase) it waits for.
    pub whose: Whose,
    pub part: NextTurnPart,
    /// The resolving spell's or ability's context, with "that player"
    /// ([`PlayerRef::Iterated`]) the player it waits for.
    pub ctx: Ctx,
    pub effect: Effect,
    /// The turn it was created in, and how many combat phases that turn had begun then.
    pub created_turn: u32,
    pub created_combats: u32,
}

/// Performs [`Effect::DuringNext`]: one waiting effect for each player `who` names.
pub fn schedule(g: &mut Game, who: &PlayerRef, part: NextTurnPart, effect: &Effect, ctx: &Ctx) {
    let whose: Vec<Whose> = match who {
        PlayerRef::ControllerOf(sel) => {
            let mut c = ctx.clone();
            g.resolve_objects(sel, &mut c)
                .into_iter()
                .filter(|o| g.is_live(*o))
                .map(Whose::ControllerOf)
                .collect()
        }
        _ => g
            .eval_players(who, ctx)
            .into_iter()
            .map(Whose::Player)
            .collect(),
    };
    // "During that combat phase": the combat phase before it is the one it waits after.
    let created_combats = if part == NextTurnPart::AddedCombatPhase {
        match ctx
            .nums
            .get(&crate::kw::added_combat_phases::ADDED_COMBAT)
            .copied()
        {
            Some(k) if k >= 1 => k as u32 - 1,
            _ => return,
        }
    } else {
        g.turn.combat_phases
    };
    // The added combat phase is the active team's (CR 805.8), so the effect waits for it
    // once, however many active players there are.
    let n = match part {
        NextTurnPart::AddedCombatPhase => 1,
        _ => whose.len(),
    };
    let mut kept = ctx.clone();
    crate::choices::keep_for_later(g, &mut kept);
    for w in whose.into_iter().take(n) {
        g.scheduled.push(Scheduled {
            whose: w,
            part,
            ctx: kept.clone(),
            effect: effect.clone(),
            created_turn: g.turn.number,
            created_combats,
        });
    }
}

/// `count` combat phases were just inserted into this turn's schedule, the first of them
/// becoming the turn's `first`th combat phase: effects waiting for an earlier-added combat
/// phase that is now later in the turn wait for it under its new number (CR 500.8: the
/// most recently added phase comes first, so "that combat" of an earlier instruction may
/// move back).
pub fn combats_inserted(g: &mut Game, first: u32, count: u32) {
    let turn = g.turn.number;
    for s in g.scheduled.iter_mut() {
        if s.part == NextTurnPart::AddedCombatPhase
            && s.created_turn == turn
            && s.created_combats + 1 >= first
        {
            s.created_combats += count;
        }
    }
}

/// As a turn begins: creates the effects waiting for the turn of one of its active
/// players. Effects for players who left the game are dropped (CR 800.4a).
pub fn turn_began(g: &mut Game) {
    // An added combat phase of an earlier turn that never began (CR 500.8).
    let turn = g.turn.number;
    g.scheduled
        .retain(|s| s.part != NextTurnPart::AddedCombatPhase || s.created_turn >= turn);
    start(g, |g, s| {
        s.part == NextTurnPart::Turn && g.turn.number > s.created_turn
    });
}

/// As a combat phase begins (its beginning of combat step, CR 507): creates the effects
/// waiting for the next combat phase of one of the turn's active players.
pub fn combat_began(g: &mut Game) {
    start(g, |g, s| {
        (s.part == NextTurnPart::CombatPhase
            && (g.turn.number > s.created_turn || g.turn.combat_phases > s.created_combats))
            || (s.part == NextTurnPart::AddedCombatPhase
                && g.turn.number == s.created_turn
                && g.turn.combat_phases == s.created_combats + 1)
    });
}

/// During `active`'s untap step, as their permanents untap: performs the effects waiting
/// for that player's next untap step ([`NextTurnPart::UntapStep`]) created in an earlier
/// turn (CR 502.3).
pub fn untap_step(g: &mut Game, active: PlayerId) {
    if !g
        .scheduled
        .iter()
        .any(|s| s.part == NextTurnPart::UntapStep)
    {
        return;
    }
    let turn = g.turn.number;
    let mut now = Vec::new();
    for s in std::mem::take(&mut g.scheduled) {
        if s.part != NextTurnPart::UntapStep {
            g.scheduled.push(s);
            continue;
        }
        match waiting_for(g, s.whose) {
            None => {}
            Some(p) if p == active && turn > s.created_turn => now.push((p, s)),
            Some(_) => g.scheduled.push(s),
        }
    }
    for (p, s) in now {
        let mut ctx = s.ctx;
        ctx.iter_player = Some(p);
        g.exec(&s.effect, &mut ctx);
    }
}

/// The player an effect waits for now: `None` once it can't apply any more (the player
/// left the game, CR 800.4a, or the object left the battlefield, CR 400.7).
fn waiting_for(g: &Game, w: Whose) -> Option<PlayerId> {
    let p = match w {
        Whose::Player(p) => p,
        Whose::ControllerOf(o) => {
            if !g.is_live(o) || g.obj(o).zone != crate::object::Zone::Battlefield {
                return None;
            }
            g.obj(o).controller
        }
    };
    g.players_in_game().contains(&p).then_some(p)
}

fn start(g: &mut Game, due: impl Fn(&Game, &Scheduled) -> bool) {
    if g.scheduled.is_empty() {
        return;
    }
    let actives = g.active_players();
    let mut now = Vec::new();
    for s in std::mem::take(&mut g.scheduled) {
        match waiting_for(g, s.whose) {
            None => {}
            Some(p) if actives.contains(&p) && due(g, &s) => now.push((p, s)),
            Some(_) => g.scheduled.push(s),
        }
    }
    for (p, s) in now {
        let mut ctx = s.ctx;
        ctx.iter_player = Some(p);
        if s.part == NextTurnPart::Turn {
            exec_for_this_turn(g, &s.effect, &mut ctx);
        } else {
            g.exec(&s.effect, &mut ctx);
        }
    }
    g.dirty = true;
}

/// Performs, as a turn begins, an effect created for "that turn" — what waits for a
/// player's next turn ("At the beginning of that turn's end step, destroy each of the
/// chosen creatures that didn't attack this turn", Oracle en-Vec) or happens as an extra
/// turn begins ("Take an extra turn after this one. At the beginning of that turn's end
/// step, you lose the game.") — as an effect of this turn: the delayed triggered
/// abilities it creates for the beginning of a step trigger only at that step of this
/// turn (CR 603.7b, "this turn"). If the turn ends without that step (it's ended early,
/// CR 725.1d–e), they never trigger, rather than waiting for that step of a later turn
/// (Chance for Glory's ruling).
pub fn exec_for_this_turn(g: &mut Game, effect: &Effect, ctx: &mut Ctx) {
    let before: Vec<u32> = g.delayed_triggers.iter().map(|d| d.id).collect();
    g.exec(effect, ctx);
    for d in g.delayed_triggers.iter_mut() {
        if d.once && !before.contains(&d.id) && matches!(d.trigger, TriggerCond::BeginningOf { .. })
        {
            d.trigger = TriggerCond::ThisTurn(Box::new(d.trigger.clone()));
        }
    }
}

/// "Until end of combat on your next turn" (Brazen Cannonade): as a combat phase of the
/// effect's controller ends, effects created in an earlier turn end. A turn without a
/// combat phase ends them where that phase would have ended: as the postcombat main phase
/// begins (CR 505.1a, 506.8e; see the interpretation
/// `end-of-combat-on-your-next-turn-without-combat`), or, without that phase either, as the
/// end step does.
pub fn expire_end_of_combat_on_next_turn(g: &mut Game) {
    // "Whenever ... this combat" delayed triggered abilities end with the combat phase (or
    // the turn), of the turn being played with several at once in Grand Melee (CR 807.4).
    let turn = g.turn.number;
    g.delayed_triggers
        .retain(|d| !matches!(d.trigger, TriggerCond::ThisCombat(_)) || d.created_turn != turn);
    let actives = g.active_players();
    let ends = |d: &Duration, c: PlayerId, created: u32| {
        matches!(d, Duration::UntilEndOfCombatOnYourNextTurn)
            && actives.contains(&c)
            && created < turn
    };
    g.play_grants
        .retain(|x| !ends(&x.duration, x.duration_player(), x.turn));
    g.effects
        .retain(|x| !ends(&x.duration, x.controller, x.created_turn));
}
