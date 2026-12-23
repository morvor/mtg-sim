//! Which player "defending player" means (CR 508.5, 508.5a, 802.2a, 805.10e): the player the
//! attacking creature a spell or ability refers to is attacking ([`Game::defending_player_for`]).
//! Two things follow in a game with several defending players:
//!
//! - "If a spell or ability could apply to multiple attacking creatures, the appropriate
//!   defending player is individually determined for each of those attacking creatures":
//!   [`per_attacker`] makes the condition of a restriction ("Each creature you control can't be
//!   blocked as long as defending player controls an artifact land", Tanglewalker) part of which
//!   creatures it applies to, instead of checking it once for the ability. (Restrictions on
//!   what a creature can attack are about the player it would attack:
//!   [`Restriction::CantAttackPlayer`].)
//! - "If there are multiple defending players that could be chosen, the controller of the
//!   spell or ability chooses one", when no attacking creature says which it is: by choosing a
//!   target ([`Game::is_defending_player`]: "target creature defending player controls",
//!   Yare), or, for "Activate only if defending player controls a snow land" (Arcum's Sleigh),
//!   one for whom the condition is true ([`condition_holds`]).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::types::*;

/// The defending player the controller of the ability chose ([`condition_holds`]).
const CHOSEN_DEFENDER: Var = vars::USER + 31_403;

/// The attacking creatures a restriction on blocking them is about.
fn attackers(r: &mut Restriction) -> Option<&mut Filter> {
    match r {
        Restriction::CantBeBlocked(f)
        | Restriction::MustBeBlocked(f)
        | Restriction::MustBeBlockedByAll(f)
        | Restriction::CantBeBlockedBy { attacker: f, .. }
        | Restriction::MustBeBlockedBy { attacker: f, .. }
        | Restriction::MinBlockers { attacker: f, .. }
        | Restriction::MinBlockersCounted { attacker: f, .. }
        | Restriction::MaxBlockedBy { attacker: f, .. }
        | Restriction::BlockerCountRequirement { attacker: f, .. } => Some(f),
        _ => None,
    }
}

/// Whether a condition refers to the defending player.
fn names_defending_player(c: &Condition) -> bool {
    serde_json::to_string(c).is_ok_and(|s| s.to_lowercase().contains("defending"))
}

/// The restriction `r` of a static ability with the condition `c`, checked for each
/// attacking creature it could apply to: with several defending players, if it can apply to
/// creatures other than the ability's source and `c` is about the defending player.
pub(crate) fn per_attacker(g: &Game, c: &Condition, r: &Restriction) -> Option<Restriction> {
    if g.combat.as_ref()?.defending_players.len() < 2 {
        return None;
    }
    let mut r = r.clone();
    let f = attackers(&mut r)?;
    if matches!(f, Filter::Source) || !names_defending_player(c) {
        return None;
    }
    // The condition is checked with the creature as `vars::TESTED`, whose defending player
    // it means.
    *f = Filter::and(vec![f.clone(), Filter::History(Box::new(c.clone()))]);
    Some(r)
}

/// Whether the restriction `r` on blocking applies to an attacking creature.
pub(crate) fn applies(g: &Game, r: &Restriction, ctx: &Ctx) -> bool {
    attackers(&mut r.clone()).is_some_and(|f| g.attackers().iter().any(|a| g.matches(*a, f, ctx)))
}

/// Whether the condition `c` for activating an ability holds: with several defending
/// players it could be about, if it does for one its controller can choose (CR 508.5a).
pub(crate) fn condition_holds(g: &Game, c: &Condition, ctx: &Ctx) -> bool {
    if g.eval_cond(c, ctx) {
        return true;
    }
    let Some(others) = g.combat.as_ref().and_then(|c| c.defending_players.get(1..)) else {
        return false;
    };
    !others.is_empty()
        && names_defending_player(c)
        && g.attacked_by_subject(ctx).is_none()
        && others.iter().any(|p| {
            let mut ctx = ctx.clone();
            ctx.set_var(CHOSEN_DEFENDER, vec![Entity::Player(*p)]);
            g.eval_cond(c, &ctx)
        })
}

impl Game {
    /// The player attacked by the creature a reference to the defending player is about (CR
    /// 508.5), or the defending player already chosen.
    fn attacked_by_subject(&self, ctx: &Ctx) -> Option<PlayerId> {
        if let Some(Entity::Player(p)) = ctx.vars.get(&CHOSEN_DEFENDER).and_then(|v| v.first()) {
            return Some(*p);
        }
        let combat = self.combat.as_ref()?;
        // An ability that refers to both an attacking creature (the one whose attack
        // triggered it, "whenever a creature you control attacks") and a defending player
        // means the player that creature is attacking (CR 802.2a, 805.10e).
        let event = ctx.event.as_ref();
        let triggering = event.and_then(|e| e.object);
        // Or that creature is the one that dealt the damage that triggered the ability
        // ("whenever equipped creature deals damage to a blocking creature").
        let dealt = event.and_then(|e| e.other);
        // So does a continuous effect on an attacking creature ("If that creature is
        // attacking, X is the number of snow lands defending player controls"): the player
        // the creature it's applied to is attacking, determined for each attacking
        // creature it applies to (CR 508.5, 508.5a), as for each a condition tests.
        let subject = |v: Var| ctx.var_objects(v).first().copied();
        // Of an Aura or Equipment, the creature it's attached to ("whenever enchanted
        // creature deals combat damage to defending player").
        let host = ctx.source.and_then(|s| match self.obj(s).attached_to {
            Some(Entity::Object(o)) => Some(o),
            _ => None,
        });
        [
            triggering,
            dealt,
            subject(vars::AFFECTED),
            subject(vars::TESTED),
            ctx.source,
            host,
        ]
        .into_iter()
        .flatten()
        .find_map(|o| combat.defending_player_of(self, o))
    }

    /// Defending player relative to the source (CR 508.5): of an ability that refers to
    /// both an attacking creature and a defending player, the player that creature is (or
    /// was, once it's removed from combat) attacking (CR 508.5, 802.2a, 805.10e).
    pub fn defending_player_for(&self, ctx: &Ctx) -> Option<PlayerId> {
        self.attacked_by_subject(ctx).or_else(|| {
            let combat = self.combat.as_ref()?;
            combat.defending_players.first().copied()
        })
    }

    /// Whether `p` is the defending player: for a target ("target creature defending player
    /// controls") that no attacking creature says more about, any of them, since the
    /// controller of the spell or ability chooses one (CR 508.5a).
    pub(crate) fn is_defending_player(&self, p: PlayerId, ctx: &Ctx) -> bool {
        match self.attacked_by_subject(ctx) {
            None if ctx.target_legality => self
                .combat
                .as_ref()
                .is_some_and(|c| c.defending_players.contains(&p)),
            _ => self.defending_player_for(ctx) == Some(p),
        }
    }
}
