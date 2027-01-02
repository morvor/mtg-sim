//! Rulings item rulings-oct26-2 — spells and abilities of Star Trek's cards: illegal targets,
//! total costs, what's counted once as something resolves, cards played from exile, and
//! what isn't a "mill" or playing a land.

use crate::r_oct26_1_common::{cast_resolve, e, named};
use crate::r_oct26_2_common::*;
use crate::r_p163_common::reveals;
use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s02_common::{can_activate, can_cast, can_play_land, create_token, destroy};
use crate::r_s04_common::{add_mana, hand_names};
use crate::r_s05_common::{enter, move_to};
use crate::r_s08_common::mana_value;
use crate::r_s25_common::{abilities_from, cast_new, lands_for_cost};
use crate::r_s29_common::{choose_modes, put_counters};
use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// ---------------------------------------------------------------------------------------
// Illegal targets (CR 608.2b).
// ---------------------------------------------------------------------------------------

#[test]
fn nothing_happens_once_the_only_target_is_illegal() {
    cr!("608.2b", "601.2c", "603.3d");
    ruling!(
        "Emergency Medical Hologram",
        "If the target creature is an illegal target as Emergency Medical Hologram's ability tries to resolve, it won't resolve and none of its effects will happen. You won't gain life."
    );
    ruling!(
        "He's Dead, Jim",
        "If the target creature is an illegal target as He's Dead, Jim tries to resolve, it won't resolve and none of its effects will happen. You won't surveil."
    );
    ruling!(
        "Impossible Choice",
        "If you choose the first mode and the target creature is an illegal target as Impossible Choice tries to resolve, it won't resolve and none of its effects will happen. No player will create any tokens."
    );
    ruling!(
        "Consider the Prime Directive",
        "You don't have to choose a target for Consider the Prime Directive's second mode. However, if you do and the target creature is an illegal target as Consider the Prime Directive tries to resolve, it won't resolve and none of its effects will happen. You won't draw a card."
    );
    for (card, mode) in [
        ("Emergency Medical Hologram", None),
        ("He's Dead, Jim", None),
        ("Impossible Choice", Some(0)),
        ("Consider the Prime Directive", Some(1)),
    ] {
        supported(card);
        for gone in [true, false] {
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P1, "Grizzly Bears");
            if let Some(m) = mode {
                choose_modes(&mut t, P0, &[m]);
            }
            let from = t.asked().len();
            if card.starts_with("Emergency") {
                t.answer_targets(P0, &[e(bears)]);
                enter(&mut t, P0, card);
            } else {
                cast_new(&mut t, P0, card, &[e(bears)]);
            }
            assert_eq!(t.stack_len(), 1, "{card}");
            if gone {
                move_to(&mut t, bears, Zone::Hand(P1));
            }
            t.resolve_all();
            let surveiled = t
                .offered_since(from)
                .iter()
                .any(|(_, d)| matches!(d, Decision::Surveil { .. }));
            let seen = (
                t.life(P0) - 20,
                surveiled,
                officers(&t, P0) + officers(&t, P1),
                t.hand_size(P0),
            );
            let done = match card {
                "Emergency Medical Hologram" => (1, false, 0, 0),
                "He's Dead, Jim" => (0, true, 0, 0),
                "Impossible Choice" => (0, false, 2, 0),
                _ => (0, false, 0, 1),
            };
            let nothing = (0, false, 0, 0);
            assert_eq!(seen, if gone { nothing } else { done }, "{card}: {gone}");
        }
    }
    // Consider the Prime Directive's second mode with no target: the card is drawn.
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    choose_modes(&mut t, P0, &[1]);
    lands_for_cost(&mut t, P0, "Consider the Prime Directive");
    let spell = t.hand(P0, "Consider the Prime Directive");
    t.cast(P0, spell).targets(&[]).go();
    destroy(&mut t, bears);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), 1, "{}", t.dump_log());
}

