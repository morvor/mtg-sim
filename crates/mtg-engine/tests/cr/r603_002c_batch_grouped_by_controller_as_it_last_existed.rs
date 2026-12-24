//! CR 603.2c, 603.10a: a "one or more" ability grouped by the controllers of its events'
//! objects ("Whenever one or more creatures an opponent controls die, that player ...",
//! triggering once for each such opponent; `BatchPer::ObjectController`) groups creatures
//! that died by the players who controlled them as they last existed, as the ability that
//! looks back saw them, not by their owners, whose cards they are in the graveyard. No card
//! in the pool groups departures this way (the grouping is compiled only for "attack you
//! and aren't blocked"); found by the review of mutation-2's multiplayer/range.rs sample and
//! fixed by work item register-sweep-7. Hand-built abilities.

use super::r600_common::*;
use super::r800_common::apply;
use mtg_engine::ability::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// "One or more creatures an opponent controls die", grouped per controller.
fn opponents_creatures_die() -> TriggerCond {
    TriggerCond::Batched {
        trigger: Box::new(TriggerCond::Dies(Filter::and(vec![
            Filter::creature(),
            Filter::ControlledBy(PlayerRel::Opponent),
        ]))),
        per: BatchPer::ObjectController,
    }
}

/// "That player loses 1 life."
fn that_player_loses_1() -> Body {
    Body::effect(Effect::LoseLife {
        who: PlayerRef::TriggerPlayer,
        n: Value::c(1),
    })
}

/// P1 controls its own Grizzly Bears and a Hill Giant P2 owns; both are destroyed at once.
fn p1s_creatures_die(t: &mut TestGame) {
    let own = t.battlefield(P1, "Grizzly Bears");
    let stolen = t.battlefield(P2, "Hill Giant");
    apply(
        t,
        P1,
        Effect::GainControl {
            what: Sel::Target(0),
            who: PlayerRef::You,
            duration: Duration::Permanent,
        },
        &[stolen],
    );
    assert_eq!(t.obj_now(stolen).controller, P1);
    apply(
        t,
        P0,
        Effect::Destroy {
            what: Sel::Target(0),
            no_regen: false,
        },
        &[own, stolen],
    );
    assert!(t.in_graveyard(P2, "Hill Giant"));
}

/// A creature of P1's and one of P2's are destroyed at once.
fn a_creature_of_each_dies(t: &mut TestGame) {
    let both = [P1, P2].map(|p| t.battlefield(p, "Grizzly Bears"));
    apply(
        t,
        P0,
        Effect::Destroy {
            what: Sel::Target(0),
            no_regen: false,
        },
        &both,
    );
}

#[test]
fn creatures_that_died_are_grouped_by_who_controlled_them() {
    cr!("603.2c", "603.10a");
    // "Whenever one or more creatures an opponent controls die, that player loses 1 life",
    // once for each such opponent: both creatures were P1's as they died, so it triggers
    // once, and P1 loses 1 life. (Grouped by the cards' owners, it triggered twice and P2,
    // who controlled neither, lost 1 life too.)
    let mut t = TestGame::new(3);
    let watcher = CB::new("Grouping Watcher")
        .enchantment()
        .ability(trig(opponents_creatures_die(), that_player_loses_1()))
        .build();
    t.custom(P0, watcher, Zone::Battlefield);
    p1s_creatures_die(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (19, 20));
    // Creatures of both opponents: it triggers once for each of them.
    a_creature_of_each_dies(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (18, 19));
}

#[test]
fn a_delayed_ability_groups_creatures_that_died_by_who_controlled_them() {
    cr!("603.2c", "603.7", "603.10a");
    // The same as a delayed triggered ability ("this turn", so not once only): it triggers
    // once, for P1.
    let mut t = TestGame::new(3);
    t.set_step(P0, Step::PrecombatMain);
    let spell = CB::new("Grouping Curse")
        .sorcery()
        .cost("{0}")
        .spell(Body::effect(Effect::DelayedTrigger {
            trigger: opponents_creatures_die(),
            body: Box::new(that_player_loses_1()),
            once: false,
        }))
        .build();
    let s = t.custom(P0, spell, Zone::Hand(P0));
    t.cast(P0, s).go();
    t.resolve();
    p1s_creatures_die(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 1, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (19, 20));
    // Creatures of both opponents: it triggers once for each of them.
    a_creature_of_each_dies(&mut t);
    t.settle();
    assert_eq!(t.stack_len(), 2, "{}", t.dump_log());
    t.resolve_all();
    assert_eq!((t.life(P1), t.life(P2)), (18, 19));
}
