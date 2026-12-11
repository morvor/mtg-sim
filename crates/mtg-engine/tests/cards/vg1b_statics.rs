//! Structure-coverage tests (item `verified-gap-1`, half B): static-ability structures
//! that alone kept round-trip cards from being verified. Table-driven where several cards
//! share a family; each row names its card, its setup and its own expected outcome.

use super::vg1b_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

/// The candidates P1 is offered for a Lightning Bolt cast during P1's turn.
fn p1_bolt_choices(t: &mut TestGame) -> Vec<Entity> {
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Mountain", 1);
    let b = t.hand(P1, "Lightning Bolt");
    t.cast(P1, b).target(Entity::Player(P0)).go();
    target_choices(t, P1).pop().unwrap()
}

#[test]
fn creatures_you_control_have_hexproof() {
    cr!("702.11b", "604.2", "611.3a");
    // "Creatures you control have hexproof."
    rows(
        &["Archetype of Endurance", "Asceticism"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(t.obj_now(mine).has_keyword(KeywordKind::Hexproof));
            assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Hexproof));
            let ch = p1_bolt_choices(&mut t);
            assert!(!ch.contains(&obj(mine)), "an opponent can't target it");
            assert!(ch.contains(&obj(theirs)));
        },
    );
}

#[test]
fn creatures_of_a_type_you_control_have_lifelink() {
    cr!("702.15b", "604.2", "510.2");
    // "Pegasus creatures you control have lifelink." / "Sliver creatures you control have
    // lifelink."
    rows(
        &[
            ("Archon of Sun's Grace", "Pegasus Courser"),
            ("Syphon Sliver", "Metallic Sliver"),
        ],
        |r| r.0,
        |&(name, kin)| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let k = t.battlefield(P0, kin);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, kin);
            assert!(t.obj_now(k).has_keyword(KeywordKind::Lifelink));
            assert!(!t.obj_now(bears).has_keyword(KeywordKind::Lifelink));
            assert!(
                !t.obj_now(theirs).has_keyword(KeywordKind::Lifelink),
                "creatures you control"
            );
            let p = t.pt(k).0;
            t.attack(&[(k, Entity::Player(P1)), (bears, Entity::Player(P1))], &[]);
            assert_eq!(t.life(P0), 20 + p, "only the {kin}'s damage gains life");
        },
    );
}

#[test]
fn equipped_or_enchanted_creature_gets_pt_reach_and_a_creature_type() {
    cr!("301.5a", "303.4", "613.1d", "613.1f", "613.4c", "702.17b");
    // "Equipped creature gets +2/+2, has reach, and is a Bard in addition to its other
    // types." (Job select attaches Bard's Bow to the Hero it creates.)
    supported("Bard's Bow");
    let mut t = TestGame::new(2);
    etb(&mut t, P0, "Bard's Bow");
    let hero = tokens(&t, P0, "Hero");
    assert_eq!(hero.len(), 1);
    let h = t.obj_now(hero[0]);
    assert!(h.chars.has_subtype("Bard") && h.chars.has_subtype("Hero"));
    assert!(h.has_keyword(KeywordKind::Reach));
    assert_eq!(t.pt(hero[0]), (3, 3));

    // "Enchanted creature gets +3/+3, has reach, and is a Giant in addition to its other
    // types."
    supported("Tall as a Beanstalk");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let other = t.battlefield(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Tall as a Beanstalk", &[obj(bears)]);
    let b = t.obj_now(bears);
    assert!(b.chars.has_subtype("Giant") && b.chars.has_subtype("Bear"));
    assert!(b.has_keyword(KeywordKind::Reach));
    assert_eq!(t.pt(bears), (5, 5));
    assert_eq!(t.pt(other), (2, 2));
    assert!(!t.obj_now(other).chars.has_subtype("Giant"));
}

#[test]
fn descend_4_gets_power_with_four_permanent_cards_in_graveyard() {
    cr!("207.2c", "604.2", "613.4c");
    ruling!(
        "Basking Capybara",
        "have abilities that care if you have at least N permanent cards in your graveyard"
    );
    // "Descend 4 — ~ gets +N/+0 as long as there are four or more permanent cards in your
    // graveyard."
    rows(
        &[("Basking Capybara", 3), ("Frilled Cave-Wurm", 2)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let base = t.pt(c);
            for x in ["Grizzly Bears", "Forest", "Sol Ring"] {
                t.graveyard(P0, x);
            }
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P1, "Hill Giant");
            t.g.recompute();
            assert_eq!(
                t.pt(c),
                base,
                "three permanent cards (an instant and P1's don't count)"
            );
            t.graveyard(P0, "Glorious Anthem");
            t.g.recompute();
            assert_eq!(t.pt(c), (base.0 + n, base.1));
        },
    );
}

#[test]
fn power_and_toughness_equal_to_the_number_of_creatures_on_the_battlefield() {
    cr!("604.3", "613.4a");
    // "~'s power and toughness are each equal to the number of creatures on the
    // battlefield."
    rows(
        &["Beast of Burden", "Altar Golem"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            assert_eq!(t.pt(c), (1, 1), "itself");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            t.g.recompute();
            assert_eq!(t.pt(c), (3, 3), "creatures of every player");
        },
    );
}