#[test]
fn genesis_effect_needs_both_targets_and_one_of_them_later() {
    cr!("601.2c", "608.2b");
    ruling!(
        "Genesis Effect",
        "You must choose both targets, the creature and the land you control, to cast Genesis Effect. If only one of the targets is still legal as the spell tries to resolve, the effect affecting the remaining legal target will still happen and you'll create the New Planet token. If both targets are illegal as the spell tries to resolve, the spell won't resolve and none of its effects will happen. You won't create the New Planet token."
    );
    supported("Genesis Effect");
    // Without a creature, or without a land of P0's own, it can't be cast.
    for (creature, own_land, castable) in [
        (true, true, true),
        (false, true, false),
        (true, false, false),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P1, "Island");
        if creature {
            t.battlefield(P1, "Wall of Stone");
        }
        if own_land {
            t.battlefield(P0, "Island");
        }
        add_mana(&mut t, P0, ManaType::R, 5);
        let s = t.hand(P0, "Genesis Effect");
        assert_eq!(can_cast(&mut t, P0, s, CastMethod::Normal), castable);
    }
    for (creature_gone, land_gone) in [(true, false), (false, true), (true, true)] {
        let mut t = TestGame::new(2);
        let wall = t.battlefield(P1, "Wall of Stone");
        let island = t.battlefield(P0, "Island");
        cast_new(&mut t, P0, "Genesis Effect", &[e(wall), e(island)]);
        if creature_gone {
            move_to(&mut t, wall, Zone::Hand(P1));
        }
        if land_gone {
            move_to(&mut t, island, Zone::Hand(P0));
        }
        t.resolve_all();
        if !creature_gone {
            assert_eq!(t.obj_now(wall).damage, 6);
        }
        assert_eq!(t.in_graveyard(P0, "Island"), !land_gone);
        let planets = named(&t, P0, "New Planet").len();
        assert_eq!(planets, usize::from(!(creature_gone && land_gone)));
    }
}

#[test]
fn highly_illogical_kicked_counters_any_spell() {
    cr!("702.33d", "601.2b", "601.2c", "115.1");
    ruling!(
        "Highly Illogical",
        "If Highly Illogical is kicked, it can target any spell, not just a spell with mana value 2 or less."
    );
    supported("Highly Illogical");
    // (P1's spell, castable unkicked, kicked)
    for (spell, small) in [("Craw Wurm", false), ("Grizzly Bears", true)] {
        for kicked in [false, true] {
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let s = cast_new(&mut t, P1, spell, &[]);
            add_mana(&mut t, P0, ManaType::U, if kicked { 4 } else { 2 });
            let c = t.hand(P0, "Highly Illogical");
            let cast = t.cast(P0, c).kicked(kicked).target(s).try_go();
            assert_eq!(cast.is_ok(), kicked || small, "{spell}, kicked: {kicked}");
            if cast.is_ok() {
                t.resolve();
                assert_eq!(t.zone(s), Zone::Graveyard(P1), "{spell}, {kicked}");
            }
        }
    }
}

#[test]
fn highly_illogical_uses_the_value_of_x() {
    cr!("202.3e", "107.3a");
    ruling!(
        "Highly Illogical",
        "If a spell on the stack has {X} in its mana cost, use the value of X to determine its mana value."
    );
    // Earthquake ({X}{R}): mana value 1, 2 and 3.
    for x in [0, 1, 2] {
        let mut t = TestGame::new(2);
        t.set_step(P1, Step::PrecombatMain);
        add_mana(&mut t, P1, ManaType::R, 1 + x);
        let quake = t.hand(P1, "Earthquake");
        let quake = t.cast(P1, quake).x(x.into()).go();
        add_mana(&mut t, P0, ManaType::U, 2);
        let c = t.hand(P0, "Highly Illogical");
        let cast = t.cast(P0, c).kicked(false).target(quake).try_go();
        assert_eq!(cast.is_ok(), x < 2, "X = {x}");
        t.resolve_all();
        assert_eq!(t.life(P0), if x == 2 { 18 } else { 20 });
    }
}

// ---------------------------------------------------------------------------------------
// Total costs (CR 601.2f).
// ---------------------------------------------------------------------------------------

/// P0 has `card` in hand after `setup`: its total cost, cast as `method`, is the `colored` mana
/// and `generic` more (with exactly that mana it can be cast, with one mana less it can't),
/// and its mana value is `mv`.
fn costs(
    card: &str,
    setup: &dyn Fn(&mut TestGame),
    method: CastMethod,
    colored: &[(ManaType, u32)],
    generic: u32,
    mv: i64,
) {
    supported(card);
    let mut needed = colored.to_vec();
    needed.push((ManaType::C, generic));
    needed.retain(|(_, n)| *n > 0);
    let total: u32 = needed.iter().map(|(_, n)| n).sum();
    for missing in [0, 1] {
        let mut t = TestGame::new(3);
        setup(&mut t);
        let c = t.hand(P0, card);
        assert_eq!(mana_value(&t, c), mv, "{card} in hand");
        for (i, (ty, n)) in needed.iter().enumerate() {
            let last = i + 1 == needed.len();
            add_mana(&mut t, P0, *ty, if last { n - missing } else { *n });
        }
        assert_eq!(
            can_cast(&mut t, P0, c, method.clone()),
            missing == 0,
            "{card} for {total} less {missing}"
        );
        if missing == 0 {
            let s = t.cast(P0, c).method(method.clone()).go();
            assert_eq!(mana_value(&t, s), mv, "{card} on the stack");
            assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0, "{card}");
        }
    }
}

