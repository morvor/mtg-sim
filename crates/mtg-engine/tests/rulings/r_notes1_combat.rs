//! Notes on Marvel Super Heroes (item rulings-notes-1): combat. Attacking alone, creatures
//! that must attack or enter attacking, what stays true of a creature that was blocked,
//! enrage and additional combat phases, and damage assigned with toughness.

use crate::r_notes1_common::*;
use crate::r_p014_common::thg;
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::{can_attack, destroy};
use crate::r_s04_common::ability_targets;
use crate::r_s05_common::move_to;
use crate::r_s06_common::{give_control, has_kw};
use crate::r_s07_common::damage_on;
use crate::r_s09_common::{declare, legal_attack, to_combat};
use crate::r_s25_common::cast_new;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The defending player blocks so, and the game goes on to `step` of this combat, with what
/// triggered on the stack.
fn block(t: &mut TestGame, blocks: &[(ObjectId, ObjectId)], step: Step) {
    let ap = t.g.turn.active;
    let dp = if ap == P0 { P1 } else { P0 };
    t.answer(
        dp,
        DecisionKind::Blockers,
        Answer::Blockers(blocks.to_vec()),
    );
    t.advance_to(ap, step);
    t.settle();
}

// --- Alone --------------------------------------------------------------------------------------

const WIDOW: &str = "Black Widow, Double Agent";
const INFILTRATION: &str = "HYDRA Infiltration";
const LUKE: &str = "Luke Cage, Power Man";
const PEGGY: &str = "Peggy Carter, Secret Agent";

#[test]
fn a_creature_attacks_alone_if_no_other_was_declared() {
    cr!("506.5", "508.3a", "506.4", "805.10b");
    release_note!("Black Widow, Double Agent", "a2fac360");
    release_note!("HYDRA Infiltration", "1266dd1e");
    release_note!("Luke Cage, Power Man", "9a6990f4");
    release_note!("Peggy Carter, Secret Agent", "759f8a2c");
    for name in [WIDOW, INFILTRATION, LUKE, PEGGY] {
        supported(name);
        // Whether another creature attacks too, whose it is, and what happens.
        for (case, alone) in [
            ("alone", true),
            ("with another", false),
            ("with another, soon removed from combat", false),
            ("with a teammate's", false),
            ("a teammate's stays home", true),
            ("alone, then one enters attacking", true),
        ] {
            let team = case.contains("teammate");
            let mut t = if team { thg() } else { TestGame::new(2) };
            let foe: PlayerId = if team { P2 } else { P1 };
            let id = t.battlefield(P0, name);
            let attacker = match case {
                _ if name == LUKE => id,
                // Geist of Saint Traft: "Whenever Geist of Saint Traft attacks, create a 4/4
                // white Angel creature token with flying that's tapped and attacking."
                "alone, then one enters attacking" => t.battlefield(P0, "Geist of Saint Traft"),
                _ => t.battlefield(P0, "Hill Giant"),
            };
            let other = t.battlefield(if team { P1 } else { P0 }, "Grizzly Bears");
            let mut attackers = vec![(attacker, foe.into())];
            if !alone {
                attackers.push((other, foe.into()));
            }
            t.answer_targets(P0, &[foe.into()]);
            attack_with(&mut t, &attackers);
            assert_eq!(waiting(&t, id), usize::from(alone), "{name}: {case}");
            if case.contains("removed") {
                destroy(&mut t, other);
                assert_eq!(waiting(&t, id), 0, "{name}: {case}");
            }
            if case.contains("enters attacking") {
                if name == LUKE {
                    let token = crate::r_s02_common::create_token(&mut t, P0, "Vibranium");
                    crate::r_p017_common::animate(&mut t, token, 2);
                    mtg_engine::combat::make_attacking(&mut t.g, token, foe.into());
                } else {
                    t.resolve();
                }
                let attacking = (t.g.permanents())
                    .filter(|o| t.g.is_attacking(o.id))
                    .count();
                assert_eq!(attacking, 2);
                assert_eq!(waiting(&t, id), 1);
            }
            let life = (t.life(P0), t.life(foe));
            t.resolve_all();
            match name {
                WIDOW => {
                    assert_eq!(has_kw(&t, attacker, KeywordKind::FirstStrike), alone);
                    assert_eq!(has_kw(&t, attacker, KeywordKind::Menace), alone);
                }
                LUKE => {
                    assert_eq!(t.pt(id), if alone { (4, 5) } else { (2, 5) });
                    assert_eq!(has_kw(&t, id, KeywordKind::Indestructible), alone);
                }
                PEGGY => {
                    assert_eq!(has_kw(&t, attacker, KeywordKind::Indestructible), alone);
                }
                _ if case != "alone, then one enters attacking" => {
                    let d = i32::from(alone);
                    assert_eq!(
                        (t.life(P0), t.life(foe)),
                        (life.0 + d, life.1 - d),
                        "{case}"
                    );
                }
                _ => {}
            }
        }
        // Luke Cage's is about himself.
        if name == LUKE {
            let mut t = TestGame::new(2);
            let luke = t.battlefield(P0, LUKE);
            let giant = t.battlefield(P0, "Hill Giant");
            attack_with(&mut t, &[(giant, P1.into())]);
            assert_eq!(waiting(&t, luke), 0);
        }
    }
}

