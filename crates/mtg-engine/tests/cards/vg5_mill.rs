//! Structure-coverage tests (item `verified-gap-5`): spells and static abilities that mill,
//! surveil or scry — alone, as a rider, on a condition, or as an ability granted to other
//! objects — each alone keeping a round-trip card from being verified. Each case checks who
//! mills and how many cards, what scry and surveil put where, and a decoy for every filter,
//! condition and recipient.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

fn exile(t: &mut TestGame, id: ObjectId) {
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    t.resolve_all();
}

/// P1 casts `name` (paid with the lands `pay` adds) on their own turn; it stays on the
/// stack.
fn p1_casts(t: &mut TestGame, name: &str) -> ObjectId {
    if t.g.turn.active != P1 {
        t.set_step(P1, Step::PrecombatMain);
    }
    let c = pay(t, P1, name);
    t.cast(P1, c).go()
}

/// Whether P1 can target `id` with a Shock now (it's cast at P0 and exiled).
fn p1_may_target(t: &mut TestGame, id: ObjectId) -> bool {
    let c = pay(t, P1, "Shock");
    let s = t.cast(P1, c).target(P0).go();
    exile(t, s);
    let o = target_choices(t, P1).pop().expect("no target choice");
    assert!(o.contains(&pl(P0)));
    o.contains(&obj(id))
}

#[test]
fn mill_countering_a_spell() {
    cr!("701.6a", "608.2c", "115.1");
    cases(&[
        // "Counter target spell. If {B} was spent to cast this spell, that spell's
        // controller mills X cards, where X is the spell's mana value."
        ("Induce Paranoia", |t, n| {
            cr!("701.17a", "202.3e");
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = p1_casts(t, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(s)]); // {U}{U} and two {C}
            offers(t, &[obj(s)], &[obj(b)]);
            assert!(t.in_graveyard(P1, "Hill Giant"), "countered");
            yards(t, &[1, 1]); // no {B} spent: nobody mills
            for (name, x, mv) in [("Hill Giant", None, 4), ("Blaze", Some(2), 3)] {
                *t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                let c = pay(t, P1, name);
                if let Some(x) = x {
                    t.lands(P1, "Wastes", x as usize);
                    t.answer(P1, DecisionKind::X, Answer::Number(x));
                    t.answer_targets(P1, &[pl(P0)]);
                }
                let s = t.cast(P1, c).go();
                t.lands(P0, "Island", 2);
                t.battlefield(P0, "Swamp");
                t.battlefield(P0, "Wastes");
                let c = t.hand(P0, n);
                t.cast(P0, c).target(s).go();
                t.resolve_all();
                assert!(t.in_graveyard(P1, name), "countered");
                yards(t, &[1, 1 + mv]); // its mana value, with the chosen X
                assert_eq!(t.life(P0), 20);
            }
        }),
        // "Counter target spell unless its controller pays {2}. If they do, surveil 2."
        ("Don't Make a Sound", |t, n| {
            cr!("118.12a", "701.25a");
            let b = t.battlefield(P1, "Grizzly Bears");
            let s = p1_casts(t, "Hill Giant");
            let w = t.lands(P1, "Wastes", 2);
            let top = will_surveil(t, &["Shock", "Forest"]);
            t.answer_yes(P1, true);
            cast_resolve(t, P0, n, &[obj(s)]);
            offers(t, &[obj(s)], &[obj(b)]);
            assert_eq!(count_named(t, P1, "Hill Giant"), 1, "paid: not countered");
            assert_eq!(tapped_n(t, &w), 2);
            surveilled(t, &[2], &top);
            // Declined, though it could be paid: countered, no surveil.
            let s = p1_casts(t, "Trained Armodon");
            let w = t.lands(P1, "Wastes", 2);
            t.answer_yes(P1, false);
            cast_resolve(t, P0, n, &[obj(s)]);
            assert_eq!(yes_no_asked(t, P1), 2);
            assert!(t.in_graveyard(P1, "Trained Armodon"));
            assert_eq!((tapped_n(t, &w), surveils(t).len()), (0, 1));
        }),
    ]);
}

