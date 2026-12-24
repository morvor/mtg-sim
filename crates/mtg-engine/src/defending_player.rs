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
//!   Yare; that player is remembered, [`choose_with_targets`]), or, for "Activate only if
//!   defending player controls a snow land" (Arcum's Sleigh), one for whom the condition is
//!   true ([`condition_holds`]). Otherwise the player is chosen as the spell or ability
//!   resolves ([`choose_as_it_resolves`]: Kusari-Gama's equipped creature isn't attacking).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::{ChosenMode, StackInfo};
use crate::types::*;

/// Key in `StackInfo::chosen_values` recording the defending player the controller of a spell
/// or ability chose with its targets ([`choose_with_targets`]).
const DEFENDER_KEY: u16 = u16::MAX - 1;

/// The defending player the controller of the ability chose ([`condition_holds`]).
const CHOSEN_DEFENDER: Var = vars::USER + 31_403;

/// The defending player the controller of the resolving spell or ability chose
/// ([`choose_as_it_resolves`]): the one it means where no attacking creature says which.
const DEFENDER_WITHOUT_ATTACKER: Var = vars::USER + 31_404;

/// Whether an effect refers to "defending player" itself: not in an ability it gives something,
/// which chooses for itself, or in what it changes about each of several creatures ("Each
/// attacking creature gets +1/+0 until end of turn for each nonbasic land defending player
/// controls."), where the creature says which it is.
fn means_one_defending_player(v: &serde_json::Value) -> bool {
    use serde_json::Value as J;
    let named = |s: &str| {
        s == "Defending"
            || s.contains("DefendingPlayer")
            || s == crate::kw::basic_effects::CLASH_WITH_DEFENDING_PLAYER
    };
    match v {
        J::String(s) => named(s),
        J::Array(v) => v.iter().any(means_one_defending_player),
        J::Object(m) => m.iter().any(|(k, v)| {
            !matches!(k.as_str(), "text" | "mods" | "abilities" | "AddAbility")
                && (named(k) || means_one_defending_player(v))
        }),
        _ => false,
    }
}

/// Has the controller of the resolving spell or ability choose which defending player it
/// means, when there are several and neither an attacking creature it refers to nor its targets
/// say which (CR 508.5a, 608.2d).
pub(crate) fn choose_as_it_resolves(
    g: &mut Game,
    body: &Body,
    chosen: &[ChosenMode],
    ctx: &mut Ctx,
) {
    let players = match g.combat.as_ref() {
        Some(c) if c.defending_players.len() > 1 => c.defending_players.clone(),
        _ => return,
    };
    if ctx.vars.contains_key(&DEFENDER_WITHOUT_ATTACKER) || g.attacked_by_subject(ctx).is_some() {
        return;
    }
    let refers = |e: &Effect| serde_json::to_value(e).is_ok_and(|v| means_one_defending_player(&v));
    let named = refers(&body.effect)
        || body.modal.as_ref().is_some_and(|m| {
            let mode = |cm: &ChosenMode| m.modes.get(cm.mode?);
            chosen.iter().filter_map(mode).any(|m| refers(&m.effect))
        });
    if !named {
        return;
    }
    let players: Vec<Entity> = players
        .into_iter()
        .filter(|p| g.player(*p).in_game())
        .map(Entity::Player)
        .collect();
    let pick = match players.as_slice() {
        [] => return,
        [one] => vec![*one],
        _ => g.ask_entities(
            ctx.controller,
            ctx.source,
            "Choose the defending player this refers to",
            players,
            1,
            1,
        ),
    };
    ctx.set_var(DEFENDER_WITHOUT_ATTACKER, pick);
}

