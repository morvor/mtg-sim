//! Situations of the "Name the Rule" quiz on Teenage Mutant Ninja Turtles
//! (docs/question-sets/README.md) in our own words: sneak, attacking creatures, and casting
//! from other zones.

use crate::ntr_common::*;
use crate::r_s01_common::{custom_card, stack_library, tokens};
use crate::r_s07_common::cast_methods;
use crate::r_s09_common::attacks_now;
use crate::r_s17_common::name_of;
use crate::r_s24_common::tapped;
use crate::r_s33_common::two_headed_giant;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::{top_source, yes_no_since};
use mtg_engine::decision::Decision;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const SNEAK: CastMethod = CastMethod::Keyword(KeywordKind::Sneak);

/// `p` casts `card` for its sneak cost with `mana`, returning `returned`.
fn sneak(t: &mut TestGame, p: PlayerId, card: ObjectId, mana: &str, returned: ObjectId) {
    add_mana(t, p, mana);
    t.answer_choose(p, &[o(returned)]);
    t.cast(p, card).method(SNEAK).go();
    assert!(!t.on_battlefield(returned));
}

#[test]
fn a_creature_put_attacking_a_player_whose_attackers_are_taxed() {
    cr!("702.190b", "508.4c", "508.1h", "805.10b");
    ruling!(
        "Michelangelo, Improviser",
        "If a creature spell's sneak cost was paid, the creature it becomes enters tapped and attacking the same player, planeswalker, or battle as the creature that was returned to its owner's hand to pay its sneak cost."
    );
    question!("name-the-rule", "tmt-1");
    let mut t = two_headed_giant();
    t.set_step(P0, Step::PrecombatMain);
    let duck = t.battlefield(P0, "Turtle-Duck");
    let angel = t.battlefield(P2, "Archangel of Tithes");
    tap(&mut t, angel);
    let michelangelo = t.hand(P0, "Michelangelo, Improviser");
    attack_and_block(&mut t, &[(duck, P2.into())], P2, &[]);
    sneak(&mut t, P0, michelangelo, "GGCC", duck);
    respond(&mut t, P2, "Shore Up", "U", &[o(angel)]);
    assert!(!tapped(&t, angel));
    add_mana(&mut t, P0, "C");
    let from = t.asked().len();
    t.resolve_all();
    let now = t.g.current(michelangelo);
    assert_eq!(attacks_now(&t), [(now, P2.into())]);
    assert!(tapped(&t, now));
    // Nothing was asked for, and nothing was paid.
    assert_eq!(yes_no_since(&t, P0, from), 0);
    assert_eq!(t.g.player(P0).mana_pool.total(), 1);
}

#[test]
fn a_reduced_sneak_cost_after_returning_what_reduced_it() {
    cr!("601.2f", "601.2h", "702.190a", "508.4", "609.4b");
    question!("name-the-rule", "tmt-3");
    for returned in ["Doran, Besieged by Time", "Vizier of the Menagerie"] {
        let mut t = game(&[
            "Doran, Besieged by Time",
            "Vizier of the Menagerie",
            "Raphael, the Nightwatcher",
        ]);
        let doran = t.battlefield(P0, "Doran, Besieged by Time");
        let vizier = t.battlefield(P0, "Vizier of the Menagerie");
        let raphael = t.hand(P0, "Raphael, the Nightwatcher");
        attack_and_block(&mut t, &[(doran, P1.into()), (vizier, P1.into())], P1, &[]);
        assert_eq!((t.pt(doran), t.pt(vizier)), ((5, 10), (4, 5)));
        let returned = if returned.starts_with("Doran") {
            doran
        } else {
            vizier
        };
        // {1}{R}{R} less {1}, paid with blue mana.
        add_mana(&mut t, P0, "U");
        assert!(!offered(&mut t, P0, raphael, KeywordKind::Sneak));
        sneak(&mut t, P0, raphael, "U", returned);
        assert_eq!(t.g.player(P0).mana_pool.total(), 0);
        t.resolve();
        assert_eq!(attacks_now(&t).len(), 2);
        assert_eq!((waiting(&t), t.pt(raphael)), (0, (2, 3)));
    }
}

