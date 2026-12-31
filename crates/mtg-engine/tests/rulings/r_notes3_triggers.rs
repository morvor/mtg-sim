//! Notes on Marvel Super Heroes (item rulings-notes-3): triggered abilities. Conditions
//! looked at as a step begins, abilities that resolve before the spell that made them trigger,
//! the second card drawn in a turn, and what does and doesn't trigger an ability.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, creatures, stack_library, supported, tokens};
use crate::r_s02_common::destroy;
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{give_control, has_kw};
use crate::r_s07_common::chosen_modes;
use crate::r_s25_common::{abilities_from, cast_new};
use mtg_engine::ability::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::{Keyword, KeywordKind};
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

// --- As combat begins -------------------------------------------------------------------------

/// The cards with "At the beginning of combat on your turn, if you've cast a noncreature spell
/// this turn, ...".
const AT_COMBAT: [&str; 8] = [
    "Council of Reeds",
    "Franklin Richards, Ascendant",
    "H.E.R.B.I.E., Lovable Robot",
    "Human Torch",
    "Invisible Woman",
    "Lockjaw, Slobbering Teleporter",
    "Mister Fantastic",
    "The Thing",
];

#[test]
fn a_noncreature_spell_has_to_be_cast_before_combat_begins() {
    cr!("603.4", "603.2b", "601.2i");
    release_note!("Council of Reeds", "2fb9f358");
    release_note!("Franklin Richards, Ascendant", "990bcce4");
    release_note!("H.E.R.B.I.E., Lovable Robot", "58196e31");
    release_note!("Human Torch", "153b9c7f");
    release_note!("Invisible Woman", "5fdcba48");
    release_note!("Lockjaw, Slobbering Teleporter", "c1c33b19");
    release_note!("Mister Fantastic", "5fb9a5bb");
    release_note!("The Thing", "6490fbb8");
    for name in AT_COMBAT {
        supported(name);
        for (case, triggers) in [
            ("nothing", 0),
            ("a creature spell", 0),
            ("a noncreature spell", 1),
            ("one that was countered", 1),
            ("one cast before the creature came", 1),
            ("an opponent's", 0),
            ("one cast last turn", 0),
        ] {
            let mut t = TestGame::new(2);
            let late = case == "one cast before the creature came";
            let mut id = (!late).then(|| t.battlefield(P0, name));
            match case {
                "nothing" => {}
                "a creature spell" => {
                    cast_rich(&mut t, P0, "Ornithopter", &[]);
                }
                "an opponent's" => {
                    cast_rich(&mut t, P1, "Opt", &[]);
                }
                "one cast last turn" => {
                    t.set_step(P1, Step::End);
                    cast_rich(&mut t, P0, "Opt", &[]);
                    t.resolve_all();
                    t.advance_to(P0, Step::PrecombatMain);
                }
                _ => {
                    let opt = cast_rich(&mut t, P0, "Opt", &[]);
                    if case == "one that was countered" {
                        countered(&mut t, opt);
                    }
                }
            }
            t.resolve_all();
            let id = *id.get_or_insert_with(|| t.battlefield(P0, name));
            stack_library(&mut t, P0, &["Llanowar Elves", "Forest"]);
            t.advance_to(P0, Step::BeginningOfCombat);
            t.settle();
            assert_eq!(waiting(&t, id), triggers, "{name}: {case}");
            if triggers == 0 {
                // It's too late once the step has begun.
                cast_rich(&mut t, P0, "Angel's Mercy", &[]);
                t.settle();
                assert_eq!(waiting(&t, id), 0, "{name}: {case}");
                t.resolve_all();
                assert_eq!(waiting(&t, id), 0, "{name}: {case}");
                t.advance_to(P0, Step::DeclareAttackers);
                t.settle();
                assert_eq!(waiting(&t, id), 0, "{name}: {case}");
                continue;
            }
            let hand = t.hand_size(P0);
            match name {
                "Franklin Richards, Ascendant" => {
                    t.answer_yes(P0, true);
                }
                "H.E.R.B.I.E., Lovable Robot" => {
                    let top = *t.g.player(P0).library.last().unwrap();
                    t.answer(P0, DecisionKind::Surveil, Answer::Entities(vec![e(top)]));
                }
                _ => {}
            }
            let from = t.asked().len();
            t.resolve();
            match name {
                "Council of Reeds" => assert_eq!(tokens(&t, P0).len(), 1),
                "Franklin Richards, Ascendant" => {
                    assert_eq!(t.stack_len(), 1);
                    t.resolve();
                    assert_eq!(t.named_on_battlefield("Llanowar Elves").len(), 1);
                }
                "H.E.R.B.I.E., Lovable Robot" => {
                    let looked: Vec<usize> = (t.asked()[from..].iter())
                        .filter_map(|(_, d)| match d {
                            Decision::Surveil { cards, .. } => Some(cards.len()),
                            _ => None,
                        })
                        .collect();
                    assert_eq!(looked, vec![1]);
                }
                "Human Torch" => {
                    for kw in [
                        KeywordKind::Flying,
                        KeywordKind::DoubleStrike,
                        KeywordKind::Haste,
                    ] {
                        assert!(has_kw(&t, id, kw));
                    }
                }
                "Invisible Woman" => {
                    let wall = tokens(&t, P0);
                    assert_eq!(wall.len(), 1);
                    assert_eq!(t.pt(wall[0]), (0, 3));
                }
                "Lockjaw, Slobbering Teleporter" => assert_eq!(plus1(&t, id), 1),
                "Mister Fantastic" => assert_eq!(t.hand_size(P0), hand + 1),
                _ => assert_eq!(plus1(&t, id), 4),
            }
        }
        // Not in an opponent's turn.
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, name);
        t.set_step(P1, Step::PrecombatMain);
        cast_rich(&mut t, P0, "Opt", &[]);
        t.resolve_all();
        t.advance_to(P1, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(waiting(&t, id), 0, "{name}");
    }
}

// --- Resolving first ---------------------------------------------------------------------------

/// What happens to the spell while the ability it triggered is on the stack.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Fate {
    Resolves,
    Countered,
    Returned,
}

const FATES: [Fate; 3] = [Fate::Resolves, Fate::Countered, Fate::Returned];

fn meets(t: &mut TestGame, spell: ObjectId, fate: Fate) {
    match fate {
        Fate::Resolves => {}
        Fate::Countered => countered(t, spell),
        Fate::Returned => {
            let owner = t.obj_now(spell).owner;
            move_to(t, spell, Zone::Hand(owner)).unwrap();
            assert!(!t.g.stack.contains(&spell));
        }
    }
}

