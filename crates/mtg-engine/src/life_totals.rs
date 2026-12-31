//! Life totals (CR 119): starting life totals in each variant (CR 119.1a–e), the shared
//! life total of a Two-Headed Giant team (CR 810.4, 810.9), and exchanging life totals
//! (CR 119.7, 119.8).

/// `Event::Custom` name of a player paying life (CR 119.4), with the amount paid:
/// "whenever you pay life".
pub const PAID_LIFE: &str = "pay life";

use crate::ability::{Effect, PlayerRef, Value};
use crate::eval::Ctx;
use crate::game::{Game, Variant};
use crate::replacement::{ReplEvent, ReplKey};
use crate::types::*;

/// The normal starting life total (CR 119.1).
pub const DEFAULT_STARTING_LIFE: i32 = 20;

/// Whether `p` is an archenemy (CR 904.2a): the only player on their team. In a
/// Supervillain Rumble game (no teams) each player is an archenemy (CR 904.12b).
pub fn is_archenemy(g: &Game, p: PlayerId) -> bool {
    if !is_archenemy_game(g) {
        return false;
    }
    let team = g.player(p).team;
    g.players.iter().filter(|q| q.team == team).count() == 1
}

/// Whether the game uses the Archenemy rules: an Archenemy game, or a Commander game with
/// the Archenemy Commander option (CR 904.13a).
pub fn is_archenemy_game(g: &Game) -> bool {
    g.config.variant == Variant::Archenemy
        || (g.config.archenemy && g.config.variant == Variant::Commander)
}

/// Whether this is a Commander game with the Archenemy Commander option (CR 904.13).
pub fn is_archenemy_commander(g: &Game) -> bool {
    g.config.archenemy && g.config.variant == Variant::Commander
}

/// The number of players on `p`'s team.
fn team_size(g: &Game, p: PlayerId) -> usize {
    let team = g.player(p).team;
    g.players.iter().filter(|q| q.team == team).count()
}

/// The life modifier of the vanguard card(s) `p` owns in the command zone (CR 902.4).
fn vanguard_life_modifier(g: &Game, p: PlayerId) -> i32 {
    g.command
        .iter()
        .map(|id| g.obj(*id))
        .filter(|o| o.owner == p && o.chars.is(CardType::Vanguard))
        .filter_map(|o| o.chars.life_modifier)
        .sum()
}

/// A player's starting life total (CR 119.1). The configured starting life total is
/// used, unless it's the default and the game is a variant with its own starting life
/// totals (CR 119.1a–e).
pub fn starting_life(g: &Game, p: PlayerId) -> i32 {
    let base = g.config.starting_life;
    if base != DEFAULT_STARTING_LIFE {
        return base;
    }
    match g.config.variant {
        // CR 119.1a, 810.4, 810.11: each team's starting life total is 30, plus 15 for
        // each player a team has beyond the second.
        Variant::TwoHeadedGiant => 30 + 15 * team_size(g, p).saturating_sub(2) as i32,
        // CR 119.1b, 902.4: 20 plus or minus the life modifier of the vanguard card.
        Variant::Vanguard => base + vanguard_life_modifier(g, p),
        // CR 904.13b: with the Archenemy Commander option, the archenemy starts with 60
        // life, and so does the opposing team's shared life total.
        Variant::Commander if is_archenemy_commander(g) => 60,
        // CR 119.1c, 903.7; Brawl (CR 119.1d, 903.12): 25 in a two-player game, 30 in a
        // multiplayer game.
        Variant::Commander => {
            if g.config.brawl {
                if g.players.len() == 2 {
                    25
                } else {
                    30
                }
            } else {
                40
            }
        }
        // CR 119.1e, 904.5: the archenemy's starting life total is 40; each other
        // player's is 20.
        Variant::Archenemy if is_archenemy(g, p) => 40,
        _ => base,
    }
}

/// Sets each player's life total to their starting life total (CR 119.1, 103.4).
pub fn set_starting_life_totals(g: &mut Game) {
    for p in g.player_ids() {
        let life = starting_life(g, p);
        g.players[p.idx()].life = life;
    }
}