const CROWD: &str = "Crowd of True Believers";

#[test]
fn attacking_alone_is_about_the_attackers_there_are_now() {
    cr!("506.5", "506.4", "805.10b");
    release_note!("Crowd of True Believers", "73154e60");
    release_note!("Crowd of True Believers", "fb87a0df");
    supported(CROWD);
    let start = |n: usize| {
        let mut t = TestGame::new(n);
        let crowd = old(&mut t, P0, CROWD);
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P0, "Grizzly Bears");
        (t, crowd, giant, bears)
    };
    // One attacker; before combat, none.
    let (mut t, crowd, giant, _) = start(2);
    assert_eq!(ability_targets(&mut t, crowd, 0), vec![]);
    attack_with(&mut t, &[(giant, P1.into())]);
    assert_eq!(ability_targets(&mut t, crowd, 0), vec![e(giant)]);
    t.activate(P0, crowd, 0, &[e(giant)]).unwrap();
    t.resolve();
    assert_eq!(t.pt(giant), (4, 3));
    assert_eq!(t.life(P0), 21);
    // Two, until one of them is removed from combat: tapped or untapped has nothing to do
    // with it.
    let (mut t, crowd, giant, bears) = start(2);
    attack_with(&mut t, &[(giant, P1.into()), (bears, P1.into())]);
    assert_eq!(ability_targets(&mut t, crowd, 0), vec![]);
    assert!(t.activate(P0, crowd, 0, &[e(giant)]).is_err());
    t.clear_answers();
    t.g.untap(bears);
    assert_eq!(ability_targets(&mut t, crowd, 0), vec![]);
    destroy(&mut t, bears);
    assert_eq!(ability_targets(&mut t, crowd, 0), vec![e(giant)]);
    t.activate(P0, crowd, 0, &[e(giant)]).unwrap();
    t.resolve();
    assert_eq!(t.pt(giant), (4, 3));
    // Two attacking different players, or a player and a planeswalker or a battle of theirs.
    for what in ["player", "planeswalker", "battle"] {
        let (mut t, crowd, giant, bears) = start(3);
        let second: Entity = match what {
            "player" => P2.into(),
            "planeswalker" => e(t.battlefield(P1, "Jace Beleren")),
            _ => {
                let battle = t.battlefield(P0, "Invasion of Zendikar");
                t.g.objects[battle.0 as usize].choices.player = Some(P1);
                e(battle)
            }
        };
        attack_with(&mut t, &[(giant, P1.into()), (bears, second)]);
        assert!(t.g.is_attacking(giant) && t.g.is_attacking(bears), "{what}");
        assert_eq!(ability_targets(&mut t, crowd, 0), vec![], "{what}");
        destroy(&mut t, giant);
        assert_eq!(ability_targets(&mut t, crowd, 0), vec![e(bears)], "{what}");
    }
    // A teammate's creature attacks too; or only a teammate's or an opponent's does, which P0
    // doesn't control.
    for mine in [true, false] {
        let mut t = thg();
        let crowd = old(&mut t, P0, CROWD);
        let giant = t.battlefield(P0, "Hill Giant");
        let mate = t.battlefield(P1, "Grizzly Bears");
        let mut attackers = vec![(mate, P2.into())];
        if mine {
            attackers.push((giant, P2.into()));
        }
        attack_with(&mut t, &attackers);
        assert_eq!(ability_targets(&mut t, crowd, 0), vec![]);
        destroy(&mut t, mate);
        let left: Vec<Entity> = if mine { vec![e(giant)] } else { vec![] };
        assert_eq!(ability_targets(&mut t, crowd, 0), left);
    }
    let (mut t, crowd, _, _) = start(2);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(&mut t, &[(theirs, P0.into())]);
    assert_eq!(ability_targets(&mut t, crowd, 0), vec![]);
}

