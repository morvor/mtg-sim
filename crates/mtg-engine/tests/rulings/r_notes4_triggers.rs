//! Notes on cards of Mystery Booster Commander Edition and Star Trek (item rulings-notes-4):
//! permanents' triggered abilities.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s05_common::{enter, move_to, tokens_with_subtype};
use crate::r_s06_common::{activate_containing, attach_new, give_control};
use crate::r_s13_common::add;
use crate::r_s25_common::{abilities_from, targets_of};
use mtg_engine::ability::Modification;
use mtg_engine::card::card;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

// --- Jabs, Mistress of Mockery --------------------------------------------------------------------------

const JABS: &str = "Jabs, Mistress of Mockery";

/// P0 has Jabs, and Reanimate brings back `name` from `owner`'s graveyard: the permanent, its
/// abilities waiting.
fn raised(t: &mut TestGame, owner: PlayerId, name: &str) -> ObjectId {
    raised_with(t, owner, name, |_| {})
}

/// [`raised`], with `answers` given once Reanimate is cast.
fn raised_with(
    t: &mut TestGame,
    owner: PlayerId,
    name: &str,
    answers: impl FnOnce(&mut TestGame),
) -> ObjectId {
    let card = t.graveyard(owner, name);
    let reanimate = cast_rich(t, P0, "Reanimate", &[e(card)]);
    answers(t);
    while t.g.stack.contains(&reanimate) {
        t.resolve();
    }
    t.settle();
    let id = t.g.current(card);
    let o = t.g.obj(id);
    assert_eq!(
        (o.zone, o.owner, o.controller),
        (Zone::Battlefield, owner, P0)
    );
    id
}

#[test]
fn jabs_doubles_what_triggers_and_nothing_else() {
    cr!("603.2d", "603.1", "614.1c", "708.11", "702.108a");
    release_note!("Jabs, Mistress of Mockery", "484302a5");
    release_note!("Jabs, Mistress of Mockery", "ee8d8f9b");
    supported(JABS);
    for (owner, twice) in [(P1, true), (P0, false)] {
        let n = if twice { 2 } else { 1 };
        // "When".
        let mut t = TestGame::new(2);
        t.battlefield(P0, JABS);
        let splicer = raised(&mut t, owner, "Blade Splicer");
        assert_eq!(waiting(&t, splicer), n);
        t.resolve_all();
        assert_eq!(tokens_with_subtype(&t, P0, "Golem").len(), n);
        // A keyword ability that triggers: prowess.
        let swift = raised(&mut t, owner, "Monastery Swiftspear");
        cast_rich(&mut t, P0, "Shock", &[P1.into()]);
        t.settle();
        assert_eq!(waiting(&t, swift), n);
        t.resolve_all();
        assert_eq!(t.pt(swift), (1 + n as i32, 2 + n as i32));
        // "With a +1/+1 counter on it".
        let servant = raised(&mut t, owner, "Servant of the Scale");
        assert_eq!((waiting(&t, servant), plus1(&t, servant)), (0, 1));
        // When it dies, it was a permanent P0 controlled.
        for _ in 0..n {
            t.answer_targets(P0, &[e(splicer)]);
        }
        destroy(&mut t, servant);
        assert_eq!(waiting(&t, servant), n);
        t.resolve_all();
        assert_eq!(plus1(&t, splicer), n as u32);
        // "As this creature enters": one choice.
        let from = t.asked().len();
        let automaton = raised(&mut t, owner, "Adaptive Automaton");
        assert_eq!(waiting(&t, automaton), 0);
        let choices = (t.offered_since(from).iter())
            .filter(|(_, d)| format!("{d:?}").to_lowercase().contains("creature type"))
            .count();
        assert_eq!(choices, 1);
        // "As this creature is turned face up": five counters.
        let hydra = crate::r_s11_common::manifest_card(&mut t, owner, "Hooded Hydra");
        if twice {
            give_control(&mut t, hydra, P0);
        }
        rich(&mut t, P0);
        t.g.turn.priority = Some(P0);
        assert!(crate::r_s11_common::turn_face_up(&mut t, P0, hydra));
        assert_eq!(plus1(&t, hydra), 5);
        assert_eq!(waiting(&t, hydra), 0);
        // Its last ability does trigger.
        destroy(&mut t, hydra);
        assert_eq!(waiting(&t, hydra), n);
        t.resolve_all();
        assert_eq!(tokens_with_subtype(&t, P0, "Snake").len(), 5 * n);
    }
}