#[test]
fn increases_come_before_reductions_and_the_mana_value_stays() {
    cr!("601.2f", "118.7a", "118.9c", "202.3");
    use ManaType::*;
    ruling!(
        "Cloak and Phaser",
        "To determine the total cost of a spell, start with the mana cost or alternative cost you're paying, add any cost increases, then apply any cost reductions. The mana value of the spell is determined only by its mana cost, no matter what the total cost to cast the spell was."
    );
    const NORMAL: CastMethod = CastMethod::Normal;
    // Sphere of Resistance: "Spells cost {1} more to cast."
    fn sphere(t: &mut TestGame) {
        t.battlefield(P1, "Sphere of Resistance");
    }
    // Cloak and Phaser, {8}{U}: "{X} less ..., where X is the number of differently named lands
    // you control".
    for (names, generic) in [(0, 8), (3, 5), (8, 0), (11, 0)] {
        let setup = |t: &mut TestGame| {
            named_lands(t, P0, names);
            // Two with the same name count once, and P1's not at all.
            if names > 0 {
                let twin = t.battlefield(P0, "Andoria");
                t.g.tap(twin);
            }
            t.battlefield(P1, "Island");
        };
        costs("Cloak and Phaser", &setup, NORMAL, &[(U, 1)], generic, 9);
    }
    // With the Sphere {9}{U} less {X}: the increase is reduced too.
    for (names, generic) in [(3, 6), (8, 1), (9, 0), (12, 0)] {
        let setup = |t: &mut TestGame| {
            named_lands(t, P0, names);
            sphere(t);
        };
        costs("Cloak and Phaser", &setup, NORMAL, &[(U, 1)], generic, 9);
    }
    // Fist of Suns: "You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you
    // cast." No generic mana to reduce, except the Sphere's.
    for with_sphere in [false, true] {
        let setup = |t: &mut TestGame| {
            t.battlefield(P0, "Fist of Suns");
            named_lands(t, P0, 3);
            if with_sphere {
                sphere(t);
            }
        };
        let five = [(W, 1), (U, 1), (B, 1), (R, 1), (G, 1)];
        costs("Cloak and Phaser", &setup, OFFERED, &five, 0, 9);
    }

    // The ruling's other cards word their reductions in their own ways. Each is cast with the
    // Sphere and without it.
    type Setup = fn(&mut TestGame);
    // (card, setup, generic and colored mana of the total cost without the Sphere, mana value)
    let cases: [(&str, Setup, u32, (ManaType, u32), i64); 9] = [
        // {3}{G}, affinity for Vulcans.
        (
            "Amanda Grayson, Logic's Link",
            |t| {
                create_token(t, P0, "Vulcan");
                create_token(t, P0, "Vulcan");
                create_token(t, P1, "Vulcan");
            },
            1,
            (G, 1),
            4,
        ),
        // {5}{R}, "{1} less ... for each noncreature, nonland card in your graveyard".
        (
            "Ravenous Cosmozoan",
            |t| {
                for c in ["Shock", "Sol Ring", "Grizzly Bears", "Forest"] {
                    t.graveyard(P0, c);
                }
                t.graveyard(P1, "Shock");
            },
            3,
            (R, 1),
            6,
        ),
        // Gagh Slinger ({2}{R}): "Klingon spells and Warrior spells you cast cost {1} less":
        // another one, and Dahar Master ({3}{R}), a Klingon Warrior ({1}, not {2}).
        (
            "Gagh Slinger",
            |t| {
                t.battlefield(P0, "Gagh Slinger");
            },
            1,
            (R, 1),
            3,
        ),
        (
            "Dahar Master",
            |t| {
                t.battlefield(P0, "Gagh Slinger");
            },
            2,
            (R, 1),
            4,
        ),
        // Not her own cost.
        ("Gagh Slinger", |_| {}, 2, (R, 1), 3),
        // Red Alert!, {2}{R}: "{2} less to cast if a creature is attacking you".
        (
            "Red Alert!",
            |t| {
                t.set_step(P1, Step::PrecombatMain);
                let bears = t.battlefield(P1, "Grizzly Bears");
                attack_with(t, &[(bears, P0.into())]);
            },
            0,
            (R, 1),
            3,
        ),
        (
            "Red Alert!",
            |t| {
                t.set_step(P1, Step::PrecombatMain);
                let bears = t.battlefield(P1, "Grizzly Bears");
                attack_with(t, &[(bears, P2.into())]);
            },
            2,
            (R, 1),
            3,
        ),
        // Own the Day, {4}{R}{R}: "{1} less ... for each opponent you attacked this turn".
        (
            "Own the Day",
            |t| {
                let a = t.battlefield(P0, "Grizzly Bears");
                let b = t.battlefield(P0, "Grizzly Bears");
                attack_with(t, &[(a, P1.into()), (b, P2.into())]);
                t.advance_to(P0, Step::PostcombatMain);
            },
            2,
            (R, 2),
            6,
        ),
        // Steel Golem, {3}, with the undaunted that Võx gives the next artifact creature spell:
        // {1} less for each of two opponents.
        (
            "Steel Golem",
            |t| {
                t.enter(P0, "Võx, Child of the Collective");
                t.resolve_all();
            },
            1,
            (C, 0),
            3,
        ),
    ];
    for (card, setup, generic, colored, mv) in cases {
        for with_sphere in [false, true] {
            let both = |t: &mut TestGame| {
                setup(t);
                if with_sphere {
                    sphere(t);
                }
            };
            let generic = generic + u32::from(with_sphere);
            costs(card, &both, NORMAL, &[colored], generic, mv);
        }
    }
}