/// Which defending player the controller of the spell or ability `id` chose by choosing
/// `targets` for `spec`, when there are several and no attacking creature says which it means
/// (CR 508.5a, 802.2a): the one with whom they're legal. It's that player from then on, for
/// the spell's other targets, as its targets' legality is checked again (CR 608.2b) and in its
/// effects.
pub(crate) fn choose_with_targets(
    g: &mut Game,
    spec: &TargetSpec,
    targets: &[Entity],
    ctx: &mut Ctx,
    id: ObjectId,
) {
    let several = g
        .combat
        .as_ref()
        .is_some_and(|c| c.defending_players.len() > 1);
    if !several || targets.is_empty() || g.attacked_by_subject(ctx).is_some() {
        return;
    }
    if !serde_json::to_string(spec).is_ok_and(|s| s.to_lowercase().contains("defending")) {
        return;
    }
    let players = g.combat.as_ref().map(|c| c.defending_players.clone());
    let chosen = players.into_iter().flatten().find(|p| {
        let mut ctx = ctx.clone();
        ctx.set_var(CHOSEN_DEFENDER, vec![Entity::Player(*p)]);
        targets
            .iter()
            .all(|t| g.is_legal_target(spec, *t, &ctx, id))
    });
    if let Some(p) = chosen {
        ctx.set_var(CHOSEN_DEFENDER, vec![Entity::Player(p)]);
        if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
            si.chosen_values.insert(DEFENDER_KEY, i64::from(p.0));
        }
    }
}

/// The defending player chosen so far ([`choose_with_targets`]).
pub(crate) fn chosen(ctx: &Ctx) -> Option<Vec<Entity>> {
    ctx.vars.get(&CHOSEN_DEFENDER).cloned()
}

/// [`choose_with_targets`] for all the targets `out` of the slots `specs`, one of which was
/// replaced (a Flagbearer must be chosen, CR 601.2c): the player chosen with the one that was
/// isn't chosen, only one chosen `before` these slots.
pub(crate) fn choose_again(
    g: &mut Game,
    specs: &[TargetSpec],
    out: &[Vec<Entity>],
    before: Option<Vec<Entity>>,
    ctx: &mut Ctx,
    id: ObjectId,
) {
    if before.is_some() {
        return;
    }
    ctx.vars.remove(&CHOSEN_DEFENDER);
    if let Some(si) = g.objects[id.0 as usize].stack.as_mut() {
        si.chosen_values.remove(&DEFENDER_KEY);
    }
    for (spec, targets) in specs.iter().zip(out) {
        choose_with_targets(g, spec, targets, ctx, id);
    }
}

/// Has `ctx` mean the defending player chosen with the targets of a spell or ability on the
/// stack ([`choose_with_targets`]).
pub(crate) fn chosen_before(si: &StackInfo, ctx: &mut Ctx) {
    if let Some(p) = si.chosen_values.get(&DEFENDER_KEY) {
        ctx.set_var(CHOSEN_DEFENDER, vec![Entity::Player(PlayerId(*p as u8))]);
    }
}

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
        // An ability that refers to both an attacking creature and a defending player means
        // the player that creature is (or was, once it's removed from combat) attacking (CR
        // 508.5, 802.2a, 805.10e).
        let event = ctx.event.as_ref();
        let subject = |v: Var| ctx.var_objects(v).first().copied();
        [
            // The one whose attack triggered the ability ("whenever a creature you control
            // attacks").
            event.and_then(|e| e.object),
            // The one that dealt the damage that triggered it ("whenever equipped creature
            // deals damage to a blocking creature").
            event.and_then(|e| e.other),
            // The attacking creature a continuous effect applies to ("If that creature is
            // attacking, X is the number of snow lands defending player controls"),
            // determined for each attacking creature it applies to (CR 508.5a), as for each
            // a condition tests.
            subject(vars::AFFECTED),
            subject(vars::TESTED),
            ctx.source,
            // Of an Aura or Equipment, the creature it's attached to ("whenever enchanted
            // creature deals combat damage to defending player").
            ctx.source.and_then(|s| match self.obj(s).attached_to {
                Some(Entity::Object(o)) => Some(o),
                _ => None,
            }),
        ]
        .into_iter()
        .flatten()
        .find_map(|o| combat.defending_player_of(self, o))
    }

    /// Defending player relative to the source (CR 508.5).
    pub fn defending_player_for(&self, ctx: &Ctx) -> Option<PlayerId> {
        self.attacked_by_subject(ctx).or_else(|| {
            let combat = self.combat.as_ref()?;
            let chosen = ctx.vars.get(&DEFENDER_WITHOUT_ATTACKER);
            chosen
                .and_then(|v| v.first()?.player())
                .or_else(|| combat.defending_players.first().copied())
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
