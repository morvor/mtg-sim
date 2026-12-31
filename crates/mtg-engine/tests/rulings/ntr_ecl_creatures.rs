//! Situations of the "Name the Rule" quiz on Lorwyn Eclipsed (docs/question-sets/README.md) in
//! our own words: creatures that attack, fight, die, become copies and change.

use crate::ntr_common::*;
use crate::r_s01_common::{attack_with, tokens};
use crate::r_s06_common::activate_containing;
use crate::r_s09_common::attacks_now;
use crate::r_s17_common::{enter_transformed, face, name_of, transform};
use crate::r_s24_common::{pool, tapped};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::FaceState;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn a_shapeshifter_with_the_abilities_of_an_exiled_front_face() {
    cr!("712.6a", "701.27a", "701.27d", "607.2e");
    question!("name-the-rule", "ecl-8");
    const ASHLING: &str = "Ashling, Rekindled // Ashling, Rimebound";
    let mut t = game(&["Koh, the Face Stealer", ASHLING]);
    let ashling = enter_transformed(&mut t, P1, ASHLING);
    t.resolve_all();
    let koh = t.enter(P0, "Koh, the Face Stealer");
    let koh = t.g.current(koh);
    t.answer_targets(P0, &[o(t.g.current(ashling))]);
    t.resolve_all();
    let card =
        t.g.find_in_zone(mtg_engine::object::Zone::Exile, "Ashling, Rekindled");
    assert_eq!(card.len(), 1);
    t.answer_choose(P0, &[o(card[0])]);
    activate_containing(&mut t, P0, koh, "Choose a creature card").unwrap();
    t.resolve_all();
    assert!(has_text(&mut t, koh, "transforms into Ashling, Rekindled"));
    assert!(has_text(&mut t, koh, "pay {U}"));
    assert!(!has_text(&mut t, koh, "add two mana"));
    assert!(!has_text(&mut t, koh, "pay {R}"));
    // In the next first main phase, {U} is paid.
    let island = t.battlefield(P0, "Island");
    t.advance_to(P1, Step::Upkeep);
    main_step(&mut t, P0, Step::PrecombatMain);
    assert_eq!(waiting(&t), 1);
    t.answer_yes(P0, true);
    t.resolve();
    assert!(tapped(&t, island));
    // Koh can't transform, so nothing transformed into Ashling either.
    assert_eq!(name_of(&t, koh), "Koh, the Face Stealer");
    assert_eq!(face(&t, koh), FaceState::Front);
    assert!(!t.obj(koh).face_down);
    assert_eq!(t.stack_len(), 0);
}

#[test]
fn a_fight_whose_creature_stopped_being_a_kithkin() {
    cr!("608.2b", "115.3", "701.14a", "701.14b");
    question!("name-the-rule", "ecl-9");
    let mut t = game(&[
        "Bristlebane Outrider",
        "Brigid's Command",
        "Nameless Inversion",
    ]);
    let outrider = t.battlefield(P0, "Bristlebane Outrider");
    let elf = creature_token(&mut t, P1, "Elf", "BG", (2, 2));
    let command = t.hand(P0, "Brigid's Command");
    add_mana(&mut t, P0, "GWC");
    let cast = t.cast(P0, command).modes(&[0, 3]);
    cast.target(outrider).target(outrider).target(elf).go();
    respond(&mut t, P1, "Nameless Inversion", "BC", &[o(outrider)]);
    assert_eq!(t.pt(outrider), (6, 2));
    assert_eq!(types(&mut t, outrider), "Creature");
    t.resolve_all();
    // No token; each dealt lethal damage to the other.
    assert!(tokens(&t, P0).is_empty());
    assert!(t.in_graveyard(P0, "Bristlebane Outrider"));
    assert!(!t.on_battlefield(elf));
}

#[test]
fn a_tapped_creature_dies_before_the_reflexive_ability_needs_a_target() {
    cr!("603.12", "603.3b", "704.3", "704.5f", "603.10a");
    ruling!(
        "Meanders Guide",
        "Rather, a second \"reflexive\" ability triggers when you tap another untapped Merfolk you control this way."
    );
    question!("name-the-rule", "ecl-10");
    let mut t = game(&[
        "Meanders Guide",
        "Wanderbrine Preacher",
        "Sword of the Paruns",
    ]);
    let guide = t.battlefield(P0, "Meanders Guide");
    let preacher = t.battlefield(P0, "Wanderbrine Preacher");
    crate::r_s06_common::attach_new(&mut t, P0, "Sword of the Paruns", preacher);
    counters(&mut t, preacher, "-1/-1", 2);
    assert_eq!(t.pt(preacher), (0, 2));
    attack_with(&mut t, &[(guide, P1.into())]);
    assert_eq!(waiting(&t), 1);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(preacher)]);
    t.resolve();
    assert!(t.in_graveyard(P0, "Wanderbrine Preacher"));
    let card = o(t.g.current(preacher));
    assert_eq!(target_choices(&t, P0, from), [[card]]);
    assert_eq!(waiting(&t), 2);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Wanderbrine Preacher").len(), 1);
    assert_eq!(t.life(P0), 22);
}

