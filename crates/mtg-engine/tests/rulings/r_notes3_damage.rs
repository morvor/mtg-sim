//! Notes on Marvel Super Heroes (item rulings-notes-3): damage dealt to something else (Heroic
//! Sacrifice), and more of it (Thor, Asgard's Avenger; Absorbing Man and Titania).

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported};
use crate::r_s02_common::destroy;
use crate::r_s05_common::move_to;
use crate::r_s06_common::give_control;
use crate::r_s07_common::damage_on;
use crate::r_s26_common::modify_until_eot;
use mtg_engine::ability::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::{Keyword, KeywordKind};
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The damage dealt this turn: source, recipient, amount, and whether it was combat damage.
fn hits(t: &TestGame) -> Vec<(ObjectId, Entity, u32, bool)> {
    (t.turn_events.iter())
        .filter_map(|ev| match ev {
            Event::Damage {
                source,
                target,
                amount,
                combat,
                ..
            } => Some((*source, *target, *amount, *combat)),
            _ => None,
        })
        .collect()
}

/// Damage dealt at the same time, noncombat or combat; then the game settles.
fn deal(t: &mut TestGame, batch: &[(ObjectId, Entity, u32)], combat: bool) {
    t.g.deal_damage_batch(batch.to_vec(), combat);
    t.g.flush_events();
    t.settle();
}

fn set_types(ty: CardType) -> Modification {
    Modification::SetTypes {
        types: vec![ty],
        subtypes: vec![],
    }
}

// --- Heroic Sacrifice --------------------------------------------------------------------------------

const SACRIFICE: &str = "Heroic Sacrifice";

/// P0 casts Heroic Sacrifice on `hero`, and it resolves.
fn sacrifice(t: &mut TestGame, hero: ObjectId) {
    supported(SACRIFICE);
    cast_rich(t, P0, SACRIFICE, &[e(hero)]);
    t.resolve();
}

#[test]
fn heroic_sacrifice_moves_later_damage_only_and_keeps_its_source_and_kind() {
    cr!("614.9", "614.4", "120.7", "510.2");
    release_note!("Heroic Sacrifice", "d0446c03");
    release_note!("Heroic Sacrifice", "23d9cb02");
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Colossal Dreadmaw");
    let bears = t.battlefield(P0, "Craw Wurm");
    let tim = t.battlefield(P1, "Prodigal Sorcerer");
    let giant = t.battlefield(P1, "Hill Giant");
    let theirs = t.battlefield(P1, "Craw Wurm");
    deal(&mut t, &[(tim, P0.into(), 1), (tim, e(bears), 1)], false);
    sacrifice(&mut t, hero);
    // What was dealt before stays where it is.
    assert_eq!((t.life(P0), damage_on(&t, bears)), (19, 1));
    assert_eq!(damage_on(&t, hero), 0);
    let before = hits(&t).len();
    // From an ability, then from combat; damage to P1's side isn't moved.
    deal(&mut t, &[(tim, P0.into(), 1)], false);
    deal(
        &mut t,
        &[
            (giant, e(bears), 2),
            (giant, e(theirs), 2),
            (tim, P1.into(), 1),
        ],
        true,
    );
    let got = hits(&t)[before..].to_vec();
    assert_eq!(got.len(), 4);
    for want in [
        (tim, e(hero), 1, false),
        (giant, e(hero), 2, true),
        (giant, e(theirs), 2, true),
        (tim, P1.into(), 1, true),
    ] {
        assert!(got.contains(&want), "{want:?} in {got:?}");
    }
    assert_eq!((t.life(P0), damage_on(&t, hero)), (19, 3));
    // The source's lifelink and deathtouch go with it.
    modify_until_eot(
        &mut t,
        tim,
        [KeywordKind::Lifelink, KeywordKind::Deathtouch]
            .map(|k| Modification::AddKeyword(Keyword::new(k)))
            .to_vec(),
    );
    let life = t.life(P1);
    deal(&mut t, &[(tim, P0.into(), 1)], false);
    assert_eq!(t.life(P1), life + 1);
    assert!(!t.on_battlefield(hero));
    // Next turn nothing is moved any more.
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Colossal Dreadmaw");
    let giant = t.battlefield(P1, "Hill Giant");
    sacrifice(&mut t, hero);
    t.advance_to(P1, Step::Upkeep);
    deal(&mut t, &[(giant, P0.into(), 3)], false);
    assert_eq!((t.life(P0), damage_on(&t, hero)), (17, 0));
}