#[test]
fn no_life_from_the_crowd_if_its_target_is_illegal() {
    cr!("608.2b", "506.4", "506.5");
    release_note!("Crowd of True Believers", "bb55ba60");
    // In response the attacker leaves, or changes sides (and so is removed from combat), or
    // another creature joins it.
    for case in ["leaves", "changes sides", "isn't alone any more", "stays"] {
        let mut t = TestGame::new(2);
        let crowd = old(&mut t, P0, CROWD);
        let giant = t.battlefield(P0, "Hill Giant");
        attack_with(&mut t, &[(giant, P1.into())]);
        t.activate(P0, crowd, 0, &[e(giant)]).unwrap();
        match case {
            "leaves" => {
                move_to(&mut t, giant, Zone::Hand(P0));
            }
            "changes sides" => give_control(&mut t, giant, P1),
            "isn't alone any more" => {
                let bears = t.battlefield(P0, "Grizzly Bears");
                mtg_engine::combat::make_attacking(&mut t.g, bears, P1.into());
                assert!(t.g.is_attacking(giant) && t.g.is_attacking(bears));
            }
            _ => {}
        }
        t.resolve_all();
        let happens = case == "stays";
        assert_eq!(t.life(P0), if happens { 21 } else { 20 }, "{case}");
        if case != "leaves" {
            assert_eq!(t.pt(giant), if happens { (4, 3) } else { (3, 3) }, "{case}");
        }
    }
}

// --- Ares, Attuma ---------------------------------------------------------------------------------

const ARES: &str = "Ares, God of War";

#[test]
fn ares_attacks_only_if_he_can_and_it_is_free() {
    cr!("508.1a", "508.1d", "302.6");
    release_note!("Ares, God of War", "134a57c2");
    crate::r_p065_combat::attacks_if_able_but_not_when_tapped_or_costly(ARES);
    // He came under P0's control this turn.
    let mut t = TestGame::new(2);
    let ares = t.battlefield_sick(P0, ARES);
    to_combat(&mut t, P0);
    assert!(legal_attack(&mut t, &[]));
    assert!(!can_attack(&mut t, ares));
    assert!(declare(&mut t, P0, &[]).is_empty());
    let mut t = TestGame::new(2);
    let ares = t.battlefield(P1, ARES);
    give_control(&mut t, ares, P0);
    to_combat(&mut t, P0);
    assert!(legal_attack(&mut t, &[]));
}

#[test]
fn ares_returns_himself_too() {
    cr!("603.10a", "400.7", "506.4");
    release_note!("Ares, God of War", "d9199290");
    supported(ARES);
    // Ares and a Giant attack and die, together or not; a creature that wasn't attacking and a
    // stolen one.
    let mut t = TestGame::new(2);
    let ares = t.battlefield(P0, ARES);
    let giant = t.battlefield(P0, "Hill Giant");
    let home = t.battlefield(P0, "Grizzly Bears");
    let stolen = t.battlefield(P1, "Craw Wurm");
    give_control(&mut t, stolen, P0);
    t.g.objects[stolen.0 as usize].summoning_sick = false;
    attack_with(&mut t, &[(ares, P1.into()), (giant, P1.into())]);
    destroy(&mut t, home);
    assert_eq!(waiting(&t, ares), 0);
    t.g.destroy_all(vec![ares, giant], None, false);
    t.g.flush_events();
    t.settle();
    assert_eq!(waiting(&t, ares), 2);
    t.resolve_all();
    assert_eq!(t.zone(ares), Zone::Hand(P0));
    assert_eq!(t.zone(giant), Zone::Hand(P0));
    assert_eq!(t.zone(home), Zone::Graveyard(P0));
    // In combat damage; and he stays dead when he dies outside combat.
    let mut t = TestGame::new(2);
    let ares = t.battlefield(P0, ARES);
    let wurm = t.battlefield(P1, "Craw Wurm");
    attack_with(&mut t, &[(ares, P1.into())]);
    block(&mut t, &[(wurm, ares)], Step::CombatDamage);
    assert_eq!(waiting(&t, ares), 1);
    t.resolve_all();
    assert_eq!(t.zone(ares), Zone::Hand(P0));
    let mut t = TestGame::new(2);
    let ares = t.battlefield(P0, ARES);
    destroy(&mut t, ares);
    assert_eq!(waiting(&t, ares), 0);
    // Gone from the graveyard before the ability resolves, he isn't returned.
    let mut t = TestGame::new(2);
    let ares = t.battlefield(P0, ARES);
    attack_with(&mut t, &[(ares, P1.into())]);
    destroy(&mut t, ares);
    move_to(&mut t, ares, Zone::Exile);
    t.resolve_all();
    assert_eq!(t.zone(ares), Zone::Exile);
}

