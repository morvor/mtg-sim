//! Release-note item rulings-notes-2 (Marvel Super Heroes) — combat (CR 506–511), damage
//! dealt this turn, and losing the game to poison.

use crate::r_notes_2_common::{abilities_of, hurt};
use crate::r_oct26_1_common::{cast_resolve, e, plus1};
use crate::r_oct26_3_common::FOE;
use crate::r_p050_common::two_headed_giant;
use crate::r_p079_common::enter_attacking;
use crate::r_s01_common::{attack_with, block_and_finish, supported};
use crate::r_s02_common::{can_attack, destroy, target_candidates};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::attach_new;
use crate::r_s21_common::{blocks_now, legal_blocks};
use crate::r_s24_common::tapped;
use crate::r_s25_common::cast_new;
use mtg_engine::decision::Answer;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P0_FACE: Entity = Entity::Player(P0);

#[test]
fn the_void_attacks_only_if_it_can_and_never_for_a_cost() {
    cr!("508.1d", "508.1a", "508.1h", "302.6");
    release_note!("The Sentry, Golden Guardian", "bdaf91bd");
    supported("The Sentry, Golden Guardian");
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Why {
        Able,
        Tapped,
        NewlyControlled,
        CostPaid,
        CostNotPaid,
    }
    use Why::*;
    for why in [Able, Tapped, NewlyControlled, CostPaid, CostNotPaid] {
        // P1 gets The Void.
        let mut t = TestGame::new(2);
        t.answer_targets(P0, &[FOE]);
        enter(&mut t, P0, "The Sentry, Golden Guardian");
        t.resolve_all();
        let void = crate::r_s01_common::tokens(&t, P1)[0];
        let other = t.battlefield(P1, "Hill Giant");
        if why != NewlyControlled {
            t.g.objects[void.0 as usize].summoning_sick = false;
        }
        t.set_step(P1, Step::BeginningOfCombat);
        match why {
            Tapped => {
                t.g.tap(void);
            }
            CostPaid | CostNotPaid => {
                t.battlefield(P0, "Propaganda");
                t.lands(P1, "Wastes", 4);
            }
            _ => {}
        }
        assert_eq!(
            can_attack(&mut t, void),
            !matches!(why, Tapped | NewlyControlled)
        );
        // P1 declares nothing, or The Void and pays {2}.
        let legal = |t: &mut TestGame, a: &[(ObjectId, Entity)]| {
            t.g.recompute();
            let options = mtg_engine::combat::attack_options(&t.g);
            mtg_engine::combat::attack_declaration_legal(&t.g, &options, a)
        };
        assert_eq!(legal(&mut t, &[]), why != Able, "{why:?}");
        assert_eq!(legal(&mut t, &[(other, P0_FACE)]), why != Able, "{why:?}");
        let attackers = if why == CostPaid {
            vec![(void, P0_FACE)]
        } else {
            vec![]
        };
        t.attack(&attackers, &[]);
        let attacked = matches!(why, Able | CostPaid);
        assert_eq!(t.life(P0), if attacked { 15 } else { 20 }, "{why:?}");
    }
}