#[test]
fn heroic_sacrifice_needs_the_creature_to_be_there_to_be_dealt_damage() {
    cr!("614.9", "400.7");
    release_note!("Heroic Sacrifice", "050331a6");
    for (case, moved) in [
        ("still there", true),
        ("gone", false),
        ("gone and back", false),
        ("no creature any more", false),
        ("a planeswalker now", true),
        ("a battle now", true),
        ("under P1's control", true),
    ] {
        let mut t = TestGame::new(2);
        let hero = t.battlefield(P0, "Colossal Dreadmaw");
        let bears = t.battlefield(P0, "Craw Wurm");
        let giant = t.battlefield(P1, "Hill Giant");
        sacrifice(&mut t, hero);
        match case {
            "gone" => {
                move_to(&mut t, hero, Zone::Hand(P0));
            }
            "gone and back" => {
                move_to(&mut t, hero, Zone::Exile);
                move_to(&mut t, hero, Zone::Battlefield);
            }
            "no creature any more" => {
                modify_until_eot(&mut t, hero, vec![set_types(CardType::Enchantment)])
            }
            "a planeswalker now" => {
                t.g.add_counters(e(hero), "loyalty", 9, None);
                modify_until_eot(&mut t, hero, vec![set_types(CardType::Planeswalker)]);
            }
            "a battle now" => {
                t.g.add_counters(e(hero), "defense", 9, None);
                modify_until_eot(&mut t, hero, vec![set_types(CardType::Battle)]);
            }
            "under P1's control" => give_control(&mut t, hero, P1),
            _ => {}
        }
        t.settle();
        let before = hits(&t).len();
        deal(&mut t, &[(giant, P0.into(), 2)], false);
        deal(&mut t, &[(giant, e(bears), 1)], false);
        let to = |a: Entity| if moved { e(hero) } else { a };
        assert_eq!(
            hits(&t)[before..],
            [
                (giant, to(P0.into()), 2, false),
                (giant, to(e(bears)), 1, false)
            ],
            "{case}"
        );
        assert_eq!(t.life(P0), if moved { 20 } else { 18 }, "{case}");
        for (kind, now) in [
            ("loyalty", "a planeswalker now"),
            ("defense", "a battle now"),
        ] {
            assert_eq!(t.counters(hero, kind), if case == now { 6 } else { 0 });
        }
    }
}

#[test]
fn heroic_sacrifice_can_move_more_than_the_creatures_toughness() {
    cr!("614.9", "704.3", "510.2");
    release_note!("Heroic Sacrifice", "83420358");
    // Combat damage of three attackers, 3 + 6 + 2, to a 2/2: all of it.
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Grizzly Bears");
    let team = ["Hill Giant", "Craw Wurm", "Grizzly Bears"].map(|n| t.battlefield(P1, n));
    t.set_step(P1, Step::BeginningOfCombat);
    sacrifice(&mut t, hero);
    attack_with(&mut t, &team.map(|c| (c, P0.into())));
    t.advance_to(P1, Step::CombatDamage);
    let sum: u32 = (hits(&t).iter())
        .filter(|h| h.1 == e(hero))
        .map(|h| h.2)
        .sum();
    assert_eq!(sum, 11);
    t.settle();
    assert_eq!(t.life(P0), 20);
    assert!(!t.on_battlefield(hero));
    // One spell that deals damage twice as it resolves (Fiery Confluence's mode "deals 1 damage
    // to each creature" and "deals 2 damage to each opponent"): both parts are moved, though the
    // first is enough to kill a 1/1.
    supported("Fiery Confluence");
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Llanowar Elves");
    let other = t.battlefield(P0, "Eager Cadet");
    sacrifice(&mut t, hero);
    rich(&mut t, P1);
    let card = t.hand(P1, "Fiery Confluence");
    t.g.turn.active = P1;
    t.cast(P1, card).modes(&[0, 1, 1]).go();
    t.resolve();
    let sum: u32 = (hits(&t).iter())
        .filter(|h| h.1 == e(hero))
        .map(|h| h.2)
        .sum();
    assert_eq!(sum, 1 + 1 + 2 + 2);
    assert_eq!(t.life(P0), 20);
    assert!(!t.on_battlefield(hero) && t.on_battlefield(other));
    // Two spells: once the first has killed the hero, the second hits P0.
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Grizzly Bears");
    sacrifice(&mut t, hero);
    for _ in 0..2 {
        cast_rich(&mut t, P1, "Shock", &[P0.into()]);
    }
    t.resolve();
    assert_eq!((t.life(P0), t.on_battlefield(hero)), (20, false));
    t.resolve_all();
    assert_eq!(t.life(P0), 18);
}

