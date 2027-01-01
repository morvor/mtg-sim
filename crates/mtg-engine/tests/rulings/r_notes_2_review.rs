//! Release-note item rulings-notes-2 (Marvel Super Heroes), the review: situations near the
//! ones the notes describe. Those that turned out to be bugs of a kind have files of their own
//! (`r_notes_2_transform_offers.rs`, `r_notes_2_cast_targets.rs`).

use crate::r_notes_2_common::{abilities_of, choose_parity};
use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_oct26_3_common::{gain, FOE};
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::{can_activate, can_cast, destroy};
use crate::r_s04_common::{add_mana, is_creature, next_upkeep};
use crate::r_s05_common::{colors, enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control, has_kw};
use crate::r_s08_common::mana_value;
use crate::r_s13_common::{commander, commander_game};
use crate::r_s17_common::{name_of, token_copy};
use crate::r_s25_common::{cast_new, change_copy_targets, spell_copies, targets_of};
use crate::r_s26_common::new_tokens;
use crate::r_s29_common::{damage_marked, divide, put_counters};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn asked_yes_no(t: &TestGame, from: usize) -> bool {
    let asked = t.offered_since(from);
    let yes_no = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::YesNo { .. });
    asked.iter().any(yes_no)
}

// ---------------------------------------------------------------------------------------
// Secret Invasion.
// ---------------------------------------------------------------------------------------

#[test]
fn secret_invasion_copying_what_it_cant_enchant_ends_itself() {
    // It exiles an animated Mutavault: the enchanted Knight becomes a Mutavault, a land, which
    // the Aura can't enchant.
    cr!("303.4c", "704.5m", "610.3", "707.2");
    let mut t = TestGame::new(2);
    let knight = t.battlefield(P0, "Silver Knight");
    let vault = t.battlefield(P1, "Mutavault");
    add_mana(&mut t, P1, ManaType::C, 1);
    activate_containing(&mut t, P1, vault, "becomes a 2/2").unwrap();
    t.resolve_all();
    assert!(is_creature(&t, vault));
    let aura = cast_new(&mut t, P0, "Secret Invasion", &[e(knight)]);
    t.answer_targets(P0, &[e(vault)]);
    t.resolve_all();
    assert_eq!(t.zone(aura), Zone::Graveyard(P0));
    assert_eq!(name_of(&t, knight), "Silver Knight");
    assert_eq!(t.pt(knight), (2, 2));
    assert!(t.is_live(knight) && !t.is_live(vault) && t.on_battlefield(vault));
    assert_eq!(t.obj_now(vault).controller, P1);
    assert!(!is_creature(&t, t.g.current(vault)));
}

#[test]
fn secret_invasion_moved_before_its_ability_resolves() {
    // Aura Graft moves it onto the creature targeted, no legal target then ("other than
    // enchanted creature"), or onto another, which becomes the copy.
    cr!("608.2b", "608.2h");
    for onto_target in [true, false] {
        let mut t = TestGame::new(2);
        let knight = t.battlefield(P0, "Silver Knight");
        let giant = t.battlefield(P0, "Hill Giant");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let aura = cast_new(&mut t, P0, "Secret Invasion", &[e(knight)]);
        t.answer_targets(P0, &[e(giant)]);
        t.resolve();
        let aura = t.g.current(aura);
        let to = if onto_target { giant } else { bears };
        t.answer_choose(P0, &[e(to)]);
        cast_new(&mut t, P0, "Aura Graft", &[e(aura)]);
        t.resolve();
        assert_eq!(attached_to(&t, aura), Some(e(to)));
        t.resolve_all();
        assert_eq!(name_of(&t, knight), "Silver Knight");
        assert_eq!(t.is_live(giant), onto_target);
        let bears = name_of(&t, bears);
        assert_eq!(
            bears,
            if onto_target {
                "Grizzly Bears"
            } else {
                "Hill Giant"
            }
        );
    }
}

// ---------------------------------------------------------------------------------------
// Shuri, Taskmaster.
// ---------------------------------------------------------------------------------------

#[test]
fn shuris_attached_equipment_becomes_something_else() {
    cr!("301.5c", "704.5p", "707.2");
    for (second, stays) in [("Darksteel Ingot", false), ("Loxodon Warhammer", true)] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        let axe = attach_new(&mut t, P0, "Bonesplitter", giant);
        let second = t.battlefield(P0, second);
        let shuri = t.battlefield(P0, "Shuri, Wakandan Inventor");
        add_mana(&mut t, P0, ManaType::C, 1);
        t.activate(P0, shuri, 0, &[e(axe), e(second)]).unwrap();
        t.resolve_all();
        assert_eq!(name_of(&t, axe), name_of(&t, second));
        assert_eq!(attached_to(&t, axe).is_some(), stays);
        assert_eq!(t.pt(giant), if stays { (6, 3) } else { (3, 3) });
        // Until end of turn: Bonesplitter again, where it is.
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(name_of(&t, axe), "Bonesplitter");
        assert_eq!(attached_to(&t, axe).is_some(), stays);
        assert_eq!(t.pt(giant), if stays { (5, 3) } else { (3, 3) });
    }
}

