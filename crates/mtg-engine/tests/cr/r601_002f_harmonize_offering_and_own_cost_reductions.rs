//! CR 601.2f, 118.7: the reductions of harmonize (CR 702.180a) and offering (CR 702.48a) are
//! part of the total cost's determination like any other: they see the half announced for a
//! monocolored hybrid symbol ({2/R}, register `hybrid-half-for-a-reduction`) and come before
//! a minimum total cost (Trinisphere). A cost "equal to its mana cost reduced by {2}"
//! (Dream Devourer) and "pay its mana cost reduced by {2}" (Flash) see it too.

use crate::r601_audit_common::*;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::mana::ManaType;
use mtg_engine::*;

const HARMONIZE: CastMethod = CastMethod::Keyword(KeywordKind::Harmonize);
const OFFERING: CastMethod = CastMethod::Keyword(KeywordKind::Offering);
const FORETELL: CastMethod = CastMethod::Keyword(KeywordKind::Foretell);

/// P0's main phase.
fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// Songcrafter Mage (power 3) gives Flame Javelin ({2/R}{2/R}{2/R}) harmonize for its mana
/// cost: with the Mage tapped, {2}{R}{R} costs {R}{R}, {2}{2}{R} costs {1}{R} and
/// {2}{2}{2} costs {3}.
#[test]
fn harmonize_reduces_the_generic_half_announced() {
    cr!("107.4e", "118.7a", "601.2b", "601.2f", "702.180a", "702.180b");
    interp!("hybrid-half-for-a-reduction");
    for (land, n, castable) in [
        ("Mountain", 1, false),
        ("Mountain", 2, true),
        ("Forest", 2, false),
        ("Forest", 3, true),
    ] {
        let mut t = main_phase();
        let javelin = t.graveyard(P0, "Flame Javelin");
        let mage = t.hand(P0, "Songcrafter Mage");
        for ty in [ManaType::G, ManaType::U, ManaType::R] {
            add_mana(&mut t, P0, ty, 1);
        }
        t.answer_targets(P0, &[Entity::Object(javelin)]);
        t.cast(P0, mage).go();
        t.resolve_all();
        let mage = t.named_on_battlefield("Songcrafter Mage")[0];
        let lands = t.lands(P0, land, n);
        assert_eq!(
            can_cast(&mut t, P0, javelin, HARMONIZE),
            castable,
            "{n} {land}"
        );
        if castable {
            t.cast(P0, javelin).method(HARMONIZE).target(P1).go();
            assert!(is_tapped(&t, mage));
            assert!(lands.iter().all(|l| is_tapped(&t, *l)));
            t.resolve_all();
            assert_eq!(t.life(P1), 16);
        }
    }
}

/// Trinisphere ("each spell that would cost less than three mana to cast costs three mana to
/// cast"): Unending Whisper's harmonize cost {5}{U} with Craw Wurm (power 6) tapped is {U},
/// so {2}{U}.
#[test]
fn harmonize_reduces_before_the_minimum_total_cost() {
    cr!("601.2f", "702.180a");
    ruling!(
        "Unending Whisper",
        "then apply any cost reductions (such as the cost reduction from tapping a creature)"
    );
    for islands in [1, 2, 3] {
        let mut t = main_phase();
        t.battlefield(P1, "Trinisphere");
        let wurm = t.battlefield(P0, "Craw Wurm");
        let lands = t.lands(P0, "Island", islands);
        let whisper = t.graveyard(P0, "Unending Whisper");
        assert_eq!(can_cast(&mut t, P0, whisper, HARMONIZE), islands == 3);
        choose_objects(&mut t, P0, &[wurm]);
        let cast = t.cast(P0, whisper).method(HARMONIZE).try_go();
        assert_eq!(cast.is_ok(), islands == 3);
        if islands == 3 {
            assert!(lands.iter().all(|l| is_tapped(&t, *l)));
        }
    }
}

/// Choosing no creature to tap is final: the cost isn't reduced.
#[test]
fn harmonize_without_a_creature_reduces_nothing() {
    cr!("702.180a", "601.2b");
    let mut t = main_phase();
    t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Island", 5);
    let whisper = t.graveyard(P0, "Unending Whisper");
    t.answer(P0, DecisionKind::Entities, Answer::Entities(vec![]));
    assert!(t.cast(P0, whisper).method(HARMONIZE).try_go().is_err());
}

/// Blast-Furnace Hellkite ({7}{R}{R}, artifact offering) offering Blightsteel Colossus ({12})
/// costs {R}{R}, so {1}{R}{R} with Trinisphere.
#[test]
fn offering_reduces_before_the_minimum_total_cost() {
    cr!("601.2f", "702.48a", "702.48b", "702.48c");
    ruling!(
        "Blast-Furnace Hellkite",
        "generic mana in the sacrificed permanent’s mana cost reduces only generic mana in the spell’s total cost"
    );
    for mountains in [2, 3] {
        let mut t = main_phase();
        t.battlefield(P1, "Trinisphere");
        let colossus = t.battlefield(P0, "Blightsteel Colossus");
        let lands = t.lands(P0, "Mountain", mountains);
        let hellkite = t.hand(P0, "Blast-Furnace Hellkite");
        assert_eq!(can_cast(&mut t, P0, hellkite, OFFERING), mountains == 3);
        choose_objects(&mut t, P0, &[colossus]);
        let cast = t.cast(P0, hellkite).method(OFFERING).try_go();
        assert_eq!(cast.is_ok(), mountains == 3);
        if mountains == 3 {
            assert!(lands.iter().all(|l| is_tapped(&t, *l)));
            assert!(!t.on_battlefield(colossus));
        }
    }
}

