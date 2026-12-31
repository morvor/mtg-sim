//! Situations of the "Name the Rule" quiz on Marvel's Spider-Man (docs/question-sets/README.md)
//! in our own words: casting spells, and spells and abilities copied.

use crate::ntr_common::*;
use crate::r_s01_common::{stack_library, triggers_on_stack};
use crate::r_s06_common::activate_containing;
use crate::r_s07_common::cast_methods;
use crate::r_s17_common::name_of;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::*;

const WEB: CastMethod = CastMethod::Keyword(KeywordKind::WebSlinging);
const MAYHEM: CastMethod = CastMethod::Keyword(KeywordKind::Mayhem);
const INDIA: &str = "Spider-Man India";

/// P0 casts Spider-Man India (from their hand, or from the top of their library) with
/// web-slinging, `mana` in their pool.
fn india(t: &mut TestGame, from_library: bool, mana: &str) -> ObjectId {
    let card = if from_library {
        t.library_top(P0, INDIA)
    } else {
        t.hand(P0, INDIA)
    };
    add_mana(t, P0, mana);
    let spell = t.cast(P0, card).method(WEB).go();
    t.settle();
    spell
}

#[test]
fn what_can_be_returned_for_web_slinging_and_what_triggers() {
    cr!("601.2a", "601.2b", "601.2h", "601.2i", "702.188a", "702.51a", "202.3");
    ruling!(
        "Spider-Man India",
        "must be tapped at the time you pay costs, but doesn't necessarily need to be tapped before you start casting the spell"
    );
    question!("name-the-rule", "spm-1");
    let all = [
        INDIA,
        "Madame Web, Clairvoyant",
        "Peri Brown",
        "Lurking Lizards",
        "Mouse Trapper",
    ];
    // Another Spider-Man India is in its owner's hand once the spell is cast.
    let mut t = game(&all);
    let other = t.battlefield(P0, INDIA);
    tap(&mut t, other);
    india(&mut t, false, "CGW");
    assert_eq!(t.zone(other), Zone::Hand(P0));
    assert_eq!(t.stack_len(), 1);
    // One that stays does trigger.
    let mut t = game(&all);
    let other = t.battlefield(P0, INDIA);
    let crab = t.battlefield(P0, "Shorecomber Crab");
    tap(&mut t, crab);
    india(&mut t, false, "CGW");
    assert_eq!((t.on_battlefield(other), waiting(&t)), (true, 1));

    // With Madame Web, from the top of the library.
    let mut t = game(&all);
    t.battlefield(P0, "Madame Web, Clairvoyant");
    let crab = t.battlefield(P0, "Shorecomber Crab");
    tap(&mut t, crab);
    let spell = india(&mut t, true, "CGW");
    t.resolve_all();
    assert!(t.on_battlefield(spell));
    assert_eq!(t.zone(crab), Zone::Hand(P0));

    // Peri Brown, untapped, is tapped for {W} and then returned.
    let mut t = game(&all);
    let peri = t.battlefield(P0, "Peri Brown");
    let spell = india(&mut t, false, "CG");
    assert_eq!(t.zone(peri), Zone::Hand(P0));
    t.resolve_all();
    assert!(t.on_battlefield(spell));

    // Lurking Lizards: the mana value is still 5.
    let mut t = game(&all);
    let lizards = t.battlefield(P0, "Lurking Lizards");
    let crab = t.battlefield(P0, "Shorecomber Crab");
    tap(&mut t, crab);
    india(&mut t, false, "CGW");
    t.resolve_all();
    assert_eq!(t.counters(lizards, "+1/+1"), 1);

    // Mouse Trapper isn't targeted by the cost.
    let mut t = game(&all);
    t.battlefield(P1, "Shorecomber Crab");
    let mouse = t.battlefield(P0, "Mouse Trapper");
    tap(&mut t, mouse);
    india(&mut t, false, "CGW");
    assert_eq!(t.zone(mouse), Zone::Hand(P0));
    assert_eq!(t.stack_len(), 1);
}

/// P0's Romantic Rendezvous has resolved: Spider-Islanders discarded, High Fae Trickster
/// and a Mountain drawn. Returns Spider-Islanders and P1's Magic Pot.
fn after_the_rendezvous() -> (TestGame, ObjectId, ObjectId) {
    let mut t = game(&[
        "Lyla, Holographic Assistant",
        "Magic Pot",
        "Romantic Rendezvous",
        "Spider-Islanders",
        "High Fae Trickster",
    ]);
    t.battlefield(P0, "Lyla, Holographic Assistant");
    let pot = t.battlefield(P1, "Magic Pot");
    let islanders = t.hand(P0, "Spider-Islanders");
    stack_library(&mut t, P0, &["High Fae Trickster", "Mountain"]);
    t.answer_choose(P0, &[o(islanders)]);
    let rendezvous = t.hand(P0, "Romantic Rendezvous");
    cast_for(&mut t, P0, rendezvous, "CR", &[]);
    t.resolve();
    let islanders = t.g.current(islanders);
    assert_eq!(t.zone(islanders), Zone::Graveyard(P0));
    // Before anyone could do anything, both of Lyla's abilities are on the stack.
    assert_eq!(waiting(&t), 2);
    (t, islanders, pot)
}

