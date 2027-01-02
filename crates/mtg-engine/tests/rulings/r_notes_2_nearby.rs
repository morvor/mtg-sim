//! Release-note item rulings-notes-2 (Marvel Super Heroes) — situations next to the notes':
//! two of Ultron's tokens at once, Secret Invasion attached to something else later, a second
//! storm, a Villain whose owner is another player, a spell Speedball sends elsewhere.

use crate::r_oct26_1_common::{cast_resolve, e};
use crate::r_s01_common::{attack_with, supported, tokens, with_subtype};
use crate::r_s02_common::destroy;
use crate::r_s04_common::{add_mana, is_creature};
use crate::r_s05_common::{colors, enter};
use crate::r_s06_common::{attached_to, give_control};
use crate::r_s25_common::{cast_new, change_copy_targets, name_now, spell_copies, targets_of};
use crate::r_s26_common::new_tokens;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const FOE: Entity = Entity::Player(P1);

#[test]
fn both_of_two_tokens_ultron_creates_become_creatures() {
    cr!("614.6", "608.2c", "707.2");
    // Parallel Lives: "it creates twice that many of those tokens instead." What the ability
    // says about the token goes for both.
    supported("Ultron, Artificial Malevolence");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Ultron, Artificial Malevolence");
    t.battlefield(P0, "Parallel Lives");
    let before = t.g.battlefield.clone();
    enter(&mut t, P0, "Darksteel Ingot");
    add_mana(&mut t, P0, ManaType::C, 2);
    t.answer_yes(P0, true);
    t.resolve_all();
    let made = new_tokens(&t, P0, &before);
    assert_eq!(made.len(), 2);
    for m in made {
        assert_eq!(name_now(&t, m), "Darksteel Ingot");
        assert!(is_creature(&t, m) && t.obj_now(m).chars.has_subtype("Robot"));
        assert_eq!(t.pt(m), (2, 2));
    }
}

#[test]
fn secret_invasion_moved_to_another_creature_leaves_the_copy_as_it_is() {
    cr!("611.2c", "611.2b", "707.2", "701.3a", "610.3");
    // The creature that was enchanted as the ability resolved stays the copy, whatever the
    // Aura is attached to later, until the Aura leaves the battlefield; then the exiled
    // creature comes back too.
    supported("Secret Invasion");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let giant = t.battlefield(P1, "Hill Giant");
    let aura = cast_new(&mut t, P0, "Secret Invasion", &[e(bears)]);
    t.answer_targets(P0, &[e(giant)]);
    t.resolve();
    t.settle();
    t.resolve_all();
    let aura = t.g.current(aura);
    assert_eq!(name_now(&t, bears), "Hill Giant");
    assert_eq!(t.g.obj(t.g.current(giant)).zone, Zone::Exile);
    t.answer_choose(P0, &[e(elves)]);
    cast_resolve(&mut t, P0, "Aura Graft", &[e(aura)]);
    t.resolve_all();
    assert_eq!(attached_to(&t, aura), Some(e(elves)));
    assert_eq!(name_now(&t, bears), "Hill Giant");
    assert_eq!(name_now(&t, elves), "Llanowar Elves");
    assert_eq!(t.g.obj(t.g.current(giant)).zone, Zone::Exile);
    // The copy leaves: the Aura, on the Elves, stays, and so does the exile.
    destroy(&mut t, bears);
    t.resolve_all();
    assert_eq!(t.g.obj(t.g.current(giant)).zone, Zone::Exile);
    destroy(&mut t, elves);
    t.resolve_all();
    assert!(!t.on_battlefield(aura));
    let back = t.g.current(giant);
    assert_eq!(t.g.obj(back).zone, Zone::Battlefield);
    assert_eq!(t.g.obj(back).controller, P1);
}

#[test]
fn a_spell_with_storm_that_gets_storm_again_is_copied_twice_over() {
    cr!("702.40a", "702.40b", "707.10");
    supported("Storm, Force of Nature");
    let mut t = TestGame::new(2);
    let storm = t.battlefield(P0, "Storm, Force of Nature");
    cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
    cast_resolve(&mut t, P0, "Llanowar Elves", &[]);
    attack_with(&mut t, &[(storm, FOE)]);
    t.advance_to(P0, Step::PostcombatMain);
    let life = t.life(P1);
    assert!(life < 20, "Storm dealt combat damage");
    cast_new(&mut t, P0, "Grapeshot", &[FOE]);
    t.settle();
    assert_eq!(t.stack_len(), 3, "two storm abilities");
    t.resolve();
    assert_eq!(spell_copies(&t).len(), 2);
    t.resolve_all();
    assert_eq!(t.life(P1), life - 5);
}

