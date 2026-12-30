//! Notes on Marvel Super Heroes (item rulings-notes-1): triggered abilities. The second card
//! drawn in a turn, abilities that resolve before the spell or ability that made them trigger,
//! "only once each turn", permanents entering, conditions checked twice, and what is looked at
//! as they resolve.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported, tokens, triggers_on_stack};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{give_control, has_kw};
use crate::r_s24_common::enter_together;
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::ability::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn draw(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.draw_cards(p, n);
    t.g.flush_events();
    t.settle();
}

/// Counters the spell or ability on the stack.
fn countered(t: &mut TestGame, id: ObjectId) {
    t.g.counter(id, None);
    t.g.flush_events();
    t.settle();
    assert!(!t.g.stack.contains(&id));
}

// --- The second card of the turn --------------------------------------------------------------

#[test]
fn only_the_second_draw_has_to_be_seen() {
    cr!("603.2", "121.2");
    release_note!("Atlantean Cavalry", "92dec8af");
    release_note!("Construct a Cosmic Cube", "72a43e9c");
    release_note!("Kang, Temporal Tyrant", "4027b8dd");
    release_note!("Kid Loki", "5b595e2a");
    release_note!("King T'Challa // Black Panther, Hope Enduring", "69db586d");
    release_note!("Madame Masque", "b6fcf5de");
    for name in [
        "Atlantean Cavalry",
        "Construct a Cosmic Cube",
        "Kang, Temporal Tyrant",
        "Kid Loki",
        "King T'Challa // Black Panther, Hope Enduring",
        "Madame Masque",
    ] {
        supported(name);
        // The first draw before it was on the battlefield, or while an opponent controlled it.
        for theirs in [false, true] {
            let mut t = TestGame::new(2);
            let mut id = None;
            if theirs {
                id = Some(t.battlefield(P1, name));
            }
            draw(&mut t, P0, 1);
            assert_eq!(t.stack_len(), 0, "{name}");
            let id = id.unwrap_or_else(|| t.battlefield(P0, name));
            if theirs {
                give_control(&mut t, id, P0);
            }
            let (life, theirs_life) = (t.life(P0), t.life(P1));
            draw(&mut t, P0, 1);
            assert_eq!(waiting(&t, id), 1, "{name}");
            let hand = t.hand_size(P0);
            t.resolve();
            match name {
                "Atlantean Cavalry" => assert_eq!(t.pt(id), (4, 3)),
                "Kid Loki" => assert_eq!(t.pt(id), (2, 2)),
                "Kang, Temporal Tyrant" => {
                    assert_eq!((t.life(P0), t.life(P1)), (life + 1, theirs_life - 1))
                }
                "Construct a Cosmic Cube" | "Madame Masque" => {
                    let new = tokens(&t, P0);
                    assert_eq!(new.len(), 1, "{name}");
                    assert_eq!(t.pt(new[0]), (2, 1));
                    assert!(has_kw(&t, new[0], KeywordKind::Menace));
                    assert_eq!(
                        t.counters(id, "plan"),
                        u32::from(name == "Construct a Cosmic Cube")
                    );
                }
                _ => assert_eq!(t.hand_size(P0), hand + 1),
            }
            // Not the third.
            t.settle();
            assert_eq!(t.stack_len(), 0, "{name}");
            draw(&mut t, P0, 1);
            assert_eq!(t.stack_len(), 0, "{name}");
        }
        // It came after the second draw: the third isn't the second. Nor do an opponent's
        // draws count for it, except for King T'Challa ("a player").
        let mut t = TestGame::new(2);
        draw(&mut t, P0, 2);
        let id = t.battlefield(P0, name);
        draw(&mut t, P0, 1);
        assert_eq!(waiting(&t, id), 0, "{name}");
        draw(&mut t, P1, 2);
        assert_eq!(
            waiting(&t, id),
            usize::from(name.starts_with("King T'Challa")),
            "{name}"
        );
        // In a new turn the count starts again (the draw step's card is the first).
        t.resolve_all();
        t.advance_to(P0, Step::Draw);
        t.settle();
        assert_eq!(waiting(&t, id), 0, "{name}");
        draw(&mut t, P0, 1);
        assert_eq!(waiting(&t, id), 1, "{name}");
    }
}

// --- Resolving first ---------------------------------------------------------------------------

/// What happens to the spell or ability while the triggered ability is on the stack.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fate {
    Resolves,
    Countered,
    Returned,
}

#[test]
fn an_ability_triggered_by_a_spell_resolves_before_it_and_without_it() {
    cr!("603.3b", "405.5", "608.1", "601.2i");
    release_note!("Colleen Wing, Street Samurai", "6d168edb");
    release_note!("Iron Fist, Living Weapon", "f2122561");
    release_note!("Madame Hydra", "0fbef17c");
    for name in [
        "Colleen Wing, Street Samurai",
        "Iron Fist, Living Weapon",
        "Madame Hydra",
    ] {
        for fate in [Fate::Resolves, Fate::Countered, Fate::Returned] {
            supported(name);
            let mut t = TestGame::new(2);
            let id = t.battlefield(P0, name);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let hydra = name == "Madame Hydra";
            let spell = if hydra {
                cast_rich(&mut t, P0, "HYDRA Assault Robot", &[])
            } else {
                cast_rich(&mut t, P0, "Giant Growth", &[e(bears)])
            };
            t.settle();
            let abilities = abilities_from(&t, id);
            assert_eq!(t.g.stack, vec![spell, abilities[0]], "{name}");
            let before = t.obj_now(id).chars.abilities.len();
            match fate {
                Fate::Resolves => {}
                Fate::Countered => countered(&mut t, spell),
                Fate::Returned => {
                    move_to(&mut t, spell, Zone::Hand(P0));
                }
            }
            t.resolve();
            // The ability has resolved, and the spell hasn't.
            assert_eq!(t.stack_len(), usize::from(fate == Fate::Resolves), "{name}");
            assert_eq!(t.pt(bears), (2, 2));
            match name {
                "Madame Hydra" => {
                    assert_eq!(tokens(&t, P0).len(), 1, "{fate:?}");
                    assert_eq!(t.named_on_battlefield("HYDRA Assault Robot"), vec![]);
                }
                "Colleen Wing, Street Samurai" => assert_eq!(plus1(&t, id), 1, "{fate:?}"),
                _ => assert_eq!(t.obj_now(id).chars.abilities.len(), before + 1, "{fate:?}"),
            }
            t.resolve_all();
            if !hydra {
                let grown = fate == Fate::Resolves;
                assert_eq!(t.pt(bears), if grown { (5, 5) } else { (2, 2) });
            }
        }
    }
}

