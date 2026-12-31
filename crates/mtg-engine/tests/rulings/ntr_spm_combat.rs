//! Situations of the "Name the Rule" quiz on Marvel's Spider-Man (docs/question-sets/README.md)
//! in our own words: attacking, and combat damage.

use crate::ntr_common::*;
use crate::r_s01_common::{attack_with, stack_library};
use crate::r_s06_common::attach_new;
use crate::r_s09_common::{attacks_now, declare, legal_attack, to_combat};
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn cards_drawn_by_modified_attackers_that_connect() {
    cr!("702.19b", "510.1c", "510.2", "700.9", "608.2h");
    ruling!(
        "Biorganic Carapace",
        "The number of modified creatures you control is counted at the time the ability resolves, not the time that damage was dealt."
    );
    question!("name-the-rule", "spm-5");
    let drawn = |to_cat: i64| {
        let mut t = game(&[
            "SP//dr, Piloted by Peni",
            "Spider-Mobile",
            "Biorganic Carapace",
            "Massacre Girl, Known Killer",
            "Venomized Cat",
        ]);
        let spdr = t.battlefield(P0, "SP//dr, Piloted by Peni");
        let mobiles = [0, 1].map(|_| {
            let giant = t.battlefield(P0, "Hill Giant");
            let mobile = t.battlefield(P0, "Spider-Mobile");
            crew(&mut t, P0, mobile, giant);
            mobile
        });
        let [equipped, countered] = mobiles;
        attach_new(&mut t, P0, "Biorganic Carapace", equipped);
        counters(&mut t, countered, "+1/+1", 1);
        let girl = t.battlefield(P1, "Massacre Girl, Known Killer");
        let cat = t.battlefield(P1, "Venomized Cat");
        attack_with(&mut t, &[spdr, equipped, countered].map(|a| (a, P1.into())));
        t.resolve_all();
        assert_eq!((t.pt(equipped), t.pt(countered)), ((6, 6), (5, 5)));
        let answer = Answer::Numbers(vec![to_cat, 6 - to_cat]);
        t.answer(P0, DecisionKind::Damage, answer);
        block_to_damage(&mut t, P1, &[(girl, spdr), (cat, equipped)]);
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert!(!t.on_battlefield(spdr) && !t.on_battlefield(equipped));
        assert_eq!(t.life(P1), 20 - 5 - (6 - to_cat as i32));
        t.hand_size(P0) - hand
    };
    assert_eq!(drawn(6), 1);
    assert_eq!(drawn(3), 3);
}

#[test]
fn cosmic_spider_mans_ability_resolves_without_it() {
    cr!("113.7a", "611.2c", "508.1a", "117.3b");
    question!("name-the-rule", "spm-18");
    let mut t = game(&[
        "Cosmic Spider-Man",
        "Web of Life and Destiny",
        "Web-Warriors",
        "Spectacular Tactics",
        "Spider-Rex, Daring Dino",
    ]);
    let cosmic = t.battlefield(P0, "Cosmic Spider-Man");
    t.battlefield(P0, "Web of Life and Destiny");
    t.battlefield(P0, "Web of Life and Destiny");
    let mut top = vec!["Web-Warriors"];
    top.extend(["Forest"; 4]);
    top.push("Spider-Rex, Daring Dino");
    let top = stack_library(&mut t, P0, &top);
    let (warriors, rex) = (top[0], top[5]);
    t.advance_to(P0, Step::BeginningOfCombat);
    crate::rulesguru_rg08_common::order(&mut t, P0, &[0, 1, 2]);
    t.settle();
    assert_eq!(waiting(&t), 3);
    assert_eq!(t.g.ability_source_of(t.g.stack[0]), cosmic);
    t.answer_choose(P0, &[o(warriors)]);
    t.resolve();
    assert!(t.on_battlefield(warriors));
    let tactics = t.hand(P1, "Spectacular Tactics");
    add_mana(&mut t, P1, "CW");
    t.cast(P1, tactics).modes(&[1]).target(cosmic).go();
    t.resolve();
    assert!(!t.on_battlefield(cosmic));
    // Web-Warriors' own ability, then the other Web's.
    t.resolve();
    t.answer_choose(P0, &[o(rex)]);
    t.resolve();
    assert!(t.on_battlefield(rex));
    t.resolve_all();
    let (warriors, rex) = (t.g.current(warriors), t.g.current(rex));
    let attacks = [(warriors, P1.into()), (rex, P1.into())];
    assert!(legal_attack(&mut t, &attacks));
    declare(&mut t, P0, &attacks);
    block_to_damage(&mut t, P1, &[]);
    t.resolve_all();
    let dealt: Vec<_> = combat_damage(&t).iter().map(|d| (d.0, d.2)).collect();
    assert_eq!(dealt.iter().map(|d| d.1).sum::<u32>(), 10);
    assert!(dealt.contains(&(warriors, 4)) && dealt.contains(&(rex, 6)));
    assert_eq!(t.life(P1), 10);
}

