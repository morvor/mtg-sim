//! The rest of Psychic Battle ("Whenever a player chooses one or more targets, each player
//! reveals the top card of their library. The player who reveals the card with the
//! greatest mana value may change the target or targets. If two or more cards are tied for
//! greatest, the target or targets remain unchanged. Changing targets this way doesn't
//! trigger abilities of permanents named ~."), after the trigger (`put_onto_stack`) and
//! the reveal and comparison (`per_player_results_6`):
//!
//! - "that player may change the target or targets": of the spell or ability the
//!   trigger is about, any number of them, each to another legal target (CR 115.7c;
//!   rulings: "You can change all, some, or none of the targets");
//! - "If two or more cards are tied for greatest, the target or targets remain unchanged.":
//!   the comparison already does nothing unless one player's card is the greatest;
//! - "Changing targets this way doesn't trigger abilities of permanents named ~.": the
//!   changes don't report the event "a player chooses one or more targets" triggers on
//!   ([`crate::kw::put_onto_stack::QUIET_TARGET_CHANGES`]).

use super::{EffectPattern, FollowupPattern};
use crate::ability::*;
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;

fn may_change_targets(l: &str, b: &mut Builder) -> Option<Effect> {
    if end(l) != "that player may change the target or targets" || !b.in_trigger {
        return None;
    }
    Some(Effect::ChangeTargets {
        what: Sel::TriggerSpell,
        who: b.it_player.clone(),
        how: TargetChange::Any,
        to: None,
    })
}

inventory::submit! { EffectPattern { name: "that player may change the target or targets", priority: 100, parse: may_change_targets } }

/// Whether `e` changes targets only when one player's card has the greatest mana value
/// (`per_player_results_6::greatest_mana_value_comparison` with `unique`).
fn unique_comparison_changing_targets(e: &Effect) -> bool {
    let s = format!("{e:?}");
    s.contains("ChangeTargets")
        && s.contains(&format!(
            "{:?}",
            Condition::Compare(
                Value::CountSel(Box::new(Sel::Var(
                    super::per_player_results_6::GREATEST
                ))),
                Cmp::Eq,
                Value::c(1),
            )
        ))
}

fn tied_unchanged(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    end(l)
        == "if two or more cards are tied for greatest, the target or targets remain unchanged"
        && unique_comparison_changing_targets(prev)
}

inventory::submit! { FollowupPattern { name: "if two or more cards are tied for greatest, the target or targets remain unchanged", priority: 50, apply: tied_unchanged } }

fn changing_this_way_quiet(l: &str, prev: &mut Effect, _b: &mut Builder) -> bool {
    if end(l) != "changing targets this way doesn't trigger abilities of permanents named ~"
        || !format!("{prev:?}").contains("ChangeTargets")
    {
        return false;
    }
    let old = std::mem::take(prev);
    *prev = Effect::Seq(vec![
        Effect::StoreValue {
            var: crate::kw::put_onto_stack::QUIET_TARGET_CHANGES,
            value: Value::c(1),
        },
        old,
    ]);
    true
}

inventory::submit! { FollowupPattern { name: "changing targets this way doesn't trigger abilities of permanents named ~", priority: 50, apply: changing_this_way_quiet } }