#[test]
fn shuris_second_target_is_another_artifact() {
    // As Daghatar's ruling says of "a second target creature".
    cr!("115.3", "601.2c", "602.2b");
    let mut t = TestGame::new(2);
    let axe = t.battlefield(P0, "Bonesplitter");
    let shuri = t.battlefield(P0, "Shuri, Wakandan Inventor");
    add_mana(&mut t, P0, ManaType::C, 1);
    // (An opponent's artifact isn't one "you control".)
    t.battlefield(P1, "Darksteel Ingot");
    assert!(!can_activate(&mut t, P0, shuri));
    assert!(t.activate(P0, shuri, 0, &[e(axe), e(axe)]).is_err());
    let ingot = t.battlefield(P0, "Darksteel Ingot");
    assert!(can_activate(&mut t, P0, shuri));
    let from = t.asked().len();
    t.activate(P0, shuri, 0, &[e(axe), e(ingot)]).unwrap();
    let offered = crate::r_s02_common::target_candidates(&t, P0, from);
    assert_eq!(offered.last().unwrap(), &[e(ingot)], "for the second");
}

const TASKMASTER: &str = "Taskmaster, Mercenary Mimic";

/// P0's Taskmaster, after his ability resolved with the target `of`, if any.
fn mimic(t: &mut TestGame, of: Option<ObjectId>) -> ObjectId {
    let task = t.battlefield(P0, TASKMASTER);
    t.set_step(P0, Step::Draw);
    t.answer_targets(P0, &of.into_iter().map(e).collect::<Vec<_>>());
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(abilities_of(t, task).len(), 1);
    t.resolve_all();
    task
}

#[test]
fn taskmaster_is_only_a_human_mercenary_villain_creature() {
    // Whatever he copies: an artifact creature, a land creature, one with changeling, an
    // enchantment creature, a snow creature (still snow, a supertype he isn't told to be
    // without).
    cr!("707.9b", "707.9d", "205.1b");
    for (card, pt) in [
        ("Ornithopter", (0, 2)),
        ("Dryad Arbor", (1, 1)),
        ("Changeling Outcast", (1, 1)),
        ("Nyxborn Shieldmate", (1, 2)),
        ("Boreal Druid", (1, 1)),
    ] {
        supported(card);
        let mut t = TestGame::new(2);
        let of = t.battlefield(P1, card);
        let task = mimic(&mut t, Some(of));
        let o = t.obj(task);
        assert_eq!(name_of(&t, task), TASKMASTER);
        assert_eq!(t.pt(task), pt, "{card}");
        let types: Vec<CardType> = o.chars.card_types.iter().collect();
        assert_eq!(types, [CardType::Creature], "{card}");
        let mut subtypes: Vec<String> = o.chars.subtypes.iter().map(|s| s.to_string()).collect();
        subtypes.sort();
        assert_eq!(subtypes, ["Human", "Mercenary", "Villain"], "{card}");
        assert!(!has_kw(&t, task, KeywordKind::Changeling), "{card}");
        assert!(!o.chars.has_subtype("Elf"), "{card}");
        let snow = o.chars.supertypes.contains(Supertype::Snow);
        assert!(o.chars.supertypes.contains(Supertype::Legendary));
        assert_eq!(snow, card == "Boreal Druid");
        assert_eq!(colors(&t, task), colors(&t, of), "{card}");
        if card == "Dryad Arbor" {
            assert!(o.chars.abilities.is_empty(), "no mana ability of a Forest");
        }
    }
}

#[test]
fn taskmaster_and_a_face_down_creature() {
    // A 2/2 without a mana cost or abilities, but with his name and types; the face-down
    // creature's own card is none of it.
    cr!("707.2", "708.2a", "707.9b");
    let mut t = TestGame::new(2);
    let hidden = t.battlefield(P1, "Air Elemental");
    assert!(mtg_engine::facedown::turn_face_down(&mut t.g, hidden));
    t.g.recompute();
    let task = mimic(&mut t, Some(hidden));
    let o = t.obj(task);
    assert_eq!(
        (name_of(&t, task).as_str(), t.pt(task)),
        (TASKMASTER, (2, 2))
    );
    assert!(!o.face_down && o.chars.abilities.is_empty());
    assert_eq!(
        (mana_value(&t, task), colors(&t, task)),
        (0, colors(&t, hidden))
    );
    assert!(o.chars.has_subtype("Villain") && o.chars.supertypes.contains(Supertype::Legendary));
    // Until P0's next turn.
    next_upkeep(&mut t, P0);
    assert_eq!(t.pt(task), (3, 5));
}