#[test]
fn two_heroic_sacrifices_each_time_give_all_damage_to_one_creature() {
    cr!("616.1", "616.1f", "614.5", "614.9");
    release_note!("Heroic Sacrifice", "ef439e70");
    let setup = || {
        let mut t = TestGame::new(2);
        let heroes = [
            t.battlefield(P0, "Colossal Dreadmaw"),
            t.battlefield(P0, "Colossal Dreadmaw"),
        ];
        let bystander = t.battlefield(P0, "Craw Wurm");
        let giants = [
            t.battlefield(P1, "Hill Giant"),
            t.battlefield(P1, "Hill Giant"),
        ];
        for h in heroes {
            sacrifice(&mut t, h);
        }
        (t, heroes, bystander, giants)
    };
    // The answers P0 can give each time: whichever, all that's dealt to P0 and to P0's creatures
    // at once goes to one of the two; the next time, it may be the other.
    let mut seen = std::collections::BTreeSet::new();
    for picks in [[0, 0], [0, 1], [1, 0], [1, 1]] {
        let (mut t, heroes, bystander, giants) = setup();
        let mut took = vec![];
        for pick in picks {
            let from = t.asked().len();
            // (Asked for each creature's damage, P0 would split it.)
            for answer in [pick, 1 - pick, pick, 1 - pick] {
                t.answer(P0, DecisionKind::Replacement, Answer::Index(answer));
            }
            let before = heroes.map(|h| damage_on(&t, h));
            deal(
                &mut t,
                &[(giants[0], P0.into(), 1), (giants[1], e(bystander), 1)],
                false,
            );
            t.clear_answers();
            let after = heroes.map(|h| damage_on(&t, h));
            let got = [after[0] - before[0], after[1] - before[1]];
            assert!(got == [2, 0] || got == [0, 2], "{picks:?}: {got:?}");
            took.push(usize::from(got[1] == 2));
            assert_eq!((t.life(P0), damage_on(&t, bystander)), (20, 0));
            // P0 chooses, once for all of it, and nobody else does.
            let asked: Vec<PlayerId> = (t.asked()[from..].iter())
                .filter(|(_, d)| matches!(d, Decision::ChooseReplacement { .. }))
                .map(|(p, _)| *p)
                .collect();
            assert_eq!(asked, vec![P0]);
        }
        seen.insert(took);
    }
    assert_eq!(seen.len(), 4, "each choice is open each time: {seen:?}");
}

#[test]
fn heroic_sacrifice_passes_on_the_counters_the_creature_had() {
    cr!("603.10a", "608.2h", "122.8");
    release_note!("Heroic Sacrifice", "61648734");
    // Three +1/+1 counters and two kinds more; or none.
    for some in [true, false] {
        for target in [true, false] {
            let mut t = TestGame::new(2);
            let hero = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Craw Wurm");
            if some {
                grow(&mut t, P0, hero, 1);
            }
            sacrifice(&mut t, hero);
            if some {
                // Those it got after the spell count as well.
                grow(&mut t, P0, hero, 2);
                t.g.add_counters(e(hero), "flying", 1, None);
                t.g.add_counters(e(hero), "charge", 2, None);
                t.settle();
            }
            // Counters it had on it already.
            grow(&mut t, P0, bears, 1);
            let targets = if target { vec![e(bears)] } else { vec![] };
            t.answer_targets(P0, &targets);
            destroy(&mut t, hero);
            assert_eq!(t.stack_len(), 1);
            assert_eq!(abilities(&t)[0].1, targets);
            let hand = t.hand_size(P0);
            t.resolve();
            let n = u32::from(some && target);
            assert_eq!(plus1(&t, bears), 1 + 3 * n);
            assert_eq!(t.counters(bears, "flying"), n);
            assert_eq!(t.counters(bears, "charge"), 2 * n);
            assert_eq!(t.hand_size(P0), hand + 1);
        }
    }
    // It died next turn, or left some other way: nothing.
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Hill Giant");
    sacrifice(&mut t, hero);
    t.advance_to(P1, Step::Upkeep);
    destroy(&mut t, hero);
    assert_eq!(t.stack_len(), 0);
    let mut t = TestGame::new(2);
    let hero = t.battlefield(P0, "Hill Giant");
    sacrifice(&mut t, hero);
    move_to(&mut t, hero, Zone::Exile);
    assert_eq!(t.stack_len(), 0);
}