#[test]
fn an_ability_triggered_by_an_abilitys_target_resolves_before_it_and_without_it() {
    cr!("603.3b", "608.1", "115.1");
    release_note!("Loki, God of Mischief", "36bcbdd9");
    const LOKI: &str = "Loki, God of Mischief";
    supported(LOKI);
    for fate in [Fate::Resolves, Fate::Countered] {
        for permanent in [true, false] {
            let mut t = TestGame::new(2);
            let loki = t.battlefield(P0, LOKI);
            let tim = old(&mut t, P0, "Prodigal Sorcerer");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let target = if permanent { e(bears) } else { P1.into() };
            t.activate(P0, tim, 0, &[target]).unwrap();
            t.settle();
            let ping = abilities_from(&t, tim)[0];
            assert_eq!(t.g.stack, vec![ping, abilities_from(&t, loki)[0]]);
            if fate == Fate::Countered {
                countered(&mut t, ping);
            }
            let hand = t.hand_size(P0);
            t.resolve();
            assert_eq!(t.hand_size(P0), hand + 1);
            assert_eq!(
                (t.life(P1), crate::r_s07_common::damage_on(&t, bears)),
                (20, 0)
            );
            t.resolve_all();
            let hit = u32::from(fate == Fate::Resolves);
            let hurt = crate::r_s07_common::damage_on(&t, bears) + (20 - t.life(P1)) as u32;
            assert_eq!(hurt, hit);
            // Once each turn.
            t.g.untap(tim);
            t.activate(P0, tim, 0, &[target]).unwrap();
            t.settle();
            assert_eq!(waiting(&t, loki), 0);
        }
    }
}

#[test]
fn colleen_wing_triggers_once_for_a_spell_with_several_targets() {
    cr!("603.2c", "115.1a", "601.2c");
    release_note!("Colleen Wing, Street Samurai", "472d70ef");
    const COLLEEN: &str = "Colleen Wing, Street Samurai";
    supported("Seeds of Strength");
    // Seeds of Strength: "Target creature gets +1/+1 until end of turn." three times.
    // Whose creatures are targeted: P0's (true) or P1's.
    for (targets, triggers) in [
        ([(true, 0), (true, 1), (true, 2)], 1),
        ([(true, 0), (true, 0), (true, 0)], 1),
        ([(false, 0), (false, 1), (true, 0)], 1),
        ([(false, 0), (false, 0), (false, 1)], 0),
    ] {
        let mut t = TestGame::new(2);
        let colleen = t.battlefield(P0, COLLEEN);
        let mine: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Hill Giant")).collect();
        let theirs: Vec<ObjectId> = (0..2).map(|_| t.battlefield(P1, "Hill Giant")).collect();
        let targets: Vec<Entity> = targets
            .iter()
            .map(|(m, i)| e(if *m { mine[*i] } else { theirs[*i] }))
            .collect();
        cast_rich(&mut t, P0, "Seeds of Strength", &targets);
        t.settle();
        assert_eq!(waiting(&t, colleen), triggers, "{targets:?}");
        t.resolve_all();
        assert_eq!(plus1(&t, colleen), triggers as u32);
        // Another such spell the same turn triggers it again; an opponent's doesn't.
        cast_rich(&mut t, P0, "Giant Growth", &[e(colleen)]);
        t.settle();
        assert_eq!(waiting(&t, colleen), 1);
        t.resolve_all();
        cast_rich(&mut t, P1, "Giant Growth", &[e(colleen)]);
        t.settle();
        assert_eq!(waiting(&t, colleen), 0);
    }
}

#[test]
fn iron_fist_gets_the_ability_once_for_each_spell() {
    cr!("113.2c", "602.5a", "514.2");
    release_note!("Iron Fist, Living Weapon", "d0cd150a");
    let mut t = TestGame::new(2);
    let fist = old(&mut t, P0, "Iron Fist, Living Weapon");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let activated = |t: &TestGame| {
        (t.obj_now(fist).chars.abilities.iter())
            .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
            .count()
    };
    assert_eq!(activated(&t), 0);
    for n in 1..=2 {
        cast_rich(&mut t, P0, "Giant Growth", &[e(bears)]);
        t.resolve_all();
        assert_eq!(activated(&t), n);
    }
    t.activate(P0, fist, 0, &[P1.into()]).unwrap();
    // Both need him to be tapped.
    assert!(!crate::r_s02_common::can_activate(&mut t, P0, fist));
    assert!(t.activate(P0, fist, 1, &[P1.into()]).is_err());
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    // Untapped, he could use either.
    t.g.untap(fist);
    t.activate(P0, fist, 1, &[P1.into()]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 16);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(activated(&t), 0);
}

// --- Once each turn ----------------------------------------------------------------------------

