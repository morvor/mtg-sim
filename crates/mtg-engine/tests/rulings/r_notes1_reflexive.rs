//! Notes on Marvel Super Heroes (item rulings-notes-1): Plans, and the abilities that trigger
//! "when you do" (CR 603.12), whose targets are chosen only once it was done.

use crate::r_notes1_common::*;
use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s02_common::{destroy, target_candidates};
use crate::r_s05_common::{enter, move_to};
use crate::r_s25_common::abilities_from;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `p`'s Plan `name`, one plan counter short of the `last`th.
fn plan(t: &mut TestGame, p: PlayerId, name: &str, last: u32) -> ObjectId {
    supported(name);
    let id = t.battlefield(p, name);
    t.g.add_counters(e(id), "plan", last - 1, None);
    t.g.flush_events();
    t.settle();
    assert!(t.g.stack.is_empty());
    id
}

/// P0 casts an Opt, which is countered once what it triggers is on the stack.
fn cast_opt(t: &mut TestGame) {
    let opt = cast_rich(t, P0, "Opt", &[]);
    t.settle();
    t.g.counter(opt, None);
}

/// The ability of `source` on top of the stack has no targets, and none were asked for since
/// decision `from`, before it was put there; it resolves.
fn resolve_untargeted(t: &mut TestGame, source: ObjectId, from: usize) {
    let top = *t.g.stack.last().expect("an ability");
    assert_eq!(abilities_from(t, source), vec![top]);
    assert!(abilities(t).last().unwrap().1.is_empty());
    assert!(target_candidates(t, P0, from).is_empty());
    t.resolve();
}

/// One way to come to a "when you do": P0's `source` has put its first ability on the stack,
/// alone; the answers for doing it are queued, and then the target is `target`.
struct Case {
    name: &'static str,
    /// Returns the source, the target, and how many decisions had been asked before the first
    /// ability triggered.
    setup: fn(&mut TestGame) -> (ObjectId, Entity, usize),
    /// Whether the second ability did what it does to the target.
    done: fn(&TestGame, Entity) -> bool,
}

fn gone(t: &TestGame, target: Entity) -> bool {
    matches!(target, Entity::Object(o) if !t.on_battlefield(o))
}

const BULLSEYE_DISCARDS: &str = "Bullseye, Death Dealer (a discard)";