#[test]
fn spy_kit_looks_at_the_creatures_declared_as_attackers() {
    cr!("506.5", "508.4", "506.4", "805.10");
    release_note!("S.H.I.E.L.D. Spy Kit", "6fced51d");
    supported("S.H.I.E.L.D. Spy Kit");
    // (attackers besides the equipped one, a teammate's, triggers)
    for (mine, mates, triggers) in [(0, 0, 1), (1, 0, 0), (0, 1, 0)] {
        let mut t = two_headed_giant();
        let agent = t.battlefield(P0, "Hill Giant");
        attach_new(&mut t, P0, "S.H.I.E.L.D. Spy Kit", agent);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let mate = t.battlefield(P1, "Grizzly Bears");
        let foe = Entity::Player(P2);
        let mut attackers = vec![(agent, foe)];
        if mine == 1 {
            attackers.push((bears, foe));
        }
        if mates == 1 {
            attackers.push((mate, foe));
        }
        attack_with(&mut t, &attackers);
        let count = |t: &TestGame| crate::r_s01_common::triggers_on_stack(t, "attacks alone");
        assert_eq!(count(&t), triggers, "{mine} {mates}");
        // Removed from combat or entering attacking: nothing changes.
        for c in [bears, mate] {
            if t.g.is_attacking(c) {
                destroy(&mut t, c);
            }
        }
        assert_eq!(count(&t), triggers, "{mine} {mates}");
        if triggers == 1 {
            enter_attacking(&mut t, P0, "Grizzly Bears", foe);
            assert_eq!(count(&t), 1);
            assert!(tapped(&t, agent));
        }
        t.resolve_all();
        assert_eq!(tapped(&t, agent), triggers == 0);
        assert!(
            t.g.is_attacking(agent),
            "untapping doesn't remove it from combat"
        );
    }
}

#[test]
fn a_creature_that_was_legally_blocked_stays_blocked() {
    cr!("509.1b", "509.1h", "509.1c");
    release_note!("Speed, Young Avenger", "42e8227d");
    release_note!("Stature, Size Shifter", "fc4fb20a");
    supported("Speed, Young Avenger");
    supported("Stature, Size Shifter");
    // Speed's ability resolves before or after blocks.
    for before in [true, false] {
        let mut t = TestGame::new(2);
        let speed = t.battlefield(P0, "Speed, Young Avenger");
        let wall = t.battlefield(P1, "Wall of Stone");
        attack_with(&mut t, &[(speed, FOE)]);
        let evade = |t: &mut TestGame| {
            add_mana(t, P0, ManaType::R, 1);
            cast_new(t, P0, "Shock", &[FOE]);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[e(speed)]);
            t.resolve_all();
        };
        if before {
            evade(&mut t);
            assert!(!legal_blocks(&mut t, P1, &[(wall, speed)]));
            block_and_finish(&mut t, P1, &[(wall, speed)]);
            assert_eq!(t.life(P1), 16, "Shock and Speed");
            continue;
        }
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wall, speed)]),
        );
        t.advance_to(P0, Step::DeclareBlockers);
        evade(&mut t);
        assert_eq!(blocks_now(&t), vec![(wall, speed)]);
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), 18, "only the Shock");
        assert_eq!(t.obj_now(wall).damage, 2);
    }
    // Stature with two counters is blocked; then her power is 1 or 0.
    for shrink in ["Disfigure", "Sorceress Queen"] {
        let mut t = TestGame::new(2);
        let stature = t.battlefield(P0, "Stature, Size Shifter");
        let wall = t.battlefield(P1, "Wall of Stone");
        attack_with(&mut t, &[(stature, FOE)]);
        assert!(!legal_blocks(&mut t, P1, &[(wall, stature)]), "power 1");
        crate::r_s29_common::put_counters(&mut t, stature, "+1/+1", 2);
        assert!(legal_blocks(&mut t, P1, &[(wall, stature)]), "power 3");
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(wall, stature)]),
        );
        t.advance_to(P0, Step::DeclareBlockers);
        if shrink == "Disfigure" {
            cast_resolve(&mut t, P1, shrink, &[e(stature)]);
        } else {
            let c = t.g.obj_mut(stature);
            c.counters.insert("+1/+1".into(), 0);
            t.g.dirty = true;
            t.g.recompute();
        }
        assert_eq!(t.pt(stature).0, 1);
        assert_eq!(
            plus1(&t, stature),
            if shrink == "Disfigure" { 2 } else { 0 }
        );
        assert_eq!(blocks_now(&t), vec![(wall, stature)]);
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), 20);
        assert_eq!(t.obj_now(wall).damage, 1);
    }
}