#[test]
fn power_equal_to_the_number_of_swamps_you_control() {
    cr!("604.3", "613.4a");
    // "~'s power is equal to the number of Swamps you control."
    rows(
        &["Dakmor Sorceress", "Sima Yi, Wei Field Marshal"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            assert_eq!(t.pt(c), (0, 4));
            t.lands(P0, "Swamp", 3);
            t.lands(P1, "Swamp", 2);
            t.lands(P0, "Forest", 1);
            t.g.recompute();
            assert_eq!(t.pt(c), (3, 4));
        },
    );
}

#[test]
fn untapped_creatures_you_control_get_toughness() {
    cr!("604.2", "611.3a", "613.4c");
    // "Untapped creatures you control get +0/+2."
    rows(
        &["Builder's Blessing", "Castle"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            t.battlefield(P0, name);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(t.pt(a), (2, 4));
            t.g.tap(b);
            t.g.recompute();
            assert_eq!(t.pt(b), (2, 2), "tapped");
            assert_eq!(t.pt(a), (2, 4));
            assert_eq!(t.pt(theirs), (2, 2));
        },
    );
}

#[test]
fn creatures_you_control_of_the_chosen_color_get_plus_one() {
    cr!("614.12b", "613.4c", "105.1");
    // "As ~ enters, choose a color. Creatures you control of the chosen color get +1/+1."
    rows(
        &["Caged Sun", "Hall of Triumph"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let green = t.battlefield(P0, "Grizzly Bears");
            let red = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let i = Color::ALL.iter().position(|x| *x == Color::Green).unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
            t.enter(P0, name);
            t.resolve_all();
            assert_eq!(t.pt(green), (3, 3));
            assert_eq!(t.pt(red), (3, 3), "red");
            assert_eq!(t.pt(theirs), (2, 2), "creatures you control");
        },
    );
}

#[test]
fn creatures_of_a_type_you_control_get_power() {
    cr!("604.2", "613.4c", "702.1");
    // "Sliver creatures you control get +2/+0."
    rows(
        &[("Cleaving Sliver", (2, 2)), ("Battle Sliver", (3, 3))],
        |r| r.0,
        |&(name, base)| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let other = t.battlefield(P0, "Metallic Sliver");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            assert_eq!(t.pt(c), (base.0 + 2, base.1), "itself too");
            assert_eq!(t.pt(other), (3, 1));
            assert_eq!(t.pt(bears), (2, 2));
            assert_eq!(t.pt(theirs), (1, 1), "Slivers you control");
        },
    );
}

#[test]
fn this_has_wither_as_long_as_you_control_a_green_creature() {
    cr!("604.2", "611.3a", "702.80a", "120.3d");
    // "~ has wither as long as you control a green creature."
    rows(
        &["Blazethorn Scarecrow", "Thornwatch Scarecrow"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.g.recompute();
            assert!(
                !t.obj_now(c).has_keyword(KeywordKind::Wither),
                "an opponent's green creature; a red one"
            );
            t.battlefield(P0, "Grizzly Bears");
            t.g.recompute();
            assert!(t.obj_now(c).has_keyword(KeywordKind::Wither));
            // It deals damage to creatures as -1/-1 counters.
            let p = t.pt(c).0;
            let maw = t.battlefield(P1, "Colossal Dreadmaw");
            t.attack(&[(c, Entity::Player(P1))], &[(maw, c)]);
            assert_eq!(t.counters(maw, "-1/-1"), p as u32);
            assert_eq!(damage(&t, maw), 0);
            assert_eq!(t.pt(maw), (6 - p, 6 - p));
        },
    );
}

#[test]
fn enchanted_permanent_has_phasing() {
    cr!("702.26a", "702.26b", "502.1", "303.4");
    // Teferi's Curse: "Enchanted permanent has phasing."
    supported("Teferi's Curse");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let other = t.battlefield(P1, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Teferi's Curse", &[obj(bears)]);
    assert!(t.obj_now(bears).has_keyword(KeywordKind::Phasing));
    assert!(!t.obj_now(other).has_keyword(KeywordKind::Phasing));
    t.advance_to(P1, Step::Upkeep);
    assert!(
        t.obj_now(bears).phased_out,
        "phased out during P1's untap step"
    );
    assert!(!t.obj_now(other).phased_out);
}

#[test]
fn additional_cost_pay_four_or_sacrifice_an_artifact_or_creature() {
    cr!("601.2b", "601.2f", "601.2h", "701.21a");
    // "As an additional cost to cast ~, pay {4} or sacrifice an artifact or creature."
    rows(
        &["Annihilating Glare", "Deadly Precision"],
        |r| *r,
        |&name| {
            supported(name);
            // Sacrificing an artifact: only {B}.
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let lands = t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, name);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            t.answer_choose(P0, &[obj(ring)]);
            t.cast(P0, c).target(giant).go();
            assert!(!t.on_battlefield(ring), "sacrificed");
            assert!(t.on_battlefield(bears));
            let tapped = lands.iter().filter(|l| t.obj_now(**l).tapped).count();
            assert_eq!(tapped, 1);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Hill Giant"));
            // Paying {4}: five lands, nothing sacrificed.
            let mut t = TestGame::new(2);
            let giant = t.battlefield(P1, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let lands = t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, name);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.cast(P0, c).target(giant).go();
            assert!(t.on_battlefield(bears));
            assert!(lands.iter().all(|l| t.obj_now(*l).tapped));
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Hill Giant"));
        },
    );
}