#[test]
fn guidance_failures_reduction_leaves_its_mana_value() {
    cr!("601.2c", "601.2f", "202.3");
    ruling!(
        "Guidance Failure",
        "To determine the total cost of a spell, start with the mana cost or alternative cost you're paying, add any cost increases, then apply any cost reductions (such as that of Guidance Failure's first ability). The mana value of the spell remains unchanged, no matter what the total cost to cast it was."
    );
    supported("Guidance Failure");
    // {3}{U}, {1} less at an attacking creature, {1} more with Sphere of Resistance.
    for (attacking, sphere, generic) in [
        (true, false, 2),
        (true, true, 3),
        (false, false, 3),
        (false, true, 4),
    ] {
        for missing in [0, 1] {
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            if sphere {
                t.battlefield(P1, "Sphere of Resistance");
            }
            attack_with(&mut t, &[(bears, P0.into())]);
            add_mana(&mut t, P0, ManaType::U, 1);
            add_mana(&mut t, P0, ManaType::C, generic - missing);
            let c = t.hand(P0, "Guidance Failure");
            let target = if attacking { bears } else { giant };
            let cast = t.cast(P0, c).target(target).try_go();
            let case = format!("attacking {attacking}, Sphere {sphere}, {missing} missing");
            assert_eq!(cast.is_ok(), missing == 0, "{case}");
            if let Ok(s) = cast {
                assert_eq!(mana_value(&t, s), 4, "{case}");
                assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0, "{case}");
                t.resolve_all();
                assert_eq!(t.zone(target), Zone::Library(P1), "{case}");
            }
        }
    }
}

// ---------------------------------------------------------------------------------------
// What's counted once, as the spell or ability resolves (CR 608.2h).
// ---------------------------------------------------------------------------------------

#[test]
fn branching_timeline_counts_lands_once() {
    cr!("608.2h", "608.2c");
    ruling!(
        "Branching Timeline",
        "The value of X is calculated only once, as Branching Timeline resolves."
    );
    supported("Branching Timeline");
    // Three names (one of them twice) as it's cast; one leaves in response, or not. The lands
    // it puts out have new names, and reveal nothing more.
    for leaves in [false, true] {
        let mut t = TestGame::new(2);
        let lands = named_lands(&mut t, P0, 3);
        let twin = t.battlefield(P0, "Andoria");
        let library = t.library_size(P0);
        let top = stack_library(
            &mut t,
            P0,
            &["Island", "Swamp", "Shock", "Mountain", "Forest", "Plains"],
        );
        add_mana(&mut t, P0, ManaType::G, 8);
        let s = t.hand(P0, "Branching Timeline");
        t.cast(P0, s).go();
        if leaves {
            destroy(&mut t, lands[2]);
        }
        t.resolve_all();
        assert_eq!(t.library_size(P0), library + 4);
        for (i, c) in top.iter().enumerate() {
            let out = t.on_battlefield(*c);
            assert_eq!(out, i < 2, "card {i}, {leaves}: {}", t.dump_log());
            assert!(!out || t.obj_now(*c).tapped);
        }
        // Shock was revealed with X = 3: it's on the bottom, below the fillers.
        let shock = t.g.current(top[2]);
        let lib = &t.g.player(P0).library;
        let from_top = lib.len() - 1 - lib.iter().position(|c| *c == shock).unwrap();
        assert_eq!(from_top, if leaves { 0 } else { lib.len() - 1 });
        assert!(t.on_battlefield(twin));
    }
}