#[test]
fn doing_it_once_each_turn_is_decided_as_the_ability_resolves() {
    cr!("603.2h", "603.5");
    release_note!("Baron Strucker, HYDRA Overlord", "2ac52472");
    const STRUCKER: &str = "Baron Strucker, HYDRA Overlord";
    supported(STRUCKER);
    for accept_first in [true, false] {
        let mut t = TestGame::new(2);
        let strucker = t.battlefield(P0, STRUCKER);
        t.hand(P0, "Grizzly Bears");
        t.hand(P0, "Grizzly Bears");
        // Two Villains enter together: two abilities.
        enter_together(
            &mut t,
            &[(P0, "HYDRA Assault Robot"), (P0, "Red Room Recruit")],
        );
        // (The Robot and the Recruit have abilities of their own: they are countered.)
        for id in t.g.stack.clone() {
            if !abilities_from(&t, strucker).contains(&id) {
                countered(&mut t, id);
            }
        }
        assert_eq!(waiting(&t, strucker), 2);
        let from = t.asked().len();
        t.answer_yes(P0, accept_first);
        t.resolve();
        assert_eq!(connives(&t), usize::from(accept_first));
        t.answer_yes(P0, true);
        t.resolve();
        // Having done it, there is nothing to decide for the second.
        assert_eq!(connives(&t), 1);
        assert_eq!(yes_no(&t, P0, from).len(), if accept_first { 1 } else { 2 });
        // And it doesn't trigger again this turn, but does next turn.
        t.clear_answers();
        let robot = enter(&mut t, P0, "HYDRA Assault Robot");
        assert_eq!(waiting(&t, strucker), 0);
        destroy(&mut t, robot);
        t.resolve_all();
        t.advance_to(P1, Step::Upkeep);
        enter(&mut t, P0, "HYDRA Assault Robot");
        assert_eq!(waiting(&t, strucker), 1);
    }
    // Declined each time, it goes on triggering.
    let mut t = TestGame::new(2);
    let strucker = t.battlefield(P0, STRUCKER);
    for _ in 0..3 {
        enter(&mut t, P0, "Crossbones, Malicious Mercenary");
        assert_eq!(waiting(&t, strucker), 1);
        t.answer_yes(P0, false);
        t.resolve();
        let crossbones = t.named_on_battlefield("Crossbones, Malicious Mercenary")[0];
        move_to(&mut t, crossbones, Zone::Exile);
        t.clear_answers();
    }
    assert_eq!(connives(&t), 0);
}

const SHE_HULK: &str = "Jennifer Walters // The Sensational She-Hulk";

/// P0's Jennifer Walters, transformed.
fn she_hulk(t: &mut TestGame) -> ObjectId {
    supported(SHE_HULK);
    let id = t.battlefield(P0, SHE_HULK);
    rich(t, P0);
    t.activate(P0, id, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(id).chars.name, "The Sensational She-Hulk");
    id
}

#[test]
fn she_hulk_deals_the_damage_once_each_turn_if_her_controller_wants() {
    cr!("603.2h", "603.5");
    release_note!("Jennifer Walters // The Sensational She-Hulk", "f886c4aa");
    for accept_first in [true, false] {
        let mut t = TestGame::new(2);
        let hulk = she_hulk(&mut t);
        let wurms: Vec<ObjectId> = (0..2).map(|_| t.battlefield(P0, "Craw Wurm")).collect();
        let source = t.battlefield(P1, "Hill Giant");
        // 1 and 2 damage at once to two creatures.
        t.answer_targets(P0, &[P1.into()]);
        t.answer_targets(P0, &[P1.into()]);
        t.g.deal_damage_batch(
            vec![(source, e(wurms[0]), 2), (source, e(wurms[1]), 2)],
            false,
        );
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, hulk), 2);
        let from = t.asked().len();
        t.answer_yes(P0, accept_first);
        t.resolve();
        assert_eq!(t.life(P1), if accept_first { 18 } else { 20 });
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.life(P1), 18);
        assert_eq!(yes_no(&t, P0, from).len(), if accept_first { 1 } else { 2 });
        t.clear_answers();
        t.g.deal_damage(source, e(wurms[0]), 1, false);
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, hulk), 0);
    }
}

#[test]
fn she_hulk_deals_the_damage_though_she_is_gone() {
    cr!("608.2h", "113.7a", "603.10");
    release_note!("Jennifer Walters // The Sensational She-Hulk", "6af8fb72");
    // She is dealt 9 damage and dies (6/6); or she leaves with the ability on the stack.
    for lethal in [true, false] {
        for accept in [true, false] {
            let mut t = TestGame::new(2);
            let hulk = she_hulk(&mut t);
            let source = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[P1.into()]);
            let n = if lethal { 9 } else { 5 };
            t.g.deal_damage(source, e(hulk), n, false);
            t.g.flush_events();
            t.settle();
            assert_eq!(t.on_battlefield(hulk), !lethal);
            if !lethal {
                move_to(&mut t, hulk, Zone::Exile);
            }
            assert_eq!(waiting(&t, hulk), 1);
            let from = t.asked().len();
            t.answer_yes(P0, accept);
            t.resolve();
            assert_eq!(yes_no(&t, P0, from).len(), 1);
            assert_eq!(t.life(P1), if accept { 20 - n as i32 } else { 20 });
        }
    }
}

#[test]
fn she_hulk_deals_the_total_of_simultaneous_damage() {
    cr!("120.3", "510.2", "603.2c");
    release_note!("Jennifer Walters // The Sensational She-Hulk", "8bce99a1");
    // A Craw Wurm blocked by a Hill Giant and a Grizzly Bears: 5 damage, one ability.
    let mut t = TestGame::new(2);
    let hulk = she_hulk(&mut t);
    let wurm = t.battlefield(P0, "Craw Wurm");
    let giant = t.battlefield(P1, "Hill Giant");
    let bears = t.battlefield(P1, "Grizzly Bears");
    attack_with(&mut t, &[(wurm, P1.into())]);
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(giant, wurm), (bears, wurm)]),
    );
    t.answer_targets(P0, &[P1.into()]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(waiting(&t, hulk), 1);
    t.answer_yes(P0, true);
    t.resolve();
    assert_eq!(t.life(P1), 15);
}