#[test]
fn the_choices_of_an_ability_jabs_doubles_are_made_for_each() {
    cr!("603.2d", "603.3c", "603.3d", "608.2d");
    release_note!("Jabs, Mistress of Mockery", "9fa809b1");
    // Targets.
    let mut t = TestGame::new(2);
    t.battlefield(P0, JABS);
    let giants = [
        t.battlefield(P1, "Hill Giant"),
        t.battlefield(P1, "Hill Giant"),
    ];
    let maw = raised_with(&mut t, P1, "Shriekmaw", |t| {
        for g in giants {
            t.answer_targets(P0, &[e(g)]);
        }
    });
    let mut aims: Vec<Entity> = (abilities_from(&t, maw).iter())
        .flat_map(|a| targets_of(&t, *a))
        .collect();
    aims.sort();
    assert_eq!(aims, vec![e(giants[0]), e(giants[1])]);
    t.resolve_all();
    assert!(giants.iter().all(|g| !t.on_battlefield(*g)));
    // Modes: scry 2, and 3 life.
    let mut t = TestGame::new(2);
    t.battlefield(P0, JABS);
    for m in [0, 1] {
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![m]));
    }
    let life = t.life(P0);
    let prince = raised(&mut t, P1, "Charming Prince");
    let mut modes: Vec<Vec<usize>> = (abilities_from(&t, prince).iter())
        .map(|a| crate::r_s26_common::modes_on_stack(&t, *a))
        .collect();
    modes.sort();
    assert_eq!(modes, vec![vec![0], vec![1]]);
    t.resolve_all();
    assert_eq!(t.life(P0), life - 2 + 3);
    // "You may": for one and not the other.
    for yes in [[true, false], [false, true], [true, true], [false, false]] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, JABS);
        for _ in 0..3 {
            t.library_top(P0, "Forest");
        }
        let golem = raised(&mut t, P1, "Solemn Simulacrum");
        assert_eq!(waiting(&t, golem), 2);
        for y in yes {
            t.answer_yes(P0, y);
        }
        t.resolve_all();
        let found = yes.iter().filter(|y| **y).count();
        assert_eq!(t.named_on_battlefield("Forest").len(), found, "{yes:?}");
    }
}

