//! CR 608.2c, 603.12: "if you do" and "when you do" after an instruction that puts or
//! removes counters: whether it did, and how many times it did (the `resolve.rs` fresh
//! mutation sample of mutation-2; no card in the pool has these wordings, so the cards are
//! custom ones with compiled text). CR 400.7: counters aren't put on a creature that left
//! the battlefield before its ability resolved (Captain Marvel, Apex Avenger; Bold
//! Plagiarist).

use crate::r506_common::custom_card;
use crate::r601_audit_common::supported;
use mtg_engine::events::MoveCause;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Puts the custom card `text` onto the battlefield under P0's control, as entering.
fn enter_custom(t: &mut TestGame, name: &str, text: &str) -> ObjectId {
    let c = custom_card(name, "Creature — Human Soldier", Some((1, 1)), text);
    let id = t.custom(P0, c, Zone::Graveyard(P0));
    t.g.move_object(id, Zone::Battlefield, MoveCause::Effect, Some(P0));
    t.g.current(id)
}

#[test]
fn putting_counters_on_several_creatures_triggers_when_you_do_once() {
    // One instruction putting a counter on each of three creatures is one event: the
    // reflexive ability triggers once, not once for each creature (or each counter).
    cr!("603.12", "603.12a");
    interp!("reflexive-per-counters-put");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let banner = enter_custom(
        &mut t,
        "Rallying Banneret",
        "When this creature enters, put a +1/+1 counter on each creature you control. When you do, you gain 1 life.",
    );
    t.resolve_all();
    for c in [bears, giant, banner] {
        assert_eq!(t.counters(c, "+1/+1"), 1);
    }
    assert_eq!(t.life(P0), 21, "the reflexive ability triggered once");
}

#[test]
fn if_you_do_after_removing_up_to_two_counters_holds_for_none_chosen() {
    // Zero is a number P0 may choose (CR 107.1c), so P0, having said yes, did it (as Sanctum
    // of Calm Waters' ruling has a player draw zero cards and then discard one). Saying no
    // isn't doing it, and neither is a yes about a creature that's gone.
    cr!("107.1c", "608.2c", "400.7");
    interp!("if-you-do-any-number-removed");
    // "Any number ... from among creatures you control" is Galloping Lizrog's wording.
    let from_it = "At the beginning of your upkeep, you may remove up to two +1/+1 counters from this creature. If you do, you gain 3 life.";
    let from_among = "At the beginning of your upkeep, you may remove any number of +1/+1 counters from among creatures you control. If you do, you gain 3 life.";
    for (text, yes, removed) in [
        (from_it, true, 2u32),
        (from_it, true, 0),
        (from_it, false, 0),
        (from_among, true, 1),
        (from_among, true, 0),
        (from_among, false, 0),
    ] {
        let mut t = TestGame::new(2);
        let c = custom_card("Draining Husk", "Creature — Construct", Some((1, 1)), text);
        let husk = t.custom(P0, c, Zone::Battlefield);
        t.g.add_counters(obj(husk), "+1/+1", 2, None);
        t.g.recompute();
        // P1's turn, then P0's upkeep: P0 chooses to remove counters, `removed` of them.
        t.advance_to(P1, Step::Upkeep);
        t.answer_yes(P0, yes);
        t.answer(P0, DecisionKind::Number, Answer::Number(i64::from(removed)));
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        assert_eq!(t.counters(husk, "+1/+1"), 2 - removed, "{removed} removed");
        assert_eq!(
            t.life(P0),
            if yes { 23 } else { 20 },
            "{yes}, {removed} removed: P0 did if they said yes, and then gains 3 life"
        );
    }
    // The creature left the battlefield with the ability on the stack: there's nothing to
    // remove counters from (CR 400.7), so a yes does nothing.
    let mut t = TestGame::new(2);
    let c = custom_card(
        "Draining Husk",
        "Creature — Construct",
        Some((1, 1)),
        from_it,
    );
    let husk = t.custom(P0, c, Zone::Battlefield);
    t.g.add_counters(obj(husk), "+1/+1", 2, None);
    t.advance_to(P1, Step::Upkeep);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.g.move_object(husk, Zone::Graveyard(P0), MoveCause::Effect, None);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
}

#[test]
fn if_you_do_after_putting_the_same_counters_follows_whether_any_were_put() {
    // A creature gone before its ability resolves is a new object (CR 400.7): nothing is
    // put on it, so P0 didn't.
    cr!("608.2c", "122.6", "400.7");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let mimic = t.custom(
            P0,
            custom_card(
                "Mimicking Squire",
                "Creature — Human Soldier",
                Some((1, 1)),
                "Whenever you put one or more counters on another creature, you may put the same number and kind of counters on this creature. If you do, you gain 1 life.",
            ),
            Zone::Battlefield,
        );
        let rod = t.custom(
            P0,
            custom_card(
                "Growth Rod",
                "Artifact",
                None,
                "{0}: Put a +1/+1 counter on target creature.",
            ),
            Zone::Battlefield,
        );
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.activate(P0, rod, 0, &[obj(bears)]).expect("activated");
        t.resolve();
        assert_eq!(t.stack_len(), 1, "the Squire's ability triggered");
        if gone {
            t.g.move_object(mimic, Zone::Graveyard(P0), MoveCause::Effect, Some(P0));
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        assert_eq!(t.counters(bears, "+1/+1"), 1);
        let squire = t.g.current(mimic);
        assert_eq!(
            t.counters(squire, "+1/+1"),
            u32::from(!gone),
            "gone: {gone}"
        );
        assert_eq!(
            t.life(P0),
            if gone { 20 } else { 21 },
            "gone: {gone}: P0 did only if a counter was put, and then gains 1 life"
        );
    }
}

/// Captain Marvel, Apex Avenger's and Bold Plagiarist's abilities put the same counters on
/// the creature itself. Gone before the ability resolves, it's a new object (CR 400.7) and
/// nothing is put on it. (Until the review of mutation-2's resolve.rs sample the engine
/// tried to put them on the object that had left, which a debug build rejects.)
#[test]
fn the_same_counters_arent_put_on_a_creature_gone_before_its_ability_resolves() {
    cr!("400.7", "122.6");
    // (name, its controller, the player who puts a counter on their Grizzly Bears)
    for (name, owner, putter) in [
        // "Whenever you put one or more counters on another creature, if it's not a Kree,
        // you may put the same number and kind of counters on Captain Marvel."
        ("Captain Marvel, Apex Avenger", P0, P0),
        // "Whenever an opponent puts one or more counters on a creature they control, they
        // put the same number and kind of counters on this creature."
        ("Bold Plagiarist", P0, P1),
    ] {
        supported(name);
        let mut t = TestGame::new(2);
        let copier = t.battlefield(owner, name);
        let bears = t.battlefield(putter, "Grizzly Bears");
        t.lands(putter, "Forest", 1);
        t.set_step(putter, Step::PrecombatMain);
        let growth = t.hand(putter, "Battlegrowth");
        t.cast(putter, growth).target(bears).go();
        t.resolve();
        assert_eq!(t.stack_len(), 1, "{name}: its ability triggered");
        t.g.move_object(
            copier,
            Zone::Graveyard(owner),
            MoveCause::Effect,
            Some(owner),
        );
        t.answer_yes(owner, true);
        t.resolve_all();
        assert!(t.g.stack.is_empty(), "{name}");
        assert_eq!(t.counters(bears, "+1/+1"), 1, "{name}");
        let card = t.g.current(copier);
        assert_eq!(
            t.counters(card, "+1/+1"),
            0,
            "{name}: nothing put on the card"
        );
    }
}
