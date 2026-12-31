//! Situations of the "Name the Rule" quiz on Marvel's Spider-Man (docs/question-sets/README.md)
//! in our own words: triggered abilities, their targets and their resolution.

use crate::ntr_common::*;
use crate::r_s01_common::{attack_with, stack_library};
use crate::r_s06_common::attach_new;
use crate::r_s24_common::{choose_creature_type, tapped};
use crate::r_s33_common::two_headed_giant;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::{order, top_source};
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn prowler_connives_by_its_own_abilities_after_it_left() {
    cr!("603.2d", "608.2b", "701.50b");
    question!("name-the-rule", "spm-3");
    let mut left_by_first = vec![];
    for stacked in [[0, 1, 2, 3], [3, 2, 1, 0]] {
        let mut t = game(&[
            "Roaming Throne",
            "Prowler, Clawed Thief",
            "Mob Lookout",
            "Bombard",
        ]);
        choose_creature_type(&mut t, P0, "Villain");
        t.enter(P0, "Roaming Throne");
        t.settle();
        let prowler = t.battlefield(P0, "Prowler, Clawed Thief");
        for _ in 0..4 {
            t.hand(P0, "Shorecomber Crab");
        }
        t.enter(P0, "Mob Lookout");
        order(&mut t, P0, &stacked);
        for _ in 0..2 {
            t.answer_targets(P0, &[o(prowler)]);
        }
        t.settle();
        assert_eq!(waiting(&t), 4);
        let first_is_prowlers = top_source(&t) == prowler;
        t.resolve();
        assert_eq!(t.counters(prowler, "+1/+1"), 1);
        respond(&mut t, P1, "Bombard", "CCR", &[o(prowler)]);
        assert!(!t.on_battlefield(prowler));
        // Each time it connives, a card is drawn and one discarded.
        let (library, graveyard) = (t.library_size(P0), t.graveyard_size(P0));
        t.resolve_all();
        let connived = library - t.library_size(P0);
        assert_eq!(t.graveyard_size(P0) - graveyard, connived);
        left_by_first.push((first_is_prowlers, connived));
    }
    left_by_first.sort();
    assert_eq!(left_by_first, [(false, 2), (true, 1)]);
}

#[test]
fn three_kinds_of_modified_tokens_leave_together() {
    cr!("700.9", "603.10a", "702.12b");
    question!("name-the-rule", "spm-4");
    let mut t = game(&[
        "Costume Closet",
        "Robotics Mastery",
        "Future Flight",
        "Death Begets Life",
    ]);
    let closet = t.battlefield(P0, "Costume Closet");
    let tokens = [0; 4].map(|_| saproling(&mut t, P0));
    let mastery = attach_new(&mut t, P0, "Robotics Mastery", tokens[0]);
    counters(&mut t, tokens[1], "stun", 1);
    let flight = attach_new(&mut t, P0, "Future Flight", tokens[2]);
    counters(&mut t, flight, "indestructible", 1);
    // The fourth token isn't modified.
    sorcery(&mut t, P1, "Death Begets Life", "CCCCCBGU", &[]);
    assert!(tokens.iter().all(|c| !t.on_battlefield(*c)));
    assert!(!t.on_battlefield(mastery));
    assert_eq!(waiting(&t), 3);
    t.resolve_all();
    assert_eq!(t.counters(closet, "+1/+1"), 3);
}

#[test]
fn kravens_last_hunt_targets_only_once_the_cards_are_milled() {
    cr!("603.12", "603.3d", "702.11b", "115.1d");
    question!("name-the-rule", "spm-8");
    let mut t = game(&["Kraven's Last Hunt", "Heroic Intervention"]);
    let mine = t.battlefield(P0, "Wall of Stone");
    let theirs = t.battlefield(P1, "Shorecomber Crab");
    stack_library(&mut t, P0, &["Grizzly Bears", "Colossal Dreadmaw"]);
    let from = t.asked().len();
    let saga = t.hand(P0, "Kraven's Last Hunt");
    cast_for(&mut t, P0, saga, "CCCG", &[]);
    t.resolve();
    assert_eq!(waiting(&t), 1);
    assert!(target_choices(&t, P0, from).is_empty());
    respond(&mut t, P1, "Heroic Intervention", "CG", &[]);
    t.resolve();
    assert_eq!(t.graveyard_size(P0), 5);
    assert_eq!(waiting(&t), 1);
    assert_eq!(target_choices(&t, P0, from), [[o(mine)]]);
    let from = t.asked().len();
    t.resolve();
    assert_eq!(t.asked().len(), from);
    assert_eq!(t.obj_now(mine).damage, 6);
    assert_eq!(t.obj_now(theirs).damage, 0);
}