#[test]
fn jabs_and_abilities_of_other_kinds() {
    cr!("603.2d", "603.7", "603.10a", "605.1b", "702.93a", "715.2b");
    // The ability that triggers later isn't the permanent's: each of Flickerwisp's two
    // makes one.
    let mut t = TestGame::new(2);
    t.battlefield(P0, JABS);
    let rings = [t.battlefield(P0, "Sol Ring"), t.battlefield(P0, "Sol Ring")];
    let wisp = raised_with(&mut t, P1, "Flickerwisp", |t| {
        for r in rings {
            t.answer_targets(P0, &[e(r)]);
        }
    });
    t.resolve_all();
    assert!(rings.iter().all(|r| t.zone(*r) == Zone::Exile));
    t.advance_to(P0, Step::End);
    t.settle();
    assert_eq!(waiting(&t, wisp), 2);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Sol Ring").len(), 2);
    // Undying twice: the second finds nothing to return.
    let mut t = TestGame::new(2);
    t.battlefield(P0, JABS);
    let wolf = raised(&mut t, P1, "Young Wolf");
    destroy(&mut t, wolf);
    assert_eq!(waiting(&t, wolf), 2);
    t.resolve_all();
    let wolves = t.named_on_battlefield("Young Wolf");
    assert_eq!(wolves.len(), 1);
    assert_eq!(
        (t.obj_now(wolves[0]).controller, plus1(&t, wolves[0])),
        (P1, 1)
    );
    // Jabs dying at the same time.
    let mut t = TestGame::new(2);
    let jabs = t.battlefield(P0, JABS);
    let traveler = raised(&mut t, P1, "Doomed Traveler");
    t.battlefield(P1, "Hill Giant");
    t.set_step(P1, Step::PrecombatMain);
    cast_rich(&mut t, P1, "Chain Reaction", &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(jabs) && !t.on_battlefield(traveler));
    assert_eq!(tokens_with_subtype(&t, P0, "Spirit").len(), 2);
    // A Saga's chapters.
    let mut t = TestGame::new(2);
    t.battlefield(P0, JABS);
    t.set_step(P1, Step::End);
    let saga = t.battlefield(P1, "History of Benalia");
    give_control(&mut t, saga, P0);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!((t.counters(saga, "lore"), waiting(&t, saga)), (1, 2));
    t.resolve_all();
    assert_eq!(tokens_with_subtype(&t, P0, "Knight").len(), 2);
    // A triggered mana ability.
    for (mine, n) in [(false, 5), (true, 3)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, JABS);
        let forest = t.battlefield(P0, "Forest");
        let growth = if mine {
            attach_new(&mut t, P0, "Overgrowth", forest)
        } else {
            let g = attach_new(&mut t, P1, "Overgrowth", forest);
            give_control(&mut t, g, P0);
            g
        };
        assert_eq!(t.obj_now(growth).controller, P0);
        only_mana(&mut t, P0, "");
        activate_containing(&mut t, P0, forest, "Add").unwrap();
        t.settle();
        assert_eq!((mana_left(&t, P0), t.stack_len()), (n, 0));
    }
    // Two Jabs; and a Jabs P0 doesn't own, whose controller is what counts.
    for (copies, n) in [(1, 2), (2, 3)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mirror Gallery");
        for _ in 0..copies {
            let j = t.battlefield(P1, JABS);
            give_control(&mut t, j, P0);
        }
        let splicer = raised(&mut t, P1, "Blade Splicer");
        assert_eq!(waiting(&t, splicer), n);
        // P1 gets nothing from P0's Jabs: neither for what P1 owns, nor for what P1 took.
        let theirs = enter(&mut t, P1, "Blade Splicer");
        assert_eq!(waiting(&t, theirs), 1);
    }
}

// --- Jandor, Tresserhorn's Lord ------------------------------------------------------------------------------

const JANDOR: &str = "Jandor, Fortuned Traveler";