#[test]
fn an_ability_triggered_by_a_spell_resolves_before_it_and_without_it() {
    cr!("603.3b", "405.5", "608.1");
    release_note!("Black Bolt, Inhuman King", "f276f9ff");
    release_note!("Jarvis, Earth's Mightiest Butler", "8e33be13");
    release_note!("Medusa, Inhuman Queen", "2d376e41");
    release_note!("Namor, Atlantean King", "4db5c47b");
    release_note!("T'Challa, the Black Panther", "331e9966");
    release_note!("Valeria Richards, Precocious", "cec092d3");
    release_note!("The Immortal Weapons", "39c83d85");
    release_note!("Iron Man, Tony Stark", "55d9b3a2");
    release_note!("Stature, Young Avenger", "1f2b313a");
    release_note!("The Frightful Four", "67435e41");
    // The permanent, and the spell: who casts it, and what it is (Angel's Mercy: "You gain 7
    // life.").
    let mercy = (P0, "Angel's Mercy");
    for (name, (caster, spell_name)) in [
        ("Black Bolt, Inhuman King", mercy),
        ("Black Bolt, Inhuman King", (P1, "Shock")),
        (
            "Jarvis, Earth's Mightiest Butler",
            (P0, "Colleen Wing, Street Samurai"),
        ),
        ("Medusa, Inhuman Queen", mercy),
        ("Medusa, Inhuman Queen", (P1, "Angel's Mercy")),
        ("Namor, Atlantean King", mercy),
        ("T'Challa, the Black Panther", (P0, "Juggernaut")),
        ("Valeria Richards, Precocious", mercy),
        ("The Immortal Weapons", mercy),
        ("Iron Man, Tony Stark", (P0, "Lava Spike")),
        ("Stature, Young Avenger", mercy),
        ("The Frightful Four", (P1, "Angel's Mercy")),
    ] {
        for fate in FATES {
            supported(name);
            let mut t = TestGame::new(2);
            let id = t.battlefield(P0, name);
            let ring = t.battlefield(P1, "Sol Ring");
            let targets: Vec<Entity> = match spell_name {
                "Lava Spike" => vec![P1.into()],
                "Shock" => vec![e(id)],
                _ => vec![],
            };
            // The target of the ability that has one.
            match name {
                "Black Bolt, Inhuman King" if caster == P1 => {
                    t.answer_targets(P0, &[e(ring)]);
                }
                _ => {}
            }
            if name == "The Immortal Weapons" {
                t.answer_targets(P0, &[e(id)]);
            }
            let spell = cast_rich(&mut t, caster, spell_name, &targets);
            t.settle();
            let abilities = abilities_from(&t, id);
            assert_eq!(abilities.len(), 1, "{name}");
            assert_eq!(t.g.stack, vec![spell, abilities[0]], "{name}");
            meets(&mut t, spell, fate);
            let (hand, life, theirs) = (t.hand_size(P0), t.life(P0), t.life(P1));
            t.resolve();
            // The ability has resolved, and the spell hasn't.
            assert_eq!(t.stack_len(), usize::from(fate == Fate::Resolves), "{name}");
            assert_eq!(t.life(P0), life, "{name}");
            let what = format!("{name} {fate:?}");
            match name {
                "Black Bolt, Inhuman King" if caster == P1 => {
                    assert!(!t.on_battlefield(ring), "{what}");
                    assert_eq!(t.obj_now(id).damage, 0, "{what}");
                }
                "Black Bolt, Inhuman King" => assert_eq!(t.pt(id), (5, 5), "{what}"),
                "Jarvis, Earth's Mightiest Butler" | "Valeria Richards, Precocious" => {
                    assert_eq!(t.hand_size(P0), hand + 1, "{what}")
                }
                "Medusa, Inhuman Queen" => assert_eq!(plus1(&t, id), 1, "{what}"),
                "T'Challa, the Black Panther" => assert_eq!(plus1(&t, id), 2, "{what}"),
                "Namor, Atlantean King" => {
                    let fish = tokens(&t, P0);
                    assert_eq!(fish.len(), 1, "{what}");
                    assert_eq!(t.pt(fish[0]), (1, 1));
                }
                "Iron Man, Tony Stark" => {
                    let robots = tokens(&t, P0);
                    assert_eq!(robots.len(), 1, "{what}");
                    assert_eq!(t.pt(robots[0]), (2, 1));
                }
                "The Immortal Weapons" => {
                    assert_eq!(t.pt(id), (6, 4), "{what}");
                    assert!(has_kw(&t, id, KeywordKind::Menace), "{what}");
                }
                "Stature, Young Avenger" => assert_eq!(t.pt(id), (4, 4), "{what}"),
                _ => assert_eq!(t.life(P1), theirs - 4, "{what}"),
            }
            // The spell then does what it does, if it's still there.
            let before = (t.life(P0), t.life(P1), t.obj_now(id).damage);
            t.resolve_all();
            let after = (t.life(P0), t.life(P1), t.obj_now(id).damage);
            let done = fate == Fate::Resolves;
            match spell_name {
                "Angel's Mercy" | "Lava Spike" | "Shock" => {
                    assert_eq!(before != after, done, "{what}")
                }
                _ => assert_eq!(
                    !t.named_on_battlefield(spell_name).is_empty(),
                    done,
                    "{what}"
                ),
            }
        }
    }
}

#[test]
fn crystal_looks_at_the_colors_of_the_spell_even_once_it_is_gone() {
    cr!("608.2h", "603.3b", "105.2");
    release_note!("Crystal, Inhuman Princess", "12869373");
    const CRYSTAL: &str = "Crystal, Inhuman Princess";
    supported(CRYSTAL);
    // Thoughtlace: "Target spell or permanent becomes blue."
    supported("Thoughtlace");
    for fate in FATES {
        for (spell, laced, x) in [
            ("Lightning Helix", false, 2),
            ("Lightning Helix", true, 1),
            ("Angel's Mercy", false, 1),
            ("Sol Ring", false, 0),
            ("Sol Ring", true, 1),
        ] {
            let mut t = TestGame::new(3);
            let crystal = t.battlefield(P0, CRYSTAL);
            let targets: &[Entity] = if spell == "Lightning Helix" {
                &[P0.into()]
            } else {
                &[]
            };
            let id = cast_rich(&mut t, P0, spell, targets);
            t.settle();
            assert_eq!(t.g.stack, vec![id, abilities_from(&t, crystal)[0]]);
            if laced {
                // P1's, so that it triggers nothing.
                cast_rich(&mut t, P1, "Thoughtlace", &[e(id)]);
                t.resolve();
                assert_eq!(t.obj(id).chars.colors.count(), 1);
            }
            meets(&mut t, id, fate);
            t.resolve();
            assert_eq!(
                (t.life(P0), t.life(P1), t.life(P2)),
                (20, 20 - x, 20 - x),
                "{spell} {laced} {fate:?}"
            );
            assert_eq!(t.stack_len(), usize::from(fate == Fate::Resolves));
        }
    }
}