#[test]
fn counters_on_wildwood_scourge_after_kravens_fight_with_two_spiders() {
    cr!("510.4", "603.2c", "510.1c", "603.10a", "122.6");
    question!("name-the-rule", "spm-19");
    let on_scourge = |damage: [i64; 3]| {
        let mut t = game(&[
            "Wildwood Scourge",
            "Kraven the Hunter",
            "Great Train Heist",
            "Strength of Will",
        ]);
        let scourge = t.battlefield(P0, "Wildwood Scourge");
        counters(&mut t, scourge, "+1/+1", 1);
        let kraven = t.battlefield(P0, "Kraven the Hunter");
        let blockers = [0, 1].map(|_| t.battlefield(P1, "Goblin Piker"));
        attack_with(&mut t, &[(kraven, P1.into())]);
        let blocks = blockers.map(|b| (b, kraven));
        t.answer(
            P1,
            DecisionKind::Blockers,
            Answer::Blockers(blocks.to_vec()),
        );
        t.advance_to(P0, Step::DeclareBlockers);
        let heist = t.hand(P1, "Great Train Heist");
        add_mana(&mut t, P1, "RCC");
        t.cast(P1, heist).modes(&[1]).go();
        respond(&mut t, P0, "Strength of Will", "CG", &[o(kraven)]);
        t.resolve_all();
        assert_eq!(t.pt(blockers[0]), (3, 1));
        t.advance_to(P0, Step::FirstStrikeDamage);
        t.resolve_all();
        // Dealt 3 damage by each at the same time: one ability, one more counter.
        assert_eq!(t.counters(kraven, "+1/+1"), 6);
        assert_eq!(t.counters(scourge, "+1/+1"), 2);
        t.answer(P0, DecisionKind::Damage, Answer::Numbers(damage.to_vec()));
        t.advance_to(P0, Step::EndOfCombat);
        t.resolve_all();
        let died = blockers.iter().filter(|b| !t.on_battlefield(**b)).count();
        (died, t.counters(scourge, "+1/+1"))
    };
    assert_eq!(on_scourge([10, 0, 0]), (1, 3));
    assert_eq!(on_scourge([1, 1, 8]), (2, 4));
}

#[test]
fn damage_redirected_to_anti_venom_that_cant_be_prevented() {
    cr!("614.9", "615.12", "615.12a", "510.2");
    question!("name-the-rule", "spm-21");
    let mut t = game(&[
        "Anti-Venom, Horrifying Healer",
        "With Great Power . . .",
        "Spider-Punk",
        "Gwen Stacy // Ghost-Spider",
    ]);
    let healer = t.battlefield(P1, "Anti-Venom, Horrifying Healer");
    attach_new(&mut t, P1, "With Great Power . . .", healer);
    t.battlefield(P0, "Spider-Punk");
    let ghost = t.battlefield(P0, "Gwen Stacy // Ghost-Spider");
    mtg_engine::dfc::transform(&mut t.g, ghost);
    counters(&mut t, ghost, "+1/+1", 3);
    assert_eq!(t.pt(ghost), (7, 7));
    attack_with(&mut t, &[(ghost, P1.into())]);
    block_to_damage(&mut t, P1, &[]);
    assert_eq!(combat_damage(&t), [(ghost, o(healer), 7)]);
    t.resolve_all();
    assert_eq!(t.life(P1), 20);
    assert_eq!(t.counters(healer, "+1/+1"), 7);
    assert_eq!(t.obj_now(healer).damage, 7);
}

#[test]
fn attackers_required_in_the_combat_relentless_assault_adds() {
    cr!("508.1d", "508.4", "508.3a", "508.1a");
    question!("name-the-rule", "spm-23");
    let mut t = game(&[
        "Carnage, Crimson Chaos",
        "Zurgo's Vanguard",
        "Oscorp Research Team",
        "Incite",
        "Relentless Assault",
    ]);
    let vanguard = t.graveyard(P0, "Zurgo's Vanguard");
    t.answer_targets(P0, &[o(vanguard)]);
    let carnage = t.enter(P0, "Carnage, Crimson Chaos");
    t.resolve_all();
    let vanguard = t.g.current(vanguard);
    fresh(&mut t);
    let teams = [0, 1].map(|_| t.battlefield(P1, "Oscorp Research Team"));
    to_combat(&mut t, P0);
    respond(&mut t, P1, "Incite", "R", &[o(carnage)]);
    let at = |ids: &[ObjectId]| ids.iter().map(|i| (*i, P1.into())).collect::<Vec<_>>();
    assert!(legal_attack(&mut t, &at(&[carnage, vanguard])));
    declare(&mut t, P0, &at(&[carnage, vanguard]));
    t.resolve_all();
    let warrior = tokens_of(&t, P0)[0];
    assert!(tapped(&t, warrior));
    t.answer(
        P1,
        DecisionKind::Blockers,
        Answer::Blockers(vec![(teams[0], carnage), (teams[1], vanguard)]),
    );
    main_step(&mut t, P0, Step::PostcombatMain);
    let assault = t.hand(P0, "Relentless Assault");
    cast_for(&mut t, P0, assault, "CCRR", &[]);
    t.resolve_all();
    // The Warrior never attacked: it stays tapped.
    assert!(!tapped(&t, carnage) && !tapped(&t, vanguard) && tapped(&t, warrior));
    t.advance_to(P0, Step::BeginningOfCombat);
    for (attackers, legal) in [
        (vec![carnage, vanguard], true),
        (vec![vanguard], false),
        (vec![carnage], false),
        (vec![], false),
        (vec![carnage, vanguard, warrior], false),
    ] {
        assert_eq!(
            legal_attack(&mut t, &at(&attackers)),
            legal,
            "{attackers:?}"
        );
    }
    declare(&mut t, P0, &[]);
    let attackers: Vec<_> = attacks_now(&t).iter().map(|a| a.0).collect();
    assert!(attackers.contains(&carnage) && attackers.contains(&vanguard));
}

fn tokens_of(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    crate::r_s01_common::tokens(t, p)
}
