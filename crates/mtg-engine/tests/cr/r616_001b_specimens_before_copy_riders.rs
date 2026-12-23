//! CR 616.1b, 616.1c, 707.9: an effect that modifies under whose control a permanent enters
//! (Gather Specimens) applies before the permanent's own "enter as a copy", its exceptions
//! and what else the copy effect says ("except it enters with a shield counter on it if you
//! control that creature", "When you do, exile that card", "If you do, ..."). "You" in all of
//! it is the player the permanent enters under.

use crate::r614_audit_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// It's P1's main phase; P0 casts Gather Specimens and it resolves.
fn specimens() -> TestGame {
    let mut t = TestGame::new(2);
    gather_specimens(&mut t);
    t
}

fn gather_specimens(t: &mut TestGame) {
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(t, P0, "Gather Specimens", &[]);
    t.set_step(P1, Step::PrecombatMain);
}

/// The players asked whether to copy something, or what.
fn copiers(t: &TestGame) -> Vec<PlayerId> {
    copiers_since(t, 0)
}

/// Those asked after the first `n` decisions.
fn copiers_since(t: &TestGame, n: usize) -> Vec<PlayerId> {
    let mut asked: Vec<PlayerId> = t
        .asked()
        .iter()
        .skip(n)
        .filter(|(_, d)| matches!(d, Decision::YesNo { .. } | Decision::ChooseEntities { .. }))
        .map(|(p, _)| *p)
        .collect();
    asked.dedup();
    asked
}

#[test]
fn undercover_operative_gets_a_shield_counter_from_a_creature_of_its_new_controllers() {
    cr!("616.1b", "616.1c", "707.9");
    ruling!(
        "Gather Specimens",
        "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters."
    );
    // P1 casts it, P0 gets it: "if you control that creature" is about P0.
    for (copied_controller, shields) in [(P0, 1), (P1, 0)] {
        let mut t = specimens();
        let bears = t.battlefield(copied_controller, "Grizzly Bears");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(bears)]);
        let spy = cast_resolve(&mut t, P1, "Undercover Operative", &[]);
        let spy = t.g.current(spy);
        assert_eq!(controller(&mut t, spy), P0, "{}", t.dump_log());
        assert_eq!(t.obj_now(spy).chars.name.as_str(), "Grizzly Bears");
        assert_eq!(
            t.counters(spy, counters::SHIELD),
            shields,
            "{}",
            t.dump_log()
        );
        assert_eq!(copiers(&t), vec![P0]);
        assert!(replacement_choices(&t).is_empty());
    }
}

#[test]
fn superior_spider_mans_new_controller_chooses_and_exiles_the_card() {
    cr!("616.1b", "616.1c", "603.12", "707.9");
    ruling!(
        "Gather Specimens",
        "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters."
    );
    ruling!(
        "Superior Spider-Man",
        "Treat Superior Spider-Man as though he were the chosen card entering (with the noted exceptions)."
    );
    let mut t = specimens();
    let giant = t.graveyard(P1, "Hill Giant");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(giant)]);
    let spidey = cast(&mut t, P1, "Superior Spider-Man", &[]);
    t.resolve();
    // The "When you do" ability is P0's.
    t.settle();
    let on_stack: Vec<PlayerId> = t.g.stack.iter().map(|o| t.obj_now(*o).controller).collect();
    assert_eq!(on_stack, vec![P0], "{}", t.dump_log());
    t.resolve_all();
    let now = t.g.current(spidey);
    assert_eq!(controller(&mut t, now), P0);
    assert_eq!(t.obj_now(now).chars.name.as_str(), "Superior Spider-Man");
    assert_eq!(t.pt(now), (4, 4));
    assert_eq!(t.zone(t.g.current(giant)), Zone::Exile, "{}", t.dump_log());
    assert_eq!(copiers(&t), vec![P0]);
}

#[test]
fn phyrexian_metamorph_keeps_its_exception_under_gather_specimens() {
    cr!("616.1b", "616.1c", "707.3", "707.9b");
    ruling!(
        "Gather Specimens",
        "If Clone would enter under an opponent's control, you choose which creature it copies as it enters under your control."
    );
    ruling!(
        "Phyrexian Metamorph",
        "If the chosen creature is copying something else (for example, if the chosen creature is a Clone), then your Phyrexian Metamorph enters as whatever the chosen creature copied, except it's also an artifact."
    );
    supported("Clone");
    // P1 has a Clone that's a Grizzly Bears, then casts another Clone and Phyrexian Metamorph
    // with P0's Gather Specimens: P0 has them copy the first Clone.
    for (card, artifact) in [("Clone", false), ("Phyrexian Metamorph", true)] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[obj(bears)]);
        let clone = t.enter(P1, "Clone");
        t.g.exile_object(bears, None);
        assert_eq!(t.obj_now(clone).chars.name.as_str(), "Grizzly Bears");
        gather_specimens(&mut t);
        let before = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[obj(clone)]);
        let m = cast_resolve(&mut t, P1, card, &[]);
        let m = t.g.current(m);
        assert_eq!(controller(&mut t, m), P0, "{}", t.dump_log());
        let types = &t.obj_now(m).chars.card_types;
        assert_eq!(t.obj_now(m).chars.name.as_str(), "Grizzly Bears");
        assert_eq!(types.contains(CardType::Artifact), artifact, "{card}");
        assert!(types.contains(CardType::Creature));
        assert_eq!(copiers_since(&t, before), vec![P0]);
    }
}

#[test]
fn cursed_mirrors_new_controller_chooses_what_it_becomes_a_copy_of() {
    cr!("616.1b", "616.1c", "614.12", "707.9");
    ruling!(
        "Gather Specimens",
        "The Gather Specimens replacement effect is applied before any other replacement effects that would also modify how the creature enters."
    );
    supported("March of the Machines");
    // "As this artifact enters, you may have it become a copy of any creature on the
    // battlefield until end of turn, except it has haste." With March of the Machines the
    // Mirror would enter as a creature, so it enters under P0's control.
    let mut t = specimens();
    t.battlefield(P1, "March of the Machines");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(bears)]);
    let mirror = cast_resolve(&mut t, P1, "Cursed Mirror", &[]);
    let mirror = t.g.current(mirror);
    assert_eq!(controller(&mut t, mirror), P0, "{}", t.dump_log());
    let now = t.obj_now(mirror);
    assert_eq!(now.chars.name.as_str(), "Grizzly Bears");
    assert!(now.has_keyword(keywords::KeywordKind::Haste));
    assert_eq!(copiers(&t), vec![P0]);
}
