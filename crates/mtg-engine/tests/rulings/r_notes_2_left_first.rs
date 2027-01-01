//! Release-note item rulings-notes-2 (Marvel Super Heroes) — what happens when a permanent
//! or a target is gone before an ability or spell resolves (CR 608.2b, 608.2h, 610.3b,
//! 611.2b), and values counted once as an ability resolves.

use crate::r_notes_2_common::{abilities_of, next_turn};
use crate::r_oct26_1_common::{cast_resolve, e, named, plus1};
use crate::r_s01_common::{attack_with, supported, tokens, with_subtype};
use crate::r_s04_common::{add_mana, next_upkeep};
use crate::r_s05_common::{enter, move_to};
use crate::r_s06_common::{activate_containing, attach_new, attached_to, give_control, has_kw};
use crate::r_s24_common::tapped;
use crate::r_s25_common::{cast_new, lands_for_cost, targets_of};
use crate::r_s29_common::{damage_marked, put_counters};
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

const P1_FACE: Entity = Entity::Player(P1);

#[test]
fn a_power_up_abilitys_other_effect_happens_without_the_creature() {
    cr!("608.2c", "608.2h", "115.10a", "702.193a");
    release_note!("Ninja of the Hand", "4498e043");
    release_note!("Pet Avengers", "c999bc71");
    release_note!("Ultron Drone", "d9687cf9");
    release_note!("White Tiger, Ava Ayala", "66fff408");
    // (card, counters it gets, the token's type, size and keyword)
    type Token = (&'static str, (i32, i32), Option<KeywordKind>);
    let cases: [(&str, u32, Option<Token>); 4] = [
        ("Ninja of the Hand", 1, None),
        (
            "Pet Avengers",
            1,
            Some(("Hero", (3, 2), Some(KeywordKind::Vigilance))),
        ),
        ("Ultron Drone", 2, Some(("Robot", (2, 2), None))),
        ("White Tiger, Ava Ayala", 1, Some(("Cat", (4, 4), None))),
    ];
    for (card, n, token) in cases {
        supported(card);
        for gone in [false, true] {
            let mut t = TestGame::new(3);
            let c = t.battlefield(P0, card);
            t.g.objects[c.0 as usize].entered_turn = 0;
            for p in [P0, P1, P2] {
                t.hand(p, "Forest");
            }
            for ty in [ManaType::B, ManaType::G] {
                add_mana(&mut t, P0, ty, 7);
            }
            let from = t.asked().len();
            activate_containing(&mut t, P0, c, "+1/+1 counter").unwrap();
            // It targets nothing, not even itself.
            assert!(crate::r_s02_common::target_candidates(&t, P0, from).is_empty());
            let ability = *t.g.stack.last().unwrap();
            assert!(targets_of(&t, ability).is_empty());
            if gone {
                move_to(&mut t, c, Zone::Hand(P0));
            }
            t.resolve_all();
            let made = tokens(&t, P0);
            if let Some((ty, pt, kw)) = token {
                assert_eq!(made.len(), 1, "{card}, gone: {gone}");
                assert!(t.obj(made[0]).chars.has_subtype(ty));
                assert_eq!(t.pt(made[0]), pt);
                assert!(kw.is_none_or(|k| has_kw(&t, made[0], k)));
                assert_eq!(t.hand_size(P1), 1);
            } else {
                assert!(made.is_empty());
                assert_eq!([P1, P2].map(|p| t.hand_size(p)), [0, 0]);
            }
            assert_eq!(t.hand_size(P0), 1 + usize::from(gone));
            if !gone {
                assert_eq!(plus1(&t, c), n, "{card}");
            }
        }
    }
}

/// `plan` gets its last plan counter, and its last ability is on the stack.
fn finish_plan(t: &mut TestGame, plan: ObjectId, needed: u32) {
    t.g.objects[plan.0 as usize]
        .counters
        .insert("plan".into(), needed - 1);
    put_counters(t, plan, "plan", 1);
    assert_eq!(abilities_of(t, plan).len(), 1);
}

#[test]
fn a_plan_that_is_gone_isnt_sacrificed_but_the_rest_happens() {
    cr!("608.2c", "701.21a", "122.7");
    release_note!("Political Triumph", "7dd0a859");
    release_note!("Robot Domination", "52cbd8ab");
    for card in ["Political Triumph", "Robot Domination"] {
        supported(card);
        for gone in [None, Some(false), Some(true)] {
            let mut t = TestGame::new(2);
            // "Whenever you sacrifice a permanent" sees whether it was sacrificed: Mayhem
            // Devil deals 1 damage.
            t.battlefield(P0, "Mayhem Devil");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let plan = t.battlefield(P0, card);
            finish_plan(
                &mut t,
                plan,
                if card == "Political Triumph" { 4 } else { 3 },
            );
            match gone {
                // Destroyed, or under another player's control: P0 can't sacrifice it.
                Some(false) => {
                    move_to(&mut t, plan, Zone::Hand(P0));
                }
                Some(true) => give_control(&mut t, plan, P1),
                None => {}
            }
            t.answer_targets(P0, &[P1_FACE]);
            t.resolve_all();
            assert_eq!(t.life(P1), if gone.is_none() { 19 } else { 20 }, "{card}");
            assert_eq!(t.on_battlefield(plan), gone == Some(true), "{card}");
            if card == "Political Triumph" {
                assert_eq!(t.library_size(P0), 29);
                assert_eq!((t.pt(bears), t.pt(theirs)), ((3, 3), (2, 2)));
            } else {
                let robots = with_subtype(&t, P0, "Robot");
                assert_eq!(robots.len(), 3);
                assert!(robots.iter().all(|r| t.pt(*r) == (2, 2)));
            }
        }
    }
}

#[test]
fn an_effect_that_lasts_until_the_permanent_leaves_doesnt_begin_once_it_has() {
    cr!("610.3b", "611.2b", "603.6a");
    release_note!("Super Villain Lockup", "1cc2cc8e");
    release_note!("Web Up", "610b635c");
    release_note!("The Super Hero Civil War", "83b023fc");
    for card in ["Super Villain Lockup", "Web Up", "The Super Hero Civil War"] {
        supported(card);
        for gone in [true, false] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            t.g.tap(bears);
            t.answer_targets(
                P0,
                &if card == "The Super Hero Civil War" {
                    vec![e(bears), e(hawk)]
                } else {
                    vec![e(bears)]
                },
            );
            let source = enter(&mut t, P0, card);
            assert_eq!(abilities_of(&t, source).len(), 1, "{card}");
            if gone {
                move_to(&mut t, source, Zone::Hand(P0));
            }
            t.resolve_all();
            let p0s = |t: &TestGame| {
                [bears, hawk].map(|c| t.on_battlefield(c) && t.obj_now(c).controller == P0)
            };
            if gone {
                assert!(t.is_live(bears) && t.on_battlefield(bears), "{card}");
                assert_eq!(p0s(&t), [false, false]);
            } else {
                assert_eq!(t.on_battlefield(bears), card == "The Super Hero Civil War");
                assert_eq!(p0s(&t), [card == "The Super Hero Civil War"; 2]);
                // And it ends as the permanent leaves.
                move_to(&mut t, source, Zone::Hand(P0));
                assert!(t.on_battlefield(bears));
                assert_eq!(p0s(&t), [false, false]);
            }
        }
    }
}

