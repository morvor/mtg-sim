//! Notes on Marvel Super Heroes (item rulings-notes-3): combat. Creatures that stay in combat
//! or stay blocked, creatures that must attack, commanders that attack, and creatures that
//! enter attacking.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::{can_attack, destroy};
use crate::r_s05_common::move_to;
use crate::r_s06_common::{give_control, has_kw};
use crate::r_s07_common::damage_on;
use crate::r_s09_common::{declare, legal_attack, to_combat};
use crate::r_s26_common::modify_until_eot;
use mtg_engine::ability::*;
use mtg_engine::designations::become_monarch;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The defending player `dp` blocks so, and the game goes on to `step` of this combat, with what
/// triggered on the stack.
fn block(t: &mut TestGame, dp: PlayerId, blocks: &[(ObjectId, ObjectId)], step: Step) {
    let ap = t.g.turn.active;
    t.answer(
        dp,
        DecisionKind::Blockers,
        Answer::Blockers(blocks.to_vec()),
    );
    t.advance_to(ap, step);
    t.settle();
}

fn pump(t: &mut TestGame, id: ObjectId, p: i32, q: i32) {
    modify_until_eot(
        t,
        id,
        vec![Modification::ModifyPT(Value::c(p), Value::c(q))],
    );
}

/// Makes the card `p`'s commander.
fn lead(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    let id = t.g.current(id);
    t.g.objects[id.0 as usize].is_commander = true;
    let name = t.g.obj(id).chars.name.to_string();
    t.g.players[p.idx()].commander_names.push(name.into());
    t.g.dirty = true;
    t.settle();
}

/// What the creature is attacking.
fn attacked(t: &TestGame, id: ObjectId) -> Option<Entity> {
    (t.g.combat.as_ref()).and_then(|c| c.attack_target(t.g.current(id)))
}

// --- Once blocked, once attacking --------------------------------------------------------------------

#[test]
fn ant_man_stays_blocked_whatever_happens_to_the_powers() {
    cr!("509.1b", "509.1h", "510.1c");
    release_note!("Ant-Man, Elusive Avenger", "b8819a57");
    const ANT_MAN: &str = "Ant-Man, Elusive Avenger";
    supported(ANT_MAN);
    // Ant-Man is 1/2; the blocker a Llanowar Elves (1/1). Then one of the powers changes.
    for (ant, elf) in [(0, 0), (0, 5), (-1, 0), (4, 0)] {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, ANT_MAN);
        let elves = t.battlefield(P1, "Llanowar Elves");
        attack_with(&mut t, &[(id, P1.into())]);
        assert!(t.g.can_block(elves, id));
        block(&mut t, P1, &[(elves, id)], Step::DeclareBlockers);
        pump(&mut t, elves, elf, 0);
        pump(&mut t, id, ant, 5);
        assert!(t.g.combat.as_ref().unwrap().is_blocked(id));
        assert_eq!(t.g.combat.as_ref().unwrap().blockers_of(id), vec![elves]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(t.life(P1), 20);
        assert!(tokens(&t, P0).is_empty());
        assert_eq!(damage_on(&t, id) as i32, 1 + elf);
        assert_eq!(t.on_battlefield(elves), 1 + ant < 1);
    }
    // Before blockers are declared the same changes do count.
    for (ant, elf, can) in [(0, 0, true), (0, 1, false), (1, 1, true), (-1, 0, false)] {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, ANT_MAN);
        let elves = t.battlefield(P1, "Llanowar Elves");
        attack_with(&mut t, &[(id, P1.into())]);
        pump(&mut t, elves, elf, 0);
        pump(&mut t, id, ant, 0);
        assert_eq!(t.g.can_block(elves, id), can, "{ant} {elf}");
    }
}

