//! Rule-modifying effects ([`GameRule`]): the active ones and the queries the engine makes
//! of them where it applies the rules they change.
//!
//! `layers.rs` (`collect_statics`) gathers them into `g.statics.rules`: static abilities'
//! [`StaticEffect::Rule`] (their conditions checked there, CR 604) and resolved effects'
//! [`PlayerModification::Rule`] for each player they affect (their conditions checked
//! there too). Each entry's filters are evaluated relative to its source and player
//! ([`ActiveRule::ctx`]). See [`GameRule`] for adding a rule.

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::object::StackKind;
use crate::types::{counters, CardType, ColorSet, Entity, ObjectId, PlayerId};

/// An active rule-modifying effect.
#[derive(Clone, Debug)]
pub struct ActiveRule {
    /// The static ability's object, or the source of the resolved effect.
    pub source: ObjectId,
    /// The static ability's controller, or the player the resolved effect affects: "you"
    /// in the rule's filters.
    pub player: PlayerId,
    pub rule: GameRule,
    /// The resolved player effect it comes from (its id), if any.
    pub effect: Option<u32>,
    /// "The next time ...": it ends the first time it applies.
    pub once: bool,
}

impl ActiveRule {
    /// The context its filters are evaluated in.
    pub fn ctx(&self) -> Ctx {
        Ctx::new(Some(self.source), self.player)
    }
}

/// The active rules.
pub fn active(g: &Game) -> impl Iterator<Item = &ActiveRule> {
    g.statics.rules.iter()
}

/// Whether an active rule `pick` selects (its filter) matches the object `o`.
fn any_matches(g: &Game, o: ObjectId, pick: impl Fn(&GameRule) -> Option<&Filter>) -> bool {
    active(g).any(|r| pick(&r.rule).is_some_and(|f| g.matches(o, f, &r.ctx())))
}

/// Whether an active rule `pick` selects (its player filter) matches the player `p`.
fn any_player(g: &Game, p: PlayerId, pick: impl Fn(&GameRule) -> Option<&PlayerFilter>) -> bool {
    active(g).any(|r| pick(&r.rule).is_some_and(|f| g.player_filter_matches(f, p, &r.ctx())))
}

/// Locks a resolved effect's rule onto the objects and players it names as the effect
/// begins (targets, "that creature": CR 608.2h, 611.2c).
pub fn lock(g: &Game, m: &mut PlayerModification, ctx: &Ctx) {
    if let PlayerModification::AdditionalTriggers(x) = m {
        *x = crate::prevention::lock_filter(g, x, ctx);
        return;
    }
    let PlayerModification::Rule { rule, .. } = m else {
        return;
    };
    let f = |x: &mut Filter| *x = crate::prevention::lock_filter(g, x, ctx);
    let pf = |x: &mut PlayerFilter| *x = crate::prevention::lock_players(g, x, ctx);
    match rule {
        GameRule::CantBeAttacked(x)
        | GameRule::AttacksWithoutTapping(x)
        | GameRule::LethalDamageByPower(x)
        | GameRule::LethalDamageOnlyFromOneSource(x)
        | GameRule::ColorlessDamageSources(x)
        | GameRule::CountersCantBeRemoved { from: x, .. }
        | GameRule::SurvivesZeroLoyalty(x)
        | GameRule::DamageLeavesOneLoyalty(x)
        | GameRule::AdaptsAsThoughNoCounters(x)
        | GameRule::ExtraLoyaltyActivation(x)
        | GameRule::NegativePowerAssignsAsPositive(x)
        | GameRule::AssignsCombatDamageOf(x)
        | GameRule::AssignsCombatDamageAmong { what: x, .. }
        | GameRule::TappedForPowerAs { who: x, .. } => f(x),
        GameRule::CantBeCounteredBy { what, by } => {
            f(what);
            f(by);
        }
        GameRule::CantBeTargetedByOnly { what, .. }
        | GameRule::MinimumSpellCost { what, .. }
        | GameRule::CastOnlyFromOwn { what, .. } => f(what),
        GameRule::CantCastSharingColorWithLastSpell(x)
        | GameRule::SearchFoundExiled { searchers: x } => pf(x),
        GameRule::SpendAnyTypeForOneSpell => {}
        GameRule::TapForManaOthers { what, .. } | GameRule::CastWhileSearching(what) => f(what),
        // "Until that player's next turn": counted from the turns the player whose hand
        // the card is in had taken as the effect began.
        GameRule::RevealedAndUnplayable { what, turns } => {
            f(what);
            if let Filter::Objects(v) = what {
                if let Some(crate::object::Zone::Hand(p)) =
                    v.first().and_then(|o| g.try_obj(*o)).map(|o| o.zone)
                {
                    *turns = g.player(p).turns_taken;
                }
            }
        }
        // "Only one more": counted from the spells cast so far this turn.
        GameRule::OnlyMoreSpellsThisTurn { after, .. } => {
            *after = g.history.spells_cast.len() as u32;
        }
        GameRule::DamageAsThoughInfect(x)
        | GameRule::DrawFromBottom(x)
        | GameRule::RevealsDrawnCards(x) => pf(x),
        GameRule::MaxVenturesPerTurn { who, .. } => pf(who),
        GameRule::PlayersCantBeAttacked { who, except } => {
            pf(who);
            if let Some(x) = except {
                f(x);
            }
        }
        GameRule::CommanderTaxInLife { .. } | GameRule::BlockersByRandomPiles => {}
    }
}

