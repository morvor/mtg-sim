//! Situations of the "Name the Rule" quiz on Teenage Mutant Ninja Turtles
//! (docs/question-sets/README.md) in our own words: triggered abilities, permanents that
//! leave and return, cards drawn, and damage.

use crate::ntr_common::*;
use crate::r_s01_common::{triggers_on_stack, with_subtype};
use crate::r_s06_common::{activate_containing, attach_new, attached_to};
use crate::r_s07_common::damage_on;
use crate::r_s17_common::name_of;
use crate::r_s24_common::tapped;
use crate::r_s33_common::{life_gains_since, two_headed_giant};
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::yes_no_since;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::player_control::can_see;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const KRANG: &str = "Krang & Shredder";
const DISAPPEAR: &str = "you may cast a card exiled with";

/// The end step of P0's turn, all its abilities on the stack: P0 controls April O'Neil, Don &
/// Leo and Krang & Shredder, who exiled P1's Donatello's Technique; P0 lost a Bear this turn
/// if `left`. The ability with `first` in its text resolves first; Don & Leo's aims at Krang &
/// Shredder if `flicker`.
fn end_step(left: bool, first: &'static str, flicker: bool) -> (TestGame, ObjectId) {
    let mut t = game(&[
        "April O'Neil, Hacktivist",
        "Don & Leo, Problem Solvers",
        KRANG,
        "Donatello's Technique",
    ]);
    t.battlefield(P0, "April O'Neil, Hacktivist");
    t.battlefield(P0, "Don & Leo, Problem Solvers");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let technique = t.library_top(P1, "Donatello's Technique");
    let krang = t.enter(P0, KRANG);
    let krang = t.g.current(krang);
    t.resolve_all();
    assert_eq!(t.zone(technique), Zone::Exile);
    if left {
        t.g.destroy(bears, None);
    }
    resolves_first(&mut t, P0, &[first]);
    t.advance_to(P0, Step::End);
    if flicker {
        t.answer_targets(P0, &[o(krang)]);
    } else {
        t.answer_targets(P0, &[]);
    }
    t.settle();
    let technique = t.g.current(technique);
    (t, technique)
}

#[test]
fn three_end_step_abilities_and_a_spell_cast_during_one() {
    cr!("603.4", "603.3b", "607.2a", "400.7", "608.2g", "608.2h");
    question!("name-the-rule", "tmt-2");
    // Without a permanent having left, "disappear" doesn't trigger; April's ability does,
    // though no spell was cast.
    let (mut t, _) = end_step(false, "draw a card for each", false);
    assert_eq!(waiting(&t), 2);
    assert_eq!(triggers_on_stack(&t, DISAPPEAR), 0);
    assert_eq!(triggers_on_stack(&t, "draw a card for each"), 1);
    let hand = t.hand_size(P0);
    t.resolve();
    assert_eq!(t.hand_size(P0), hand);
    // The Technique cast as "disappear" resolves is counted: two cards, and one.
    let (mut t, technique) = end_step(true, DISAPPEAR, false);
    assert_eq!(waiting(&t), 3);
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(technique)]);
    t.resolve();
    assert_eq!(
        name_of(&t, *t.g.stack.last().unwrap()),
        "Donatello's Technique"
    );
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 3);
    // Krang & Shredder leave and return first, and exile another card: the ability that was
    // waiting is about the card their old object exiled.
    let (mut t, technique) = end_step(true, "exile up to one target artifact", true);
    assert_eq!(waiting(&t), 3);
    let shock = t.library_top(P1, "Shock");
    t.resolve();
    assert_eq!(t.named_on_battlefield(KRANG).len(), 1);
    assert_eq!(waiting(&t), 3);
    t.resolve();
    assert_eq!(t.zone(shock), Zone::Exile);
    let mut from = t.asked().len();
    while triggers_on_stack(&t, DISAPPEAR) > 0 {
        from = t.asked().len();
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[o(technique)]);
        t.resolve();
    }
    let offered = choices_offered(&t, P0, from).concat();
    assert!(!offered.contains(&o(t.g.current(shock))));
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Donatello's Technique"));
    assert_eq!(t.zone(shock), Zone::Exile);
}