/// Whether players on a team share a life total (CR 810.4; the archenemy's opponents in
/// an Archenemy Commander game, CR 904.13b).
pub fn shares_team_life(g: &Game) -> bool {
    g.config.variant == Variant::TwoHeadedGiant || is_archenemy_commander(g)
}

/// The players whose "can't gain life" and "can't lose life" effects apply to `p`: with a
/// shared team life total, everyone on the team (CR 810.9g, 810.9h).
pub fn life_scope(g: &Game, p: PlayerId) -> Vec<PlayerId> {
    if shares_team_life(g) {
        g.team_members(p)
    } else {
        vec![p]
    }
}

/// CR 810.9: damage, life loss and life gain happen to each player individually, and the
/// result is applied to the team's shared life total. After `p`'s life total changed,
/// the rest of the team's life total (the same shared total) follows.
pub fn share_team_life(g: &mut Game, p: PlayerId) {
    if !shares_team_life(g) {
        return;
    }
    let team = g.player(p).team;
    let life = g.player(p).life;
    for q in g.players.iter_mut() {
        if q.team == team {
            q.life = life;
        }
    }
}

/// What the rest of an event does to life totals, while its losses and gains of life are
/// offered to the replacement effects ([`Game::offer_life_changes`]): an effect that looks at
/// what would happen to a life total looks at the whole event (CR 120.4d's example;
/// registers `life-floor-counts-life-gained-in-the-same-damage-event` and
/// `life-total-reduced-by-an-event-replaced-once`).
#[derive(Clone, Debug, Default)]
pub struct EventLife {
    /// The gains and losses of life offered so far, as the effects on them leave them, each
    /// with those effects.
    pub(crate) others: Vec<(ReplEvent, Vec<ReplKey>)>,
    /// The players whose gains and losses are still to be offered, the next one last.
    pub(crate) to_come: Vec<PlayerId>,
    /// The players who'd have lost life when an effect replaced the event's reducing their
    /// life total ("If your life total would be reduced to 0 or less").
    pub(crate) reduction_replaced: Vec<PlayerId>,
    /// Whether a loss that was offered before is offered again only to such effects.
    pub(crate) reductions_only: bool,
}

/// Changes of life totals that happen at the same time, once the replacement effects have been
/// offered them ([`Game::offer_life_changes`]).
#[derive(Default)]
pub(crate) struct OfferedLife {
    /// What's left of each to perform, with its place among the changes offered.
    pub events: Vec<(usize, ReplEvent)>,
    /// What's done instead of some of them, once all of them have happened, likewise.
    pub instead: Vec<(usize, crate::zones::Instead)>,
}

impl Game {
    /// Has players gain (more than 0) or lose (less than 0) life at the same time ("each
    /// player loses 3 life", exchanged life totals), each entry an event of its own (CR
    /// 101.4, 608.2e, 608.2f), and returns how much life each of them had the player gain or
    /// lose. The replacement effects are offered all of these events, as they exist before any
    /// of them (CR 614.4), what some are replaced with happens with the rest (CR 614.6), and
    /// the players who lose the game in it lose together (CR 104.4a): two players whose
    /// Enduring Angels can't transform both lose.
    pub(crate) fn change_life_together(&mut self, changes: &[(PlayerId, i64)]) -> Vec<u32> {
        let mut out = vec![0; changes.len()];
        let happening: Vec<usize> = (0..changes.len())
            .filter(|i| changes[*i].1 != 0 && self.player(changes[*i].0).in_game())
            .collect();
        if let [i] = happening[..] {
            let (p, n) = changes[i];
            out[i] = if n > 0 {
                self.gain_life(p, life_amount(n))
            } else {
                self.lose_life(p, life_amount(n))
            };
        }
        if happening.len() <= 1 {
            return out;
        }
        let outer_statics = self.open_batch_statics(true);
        let log = crate::replace_log::batch_begin();
        let proposed: Vec<(PlayerId, i64)> = happening.iter().map(|i| changes[*i]).collect();
        let offered = self.offer_life_changes(&proposed, false);
        let log = crate::replace_log::batch_end(&log);
        crate::replace_log::batch_performed(&log);
        if !offered.instead.is_empty() {
            self.keep_before();
        }
        // What the replacement effects left for after the event waits for all of it (CR
        // 121.7, 615.5).
        self.batch_hold += 1;
        let outer_losing = self.begin_losing_together();
        let mut changed = |g: &mut Game, i: usize, f: &mut dyn FnMut(&mut Game)| {
            let (p, n) = proposed[i];
            let before = i64::from(g.player(p).life);
            f(g);
            let by = (i64::from(g.player(p).life) - before) * n.signum();
            let out = &mut out[happening[i]];
            *out = out.saturating_add(u32::try_from(by.max(0)).unwrap_or(u32::MAX));
        };
        for (i, e) in offered.events {
            let mut e = Some(e);
            changed(self, i, &mut |g| {
                if let Some(e) = e.take() {
                    g.execute_repl_event(e);
                }
            });
        }
        self.losing_last(|g| {
            for (i, instead) in offered.instead {
                let mut instead = Some(instead);
                changed(g, i, &mut |g| {
                    g.do_waiting_instead(instead.take().into_iter().collect());
                });
            }
        });
        self.batch_hold -= 1;
        self.close_batch_statics(outer_statics);
        self.end_losing_together(outer_losing);
        self.run_post_replacement_effects();
        crate::replace_log::followup_end(self, log);
        out
    }