#[test]
fn a_creature_put_attacking_as_a_copy_of_the_attacker_that_brought_it() {
    cr!("508.4", "508.3a", "614.12a", "202.3", "608.2h");
    ruling!(
        "Kinscaer Sentry",
        "Abilities that trigger whenever a creature attacks won't trigger when the creatures enter attacking."
    );
    question!("name-the-rule", "ecl-17");
    for (copied, triggers) in [(0, 0), (1, 1), (2, 0)] {
        let mut t = game(&[
            "Mirror Image",
            "Waxen Shapethief",
            "Kinscaer Sentry",
            "Mistmeadow Council",
        ]);
        let mine = [
            t.battlefield(P0, "Kinscaer Sentry"),
            t.battlefield(P0, "Mistmeadow Council"),
            creature_token(&mut t, P0, "Kithkin", "WG", (1, 1)),
        ];
        let image = t.hand(P0, "Mirror Image");
        t.hand(P0, "Waxen Shapethief");
        attack_with(&mut t, &mine.map(|a| (a, P1.into())));
        assert_eq!(waiting(&t), 1);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(image)]);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(mine[copied])]);
        t.resolve();
        let choices = choices_offered(&t, P0, from);
        // X is 3: Mirror Image, but not the Shapethief; then any of the three creatures.
        assert_eq!(choices[0], [o(image)]);
        assert!(mine.iter().all(|c| choices[1].contains(&o(*c))));
        assert_eq!(name_of(&t, image), name_of(&t, mine[copied]));
        assert!(tapped(&t, image));
        assert!(attacks_now(&t).contains(&(t.g.current(image), P1.into())));
        // Only the Council's "enters" ability triggers.
        assert_eq!(waiting(&t), triggers, "{copied}");
    }
}

#[test]
fn a_creature_that_died_exiles_cards_equal_to_its_last_power() {
    cr!("603.10a", "608.2h", "113.7a", "613.4b", "613.4c", "603.7");
    question!("name-the-rule", "ecl-20");
    let mut t = game(&[
        "Figure of Fable",
        "End-Blaze Epiphany",
        "Pillar Launch",
        "Blessed Alliance",
    ]);
    let figure = t.battlefield(P0, "Figure of Fable");
    for (mana, needle) in [("W", "becomes a Kithkin Scout"), ("WWC", "is a Scout")] {
        add_mana(&mut t, P0, mana);
        activate_containing(&mut t, P0, figure, needle).unwrap();
        t.resolve_all();
    }
    assert_eq!(t.pt(figure), (4, 5));
    add_mana(&mut t, P0, "WWWCCC");
    activate_containing(&mut t, P0, figure, "is a Soldier").unwrap();
    let epiphany = t.hand(P1, "End-Blaze Epiphany");
    add_mana(&mut t, P1, "RCCCCC");
    t.cast(P1, epiphany).x(5).target(figure).go();
    respond(&mut t, P0, "Pillar Launch", "G", &[o(figure)]);
    t.resolve_all();
    assert_eq!(t.pt(figure), (9, 10));
    attack_with(&mut t, &[(figure, P1.into())]);
    let library = t.library_size(P1);
    let alliance = t.hand(P1, "Blessed Alliance");
    add_mana(&mut t, P1, "WC");
    t.cast(P1, alliance).modes(&[2]).target(P0).go();
    t.resolve();
    assert!(t.in_graveyard(P0, "Figure of Fable"));
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert_eq!(library - t.library_size(P1), 9);
}