// ---------------------------------------------------------------------------------------
// Counters that can't be put or removed.
// ---------------------------------------------------------------------------------------

#[test]
fn black_panther_moves_nothing_with_solemnity() {
    // The Giant can't have counters put on it: none leaves the Forest.
    cr!("122.5", "614.17");
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P0, "Forest");
    let giant = t.battlefield(P0, "Hill Giant");
    put_counters(&mut t, forest, "+1/+1", 3);
    t.battlefield(P1, "Solemnity");
    let panther = t.battlefield(P0, "Black Panther, Wakandan King");
    add_mana(&mut t, P0, ManaType::C, 3);
    let library = t.library_size(P0);
    t.activate(P0, panther, 0, &[e(forest), e(giant)]).unwrap();
    t.resolve_all();
    assert_eq!((plus1(&t, forest), plus1(&t, giant)), (3, 0));
    assert_eq!((t.life(P0), t.library_size(P0)), (20, library));
}

#[test]
fn the_serpent_societys_ward_cant_be_paid_with_solemnity() {
    // "Players can't get counters."
    cr!("702.21a", "614.17b");
    let mut t = TestGame::new(2);
    let snakes = t.battlefield(P0, "The Serpent Society");
    t.battlefield(P0, "Solemnity");
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[e(snakes)]);
    t.settle();
    assert_eq!(t.stack_len(), 2);
    t.answer_yes(P1, true);
    let from = t.asked().len();
    t.resolve_all();
    assert!(!asked_yes_no(&t, from));
    assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
    assert_eq!(damage_marked(&t, snakes), 0);
}

/// P0's Bears with only a stun counter, which can't be removed (P1's Fear of Sleep Paralysis),
/// and their Giant with `n` +1/+1 counters.
fn stunned_bears(t: &mut TestGame, n: u32) -> [ObjectId; 2] {
    supported("Fear of Sleep Paralysis");
    t.battlefield(P1, "Fear of Sleep Paralysis");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    put_counters(t, bears, "stun", 1);
    put_counters(t, giant, "+1/+1", n);
    [bears, giant]
}

#[test]
fn mister_hyde_cant_choose_a_creature_whose_counters_cant_be_removed() {
    cr!("608.2d", "101.2");
    for n in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mister Hyde, Monster Within");
        let [bears, giant] = stunned_bears(&mut t, n);
        t.set_step(P1, Step::PostcombatMain);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        next_upkeep(&mut t, P0);
        let library = t.library_size(P0);
        t.answer_choose(P0, &[e(bears)]);
        t.resolve_all();
        assert_eq!(t.counters(bears, "stun"), 1);
        assert_eq!(plus1(&t, giant), 0, "{}", t.dump_log());
        assert_eq!(library - t.library_size(P0), n as usize);
    }
}

#[test]
fn a_counter_that_cant_be_removed_is_no_choice_nor_a_cost() {
    // "You may remove a counter from a creature or planeswalker you control. If you do, draw a
    // card ..." (the Warden's own shield counters are gone), and "Remove a counter from a
    // permanent you control" as part of a cost.
    cr!("608.2d", "118.12", "118.3");
    supported("Sanctuary Warden");
    supported("Power Conduit");
    for n in [0, 1] {
        let mut t = TestGame::new(2);
        let [bears, giant] = stunned_bears(&mut t, n);
        let warden = t.battlefield(P0, "Sanctuary Warden");
        t.g.obj_mut(warden).counters.clear();
        t.g.dirty = true;
        let conduit = t.battlefield(P0, "Power Conduit");
        assert_eq!(can_activate(&mut t, P0, conduit), n > 0);
        let library = t.library_size(P0);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(bears)]);
        let from = t.asked().len();
        crate::r_s01_common::attack_with(&mut t, &[(warden, FOE)]);
        t.settle();
        assert_eq!(abilities_of(&t, warden).len(), 1);
        t.resolve();
        assert_eq!(asked_yes_no(&t, from), n > 0);
        assert_eq!((t.counters(bears, "stun"), plus1(&t, giant)), (1, 0));
        assert_eq!(library - t.library_size(P0), n as usize);
        assert_eq!(tokens(&t, P0).len(), n as usize);
    }
}

// ---------------------------------------------------------------------------------------
// Numbers.
// ---------------------------------------------------------------------------------------

#[test]
fn the_ten_rings_and_jin_gitaxias() {
    // "Your maximum hand size is ten" and "reduced by seven", in timestamp order.
    cr!("613.11", "402.2", "514.1");
    for rings_first in [false, true] {
        let mut t = TestGame::new(2);
        let make = |t: &mut TestGame, rings: bool| match rings {
            true => t.battlefield(P0, "The Ten Rings"),
            false => t.battlefield(P1, "Jin-Gitaxias, Core Augur"),
        };
        make(&mut t, rings_first);
        make(&mut t, !rings_first);
        for _ in 0..12 {
            t.hand(P0, "Forest");
        }
        t.set_step(P0, Step::PostcombatMain);
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.hand_size(P0), if rings_first { 3 } else { 10 });
    }
}

