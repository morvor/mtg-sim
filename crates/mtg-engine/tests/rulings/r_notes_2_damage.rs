//! Release-note item rulings-notes-2 (Marvel Super Heroes) — damage: Mjölnir and Wolverine,
//! Best There Is double it, Wolverine, Fierce Fighter has the rest healed, Captain America
//! divides it, Punishing Punch's two targets, and Okoye's first strike.

use crate::r_oct26_1_common::e;
use crate::r_p213_common::equip;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::{can_activate, target_candidates};
use crate::r_s03_common::{respond, to_blockers};
use crate::r_s04_common::add_mana;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, damage, give_control};
use crate::r_s25_common::{cast_new, lands_for_cost};
use crate::r_s29_common::{damage_marked, divide, put_counters, replacement_choosers};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const P1_FACE: Entity = Entity::Player(P1);
const MJOLNIR: &str = "Mjölnir, Hammer of Thor";
const BEST: &str = "Wolverine, Best There Is";

fn is_shield(option: &str) -> bool {
    option.contains("Healing Salve") || option.contains("Mending Hands")
}

fn pick(d: &Decision, shield: bool) -> Option<Answer> {
    match d {
        Decision::ChooseReplacement { options } => options
            .iter()
            .position(|o| is_shield(o) == shield)
            .map(Answer::Index),
        _ => None,
    }
}

fn shield_first(_: &mtg_engine::game::Game, d: &Decision) -> Option<Answer> {
    pick(d, true)
}

fn doubling_first(_: &mtg_engine::game::Game, d: &Decision) -> Option<Answer> {
    pick(d, false)
}

/// P1 has the next 3 damage (Healing Salve) or 4 damage (Mending Hands) to `to` prevented.
fn shield(t: &mut TestGame, amount: i32, to: Entity) {
    let name = if amount == 3 {
        "Healing Salve"
    } else {
        "Mending Hands"
    };
    lands_for_cost(t, P1, name);
    let c = t.hand(P1, name);
    if amount == 3 {
        t.cast(P1, c).modes(&[1]).target(to).go();
    } else {
        t.cast(P1, c).target(to).go();
    }
    t.resolve_all();
}

/// P0's creature whose damage is doubled: `power`/x, equipped with Mjölnir, or Wolverine
/// with counters.
fn doubler(t: &mut TestGame, card: &str, power: i32) -> ObjectId {
    supported(card);
    let c = if card == MJOLNIR {
        let c = t.battlefield(
            P0,
            match power {
                1 => "Llanowar Elves",
                2 => "Grizzly Bears",
                3 => "Hill Giant",
                5 => "Fire Elemental",
                _ => "Craw Wurm",
            },
        );
        let hammer = attach_new(t, P0, MJOLNIR, c);
        assert_eq!(attached_to(t, hammer), Some(e(c)));
        c
    } else {
        let c = t.battlefield(P0, BEST);
        put_counters(t, c, "+1/+1", (power - 2) as u32);
        c
    };
    c
}

#[test]
fn each_mjolnir_doubles_the_damage_again() {
    cr!("616.1f", "701.10g", "120.8");
    release_note!("Mjölnir, Hammer of Thor", "418804c4");
    supported("Prodigal Pyromancer");
    for hammers in 1..=3u32 {
        let mut t = TestGame::new(2);
        // More than one, whoever controls them ("The 'legend rule' doesn't apply.").
        t.battlefield(P0, "Mirror Gallery");
        let pinger = t.battlefield(P0, "Prodigal Pyromancer");
        let wurm = t.battlefield(P1, "Craw Wurm");
        for i in 0..hammers {
            attach_new(&mut t, if i == 1 { P1 } else { P0 }, MJOLNIR, pinger);
        }
        t.settle();
        assert_eq!(t.named_on_battlefield(MJOLNIR).len(), hammers as usize);
        // An ability's damage, and combat damage; not what another creature deals.
        t.activate(P0, pinger, 0, &[e(wurm)]).unwrap();
        t.resolve_all();
        let times = 2u32.pow(hammers);
        // A 6/4.
        assert_eq!(t.on_battlefield(wurm), times < 4);
        if times < 4 {
            assert_eq!(damage_marked(&t, wurm), times);
        }
        crate::r_p021_common::untap(&mut t, pinger);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.set_step(P0, Step::BeginningOfCombat);
        t.attack(&[(pinger, P1_FACE), (bears, P1_FACE)], &[]);
        assert_eq!(t.life(P1), 20 - times as i32 - 2);
    }
}