#[test]
fn bast_goes_on_attacking_and_blocking_without_the_others() {
    cr!("508.1c", "509.1b", "506.4");
    release_note!("Bast, Panther Goddess", "4f9463a9");
    const BAST: &str = "Bast, Panther Goddess";
    supported(BAST);
    for others in [1, 2] {
        // Attacking.
        let mut t = TestGame::new(2);
        let bast = t.battlefield(P0, BAST);
        let team: Vec<ObjectId> = (0..others)
            .map(|_| t.battlefield(P0, "Grizzly Bears"))
            .collect();
        to_combat(&mut t, P0);
        assert_eq!(can_attack(&mut t, bast), others == 2);
        if others == 2 {
            t.answer_targets(P0, &[e(bast)]);
            attack_with(&mut t, &[(bast, P1.into())]);
            for c in &team {
                destroy(&mut t, *c);
            }
            assert!(t.g.is_attacking(bast));
            t.resolve_all();
            // She counts herself.
            assert_eq!(t.pt(bast), (5, 5));
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 15);
        }
        // Blocking.
        let mut t = TestGame::new(2);
        let bast = t.battlefield(P0, BAST);
        let team: Vec<ObjectId> = (0..others)
            .map(|_| t.battlefield(P0, "Grizzly Bears"))
            .collect();
        let giant = t.battlefield(P1, "Hill Giant");
        t.set_step(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &[(giant, P0.into())]);
        assert_eq!(t.g.can_block(bast, giant), others == 2);
        if others == 2 {
            block(&mut t, P0, &[(bast, giant)], Step::DeclareBlockers);
            for c in &team {
                destroy(&mut t, *c);
            }
            assert!(t.g.is_blocking(bast));
            t.advance_to(P1, Step::CombatDamage);
            t.settle();
            assert_eq!(t.life(P0), 20);
            assert_eq!(damage_on(&t, bast), 3);
            assert!(!t.on_battlefield(giant));
        }
    }
}

#[test]
fn queen_mother_ramonda_removes_no_attacker_from_combat() {
    cr!("508.1c", "506.4", "726.3");
    release_note!("Queen Mother Ramonda", "7d5d93f6");
    const RAMONDA: &str = "Queen Mother Ramonda";
    supported(RAMONDA);
    // P1's creatures attack P0. As they do P0 is the monarch, or P2 is.
    for monarch in [P0, P2] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, RAMONDA);
        let giant = t.battlefield(P1, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        become_monarch(&mut t.g, monarch);
        to_combat(&mut t, P1);
        // Power 2 can't attack the monarch, but can attack someone else.
        let free = monarch != P0;
        assert_eq!(legal_attack(&mut t, &[(bears, P0.into())]), free);
        assert!(legal_attack(&mut t, &[(bears, P2.into())]));
        assert!(legal_attack(&mut t, &[(giant, P0.into())]));
        let mut team = vec![(giant, P0.into())];
        if free {
            team.push((bears, P0.into()));
        }
        attack_with(&mut t, &team);
        if free {
            become_monarch(&mut t.g, P0);
        }
        pump(&mut t, giant, -2, 0);
        assert_eq!(t.g.monarch, Some(P0));
        assert!(team.iter().all(|(c, _)| t.g.is_attacking(*c)));
        t.advance_to(P1, Step::CombatDamage);
        assert_eq!(t.life(P0), 20 - 1 - if free { 2 } else { 0 });
    }
}

#[test]
fn menace_gained_after_the_block_changes_nothing() {
    cr!("702.111b", "509.1h");
    release_note!("The Immortal Weapons", "6c3dd793");
    const WEAPONS: &str = "The Immortal Weapons";
    supported(WEAPONS);
    // The spell that triggers the ability is cast before blocks, or after.
    for late in [true, false] {
        let mut t = TestGame::new(2);
        let weapons = t.battlefield(P0, WEAPONS);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        attack_with(&mut t, &[(bears, P1.into())]);
        let menace = |t: &mut TestGame| {
            t.answer_targets(P0, &[e(bears)]);
            cast_rich(t, P0, "Angel's Mercy", &[]);
            t.settle();
            assert_eq!(waiting(t, weapons), 1);
            t.resolve();
            assert!(has_kw(t, bears, KeywordKind::Menace));
            t.resolve_all();
        };
        if !late {
            menace(&mut t);
        }
        block(&mut t, P1, &[(giant, bears)], Step::DeclareBlockers);
        assert_eq!(t.g.combat.as_ref().unwrap().is_blocked(bears), late);
        if late {
            menace(&mut t);
            assert!(t.g.combat.as_ref().unwrap().is_blocked(bears));
            assert!(t.g.is_blocking(giant));
        }
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        // 4 damage: to the Giant, or to P1.
        assert_eq!(t.life(P1), if late { 20 } else { 16 });
        assert_eq!(t.on_battlefield(giant), !late);
        assert_eq!(t.on_battlefield(bears), !late);
    }
}