#[test]
fn namor_counts_hybrid_and_phyrexian_symbols() {
    cr!("107.4e", "107.4f");
    // (card, blue mana symbols)
    for (card, n) in [
        ("Advice from the Fae", 3),
        ("Mirrorweave", 2),
        ("Gitaxian Probe", 1),
        ("Counterspell", 2),
        ("Lightning Bolt", 0),
        ("Mind Stone", 0),
    ] {
        supported(card);
        let mut t = TestGame::new(2);
        let namor = t.battlefield(P0, "Namor the Sub-Mariner");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let targets: Vec<Entity> = match card {
            "Mirrorweave" => vec![e(bears)],
            "Gitaxian Probe" | "Lightning Bolt" => vec![FOE],
            "Counterspell" => vec![e(cast_new(&mut t, P1, "Shock", &[FOE]))],
            _ => vec![],
        };
        add_mana(&mut t, P0, ManaType::U, 3);
        cast_new(&mut t, P0, card, &targets);
        t.settle();
        assert_eq!(abilities_of(&t, namor).len(), usize::from(n > 0), "{card}");
        if n > 0 {
            t.resolve();
        }
        assert_eq!(tokens(&t, P0).len(), n, "{card}");
        assert_eq!(t.pt(namor).0, 1 + n as i32, "{card}");
    }
}

#[test]
fn two_unnatural_growths_double_twice() {
    cr!("701.10a", "603.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Unnatural Growth");
    t.battlefield(P0, "Unnatural Growth");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    assert_eq!((t.pt(bears), t.pt(theirs)), ((8, 8), (2, 2)));
}

// ---------------------------------------------------------------------------------------
// Several things at once.
// ---------------------------------------------------------------------------------------

#[test]
fn multiversal_incursions_tokens_see_each_other_enter() {
    // Three tokens at once: Soul Warden and Essence Warden see all of them, the copy of each
    // the two others, whichever was listed first.
    cr!("603.6a", "707.2");
    supported("Essence Warden");
    let mut t = TestGame::new(2);
    for n in ["Soul Warden", "Essence Warden", "Grizzly Bears"] {
        t.battlefield(P0, n);
    }
    cast_resolve(&mut t, P0, "Multiversal Incursion", &[]);
    t.resolve_all();
    assert_eq!(tokens(&t, P0).len(), 3);
    assert_eq!(t.life(P0), 20 + 2 * 3 + 2 * 2);
}

#[test]
fn two_conspiracies_return_the_villain_once() {
    // The second ability finds no card in the graveyard.
    cr!("603.2", "603.6", "400.7");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    t.battlefield(P0, "Thunderbolts Conspiracy");
    let drone = t.battlefield(P0, "Ultron Drone");
    destroy(&mut t, drone);
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    let back = named(&t, P0, "Ultron Drone");
    assert_eq!(back.len(), 1);
    t.resolve();
    assert_eq!(named(&t, P0, "Ultron Drone"), back);
    assert_eq!(t.counters(back[0], "finality"), 1);
}

#[test]
fn a_conspiracy_that_goes_with_the_villain_returns_it() {
    cr!("603.10a", "111.7");
    let mut t = TestGame::new(2);
    let plot = t.battlefield(P0, "Thunderbolts Conspiracy");
    let drone = t.battlefield(P0, "Ultron Drone");
    let token = token_copy(&mut t, P0, drone)[0];
    t.g.destroy_all(vec![plot, drone, token], None, false);
    t.g.flush_events();
    t.settle();
    t.resolve_all();
    let back = named(&t, P0, "Ultron Drone");
    assert_eq!(back.len(), 1);
    assert!(t.obj(back[0]).chars.has_subtype("Hero"));
    assert!(!t.obj(back[0]).is_token());
}

#[test]
fn a_mutavault_that_died_as_a_villain_returns_as_a_land() {
    // A land that's no creature has no creature types, Hero included.
    cr!("603.10a", "205.1b", "205.3d", "400.7");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    let vault = t.battlefield(P0, "Mutavault");
    add_mana(&mut t, P0, ManaType::C, 1);
    activate_containing(&mut t, P0, vault, "becomes a 2/2").unwrap();
    t.resolve_all();
    destroy(&mut t, vault);
    t.resolve_all();
    let back = named(&t, P0, "Mutavault")[0];
    assert!(!t.obj(back).chars.has_subtype("Hero"));
    assert!(!is_creature(&t, back));
    assert_eq!(t.counters(back, "finality"), 1);
}