#[test]
fn whoever_is_dealt_the_damage_orders_doubling_and_prevention() {
    cr!("616.1", "615.1a", "701.10g", "120.8");
    release_note!("Mjölnir, Hammer of Thor", "2379d2aa");
    release_note!("Wolverine, Best There Is", "1ef42fd1");
    // (power, prevented, damage when the prevention applies first, when the doubling does)
    for (power, prevented, first, last) in [(6, 4, 4, 8), (3, 3, 0, 3), (2, 3, 0, 1)] {
        for card in [MJOLNIR, BEST] {
            for shield_is_first in [true, false] {
                for to_creature in [false, true] {
                    let mut t = TestGame::new(2);
                    let c = doubler(&mut t, card, power);
                    let wall = t.battlefield(P1, "Darksteel Colossus");
                    let to = if to_creature { e(wall) } else { P1_FACE };
                    t.set_step(P0, Step::BeginningOfCombat);
                    shield(&mut t, prevented, to);
                    respond(
                        &mut t,
                        P1,
                        if shield_is_first {
                            shield_first
                        } else {
                            doubling_first
                        },
                    );
                    let from = t.asked().len();
                    let blocks = if to_creature { vec![(wall, c)] } else { vec![] };
                    t.attack(&[(c, P1_FACE)], &blocks);
                    let what = format!("{card} {power} {shield_is_first} {to_creature}");
                    assert_eq!(replacement_choosers(&t, from), [P1], "{what}");
                    let dealt = if to_creature {
                        damage_marked(&t, wall) as i32
                    } else {
                        20 - t.life(P1)
                    };
                    assert_eq!(dealt, if shield_is_first { first } else { last }, "{what}");
                }
            }
        }
    }
}

#[test]
fn combat_damage_is_assigned_before_it_is_doubled() {
    cr!("510.1c", "702.19b", "616.1", "701.10g");
    release_note!("Mjölnir, Hammer of Thor", "2939738f");
    release_note!("Wolverine, Best There Is", "0ae3eed6");
    // A 5/5 with trample blocked by Grizzly Bears: 2 and 3 are assigned, 4 and 6 dealt.
    // Doubling isn't taken into account for what is lethal: assigning 1 to the Bears (which
    // would become 2) and 4 to the player isn't possible.
    for card in [MJOLNIR, BEST] {
        for legal in [true, false] {
            let mut t = TestGame::new(2);
            let c = doubler(&mut t, card, 5);
            attach_new(&mut t, P0, "Messenger's Speed", c);
            assert_eq!(t.pt(c).0, 5);
            // The Bears would survive 2 damage, not 4.
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.set_step(P0, Step::BeginningOfCombat);
            to_blockers(&mut t, &[(c, P1_FACE)], &[(bears, c)]);
            let (to_bears, to_player) = if legal { (2, 3) } else { (1, 4) };
            t.answer(
                P0,
                DecisionKind::Damage,
                Answer::Numbers(vec![to_bears, to_player]),
            );
            t.advance_to(P0, Step::CombatDamage);
            assert_eq!(t.life(P1), 20 - 6, "{card} {legal}");
            assert_eq!(damage_marked(&t, bears), 4, "{card} {legal}");
        }
    }
    // Damage divided by an ability: Bogardan Hellkite's 5, as 2 and 3, become 4 and 6.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer_targets(P0, &[e(wurm), P1_FACE]);
    divide(&mut t, P0, &[2, 3]);
    let dragon = enter(&mut t, P0, "Bogardan Hellkite");
    attach_new(&mut t, P0, MJOLNIR, dragon);
    t.resolve_all();
    assert_eq!(20 - t.life(P1), 6);
    assert!(!t.on_battlefield(wurm), "4 damage to a 6/4");
}