#[test]
fn the_fantasticars_abilities_resolve_before_the_spell_and_without_it() {
    cr!("603.3b", "608.1", "603.2");
    release_note!("The Fantasticar", "13e866fc");
    const CAR: &str = "The Fantasticar";
    supported(CAR);
    for fate in FATES {
        let mut t = TestGame::new(2);
        let car = t.battlefield(P0, CAR);
        for n in 1..=4 {
            assert!(!t.obj_now(car).is(CardType::Creature) || n > 1);
            let spell = cast_rich(&mut t, P0, "Angel's Mercy", &[]);
            t.settle();
            // The fourth triggers both.
            let count = if n == 4 { 2 } else { 1 };
            assert_eq!(waiting(&t, car), count, "spell {n}");
            meets(&mut t, spell, fate);
            let life = t.life(P0);
            for _ in 0..count {
                t.answer_yes(P0, true);
                t.resolve();
            }
            assert_eq!(t.stack_len(), usize::from(fate == Fate::Resolves));
            assert_eq!(t.life(P0), life);
            if n < 4 {
                assert!(t.obj_now(car).is(CardType::Creature), "spell {n} {fate:?}");
            } else {
                assert_eq!(t.zone(car), Zone::Graveyard(P0));
                let made = tokens(&t, P0);
                assert_eq!(made.len(), 4, "{fate:?}");
                assert!(made.iter().all(|c| t.pt(*c) == (4, 4)
                    && has_kw(&t, *c, KeywordKind::Flying)
                    && has_kw(&t, *c, KeywordKind::Haste)));
            }
            t.resolve_all();
        }
        // Not the fifth.
        cast_rich(&mut t, P0, "Angel's Mercy", &[]);
        t.settle();
        assert_eq!(waiting(&t, car), 0);
    }
}

// --- The second card of the turn --------------------------------------------------------------

#[test]
fn only_the_second_draw_has_to_be_seen() {
    cr!("603.2", "121.2");
    release_note!("Black Widow, Agile Avenger", "24b83161");
    release_note!("Red Ghost, Intangible Genius", "156d8e83");
    release_note!("M.O.D.O.K., Evil Intellect", "2ebe6910");
    release_note!("Blue Marvel, Adam Brashear", "f58cdcbb");
    release_note!("Graviton, Fundamental Force", "1cdf9225");
    for name in [
        "Black Widow, Agile Avenger",
        "Red Ghost, Intangible Genius",
        "M.O.D.O.K., Evil Intellect",
        "Blue Marvel, Adam Brashear",
        "Graviton, Fundamental Force",
    ] {
        supported(name);
        // Whose draws count: Black Widow watches the opponents'.
        let widow = name.starts_with("Black Widow");
        let (who, not) = if widow { (P1, P0) } else { (P0, P1) };
        // Before the second draw it wasn't there, or an opponent controlled it.
        for theirs in [false, true] {
            let mut t = TestGame::new(2);
            let mut id = theirs.then(|| t.battlefield(P1, name));
            let bears = t.battlefield(P1, "Grizzly Bears");
            draw(&mut t, who, 1);
            assert_eq!(t.stack_len(), 0, "{name}");
            let id = *id.get_or_insert_with(|| t.battlefield(P0, name));
            if theirs {
                give_control(&mut t, id, P0);
            }
            if name.starts_with("Graviton") {
                t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
                t.answer_targets(P0, &[e(bears)]);
            }
            draw(&mut t, who, 1);
            assert_eq!(waiting(&t, id), 1, "{name}");
            let hand = t.hand_size(P0);
            t.resolve();
            match name {
                "Black Widow, Agile Avenger" => {
                    assert_eq!((plus1(&t, id), t.hand_size(P0)), (1, hand + 1))
                }
                "Red Ghost, Intangible Genius" => {
                    let ape = tokens(&t, P0);
                    assert_eq!(ape.len(), 1);
                    assert_eq!(t.pt(ape[0]), (3, 3));
                    assert!(has_kw(&t, ape[0], KeywordKind::Haste));
                }
                "M.O.D.O.K., Evil Intellect" => assert!(!t.on_battlefield(bears)),
                "Blue Marvel, Adam Brashear" => assert_eq!(plus1(&t, id), 1),
                _ => assert!(tapped(&t, bears)),
            }
            // Not the third.
            assert_eq!(waiting(&t, id), 0, "{name}");
            draw(&mut t, who, 1);
            assert_eq!(waiting(&t, id), 0, "{name}");
        }
        // It came after the second draw: the third isn't the second. The other player's draws
        // don't count.
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Grizzly Bears");
        draw(&mut t, who, 2);
        let id = t.battlefield(P0, name);
        draw(&mut t, who, 1);
        draw(&mut t, not, 2);
        assert_eq!(waiting(&t, id), 0, "{name}");
    }
}

// --- What triggers and what doesn't -------------------------------------------------------------

/// P0's Negative Zone Portal has exiled these cards from P1's graveyard.
fn portal(t: &mut TestGame, cards: &[&str]) -> ObjectId {
    let id = t.battlefield(P0, PORTAL);
    for c in cards {
        banish(t, id, c);
    }
    id
}

fn banish(t: &mut TestGame, portal: ObjectId, name: &str) -> ObjectId {
    let card = t.graveyard(P1, name);
    rich(t, P0);
    t.activate(P0, portal, 0, &[e(card)]).unwrap();
    let hand = t.hand_size(P0);
    t.resolve();
    assert_eq!(t.zone(card), Zone::Exile);
    // "If it's a creature card, draw a card."
    let creature = (mtg_engine::card::card(name).front().chars)
        .card_types
        .contains(CardType::Creature);
    assert_eq!(t.hand_size(P0), hand + usize::from(creature));
    t.g.untap(portal);
    card
}

