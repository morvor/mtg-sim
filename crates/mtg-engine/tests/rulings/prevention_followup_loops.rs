//! Prevention effects whose second part deals damage, answering each other in one damage
//! event (CR 615.5): the chains that end on their own, however long they are, the loops a
//! player has to end and how (CR 733.3), and those nobody can (CR 104.4b).

use crate::r_s01_common::supported;
use crate::r_s04_common::add_mana;
use crate::r_s25_common::lands_for_cost;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::game::GameResult;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `p` casts `name` with lands for its cost and lets it resolve.
fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) {
    supported(name);
    lands_for_cost(t, p, name);
    let c = t.hand(p, name);
    t.g.turn.priority = Some(p);
    if !targets.is_empty() {
        t.answer_targets(p, targets);
    }
    t.cast(p, c).go();
    t.resolve_all();
}

/// `p` always chooses option `index` among the replacement effects to apply.
fn always_apply(t: &mut TestGame, p: PlayerId, index: usize) {
    for _ in 0..2_000 {
        t.answer(p, DecisionKind::Replacement, Answer::Index(index));
    }
}

/// Both players always say yes.
fn always_yes(t: &mut TestGame) {
    for _ in 0..2_000 {
        t.answer_yes(P0, true);
        t.answer_yes(P1, true);
    }
}

/// How often a player had to choose differently.
fn told_to_stop(t: &TestGame, p: PlayerId) -> usize {
    t.dump_log()
        .matches(&format!("{p} must choose differently to end a loop"))
        .count()
}

/// How many yes-or-no questions `p` was asked since `from`.
fn yes_no_asked(t: &TestGame, p: PlayerId, from: usize) -> usize {
    t.asked()[from..]
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

#[test]
fn a_player_who_could_apply_another_effect_must_do_so_to_end_the_loop() {
    cr!("616.1", "733.3", "104.4b");
    interp!("prevention-followup-loops");
    // P0 has Purity ("If noncombat damage would be dealt to you, prevent that damage. You
    // gain life equal to the damage prevented this way.") besides a Comeuppance, and chooses
    // Comeuppance each time: the loop isn't one of mandatory actions only.
    supported("Purity");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Purity");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    always_apply(&mut t, P0, 1);
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (23, 20));
    assert_eq!((told_to_stop(&t, P0), told_to_stop(&t, P1)), (1, 0));
}

#[test]
fn a_player_may_end_the_loop_by_any_choice_that_does() {
    cr!("616.1", "733.3");
    interp!("prevention-followup-loops");
    // P0 has a Channel Harm ("you may") and a Comeuppance, P1 a Comeuppance and a Channel
    // Harm targeting P0's Giant. Applying the Comeuppance never ends the loop; applying
    // Channel Harm and saying no does, however often P0 applied the Comeuppance before.
    for (first, says) in [(0, true), (1, true), (1, false)] {
        let mut t = TestGame::new(2);
        let mine = t.battlefield(P0, "Hill Giant");
        let theirs = t.battlefield(P1, "Hill Giant");
        cast_resolve(&mut t, P0, "Channel Harm", &[ob(theirs)]);
        cast_resolve(&mut t, P0, "Comeuppance", &[]);
        cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
        always_apply(&mut t, P0, first);
        for _ in 0..2_000 {
            t.answer_yes(P0, says);
            t.answer_yes(P1, true);
        }
        cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
        assert_eq!(t.g.result, None, "{first} {says}: {}", t.dump_log());
        assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        assert_eq!(told_to_stop(&t, P1), 0);
    }
}

#[test]
fn a_loop_whose_damage_grows_each_time_around_is_a_draw() {
    cr!("104.4b", "615.5", "733.4");
    interp!("prevention-followup-loops");
    // Tomik, Izzet Sparkmage on each side: "If a source you control would deal noncombat
    // damage to an opponent ..., it deals that much damage plus 1 instead." The game state
    // never comes up again. Neither player can end the loop by applying the effects to the
    // damage they'd be dealt in another order.
    supported("Tomik, Izzet Sparkmage");
    for order in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Tomik, Izzet Sparkmage");
        t.battlefield(P1, "Tomik, Izzet Sparkmage");
        cast_resolve(&mut t, P0, "Comeuppance", &[]);
        cast_resolve(&mut t, P1, "Comeuppance", &[]);
        always_apply(&mut t, P0, order);
        always_apply(&mut t, P1, order);
        cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
        assert_eq!(t.g.result, Some(GameResult::Draw), "order {order}");
        assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    }
}