fn cases() -> Vec<Case> {
    vec![
        Case {
            name: "Construct a Cosmic Cube",
            setup: |t| {
                let id = plan(t, P0, "Construct a Cosmic Cube", 7);
                t.g.draw_cards(P0, 2);
                let from = t.asked().len();
                t.resolve();
                (id, P1.into(), from)
            },
            done: |t, _| {
                t.g.player_control
                    .pending
                    .iter()
                    .any(|c| c.player == P1 && c.controller == P0)
            },
        },
        Case {
            name: "Claim the Kingdom",
            setup: |t| {
                let id = plan(t, P0, "Claim the Kingdom", 4);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let giant = t.battlefield(P0, "Hill Giant");
                t.answer_targets(P0, &[e(bears)]);
                enter(t, P0, "Forest");
                let from = t.asked().len();
                t.resolve();
                assert_eq!(plus1(t, bears), 1);
                (id, e(giant), from)
            },
            done: |t, target| matches!(target, Entity::Object(o) if t.counters(o, "indestructible") == 1),
        },
        Case {
            name: "Death to Our Enemies",
            setup: |t| {
                let id = plan(t, P0, "Death to Our Enemies", 4);
                let wurm = t.battlefield(P1, "Craw Wurm");
                cast_opt(t);
                let from = t.asked().len();
                t.resolve();
                (id, e(wurm), from)
            },
            done: gone,
        },
        Case {
            name: "Doom Reigns Supreme",
            setup: |t| {
                let id = plan(t, P0, "Doom Reigns Supreme", 5);
                t.enter(P0, "Atlantean Cavalry");
                assert!(t.g.stack.is_empty());
                t.enter(P0, "Extremis Elite");
                let from = t.asked().len();
                t.resolve();
                assert_eq!((t.life(P0), t.life(P1)), (21, 19));
                (id, P1.into(), from)
            },
            done: |t, _| t.g.exile.len() == 5,
        },
        Case {
            name: "Bullseye, Death Dealer",
            setup: |t| {
                supported("Bullseye, Death Dealer");
                let ring = t.battlefield(P0, "Sol Ring");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let from = t.asked().len();
                let id = enter(t, P0, "Bullseye, Death Dealer");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[e(ring)]);
                (id, e(bears), from)
            },
            done: gone,
        },
        // The other thing he may do, with no artifact to sacrifice.
        Case {
            name: BULLSEYE_DISCARDS,
            setup: |t| {
                let shock = t.hand(P0, "Shock");
                let bears = t.battlefield(P1, "Grizzly Bears");
                let from = t.asked().len();
                let id = enter(t, P0, "Bullseye, Death Dealer");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[e(shock)]);
                (id, e(bears), from)
            },
            done: gone,
        },
        Case {
            name: "Killmonger, Scourge of Wakanda",
            setup: |t| {
                supported("Killmonger, Scourge of Wakanda");
                let elves = t.battlefield(P0, "Llanowar Elves");
                let ring = t.battlefield(P1, "Sol Ring");
                let from = t.asked().len();
                let id = enter(t, P0, "Killmonger, Scourge of Wakanda");
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[e(elves)]);
                (id, e(ring), from)
            },
            done: gone,
        },
        Case {
            name: "Grim Reaper, Lethal Legionnaire",
            setup: |t| {
                supported("Grim Reaper, Lethal Legionnaire");
                let id = t.battlefield(P0, "Grim Reaper, Lethal Legionnaire");
                let dead = t.graveyard(P0, "Hill Giant");
                let from = t.asked().len();
                attack_with(t, &[(id, P1.into())]);
                rich(t, P0);
                t.answer_yes(P0, true);
                (id, e(dead), from)
            },
            done: |t, target| match target {
                Entity::Object(o) => {
                    t.on_battlefield(o)
                        && tapped(t, o)
                        && t.g.is_attacking(t.g.current(o))
                        && t.counters(o, "finality") == 1
                }
                _ => false,
            },
        },
    ]
}

#[test]
fn the_target_is_chosen_once_it_was_done_and_players_can_respond() {
    cr!("603.12", "603.3d", "117.7", "608.2b");
    release_note!("Construct a Cosmic Cube", "87fbf3bc");
    release_note!("Claim the Kingdom", "dcf67b8d");
    release_note!("Death to Our Enemies", "0b509250");
    release_note!("Doom Reigns Supreme", "2813bbe2");
    release_note!("Bullseye, Death Dealer", "0f45e54e");
    release_note!("Killmonger, Scourge of Wakanda", "106020ca");
    release_note!("Grim Reaper, Lethal Legionnaire", "d781ee58");
    for Case { name, setup, done } in cases() {
        let mut t = TestGame::new(2);
        let (source, target, from) = setup(&mut t);
        t.answer_targets(P0, &[target]);
        resolve_untargeted(&mut t, source, from);
        // Done: the second ability is on the stack with its target, and hasn't resolved; P1
        // can respond before it does.
        assert_eq!(abilities(&t), vec![(source, vec![target])], "{name}");
        assert!(
            target_candidates(&t, P0, from)[0].contains(&target),
            "{name}"
        );
        assert!(!done(&t, target), "{name}");
        rich(&mut t, P1);
        let opt = t.hand(P1, "Opt");
        t.cast(P1, opt).go();
        assert_eq!(t.stack_len(), 2, "{name}");
        t.resolve();
        assert!(!done(&t, target), "{name}");
        t.resolve_all();
        assert!(done(&t, target), "{name}:\n{}", t.dump_log());
        // A response can take the target away; then nothing happens.
        if let Entity::Object(o) = target {
            let mut t = TestGame::new(2);
            let (_, same, _) = setup(&mut t);
            assert_eq!(same, target);
            t.answer_targets(P0, &[target]);
            t.resolve();
            assert_eq!(abilities(&t).len(), 1, "{name}");
            move_to(&mut t, o, Zone::Exile);
            t.resolve_all();
            assert_eq!(t.zone(o), Zone::Exile, "{name}");
        }
    }
}