    /// Offers the parts of one event that change life totals to the replacement effects: life
    /// players gain (more than 0) or lose (less than 0), `from_damage` if it's a damage event
    /// they lose it in (CR 120.4c). An effect that looks at what would happen to a life total
    /// looks at all of them, for a life total that players share (CR 810.9) at all that change
    /// it, as the effects on them leave them (CR 120.4c: Boon Reflection's double, or no life
    /// for Sulfuric Vortex). So what a life total gains is offered first, and last the losses
    /// of those who share it that no other effect applies to. An effect that applies if a life
    /// total would be reduced to some number applies once, to all of the event's reducing it:
    /// none of the losses that would have happens (CR 614.5, 614.6; register
    /// `life-total-reduced-by-an-event-replaced-once`).
    pub(crate) fn offer_life_changes(
        &mut self,
        parts: &[(PlayerId, i64)],
        from_damage: bool,
    ) -> OfferedLife {
        if self.dirty {
            self.recompute();
        }
        // CR 616.1: the players choose among replacement effects in APNAP order.
        let apnap = self.apnap();
        let mut order: Vec<usize> = (0..parts.len())
            .filter(|i| parts[*i].1 != 0 && self.player(parts[*i].0).in_game())
            .collect();
        order.sort_by_cached_key(|i| {
            let (player, n) = parts[*i];
            let whose = life_scope(self, player);
            let loss = n < 0;
            let left_as_is = loss
                && whose.len() > 1
                && !self.other_effects_on_life_lost(player, life_amount(n), from_damage);
            let place = apnap.iter().position(|p| whose.contains(p));
            let in_team = apnap.iter().position(|p| *p == player);
            (place, loss, left_as_is, in_team)
        });
        let outer = std::mem::take(&mut self.event_life);
        self.event_life.to_come = order.iter().rev().map(|i| parts[*i].0).collect();
        let outer_waiting = self.zones.instead_waiting.replace(vec![]);
        // (Its events are also in `event_life.others`, in the same order.)
        let mut offered = OfferedLife::default();
        // Which part what's done instead belongs to.
        let mut waiting_for: Vec<usize> = Vec::new();
        for i in order {
            let (player, n) = parts[i];
            self.event_life.to_come.pop();
            let amount = life_amount(n);
            let evs = if n > 0 {
                let gain = ReplEvent::GainLife { player, amount };
                if self.cant_gain_life(player) {
                    // CR 614.17c: an event that can't happen can be replaced only by a
                    // self-replacement effect.
                    let mut evs = self.replace_self_only(gain);
                    evs.retain(|e| !matches!(e, ReplEvent::GainLife { .. }));
                    let applied = self.repl_context.last().cloned().unwrap_or_default();
                    evs.into_iter().map(|e| (e, applied.clone())).collect()
                } else {
                    self.replace_noting_applied(gain, None)
                }
            } else if self.cant_lose_life(player) {
                continue;
            } else {
                let loss = ReplEvent::LoseLife {
                    player,
                    amount,
                    from_damage,
                };
                self.replace_noting_applied(loss, None)
            };
            offered
                .events
                .extend(evs.iter().map(|(e, _)| (i, e.clone())));
            self.event_life.others.extend(evs);
            let waiting = self.zones.instead_waiting.as_ref().map_or(0, Vec::len);
            waiting_for.resize(waiting, i);
            // An effect that looks at all that happens to a life total waits for the last of it
            // to be offered. If that doesn't reduce it after all (Archon of Coronation: "damage
            // doesn't cause you to lose life"), it applies to a loss offered before.
            let whose = life_scope(self, player);
            let of_whose = |e: &ReplEvent| lost_by(e).is_some_and(|p| whose.contains(&p));
            if self.event_life.to_come.iter().any(|p| whose.contains(p))
                || (offered.events.last()).is_some_and(|(j, e)| *j == i && of_whose(e))
            {
                continue;
            }
            let Some(at) = offered.events.iter().rposition(|(_, e)| of_whose(e)) else {
                continue;
            };
            let (j, _) = offered.events.remove(at);
            let (loss, applied) = self.event_life.others.remove(at);
            if self.reduction_is_replaced(&loss, &applied) {
                self.event_life.reductions_only = true;
                let evs = self.replace_noting_applied(loss, Some(applied));
                self.event_life.reductions_only = false;
                offered
                    .events
                    .extend(evs.iter().map(|(e, _)| (j, e.clone())));
                self.event_life.others.extend(evs);
                let waiting = self.zones.instead_waiting.as_ref().map_or(0, Vec::len);
                waiting_for.resize(waiting, j);
            } else {
                offered.events.insert(at, (j, loss.clone()));
                self.event_life.others.insert(at, (loss, applied));
            }
        }
        let of_event = std::mem::replace(&mut self.event_life, outer);
        for p in of_event.reduction_replaced {
            let whose = life_scope(self, p);
            (offered.events).retain(|(_, e)| lost_by(e).is_none_or(|p| !whose.contains(&p)));
        }
        let instead =
            std::mem::replace(&mut self.zones.instead_waiting, outer_waiting).unwrap_or_default();
        offered.instead = waiting_for.into_iter().zip(instead).collect();
        offered
    }

