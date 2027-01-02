//! Notes on Marvel Super Heroes and Mystery Booster Commander Edition (item rulings-notes-3):
//! spells that a resolving spell or ability lets a player cast, discover with cards that have
//! two sets of characteristics, and cards played at their usual times.

use crate::r_notes1_common::*;
use crate::r_p017_common::choice_candidates;
use crate::r_s01_common::{attack_with, stack_library, supported};
use crate::r_s02_common::{can_play_land, destroy};
use crate::r_s05_common::move_to;
use crate::r_s07_common::cast_methods;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether `p`, with mana for anything, could cast the card now in any way.
fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    rich(t, p);
    !cast_methods(t, p, card).is_empty()
}

fn stack_names(t: &TestGame) -> Vec<String> {
    (t.g.stack.iter())
        .map(|s| t.g.obj(*s).chars.name.to_string())
        .collect()
}

// --- Cast as it resolves, or not at all --------------------------------------------------------------------

#[test]
fn zemo_casts_the_card_as_his_ability_resolves_or_not_at_all() {
    cr!("608.2g", "117.1a", "608.2b");
    release_note!("Helmut Zemo, Mastermind", "f4417de9");
    const ZEMO: &str = "Helmut Zemo, Mastermind";
    supported(ZEMO);
    // Sign in Blood ({B}{B}), a sorcery, in the declare attackers step.
    for cast in [true, false] {
        let mut t = TestGame::new(2);
        let zemo = t.battlefield(P0, ZEMO);
        let card = t.graveyard(P0, "Sign in Blood");
        t.answer_targets(P0, &[e(card)]);
        attack_with(&mut t, &[(zemo, P1.into())]);
        assert_eq!(abilities(&t), vec![(zemo, vec![e(card)])]);
        // Not before the ability resolves.
        assert!(!castable(&mut t, P0, card));
        let mana = mana_left(&t, P0);
        t.answer_yes(P0, cast);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        // He doesn't cast it for free.
        assert_eq!(mana_left(&t, P0), mana - if cast { 2 } else { 0 });
        assert_eq!(
            stack_names(&t),
            if cast { vec!["Sign in Blood"] } else { vec![] }
        );
        assert_eq!(t.g.turn.step, Step::DeclareAttackers);
        t.resolve_all();
        assert_eq!(t.life(P1), if cast { 18 } else { 20 });
        assert_eq!(plus1(&t, zemo), u32::from(cast));
        assert_eq!(t.in_exile("Sign in Blood"), cast);
        assert_eq!(t.in_graveyard(P0, "Sign in Blood"), !cast);
        t.advance_to(P0, Step::PostcombatMain);
        let card = t.g.current(card);
        assert!(!castable(&mut t, P0, card));
    }
    // The card has left the graveyard in response, or has come back to it since: the ability has
    // no legal target, and nothing is asked.
    for back in [false, true] {
        let mut t = TestGame::new(2);
        let zemo = t.battlefield(P0, ZEMO);
        let card = t.graveyard(P0, "Sign in Blood");
        t.answer_targets(P0, &[e(card)]);
        attack_with(&mut t, &[(zemo, P1.into())]);
        move_to(&mut t, card, Zone::Exile).unwrap();
        if back {
            move_to(&mut t, card, Zone::Graveyard(P0)).unwrap();
        }
        rich(&mut t, P0);
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.resolve();
        assert!(t.g.stack.is_empty() && yes_no(&t, P0, from).is_empty());
        assert_eq!(plus1(&t, zemo), 0);
        assert_eq!(t.in_graveyard(P0, "Sign in Blood"), back);
    }
}