#[test]
fn a_plan_that_isnt_sacrificed_does_nothing_more() {
    cr!("603.12", "609.3", "701.21a");
    release_note!("Construct a Cosmic Cube", "87fbf3bc");
    release_note!("Claim the Kingdom", "dcf67b8d");
    release_note!("Death to Our Enemies", "0b509250");
    release_note!("Doom Reigns Supreme", "2813bbe2");
    // The Plan is destroyed in response to the ability that would sacrifice it.
    for Case { name, setup, .. } in cases().into_iter().take(4) {
        let mut t = TestGame::new(2);
        let (source, _, from) = setup(&mut t);
        destroy(&mut t, source);
        assert_eq!(t.stack_len(), 1, "{name}");
        t.resolve();
        assert!(t.g.stack.is_empty(), "{name}");
        assert!(target_candidates(&t, P0, from).is_empty(), "{name}");
    }
    // Nothing done, nothing triggers: Bullseye's, Killmonger's and Grim Reaper's controllers
    // choose not to.
    for Case { name, setup, .. } in cases().into_iter().skip(4) {
        let mut t = TestGame::new(2);
        let (_, _, from) = setup(&mut t);
        t.clear_answers();
        t.answer_yes(P0, false);
        t.resolve();
        assert_eq!(yes_no(&t, P0, from).len(), 1, "{name}");
        assert!(t.g.stack.is_empty(), "{name}");
        assert!(target_candidates(&t, P0, from).is_empty(), "{name}");
    }
}

#[test]
fn plan_is_an_enchantment_type_with_no_abilities_of_its_own() {
    cr!("205.3h");
    release_note!("Construct a Cosmic Cube", "2ee85e19");
    for name in [
        "Construct a Cosmic Cube",
        "Claim the Kingdom",
        "Death to Our Enemies",
        "Doom Reigns Supreme",
    ] {
        let mut t = TestGame::new(2);
        let id = t.battlefield(P0, name);
        let chars = &t.obj_now(id).chars;
        assert!(chars.is(CardType::Enchantment) && chars.has_subtype("Plan"));
        // The two abilities printed on it, and no more.
        assert_eq!(chars.abilities.len(), 2, "{name}");
    }
    // A Plan with no text has no abilities at all: nothing happens to it.
    let blank =
        crate::r_s01_common::custom_card("Idle Scheme", "Enchantment — Plan", "{1}", None, "");
    let mut t = TestGame::new(2);
    let id = t.custom(P0, blank, Zone::Battlefield);
    assert!(t.obj_now(id).chars.abilities.is_empty());
    // Doctor Doom: "As long as you control an artifact creature or a Plan, Doctor Doom has
    // indestructible."
    let doom = t.battlefield(P0, "Doctor Doom");
    let has = |t: &TestGame| crate::r_s07_common::has_kw(t, doom, KeywordKind::Indestructible);
    assert!(has(&t));
    destroy(&mut t, id);
    assert!(!has(&t));
    // An opponent's Plan doesn't count, nor an enchantment that isn't one.
    t.battlefield(P1, "Claim the Kingdom");
    t.battlefield(P0, "Glorious Anthem");
    t.g.recompute();
    assert!(!has(&t));
    // The Masters of Evil: "{1}{B}, Discard this card: Search your library for a Plan card".
    let masters = t.hand(P0, "The Masters of Evil");
    let ids = stack_library(&mut t, P0, &["Glorious Anthem", "Death to Our Enemies"]);
    rich(&mut t, P0);
    let from = t.asked().len();
    t.answer_choose_moved(P0, &[e(ids[1])]);
    t.activate(P0, masters, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_hand(P0, "Death to Our Enemies"));
    let found = crate::r_p017_common::choice_candidates(&t, from);
    assert!(found.iter().all(|c| !c.contains(&e(ids[0]))));
}