#[test]
fn deep_space_scan_and_excalbian_gamemaster_count_lands_as_they_resolve() {
    cr!("608.2h");
    ruling!(
        "Deep Space Scan",
        "The value of X is determined only once, as Deep Space Scan resolves."
    );
    ruling!(
        "Excalbian Gamemaster",
        "The value of X is calculated only once, as Excalbian Gamemaster's first ability resolves."
    );
    supported("Deep Space Scan");
    supported("Excalbian Gamemaster");
    // Four names as the spell is cast or the ability triggers; a land leaves, or a new one
    // enters, in response.
    for change in [-1, 0, 1] {
        for scan in [true, false] {
            let mut t = TestGame::new(2);
            let lands = named_lands(&mut t, P0, 4);
            t.battlefield(P1, "Plains");
            if scan {
                add_mana(&mut t, P0, ManaType::U, 6);
                let s = t.hand(P0, "Deep Space Scan");
                t.cast(P0, s).go();
            } else {
                enter(&mut t, P0, "Excalbian Gamemaster");
            }
            assert_eq!(t.stack_len(), 1);
            match change {
                -1 => destroy(&mut t, lands[0]),
                1 => {
                    t.battlefield(P0, "Wastes");
                }
                _ => {}
            }
            t.resolve_all();
            // Later changes don't matter.
            t.battlefield(P0, "Plains");
            t.settle();
            let made = if scan {
                t.hand_size(P0)
            } else {
                officers(&t, P0)
            };
            assert_eq!(made as i32, 4 + change, "scan: {scan}");
        }
    }
}

#[test]
fn hoshi_sato_counts_creature_types_as_her_ability_resolves() {
    cr!("608.2h");
    const HOSHI: &str = "Hoshi Sato, Exolinguist";
    ruling!(
        "Hoshi Sato, Exolinguist",
        "The value of X is calculated only once, as Hoshi Sato's last ability resolves."
    );
    supported(HOSHI);
    // Hoshi (Human Scientist), Llanowar Elves (Elf Druid) and Collective Drone (Borg: not counted); in
    // response the Elves die, or Goblin Piker (Goblin Warrior) appears.
    for (change, x) in [(-1, 2), (0, 4), (1, 6)] {
        let mut t = TestGame::new(2);
        let elves = t.battlefield(P0, "Llanowar Elves");
        t.battlefield(P0, "Collective Drone");
        t.battlefield(P1, "Hill Giant");
        let hoshi = enter(&mut t, P0, HOSHI);
        assert_eq!(abilities_from(&t, hoshi).len(), 1);
        match change {
            -1 => destroy(&mut t, elves),
            1 => {
                t.battlefield(P0, "Goblin Piker");
            }
            _ => {}
        }
        let from = t.asked().len();
        t.resolve();
        let looked_at: Vec<usize> = t
            .offered_since(from)
            .iter()
            .filter_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
                _ => None,
            })
            .collect();
        assert_eq!(looked_at, [x], "{}", t.dump_log());
        assert_eq!(t.hand_size(P0), 1);
    }
}

// ---------------------------------------------------------------------------------------
// Tapping untapped permanents you control as a cost.
// ---------------------------------------------------------------------------------------

#[test]
fn untapped_permanents_can_be_tapped_for_a_cost_however_new_they_are() {
    cr!("302.6", "602.2b", "602.5a");
    ruling!(
        "Collation Trimatrix",
        "You can tap any untapped artifact creatures you control to activate Collation Trimatrix's ability, including Collation Trimatrix itself and ones you haven't controlled continuously since the beginning of your most recent turn."
    );
    supported("Collation Trimatrix");
    let mut t = TestGame::new(2);
    let trimatrix = t.battlefield_sick(P0, "Collation Trimatrix");
    let memnite = t.battlefield_sick(P0, "Memnite");
    t.battlefield(P0, "Grizzly Bears");
    t.battlefield(P0, "Sol Ring");
    t.battlefield(P1, "Memnite");
    assert!(!can_activate(&mut t, P0, trimatrix));
    let golem = t.battlefield_sick(P0, "Steel Golem");
    assert!(can_activate(&mut t, P0, trimatrix));
    t.activate(P0, trimatrix, 0, &[]).unwrap();
    for id in [trimatrix, memnite, golem] {
        assert!(t.obj(id).tapped);
    }
    assert!(!can_activate(&mut t, P0, trimatrix));
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (1, 19));

    ruling!(
        "Captain Jean-Luc Picard",
        "You can tap any untapped Officers you control to activate Captain Picard's last ability, including Captain Picard himself and ones you haven't controlled continuously since the beginning of your most recent turn."
    );
    const PICARD: &str = "Captain Jean-Luc Picard";
    supported(PICARD);
    let mut t = TestGame::new(2);
    let picard = t.battlefield_sick(P0, PICARD);
    for _ in 0..5 {
        t.battlefield_sick(P0, "Academy Instructor");
    }
    t.battlefield(P0, "Grizzly Bears");
    assert!(!can_activate(&mut t, P0, picard), "six Officers");
    t.battlefield_sick(P0, "Academy Instructor");
    assert!(can_activate(&mut t, P0, picard));
    let ship = t.library_top(P0, "H.M.S. Bounty, Unlikely Timeship");
    t.answer_choose(P0, &[e(ship)]);
    t.activate(P0, picard, 0, &[]).unwrap();
    assert!(t.obj(picard).tapped);
    t.resolve();
    let ship = t.g.current(ship);
    assert!(t.on_battlefield(ship), "{}", t.dump_log());
    assert_eq!(t.counters(ship, counters::CHARGE), 7);
}