#[test]
fn jandors_ability_needs_the_creature_only_to_trigger() {
    cr!("702.171a", "702.171b", "608.2c", "608.2h", "603.3b", "113.7a");
    release_note!("Jandor, Fortuned Traveler", "ce5cb618");
    supported(JANDOR);
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Now {
        There,
        Dead,
        InHand,
        NoCreature,
        Unsaddled,
        JandorGone,
    }
    for now in [
        Now::There,
        Now::Dead,
        Now::InHand,
        Now::NoCreature,
        Now::Unsaddled,
        Now::JandorGone,
    ] {
        let mut t = TestGame::new(2);
        let jandor = t.battlefield(P0, JANDOR);
        let wolf = t.battlefield(P0, "Watchwolf");
        let other = t.battlefield(P0, "Young Wolf");
        let giant = t.battlefield(P0, "Hill Giant");
        if now != Now::Unsaddled {
            t.answer_choose(P0, &[e(giant)]);
            activate_containing(&mut t, P0, wolf, "addle").unwrap();
            t.resolve_all();
            assert!(tapped(&t, giant));
        }
        // The other Wolf is a Mount, but isn't saddled.
        attack_with(&mut t, &[(wolf, P1.into()), (other, P1.into())]);
        assert_eq!(waiting(&t, jandor), usize::from(now != Now::Unsaddled));
        match now {
            Now::There | Now::Unsaddled => {}
            Now::Dead => destroy(&mut t, wolf),
            Now::InHand => {
                move_to(&mut t, wolf, Zone::Hand(P0));
            }
            Now::NoCreature => crate::r_s26_common::modify_until_eot(
                &mut t,
                wolf,
                vec![Modification::RemoveTypes(vec![CardType::Creature])],
            ),
            Now::JandorGone => destroy(&mut t, jandor),
        }
        let hand = t.hand_size(P0);
        t.resolve_all();
        let done = usize::from(now != Now::Unsaddled);
        assert_eq!(t.hand_size(P0), hand + done, "{now:?}");
        assert_eq!(tokens_with_subtype(&t, P0, "Food").len(), done, "{now:?}");
        if matches!(now, Now::There | Now::JandorGone) {
            assert_eq!(t.pt(wolf), (5, 5), "{now:?}");
        }
        assert_eq!(t.pt(other), (1, 1));
    }
}

const LORD: &str = "Tresserhorn's Lord, Returned";

#[test]
fn tresserhorns_lord_counts_himself_however_he_is_sacrificed() {
    cr!("701.21a", "603.10a", "603.2c", "118.12", "119.4");
    release_note!("Tresserhorn's Lord, Returned", "417680bc");
    supported(LORD);
    // (Others P0 controls, life, which are sacrificed: 0 is the Lord; `None`: declines.)
    for (others, life, chosen) in [
        (3usize, 20, None),
        (3, 20, Some([1usize, 2, 3])),
        (3, 20, Some([0, 1, 2])),
        (2, 20, Some([0, 1, 2])),
        // Not enough creatures, or life.
        (1, 20, None),
        (3, 2, None),
    ] {
        let case = format!("{others} {life} {chosen:?}");
        let mut t = TestGame::new(2);
        t.g.players[P0.0 as usize].life = life;
        let bears: Vec<ObjectId> = (0..others)
            .map(|_| t.battlefield(P0, "Grizzly Bears"))
            .collect();
        t.answer_targets(P0, &[P1.into()]);
        let lord = enter(&mut t, P0, LORD);
        assert_eq!(waiting(&t, lord), 1);
        let all: Vec<ObjectId> = [vec![lord], bears].concat();
        let from = t.asked().len();
        t.answer_yes(P0, chosen.is_some());
        if let Some(c) = chosen {
            t.answer_choose(P0, &c.map(|i| e(all[i])));
        }
        let (hand, theirs) = (t.hand_size(P0), t.hand_size(P1));
        t.resolve();
        let can = others >= 2 && life >= 3;
        assert_eq!(!yes_no(&t, P0, from).is_empty(), can, "{case}");
        let gone: Vec<usize> = match chosen {
            Some(c) => c.to_vec(),
            None => vec![0],
        };
        for (i, id) in all.iter().enumerate() {
            assert_eq!(!t.on_battlefield(*id), gone.contains(&i), "{case} {i}");
        }
        assert_eq!(waiting(&t, lord), gone.len(), "{case}");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + gone.len(), "{case}");
        let paid = chosen.is_some();
        assert_eq!(t.hand_size(P1), theirs + if paid { 3 } else { 0 }, "{case}");
        assert_eq!(t.life(P0), life - if paid { 3 } else { 0 }, "{case}");
    }
    // As a cost, or as another spell's effect, alone or with another creature; the
    // opponent's sacrifices don't count.
    for (how, n) in [("altar", 1), ("Innocent Blood", 1), ("Barter in Blood", 2)] {
        let mut t = TestGame::new(2);
        let lord = t.battlefield(P0, LORD);
        let altar = t.battlefield(P0, "Ashnod's Altar");
        if n == 2 {
            t.battlefield(P0, "Grizzly Bears");
        }
        for _ in 0..2 {
            t.battlefield(P1, "Hill Giant");
        }
        let hand = t.hand_size(P0);
        if how == "altar" {
            t.answer_choose(P0, &[e(lord)]);
            activate_containing(&mut t, P0, altar, "Add").unwrap();
        } else {
            t.set_step(P1, Step::PrecombatMain);
            cast_rich(&mut t, P1, how, &[]);
            t.resolve();
        }
        t.settle();
        assert!(!t.on_battlefield(lord));
        assert_eq!(waiting(&t, lord), n, "{how}");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + n);
    }
    // P1 controls him: P1 draws. If he dies otherwise, nobody does.
    for sacrificed in [true, false] {
        let mut t = TestGame::new(2);
        let lord = t.battlefield(P0, LORD);
        give_control(&mut t, lord, P1);
        let hands = (t.hand_size(P0), t.hand_size(P1));
        if sacrificed {
            cast_rich(&mut t, P0, "Diabolic Edict", &[P1.into()]);
        } else {
            add(&mut t, lord, "-1/-1", 4);
            t.settle();
        }
        t.resolve_all();
        assert_eq!(t.zone(lord), Zone::Graveyard(P0));
        let n = usize::from(sacrificed);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (hands.0, hands.1 + n));
    }
}