const PORTAL: &str = "Negative Zone Portal";

#[test]
fn the_negative_zone_portal_counts_as_the_upkeep_begins() {
    cr!("603.4", "603.2b", "607.2a");
    release_note!("Negative Zone Portal", "67421160");
    supported(PORTAL);
    const BEARS: &str = "Grizzly Bears";
    for (cards, triggers) in [
        (vec![BEARS; 3], 0),
        (vec![BEARS, BEARS, BEARS, "Shock", "Forest"], 0),
        (vec![BEARS; 4], 1),
        (vec![BEARS, BEARS, "Ornithopter", "Dryad Arbor", "Shock"], 1),
    ] {
        let mut t = TestGame::new(2);
        let id = portal(&mut t, &cards);
        // What another Portal exiled doesn't count.
        portal(&mut t, &[BEARS, BEARS]);
        t.set_step(P1, Step::End);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(waiting(&t, id), triggers, "{cards:?}");
        if triggers == 0 {
            // A fourth creature card, exiled during the upkeep, comes too late.
            banish(&mut t, id, BEARS);
            banish(&mut t, id, BEARS);
            t.settle();
            assert_eq!(waiting(&t, id), 0);
            t.advance_to(P0, Step::Draw);
            assert_eq!(t.hand_size(P1), 0);
            assert!(t.on_battlefield(id));
            // Next turn it does trigger.
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(waiting(&t, id), 1);
        } else {
            crate::r_p114_common::load_coins(&mut t, &[false]);
            let hand = t.hand_size(P1);
            t.resolve();
            assert_eq!(t.zone(id), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P1), hand + 1);
        }
    }
}

#[test]
fn namors_attack_compares_life_only_as_he_attacks() {
    cr!("603.2", "508.3a");
    release_note!("Namor, Atlantean King", "34edc750");
    const NAMOR: &str = "Namor, Atlantean King";
    supported(NAMOR);
    // P0's life as Namor attacks P1 (at 20), and P0's and P1's in response.
    for (mine, then, triggers) in [
        (19, (19, 20), 1),
        (19, (40, 20), 1),
        (19, (19, 1), 1),
        (20, (1, 20), 0),
        (21, (1, 40), 0),
    ] {
        let mut t = TestGame::new(3);
        let namor = t.battlefield(P0, NAMOR);
        let with = t.battlefield(P0, "Grizzly Bears");
        let elsewhere = t.battlefield(P0, "Hill Giant");
        let home = t.battlefield(P0, "Craw Wurm");
        t.g.players[P0.idx()].life = mine;
        attack_with(
            &mut t,
            &[
                (namor, P1.into()),
                (with, P1.into()),
                (elsewhere, P2.into()),
            ],
        );
        assert_eq!(waiting(&t, namor), triggers, "{mine}");
        t.g.players[P0.idx()].life = then.0;
        t.g.players[P1.idx()].life = then.1;
        t.settle();
        assert_eq!(waiting(&t, namor), triggers, "{mine}");
        t.resolve_all();
        let up = 2 * triggers as i32;
        assert_eq!(t.pt(with), (2 + up, 2), "{mine} {then:?}");
        assert_eq!(t.pt(namor).0, 2);
        assert_eq!(t.pt(elsewhere).0, 3);
        assert_eq!(t.pt(home).0, 6);
    }
}

#[test]
fn shang_chis_tenth_counter_comes_as_the_number_reaches_ten() {
    cr!("603.2", "122.7");
    release_note!("Shang-Chi and the Ten Rings", "4c08e28e");
    const SHANG: &str = "Shang-Chi and the Ten Rings";
    supported(SHANG);
    // How many he has, how many are put on him at once, and whether his last ability triggers.
    for (had, put, triggers) in [
        (0, 9, 0),
        (8, 1, 0),
        (9, 1, 1),
        (0, 10, 1),
        (7, 6, 1),
        (9, 5, 1),
        (10, 1, 0),
        (12, 10, 0),
    ] {
        let mut t = TestGame::new(2);
        let shang = t.battlefield(P0, SHANG);
        t.g.objects[shang.0 as usize]
            .counters
            .insert(counters::PLUS1.into(), had);
        t.g.dirty = true;
        t.settle();
        assert_eq!(plus1(&t, shang), had);
        assert_eq!(waiting(&t, shang), 0);
        grow(&mut t, P0, shang, put);
        assert_eq!(waiting(&t, shang), triggers, "{had} and {put}");
        let (hand, life) = (t.hand_size(P0), t.life(P0));
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + 5 * triggers);
        assert_eq!(t.life(P0), life + 5 * triggers as i32);
        // The cards drawn give him counters, but no other tenth one.
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 5 * triggers);
    }
    // Below ten again, he can reach it again.
    let mut t = TestGame::new(2);
    let shang = t.battlefield(P0, SHANG);
    grow(&mut t, P0, shang, 10);
    t.resolve_all();
    assert_eq!(plus1(&t, shang), 15);
    t.g.remove_counters(e(shang), counters::PLUS1, 6);
    t.settle();
    grow(&mut t, P0, shang, 1);
    assert_eq!(waiting(&t, shang), 1);
    // Counters of another kind aren't among them.
    let mut t = TestGame::new(2);
    let shang = t.battlefield(P0, SHANG);
    grow(&mut t, P0, shang, 9);
    t.g.add_counters(e(shang), "shield", 1, None);
    t.g.flush_events();
    t.settle();
    assert_eq!(waiting(&t, shang), 0);
}

