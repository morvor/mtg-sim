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
    // "whose controller controls fewer creatures than you" (`PlayerFilter::Controls`),
    // devotion (CR 700.5), "the mana value of a [object]" picked among several.
    "Controls",
    "Devotion",
    "OfChosen",
];

/// The same among the forms without arguments, which are serialized as plain strings:
/// domain, the basic land types among lands you control.
const AGGREGATE_UNITS: &[&str] = &["Domain"];

/// A characteristic of one object: another object's unless it's a variable (the object
/// tested, a referent the ability names) or the event's object as it last existed
/// (`Sel::TriggerLki`). (`Sel::TriggerObject` counts as another: the event's object may
/// have stayed on the battlefield, becoming unattached or changing control.)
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
        J::String(s) => AGGREGATE_UNITS.contains(&s.as_str()),
        _ => false,
    }
}

/// A selection that's a variable (`Sel::Var`) or the event's object as it last existed,
/// possibly as the first element of a tuple variant's arguments (`CountersOn(Sel, kind)`).
fn is_var(x: &J) -> bool {
    match x {
        J::Object(m) => m.contains_key("Var"),
        J::Array(a) => a.first().is_some_and(is_var),
        J::String(s) => s == "TriggerLki",
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::reads_other_permanents;
    use crate::ability::*;
    use crate::types::{CardType, Color, ColorSet};

    fn dies(f: Filter) -> TriggerCond {
        TriggerCond::Dies(f)
    }

    fn creature() -> Filter {
        Filter::Type(CardType::Creature)
    }

    /// The forms read: an aggregate over the permanents (Kraven the Hunter's "with the
    /// greatest power among creatures that player controls", a player controlling a number
    /// of permanents, devotion, domain) and another object's characteristic ("~'s power");
    /// not the event's object alone ("with power 3 or greater", "if its power was 4 or
    /// greater").
    #[test]
    fn aggregates_and_other_objects_are_read_the_events_object_isnt() {
        let tested = || Box::new(Value::PowerOf(Box::new(Sel::Var(vars::TESTED))));
        let greatest = dies(Filter::ValueCmp(
            tested(),
            Cmp::Ge,
            Box::new(Value::Extreme(
                tested(),
                Box::new(Sel::All(creature())),
                true,
            )),
        ));
        assert!(reads_other_permanents(&greatest));
        let controls = dies(Filter::ControllerMatches(Box::new(PlayerFilter::Controls(
            Box::new(creature()),
            Cmp::Ge,
            Box::new(Value::Const(3)),
        ))));
        assert!(reads_other_permanents(&controls));
        let devotion = dies(Filter::Power(
            Cmp::Lt,
            Box::new(Value::Devotion(ColorSet::single(Color::Black))),
        ));
        assert!(reads_other_permanents(&devotion));
        let domain = dies(Filter::Power(Cmp::Lt, Box::new(Value::Domain)));
        assert!(reads_other_permanents(&domain));
        let sources = dies(Filter::Power(
            Cmp::Gt,
            Box::new(Value::PowerOf(Box::new(Sel::This))),
        ));
        assert!(reads_other_permanents(&sources));
        let own = dies(Filter::and(vec![
            creature(),
            Filter::Power(Cmp::Ge, Box::new(Value::Const(3))),
        ]));
        assert!(!reads_other_permanents(&own));
        let as_it_left = TriggerCond::Where {
            trigger: Box::new(dies(creature())),
            cond: Condition::Compare(
                Value::PowerOf(Box::new(Sel::TriggerLki)),
                Cmp::Ge,
                Value::Const(4),
            ),
        };
        assert!(!reads_other_permanents(&as_it_left));
    }
}