#[test]
fn mjolnir_can_be_equipped_only_to_a_worthy_creature() {
    cr!("702.6a", "702.6c", "602.5d");
    release_note!("Mjölnir, Hammer of Thor", "dc829f74");
    supported(MJOLNIR);
    let mut t = TestGame::new(2);
    let hammer = t.battlefield(P0, MJOLNIR);
    let worthy = [
        "Isamaru, Hound of Konda",        // white
        "Thor, God of Thunder",           // red
        "Captain America, First Avenger", // red, white and blue
        "Wolverine, Best There Is",       // red and green
    ]
    .map(|n| t.battlefield(P0, n));
    let not = [
        "Hill Giant",                  // not legendary
        "Red Hulk",                    // a Villain
        "Red Guardian, Super-Soldier", // white, a Villain
        "Loki, God of Mischief",       // blue, a Villain
        "The Wondrous Wasp",           // blue
        "Viv Vision, Teen Synthezoid", // colorless
        "Glorious Anthem",             // not a creature
    ]
    .map(|n| t.battlefield(P0, n));
    let foreign = t.battlefield(P1, "Isamaru, Hound of Konda");
    add_mana(&mut t, P0, ManaType::C, 1);
    let from = t.asked().len();
    t.answer_targets(P0, &[e(worthy[1])]);
    equip(&mut t, P0, hammer, worthy[1]).unwrap();
    let mut got = target_candidates(&t, P0, from).remove(0);
    got.sort_by_key(|x| format!("{x:?}"));
    let mut want: Vec<Entity> = worthy.iter().map(|x| e(*x)).collect();
    want.sort_by_key(|x| format!("{x:?}"));
    assert_eq!(got, want, "not {not:?} or {foreign:?}");

    // {1}, only as a sorcery, and it attaches the Equipment.
    let mut t = TestGame::new(2);
    let hammer = t.battlefield(P0, MJOLNIR);
    let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
    let second = t.battlefield(P0, "Thor, God of Thunder");
    add_mana(&mut t, P0, ManaType::C, 1);
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[Entity::Player(P0)]);
    assert!(equip(&mut t, P0, hammer, dog).is_err(), "{bolt:?}");
    t.clear_answers();
    t.resolve_all();
    equip(&mut t, P0, hammer, dog).unwrap();
    t.resolve_all();
    assert_eq!(attached_to(&t, hammer), Some(e(dog)));
    // No longer worthy by the time it resolves (an opponent's now): it stays where it was.
    add_mana(&mut t, P0, ManaType::C, 1);
    equip(&mut t, P0, hammer, second).unwrap();
    give_control(&mut t, second, P1);
    t.resolve_all();
    assert_eq!(attached_to(&t, hammer), Some(e(dog)));
    // And only on its controller's turn.
    t.set_step(P1, Step::PrecombatMain);
    add_mana(&mut t, P0, ManaType::C, 1);
    assert!(equip(&mut t, P0, hammer, dog).is_err());
}