#[test]
fn loki_wants_one_creature_and_no_other_target() {
    cr!("115.9c", "603.2", "115.3");
    release_note!("Loki, God of Lies", "e14fcecc");
    release_note!("Loki, God of Lies", "743710cb");
    const LOKI: &str = "Loki, God of Lies";
    supported(LOKI);
    // Seeds of Strength: three times "target creature gets +1/+1 until end of turn". Arc
    // Lightning: "3 damage divided as you choose among one, two, or three targets." Decimate:
    // "Destroy target artifact, target creature, target enchantment, and target land."
    for (case, triggers) in [
        ("one creature three times", 1),
        ("two creatures", 0),
        ("a creature and a player", 0),
        ("only a creature", 1),
        ("only a player", 0),
        ("a creature and noncreatures", 0),
        ("the same creature as the artifact, with noncreatures", 0),
    ] {
        let mut t = TestGame::new(2);
        let loki = t.battlefield(P0, LOKI);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let jug = t.battlefield(P1, "Juggernaut");
        let (anthem, forest, ring) = (
            t.battlefield(P1, "Glorious Anthem"),
            t.battlefield(P1, "Forest"),
            t.battlefield(P1, "Sol Ring"),
        );
        rich(&mut t, P0);
        match case {
            "one creature three times" => {
                cast_rich(&mut t, P0, "Seeds of Strength", &[e(bears); 3]);
            }
            "two creatures" => {
                let targets = [e(bears), e(bears), e(giant)];
                cast_rich(&mut t, P0, "Seeds of Strength", &targets);
            }
            "a creature and noncreatures" => {
                let targets = [e(ring), e(bears), e(anthem), e(forest)];
                cast_rich(&mut t, P0, "Decimate", &targets);
            }
            "the same creature as the artifact, with noncreatures" => {
                let targets = [e(jug), e(jug), e(anthem), e(forest)];
                cast_rich(&mut t, P0, "Decimate", &targets);
            }
            _ => {
                let targets: &[Entity] = match case {
                    "a creature and a player" => &[e(bears), P1.into()],
                    "only a creature" => &[e(bears)],
                    _ => &[P1.into()],
                };
                let split: Vec<i64> = if targets.len() == 2 {
                    vec![1, 2]
                } else {
                    vec![3]
                };
                supported("Arc Lightning");
                let card = t.hand(P0, "Arc Lightning");
                t.answer(P0, DecisionKind::Divide, Answer::Numbers(split));
                t.cast(P0, card).targets(targets).go();
            }
        }
        t.settle();
        assert_eq!(waiting(&t, loki), triggers, "{case}");
        t.resolve();
        assert_eq!(t.obj_now(bears).controller == P0, triggers == 1, "{case}");
    }
}

#[test]
fn hawkeye_sees_the_creature_he_dies_with() {
    cr!("603.10a", "704.3");
    release_note!("Hawkeye, Avenging Archer", "0d45ee85");
    const HAWKEYE: &str = "Hawkeye, Avenging Archer";
    supported(HAWKEYE);
    // Hawkeye (3/4) and P1's creature deal each other damage in combat; whether he dies.
    for (name, he_dies) in [
        ("Hill Giant", false),
        ("Craw Wurm", true),
        ("Trained Armodon", false),
        ("Ball Lightning", true),
    ] {
        let mut t = TestGame::new(2);
        let hawkeye = t.battlefield(P0, HAWKEYE);
        let other = t.battlefield(P1, name);
        attack_with(&mut t, &[(hawkeye, P1.into())]);
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(vec![(other, hawkeye)]),
        );
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        let dead = !t.on_battlefield(other);
        assert_eq!(!t.on_battlefield(hawkeye), he_dies, "{name}");
        assert_eq!(waiting(&t, hawkeye), usize::from(dead), "{name}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + usize::from(dead), "{name}");
    }
    // A board wipe: he dealt damage to one of P1's two creatures, and to one of P0's.
    let mut t = TestGame::new(2);
    let hawkeye = t.battlefield(P0, HAWKEYE);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.battlefield(P1, "Craw Wurm");
    let mine = t.battlefield(P0, "Craw Wurm");
    for c in [wurm, mine] {
        t.g.untap(hawkeye);
        t.activate(P0, hawkeye, 0, &[e(c)]).unwrap();
        t.resolve();
    }
    cast_new(&mut t, P0, "Day of Judgment", &[]);
    t.resolve();
    assert!(creatures(&t, P0).is_empty() && creatures(&t, P1).is_empty());
    assert_eq!(waiting(&t, hawkeye), 1);
    // Gone before the creature dies, he doesn't see it.
    let mut t = TestGame::new(2);
    let hawkeye = t.battlefield(P0, HAWKEYE);
    let wurm = t.battlefield(P1, "Craw Wurm");
    t.activate(P0, hawkeye, 0, &[e(wurm)]).unwrap();
    t.resolve();
    destroy(&mut t, hawkeye);
    destroy(&mut t, wurm);
    assert_eq!(waiting(&t, hawkeye), 0);
}

#[test]
fn typhoid_marys_mode_is_known_while_her_ability_is_on_the_stack() {
    cr!("603.3c", "700.2b");
    release_note!("Typhoid Mary, Fractured", "1df0c295");
    const MARY: &str = "Typhoid Mary, Fractured";
    supported(MARY);
    // P0 chooses each of the modes, then doesn't in games that go differently.
    let mut seen = std::collections::BTreeSet::new();
    for (discarded, want) in (0..3).map(|n| (true, n)).chain((0..24).map(|n| (false, n))) {
        let mut t = TestGame::new(2);
        if !discarded {
            for _ in 0..want {
                t.g.shuffle_library(P1);
            }
        }
        let mary = t.battlefield(P0, MARY);
        if discarded {
            let card = t.hand(P0, "Forest");
            t.g.discard(P0, card, None);
            t.settle();
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![want]));
        }
        let from = t.asked().len();
        attack_with(&mut t, &[(mary, P1.into())]);
        let ability = abilities_from(&t, mary)[0];
        let mode = chosen_modes(&t, ability);
        assert_eq!(mode.len(), 1);
        let asked = (t.asked()[from..].iter())
            .filter(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
            .count();
        assert_eq!(asked, usize::from(discarded));
        if discarded {
            assert_eq!(mode, vec![want]);
        } else {
            seen.insert(mode[0]);
        }
        // P1 can respond, and the mode stays what it is.
        cast_rich(&mut t, P1, "Opt", &[]);
        t.resolve();
        assert_eq!(chosen_modes(&t, ability), mode);
        let (hand, life, theirs) = (t.hand_size(P0), t.life(P0), t.life(P1));
        t.resolve();
        let treasures = tokens(&t, P0).len();
        let got = (
            treasures,
            t.hand_size(P0) - hand,
            t.life(P0) - life,
            theirs - t.life(P1),
        );
        let wanted = [(1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 2, 2)][mode[0]];
        assert_eq!(got, wanted);
    }
    assert_eq!(
        seen.len(),
        3,
        "each mode is chosen at random sometimes: {seen:?}"
    );
}