    /// `p`'s life total with what those other parts of the event a loss of life is part of do to
    /// it that `count` ([`EventLife`]): [lose 5, gain 5] doesn't reduce 2 life to less than 1
    /// (CR 120.4d). With a shared life total, whoever on the team they happen to (CR 810.9,
    /// 810.9a).
    pub(crate) fn life_with_rest_of_event(
        &self,
        p: PlayerId,
        count: impl Fn(&ReplEvent) -> bool,
    ) -> i32 {
        let whose = life_scope(self, p);
        let others = self.event_life.others.iter().map(|(e, _)| e);
        let rest: i64 = (others.filter(|e| count(e)))
            .filter_map(|e| match e {
                ReplEvent::GainLife { player, amount } => Some((player, i64::from(*amount))),
                ReplEvent::LoseLife { player, amount, .. } => Some((player, -i64::from(*amount))),
                _ => None,
            })
            .filter_map(|(q, n)| whose.contains(q).then_some(n))
            .sum();
        let life = i64::from(self.player(p).life) + rest;
        life.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
    }

    /// Whether the event that has `p` lose `amount` life would reduce their life total to `to`
    /// or less, and no effect that applies if it would has replaced that. That's known once all
    /// that the event does to that life total has been offered to the replacement effects.
    pub(crate) fn event_reduces_life_to(&self, p: PlayerId, amount: u32, to: i32) -> bool {
        let whose = life_scope(self, p);
        let of_whose = |ps: &[PlayerId]| ps.iter().any(|q| whose.contains(q));
        let after = i64::from(self.life_with_rest_of_event(p, |_| true)) - i64::from(amount);
        after < i64::from(self.player(p).life)
            && after <= i64::from(to)
            && !of_whose(&self.event_life.to_come)
            && !of_whose(&self.event_life.reduction_replaced)
    }

