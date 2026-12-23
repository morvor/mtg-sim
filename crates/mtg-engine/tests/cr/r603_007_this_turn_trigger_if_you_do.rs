//! CR 603.7, 608.2c: "Whenever that creature deals combat damage this turn, you may exile
//! it. If you do, return it to the battlefield under its owner's control." (Long River
//! Lurker): the second sentence is part of the delayed triggered ability, performed when it
//! resolves.

use crate::r614_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Long River Lurker's enters ability has targeted `creature`, which attacks P1 and deals
/// combat damage; P0 answers `exile`.
fn attack_with(t: &mut TestGame, creature: ObjectId, exile: bool) {
    supported("Long River Lurker");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[obj(creature)]);
    t.enter(P0, "Long River Lurker");
    t.resolve_all();
    t.answer_yes(P0, exile);
    t.attack(&[(creature, Entity::Player(P1))], &[]);
    t.resolve_all();
}

#[test]
fn long_river_lurker_returns_the_creature_it_exiled() {
    cr!("603.7", "608.2c", "400.7", "400.7j");
    ruling!(
        "Long River Lurker",
        "Once the exiled permanent returns, it's considered a new object with no relation to the object that it was."
    );
    for exile in [true, false] {
        let mut t = TestGame::new(2);
        // P1 owns the Bears P0 controls: they return under P1's control.
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.obj_mut(bears).owner = P1;
        t.g.add_counters(obj(bears), counters::PLUS1, 1, None);
        attack_with(&mut t, bears, exile);
        assert_eq!(t.life(P1), 17, "{}", t.dump_log());
        let now = t.g.current(bears);
        assert!(t.on_battlefield(now), "{}", t.dump_log());
        assert_eq!(now != bears, exile, "{}", t.dump_log());
        assert_eq!(t.counters(now, counters::PLUS1), u32::from(!exile));
        assert_eq!(controller(&mut t, now), if exile { P1 } else { P0 });
    }
}

#[test]
fn long_river_lurkers_ability_triggers_each_time_that_creature_deals_combat_damage() {
    cr!("603.7b", "603.7c", "400.7");
    // Fencing Ace (1/1, double strike) deals combat damage twice: P0 declines to exile it the
    // first time and exiles it the second.
    let mut t = TestGame::new(2);
    let ace = t.battlefield(P0, "Fencing Ace");
    t.g.obj_mut(ace).summoning_sick = false;
    t.set_step(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[obj(ace)]);
    t.enter(P0, "Long River Lurker");
    t.resolve_all();
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.attack(&[(ace, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert_eq!(t.life(P1), 18, "{}", t.dump_log());
    let now = t.g.current(ace);
    assert!(now != ace && t.on_battlefield(now), "{}", t.dump_log());
    // Exiled the first time instead, it would have returned as a new object that isn't
    // attacking, and P1 would be at 19.
}

#[test]
fn a_creature_that_died_in_response_isnt_exiled_or_returned() {
    cr!("400.7", "603.7c", "608.2c");
    supported("Shock");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_targets(P0, &[obj(bears)]);
    t.enter(P0, "Long River Lurker");
    t.resolve_all();
    let attack = Answer::Attackers(vec![(bears, Entity::Player(P1))]);
    t.answer(P0, DecisionKind::Attackers, attack);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!((t.life(P1), t.stack_len()), (18, 1), "{}", t.dump_log());
    // P1 kills the Bears with the ability on the stack: "it" is a new object in the
    // graveyard, which the ability doesn't find.
    t.answer_yes(P0, true);
    cast(&mut t, P1, "Shock", &[obj(bears)]);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Graveyard(P0), "{}", t.dump_log());
}

#[test]
fn a_token_long_river_lurker_exiled_doesnt_return() {
    cr!("111.7", "111.8");
    ruling!(
        "Long River Lurker",
        "If a token is exiled this way, it will cease to exist and won't return to the battlefield."
    );
    supported("Raise the Alarm");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::Upkeep);
    cast_resolve(&mut t, P0, "Raise the Alarm", &[]);
    let soldiers = |t: &TestGame| -> Vec<ObjectId> {
        let all = t.g.battlefield.iter().copied();
        all.filter(|o| t.obj_now(*o).chars.has_subtype("Soldier"))
            .collect()
    };
    let soldier = soldiers(&t)[0];
    t.g.obj_mut(soldier).summoning_sick = false;
    attack_with(&mut t, soldier, true);
    assert_eq!(t.life(P1), 19, "{}", t.dump_log());
    assert_eq!(soldiers(&t).len(), 1);
    assert!(!t.on_battlefield(soldier), "{}", t.dump_log());
}