#[test]
fn a_turtle_that_became_karai_returns_what_died_with_it() {
    cr!("603.3b", "603.3d", "510.2", "608.2b", "400.7d", "702.190a");
    interp!("copy-of-a-permanent-checks-how-its-own-spell-was-cast");
    question!("name-the-rule", "tmt-5");
    for spy_target in [false, true] {
        let mut t = game(&[
            "Storm Fleet Spy",
            "April O'Neil, Hacktivist",
            "Karai, Future of the Foot",
            "Meathook Massacre II",
            "Donatello, Gadget Master",
            "Fleeting Reflection",
        ]);
        let spies = [0, 1].map(|_| t.battlefield(P0, "Storm Fleet Spy"));
        let april = t.graveyard(P0, "April O'Neil, Hacktivist");
        let karai = t.battlefield(P1, "Karai, Future of the Foot");
        t.battlefield(P1, "Meathook Massacre II");
        let donatello = t.hand(P0, "Donatello, Gadget Master");
        let attackers = spies.map(|s| (s, P1.into()));
        attack_and_block(&mut t, &attackers, P1, &[(karai, spies[0])]);
        sneak(&mut t, P0, donatello, "UC", spies[1]);
        t.resolve_all();
        let turtle = t.g.current(donatello);
        respond(
            &mut t,
            P0,
            "Fleeting Reflection",
            "UC",
            &[o(turtle), o(karai)],
        );
        assert_eq!(name_of(&t, turtle), "Karai, Future of the Foot");
        t.advance_to(P0, Step::CombatDamage);
        assert_eq!(t.life(P1), 17);
        // The blocked Spy died in the same step: it's in the graveyard to be targeted.
        let from = t.asked().len();
        t.g.check_sbas();
        let spy = t.g.current(spies[0]);
        let target = if spy_target { spy } else { april };
        t.answer_targets(P0, &[o(target)]);
        t.settle();
        let mut candidates = target_choices(&t, P0, from).concat();
        candidates.sort();
        let mut both = vec![o(april), o(spy)];
        both.sort();
        assert_eq!(candidates, both);
        assert_eq!(waiting(&t), 2);
        assert_eq!(name_of(&t, top_source(&t)), "Meathook Massacre II");
        // P0 pays 3 life, so P1 doesn't take the Spy.
        t.answer_yes(P0, true);
        t.resolve();
        assert_eq!(t.life(P0), 17);
        assert!(t.in_graveyard(P0, "Storm Fleet Spy"));
        t.resolve();
        // The spell that turtle was had its sneak cost paid this turn.
        assert!(t.on_battlefield(target) && !t.in_hand(P0, "April O'Neil, Hacktivist"));
        assert_eq!(t.obj_now(target).controller, P0);
    }
}

#[test]
fn a_card_exiled_after_the_attack_ability_resolved_and_after_raphael_died() {
    cr!("113.7a", "607.2a", "608.2h", "611.2c", "702.190a");
    ruling!(
        "The Last Ronin's Technique",
        "Although a creature put onto the battlefield this way is attacking, it was never declared as an attacking creature."
    );
    question!("name-the-rule", "tmt-8");
    let mut t = game(&[
        "Raphael, Most Attitude",
        "Casey Jones, Jury-Rig Justiciar",
        "Swab Goblin",
        "The Last Ronin's Technique",
        "Conduct Electricity",
    ]);
    let raphael = t.battlefield(P0, "Raphael, Most Attitude");
    stack_library(
        &mut t,
        P0,
        &["Swab Goblin", "Forest", "Forest", "Forest", "Forest"],
    );
    resolves_first(&mut t, P0, &["exile the top card"]);
    t.answer_yes(P0, true);
    let casey = t.enter(P0, "Casey Jones, Jury-Rig Justiciar");
    let casey = t.g.current(casey);
    t.resolve_all();
    assert!(t.in_exile("Swab Goblin"));
    let from = t.asked().len();
    attack_and_block(&mut t, &[(raphael, P1.into()), (casey, P1.into())], P1, &[]);
    // Nothing is chosen as the attack ability resolves.
    assert!(choices_offered(&t, P0, from).is_empty());
    let later = ["Raging Goblin", "Goblin Piker", "Mons's Goblin Raiders"];
    stack_library(&mut t, P0, &later);
    let technique = t.hand(P0, "The Last Ronin's Technique");
    sneak(&mut t, P0, technique, "WC", casey);
    t.resolve();
    let spirits = tokens(&t, P0);
    assert_eq!((spirits.len(), waiting(&t)), (3, 3));
    let electricity = t.hand(P1, "Conduct Electricity");
    let targets = [o(raphael), o(spirits[0])];
    cast_for(&mut t, P1, electricity, "RCCCC", &targets);
    t.resolve();
    assert!(!t.on_battlefield(raphael) && !t.on_battlefield(spirits[0]));
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    t.resolve_all();
    let mut exiled: Vec<ObjectId> = vec![];
    for name in ["Swab Goblin"].iter().chain(&later) {
        let cards = t.g.find_in_zone(Zone::Exile, name);
        assert_eq!(cards.len(), 1, "{name}");
        exiled.extend(cards);
    }
    main_step(&mut t, P0, Step::PostcombatMain);
    add_mana(&mut t, P0, "RRCCCC");
    for card in &exiled {
        assert!(castable(&mut t, P0, *card));
    }
    // One of them, not each.
    t.cast(P0, exiled[2]).go();
    t.resolve_all();
    for card in [exiled[0], exiled[1], exiled[3]] {
        assert!(!castable(&mut t, P0, card));
    }
}