#[test]
fn starks_ingenuity_x_is_chosen_as_its_ability_resolves() {
    cr!("608.2d", "118.12", "107.3f");
    release_note!("Stark's Ingenuity", "6feeb3a6");
    const STARK: &str = "Stark's Ingenuity";
    supported(STARK);
    for (mana, x, paid) in [("CC", 2, 2), ("UUU", 1, 1), ("C", 0, 0), ("CCCCC", 5, 5)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let spell = cast_rich(&mut t, P0, STARK, &[e(bears)]);
        let from = t.asked().len();
        t.resolve();
        let aura = t.g.current(spell);
        assert_eq!(waiting(&t, aura), 1);
        // Nothing was chosen when the ability triggered.
        assert!(!(t.offered_since(from).iter())
            .any(|(_, d)| matches!(d, Decision::ChooseX { .. } | Decision::ChooseNumber { .. })));
        only_mana(&mut t, P0, mana);
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        t.answer(P0, DecisionKind::Number, Answer::Number(x));
        let hand = t.hand_size(P0);
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + paid, "{mana}: {x}");
        assert_eq!(mana_left(&t, P0), (mana.len() - paid) as u32);
        // Each card drawn triggers the other ability.
        assert_eq!(waiting(&t, aura), paid);
        t.resolve_all();
        assert_eq!(plus1(&t, bears), paid as u32);
    }
    // Declining draws nothing and costs nothing.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_rich(&mut t, P0, STARK, &[e(bears)]);
    t.resolve();
    only_mana(&mut t, P0, "CC");
    t.answer_yes(P0, false);
    let hand = t.hand_size(P0);
    t.resolve();
    assert_eq!((t.hand_size(P0), mana_left(&t, P0)), (hand, 2));
}

#[test]
fn kimoyo_beads_that_returned_have_all_their_modes_again() {
    cr!("400.7", "700.2", "603.3c");
    release_note!("Kimoyo Beads", "84068427");
    const BEADS: &str = "Kimoyo Beads";
    supported(BEADS);
    let mut t = TestGame::new(2);
    let mut beads = t.battlefield(P0, BEADS);
    // The modes that could be chosen at the beginning of P0's end step; `mode` is chosen.
    let end_step = |t: &mut TestGame, beads: ObjectId, mode: usize| -> Vec<usize> {
        t.set_step(P0, Step::PostcombatMain);
        let from = t.asked().len();
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![mode]));
        t.advance_to(P0, Step::End);
        t.settle();
        assert_eq!(waiting(t, beads), 1);
        let ability = abilities_from(t, beads)[0];
        assert_eq!(chosen_modes(t, ability), vec![mode]);
        let can = (t.offered_since(from).iter())
            .find_map(|(_, d)| match d {
                Decision::ChooseModes { available, .. } => Some(available.clone()),
                _ => None,
            })
            .unwrap_or_default();
        t.clear_answers();
        t.resolve();
        t.set_step(P1, Step::Upkeep);
        can
    };
    let hand = t.hand_size(P0);
    assert_eq!(end_step(&mut t, beads, 0), vec![0, 1, 2]);
    assert_eq!(t.hand_size(P0), hand + 1);
    // Now without the first; the last returns it.
    assert_eq!(end_step(&mut t, beads, 2), vec![1, 2]);
    assert_eq!(t.life(P0), 23);
    let new = t.named_on_battlefield(BEADS);
    assert_eq!(new.len(), 1);
    assert_ne!(new[0], beads);
    beads = new[0];
    assert_eq!(end_step(&mut t, beads, 0), vec![0, 1, 2]);
    // The new object remembers, too.
    assert_eq!(end_step(&mut t, beads, 1), vec![1, 2]);
    assert_eq!(tokens(&t, P0).len(), 2);
}