fn trickster_then_mayhem(t: &mut TestGame, islanders: ObjectId) {
    let trickster = (t.g.player(P0).hand.iter().copied())
        .find(|c| name_of(t, *c) == "High Fae Trickster")
        .unwrap();
    let below = t.stack_len();
    cast_for(t, P0, trickster, "CCCU", &[]);
    t.resolve();
    assert_eq!(t.stack_len(), below);
    add_mana(t, P0, "CR");
    t.cast(P0, islanders).method(MAYHEM).go();
    t.resolve();
    assert!(t.on_battlefield(islanders));
}

#[test]
fn when_mayhem_can_be_used_after_drawing_with_lyla() {
    cr!("603.3", "603.3b", "117.1a", "702.187b", "601.3b");
    question!("name-the-rule", "spm-2");
    // Lyla's abilities are on the stack: not without High Fae Trickster.
    let (mut t, islanders, _) = after_the_rendezvous();
    add_mana(&mut t, P0, "CR");
    assert!(!offered(&mut t, P0, islanders, KeywordKind::Mayhem));
    trickster_then_mayhem(&mut t, islanders);
    assert_eq!(waiting(&t), 2);
    // In response to Magic Pot, the same way.
    let (mut t, islanders, pot) = after_the_rendezvous();
    t.resolve_all();
    add_mana(&mut t, P1, "CC");
    t.answer_targets(P1, &[o(islanders)]);
    activate_containing(&mut t, P1, pot, "Exile target card").unwrap();
    add_mana(&mut t, P0, "CR");
    assert!(!offered(&mut t, P0, islanders, KeywordKind::Mayhem));
    trickster_then_mayhem(&mut t, islanders);
    t.resolve_all();
    assert!(t.on_battlefield(islanders));
    // Once Lyla's abilities have resolved, without High Fae Trickster.
    let (mut t, islanders, _) = after_the_rendezvous();
    t.resolve();
    add_mana(&mut t, P0, "CR");
    assert!(!offered(&mut t, P0, islanders, KeywordKind::Mayhem));
    t.resolve();
    assert!(offered(&mut t, P0, islanders, KeywordKind::Mayhem));
    t.cast(P0, islanders).method(MAYHEM).go();
    t.resolve_all();
    assert!(t.on_battlefield(islanders));
}

