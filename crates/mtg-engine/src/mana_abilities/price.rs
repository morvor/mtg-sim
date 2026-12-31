//! What a payment costs the player beyond permanents tapped for mana, compared: which payment is
//! made if they aren't asked or don't say (register `automatic-mana-payment`).
//!
//! In this order, the first that differs decides:
//!
//! 1. whether the damage and the life, with what the rest of the cost takes, bring the player to 0
//!    life or less;
//! 2. how many abilities sacrifice, exile or discard something that doesn't exist for that;
//! 3. the life paid and lost and the damage taken;
//! 4. how many use up what's made for its mana (Treasure, Lotus Petal: [`of_itself`]);
//! 5. how many take something else: counters, energy, tapping or untapping other permanents;
//! 6. how many creatures are tapped rather than lands.
//!
//! So Treasures come before damage, damage before any other sacrifice, and a sacrifice before
//! damage that would kill.

use super::{ManaSource, Plan, StepsLeft};
use crate::ability::*;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::mana::SpendContext;
use crate::object::GameObject;
use crate::types::*;

/// What activating a mana ability takes besides life ([`ManaSource::cost_rank`]): a land's {T}.
pub(crate) const TAPS_LAND: u8 = 0;
/// A creature's {T}, which it could attack or block with.
pub(crate) const TAPS_CREATURE: u8 = 1;
/// Counters, energy, or tapping or untapping other permanents.
pub(crate) const TAKES_OTHERWISE: u8 = 2;
/// Its own permanent, made for that ([`of_itself`]).
pub(crate) const USES_UP: u8 = 3;
/// (Life, or damage: not a rank but a [`level`] of its own.)
pub(crate) const COSTS_LIFE: u8 = 4;
/// Something else sacrificed, exiled or discarded.
pub(crate) const GIVES_UP: u8 = 5;

/// What deals damage to a player who activates a mana ability, or has them lose life.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harm {
    pub by: ObjectId,
    pub amount: u32,
    /// Damage, not loss of life.
    pub damage: bool,
    /// Once a triggered ability resolves (City of Brass), not as the mana is made.
    pub later: bool,
}

/// What a payment, or part of one, costs, the dearest first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Price {
    /// It brings the player to 0 life or less.
    pub lethal: bool,
    pub(super) given_up: usize,
    pub(super) life: u32,
    pub(super) used_up: usize,
    pub(super) otherwise: usize,
    pub(super) creatures: usize,
}

impl Price {
    /// Of one activation that costs so much `life` and has the `rank`.
    pub fn with(life: u32, rank: u8) -> Price {
        let of = |r: u8| usize::from(rank == r);
        Price {
            lethal: false,
            given_up: of(GIVES_UP),
            life,
            used_up: of(USES_UP),
            otherwise: of(TAKES_OTHERWISE),
            creatures: of(TAPS_CREATURE),
        }
    }

    pub fn of_life(life: u32) -> Price {
        Price::with(life, TAPS_LAND)
    }

    pub fn add(&mut self, other: Price) {
        self.lethal |= other.lethal;
        self.given_up += other.given_up;
        self.life += other.life;
        self.used_up += other.used_up;
        self.otherwise += other.otherwise;
        self.creatures += other.creatures;
    }

    /// Whether it's only permanents tapped for mana.
    pub fn only_taps(self) -> bool {
        self.beyond_tapping() == Price::default()
    }

    /// But for the creatures tapped for mana.
    fn beyond_tapping(self) -> Price {
        Price {
            creatures: 0,
            ..self
        }
    }

    /// Of the payment `plan` made by `p` with `spend`: with the life the rest of the cost takes, it
    /// may be the one that brings the player to 0.
    pub fn of(g: &Game, p: PlayerId, plan: &Plan, spend: &SpendContext) -> Price {
        let mut price = Price::of_life(plan.symbol_life);
        for (s, _) in plan.iter() {
            price.add(Price::with(life_of(s), s.cost_rank));
        }
        let gained: u32 = plan.iter().map(|(s, _)| s.gains).sum();
        let left = i64::from(g.player(p).life) + i64::from(gained);
        let lost = i64::from(price.life) + i64::from(spend.life_needed);
        price.lethal = price.life > 0 && lost >= left;
        price
    }
}

/// The life and the damage an activation of `s` costs.
fn life_of(s: &ManaSource) -> u32 {
    s.life + s.damage + s.harm
}

/// Whether the payment only taps permanents for their mana (and spends what's in the pool).
pub(crate) fn is_trivial(plan: &Plan) -> bool {
    plan.symbol_life == 0 && plan.iter().all(|(s, _)| level(s) <= TAPS_CREATURE)
}

/// How dear the mana of `s` is, by the dearest of what it takes: one of the ranks, or
/// [`COSTS_LIFE`].
pub(crate) fn level(s: &ManaSource) -> u8 {
    match life_of(s) {
        0 => s.cost_rank,
        _ => s.cost_rank.max(COSTS_LIFE),
    }
}