// --- Mogis, God of Slaughter ------------------------------------------------------------------------------------

const MOGIS: &str = "Mogis, God of Slaughter";

#[test]
fn mogis_enters_as_a_creature_if_his_own_symbols_make_up_the_devotion() {
    cr!("700.5", "603.6a", "613.1d", "611.3c");
    release_note!("Mogis, God of Slaughter", "336c7390");
    supported(MOGIS);
    // (P0's permanents, P1's, is he a creature as he enters.)
    for (mine, theirs, creature) in [
        // 4 + 2, 4 + 1 + 2.
        (vec!["Phyrexian Obliterator"], vec![], false),
        (
            vec!["Phyrexian Obliterator", "Rakdos Cackler"],
            vec![],
            true,
        ),
        (vec!["Phyrexian Obliterator"], vec!["Rakdos Cackler"], false),
        (
            vec!["Phyrexian Obliterator", "Ball Lightning"],
            vec![],
            true,
        ),
        (vec!["Ball Lightning", "Ball Lightning"], vec![], true),
        (vec![], vec![], false),
    ] {
        let mut t = TestGame::new(2);
        for n in &mine {
            t.battlefield(P0, n);
        }
        for n in &theirs {
            t.battlefield(P1, n);
        }
        let warden = t.battlefield(P1, "Soul Warden");
        let mogis = enter(&mut t, P0, MOGIS);
        assert_eq!(
            t.obj_now(mogis).is(CardType::Creature),
            creature,
            "{mine:?}"
        );
        assert_eq!(waiting(&t, warden), usize::from(creature), "{mine:?}");
        // Becoming a creature later isn't entering.
        t.resolve_all();
        if !creature {
            for _ in 0..2 {
                t.battlefield(P0, "Phyrexian Obliterator");
            }
            t.g.recompute();
            t.settle();
            assert!(t.obj_now(mogis).is(CardType::Creature));
            assert_eq!(waiting(&t, warden), 0);
        }
    }
    // What enters with him counts.
    for (with, n) in [
        (vec!["Phyrexian Obliterator"], 1),
        (vec!["Phyrexian Obliterator", "Rakdos Cackler"], 3),
    ] {
        let mut t = TestGame::new(2);
        let warden = t.battlefield(P1, "Soul Warden");
        t.graveyard(P0, MOGIS);
        for c in &with {
            t.graveyard(P0, c);
        }
        cast_rich(&mut t, P0, "Rise of the Dark Realms", &[]);
        t.resolve();
        t.settle();
        assert_eq!(waiting(&t, warden), n, "{with:?}");
    }
}

