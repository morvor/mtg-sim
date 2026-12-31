//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-09), in our own
//! words: colors, abilities, power and toughness (layers 1 and 5–7), counters, and the set
//! of objects an effect applies to.

use crate::r_residue_counters_common::{obj, supported};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, has_kw};
use crate::r_s11_common::{is_plain_face_down_2_2, manifest_card, triggered_from, turn_face_up};
use crate::r_s21_common::{castable, legal_blocks};
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// Puts `n` Grizzly Bears cards into P0's graveyard.
fn fill_graveyard(t: &mut TestGame, n: usize) {
    for _ in 0..n {
        t.graveyard(P0, "Grizzly Bears");
    }
}

/// `p` activates Inkmoth Nexus's "{1}: This land becomes a 1/1 ..." and it resolves.
fn animate_nexus(t: &mut TestGame, p: PlayerId, nexus: ObjectId) {
    add_mana(t, p, "C");
    activate_containing(t, p, nexus, "becomes a 1/1").expect("animate");
    t.resolve_all();
    t.g.recompute();
}

#[test]
fn an_animated_nexus_among_effects_on_its_abilities() {
    cr!("613.1f", "613.4b", "613.4c", "613.7a", "613.7b", "702.90b");
    rulesguru!(97, 4070, 6370, 6662);
    supported("Inkmoth Nexus");
    // P1's Melira enters later: the Nexus loses infect and deals ordinary damage.
    let mut t = main_phase(2);
    let nexus = t.battlefield(P0, "Inkmoth Nexus");
    animate_nexus(&mut t, P0, nexus);
    assert!(has(&mut t, nexus, KeywordKind::Infect));
    t.enter(P1, "Melira, Sylvok Outcast");
    assert!(!has(&mut t, nexus, KeywordKind::Infect));
    assert!(has(&mut t, nexus, KeywordKind::Flying));
    t.attack(&[(nexus, Entity::Player(P1))], &[]);
    assert_eq!((t.life(P1), t.g.player(P1).poison()), (19, 0));
    // Animated, equipped with Colossus Hammer and animated again: it flies again.
    let mut t = main_phase(2);
    let nexus = t.battlefield(P0, "Inkmoth Nexus");
    animate_nexus(&mut t, P0, nexus);
    attach_new(&mut t, P0, "Colossus Hammer", nexus);
    assert!(!has(&mut t, nexus, KeywordKind::Flying));
    animate_nexus(&mut t, P0, nexus);
    assert!(has(&mut t, nexus, KeywordKind::Flying) && has(&mut t, nexus, KeywordKind::Infect));
    assert_eq!(t.pt(nexus), (11, 11));
    let line = "Artifact Creature Land — Blinkmoth Phyrexian";
    assert_eq!(types(&mut t, nexus), line);
    // Dress Down after the animation: no abilities at all.
    let mut t = main_phase(2);
    let nexus = t.battlefield(P0, "Inkmoth Nexus");
    animate_nexus(&mut t, P0, nexus);
    cast_out(&mut t, P1, "Dress Down", "UC", &[]);
    assert_eq!(types(&mut t, nexus), line);
    assert_eq!((t.pt(nexus), ability_count(&mut t, nexus)), ((1, 1), 0));
    // Dress Down before it: only what the animation gave.
    let mut t = main_phase(2);
    t.battlefield(P1, "Dress Down");
    let nexus = t.battlefield(P0, "Inkmoth Nexus");
    animate_nexus(&mut t, P0, nexus);
    assert_eq!((t.pt(nexus), ability_count(&mut t, nexus)), ((1, 1), 2));
    assert!(has(&mut t, nexus, KeywordKind::Flying) && has(&mut t, nexus, KeywordKind::Infect));
    assert_eq!(taps_for(&mut t, nexus), "");
}