    /// Notes that an effect replaces all of the event's reducing the life total `p` loses life
    /// from, and returns the effects that have been applied to any of the losses it replaces,
    /// `applied` to this one: they've had their one opportunity (CR 614.5), and don't apply to
    /// what's done instead.
    pub(crate) fn replace_reduction(&mut self, p: PlayerId, applied: &[ReplKey]) -> Vec<ReplKey> {
        self.event_life.reduction_replaced.push(p);
        let whose = life_scope(self, p);
        let mut all = applied.to_vec();
        for (e, applied) in &self.event_life.others {
            if lost_by(e).is_some_and(|q| whose.contains(&q)) {
                all.extend(applied);
            }
        }
        all
    }
}

/// A gain (more than 0) or loss (less than 0) of life as an amount of life.
fn life_amount(n: i64) -> u32 {
    u32::try_from(n.unsigned_abs()).unwrap_or(u32::MAX)
}

/// The player who loses life in `e`.
fn lost_by(e: &ReplEvent) -> Option<PlayerId> {
    match e {
        ReplEvent::LoseLife { player, .. } => Some(*player),
        _ => None,
    }
}

/// Exchanges two players' life totals (e.g. "two target players exchange life totals").
/// Each player gains or loses the amount of life necessary to end up with the other's
/// former total (CR 119.5); a player who can't gain life can't make an exchange that
/// would raise their life total, and a player who can't lose life can't make one that
/// would lower it — in either case the exchange doesn't happen (CR 119.7, 119.8).
/// Teammates in Two-Headed Giant can't exchange life totals (CR 810.9e).
pub fn exchange_life_totals(g: &mut Game, a: PlayerId, b: PlayerId) -> bool {
    if a == b || !g.player(a).in_game() || !g.player(b).in_game() {
        return false;
    }
    if shares_team_life(g) && g.player(a).team == g.player(b).team {
        return false;
    }
    let (la, lb) = (g.player(a).life, g.player(b).life);
    let blocked = |g: &Game, p: PlayerId, from: i32, to: i32| {
        (to > from && g.cant_gain_life(p)) || (to < from && g.cant_lose_life(p))
    };
    if blocked(g, a, la, lb) || blocked(g, b, lb, la) {
        return false;
    }
    let d = i64::from(lb) - i64::from(la);
    g.change_life_together(&[(a, d), (b, -d)]);
    true
}

/// `PlayerModification::Custom` name of "You don't lose the game for having 0 or less
/// life." (Lich, Phyrexian Unlife).
pub const NO_LOSS_FOR_ZERO_LIFE: &str = "don't lose the game for having 0 or less life";

/// Whether `p` doesn't lose the game for having 0 or less life: the state-based action
/// of CR 704.5a (CR 104.3b, 119.6) doesn't apply to them. They can still lose for other
/// reasons (poison, drawing from an empty library, an effect).
pub fn ignores_zero_life(g: &Game, p: PlayerId) -> bool {
    g.player(p).has_mod(
        |m| matches!(m, crate::ability::PlayerModification::Custom(n) if n == NO_LOSS_FOR_ZERO_LIFE),
    )
}

/// Whether a Two-Headed Giant team doesn't lose for its life total being 0 or less
/// (CR 704.6a, 810.8c). Players win and lose only as a team (CR 810.8a) and each player's
/// life total is the team's (CR 810.9), so the team losing for having 0 or less life is
/// each member losing for it: if any member doesn't lose for having 0 or less life, the
/// team doesn't either — as with "can't lose the game" (CR 810.8a) and Rules Lawyer's
/// ruling ("Your Two-Headed Giant team can no longer lose because you have 0 or less
/// life").
pub fn team_ignores_zero_life(g: &Game, members: &[PlayerId]) -> bool {
    members.iter().any(|p| ignores_zero_life(g, *p))
}