#[test]
fn claim_the_kingdoms_landfall_does_nothing_without_its_target() {
    cr!("608.2b");
    release_note!("Claim the Kingdom", "c3bb3f48");
    for remove in [false, true] {
        let mut t = TestGame::new(2);
        let id = plan(&mut t, P0, "Claim the Kingdom", 4);
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.answer_targets(P0, &[e(bears)]);
        enter(&mut t, P0, "Forest");
        if remove {
            // Stolen, it isn't a creature P0 controls.
            crate::r_s06_common::give_control(&mut t, bears, P1);
        }
        t.resolve();
        assert_eq!(plus1(&t, bears), u32::from(!remove));
        assert_eq!(t.counters(id, "plan"), 4 - u32::from(remove));
        // Without the fourth plan counter, nothing triggers.
        assert_eq!(t.stack_len(), usize::from(!remove));
    }
}

/// P0's Death to Our Enemies has been sacrificed: its last ability is on the stack, dealing
/// `split` damage to `targets`.
fn death(t: &mut TestGame, targets: &[Entity], split: &[i64]) {
    let id = plan(t, P0, "Death to Our Enemies", 4);
    cast_opt(t);
    t.resolve();
    t.answer_targets(P0, targets);
    t.answer(P0, DecisionKind::Divide, Answer::Numbers(split.to_vec()));
    t.resolve();
    assert_eq!(abilities(t), vec![(id, targets.to_vec())]);
}

#[test]
fn death_to_our_enemies_damage_is_divided_as_the_second_ability_goes_on_the_stack() {
    cr!("601.2d", "603.3d", "608.2b");
    release_note!("Death to Our Enemies", "4d2a5193");
    release_note!("Death to Our Enemies", "5cb3c90a");
    // One division, made by the time the second ability is on the stack: the one that sacrifices
    // the Plan has none.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let from = t.asked().len();
    death(&mut t, &[e(wurm), P1.into()], &[3, 4]);
    let divisions: Vec<(u32, Vec<Entity>, u32)> = t.asked()[from..]
        .iter()
        .filter_map(|(_, d)| match d {
            Decision::Divide {
                total,
                recipients,
                min_each,
                ..
            } => Some((*total, recipients.clone(), *min_each)),
            _ => None,
        })
        .collect();
    assert_eq!(divisions, vec![(7, vec![e(wurm), P1.into()], 1)]);
    t.resolve_all();
    assert_eq!(t.obj_now(wurm).damage, 3);
    assert_eq!(t.life(P1), 16);
    // One or two targets: not none, not three.
    let bounds = t.asked()[from..].iter().find_map(|(_, d)| match d {
        Decision::ChooseTargets { min, max, .. } if *max > 1 => Some((*min, *max)),
        _ => None,
    });
    assert_eq!(bounds, Some((1, 2)));
    // One target gets it all.
    let mut t = TestGame::new(2);
    death(&mut t, &[P1.into()], &[7]);
    t.resolve_all();
    assert_eq!(t.life(P1), 13);
    // A division giving a target nothing isn't accepted.
    let mut t = TestGame::new(2);
    let wurm = t.battlefield(P1, "Craw Wurm");
    death(&mut t, &[e(wurm), P1.into()], &[7, 0]);
    t.resolve_all();
    assert!(t.life(P1) < 20);
    // One target gone: the other gets its part, no more. Both gone: nothing.
    for both in [false, true] {
        let mut t = TestGame::new(2);
        let wurm = t.battlefield(P1, "Craw Wurm");
        let dreadmaw = t.battlefield(P1, "Colossal Dreadmaw");
        death(&mut t, &[e(wurm), e(dreadmaw)], &[3, 4]);
        move_to(&mut t, wurm, Zone::Hand(P1));
        if both {
            move_to(&mut t, dreadmaw, Zone::Hand(P1));
        }
        let before = t.turn_events.len();
        t.resolve_all();
        let dealt: Vec<(Entity, u32)> = t.turn_events[before..]
            .iter()
            .filter_map(|ev| match ev {
                Event::Damage { target, amount, .. } => Some((*target, *amount)),
                _ => None,
            })
            .collect();
        let part = vec![(e(dreadmaw), 4)];
        assert_eq!(dealt, if both { vec![] } else { part });
        assert_eq!(t.life(P1), 20);
    }
}

