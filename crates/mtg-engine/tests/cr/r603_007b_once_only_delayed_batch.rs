//! CR 603.7b: a delayed triggered ability without a stated duration triggers only once, and
//! when its trigger event occurs more than once simultaneously, its controller chooses which
//! event causes it to trigger. Also for one about a batch of simultaneous events grouped per
//! creature (CR 603.2c; `delayed_batches::triggered_by_batch`), which took the first group
//! without asking (found by work item register-sweep-6: triggers-fixes-3's "Left"). And one
//! whose intervening "if" (CR 603.4) is false when its event occurs keeps waiting
//! (`once-only-delayed-trigger-waits-past-a-false-intervening-if`, provisional).

use super::r600_common::*;
use mtg_engine::ability::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The options P0 was offered for the choice of the simultaneous event that causes a
/// delayed trigger.
fn event_choices(t: &TestGame) -> Vec<Vec<String>> {
    t.asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseOption {
                prompt, options, ..
            } if p == P0 && prompt.contains("causes the delayed trigger") => Some(options),
            _ => None,
        })
        .collect()
}

/// "The next time a creature you control deals combat damage to a player, you gain that much
/// life", grouped per creature (a "one or more" batch, CR 603.2c) and without a stated
/// duration, so it triggers once (CR 603.7b). Grizzly Bears and Hill Giant deal their combat
/// damage to P1 at the same time: P0 chooses which creature's damage causes it to trigger,
/// and gains 2 or 3 life, once.
#[test]
fn a_once_only_delayed_batch_ability_triggers_for_the_group_its_controller_chooses() {
    cr!("603.7b", "603.2c");
    for pick in [0usize, 1] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let next_hit = CB::new("Next Hit")
            .sorcery()
            .cost("{0}")
            .spell(Body::effect(Effect::DelayedTrigger {
                trigger: TriggerCond::Batched {
                    trigger: Box::new(TriggerCond::DealsDamage {
                        source: Filter::and(vec![
                            Filter::creature(),
                            Filter::ControlledBy(PlayerRel::You),
                        ]),
                        to: DamageRecipient::Player(PlayerRel::Any),
                        combat_only: true,
                    }),
                    per: BatchPer::Other,
                },
                body: Box::new(Body::effect(Effect::GainLife {
                    who: PlayerRef::You,
                    n: Value::EventAmount,
                })),
                once: true,
            }))
            .build();
        let s = t.custom(P0, next_hit, Zone::Hand(P0));
        t.cast(P0, s).go();
        t.resolve();
        t.answer(P0, DecisionKind::Option, Answer::Index(pick));
        t.attack(
            &[(bears, Entity::Player(P1)), (giant, Entity::Player(P1))],
            &[],
        );
        assert_eq!(t.life(P1), 15, "both creatures dealt their damage");
        let asked = event_choices(&t);
        assert_eq!(asked.len(), 1, "asked once: {asked:?}");
        let options = &asked[0];
        assert_eq!(options.len(), 2, "{options:?}");
        let chosen = &options[pick];
        let gained = if chosen.starts_with("Grizzly Bears") {
            2
        } else {
            assert!(chosen.starts_with("Hill Giant"), "{options:?}");
            3
        };
        assert_eq!(t.life(P0), 20 + gained, "it triggered once, for {chosen}");
        assert!(t.g.delayed_triggers.is_empty(), "it's used up");
    }
}

/// "you control an artifact", an intervening "if" (CR 603.4).
fn you_control_an_artifact() -> Condition {
    Condition::Exists(Filter::and(vec![
        Filter::Type(CardType::Artifact),
        Filter::ControlledBy(PlayerRel::You),
    ]))
}