#[test]
fn a_loop_whose_damage_doubles_each_time_around_is_a_draw() {
    cr!("104.4b", "615.5", "616.1");
    interp!("prevention-followup-loops");
    interp!("life-totals-and-life-stakes-bounded");
    // The damage reaches the largest number the engine counts to.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Furnace of Rath");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, Some(GameResult::Draw), "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

#[test]
fn a_loop_that_makes_an_ability_trigger_each_time_around_doesnt_end_at_once() {
    cr!("615.13", "616.1", "733.3");
    interp!("prevention-followup-loops");
    ruling!(
        "Selfless Squire",
        "Any effect that uses the word \"prevent\" will cause it to trigger."
    );
    // P0 has a Selfless Squire ("When this creature enters, prevent all damage that would be
    // dealt to you this turn. Whenever damage that would be dealt to you is prevented, put
    // that many +1/+1 counters on this creature.") besides a Comeuppance. Applying Comeuppance
    // leads to more damage from P1's; one more trigger waits each time, so the game state
    // isn't the same, and P0 can go on for a while, but not forever.
    supported("Selfless Squire");
    let counters = |t: &TestGame, squire| {
        let n = t.obj_now(squire).counters.get("+1/+1").copied();
        n.unwrap_or(0)
    };
    for goes_on in [false, true] {
        let mut t = TestGame::new(2);
        let squire = t.enter(P0, "Selfless Squire");
        t.resolve_all();
        cast_resolve(&mut t, P0, "Comeuppance", &[]);
        cast_resolve(&mut t, P1, "Comeuppance", &[]);
        always_apply(&mut t, P0, usize::from(goes_on));
        cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
        assert_eq!(t.g.result, None, "{}", t.dump_log());
        assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        if goes_on {
            assert!(counters(&t, squire) > 3 * 100);
            // `resolve_all` leaves the rest of the triggers on the stack: some 500 in all.
            let triggers = counters(&t, squire) as usize / 3 + t.stack_len();
            assert!((450..550).contains(&triggers), "{triggers}");
            assert_eq!(told_to_stop(&t, P0), 1);
        } else {
            assert_eq!((counters(&t, squire), told_to_stop(&t, P0)), (3, 0));
        }
    }
}

#[test]
fn an_optional_action_ends_a_loop_whose_damage_grows() {
    cr!("104.4b", "733.3");
    interp!("prevention-followup-loops");
    ruling!(
        "Channel Harm",
        "This forms a loop that either player can break by choosing to not have Channel Harm try to deal damage."
    );
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    t.battlefield(P0, "Tomik, Izzet Sparkmage");
    t.battlefield(P1, "Tomik, Izzet Sparkmage");
    cast_resolve(&mut t, P0, "Channel Harm", &[ob(theirs)]);
    cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
    always_yes(&mut t);
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!((t.obj_now(mine).damage, t.obj_now(theirs).damage), (0, 0));
    // The active player stops.
    assert!(told_to_stop(&t, P0) >= 1);
    assert_eq!(told_to_stop(&t, P1), 0);
}

#[test]
fn choosing_an_effect_that_prevents_part_of_the_damage_each_time_ends_the_loop() {
    cr!("616.1", "733.3");
    interp!("prevention-followup-loops");
    // Protection of the Hekma: "If a source an opponent controls would deal damage to you,
    // prevent 1 of that damage." Applied before Comeuppance each time, it leaves nothing to
    // deal after 3 times around. P0 always chooses Comeuppance first.
    supported("Protection of the Hekma");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Protection of the Hekma");
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    cast_resolve(&mut t, P1, "Comeuppance", &[]);
    always_apply(&mut t, P0, 1);
    cast_resolve(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!(told_to_stop(&t, P0), 3);
}

#[test]
fn a_long_chain_that_uses_up_a_shield_ends_on_its_own() {
    cr!("615.5", "615.7");
    ruling!(
        "Divine Deflection",
        "Immediately afterward, as part of that same prevention effect, Divine Deflection deals its damage."
    );
    // "Prevent the next 600 damage that would be dealt to you ...": P0's Comeuppance answers
    // P1's Divine Deflection 1 damage at a time, 1,200 instructions in all, until it's used
    // up and the last one is dealt.
    let mut t = TestGame::new(2);
    cast_resolve(&mut t, P0, "Comeuppance", &[]);
    supported("Divine Deflection");
    add_mana(&mut t, P1, ManaType::W, 601);
    let deflection = t.hand(P1, "Divine Deflection");
    t.g.turn.priority = Some(P1);
    t.cast(P1, deflection).x(600).target(P0).go();
    t.resolve_all();
    assert!(t.g.player(P1).mana_pool.is_empty());
    cast_resolve(&mut t, P0, "Gut Shot", &[Entity::Player(P1)]);
    assert_eq!(t.g.result, None);
    assert_eq!((t.life(P0), t.life(P1)), (20, 19));
    assert_eq!(told_to_stop(&t, P0) + told_to_stop(&t, P1), 0);
}

#[test]
fn channel_harms_answering_each_other_over_combat_damage() {
    cr!("120.2b", "615.5", "733.3");
    interp!("prevention-followup-loops");
    ruling!(
        "Channel Harm",
        "The new damage is not combat damage, even if the prevented damage was."
    );
    // P1's alone prevents the Giant's combat damage and deals it 3 damage that isn't.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Hill Giant");
    cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
    always_yes(&mut t);
    t.attack(&[(mine, Entity::Player(P1))], &[]);
    let dealt: Vec<(Entity, u32, bool)> = (t.g.turn_events.iter())
        .filter_map(|e| match e {
            Event::Damage {
                target,
                amount,
                combat,
                ..
            } => Some((*target, *amount, *combat)),
            _ => None,
        })
        .collect();
    assert_eq!(dealt, [(ob(mine), 3, false)], "{}", t.dump_log());
    // One each: they answer each other until P0, the active player, chooses differently.
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Channel Harm", &[ob(theirs)]);
    cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
    always_yes(&mut t);
    t.attack(&[(mine, Entity::Player(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert!(t.on_battlefield(mine) && t.on_battlefield(theirs));
    assert_eq!((t.obj_now(mine).damage, t.obj_now(theirs).damage), (0, 0));
    assert_eq!((told_to_stop(&t, P0), told_to_stop(&t, P1)), (1, 0));
}

#[test]
fn each_of_two_loops_begun_by_one_event_ends_by_a_choice_of_its_own() {
    cr!("615.5", "733.3");
    interp!("prevention-followup-loops");
    // A third player's Earthquake: P0's and P1's Channel Harms each prevent some of its
    // damage and begin a chain. The no that ended the first doesn't count as tried in the
    // second.
    let p2 = PlayerId(2);
    supported("Earthquake");
    let mut t = TestGame::new(3);
    let mine = t.battlefield(P0, "Hill Giant");
    let theirs = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Channel Harm", &[ob(theirs)]);
    cast_resolve(&mut t, P1, "Channel Harm", &[ob(mine)]);
    always_yes(&mut t);
    t.lands(p2, "Mountain", 3);
    let quake = t.hand(p2, "Earthquake");
    t.set_step(p2, Step::PrecombatMain);
    let from = t.asked().len();
    t.cast(p2, quake).x(2).go();
    t.resolve();
    assert_eq!(t.g.result, None, "{}", t.dump_log());
    let life: Vec<i32> = t.g.players.iter().map(|p| p.life).collect();
    assert_eq!(life, [20, 20, 18]);
    assert_eq!((t.obj_now(mine).damage, t.obj_now(theirs).damage), (0, 0));
    // P2, the active player, has no choice: P0 is the first in turn order who does.
    assert_eq!((told_to_stop(&t, P0), told_to_stop(&t, P1)), (2, 0));
    assert!(yes_no_asked(&t, P1, from) >= 2);
}

#[test]
fn a_vanguards_shield_against_itself_is_an_endless_loop() {
    cr!("104.4b", "615.5", "615.13");
    interp!("prevention-followup-loops");
    // Stuffy Doll Avatar: "If damage would be dealt to you this turn by a source of your
    // choice, prevent that damage. Stuffy Doll Avatar deals damage to you and target
    // opponent or planeswalker equal to half the damage prevented this way, rounded up."
    // With itself as the source (the copy of the ability Rings of Brighthearth makes: Shock),
    // half of 1 is 1 again. P1's life total goes down each time around, so no game state
    // comes up twice, and nobody can stop it.
    supported("Stuffy Doll Avatar");
    supported("Rings of Brighthearth");
    let mut t = TestGame::new(2);
    let doll = t.command(P0, "Stuffy Doll Avatar");
    t.battlefield(P0, "Rings of Brighthearth");
    t.lands(P0, "Wastes", 2);
    lands_for_cost(&mut t, P1, "Shock");
    let shock = t.hand(P1, "Shock");
    t.g.turn.priority = Some(P1);
    let shock = t.cast(P1, shock).target(P0).go();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[ob(shock)]);
    t.answer_choose(P0, &[ob(doll)]);
    t.g.turn.priority = Some(P0);
    t.activate(P0, doll, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.g.result, Some(GameResult::Draw), "{}", t.dump_log());
    assert_eq!(t.life(P0), 20);
}