#[test]
fn another_effect_can_attach_mjolnir_to_an_unworthy_creature() {
    cr!("701.3a", "702.6a", "301.5c");
    release_note!("Mjölnir, Hammer of Thor", "2dfcefb0");
    supported("Super-Soldier Serum");
    let mut t = TestGame::new(2);
    let hammer = t.battlefield(P0, MJOLNIR);
    let loki = t.battlefield(P0, "Loki, God of Mischief");
    add_mana(&mut t, P0, ManaType::C, 1);
    assert!(!can_activate(&mut t, P0, hammer), "no worthy creature");
    attach_new(&mut t, P0, "Super-Soldier Serum", loki);
    t.answer_targets(P0, &[e(hammer)]);
    attack_with(&mut t, &[(loki, P1_FACE)]);
    t.resolve_all();
    assert_eq!(attached_to(&t, hammer), Some(e(loki)), "{}", t.dump_log());
    // It stays there, and doubles his damage (2/1, +2/+2).
    t.advance_to(P0, Step::EndOfCombat);
    assert_eq!(t.life(P1), 20 - 8);
    assert_eq!(attached_to(&t, hammer), Some(e(loki)));
}

// ---------------------------------------------------------------------------------------
// Wolverine, Fierce Fighter: "all other damage already dealt to him is healed".
// ---------------------------------------------------------------------------------------

#[test]
fn fierce_fighters_healing_doesnt_use_the_stack() {
    cr!("614.1a", "614.4", "701.69a");
    release_note!("Wolverine, Fierce Fighter", "afd8d4ca");
    release_note!("Wolverine, Fierce Fighter", "90371f9d");
    supported("Wolverine, Fierce Fighter");
    let mut t = TestGame::new(2);
    let logan = t.battlefield(P0, "Wolverine, Fierce Fighter");
    let bears = t.battlefield(P0, "Hill Giant");
    let elves = t.battlefield(P1, "Llanowar Elves");
    // Two Lightning Strikes, one at a time, on a 3/5: the first one's 3 damage is all gone
    // as the second one's is dealt, with nothing on the stack in between.
    for _ in 0..2 {
        cast_new(&mut t, P1, "Lightning Strike", &[e(logan)]);
        t.resolve();
        assert_eq!(t.stack_len(), 0);
        assert_eq!(damage_marked(&t, logan), 3);
        assert!(t.on_battlefield(logan));
    }
    // Only his damage is healed, not another permanent's; and no damage, no healing.
    damage(&mut t, elves, 2, bears);
    damage(&mut t, elves, 1, logan);
    assert_eq!((damage_marked(&t, logan), damage_marked(&t, bears)), (1, 2));
    damage(&mut t, elves, 0, logan);
    assert_eq!(damage_marked(&t, logan), 1);
}

// ---------------------------------------------------------------------------------------
// Captain America's Throw.
// ---------------------------------------------------------------------------------------

/// Captain America with a Loxodon Warhammer (mana value 3) and {3}, and P1's Hill Giant and
/// Craw Wurm.
fn cap_game() -> (TestGame, ObjectId, [ObjectId; 2]) {
    supported("Captain America, First Avenger");
    let mut t = TestGame::new(2);
    let cap = t.battlefield(P0, "Captain America, First Avenger");
    attach_new(&mut t, P0, "Loxodon Warhammer", cap);
    let foes = ["Hill Giant", "Craw Wurm"].map(|n| t.battlefield(P1, n));
    add_mana(&mut t, P0, ManaType::C, 3);
    (t, cap, foes)
}

