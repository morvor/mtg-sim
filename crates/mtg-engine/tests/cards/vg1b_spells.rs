//! Structure-coverage tests (item `verified-gap-1`, half B): spell-ability structures that
//! alone kept round-trip cards from being verified. Table-driven where several cards share
//! a family; each row names its card, its setup and its own expected outcome.

use super::vg1b_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{Color, ColorSet};
use mtg_engine::*;

/// Puts `name` in P1's hand and casts it during P1's main phase, paid with the lands
/// `pay` adds; returns the spell (still on the stack). P0 then gets priority.
fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    let c = pay(t, P1, name);
    for e in targets {
        t.answer_targets(P1, &[*e]);
    }
    t.cast(P1, c).go()
}

#[test]
fn damage_to_each_creature_with_flying() {
    cr!("608.2", "120.3e", "704.5g");
    // "~ deals N damage to each creature with flying."
    rows(
        &[("Squall", 2), ("Needle Storm", 4), ("Gale Force", 5)],
        |r| r.0,
        |&(name, n)| {
            supported(name);
            let mut t = TestGame::new(2);
            let angel = t.battlefield(P1, "Serra Angel");
            let drake = t.battlefield(P0, "Wind Drake");
            let bears = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(&mut t, P0, name, &[]);
            assert_eq!(damage(&t, bears), 0, "no flying");
            assert!(!t.on_battlefield(drake), "a 2/2 flyer dies to {n} damage");
            if n >= 4 {
                assert!(!t.on_battlefield(angel));
            } else {
                assert_eq!(damage(&t, angel), n);
            }
            assert_eq!(t.life(P1), 20, "players aren't dealt damage");
        },
    );
}

#[test]
fn counter_target_spell_of_a_type() {
    cr!("701.6a", "115.1", "608.2b");
    // "Counter target artifact spell." / "Counter target instant spell."
    rows(
        &[
            ("Artifact Blast", "Ornithopter", "Lightning Bolt"),
            ("Halt Order", "Ornithopter", "Lightning Bolt"),
            ("Dispel", "Lightning Bolt", "Grizzly Bears"),
            ("Flash Counter", "Lightning Bolt", "Grizzly Bears"),
        ],
        |r| r.0,
        |&(name, right, wrong)| {
            supported(name);
            let mut t = TestGame::new(2);
            // The permanent spell first (sorcery speed), then the Bolt at P0.
            let bolt_at = |n: &str| {
                if n == "Lightning Bolt" {
                    vec![Entity::Player(P0)]
                } else {
                    vec![]
                }
            };
            let (spell, other) = if right == "Lightning Bolt" {
                let other = p1_casts(&mut t, wrong, &[]);
                (p1_casts(&mut t, right, &bolt_at(right)), other)
            } else {
                let spell = p1_casts(&mut t, right, &[]);
                (spell, p1_casts(&mut t, wrong, &bolt_at(wrong)))
            };
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(spell).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![obj(spell)], "only the {right} is a legal target");
            assert!(!ch.contains(&obj(other)));
            t.resolve();
            assert!(t.in_graveyard(P1, right), "{right} was countered");
            assert!(t.in_graveyard(P0, name));
            if name == "Halt Order" {
                assert_eq!(t.hand_size(P0), 1, "Halt Order draws a card");
            }
        },
    );
}

#[test]
fn destroy_all_artifacts_or_artifacts_and_enchantments() {
    cr!("701.8a", "608.2");
    // "Destroy all artifacts." / "Destroy all artifacts and enchantments."
    rows(
        &[
            ("Creeping Corrosion", false),
            ("Pulverize", false),
            ("Purify", true),
        ],
        |r| r.0,
        |&(name, enchantments)| {
            supported(name);
            let mut t = TestGame::new(2);
            let ring = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Ornithopter");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let bears = t.battlefield(P1, "Grizzly Bears");
            if name == "Pulverize" {
                // Paid with its mana cost: decline the alternative cost.
                t.answer_yes(P0, false);
            }
            cast_resolve(&mut t, P0, name, &[]);
            assert!(!t.on_battlefield(ring) && !t.on_battlefield(mine));
            assert_eq!(t.on_battlefield(anthem), !enchantments);
            assert!(t.on_battlefield(bears));
        },
    );
}

#[test]
fn desist_destroys_all_artifacts_and_enchantments() {
    cr!("701.8a", "709.3");
    // Cease // Desist: "Destroy all artifacts and enchantments."
    supported("Cease // Desist");
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P1, "Sol Ring");
    let anthem = t.battlefield(P0, "Glorious Anthem");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 6);
    let c = t.hand(P0, "Cease // Desist");
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert!(!t.on_battlefield(ring) && !t.on_battlefield(anthem));
    assert!(t.on_battlefield(bears));
}