#[test]
fn mogis_works_as_an_enchantment() {
    cr!("113.6", "603.2b", "118.12a", "113.7a");
    release_note!("Mogis, God of Slaughter", "6d849b2a");
    for creature in [false, true] {
        for gone in [false, true] {
            let mut t = TestGame::new(3);
            let mogis = t.battlefield(P0, MOGIS);
            if creature {
                for _ in 0..2 {
                    t.battlefield(P0, "Phyrexian Obliterator");
                }
            }
            t.g.recompute();
            assert_eq!(t.obj_now(mogis).is(CardType::Creature), creature);
            // Indestructible either way.
            destroy(&mut t, mogis);
            assert!(t.on_battlefield(mogis));
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.advance_to(P1, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(&t, mogis), 1);
            if gone {
                move_to(&mut t, mogis, Zone::Exile);
            }
            // P1 has a creature to sacrifice, P2 hasn't.
            t.answer_yes(P1, true);
            t.answer_choose(P1, &[e(bears)]);
            t.resolve_all();
            assert!(!t.on_battlefield(bears));
            assert_eq!(t.life(P1), 20);
            t.advance_to(P2, Step::Upkeep);
            t.settle();
            t.resolve_all();
            assert_eq!(t.life(P2), if gone { 20 } else { 18 });
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(&t, mogis), 0);
            assert_eq!(t.life(P0), 20);
            if !gone {
                // P1 declines this time.
                t.battlefield(P1, "Grizzly Bears");
                t.advance_to(P1, Step::Upkeep);
                t.answer_yes(P1, false);
                t.resolve_all();
                assert_eq!(t.life(P1), 18);
            }
        }
    }
}

// --- Homer, Olag and Miau ---------------------------------------------------------------------------------------------

const HOMER: &str = "Homer, the Hermit";

#[test]
fn homers_count_is_made_once_as_his_ability_resolves() {
    cr!("608.2h", "702.73a", "115.6", "701.17a", "608.2c");
    release_note!("Homer, the Hermit", "8529a5a8");
    supported(HOMER);
    #[derive(Clone, Copy, Debug)]
    enum Then {
        Nothing,
        OneLess,
        OneMore,
        HomerGone,
    }
    for (then, x) in [
        (Then::Nothing, 8),
        (Then::OneLess, 6),
        (Then::OneMore, 10),
        (Then::HomerGone, 6),
    ] {
        for targets in [vec![], vec![P1], vec![P0, P1, P2]] {
            let mut t = TestGame::new(3);
            let homer = t.battlefield(P0, HOMER);
            let nautilus = t.battlefield(P0, "Hermitic Nautilus");
            t.battlefield(P0, "Purple Pentapus");
            // Of all five types, and one creature.
            t.battlefield(P0, "Woodland Changeling");
            // P1's, and a creature of other types.
            t.battlefield(P1, "Sinister Starfish");
            t.battlefield(P0, "Grizzly Bears");
            for p in [P0, P1, P2] {
                for _ in 0..12 {
                    t.library_top(p, "Wastes");
                }
            }
            let who: Vec<Entity> = targets.iter().map(|p| (*p).into()).collect();
            t.answer_targets(P0, &who);
            enter(&mut t, P0, "Forest");
            assert_eq!(waiting(&t, homer), 1, "{targets:?}");
            assert_eq!(targets_of(&t, abilities_from(&t, homer)[0]), who);
            match then {
                Then::Nothing => {}
                Then::OneLess => {
                    move_to(&mut t, nautilus, Zone::Exile);
                }
                Then::OneMore => {
                    t.battlefield(P0, "Spiny Starfish");
                }
                Then::HomerGone => {
                    move_to(&mut t, homer, Zone::Exile);
                }
            }
            let size = |t: &TestGame, p: PlayerId| t.library_size(p);
            let before = [P0, P1, P2].map(|p| size(&t, p));
            t.resolve();
            for (i, p) in [P0, P1, P2].into_iter().enumerate() {
                let n = if targets.contains(&p) { x } else { 0 };
                assert_eq!(before[i] - size(&t, p), n, "{then:?} {targets:?} {p}");
            }
        }
    }
}

