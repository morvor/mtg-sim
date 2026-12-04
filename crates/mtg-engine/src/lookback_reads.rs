//! Look-back trigger conditions that read other permanents (CR 603.10: the game "looks back
//! in time" to determine if those abilities trigger, "using the existence of those abilities
//! and the appearance of objects immediately prior to the event").
//!
//! "Whenever a creature an opponent controls with the greatest power among creatures that
//! player controls dies" (Kraven the Hunter) compares the dying creature with the creatures
//! that stayed, as they looked immediately before the event: a lord dying beside the creature
//! no longer pumps the survivors afterwards. The permanents' appearance
//! (`LookbackSnapshot::appearance`) is kept at a zone change that can be looked back at while
//! such an ability functions or waits (`Game::lookback_snapshot`), and the trigger condition
//! reads it (`Game::looking_back_at`). A condition about the event's object alone ("whenever a
//! creature with power 3 or greater dies") reads that object's last known information and
//! needs none.

use crate::ability::TriggerCond;
use serde_json::Value as J;

/// Value, condition and selection forms that read objects other than the event's object: an
/// aggregate over the permanents ("the greatest power among creatures that player controls",
/// "the number of artifacts you control"), a comparison with another object's characteristics
/// ("shares a creature type with ~"), or a characteristic of another object ("power greater
/// than ~'s power").
const AGGREGATES: &[&str] = &[
    "Count",
    "CountSel",
    "CountPlayers",
    "OverPlayers",
    "CardTypesAmong",
    "ColorPairsAmong",
    "ColorsAmong",
    "GreatestPower",
    "GreatestManaValue",
    "DistinctNames",
    "LargestSameNameGroup",
    "ManaValuesAmong",
    "Aggregate",
    "DistinctAmong",
    "Extreme",
    "Exists",
    "All",
    "SameNameAs",
    "DifferentNameFrom",
    "SharesCreatureType",
    "SharesCardType",
    "SharesColor",
    "SharesManaValue",
    "CouldProduceManaTypeOf",
];

/// A characteristic of one object: another object's unless it's a variable (the object
/// tested, the event's object, a referent the ability names).
const OBJECT_STATS: &[&str] = &[
    "PowerOf",
    "ToughnessOf",
    "ManaValueOf",
    "LoyaltyOf",
    "CountersOn",
    "BasePowerOf",
    "XOf",
];

/// Whether a trigger condition reads the characteristics of permanents other than its
/// event's object (so an ability that looks back with it needs their appearance immediately
/// before the event, CR 603.10).
pub fn reads_other_permanents(t: &TriggerCond) -> bool {
    match serde_json::to_value(t) {
        Ok(j) => walk(&j),
        // (Can't tell: keep the appearance.)
        Err(_) => true,
    }
}

fn walk(v: &J) -> bool {
    match v {
        J::Object(m) => m.iter().any(|(k, x)| {
            AGGREGATES.contains(&k.as_str())
                || (OBJECT_STATS.contains(&k.as_str()) && !is_var(x))
                || walk(x)
        }),
        J::Array(a) => a.iter().any(walk),
        _ => false,
    }
}

/// A selection that's a variable (`Sel::Var`), possibly as the first element of a tuple
/// variant's arguments (`CountersOn(Sel, kind)`).
fn is_var(x: &J) -> bool {
    match x {
        J::Object(m) => m.contains_key("Var"),
        J::Array(a) => a.first().is_some_and(is_var),
        _ => false,
    }
}