#[test]
fn a_class_that_is_a_creature_has_no_level_counters() {
    cr!("717.2a", "717.2b", "122.1");
    ruling!(
        "Heartless Act",
        "If you choose the second mode for Heartless Act, you choose which counters to remove from the creature, no matter who controls the creature."
    );
    question!("name-the-rule", "tmt-4");
    let mut t = game(&["Relive the Past", "Leader's Talent", "Heartless Act"]);
    let talent = t.graveyard(P0, "Leader's Talent");
    sorcery(&mut t, P0, "Relive the Past", "GWCCCCC", &[o(talent)]);
    let talent = t.g.current(talent);
    assert_eq!(t.pt(talent), (5, 5));
    add_mana(&mut t, P0, "WCC");
    activate_containing(&mut t, P0, talent, "Level 2").unwrap();
    t.resolve_all();
    assert_eq!(mtg_engine::classes::level(&t.g, talent), 2);
    counters(&mut t, talent, "+1/+1", 4);
    add_mana(&mut t, P0, "WCCC");
    activate_containing(&mut t, P0, talent, "Level 3").unwrap();
    let act = t.hand(P1, "Heartless Act");
    add_mana(&mut t, P1, "BC");
    t.cast(P1, act).modes(&[1]).target(talent).go();
    let from = t.asked().len();
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    t.resolve();
    assert_eq!(t.counters(talent, "+1/+1"), 1);
    let options = options_offered(&t, P1, from).concat();
    assert!(options.iter().all(|x| !x.contains("evel")), "{options:?}");
    assert_eq!(mtg_engine::classes::level(&t.g, talent), 2);
    t.resolve();
    assert_eq!(mtg_engine::classes::level(&t.g, talent), 3);
    assert!(has_text(&mut t, talent, "Whenever you cast a spell"));
}

#[test]
fn a_class_ability_gained_after_an_effect_that_removes_abilities() {
    cr!("613.7a", "613.1f", "613.4c", "205.1a", "717.2");
    interp!("room-door-unlock-timestamp");
    question!("name-the-rule", "tmt-6");
    let mut t = game(&["Gangly Stompling", "Ninja Teen", "Lizard, Connors's Curse"]);
    let stompling = t.battlefield(P0, "Gangly Stompling");
    let teen = t.battlefield(P0, "Ninja Teen");
    let lizard = t.enter(P0, "Lizard, Connors's Curse");
    let lizard = t.g.current(lizard);
    t.answer_targets(P0, &[o(stompling)]);
    t.resolve_all();
    assert_eq!(t.pt(stompling), (4, 4));
    add_mana(&mut t, P0, "BC");
    activate_containing(&mut t, P0, teen, "Level 2").unwrap();
    t.resolve_all();
    assert_eq!(t.pt(stompling), (5, 4));
    assert_eq!(types(&mut t, stompling), "Creature — Lizard");
    assert!(!t.obj(stompling).chars.has_subtype("Goblin"));
    assert_eq!(colors(&mut t, stompling), "G");
    assert_eq!(ability_count(&mut t, stompling), 0);
    // Other creatures have menace.
    assert_eq!(t.pt(lizard), (6, 5));
    assert!(has(&mut t, lizard, KeywordKind::Menace));
}