#[test]
fn a_villain_of_another_players_returns_to_its_owner_as_a_hero() {
    cr!("603.10a", "110.2a", "122.1h", "611.2c", "400.7");
    supported("Thunderbolts Conspiracy");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    let hyde = t.battlefield(P1, "Mister Hyde, Monster Within");
    give_control(&mut t, hyde, P0);
    destroy(&mut t, hyde);
    t.resolve_all();
    let back = t.g.current(hyde);
    let o = t.g.obj(back);
    assert_eq!((o.zone, o.controller), (Zone::Battlefield, P1));
    assert!(o.chars.has_subtype("Hero") && o.chars.has_subtype("Villain"));
    assert_eq!(t.counters(back, "finality"), 1);
    // P0 takes it again; it would die, and is exiled: nothing returns it.
    give_control(&mut t, back, P0);
    destroy(&mut t, back);
    t.resolve_all();
    let gone = t.g.current(back);
    assert_eq!(t.g.obj(gone).zone, Zone::Exile);
    assert!(!t.g.obj(gone).chars.has_subtype("Hero"));
    // With Grafdigger's Cage it stays in the graveyard.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    t.battlefield(P1, "Grafdigger's Cage");
    let hyde = t.battlefield(P0, "Mister Hyde, Monster Within");
    destroy(&mut t, hyde);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Mister Hyde, Monster Within"));
    // A token can't come back.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Thunderbolts Conspiracy");
    let hyde = t.battlefield(P0, "Mole Man, Moloid Master");
    cast_resolve(&mut t, P0, "Multiversal Incursion", &[]);
    let token = with_subtype(&t, P0, "Villain")
        .into_iter()
        .find(|v| *v != hyde)
        .unwrap();
    assert!(tokens(&t, P0).contains(&token));
    destroy(&mut t, token);
    t.resolve_all();
    assert_eq!(with_subtype(&t, P0, "Villain"), vec![hyde]);
}

#[test]
fn speedball_sends_a_spell_only_where_its_controller_could() {
    cr!("115.7d", "115.7a", "603.3");
    // Quarrel: "Target creature you control deals damage equal to its power to target
    // creature an opponent controls." P1 casts it at Speedball; P0 chooses new targets, which
    // must be legal for P1's spell.
    supported("Speedball, New Warrior");
    for foreign in [false, true] {
        let mut t = TestGame::new(2);
        let ball = t.battlefield(P0, "Speedball, New Warrior");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P1, "Hill Giant");
        let wall = t.battlefield(P1, "Wall of Stone");
        t.set_step(P1, Step::PrecombatMain);
        let spell = cast_new(&mut t, P1, "Quarrel", &[e(giant), e(ball)]);
        t.settle();
        assert_eq!(t.stack_len(), 2);
        // P0 would like the Giant to be dealt the damage: not a creature P1's opponent
        // controls.
        let wanted = if foreign {
            [wall, giant]
        } else {
            [wall, bears]
        };
        change_copy_targets(&mut t, P0, &[Some(e(wanted[0])), Some(e(wanted[1]))]);
        t.resolve();
        assert_eq!(t.pt(ball), (4, 4));
        let now = targets_of(&t, spell);
        if foreign {
            assert_ne!(now[1], e(giant));
        } else {
            assert_eq!(now, vec![e(wall), e(bears)], "{}", t.dump_log());
        }
        t.resolve_all();
        assert_eq!(t.obj_now(giant).damage, 0);
        if !foreign {
            assert_eq!(t.obj_now(bears).damage, 0, "the Wall has no power");
        }
    }
}

#[test]
fn taskmaster_is_himself_again_before_he_looks_for_another() {
    cr!("611.2a", "707.2", "603.2b");
    supported("Taskmaster, Mercenary Mimic");
    let mut t = TestGame::new(2);
    let task = t.battlefield(P0, "Taskmaster, Mercenary Mimic");
    let ape = t.battlefield(P1, "Hill Giant");
    let elves = t.battlefield(P1, "Llanowar Elves");
    t.advance_to(P1, Step::PrecombatMain);
    for (turn, (what, pt)) in [(ape, (3, 3)), (elves, (1, 1))].into_iter().enumerate() {
        t.advance_to(P0, Step::Upkeep);
        assert_eq!(t.pt(task), (3, 5), "turn {turn}");
        t.answer_targets(P0, &[e(what)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        assert_eq!(t.pt(task), pt, "{}", t.dump_log());
        assert_eq!(colors(&t, task), t.obj_now(what).chars.colors);
        // All through P1's turn.
        t.advance_to(P1, Step::End);
        assert_eq!(t.pt(task), pt);
        assert_eq!(name_now(&t, task), "Taskmaster, Mercenary Mimic");
    }
}
