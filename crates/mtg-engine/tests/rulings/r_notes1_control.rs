//! Notes on Marvel Super Heroes (item rulings-notes-1): Construct a Cosmic Cube's last
//! ability, "you control target opponent during their next turn" (CR 724). The same points on
//! Mindslaver are in `tests/cr/r723_controlling_players.rs`.

use crate::r_notes1_common::*;
use crate::r_s01_common::{supported, tokens};
use mtg_engine::ability::{AbilityKind, StepKind};
use mtg_engine::decision::{Action, Agent, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::player_control::{can_see, decider};
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::*;
use std::sync::{Arc, Mutex};

const CUBE: &str = "Construct a Cosmic Cube";

/// (the player whose agent answered, the player the decision was for, the decision).
type Log = Arc<Mutex<Vec<(PlayerId, PlayerId, Decision)>>>;

struct Recorder {
    inner: ScriptedAgent,
    log: Log,
}

impl Agent for Recorder {
    fn decide(&mut self, g: &Game, p: PlayerId, d: &Decision) -> Answer {
        let me = self.inner.player;
        self.log.lock().unwrap().push((me, p, d.clone()));
        self.inner.decide(g, p, d)
    }
    fn only_choice(&mut self, g: &Game, p: PlayerId, d: &Decision) {
        let me = self.inner.player;
        self.log.lock().unwrap().push((me, p, d.clone()));
        self.inner.only_choice(g, p, d);
    }
}

fn recorded(n: usize) -> (TestGame, Log) {
    let mut t = TestGame::new(n);
    let log = Log::default();
    for p in t.g.players.iter().map(|p| p.id).collect::<Vec<_>>() {
        let agent = Recorder {
            inner: ScriptedAgent {
                player: p,
                script: t.script.clone(),
            },
            log: log.clone(),
        };
        t.g.set_agent(p, Box::new(agent));
    }
    (t, log)
}

/// P0's Construct a Cosmic Cube gets its seventh plan counter from P0's second draw of the
/// turn and is sacrificed; its last ability, targeting P1, resolves.
fn cube(t: &mut TestGame) {
    supported(CUBE);
    let plan = t.battlefield(P0, CUBE);
    t.g.add_counters(e(plan), "plan", 6, None);
    t.g.draw_cards(P0, 2);
    t.answer_targets(P0, &[P1.into()]);
    t.resolve_all();
    assert!(!t.on_battlefield(plan));
    assert_eq!(tokens(t, P0).len(), 1);
    // Not yet: it's P1's next turn that P0 controls.
    assert_eq!(decider(&t.g, P1), P1);
}

/// P0 takes `action` for P1, who has priority.
fn act_for_p1(t: &mut TestGame, action: Action) {
    t.answer(P0, DecisionKind::Priority, Answer::Action(action));
    t.g.advance();
}

/// The players whose agents answered for `p` since entry `from` of the log.
fn answered_for(log: &Log, from: usize, p: PlayerId) -> Vec<PlayerId> {
    let mut v: Vec<PlayerId> = log.lock().unwrap()[from..]
        .iter()
        .filter(|(_, q, _)| *q == p)
        .map(|(a, _, _)| *a)
        .collect();
    v.sort();
    v.dedup();
    v
}

#[test]
fn only_the_player_is_controlled_and_they_pay_their_own_costs() {
    cr!("724.3", "724.5a");
    release_note!("Construct a Cosmic Cube", "e7b8ca2a");
    release_note!("Construct a Cosmic Cube", "3fcf532d");
    supported("Prodigal Pyromancer");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    // "{T}: This creature deals 1 damage to any target."
    let pinger = old(&mut t, P1, "Prodigal Pyromancer");
    let theirs = t.battlefield(P1, "Mountain");
    let mine = t.lands(P0, "Mountain", 2);
    let bolts = [t.hand(P1, "Lightning Bolt"), t.hand(P1, "Lightning Bolt")];
    let my_bolt = t.hand(P0, "Lightning Bolt");
    cube(&mut t);
    let cast = |card| Action::Cast {
        card,
        method: CastMethod::Normal,
    };
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(decider(&t.g, P1), P0);
    // P1's Bolt, at P1, with P1's Mountain.
    t.answer_targets(P0, &[P1.into()]);
    act_for_p1(&mut t, cast(bolts[0]));
    let spell = *t.g.stack.last().expect("cast");
    assert_eq!(t.g.obj(spell).controller, P1);
    for permanent in [bears, pinger, theirs] {
        assert_eq!(t.g.obj(permanent).controller, P1);
    }
    assert_eq!(t.g.turn.active, P1);
    assert!(tapped(&t, theirs));
    assert!(mine.iter().all(|m| !tapped(&t, *m)));
    // P1 has no mana left: P0's untapped Mountains can't pay for the second Bolt, and P1
    // can't cast P0's Bolt or tap P0's lands.
    let actions = t.g.legal_actions(P1);
    assert!(!actions.contains(&cast(bolts[1])));
    assert!(!actions.contains(&cast(my_bolt)));
    assert!(!actions
        .iter()
        .any(|a| matches!(a, Action::Activate { source, .. } if mine.contains(source))));
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    // An ability activated for P1 is P1's, and P0 can't activate it for themselves.
    let ability = t.obj_now(pinger).chars.abilities[0].uid;
    let ping = Action::Activate {
        source: pinger,
        ability,
    };
    t.g.turn.priority = Some(P0);
    assert!(!t.g.legal_actions(P0).contains(&ping));
    t.g.turn.priority = Some(P1);
    t.answer_targets(P0, &[P1.into()]);
    act_for_p1(&mut t, ping);
    let activated = *t.g.stack.last().expect("activated");
    assert_eq!(t.g.obj(activated).controller, P1);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 16));
    // "Pay 4 life: This creature gains indestructible until end of turn.": 4 of P1's life.
    let vanguard = t.battlefield(P1, "Adanto Vanguard");
    let ability = (t.obj_now(vanguard).chars.abilities.iter())
        .find(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .expect("an activated ability")
        .uid;
    let pay = Action::Activate {
        source: vanguard,
        ability,
    };
    act_for_p1(&mut t, pay);
    assert_eq!((t.life(P0), t.life(P1)), (20, 12));
    t.resolve_all();
    // The other way around: P0's own Bolt is paid for with P0's lands, not with P1's
    // (untapped again).
    t.advance_to(P1, Step::PrecombatMain);
    t.g.untap(theirs);
    for m in &mine {
        t.g.tap(*m);
    }
    t.g.turn.priority = Some(P0);
    assert!(!t.g.legal_actions(P0).contains(&cast(my_bolt)));
    t.g.untap(mine[0]);
    t.g.recompute();
    assert!(t.g.legal_actions(P0).contains(&cast(my_bolt)));
}