#[test]
fn mill_scry_and_surveil_after_group_pumps() {
    cr!("608.2c", "611.2c", "613.4c", "514.2");
    cases(&[
        // "Creatures target opponent controls get -1/-1 until end of turn. Surveil 2."
        ("Neutralize the Guards", |t, n| {
            cr!("701.25a", "115.1", "704.5f");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let imp = t.battlefield(P1, "Bog Imp");
            let other = t.battlefield(P2, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            let top = will_surveil(t, &["Shock", "Forest"]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            assert_eq!(pt(t, a), (2, 2));
            crewed_later(t, copter);
            assert!(!t.on_battlefield(imp), "0 toughness");
            assert_eq!((pt(t, other), pt(t, mine)), ((3, 3), (3, 3)));
            let later = t.battlefield(P1, "Hill Giant");
            assert_eq!(pt(t, later), (3, 3), "one that came later");
            surveilled(t, &[2], &top);
            after_turn(t);
            assert_eq!(pt(t, a), (3, 3));
        }),
        // "Creatures you control get +2/+1 until end of turn. If you control a Rabbit, scry
        // 2."
        ("Rabbit Response", |t, n| {
            cr!("701.22a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Vizzerdrix");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((pt(t, b), pt(t, theirs)), ((4, 3), (6, 6)));
            crewed_later(t, copter);
            assert!(scries(t).is_empty(), "only an opponent controls a Rabbit");
            let r = t.battlefield(P0, "Warren Elder");
            assert_eq!(pt(t, r), (2, 2), "one that came later");
            after_turn(t);
            assert_eq!(pt(t, b), (2, 2));
            let top = will_scry(t, &["Shock", "Forest"]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!((pt(t, b), pt(t, r)), ((4, 3), (4, 3)));
            scried(t, &[2], &top);
        }),
    ]);
}

#[test]
fn mill_opponents() {
    cr!("701.17a", "608.2c", "107.1a");
    cases(&[
        // "Each opponent mills eight cards. If this spell was kicked, instead each opponent
        // mills half their library, rounded up."
        ("Maddening Cacophony", |t, n| {
            cr!("702.33a", "702.33d");
            // Not kicked, though it could be.
            *t = TestGame::new(3);
            let c = pay(t, P0, n);
            let extra = t.lands(P0, "Island", 4);
            t.cast(P0, c).kicked(false).go();
            assert_eq!(tapped_n(t, &extra), 0);
            t.resolve_all();
            yards(t, &[1, 8, 8]);
            *t = TestGame::new(3);
            t.library_top(P1, "Forest");
            let c = pay(t, P0, n);
            let extra = t.lands(P0, "Wastes", 3);
            let u = t.battlefield(P0, "Island");
            t.cast(P0, c).kicked(true).go();
            assert_eq!(tapped_n(t, &extra), 3);
            assert!(tapped(t, u), "{{3}}{{U}} more");
            t.resolve_all();
            yards(t, &[1, 16, 15]); // of 31 and of 30 cards, instead of eight
            assert_eq!(t.library_size(P0), 30);
        }),
        // "Target opponent mills half their library, rounded down."
        ("Jidoor, Aristocratic Capital // Overture", |t, n| {
            cr!("115.1", "716.3");
            *t = TestGame::new(3);
            t.library_top(P2, "Forest");
            let c = cast_adventure(
                t,
                n,
                &["Island", "Island", "Wastes", "Wastes", "Wastes", "Wastes"],
                &[pl(P2)],
            );
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            yards(t, &[0, 0, 15]); // of 31 cards
            assert_eq!(t.library_size(P2), 16);
            assert!(is_in(t, c, Zone::Exile), "on an adventure");
        }),
        // "Join forces — Starting with you, each player may pay any amount of mana. Each
        // player mills X cards, where X is the total amount of mana paid this way."
        ("Shared Trauma", |t, n| {
            cr!("101.4", "608.2e");
            *t = TestGame::new(3);
            let c = pay(t, P0, n);
            let l: Vec<Vec<ObjectId>> = [P0, P1, P2]
                .iter()
                .map(|p| t.lands(*p, "Forest", 4))
                .collect();
            for (p, x) in [(P0, 2), (P1, 3), (P2, 0)] {
                t.answer(p, DecisionKind::X, Answer::Number(x));
            }
            t.cast(P0, c).go();
            t.resolve_all();
            let order: Vec<PlayerId> = t
                .asked()
                .iter()
                .filter(|(_, d)| matches!(d, Decision::ChooseX { .. }))
                .map(|(p, _)| *p)
                .collect();
            assert_eq!(order, vec![P0, P1, P2], "starting with you");
            let paid: Vec<usize> = l.iter().map(|l| tapped_n(t, l)).collect();
            assert_eq!(paid, vec![2, 3, 0]);
            yards(t, &[6, 5, 5]); // five each (and the spell itself)
        }),
        // "Choose a card name, then target player mills a card. If a card with the chosen
        // name was milled this way, you gain life equal to its mana value." (Then "Draw a
        // card.")
        ("Lammastide Weave", |t, n| {
            cr!("201.4", "115.1", "119.3");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.library_top(P1, "Hill Giant");
            t.library_top(P1, "Craw Wurm");
            let c = pay(t, P0, n);
            t.answer(P0, DecisionKind::Name, Answer::Text("Hill Giant".into()));
            t.cast(P0, c).target(P1).go();
            offers(t, &[pl(P0), pl(P1)], &[obj(b)]);
            assert!(
                !t.asked()
                    .iter()
                    .any(|(_, d)| matches!(d, Decision::NameCard { .. })),
                "the name is chosen on resolution"
            );
            t.resolve_all();
            yards(t, &[1, 1]);
            lives(t, &[20, 20]); // another card was milled
            assert_eq!(t.hand_size(P0), 1);
            t.answer(P0, DecisionKind::Name, Answer::Text("Hill Giant".into()));
            cast_resolve(t, P0, n, &[pl(P1)]);
            yards(t, &[2, 2]);
            lives(t, &[24, 20]); // its mana value
            assert_eq!(t.hand_size(P0), 2);
            // The chosen name is only that of a card milled earlier.
            t.answer(P0, DecisionKind::Name, Answer::Text("Hill Giant".into()));
            cast_resolve(t, P0, n, &[pl(P1)]);
            yards(t, &[3, 3]);
            lives(t, &[24, 20]);
        }),
    ]);
}

#[test]
fn mill_then_take_cards_from_among_them() {
    cr!("701.17a", "701.17c", "608.2c", "608.2d");
    cases(&[
        // "Mill four cards, then put an instant or sorcery card from among them into your
        // hand."
        ("Most Decrepit Old Bird // Speak Secrets", |t, n| {
            cr!("716.3d", "716.4");
            ruling!(
                "Most Decrepit Old Bird // Speak Secrets",
                "It can't be put into your hand by the effect of Speak Secrets"
            );
            t.graveyard(P0, "Shock");
            let fifth = t.library_top(P0, "Opt");
            let v = on_top(
                t,
                P0,
                &[
                    "Shock",
                    "Grizzly Bears",
                    "Divination",
                    "Bilbo, Luckwearer // Burglar's Plot",
                ],
            );
            t.answer_choose_moved(P0, &[obj(v[2])]);
            let c = cast_adventure(t, n, &["Island", "Wastes"], &[]);
            chose_from(t, &[v[0], v[2]]);
            assert_eq!(last_bounds(t), (1, 1), "not optional");
            assert!(is_in(t, v[2], Zone::Hand(P0)));
            for i in [0, 1, 3] {
                assert!(is_in(t, v[i], Zone::Graveyard(P0)));
            }
            assert!(is_in(t, fifth, Zone::Library(P0)), "four cards");
            assert!(is_in(t, c, Zone::Exile), "on an adventure");
            assert_eq!(t.hand_size(P0), 1);
            // No instant or sorcery card among them (one is in the graveyard already).
            let v = on_top(t, P0, &["Forest", "Grizzly Bears", "Sol Ring", "Forest"]);
            cast_adventure(t, n, &["Island", "Wastes"], &[]);
            for id in v {
                assert!(is_in(t, id, Zone::Graveyard(P0)));
            }
            assert_eq!(t.hand_size(P0), 1);
        }),
        // "Mill four cards, then put up to two land cards from among them into your hand."
        ("Thranduil, Sindarin Liege // Silvan Rally", |t, n| {
            let old = t.graveyard(P0, "Forest");
            let fifth = t.library_top(P0, "Swamp");
            let v = on_top(
                t,
                P0,
                &["Forest", "Island", "Grizzly Bears", "Azorius Guildgate"],
            );
            t.answer_choose_moved(P0, &[obj(v[1]), obj(v[3])]);
            let c = cast_adventure(t, n, &["Forest", "Island", "Wastes"], &[]);
            chose_from(t, &[v[0], v[1], v[3]]);
            assert_eq!(last_bounds(t), (0, 2));
            assert!(is_in(t, v[1], Zone::Hand(P0)) && is_in(t, v[3], Zone::Hand(P0)));
            assert!(is_in(t, v[0], Zone::Graveyard(P0)) && is_in(t, v[2], Zone::Graveyard(P0)));
            assert!(is_in(t, old, Zone::Graveyard(P0)) && is_in(t, fifth, Zone::Library(P0)));
            assert!(is_in(t, c, Zone::Exile));
            // Up to two: none.
            let v = on_top(t, P0, &["Forest", "Forest", "Shock", "Shock"]);
            t.answer_choose(P0, &[]);
            cast_adventure(t, n, &["Forest", "Island", "Wastes"], &[]);
            chose_from(t, &[v[0], v[1]]);
            assert_eq!(t.hand_size(P0), 2);
        }),
        // "Mill four cards. You may put a permanent card from among them into your hand. You
        // gain 1 life."
        ("Something Worth Saving", |t, n| {
            cr!("119.3", "110.4a");
            t.graveyard(P0, "Forest");
            let fifth = t.library_top(P0, "Forest");
            let v = on_top(t, P0, &["Shock", "Grizzly Bears", "Divination", "Forest"]);
            t.answer_choose_moved(P0, &[obj(v[1])]);
            cast_resolve(t, P0, n, &[]);
            chose_from(t, &[v[1], v[3]]);
            assert_eq!(last_bounds(t), (0, 1));
            assert!(is_in(t, v[1], Zone::Hand(P0)));
            for i in [0, 2, 3] {
                assert!(is_in(t, v[i], Zone::Graveyard(P0)));
            }
            assert!(is_in(t, fifth, Zone::Library(P0)));
            lives(t, &[21, 20]);
            // Every kind of permanent card; declined, the life is gained all the same.
            let v = on_top(
                t,
                P0,
                &[
                    "Sol Ring",
                    "Glorious Anthem",
                    "Garruk Wildspeaker",
                    "Forest",
                ],
            );
            t.answer_choose(P0, &[]);
            cast_resolve(t, P0, n, &[]);
            chose_from(t, &v);
            assert_eq!(t.hand_size(P0), 1);
            lives(t, &[22, 20]);
        }),
        // "Mill six cards, then put all instant and sorcery cards from among them into your
        // hand."
        ("Glamdring, Foe-hammer // Gleam of Death", |t, n| {
            let old = t.graveyard(P0, "Shock");
            let seventh = t.library_top(P0, "Shock");
            let v = on_top(
                t,
                P0,
                &[
                    "Shock",
                    "Grizzly Bears",
                    "Divination",
                    "Forest",
                    "Sol Ring",
                    "Opt",
                ],
            );
            let c = cast_adventure(t, n, &["Island", "Wastes", "Wastes", "Wastes"], &[]);
            for i in [0, 2, 5] {
                assert!(is_in(t, v[i], Zone::Hand(P0)), "an instant or sorcery");
            }
            for i in [1, 3, 4] {
                assert!(is_in(t, v[i], Zone::Graveyard(P0)));
            }
            assert!(is_in(t, old, Zone::Graveyard(P0)) && is_in(t, seventh, Zone::Library(P0)));
            assert_eq!(t.hand_size(P0), 3);
            assert!(is_in(t, c, Zone::Exile));
        }),
    ]);
}

#[test]
fn mill_and_scry_after_a_targeted_effect() {
    cr!("608.2c", "115.1", "701.22a", "514.2");
    cases(&[
        // "Gain control of target creature until end of turn. Untap that creature. It gains
        // haste until end of turn. If you control a Wolf or Werewolf, scry 2."
        ("Pack's Betrayal", |t, n| {
            cr!("613.1b", "701.26b", "702.10b");
            let g = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Wyluli Wolf");
            let r = t.battlefield(P1, "Sol Ring");
            t.g.tap(g);
            cast_resolve(t, P0, n, &[obj(g)]);
            offers(t, &[obj(g)], &[obj(r)]);
            assert_eq!(t.obj_now(g).controller, P0);
            assert!(!tapped(t, g) && kw(t, g, K::Haste));
            assert!(scries(t).is_empty(), "only an opponent controls a Wolf");
            attack_p1(t, &[g]);
            assert_eq!(t.life(P1), 17, "it attacked with haste");
            after_turn(t);
            assert_eq!(t.obj_now(g).controller, P1);
            assert!(!kw(t, g, K::Haste));
            for w in ["Wyluli Wolf", "Greater Werewolf"] {
                *t = TestGame::new(2);
                let g = t.battlefield(P1, "Hill Giant");
                t.battlefield(P0, w);
                let top = will_scry(t, &["Shock", "Forest"]);
                cast_resolve(t, P0, n, &[obj(g)]);
                assert_eq!(t.obj_now(g).controller, P0);
                scried(t, &[2], &top);
            }
            // The stolen creature itself is a Wolf you control by then.
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Wyluli Wolf");
            let top = will_scry(t, &["Shock", "Forest"]);
            cast_resolve(t, P0, n, &[obj(w)]);
            scried(t, &[2], &top);
        }),
        // "Target artifact or creature gains hexproof and indestructible until end of turn.
        // Scry 1."
        ("Loran's Escape", |t, n| {
            cr!("702.11b", "702.12b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            let e = t.battlefield(P0, "Root Cage");
            let f = t.battlefield(P0, "Forest");
            assert!(p1_may_target(t, b));
            let top = will_scry(t, &["Shock"]);
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(t, &[obj(b), obj(r), obj(theirs)], &[obj(e), obj(f), pl(P0)]);
            scried(t, &[1], &top);
            assert!(kw(t, b, K::Hexproof) && kw(t, b, K::Indestructible));
            assert!(!kw(t, r, K::Hexproof) && !kw(t, r, K::Indestructible));
            assert!(!p1_may_target(t, b), "hexproof");
            kill(t, b);
            assert!(t.on_battlefield(b), "indestructible");
            cast_resolve(t, P0, "Lightning Bolt", &[obj(b)]);
            assert_eq!(damage(t, b), 3, "your own spell; lethal damage");
            assert!(t.on_battlefield(b));
            // An artifact.
            let top = will_scry(t, &["Shock"]);
            cast_resolve(t, P0, n, &[obj(r)]);
            scried(t, &[1, 1], &top);
            kill(t, r);
            assert!(t.on_battlefield(r));
            after_turn(t);
            assert!(!kw(t, b, K::Hexproof) && !kw(t, r, K::Hexproof));
            assert!(p1_may_target(t, b));
            kill(t, r);
            kill(t, b);
            assert!(!t.on_battlefield(r) && !t.on_battlefield(b));
        }),
        // "Target creature gains indestructible until end of turn. Scry 1."
        ("Sheltering Light", |t, n| {
            cr!("702.12b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P0, "Sol Ring");
            let top = will_scry(t, &["Shock"]);
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(t, &[obj(b), obj(other), obj(theirs)], &[obj(r), pl(P0)]);
            scried(t, &[1], &top);
            assert!(!kw(t, b, K::Hexproof));
            kill(t, b);
            kill(t, other);
            assert!(t.on_battlefield(b) && !t.on_battlefield(other));
            cast_resolve(t, P0, "Lightning Bolt", &[obj(b)]);
            assert!(t.on_battlefield(b), "lethal damage");
            after_turn(t);
            kill(t, b);
            assert!(!t.on_battlefield(b));
        }),
        // "Target creature gets +1/+3 and gains flying until end of turn. Scry 1."
        ("Hamato Guardian Stance", |t, n| {
            cr!("613.4c", "702.9b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P0, "Sol Ring");
            let top = will_scry(t, &["Shock"]);
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(t, &[obj(b), obj(other), obj(theirs)], &[obj(r), pl(P0)]);
            scried(t, &[1], &top);
            assert_eq!((pt(t, b), pt(t, other)), ((3, 5), (3, 3)));
            assert!(kw(t, b, K::Flying) && !kw(t, other, K::Flying));
            declared(t, &[b, other]);
            assert!(!t.g.can_block(theirs, b), "flying");
            assert!(t.g.can_block(theirs, other));
            after_turn(t);
            assert_eq!(pt(t, b), (2, 2));
            assert!(!kw(t, b, K::Flying));
        }),
        // "Target creature gets +2/+2 until end of turn. If it's an Ally, scry 2."
        ("Stand United", |t, n| {
            cr!("613.4c");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ally = t.battlefield(P0, "Kyoshi Warrior Guard");
            let theirs = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            offers(t, &[obj(b), obj(ally), obj(theirs)], &[obj(r), pl(P0)]);
            assert_eq!((pt(t, b), pt(t, ally)), ((4, 4), (2, 3)));
            assert!(scries(t).is_empty(), "the target isn't an Ally");
            let top = will_scry(t, &["Shock", "Forest"]);
            cast_resolve(t, P0, n, &[obj(ally)]);
            assert_eq!(pt(t, ally), (4, 5));
            scried(t, &[2], &top);
            after_turn(t);
            assert_eq!((pt(t, b), pt(t, ally)), ((2, 2), (2, 3)));
        }),
        // "Target creature gets -3/-3 until end of turn. Target player mills three cards."
        ("Deal Gone Bad", |t, n| {
            cr!("613.4c", "701.17a");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(w), pl(P1)]);
            let ch = target_choices(t, P0);
            assert_eq!(ch.len(), 2, "two targets");
            assert!(ch[0].contains(&obj(w)) && ch[0].contains(&obj(g)));
            assert!(!ch[0].contains(&obj(r)) && !ch[0].contains(&pl(P1)));
            assert!(ch[1].contains(&pl(P0)) && ch[1].contains(&pl(P1)));
            assert!(!ch[1].contains(&obj(w)));
            assert_eq!((pt(t, w), pt(t, g)), ((3, 1), (3, 3)));
            yards(t, &[1, 3]);
            cast_resolve(t, P0, n, &[obj(g), pl(P0)]);
            assert!(!t.on_battlefield(g), "0 toughness");
            yards(t, &[6, 3]); // two spells, the Giant and three cards
            after_turn(t);
            assert_eq!(pt(t, w), (6, 4));
        }),
    ]);
}

#[test]
fn mill_abilities_granted() {
    cr!("604.2", "613.1f", "602.2", "115.1");
    cases(&[
        // "All Slivers have \"{T}: Target player mills a card.\""
        ("Screeching Sliver", |t, n| {
            cr!("701.17a", "602.5a");
            let s = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            let b = t.battlefield(P0, "Grizzly Bears");
            assert!(!has_act(t, b, "mills a card"));
            act(t, P0, s, "mills a card", &[pl(P1)]).unwrap();
            offers(t, &[pl(P0), pl(P1)], &[obj(b)]);
            assert!(tapped(t, s));
            t.resolve_all();
            yards(t, &[0, 1]);
            assert!(act(t, P0, sick, "mills a card", &[pl(P1)]).is_err());
            t.clear_answers();
            act(t, P1, theirs, "mills a card", &[pl(P0)]).unwrap();
            t.resolve_all();
            yards(t, &[1, 1]);
            exile(t, s);
            assert!(!has_act(t, theirs, "mills a card"));
        }),
        // "Soulbond. As long as this creature is paired with another creature, each of those
        // creatures has \"{T}: Target player mills two cards.\""
        ("Stern Mentor", |t, n| {
            cr!("702.95a", "702.95b", "702.95e", "701.17a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[]);
            let m0 = etb(t, P0, n);
            for id in [m0, b, g] {
                assert!(!has_act(t, id, "mills two cards"), "unpaired");
            }
            kill(t, m0);
            t.answer_choose(P0, &[obj(b)]);
            let m = etb(t, P0, n);
            assert!(has_act(t, m, "mills two cards") && !has_act(t, g, "mills two cards"));
            act(t, P0, b, "mills two cards", &[pl(P1)]).unwrap();
            offers(t, &[pl(P0), pl(P1)], &[obj(g)]);
            assert!(tapped(t, b));
            t.resolve_all();
            yards(t, &[1, 2]); // (the first Mentor)
            assert!(
                act(t, P0, m, "mills two cards", &[pl(P1)]).is_err(),
                "it came this turn"
            );
            t.clear_answers();
            main_phase(t, P0);
            act(t, P0, m, "mills two cards", &[pl(P0)]).unwrap();
            t.resolve_all();
            yards(t, &[3, 2]);
            // An opponent takes the Bears: no longer paired.
            p1_steals(t, b);
            t.resolve_all();
            assert!(!has_act(t, m, "mills two cards") && !has_act(t, b, "mills two cards"));
        }),
        // "Soulbond. As long as ~ is paired with another creature, each of those creatures
        // has \"Whenever this creature attacks, each opponent mills cards equal to its
        // toughness.\""
        ("Imperious Mindbreaker", |t, n| {
            cr!("702.95a", "702.95b", "508.3a", "701.17a");
            *t = TestGame::new(3);
            let w = t.battlefield(P0, "Craw Wurm");
            let g = t.battlefield(P0, "Hill Giant");
            t.g.add_counters(obj(w), "+1/+1", 1, None); // 7/5
            t.answer_choose(P0, &[obj(w)]);
            let m = etb(t, P0, n);
            declared(t, &[w, g]);
            yards(t, &[0, 5, 5]); // the Wurm's toughness, not its power; not the Giant's
            main_phase(t, P0);
            declared(t, &[m]);
            yards(t, &[0, 9, 9]); // the Mindbreaker's own toughness
            exile(t, m);
            main_phase(t, P0);
            declared(t, &[w]);
            yards(t, &[0, 9, 9]);
            t.answer_choose(P0, &[]);
            let lone = etb(t, P0, n);
            main_phase(t, P0);
            declared(t, &[lone]);
            yards(t, &[0, 9, 9]); // unpaired
        }),
        // "As long as you've scried or surveilled this turn, this creature can attack as
        // though it didn't have defender."
        ("Surveillance Phantasm", |t, n| {
            cr!("702.3b", "609.4", "701.22a", "701.25a");
            for own in ["scry", "surveil"] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                let wall = t.battlefield(P0, "Wall of Wood");
                cast_resolve(t, P1, "Opt", &[]);
                assert!(!t.g.can_attack(c), "an opponent scried");
                if own == "scry" {
                    cast_resolve(t, P0, "Opt", &[]);
                    assert_eq!(scries(t), vec![1]);
                } else {
                    t.lands(P0, "Island", 4);
                    act(t, P0, c, "surveil", &[]).unwrap();
                    assert!(!t.g.can_attack(c), "not surveilled yet");
                    t.resolve_all();
                    assert_eq!(surveils(t), vec![1]);
                }
                t.g.recompute();
                assert!(t.g.can_attack(c) && !t.g.can_attack(wall), "{own}");
                assert!(kw(t, c, K::Defender), "it still has defender");
                attack_p1(t, &[c]);
                assert_eq!(t.life(P1), 18);
                main_phase(t, P0);
                t.g.recompute();
                assert!(!t.g.can_attack(c), "another turn");
            }
        }),
        // "Creatures you control have vigilance and \"{T}: Surveil 1.\""
        ("Tocasia, Dig Site Mentor", |t, n| {
            cr!("701.25a", "702.20b", "602.5a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            assert!(!kw(t, theirs, K::Vigilance) && !has_act(t, theirs, "surveil"));
            assert!(!has_act(t, r, "surveil"));
            assert!(kw(t, c, K::Vigilance) && has_act(t, c, "{T}: Surveil"));
            assert!(act(t, P0, sick, "surveil", &[]).is_err());
            let top = will_surveil(t, &["Shock"]);
            act(t, P0, b, "surveil", &[]).unwrap();
            assert!(tapped(t, b));
            t.resolve_all();
            surveilled(t, &[1], &top);
            t.g.untap(b);
            attack_p1(t, &[b]);
            assert_eq!(t.life(P1), 18);
            assert!(!tapped(t, b), "vigilance");
            exile(t, c);
            assert!(!kw(t, b, K::Vigilance) && !has_act(t, b, "surveil"));
        }),
        // "Equipped creature gets +0/+3 and has \"{2}, {T}: Target player mills three
        // cards.\""
        ("Screaming Shield", |t, n| {
            cr!("613.4c", "701.17a", "118.3");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let e = on(t, n, b);
            assert_eq!((pt(t, b), pt(t, g)), ((2, 5), (3, 3)));
            assert!(!has_act(t, g, "mills three cards"));
            let mut l = t.lands(P0, "Wastes", 1);
            assert!(act(t, P0, b, "mills three cards", &[pl(P1)]).is_err());
            t.clear_answers();
            l.extend(t.lands(P0, "Wastes", 2));
            act(t, P0, b, "mills three cards", &[pl(P1)]).unwrap();
            offers(t, &[pl(P0), pl(P1)], &[obj(g)]);
            assert!(tapped(t, b));
            assert_eq!(tapped_n(t, &l), 2, "{{2}}");
            t.resolve_all();
            yards(t, &[0, 3]);
            exile(t, e);
            assert_eq!(pt(t, b), (2, 2));
            assert!(!has_act(t, b, "mills three cards"));
        }),
        // "Equipped creature gets +1/+1 and has \"Whenever this creature attacks, surveil
        // 2.\""
        ("Candlestick", |t, n| {
            cr!("613.4c", "508.3a", "701.25a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let e = on(t, n, b);
            assert_eq!((pt(t, b), pt(t, g)), ((3, 3), (3, 3)));
            let top = will_surveil(t, &["Shock", "Forest"]);
            declared(t, &[b, g]);
            surveilled(t, &[2], &top);
            main_phase(t, P0);
            declared(t, &[g]);
            assert_eq!(surveils(t), vec![2], "another creature attacks");
            exile(t, e);
            assert_eq!(pt(t, b), (2, 2));
            assert!(!has_trigger(t, b, "attacks"));
        }),
        // "Equipped creature has \"{1}, {T}: Scry 1.\""
        ("Witches' Eye", |t, n| {
            cr!("701.22a", "118.3");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let e = on(t, n, b);
            assert!(!has_act(t, g, "scry"));
            assert!(act(t, P0, b, "scry", &[]).is_err(), "{{1}}");
            let l = t.lands(P0, "Wastes", 2);
            let top = will_scry(t, &["Shock"]);
            act(t, P0, b, "scry", &[]).unwrap();
            assert!(tapped(t, b));
            assert_eq!(tapped_n(t, &l), 1);
            t.resolve_all();
            scried(t, &[1], &top);
            assert!(act(t, P0, b, "scry", &[]).is_err(), "tapped");
            t.g.untap(b);
            exile(t, e);
            assert!(!has_act(t, b, "scry"));
        }),
    ]);
}
