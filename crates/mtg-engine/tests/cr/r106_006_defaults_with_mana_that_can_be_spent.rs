//! CR 106.6, 601.2b, 601.2g-h: what's chosen by default for a spell's costs leaves a total cost
//! that can be paid with mana that may be spent on the spell, if one of the choices does. Any mana
//! counts for the list of castable spells and what's offered (register
//! `castability-is-optimistic`), here that of Ancient Ziggurat ("{T}: Add one mana of any color.
//! Spend this mana only to cast a creature spell.") for sorceries: by default one was chosen that
//! needed it, and the cast was reversed.

use crate::r601_audit_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

const ZIGGURAT: &str = "Ancient Ziggurat";

/// How many of `ids` are tapped.
fn tapped(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|o| t.obj_now(**o).tapped).count()
}

/// The creature tapped for harmonize: Palladium Myr (2/2, "{T}: Add {C}{C}.") takes the most off
/// Wild Ride's {4}{R}, but with two Mountains its mana is needed, so Memnite (1/1) is tapped; a third
/// Mountain does without it.
#[test]
fn a_creature_whose_mana_is_needed_isnt_tapped_for_harmonize() {
    cr!("106.6", "601.2b", "601.2g", "601.2h", "702.180a", "702.180b");
    interp!("default-cost-helpers", "castability-is-optimistic");
    supported("Wild Ride");
    for (mountains, ziggurats, myr_first) in [(2, 1, false), (2, 0, false), (3, 1, true)] {
        let what = format!("{mountains} Mountains, {ziggurats} Ziggurats");
        let mut t = TestGame::new(2);
        let myr = t.battlefield(P0, "Palladium Myr");
        let memnite = t.battlefield(P0, "Memnite");
        let lands = t.lands(P0, "Mountain", mountains);
        let ziggurat = t.lands(P0, ZIGGURAT, ziggurats);
        let ride = t.graveyard(P0, "Wild Ride");
        let harmonize = CastMethod::Keyword(KeywordKind::Harmonize);
        assert!(can_cast(&mut t, P0, ride, harmonize.clone()), "{what}");
        t.cast(P0, ride).method(harmonize).target(memnite).go();
        assert_eq!(tapped(&t, &[myr]), 1, "{what}");
        assert_eq!(tapped(&t, &[memnite]), usize::from(!myr_first), "{what}");
        assert_eq!(tapped(&t, &lands), mountains, "{what}");
        assert_eq!(tapped(&t, &ziggurat), 0, "{what}");
        t.resolve();
        assert_eq!(t.pt(memnite), (4, 1), "{what}");
    }
}

/// One of the costs of which a spell must have one: "As an additional cost to cast this spell, pay
/// {4} or sacrifice an artifact or creature." (Annihilating Glare, {B}). {4} is the first, paid by
/// default with five Swamps; with one Swamp and four Ziggurats Memnite is sacrificed.
#[test]
fn an_additional_cost_is_chosen_that_can_be_paid() {
    cr!("106.6", "118.8", "601.2b", "601.2g", "601.2h");
    interp!("default-first-listed-choice", "castability-is-optimistic");
    supported("Annihilating Glare");
    for (swamps, ziggurats, sacrificed) in [(5, 0, false), (1, 4, true), (1, 0, true)] {
        let what = format!("{swamps} Swamps, {ziggurats} Ziggurats");
        let mut t = TestGame::new(2);
        let memnite = t.battlefield(P0, "Memnite");
        let giant = t.battlefield(P1, "Hill Giant");
        let lands = t.lands(P0, "Swamp", swamps);
        t.lands(P0, ZIGGURAT, ziggurats);
        let glare = t.hand(P0, "Annihilating Glare");
        assert!(can_cast(&mut t, P0, glare, CastMethod::Normal), "{what}");
        t.cast(P0, glare).target(giant).go();
        assert_eq!(t.on_battlefield(memnite), !sacrificed, "{what}");
        assert_eq!(tapped(&t, &lands), swamps, "{what}");
        t.resolve();
        assert!(!t.on_battlefield(giant), "{what}");
    }
}

/// An optional cost is paid by default if the spell can't be paid for without it: Johann's Stopgap
/// ({3}{U}, bargain, "This spell costs {2} less to cast if it's bargained.") with two Islands
/// and two Ziggurats, as with the Islands alone; with four Islands it isn't.
#[test]
fn a_spell_is_bargained_if_that_makes_it_cheap_enough() {
    cr!("106.6", "118.8b", "601.2b", "601.2f", "601.2h", "702.166a");
    interp!(
        "default-optional-costs-declined",
        "castability-is-optimistic"
    );
    supported("Johann's Stopgap");
    for (islands, ziggurats, bargained) in [(4, 0, false), (2, 2, true), (2, 0, true)] {
        let what = format!("{islands} Islands, {ziggurats} Ziggurats");
        let mut t = TestGame::new(2);
        let relic = t.battlefield(P0, "Darksteel Relic");
        let giant = t.battlefield(P1, "Hill Giant");
        let lands = t.lands(P0, "Island", islands);
        t.lands(P0, ZIGGURAT, ziggurats);
        let stopgap = t.hand(P0, "Johann's Stopgap");
        assert!(can_cast(&mut t, P0, stopgap, CastMethod::Normal), "{what}");
        t.cast(P0, stopgap).target(giant).go();
        assert_eq!(t.on_battlefield(relic), !bargained, "{what}");
        assert_eq!(tapped(&t, &lands), islands, "{what}");
        t.resolve();
        assert_eq!(t.zone(giant), Zone::Hand(P1), "{what}");
    }
}

/// One that can be paid any number of times is paid the fewest times that will do: Explosive
/// Singularity ({8}{R}{R}, "As an additional cost to cast this spell, you may tap any number of
/// untapped creatures you control. This spell costs {1} less to cast for each creature tapped
/// this way.") with eight Mountains taps two of three Memnites, with or without two Ziggurats.
#[test]
fn as_many_creatures_are_tapped_as_make_a_spell_cheap_enough() {
    cr!("106.6", "118.8b", "601.2b", "601.2f", "601.2h");
    interp!(
        "default-optional-costs-declined",
        "castability-is-optimistic"
    );
    supported("Explosive Singularity");
    for (mountains, ziggurats, creatures) in [(10, 0, 0), (8, 2, 2), (8, 0, 2)] {
        let what = format!("{mountains} Mountains, {ziggurats} Ziggurats");
        let mut t = TestGame::new(2);
        let memnites: Vec<ObjectId> = (0..3).map(|_| t.battlefield(P0, "Memnite")).collect();
        let lands = t.lands(P0, "Mountain", mountains);
        t.lands(P0, ZIGGURAT, ziggurats);
        let singularity = t.hand(P0, "Explosive Singularity");
        t.cast(P0, singularity).target(P1).go();
        assert_eq!(tapped(&t, &memnites), creatures, "{what}");
        assert_eq!(tapped(&t, &lands), mountains, "{what}");
        t.resolve();
        assert_eq!(t.life(P1), 10, "{what}");
    }
}