#[test]
fn olag_and_miau_count_each_tapped_creature_once() {
    cr!("608.2h", "702.73a", "603.2b");
    release_note!("Olag and Miau, New Friends", "a7931356");
    const OLAG: &str = "Olag and Miau, New Friends";
    supported(OLAG);
    // (Those tapped, the life lost.)
    for (names, n) in [
        (vec![], 0),
        (vec![OLAG], 1),
        (vec!["Black Cat"], 1),
        (vec!["Woodland Changeling"], 1),
        (vec![OLAG, "Black Cat", "Woodland Changeling"], 3),
        (vec!["Savannah Lions", "Walking Corpse", "Grizzly Bears"], 2),
    ] {
        let mut t = TestGame::new(3);
        let all: Vec<ObjectId> = [
            OLAG,
            "Black Cat",
            "Woodland Changeling",
            "Savannah Lions",
            "Walking Corpse",
            "Grizzly Bears",
        ]
        .iter()
        .map(|c| t.battlefield(P0, c))
        .collect();
        let theirs = t.battlefield(P1, "Black Cat");
        t.g.objects[theirs.0 as usize].tapped = true;
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(waiting(&t, all[0]), 1);
        // What's tapped as the ability resolves.
        for id in &all {
            if names.contains(&t.obj_now(*id).chars.name.as_str()) {
                t.g.objects[id.0 as usize].tapped = true;
            }
        }
        t.resolve();
        assert_eq!(
            (t.life(P0), t.life(P1), t.life(P2)),
            (20, 20 - n, 20 - n),
            "{names:?}"
        );
    }
    // A creature that is both makes each of the first two abilities trigger; Olag and Miau
    // themselves neither.
    let mut t = TestGame::new(2);
    let olag = enter(&mut t, P0, OLAG);
    assert_eq!(waiting(&t, olag), 0);
    t.answer_targets(P0, &[e(olag)]);
    t.answer_targets(P0, &[e(olag)]);
    enter(&mut t, P0, "Black Cat");
    assert_eq!(waiting(&t, olag), 2);
    t.resolve_all();
    assert_eq!(plus1(&t, olag), 2);
}

// --- Joven and Chandler -----------------------------------------------------------------------------------------------