// ---------------------------------------------------------------------------------------
// Cards played from exile, and lands put onto the battlefield.
// ---------------------------------------------------------------------------------------

#[test]
fn coming_in_peace_you_follow_the_timing_rules() {
    cr!("601.3", "305.1", "305.2", "302.1", "118.3");
    ruling!(
        "Encounter the Unknown",
        "If you come in peace, you pay all costs and follow all timing rules for cards played this way. For example, if the exiled card is a land card, you may play it only during your main phase while the stack is empty and only if you have an available land play remaining."
    );
    supported("Encounter the Unknown");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    choose_modes(&mut t, P0, &[0]);
    let top = stack_library(&mut t, P0, &["Forest", "Grizzly Bears"]);
    cast_resolve(&mut t, P0, "Encounter the Unknown", &[]);
    let [forest, bears] = [0, 1].map(|i| t.g.current(top[i]));
    assert_eq!([t.zone(forest), t.zone(bears)], [Zone::Exile, Zone::Exile]);
    const N: CastMethod = CastMethod::Normal;
    // On P1's turn: neither.
    add_mana(&mut t, P0, ManaType::G, 2);
    assert!(!can_play_land(&mut t, P0, forest) && !can_cast(&mut t, P0, bears, N));
    // P0's upkeep: neither.
    t.advance_to(P0, Step::Upkeep);
    add_mana(&mut t, P0, ManaType::G, 2);
    assert!(!can_play_land(&mut t, P0, forest) && !can_cast(&mut t, P0, bears, N));
    // In the main phase: the land; the creature only for its cost.
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can_play_land(&mut t, P0, forest));
    assert!(!can_cast(&mut t, P0, bears, N));
    add_mana(&mut t, P0, ManaType::G, 2);
    assert!(can_cast(&mut t, P0, bears, N));
    // Nobody else can.
    add_mana(&mut t, P1, ManaType::G, 2);
    assert!(!can_play_land(&mut t, P1, forest) && !can_cast(&mut t, P1, bears, N));
    // Not with a spell on the stack.
    cast_new(&mut t, P1, "Lightning Bolt", &[P1.into()]);
    assert!(!can_play_land(&mut t, P0, forest) && !can_cast(&mut t, P0, bears, N));
    t.resolve_all();
    // Not with another land played this turn.
    let island = t.hand(P0, "Island");
    t.play_land(P0, island).unwrap();
    assert!(!can_play_land(&mut t, P0, forest));
    t.cast(P0, bears).go();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0, "paid for");
    t.resolve_all();
    assert_eq!(named(&t, P0, "Grizzly Bears").len(), 1);
    // The land is this turn's land play when it's played.
    let mut t = TestGame::new(2);
    choose_modes(&mut t, P0, &[0]);
    let top = stack_library(&mut t, P0, &["Forest", "Island"]);
    cast_resolve(&mut t, P0, "Encounter the Unknown", &[]);
    let [forest, island] = [0, 1].map(|i| t.g.current(top[i]));
    t.play_land(P0, forest).unwrap();
    assert!(!can_play_land(&mut t, P0, island));
    // "Until the end of your next turn".
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(can_play_land(&mut t, P0, island));
    t.advance_to(P1, Step::PrecombatMain);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(!can_play_land(&mut t, P0, island));
}