#[test]
fn ant_man_sees_every_counter_his_controller_puts_on_a_creature() {
    cr!("122.6", "603.2");
    release_note!("Ant-Man, Colony Commander", "092146be");
    const ANT_MAN: &str = "Ant-Man, Colony Commander";
    supported(ANT_MAN);
    // A spell, another permanent's ability, a creature entering with counters, an opponent's
    // creature: all P0's doing. Not P1's counters, nor counters of another kind, nor counters
    // on a noncreature permanent.
    for (case, triggers) in [
        ("effect", 1),
        ("opponent's creature", 1),
        ("enters with", 1),
        ("connives", 1),
        ("other kind", 0),
        ("by P1", 0),
        ("on an artifact", 0),
    ] {
        let mut t = TestGame::new(2);
        let ant_man = t.battlefield(P0, ANT_MAN);
        let mine = t.battlefield(P0, "Grizzly Bears");
        let theirs = t.battlefield(P1, "Grizzly Bears");
        let stone = t.battlefield(P0, "Mind Stone");
        match case {
            "effect" => grow(&mut t, P0, mine, 3),
            "opponent's creature" => grow(&mut t, P0, theirs, 1),
            "enters with" => {
                // "Phantom Tiger enters with two +1/+1 counters on it."
                enter(&mut t, P0, "Phantom Tiger");
            }
            "connives" => {
                t.hand(P0, "Grizzly Bears");
                enter(&mut t, P0, "Red Room Recruit");
                t.resolve();
            }
            "other kind" => {
                t.g.add_counters(e(mine), "stun", 1, None);
                t.g.flush_events();
                t.settle();
            }
            "by P1" => grow(&mut t, P1, mine, 1),
            _ => grow(&mut t, P0, stone, 1),
        }
        assert_eq!(waiting(&t, ant_man), triggers, "{case}");
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), triggers, "{case}");
        // Only once each turn.
        grow(&mut t, P0, mine, 1);
        assert_eq!(waiting(&t, ant_man), 1 - triggers, "{case}");
    }
    // His own first ability too.
    let mut t = TestGame::new(2);
    let ant_man = t.battlefield(P0, ANT_MAN);
    rich(&mut t, P0);
    attack_with(&mut t, &[(ant_man, P1.into())]);
    rich(&mut t, P0);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(ant_man)]);
    t.resolve_all();
    assert_eq!(plus1(&t, ant_man), 1);
    assert_eq!(tokens(&t, P0).len(), 1);
}

// --- Permanents entering -------------------------------------------------------------------------

#[test]
fn crossbones_sees_villains_entering_together_and_with_him() {
    cr!("603.2c", "603.6a");
    release_note!("Crossbones, Malicious Mercenary", "3f505d3e");
    release_note!("Crossbones, Malicious Mercenary", "b36e8485");
    const CROSSBONES: &str = "Crossbones, Malicious Mercenary";
    supported(CROSSBONES);
    // Attuma and Kid Loki are Villains; the Bears aren't; Villains of P1 don't count.
    const ATTUMA: &str = "Attuma, Atlantean Warlord";
    for (with, triggers) in [
        (vec![(P0, ATTUMA), (P0, "Kid Loki")], 1),
        (vec![(P0, "Kid Loki")], 1),
        (vec![(P0, "Grizzly Bears"), (P1, "Kid Loki")], 0),
    ] {
        for together in [false, true] {
            let mut t = TestGame::new(3);
            let mut cards = with.clone();
            let crossbones = if together {
                cards.insert(0, (P0, CROSSBONES));
                enter_together(&mut t, &cards)[0]
            } else {
                let c = enter(&mut t, P0, CROSSBONES);
                assert_eq!(t.stack_len(), 0);
                enter_together(&mut t, &cards);
                c
            };
            t.settle();
            assert_eq!(waiting(&t, crossbones), triggers, "{with:?} {together}");
            t.resolve_all();
            assert_eq!(plus1(&t, crossbones), triggers as u32);
            let lost = 2 * triggers as i32;
            assert_eq!((t.life(P1), t.life(P2)), (20 - lost, 20 - lost));
            // Once each turn.
            enter(&mut t, P0, "HYDRA Assault Robot");
            assert_eq!(waiting(&t, crossbones), 1 - triggers);
        }
    }
}

#[test]
fn an_artifact_villain_is_one_villain_and_or_artifact() {
    cr!("603.2c");
    release_note!("HYDRA Assault Robot", "59980b4e");
    const ROBOT: &str = "HYDRA Assault Robot";
    supported(ROBOT);
    for (name, triggers) in [
        (ROBOT, 1),
        ("Kid Loki", 1),
        ("Ornithopter", 1),
        ("Grizzly Bears", 0),
    ] {
        let mut t = TestGame::new(2);
        let robot = t.battlefield(P0, ROBOT);
        enter(&mut t, P0, name);
        assert_eq!(waiting(&t, robot), triggers, "{name}");
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - triggers as i32, "{name}");
    }
}

const HULKLING: &str = "Hulkling, Burgeoning Bruiser";

/// P0's Hulkling (2/3) sees a 0/0 with +1/+1 counters or a creature of the given size enter.
fn sized(t: &mut TestGame, p: PlayerId, (pow, tou): (i32, i32)) -> ObjectId {
    let def = crate::r_s01_common::custom_card(
        "Someone",
        "Creature — Human",
        "{1}",
        Some((pow, tou)),
        "",
    );
    let card = t.custom(p, def, Zone::Hand(p));
    let id = move_to(t, card, Zone::Battlefield).unwrap();
    t.settle();
    id
}

#[test]
fn hulkling_compares_power_with_power_and_toughness_with_toughness() {
    cr!("603.4", "208.1");
    release_note!("Hulkling, Burgeoning Bruiser", "c07bd0f7");
    release_note!("Hulkling, Burgeoning Bruiser", "c9227795");
    supported(HULKLING);
    for (size, triggers) in [
        ((3, 1), 1),
        ((1, 4), 1),
        ((5, 5), 1),
        // Power 3 isn't compared with his toughness 3, nor toughness 3 with his power 2.
        ((2, 3), 0),
        ((1, 3), 0),
        ((2, 2), 0),
        ((3, 3), 1),
    ] {
        let mut t = TestGame::new(2);
        let hulkling = t.battlefield(P0, HULKLING);
        sized(&mut t, P0, size);
        assert_eq!(waiting(&t, hulkling), triggers, "{size:?}");
        t.resolve_all();
        assert_eq!(plus1(&t, hulkling), triggers as u32, "{size:?}");
    }
    // Compared with Hulkling as he is: 4/5, or 0/3.
    for (change, size, triggers) in [(2i32, (4, 5), 0), (2, (5, 1), 1), (-1, (2, 1), 1)] {
        let mut t = TestGame::new(2);
        let hulkling = t.battlefield(P0, HULKLING);
        let kind = if change > 0 { counters::PLUS1 } else { "-1/-1" };
        t.g.add_counters(e(hulkling), kind, change.abs() as _, None);
        t.settle();
        sized(&mut t, P0, size);
        assert_eq!(waiting(&t, hulkling), triggers, "{change} {size:?}");
    }
}