#[test]
fn doom_reigns_supreme_casts_as_its_ability_resolves_or_not_at_all() {
    cr!("608.2g", "117.1a", "118.9");
    release_note!("Doom Reigns Supreme", "e3cde8dc");
    // P1's top five: a creature, two sorceries, an enchantment and a land. It is P1's turn, so
    // none could be cast by P0 at its usual time.
    let mut t = TestGame::new(2);
    plan(&mut t, P0, "Doom Reigns Supreme", 5);
    let cards = stack_library(
        &mut t,
        P1,
        &[
            "Craw Wurm",
            "Divination",
            "Hill Giant",
            "Forest",
            "Lava Spike",
        ],
    );
    t.set_step(P1, Step::PrecombatMain);
    t.enter(P0, "Extremis Elite");
    t.resolve();
    t.answer_targets(P0, &[P1.into()]);
    t.resolve();
    let left = picks(&mut t, P0, &[&["Craw Wurm", "Lava Spike"], &["Hill Giant"]]);
    t.answer_targets(P0, &[P1.into()]);
    let mana = mana_left(&t, P0);
    t.resolve();
    // Two spells, cast during the resolution; not the third.
    assert_eq!(left.lock().unwrap().names.len(), 1);
    assert_eq!(t.stack_len(), 2);
    assert_eq!(mana_left(&t, P0), mana);
    assert!(t.g.stack.iter().all(|s| t.g.obj(*s).controller == P0));
    t.resolve_all();
    assert_eq!(t.obj_now(cards[0]).controller, P0);
    assert!(t.on_battlefield(cards[0]));
    assert_eq!(t.life(P1), 19 - 3);
    // The rest stay exiled, and can't be cast later this turn or on P0's.
    rich(&mut t, P0);
    for step in [Step::PostcombatMain, Step::PrecombatMain] {
        let ap = if step == Step::PostcombatMain { P1 } else { P0 };
        t.advance_to(ap, step);
        rich(&mut t, P0);
        for c in [cards[1], cards[2]] {
            assert_eq!(t.zone(c), Zone::Exile);
            let c = t.g.current(c);
            assert_eq!(crate::r_s07_common::cast_methods(&mut t, P0, c), vec![]);
        }
    }
    assert!(!crate::r_s02_common::can_play_land(&mut t, P0, cards[3]));
    // Declining is final too.
    let mut t = TestGame::new(2);
    plan(&mut t, P0, "Doom Reigns Supreme", 5);
    let cards = stack_library(&mut t, P1, &["Craw Wurm", "Divination"]);
    t.enter(P0, "Extremis Elite");
    t.resolve();
    t.answer_targets(P0, &[P1.into()]);
    t.resolve();
    t.answer_choose(P0, &[]);
    t.resolve_all();
    rich(&mut t, P0);
    for c in cards {
        assert_eq!(t.zone(c), Zone::Exile);
        let c = t.g.current(c);
        assert_eq!(crate::r_s07_common::cast_methods(&mut t, P0, c), vec![]);
    }
}

#[test]
fn grim_reapers_creature_attacks_whoever_its_controller_chooses() {
    cr!("508.4", "508.4a");
    release_note!("Grim Reaper, Lethal Legionnaire", "49eece77");
    // Grim Reaper attacks P1. The returned Giant may attack P1, P2, P2's planeswalker or the
    // Siege P2 protects (P0's battle).
    let mut t = TestGame::new(3);
    let reaper = t.battlefield(P0, "Grim Reaper, Lethal Legionnaire");
    let dead = t.graveyard(P0, "Hill Giant");
    let jace = t.battlefield(P2, "Jace Beleren");
    let siege = t.battlefield(P0, "Invasion of Zendikar");
    t.answer_choose(P0, &[P2.into()]);
    t.settle();
    assert_eq!(mtg_engine::battle::protector(&t.g, siege), Some(P2));
    attack_with(&mut t, &[(reaper, P1.into())]);
    rich(&mut t, P0);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[e(dead)]);
    t.resolve();
    let from = t.asked().len();
    t.answer_choose(P0, &[e(siege)]);
    t.resolve();
    let offered = t.asked()[from..]
        .iter()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.clone()),
            _ => None,
        })
        .expect("a choice of whom to attack");
    for x in [P1.into(), P2.into(), e(jace), e(siege)] {
        assert!(offered.contains(&x), "{offered:?}");
    }
    assert_eq!(offered.len(), 4);
    let giant = t.g.current(dead);
    let attacks = |c| {
        let combat = t.g.combat.as_ref().unwrap();
        (combat.attackers.iter())
            .find(|a| a.id == c)
            .map(|a| a.target)
    };
    assert_eq!(attacks(giant), Some(Some(e(siege))));
    assert_eq!(attacks(reaper), Some(Some(P1.into())));
}

