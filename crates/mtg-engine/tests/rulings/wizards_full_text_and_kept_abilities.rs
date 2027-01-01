//! Abilities a permanent has from a card somewhere else, and their limits and choices: Volrath's
//! Shapeshifter and Koh, the Face Stealer. What Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::supported;
use crate::r_s02_common::{can_cast, destroy};
use crate::r_s06_common::activate_containing;
use crate::wizards_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const SHAPESHIFTER: &str = "Volrath's Shapeshifter";

/// Whether P0 can activate Wall of Roots's ability ("Put a -0/-1 counter on this creature: Add {G}.
/// Activate only once each turn.") of `id` now, doing so.
fn use_roots(t: &mut TestGame, id: ObjectId) -> bool {
    activate_containing(t, P0, id, "Add {G}").is_ok()
}

/// P0 pays {2} for the Shapeshifter to discard `card`.
fn discard(t: &mut TestGame, id: ObjectId, card: ObjectId) {
    rich(t, P0);
    t.answer_choose(P0, &[obj(card)]);
    activate_containing(t, P0, id, "Discard a card").unwrap();
    t.resolve_all();
    t.recompute();
    assert_eq!(t.g.player(P0).graveyard.last(), Some(&t.g.current(card)));
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3me2xekzf6c2i (Jess Dunks, Feb 4, 2026): another
/// Wall of Roots on top, or the same one after it was on the battlefield and died: "those are
/// different objects and it should have those abilities", new ones, not yet activated this turn.
#[test]
fn volraths_shapeshifter_has_new_abilities_from_another_object() {
    cr!("602.5c", "612.6", "400.7");
    interp!("full-text-of-another-card-gives-new-abilities");
    supported(SHAPESHIFTER);
    supported("Wall of Roots");
    // Another card.
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Wall of Roots");
    t.recompute();
    assert!(use_roots(&mut t, s));
    assert!(!use_roots(&mut t, s));
    let second = t.hand(P0, "Wall of Roots");
    discard(&mut t, s, second);
    assert!(use_roots(&mut t, s));
    assert!(!use_roots(&mut t, s));
    assert_eq!((t.counters(s, "-0/-1"), t.pt(s)), (2, (0, 3)));
    // The same card, a new object. (With a card beneath it, so that the Shapeshifter, with its
    // -0/-1 counter, survives while the Wall is gone.)
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Grizzly Bears");
    let wall = t.graveyard(P0, "Wall of Roots");
    t.recompute();
    assert!(use_roots(&mut t, s));
    t.g.move_object(wall, Zone::Battlefield, MoveCause::Effect, None);
    t.settle();
    destroy(&mut t, wall);
    assert!(t.in_graveyard(P0, "Wall of Roots"));
    t.recompute();
    assert!(use_roots(&mut t, s));
    assert!(!use_roots(&mut t, s));
}

/// The same card on top again, after another one: the post and
/// https://bsky.app/profile/wotcjess.bsky.social/post/3me3fl3nu4c23 (Feb 5, 2026) leave it open ("I
/// don't think the rules cover very well whether that's the "same ability" or a new ability"). The
/// engine treats it as the same one.
#[test]
fn volraths_shapeshifter_has_the_same_abilities_from_the_same_object_again() {
    cr!("602.5c", "612.6");
    interp!("full-text-of-another-card-gives-new-abilities");
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Wall of Roots");
    t.recompute();
    assert!(use_roots(&mut t, s));
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.recompute();
    assert_eq!(t.obj_now(s).chars.name, "Grizzly Bears");
    t.g.exile_object(bears, None);
    t.recompute();
    assert_eq!(t.obj_now(s).chars.name, "Wall of Roots");
    assert!(!use_roots(&mut t, s));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbcom5m5wv2m (Matt Tabak, Nov 19, 2024): it
/// entered with a Meddling Mage ("As this creature enters, choose a nonland card name. Spells with the
/// chosen name can't be cast.") on top, and a name was chosen; with another Mage on top, "no card was
/// named for the new instance". (With the first one on top again the name holds, as the same card's
/// abilities are the same.)
#[test]
fn volraths_shapeshifter_has_no_name_chosen_for_another_meddling_mage() {
    cr!("607.2d", "607.5a", "612.6");
    interp!("full-text-of-another-card-gives-new-abilities");
    supported("Meddling Mage");
    let mut t = game_of(2);
    t.graveyard(P0, "Meddling Mage");
    let name = Answer::Text("Lightning Bolt".into());
    t.answer(P0, DecisionKind::Name, name);
    let s = t.enter(P0, SHAPESHIFTER);
    t.settle();
    assert_eq!(t.obj_now(s).chars.name, "Meddling Mage");
    rich(&mut t, P1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let castable = |t: &mut TestGame| can_cast(t, P1, bolt, CastMethod::Normal);
    assert!(!castable(&mut t));
    let second = t.hand(P0, "Meddling Mage");
    discard(&mut t, s, second);
    assert_eq!(t.obj_now(s).chars.name, "Meddling Mage");
    assert!(castable(&mut t));
    let second = t.g.current(second);
    t.g.exile_object(second, None);
    assert!(!castable(&mut t));
}

/// Koh, the Face Stealer ("Pay 1 life: Choose a creature card exiled with Koh. Koh has all activated
/// and triggered abilities of the last chosen card.") with the cards named exiled.
fn koh(exiled: &[&str]) -> (TestGame, ObjectId, Vec<ObjectId>) {
    supported("Koh, the Face Stealer");
    let mut t = game_of(2);
    let koh = t.battlefield(P0, "Koh, the Face Stealer");
    let mut cards = Vec::new();
    for name in exiled {
        supported(name);
        let c = t.battlefield(P1, name);
        t.answer_yes(P0, true);
        t.g.destroy(c, None);
        t.resolve_all();
        let c = t.g.current(c);
        assert_eq!(t.zone(c), Zone::Exile);
        cards.push(c);
    }
    rich(&mut t, P0);
    (t, koh, cards)
}

fn choose_face(t: &mut TestGame, koh: ObjectId, card: ObjectId) {
    t.answer_choose(P0, &[obj(card)]);
    activate_containing(t, P0, koh, "Choose a creature card exiled").unwrap();
    t.resolve_all();
    t.recompute();
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m6kieomwks2b (Matt Tabak, Nov 26, 2025):
/// "choosing the same creature doesn't give you new instances of abilities, even if you choose a
/// different creature in between."
#[test]
fn koh_choosing_a_card_again_has_the_same_abilities() {
    cr!("602.5c", "702.177a");
    interp!("abilities-of-a-card-chosen-again-are-the-same");
    let (mut t, koh, cards) = koh(&["Greenbelt Guardian", "Grizzly Bears"]);
    // "Exhaust — {3}{G}: Put three +1/+1 counters on this creature."
    let exhaust = |t: &mut TestGame| {
        let ok = activate_containing(t, P0, koh, "three +1/+1 counters").is_ok();
        t.resolve_all();
        ok
    };
    choose_face(&mut t, koh, cards[0]);
    assert!(exhaust(&mut t));
    assert!(!exhaust(&mut t));
    choose_face(&mut t, koh, cards[1]);
    choose_face(&mut t, koh, cards[0]);
    assert!(!exhaust(&mut t));
    assert_eq!(t.counters(koh, "+1/+1"), 3);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wbgvfgkk2z (Matt Tabak, Nov 18, 2025): two
/// cards of the same name have two abilities ("Activate only during your turn and only once each
/// turn."), each usable once.
#[test]
fn koh_has_the_ability_of_each_of_two_cards_with_one_name() {
    cr!("602.5c");
    interp!("abilities-of-a-card-chosen-again-are-the-same");
    let (mut t, koh, cards) = koh(&["Vivi Ornitier", "Vivi Ornitier"]);
    for (i, usable) in [(0, true), (1, true), (0, false), (1, false)] {
        choose_face(&mut t, koh, cards[i]);
        let r = activate_containing(&mut t, P0, koh, "Add X mana");
        assert_eq!(r.is_ok(), usable, "card {i}");
    }
    // Next turn each once more.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(activate_containing(&mut t, P0, koh, "Add X mana").is_ok());
}
