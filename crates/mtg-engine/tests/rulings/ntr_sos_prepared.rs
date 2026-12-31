//! Situations of the "Name the Rule" quiz on Secrets of Strixhaven (docs/question-sets/README.md)
//! in our own words: prepared permanents and the copies of their prepare spells.

use crate::ntr_common::*;
use crate::r_s01_common::{attack_with, creatures, stack_library, tapped_lands, tokens};
use crate::r_s06_common::{activate_containing, give_control};
use crate::r_s07_common::cast_methods;
use crate::r_s11_common::spells_copied;
use crate::r_s17_common::name_of;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::designations::become_prepared;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const RESEARCHERS: &str = "Joined Researchers // Secret Rendezvous";
const WRANGLER: &str = "Pigment Wrangler // Striking Palette";

/// `p`'s permanent with a prepare spell, prepared: it and the copy of its prepare spell.
fn prepared(t: &mut TestGame, p: PlayerId, name: &str) -> (ObjectId, ObjectId) {
    let id = t.battlefield(p, name);
    become_prepared(&mut t.g, id);
    t.g.recompute();
    let copy = t.obj(id).prepared.expect("prepared");
    (id, copy)
}

#[test]
fn a_creature_that_enters_prepared_and_is_unprepared_before_its_spell_can_be_cast() {
    cr!("723.3a", "723.3c", "614.1c", "307.1", "704.5e");
    ruling!(
        "Cheerful Osteomancer // Raise Dead",
        "If an effect causes a creature to become unprepared, a prepared creature stops being prepared and the associated copy of its prepare spell in exile ceases to exist."
    );
    question!("name-the-rule", "sos-2");
    const OSTEOMANCER: &str = "Cheerful Osteomancer // Raise Dead";
    for unprepares in [true, false] {
        let mut t = game(&["Living End", OSTEOMANCER, "Biblioplex Tomekeeper"]);
        t.battlefield(P0, "Omniscience");
        // (A creature card for Raise Dead.)
        t.battlefield(P0, "Grizzly Bears");
        let osteomancer = t.graveyard(P0, OSTEOMANCER);
        t.graveyard(P1, "Biblioplex Tomekeeper");
        let end = t.hand(P0, "Living End");
        t.cast(P0, end).method(CastMethod::Free).go();
        t.g.resolve_top();
        // It has the copy as it enters, without an ability.
        let copy = t.obj_now(osteomancer).prepared.expect("prepared");
        assert_eq!(
            (t.zone(copy), name_of(&t, copy)),
            (Zone::Exile, "Raise Dead".into())
        );
        let modes = if unprepares { vec![1] } else { vec![] };
        t.answer(P1, DecisionKind::Modes, Answer::Indices(modes));
        let target = t.g.current(osteomancer);
        t.answer_targets(P1, &[o(target)]);
        t.settle();
        assert_eq!(waiting(&t), usize::from(unprepares));
        // A sorcery can't be cast with the Tomekeeper's ability on the stack.
        add_mana(&mut t, P0, "B");
        assert_eq!(castable(&mut t, P0, copy), !unprepares);
        if unprepares {
            t.resolve();
            assert!(t.obj_now(osteomancer).prepared.is_none());
            assert_eq!(t.zone(copy), Zone::Nowhere);
        }
    }
}