#[test]
fn a_nonbasic_land_that_entered_as_a_mountain_never_had_a_type_chosen() {
    cr!("614.12", "305.7", "607.5a", "106.6");
    question!("name-the-rule", "ecl-22");
    let mut t = game(&["Zhao, the Moon Slayer", "Eclipsed Realms"]);
    let zhao = t.battlefield(P1, "Zhao, the Moon Slayer");
    counters(&mut t, zhao, "conqueror", 1);
    let realms = t.hand(P0, "Eclipsed Realms");
    let from = t.asked().len();
    t.play_land(P0, realms).unwrap();
    t.settle();
    let realms = t.g.current(realms);
    assert!(options_offered(&t, P0, from).is_empty());
    assert_eq!(types(&mut t, realms), "Land — Mountain");
    assert!(tapped(&t, realms));
    // After Zhao has left, it's as printed, without a chosen type.
    t.g.destroy(zhao, None);
    fresh(&mut t);
    let from = t.asked().len();
    assert_eq!(types(&mut t, realms), "Land");
    activate_containing(&mut t, P0, realms, "Add {C}").unwrap();
    assert_eq!(pool(&t, P0, ManaType::C), 1);
    fresh(&mut t);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(pool(&t, P0, ManaType::C), 0);
    choose_option(&mut t, P0, &["green"]);
    activate_containing(&mut t, P0, realms, "any color").unwrap();
    assert_eq!(pool(&t, P0, ManaType::G), 1);
    let types_asked = options_offered(&t, P0, from).concat();
    assert!(!types_asked.contains(&"Elf".to_string()));
    // The mana can't be spent on an Elf spell, nor on anything else.
    for name in ["Llanowar Elves", "Giant Growth", "Birds of Paradise"] {
        let card = t.hand(P0, name);
        assert!(!castable(&mut t, P0, card), "{name}");
    }
    let forest = t.battlefield(P0, "Forest");
    let elves = t.hand(P0, "Llanowar Elves");
    assert!(castable(&mut t, P0, elves));
    assert!(!tapped(&t, forest));
}

#[test]
fn two_emblems_each_with_its_own_chosen_type() {
    cr!("114.4", "607.2d", "702.73a", "611.3");
    interp!("lasting-effect-keeps-the-choice-it-began-with");
    question!("name-the-rule", "ecl-23");
    const OKO: &str = "Oko, Lorwyn Liege // Oko, Shadowmoor Scion";
    let mut t = game(&[
        OKO,
        "Tanufel Rimespeaker",
        "Mischievous Sneakling",
        "Dawn's Light Archer",
    ]);
    let oko = t.battlefield(P0, OKO);
    transform(&mut t, oko);
    counters(&mut t, oko, "loyalty", 10);
    let mine = [
        "Tanufel Rimespeaker",
        "Mischievous Sneakling",
        "Dawn's Light Archer",
    ]
    .map(|n| t.battlefield(P0, n));
    let pts = |t: &mut TestGame| {
        t.g.recompute();
        mine.map(|c| t.pt(c))
    };
    choose_option(&mut t, P0, &["Elemental"]);
    activate_containing(&mut t, P0, oko, "Choose a creature type").unwrap();
    t.resolve_all();
    assert_eq!(pts(&mut t), [(5, 7), (5, 5), (4, 2)]);
    t.advance_to(P1, Step::Upkeep);
    main_step(&mut t, P0, Step::PrecombatMain);
    t.resolve_all();
    choose_option(&mut t, P0, &["Elf"]);
    activate_containing(&mut t, P0, oko, "Choose a creature type").unwrap();
    t.resolve_all();
    assert_eq!(pts(&mut t), [(5, 7), (8, 8), (7, 5)]);
}

#[test]
fn choosing_two_creatures_with_only_one_left() {
    cr!("608.2d", "101.3");
    ruling!(
        "Spry and Mighty",
        "If you don't control two creatures as Spry and Mighty resolves, the spell won't do anything."
    );
    question!("name-the-rule", "ecl-24");
    question!("name-the-rule", "sos-22");
    let mut t = game(&[
        "Mistmeadow Council",
        "Spry and Mighty",
        "Fresh Start",
        "Shock",
    ]);
    let council = t.battlefield(P0, "Mistmeadow Council");
    let kithkin = creature_token(&mut t, P0, "Kithkin", "WG", (1, 1));
    let spry = t.hand(P0, "Spry and Mighty");
    cast_for(&mut t, P0, spry, "GCCCC", &[]);
    respond(&mut t, P1, "Fresh Start", "UC", &[o(council)]);
    respond(&mut t, P1, "Shock", "R", &[o(kithkin)]);
    assert!(!t.on_battlefield(kithkin));
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Spry and Mighty"));
    assert_eq!(t.hand_size(P0), hand);
    assert_eq!(t.pt(council), (-1, 3));
    assert!(!has(&mut t, council, KeywordKind::Trample));
}