#[test]
fn a_creature_exiled_and_returned_before_the_greatest_power_is_counted() {
    cr!("608.2c", "608.2h", "400.7", "700.2");
    question!("name-the-rule", "tmt-7");
    let mut t = game(&[
        "Leonardo, Cutting Edge",
        "Raphael, Ninja Destroyer",
        "Uneasy Alliance",
        "Go Ninja Go",
        "Make Your Move",
    ]);
    let leonardo = t.battlefield(P0, "Leonardo, Cutting Edge");
    counters(&mut t, leonardo, "+1/+1", 2);
    let raphael = t.battlefield(P0, "Raphael, Ninja Destroyer");
    attach_new(&mut t, P1, "Uneasy Alliance", leonardo);
    let mutant = creature_token(&mut t, P1, "Mutant", "R", (2, 2));
    let go = t.hand(P0, "Go Ninja Go");
    add_mana(&mut t, P0, "RW");
    let cast = t.cast(P0, go).modes(&[0, 1]);
    cast.target(leonardo).target(mutant).go();
    respond(&mut t, P1, "Make Your Move", "WCC", &[o(raphael)]);
    assert!(!t.on_battlefield(raphael));
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(t.pt(leonardo), (1, 1));
    assert!(t.in_graveyard(P1, "Uneasy Alliance"));
    assert_eq!(damage_on(&t, mutant), 1);
    // The modes' order isn't chosen.
    assert!(options_offered(&t, P0, from).is_empty());
}

#[test]
fn what_henchbots_exiled_returns_in_the_middle_of_a_resolution() {
    cr!("610.3", "610.3c", "701.24d", "608.2c", "603.2", "608.2d");
    question!("name-the-rule", "tmt-9");
    for shuffles in [true, false] {
        let mut t = two_headed_giant();
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P0, "Transdimensional Bovine");
        let hunter = t.battlefield(P0, "Attuned Hunter");
        tap(&mut t, hunter);
        t.graveyard(P0, "Grizzly Bears");
        let mutant = creature_token(&mut t, P1, "Mutant", "R", (2, 2));
        t.enter(P2, "Henchbots");
        t.answer_targets(P2, &[o(hunter)]);
        t.resolve_all();
        assert!(t.in_exile("Attuned Hunter"));
        let turtles = t.hand(P0, "Turtles in Time");
        cast_for(&mut t, P0, turtles, "UUCCCCC", &[]);
        t.answer_yes(P0, shuffles);
        for p in [P1, P2, P3] {
            t.answer_yes(p, true);
        }
        let from = t.asked().len();
        t.resolve();
        // It returned right after Henchbots left, before anyone shuffled.
        assert!(t.on_battlefield(hunter) && !t.on_battlefield(mutant));
        for p in [P0, P1, P2, P3] {
            assert_eq!(yes_no_since(&t, p, from), 1, "{p}");
        }
        let hands = [P0, P1, P2, P3].map(|p| t.hand_size(p));
        assert_eq!(hands, [if shuffles { 7 } else { 1 }, 7, 7, 7]);
        assert!(t.in_exile("Turtles in Time"));
        assert_eq!(waiting(&t), usize::from(shuffles));
        t.resolve_all();
        assert_eq!(t.counters(hunter, "+1/+1"), u32::from(shuffles));
    }
}