#[test]
fn a_team_makes_all_its_discard_choices_before_the_other_team() {
    cr!("101.4", "101.4a", "805.6", "608.2e");
    question!("name-the-rule", "spm-9");
    crate::r_s01_common::supported("The Death of Gwen Stacy");
    let mut t = two_headed_giant();
    let life = t.life(P0);
    let saga = t.battlefield(P0, "The Death of Gwen Stacy");
    counters(&mut t, saga, "lore", 1);
    for p in [P0, P1, P2, P3] {
        t.hand(p, "Shorecomber Crab");
        t.hand(p, "Grizzly Bears");
    }
    t.set_step(P0, Step::Draw);
    main_step(&mut t, P0, Step::PrecombatMain);
    assert_eq!(waiting(&t), 1);
    // The first player of each team discards.
    for (p, yes) in [(P0, true), (P1, false), (P2, true), (P3, false)] {
        t.answer_yes(p, yes);
    }
    let (from, events) = (t.asked().len(), t.g.turn_events.len());
    let hands = [P0, P1, P2, P3].map(|p| t.hand_size(p));
    t.resolve();
    let asked: Vec<_> = (t.asked()[from..].iter())
        .map(|(p, d)| (*p, matches!(d, Decision::YesNo { .. })))
        .collect();
    // Whether to discard and which card, by the players of the active team, then the other.
    assert_eq!(asked.len(), 6);
    assert!(asked[..3].iter().all(|(p, _)| [P0, P1].contains(p)));
    assert!(asked[3..].iter().all(|(p, _)| [P2, P3].contains(p)));
    let after = [P0, P1, P2, P3].map(|p| t.hand_size(p));
    assert_eq!(after, [hands[0] - 1, hands[1], hands[2] - 1, hands[3]]);
    // Both discards, then both losses of life.
    use mtg_engine::events::Event;
    let happened: Vec<_> = (t.g.turn_events[events..].iter())
        .filter_map(|e| match e {
            Event::Discarded { .. } => Some("discard"),
            Event::LifeLost { .. } => Some("life"),
            _ => None,
        })
        .collect();
    assert_eq!(happened, ["discard", "discard", "life", "life"]);
    assert_eq!((t.life(P0), t.life(P2)), (life - 3, life - 3));
}

#[test]
fn parker_luck_with_one_of_the_players_an_illegal_target() {
    cr!("608.2b", "702.11d");
    question!("name-the-rule", "spm-11");
    let mut t = game(&["Parker Luck", "Dawn's Truce"]);
    t.battlefield(P0, "Parker Luck");
    let mine = t.library_top(P0, "Colossal Dreadmaw");
    let theirs = t.library_top(P1, "Grizzly Bears");
    t.advance_to(P0, Step::End);
    t.answer_targets(P0, &[P0.into(), P1.into()]);
    t.settle();
    assert_eq!(waiting(&t), 1);
    respond(&mut t, P1, "Dawn's Truce", "WC", &[]);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
    assert_eq!(t.zone(mine), Zone::Hand(P0));
    assert_eq!(t.zone(theirs), Zone::Library(P1));
}

#[test]
fn spider_man_noir_surveils_by_the_counters_it_last_had() {
    cr!("608.2h", "113.7a", "508.4");
    question!("name-the-rule", "spm-13");
    let mut first = vec![];
    for stacked in [[0, 1], [1, 0]] {
        let mut t = game(&["War Effort", "Spider-Man Noir", "Sudden Strike"]);
        t.battlefield(P0, "War Effort");
        let noir = t.battlefield(P0, "Spider-Man Noir");
        counters(&mut t, noir, "+1/+1", 2);
        order(&mut t, P0, &stacked);
        attack_with(&mut t, &[(noir, P1.into())]);
        assert_eq!(waiting(&t), 2);
        first.push(top_source(&t) == noir);
        respond(&mut t, P1, "Sudden Strike", "CW", &[o(noir)]);
        assert!(!t.on_battlefield(noir));
        let from = t.asked().len();
        t.resolve_all();
        let surveiled: Vec<_> = (t.offered_since(from).into_iter())
            .filter_map(|(_, d)| match d {
                Decision::Surveil { cards } => Some(cards.len()),
                _ => None,
            })
            .collect();
        assert_eq!(surveiled, [2]);
    }
    assert_ne!(first[0], first[1]);
}

#[test]
fn whoever_controls_prowler_controls_the_ability_web_shooters_gives_it() {
    cr!("603.3a", "113.8", "702.11e", "603.3d");
    question!("name-the-rule", "spm-17");
    let mut t = game(&[
        "Web-Shooters",
        "Prowler, Clawed Thief",
        "Niv-Mizzet, Guildpact",
        "Zidane, Tantalus Thief",
    ]);
    let prowler = t.battlefield(P1, "Prowler, Clawed Thief");
    attach_new(&mut t, P1, "Web-Shooters", prowler);
    t.battlefield(P1, "Niv-Mizzet, Guildpact");
    let token = saproling(&mut t, P1);
    let zidane = t.hand(P0, "Zidane, Tantalus Thief");
    t.answer_targets(P0, &[o(prowler)]);
    cast_for(&mut t, P0, zidane, "CCCRW", &[]);
    t.resolve_all();
    assert_eq!(t.obj_now(prowler).controller, P0);
    let from = t.asked().len();
    attack_with(&mut t, &[(prowler, P1.into())]);
    assert_eq!(target_choices(&t, P0, from), [[o(token)]]);
    assert!(target_choices(&t, P1, from).is_empty());
    t.resolve_all();
    assert!(tapped(&t, token));
}
