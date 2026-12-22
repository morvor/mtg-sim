//! A destruction's replacement effects (regeneration, CR 614.8, 701.19) are chosen before
//! the effects on the zone change it is ("would die", "would be put into a graveyard"):
//! the zone change is an event contained within the destruction (701.8a, worded as 701.7a
//! has creating a token put it onto the battlefield, 616.1g's example), so under 616.1g
//! the latter can't be chosen first; register
//! `destruction-replacements-before-zone-change-replacements` (decided by the rules). The
//! permanent regenerates whichever order a player could choose: an effect on the zone
//! change leaves it a destruction (Bane of Progress's ruling), which the shield still
//! replaces. Found by the comparison with the clean-room reference (nversion-replacement-3,
//! docs/agents/reports/nversion-replacement-3.md), whose reading 9 offered both kinds to
//! the player under 616.1e until its review.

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
    cr!("614.8", "701.19a", "616.1g", "701.8a");
    interp!("destruction-replacements-before-zone-change-replacements");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rest in Peace");
    let bears = t.battlefield(P1, "Grizzly Bears");
    regenerate_then_murder(&mut t, bears);
    // Regenerated, the shield chosen first (616.1g), and P1 wasn't asked to order the two
    // (as either order would give: Rest in Peace's exile is still a destruction, Bane of
    // Progress's ruling, which the shield replaces).
    assert!(t.on_battlefield(bears));
    assert!(t.g.obj(bears).tapped);
    assert_eq!(replacement_choices(&t, P1), 0);
}

#[test]
fn a_regeneration_shield_is_applied_before_kalitas_without_a_choice() {
    cr!("614.8", "701.19a", "614.6", "616.1g", "701.8a");
    interp!("destruction-replacements-before-zone-change-replacements");
    let mut t = TestGame::new(2);
    let kalitas = t.battlefield(P0, "Kalitas, Traitor of Ghet");
    let bears = t.battlefield(P1, "Grizzly Bears");
    regenerate_then_murder(&mut t, bears);
    // The shield, on the destruction, is chosen before Kalitas's effect, on the zone
    // change contained in it (616.1g), and replaces the destruction (614.6): Kalitas's
    // effect has nothing left to apply to, no Zombie, and P1 isn't asked to order them.
    assert!(t.on_battlefield(bears));
    assert_eq!(t.zone(bears), Zone::Battlefield);
    assert!(
        t.named_on_battlefield("Zombie").is_empty(),
        "no Zombie token"
    );
    assert!(t.on_battlefield(kalitas));
    assert_eq!(replacement_choices(&t, P1), 0);
}
