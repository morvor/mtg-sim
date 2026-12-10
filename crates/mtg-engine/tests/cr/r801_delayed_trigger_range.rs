//! CR 801.7: a delayed triggered ability that triggers only once doesn't trigger on an
//! event outside its controller's range of influence either; it waits for the next one.

use super::r800_common::*;
use mtg_engine::ability::*;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_once_only_delayed_trigger_ignores_events_outside_range() {
    cr!("801.7", "603.7c");
    let mut t = ranged(5, 1);
    // "When a creature dies [the next time], you gain 1 life."
    apply(
        &mut t,
        P0,
        Effect::DelayedTrigger {
            trigger: TriggerCond::Dies(Filter::Type(CardType::Creature)),
            body: Box::new(Body::effect(Effect::GainLife {
                who: PlayerRef::You,
                n: Value::c(1),
            })),
            once: true,
        },
        &[],
    );
    let far = bear(&mut t, P2);
    let near = bear(&mut t, P1);
    let before = t.life(P0);
    // P2 is outside P0's range of influence: no trigger, and it keeps waiting.
    t.g.destroy(far, None);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.delayed_triggers.len(), 1);
    // P1 is within range: it triggers, once.
    t.g.destroy(near, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), before + 1);
    assert!(t.g.delayed_triggers.is_empty());
}

/// The same for one about a batch of simultaneous events (`delayed_batches`), grouped per
/// creature: a creature dying outside P0's range of influence neither triggers it nor uses it
/// up (the ability doesn't see that creature, CR 801.11).
#[test]
fn a_once_only_delayed_batch_ability_ignores_groups_outside_range() {
    cr!("801.7", "603.7b");
    let mut t = ranged(5, 1);
    // "When one or more creatures die [the next time], you gain 1 life", once per creature.
    apply(
        &mut t,
        P0,
        Effect::DelayedTrigger {
            trigger: TriggerCond::Batched {
                trigger: Box::new(TriggerCond::Dies(Filter::Type(CardType::Creature))),
                per: BatchPer::Object,
            },
            body: Box::new(Body::effect(Effect::GainLife {
                who: PlayerRef::You,
                n: Value::c(1),
            })),
            once: true,
        },
        &[],
    );
    let far = bear(&mut t, P2);
    let near = bear(&mut t, P1);
    let before = t.life(P0);
    // P2 is outside P0's range of influence: no trigger, and it keeps waiting.
    t.g.destroy(far, None);
    t.settle();
    assert_eq!(t.stack_len(), 0);
    assert_eq!(t.g.delayed_triggers.len(), 1, "it keeps waiting");
    // P1 is within range: it triggers, once.
    t.g.destroy(near, None);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), before + 1);
    assert!(t.g.delayed_triggers.is_empty());
}

/// A party of the event that the trigger condition doesn't check can be outside the range too.
/// P0's "the next time a creature deals damage, you gain 1 life" (a batch grouped per source,
/// once): P1's Grizzly Bears, within P0's range, deals damage to P2, outside it, so the event
/// isn't entirely within P0's range (CR 801.7) and the ability doesn't trigger; it keeps
/// waiting, and the Bears dealing damage to P4, within the range, triggers it, once. (Before
/// work item register-sweep-6 such a group used the ability up, its trigger then dropped as out
/// of range.)
#[test]
fn a_once_only_delayed_batch_ability_isnt_used_up_by_an_event_partly_outside_range() {
    cr!("801.7", "603.7b");
    let mut t = ranged(5, 1);
    let bears = bear(&mut t, P1);
    apply(
        &mut t,
        P0,
        Effect::DelayedTrigger {
            trigger: TriggerCond::Batched {
                trigger: Box::new(TriggerCond::DealsDamage {
                    source: Filter::Type(CardType::Creature),
                    to: DamageRecipient::Any,
                    combat_only: false,
                }),
                per: BatchPer::Other,
            },
            body: Box::new(Body::effect(Effect::GainLife {
                who: PlayerRef::You,
                n: Value::c(1),
            })),
            once: true,
        },
        &[],
    );
    let before = t.life(P0);
    t.g.deal_damage(bears, Entity::Player(P2), 2, false);
    t.settle();
    assert_eq!(t.life(P2), 18);
    assert_eq!(t.stack_len(), 0, "P2 is outside P0's range: no trigger");
    assert_eq!(t.g.delayed_triggers.len(), 1, "it keeps waiting");
    t.g.deal_damage(bears, Entity::Player(P4), 1, false);
    t.settle();
    assert_eq!(t.stack_len(), 1, "P4 is within P0's range");
    t.resolve_all();
    assert_eq!(t.life(P0), before + 1);
    assert!(t.g.delayed_triggers.is_empty());
}
