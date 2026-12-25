//! Life totals (CR 119): starting life totals in each variant (CR 119.1a–e), the shared
//! life total of a Two-Headed Giant team (CR 810.4, 810.9), and exchanging life totals
//! (CR 119.7, 119.8).

/// `Event::Custom` name of a player paying life (CR 119.4), with the amount paid:
/// "whenever you pay life".
pub const PAID_LIFE: &str = "pay life";

use crate::game::{Game, Variant};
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
    for (p, from, to) in [(a, la, lb), (b, lb, la)] {
        if to > from {
            g.gain_life(p, (to - from) as u32);
        } else if to < from {
            g.lose_life(p, (from - to) as u32);
        }
    }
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

/// The life each player gains as part of a damage event (CR 120.4d), given the event's
/// replaced damage (`finals`) and the prevention effects' instructions that happen right
/// after it (CR 615.5): lifelink (CR 120.3f, 702.15b) and "you gain life equal to the
/// damage prevented this way". A life floor looks at the whole event.
pub fn damage_event_gains(
    g: &Game,
    finals: &[crate::replacement::ReplEvent],
    followups: &[(crate::eval::Ctx, crate::ability::Effect)],
) -> Vec<(PlayerId, u32)> {
    let mut out = Vec::new();
    for e in finals {
        if let crate::replacement::ReplEvent::Damage { source, amount, .. } = e {
            let src = g.obj(*source);
            if *amount > 0 && src.has_keyword(crate::keywords::KeywordKind::Lifelink) {
                out.push((src.controller, *amount));
            }
        }
    }
    for (ctx, e) in followups {
        if let crate::ability::Effect::GainLife { who, n } = e {
            let k = g.eval_value(n, ctx).max(0) as u32;
            for p in g.eval_players(who, ctx) {
                out.push((p, k));
            }
        }
    }
    // A player who can't gain life gains none as part of the event, so it
    // doesn't keep their life total from going below a floor. Replacement effects that
    // would modify the gain itself (Boon Reflection) aren't applied here: they apply
    // when the gain happens, so the floor sees the unmodified amount.
    out.retain(|(p, n)| *n > 0 && g.player(*p).in_game() && !g.cant_gain_life(*p));
    out
}

/// Whether a cost's life payments can all be made, one after another (CR 119.4, 601.2h:
/// partial payments aren't allowed): a cost with several, each of another cost ("As an
/// additional cost to cast this spell, pay 3 life" with Liesa, Shroud of Dusk's commander tax
/// or a cost increase in life), can be paid only if each payment can be made from the life
/// total the earlier ones left, with what replaces paying life ("exile that many cards from
/// the top of your library instead", Ashiok, Wicked Manipulator) applied to them as they would
/// be. (Life one cost asks for several times, as Liesa's does, is one payment of the total;
/// register `commander-tax-in-life-one-payment`.) `gained`: the life `p` gains first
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
    // Paid in a copy of the game, which is then dropped.
    let mut sim = g.clone();
    sim.players[p.idx()].life = sim.player(p).life.saturating_add(gained as i32);
    share_team_life(&mut sim, p);
    amounts
        .into_iter()
        .all(|n| sim.may_pay_life_for_cost(p, n, ctx) && sim.pay_life(p, n))
}