/// Whether the permanent `o` can't be attacked ([`GameRule::CantBeAttacked`]).
pub fn cant_be_attacked(g: &Game, o: ObjectId) -> bool {
    any_matches(g, o, |r| match r {
        GameRule::CantBeAttacked(f) => Some(f),
        _ => None,
    })
}

/// Whether `attacker` can't be declared as attacking the player `p`
/// ([`GameRule::PlayersCantBeAttacked`], CR 508.1c).
pub fn player_cant_be_attacked_by(g: &Game, p: PlayerId, attacker: ObjectId) -> bool {
    active(g).any(|r| match &r.rule {
        GameRule::PlayersCantBeAttacked { who, except } => {
            let ctx = r.ctx();
            g.player_filter_matches(who, p, &ctx)
                && except
                    .as_ref()
                    .is_none_or(|f| !g.matches(attacker, f, &ctx))
        }
        _ => false,
    })
}

/// Whether attacking doesn't cause `attacker` to tap ([`GameRule::AttacksWithoutTapping`],
/// CR 508.1f).
pub fn attacks_without_tapping(g: &Game, attacker: ObjectId) -> bool {
    any_matches(g, attacker, |r| match r {
        GameRule::AttacksWithoutTapping(f) => Some(f),
        _ => None,
    })
}

/// The number damage marked on `creature` is checked against for lethal damage (CR 120.6,
/// 704.5g, 702.19b): its toughness, or its power under [`GameRule::LethalDamageByPower`].
pub fn lethal_damage_basis(g: &Game, creature: ObjectId) -> i32 {
    let by_power = any_matches(g, creature, |r| match r {
        GameRule::LethalDamageByPower(f) => Some(f),
        _ => None,
    });
    let o = g.obj(creature);
    if by_power {
        o.power()
    } else {
        o.toughness()
    }
}

/// Whether `creature`, with lethal damage marked on it, isn't destroyed by it
/// ([`GameRule::LethalDamageOnlyFromOneSource`]: no single source's damage marked on it is
/// lethal). Only marked damage counts (CR 120.6): not damage from a source with wither or
/// infect (CR 120.3d), nor damage removed since (regeneration, CR 701.19a; healing, 701.69a).
pub fn survives_lethal_damage(g: &Game, creature: ObjectId) -> bool {
    let applies = any_matches(g, creature, |r| match r {
        GameRule::LethalDamageOnlyFromOneSource(f) => Some(f),
        _ => None,
    });
    applies
        && (g.obj(creature).most_damage_from_one_source() as i32)
            < lethal_damage_basis(g, creature).max(1)
}

/// Whether damage dealt to `p` is dealt as though its source had infect
/// ([`GameRule::DamageAsThoughInfect`], CR 120.3b, 702.90b).
pub fn damage_as_though_infect(g: &Game, p: PlayerId) -> bool {
    any_player(g, p, |r| match r {
        GameRule::DamageAsThoughInfect(f) => Some(f),
        _ => None,
    })
}

/// Whether `source`, as a source of damage, matches `f`: a source a
/// [`GameRule::ColorlessDamageSources`] rule applies to is colorless for it (prevention,
/// replacement and protection look at the damage's source).
pub fn damage_source_matches(g: &Game, source: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    let colorless = any_matches(g, source, |r| match r {
        GameRule::ColorlessDamageSources(f) => Some(f),
        _ => None,
    });
    if !colorless {
        return g.matches(source, f, ctx);
    }
    let mut chars = g.obj(source).chars.clone();
    chars.colors = ColorSet::NONE;
    crate::casting::matches_with_chars(g, source, &chars, f, ctx)
}