#[test]
fn jackal_copies_the_spell_though_its_power_changed_since() {
    cr!("603.2", "603.4", "601.2i", "707.10");
    question!("name-the-rule", "spm-14");
    let mut t = game(&[
        "Jackal, Genius Geneticist",
        "Professional Wrestler",
        "Fleeting Distraction",
    ]);
    let jackal = t.battlefield(P0, "Jackal, Genius Geneticist");
    counters(&mut t, jackal, "+1/+1", 3);
    let wrestler = t.hand(P0, "Professional Wrestler");
    cast_for(&mut t, P0, wrestler, "CCCG", &[]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    respond(&mut t, P1, "Fleeting Distraction", "U", &[o(jackal)]);
    assert_eq!(t.pt(jackal), (3, 4));
    t.resolve();
    assert_eq!(t.counters(jackal, "+1/+1"), 4);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Professional Wrestler").len(), 2);
}

#[test]
fn quicksand_cast_for_a_granted_mayhem_cost_was_cast_for_its_mayhem_cost() {
    cr!("702.187b", "607.2i", "707.10", "601.2f");
    question!("name-the-rule", "spm-20");
    let mut t = game(&[
        "Norman Osborn // Green Goblin",
        "Spider-Verse",
        "Sandman's Quicksand",
    ]);
    let goblin = t.battlefield(P0, "Norman Osborn // Green Goblin");
    mtg_engine::dfc::transform(&mut t.g, goblin);
    t.battlefield(P0, "Spider-Verse");
    // A 6/6 rather than a 3/3, to count how often it gets -2/-2.
    let theirs = t.battlefield(P1, "Colossal Dreadmaw");
    let card = t.hand(P0, "Sandman's Quicksand");
    let card = t.g.discard(P0, card, None).unwrap();
    t.g.flush_events();
    // Its mana cost less {2} is {B}{B}: too little for its own mayhem cost.
    add_mana(&mut t, P0, "BB");
    t.answer_yes(P0, true);
    t.cast(P0, card).method(MAYHEM).go();
    t.settle();
    assert_eq!(waiting(&t), 1);
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    t.resolve();
    assert_eq!((t.pt(goblin), t.pt(theirs)), ((3, 3), (4, 4)));
    t.resolve();
    assert_eq!((t.pt(goblin), t.pt(theirs)), ((3, 3), (2, 2)));
}

#[test]
fn a_copy_of_spiders_man_wasnt_cast_using_web_slinging() {
    cr!("707.10", "702.188a", "601.2b", "603.4");
    question!("name-the-rule", "spm-24");
    let mut t = game(&[
        "Madame Web, Clairvoyant",
        "Peter Parker // Amazing Spider-Man",
        "Spider-Verse",
        "Spiders-Man, Heroic Horde",
    ]);
    t.battlefield(P0, "Madame Web, Clairvoyant");
    let amazing = t.battlefield(P0, "Peter Parker // Amazing Spider-Man");
    mtg_engine::dfc::transform(&mut t.g, amazing);
    t.battlefield(P0, "Spider-Verse");
    let crab = t.battlefield(P0, "Shorecomber Crab");
    tap(&mut t, crab);
    let horde = t.library_top(P0, "Spiders-Man, Heroic Horde");
    // {G}{W}{U}: only the granted web-slinging can be paid.
    add_mana(&mut t, P0, "GWU");
    assert!(cast_methods(&mut t, P0, horde).contains(&WEB));
    t.answer_yes(P0, true);
    t.cast(P0, horde).method(WEB).go();
    t.settle();
    assert_eq!(t.zone(crab), Zone::Hand(P0));
    t.resolve();
    assert_eq!(t.stack_len(), 2);
    // The copy enters: nothing triggers.
    t.resolve();
    assert_eq!(t.named_on_battlefield("Spiders-Man, Heroic Horde").len(), 1);
    assert_eq!(triggers_on_stack(&t, "cast using web-slinging"), 0);
    assert_eq!((t.stack_len(), t.life(P0)), (1, 20));
    // The original does.
    t.resolve();
    assert_eq!(triggers_on_stack(&t, "cast using web-slinging"), 1);
    t.resolve_all();
    assert_eq!(t.life(P0), 23);
    assert_eq!(t.named_on_battlefield("Spiders-Man, Heroic Horde").len(), 2);
}

#[test]
fn which_cards_have_different_names_for_behold_the_sinister_six() {
    cr!("201.2b", "201.6", "712.6a", "712.11", "601.2c");
    question!("name-the-rule", "spm-7");
    const BEHOLD: &str = "Behold the Sinister Six!";
    const PARKER: &str = "Peter Parker // Amazing Spider-Man";
    let returned = |cards: [&str; 2]| {
        let mut t = game(&[BEHOLD, cards[0], cards[1]]);
        let ids = cards.map(|c| t.graveyard(P0, c));
        let spell = t.hand(P0, BEHOLD);
        add_mana(&mut t, P0, "BCCCCCC");
        t.cast(P0, spell).targets(&ids.map(o)).go();
        t.resolve_all();
        let back = ids.into_iter().filter(|i| t.on_battlefield(*i));
        back.map(|i| name_of(&t, i)).collect::<Vec<_>>()
    };
    // The card printed as "Doc Ock, Armed and Dangerous" is Lorthos.
    let lorthos = "Lorthos, the Tidemaker";
    assert_eq!(returned([lorthos, lorthos]), [lorthos]);
    let (peter, miles) = ("Spider-Man, Peter Parker", "Spider-Man, Miles Morales");
    assert_eq!(returned([peter, miles]), [peter, miles]);
    let (ock, octopus) = (
        "Doc Ock, Sinister Scientist",
        "Doctor Octopus, Master Planner",
    );
    assert_eq!(returned([ock, octopus]), [ock, octopus]);
    // Two Peter Parkers have the same name; one comes back with its front face up.
    assert_eq!(returned([PARKER, PARKER]), ["Peter Parker"]);
}

#[test]
fn damage_control_crew_must_exile_the_only_target_there_is() {
    cr!("603.3c", "700.2b", "202.3e", "712.6a");
    question!("name-the-rule", "spm-10");
    let mut t = game(&[
        "Wall Crawl",
        "Primal Might",
        "Peter Parker // Amazing Spider-Man",
        "Costume Closet",
        "Damage Control Crew",
        "Hide on the Ceiling",
    ]);
    let crawl = t.battlefield(P0, "Wall Crawl");
    let might = t.graveyard(P0, "Primal Might");
    let parker = t.graveyard(P0, "Peter Parker // Amazing Spider-Man");
    let closet = t.battlefield(P1, "Costume Closet");
    let crew = t.hand(P0, "Damage Control Crew");
    cast_for(&mut t, P0, crew, "GCCC", &[]);
    let hide = t.hand(P1, "Hide on the Ceiling");
    add_mana(&mut t, P1, "UC");
    t.cast(P1, hide).x(1).target(closet).go();
    t.resolve();
    assert_eq!(t.zone(closet), Zone::Exile);
    let from = t.asked().len();
    // The first mode is asked for in vain.
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
    t.resolve();
    assert_eq!(modes_offered(&t, from), [1]);
    assert_eq!(target_choices(&t, P0, from), [[o(crawl)]]);
    t.clear_answers();
    let from = t.asked().len();
    t.resolve_all();
    assert!(!(t.asked()[from..].iter()).any(|(_, d)| matches!(d, Decision::YesNo { .. })));
    assert_eq!(t.zone(crawl), Zone::Exile);
    assert_eq!(t.zone(might), Zone::Graveyard(P0));
    assert_eq!(t.zone(parker), Zone::Graveyard(P0));
}
