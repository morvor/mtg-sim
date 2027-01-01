//! Which spells and abilities group cards or permanents into piles or have a player guess, for The
//! Celestial Toymaker ("At the beginning of each end step, each opponent loses 2 life for each spell
//! or ability that caused one or more players to guess or to group cards or permanents into a pile
//! this turn."): what Wizards' rules team answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::supported;
use crate::r_s02_common::destroy;
use crate::r_s25_common::cast_new;
use crate::wizards_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn toymaker() -> TestGame {
    supported("The Celestial Toymaker");
    let mut t = game_of(2);
    t.battlefield(P0, "The Celestial Toymaker");
    t
}

/// The life P1 loses in this turn's end step.
fn lost_at_the_end_step(t: &mut TestGame) -> i32 {
    let active = t.g.turn.active;
    let before = t.life(P1);
    t.advance_to(active, Step::End);
    t.resolve_all();
    before - t.life(P1)
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m4bxtifvh22r (Matt Tabak, Oct 28, 2025): piles
/// with nothing in them don't count: "you still need cards or permanents for the Toymaker to care".
/// One empty pile beside another that isn't is fine (CR 700.3d).
#[test]
fn nothing_in_empty_piles_was_grouped() {
    cr!("700.3", "700.3d");
    interp!("nothing-in-empty-piles-isnt-grouped-into-a-pile");
    for name in ["Fact or Fiction", "Fight or Flight", "Raging River"] {
        supported(name);
    }
    for some in [false, true] {
        let life = if some { 2 } else { 0 };
        // Cards.
        let mut t = toymaker();
        t.g.players[0].library.clear();
        if some {
            t.library_top(P0, "Island");
        }
        cast_new(&mut t, P0, "Fact or Fiction", &[]);
        t.resolve_all();
        assert_eq!(lost_at_the_end_step(&mut t), life, "Fact or Fiction");
        // P1's creatures, at the beginning of combat in P1's turn.
        let mut t = toymaker();
        t.battlefield(P0, "Fight or Flight");
        if some {
            t.battlefield(P1, "Grizzly Bears");
        }
        t.advance_to(P1, Step::PrecombatMain);
        assert_eq!(lost_at_the_end_step(&mut t), life, "Fight or Flight");
        // The defending player's creatures without flying.
        let mut t = toymaker();
        t.battlefield(P0, "Raging River");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P1, if some { "Hill Giant" } else { "Serra Angel" });
        t.attack(&[(bears, pl(P1))], &[]);
        assert_eq!(lost_at_the_end_step(&mut t), life, "Raging River");
    }
}

/// The same for Camouflage, if the defending player puts no creature into a pile.
#[test]
fn camouflage_with_every_pile_empty_grouped_nothing() {
    cr!("700.3", "509.1");
    interp!("nothing-in-empty-piles-isnt-grouped-into-a-pile");
    for some in [false, true] {
        let mut t = toymaker();
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P1, "Wall of Stone");
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(bears, pl(P1))]),
        );
        t.advance_to(P0, Step::DeclareAttackers);
        cast_new(&mut t, P0, "Camouflage", &[]);
        t.resolve_all();
        t.answer(P1, DecisionKind::Option, Answer::Index(usize::from(some)));
        t.advance_to(P0, Step::EndOfCombat);
        assert_eq!(t.life(P1), if some { 20 } else { 18 });
        assert_eq!(lost_at_the_end_step(&mut t), if some { 2 } else { 0 });
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lklp2ynurs2n (Matt Tabak, Mar 17, 2025), about
/// Become Anonymous and Triumph of Saint Katherine: "If there's a pile involved, the Toymaker cares
/// about it." So did https://bsky.app/profile/wotcmatt.bsky.social/post/3m4tdm6fgh225 (Nov 4, 2025)
/// for Mangara's Tome, and .../post/3n5525w26nc2f (Dec 20, 2026) for Triumph of Saint Katherine.
#[test]
fn a_single_face_down_pile_is_a_pile() {
    cr!("700.3");
    interp!("nothing-in-empty-piles-isnt-grouped-into-a-pile");
    ruling!(
        "Triumph of Saint Katherine",
        "If you have fewer than six cards in your library"
    );
    for name in [
        "Triumph of Saint Katherine",
        "Mangara's Tome",
        "Become Anonymous",
        "Ghastly Conscription",
    ] {
        supported(name);
    }
    for cards in [5, 6] {
        let mut t = toymaker();
        t.g.players[0].library.clear();
        islands_on_top(&mut t, P0, cards);
        let triumph = t.battlefield(P0, "Triumph of Saint Katherine");
        destroy(&mut t, triumph);
        t.resolve_all();
        assert_eq!(t.library_size(P0), if cards == 6 { 7 } else { 5 });
        assert_eq!(
            lost_at_the_end_step(&mut t),
            if cards == 6 { 2 } else { 0 },
            "{cards} cards"
        );
    }
    let mut t = toymaker();
    t.enter(P0, "Mangara's Tome");
    t.resolve_all();
    assert_eq!(lost_at_the_end_step(&mut t), 2, "Mangara's Tome");

    let mut t = toymaker();
    let bears = t.battlefield(P0, "Grizzly Bears");
    islands_on_top(&mut t, P0, 2);
    cast_new(&mut t, P0, "Become Anonymous", &[obj(bears)]);
    t.resolve_all();
    assert_eq!(lost_at_the_end_step(&mut t), 2, "Become Anonymous");

    for creature in [false, true] {
        let mut t = toymaker();
        t.graveyard(P0, if creature { "Grizzly Bears" } else { "Island" });
        cast_new(&mut t, P0, "Ghastly Conscription", &[pl(P0)]);
        t.resolve_all();
        let life = if creature { 2 } else { 0 };
        assert_eq!(lost_at_the_end_step(&mut t), life, "Ghastly Conscription");
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lqq5sgtht22u (Matt Tabak, June 3, 2025): a
/// spell that moves a few objects together without the word "pile" groups none into one.
#[test]
fn exiling_two_permanents_together_makes_no_pile() {
    cr!("700.3");
    interp!("nothing-in-empty-piles-isnt-grouped-into-a-pile");
    let mut t = toymaker();
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let flicker = t.hand(P0, "Ghostly Flicker");
    rich(&mut t, P0);
    t.cast(P0, flicker).targets(&[obj(bears), obj(giant)]).go();
    t.resolve_all();
    assert!(t.g.current(bears) != bears);
    assert_eq!(lost_at_the_end_step(&mut t), 0);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lklp2ynurs2n (Matt Tabak, Mar 17, 2025): "Coin
/// flips are not guesses." Calling one (CR 705.2) isn't what Liar's Pendulum asks for ("Target opponent
/// guesses whether a card with that name is in your hand.").
#[test]
fn calling_a_coin_flip_is_no_guess() {
    cr!("705.2");
    supported("Stitch in Time");
    supported("Liar's Pendulum");
    let mut t = toymaker();
    cast_new(&mut t, P0, "Stitch in Time", &[]);
    t.resolve_all();
    assert_eq!(lost_at_the_end_step(&mut t), 0);
    let mut t = toymaker();
    let pendulum = t.battlefield(P0, "Liar's Pendulum");
    rich(&mut t, P0);
    t.activate(P0, pendulum, 0, &[pl(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(lost_at_the_end_step(&mut t), 2);
}