// --- Creatures that must attack ----------------------------------------------------------------------

const GALACTUS: &str = "Galactus, Devourer of Worlds";
const SURFER: &str = "Silver Surfer, Galactus's Herald";

#[test]
fn galactus_attacks_an_opponent_with_the_most_life_unless_the_surfer_is_there() {
    cr!("508.1d", "508.1b");
    release_note!("Galactus, Devourer of Worlds", "85120b69");
    release_note!("Galactus, Devourer of Worlds", "fea90fc3");
    supported(GALACTUS);
    // The life totals of P1, P2 and P3, and the players Galactus may attack. P0's own life total
    // (40) doesn't matter.
    for (lives, may) in [
        ([20, 21, 10], vec![P2]),
        ([30, 21, 10], vec![P1]),
        ([20, 20, 10], vec![P1, P2]),
        ([5, 5, 5], vec![P1, P2, P3]),
    ] {
        for surfer in [None, Some(P0), Some(P1)] {
            let mut t = TestGame::new(4);
            let id = t.battlefield(P0, GALACTUS);
            if let Some(p) = surfer {
                t.battlefield(p, SURFER);
            }
            t.g.players[P0.idx()].life = 40;
            for (p, n) in [P1, P2, P3].into_iter().zip(lives) {
                t.g.players[p.idx()].life = n;
            }
            to_combat(&mut t, P0);
            let free = surfer == Some(P0);
            for p in [P1, P2, P3] {
                assert_eq!(
                    legal_attack(&mut t, &[(id, p.into())]),
                    free || may.contains(&p),
                    "{lives:?} {p} {surfer:?}"
                );
            }
            assert_eq!(legal_attack(&mut t, &[]), free, "{lives:?} {surfer:?}");
        }
    }
    // A Surfer that's gone by the time attackers are declared doesn't free him; one that arrived
    // just before does.
    let mut t = TestGame::new(2);
    let id = t.battlefield(P0, GALACTUS);
    let surfer = t.battlefield(P0, SURFER);
    to_combat(&mut t, P0);
    destroy(&mut t, surfer);
    assert!(!legal_attack(&mut t, &[]));
    assert_eq!(declare(&mut t, P0, &[]), vec![(id, P1.into())]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, GALACTUS);
    to_combat(&mut t, P0);
    t.battlefield(P0, SURFER);
    assert!(declare(&mut t, P0, &[]).is_empty());
}

#[test]
fn galactus_and_hulk_attack_only_if_they_can_and_it_is_free() {
    cr!("508.1a", "508.1d", "302.6");
    release_note!("Galactus, Devourer of Worlds", "88a165cb");
    release_note!("Hulk, Always Angry", "8f4a8f01");
    for name in [GALACTUS, "Hulk, Always Angry"] {
        crate::r_p065_combat::attacks_if_able_but_not_when_tapped_or_costly(name);
        // He came under P0's control this turn: by entering, or by changing sides.
        for stolen in [false, true] {
            let mut t = TestGame::new(2);
            let id = if stolen {
                let id = t.battlefield(P1, name);
                give_control(&mut t, id, P0);
                id
            } else {
                t.battlefield_sick(P0, name)
            };
            to_combat(&mut t, P0);
            assert!(!can_attack(&mut t, id));
            assert!(legal_attack(&mut t, &[]), "{name}");
            assert!(declare(&mut t, P0, &[]).is_empty());
        }
    }
    // Galactus with a cost to attack only the opponent with the most life: he may stay home, and
    // needn't attack the other one.
    let mut t = TestGame::new(3);
    let id = t.battlefield(P0, GALACTUS);
    t.battlefield(P2, "Ghostly Prison");
    t.g.players[P2.idx()].life = 30;
    t.lands(P0, "Plains", 2);
    to_combat(&mut t, P0);
    assert!(legal_attack(&mut t, &[]));
    assert!(legal_attack(&mut t, &[(id, P2.into())]));
}