#[test]
fn super_soldier_serums_equipment_stays_where_it_is_without_the_creature() {
    cr!("608.2c", "701.3a", "701.3b");
    release_note!("Super-Soldier Serum", "6d54631d");
    supported("Super-Soldier Serum");
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let giant = t.battlefield(P0, "Hill Giant");
        let other = t.battlefield(P0, "Grizzly Bears");
        attach_new(&mut t, P0, "Super-Soldier Serum", giant);
        let loose = t.battlefield(P0, "Bonesplitter");
        let worn = attach_new(&mut t, P0, "Loxodon Warhammer", other);
        t.answer_targets(P0, &[e(loose), e(worn)]);
        attack_with(&mut t, &[(giant, P1_FACE)]);
        assert_eq!(t.stack_len(), 1);
        if gone {
            move_to(&mut t, giant, Zone::Hand(P0));
        }
        t.resolve_all();
        let want = if gone {
            [None, Some(e(other))]
        } else {
            [Some(e(giant)); 2]
        };
        assert_eq!([loose, worn].map(|q| attached_to(&t, q)), want);
        assert!(t.is_live(loose) && t.is_live(worn));
    }
}

// ---------------------------------------------------------------------------------------
// Illegal targets.
// ---------------------------------------------------------------------------------------

#[test]
fn nothing_happens_when_the_only_target_is_illegal() {
    cr!("608.2b");
    release_note!("Pym Particles", "ff3dfc1d");
    release_note!("Repulsor Blast", "a74993ae");
    supported("Pym Particles");
    supported("Repulsor Blast");
    // Pym Particles: "... can't be blocked this turn. Draw a card."
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P0, "Grizzly Bears");
        cast_new(&mut t, P0, "Pym Particles", &[e(bears)]);
        if gone {
            move_to(&mut t, bears, Zone::Hand(P0));
        }
        t.resolve_all();
        assert_eq!(t.library_size(P0), 29 + usize::from(gone));
        assert!(t.in_graveyard(P0, "Pym Particles"));
    }
    // Repulsor Blast with teamwork: 5 to the creature and 2 to its controller, or nothing.
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Darksteel Colossus");
        let bears = t.battlefield(P0, "Grizzly Bears");
        lands_for_cost(&mut t, P0, "Repulsor Blast");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let blast = t.hand(P0, "Repulsor Blast");
        t.cast_with(P0, blast, &[e(wurm)]).unwrap();
        assert!(tapped(&t, bears), "teamwork 2");
        if gone {
            move_to(&mut t, wurm, Zone::Hand(P1));
        }
        t.resolve_all();
        assert_eq!(t.life(P1), if gone { 20 } else { 18 });
        assert_eq!(damage_marked(&t, wurm), if gone { 0 } else { 5 });
    }
}