/// Whether a cost performed as an effect (`CostPart::Effect`) can be paid as far as life
/// gain goes: a cost that involves having a player gain life can't be paid if that
/// player can't gain life (CR 119.7) — "have each other player gain 6 life" needs each of
/// them able to, "have an opponent gain 3 life" (an opponent chosen as it's paid) one of
/// them — and, once paid, the chosen one (see `Game::pay_total_cost`).
pub fn cost_life_gain_possible(
    g: &Game,
    e: &crate::ability::Effect,
    ctx: &crate::eval::Ctx,
) -> bool {
    use crate::ability::{Effect, PlayerRef};
    match e {
        Effect::Seq(v) => v.iter().all(|x| cost_life_gain_possible(g, x, ctx)),
        Effect::GainLife { who, n } => {
            if g.eval_value(n, ctx) <= 0 {
                return true;
            }
            let players = g.eval_players(who, ctx);
            if players.is_empty() && matches!(who, PlayerRef::ChosenOpponent) {
                g.opponents(ctx.controller)
                    .into_iter()
                    .any(|p| !g.cant_gain_life(p))
            } else {
                players.into_iter().all(|p| !g.cant_gain_life(p))
            }
        }
        _ => true,
    }
}

/// Takes the life prevention effects have players gain ("You gain life equal to the damage
/// prevented this way.") out of `followups`, their instructions for right after the damage
/// (CR 615.5): in CR 120.4d's example, Awe Strike's is part of the damage event, as what
/// lifelink has players gain is (CR 120.3f), which a life floor looks at the whole of.
pub fn take_prevention_gains(g: &Game, followups: &mut Vec<(Ctx, Effect)>) -> Vec<(PlayerId, i64)> {
    /// Who gains how much life, if that's what `e` does.
    fn gain<'a>(g: &Game, e: &'a Effect, ctx: &Ctx) -> Option<(&'a PlayerRef, &'a Value)> {
        match e {
            Effect::GainLife { who, n } => Some((who, n)),
            // "If damage from a black source is prevented this way, you gain that much life."
            // (Shadowbane)
            Effect::If { cond, then, .. } if g.eval_cond(cond, ctx) => gain(g, then, ctx),
            _ => None,
        }
    }
    let mut gains = Vec::new();
    followups.retain(|(ctx, e)| {
        let Some((who, n)) = gain(g, e, ctx) else {
            return true;
        };
        let k = i64::from(g.eval_value(n, ctx).max(0));
        let times = crate::draw_rules::times_named(g, who, ctx);
        gains.extend((g.eval_players(who, ctx).into_iter()).map(|p| {
            let times = crate::draw_rules::times_of(&times, p);
            (p, k * i64::from(times))
        }));
        false
    });
    gains
}

/// Whether a cost's life payments can all be made, one after another (CR 119.4, 601.2h:
/// partial payments aren't allowed): a cost with several, each of another cost ("As an
/// additional cost to cast this spell, pay 3 life" with Liesa, Shroud of Dusk's commander tax
/// or a cost increase in life), can be paid only if each payment can be made from the life
/// total the earlier ones left, with what replaces paying life ("exile that many cards from
/// the top of your library instead", Ashiok, Wicked Manipulator) applied to them as they would
/// be. (Life one cost asks for several times, as Liesa's does, is one payment of the total;
/// register `commander-tax-in-life-one-payment`.) They're paid in any order: one in which they
/// can all be paid is enough. `gained`: the life `p` gains first
/// ([`crate::cost_needs::life_gained_meanwhile`]). If that's none, each payment on its own is
/// checked with the cost's other parts.
pub fn life_payments_payable(
    g: &Game,
    p: PlayerId,
    cost: &crate::ability::Cost,
    ctx: &crate::eval::Ctx,
    gained: u32,
) -> bool {
    let amounts: Vec<u32> = cost
        .parts
        .iter()
        .filter_map(|part| match part {
            crate::ability::CostPart::PayLife(v) => Some(g.eval_value(v, ctx).max(0) as u32),
            _ => None,
        })
        .filter(|n| *n > 0)
        .collect();
    if amounts.len() < 2 && gained == 0 {
        return true;
    }
    if payable_in_order(g, p, &amounts, ctx, gained) {
        return true;
    }
    order_matters(g, p, &amounts)
        && distinct(&amounts)
            .into_iter()
            .any(|n| payable_with_first(g, p, &amounts, n, ctx, gained))
}

/// How many payments of life may be ordered by looking at every order of them; of more, only
/// the greatest first, once the first is chosen.
const ORDERED: usize = 5;

