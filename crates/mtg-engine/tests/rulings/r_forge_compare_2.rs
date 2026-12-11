//! Work item forge-compare-2 (the static comparison with Forge's card scripts, second
//! pass): cases where the comparison found Forge deviating from the Oracle text or the
//! rules, pinned on our side. Each test is about our engine; Forge's behavior is only the
//! reason the case was looked at (`docs/agents/reports/forge-compare-2.md`).
//!
//! * Lukka, Wayward Bonder's −2: "Exile it at the beginning of your next upkeep." (Forge
//!   exiles the creature at the next end step.)
//! * Fallaji Wayfarer's "~ is all colors" is a characteristic-defining ability (CR 604.3a),
//!   applied before other color-setting effects in layer 5 (CR 613.3). (Forge marks it as
//!   not characteristic-defining, so it applies in timestamp order.)
//! * Colossal Rattlewurm's "~ has flash as long as you control a Desert" functions only on
//!   the stack (CR 113.6e): pinned by `tests/cr/r113_6e_self_granted_flash.rs`. (Forge's
//!   ability functions in every zone.)

use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn lukka_exiles_the_returned_creature_at_the_beginning_of_your_next_upkeep() {
    cr!("603.7a", "603.7b", "603.7c", "603.7e");
    let mut t = TestGame::new(2);
    t.lands(P0, "Mountain", 6);
    let bears = t.graveyard(P0, "Grizzly Bears");
    let lukka = t.hand(P0, "Mila, Crafty Companion // Lukka, Wayward Bonder");
    t.advance_to(P0, Step::PrecombatMain);
    t.cast(P0, lukka).method(CastMethod::Half(1)).go();
    t.resolve_all();
    let lukka = t.named_on_battlefield("Lukka, Wayward Bonder")[0];
    // −2 is its second loyalty ability.
    t.activate(P0, lukka, 1, &[Entity::Object(bears)]).unwrap();
    t.resolve_all();
    let bears_now = t.named_on_battlefield("Grizzly Bears");
    assert_eq!(bears_now.len(), 1);
    let bears = bears_now[0];
    // Still there after this turn's end step and the opponent's whole turn (the delayed
    // ability is Lukka's controller's, so "your next upkeep" is P0's: CR 603.7e).
    t.advance_to(P1, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(bears), "not exiled at an end step");
    // Exiled at the beginning of P0's next upkeep.
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    t.resolve_all();
    assert!(!t.on_battlefield(bears));
    assert!(t.in_exile("Grizzly Bears"));
}

#[test]
fn fallaji_wayfarers_all_colors_applies_before_an_earlier_color_setting_effect() {
    cr!("604.3", "604.3a", "613.3");
    ruling!(
        "Fallaji Wayfarer",
        "The first ability of Fallaji Wayfarer functions in all zones."
    );
    let mut t = TestGame::new(2);
    // "All creatures are black." with an earlier timestamp than Fallaji Wayfarer's.
    t.battlefield(P0, "Darkest Hour");
    let fallaji = t.battlefield(P0, "Fallaji Wayfarer");
    t.g.recompute();
    let colors = t.obj_now(fallaji).chars.colors;
    assert!(colors.contains(Color::Black));
    for c in [Color::White, Color::Blue, Color::Red, Color::Green] {
        assert!(
            !colors.contains(c),
            "the CDA applies first, then Darkest Hour"
        );
    }
    // Outside the battlefield (Darkest Hour affects only creatures there), all colors.
    let in_hand = t.hand(P0, "Fallaji Wayfarer");
    t.g.recompute();
    assert_eq!(t.obj_now(in_hand).chars.colors, ColorSet::ALL);
}