#[test]
fn exile_target_creature_with_power_4_or_greater() {
    cr!("701.13a", "115.1");
    // "Exile target creature with power 4 or greater."
    rows(
        &["Bring to Trial", "Blade Banish"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let giant = t.battlefield(P1, "Hill Giant");
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(wurm).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(
                ch.contains(&obj(wurm)) && !ch.contains(&obj(giant)),
                "power 3"
            );
            t.resolve_all();
            assert_eq!(t.zone(wurm), Zone::Exile);
            assert!(t.on_battlefield(giant));
        },
    );
}

#[test]
fn target_opponent_sacrifices_a_creature_of_their_choice() {
    cr!("701.21a", "115.1", "608.2");
    // "Target opponent sacrifices a creature of their choice."
    rows(
        &["Cruel Edict", "Cornered by Black Mages"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P1, &[obj(giant)]);
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(Entity::Player(P1)).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert_eq!(ch, vec![Entity::Player(P1)], "an opponent");
            t.resolve_all();
            assert!(!t.on_battlefield(giant), "P1 chose the Giant");
            assert!(t.on_battlefield(bears) && t.on_battlefield(mine));
            if name == "Cornered by Black Mages" {
                // "Create a 0/1 black Wizard creature token with "Whenever you cast a
                // noncreature spell, this token deals 1 damage to each opponent.""
                let w = tokens(&t, P0, "Wizard");
                assert_eq!(w.len(), 1);
                assert_eq!(t.pt(w[0]), (0, 1));
                assert_eq!(t.obj_now(w[0]).chars.colors, ColorSet::single(Color::Black));
                cast_resolve(&mut t, P0, "Grizzly Bears", &[]);
                assert_eq!(t.life(P1), 20, "a creature spell");
                cast_resolve(&mut t, P0, "Sol Ring", &[]);
                assert_eq!((t.life(P0), t.life(P1)), (20, 19), "a noncreature spell");
            }
        },
    );
}

#[test]
fn destroy_target_creature_or_vehicle() {
    cr!("701.8a", "115.1", "301.7");
    // "Destroy target creature or Vehicle."
    rows(
        &["Daring Demolition", "Spin Out"],
        |r| *r,
        |&name| {
            supported(name);
            let mut t = TestGame::new(2);
            let copter = t.battlefield(P1, "Smuggler's Copter");
            let ring = t.battlefield(P1, "Sol Ring");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(copter).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(copter)) && ch.contains(&obj(bears)));
            assert!(
                !ch.contains(&obj(ring)),
                "a noncreature non-Vehicle artifact"
            );
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Smuggler's Copter"));
            assert!(t.on_battlefield(bears) && t.on_battlefield(ring));
        },
    );
}

#[test]
fn creatures_you_control_gain_reach_until_end_of_turn() {
    cr!("702.17b", "611.2a", "514.2", "509.1b");
    ruling!(
        "Crossbow Ambush",
        "a creature with flying can only be blocked by creatures with flying or reach"
    );
    // "Creatures you control gain reach until end of turn."
    supported("Crossbow Ambush");
    let mut t = TestGame::new(2);
    let mine = t.battlefield(P0, "Grizzly Bears");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    let drake = t.battlefield(P1, "Wind Drake");
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(&mut t, P0, "Crossbow Ambush", &[]);
    assert!(t.obj_now(mine).has_keyword(KeywordKind::Reach));
    assert!(!t.obj_now(theirs).has_keyword(KeywordKind::Reach));
    // The Bears can now block P1's flyer.
    t.attack(&[(drake, Entity::Player(P0))], &[(mine, drake)]);
    assert!(!t.on_battlefield(drake), "blocked by the Bears");
    assert_eq!(t.life(P0), 20);
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj_now(mine).has_keyword(KeywordKind::Reach));
}

#[test]
fn draw_two_each_player_loses_two_life() {
    cr!("121.1", "119.3");
    // "Draw two cards. Each player loses 2 life."
    supported("Risky Shortcut");
    let mut t = TestGame::new(2);
    cast_resolve(&mut t, P0, "Risky Shortcut", &[]);
    assert_eq!(t.hand_size(P0), 2);
    assert_eq!(t.hand_size(P1), 0);
    assert_eq!((t.life(P0), t.life(P1)), (18, 18));
}

#[test]
fn surveil_then_draw() {
    cr!("701.25a", "121.1");
    // "Surveil 1, then draw a card."
    supported("Dreams of Laguna");
    let mut t = TestGame::new(2);
    let top = t.library_top(P0, "Grizzly Bears");
    t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![top]));
    cast_resolve(&mut t, P0, "Dreams of Laguna", &[]);
    assert_eq!(surveils(&t), vec![1]);
    assert_eq!(
        t.zone(top),
        Zone::Graveyard(P0),
        "surveilled into the graveyard"
    );
    assert_eq!(t.hand_size(P0), 1, "then drew the next card");
    assert!(!t.in_hand(P0, "Grizzly Bears"));
}