#[test]
fn hawkeye_chooses_modes_and_targets_only_once_he_has_paid() {
    cr!("603.12a", "603.12", "700.2b", "608.2b");
    release_note!("Hawkeye, Master Marksman", "18dddf2e");
    const HAWKEYE: &str = "Hawkeye, Master Marksman";
    supported(HAWKEYE);
    // How many times {1} is paid, and which modes are chosen then: Net on the Bears,
    // Explosive on P1, Boomerang.
    for paid in 0..=3usize {
        let mut t = TestGame::new(2);
        let hawkeye = t.battlefield(P0, HAWKEYE);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let island = t.hand(P0, "Island");
        only_mana(&mut t, P0, "CCCCC");
        t.g.tap(hawkeye);
        t.settle();
        let from = t.asked().len();
        assert_eq!(abilities(&t), vec![(hawkeye, vec![])]);
        assert!(crate::r_s26_common::modes_on_stack(&t, *t.g.stack.last().unwrap()).is_empty());
        for i in 0..3 {
            t.answer_yes(P0, i < paid);
        }
        t.answer(P0, DecisionKind::Number, Answer::Number(paid as i64));
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(paid as i64));
        t.answer(
            P0,
            DecisionKind::Modes,
            Answer::Indices((0..paid).collect()),
        );
        t.answer_targets(P0, &[e(bears)]);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        assert_eq!(mana_left(&t, P0), 5 - paid as u32);
        let modes = t.asked()[from..]
            .iter()
            .filter(|(_, d)| matches!(d, Decision::ChooseModes { .. }))
            .count();
        if paid == 0 {
            assert!(t.g.stack.is_empty());
            assert_eq!(modes, 0);
            continue;
        }
        // One ability, however many times {1} was paid.
        assert_eq!(modes, 1);
        assert_eq!(t.stack_len(), 1);
        let top = *t.g.stack.last().unwrap();
        assert_eq!(
            crate::r_s26_common::modes_on_stack(&t, top),
            (0..paid).collect::<Vec<_>>()
        );
        let targets = crate::r_s25_common::targets_of(&t, top);
        assert_eq!(targets, [e(bears), P1.into()][..paid.min(2)].to_vec());
        t.answer_choose(P0, &[e(island)]);
        t.resolve_all();
        assert_eq!(t.life(P1), if paid >= 2 { 18 } else { 20 });
        assert_eq!(t.in_graveyard(P0, "Island"), paid == 3);
    }
    // Net and Boomerang, and the Net's target goes away: no discard and no draw either. With
    // Boomerang alone there's no target to lose.
    for modes in [vec![0usize, 2], vec![2]] {
        let mut t = TestGame::new(2);
        let hawkeye = t.battlefield(P0, HAWKEYE);
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.hand(P0, "Island");
        only_mana(&mut t, P0, "CC");
        t.g.tap(hawkeye);
        t.settle();
        t.answer_yes(P0, true).answer_yes(P0, true);
        t.answer(P0, DecisionKind::Number, Answer::Number(2));
        t.answer(P0, DecisionKind::Modes, Answer::Indices(modes.clone()));
        t.answer_targets(P0, &[e(bears)]);
        t.resolve();
        assert_eq!(t.stack_len(), 1);
        destroy(&mut t, bears);
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, "Island"), modes.len() == 1);
    }
}