#[test]
fn hulkling_compares_again_as_the_ability_resolves() {
    cr!("603.4", "603.10", "608.2h", "122.6a");
    release_note!("Hulkling, Burgeoning Bruiser", "495ad3e6");
    release_note!("Hulkling, Burgeoning Bruiser", "4f301d42");
    release_note!("Hulkling, Burgeoning Bruiser", "b739e778");
    supported(HULKLING);
    let pump = |t: &mut TestGame, id: ObjectId, p: i32, q: i32| {
        crate::r_s26_common::modify_until_eot(
            t,
            id,
            vec![Modification::ModifyPT(Value::c(p), Value::c(q))],
        );
    };
    // The size it entered with, the change in response to the ability, whether it left the
    // battlefield then, and whether Hulkling gets the counter.
    for (size, (p, q), leaves, counter) in [
        ((1, 4), (0, 0), false, true),
        ((1, 4), (2, -2), false, true),
        ((1, 4), (0, -1), false, false),
        ((3, 3), (-1, 0), false, false),
        ((3, 3), (0, 0), true, true),
        ((3, 3), (-1, 0), true, false),
        ((1, 4), (2, -4), true, true),
    ] {
        let mut t = TestGame::new(2);
        let hulkling = t.battlefield(P0, HULKLING);
        let id = sized(&mut t, P0, size);
        assert_eq!(waiting(&t, hulkling), 1, "{size:?}");
        if (p, q) != (0, 0) {
            pump(&mut t, id, p, q);
        }
        t.settle();
        if leaves && t.on_battlefield(id) {
            move_to(&mut t, id, Zone::Graveyard(P0));
        }
        t.resolve_all();
        assert_eq!(plus1(&t, hulkling), u32::from(counter), "{size:?} {p} {q}");
    }
    // Counters it enters with count: a 1/1 with two +1/+1 counters.
    for n in [1, 2] {
        let text = [
            "",
            "This creature enters with a +1/+1 counter on it.",
            "This creature enters with two +1/+1 counters on it.",
        ][n];
        let def = crate::r_s01_common::custom_card(
            "Someone",
            "Creature — Human",
            "{1}",
            Some((1, 1)),
            text,
        );
        let mut t = TestGame::new(2);
        let hulkling = t.battlefield(P0, HULKLING);
        let card = t.custom(P0, def, Zone::Hand(P0));
        let id = move_to(&mut t, card, Zone::Battlefield).unwrap();
        t.settle();
        assert_eq!(t.pt(id), (1 + n as i32, 1 + n as i32));
        assert_eq!(waiting(&t, hulkling), n - 1);
    }
}

#[test]
fn hulkling_grown_by_one_ability_may_be_too_big_for_the_next() {
    cr!("603.2c", "603.4");
    release_note!("Hulkling, Burgeoning Bruiser", "e4cbdd8b");
    supported(HULKLING);
    // Two 3/3s together: 3/4 after the first ability, and the second does nothing. Of a 3/3
    // and a 6/4, the second still counts when it resolves second.
    for (names, both) in [
        (["Hill Giant", "Hill Giant"], false),
        (["Craw Wurm", "Craw Wurm"], true),
    ] {
        let mut t = TestGame::new(2);
        let hulkling = t.battlefield(P0, HULKLING);
        enter_together(&mut t, &[(P0, names[0]), (P0, names[1])]);
        t.settle();
        assert_eq!(waiting(&t, hulkling), 2);
        t.resolve();
        assert_eq!(t.pt(hulkling), (3, 4));
        t.resolve();
        assert_eq!(t.pt(hulkling), if both { (4, 5) } else { (3, 4) });
    }
}

// --- Life gained, creatures tapped ------------------------------------------------------------------

#[test]
fn heroic_feast_triggers_once_for_each_time_life_is_gained() {
    cr!("119.9", "603.2c", "601.2c");
    release_note!("Heroic Feast", "7a4f6663");
    const FEAST: &str = "Heroic Feast";
    supported(FEAST);
    for gained in [1, 2, 5] {
        let mut t = TestGame::new(2);
        let feast = t.battlefield(P0, FEAST);
        let bears: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
        let targets: Vec<Entity> = bears.iter().take(gained).map(|b| e(*b)).collect();
        t.answer_targets(P0, &targets);
        t.g.gain_life(P0, gained as u32);
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, feast), 1);
        assert_eq!(abilities(&t)[0].1, targets, "up to {gained}");
        t.resolve_all();
        let grown: Vec<u32> = bears.iter().map(|b| t.counters(*b, "+1/+1")).collect();
        let want: Vec<u32> = (0..3).map(|i| u32::from(i < gained)).collect();
        assert_eq!(grown, want);
    }
    // Two creatures with lifelink deal damage at the same time: life is gained twice.
    let mut t = TestGame::new(2);
    let feast = t.battlefield(P0, FEAST);
    let links = [
        t.battlefield(P0, "Ajani's Pridemate"),
        t.battlefield(P0, "Healer's Hawk"),
        t.battlefield(P0, "Healer's Hawk"),
    ];
    t.g.deal_damage_batch(
        vec![(links[1], P1.into(), 1), (links[2], P1.into(), 1)],
        true,
    );
    t.g.flush_events();
    t.settle();
    assert_eq!(waiting(&t, feast), 2);
}

