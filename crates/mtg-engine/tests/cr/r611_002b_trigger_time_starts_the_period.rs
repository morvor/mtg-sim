//! CR 611.2b, 603.12, 603.7: the "for as long as" period of a reflexive or delayed
//! triggered ability's effect starts as the ability triggers (a reflexive one during the
//! resolution of the ability that created it), not as it's put on the stack afterwards
//! (GI22's first part; the period of an activated ability starts as it's activated, of a
//! triggered ability as it triggers: `for-as-long-as-checked-continually-from-activation`).

use super::r703_common::run_effect;
use mtg_engine::ability::*;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn a_reflexive_abilitys_period_starts_as_it_triggers() {
    cr!("611.2b", "603.12");
    interp!("for-as-long-as-checked-continually-from-activation");
    // "When you do, this creature gets +2/+2 for as long as you control it.", then, later
    // in the same resolution, control of the creature passes to P1 and back. Control was
    // lost after the reflexive ability triggered, so its period ended before it resolves:
    // nothing happens (as for Seasinger's ruling, which starts the period as the ability
    // is activated).
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let pump = Effect::Modify {
        what: Sel::This,
        mods: vec![Modification::ModifyPT(Value::Const(2), Value::Const(2))],
        duration: Duration::WhileYouControlSource,
    };
    let to = |p: PlayerRef| Effect::GainControl {
        what: Sel::This,
        who: p,
        duration: Duration::Permanent,
    };
    run_effect(
        &mut t,
        P0,
        Some(bear),
        Effect::Seq(vec![
            Effect::Reflexive {
                body: Box::new(Body::simple(vec![], pump)),
            },
            to(PlayerRef::Player(P1)),
            to(PlayerRef::You),
        ]),
        &[],
    );
    t.settle();
    assert_eq!(t.g.obj(bear).controller, P0);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.pt(bear), (2, 2), "{}", t.dump_log());
}

#[test]
fn a_reflexive_abilitys_period_holds_if_control_is_kept() {
    cr!("611.2b", "603.12");
    // The control: kept throughout, +2/+2.
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let pump = Effect::Modify {
        what: Sel::This,
        mods: vec![Modification::ModifyPT(Value::Const(2), Value::Const(2))],
        duration: Duration::WhileYouControlSource,
    };
    run_effect(
        &mut t,
        P0,
        Some(bear),
        Effect::Reflexive {
            body: Box::new(Body::simple(vec![], pump)),
        },
        &[],
    );
    t.settle();
    t.resolve_all();
    assert_eq!(t.pt(bear), (4, 4), "{}", t.dump_log());
}

#[test]
fn a_delayed_ability_records_its_trigger_time() {
    cr!("603.7", "611.2b");
    // "At the beginning of the next end step, this creature gets +2/+2 for as long as you
    // control it.": the delayed ability is stamped with the events that had happened as it
    // triggered (its period starts then, and "if it's the first time ..." is about its
    // trigger event: `first-time-is-about-the-trigger-event`), as other triggered
    // abilities are.
    interp!("first-time-is-about-the-trigger-event");
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let pump = Effect::Modify {
        what: Sel::This,
        mods: vec![Modification::ModifyPT(Value::Const(2), Value::Const(2))],
        duration: Duration::WhileYouControlSource,
    };
    run_effect(
        &mut t,
        P0,
        Some(bear),
        Effect::DelayedTrigger {
            trigger: TriggerCond::BeginningOf {
                step: TriggerStep::End,
                whose: PlayerRel::Any,
            },
            body: Box::new(Body::simple(vec![], pump)),
            once: true,
        },
        &[],
    );
    t.advance_to(P0, turn::Step::End);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    let ab = *t.g.stack.last().unwrap();
    let seen =
        t.g.obj(ab)
            .stack
            .as_ref()
            .unwrap()
            .event
            .as_ref()
            .unwrap()
            .turn_events_seen;
    assert!(seen.is_some_and(|n| n <= t.g.turn_events.len()), "{seen:?}");
    t.resolve_all();
    assert_eq!(t.pt(bear), (4, 4));
}

#[test]
fn a_delayed_abilitys_period_starts_as_it_triggers_during_a_resolution() {
    cr!("603.7", "611.2b");
    interp!("for-as-long-as-checked-continually-from-activation");
    // "When a creature dies, this creature gets +2/+2 for as long as you control it." (a
    // one-shot delayed ability). One resolution destroys a creature, which makes it
    // trigger, and then passes control of this creature to P1 and back: control changed
    // after the ability triggered, so its period was over before it resolves and nothing
    // happens. (Without its trigger time recorded, its period would start as it's put on
    // the stack, after that resolution, and the effect would apply.)
    let mut t = TestGame::new(2);
    let bear = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let pump = Effect::Modify {
        what: Sel::This,
        mods: vec![Modification::ModifyPT(Value::Const(2), Value::Const(2))],
        duration: Duration::WhileYouControlSource,
    };
    run_effect(
        &mut t,
        P0,
        Some(bear),
        Effect::DelayedTrigger {
            trigger: TriggerCond::Dies(Filter::Type(CardType::Creature)),
            body: Box::new(Body::simple(vec![], pump)),
            once: true,
        },
        &[],
    );
    let to = |p: PlayerRef| Effect::GainControl {
        what: Sel::This,
        who: p,
        duration: Duration::Permanent,
    };
    run_effect(
        &mut t,
        P0,
        Some(bear),
        Effect::Seq(vec![
            Effect::Destroy {
                what: Sel::Target(0),
                no_regen: false,
            },
            to(PlayerRef::Player(P1)),
            to(PlayerRef::You),
        ]),
        &[Entity::Object(giant)],
    );
    t.settle();
    assert!(t.in_graveyard(P1, "Hill Giant"));
    assert_eq!(t.g.obj(bear).controller, P0);
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!(t.pt(bear), (2, 2), "{}", t.dump_log());
}