// --- Thor, and Absorbing Man and Titania -----------------------------------------------------------------

const THOR: &str = "Thor, Asgard's Avenger";
const DUO: &str = "Absorbing Man and Titania";

#[test]
fn thors_additional_damage_is_the_sources_own() {
    cr!("614.1a", "120.7", "702.15b");
    release_note!("Thor, Asgard's Avenger", "b4021bd4");
    supported(THOR);
    for combat in [false, true] {
        for player in [true, false] {
            let mut t = TestGame::new(2);
            let thor = t.battlefield(P0, THOR);
            let hawk = t.battlefield(P0, "Healer's Hawk");
            let dreadmaw = t.battlefield(P1, "Colossal Dreadmaw");
            let to: Entity = if player { P1.into() } else { e(dreadmaw) };
            deal(&mut t, &[(hawk, to, 1)], combat);
            // One event, of the Hawk's, with its lifelink.
            assert_eq!(hits(&t), vec![(hawk, to, 2, combat)]);
            assert_eq!(t.life(P0), 22);
            // Thor's own damage and damage to P0's side aren't changed; nor P1's sources'.
            let mine = t.battlefield(P0, "Colossal Dreadmaw");
            let before = hits(&t).len();
            deal(&mut t, &[(thor, to, 1)], combat);
            deal(&mut t, &[(hawk, e(mine), 1)], combat);
            deal(&mut t, &[(dreadmaw, P1.into(), 1)], combat);
            let amounts: Vec<u32> = hits(&t)[before..].iter().map(|h| h.2).collect();
            assert_eq!(amounts, vec![1, 1, 1]);
        }
    }
}

/// Who chose among replacement effects since `from`, and among which.
fn options(t: &TestGame, from: usize) -> Option<(PlayerId, Vec<String>)> {
    t.asked()[from..].iter().find_map(|(p, d)| match d {
        Decision::ChooseReplacement { options } => Some((*p, options.clone())),
        _ => None,
    })
}

#[test]
fn whoever_is_dealt_the_damage_orders_these_effects_with_others() {
    cr!("616.1", "616.1f", "615.1", "701.10g");
    release_note!("Thor, Asgard's Avenger", "adffec1d");
    release_note!("Absorbing Man and Titania", "e35f7b2a");
    supported(DUO);
    // Furnace of Rath: "If a source would deal damage to a permanent or player, it deals double
    // that damage to that permanent or player instead." Urza's Armor (P1's): "If a source would
    // deal damage to you, prevent 1 of that damage." Daunting
    // Defender (P1's): "If a source would deal damage to a Cleric creature you
    // control, prevent 1 of that damage."
    supported("Daunting Defender");
    for (name, other, whose, n, first, dealt) in [
        (THOR, "Furnace of Rath", P0, 2, true, 6),
        (THOR, "Furnace of Rath", P0, 2, false, 5),
        (THOR, "Urza's Armor", P1, 3, true, 3),
        (THOR, "Urza's Armor", P1, 3, false, 3),
        (THOR, "Urza's Armor", P1, 1, true, 1),
        (THOR, "Urza's Armor", P1, 1, false, 0),
        (DUO, "Urza's Armor", P1, 3, true, 5),
        (DUO, "Urza's Armor", P1, 3, false, 4),
        (DUO, "Urza's Armor", P1, 1, true, 1),
        (DUO, "Urza's Armor", P1, 1, false, 0),
        (DUO, "Daunting Defender", P1, 2, true, 3),
        (DUO, "Daunting Defender", P1, 2, false, 2),
        (DUO, "Daunting Defender", P1, 1, false, 0),
        (THOR, "Daunting Defender", P1, 1, true, 1),
        (THOR, "Daunting Defender", P1, 1, false, 0),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, name);
        let other_id = t.battlefield(whose, other);
        let giant = t.battlefield(P0, "Hill Giant");
        let to: Entity = if other == "Daunting Defender" {
            e(other_id)
        } else {
            P1.into()
        };
        // The order in which the effects are listed.
        let from = t.asked().len();
        let mut probe = TestGame::new(2);
        probe.battlefield(P0, name);
        let there = probe.battlefield(whose, other);
        let source = probe.battlefield(P0, "Hill Giant");
        let target: Entity = if to == e(other_id) { e(there) } else { to };
        probe.g.deal_damage(source, target, n, false);
        let (who, list) = options(&probe, 0).expect("a choice");
        assert_eq!(who, P1, "{name} {other}");
        assert_eq!(list.len(), 2);
        let ours = (list.iter())
            .position(|o| {
                o.contains(if name == THOR {
                    "Thor"
                } else {
                    "Absorbing Man"
                })
            })
            .unwrap_or_else(|| panic!("{list:?}"));
        let pick = if first { ours } else { 1 - ours };
        t.answer(P1, DecisionKind::Replacement, Answer::Index(pick));
        deal(&mut t, &[(giant, to, n)], false);
        assert_eq!(options(&t, from).map(|o| o.0), Some(P1));
        let sum: u32 = hits(&t).iter().map(|h| h.2).sum();
        assert_eq!(sum, dealt, "{name} {other} {n} {first}");
    }
    // All of it prevented by one shield (Fog Bank: "Prevent all combat damage that would be dealt
    // to and dealt by this creature"): nothing is added afterwards.
    for name in [THOR, DUO] {
        for pick in [0, 1] {
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let giant = t.battlefield(P0, "Hill Giant");
            let bank = t.battlefield(P1, "Fog Bank");
            t.answer(P1, DecisionKind::Replacement, Answer::Index(pick));
            deal(&mut t, &[(giant, e(bank), 3)], true);
            assert!(hits(&t).is_empty(), "{name}");
        }
    }
}