#[test]
fn the_controller_sees_the_cards_in_the_game_the_player_sees() {
    cr!("724.4");
    release_note!("Construct a Cosmic Cube", "6b444ae8");
    release_note!("Construct a Cosmic Cube", "16fa49a8");
    let mut t = TestGame::new(2);
    // P1: a card in hand; a face-down permanent; a card foretold; a library whose top card
    // they may look at (Daredevil: "You may look at the top card of your library any time.");
    // and a sideboard.
    let hand = t.hand(P1, "Grizzly Bears");
    let wish = t.hand(P1, "Burning Wish");
    let morph = t.hand(P1, "Battering Craghorn");
    let poison = t.hand(P1, "Poison the Cup");
    t.set_step(P1, Step::PrecombatMain);
    rich(&mut t, P1);
    t.cast(P1, morph)
        .method(CastMethod::FaceDown(
            mtg_engine::keywords::KeywordKind::Morph,
        ))
        .go();
    t.resolve_all();
    let morph = t.g.current(morph);
    let foretold = crate::r_p216_common::foretell(&mut t, P1, poison);
    let outside = t.custom(P1, (*card("Lava Spike")).clone(), Zone::Outside(P1));
    t.battlefield(P1, "Daredevil, Man Without Fear");
    t.library_top(P1, "Hill Giant");
    t.set_step(P0, Step::PrecombatMain);
    let second = t.library_top(P1, "Forest");
    let top = t.library_top(P1, "Island");
    let hidden = [hand, morph, foretold, top];
    for c in hidden {
        assert!(can_see(&t.g, P1, c), "{:?}", t.g.obj(c).zone);
        assert!(!can_see(&t.g, P0, c), "{:?}", t.g.obj(c).zone);
    }
    cube(&mut t);
    t.advance_to(P1, Step::Upkeep);
    for c in hidden {
        assert!(can_see(&t.g, P0, c), "{:?}", t.g.obj(c).zone);
    }
    // Not what P1 can't see either, and not P1's sideboard.
    assert!(!can_see(&t.g, P0, second));
    assert!(can_see(&t.g, P1, outside) && !can_see(&t.g, P0, outside));
    // P0 has P1 cast Burning Wish ("You may reveal a sorcery card you own from outside the
    // game and put it into your hand"): no card can be chosen.
    t.advance_to(P1, Step::PrecombatMain);
    rich(&mut t, P1);
    let from = t.asked().len();
    act_for_p1(
        &mut t,
        Action::Cast {
            card: wish,
            method: CastMethod::Normal,
        },
    );
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(outside)]);
    t.resolve_all();
    assert_eq!(t.zone(outside), Zone::Outside(P1));
    assert!(!t.asked()[from..].iter().any(|(_, d)| matches!(d,
        Decision::ChooseEntities { candidates, .. } if candidates.contains(&e(outside)))));
    // On their own later turn, P1 can.
    t.clear_answers();
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!can_see(&t.g, P0, hand));
    rich(&mut t, P1);
    let wish = t.hand(P1, "Burning Wish");
    t.cast(P1, wish).go();
    t.answer_yes(P1, true);
    t.answer_choose(P1, &[e(outside)]);
    t.resolve_all();
    assert!(t.in_hand(P1, "Lava Spike"));
}