#[test]
fn klaw_wants_a_card_played_from_exile() {
    cr!("707.12");
    release_note!("Klaw, Master of Sound", "16cc03b6");
    const KLAW: &str = "Klaw, Master of Sound";
    supported(KLAW);
    // Isochron Scepter: "{2}, {T}: You may copy the exiled card. If you do, you may cast the
    // copy without paying its mana cost."
    let mut t = TestGame::new(2);
    let klaw = t.battlefield(P0, KLAW);
    let shock = t.hand(P0, "Shock");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[e(shock)]);
    let scepter = enter(&mut t, P0, "Isochron Scepter");
    t.resolve_all();
    assert_eq!(t.zone(shock), Zone::Exile);
    rich(&mut t, P0);
    t.activate(P0, scepter, 0, &[]).unwrap();
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P1.into()]);
    t.resolve();
    // The copy is cast: a spell from exile, but no card.
    assert_eq!(t.stack_len(), 1);
    assert_eq!(waiting(&t, klaw), 0);
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
    assert!(!has_kw(&t, klaw, KeywordKind::Indestructible));
    // A card cast or a land played from exile, as Klaw's own last ability allows.
    for (name, land) in [("Shock", false), ("Island", true)] {
        let mut t = TestGame::new(2);
        let klaw = t.battlefield(P0, KLAW);
        let card = stack_library(&mut t, P1, &[name])[0];
        attack_with(&mut t, &[(klaw, P1.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.zone(card), Zone::Exile);
        t.advance_to(P0, Step::PostcombatMain);
        let card = t.g.current(card);
        if land {
            t.play_land(P0, card).unwrap();
        } else {
            // Mana of any type can be spent.
            only_mana(&mut t, P0, "G");
            t.cast_with(P0, card, &[P1.into()]).unwrap();
        }
        t.settle();
        assert_eq!(waiting(&t, klaw), 1, "{name}");
        t.resolve();
        assert!(has_kw(&t, klaw, KeywordKind::Indestructible));
        // The same card played from a hand triggers nothing.
        t.resolve_all();
        let other = t.hand(P0, name);
        t.g.players[P0.idx()].lands_played_this_turn = 0;
        rich(&mut t, P0);
        if land {
            t.play_land(P0, other).unwrap();
        } else {
            t.cast_with(P0, other, &[P1.into()]).unwrap();
        }
        t.settle();
        assert_eq!(waiting(&t, klaw), 0, "{name}");
    }
}

#[test]
fn love_on_the_battlefield_does_what_it_can_for_the_two() {
    cr!("603.7c", "609.3");
    release_note!("Love on the Battlefield", "673adbc9");
    const LOVE: &str = "Love on the Battlefield";
    supported(LOVE);
    for gone in 0..=2 {
        let mut t = TestGame::new(2);
        let love = t.battlefield(P0, LOVE);
        let two = [
            t.battlefield(P0, "Grizzly Bears"),
            t.battlefield(P0, "Hill Giant"),
        ];
        attack_with(&mut t, &two.map(|c| (c, P1.into())));
        assert_eq!(waiting(&t, love), 1);
        for c in &two[..gone] {
            destroy(&mut t, *c);
        }
        let hand = t.hand_size(P0);
        t.resolve();
        assert_eq!(t.hand_size(P0), hand + 1, "{gone} gone");
        for c in &two[gone..] {
            assert!(has_kw(&t, *c, KeywordKind::FirstStrike));
        }
        t.advance_to(P0, Step::EndOfCombat);
        t.resolve_all();
        for (i, c) in two.iter().enumerate() {
            assert_eq!(plus1(&t, *c), u32::from(i >= gone), "{gone} gone");
        }
        let hit: i32 = [2, 3][gone.min(2)..].iter().sum();
        assert_eq!(t.life(P1), 20 - hit);
    }
    // One or three attackers: nothing.
    for n in [1, 3] {
        let mut t = TestGame::new(2);
        let love = t.battlefield(P0, LOVE);
        let team: Vec<(ObjectId, Entity)> = (0..n)
            .map(|_| (t.battlefield(P0, "Grizzly Bears"), P1.into()))
            .collect();
        attack_with(&mut t, &team);
        assert_eq!(waiting(&t, love), 0);
    }
}

#[test]
fn kang_dynasty_draws_for_each_of_the_goaded_creatures() {
    cr!("603.2c", "603.7", "510.2", "608.2h");
    release_note!("Kang Dynasty", "06281216");
    release_note!("Kang Dynasty", "87df3d6e");
    const KANG: &str = "Kang Dynasty";
    supported(KANG);
    for chapter in [1, 2] {
        let mut t = TestGame::new(3);
        let goaded = [
            t.battlefield(P1, "Grizzly Bears"),
            t.battlefield(P2, "Hill Giant"),
        ];
        let third = t.battlefield(P1, "Craw Wurm");
        let saga = t.battlefield(P0, KANG);
        for n in 1..=chapter {
            // (Chapter I has no targets where chapter II is looked at.)
            for c in goaded {
                let target = if n == chapter { vec![e(c)] } else { vec![] };
                t.answer_targets(P0, &target);
            }
            t.g.add_counters(e(saga), "lore", 1, None);
            t.g.flush_events();
            t.settle();
            assert_eq!(waiting(&t, saga), 1);
            t.resolve_all();
        }
        assert_eq!(t.counters(saga, "lore"), chapter);
        assert!(goaded.iter().all(|c| tapped(&t, *c)) && !tapped(&t, third));
        // P1 comes to control both, and in P1's turn they deal damage to P2 together, with a
        // creature that wasn't goaded.
        give_control(&mut t, goaded[1], P1);
        t.advance_to(P1, Step::PrecombatMain);
        for c in goaded {
            t.g.objects[c.0 as usize].summoning_sick = false;
            t.g.untap(c);
        }
        let hand = t.hand_size(P0);
        let team = [goaded[0], goaded[1], third].map(|c| (c, Entity::Player(P2)));
        attack_with(&mut t, &team);
        t.advance_to(P1, Step::CombatDamage);
        t.settle();
        assert_eq!(t.life(P2), 20 - 2 - 3 - 6);
        assert_eq!(t.stack_len(), 2);
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 2);
    }
    // Chapter III counts the cards as it resolves, once.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let saga = t.battlefield(P0, KANG);
    for _ in 0..3 {
        t.hand(P0, "Forest");
    }
    t.answer_targets(P0, &[e(bears)]);
    t.g.add_counters(e(saga), "lore", 3, None);
    t.g.flush_events();
    t.settle();
    // (Chapters I and II, for which P1 has no creature, are on the stack too.)
    let last = *abilities_from(&t, saga)
        .iter()
        .find(|a| crate::r_s25_common::targets_of(&t, **a) == vec![e(bears)])
        .expect("chapter III");
    t.hand(P0, "Forest");
    while t.g.stack.contains(&last) {
        t.resolve();
    }
    assert_eq!(t.pt(bears), (6, 6));
    draw(&mut t, P0, 2);
    assert_eq!(t.pt(bears), (6, 6));
    let card = t.hand(P0, "Forest");
    t.g.discard(P0, card, None);
    t.settle();
    assert_eq!(t.pt(bears), (6, 6));
}

#[test]
fn gamma_grotesque_draws_for_each_creature_with_a_counter() {
    cr!("608.2h", "609.3");
    release_note!("Gamma Grotesque", "1f291f5e");
    release_note!("Gamma Grotesque", "2a809df6");
    const GAMMA: &str = "Gamma Grotesque";
    supported(GAMMA);
    for gone in [false, true] {
        for others in [false, true] {
            let mut t = TestGame::new(2);
            let gamma = old(&mut t, P0, GAMMA);
            let mine: Vec<ObjectId> = (0..4).map(|_| t.battlefield(P0, "Hill Giant")).collect();
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            if others {
                // Several of one kind, another kind, two kinds put by P1; a creature of P1's and
                // a noncreature don't count, nor does the last Giant without any.
                grow(&mut t, P0, mine[0], 3);
                t.g.add_counters(e(mine[1]), "stun", 1, None);
                t.g.add_counters(e(mine[2]), "-1/-1", 1, None);
                t.g.add_counters(e(mine[2]), "shield", 2, None);
                t.g.add_counters(e(theirs), counters::PLUS1, 1, None);
                t.g.add_counters(e(ring), "charge", 1, None);
                t.settle();
            }
            rich(&mut t, P0);
            let from = t.asked().len();
            t.activate(P0, gamma, 0, &[]).unwrap();
            // It has no target.
            assert!(abilities(&t)[0].1.is_empty());
            assert!(crate::r_s02_common::target_candidates(&t, P0, from).is_empty());
            if gone {
                destroy(&mut t, gamma);
            }
            let hand = t.hand_size(P0);
            t.resolve();
            let n = 3 * usize::from(others) + usize::from(!gone);
            assert_eq!(t.hand_size(P0), hand + n, "{gone} {others}");
            assert_eq!(plus1(&t, gamma), if gone { 0 } else { 3 });
        }
    }
}