/// Whether `source` is what `f` describes as what would deal damage ("if a creature you control
/// would deal damage"), see [`damage_source_matches`].
pub fn is_replaced_source(g: &Game, source: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    damage_source_matches(g, source, f, ctx)
        && (g.obj(source).on_battlefield()
            || damage_source_matches(g, source, &not_a_permanent(f), ctx))
}

/// `Filter::Custom` name: the description of a source of damage says "source" ("artifact sources
/// you control"), so that it means one in any zone (CR 109.2c), not a permanent.
pub const A_SOURCE: &str = "described as a source";

/// The description `f` of what deals damage, for something that isn't a permanent: a card type or
/// subtype in it without the word "card", "spell" or "source" means a permanent (CR 109.2), so it
/// describes none. An Archer card channeled from a hand isn't "an Archer", nor is a kindred spell
/// with that subtype (Greatbow Doyen's ruling). A particular object can be anything.
fn not_a_permanent(f: &Filter) -> Filter {
    match f {
        Filter::Type(t) if t.is_permanent_type() => Filter::Or(vec![]),
        Filter::Subtype(_) => Filter::Or(vec![]),
        Filter::Or(v) => Filter::Or(v.iter().map(not_a_permanent).collect()),
        Filter::And(v)
            if !v.iter().any(|x| match x {
                Filter::Spell | Filter::SpellOnStack | Filter::Card => true,
                Filter::InZone(_) | Filter::In(_) => true,
                Filter::Custom(n) => n == A_SOURCE,
                _ => false,
            }) =>
        {
            Filter::And(v.iter().map(not_a_permanent).collect())
        }
        _ => f.clone(),
    }
}

/// Marks the description of a source of damage that says "source", if that matters.
pub(crate) fn said_to_be_a_source(f: Filter) -> Filter {
    if format!("{:?}", not_a_permanent(&f)) == format!("{f:?}") {
        return f;
    }
    Filter::and(vec![f, Filter::Custom(A_SOURCE.into())])
}

/// Whether `source`, which dealt damage, is what `f` describes ("whenever a creature deals
/// damage").
pub fn is_described_source(g: &Game, source: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
    g.matches(source, f, ctx)
        && (g.obj(source).on_battlefield() || g.matches(source, &not_a_permanent(f), ctx))
}

/// Whether counters of `kind` can't be removed from `target`
/// ([`GameRule::CountersCantBeRemoved`]).
pub fn counters_cant_be_removed(g: &Game, target: Entity, kind: &str) -> bool {
    let Entity::Object(o) = target else {
        return false;
    };
    g.is_live(o)
        && active(g).any(|r| {
            matches!(&r.rule, GameRule::CountersCantBeRemoved { kind: k, from }
                if k.as_str() == kind && g.matches(o, from, &r.ctx()))
        })
}

/// Whether the planeswalker `pw` isn't put into its owner's graveyard for having 0 loyalty
/// ([`GameRule::SurvivesZeroLoyalty`], CR 704.5i).
pub fn keeps_zero_loyalty_planeswalker(g: &Game, pw: ObjectId) -> bool {
    any_matches(g, pw, |r| match r {
        GameRule::SurvivesZeroLoyalty(f) => Some(f),
        _ => None,
    })
}

/// Whether the spell `id` can't be countered by `cause`, the spell or ability that would
/// counter it ([`GameRule::CantBeCounteredBy`], checked as it would counter).
pub fn cant_be_countered_by(g: &Game, id: ObjectId, cause: Option<ObjectId>) -> bool {
    let Some(c) = cause.filter(|c| g.try_obj(*c).is_some()) else {
        return false;
    };
    active(g).any(|r| {
        matches!(&r.rule, GameRule::CantBeCounteredBy { what, by }
            if g.matches(id, what, &r.ctx()) && g.matches(c, by, &r.ctx()))
    })
}

/// The life `card` has its controller pay for each previous cast from the command zone
/// rather than {2} ([`GameRule::CommanderTaxInLife`], CR 903.8): the card's own ability,
/// which functions wherever it is.
pub fn commander_tax_in_life(g: &Game, card: ObjectId) -> Option<u32> {
    g.obj(card)
        .chars
        .abilities
        .iter()
        .find_map(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::Rule(GameRule::CommanderTaxInLife { life }) => Some(*life),
                _ => None,
            },
            _ => None,
        })
}

/// Whether `p` draws cards from the bottom of their library ([`GameRule::DrawFromBottom`],
/// CR 121.1).
pub fn draws_from_bottom(g: &Game, p: PlayerId) -> bool {
    any_player(g, p, |r| match r {
        GameRule::DrawFromBottom(f) => Some(f),
        _ => None,
    })
}