#[test]
fn massacre_girl_who_left_and_came_back_is_another_creature() {
    cr!("400.7", "603.7c");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Llanowar Elves");
    let wurm = t.battlefield(P1, "Craw Wurm");
    let girl = enter(&mut t, P0, "Massacre Girl");
    t.resolve();
    t.settle();
    // The Elves died: the delayed ability is on the stack.
    assert_eq!(t.stack_len(), 1);
    move_to(&mut t, girl, Zone::Exile);
    let again = t.g.current(girl);
    move_to(&mut t, again, Zone::Battlefield);
    t.settle();
    let girl = t.g.current(girl);
    assert_eq!(t.pt(girl), (4, 4));
    // The ability of her new self is on top, and doesn't include her.
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!((t.pt(girl), t.pt(wurm)), ((4, 4), (4, 2)));
    // The older one means the Massacre Girl she was.
    t.resolve();
    assert_eq!(
        (t.pt(girl), t.pt(wurm)),
        ((3, 3), (3, 1)),
        "{}",
        t.dump_log()
    );
}

// ---------------------------------------------------------------------------------------
// Captain America, Speedball, Storm, Ultron.
// ---------------------------------------------------------------------------------------

#[test]
fn captain_americas_throw_of_a_cheap_or_departed_equipment() {
    // Each target must be dealt at least 1: with two targets, an Equipment with mana value 0 or
    // 1 can't be thrown.
    cr!("601.2d", "602.2b");
    for (card, mv) in [
        ("Bone Saw", 0),
        ("Bonesplitter", 1),
        ("Loxodon Warhammer", 3),
    ] {
        let mut t = TestGame::new(2);
        let cap = t.battlefield(P0, "Captain America, First Avenger");
        let gear = attach_new(&mut t, P0, card, cap);
        let giant = t.battlefield(P1, "Hill Giant");
        assert_eq!(mana_value(&t, gear), mv);
        add_mana(&mut t, P0, ManaType::C, 3);
        t.answer_choose(P0, &[e(gear)]);
        divide(&mut t, P0, &[mv - 1, 1]);
        t.answer_targets(P0, &[e(giant), FOE]);
        let r = activate_containing(&mut t, P0, cap, "Unattach");
        assert_eq!(r.is_ok(), mv > 1, "{card}");
        if mv > 1 {
            assert_eq!(attached_to(&t, gear), None);
            // It leaves before the ability resolves: the damage stays as it was divided.
            move_to(&mut t, gear, Zone::Exile);
            t.resolve_all();
            assert_eq!((damage_marked(&t, giant), t.life(P1)), (2, 19));
        }
    }
}

#[test]
fn a_copy_that_targets_speedball_isnt_cast() {
    cr!("707.10", "707.10c");
    let mut t = TestGame::new(2);
    let ball = t.battlefield(P0, "Speedball, New Warrior");
    let giant = t.battlefield(P0, "Hill Giant");
    let bolt = cast_new(&mut t, P1, "Lightning Bolt", &[e(giant)]);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    cast_new(&mut t, P1, "Twincast", &[e(bolt)]);
    change_copy_targets(&mut t, P1, &[Some(e(ball))]);
    t.resolve();
    t.settle();
    let copy = spell_copies(&t);
    assert_eq!(copy.len(), 1);
    assert_eq!(targets_of(&t, copy[0]), [e(ball)]);
    assert_eq!(abilities_of(&t, ball).len(), 0);
    t.resolve_all();
    assert!(!t.on_battlefield(ball));
}

#[test]
fn storm_stops_flyers_from_attacking_only_her_controller() {
    cr!("508.1b", "508.1c");
    let mut t = TestGame::new(3);
    t.battlefield(P0, "Storm, Windrider");
    let jace = t.battlefield(P0, "Jace Beleren");
    t.g.obj_mut(jace).counters.insert("loyalty".into(), 3);
    t.g.dirty = true;
    let hawk = t.battlefield(P1, "Suntail Hawk");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::BeginningOfCombat);
    t.g.recompute();
    let options = mtg_engine::combat::attack_options(&t.g);
    let sorted = |mut v: Vec<Entity>| {
        v.sort_by_key(|x| format!("{x:?}"));
        v
    };
    let of = |c: ObjectId| {
        let its = options.iter().filter(|(x, _)| *x == c);
        sorted(its.flat_map(|(_, v)| v.clone()).collect())
    };
    let [p0, p2] = [P0, P2].map(Entity::Player);
    assert_eq!(of(hawk), sorted(vec![p2, e(jace)]));
    assert_eq!(of(bears), sorted(vec![p0, p2, e(jace)]));
}

#[test]
fn ultron_copies_an_artifact_that_is_gone() {
    cr!("608.2h", "707.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ultron, Artificial Malevolence");
    let before = t.g.battlefield.clone();
    let ingot = enter(&mut t, P0, "Darksteel Ingot");
    assert_eq!(t.stack_len(), 1);
    move_to(&mut t, ingot, Zone::Graveyard(P0));
    add_mana(&mut t, P0, ManaType::C, 2);
    t.answer_yes(P0, true);
    t.resolve_all();
    let new = new_tokens(&t, P0, &before);
    assert_eq!(new.len(), 1, "{}", t.dump_log());
    assert_eq!(name_of(&t, new[0]), "Darksteel Ingot");
    assert_eq!(t.pt(new[0]), (2, 2));
}