#[test]
fn every_choice_of_the_players_turn_is_the_controllers() {
    cr!("724.5", "724.8");
    release_note!("Construct a Cosmic Cube", "e8154af6");
    // P1: Flametongue Kavu ("When this creature enters, it deals 4 damage to target
    // creature."), a creature to attack with, and a card to discard at the end of the turn.
    let (mut t, log) = recorded(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let wurm = t.battlefield(P1, "Colossal Dreadmaw");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let kavu = t.hand(P1, "Flametongue Kavu");
    let kept: Vec<ObjectId> = (0..8).map(|_| t.hand(P1, "Island")).collect();
    t.lands(P1, "Mountain", 4);
    cube(&mut t);
    t.advance_to(P1, Step::Upkeep);
    let from = log.lock().unwrap().len();
    t.advance_to(P1, Step::PrecombatMain);
    act_for_p1(
        &mut t,
        Action::Cast {
            card: kavu,
            method: CastMethod::Normal,
        },
    );
    // The triggered ability's target: P1's own Dreadmaw.
    t.answer_targets(P0, &[e(wurm)]);
    t.answer_targets(P1, &[e(bears)]);
    t.resolve_all();
    assert_eq!(t.obj_now(wurm).damage, 4);
    // The attack: the Giant, into P0's Bears and another blocker.
    t.battlefield(P0, "Craw Wurm");
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(giant, P0.into())]),
    );
    t.answer(
        P0,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(bears, giant)]),
    );
    t.advance_to(P1, Step::EndOfCombat);
    t.settle();
    assert!(!t.on_battlefield(bears));
    assert_eq!(t.obj_now(giant).damage, 2);
    // The cleanup step's discard down to seven.
    t.answer_choose(P0, &[e(kept[0]), e(kept[1])]);
    t.advance_to(P0, Step::Upkeep);
    assert_eq!(t.hand_size(P1), 7);
    assert_eq!(answered_for(&log, from, P1), vec![P0]);
    assert_eq!(answered_for(&log, from, P0), vec![P0]);
    // The turn is over: P1 decides again.
    let from = log.lock().unwrap().len();
    t.advance_to(P0, Step::Draw);
    assert_eq!(answered_for(&log, from, P1), vec![P1]);
}