#[test]
fn silver_surfers_target_attacks_the_player_only_if_it_can_and_it_is_free() {
    cr!("508.1a", "508.1d", "302.6");
    release_note!("Silver Surfer, Galactus's Herald", "988539ab");
    supported(SURFER);
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Case {
        Free,
        Tapped,
        Sick,
        Costly,
        CostlyElsewhere,
    }
    for case in [
        Case::Free,
        Case::Tapped,
        Case::Sick,
        Case::Costly,
        Case::CostlyElsewhere,
    ] {
        // P0's Surfer hits P2; the target is P1's creature, which attacks P2 in P1's turn.
        let mut t = TestGame::new(3);
        let surfer = t.battlefield(P0, SURFER);
        let giant = t.battlefield(P1, "Hill Giant");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_targets(P0, &[e(giant)]);
        attack_with(&mut t, &[(surfer, P2.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        assert_eq!(abilities(&t), vec![(surfer, vec![e(giant)])]);
        t.resolve_all();
        match case {
            Case::Costly => {
                t.battlefield(P2, "Ghostly Prison");
            }
            Case::CostlyElsewhere => {
                t.battlefield(P0, "Ghostly Prison");
            }
            _ => {}
        }
        t.lands(P1, "Plains", 4);
        t.advance_to(P1, Step::PrecombatMain);
        match case {
            Case::Tapped => {
                t.g.tap(giant);
            }
            Case::Sick => t.g.objects[giant.0 as usize].summoning_sick = true,
            _ => {}
        }
        t.settle();
        to_combat(&mut t, P1);
        let must = matches!(case, Case::Free | Case::CostlyElsewhere);
        assert_eq!(legal_attack(&mut t, &[]), !must, "{case:?}");
        assert_eq!(
            legal_attack(&mut t, &[(bears, P0.into())]),
            !must,
            "{case:?}"
        );
        let can = !matches!(case, Case::Tapped | Case::Sick);
        assert_eq!(legal_attack(&mut t, &[(giant, P2.into())]), can, "{case:?}");
        // Attacking P0 instead isn't good enough.
        assert_eq!(
            legal_attack(&mut t, &[(giant, P0.into())]),
            can && !must,
            "{case:?}"
        );
        if must {
            assert_eq!(declare(&mut t, P1, &[]), vec![(giant, P2.into())]);
        } else {
            assert!(declare(&mut t, P1, &[]).is_empty(), "{case:?}");
        }
    }
}

// --- Commanders that attack ---------------------------------------------------------------------------

#[test]
fn wkabi_looks_for_the_artifact_both_times() {
    cr!("603.4", "202.3");
    release_note!("W'Kabi, Shield of the Nation", "ef6d7444");
    const WKABI: &str = "W'Kabi, Shield of the Nation";
    supported(WKABI);
    // The artifact as P0 attacks and as the ability resolves (Thran Dynamo has mana value 4,
    // Gilded Lotus 5, Sol Ring 1).
    for (first, then, triggers, rhinos) in [
        (None, None, 0, 0),
        (Some("Sol Ring"), None, 0, 0),
        (Some("Thran Dynamo"), Some("Thran Dynamo"), 1, 1),
        (Some("Thran Dynamo"), Some("Gilded Lotus"), 1, 1),
        (Some("Thran Dynamo"), Some("Sol Ring"), 1, 0),
        (Some("Thran Dynamo"), None, 1, 0),
        (None, Some("Thran Dynamo"), 0, 0),
    ] {
        let mut t = TestGame::new(2);
        let wkabi = t.battlefield(P0, WKABI);
        let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
        lead(&mut t, P0, leader);
        t.battlefield(P1, "Thran Dynamo");
        let artifact = first.map(|n| t.battlefield(P0, n));
        attack_with(&mut t, &[(leader, P1.into())]);
        let case = format!("{first:?} {then:?}");
        assert_eq!(waiting(&t, wkabi), triggers, "{case}");
        if first != then {
            if let Some(a) = artifact {
                move_to(&mut t, a, Zone::Exile);
            }
            if let Some(n) = then {
                t.battlefield(P0, n);
            }
        }
        t.settle();
        assert_eq!(waiting(&t, wkabi), triggers, "{case}");
        t.resolve_all();
        let made = tokens(&t, P0);
        assert_eq!(made.len(), rhinos, "{case}");
        assert!(made.iter().all(|r| t.pt(*r) == (4, 4)
            && has_kw(&t, *r, KeywordKind::Trample)
            && !t.g.is_attacking(*r)));
    }
    // Attacking without the commander, or with P1's, doesn't do it; nor does P1 attacking with
    // theirs.
    for (attacker, attacking) in [("Grizzly Bears", P0), ("Kongming", P0), ("Kongming", P1)] {
        let mut t = TestGame::new(2);
        let wkabi = t.battlefield(P0, WKABI);
        let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
        lead(&mut t, P0, leader);
        t.battlefield(P0, "Thran Dynamo");
        let attacker = if attacker == "Grizzly Bears" {
            t.battlefield(attacking, attacker)
        } else {
            let id = t.battlefield(P1, "Kongming, \"Sleeping Dragon\"");
            lead(&mut t, P1, id);
            crate::r_s06_common::give_control(&mut t, id, attacking);
            t.g.objects[id.0 as usize].summoning_sick = false;
            id
        };
        if attacking == P1 {
            t.set_step(P1, Step::BeginningOfCombat);
        }
        let other = if attacking == P1 { P0 } else { P1 };
        attack_with(&mut t, &[(attacker, other.into())]);
        assert!(t.g.is_attacking(attacker));
        assert_eq!(waiting(&t, wkabi), 0);
    }
}

const JOCASTA: &str = "Jocasta, Automaton Avenger";

#[test]
fn jocasta_grows_for_her_controllers_commander_whoever_controls_it() {
    cr!("903.3", "510.2", "603.2");
    release_note!("Jocasta, Automaton Avenger", "849f3d8f");
    supported(JOCASTA);
    // P0 owns Jocasta and the commander Isamaru; who controls Isamaru, and whom it hits.
    for (by, hits) in [(P0, P1), (P1, P0), (P1, P2)] {
        let mut t = TestGame::new(3);
        let jocasta = t.battlefield(P0, JOCASTA);
        let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
        lead(&mut t, P0, leader);
        // P1's own commander is no concern of Jocasta's.
        let other = t.battlefield(by, "Kid Loki");
        if by == P1 {
            lead(&mut t, P1, other);
            give_control(&mut t, leader, by);
        }
        t.g.objects[leader.0 as usize].summoning_sick = false;
        t.set_step(by, Step::BeginningOfCombat);
        attack_with(&mut t, &[(leader, hits.into()), (other, hits.into())]);
        t.advance_to(by, Step::CombatDamage);
        t.settle();
        assert_eq!(waiting(&t, jocasta), 1, "{by} {hits}");
        t.resolve_all();
        assert_eq!(plus1(&t, jocasta), 1);
    }
    // Jocasta is P0's commander, and P1 controls her: she isn't P1's commander. Under P0's own
    // control she does see herself.
    for stolen in [true, false] {
        let mut t = TestGame::new(2);
        let jocasta = t.battlefield(P0, JOCASTA);
        lead(&mut t, P0, jocasta);
        let (by, foe) = if stolen { (P1, P0) } else { (P0, P1) };
        if stolen {
            give_control(&mut t, jocasta, P1);
            t.g.objects[jocasta.0 as usize].summoning_sick = false;
        }
        t.set_step(by, Step::BeginningOfCombat);
        attack_with(&mut t, &[(jocasta, foe.into())]);
        t.advance_to(by, Step::CombatDamage);
        t.settle();
        assert_eq!(t.life(foe), 18);
        assert_eq!(waiting(&t, jocasta), usize::from(!stolen));
    }
}

#[test]
fn jocasta_returns_attacking_whoever_her_controller_chooses() {
    cr!("508.4", "508.3a", "506.3");
    release_note!("Jocasta, Automaton Avenger", "0ef17e0c");
    release_note!("Jocasta, Automaton Avenger", "21324dca");
    // The commander attacks P1. Jocasta can attack P1, P2, P2's planeswalker, or a battle that P2
    // protects, but not P0's own planeswalker.
    for choice in 0..4 {
        let mut t = TestGame::new(3);
        let jocasta = t.graveyard(P0, JOCASTA);
        let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
        lead(&mut t, P0, leader);
        // Hellrider: "Whenever a creature you control attacks, this
        // creature deals 1 damage to the player or planeswalker it's attacking."
        let hellrider = t.battlefield(P0, "Hellrider");
        let walker = t.battlefield(P2, "Jace Beleren");
        t.battlefield(P0, "Jace Beleren");
        let siege = crate::r_oct26_3_common::siege(&mut t, P0, P2);
        let defense = t.counters(siege, "defense");
        attack_with(&mut t, &[(leader, P1.into())]);
        assert_eq!(waiting(&t, jocasta), 1);
        // The commander's attack.
        assert_eq!(waiting(&t, hellrider), 1);
        let want: Entity = [P1.into(), P2.into(), e(walker), e(siege)][choice];
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[want]);
        while waiting(&t, jocasta) > 0 {
            t.resolve();
        }
        let mut options = crate::r_p017_common::choice_candidates(&t, from);
        assert_eq!(options.len(), 1);
        options[0].sort();
        let mut all: Vec<Entity> = vec![P1.into(), P2.into(), e(walker), e(siege)];
        all.sort();
        assert_eq!(options[0], all);
        assert!(tapped(&t, jocasta));
        assert_eq!(attacked(&t, jocasta), Some(want));
        assert_eq!(attacked(&t, leader), Some(P1.into()));
        // She wasn't declared: no more triggers.
        assert!(waiting(&t, hellrider) <= 1);
        t.resolve_all();
        assert_eq!((t.life(P1), t.life(P2)), (19, 20));
        t.advance_to(P0, Step::EndOfCombat);
        t.resolve_all();
        let two = |c: usize| if choice == c { 2 } else { 0 };
        assert_eq!((t.life(P1), t.life(P2)), (17 - two(0), 20 - two(1)));
        assert_eq!(t.counters(walker, "loyalty"), 3 - two(2) as u32);
        assert_eq!(t.counters(siege, "defense"), defense - two(3) as u32);
    }
    // Her controller may leave her there; with the commander at home nothing triggers.
    for with in [true, false] {
        let mut t = TestGame::new(2);
        let jocasta = t.graveyard(P0, JOCASTA);
        let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
        let bears = t.battlefield(P0, "Grizzly Bears");
        lead(&mut t, P0, leader);
        attack_with(&mut t, &[(if with { leader } else { bears }, P1.into())]);
        assert_eq!(waiting(&t, jocasta), usize::from(with));
        t.answer_yes(P0, false);
        t.resolve_all();
        assert!(t.in_graveyard(P0, JOCASTA));
    }
}

#[test]
fn endless_ranks_of_hydra_sees_the_stolen_commander_attack() {
    cr!("903.3", "508.3a", "113.6m");
    release_note!("Endless Ranks of HYDRA", "08b97d97");
    const RANKS: &str = "Endless Ranks of HYDRA";
    supported(RANKS);
    // P0's commander attacks under P1's control, or P0's; or P1's commander does.
    for (case, triggers) in [("stolen", 1), ("own", 1), ("another's", 0)] {
        let mut t = TestGame::new(3);
        let ranks = t.graveyard(P0, RANKS);
        let whose = if case == "another's" { P1 } else { P0 };
        let leader = t.battlefield(whose, "Isamaru, Hound of Konda");
        lead(&mut t, whose, leader);
        let by = if case == "own" { P0 } else { P1 };
        if case == "stolen" {
            give_control(&mut t, leader, P1);
            t.g.objects[leader.0 as usize].summoning_sick = false;
        }
        t.set_step(by, Step::BeginningOfCombat);
        // It attacks P2: P0 needn't be the one attacked.
        attack_with(&mut t, &[(leader, P2.into())]);
        assert_eq!(waiting(&t, ranks), triggers, "{case}");
        only_mana(&mut t, P0, "BC");
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.in_hand(P0, RANKS), triggers == 1, "{case}");
        assert_eq!(mana_left(&t, P0), if triggers == 1 { 0 } else { 2 });
    }
    // From exile it does nothing.
    let mut t = TestGame::new(2);
    let ranks = t.exile(P0, RANKS);
    let leader = t.battlefield(P0, "Isamaru, Hound of Konda");
    lead(&mut t, P0, leader);
    attack_with(&mut t, &[(leader, P1.into())]);
    assert_eq!(waiting(&t, ranks), 0);
}

// --- Iron Man, Futurist Paragon --------------------------------------------------------------------------

const PARAGON: &str = "Iron Man, Futurist Paragon";

/// Combat begins in P0's turn, and P0's Iron Man changes `target`.
fn upgrade(t: &mut TestGame, target: ObjectId) {
    supported(PARAGON);
    let id = t.battlefield(P0, PARAGON);
    t.answer_targets(P0, &[e(target)]);
    t.advance_to(P0, Step::BeginningOfCombat);
    t.settle();
    assert_eq!(abilities(t), vec![(id, vec![e(target)])]);
    t.resolve();
}

#[test]
fn the_futurist_paragon_sets_power_and_toughness_under_whatever_modifies_them() {
    cr!("613.4b", "613.4c", "613.7");
    release_note!("Iron Man, Futurist Paragon", "0181fb8a");
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P0, "Craw Wurm");
    // Before: set to 1/1, +3/+3 until end of turn, two +1/+1 counters, an Equipment's +2/+0.
    cast_rich(&mut t, P0, "Turn to Frog", &[e(wurm)]);
    t.resolve_all();
    cast_rich(&mut t, P0, "Giant Growth", &[e(wurm)]);
    t.resolve_all();
    grow(&mut t, P0, wurm, 2);
    crate::r_s06_common::attach_new(&mut t, P0, "Bonesplitter", wurm);
    assert_eq!(t.pt(wurm), (1 + 3 + 2 + 2, 1 + 3 + 2));
    upgrade(&mut t, wurm);
    assert_eq!(t.pt(wurm), (5 + 3 + 2 + 2, 5 + 3 + 2));
    // After: another +3/+3, another counter; then a later effect that sets them.
    cast_rich(&mut t, P0, "Giant Growth", &[e(wurm)]);
    t.resolve_all();
    grow(&mut t, P0, wurm, 1);
    assert_eq!(t.pt(wurm), (5 + 6 + 3 + 2, 5 + 6 + 3));
    cast_rich(&mut t, P0, "Turn to Frog", &[e(wurm)]);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (1 + 6 + 3 + 2, 1 + 6 + 3));
}

#[test]
fn the_futurist_paragon_crews_nothing() {
    cr!("702.122a", "702.122c", "301.7");
    release_note!("Iron Man, Futurist Paragon", "5064251e");
    // Ghost Ark (3/3): "Whenever this Vehicle becomes crewed, ... Crew 2."
    const ARK: &str = "Ghost Ark";
    supported(ARK);
    let mut t = TestGame::new(2);
    let ark = t.battlefield(P0, ARK);
    let bears = t.battlefield(P0, "Grizzly Bears");
    upgrade(&mut t, ark);
    assert_eq!(waiting(&t, ark), 0);
    assert!(t.obj_now(ark).is(CardType::Creature) && t.obj_now(ark).is(CardType::Artifact));
    assert_eq!(t.pt(ark), (5, 5));
    assert!(!tapped(&t, bears));
    // Crewed as well, it's crewed.
    assert!(crate::r_s04_common::crew(&mut t, P0, ark, &[bears]));
    t.resolve();
    assert_eq!(waiting(&t, ark), 1);
}
