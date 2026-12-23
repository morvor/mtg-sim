//! CR 614.6: a permanent that a replacement effect has put into another zone instead never
//! enters the battlefield, so nothing of how it was to enter (face down, with its back face
//! up, tapped, with counters) is kept: it's an ordinary card there, exiled face up (CR
//! 406.3) and with its front face's characteristics (CR 712.6a). Found reviewing item
//! `research-settled-1`, point 2 (what is settled about how a permanent enters is kept only
//! where it still enters): a manifested card Containment Priest exiled was exiled face down,
//! and Loyal Cathar as Unhallowed Cathar.

use crate::r614_audit_common::*;
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::object::{FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The card `id` became is in exile, face up, with the characteristics its front face has.
fn is_exiled_as_its_front_face(t: &TestGame, id: ObjectId, name: &str) {
    let o = t.obj_now(id);
    assert_eq!(o.zone, Zone::Exile, "{name}: {}", t.dump_log());
    assert!(!o.face_down, "{name} is exiled face up");
    assert_eq!(o.face, FaceState::Front, "{name}");
    assert_eq!(o.chars.name.as_str(), name);
    let def = card(name);
    let front = &def.front().chars;
    assert_eq!(o.chars.card_types, front.card_types, "{name}");
    assert_eq!(o.chars.subtypes, front.subtypes, "{name}");
    assert!(!o.tapped, "{name}");
    assert!(o.counters.is_empty(), "{name}: {:?}", o.counters);
}

#[test]
fn a_manifested_card_containment_priest_exiles_is_exiled_face_up() {
    cr!("614.6", "406.3", "110.5d", "701.40a");
    ruling!(
        "Containment Priest",
        "If a noncreature card wasn't cast and is entering the battlefield as a creature (due to an effect such as that of March of the Machines), it will be exiled."
    );
    // Soul Summons: "Manifest the top card of your library." Whatever the card is, it would
    // enter as a 2/2 creature that wasn't cast. It's exiled face up; a land or an artifact
    // with an "instead" of its own has none of it face down, and nothing is asked.
    supported("Soul Summons");
    for name in ["Runeclaw Bear", "Mox Diamond", "Lotus Vale"] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Containment Priest");
        let card = t.library_top(P0, name);
        t.hand(P0, "Forest");
        cast_resolve(&mut t, P0, "Soul Summons", &[]);
        is_exiled_as_its_front_face(&t, card, name);
        assert!(replacement_choices(&t).is_empty(), "{name}");
        let choice = |d: &Decision| is_entities(d) || matches!(d, Decision::YesNo { .. });
        assert_eq!(asked_count(&t, P0, choice), 0, "{name}");
        assert!(t.in_hand(P0, "Forest"));
    }
}

#[test]
fn a_double_faced_card_that_would_return_transformed_is_exiled_as_its_front_face() {
    cr!("614.6", "712.6a", "406.3");
    ruling!(
        "Loyal Cathar // Unhallowed Cathar",
        "When Loyal Cathar dies, it will return to the battlefield with its back face (Unhallowed Cathar) up."
    );
    // Loyal Cathar: "When this creature dies, return it to the battlefield transformed under
    // your control at the beginning of the next end step." With Containment Priest it's
    // exiled instead: Loyal Cathar, not Unhallowed Cathar.
    let mut t = TestGame::new(2);
    supported("Loyal Cathar");
    let cathar = t.battlefield(P0, "Loyal Cathar");
    t.battlefield(P1, "Containment Priest");
    t.g.destroy(cathar, None);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Loyal Cathar"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    is_exiled_as_its_front_face(&t, cathar, "Loyal Cathar");
}

#[test]
fn a_modal_double_faced_card_played_as_its_back_face_is_exiled_as_its_front_face() {
    cr!("614.6", "712.6a", "406.3");
    ruling!(
        "Kazandu Mammoth // Kazandu Valley",
        "On the stack and battlefield, consider whichever face is up. In all other zones, consider only the front face."
    );
    // Kazandu Valley, played as a land under Nature's Revolt ("All lands are 2/2 creatures
    // that are still lands."), would enter as a creature that wasn't cast (tapped: "This
    // land enters tapped."). Containment Priest exiles it: a green creature card there.
    let mut t = TestGame::new(2);
    supported("Kazandu Mammoth");
    supported("Nature's Revolt");
    t.battlefield(P0, "Nature's Revolt");
    t.battlefield(P1, "Containment Priest");
    let card = t.hand(P0, "Kazandu Mammoth");
    t.set_step(P0, Step::PrecombatMain);
    t.play_land(P0, card).expect("played as Kazandu Valley");
    t.settle();
    is_exiled_as_its_front_face(&t, card, "Kazandu Mammoth");
    assert!(t.obj_now(card).is_creature());
    assert!(!t.obj_now(card).chars.card_types.contains(CardType::Land));
}

#[test]
fn a_card_enters_elsewhere_without_what_other_effects_gave_it() {
    cr!("614.6", "110.5d", "122.2");
    // Master Biomancer (P0's: two +1/+1 counters, a Mutant) and Orb of Dreams ("Permanents
    // enter tapped.") have been applied to a Runeclaw Bear returned from the graveyard when
    // Containment Priest's effect is, or none of them has: it's the same card in exile.
    supported("Reanimate");
    supported("Orb of Dreams");
    let exiled = outcomes(|picks| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Master Biomancer");
        t.battlefield(P0, "Orb of Dreams");
        t.battlefield(P1, "Containment Priest");
        let bear = t.graveyard(P0, "Runeclaw Bear");
        pick_replacements(&mut t, P0, picks);
        cast_resolve(&mut t, P0, "Reanimate", &[obj(bear)]);
        is_exiled_as_its_front_face(&t, bear, "Runeclaw Bear");
        let applied = replacement_choices(&t).len();
        (t, applied)
    });
    // The Priest's effect applied first, second or last.
    assert_eq!(exiled, [1, 2].into(), "{exiled:?}");
}