#[test]
fn joven_and_chandler_count_the_mana_value_the_artifact_had_on_the_battlefield() {
    cr!("608.2h", "603.10a", "202.3", "707.2", "731.2a", "708.2a", "111.7");
    release_note!("Joven and Chandler", "a1524012");
    const PAIR: &str = "Joven and Chandler";
    supported(PAIR);
    // (Not the playtest card with the same name.)
    assert!(abilities_say(PAIR, "from the battlefield"));
    let dies = |t: &mut TestGame, pair: ObjectId, id: ObjectId, n: u32, case: &str| {
        let before = plus1(t, pair);
        destroy(t, id);
        assert!(!t.on_battlefield(id), "{case}");
        assert_eq!(waiting(t, pair), 1, "{case}");
        // The card doesn't stay where it went.
        let now = t.g.current(id);
        if t.g.obj(now).zone == Zone::Graveyard(P0) || t.g.obj(now).zone == Zone::Graveyard(P1) {
            move_to(t, now, Zone::Exile);
        }
        t.resolve_all();
        assert_eq!(plus1(t, pair) - before, n, "{case}");
    };
    let mut t = TestGame::new(2);
    let pair = t.battlefield(P0, PAIR);
    for (p, name, n) in [
        (P0, "Sol Ring", 1),
        (P1, "Juggernaut", 4),
        (P1, "Ornithopter", 0),
    ] {
        let id = t.battlefield(p, name);
        dies(&mut t, pair, id, n, name);
    }
    // Tokens too.
    for (name, n) in [("Juggernaut", 4), ("Ornithopter", 0)] {
        let id = t.battlefield(P0, name);
        cast_rich(&mut t, P0, "Cackling Counterpart", &[e(id)]);
        t.resolve_all();
        let token = tokens(&t, P0)[0];
        dies(&mut t, pair, token, n, "token");
    }
    // X was 2 as it was cast.
    let walker = t.hand(P0, "Hangarback Walker");
    only_mana(&mut t, P0, "CCCC");
    t.cast(P0, walker).x(2).go();
    t.resolve_all();
    dies(&mut t, pair, walker, 0, "Hangarback Walker");
    // A copy has the copied mana cost (the card's own is {3}{U/P}).
    let ring = t.battlefield(P1, "Sol Ring");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(ring)]);
    let copy = enter(&mut t, P0, "Phyrexian Metamorph");
    assert_eq!(t.obj_now(copy).chars.name, "Sol Ring");
    dies(&mut t, pair, copy, 1, "Phyrexian Metamorph");
    // A creature that has become an artifact.
    let giant = t.battlefield(P1, "Hill Giant");
    let coating = t.battlefield(P0, "Liquimetal Coating");
    t.answer_targets(P0, &[e(giant)]);
    activate_containing(&mut t, P0, coating, "artifact").unwrap();
    t.resolve_all();
    dies(&mut t, pair, giant, 4, "Hill Giant");
    // Juggernaut with Gemrazer under it: one artifact, with Juggernaut's mana value. With
    // Gemrazer on top it's no artifact.
    for top in [false, true] {
        let juggernaut = t.battlefield(P0, "Juggernaut");
        let gem = t.hand(P0, "Gemrazer");
        rich(&mut t, P0);
        t.cast(P0, gem)
            .method(CastMethod::Keyword(KeywordKind::Mutate))
            .target(e(juggernaut))
            .go();
        t.answer(
            P0,
            DecisionKind::Option,
            Answer::Index(if top { 0 } else { 1 }),
        );
        t.resolve();
        t.clear_answers();
        t.resolve_all();
        if top {
            destroy(&mut t, juggernaut);
            assert!(t.in_graveyard(P0, "Juggernaut") && t.in_graveyard(P0, "Gemrazer"));
            assert_eq!(waiting(&t, pair), 0);
        } else {
            dies(&mut t, pair, juggernaut, 4, "Gemrazer under Juggernaut");
        }
    }
    // Face down it's no artifact; nor is an artifact card from elsewhere.
    let m = crate::r_s11_common::manifest_card(&mut t, P1, "Juggernaut");
    destroy(&mut t, m);
    assert_eq!(waiting(&t, pair), 0);
    let held = t.hand(P1, "Juggernaut");
    move_to(&mut t, held, Zone::Graveyard(P1));
    assert_eq!(waiting(&t, pair), 0);
    // Several at once, and Joven and Chandler with them.
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let pair = t.battlefield(P0, PAIR);
        if !gone {
            add(&mut t, pair, "indestructible", 1);
        }
        for name in ["Juggernaut", "Ornithopter", "Solemn Simulacrum"] {
            t.battlefield(P1, name);
        }
        cast_rich(&mut t, P0, "Day of Judgment", &[]);
        t.resolve();
        t.settle();
        assert_eq!(waiting(&t, pair), 3);
        t.resolve_all();
        assert_eq!(t.on_battlefield(pair), !gone);
        if !gone {
            assert_eq!(plus1(&t, pair), 8);
        }
    }
}

/// Whether an ability of the card `name` has the words `words`.
fn abilities_say(name: &str, words: &str) -> bool {
    let c = card(name);
    let mut all = c.front().chars.abilities.iter();
    all.any(|a| a.text.contains(words))
}
