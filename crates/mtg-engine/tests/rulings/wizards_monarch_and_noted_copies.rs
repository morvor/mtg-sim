//! Who becomes the monarch when the monarch leaves the game, and where the copy of a noted card
//! is made: what Wizards' rules team answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::supported;
use crate::wizards_common::*;
use mtg_engine::decision::{Action, Answer};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P3: PlayerId = PlayerId(3);

/// Jared Carthalion, True Heir ("When Jared Carthalion enters, target opponent becomes the monarch.
/// You can't become the monarch this turn.") enters under each of `jareds` in turn, each for P1,
/// during `active`'s turn. Then P1 concedes.
fn p1_the_monarch_concedes(
    players: usize,
    active: PlayerId,
    jareds: &[PlayerId],
) -> Option<PlayerId> {
    supported("Jared Carthalion, True Heir");
    let mut t = game_of(players);
    t.set_step(active, Step::PrecombatMain);
    for p in jareds {
        t.answer_targets(*p, &[pl(P1)]);
        t.enter(*p, "Jared Carthalion, True Heir");
        t.resolve_all();
    }
    if jareds.is_empty() {
        t.g.monarch = Some(P1);
    }
    assert_eq!(t.g.monarch, Some(P1));
    t.take_action(P1, Action::Concede);
    t.settle();
    t.g.monarch
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lyyfndvqa222 (Matt Tabak, Sept 16, 2025):
/// the active player can't become the monarch this turn as the monarch leaves the game, so "the next
/// player in turn order who can be the monarch becomes the monarch".
#[test]
fn the_next_player_who_can_becomes_the_monarch() {
    cr!("726.4", "800.4a");
    interp!("monarch-left-to-the-next-player-who-can");
    ruling!(
        "Jared Carthalion, True Heir",
        "Once an effect makes one player the monarch, the game will have exactly one monarch"
    );
    assert_eq!(p1_the_monarch_concedes(4, P0, &[P0]), Some(P2));
    // P2 can't either.
    assert_eq!(p1_the_monarch_concedes(4, P0, &[P2, P0]), Some(P3));
    // No player left can.
    assert_eq!(p1_the_monarch_concedes(3, P0, &[P2, P0]), None);
    // The active player can: they do.
    assert_eq!(p1_the_monarch_concedes(4, P0, &[]), Some(P0));
}

/// As the active player leaves, "the next player in turn order who can become the monarch" does
/// (CR 726.4): here not P2, whose Jared Carthalion, True Heir made P1 the monarch this turn.
#[test]
fn the_active_player_leaving_passes_over_one_who_cant_be_the_monarch() {
    cr!("726.4");
    assert_eq!(p1_the_monarch_concedes(4, P1, &[P2]), Some(P3));
    assert_eq!(p1_the_monarch_concedes(4, P1, &[]), Some(P2));
}

/// Magar of the Magic Strings has put `name` from P0's graveyard onto the battlefield face down, and
/// it's P0's next precombat main phase. With Grafdigger's Cage on P1's side if `cage`.
fn noted(name: &str, cage: bool) -> (TestGame, ObjectId) {
    supported("Magar of the Magic Strings");
    supported(name);
    let mut t = game_of(2);
    if cage {
        t.battlefield(P1, "Grafdigger's Cage");
    }
    let magar = t.battlefield(P0, "Magar of the Magic Strings");
    let card = t.graveyard(P0, name);
    rich(&mut t, P0);
    t.activate(P0, magar, 0, &[obj(card)]).unwrap();
    t.resolve_all();
    let card = t.g.current(card);
    assert!(t.on_battlefield(card) && t.obj(card).face_down);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    (t, card)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lo4ybiaee22h (Matt Tabak, May 1, 2025): "The
/// copy appears in the graveyard and is cast from there." So the copy of Ignite the Future ("If this
/// spell was cast from a graveyard, you may play cards this way without paying their mana costs.") was.
#[test]
fn the_copy_of_a_noted_card_is_cast_from_the_graveyard() {
    cr!("707.14", "707.12");
    interp!("copy-of-a-noted-card-is-made-in-the-graveyard");
    let (mut t, card) = noted("Ignite the Future", false);
    for name in ["Grizzly Bears", "Island", "Island"] {
        t.library_top(P0, name);
    }
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.attack(&[(card, pl(P1))], &[]);
    t.advance_to(P0, Step::PostcombatMain);
    let bears: Vec<ObjectId> = (t.g.exile.iter().copied())
        .filter(|o| t.obj(*o).chars.name == "Grizzly Bears")
        .collect();
    assert_eq!(bears.len(), 1, "{}", t.dump_log());
    no_mana(&mut t, P0);
    t.cast(P0, bears[0]).method(CastMethod::Free).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1);
}

/// The same post: under Grafdigger's Cage ("Players can't cast spells from graveyards or libraries.")
/// the copy can't be cast; it ceases to exist, and no card is left behind in the graveyard. Garth
/// One-Eye's copy is made outside the game (CR 707.13), and can.
#[test]
fn the_copy_of_a_noted_card_cant_be_cast_under_grafdiggers_cage() {
    cr!("707.14", "707.13", "704.5e", "101.2");
    interp!("copy-of-a-noted-card-is-made-in-the-graveyard");
    for cage in [false, true] {
        let (mut t, card) = noted("Lightning Bolt", cage);
        let graveyard = t.graveyard_size(P0);
        t.answer_yes(P0, true);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[pl(P1)]);
        t.attack(&[(card, pl(P1))], &[]);
        assert_eq!(t.life(P1), if cage { 17 } else { 14 }, "{}", t.dump_log());
        assert_eq!(t.graveyard_size(P0), graveyard);
        assert!(t.on_battlefield(card));
    }
    let mut t = game_of(2);
    t.battlefield(P1, "Grafdigger's Cage");
    let garth = t.battlefield(P0, "Garth One-Eye");
    t.answer(P0, DecisionKind::Option, Answer::Index(5));
    t.answer_yes(P0, true);
    t.activate(P0, garth, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Black Lotus").len(), 1);
}

/// The copy may be made and not cast: it ceases to exist, and the graveyard is as it was.
#[test]
fn a_copy_of_a_noted_card_that_isnt_cast_ceases_to_exist() {
    cr!("707.14", "704.5e");
    interp!("copy-of-a-noted-card-is-made-in-the-graveyard");
    let (mut t, card) = noted("Lightning Bolt", false);
    let graveyard = t.graveyard_size(P0);
    t.answer_yes(P0, true);
    t.answer_yes(P0, false);
    t.attack(&[(card, pl(P1))], &[]);
    assert_eq!((t.life(P1), t.graveyard_size(P0)), (17, graveyard));
    let copies = t.g.objects.iter().filter(|o| {
        o.kind == object::ObjKind::CardCopy && o.next.is_none() && o.zone != object::Zone::Nowhere
    });
    assert_eq!(copies.count(), 0);
}