/// How dear using up `o` for its own mana is: [`USES_UP`] if that's what it's there for, as a
/// Treasure or a Lotus Petal is, otherwise [`GIVES_UP`]. (Not a creature, nor a land, nor what
/// has another use: an ability that doesn't use it up, or an effect while it's there.)
pub(crate) fn of_itself(o: &GameObject) -> u8 {
    let itself = |f: &Filter| matches!(f, Filter::Source);
    let for_that = |a: &Ability| match &a.kind {
        AbilityKind::Activated(act) => {
            let parts = &act.cost.parts;
            let gone = |c: &CostPart| matches!(c, CostPart::SacrificeSelf | CostPart::ExileSelf);
            parts.iter().any(gone) || super::sacrifices_itself(&act.body.effect)
        }
        // "When this artifact is put into a graveyard from the battlefield, draw a card."
        AbilityKind::Triggered(t) => match &t.trigger {
            TriggerCond::EntersBattlefield(f)
            | TriggerCond::LeavesBattlefield(f)
            | TriggerCond::Dies(f)
            | TriggerCond::ZoneChange { filter: f, .. } => itself(f),
            _ => false,
        },
        // "This artifact enters tapped."
        AbilityKind::Static(st) => matches!(&st.effect, StaticEffect::Replacement(r)
            if matches!(&r.event, ReplacementEvent::EntersBattlefield(f) if itself(f))),
        AbilityKind::Keyword(k) => !matches!(
            k.kind,
            KeywordKind::Equip | KeywordKind::Crew | KeywordKind::Enchant
        ),
        AbilityKind::Spell(_) | AbilityKind::Unsupported(_) => true,
    };
    let there_for_that =
        !o.is_creature() && !o.chars.is_land() && o.chars.abilities.iter().all(for_that);
    match there_for_that {
        true => USES_UP,
        false => GIVES_UP,
    }
}

/// The more of these ways there are, the fewer of them are tried ([`at_the_least`]).
const EACH_WAY: usize = 8;

/// How many symbols are tried for each of the ways after the first that can be, and for all of them
/// ([`StepsLeft`]).
const STEPS_FOR_A_WAY: usize = 400;
const STEPS_FOR_WAYS: usize = 2000;

/// The first of so many `ways` that leaves a payment `p` can make at the lowest price, as `planned`
/// gives it for each (with the game to plan it in); none is tried after one that leaves only
/// permanents to tap for mana. So what pays for part of a cost by being tapped or exiled (convoke,
/// improvise, delve) does so by default before a Treasure is sacrificed or life paid, but not before
/// a land is tapped (register `default-cost-helpers`). Each way taps or exiles one more than the one
/// before it, so that the rest costs less, if anything: of many, those that show where it does are
/// tried. Once there's a payment, a cheaper one is looked for more quickly.
pub(crate) fn at_the_least<T>(
    g: &Game,
    p: PlayerId,
    ways: usize,
    mut planned: impl FnMut(&Game, usize) -> Option<(T, Price)>,
) -> Option<T> {
    let mut planned = |g: &Game, i: usize| {
        let (way, price) = planned(g, i)?;
        Some((way, price.beyond_tapping()))
    };
    let free = Price::default();
    let (first, mut best) = (0..ways).find_map(|i| Some((i, planned(g, i)?)))?;
    if best.1 == free || g.special.short_search {
        return Some(best.0);
    }
    let mut g = g.clone();
    g.special.short_search = true;
    let steps = StepsLeft::new(&g, p, STEPS_FOR_WAYS);
    let for_each = StepsLeft::new(&g, p, STEPS_FOR_A_WAY).left();
    let mut planned = |i: usize| {
        let some = steps.some(for_each);
        let had = some.left();
        g.special.steps_left = Some(some.clone());
        let way = planned(&g, i);
        steps.take(had - some.left(), false);
        way
    };
    let others = first + 1..ways;
    if others.len() <= EACH_WAY {
        for i in others {
            if best.1 == free || steps.left() == 0 {
                break;
            }
            if let Some(way) = planned(i).filter(|way| way.1 < best.1) {
                best = way;
            }
        }
        return Some(best.0);
    }
    // One of the last that pay (their mana abilities may need some of what's tapped), and the first
    // that's as cheap: after the last known to be dearer.
    let (mut paid, mut unpaid) = (first, ways);
    let (mut dearer, mut cheapest) = (first, first);
    let mut i = ways - 1;
    while i > paid && best.1 != free && steps.left() > 0 {
        match planned(i) {
            Some(way) => {
                if way.1 < best.1 {
                    (dearer, cheapest, best) = (paid, i, way);
                }
                paid = i;
            }
            None => unpaid = i,
        }
        i = paid + (unpaid - paid) / 2;
    }
    while cheapest - dearer > 1 && steps.left() > 0 {
        let i = dearer + (cheapest - dearer) / 2;
        match planned(i).filter(|way| way.1 <= best.1) {
            Some(way) => (cheapest, best) = (i, way),
            None => dearer = i,
        }
    }
    Some(best.0)
}