#[test]
fn painters_servant_colors_everything_after_losing_its_abilities() {
    cr!("613.1e", "613.1f", "613.6", "701.3b", "702.16d", "704.5n");
    rulesguru!(104, 6682);
    let servant = |t: &mut TestGame| {
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        t.enter(P0, "Painter's Servant")
    };
    // Dress Down: both are blue.
    let mut t = main_phase(2);
    let s = servant(&mut t);
    let down = cast_out(&mut t, P1, "Dress Down", "UC", &[]);
    assert_eq!(ability_count(&mut t, s), 0);
    assert_eq!(
        (colors(&mut t, s), colors(&mut t, down)),
        ("U".into(), "U".into())
    );
    let land = t.battlefield(P1, "Wastes");
    assert_eq!(colors(&mut t, land), "U");
    // Turn: it's red. Sword of Body and Mind, still blue, can be attached to it and gives it
    // protection from blue, so the Sword becomes unattached.
    let mut t = main_phase(2);
    let s = servant(&mut t);
    let sword = t.battlefield(P0, "Sword of Body and Mind");
    let turn = t.hand(P1, "Turn // Burn");
    add_mana(&mut t, P1, "UCC");
    t.g.turn.priority = Some(P1);
    t.cast(P1, turn).method(CastMethod::Half(0)).target(s).go();
    t.resolve_all();
    assert_eq!(types(&mut t, s), "Artifact Creature — Weird");
    assert_eq!((t.pt(s), ability_count(&mut t, s)), ((0, 1), 0));
    // "Becomes a red Weird" sets its color in layer 5, later than its own effect.
    assert_eq!(colors(&mut t, s), "R");
    assert_eq!(colors(&mut t, sword), "U");
    add_mana(&mut t, P0, "CC");
    t.activate(P0, sword, 0, &[obj(s)]).unwrap();
    t.resolve();
    t.settle();
    assert_eq!(attached_to(&t, sword), None);
    assert!(t.on_battlefield(sword));
    assert_eq!(t.pt(s), (0, 1));
}

#[test]
fn past_in_flames_after_yixlid_jailer_gives_flashback() {
    cr!("613.1f", "613.7b", "702.34a");
    rulesguru!(346);
    supported("Angrath's Fury");
    for (jailer_first, ok) in [(true, true), (false, false)] {
        let mut t = main_phase(2);
        let mut jailer = None;
        if jailer_first {
            jailer = Some(t.battlefield(P1, "Yixlid Jailer"));
        }
        let fury = t.graveyard(P0, "Angrath's Fury");
        cast_out(&mut t, P0, "Past in Flames", "RCCC", &[]);
        let jailer = jailer.unwrap_or_else(|| t.battlefield(P1, "Yixlid Jailer"));
        t.g.recompute();
        add_mana(&mut t, P0, "BRCCC");
        t.answer_yes(P0, false);
        let r = t
            .cast(P0, fury)
            .method(CastMethod::Keyword(KeywordKind::Flashback))
            .target(jailer)
            .target(P1)
            .try_go();
        assert_eq!(r.is_ok(), ok, "Jailer first: {jailer_first}");
        t.resolve_all();
        assert_eq!(t.on_battlefield(jailer), !ok);
        assert_eq!(t.in_exile("Angrath's Fury"), ok);
    }
}

#[test]
fn mirrorweave_copies_figure_of_destinys_printed_values() {
    cr!("707.2", "613.1a", "613.4b", "613.4c", "613.1f");
    rulesguru!(361);
    supported("Figure of Destiny");
    let mut t = main_phase(2);
    let knight = t.battlefield(P0, "Besotted Knight");
    attach_new(&mut t, P1, "Lignify", knight);
    let figure = t.battlefield(P0, "Figure of Destiny");
    let maaka = t.battlefield(P0, "Feral Maaka");
    for (cost, i) in [("R", 0), ("RRR", 1), ("RRRRRR", 2)] {
        add_mana(&mut t, P0, cost);
        t.activate(P0, figure, i, &[]).unwrap();
        t.resolve_all();
    }
    t.g.recompute();
    assert_eq!(t.pt(figure), (8, 8));
    cast_out(&mut t, P0, "Giant Growth", "G", &[obj(maaka)]);
    cast_out(&mut t, P0, "Mirrorweave", "WWCC", &[obj(figure)]);
    // The Maaka is a 1/1 Kithkin Figure of Destiny with +3/+3.
    assert_eq!(t.obj_now(maaka).chars.name.as_str(), "Figure of Destiny");
    assert_eq!(types(&mut t, maaka), "Creature — Kithkin");
    assert_eq!((t.pt(maaka), ability_count(&mut t, maaka)), ((4, 4), 3));
    assert_eq!(colors(&mut t, maaka), "WR");
    // Lignify still applies to the Knight's new self.
    assert_eq!(t.obj_now(knight).chars.name.as_str(), "Figure of Destiny");
    assert_eq!(types(&mut t, knight), "Creature — Treefolk");
    assert_eq!((t.pt(knight), ability_count(&mut t, knight)), ((0, 4), 0));
    assert_eq!(colors(&mut t, knight), "WR");
}