#[test]
fn a_permanent_chosen_as_both_targets_stops_being_one_of_them() {
    cr!("115.3", "608.2b", "610.3", "610.3c", "614.1c");
    question!("name-the-rule", "tmt-10");
    let mut t = game(&[
        "Don & Leo, Problem Solvers",
        "Henchbots",
        "Piranha Fly",
        "Eaten by Piranhas",
    ]);
    t.battlefield(P0, "Don & Leo, Problem Solvers");
    let fly = t.battlefield(P1, "Piranha Fly");
    tap(&mut t, fly);
    let bots = t.enter(P0, "Henchbots");
    let bots = t.g.current(bots);
    t.answer_targets(P0, &[o(fly)]);
    t.resolve_all();
    assert!(t.in_exile("Piranha Fly"));
    t.advance_to(P0, Step::End);
    t.answer_targets(P0, &[o(bots)]);
    t.answer_targets(P0, &[o(bots)]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    respond(&mut t, P1, "Eaten by Piranhas", "UC", &[o(bots)]);
    assert_eq!(types(&mut t, bots), "Creature — Skeleton");
    t.resolve();
    assert!(t.on_battlefield(fly) && tapped(&t, fly));
    assert_ne!(t.g.current(bots), bots);
    assert_eq!(types(&mut t, bots), "Artifact Creature — Robot");
    assert_eq!(waiting(&t), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(fly));
}

#[test]
fn one_more_card_and_twice_as_many() {
    cr!("121.2a", "616.1", "616.1g", "614.5");
    ruling!(
        "Quantum Riddler",
        "replacement effect applies to that entire instruction, not the individual card draws represented by the instruction."
    );
    question!("name-the-rule", "tmt-11");
    for pick in [0, 1] {
        let mut t = game(&[
            "Vnwxt, Verbose Host",
            "Quantum Riddler",
            "Krang, Master Mind",
        ]);
        t.g.players[0].speed = Some(4);
        t.battlefield(P0, "Vnwxt, Verbose Host");
        t.battlefield(P0, "Quantum Riddler");
        t.enter(P0, "Krang, Master Mind");
        t.settle();
        assert_eq!((waiting(&t), t.hand_size(P0)), (1, 0));
        for _ in 0..6 {
            t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        }
        t.resolve();
        assert_eq!(t.hand_size(P0), 10, "{pick}");
    }
}

#[test]
fn four_damage_and_three_from_one_source_each_two_more() {
    cr!("120.4b", "120.2", "614.5", "107.1a", "119.3", "702.11b");
    interp!("one-source-one-recipient-at-once-is-one-damage-event");
    question!("name-the-rule", "tmt-13");
    for (herself, life) in [(true, 5), (false, 7)] {
        let mut t = game(&[
            "Grievous Wound",
            "Taii Wakeen, Perfect Shot",
            "Spicy Oatmeal Pizza",
            "Dawn's Truce",
        ]);
        t.g.players[1].life = 6;
        let taii = t.battlefield(P0, "Taii Wakeen, Perfect Shot");
        attach_new(&mut t, P1, "Grievous Wound", P0);
        add_mana(&mut t, P0, "CC");
        t.answer(P0, DecisionKind::X, Answer::Number(2));
        activate_containing(&mut t, P0, taii, "plus X").unwrap();
        t.resolve_all();
        let pizza = t.hand(P0, "Spicy Oatmeal Pizza");
        cast_for(&mut t, P0, pizza, "RCC", &[]);
        respond(&mut t, P1, "Dawn's Truce", "WC", &[]);
        let from = t.asked().len();
        let target = if herself { P0.into() } else { o(taii) };
        t.answer_targets(P0, &[target]);
        t.resolve();
        let targets = targets_offered(&t, from);
        assert!(targets.contains(&P0.into()) && !targets.contains(&P1.into()));
        t.resolve_all();
        assert_eq!(t.life(P0), life);
        assert_eq!(t.on_battlefield(taii), herself);
    }
}

#[test]
fn a_creature_that_took_the_equipment_fights_itself() {
    cr!("701.14c", "603.12", "608.2h", "119.9", "702.15e");
    question!("name-the-rule", "tmt-14");
    let mut t = game(&[
        "Michelangelo, Improviser",
        "Drogskol Reaver",
        "Novel Nunchaku",
        "Stolen Uniform",
    ]);
    let michelangelo = t.battlefield(P0, "Michelangelo, Improviser");
    let reaver = t.battlefield(P1, "Drogskol Reaver");
    let nunchaku = t.enter(P0, "Novel Nunchaku");
    let nunchaku = t.g.current(nunchaku);
    t.answer_targets(P0, &[o(michelangelo)]);
    t.settle();
    t.answer_targets(P0, &[o(reaver)]);
    t.resolve();
    assert_eq!(attached_to(&t, nunchaku), Some(o(michelangelo)));
    assert_eq!(waiting(&t), 1);
    respond(&mut t, P1, "Stolen Uniform", "U", &[o(reaver), o(nunchaku)]);
    assert_eq!(attached_to(&t, nunchaku), Some(o(reaver)));
    assert_eq!(t.pt(reaver), (4, 6));
    let from = t.g.turn_events.len();
    t.resolve();
    // 8 damage at once, more than its toughness.
    assert_eq!(life_gains_since(&t, from, P1), [8]);
    assert!(t.in_graveyard(P1, "Drogskol Reaver"));
    assert_eq!(damage_on(&t, michelangelo), 0);
    assert_eq!(triggers_on_stack(&t, "draw a card"), 1);
}

#[test]
fn a_player_who_cant_draw_seven_cards_cant_choose_to_discard_for_them() {
    cr!("121.2b", "608.2d", "101.4");
    ruling!(
        "Raphael's Technique",
        "may choose to discard their hand even if their hand contains zero cards"
    );
    question!("name-the-rule", "tmt-15");
    let mut t = game(&[
        "Narset, Parter of Veils",
        "Raphael's Technique",
        "Wilt-Leaf Liege",
    ]);
    t.battlefield(P0, "Narset, Parter of Veils");
    t.hand(P1, "Wilt-Leaf Liege");
    let technique = t.hand(P0, "Raphael's Technique");
    cast_for(&mut t, P0, technique, "RRCCCC", &[]);
    assert_eq!(t.hand_size(P0), 0);
    t.answer_yes(P0, true);
    t.answer_yes(P1, true);
    let from = t.asked().len();
    t.resolve_all();
    assert_eq!(yes_no_since(&t, P0, from), 1);
    assert_eq!(yes_no_since(&t, P1, from), 0);
    assert_eq!((t.hand_size(P0), t.hand_size(P1)), (7, 1));
    assert!(t.in_hand(P1, "Wilt-Leaf Liege"));
}

#[test]
fn a_returned_artifact_that_becomes_a_robot_as_it_enters_as_a_copy() {
    cr!("614.12", "613.2", "205.1b", "205.1a", "603.2e", "614.1c");
    question!("name-the-rule", "tmt-16");
    let mut t = game(&[
        "Mechan Navigator",
        "Sculpting Steel",
        "Spider-Woman, Stunning Savior",
        "Brilliance Unleashed",
    ]);
    let navigator = t.battlefield(P0, "Mechan Navigator");
    let steel = t.graveyard(P0, "Sculpting Steel");
    let spider = t.battlefield(P1, "Spider-Woman, Stunning Savior");
    let brilliance = t.hand(P0, "Brilliance Unleashed");
    add_mana(&mut t, P0, "URCCCC");
    let cast = t.cast(P0, brilliance).modes(&[0, 1]);
    cast.target(spider).target(steel).go();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(navigator)]);
    t.resolve();
    assert!(!t.on_battlefield(spider));
    assert_eq!(name_of(&t, steel), "Mechan Navigator");
    assert!(tapped(&t, steel));
    assert_eq!(types(&mut t, steel), "Artifact Creature — Robot");
    assert_eq!(t.pt(steel), (3, 3));
    assert!(has(&mut t, steel, KeywordKind::Flying));
    assert!(has_text(&mut t, steel, "becomes tapped"));
    assert_eq!(waiting(&t), 0);
}