// ---------------------------------------------------------------------------------------
// Dauthi Voidwalker, Moonstone, Worlds Within Worlds, Tigra, Extinction Event.
// ---------------------------------------------------------------------------------------

#[test]
fn voidwalker_plays_any_opponents_card_with_a_void_counter() {
    cr!("614.1a", "118.9", "608.2d");
    let mut t = TestGame::new(3);
    let walker = t.battlefield(P0, "Dauthi Voidwalker");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let giant = t.battlefield(P2, "Hill Giant");
    let mine = t.battlefield(P0, "Craw Wurm");
    for c in [bears, giant, mine] {
        destroy(&mut t, c);
    }
    assert_eq!(t.zone(mine), Zone::Graveyard(P0));
    // Another card in exile, without a counter.
    t.exile(P1, "Air Elemental");
    let from = t.asked().len();
    t.answer_choose(P0, &[e(t.g.current(giant))]);
    activate_containing(&mut t, P0, walker, "Choose an exiled card").unwrap();
    t.resolve_all();
    let offered = crate::r_p154_common::entity_candidates(&t, P0, from);
    let [bears, giant] = [bears, giant].map(|x| t.g.current(x));
    let mut offered = offered.last().unwrap().clone();
    offered.sort_by_key(|x| x.object());
    let mut both = vec![e(bears), e(giant)];
    both.sort_by_key(|x| x.object());
    assert_eq!(offered, both);
    assert!(can_cast(&mut t, P0, giant, CastMethod::Free));
    assert!(!can_cast(&mut t, P0, bears, CastMethod::Free));
    t.cast(P0, giant).method(CastMethod::Free).go();
    t.resolve_all();
    assert_eq!(t.obj_now(giant).controller, P0);
    assert!(t.on_battlefield(giant));
}

#[test]
fn moonstone_cant_exile_a_card_that_isnt_in_the_graveyard() {
    // P1's Dauthi Voidwalker exiled P0's discarded card instead.
    cr!("603.6", "608.2d", "614.6");
    for walker in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Moonstone, Harsh Mistress");
        if walker {
            t.battlefield(P1, "Dauthi Voidwalker");
        }
        let c = t.hand(P0, "Memnite");
        t.g.discard(P0, c, None);
        t.g.flush_events();
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, true);
        let from = t.asked().len();
        t.resolve_all();
        assert_eq!(asked_yes_no(&t, from), !walker);
        assert_eq!(t.zone(c), Zone::Exile);
        let c = t.g.current(c);
        assert_eq!(can_cast(&mut t, P0, c, CastMethod::Normal), !walker);
    }
}

#[test]
fn worlds_within_worlds_and_a_commander() {
    cr!("903.9b", "903.9a");
    for to_command in [false, true] {
        let mut t = commander_game();
        let c = commander(&mut t, P0, "Isamaru, Hound of Konda");
        move_to(&mut t, c, Zone::Battlefield);
        let c = t.g.current(c);
        assert!(t.on_battlefield(c));
        // (The first question is whether to put creature cards onto the battlefield.)
        t.answer_yes(P0, false);
        t.answer_yes(P0, to_command);
        cast_resolve(&mut t, P0, "Worlds Within Worlds", &[]);
        t.resolve_all();
        let want = match to_command {
            true => Zone::Command,
            false => Zone::Hand(P0),
        };
        assert_eq!(t.zone(c), want, "{}", t.dump_log());
    }
}

#[test]
fn tigra_and_a_teammates_life_gain() {
    // The team's life total changes, but it's the player that gains the life.
    cr!("810.9", "119.9");
    let mut t = crate::r_p050_common::two_headed_giant();
    let tigra = t.battlefield(P0, "Tigra, Feline Fury");
    gain(&mut t, P1, 3);
    t.resolve_all();
    assert_eq!(plus1(&t, tigra), 0);
    gain(&mut t, P0, 3);
    t.resolve_all();
    assert_eq!(plus1(&t, tigra), 1);
}

#[test]
fn extinction_event_and_face_down_creatures() {
    // A face-down creature has mana value 0, which is even, whatever the card.
    cr!("708.2a", "202.3a");
    for odd in [false, true] {
        let mut t = TestGame::new(2);
        let hidden = t.battlefield(P1, "Air Elemental");
        assert_eq!(mana_value(&t, hidden), 5);
        assert!(mtg_engine::facedown::turn_face_down(&mut t.g, hidden));
        t.g.recompute();
        assert_eq!(mana_value(&t, hidden), 0);
        choose_parity(&mut t, P0, odd);
        cast_resolve(&mut t, P0, "Extinction Event", &[]);
        assert_eq!(t.on_battlefield(hidden), odd);
    }
}