#[test]
fn a_tapped_creature_doesnt_become_tapped() {
    cr!("701.26a", "603.2e");
    release_note!("Hawkeye's Bow", "605354e2");
    release_note!("Captain America, Living Legend", "0ba61001");
    supported("Hawkeye's Bow");
    supported("Captain America, Living Legend");
    // Frost Breath: "Tap up to two target creatures. ..." Hawkeye's Bow: "Whenever equipped
    // creature becomes tapped, it deals 1 damage to each opponent."
    for tapped_before in [true, false] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        if tapped_before {
            t.g.tap(bears);
            t.settle();
        }
        let bow = crate::r_s06_common::attach_new(&mut t, P0, "Hawkeye's Bow", bears);
        cast_new(&mut t, P1, "Frost Breath", &[e(bears)]);
        t.resolve();
        assert!(tapped(&t, bears));
        assert_eq!(
            triggers_on_stack(&t, "deals 1 damage"),
            usize::from(!tapped_before)
        );
        t.resolve_all();
        assert_eq!(t.life(P1), if tapped_before { 20 } else { 19 });
        assert!(t.on_battlefield(bow));
        // Captain America: "Whenever a creature you control becomes tapped during your turn, if
        // it's the first time that creature has become tapped this turn, untap it."
        let mut t = TestGame::new(2);
        let cap = t.battlefield(P0, "Captain America, Living Legend");
        let bears = t.battlefield(P0, "Grizzly Bears");
        if tapped_before {
            t.g.objects[bears.0 as usize].tapped = true;
        }
        cast_new(&mut t, P1, "Frost Breath", &[e(bears)]);
        t.resolve();
        assert_eq!(waiting(&t, cap), usize::from(!tapped_before));
        t.resolve_all();
        assert_eq!(tapped(&t, bears), tapped_before);
    }
}

#[test]
fn captain_america_looks_at_the_whole_turn() {
    cr!("603.4", "603.2e");
    release_note!("Captain America, Living Legend", "8188624b");
    const CAP: &str = "Captain America, Living Legend";
    // The creature became tapped before Captain America came, or while P1 controlled it, or not
    // at all, or last turn.
    for (case, triggers) in [
        ("before him", 0),
        ("under P1's control", 0),
        ("never", 1),
        ("last turn", 1),
    ] {
        let mut t = TestGame::new(2);
        let theirs = case == "under P1's control";
        let bears = t.battlefield(if theirs { P1 } else { P0 }, "Grizzly Bears");
        let mut cap = None;
        if theirs {
            cap = Some(t.battlefield(P0, CAP));
        }
        if case == "last turn" {
            t.set_step(P1, Step::End);
        }
        if case != "never" {
            t.g.tap(bears);
            t.g.flush_events();
            t.settle();
            assert_eq!(t.stack_len(), 0);
            if case == "last turn" {
                t.advance_to(P0, Step::Upkeep);
            }
            t.g.untap(bears);
            t.settle();
        }
        let cap = cap.unwrap_or_else(|| t.battlefield(P0, CAP));
        if theirs {
            give_control(&mut t, bears, P0);
        }
        t.g.tap(bears);
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, cap), triggers, "{case}");
        t.resolve_all();
        assert_eq!(tapped(&t, bears), triggers == 0, "{case}");
        // The second time it stays tapped in any case.
        t.g.untap(bears);
        t.g.tap(bears);
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, cap), 0, "{case}");
    }
}

// --- Conditions checked twice ------------------------------------------------------------------------

#[test]
fn human_torch_needs_another_hero_both_times() {
    cr!("603.4");
    release_note!("Human Torch, Johnny Storm", "fbd11d5c");
    const TORCH: &str = "Human Torch, Johnny Storm";
    const OTHER: &str = "Colleen Wing, Street Samurai";
    supported(TORCH);
    // Whether P0 controls another Hero as they draw, and as the ability resolves (a different
    // one, too).
    for (first, later, damage) in [
        (true, "same", true),
        (true, "none", false),
        (true, "another", true),
        (false, "another", false),
    ] {
        let mut t = TestGame::new(2);
        let torch = t.battlefield(P0, TORCH);
        let hero = first.then(|| t.battlefield(P0, OTHER));
        draw(&mut t, P0, 1);
        assert_eq!(waiting(&t, torch), usize::from(first));
        if let (Some(hero), true) = (hero, later != "same") {
            move_to(&mut t, hero, Zone::Graveyard(P0));
        }
        if later == "another" {
            t.battlefield(P0, "Kid Loki");
        }
        t.resolve_all();
        assert_eq!(t.life(P1), if damage { 19 } else { 20 }, "{first} {later}");
    }
}

#[test]
fn avengers_assemble_looks_at_the_turn_as_the_end_step_begins() {
    cr!("603.4", "513.1", "513.2");
    release_note!("Avengers Assemble!", "d79a66dc");
    release_note!("Avengers Assemble!", "5119f5d3");
    const ASSEMBLE: &str = "Avengers Assemble!";
    const HERO: &str = "Colleen Wing, Street Samurai";
    supported(ASSEMBLE);
    for (case, triggers) in [
        ("nothing", 0),
        ("a Hero was there all along", 0),
        ("a Hero entered", 1),
        ("a Hero entered and left", 1),
        ("a Hero entered and changed sides", 1),
        ("a Hero of P1 entered", 0),
        ("a Hero attacked and died", 1),
        ("a Bear attacked", 0),
        ("the enchantment came later", 1),
    ] {
        let mut t = TestGame::new(2);
        let late = case == "the enchantment came later";
        let mut assemble = (!late).then(|| t.battlefield(P0, ASSEMBLE));
        match case {
            "a Hero was there all along" => {
                old(&mut t, P0, HERO);
            }
            "a Hero entered" | "the enchantment came later" => {
                enter(&mut t, P0, HERO);
            }
            "a Hero entered and left" => {
                let h = enter(&mut t, P0, HERO);
                move_to(&mut t, h, Zone::Hand(P0));
            }
            "a Hero entered and changed sides" => {
                let h = enter(&mut t, P0, HERO);
                give_control(&mut t, h, P1);
            }
            "a Hero of P1 entered" => {
                enter(&mut t, P1, HERO);
            }
            "a Hero attacked and died" => {
                let h = old(&mut t, P0, HERO);
                attack_with(&mut t, &[(h, P1.into())]);
                destroy(&mut t, h);
                assert!(!t.on_battlefield(h));
            }
            "a Bear attacked" => {
                let b = old(&mut t, P0, "Grizzly Bears");
                attack_with(&mut t, &[(b, P1.into())]);
            }
            _ => {}
        }
        if late {
            assemble = Some(t.battlefield(P0, ASSEMBLE));
        }
        let assemble = assemble.unwrap();
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(waiting(&t, assemble), triggers, "{case}");
        // A Hero entering now is too late.
        if case == "nothing" {
            enter(&mut t, P0, HERO);
            assert_eq!(waiting(&t, assemble), 0);
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + triggers, "{case}");
    }
    // Each end step: P1's too.
    let mut t = TestGame::new(2);
    let assemble = t.battlefield(P0, ASSEMBLE);
    t.set_step(P1, Step::PostcombatMain);
    enter(&mut t, P0, HERO);
    t.advance_to(P1, Step::End);
    t.settle();
    assert_eq!(waiting(&t, assemble), 1);
}

