//! CR 601.2f, 118.7: the reductions of harmonize (CR 702.180a) and offering (CR 702.48a) are
//! part of the total cost's determination like any other: they see the half announced for a
//! monocolored hybrid symbol ({2/R}, register `hybrid-half-for-a-reduction`) and come before
//! a minimum total cost (Trinisphere). A cost "equal to its mana cost reduced by {2}"
//! (Dream Devourer) and "pay its mana cost reduced by {2}" (Flash) see it too.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::decision::{Action, Answer, SpecialAction};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::{ManaCost, ManaType};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::subtype_lists;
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

/// Flame Javelin in P0's graveyard, and the Songcrafter Mage (power 3) that gave it harmonize.
fn javelin_given_harmonize(t: &mut TestGame) -> (ObjectId, ObjectId) {
    let javelin = t.graveyard(P0, "Flame Javelin");
    let mage = t.hand(P0, "Songcrafter Mage");
    for ty in [ManaType::G, ManaType::U, ManaType::R] {
        add_mana(t, P0, ty, 1);
    }
    t.answer_targets(P0, &[Entity::Object(javelin)]);
    t.cast(P0, mage).go();
    t.resolve_all();
    (javelin, t.named_on_battlefield("Songcrafter Mage")[0])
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
        let (javelin, mage) = javelin_given_harmonize(&mut t);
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

/// The same while an effect applies to spells, though not to this one (Encroaching Mycosynth):
/// the spell the card would become has the harmonize an effect gave the card (CR 400.7g).
#[test]
fn the_spell_a_card_would_become_keeps_the_harmonize_an_effect_gave_it() {
    cr!("400.7g", "601.2f", "702.180a", "702.180b");
    for (n, castable) in [(1, false), (2, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Encroaching Mycosynth");
        let (javelin, mage) = javelin_given_harmonize(&mut t);
        t.lands(P0, "Mountain", n);
        assert_eq!(can_cast(&mut t, P0, javelin, HARMONIZE), castable, "{n}");
        let spell = t.cast(P0, javelin).method(HARMONIZE).target(P1).try_go();
        assert_eq!(spell.is_ok(), castable, "{n}");
        assert_eq!(is_tapped(&t, mage), castable, "{n}");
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

/// Offering reduces after what reduces only colored mana: Morophon, the Boundless ("Spells of
/// the chosen type you cast cost {W}{U}{B}{R}{G} less to cast. This effect reduces only the
/// amount of colored mana you pay.") naming Spirit takes one {R} of Patron of the Akki's
/// {4}{R}{R}, then Goblin Chainwhirler's {R}{R}{R} the other and two generic mana.
#[test]
fn offering_reduces_after_a_reduction_of_colored_mana_only() {
    cr!("118.7b", "118.7c", "601.2f", "702.48a", "702.48c");
    interp!("cost-reduction-order-asked-when-totals-differ");
    for wastes in [1, 2] {
        let mut t = main_phase();
        let spirit = |c: &String| c == "Spirit";
        let spirit = subtype_lists().creature.iter().position(spirit);
        t.answer(P0, DecisionKind::Option, Answer::Index(spirit.unwrap()));
        t.enter(P0, "Morophon, the Boundless");
        let chainwhirler = t.battlefield(P0, "Goblin Chainwhirler");
        let lands = t.lands(P0, "Wastes", wastes);
        let patron = t.hand(P0, "Patron of the Akki");
        assert_eq!(can_cast(&mut t, P0, patron, OFFERING), wastes == 2);
        choose_objects(&mut t, P0, &[chainwhirler]);
        let cast = t.cast(P0, patron).method(OFFERING).try_go();
        assert_eq!(cast.is_ok(), wastes == 2);
        if wastes == 2 {
            assert!(lands.iter().all(|l| is_tapped(&t, *l)));
            assert!(!t.on_battlefield(chainwhirler));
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
/// Archaic ({2/R}{2/R}{2/R}) onto the battlefield: {2}{R}{R} reduced by {2} is {R}{R}. For
/// Reputable Merchant ({2/W}{2/B}{2/G}) that's any two of its colors.
#[test]
fn a_mana_cost_reduced_as_it_resolves_reduces_the_generic_half_chosen() {
    cr!("107.4e", "118.7a", "118.13b");
    interp!("hybrid-half-for-a-reduction");
    let (archaic, merchant) = ("Magmablood Archaic", "Reputable Merchant");
    for (creature, lands, kept) in [
        (archaic, vec!["Mountain"], false),
        (archaic, vec!["Mountain"; 2], true),
        (archaic, vec!["Forest"; 3], false),
        (archaic, vec!["Forest"; 4], true),
        (merchant, vec!["Swamp"; 2], false),
        (merchant, vec!["Plains", "Swamp"], true),
        (merchant, vec!["Plains", "Forest"], true),
        (merchant, vec!["Swamp", "Forest"], true),
    ] {
        let mut t = main_phase();
        let card = t.hand(P0, creature);
        let flash = t.hand(P0, "Flash");
        add_mana(&mut t, P0, ManaType::U, 2);
        t.cast(P0, flash).go();
        let ids: Vec<ObjectId> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
        t.answer(
            P0,
            DecisionKind::Entities,
            Answer::Entities(vec![Entity::Object(card)]),
        );
        t.answer(P0, DecisionKind::YesNo, Answer::Bool(true));
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield(creature).len(),
            usize::from(kept),
            "{creature}, {lands:?}"
        );
        assert_eq!(ids.iter().all(|l| is_tapped(&t, *l)), kept);
    }
}

/// Foretells the card `name` for the {2} in P0's pool and goes to P1's upkeep.
fn foretold(t: &mut TestGame, name: &str) -> ObjectId {
    let card = t.hand(P0, name);
    foretell(t, card)
}

/// As [`foretold`], with a card in P0's hand.
fn foretell(t: &mut TestGame, card: ObjectId) -> ObjectId {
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

/// A cost with an {X} and a monocolored hybrid symbol (no printed card has both): the
/// reduction comes off the {2} or off what the {X} stands for (CR 107.4b), not off both.
/// {X}{2/R} foretold for its mana cost reduced by {2} costs {X}, or {R} with X = 2.
#[test]
fn a_foretell_cost_with_x_and_a_generic_half_is_reduced_once() {
    cr!("107.4b", "107.4e", "118.7a", "601.2b", "702.143a");
    interp!("hybrid-half-for-a-reduction");
    // With these Mountains, the greatest X for each of the two costs, if it can be paid.
    for (mountains, greatest) in [
        (0, [Some(0), None]),
        (1, [Some(1), Some(2)]),
        (3, [Some(3), Some(4)]),
    ] {
        for (way, x) in greatest.into_iter().enumerate() {
            let mut t = main_phase();
            t.battlefield(P0, "Dream Devourer");
            let text = "~ deals X damage to any target.";
            let blaze = card_from_text("Test Blaze", "{X}{2/R}", "Sorcery", None, text);
            let blaze = t.custom(P0, blaze, Zone::Hand(P0));
            let blaze = foretell(&mut t, blaze);
            t.advance_to(P0, Step::PrecombatMain);
            t.lands(P0, "Mountain", mountains);
            t.answer(P0, DecisionKind::Option, Answer::Index(way));
            let cast = t.cast(P0, blaze).method(FORETELL).target(P1).try_go();
            let offered = cast.ok().and_then(|_| offered_x_max(&t, P0));
            assert_eq!(offered, x, "{mountains} Mountains, way {way}");
            t.resolve_all();
            assert_eq!(i64::from(t.life(P1)), 20 - x.unwrap_or(0));
        }
    }
}

/// Takes the first special action P0 may take that `is` one, if there's any.
fn take_special(t: &mut TestGame, is: impl Fn(&SpecialAction) -> bool) -> bool {
    t.recompute();
    t.g.turn.priority = Some(P0);
    let is = |a: &Action| matches!(a, Action::Special(s) if is(s));
    let Some(action) = t.g.legal_actions(P0).into_iter().find(is) else {
        return false;
    };
    t.g.perform_action(P0, action).expect("a legal action");
    t.g.flush_events();
    true
}

/// The cost of a special action is reduced so too (no printed card has a monocolored hybrid
/// symbol in one): "Plotting cards from your hand costs {2} less." (Doc Aurlock, Grizzled
/// Genius), "Unlock costs you pay cost {1} less." (Inquisitive Glimmer), and a disguise cost
/// with "This cost is reduced by {1} for each instant and sorcery card in your graveyard."
#[test]
fn the_cost_of_a_special_action_reduces_the_generic_half() {
    cr!("107.4e", "118.7a", "702.168d", "702.170a", "709.5e");
    let used = |t: &TestGame, lands: &[ObjectId]| lands.iter().all(|l| is_tapped(t, *l));
    // {2/R}{2/W} costs {R} or {W}, or {2}.
    for (land, n, plots) in [
        ("Mountain", 1, true),
        ("Plains", 1, true),
        ("Forest", 1, false),
        ("Forest", 2, true),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Doc Aurlock, Grizzled Genius");
        let lands = t.lands(P0, land, n);
        let spark = card_from_text("Test Spark", "{4}", "Sorcery", None, "Plot {2/R}{2/W}");
        let spark = t.custom(P0, spark, Zone::Hand(P0));
        let plot = |a: &SpecialAction| matches!(a, SpecialAction::Plot { card } if *card == spark);
        assert_eq!(take_special(&mut t, plot), plots, "{n} {land}");
        assert_eq!(used(&t, &lands), plots, "{n} {land}");
    }
    // {2/R}{2/R} costs {1}{R}, {R}{R} or {3}, once {1} less.
    for (lands, pays) in [
        (vec!["Mountain"], false),
        (vec!["Mountain", "Wastes"], true),
        (vec!["Wastes", "Wastes"], false),
    ] {
        let mut t = main_phase();
        t.battlefield(P0, "Inquisitive Glimmer");
        let mut room = (*card("Glassworks // Shattered Yard")).clone();
        for face in &mut room.faces {
            face.chars.mana_cost = ManaCost::parse("{2/R}{2/R}");
        }
        let room = t.custom(P0, room, Zone::Battlefield);
        let ids: Vec<ObjectId> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
        let unlock =
            |a: &SpecialAction| matches!(a, SpecialAction::Other { obj, .. } if *obj == Some(room));
        assert_eq!(take_special(&mut t, unlock), pays, "{lands:?}");
        assert_eq!(used(&t, &ids), pays, "{lands:?}");

        let mut t = main_phase();
        t.graveyard(P0, "Divination");
        let text = "Disguise {2/R}{2/R}. This cost is reduced by {1} for each instant and \
                    sorcery card in your graveyard.";
        let spy = card_from_text("Test Spy", "{4}", "Creature — Rogue", Some((3, 3)), text);
        let spy = t.custom(P0, spy, Zone::Hand(P0));
        add_mana(&mut t, P0, ManaType::C, 3);
        let disguised = CastMethod::FaceDown(KeywordKind::Disguise);
        let spy = t.cast(P0, spy).method(disguised).go();
        t.resolve_all();
        let spy = t.g.current(spy);
        let ids: Vec<ObjectId> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
        let face_up =
            |a: &SpecialAction| matches!(a, SpecialAction::TurnFaceUp { obj } if *obj == spy);
        assert_eq!(take_special(&mut t, face_up), pays, "{lands:?}");
        assert_eq!(used(&t, &ids), pays, "{lands:?}");
        assert_eq!(t.obj_now(spy).face_down, !pays);
    }
}

/// So is a keyword's cost: buyback {2/R}{2/R} (no printed card has such a cost) with Memory
/// Crystal ("Buyback costs cost {2} less.") costs {R} or {2}, and the evoke cost Flamekin
/// Village Square gives Magmablood Archaic ({2/R}{2/R}{2/R}, "equal to its mana cost reduced
/// by {3}") {1}{R}, {R}{R} or {3}.
#[test]
fn the_cost_of_a_keyword_reduces_the_generic_half() {
    cr!("107.4e", "118.7a", "702.27a", "702.74a");
    ruling!(
        "Memory Crystal",
        "Only affects generic mana portions of Buyback costs."
    );
    for (mountains, bought_back) in [(1, false), (2, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Memory Crystal");
        t.lands(P0, "Mountain", mountains);
        let text = "Buyback {2/R}{2/R}\n~ deals 1 damage to any target.";
        let spark = card_from_text("Test Spark", "{R}", "Instant", None, text);
        let spark = t.custom(P0, spark, Zone::Hand(P0));
        t.cast(P0, spark).target(P1).kicked(true).go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0), usize::from(bought_back), "{mountains}");
    }
    let evoke = CastMethod::Keyword(KeywordKind::Evoke);
    for (mountains, castable) in [(1, false), (2, true)] {
        let mut t = main_phase();
        t.command(P0, "Flamekin Village Square");
        t.lands(P0, "Mountain", mountains);
        let archaic = t.hand(P0, "Magmablood Archaic");
        t.recompute();
        let can = can_cast(&mut t, P0, archaic, evoke.clone());
        assert_eq!(can, castable, "{mountains}");
        if can {
            t.cast(P0, archaic).method(evoke.clone()).go();
        }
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

/// Casts `card` with `method`, every choice left to the engine: what became of `ones`, whether
/// each was sacrificed or tapped.
fn cast_by_default(
    t: &mut TestGame,
    card: ObjectId,
    method: CastMethod,
    ones: &[ObjectId],
) -> Vec<bool> {
    assert!(can_cast(t, P0, card, method.clone()));
    let cast = t.cast(P0, card).method(method).try_go();
    assert!(cast.is_ok(), "{:?}", cast.map(|_| ()).map_err(|e| e.0));
    let used = |o: &ObjectId| !t.on_battlefield(*o) || is_tapped(t, *o);
    ones.iter().map(used).collect()
}

/// What's sacrificed or tapped by default is what reduces the cost most, of what the spell can
/// be paid for with: Blast-Furnace Hellkite ({7}{R}{R}) costs {2}{R}{R} with Stone Golem ({5}),
/// {4}{R} with Arcbound Whelp ({3}{R}).
#[test]
fn by_default_offering_takes_a_permanent_the_spell_can_be_paid_for_with() {
    cr!("601.2b", "601.2h", "702.48a", "702.48b");
    interp!("default-cost-helpers");
    for (mountains, golem) in [(1, false), (2, true)] {
        let mut t = main_phase();
        let ones = [
            t.battlefield(P0, "Arcbound Whelp"),
            t.battlefield(P0, "Stone Golem"),
        ];
        t.lands(P0, "Mountain", mountains);
        t.lands(P0, "Wastes", 4);
        let hellkite = t.hand(P0, "Blast-Furnace Hellkite");
        let used = cast_by_default(&mut t, hellkite, OFFERING, &ones);
        assert_eq!(used, [!golem, golem], "{mountains}");
    }
}

/// It's the reduction that counts, not the mana value: of {7}{R}{R}, Blightsteel Colossus
/// ({12}) leaves {R}{R}, Blaster Hulk ({6}{R}{R}) {1}.
#[test]
fn by_default_offering_takes_the_permanent_that_reduces_the_cost_most() {
    cr!("601.2b", "702.48a", "702.48c");
    ruling!(
        "Blast-Furnace Hellkite",
        "generic mana in the sacrificed permanent’s mana cost reduces only generic mana in the spell’s total cost"
    );
    interp!("default-cost-helpers");
    let mut t = main_phase();
    let ones = [
        t.battlefield(P0, "Blaster Hulk"),
        t.battlefield(P0, "Blightsteel Colossus"),
    ];
    let mountains = t.lands(P0, "Mountain", 2);
    let hellkite = t.hand(P0, "Blast-Furnace Hellkite");
    let used = cast_by_default(&mut t, hellkite, OFFERING, &ones);
    assert_eq!(used, [true, false]);
    assert_eq!(mountains.iter().filter(|m| is_tapped(&t, **m)).count(), 1);
}

/// What offering sacrifices isn't there to be sacrificed for mana as well: with Composite Golem
/// ({6}, "Sacrifice this creature: Add {W}{U}{B}{R}{G}.") Blast-Furnace Hellkite costs {1}{R}{R},
/// which takes three lands.
#[test]
fn what_offering_sacrifices_isnt_sacrificed_for_mana_too() {
    cr!("118.3", "601.2g", "601.2h", "702.48a");
    for (mountains, castable) in [(1, false), (2, false), (3, true)] {
        let mut t = main_phase();
        let golem = t.battlefield(P0, "Composite Golem");
        t.lands(P0, "Mountain", mountains);
        let hellkite = t.hand(P0, "Blast-Furnace Hellkite");
        let can = can_cast(&mut t, P0, hellkite, OFFERING);
        assert_eq!(can, castable, "{mountains}");
        if can {
            assert_eq!(
                cast_by_default(&mut t, hellkite, OFFERING, &[golem]),
                [true]
            );
        }
    }
}

/// Unending Whisper's harmonize cost {5}{U} with Alloy Myr (power 2, "{T}: Add one mana of any
/// color.") the only source of {U}: Mons's Goblin Raiders (power 1) is tapped, or nothing. With
/// a land less it can't be cast: the Myr isn't tapped both for mana and to harmonize.
#[test]
fn by_default_harmonize_taps_a_creature_the_spell_can_be_paid_for_with() {
    cr!("601.2b", "601.2h", "702.180a", "702.180b");
    interp!("default-cost-helpers");
    for (land, n, raiders, myr) in [
        ("Island", 4, true, true),
        ("Wastes", 4, true, false),
        ("Wastes", 5, false, false),
    ] {
        let mut t = main_phase();
        let alloy = t.battlefield(P0, "Alloy Myr");
        let goblins = raiders.then(|| t.battlefield(P0, "Mons's Goblin Raiders"));
        t.lands(P0, land, n - 1);
        let whisper = t.graveyard(P0, "Unending Whisper");
        assert!(!can_cast(&mut t, P0, whisper, HARMONIZE), "{land}, {n}");
        t.lands(P0, land, 1);
        cast_by_default(&mut t, whisper, HARMONIZE, &[alloy]);
        let log = t.dump_log();
        let taps = |name: &str| {
            let of = |l: &&str| l.contains("(Harmonize)") && l.contains(name);
            log.lines().filter(of).count() == 1
        };
        assert_eq!(taps("Alloy Myr"), myr, "{log}");
        assert_eq!(taps("Mons's Goblin Raiders"), raiders && !myr, "{log}");
        assert!(goblins.is_none_or(|g| is_tapped(&t, g) != myr));
    }
}

/// Distended Mindbender's emerge cost {5}{B}{B} with Blood Vassal (mana value 3, "Sacrifice this
/// creature: Add {B}{B}.") the only source of {B}: Grizzly Bears (2) is sacrificed.
#[test]
fn by_default_emerge_sacrifices_a_creature_the_spell_can_be_paid_for_with() {
    cr!("601.2b", "601.2h", "702.119a", "702.119c");
    interp!("default-cost-helpers");
    let emerge = CastMethod::Keyword(KeywordKind::Emerge);
    for (land, n, both) in [("Swamp", 4, false), ("Wastes", 3, true)] {
        let mut t = main_phase();
        let ones = [
            t.battlefield(P0, "Blood Vassal"),
            t.battlefield(P0, "Grizzly Bears"),
        ];
        t.lands(P0, land, n);
        let mindbender = t.hand(P0, "Distended Mindbender");
        let used = cast_by_default(&mut t, mindbender, emerge.clone(), &ones);
        assert_eq!(used, [true, both], "{land}");
    }
}