#[test]
fn misty_knight_counts_cards_discarded_into_exile() {
    // Fiery Temper with madness, and with Rest in Peace any card, is exiled as it's discarded:
    // it has been discarded all the same.
    cr!("701.9a", "614.6", "702.35a");
    supported("Fiery Temper");
    let mut t = TestGame::new(2);
    let misty = t.battlefield(P0, "Misty Knight, Hero for Hire");
    let temper = t.hand(P0, "Fiery Temper");
    for _ in 0..3 {
        t.hand(P0, "Forest");
    }
    t.answer_yes(P0, false);
    t.g.discard(P0, temper, None);
    assert_eq!(t.zone(temper), Zone::Exile);
    t.g.flush_events();
    t.settle();
    t.resolve_all();
    assert_eq!(t.zone(temper), Zone::Graveyard(P0));
    t.battlefield(P0, "Rest in Peace");
    let c = t.g.player(P0).hand[0];
    t.g.discard(P0, c, None);
    assert_eq!(t.zone(c), Zone::Exile);
    t.g.flush_events();
    t.settle();
    add_mana(&mut t, P0, ManaType::C, 2);
    let library = t.library_size(P0);
    t.activate(P0, misty, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(library - t.library_size(P0), 3, "{}", t.dump_log());
}

#[test]
fn world_war_hulk_and_face_down_or_prototyped_spells() {
    cr!("708.4", "719.3a", "719.3b", "611.2f");
    let hulk = || {
        let mut t = TestGame::new(2);
        enter(&mut t, P0, "World War Hulk");
        t.resolve_all();
        t
    };
    // Cast face down, Battering Craghorn is a colorless creature spell, not the one meant: it
    // isn't free, and the next green one still is.
    let mut t = hulk();
    let goat = t.hand(P0, "Battering Craghorn");
    let wurm = t.hand(P0, "Craw Wurm");
    let morph = CastMethod::FaceDown(KeywordKind::Morph);
    assert!(can_cast(&mut t, P0, goat, CastMethod::Free));
    assert!(!can_cast(&mut t, P0, goat, morph.clone()));
    add_mana(&mut t, P0, ManaType::C, 3);
    t.cast(P0, goat).method(morph).go();
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
    t.resolve_all();
    t.cast(P0, wurm).method(CastMethod::Free).go();
    t.resolve_all();
    assert_eq!(named(&t, P0, "Craw Wurm").len(), 1);
    // Blitz Automaton is colorless, and red as a prototyped spell: only that one is free, and
    // only that one is the spell meant.
    supported("Blitz Automaton");
    let prototype = CastMethod::Keyword(KeywordKind::Prototype);
    for red in [false, true] {
        let mut t = hulk();
        let robot = t.hand(P0, "Blitz Automaton");
        let wurm = t.hand(P0, "Craw Wurm");
        assert!(!can_cast(&mut t, P0, robot, CastMethod::Free));
        assert!(
            can_cast(&mut t, P0, robot, prototype.clone()),
            "for no mana"
        );
        if red {
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.cast(P0, robot).method(prototype.clone()).go();
        } else {
            add_mana(&mut t, P0, ManaType::C, 7);
            t.cast(P0, robot).method(CastMethod::Normal).go();
        }
        t.resolve_all();
        let r = named(&t, P0, "Blitz Automaton")[0];
        assert_eq!(t.pt(r), if red { (3, 2) } else { (6, 4) });
        assert_eq!(can_cast(&mut t, P0, wurm, CastMethod::Free), !red);
    }
}

#[test]
fn worlds_within_worlds_and_a_melded_permanent() {
    // Brisela becomes two cards in exile, both exiled this way; a token is gone.
    cr!("713.8c", "608.2c", "111.7");
    let mut t = TestGame::new(2);
    let brisela = crate::r_p155_common::brisela(&mut t, P1);
    crate::r_s02_common::create_token(&mut t, P1, "Soldier");
    t.answer_yes(P1, false);
    cast_resolve(&mut t, P0, "Worlds Within Worlds", &[]);
    assert!(!t.is_live(brisela));
    for n in ["Bruna, the Fading Light", "Gisela, the Broken Blade"] {
        assert!(t.in_hand(P1, n), "{n}: {}", t.dump_log());
    }
    assert_eq!(t.hand_size(P1), 2);
    assert_eq!(t.g.exile.len(), 1, "Worlds Within Worlds itself");
}

#[test]
fn the_wondrous_wasp_phases_out() {
    // "For as long as The Wondrous Wasp remains on the battlefield" ends as she phases out.
    cr!("702.26f", "611.2b");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P1, "Serra Angel");
    t.answer_targets(P0, &[e(angel)]);
    let wasp = enter(&mut t, P0, "The Wondrous Wasp");
    t.resolve_all();
    assert!(!has_kw(&t, angel, KeywordKind::Flying));
    cast_resolve(&mut t, P0, "Reality Ripple", &[e(wasp)]);
    assert!(has_kw(&t, angel, KeywordKind::Flying), "{}", t.dump_log());
    // She's back: nothing begins again.
    next_upkeep(&mut t, P0);
    assert!(t.on_battlefield(wasp) && !t.obj(wasp).phased_out);
    assert!(has_kw(&t, angel, KeywordKind::Flying));
}