#[test]
fn power_pack_casts_the_card_in_the_next_upkeep_or_leaves_it_in_exile() {
    cr!("608.2g", "603.7a", "601.2c", "117.1a");
    release_note!("Power Pack", "a2010aa8");
    release_note!("Power Pack", "602f919c");
    supported("Power Pack");
    // Sign in Blood, a sorcery, cast in P0's upkeep; not cast; or Terminate, with no creature
    // left to target.
    for (name, yes, possible) in [
        ("Sign in Blood", true, true),
        ("Sign in Blood", false, true),
        ("Terminate", true, false),
    ] {
        let mut t = TestGame::new(2);
        let pack = t.battlefield(P0, "Power Pack");
        let card = t.graveyard(P0, name);
        attack_with(&mut t, &[(pack, P1.into())]);
        t.advance_to(P0, Step::CombatDamage);
        t.settle();
        t.resolve_all();
        assert_eq!(t.zone(card), Zone::Exile, "{name}");
        let card = t.g.current(card);
        // Not in the rest of this turn.
        t.advance_to(P0, Step::PostcombatMain);
        assert!(!castable(&mut t, P0, card));
        // Without Power Pack, the delayed ability is still there.
        move_to(&mut t, pack, Zone::Exile);
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.stack_len(), 0);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 1);
        t.answer_yes(P0, yes);
        t.answer_targets(P0, &[P1.into()]);
        t.resolve();
        let cast = yes && possible;
        assert_eq!(stack_names(&t), if cast { vec![name] } else { vec![] });
        if cast {
            assert_eq!(t.g.turn.step, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.life(P1), 20 - 4 - 2);
        }
        t.clear_answers();
        assert!(t.in_exile(name));
        // And no later chance this turn.
        t.advance_to(P0, Step::PrecombatMain);
        t.battlefield(P1, "Grizzly Bears");
        let card = t.g.current(card);
        assert!(!castable(&mut t, P0, card), "{name}");
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), 0);
    }
}

const WITCH: &str = "Scarlet Witch, Chaotic Avenger";

/// P0's `witch` hits P1 in this combat, and its ability is on the stack.
fn witch_hits(t: &mut TestGame, witch: ObjectId) {
    attack_with(t, &[(witch, P1.into())]);
    t.advance_to(P0, Step::CombatDamage);
    t.settle();
    assert_eq!(waiting(t, witch), 1);
}

#[test]
fn scarlet_witch_casts_as_her_ability_resolves_or_later_times_it_does() {
    cr!("608.2g", "117.1a", "607.2a", "400.7");
    release_note!("Scarlet Witch, Chaotic Avenger", "060d3b87");
    release_note!("Scarlet Witch, Chaotic Avenger", "4d6ed3f9");
    supported(WITCH);
    // Of the two, Divination is a noncreature card; Craw Wurm is neither that nor a Hero.
    for cast in [Some("Divination"), None] {
        let mut t = TestGame::new(2);
        let witch = t.battlefield(P0, WITCH);
        let two = stack_library(&mut t, P0, &["Divination", "Craw Wurm"]);
        witch_hits(&mut t, witch);
        let want: Vec<&str> = cast.into_iter().collect();
        let from = t.asked().len();
        let choice = if cast.is_some() {
            vec![e(two[0])]
        } else {
            vec![]
        };
        t.answer_choose_moved(P0, &choice);
        t.resolve();
        assert_eq!(stack_names(&t), want);
        let offered = choice_candidates(&t, from);
        assert_eq!(offered.len(), 1);
        assert_eq!(offered[0].len(), 1, "{offered:?}");
        t.resolve_all();
        t.advance_to(P0, Step::PostcombatMain);
        for c in two {
            let c = t.g.current(c);
            assert!(!castable(&mut t, P0, c));
        }
    }
    // Next turn, her ability finds what she exiled the turn before; another Scarlet Witch
    // doesn't (P1's, or P0's later one), nor she herself after leaving and coming back.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Case {
        Same,
        Another,
        Back,
    }
    for case in [Case::Same, Case::Another, Case::Back] {
        let mut t = TestGame::new(2);
        let first = t.battlefield(P0, WITCH);
        let before = stack_library(&mut t, P0, &["Divination", "Craw Wurm"]);
        witch_hits(&mut t, first);
        t.answer_choose(P0, &[]);
        t.resolve_all();
        let second = match case {
            Case::Same => first,
            Case::Another => {
                destroy(&mut t, first);
                t.battlefield(P0, WITCH)
            }
            Case::Back => {
                move_to(&mut t, first, Zone::Exile);
                move_to(&mut t, first, Zone::Battlefield).unwrap()
            }
        };
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.advance_to(P0, Step::BeginningOfCombat);
        let now = stack_library(&mut t, P0, &["Opt", "Hill Giant"]);
        witch_hits(&mut t, second);
        let (name, card) = if case == Case::Same {
            ("Divination", before[0])
        } else {
            ("Opt", now[0])
        };
        let from = t.asked().len();
        t.answer_choose_moved(P0, &[e(card)]);
        t.resolve();
        assert_eq!(stack_names(&t), vec![name], "{case:?}");
        // Opt, and Divination only for the Scarlet Witch that exiled it.
        let offered = choice_candidates(&t, from)[0].len();
        assert_eq!(offered, if case == Case::Same { 2 } else { 1 }, "{case:?}");
        t.resolve_all();
        // Left behind for good.
        let zone = if case == Case::Same {
            Zone::Graveyard(P0)
        } else {
            Zone::Exile
        };
        assert_eq!(t.zone(before[0]), zone);
    }
}