/// A sorcery creating a delayed triggered ability without a stated duration: "When [trigger],
/// if you control an artifact, [effect]" (the body checks the "if" again as it resolves).
fn next_time_if_you_control_an_artifact(
    name: &str,
    trigger: TriggerCond,
    effect: Effect,
) -> CardDef {
    let cond = you_control_an_artifact();
    CB::new(name)
        .sorcery()
        .cost("{0}")
        .spell(Body::effect(Effect::DelayedTrigger {
            trigger: TriggerCond::Where {
                trigger: Box::new(trigger),
                cond: cond.clone(),
            },
            body: Box::new(Body::effect(Effect::If {
                cond,
                then: Box::new(effect),
                otherwise: Box::new(Effect::Noop),
            })),
            once: true,
        }))
        .build()
}

/// `once-only-delayed-trigger-waits-past-a-false-intervening-if`: "When a creature dies, if you
/// control an artifact, you gain 5 life" (no stated duration). Grizzly Bears dies while P0
/// controls no artifact: the ability doesn't trigger (CR 603.4) and keeps waiting; Hill Giant
/// dies after Memnite entered: it triggers, and only once (CR 603.7b).
#[test]
fn a_once_only_delayed_ability_whose_if_is_false_keeps_waiting() {
    cr!("603.4", "603.7b");
    interp!("once-only-delayed-trigger-waits-past-a-false-intervening-if");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let s = t.custom(
        P0,
        next_time_if_you_control_an_artifact(
            "Wait for the Fallen",
            TriggerCond::Dies(Filter::creature()),
            gain(5),
        ),
        Zone::Hand(P0),
    );
    t.cast(P0, s).go();
    t.resolve();
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let bear2 = t.battlefield(P1, "Grizzly Bears");
    t.g.destroy(bears, None);
    t.resolve_all();
    assert_eq!(t.life(P0), 20, "no artifact: it doesn't trigger");
    assert_eq!(t.g.delayed_triggers.len(), 1, "it keeps waiting");
    t.battlefield(P0, "Memnite");
    t.g.destroy(giant, None);
    t.resolve_all();
    assert_eq!(
        t.life(P0),
        25,
        "it triggers at the next death that meets its \"if\""
    );
    assert!(t.g.delayed_triggers.is_empty());
    t.g.destroy(bear2, None);
    t.resolve_all();
    assert_eq!(t.life(P0), 25, "once");
}

/// The same for one about a batch of simultaneous events (`delayed_batches`): "The next time
/// one or more sources deal damage to an opponent, if you control an artifact, you gain that
/// much life." A Shock to P1 while P0 controls no artifact doesn't trigger it; the next Shock,
/// with Memnite on the battlefield, does (2 life), and only once.
#[test]
fn a_once_only_delayed_batch_ability_whose_if_is_false_keeps_waiting() {
    cr!("603.4", "603.7b", "603.2c");
    interp!("once-only-delayed-trigger-waits-past-a-false-intervening-if");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let s = t.custom(
        P0,
        next_time_if_you_control_an_artifact(
            "Wait for the Wound",
            TriggerCond::Batched {
                trigger: Box::new(TriggerCond::DealsDamage {
                    source: Filter::Any,
                    to: DamageRecipient::Player(PlayerRel::Opponent),
                    combat_only: false,
                }),
                per: BatchPer::Batch,
            },
            Effect::GainLife {
                who: PlayerRef::You,
                n: Value::EventAmount,
            },
        ),
        Zone::Hand(P0),
    );
    t.cast(P0, s).go();
    t.resolve();
    t.lands(P0, "Mountain", 3);
    for (shock, artifact, life) in [(1, false, 20), (2, true, 22), (3, true, 22)] {
        if artifact && shock == 2 {
            t.battlefield(P0, "Memnite");
        }
        let card = t.hand(P0, "Shock");
        t.cast(P0, card).target(P1).go();
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 2 * shock, "Shock {shock} dealt its damage");
        assert_eq!(t.life(P0), life, "after Shock {shock}");
        assert_eq!(
            t.g.delayed_triggers.is_empty(),
            shock >= 2,
            "waiting until it triggers, then gone"
        );
    }
}