#[test]
fn a_turtle_from_the_top_with_one_counter_draws_one_card() {
    cr!("614.12", "603.2d", "603.2c", "122.6");
    interp!("once-each-turn-caps-additional-triggers");
    question!("name-the-rule", "tmt-17");
    let mut t = game(&[
        "Mikey & Don, Party Planners",
        "Splinter, Radical Rat",
        "Mikey & Leo, Chaos & Order",
        "Michelangelo, Weirdness to 11",
    ]);
    t.battlefield(P0, "Mikey & Don, Party Planners");
    t.battlefield(P0, "Splinter, Radical Rat");
    t.battlefield(P0, "Mikey & Leo, Chaos & Order");
    let michelangelo = t.library_top(P0, "Michelangelo, Weirdness to 11");
    cast_for(&mut t, P0, michelangelo, "GC", &[]);
    let hand = t.hand_size(P0);
    t.resolve_all();
    assert_eq!(t.counters(michelangelo, "+1/+1"), 1);
    assert_eq!(t.hand_size(P0), hand + 1);
    // Splinter does make his "enters" ability trigger twice.
    assert_eq!(with_subtype(&t, P0, "Mutagen").len(), 2);
}

/// A Two-Headed Giant game in P0's first main phase of the turn in which P3 controls them:
/// P3's team resolved Secret of Bloodbending with its additional cost paid.
fn bloodbent() -> TestGame {
    let mut t = two_headed_giant();
    t.set_step(P2, Step::PrecombatMain);
    t.lands(P3, "Island", 14);
    let secret = t.hand(P3, "Secret of Bloodbending");
    t.cast(P3, secret).kicked(true).target(P0).go();
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    t.clear_answers();
    t
}