#[test]
fn iron_man_needs_an_artifact_to_have_come_before_he_attacks() {
    cr!("603.4");
    release_note!("Iron Man, Master of Machines", "5205522a");
    release_note!("Iron Man, Master of Machines", "baf710e9");
    const IRON_MAN: &str = "Iron Man, Master of Machines";
    supported(IRON_MAN);
    for (case, triggers) in [
        ("none", 0),
        ("there since last turn", 0),
        ("entered", 1),
        ("entered and left", 1),
        ("entered and changed sides", 1),
        ("entered, no longer an artifact", 1),
        ("P1's", 0),
        // Iron Man himself is an artifact.
        ("himself", 1),
    ] {
        let mut t = TestGame::new(2);
        let iron_man = if case == "himself" {
            let id = enter(&mut t, P0, IRON_MAN);
            crate::r_s26_common::modify_until_eot(
                &mut t,
                id,
                vec![Modification::AddKeyword(
                    mtg_engine::keywords::Keyword::new(KeywordKind::Haste),
                )],
            );
            id
        } else {
            old(&mut t, P0, IRON_MAN)
        };
        match case {
            "there since last turn" => {
                old(&mut t, P0, "Ornithopter");
            }
            "P1's" => {
                enter(&mut t, P1, "Ornithopter");
            }
            c if c.starts_with("entered") => {
                let o = enter(&mut t, P0, "Ornithopter");
                match c {
                    "entered and left" => {
                        move_to(&mut t, o, Zone::Hand(P0));
                    }
                    "entered and changed sides" => give_control(&mut t, o, P1),
                    "entered, no longer an artifact" => {
                        crate::r_s26_common::modify_until_eot(
                            &mut t,
                            o,
                            vec![Modification::RemoveTypes(vec![CardType::Artifact])],
                        );
                        assert!(!t.obj_now(o).is(CardType::Artifact));
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        attack_with(&mut t, &[(iron_man, P1.into())]);
        assert_eq!(waiting(&t, iron_man), triggers, "{case}");
        if case == "none" {
            // Too late.
            create_token(&mut t, P0, "Treasure");
            t.settle();
            assert_eq!(waiting(&t, iron_man), 0);
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + triggers, "{case}");
    }
}

// --- As they resolve ---------------------------------------------------------------------------------

#[test]
fn nobody_acts_between_the_discard_and_the_counter_of_a_connive() {
    cr!("701.50a", "117.2e", "608.2");
    release_note!("A.I.M. Scientists", "309820ff");
    const AIM: &str = "A.I.M. Scientists";
    supported(AIM);
    let mut t = TestGame::new(2);
    // P1 has a Shock and the mana for it.
    t.lands(P1, "Mountain", 1);
    t.hand(P1, "Shock");
    let discard = t.hand(P0, "Grizzly Bears");
    let aim = enter(&mut t, P0, AIM);
    assert_eq!(waiting(&t, aim), 1);
    t.answer_choose(P0, &[e(discard)]);
    let from = t.asked().len();
    t.resolve();
    assert_eq!(plus1(&t, aim), 1);
    assert_eq!(t.zone(discard), Zone::Graveyard(P0));
    // From the moment the ability began to resolve (the draw) to the counter, no one had
    // priority: both players had passed before it.
    let asked = t.asked()[from..].to_vec();
    let last_priority = asked
        .iter()
        .rposition(|(_, d)| matches!(d, mtg_engine::decision::Decision::Priority { .. }));
    let choice = asked
        .iter()
        .position(|(_, d)| matches!(d, mtg_engine::decision::Decision::ChooseEntities { .. }));
    assert!(choice.is_some());
    assert!(last_priority < choice, "{asked:?}");
}

#[test]
fn a_creature_that_is_gone_still_connives() {
    cr!("701.50b", "701.50d");
    release_note!("A.I.M. Scientists", "da379fa2");
    const AIM: &str = "A.I.M. Scientists";
    // Glorious Purpose: "Whenever a creature you control connives, put a +1/+1 counter on that
    // creature and a plan counter on this enchantment."
    for land in [false, true] {
        let mut t = TestGame::new(2);
        let plan = t.battlefield(P0, "Glorious Purpose");
        let discard = t.hand(P0, if land { "Forest" } else { "Grizzly Bears" });
        let bystander = t.battlefield(P0, "Hill Giant");
        let aim = enter(&mut t, P0, AIM);
        destroy(&mut t, aim);
        t.answer_choose(P0, &[e(discard)]);
        let library = t.library_size(P0);
        t.resolve();
        assert_eq!(t.library_size(P0), library - 1);
        assert_eq!(t.zone(discard), Zone::Graveyard(P0));
        assert_eq!(waiting(&t, plan), 1);
        t.resolve_all();
        assert_eq!(t.counters(plan, "plan"), 1);
        for id in t.g.permanents().map(|o| o.id).collect::<Vec<_>>() {
            assert_eq!(plus1(&t, id), 0);
        }
        assert_eq!(plus1(&t, bystander), 0);
        assert_eq!(plus1(&t, aim), 0);
    }
}

#[test]
fn captain_americas_toughness_is_looked_at_once_even_when_he_is_gone() {
    cr!("608.2h", "113.7a");
    release_note!("Captain America, Wings of Freedom", "3d37f129");
    release_note!("Captain America, Wings of Freedom", "3eff6106");
    const CAP: &str = "Captain America, Wings of Freedom";
    supported(CAP);
    // Toughness 1, or 3 with two +1/+1 counters put in response; still there or not as the
    // ability resolves.
    for (grown, gone, x) in [(0, false, 1), (2, false, 3), (2, true, 3), (0, true, 1)] {
        let mut t = TestGame::new(2);
        let cap = old(&mut t, P0, CAP);
        let hero = t.battlefield(P0, "Colleen Wing, Street Samurai");
        let bears = t.battlefield(P0, "Grizzly Bears");
        attack_with(&mut t, &[(cap, P1.into())]);
        assert_eq!(waiting(&t, cap), 1);
        if grown > 0 {
            grow(&mut t, P0, cap, grown);
        }
        if gone {
            destroy(&mut t, cap);
        }
        t.resolve();
        assert_eq!(t.pt(hero), (2 + x, 2 + x), "{grown} {gone}");
        assert_eq!(t.pt(bears), (2, 2));
        if !gone {
            // Later changes of his toughness mean nothing, and Heroes that come later get nothing.
            grow(&mut t, P0, cap, 3);
            assert_eq!(t.pt(hero), (2 + x, 2 + x));
            let torch = t.battlefield(P0, "Human Torch, Johnny Storm");
            assert_eq!(t.pt(torch), (2, 2));
            assert_eq!(t.pt(cap), (3 + grown + 3, 1 + grown + 3));
        }
    }
}

#[test]
fn klaw_has_the_whole_of_a_small_hand_revealed() {
    cr!("608.2d", "101.3");
    release_note!("Klaw, Sonic Subjugator", "dd9a759f");
    const KLAW: &str = "Klaw, Sonic Subjugator";
    supported(KLAW);
    // Three creature cards in P0's graveyard: four cards are revealed, if there are four.
    for hand in [0, 2, 4, 5] {
        let mut t = TestGame::new(2);
        for _ in 0..3 {
            t.graveyard(P0, "Grizzly Bears");
        }
        t.graveyard(P0, "Shock");
        let cards: Vec<ObjectId> = (0..hand).map(|_| t.hand(P1, "Hill Giant")).collect();
        t.answer_targets(P0, &[P1.into()]);
        let klaw = enter(&mut t, P0, KLAW);
        assert_eq!(waiting(&t, klaw), 1);
        let from = t.asked().len();
        if hand > 0 {
            t.answer_choose(P0, &[e(cards[0])]);
        }
        t.resolve();
        // What P0 chose from.
        let offered: Vec<usize> = (t.offered_since(from).iter())
            .filter_map(|(p, d)| match d {
                mtg_engine::decision::Decision::ChooseEntities { candidates, .. } if *p == P0 => {
                    Some(candidates.len())
                }
                _ => None,
            })
            .collect();
        let want: Vec<usize> = if hand == 0 { vec![] } else { vec![hand.min(4)] };
        assert_eq!(offered, want, "{hand} cards");
        assert_eq!(t.hand_size(P1), hand.saturating_sub(1));
        assert_eq!(t.in_graveyard(P1, "Hill Giant"), hand > 0);
    }
}

// --- Conditions for activating -----------------------------------------------------------------------

#[test]
fn a_condition_for_activating_isnt_looked_at_again() {
    cr!("602.5b", "602.2", "601.2", "608.2b", "117.1b");
    release_note!("Arnim Zola, Bio-Fanatic", "9421440d");
    release_note!("Baxter Building", "35d7a768");
    release_note!("Baxter Building", "64eb11ff");
    const ZOLA: &str = "Arnim Zola, Bio-Fanatic";
    const BAXTER: &str = "Baxter Building";
    supported(ZOLA);
    supported(BAXTER);
    // Two creature cards in the graveyard; both gone in response.
    let mut t = TestGame::new(2);
    let zola = old(&mut t, P0, ZOLA);
    let cards = [
        t.graveyard(P0, "Grizzly Bears"),
        t.graveyard(P0, "Hill Giant"),
    ];
    rich(&mut t, P0);
    t.activate(P0, zola, 0, &[]).unwrap();
    for c in cards {
        move_to(&mut t, c, Zone::Exile);
    }
    t.resolve_all();
    let new = tokens(&t, P0);
    assert_eq!(new.len(), 1);
    assert_eq!(t.pt(new[0]), (2, 1));
    assert!(tapped(&t, new[0]));
    // Without them he can't begin.
    t.g.untap(zola);
    assert!(!crate::r_s02_common::can_activate(&mut t, P0, zola));
    // Baxter Building with a creature of toughness 4, which leaves in response.
    let mut t = TestGame::new(2);
    let baxter = old(&mut t, P0, BAXTER);
    let air = t.battlefield(P0, "Air Elemental");
    rich(&mut t, P0);
    // P1 could respond with a Shock, but isn't asked until the ability is on the stack and paid.
    t.lands(P1, "Mountain", 1);
    t.hand(P1, "Shock");
    let from = t.asked().len();
    let mana = mana_left(&t, P0);
    t.activate(P0, baxter, 2, &[]).unwrap();
    assert!(t.asked()[from..].iter().all(|(p, _)| *p == P0));
    assert_eq!(mana_left(&t, P0), mana - 4);
    assert_eq!(waiting(&t, baxter), 1);
    destroy(&mut t, air);
    assert!(!t.on_battlefield(air));
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
    t.g.untap(baxter);
    rich(&mut t, P0);
    assert!(t.activate(P0, baxter, 2, &[]).is_err());
}