#[test]
fn khan_is_cast_from_exile_like_any_creature() {
    cr!("601.3", "302.1", "601.2f", "118.3");
    ruling!(
        "Khan, Vengeful Heart",
        "You pay all costs and follow all timing rules when casting Khan from exile."
    );
    const KHAN: &str = "Khan, Vengeful Heart";
    supported(KHAN);
    let castable = |t: &mut TestGame, p: PlayerId, khan: ObjectId, mana: u32| {
        t.g.players[p.idx()].mana_pool.empty();
        add_mana(t, p, ManaType::B, mana);
        let ok = !crate::r_s08_common::legal_cast_methods(t, p, khan).is_empty();
        t.g.players[p.idx()].mana_pool.empty();
        ok
    };
    let mut t = TestGame::new(2);
    let khan = t.exile(P0, KHAN);
    // {2}{B}{B}, in his owner's main phase with an empty stack.
    assert!(castable(&mut t, P0, khan, 4));
    assert!(!castable(&mut t, P0, khan, 3));
    assert!(!castable(&mut t, P1, khan, 4));
    t.battlefield(P1, "Sphere of Resistance");
    assert!(!castable(&mut t, P0, khan, 4) && castable(&mut t, P0, khan, 5));
    t.lands(P1, "Mountain", 1);
    cast_new(&mut t, P1, "Lightning Bolt", &[P1.into()]);
    assert!(!castable(&mut t, P0, khan, 5));
    t.g.players[0].mana_pool.empty();
    t.resolve_all();
    t.advance_to(P0, Step::BeginningOfCombat);
    assert!(!castable(&mut t, P0, khan, 5));
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!castable(&mut t, P0, khan, 5));
    t.advance_to(P0, Step::PrecombatMain);
    add_mana(&mut t, P0, ManaType::B, 5);
    let method = crate::r_s08_common::legal_cast_methods(&mut t, P0, khan)[0].clone();
    t.cast(P0, khan).method(method).go();
    assert_eq!(t.g.player(P0).mana_pool.mana.len(), 0);
    t.resolve_all();
    assert_eq!(named(&t, P0, KHAN).len(), 1);
}

#[test]
fn erica_ortegas_puts_a_land_without_playing_it_and_returns_any_land() {
    cr!("305.4", "305.2", "603.7");
    ruling!(
        "Erica Ortegas, Plucky Pilot",
        "Putting a land card onto the battlefield with Erica Ortegas's triggered ability doesn't count as playing the land. You can put a land card onto the battlefield this way even if you've already played a land for the turn."
    );
    ruling!(
        "Erica Ortegas, Plucky Pilot",
        "The land you return to its owner's hand doesn't have to be the same one you put onto the battlefield with Erica Ortegas's ability."
    );
    const ERICA: &str = "Erica Ortegas, Plucky Pilot";
    supported(ERICA);
    // A land was played before, or is played after.
    for before in [true, false] {
        let mut t = TestGame::new(2);
        let erica = t.battlefield(P0, ERICA);
        let old = t.battlefield(P0, "Swamp");
        let plains = t.hand(P0, "Plains");
        let island = t.hand(P0, "Island");
        if before {
            t.play_land(P0, plains).unwrap();
            assert!(!can_play_land(&mut t, P0, island));
        }
        attack_with(&mut t, &[(erica, P1.into())]);
        assert_eq!(abilities_from(&t, erica).len(), 1);
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(island)]);
        t.resolve_all();
        t.clear_answers();
        assert_eq!(named(&t, P0, "Island").len(), 1, "{}", t.dump_log());
        t.advance_to(P0, Step::PostcombatMain);
        if !before {
            assert!(can_play_land(&mut t, P0, plains));
            t.play_land(P0, plains).unwrap();
        }
        // "return a land you control to its owner's hand at the beginning of the next end
        // step": the Swamp that was there all along.
        t.advance_to(P0, Step::End);
        t.answer_choose(P0, &[e(old)]);
        t.resolve_all();
        assert_eq!(hand_names(&t, P0), ["Swamp"], "{}", t.dump_log());
        assert_eq!(named(&t, P0, "Island").len(), 1);
    }
}

// ---------------------------------------------------------------------------------------
// Hit It! isn't a mill; Khaaaaaaaaaaaannn! exiles for the rest of the turn.
// ---------------------------------------------------------------------------------------