#[test]
fn a_destroy_spell_cast_by_returning_the_attacker_aimed_at() {
    cr!("601.2c", "601.2h", "608.2b", "702.190a", "702.16b", "701.4b");
    ruling!(
        "Piercing Exhale",
        "No matter what happens to that card or permanent after that, it was still beheld"
    );
    question!("name-the-rule", "tmt-12");
    for (at_fear, life) in [(false, 18), (true, 20)] {
        let mut t = game(&[
            "Fear of the Dark",
            "Shredder's Technique",
            "Ureni, the Song Unending",
            "Piercing Exhale",
        ]);
        let fear = t.battlefield(P0, "Fear of the Dark");
        let horror = custom_card(
            "Horror",
            "Enchantment Creature — Horror",
            "",
            Some((2, 2)),
            "",
        );
        let horror = t.custom(P0, horror, Zone::Battlefield);
        make_token(&mut t, horror);
        let ureni = t.battlefield(P1, "Ureni, the Song Unending");
        let technique = t.hand(P0, "Shredder's Technique");
        attack_and_block(&mut t, &[(fear, P1.into())], P1, &[]);
        let exhale = t.hand(P1, "Piercing Exhale");
        add_mana(&mut t, P1, "GC");
        t.answer_choose(P1, &[o(ureni)]);
        let cast = t.cast(P1, exhale).kicked(true);
        cast.target(ureni).target(fear).go();
        // Only for its sneak cost, by returning the only attacker.
        add_mana(&mut t, P0, "BCC");
        assert_eq!(cast_methods(&mut t, P0, technique), [SNEAK]);
        t.g.players[0].mana_pool = Default::default();
        let from = t.asked().len();
        t.answer_targets(P0, &[o(if at_fear { fear } else { horror })]);
        sneak(&mut t, P0, technique, "B", fear);
        assert!(!targets_offered(&t, from).contains(&o(ureni)));
        t.resolve();
        assert_eq!((t.life(P0), t.on_battlefield(horror)), (life, at_fear));
        // The other spell resolves with one legal target.
        t.resolve();
        let surveils = asked_of(&t, P1, from, |d| matches!(d, Decision::Surveil { .. }));
        assert_eq!(surveils, 1);
    }
}