#[test]
fn swordsmans_equipment_doesnt_move_unless_both_targets_are_legal() {
    cr!("608.2b", "701.3b");
    release_note!("Swordsman, Sharp Scoundrel", "b405a1c9");
    supported("Swordsman, Sharp Scoundrel");
    // The Equipment is attached to the Bears; another Villain enters, and it would move to
    // the Giant.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Lost {
        Nothing,
        Creature,
        CreatureTaken,
        EquipmentTaken,
        Equipment,
    }
    for lost in [
        Lost::Nothing,
        Lost::Creature,
        Lost::CreatureTaken,
        Lost::EquipmentTaken,
        Lost::Equipment,
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Swordsman, Sharp Scoundrel");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let giant = t.battlefield(P0, "Hill Giant");
        let axe = attach_new(&mut t, P0, "Bonesplitter", bears);
        t.answer_targets(P0, &[e(axe)]);
        t.answer_targets(P0, &[e(giant)]);
        enter(&mut t, P0, "Ultron Drone");
        assert_eq!(t.stack_len(), 1);
        match lost {
            Lost::Nothing => {}
            Lost::Creature => {
                move_to(&mut t, giant, Zone::Hand(P0));
            }
            Lost::CreatureTaken => give_control(&mut t, giant, P1),
            Lost::EquipmentTaken => give_control(&mut t, axe, P1),
            Lost::Equipment => {
                move_to(&mut t, axe, Zone::Hand(P0));
            }
        }
        t.resolve_all();
        if lost == Lost::Equipment {
            assert!(!t.on_battlefield(axe));
        } else {
            let on = if lost == Lost::Nothing { giant } else { bears };
            assert_eq!(attached_to(&t, axe), Some(e(on)), "{lost:?}");
        }
    }
}

// ---------------------------------------------------------------------------------------
// Values counted once, as the ability resolves; last known information.
// ---------------------------------------------------------------------------------------

#[test]
fn viv_visions_power_matters_only_as_her_ability_resolves() {
    cr!("608.2h", "603.4", "508.1m");
    release_note!("Viv Vision, Teen Synthezoid", "50fb7ad8");
    release_note!("Viv Vision, Teen Synthezoid", "5c39576d");
    supported("Viv Vision, Teen Synthezoid");
    // (counters as she attacks, what is cast in response, whether she leaves, the draw)
    for (counters, response, leaves, draws) in [
        (0, None, false, false),
        (2, None, false, true),
        // Raised and lowered in response.
        (0, Some("Giant Growth"), false, true),
        (4, Some("Disfigure"), false, true),
        (2, Some("Disfigure"), false, false),
        // Her power as she last existed on the battlefield.
        (0, None, true, false),
        (2, None, true, true),
        (0, Some("Giant Growth"), true, true),
        (2, Some("Disfigure"), true, false),
    ] {
        let mut t = TestGame::new(2);
        let viv = t.battlefield(P0, "Viv Vision, Teen Synthezoid");
        put_counters(&mut t, viv, "+1/+1", counters);
        attack_with(&mut t, &[(viv, P1_FACE)]);
        assert_eq!(
            abilities_of(&t, viv).len(),
            1,
            "it triggers whatever her power"
        );
        if let Some(name) = response {
            cast_new(&mut t, P1, name, &[e(viv)]);
            t.resolve();
        }
        if leaves {
            move_to(&mut t, viv, Zone::Hand(P0));
        }
        t.resolve_all();
        assert_eq!(
            t.library_size(P0),
            30 - usize::from(draws),
            "{counters} {response:?} {leaves}"
        );
    }
}

