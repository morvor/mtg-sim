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
use std::cmp::Reverse;
use std::collections::BTreeSet;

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

    /// That, with the permanents `tapped` for the rest of the cost: one that doesn't untap costs what
    /// it does tapped for mana ([`super::later`]), the others nothing.
    pub fn with_tapped(mut self, g: &Game, tapped: &[ObjectId]) -> Price {
        self.otherwise += tapped.iter().filter(|o| g.doesnt_untap(**o)).count();
        self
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

/// Puts the permanents `of` that pay for part of a cost by being tapped (convoke, improvise) in the
/// order they do so by default: first those that couldn't be tapped, sacrificed or exiled for mana
/// of their own now, then those whose own costs the most, and of those that cost the same the ones
/// that make the least, or of the fewest types. Those that don't untap come after all that do.
pub(crate) fn those_not_for_mana_first(g: &Game, p: PlayerId, of: &mut [ObjectId]) {
    let sources = super::used_up_for_mana(g, p);
    let mana = |s: &ManaSource| {
        let cost = s.mana.as_ref().map_or(0, |m| m.mana_value());
        s.units.len() as i32 - cost as i32
    };
    let types = |s: &ManaSource| s.units.iter().flatten().collect::<BTreeSet<_>>().len();
    of.sort_by_cached_key(|o| {
        let own = sources.iter().filter(|s| s.obj == *o);
        let own = own.map(|s| {
            let price = Price::with(life_of(s), s.cost_rank);
            (price, Reverse((mana(s), types(s))))
        });
        let own = own.min();
        let own = own.map(|(price, Reverse(made))| (Reverse(price), made));
        (g.doesnt_untap(*o), own)
    });
}

/// How many symbols are tried for each of the ways after the first that can be, and for all of them
/// ([`StepsLeft`]); each is counted as some at least, for what else planning it takes
/// ([`at_the_least`]).
const STEPS_FOR_A_WAY: usize = 400;
const STEPS_FOR_WAYS: usize = 3000;
const STEPS_AT_LEAST: usize = 40;

/// The one of so many `ways` that leaves a payment `p` can make at the lowest price, as `planned`
/// gives it for each (with the game to plan it in), and of those the first: the first that can be
/// paid, if that leaves only permanents to tap for mana. So what pays for part of a cost by being
/// tapped or exiled (convoke, improvise, delve) does so by default before a Treasure is sacrificed or
/// life paid, but not before a land is tapped (register `default-cost-helpers`). As a rule each way
/// taps or exiles one more than the one before it, so that the rest costs less, if anything, until
/// what's tapped is needed for its mana. Once there's a payment, a cheaper one is looked for more
/// quickly, and where there isn't the time to try each way, those that show most.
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
    let mut tried = vec![false; ways];
    tried[..=first].fill(true);
    // Where the best is, the last known to pay, and the first after it that doesn't.
    let (mut at, mut paid, mut unpaid) = (first, first, ways);
    while steps.left() > 0 {
        let between = |a: usize, b: usize| (b > a + 1).then(|| a + (b - a) / 2);
        // The last that pays, about; the first that's as cheap as the best; then those next to it.
        let last = || match tried[ways - 1] {
            true => between(paid, unpaid),
            false => Some(ways - 1),
        };
        let as_cheap = || between((0..at).rfind(|i| tried[*i])?, at);
        let next_to_it = || {
            let left = (0..ways).filter(|i| !tried[*i]);
            left.min_by_key(|i| i.abs_diff(at))
        };
        let next = match best.1 == free {
            true => as_cheap(),
            false => last().or_else(as_cheap).or_else(next_to_it),
        };
        let Some(i) = next else {
            break;
        };
        tried[i] = true;
        let some = steps.some(for_each);
        let had = some.left();
        g.special.steps_left = Some(some.clone());
        let way = planned(&g, i);
        steps.take((had - some.left()).max(STEPS_AT_LEAST), false);
        match way {
            Some(way) => {
                paid = paid.max(i);
                if (way.1, i) < (best.1, at) {
                    (best, at) = (way, i);
                }
            }
            None if i > paid => unpaid = unpaid.min(i),
            None => {}
        }
    }
    Some(best.0)
}