/// The source of a rule that has `p` reveal each card they draw
/// ([`GameRule::RevealsDrawnCards`]), if any applies.
pub fn reveals_drawn_cards(g: &Game, p: PlayerId) -> Option<ObjectId> {
    active(g).find_map(|r| match &r.rule {
        GameRule::RevealsDrawnCards(f) if g.player_filter_matches(f, p, &r.ctx()) => Some(r.source),
        _ => None,
    })
}

/// How many loyalty counters `n` damage removes from the planeswalker `pw` (CR 120.3c):
/// all but one of them if it would remove them all and a
/// [`GameRule::DamageLeavesOneLoyalty`] rule applies to it.
pub fn loyalty_removed_by_damage(g: &Game, pw: ObjectId, n: u32) -> u32 {
    let have = g.obj(pw).counter(counters::LOYALTY);
    if n == 0 || n < have {
        return n;
    }
    let applies = g.obj(pw).is(CardType::Planeswalker)
        && any_matches(g, pw, |r| match r {
            GameRule::DamageLeavesOneLoyalty(f) => Some(f),
            _ => None,
        });
    if applies {
        have.saturating_sub(1)
    } else {
        n
    }
}

/// How many times `p` has ventured into the dungeon this turn (a venture marker moved
/// into a room, CR 309.4c, 701.49).
pub fn ventures_this_turn(g: &Game, p: PlayerId) -> u32 {
    g.turn_events
        .iter()
        .chain(g.events.iter())
        .filter(|e| {
            matches!(e, Event::Custom { name, player: Some(q), .. }
                if name == crate::dungeons::ENTERED_ROOM && *q == p)
        })
        .count() as u32
}

/// Whether `p` can't venture into the dungeon now ([`GameRule::MaxVenturesPerTurn`]: they
/// already have that many times this turn).
pub fn venture_prohibited(g: &Game, p: PlayerId) -> bool {
    let done = ventures_this_turn(g, p);
    active(g).any(|r| {
        matches!(&r.rule, GameRule::MaxVenturesPerTurn { who, max }
            if done >= *max && g.player_filter_matches(who, p, &r.ctx()))
    })
}

/// Whether `obj` adapts now as though it had no +1/+1 counters on it
/// ([`GameRule::AdaptsAsThoughNoCounters`], CR 701.46a). The "the next time" rules that
/// apply to it end: this is the next time for each of them.
pub fn adapts_ignoring_counters(g: &mut Game, obj: ObjectId) -> bool {
    let applying: Vec<(bool, Option<u32>)> = g
        .statics
        .rules
        .iter()
        .filter(|r| {
            matches!(&r.rule, GameRule::AdaptsAsThoughNoCounters(f) if g.matches(obj, f, &r.ctx()))
        })
        .map(|r| (r.once, r.effect))
        .collect();
    if applying.is_empty() {
        return false;
    }
    for (once, effect) in applying {
        if let (true, Some(id)) = (once, effect) {
            end_effect(g, id);
        }
    }
    true
}

/// Ends the resolved player effect `id` and the rules it gave.
pub(crate) fn end_effect(g: &mut Game, id: u32) {
    g.player_effects.retain(|e| e.id != id);
    g.statics.rules.retain(|x| x.effect != Some(id));
    g.dirty = true;
}

/// How many more times `p` may activate a loyalty ability of the planeswalker `src` this
/// turn ([`GameRule::ExtraLoyaltyActivation`], CR 606.3): one for each such rule.
pub fn extra_loyalty_activations(g: &Game, p: PlayerId, src: ObjectId) -> u32 {
    active(g)
        .filter(|r| {
            r.player == p
                && matches!(&r.rule, GameRule::ExtraLoyaltyActivation(f)
                    if g.matches(src, f, &r.ctx()))
        })
        .count() as u32
}

/// The combat damage `creature` assigns as though its negative power were positive
/// ([`GameRule::NegativePowerAssignsAsPositive`], CR 510.1a), if a rule says so.
pub fn negative_power_as_positive(g: &Game, creature: ObjectId) -> Option<u32> {
    let p = g.obj(creature).power();
    (p < 0
        && any_matches(g, creature, |r| match r {
            GameRule::NegativePowerAssignsAsPositive(f) => Some(f),
            _ => None,
        }))
    .then(|| p.unsigned_abs())
}

/// Whether everything `f` matches also matches `only` (structurally: `only` itself, a
/// conjunction with a part that does, or a disjunction all of whose parts do).
fn only_matches(f: &Filter, only: &Filter) -> bool {
    if format!("{f:?}") == format!("{only:?}") {
        return true;
    }
    match f {
        Filter::And(v) => v.iter().any(|x| only_matches(x, only)),
        Filter::Or(v) => !v.is_empty() && v.iter().all(|x| only_matches(x, only)),
        _ => false,
    }
}