#[test]
fn a_retraced_sorcery_paid_with_evidence_untaps_what_attacked() {
    cr!("118.9", "118.9d", "702.81a", "701.59a", "508.4", "400.7");
    question!("name-the-rule", "tmt-18");
    let mut t = game(&[
        "Donatello, Turtle Techie",
        "Conspiracy Unraveler",
        "Waves of Aggression",
        "Leonardo, Cutting Edge",
    ]);
    let donatello = t.battlefield(P0, "Donatello, Turtle Techie");
    let unraveler = t.battlefield(P0, "Conspiracy Unraveler");
    let waves = t.graveyard(P0, "Waves of Aggression");
    let leonardo = t.hand(P0, "Leonardo, Cutting Edge");
    let attackers = [donatello, unraveler].map(|a| (a, P1.into()));
    attack_and_block(&mut t, &attackers, P1, &[]);
    sneak(&mut t, P0, leonardo, "W", donatello);
    t.resolve_all();
    main_step(&mut t, P0, Step::PostcombatMain);
    // Without the evidence, or without a land, it can't be cast.
    let evidence = [0, 1].map(|_| t.graveyard(P0, "Shivan Dragon"));
    assert!(!castable(&mut t, P0, waves));
    let land = t.hand(P0, "Island");
    let methods = cast_methods(&mut t, P0, waves);
    assert_eq!(methods.len(), 1, "{methods:?}");
    choose_option(&mut t, P0, &["evidence"]);
    t.answer_choose(P0, &[o(land)]);
    t.cast(P0, waves).method(methods[0].clone()).go();
    assert!(evidence.iter().all(|c| t.zone(*c) == Zone::Exile));
    assert_eq!(t.zone(land), Zone::Graveyard(P0));
    let leonardo = t.g.current(leonardo);
    assert!(tapped(&t, unraveler) && tapped(&t, leonardo));
    t.resolve_all();
    assert!(!tapped(&t, unraveler) && tapped(&t, leonardo));
    assert!(t.in_hand(P0, "Donatello, Turtle Techie"));
}

#[test]
fn creatures_cast_from_the_graveyard_with_a_leonardos_permission() {
    cr!("601.3e", "702.190a", "604.3", "716.3a", "122.1", "614.1c");
    question!("name-the-rule", "tmt-19");
    const SAMURAI: &str = "Leonardo, Sewer Samurai";
    const BROTHER: &str = "Leonardo, Big Brother";
    // For its mana cost, or in the declare blockers step for its sneak cost.
    let mut t = game(&[SAMURAI, BROTHER]);
    t.battlefield(P0, SAMURAI);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let brother = t.graveyard(P0, BROTHER);
    add_mana(&mut t, P0, "WCC");
    assert_eq!(cast_methods(&mut t, P0, brother), [CastMethod::Normal]);
    attack_and_block(&mut t, &[(bears, P1.into())], P1, &[]);
    sneak(&mut t, P0, brother, "W", bears);
    t.resolve_all();
    assert_eq!(attacks_now(&t), [(t.g.current(brother), P1.into())]);
    assert_eq!(t.counters(brother, "finality"), 1);
    // Lhurgoyf as a spell counts the creature cards left in the graveyard.
    for (others, legal) in [(0, true), (1, true), (2, false)] {
        let mut t = game(&[SAMURAI, "Lhurgoyf"]);
        t.battlefield(P0, SAMURAI);
        let lhurgoyf = t.graveyard(P0, "Lhurgoyf");
        for _ in 0..others {
            t.graveyard(P0, "Grizzly Bears");
        }
        add_mana(&mut t, P0, "GGCC");
        assert_eq!(castable(&mut t, P0, lhurgoyf), legal, "{others}");
        assert_eq!(t.cast(P0, lhurgoyf).try_go().is_ok(), legal, "{others}");
    }
    // Squeak By isn't a creature spell.
    let mut t = game(&[SAMURAI, "Cheeky House-Mouse // Squeak By"]);
    t.battlefield(P0, SAMURAI);
    let mouse = t.graveyard(P0, "Cheeky House-Mouse // Squeak By");
    add_mana(&mut t, P0, "W");
    assert_eq!(cast_methods(&mut t, P0, mouse), [CastMethod::Normal]);
    // The permanent the spell becomes has the counter, a creature or not.
    let mut t = game(&[SAMURAI, "Clever Impersonator"]);
    t.battlefield(P0, SAMURAI);
    let stone = t.battlefield(P0, "Mind Stone");
    let impersonator = t.graveyard(P0, "Clever Impersonator");
    add_mana(&mut t, P0, "UUCC");
    t.cast(P0, impersonator).go();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(stone)]);
    t.resolve_all();
    assert_eq!(name_of(&t, impersonator), "Mind Stone");
    assert_eq!(types(&mut t, impersonator), "Artifact");
    assert_eq!(t.counters(impersonator, "finality"), 1);
}