#[test]
fn a_controlled_player_brings_back_a_card_and_pays_with_their_own_counters() {
    cr!("724.5", "724.4", "608.2d", "118.3", "805.6");
    question!("name-the-rule", "tmt-20");
    // One of the creature cards returns, whatever is answered.
    let mut t = bloodbent();
    let farm = t.battlefield(P0, "Northampton Farm");
    let mine = ["Grizzly Bears", "Hill Giant"].map(|n| t.battlefield(P0, n));
    for c in mine {
        fresh(&mut t);
        add_mana(&mut t, P0, "C");
        t.answer_targets(P3, &[o(c)]);
        activate_containing(&mut t, P0, farm, "Exile target creature").unwrap();
        t.resolve_all();
        assert_eq!(t.zone(c), Zone::Exile);
    }
    fresh(&mut t);
    add_mana(&mut t, P0, "CC");
    t.answer(P3, DecisionKind::Entities, Answer::Entities(vec![]));
    activate_containing(&mut t, P0, farm, "Return a creature card").unwrap();
    t.resolve_all();
    let returned = mine.iter().filter(|c| t.on_battlefield(**c)).count();
    assert_eq!((returned, t.g.exile.len()), (1, 1));
    // Counters come from creatures that player controls, not their teammate's.
    let mut t = bloodbent();
    let ray = t.battlefield(P0, "Ray Fillet, Man Ray");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    counters(&mut t, theirs, "+1/+1", 1);
    add_mana(&mut t, P0, "CC");
    assert!(activate_containing(&mut t, P0, ray, "Draw a card").is_err());
    counters(&mut t, ray, "+1/+1", 1);
    activate_containing(&mut t, P0, ray, "Draw a card").unwrap();
    let left = [theirs, ray].map(|c| t.counters(c, "+1/+1"));
    assert_eq!(left, [1, 0]);
    // The player who controls them sees both teammates' hands.
    let hands = [P0, P1].map(|p| t.hand(p, "Shock"));
    assert!(hands.iter().all(|c| can_see(&t.g, P3, *c)));
}

#[test]
fn a_controlled_player_and_cards_outside_the_game_or_in_the_library() {
    cr!("724.4", "701.23b");
    ruling!(
        "Secret of Bloodbending",
        "you can't have that player choose any card"
    );
    question!("name-the-rule", "tmt-20");
    let mut t = bloodbent();
    let outside = t.custom(P0, (*card("Lava Spike")).clone(), Zone::Outside(P0));
    let avatar = t.hand(P0, "North Wind Avatar");
    cast_for(&mut t, P0, avatar, "UURCC", &[]);
    t.answer_yes(P3, true);
    t.answer_choose(P3, &[o(outside)]);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("North Wind Avatar").len(), 1);
    assert_eq!(t.zone(outside), Zone::Outside(P0));
    // A search for a card with a stated quality may find nothing.
    let mut t = bloodbent();
    let tunnel = t.battlefield(P0, "Escape Tunnel");
    let forest = t.library_top(P0, "Forest");
    t.answer(P3, DecisionKind::Entities, Answer::Entities(vec![]));
    let from = t.asked().len();
    activate_containing(&mut t, P0, tunnel, "Search your library").unwrap();
    t.resolve_all();
    let least = t
        .offered_since(from)
        .into_iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities {
                candidates, min, ..
            } => Some((candidates, min)),
            _ => None,
        });
    assert_eq!(least, Some((vec![o(forest)], 0)));
    assert!(t.named_on_battlefield("Forest").is_empty());
}