const ATTUMA: &str = "Attuma, Atlantean Warlord";

#[test]
fn attuma_triggers_for_each_player_attacked_by_declared_merfolk() {
    cr!("508.3a", "603.2c", "508.4");
    release_note!("Attuma, Atlantean Warlord", "89e25b02");
    release_note!("Attuma, Atlantean Warlord", "bff888a7");
    supported(ATTUMA);
    // Which player each of Attuma, two Merfolk Sovereigns and a Bear attacks (P3 stands for a
    // planeswalker of P1's).
    for (at, triggers) in [
        (vec![(0, P1), (1, P1), (2, P1)], 1),
        (vec![(0, P1), (1, P2), (2, P1)], 2),
        (vec![(0, P1), (1, P2), (2, P3)], 2),
        (vec![(0, P2), (3, P1)], 1),
        (vec![(3, P1)], 0),
        (vec![(1, P3)], 0),
    ] {
        let mut t = TestGame::new(3);
        let attuma = t.battlefield(P0, ATTUMA);
        let walker = t.battlefield(P1, "Jace Beleren");
        let creatures = [
            attuma,
            t.battlefield(P0, "Merfolk Sovereign"),
            t.battlefield(P0, "Merfolk Sovereign"),
            t.battlefield(P0, "Grizzly Bears"),
        ];
        let attackers: Vec<(ObjectId, Entity)> = at
            .iter()
            .map(|(i, p)| {
                (
                    creatures[*i],
                    if *p == P3 { e(walker) } else { (*p).into() },
                )
            })
            .collect();
        attack_with(&mut t, &attackers);
        assert_eq!(waiting(&t, attuma), triggers, "{at:?}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + triggers);
    }
    // Preeminent Captain: "Whenever this creature attacks, you may put a Soldier creature card
    // from your hand onto the battlefield tapped and attacking." Atlantean Cavalry is a Merfolk
    // Soldier.
    let mut t = TestGame::new(2);
    let attuma = t.battlefield(P0, ATTUMA);
    let captain = t.battlefield(P0, "Preeminent Captain");
    let cavalry = t.hand(P0, "Atlantean Cavalry");
    attack_with(&mut t, &[(captain, P1.into())]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(cavalry)]);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert!(t.g.is_attacking(t.g.current(cavalry)), "{}", t.dump_log());
    assert_eq!(waiting(&t, attuma), 0);
    assert_eq!(t.hand_size(P0), hand - 1);
}

// --- Blocked, enraged --------------------------------------------------------------------------------

#[test]
fn beast_flying_after_he_was_blocked_is_still_blocked() {
    cr!("509.1h", "702.9b");
    release_note!("Beast, Erudite Aerialist", "fd1975e5");
    const BEAST: &str = "Beast, Erudite Aerialist";
    supported(BEAST);
    let mut t = TestGame::new(2);
    let beast = t.battlefield(P0, BEAST);
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(beast, P1.into())]);
    block(&mut t, &[(bears, beast)], Step::DeclareBlockers);
    assert!(!has_kw(&t, beast, KeywordKind::Flying));
    grow(&mut t, P0, beast, 1);
    assert!(has_kw(&t, beast, KeywordKind::Flying));
    assert!(t.g.is_blocking(bears));
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20);
    assert!(!t.on_battlefield(bears));
    assert_eq!(damage_on(&t, beast), 2);
    // With the counter before blocks, the Bears can't block him.
    let mut t = TestGame::new(2);
    let beast = t.battlefield(P0, BEAST);
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(beast, P1.into())]);
    grow(&mut t, P0, beast, 1);
    block(&mut t, &[(bears, beast)], Step::CombatDamage);
    assert_eq!(t.life(P1), 16);
}

const HULK: &str = "Bruce Banner // The Incredible Hulk";

/// P0's Bruce Banner, transformed into The Incredible Hulk (8/8 trample, reach).
fn hulk(t: &mut TestGame) -> ObjectId {
    supported(HULK);
    let id = old(t, P0, HULK);
    rich(t, P0);
    crate::r_s06_common::activate_containing(t, P0, id, "Transform").unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(id).chars.name, "The Incredible Hulk");
    id
}

/// How many combat phases this turn has had by the time its postcombat main phase begins
/// (nothing attacks any more).
fn combats(t: &mut TestGame) -> u32 {
    let ap = t.g.turn.active;
    let turn = t.g.turn.number;
    t.advance_to(ap, Step::PostcombatMain);
    assert_eq!(t.g.turn.number, turn);
    t.g.turn.combat_phases
}

