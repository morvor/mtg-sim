//! A face-down component of a face-up merged permanent (CR 731.2e): a creature mutated onto a
//! face-down creature and went on top. It gives the permanent nothing: not the card's own
//! abilities, and not the ward {2} a disguised or cloaked card has while it's face down.

use crate::r613_audit_common::{cast_resolve, has_kw, name};
use crate::r730_merging::mutate_with;
use mtg_engine::facedown::turn_face_up;
use mtg_engine::keywords::KeywordKind::*;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn gemrazer_onto_a_creature_ixidron_turned_face_down() {
    // Ixidron: "As this creature enters, turn all other nontoken creatures face down."
    cr!("702.140e", "708.2a", "731.2e", "731.2f");
    interp!("a-face-down-component-gives-a-face-up-permanent-no-abilities");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Serra Angel");
    t.enter(P1, "Ixidron");
    t.settle();
    assert_eq!((name(&t, angel).as_str(), t.pt(angel)), ("", (2, 2)));
    mutate_with(&mut t, P0, "Gemrazer", angel, true);
    assert_eq!(
        (name(&t, angel).as_str(), t.pt(angel)),
        ("Gemrazer", (4, 4))
    );
    assert!(has_kw(&t, angel, Reach) && has_kw(&t, angel, Trample));
    assert!(!has_kw(&t, angel, Flying) && !has_kw(&t, angel, Vigilance));
    assert!(!has_kw(&t, angel, Ward));
    // A second Ixidron turns the whole permanent face down; turned face up, each component is.
    t.enter(P1, "Ixidron");
    t.settle();
    assert_eq!((name(&t, angel).as_str(), t.pt(angel)), ("", (2, 2)));
    assert!(turn_face_up(&mut t.g, angel, false));
    t.g.recompute();
    assert_eq!(name(&t, angel), "Gemrazer");
    for k in [Reach, Trample, Flying, Vigilance] {
        assert!(has_kw(&t, angel, k), "{k:?}");
    }
}

/// How P0's face-down creature came to be one.
#[derive(Clone, Copy, Debug, PartialEq)]
enum How {
    Disguised,
    Cloaked,
    Morph,
    Manifested,
}

/// A face-down creature of P0's.
fn face_down(t: &mut TestGame, how: How) -> ObjectId {
    let cast = |t: &mut TestGame, name: &str, kind| {
        let card = t.hand(P0, name);
        t.g.players[0].mana_pool.add_type(ManaType::C, 3);
        t.g.turn.priority = Some(P0);
        t.cast(P0, card).method(CastMethod::FaceDown(kind)).go();
        t.resolve_all();
        t.g.current(card)
    };
    let id = match how {
        How::Disguised => cast(t, "Nightdrinker Moroii", Disguise),
        How::Morph => cast(t, "Battering Craghorn", Morph),
        How::Cloaked => {
            // "When this Equipment enters, cloak the top card of your library, then attach
            // this Equipment to it."
            let card = t.library_top(P0, "Hill Giant");
            t.enter(P0, "Cryptic Coat");
            t.resolve_all();
            t.g.current(card)
        }
        How::Manifested => {
            let card = t.library_top(P0, "Hill Giant");
            cast_resolve(t, P0, "Soul Summons", &[]);
            t.g.current(card)
        }
    };
    t.g.recompute();
    assert!(t.obj(id).face_down && t.on_battlefield(id));
    id
}

#[test]
fn a_disguised_or_cloaked_component_gives_the_merged_permanent_no_ward() {
    // While the permanent is face down it has what its being face down lists (708.2): ward {2}
    // for a disguised or cloaked card (701.58a, 702.168b). With the Gemrazer on top it's face up
    // (731.2e), and has the abilities of the two face-up cards only.
    cr!("702.140e", "701.58a", "702.168b", "708.2", "731.2e", "613.2b");
    interp!("a-disguised-or-cloaked-component-gives-no-ward");
    interp!("a-face-down-component-gives-a-face-up-permanent-no-abilities");
    for how in [How::Disguised, How::Cloaked, How::Morph, How::Manifested] {
        let listed = matches!(how, How::Disguised | How::Cloaked);
        let mut t = TestGame::new(2);
        let it = face_down(&mut t, how);
        assert_eq!(has_kw(&t, it, Ward), listed, "{how:?}");
        // Under the face-down card: still a face-down creature with what's listed for it.
        mutate_with(&mut t, P0, "Cloudpiercer", it, false);
        assert!(t.obj(it).face_down && !has_kw(&t, it, Reach));
        assert_eq!(has_kw(&t, it, Ward), listed, "{how:?}");
        // On top of it. (The Gemrazer has trample and reach, the Cloudpiercer reach.)
        mutate_with(&mut t, P0, "Gemrazer", it, true);
        assert!(!t.obj(it).face_down);
        assert_eq!(name(&t, it), "Gemrazer");
        assert!(has_kw(&t, it, Trample) && has_kw(&t, it, Reach));
        assert!(!has_kw(&t, it, Flying), "the Moroii's own");
        assert!(!has_kw(&t, it, FirstStrike), "the Craghorn's own");
        assert!(!has_kw(&t, it, Ward), "{how:?}");
        // Nor has a copy of it.
        t.answer_yes(P1, true);
        t.answer_choose(P1, &[Entity::Object(it)]);
        let clone = t.enter(P1, "Clone");
        t.settle();
        t.g.recompute();
        assert_eq!(name(&t, clone), "Gemrazer");
        assert!(!has_kw(&t, clone, Ward), "{how:?}");
        // An opponent who wouldn't pay {2} destroys it.
        t.clear_answers();
        t.answer_yes(P1, false);
        cast_resolve(&mut t, P1, "Murder", &[Entity::Object(it)]);
        assert!(!t.on_battlefield(it), "{how:?}");
    }
}