#[test]
fn war_machine_gives_his_power_once() {
    cr!("608.2h", "611.2d");
    release_note!("War Machine, Legacy of Iron", "8cf76753");
    release_note!("War Machine, Legacy of Iron", "dda5f50f");
    supported("War Machine, Legacy of Iron");
    for leaves in [false, true] {
        let mut t = TestGame::new(2);
        let rhodey = t.battlefield(P0, "War Machine, Legacy of Iron");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        t.advance_to(P0, Step::BeginningOfCombat);
        t.settle();
        assert_eq!(abilities_of(&t, rhodey).len(), 1);
        // In response he gets +3/+3: a 4/6.
        cast_new(&mut t, P0, "Giant Growth", &[e(rhodey)]);
        t.resolve();
        if leaves {
            move_to(&mut t, rhodey, Zone::Hand(P0));
        }
        t.resolve();
        assert_eq!(t.pt(bears), (6, 2), "leaves: {leaves}");
        // His power changes later: X doesn't.
        if !leaves {
            put_counters(&mut t, rhodey, "+1/+1", 2);
        }
        assert_eq!(t.pt(bears), (6, 2));
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.pt(bears), (2, 2));
    }
}

#[test]
fn whiplash_counts_his_equipment_once() {
    cr!("608.2h", "603.4", "119.3");
    release_note!("Whiplash, Vengeful Engineer", "75e958b6");
    release_note!("Whiplash, Vengeful Engineer", "d6461138");
    supported("Whiplash, Vengeful Engineer");
    // (Equipment as he attacks, attached in response, he leaves, X or None: no trigger or
    // the condition fails)
    for (worn, added, leaves, x) in [
        (0, 0, false, None),
        (1, 0, false, Some(1)),
        (2, 0, false, Some(2)),
        (1, 2, false, Some(3)),
        (2, 0, true, Some(2)),
        (1, 1, true, Some(2)),
    ] {
        let mut t = TestGame::new(3);
        let whip = t.battlefield(P0, "Whiplash, Vengeful Engineer");
        for _ in 0..worn {
            attach_new(&mut t, P0, "Bonesplitter", whip);
        }
        attack_with(&mut t, &[(whip, P1_FACE)]);
        assert_eq!(abilities_of(&t, whip).len(), usize::from(worn > 0));
        for _ in 0..added {
            attach_new(&mut t, P0, "Bonesplitter", whip);
        }
        if leaves {
            move_to(&mut t, whip, Zone::Hand(P0));
        }
        t.resolve_all();
        let x = x.unwrap_or(0);
        // "each opponent loses X life and you gain X life": X, not X for each opponent.
        assert_eq!(
            [P0, P1, P2].map(|p| t.life(p)),
            [20 + x, 20 - x, 20 - x],
            "{worn} {added} {leaves}"
        );
    }
    // All of it unattached in response while he's still there: he isn't equipped, so the
    // ability does nothing as it resolves.
    let mut t = TestGame::new(2);
    let whip = t.battlefield(P0, "Whiplash, Vengeful Engineer");
    let axe = attach_new(&mut t, P0, "Bonesplitter", whip);
    attack_with(&mut t, &[(whip, P1_FACE)]);
    move_to(&mut t, axe, Zone::Hand(P0));
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

#[test]
fn squirrel_girl_counts_the_squirrels_once() {
    cr!("608.2h", "701.7a", "614.16");
    release_note!("The Unbeatable Squirrel Girl", "cd58c09e");
    supported("The Unbeatable Squirrel Girl");
    // She's a Squirrel too. With one token there are two: two more, not one after another.
    for doubled in [false, true] {
        let mut t = TestGame::new(2);
        let girl = t.battlefield(P0, "The Unbeatable Squirrel Girl");
        cast_resolve(&mut t, P0, "Chatter of the Squirrel", &[]);
        t.battlefield(P1, "The Unbeatable Squirrel Girl");
        if doubled {
            // "If one or more tokens would be created, twice that many ... instead."
            t.battlefield(P0, "Primal Vigor");
        }
        add_mana(&mut t, P0, ManaType::G, 4);
        activate_containing(&mut t, P0, girl, "Create X").unwrap();
        // Another one in response counts.
        t.battlefield(P0, "Changeling Outcast");
        t.resolve_all();
        let made = if doubled { 6 } else { 3 };
        assert_eq!(with_subtype(&t, P0, "Squirrel").len(), 3 + made);
        assert_eq!(tokens(&t, P0).len(), 1 + made);
    }
}

#[test]
fn hyde_removes_a_counter_from_a_creature_chosen_on_resolution() {
    cr!("608.2d", "115.10a", "608.2c", "118.12");
    release_note!("Mister Hyde, Monster Within", "e52a2140");
    supported("Mister Hyde, Monster Within");
    // The second mode: no target, and no choice as it's put on the stack. The creature that
    // had the only counter is gone by the time it resolves, and another one has a counter:
    // P0 has to remove it, whatever they answer.
    let mut t = TestGame::new(2);
    let hyde = t.battlefield(P0, "Mister Hyde, Monster Within");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let giant = t.battlefield(P0, "Hill Giant");
    let foreign = t.battlefield(P1, "Hill Giant");
    put_counters(&mut t, bears, "+1/+1", 1);
    put_counters(&mut t, foreign, "+1/+1", 1);
    t.set_step(P1, Step::PostcombatMain);
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
    let from = t.asked().len();
    next_upkeep(&mut t, P0);
    let ability = abilities_of(&t, hyde)[0];
    assert!(targets_of(&t, ability).is_empty());
    assert!(!t
        .offered_since(from)
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::ChooseEntities { .. })));
    move_to(&mut t, bears, Zone::Hand(P0));
    put_counters(&mut t, giant, "stun", 1);
    let library = t.library_size(P0);
    t.answer_choose(P0, &[]);
    t.answer_yes(P0, false);
    t.resolve_all();
    assert_eq!(t.counters(giant, "stun"), 0, "{}", t.dump_log());
    assert_eq!(t.library_size(P0), library - 1);
    assert_eq!(plus1(&t, foreign), 1);
    // Two creatures with counters: P0 chooses. None: nothing is removed and no card drawn.
    for counters in [0, 1] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Mister Hyde, Monster Within");
        let a = t.battlefield(P0, "Grizzly Bears");
        let b = t.battlefield(P0, "Hill Giant");
        put_counters(&mut t, a, "+1/+1", counters);
        put_counters(&mut t, b, "+1/+1", counters);
        t.set_step(P1, Step::PostcombatMain);
        t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
        next_upkeep(&mut t, P0);
        let library = t.library_size(P0);
        t.answer_choose(P0, &[e(b)]);
        t.resolve_all();
        assert_eq!((plus1(&t, a), plus1(&t, b)), (counters, 0));
        assert_eq!(library - t.library_size(P0), counters as usize);
    }
}