#[test]
fn west_coast_expansion_casts_a_hero_as_it_resolves_or_not_at_all() {
    cr!("608.2g", "117.1a", "601.2h");
    release_note!("West Coast Expansion", "279cb4c9");
    const EXPANSION: &str = "West Coast Expansion";
    supported(EXPANSION);
    // X = 5 or 4; Medusa is a Hero, Craw Wurm isn't.
    for (x, cast) in [(5, true), (5, false), (4, true)] {
        let mut t = TestGame::new(2);
        let medusa = t.hand(P0, "Medusa, Inhuman Queen");
        let wurm = t.hand(P0, "Craw Wurm");
        rich(&mut t, P0);
        let card = t.hand(P0, EXPANSION);
        t.cast(P0, card).x(x).go();
        let hand = t.hand_size(P0);
        let names: &[&'static str] = if cast && x == 5 {
            &["Medusa, Inhuman Queen"]
        } else {
            &[]
        };
        let mana = mana_left(&t, P0);
        let seen = picks(&mut t, P0, &[names]);
        t.resolve();
        assert_eq!(stack_names(&t), names, "{x} {cast}");
        assert_eq!(mana_left(&t, P0), mana);
        assert_eq!(t.hand_size(P0), hand + x as usize - names.len());
        let seen = seen.lock().unwrap().seen.clone();
        if x == 5 {
            assert_eq!(seen, vec![vec![e(medusa)]]);
        } else {
            assert!(seen.is_empty());
        }
        assert_eq!(t.zone(wurm), Zone::Hand(P0));
        t.resolve_all();
        // Later it costs what it costs.
        t.g.players[P0.idx()].mana_pool = Default::default();
        if names.is_empty() {
            assert!(cast_methods(&mut t, P0, medusa).is_empty());
        } else {
            assert!(t.on_battlefield(medusa));
        }
    }
}

#[test]
fn glorious_purpose_casts_any_number_as_its_ability_resolves() {
    cr!("608.2g", "117.1a", "603.2");
    release_note!("Glorious Purpose", "094fe22c");
    const PURPOSE: &str = "Glorious Purpose";
    supported(PURPOSE);
    // Four cards: Divination (a sorcery), Craw Wurm, Opt, Forest. In P1's turn: the first two are
    // cast, one of them, or none.
    for cast in [&["Divination", "Craw Wurm"][..], &["Craw Wurm"], &[]] {
        let mut t = TestGame::new(2);
        let purpose = t.battlefield(P0, PURPOSE);
        t.g.add_counters(e(purpose), "plan", 5, None);
        let four = stack_library(&mut t, P0, &["Divination", "Craw Wurm", "Opt", "Forest"]);
        t.advance_to(P1, Step::End);
        assert_eq!(waiting(&t, purpose), 0);
        t.g.add_counters(e(purpose), "plan", 1, None);
        t.g.flush_events();
        t.settle();
        assert_eq!(waiting(&t, purpose), 1);
        let hand = t.hand_size(P0);
        let seen = picks(&mut t, P0, &[cast]);
        t.resolve();
        assert!(!t.on_battlefield(purpose));
        let mut on_stack = stack_names(&t);
        on_stack.sort();
        let mut want = cast.to_vec();
        want.sort();
        assert_eq!(on_stack, want);
        // The land was never a spell to cast.
        let forest = four[3];
        assert!((seen.lock().unwrap().seen.iter()).all(|c| !c.contains(&e(t.g.current(forest)))));
        // The rest is in hand at once: Opt can be cast at its usual time and cost, the others
        // can't be cast in P1's turn.
        assert_eq!(t.hand_size(P0), hand + 4 - cast.len());
        t.resolve_all();
        for c in four {
            let now = t.g.current(c);
            if t.zone(c) == Zone::Hand(P0) {
                let opt = t.g.obj(now).chars.name == "Opt";
                assert_eq!(castable(&mut t, P0, now), opt);
            }
        }
    }
}