#[test]
fn cosmic_crucibles_mana_comes_from_an_ability_on_the_stack() {
    cr!("605.1b", "605.5a");
    release_note!("Cosmic Crucible", "27f4861d");
    const CRUCIBLE: &str = "Cosmic Crucible";
    supported(CRUCIBLE);
    let mut t = TestGame::new(2);
    let crucible = t.battlefield(P0, CRUCIBLE);
    t.set_step(P0, Step::Draw);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(waiting(&t, crucible), 1);
    assert_eq!(mana_left(&t, P0), 0);
    // P1 responds.
    cast_rich(&mut t, P1, "Opt", &[]);
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!(mana_left(&t, P0), 0);
    t.resolve();
    assert_eq!(mana_left(&t, P0), 4);
    // Countered (Stifle), it gives no mana.
    let mut t = TestGame::new(2);
    let crucible = t.battlefield(P0, CRUCIBLE);
    t.set_step(P0, Step::Draw);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    let ability = abilities_from(&t, crucible)[0];
    cast_rich(&mut t, P1, "Stifle", &[e(ability)]);
    t.resolve_all();
    assert_eq!(mana_left(&t, P0), 0);
}

#[test]
fn cosmic_crucible_copies_one_spell_each_turn() {
    cr!("603.2h", "707.10");
    release_note!("Cosmic Crucible", "869ac794");
    const CRUCIBLE: &str = "Cosmic Crucible";
    for accept_first in [true, false] {
        let mut t = TestGame::new(2);
        let crucible = t.battlefield(P0, CRUCIBLE);
        // Two spells, the second in response to the first one's ability.
        for _ in 0..2 {
            cast_rich(&mut t, P0, "Shock", &[P1.into()]);
            t.settle();
        }
        assert_eq!(waiting(&t, crucible), 2);
        let from = t.asked().len();
        assert!(yes_no(&t, P0, 0).is_empty());
        t.answer_yes(P0, accept_first);
        if accept_first {
            // The copy keeps its target.
            t.answer_yes(P0, false);
        }
        t.resolve();
        assert_eq!(t.stack_len(), if accept_first { 4 } else { 3 });
        t.clear_answers();
        if accept_first {
            // The copy and the second spell resolve; the other ability has no effect, and
            // nothing is asked.
            t.resolve();
            t.resolve();
            assert_eq!(t.life(P1), 16);
            let asked = t.asked().len();
            t.answer_yes(P0, true);
            t.resolve();
            assert!(yes_no(&t, P0, asked).is_empty());
            t.clear_answers();
            assert_eq!(t.stack_len(), 1);
            t.resolve();
            assert_eq!(t.life(P1), 14);
            assert_eq!(yes_no(&t, P0, from).len(), 2);
        } else {
            // P0 made no copy: a spell cast now makes it trigger too.
            t.resolve();
            assert_eq!(t.life(P1), 18);
            cast_rich(&mut t, P0, "Shock", &[P1.into()]);
            t.settle();
            assert_eq!(waiting(&t, crucible), 2);
            t.answer_yes(P0, false);
            t.resolve();
            t.resolve();
            assert_eq!(t.life(P1), 16);
            t.answer_yes(P0, true);
            t.answer_yes(P0, false);
            t.resolve();
            assert_eq!(t.stack_len(), 2);
            t.resolve_all();
            assert_eq!(t.life(P1), 12);
        }
        // It doesn't trigger again this turn, and does the next.
        cast_rich(&mut t, P0, "Shock", &[P1.into()]);
        t.settle();
        assert_eq!(waiting(&t, crucible), 0);
        t.resolve_all();
        t.advance_to(P1, Step::Upkeep);
        cast_rich(&mut t, P0, "Shock", &[P1.into()]);
        t.settle();
        assert_eq!(waiting(&t, crucible), 1);
    }
}

#[test]
fn melee_triggers_for_each_instance_and_counts_the_opponents_attacked() {
    cr!("702.121a", "702.121b", "603.2c", "113.7a");
    release_note!("Titania, Proud Pummeler", "debbb0fd");
    release_note!("Titania, Proud Pummeler", "ef130338");
    release_note!("Titania, Proud Pummeler", "4f6ebe0f");
    const TITANIA: &str = "Titania, Proud Pummeler";
    supported(TITANIA);
    // Titania attacks P1, five others P2; P3 isn't attacked. Everyone has melee.
    let mut t = TestGame::new(4);
    let titania = t.battlefield(P0, TITANIA);
    let five: Vec<ObjectId> = (0..5).map(|_| t.battlefield(P0, "Hill Giant")).collect();
    let mut team: Vec<(ObjectId, Entity)> = five.iter().map(|c| (*c, P2.into())).collect();
    team.push((titania, P1.into()));
    attack_with(&mut t, &team);
    assert_eq!(t.stack_len(), 6);
    t.resolve_all();
    assert_eq!(t.pt(titania), (5, 5));
    assert!(five.iter().all(|c| t.pt(*c) == (5, 5)));
    // With all six attacking one player, +1/+1.
    let mut t = TestGame::new(4);
    let titania = t.battlefield(P0, TITANIA);
    let bears = t.battlefield(P0, "Grizzly Bears");
    attack_with(&mut t, &[(titania, P1.into()), (bears, P1.into())]);
    t.resolve_all();
    assert_eq!((t.pt(titania), t.pt(bears)), ((4, 4), (3, 3)));
    // The Bears' ability is on the stack when Titania leaves: they have no melee any more, and
    // it resolves all the same.
    let mut t = TestGame::new(4);
    let titania = t.battlefield(P0, TITANIA);
    let bears = t.battlefield(P0, "Grizzly Bears");
    attack_with(&mut t, &[(titania, P1.into()), (bears, P2.into())]);
    assert!(has_kw(&t, bears, KeywordKind::Melee));
    destroy(&mut t, titania);
    assert!(!has_kw(&t, bears, KeywordKind::Melee));
    assert_eq!(waiting(&t, bears), 1);
    t.resolve_all();
    assert_eq!(t.pt(bears), (4, 4));
    // A creature with melee of its own (Wings of the Guard, 1/1) gets it from Titania as well;
    // a second Titania-like effect gives a third.
    for more in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, TITANIA);
        let wings = t.battlefield(P0, "Wings of the Guard");
        if more {
            crate::r_s26_common::modify_until_eot(
                &mut t,
                wings,
                vec![Modification::AddKeyword(Keyword::new(KeywordKind::Melee))],
            );
        }
        attack_with(&mut t, &[(wings, P1.into())]);
        let n = 2 + usize::from(more);
        assert_eq!(waiting(&t, wings), n);
        t.resolve();
        assert_eq!(t.pt(wings), (2, 2));
        t.resolve_all();
        assert_eq!(t.pt(wings), (1 + n as i32, 1 + n as i32));
    }
}