#[test]
fn maximum_hand_size_effects_apply_in_timestamp_order() {
    cr!("613.11", "613.7a", "402.2", "514.1");
    rulesguru!(415, 1554);
    // Trusted Advisor after Recycle: two, then two more.
    let mut t = main_phase(2);
    for _ in 0..7 {
        t.hand(P0, "Island");
    }
    t.battlefield(P0, "Recycle");
    t.battlefield(P0, "Trusted Advisor");
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.hand_size(P0), 4);
    // Recycle after Trusted Advisor: it's two.
    let mut t = main_phase(2);
    for _ in 0..6 {
        t.hand(P0, "Island");
    }
    t.battlefield(P0, "Trusted Advisor");
    cast_out(&mut t, P0, "Recycle", "GGCCCC", &[]);
    assert_eq!(t.hand_size(P0), 6);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.hand_size(P0), 2);
}

#[test]
fn havengul_lich_gains_nothing_from_a_card_without_abilities() {
    cr!("601.2a", "613.1f", "602.1");
    ruling!("Havengul Lich", "as it existed in the graveyard");
    rulesguru!(503);
    supported("Havengul Lich");
    for (jailer, gains) in [(true, false), (false, true)] {
        let mut t = main_phase(2);
        if jailer {
            t.battlefield(P1, "Yixlid Jailer");
        }
        let agent = t.graveyard(P1, "Agent of Kotis");
        let lich = t.battlefield(P0, "Havengul Lich");
        t.g.recompute();
        add_mana(&mut t, P0, "C");
        t.activate(P0, lich, 0, &[obj(agent)]).unwrap();
        t.resolve_all();
        add_mana(&mut t, P0, "UC");
        assert!(castable(&mut t, P0, agent));
        t.cast(P0, agent).go();
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Agent of Kotis").len(), 1);
        assert_eq!(has_text(&mut t, lich, "Put two +1/+1 counters"), gains);
    }
}

#[test]
fn duplicant_doesnt_see_the_exiled_cards_counters() {
    cr!("613.4b", "613.4c", "122.1a");
    rulesguru!(614);
    supported("Duplicant");
    // Duplicant's effect applies in layer 7b, before the counters Skullbriar keeps in exile.
    let mut t = main_phase(2);
    let skull = t.battlefield(P1, "Skullbriar, the Walking Grave");
    t.g.objects[skull.0 as usize]
        .counters
        .insert("+1/+1".into(), 3);
    t.g.recompute();
    assert_eq!(t.pt(skull), (4, 4));
    t.answer_targets(P0, &[obj(skull)]);
    t.answer_yes(P0, true);
    let dup = t.enter(P0, "Duplicant");
    t.resolve_all();
    let skull = t.g.current(skull);
    assert_eq!(t.zone(skull), Zone::Exile);
    assert_eq!(t.counters(skull, "+1/+1"), 3);
    t.g.recompute();
    assert_eq!(t.pt(dup), (1, 1));
    assert_eq!(
        types(&mut t, dup),
        "Artifact Creature — Elemental Shapeshifter Zombie"
    );
}