#[test]
fn combat_damage_is_assigned_before_it_is_doubled() {
    cr!("510.1c", "510.2", "702.19b", "601.2d");
    release_note!("Absorbing Man and Titania", "2a04a8d3");
    supported(DUO);
    // A 5/5 trampler blocked by a 2/2: 2 to the blocker is lethal damage, and 3 to the player.
    let mut t = TestGame::new(2);
    t.battlefield(P0, DUO);
    let baloth = t.battlefield(P0, "Craw Wurm");
    modify_until_eot(
        &mut t,
        baloth,
        vec![
            Modification::ModifyPT(Value::c(-1), Value::c(1)),
            Modification::AddKeyword(Keyword::new(KeywordKind::Trample)),
        ],
    );
    assert_eq!(t.pt(baloth), (5, 5));
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(baloth, P1.into())]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(bears, baloth)]),
    );
    // Not one less than lethal damage: assigning 1 to the Bears, enough once doubled, isn't
    // possible.
    let from = t.asked().len();
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 4]));
    t.advance_to(P0, Step::CombatDamage);
    let got: Vec<(Entity, u32)> = (hits(&t).iter())
        .filter(|h| h.0 == baloth)
        .map(|h| (h.1, h.2))
        .collect();
    assert!(!got.contains(&(e(bears), 2)), "{got:?}");
    assert_eq!(got.iter().map(|h| h.1).sum::<u32>(), 10);
    assert!((t.asked()[from..].iter())
        .any(|(p, d)| *p == P0 && matches!(d, Decision::AssignCombatDamage { .. })));
    let mut t = TestGame::new(2);
    t.battlefield(P0, DUO);
    let baloth = t.battlefield(P0, "Craw Wurm");
    modify_until_eot(
        &mut t,
        baloth,
        vec![
            Modification::ModifyPT(Value::c(-1), Value::c(1)),
            Modification::AddKeyword(Keyword::new(KeywordKind::Trample)),
        ],
    );
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(baloth, P1.into())]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(bears, baloth)]),
    );
    t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 3]));
    t.advance_to(P0, Step::CombatDamage);
    assert_eq!(t.life(P1), 14);
    assert!(hits(&t).contains(&(baloth, e(bears), 4, true)));
    // Damage divided by a creature's ability: Inferno Titan's 3 damage "divided as you choose
    // among one, two, or three targets", 1 and 2, becomes 2 and 4.
    supported("Inferno Titan");
    let mut t = TestGame::new(2);
    t.battlefield(P0, DUO);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.answer_targets(P0, &[e(wurm), P1.into()]);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(vec![1, 2]));
    let titan = crate::r_s05_common::enter(&mut t, P0, "Inferno Titan");
    let from = hits(&t).len();
    t.resolve();
    assert_eq!(
        hits(&t)[from..],
        [(titan, e(wurm), 2, false), (titan, P1.into(), 4, false)]
    );
    // A source that isn't a creature isn't doubled.
    cast_rich(&mut t, P0, "Shock", &[P1.into()]);
    t.resolve();
    assert_eq!(t.life(P1), 14);
}