#[test]
fn a_power_up_ability_that_another_player_activated() {
    // "Activate this ability only once" goes on for the permanent under a new controller, whose
    // Wonder Man allows one more time.
    cr!("602.5b", "702.193a");
    for wonder_man in [false, true] {
        let mut t = TestGame::new(2);
        let stature = t.battlefield(P0, "Stature, Size Shifter");
        let power_up = |t: &mut TestGame, p: PlayerId| {
            add_mana(t, p, ManaType::U, 3);
            t.answer(p, DecisionKind::X, Answer::Number(1));
            let ok = activate_containing(t, p, stature, "+1/+1 counter").is_ok();
            t.clear_answers();
            t.resolve_all();
            ok
        };
        assert!(power_up(&mut t, P0));
        give_control(&mut t, stature, P1);
        if wonder_man {
            t.battlefield(P1, "Wonder Man, Hollywood Hero");
        }
        assert_eq!(power_up(&mut t, P1), wonder_man);
        assert!(!power_up(&mut t, P1));
        assert_eq!(plus1(&t, stature), 1 + u32::from(wonder_man));
    }
}

#[test]
fn shang_chi_and_other_abilities_that_need_haste() {
    // {Q} as well as {T}, and those of a permanent that is a creature only for now.
    cr!("602.5a", "302.6");
    supported("Merrow Grimeblotter");
    for shang in [false, true] {
        let mut t = TestGame::new(2);
        if shang {
            t.battlefield(P0, "Shang-Chi, Master of Kung Fu");
        }
        let merrow = t.battlefield_sick(P0, "Merrow Grimeblotter");
        t.g.tap(merrow);
        add_mana(&mut t, P0, ManaType::U, 2);
        t.g.recompute();
        assert_eq!(can_activate(&mut t, P0, merrow), shang);
        let vault = t.battlefield_sick(P0, "Mutavault");
        add_mana(&mut t, P0, ManaType::C, 1);
        activate_containing(&mut t, P0, vault, "becomes a 2/2").unwrap();
        t.resolve_all();
        assert!(is_creature(&t, vault));
        assert_eq!(
            activate_containing(&mut t, P0, vault, "Add {C}").is_ok(),
            shang
        );
    }
}

#[test]
fn world_war_hulks_first_chapter_copied_is_about_one_spell() {
    // Both abilities are about the next such spell, the same one.
    cr!("611.2f", "707.10");
    supported("Strionic Resonator");
    let mut t = TestGame::new(2);
    let resonator = t.battlefield(P0, "Strionic Resonator");
    let hulk = enter(&mut t, P0, "World War Hulk");
    t.settle();
    let chapter = abilities_of(&t, hulk)[0];
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, resonator, 0, &[e(chapter)]).unwrap();
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    t.resolve_all();
    let (giant, wurm) = (t.hand(P0, "Hill Giant"), t.hand(P0, "Craw Wurm"));
    t.cast(P0, giant).method(CastMethod::Free).go();
    t.resolve_all();
    assert!(!can_cast(&mut t, P0, wurm, CastMethod::Free));
}

#[test]
fn black_panther_moves_counters_and_fewer_are_put() {
    // Vorinclex: "If an opponent would put one or more counters on a permanent or player, they
    // put half that many ... instead, rounded down." The life is the number removed.
    cr!("122.5", "614.1a", "608.2c");
    supported("Vorinclex, Monstrous Raider");
    for (removed, put) in [(3, 1), (4, 2)] {
        let mut t = TestGame::new(2);
        let forest = t.battlefield(P0, "Forest");
        let giant = t.battlefield(P0, "Hill Giant");
        put_counters(&mut t, forest, "+1/+1", removed);
        t.battlefield(P1, "Vorinclex, Monstrous Raider");
        let panther = t.battlefield(P0, "Black Panther, Wakandan King");
        add_mana(&mut t, P0, ManaType::C, 3);
        let library = t.library_size(P0);
        t.activate(P0, panther, 0, &[e(forest), e(giant)]).unwrap();
        t.resolve_all();
        assert_eq!((plus1(&t, forest), plus1(&t, giant)), (0, put));
        assert_eq!(t.life(P0), 20 + removed as i32);
        assert_eq!(library - t.library_size(P0), 1);
    }
}
