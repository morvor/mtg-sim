//! A copy of a spell is neither a card nor a token (CR 108.2, 707.10): "if a card or token
//! would be put into a graveyard from anywhere, exile it instead" (Rest in Peace) and "if a
//! card would ..." (Leyline of the Void) leave it alone. It's put into its owner's graveyard
//! as it finishes resolving, or as it's countered, and ceases to exist there (CR 704.5e).
//! (The weekly comparison with the replacement reference of Dec 26 had a prepare spell's copy
//! exiled by Rest in Peace: its translation took a copy for a token.)

use crate::r_p212_common::back_face;
use crate::r_s01_common::supported;
use crate::r_s06_common::attach_new;
use mtg_engine::object::ObjKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const HADES: &str = "Emet-Selch, Unsundered // Hades, Sorcerer of Eld";

/// How the object left the stack, from the game's log.
fn left_the_stack(t: &TestGame, id: ObjectId) -> String {
    let from = format!("#{} moves Stack -> ", id.0);
    t.dump_log()
        .lines()
        .find_map(|l| l.split_once(&from).map(|(_, to)| to.to_string()))
        .unwrap_or_else(|| panic!("#{} didn't leave the stack:\n{}", id.0, t.dump_log()))
}

#[test]
fn a_copy_of_a_prepare_spell_is_put_into_the_graveyard_with_rest_in_peace() {
    cr!("108.2", "707.10", "723.3c", "704.5e");
    ruling!(
        "Ennis, Debate Moderator",
        "Since copies of prepare spells aren't cards, they won't count for Ennis's last ability."
    );
    for name in [
        "Rest in Peace",
        "Fatehold Chronologist // Peer Review",
        "Ennis, Debate Moderator",
    ] {
        supported(name);
    }
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rest in Peace");
    // "At the beginning of your end step, if one or more cards were put into exile this turn,
    // put a +1/+1 counter on Ennis."
    let ennis = t.battlefield(P0, "Ennis, Debate Moderator");
    // Fatehold Chronologist enters prepared: a copy of Peer Review is in exile, which its
    // controller may cast.
    let bird = t.enter(P0, "Fatehold Chronologist // Peer Review");
    let copy = t.obj_now(bird).prepared.expect("prepared");
    assert!(t.in_exile("Peer Review"));
    t.lands(P0, "Plains", 3);
    let spell = t.cast(P0, copy).go();
    assert_ne!(t.obj(spell).kind, ObjKind::Card);
    assert!(t.g.exile.is_empty());
    // "Create a 2/2 colorless Wizard Soldier creature token named Cadet. Surveil 1." The card
    // stays on top.
    let top = t.library_top(P0, "Island");
    let stays = Answer::Split(vec![top], vec![]);
    t.answer(P0, DecisionKind::Surveil, stays);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Cadet").len(), 1);
    // The copy went to the graveyard, and is gone.
    assert!(left_the_stack(&t, spell).starts_with("Graveyard"));
    assert_eq!(t.graveyard_size(P0), 0);
    assert!(t.g.exile.is_empty());
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert_eq!(t.counters(ennis, "+1/+1"), 0);
}

#[test]
fn copies_of_spells_go_to_the_graveyard_where_cards_are_put_elsewhere_instead() {
    cr!("108.2", "707.10", "707.10a", "704.5e");
    ruling!(
        "Wheel of Sun and Moon",
        "copies of spells that resolve or are countered. They’re not cards, so they’ll go to the graveyard as normal, then cease to exist."
    );
    supported("Twincast");
    // "A card or token", from anywhere, or "a card" (the Leyline and the Wheel); a graveyard,
    // yours, an opponent's or enchanted player's.
    for exiler in [
        "Rest in Peace",
        "Festival of Embers",
        "Necrodominance",
        HADES,
        "Leyline of the Void",
        "Wheel of Sun and Moon",
    ] {
        supported(exiler);
        for counter_it in [false, true] {
            let mut t = TestGame::new(2);
            match exiler {
                "Leyline of the Void" => t.battlefield(P1, exiler),
                "Wheel of Sun and Moon" => attach_new(&mut t, P1, exiler, P0),
                HADES => back_face(&mut t, P0, exiler),
                _ => t.battlefield(P0, exiler),
            };
            // Where the cards go.
            let instead = match exiler {
                "Wheel of Sun and Moon" => "Library",
                _ => "Exile",
            };
            t.lands(P0, "Mountain", 1);
            let shock = t.hand(P0, "Shock");
            let shock = t.cast(P0, shock).target(P1).go();
            t.lands(P0, "Island", 2);
            let twincast = t.hand(P0, "Twincast");
            let twincast = t.cast(P0, twincast).target(Entity::Object(shock)).go();
            t.resolve();
            let copy = *t.g.stack.last().expect("the copy");
            assert_eq!(t.obj(copy).kind, ObjKind::SpellCopy);
            if counter_it {
                t.lands(P1, "Island", 2);
                let counterspell = t.hand(P1, "Counterspell");
                t.cast(P1, counterspell).target(Entity::Object(copy)).go();
            }
            t.resolve_all();
            assert_eq!(t.life(P1), if counter_it { 18 } else { 16 }, "{exiler}");
            for card in [shock, twincast] {
                let to = left_the_stack(&t, card);
                assert!(to.starts_with(instead), "{exiler}: {to}");
            }
            // The copy went to the graveyard and is gone.
            let to = left_the_stack(&t, copy);
            assert!(to.starts_with("Graveyard"), "{exiler}: {to}");
            assert_eq!(t.graveyard_size(P0), 0, "{exiler}");
        }
    }
}