fn slot_only(spec: &TargetSpec, only: &Filter) -> bool {
    matches!(&spec.what, TargetKind::Object(f) if only_matches(f, only))
}

/// All target slots of a body, in all its modes.
fn slots(body: &Body) -> Vec<&TargetSpec> {
    let mut v: Vec<&TargetSpec> = body.targets.iter().collect();
    if let Some(m) = &body.modal {
        for mode in &m.modes {
            v.extend(mode.targets.iter());
        }
    }
    v
}

/// Whether `e` can't be chosen for the target slot `spec` of the spell or ability `source`
/// ([`GameRule::CantBeTargetedByOnly`]: it can target only such objects with every target
/// slot in every mode, CR 115.4).
pub fn target_forbidden(g: &Game, spec: &TargetSpec, e: Entity, source: Option<ObjectId>) -> bool {
    let Entity::Object(o) = e else {
        return false;
    };
    let rules: Vec<(Filter, Filter, Ctx)> = active(g)
        .filter_map(|r| match &r.rule {
            GameRule::CantBeTargetedByOnly { what, only } => {
                Some((what.clone(), only.clone(), r.ctx()))
            }
            _ => None,
        })
        .collect();
    rules.iter().any(|(what, only, ctx)| {
        if !slot_only(spec, only) || !g.matches(o, what, ctx) {
            return false;
        }
        // The other target slots of the spell or ability (in every mode) must be like
        // that too.
        let Some(s) = source else {
            return true;
        };
        let bodies: Vec<Body> = match g.obj(s).stack.as_deref().map(|si| &si.kind) {
            Some(StackKind::Activated { ability, .. })
            | Some(StackKind::Triggered { ability, .. }) => match &ability.kind {
                AbilityKind::Activated(a) => vec![a.body.clone()],
                AbilityKind::Triggered(t) => vec![t.body.clone()],
                _ => vec![],
            },
            _ => g
                .obj(s)
                .chars
                .abilities
                .iter()
                .filter_map(|a| match &a.kind {
                    AbilityKind::Spell(sp) => Some(sp.body.clone()),
                    _ => None,
                })
                .collect(),
        };
        bodies
            .iter()
            .all(|b| slots(b).into_iter().all(|x| slot_only(x, only)))
    })
}

/// Whether a spell or ability's body says it still resolves if its targets become illegal
/// ("This ability still resolves if its target becomes illegal.",
/// [`Effect::ResolvesDespiteIllegalTargets`]: an exception to CR 608.2b).
pub fn resolves_despite_illegal_targets(body: &Body) -> bool {
    fn marked(e: &Effect) -> bool {
        match e {
            Effect::ResolvesDespiteIllegalTargets => true,
            Effect::Seq(v) => v.iter().any(marked),
            _ => false,
        }
    }
    marked(&body.effect)
}

/// The player who assigns the combat damage of the attacking creature `attacker` rather
/// than its controller ([`GameRule::AssignsCombatDamageOf`]; CR 702.22j's way, an exception
/// to CR 510.1c), if one does: the latest such rule's player.
pub fn combat_damage_assigner(g: &Game, attacker: ObjectId) -> Option<PlayerId> {
    active(g)
        .filter(|r| {
            matches!(&r.rule, GameRule::AssignsCombatDamageOf(f) if g.matches(attacker, f, &r.ctx()))
        })
        .last()
        .map(|r| r.player)
}

/// Another way the attacking creature `attacker` may assign its combat damage
/// ([`GameRule::AssignsCombatDamageAmong`]): (`player`, `divided`, `unblocked_only`) of the
/// first rule that applies to it.
pub fn assigns_combat_damage_among(g: &Game, attacker: ObjectId) -> Option<(bool, bool, bool)> {
    active(g).find_map(|r| match &r.rule {
        GameRule::AssignsCombatDamageAmong {
            what,
            player,
            divided,
            unblocked_only,
        } if g.matches(attacker, what, &r.ctx()) => Some((*player, *divided, *unblocked_only)),
        _ => None,
    })
}

/// The source of an active [`GameRule::BlockersByRandomPiles`] (blockers are put into
/// piles assigned at random instead of being declared), if there's one.
pub fn blockers_by_random_piles(g: &Game) -> Option<ObjectId> {
    active(g)
        .find(|r| matches!(r.rule, GameRule::BlockersByRandomPiles))
        .map(|r| r.source)
}