#[test]
fn the_controller_of_a_prepared_permanent_may_cast_the_copy() {
    cr!("723.3a", "723.3c", "611.2b");
    ruling!(
        "Joined Researchers // Secret Rendezvous",
        "Only the current controller of a prepared creature can cast the copy of its prepare spell in exile."
    );
    question!("name-the-rule", "sos-4");
    let mut t = game(&["Goatnap", RESEARCHERS]);
    let researchers = t.battlefield(P1, RESEARCHERS);
    for _ in 0..3 {
        t.hand(P1, "Swamp");
    }
    sorcery(&mut t, P0, "Goatnap", "RCC", &[o(researchers)]);
    t.advance_to(P0, Step::End);
    t.resolve_all();
    let copy = t.obj(researchers).prepared.expect("prepared");
    let who = |t: &mut TestGame, active: PlayerId| {
        [P0, P1].map(|p| {
            t.set_step(active, Step::PrecombatMain);
            add_mana(t, p, "WWC");
            let can = castable(t, p, copy);
            t.g.players[p.idx()].mana_pool = Default::default();
            can
        })
    };
    // Its owner has it back once the turn has ended.
    t.advance_to(P1, Step::PrecombatMain);
    assert_eq!(t.obj(researchers).controller, P1);
    assert_eq!(who(&mut t, P1), [false, true]);
    give_control(&mut t, researchers, P0);
    assert_eq!(t.obj(researchers).prepared, Some(copy));
    assert_eq!(who(&mut t, P0), [true, false]);
    assert_eq!(who(&mut t, P1), [false, false]);
}

#[test]
fn a_countered_copy_of_a_prepare_spell_ceases_to_exist_in_exile() {
    cr!("704.5e", "723.3c", "707.10a", "701.6a");
    ruling!(
        "Harmonized Trio // Brainstorm",
        "While copies of spells in zones other than the stack cease to exist when state-based actions are checked"
    );
    question!("name-the-rule", "sos-6");
    let mut t = game(&["Harmonized Trio // Brainstorm", "Syncopate"]);
    let (trio, copy) = prepared(&mut t, P0, "Harmonized Trio // Brainstorm");
    for _ in 0..2 {
        t.battlefield(P0, "Grizzly Bears");
    }
    let brainstorm = cast_for(&mut t, P0, copy, "U", &[]);
    assert!(t.obj(trio).prepared.is_none());
    let syncopate = t.hand(P1, "Syncopate");
    add_mana(&mut t, P1, "UC");
    t.cast(P1, syncopate).x(1).target(brainstorm).go();
    activate_containing(&mut t, P0, trio, "becomes prepared").unwrap();
    t.resolve();
    let second = t.obj(trio).prepared.expect("prepared again");
    assert_ne!(second, copy);
    let hand = t.hand_size(P0);
    add_mana(&mut t, P0, "C");
    t.answer_yes(P0, false);
    t.g.resolve_top();
    // It's exiled, and gone when state-based actions are checked.
    assert_eq!(t.zone(brainstorm), Zone::Exile);
    t.settle();
    assert_eq!(t.zone(brainstorm), Zone::Nowhere);
    assert_eq!(t.obj(trio).prepared, Some(second));
    assert_eq!(t.zone(second), Zone::Exile);
    assert_eq!((t.hand_size(P0), t.stack_len()), (hand, 0));
}

#[test]
fn colors_spent_on_a_spell_and_on_its_copy() {
    cr!("702.159a", "707.10", "609.4b", "106.1", "704.5f");
    ruling!(
        "Snarl Song",
        "If a spell with a converge ability is copied, no mana was spent to cast the copy"
    );
    question!("name-the-rule", "sos-8");
    const NITA: &str = "Nita, Forum Conciliator";
    let mut t = game(&[NITA, WRANGLER, "Snarl Song"]);
    let nita = t.battlefield(P0, NITA);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let (_, palette) = prepared(&mut t, P0, WRANGLER);
    cast_for(&mut t, P0, palette, "R", &[]);
    t.resolve_all();
    let song = t.graveyard(P1, "Snarl Song");
    add_mana(&mut t, P0, "CC");
    t.answer_choose(P0, &[o(bears)]);
    activate_containing_at(&mut t, P0, nita, "Sacrifice another", &[o(song)]).unwrap();
    t.resolve_all();
    let song = t.g.current(song);
    cast_for(&mut t, P0, song, "WWBBBR", &[]);
    t.settle();
    // Nita's ability, and the one that copies the spell.
    assert_eq!(waiting(&t), 2);
    while waiting(&t) > 0 {
        t.resolve();
    }
    assert_eq!((t.stack_len(), spells_copied(&t)), (2, 1));
    // The copy, for which no mana was spent: its Fractals have no counters and die.
    t.resolve();
    assert_eq!((t.life(P0), tokens(&t, P0).len()), (20, 0));
    // White, black and red; no green mana.
    t.resolve();
    let fractals = tokens(&t, P0);
    assert_eq!((t.life(P0), fractals.len()), (23, 2));
    assert!(fractals.iter().all(|f| t.counters(*f, "+1/+1") == 3));
}