#[test]
fn captain_americas_damage_is_divided_as_the_ability_is_activated() {
    cr!("601.2c", "601.2d", "602.2b", "608.2b");
    release_note!("Captain America, First Avenger", "a45b4543");
    release_note!("Captain America, First Avenger", "4c5e2776");
    // (division answered, division that applies): each target gets at least 1.
    for (answer, giant_damage) in [([1, 2], Some(1)), ([2, 1], Some(2)), ([0, 3], None)] {
        let (mut t, cap, [giant, wurm]) = cap_game();
        t.answer_targets(P0, &[e(giant), e(wurm)]);
        divide(&mut t, P0, &answer);
        activate_containing(&mut t, P0, cap, "Unattach").unwrap();
        // Already decided: nothing more is asked as it resolves.
        let from = t.asked().len();
        t.resolve();
        assert!(!t.asked()[from..]
            .iter()
            .any(|(_, d)| matches!(d, Decision::Divide { .. } | Decision::ChooseTargets { .. })));
        let got = (damage_marked(&t, giant), damage_marked(&t, wurm));
        assert_eq!(got.0 + got.1, 3);
        assert!(got.0 >= 1 && got.1 >= 1, "{answer:?}: {got:?}");
        if let Some(n) = giant_damage {
            assert_eq!(got.0, n);
        }
    }
    // One of the targets is gone: its part of the damage isn't dealt to the others.
    for lost in 0..2 {
        let (mut t, cap, foes) = cap_game();
        t.answer_targets(P0, &[e(foes[0]), e(foes[1])]);
        divide(&mut t, P0, &[2, 1]);
        activate_containing(&mut t, P0, cap, "Unattach").unwrap();
        move_to(&mut t, foes[lost], Zone::Hand(P1));
        t.resolve();
        assert_eq!(damage_marked(&t, foes[1 - lost]), [1, 2][lost]);
        assert_eq!(t.life(P1), 20);
    }
}

// ---------------------------------------------------------------------------------------
// Punishing Punch, and Okoye.
// ---------------------------------------------------------------------------------------

#[test]
fn punishing_punch_needs_both_creatures() {
    cr!("608.2b", "120.1");
    release_note!("Punishing Punch", "085a3429");
    supported("Punishing Punch");
    // (P0's creature leaves or changes control, P1's does)
    for (mine_lost, theirs_lost) in [(false, false), (true, false), (false, true), (true, true)] {
        for by_control in [false, true] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let colossus = t.battlefield(P1, "Darksteel Colossus");
            cast_new(&mut t, P0, "Punishing Punch", &[e(bears), e(colossus)]);
            for (lost, c, to) in [(mine_lost, bears, P1), (theirs_lost, colossus, P0)] {
                if lost && by_control {
                    give_control(&mut t, c, to);
                } else if lost {
                    move_to(&mut t, c, Zone::Exile);
                }
            }
            t.resolve_all();
            // Twice the Bears' power.
            let want = if mine_lost || theirs_lost { 0 } else { 4 };
            assert_eq!(
                damage_marked(&t, colossus),
                want,
                "{mine_lost} {theirs_lost} {by_control}"
            );
            assert!(t.in_graveyard(P0, "Punishing Punch"));
        }
    }
}

#[test]
fn a_token_that_loses_okoyes_first_strike_doesnt_deal_damage_again() {
    cr!("510.4", "702.7c", "702.4b");
    release_note!("Okoye, Dora Milaje Leader", "581ef3a6");
    supported("Okoye, Dora Milaje Leader");
    for double_strike in [false, true] {
        let mut t = TestGame::new(2);
        let okoye = t.battlefield(P0, "Okoye, Dora Milaje Leader");
        crate::r_oct26_1_common::cast_resolve(&mut t, P0, "Raise the Alarm", &[]);
        let made = tokens(&t, P0);
        for m in &made {
            t.g.objects[m.0 as usize].summoning_sick = false;
        }
        let bears = t.battlefield(P0, "Grizzly Bears");
        if double_strike {
            attach_new(&mut t, P0, "Fireshrieker", made[0]);
        }
        t.set_step(P0, Step::BeginningOfCombat);
        // One token attacks, with a nontoken creature; the other token stays home.
        attack_with(&mut t, &[(made[0], P1_FACE), (bears, P1_FACE)]);
        let has = |t: &TestGame, id| t.obj_now(id).has_keyword(KeywordKind::FirstStrike);
        assert!(has(&t, made[0]) && !has(&t, made[1]) && !has(&t, bears));
        t.advance_to(P0, Step::FirstStrikeDamage);
        assert_eq!(t.life(P1), 19);
        move_to(&mut t, okoye, Zone::Hand(P0));
        assert!(!has(&t, made[0]));
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), 19 - 2 - i32::from(double_strike));
    }
}