// --- Usual times ---------------------------------------------------------------------------------------------------

#[test]
fn dragon_man_is_cast_from_the_graveyard_at_the_usual_time() {
    cr!("302.1", "117.1a", "601.2b", "601.2h");
    release_note!("Dragon Man, Reformed Robot", "13d3ee23");
    const DRAGON_MAN: &str = "Dragon Man, Reformed Robot";
    supported(DRAGON_MAN);
    let mut t = TestGame::new(2);
    let card = t.graveyard(P0, DRAGON_MAN);
    let in_hand = t.hand(P0, "Gray Ogre");
    let check = |t: &mut TestGame, can: bool| {
        assert_eq!(castable(t, P0, card), can);
        // As a creature card in hand.
        assert_eq!(castable(t, P0, in_hand), can);
    };
    check(&mut t, true);
    cast_rich(&mut t, P0, "Shock", &[P1.into()]);
    check(&mut t, false);
    t.resolve_all();
    check(&mut t, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    check(&mut t, false);
    t.advance_to(P0, Step::PostcombatMain);
    check(&mut t, true);
    t.advance_to(P1, Step::PrecombatMain);
    check(&mut t, false);
    // Leyline of Anticipation: "You may cast spells as though they had flash."
    let leyline = t.battlefield(P0, "Leyline of Anticipation");
    check(&mut t, true);
    move_to(&mut t, leyline, Zone::Exile);
    // It costs a discarded card besides its mana cost.
    t.advance_to(P0, Step::PrecombatMain);
    only_mana(&mut t, P0, "WUCC");
    t.answer_choose(P0, &[e(in_hand)]);
    let way = cast_methods(&mut t, P0, card)[0].clone();
    t.cast(P0, card).method(way).go();
    assert_eq!(
        (mana_left(&t, P0), t.zone(in_hand)),
        (0, Zone::Graveyard(P0))
    );
    t.resolve_all();
    assert!(t.on_battlefield(card));
    // With an empty hand it can't be cast.
    let mut t = TestGame::new(2);
    let card = t.graveyard(P0, DRAGON_MAN);
    for c in t.g.players[P0.idx()].hand.clone() {
        move_to(&mut t, c, Zone::Exile);
    }
    assert!(!castable(&mut t, P0, card));
}

#[test]
fn cards_extract_power_exiled_are_played_at_their_usual_times() {
    cr!("117.1a", "305.1", "302.1", "118.9");
    release_note!("Extract Power", "26968d62");
    const EXTRACT: &str = "Extract Power";
    supported(EXTRACT);
    // P1's top card, taken by P0, who has no mana.
    for (name, land, instant) in [
        ("Island", true, false),
        ("Craw Wurm", false, false),
        ("Divination", false, false),
        ("Opt", false, true),
    ] {
        let mut t = TestGame::new(2);
        let card = t.library_top(P1, name);
        let own = t.library_top(P0, "Mountain");
        cast_rich(&mut t, P0, EXTRACT, &[]);
        t.resolve_all();
        t.g.players[P0.idx()].mana_pool = Default::default();
        assert_eq!((t.zone(card), t.zone(own)), (Zone::Exile, Zone::Exile));
        let card = t.g.current(card);
        let can = |t: &mut TestGame| {
            t.g.players[P0.idx()].mana_pool = Default::default();
            if land {
                can_play_land(t, P0, card)
            } else {
                !cast_methods(t, P0, card).is_empty()
            }
        };
        assert!(can(&mut t), "{name}");
        // With something on the stack, in combat, in P1's turn.
        cast_rich(&mut t, P1, "Shock", &[P0.into()]);
        assert_eq!(can(&mut t), instant, "{name}");
        t.resolve_all();
        t.advance_to(P0, Step::BeginningOfCombat);
        assert_eq!(can(&mut t), instant, "{name}");
        t.advance_to(P1, Step::PrecombatMain);
        assert_eq!(can(&mut t), instant, "{name}");
        // It lasts: in P0's next turn it's possible again, but only one land.
        t.advance_to(P0, Step::PrecombatMain);
        assert!(can(&mut t), "{name}");
        if land {
            let own = t.g.current(own);
            assert!(can_play_land(&mut t, P0, own));
            t.play_land(P0, own).unwrap();
            assert!(!can(&mut t));
        } else {
            let free = cast_methods(&mut t, P0, card)[0].clone();
            t.cast(P0, card).method(free).go();
            assert_eq!(mana_left(&t, P0), 0);
            assert_eq!(stack_names(&t), vec![name]);
        }
        // P1, who owns it, never could.
        if !land {
            continue;
        }
        t.set_step(P1, Step::PrecombatMain);
        assert!(!can_play_land(&mut t, P1, card));
    }
}

// --- Discover -------------------------------------------------------------------------------------------------------

/// What P0 could cast the discovered card as since `from`: `None` if P0 wasn't asked which.
fn ways(t: &TestGame, from: usize) -> Option<Vec<String>> {
    t.asked()[from..].iter().find_map(|(p, d)| match d {
        Decision::ChooseOption {
            prompt, options, ..
        } if *p == P0 && prompt.contains("what to cast") => Some(options.clone()),
        Decision::ChooseCastingMethod { options, .. } if *p == P0 => Some(options.clone()),
        _ => None,
    })
}

#[test]
fn a_discovered_card_is_cast_with_any_of_its_characteristics_that_are_small_enough() {
    cr!("701.57a", "712.8b", "712.8c", "709.4b", "709.3", "716.3", "202.3d", "702.102a");
    release_note!("Franklin Richards, Ascendant", "f9c981e9");
    release_note!("Ashaya's Enduring Bond", "31acc1b9");
    release_note!("Ashaya's Enduring Bond", "6c97d20a");
    const FRANKLIN: &str = "Franklin Richards, Ascendant";
    const BOND: &str = "Ashaya's Enduring Bond";
    supported(FRANKLIN);
    supported(BOND);
    const BANNER: &str = "Bruce Banner // The Incredible Hulk";
    const GIANT: &str = "Galvanic Giant";
    const TERGRID: &str = "Tergrid, God of Fright // Tergrid's Lantern";
    const SMASHING: &str = "Shatterskull Smashing // Shatterskull, the Hammer Pass";
    // Each card with the discover values, what may be cast, and what is cast. Bruce Banner has
    // mana value 1, the Hulk 6. Galvanic Giant is {3}{U}, its Adventure Storm Reading {5}{U}{U}.
    // Fire // Ice ({1}{R}, {1}{U}) has mana value 4, Wear // Tear ({1}{R}, {W}, fuse) 3; Research
    // // Development ({G}{U}, {3}{U}{R}) 7. A card is looked at with its front face, or without
    // its Adventure: Tergrid has mana value 5, Tergrid's Lantern 4; Beanstalk Giant 7, Fertile
    // Footsteps 3. Shatterskull is a land. `None`: the card isn't found.
    let cases: &[(&str, i32, Option<&[&str]>)] = &[
        (BANNER, 6, Some(&["Bruce Banner", "The Incredible Hulk"])),
        (BANNER, 5, Some(&["Bruce Banner"])),
        (BANNER, 3, Some(&["Bruce Banner"])),
        (GIANT, 4, Some(&["Galvanic Giant"])),
        (GIANT, 6, Some(&["Galvanic Giant"])),
        (GIANT, 7, Some(&["Galvanic Giant", "Storm Reading"])),
        (GIANT, 3, None),
        ("Fire // Ice", 6, Some(&["Fire", "Ice"])),
        ("Fire // Ice", 4, Some(&["Fire", "Ice"])),
        ("Fire // Ice", 3, None),
        // (Both halves with fuse, but only from the hand.)
        ("Wear // Tear", 3, Some(&["Wear", "Tear"])),
        ("Wear // Tear", 6, Some(&["Wear", "Tear"])),
        (
            TERGRID,
            5,
            Some(&["Tergrid, God of Fright", "Tergrid's Lantern"]),
        ),
        (TERGRID, 4, None),
        ("Beanstalk Giant // Fertile Footsteps", 6, None),
        (SMASHING, 6, Some(&["Shatterskull Smashing"])),
        (SMASHING, 3, Some(&["Shatterskull Smashing"])),
        ("Research // Development", 6, None),
        (
            "Research // Development",
            7,
            Some(&["Research", "Development"]),
        ),
    ];
    for (name, n, want) in cases {
        let faces = want.map_or(1, |w| w.len());
        for pick in 0..faces {
            // Franklin discovers 6 at combat; Ashaya's Enduring Bond the mana spent on it.
            for franklin in [true, false] {
                if franklin && *n != 6 {
                    continue;
                }
                let mut t = TestGame::new(2);
                let target = match want {
                    Some(["Wear", _]) => ["Manalith", "Glorious Anthem"][pick],
                    _ => "Grizzly Bears",
                };
                let target = t.battlefield(P1, target);
                let top = stack_library(&mut t, P0, &[name, "Memnite"]);
                if franklin {
                    let id = t.battlefield(P0, FRANKLIN);
                    cast_rich(&mut t, P0, "Shock", &[P1.into()]);
                    t.resolve_all();
                    t.g.players[P0.idx()].mana_pool = Default::default();
                    t.advance_to(P0, Step::BeginningOfCombat);
                    t.settle();
                    assert_eq!(waiting(&t, id), 1);
                } else {
                    t.battlefield(P0, "Isamaru, Hound of Konda");
                    // {1}{R}{G}, made dearer by Spheres of Resistance.
                    for _ in 3..*n {
                        t.battlefield(P1, "Sphere of Resistance");
                    }
                    let mana = format!("RG{}", "C".repeat(*n as usize - 2));
                    only_mana(&mut t, P0, &mana);
                    let card = t.hand(P0, BOND);
                    t.cast(P0, card).go();
                    assert_eq!(mana_left(&t, P0), 0);
                    for s in t.named_on_battlefield("Sphere of Resistance") {
                        move_to(&mut t, s, Zone::Exile);
                    }
                }
                let case = format!("{name} {n} {pick} {franklin}");
                let from = t.asked().len();
                t.answer_yes(P0, true);
                t.answer(P0, DecisionKind::Option, Answer::Index(pick));
                t.answer_targets(P0, &[e(target)]);
                t.resolve();
                match want {
                    None => {
                        assert_eq!(stack_names(&t), vec!["Memnite"], "{case}");
                        assert_eq!(t.zone(top[0]), Zone::Library(P0), "{case}");
                    }
                    Some(names) => {
                        // One of them, never both.
                        assert_eq!(stack_names(&t), vec![names[pick]], "{case}");
                        let options = ways(&t, from);
                        if names.len() == 1 {
                            assert!(options.is_none(), "{case} {options:?}");
                        } else {
                            let options = options.expect("which one");
                            assert_eq!(options.len(), names.len(), "{case} {options:?}");
                            for (o, n) in options.iter().zip(*names) {
                                assert!(o.contains(n), "{case} {options:?}");
                            }
                        }
                        assert_eq!(t.zone(top[1]), Zone::Library(P0));
                    }
                }
            }
        }
    }
}