#[test]
fn a_token_name_that_is_also_a_card_name_matches_every_creature_name() {
    cr!("201.2a", "201.4a", "111.4", "612.7");
    rulesguru!(646);
    question!("no-mercy", "3-12");
    supported("Bile Blight");
    let mut t = main_phase(2);
    let seeder = t.battlefield(P0, "Cloudseeder");
    attach_new(&mut t, P0, "Spy Kit", seeder);
    t.hand(P0, "Island");
    add_mana(&mut t, P0, "U");
    t.activate(P0, seeder, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Cloud Sprite"]);
    let token = t.named_on_battlefield("Cloud Sprite")[0];
    cast_out(&mut t, P1, "Bile Blight", "BB", &[obj(token)]);
    assert!(!t.on_battlefield(seeder) && !t.on_battlefield(token));
}

#[test]
fn celestial_dawns_colorless_restriction_beats_an_older_permission() {
    cr!("609.4b", "101.2");
    interp!("only-as-colorless-before-other-spend-permissions");
    rulesguru!(665);
    for (mana, ok) in [("B", false), ("W", true)] {
        let mut t = main_phase(2);
        t.battlefield(P0, "Celestial Dawn");
        let grenzo = t.battlefield(P0, "Grenzo, Havoc Raiser");
        t.library_top(P1, "Fugitive Wizard");
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        t.attack(&[(grenzo, Entity::Player(P1))], &[]);
        t.resolve_all();
        t.advance_to(P0, Step::PostcombatMain);
        assert!(t.in_exile("Fugitive Wizard"));
        let wizard =
            t.g.exile
                .iter()
                .copied()
                .find(|o| t.g.obj(*o).chars.name == "Fugitive Wizard")
                .unwrap();
        add_mana(&mut t, P0, mana);
        t.g.turn.priority = Some(P0);
        assert_eq!(t.cast(P0, wizard).try_go().is_ok(), ok, "{mana}");
    }
}

#[test]
fn equipping_the_same_creature_again_gives_no_new_timestamp() {
    cr!("701.3b", "613.7e", "613.1f");
    rulesguru!(776, 2966);
    supported("Tightening Coils");
    supported("Cliffhaven Kitesail");
    let mut t = main_phase(2);
    let myr = t.battlefield(P0, "Alpha Myr");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let kite = attach_new(&mut t, P0, "Cliffhaven Kitesail", myr);
    attach_new(&mut t, P1, "Tightening Coils", myr);
    assert!(!has_kw(&t, myr, KeywordKind::Flying));
    add_mana(&mut t, P0, "CC");
    t.activate(P0, kite, 0, &[obj(myr)]).unwrap();
    t.resolve_all();
    assert!(!has(&mut t, myr, KeywordKind::Flying));
    // Moved away and back, it does get one.
    for target in [bears, myr] {
        add_mana(&mut t, P0, "CC");
        t.activate(P0, kite, 0, &[obj(target)]).unwrap();
        t.resolve_all();
    }
    assert!(has(&mut t, myr, KeywordKind::Flying));
    // Colossus Hammer takes flying away, a later Aboshan's Desire gives it.
    let mut t = main_phase(2);
    let yargle = t.battlefield(P0, "Yargle, Goliath of Otaria");
    attach_new(&mut t, P0, "Colossus Hammer", yargle);
    attach_new(&mut t, P0, "Aboshan's Desire", yargle);
    assert!(has(&mut t, yargle, KeywordKind::Flying));
}

#[test]
fn wayward_angel_among_effects_that_remove_its_abilities() {
    cr!("613.6", "613.1e", "613.1f", "613.4b", "613.4c", "613.7f");
    rulesguru!(807, 811, 3868);
    supported("Wayward Angel");
    supported("Turn to Frog");
    // Turn to Frog is later: it's a blue Frog, 1/1 with the Angel's own +3/+3, which started
    // to apply in layer 5.
    let mut t = main_phase(2);
    fill_graveyard(&mut t, 7);
    let angel = t.battlefield(P0, "Wayward Angel");
    assert_eq!(colors(&mut t, angel), "B");
    cast_out(&mut t, P1, "Turn to Frog", "UC", &[obj(angel)]);
    assert_eq!(types(&mut t, angel), "Creature — Frog");
    assert_eq!(colors(&mut t, angel), "U");
    assert_eq!((t.pt(angel), ability_count(&mut t, angel)), ((4, 4), 0));
    // Manifested, turned into a Frog and then turned face up: its effect is the later one.
    let mut t = main_phase(2);
    fill_graveyard(&mut t, 7);
    let angel = manifest_card(&mut t, P0, "Wayward Angel");
    cast_out(&mut t, P1, "Turn to Frog", "UC", &[obj(angel)]);
    assert_eq!((t.pt(angel), colors(&mut t, angel)), ((1, 1), "U".into()));
    add_mana(&mut t, P0, "WWCCCC");
    assert!(turn_face_up(&mut t, P0, angel));
    assert_eq!(types(&mut t, angel), "Creature — Frog");
    assert_eq!(colors(&mut t, angel), "B");
    assert_eq!((t.pt(angel), ability_count(&mut t, angel)), ((4, 4), 2));
    assert!(has(&mut t, angel, KeywordKind::Trample));
    assert!(has_text(&mut t, angel, "sacrifice a creature"));
    // Humility and Muraganda Petroglyphs: 1/1, +3/+3 and, without abilities, +2/+2.
    let mut t = main_phase(2);
    fill_graveyard(&mut t, 7);
    t.battlefield(P0, "Muraganda Petroglyphs");
    let angel = t.battlefield(P0, "Wayward Angel");
    t.battlefield(P1, "Humility");
    assert_eq!(colors(&mut t, angel), "B");
    assert_eq!((t.pt(angel), ability_count(&mut t, angel)), ((6, 6), 0));
    assert_eq!(types(&mut t, angel), "Creature — Angel Horror");
}

#[test]
fn an_ability_lost_in_layer_6_doesnt_change_power() {
    cr!("613.1f", "613.4c", "107.1b");
    rulesguru!(1989);
    let mut t = main_phase(2);
    fill_graveyard(&mut t, 4);
    let elite = t.battlefield(P0, "Liliana's Elite");
    t.g.recompute();
    assert_eq!(t.pt(elite), (5, 5));
    attach_new(&mut t, P1, "Mystic Subdual", elite);
    assert_eq!(t.pt(elite), (-1, 1));
}

#[test]
fn a_resolved_effect_changing_characteristics_applies_to_what_was_there() {
    cr!("611.2c", "608.2h");
    rulesguru!(1788, 2051, 2733, 6029);
    // Klothys's Design: X is the devotion as it resolves (one of two Baloths was destroyed in
    // response); a creature cast later gets nothing.
    let mut t = main_phase(2);
    let a = t.battlefield(P0, "Enormous Baloth");
    let b = t.battlefield(P0, "Enormous Baloth");
    let design = t.hand(P0, "Klothys's Design");
    cast_for(&mut t, P0, design, "GCCCCC", &[]);
    cast_out(&mut t, P1, "Murder", "BBC", &[obj(b)]);
    assert_eq!(t.pt(a), (8, 8));
    let centaur = cast_out(&mut t, P0, "Swordwise Centaur", "GG", &[]);
    assert_eq!((t.pt(a), t.pt(centaur)), ((8, 8), (3, 2)));
    // Two Rallying Roars, then three tokens: Garruk's Packleader draws nothing.
    let mut t = main_phase(2);
    let leader = t.battlefield(P0, "Garruk's Packleader");
    for _ in 0..2 {
        cast_out(&mut t, P0, "Rallying Roar", "WCC", &[]);
    }
    assert_eq!(t.pt(leader), (6, 6));
    cast_out(&mut t, P0, "Captain's Call", "WCCC", &[]);
    assert_eq!(token_names(&t, P0).len(), 3);
    assert_eq!(triggered_from(&t, leader), 0);
    // Tortoise Formation, then another creature.
    let mut t = main_phase(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    cast_out(&mut t, P0, "Tortoise Formation", "UCCC", &[]);
    let horn = cast_out(&mut t, P0, "Garruk's Gorehorn", "GCCCC", &[]);
    assert!(has(&mut t, bears, KeywordKind::Shroud));
    assert!(!has(&mut t, horn, KeywordKind::Shroud));
    // Magmatic Chasm changes no characteristics: it applies to later creatures too.
    let mut t = main_phase(2);
    let attacker = t.battlefield(P0, "Hill Giant");
    let foot = t.battlefield(P1, "Foot Soldiers");
    cast_out(&mut t, P0, "Magmatic Chasm", "RC", &[]);
    let merfolk = cast_out(&mut t, P1, "Merfolk of the Depths", "UUCCCC", &[]);
    assert!(t.on_battlefield(merfolk));
    crate::r_s01_common::attack_with(&mut t, &[(attacker, Entity::Player(P1))]);
    for blocker in [foot, merfolk] {
        assert!(!legal_blocks(&mut t, P1, &[(blocker, attacker)]));
    }
}

#[test]
fn a_mutating_creature_under_a_face_down_one_gives_no_abilities() {
    cr!("731.2e", "613.2a", "613.2b", "702.140d", "702.140e", "708.2");
    rulesguru!(1900, 2811);
    supported("Insatiable Hemophage");
    let mut t = main_phase(2);
    let m = manifest_card(&mut t, P0, "Grizzly Bears");
    mutate_onto(&mut t, P0, "Insatiable Hemophage", "BCC", m, false);
    assert!(is_plain_face_down_2_2(&t, m));
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    // Under Humility, a Vulpikeet that mutates on top is a 1/1 whose trigger doesn't exist.
    let mut t = main_phase(2);
    t.battlefield(P1, "Humility");
    let lizard = t.battlefield(P0, "Lizard Warrior");
    mutate_onto(&mut t, P0, "Vulpikeet", "WCC", lizard, true);
    assert_eq!(t.obj_now(lizard).chars.name.as_str(), "Vulpikeet");
    assert_eq!((t.pt(lizard), ability_count(&mut t, lizard)), ((1, 1), 0));
    assert_eq!(t.counters(lizard, "+1/+1"), 0);
}

#[test]
fn the_remaining_keyword_counter_has_the_newest_ones_timestamp() {
    cr!("613.7c", "613.1f", "122.1b");
    rulesguru!(1932);
    supported("Spontaneous Flight");
    supported("Hex Parasite");
    for (second, flies) in [(true, true), (false, false)] {
        let mut t = main_phase(2);
        let dragon = t.battlefield(P0, "Mist Dragon");
        let parasite = t.battlefield(P0, "Hex Parasite");
        cast_out(&mut t, P0, "Spontaneous Flight", "WCC", &[obj(dragon)]);
        assert!(has(&mut t, dragon, KeywordKind::Flying));
        activate_containing(&mut t, P0, dragon, "loses flying").unwrap();
        t.resolve_all();
        assert!(!has(&mut t, dragon, KeywordKind::Flying));
        if second {
            cast_out(&mut t, P0, "Spontaneous Flight", "WCC", &[obj(dragon)]);
            assert!(has(&mut t, dragon, KeywordKind::Flying));
            add_mana(&mut t, P0, "CB");
            t.answer(P0, DecisionKind::X, Answer::Number(1));
            t.answer(P0, DecisionKind::Number, Answer::Number(1));
            t.activate(P0, parasite, 0, &[obj(dragon)]).unwrap();
            t.resolve_all();
        }
        assert_eq!(t.counters(dragon, "flying"), 1);
        assert_eq!(has(&mut t, dragon, KeywordKind::Flying), flies);
    }
}

#[test]
fn populating_a_mutated_token_copies_the_whole_merged_permanent() {
    cr!("701.36a", "731.2a", "731.2d", "702.140e", "707.2");
    rulesguru!(1940);
    supported("Migratory Greathorn");
    let mut t = main_phase(2);
    let goblin = {
        let def = mtg_engine::card::CardDb::global().token("Goblin").unwrap();
        let id = t.place_def(P0, def, Zone::Battlefield);
        t.g.objects[id.0 as usize].kind = mtg_engine::object::ObjKind::Token;
        t.g.recompute();
        id
    };
    let was = (t.pt(goblin), colors(&mut t, goblin), types(&mut t, goblin));
    mutate_onto(&mut t, P0, "Migratory Greathorn", "GCC", goblin, false);
    assert!(t.obj_now(goblin).is_token());
    assert!(has_text(&mut t, goblin, "mutates"));
    let accord = t.hand(P0, "Coursers' Accord");
    cast_for(&mut t, P0, accord, "GWCCCC", &[]);
    t.answer_choose(P0, &[obj(goblin)]);
    t.resolve_all();
    assert_eq!(token_names(&t, P0), ["Centaur Token", "Goblin", "Goblin"]);
    let copy = t
        .named_on_battlefield("Goblin")
        .into_iter()
        .find(|o| *o != goblin)
        .unwrap();
    assert_eq!((t.pt(copy), colors(&mut t, copy), types(&mut t, copy)), was);
    assert!(has(&mut t, copy, KeywordKind::Mutate) && has_text(&mut t, copy, "mutates"));
}

#[test]
fn a_creature_phased_out_until_an_enchantment_leaves_comes_back_with_its_aura() {
    cr!("610.4", "702.26g", "702.26a");
    rulesguru!(2154, 2779);
    supported("Oubliette");
    let mut t = main_phase(2);
    let devils = t.battlefield(P1, "Riot Devils");
    let aura = attach_new(&mut t, P1, "Phyresis", devils);
    t.answer_targets(P0, &[obj(devils)]);
    let o = t.enter(P0, "Oubliette");
    t.resolve_all();
    assert!(t.obj(devils).phased_out && t.obj(aura).phased_out);
    // It doesn't phase in during its controller's untap step.
    t.advance_to(P1, Step::PrecombatMain);
    assert!(t.obj(devils).phased_out);
    cast_out(&mut t, P1, "Mortify", "WBC", &[obj(o)]);
    assert!(!t.obj(devils).phased_out && !t.obj(aura).phased_out);
    assert!(tapped(&t, devils));
    assert_eq!(attached_to(&t, aura), Some(obj(devils)));
    assert!(has(&mut t, devils, KeywordKind::Infect));
}

#[test]
fn deaths_shadow_changes_as_the_life_total_does() {
    cr!("611.3b", "704.3", "120.6");
    rulesguru!(4460);
    // No land entered: 1 damage to P1 (12 life) and 1 to its 1/1 Death's Shadow; 3 of each
    // with landfall. It's never seen with lethal damage.
    for (land, life, pt) in [(false, 11, (2, 2)), (true, 9, (4, 4))] {
        let mut t = main_phase(2);
        t.g.players[1].life = 12;
        let shadow = t.battlefield(P1, "Death's Shadow");
        if land {
            let m = t.hand(P0, "Mountain");
            t.play_land(P0, m).unwrap();
        }
        t.g.recompute();
        assert_eq!(t.pt(shadow), (1, 1));
        cast_out(
            &mut t,
            P0,
            "Searing Blaze",
            "RR",
            &[Entity::Player(P1), obj(shadow)],
        );
        assert_eq!(t.life(P1), life);
        assert!(t.on_battlefield(shadow));
        assert_eq!(t.pt(shadow), pt);
        assert_eq!(t.obj_now(shadow).damage as i32, 12 - life);
    }
}

#[test]
fn dress_down_and_abilities_that_apply_before_or_after_layer_6() {
    cr!("613.1d", "613.1f", "613.4a", "614.12", "704.5j", "107.2", "603.6a");
    rulesguru!(4747, 5085, 6641);
    supported("Aeve, Progenitor Ooze");
    supported("Dress Down");
    // Aeve after two other spells: two copies. The tokens aren't legendary (layer 4), and
    // no Ooze has a counter (it has no such ability on the battlefield).
    let mut t = main_phase(2);
    t.battlefield(P1, "Dress Down");
    for _ in 0..2 {
        cast_out(&mut t, P0, "Ornithopter", "", &[]);
    }
    cast_out(&mut t, P0, "Aeve, Progenitor Ooze", "GGGCC", &[]);
    let oozes = t.named_on_battlefield("Aeve, Progenitor Ooze");
    assert_eq!(oozes.len(), 3);
    for o in oozes {
        assert_eq!((t.pt(o), t.counters(o, "+1/+1")), ((2, 2), 0));
        let legend = t.obj(o).chars.supertypes.contains(Supertype::Legendary);
        assert_eq!(legend, !t.obj(o).is_token());
    }
    // A crewed Unlicensed Hearse loses the ability defining its power and toughness.
    let mut t = main_phase(2);
    let hearse = t.battlefield(P0, "Unlicensed Hearse");
    let crew = t.battlefield(P0, "Hill Giant");
    let g: Vec<ObjectId> = (0..2).map(|_| t.graveyard(P1, "Grizzly Bears")).collect();
    t.answer_targets(P0, &[obj(g[0]), obj(g[1])]);
    activate_containing(&mut t, P0, hearse, "Exile up to two").unwrap();
    t.resolve_all();
    t.answer_choose(P0, &[obj(crew)]);
    t.activate(P0, hearse, 1, &[]).unwrap();
    t.resolve_all();
    t.g.recompute();
    assert!(t.obj_now(hearse).is_creature());
    assert_eq!(t.pt(hearse), (2, 2));
    let down = t.hand(P0, "Dress Down");
    cast_for(&mut t, P0, down, "UC", &[]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Unlicensed Hearse"));
    // Elesh Norn has lost its abilities when Dress Down's own trigger is counted.
    let mut t = main_phase(2);
    t.battlefield(P0, "Elesh Norn, Mother of Machines");
    let hand = t.hand_size(P0);
    let d = cast_out(&mut t, P0, "Dress Down", "UC", &[]);
    assert_eq!(triggered_from(&t, d), 1);
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn finale_of_devastation_gives_haste_under_humility() {
    cr!("613.1f", "613.7b", "613.4b", "613.4c");
    rulesguru!(4985);
    supported("Finale of Devastation");
    let mut t = main_phase(2);
    t.battlefield(P1, "Humility");
    let angel = t.library_top(P0, "Serra Angel");
    let c = t.hand(P0, "Finale of Devastation");
    add_mana(&mut t, P0, "GGCCCCCCCCCC");
    t.cast(P0, c).x(10).go();
    t.answer_choose(P0, &[obj(angel)]);
    t.resolve_all();
    assert!(t.on_battlefield(angel));
    assert!(has(&mut t, angel, KeywordKind::Haste));
    assert_eq!((t.pt(angel), ability_count(&mut t, angel)), ((11, 11), 1));
}

#[test]
fn changing_elf_to_saproling_on_elvish_archdruid() {
    cr!("612.1", "612.2", "613.1c");
    rulesguru!(5568);
    let mut t = main_phase(2);
    let druid = t.battlefield(P0, "Elvish Archdruid");
    let elf = t.battlefield(P0, "Llanowar Elves");
    let sap = saproling(&mut t, P0);
    crate::r_p198_common::choose_words(&mut t, P0, &["Elf", "Saproling"]);
    cast_out(&mut t, P0, "Artificial Evolution", "U", &[obj(druid)]);
    assert_eq!(types(&mut t, druid), "Creature — Druid Saproling");
    assert_eq!(t.obj_now(druid).chars.name.as_str(), "Elvish Archdruid");
    assert_eq!(
        (t.pt(sap), t.pt(elf), t.pt(druid)),
        ((2, 2), (1, 1), (2, 2))
    );
    t.activate(P0, druid, 0, &[]).unwrap();
    assert_eq!(t.g.player(P0).mana_pool.total(), 2);
}

#[test]
fn champion_of_the_flame_survives_skullclamp() {
    cr!("613.5", "704.3", "704.5f");
    rulesguru!(6425);
    let mut t = main_phase(2);
    let champion = t.battlefield(P0, "Champion of the Flame");
    let clamp = t.battlefield(P0, "Skullclamp");
    add_mana(&mut t, P0, "C");
    t.activate(P0, clamp, 0, &[obj(champion)]).unwrap();
    t.resolve_all();
    assert!(t.on_battlefield(champion));
    assert_eq!(t.pt(champion), (4, 2));
}

#[test]
fn attack_triggers_in_every_order_deal_24_26_or_28() {
    cr!("603.3b", "608.2h", "702.91a", "508.4");
    rulesguru!(32);
    supported("Hero of Bladehold");
    // Hero of Bladehold (battle cry, two attacking tokens), Nobilis of War (+2/+0) and
    // Akroan Hoplite (+X/+0 for the attacking creatures).
    let mut totals = std::collections::BTreeSet::new();
    for a in 0..3 {
        for b in 0..2 {
            let rest: Vec<usize> = (0..3).filter(|i| *i != a).collect();
            let order = vec![a, rest[b], rest[1 - b]];
            let mut t = main_phase(2);
            t.g.players[1].life = 100;
            let hero = t.battlefield(P0, "Hero of Bladehold");
            let nobilis = t.battlefield(P0, "Nobilis of War");
            let hoplite = t.battlefield(P0, "Akroan Hoplite");
            t.answer(P0, DecisionKind::Order, Answer::Indices(order));
            t.attack(
                &[
                    (hero, Entity::Player(P1)),
                    (nobilis, Entity::Player(P1)),
                    (hoplite, Entity::Player(P1)),
                ],
                &[],
            );
            totals.insert(100 - t.life(P1));
        }
    }
    assert_eq!(totals.into_iter().collect::<Vec<_>>(), [24, 26, 28]);
}

#[test]
fn deals_no_damage_to_a_creature_that_no_longer_flies() {
    cr!("608.2c", "611.3a", "613.1f");
    rulesguru!(827);
    supported("Sagittars' Volley");
    let mut t = main_phase(2);
    let archetype = t.battlefield(P1, "Archetype of Imagination");
    let arbor = t.battlefield(P1, "Dryad Arbor");
    assert!(has(&mut t, arbor, KeywordKind::Flying));
    cast_out(&mut t, P0, "Sagittars' Volley", "GCC", &[obj(archetype)]);
    assert!(!t.on_battlefield(archetype));
    assert!(t.on_battlefield(arbor));
    assert_eq!(t.obj_now(arbor).damage, 0);
}