#[test]
fn hit_it_doesnt_mill() {
    cr!("701.17a", "603.2");
    ruling!(
        "Hit It!",
        "Although cards are going from the top of your library to your graveyard, this is not a \"mill\" effect and other cards that care about you milling cards won't interact with Hit It!"
    );
    supported("Hit It!");
    // Glowing One: "Whenever a player mills a nonland card, you gain 1 life."
    let mut t = TestGame::new(2);
    let glowing = t.battlefield(P0, "Glowing One");
    let top = stack_library(
        &mut t,
        P0,
        &["Shock", "Forest", "Grizzly Bears", "Sol Ring", "Island"],
    );
    t.answer_choose_moved(P0, &[e(top[4])]);
    enter(&mut t, P0, "Hit It!");
    t.resolve();
    assert!(abilities_from(&t, glowing).is_empty());
    let island = t.g.current(top[4]);
    assert!(t.on_battlefield(island) && t.obj(island).tapped);
    for c in &top[..4] {
        assert_eq!(t.zone(*c), Zone::Graveyard(P0), "{}", t.dump_log());
    }
    // Milling those cards does make it trigger (Tome Scour: "Target player mills five cards.").
    stack_library(&mut t, P0, &["Shock", "Forest", "Grizzly Bears"]);
    cast_resolve(&mut t, P0, "Tome Scour", &[P0.into()]);
    assert!(t.life(P0) >= 22);
}

#[test]
fn hit_it_reveals_five_cards_and_puts_a_land_whenever_there_is_one() {
    cr!("608.2c", "608.2d", "701.20a");
    ruling!(
        "Hit It!",
        "Hit It! has received a minor update to its Oracle wording to specify the cards are revealed in the last ability. The corrected wording appears above. If there is at least one land card among the top five cards of your library, you must put one onto the battlefield."
    );
    for lands in [0, 1, 2] {
        let mut t = TestGame::new(2);
        let mut names = vec!["Shock"; 5];
        names[1..1 + lands].fill("Forest");
        let mut top = stack_library(&mut t, P0, &names);
        // P0 would rather put none.
        t.answer_choose(P0, &[]);
        enter(&mut t, P0, "Hit It!");
        assert_eq!(reveals(&t, P0), []);
        t.resolve_all();
        let mut revealed = reveals(&t, P0);
        revealed.sort();
        top.sort();
        assert_eq!(revealed, top, "{}", t.dump_log());
        let put = lands.min(1);
        assert_eq!(named(&t, P0, "Forest").len(), put, "{}", t.dump_log());
        assert_eq!(t.graveyard_size(P0), 5 - put);
    }
}

#[test]
fn khaan_exiles_the_creature_whatever_kills_it_this_turn() {
    cr!("614.1a", "614.6", "611.2a", "700.4");
    const KHAAN: &str = "Khaaaaaaaaaaaannn!";
    ruling!(
        "Khaaaaaaaaaaaannn!",
        "Khaaaaaaaaaaaannn!'s replacement effect will exile the target creature if it would die this turn for any reason, not just due to lethal damage."
    );
    supported(KHAAN);
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Death {
        Lethal,
        Undamaged,
        Destroyed,
        Sacrificed,
        NoToughness,
        NextTurn,
        Bounced,
    }
    use Death::*;
    for how in [
        Lethal,
        Undamaged,
        Destroyed,
        Sacrificed,
        NoToughness,
        NextTurn,
        Bounced,
    ] {
        let mut t = TestGame::new(2);
        // Hill Giant (3/3): twice 1, twice 2, or with X = 0 no damage at all.
        let giant = t.battlefield(P1, "Hill Giant");
        let x = match how {
            Lethal => 2,
            Undamaged => 0,
            _ => 1,
        };
        add_mana(&mut t, P0, ManaType::R, 1 + x);
        let s = t.hand(P0, KHAAN);
        t.cast(P0, s).x(x.into()).target(giant).go();
        t.resolve_all();
        if how != Lethal {
            assert_eq!(t.obj_now(giant).damage, 2 * x);
            assert!(t.on_battlefield(giant));
        }
        match how {
            Lethal => {}
            Undamaged | Destroyed => cast_resolve(&mut t, P0, "Murder", &[e(giant)]),
            // "Target player sacrifices a creature of their choice."
            Sacrificed => cast_resolve(&mut t, P0, "Diabolic Edict", &[P1.into()]),
            NoToughness => put_counters(&mut t, giant, counters::MINUS1, 3),
            NextTurn => {
                t.advance_to(P1, Step::PrecombatMain);
                cast_resolve(&mut t, P0, "Murder", &[e(giant)]);
            }
            // It didn't die.
            Bounced => cast_resolve(&mut t, P0, "Unsummon", &[e(giant)]),
        }
        let expected = match how {
            NextTurn => Zone::Graveyard(P1),
            Bounced => Zone::Hand(P1),
            _ => Zone::Exile,
        };
        assert_eq!(t.zone(giant), expected, "{how:?}: {}", t.dump_log());
    }
}