#[test]
fn a_prepared_permanent_whose_copy_effect_ends() {
    cr!("723.2b", "723.3a", "723.3c", "707.2", "514.2");
    ruling!(
        "Encouraging Aviator // Jump",
        "The same is true if a prepared creature becomes a copy of something else"
    );
    question!("name-the-rule", "sos-9");
    const AVIATOR: &str = "Encouraging Aviator // Jump";
    const EMERITUS: &str = "Emeritus of Ideation // Ancestral Recall";
    let mut t = game(&[AVIATOR, EMERITUS, "Fleeting Reflection"]);
    let (aviator, _) = prepared(&mut t, P0, AVIATOR);
    let emeritus = t.battlefield(P0, EMERITUS);
    respond(
        &mut t,
        P0,
        "Fleeting Reflection",
        "UC",
        &[o(emeritus), o(aviator)],
    );
    assert_eq!(name_of(&t, emeritus), "Encouraging Aviator");
    // Being a copy of a prepared permanent doesn't make it prepared.
    assert!(t.obj(emeritus).prepared.is_none());
    attack_with(&mut t, &[(emeritus, P1.into())]);
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    let copy = t.obj(emeritus).prepared.expect("prepared");
    assert_eq!(name_of(&t, copy), "Jump");
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(name_of(&t, emeritus), "Emeritus of Ideation");
    assert_eq!(t.obj(emeritus).prepared, Some(copy));
    assert_eq!(
        (t.zone(copy), name_of(&t, copy)),
        (Zone::Exile, "Jump".into())
    );
    add_mana(&mut t, P0, "U");
    assert!(!cast_methods(&mut t, P0, copy).is_empty());
    let bears = t.battlefield(P1, "Grizzly Bears");
    cast_for(&mut t, P0, copy, "", &[o(bears)]);
    t.resolve_all();
    assert!(has(
        &mut t,
        bears,
        mtg_engine::keywords::KeywordKind::Flying
    ));
    assert!(t.obj(emeritus).prepared.is_none());
}

#[test]
fn a_countered_sorcery_is_copied_from_last_known_information() {
    cr!("603.7", "608.2h", "707.10", "701.6a", "701.21a", "701.23a");
    question!("name-the-rule", "sos-13");
    let mut t = game(&[WRANGLER, "Planar Engineering", "Brush Off"]);
    let (_, palette) = prepared(&mut t, P0, WRANGLER);
    let forests = t.lands(P0, "Forest", 2);
    cast_for(&mut t, P0, palette, "R", &[]);
    t.resolve_all();
    let found = stack_library(&mut t, P0, &["Island"; 4]);
    let engineering = t.hand(P0, "Planar Engineering");
    let spell = cast_for(&mut t, P0, engineering, "GCCC", &[]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    respond(&mut t, P1, "Brush Off", "UC", &[o(spell)]);
    assert!(t.in_graveyard(P0, "Planar Engineering"));
    t.resolve();
    // A copy is made, and nothing is sacrificed for that.
    assert_eq!((t.stack_len(), spells_copied(&t)), (1, 1));
    assert!(forests.iter().all(|f| t.on_battlefield(*f)));
    let cards: Vec<Entity> = found.iter().map(|c| o(*c)).collect();
    t.answer_choose(P0, &[o(forests[0]), o(forests[1])]);
    t.answer_choose(P0, &cards);
    t.resolve_all();
    assert!(forests.iter().all(|f| !t.on_battlefield(*f)));
    assert!(found.iter().all(|c| t.on_battlefield(*c)));
    assert_eq!(tapped_lands(&t, P0), 4);
    assert_eq!(creatures(&t, P0).len(), 1);
}