#[test]
fn red_guardian_finds_a_creature_whatever_became_of_what_it_damaged() {
    cr!("120.6", "608.2i", "603.3d", "800.4a");
    release_note!("Red Guardian, Super-Soldier", "7ad6fd99");
    supported("Red Guardian, Super-Soldier");
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Hurt {
        Creature,
        Player,
        Nothing,
    }
    for whom in [Hurt::Creature, Hurt::Player, Hurt::Nothing] {
        let mut t = TestGame::new(3);
        let culprit = t.battlefield(P1, "Hill Giant");
        let innocent = t.battlefield(P1, "Hill Giant");
        let mine = t.battlefield(P0, "Hill Giant");
        match whom {
            Hurt::Creature => {
                let victim = t.battlefield(P0, "Grizzly Bears");
                hurt(&mut t, culprit, e(victim), 3);
                t.settle();
                assert!(!t.on_battlefield(victim));
            }
            Hurt::Player => {
                hurt(&mut t, culprit, Entity::Player(P2), 3);
                t.settle();
                t.take_action(P2, mtg_engine::decision::Action::Concede);
                assert!(t.has_lost(P2));
            }
            Hurt::Nothing => {}
        }
        // P0's own creature that dealt damage isn't one an opponent controls.
        hurt(&mut t, mine, FOE, 3);
        t.settle();
        let from = t.asked().len();
        t.answer_targets(P0, &[e(culprit)]);
        let red = enter(&mut t, P0, "Red Guardian, Super-Soldier");
        if whom == Hurt::Nothing {
            assert_eq!(t.stack_len(), 0, "no legal target");
            continue;
        }
        assert_eq!(abilities_of(&t, red).len(), 1);
        assert_eq!(target_candidates(&t, P0, from), vec![vec![e(culprit)]]);
        t.resolve_all();
        assert!(!t.on_battlefield(culprit), "{whom:?}");
        assert!(t.on_battlefield(innocent) && t.on_battlefield(mine));
    }
    // A creature that left and came back is a new object, which has dealt no damage.
    let mut t = TestGame::new(2);
    let culprit = t.battlefield(P1, "Hill Giant");
    hurt(&mut t, culprit, P0_FACE, 3);
    move_to(&mut t, culprit, Zone::Exile);
    move_to(&mut t, culprit, Zone::Battlefield);
    assert!(t.on_battlefield(culprit));
    enter(&mut t, P0, "Red Guardian, Super-Soldier");
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn ten_poison_counters_lose_the_game_before_anyone_can_respond() {
    cr!("704.5c", "704.3", "702.21a", "104.3d");
    release_note!("The Serpent Society", "0ab41e25");
    supported("The Serpent Society");
    // P1 targets the Serpent Society and pays its ward cost, five poison counters.
    for poison in [0, 4, 5] {
        let mut t = TestGame::new(3);
        let snakes = t.battlefield(P0, "The Serpent Society");
        t.g.players[P1.idx()]
            .counters
            .insert("poison".into(), poison);
        cast_new(&mut t, P1, "Lightning Bolt", &[e(snakes)]);
        t.settle();
        assert_eq!(t.stack_len(), 2, "ward");
        t.answer_yes(P1, true);
        let from = t.asked().len();
        t.resolve();
        t.settle();
        let now = t.g.players[P1.idx()].counters.get("poison").copied();
        assert_eq!(now, Some(poison + 5));
        assert_eq!(t.has_lost(P1), poison + 5 >= 10, "{poison}");
        if poison == 5 {
            // Nobody was given priority first, and P1's spell left the game.
            assert!(!t
                .offered_since(from)
                .iter()
                .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::Priority { .. })));
            assert_eq!(t.stack_len(), 0);
        }
        t.resolve_all();
        assert!(t.on_battlefield(snakes));
        assert_eq!(t.obj_now(snakes).damage, if poison == 5 { 0 } else { 3 });
    }
}
