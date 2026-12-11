//! A destruction's replacement effects (regeneration, CR 614.8, 701.19) are applied before
//! the effects on the zone change it becomes ("would die", "would be put into a graveyard"):
//! register `destruction-replacements-before-zone-change-replacements` (provisional). Found
//! by the comparison with the clean-room reference (nversion-replacement-3,
//! docs/agents/reports/nversion-replacement-3.md), whose reading 9 offers both to the
//! player (CR 616.1).

use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::*;

fn replacement_choices(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::ChooseReplacement { .. }))
        .count()
}

/// P1 regenerates `bears` (Regenerate), then P0 destroys it (Murder).
fn regenerate_then_murder(t: &mut TestGame, bears: ObjectId) {
    t.lands(P1, "Forest", 2);
    t.lands(P0, "Swamp", 3);
    let regen = t.hand(P1, "Regenerate");
    t.cast(P1, regen).target(bears).go();
    t.resolve_all();
    let murder = t.hand(P0, "Murder");
    t.cast(P0, murder).target(bears).go();
    t.resolve_all();
}

#[test]
fn a_regeneration_shield_is_applied_before_rest_in_peace_without_a_choice() {
    cr!("614.8", "701.19a", "616.1");
    interp!("destruction-replacements-before-zone-change-replacements");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rest in Peace");
    let bears = t.battlefield(P1, "Grizzly Bears");
    regenerate_then_murder(&mut t, bears);
    // Regenerated (as either order gives: Rest in Peace's exile is still a destruction,
    // Bane of Progress's ruling), and P1 wasn't asked to order the two.
    assert!(t.on_battlefield(bears));
    assert!(t.g.obj(bears).tapped);
    assert_eq!(replacement_choices(&t, P1), 0);
}

#[test]
fn a_regeneration_shield_is_applied_before_kalitas_without_a_choice() {
    cr!("614.8", "701.19a", "614.6", "616.1");
    interp!("destruction-replacements-before-zone-change-replacements");
    let mut t = TestGame::new(2);
    let kalitas = t.battlefield(P0, "Kalitas, Traitor of Ghet");
    let bears = t.battlefield(P1, "Grizzly Bears");
    regenerate_then_murder(&mut t, bears);
    // The shield replaces the destruction; Kalitas's effect (which, applied first, would
    // have replaced the dying with an exile, CR 614.6) never gets to apply, and P1 isn't
    // offered the order (CR 616.1 would let them choose).
    assert!(t.on_battlefield(bears));
    assert_eq!(t.zone(bears), Zone::Battlefield);
    assert_eq!(
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.id != kalitas)
            .count(),
        0,
        "no Zombie token"
    );
    assert_eq!(replacement_choices(&t, P1), 0);
}