/// The permanent offered is sacrificed as the total cost is paid (CR 601.2h), after mana
/// abilities are activated (CR 601.2g): Palladium Myr ({3}, "{T}: Add {C}{C}") makes two of
/// the {4}{R}{R} Blast-Furnace Hellkite then costs.
#[test]
fn the_permanent_offered_can_be_tapped_for_mana_first() {
    cr!("601.2g", "601.2h", "702.48b");
    let mut t = main_phase();
    let myr = t.battlefield(P0, "Palladium Myr");
    let lands = t.lands(P0, "Mountain", 4);
    let hellkite = t.hand(P0, "Blast-Furnace Hellkite");
    assert!(can_cast(&mut t, P0, hellkite, OFFERING));
    choose_objects(&mut t, P0, &[myr]);
    t.cast(P0, hellkite).method(OFFERING).go();
    assert!(lands.iter().all(|l| is_tapped(&t, *l)));
    assert!(t.in_graveyard(P0, "Palladium Myr"));
}

/// Flash ("sacrifice it unless you pay its mana cost reduced by {2}") putting Magmablood
/// Archaic ({2/R}{2/R}{2/R}) onto the battlefield: {2}{R}{R} reduced by {2} is {R}{R}.
#[test]
fn a_mana_cost_reduced_as_it_resolves_reduces_the_generic_half_chosen() {
    cr!("107.4e", "118.7a", "118.13b");
    interp!("hybrid-half-for-a-reduction");
    for (land, n, kept) in [
        ("Mountain", 1, false),
        ("Mountain", 2, true),
        ("Forest", 3, false),
        ("Forest", 4, true),
    ] {
        let mut t = main_phase();
        let archaic = t.hand(P0, "Magmablood Archaic");
        let flash = t.hand(P0, "Flash");
        add_mana(&mut t, P0, ManaType::U, 2);
        t.cast(P0, flash).go();
        let lands = t.lands(P0, land, n);
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
        t.answer(
            P0,
            DecisionKind::Entities,
            Answer::Entities(vec![Entity::Object(archaic)]),
        );
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Magmablood Archaic").len(),
            usize::from(kept),
            "{n} {land}"
        );
        assert_eq!(lands.iter().all(|l| is_tapped(&t, *l)), kept);
    }
}

/// Foretells `card` for the {2} in P0's pool and goes to P1's upkeep.
fn foretold(t: &mut TestGame, card: &str) -> ObjectId {
    let card = t.hand(P0, card);
    add_mana(t, P0, ManaType::C, 2);
    t.g.turn.priority = Some(P0);
    t.g.take_action(P0, Action::Special(SpecialAction::Foretell { card }));
    t.g.flush_events();
    let card = t.g.current(card);
    t.advance_to(P1, Step::Upkeep);
    t.g.turn.priority = Some(P0);
    card
}

/// Dream Devourer ("Its foretell cost is equal to its mana cost reduced by {2}"): Flame
/// Javelin ({2/R}{2/R}{2/R}) can be cast for {R}{R}.
#[test]
fn a_foretell_cost_of_a_reduced_mana_cost_reduces_the_generic_half_chosen() {
    cr!("107.4e", "118.7a", "601.2b", "702.143a");
    ruling!(
        "Dream Devourer",
        "The reduction of the foretell cost applies only to generic mana in the foretell cost."
    );
    interp!("hybrid-half-for-a-reduction");
    for (land, n, castable) in [
        ("Mountain", 1, false),
        ("Mountain", 2, true),
        ("Forest", 3, false),
        ("Forest", 4, true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Dream Devourer");
        let javelin = foretold(&mut t, "Flame Javelin");
        let lands = t.lands(P0, land, n);
        assert_eq!(
            can_cast(&mut t, P0, javelin, FORETELL),
            castable,
            "{n} {land}"
        );
        if castable {
            t.cast(P0, javelin).method(FORETELL).target(P1).go();
            assert!(lands.iter().all(|l| is_tapped(&t, *l)));
        }
    }
}

/// With symbols of several colors, which of them is announced as {2} is the player's choice:
/// Kin-Tree Severance ({2/W}{2/B}{2/G}) foretold for its mana cost reduced by {2} costs
/// {W}{B}, {W}{G} or {B}{G}.
#[test]
fn a_foretell_cost_of_a_reduced_mana_cost_with_several_colors() {
    cr!("107.4e", "118.7a", "601.2b", "702.143a");
    interp!("hybrid-half-for-a-reduction");
    for (a, b) in [
        ("Plains", "Swamp"),
        ("Plains", "Forest"),
        ("Swamp", "Forest"),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Dream Devourer");
        let severance = foretold(&mut t, "Kin-Tree Severance");
        let giant = t.battlefield(P1, "Hill Giant");
        let lands = [t.lands(P0, a, 1)[0], t.lands(P0, b, 1)[0]];
        assert!(can_cast(&mut t, P0, severance, FORETELL), "{a}, {b}");
        t.cast(P0, severance).method(FORETELL).target(giant).go();
        assert!(lands.iter().all(|l| is_tapped(&t, *l)));
    }
}

/// CR 118.6: a card without a mana cost foretold with Dream Devourer has a foretell cost that
/// can't be paid.
#[test]
fn a_foretell_cost_of_no_mana_cost_cant_be_paid() {
    cr!("118.6", "702.143a");
    let mut t = main_phase();
    t.battlefield(P0, "Dream Devourer");
    let vision = foretold(&mut t, "Ancestral Vision");
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Island", 6);
    assert!(!can_cast(&mut t, P0, vision, FORETELL));
}