#[test]
fn the_hulk_is_enraged_once_by_simultaneous_damage() {
    cr!("603.2c", "510.2", "500.8");
    release_note!("Bruce Banner // The Incredible Hulk", "8173273e");
    let mut t = TestGame::new(2);
    let id = hulk(&mut t);
    let blockers = [
        t.battlefield(P1, "Grizzly Bears"),
        t.battlefield(P1, "Hill Giant"),
    ];
    attack_with(&mut t, &[(id, P1.into())]);
    block(
        &mut t,
        &[(blockers[0], id), (blockers[1], id)],
        Step::CombatDamage,
    );
    assert_eq!(damage_on(&t, id), 5);
    assert_eq!(waiting(&t, id), 1);
    assert!(tapped(&t, id));
    t.resolve_all();
    assert_eq!(plus1(&t, id), 1);
    assert!(!tapped(&t, id));
    assert_eq!(combats(&mut t), 2);
    // Not while blocking: a counter, but no additional combat phase.
    let mut t = TestGame::new(2);
    let id = hulk(&mut t);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    attack_with(&mut t, &[(theirs, P0.into())]);
    block(&mut t, &[(id, theirs)], Step::CombatDamage);
    t.resolve_all();
    assert_eq!(plus1(&t, id), 1);
    assert_eq!(combats(&mut t), 1);
}

#[test]
fn the_hulk_brings_another_combat_phase_though_he_is_gone() {
    cr!("608.2h", "704.5g", "500.8", "113.7a");
    release_note!("Bruce Banner // The Incredible Hulk", "3b3c2076");
    // The note counts the +1/+1 counters otherwise than the card, which gives him one (tested
    // above, where he survives).
    interp!("ruling-contradicting-oracle-gives-way");
    // Lethal damage as he attacks; or some damage, and he is returned to his owner's hand in
    // response; or the same though he isn't attacking.
    for (lethal, attacking) in [(true, true), (false, true), (true, false), (false, false)] {
        let mut t = TestGame::new(2);
        let id = hulk(&mut t);
        let source = t.battlefield(P1, "Craw Wurm");
        if attacking {
            attack_with(&mut t, &[(id, P1.into())]);
        } else {
            attack_with(&mut t, &[]);
        }
        let n = if lethal { 8 } else { 3 };
        t.g.deal_damage(source, e(id), n, false);
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, id), 1);
        if !lethal {
            cast_new(&mut t, P1, "Unsummon", &[e(id)]);
            t.resolve();
        }
        assert!(!t.on_battlefield(id));
        t.resolve_all();
        assert_eq!(plus1(&t, id), 0);
        let want = if attacking { 2 } else { 1 };
        assert_eq!(combats(&mut t), want, "{lethal} {attacking}");
    }
}

// --- The Kingpin ---------------------------------------------------------------------------------------

#[test]
fn the_kingpin_changes_only_the_combat_damage_assigned() {
    cr!("510.1a");
    release_note!("The Kingpin of Crime", "77db890e");
    const KINGPIN: &str = "The Kingpin of Crime";
    supported(KINGPIN);
    // The Kingpin (1/5), a Hill Giant (3/3) and a Craw Wurm (6/4) attack.
    let start = |pay: bool| {
        let mut t = TestGame::new(2);
        let kingpin = t.battlefield(P0, KINGPIN);
        let giant = t.battlefield(P0, "Hill Giant");
        let wurm = t.battlefield(P0, "Craw Wurm");
        attack_with(
            &mut t,
            &[(kingpin, P1.into()), (giant, P1.into()), (wurm, P1.into())],
        );
        t.answer_yes(P0, pay);
        t.resolve();
        assert_eq!(t.life(P0), if pay { 18 } else { 20 });
        (t, kingpin)
    };
    for pay in [true, false] {
        let (mut t, kingpin) = start(pay);
        assert_eq!(t.pt(kingpin), (1, 5));
        t.advance_to(P0, Step::EndOfCombat);
        let kingpins = if pay { 5 } else { 1 };
        assert_eq!(t.life(P1), 20 - kingpins - 3 - 6);
    }
    // HULK SMASH!: "Target creature you control deals damage equal to its power to target
    // creature an opponent controls." One damage.
    let (mut t, kingpin) = start(true);
    let theirs = t.battlefield(P1, "Craw Wurm");
    let smash = t.hand(P0, "HULK SMASH!");
    rich(&mut t, P0);
    t.cast(P0, smash)
        .kicked(false)
        .modes(&[1])
        .target(kingpin)
        .target(theirs)
        .go();
    t.resolve_all();
    assert_eq!(damage_on(&t, theirs), 1);
}