/// Whether the order in which `p` makes these payments of life can change what happens: something
/// replaces a payment ("exile that many cards from the top of your library instead") but wouldn't
/// replace them all.
fn order_matters(g: &Game, p: PlayerId, amounts: &[u32]) -> bool {
    let paid = || amounts.iter().copied().filter(|n| *n > 0);
    let least = paid().min().unwrap_or(0);
    let all = paid().fold(0u32, |a, n| a.saturating_add(n));
    paid().any(|n| n != least)
        && crate::kw::replaces_paying_life(g, p, least)
        && !crate::kw::replaces_paying_life(g, p, all)
}

/// The amounts, each once, in the order they come in.
fn distinct(amounts: &[u32]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for n in amounts {
        if !out.contains(n) {
            out.push(*n);
        }
    }
    out
}

/// Whether the payments can all be made in some order that starts with one of `first`.
fn payable_with_first(
    g: &Game,
    p: PlayerId,
    amounts: &[u32],
    first: u32,
    ctx: &crate::eval::Ctx,
    gained: u32,
) -> bool {
    /// Whether `ok` of an order that starts with `made` and goes on with `rest`.
    fn any_order(made: &mut Vec<u32>, rest: &[u32], ok: &dyn Fn(&[u32]) -> bool) -> bool {
        if rest.is_empty() {
            return ok(made);
        }
        distinct(rest).into_iter().any(|n| {
            made.push(n);
            let done = any_order(made, &without(rest, n), ok);
            made.pop();
            done
        })
    }
    let mut rest = without(amounts, first);
    let ok = |order: &[u32]| payable_in_order(g, p, order, ctx, gained);
    if rest.len() >= ORDERED {
        rest.sort_by_key(|n| std::cmp::Reverse(*n));
        rest.insert(0, first);
        return ok(&rest);
    }
    any_order(&mut vec![first], &rest, &ok)
}

/// `amounts` without one `n`.
fn without(amounts: &[u32], n: u32) -> Vec<u32> {
    let mut rest = amounts.to_vec();
    if let Some(i) = rest.iter().position(|x| *x == n) {
        rest.remove(i);
    }
    rest
}

/// Which of the payments of life `amounts` that a cost still has (all of them, in the order
/// written) `p` makes first (CR 601.2h; register `life-payments-of-a-cost-in-the-order-chosen`).
/// They're asked where the order matters, among those after which the others can be paid; by
/// default it's the greatest payment that's replaced.
pub(crate) fn next_life_payment(
    g: &mut Game,
    p: PlayerId,
    amounts: &[u32],
    src: Option<ObjectId>,
    ctx: &crate::eval::Ctx,
) -> usize {
    if amounts.len() < 2 || !order_matters(g, p, amounts) {
        return 0;
    }
    let mut firsts = distinct(amounts);
    firsts.retain(|n| *n > 0 && payable_with_first(g, p, amounts, *n, ctx, 0));
    let replaced = |n: &u32| crate::kw::replaces_paying_life(g, p, *n);
    let most = firsts.iter().copied().filter(replaced).max();
    let default = firsts.iter().position(|n| Some(*n) == most).unwrap_or(0);
    let options = firsts.iter().map(|n| format!("Pay {n} life first"));
    let options: Vec<String> = options.collect();
    let prompt = "Which payment of life do you make first?";
    let chosen = g.ask_option_or(p, src, prompt, options, default);
    let first = firsts.get(chosen);
    first.map_or(0, |n| amounts.iter().position(|x| x == n).unwrap_or(0))
}

/// Whether `p` can make these payments of life in this order, once they've gained `gained` life.
fn payable_in_order(
    g: &Game,
    p: PlayerId,
    amounts: &[u32],
    ctx: &crate::eval::Ctx,
    gained: u32,
) -> bool {
    // Paid in a copy of the game, which is then dropped.
    let mut sim = g.clone();
    sim.players[p.idx()].life = sim.player(p).life.saturating_add(gained as i32);
    share_team_life(&mut sim, p);
    let passive = |_| Box::new(crate::decision::PassiveAgent) as Box<dyn crate::decision::Agent>;
    sim.set_agents(g.players.iter().map(passive).collect());
    let mut pay = |n: u32| sim.may_pay_life_for_cost(p, n, ctx) && sim.pay_life(p, n);
    crate::costs_export::untracked(|| {
        crate::replace_log::unlogged(|| amounts.iter().all(|n| pay(*n)))
    })
}
