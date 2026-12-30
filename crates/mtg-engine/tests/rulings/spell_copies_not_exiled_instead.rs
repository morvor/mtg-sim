//! A copy of a spell is neither a card nor a token (CR 108.2, 707.10): "if a card or token
//! would be put into a graveyard from anywhere, exile it instead" (Rest in Peace) and "if a
//! card would ..." (Leyline of the Void) leave it alone. It's put into its owner's graveyard
//! as it finishes resolving, or as it's countered, and ceases to exist there (CR 704.5e).
//! (The weekly comparison with the replacement reference of Dec 26 had a prepare spell's copy
//! exiled by Rest in Peace: its translation took a copy for a token.)

use crate::r_s01_common::supported;
use mtg_engine::object::ObjKind;
use mtg_engine::testing::*;
use mtg_engine::*;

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
    cr!("108.2", "707.10", "723.3d", "704.5e");
    ruling!(
        "Ennis, Debate Moderator",
        "Since copies of prepare spells aren't cards"
    );
    supported("Rest in Peace");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Rest in Peace");
    // Fatehold Chronologist enters prepared: its controller may cast a copy of Peer Review.
    let bird = t.enter(P0, "Fatehold Chronologist // Peer Review");
    let copy = t.obj_now(bird).prepared.expect("prepared");
    t.lands(P0, "Plains", 5);
    t.lands(P0, "Island", 5);
    let spell = t.cast(P0, copy).go();
    assert_ne!(t.obj(spell).kind, ObjKind::Card);
    let exiled = t.g.exile.len();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Cadet").len(), 1);
    assert!(left_the_stack(&t, spell).starts_with("Graveyard"));
    // It's gone; only the card the surveil may have put into the graveyard is in exile.
    assert_eq!(t.graveyard_size(P0), 0);
    assert!(!t.in_exile("Peer Review"));
    assert!(t.g.exile.len() <= exiled + 1);
}

#[test]
fn copies_of_spells_go_to_the_graveyard_where_cards_are_exiled_instead() {
    cr!("108.2", "707.10", "707.10a", "704.5e");
    ruling!(
        "Wheel of Sun and Moon",
        "copies of spells that resolve or are countered"
    );
    supported("Twincast");
    for exiler in [
        "Rest in Peace",
        "Leyline of the Void",
        "Festival of Embers",
        "Necrodominance",
    ] {
        supported(exiler);
        for counter_it in [false, true] {
            let mut t = TestGame::new(2);
            // (The last two are about their controller's graveyard, the Leyline about an
            // opponent's.)
            let whose = if exiler == "Leyline of the Void" {
                P1
            } else {
                P0
            };
            t.battlefield(whose, exiler);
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
            // The cards are exiled; the copy went to the graveyard and is gone.
            assert!(left_the_stack(&t, shock).starts_with("Exile"), "{exiler}");
            assert!(
                left_the_stack(&t, twincast).starts_with("Exile"),
                "{exiler}"
            );
            assert!(
                left_the_stack(&t, copy).starts_with("Graveyard"),
                "{exiler}"
            );
            assert_eq!(t.graveyard_size(P0), 0, "{exiler}");
        }
    }
}