#[test]
fn the_controller_cant_concede_or_agree_to_a_draw_for_the_player() {
    cr!("724.6", "724.5b", "104.3a");
    release_note!("Construct a Cosmic Cube", "88393883");
    release_note!("Construct a Cosmic Cube", "15b9d250");
    let (mut t, log) = recorded(2);
    cube(&mut t);
    t.advance_to(P1, Step::Upkeep);
    assert!(!t.g.legal_actions(P1).contains(&Action::Concede));
    act_for_p1(&mut t, Action::Concede);
    assert!(!t.has_lost(P1) && !t.has_lost(P0));
    // An intentional draw is offered: each player answers for themselves.
    let from = log.lock().unwrap().len();
    t.answer_yes(P0, true);
    t.answer_yes(P1, false);
    assert!(!t.g.propose_intentional_draw());
    assert_eq!(answered_for(&log, from, P1), vec![P1]);
    assert_eq!(t.g.result, None);
    // P1 may concede while controlled.
    assert_eq!(decider(&t.g, P1), P0);
    t.take_action(P1, Action::Concede);
    assert!(t.has_lost(P1));
}

#[test]
fn the_controller_can_make_only_legal_choices_that_are_the_players_to_make() {
    cr!("724.5", "724.5b", "508.1");
    release_note!("Construct a Cosmic Cube", "99a496ea");
    // P1 has two Forests to play, a sorcery and a Pacified creature.
    let mut t = TestGame::new(3);
    let lands = [t.hand(P1, "Forest"), t.hand(P1, "Forest")];
    let sorcery = t.hand(P1, "Divination");
    t.lands(P1, "Island", 3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P1, "Hill Giant");
    let calm = t.battlefield(P1, "Craw Wurm");
    crate::r_s06_common::attach_new(&mut t, P2, "Pacifism", calm);
    let warcraft = t.hand(P2, "Master Warcraft");
    cube(&mut t);
    // A sorcery in the upkeep: not castable, whoever decides. In the main phase it is.
    t.advance_to(P1, Step::Upkeep);
    let divination = Action::Cast {
        card: sorcery,
        method: CastMethod::Normal,
    };
    act_for_p1(&mut t, divination.clone());
    assert!(t.g.stack.is_empty());
    assert_eq!(t.zone(sorcery), Zone::Hand(P1));
    t.advance_to(P1, Step::PrecombatMain);
    act_for_p1(&mut t, divination);
    assert_eq!(t.g.stack.len(), 1);
    t.resolve_all();
    // One land a turn.
    act_for_p1(&mut t, Action::PlayLand { card: lands[0] });
    assert!(t.on_battlefield(lands[0]));
    act_for_p1(&mut t, Action::PlayLand { card: lands[1] });
    assert_eq!(t.zone(lands[1]), Zone::Hand(P1));
    // P2's Master Warcraft ("You choose which creatures attack this turn."): P2, not P0,
    // makes the choice that would be P1's.
    t.advance_to(P1, Step::BeginningOfCombat);
    rich(&mut t, P2);
    t.cast(P2, warcraft).go();
    t.resolve_all();
    assert_eq!(decider(&t.g, P1), P0);
    t.answer(
        P0,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(giant, P2.into())]),
    );
    t.answer(
        P2,
        DecisionKind::Attackers,
        Answer::Attackers(vec![(bears, P0.into())]),
    );
    assert!(t
        .g
        .run_until(10_000, |g| g.turn.step == Step::DeclareAttackers
            && g.turn.stage == Stage::Priority));
    assert!(t.g.is_attacking(bears));
    assert!(!t.g.is_attacking(giant));
    // Without it, P0 can have the 6/4 Wurm attack, but not once it's Pacified.
    for pacified in [false, true] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        if pacified {
            crate::r_s06_common::attach_new(&mut t, P0, "Pacifism", wurm);
        }
        cube(&mut t);
        t.advance_to(P1, Step::BeginningOfCombat);
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(wurm, P0.into())]),
        );
        t.advance_to(P1, Step::End);
        assert_eq!(t.life(P0), if pacified { 20 } else { 14 });
    }
}

#[test]
fn a_skipped_turn_isnt_the_next_turn() {
    cr!("724.1", "724.1b");
    release_note!("Construct a Cosmic Cube", "10ef71fb");
    let mut t = TestGame::new(2);
    cube(&mut t);
    t.g.players[1].skips.push(StepKind::Turn);
    let turn = t.g.turn.number;
    assert!(t.g.run_until(1_000, |g| g.turn.number == turn + 1));
    assert_eq!(t.g.turn.active, P0);
    assert_eq!(decider(&t.g, P1), P1);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(decider(&t.g, P1), P0);
    // And only that one.
    t.advance_to(P0, Step::Upkeep);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(decider(&t.g, P1), P1);
}