#[test]
fn misty_knight_counts_every_card_discarded_this_turn() {
    cr!("608.2h", "701.9a", "602.2b");
    release_note!("Misty Knight, Hero for Hire", "65c50250");
    supported("Misty Knight, Hero for Hire");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Fervor"); // haste
    for _ in 0..4 {
        t.hand(P0, "Forest");
    }
    t.hand(P1, "Forest");
    // P0 discards a card before she enters, one afterwards, then one for the cost; P1's own
    // discard and P0's cards that leave the graveyard change nothing.
    let discard = |t: &mut TestGame, p: PlayerId| {
        let c = t.g.player(p).hand[0];
        t.g.discard(p, c, None);
        t.g.flush_events();
    };
    discard(&mut t, P0);
    let misty = enter(&mut t, P0, "Misty Knight, Hero for Hire");
    discard(&mut t, P0);
    discard(&mut t, P1);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, misty, 0, &[]).unwrap();
    assert_eq!(t.hand_size(P0), 1);
    for c in t.g.player(P0).graveyard.clone() {
        move_to(&mut t, c, Zone::Exile);
    }
    assert_eq!(t.graveyard_size(P0), 0);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1 + 3);
    // Only this turn's.
    next_turn(&mut t, P0, Step::PrecombatMain);
    let library = t.library_size(P0);
    add_mana(&mut t, P0, ManaType::C, 2);
    t.activate(P0, misty, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(library - t.library_size(P0), 1);
}
