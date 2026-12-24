//! Structure-coverage tests (item `verified-gap-5`, chunk 2): spells that cost less (or
//! more) to cast for what's on the battlefield, for what happened this turn, or for what
//! they target, and additional costs that offer a choice — each alone keeping a round-trip
//! card from being verified. Each case casts the card with exactly the lands its total cost
//! needs, after failing to with one fewer, and has a decoy for every qualifier of the
//! condition.

use super::vg5_common::*;
use super::vg5_keywords_common::target_range;
use super::vg5_static_keywords_c::{cast_at, free};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::reveal::is_revealed;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Tries to have P0 cast `card`, choosing `slots` (the targets of each target slot);
/// whether that was legal.
fn attempt(t: &mut TestGame, card: ObjectId, slots: &[&[Entity]]) -> bool {
    for s in slots {
        t.answer_targets(P0, s);
    }
    let card = t.g.current(card);
    let ok = t.cast(P0, card).try_go().is_ok();
    if !ok {
        t.clear_answers();
        assert_eq!(t.zone(card), Zone::Hand(P0), "still in hand");
    }
    ok
}

/// P0 casts `name` from hand with the lands of `colored` and `generic` Wastes: with one
/// land fewer it can't be cast, with all of them it can, and all are tapped for it. The
/// spell stays on the stack. P0 must have no other untapped lands.
fn costs(
    t: &mut TestGame,
    name: &str,
    colored: &[&str],
    generic: usize,
    slots: &[&[Entity]],
) -> ObjectId {
    assert_eq!(free(t, P0), 0, "no other lands");
    let mut lands = colored.to_vec();
    lands.extend((0..generic).map(|_| "Wastes"));
    let last = lands.pop().expect("a cost");
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, name);
    assert!(
        !attempt(t, c, slots),
        "{name} for less than {colored:?} and {generic}"
    );
    t.battlefield(P0, last);
    assert!(attempt(t, c, slots), "{name} for {colored:?} and {generic}");
    assert_eq!(free(t, P0), 0, "all spent on {name}");
    *t.g.stack.last().expect("on the stack")
}

/// Casts the untargeted `name` for `p`; it stays on the stack.
fn cast_plain(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let c = pay(t, p, name);
    t.cast(p, c).go()
}

/// Moves on to P0's first main phase of P0's next turn.
fn p0_next_main(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
    // Untapped by the untap step: `costs` counts only the lands it adds.
    let ls: Vec<_> =
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.is(CardType::Land))
            .map(|o| o.id)
            .collect();
    for l in ls {
        t.g.tap(l);
    }
}

/// A Cave P0 or P1 controls, already tapped.
fn cave(t: &mut TestGame, p: PlayerId) {
    let c = t.battlefield(p, "Hidden Courtyard");
    t.g.tap(c);
}

#[test]
fn static_cost_reductions_for_each() {
    cr!("601.2f", "118.7a", "604.1", "508.6");
    cases(&[
        // "This spell costs {1} less to cast for each Cave you control and each Cave card
        // in your graveyard."
        ("Gargantuan Leech", |t, n| {
            // Two Caves on the battlefield and four in the graveyard.
            cave(t, P0);
            cave(t, P0);
            for _ in 0..4 {
                t.graveyard(P0, "Hidden Courtyard");
            }
            // Not an opponent's, a Cave in hand, or other lands.
            cave(t, P1);
            t.graveyard(P1, "Hidden Courtyard");
            t.hand(P0, "Hidden Courtyard");
            t.graveyard(P0, "Forest");
            costs(t, n, &["Swamp"], 1, &[]);
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 1);
            // Only the generic mana goes: nine Caves leave {B}.
            for _ in 0..3 {
                cave(t, P0);
            }
            let c = t.hand(P0, n);
            t.lands(P0, "Wastes", 1);
            assert!(!attempt(t, c, &[]), "{{B}} is still needed");
            let w = t.named_on_battlefield("Wastes");
            for l in w {
                t.g.tap(l);
            }
            costs(t, n, &["Swamp"], 0, &[]);
        }),
        // "This spell costs {1} less to cast for each creature you control with power 4 or
        // greater."
        ("Spectral Denial", |t, n| {
            // X = 3; P1 can pay {2} or {3}.
            for mana in [2, 3] {
                *t = TestGame::new(2);
                t.battlefield(P0, "Craw Wurm");
                t.battlefield(P0, "Durkwood Boars");
                t.battlefield(P0, "Hill Giant");
                t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P0, "Heart of Kiran");
                t.battlefield(P1, "Craw Wurm");
                let s = cast_at(t, P1, "Shock", pl(P0));
                t.lands(P1, "Wastes", mana);
                // {3}{U} less {2}: the Hill Giant's power is 3 (the Bears' 2), and Heart of
                // Kiran, a 4/4 Vehicle, isn't a creature.
                t.lands(P0, "Island", 1);
                let c = t.hand(P0, n);
                t.answer(P0, DecisionKind::X, Answer::Number(3));
                assert!(!attempt(t, c, &[&[obj(s)]]), "one mana short");
                t.lands(P0, "Wastes", 1);
                t.answer(P0, DecisionKind::X, Answer::Number(3));
                assert!(attempt(t, c, &[&[obj(s)]]));
                assert_eq!(free(t, P0), 0);
                t.answer_yes(P1, true);
                t.resolve_all();
                assert_eq!(t.life(P0), if mana == 3 { 18 } else { 20 }, "X is 3");
                assert_eq!(free(t, P1), if mana == 3 { 0 } else { 2 });
            }
        }),
        // "This spell costs {1} less to cast for each opponent you're attacking."
        ("Astral Confrontation", |t, n| {
            // (players attacked by two creatures, generic mana): the number of creatures
            // doesn't matter, nor an attack on a planeswalker.
            type Plan = (&'static [PlayerId], bool, usize);
            let plans: [Plan; 4] = [
                (&[], false, 4),
                (&[P1, P1], false, 3),
                (&[P1, P2], false, 2),
                (&[P1], true, 3),
            ];
            for (at, walker, generic) in plans {
                *t = TestGame::new(3);
                let kiora = t.battlefield(P2, "Kiora, Behemoth Beckoner");
                let mut a: Vec<(ObjectId, Entity)> = vec![];
                for p in at {
                    a.push((t.battlefield(P0, "Hill Giant"), pl(*p)));
                }
                if walker {
                    a.push((t.battlefield(P0, "Hill Giant"), obj(kiora)));
                }
                let bears = t.battlefield(P1, "Grizzly Bears");
                if !a.is_empty() {
                    declare(t, &a);
                    t.advance_to(P0, Step::DeclareAttackers);
                }
                costs(t, n, &["Plains"], generic, &[&[obj(bears)]]);
                offers(t, &[obj(bears)], &[obj(kiora), pl(P1)]);
                t.resolve_all();
                assert!(t.in_exile("Grizzly Bears"));
            }
        }),
        // "This spell costs {X} less to cast, where X is the greatest toughness among
        // creatures you control."
        ("Ghalta the Immovable", |t, n| {
            t.battlefield(P1, "Ancient Brontodon");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Giant Spider");
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Consulate Dreadnought");
            // The Spider's and the Wurm's 4, not the Wurm's power 6, a sum or the toughness
            // of a Vehicle that's no creature (7/11).
            costs(t, n, &["Plains"], 4, &[]);
            t.resolve_all();
            let g = t.named_on_battlefield(n)[0];
            assert_eq!(pt(t, g), (0, 7));
            *t = TestGame::new(2);
            t.battlefield(P1, "Ancient Brontodon");
            costs(t, n, &["Plains"], 8, &[]);
            // Toughness 9 takes all the generic mana, not {W}.
            *t = TestGame::new(2);
            t.battlefield(P0, "Ancient Brontodon");
            t.lands(P0, "Wastes", 1);
            let c = t.hand(P0, n);
            assert!(!attempt(t, c, &[]), "{{W}} is still needed");
            let w = t.named_on_battlefield("Wastes")[0];
            t.g.tap(w);
            costs(t, n, &["Plains"], 0, &[]);
        }),
    ]);
}

#[test]
fn static_cost_reductions_for_this_turn() {
    cr!("601.2f", "604.1", "702.185a");
    cases(&[
        // "This spell costs {2} less to cast as long as you've drawn two or more cards
        // this turn."
        ("Gwaihir the Windlord", |t, n| {
            // (cards P0 drew this turn, generic mana).
            for (drawn, generic) in [(1, 4), (2, 2), (3, 2)] {
                *t = TestGame::new(2);
                t.g.draw_cards(P1, 2);
                t.g.draw_cards(P0, drawn);
                costs(t, n, &["Plains", "Island"], generic, &[]);
                t.resolve_all();
                assert_eq!(count_named(t, P0, n), 1);
            }
            // Two cards drawn last turn don't count (one is drawn in the draw step).
            *t = TestGame::new(2);
            t.g.draw_cards(P0, 2);
            p0_next_main(t);
            costs(t, n, &["Plains", "Island"], 4, &[]);
        }),
        // "This spell costs {2} less to cast if a creature card was put into your graveyard
        // from anywhere this turn."
        ("Macabre Reconstruction", |t, n| {
            // An opponent's creature card, a creature token and a noncreature card.
            let theirs = t.battlefield(P1, "Hill Giant");
            kill(t, theirs);
            etb(t, P0, "Attended Knight");
            let token = subtype_ids(t, P0, "Soldier")[0];
            kill(t, token);
            let e = t.battlefield(P0, "Exploration");
            kill(t, e);
            let a = t.graveyard(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let c = t.graveyard(P0, "Wind Drake");
            costs(t, n, &["Swamp"], 3, &[&[obj(a), obj(b)]]);
            let gy1 = t.g.player(P1).graveyard[0];
            let ench = *gy(t, P0)
                .iter()
                .find(|c| t.obj_now(**c).chars.name == "Exploration")
                .unwrap();
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(gy1), obj(ench)]);
            assert_eq!(target_range(t), (0, 2));
            t.resolve_all();
            assert!(t.in_hand(P0, "Hill Giant") && t.in_hand(P0, "Grizzly Bears"));
            assert!(t.in_graveyard(P0, "Wind Drake"), "not a target");
            // From the battlefield, the library or the hand.
            for from in 0..3 {
                *t = TestGame::new(2);
                match from {
                    0 => {
                        let c = t.battlefield(P0, "Hill Giant");
                        kill(t, c);
                    }
                    1 => {
                        t.library_top(P0, "Hill Giant");
                        t.g.mill(P0, 1);
                    }
                    _ => {
                        let c = t.hand(P0, "Hill Giant");
                        t.g.discard(P0, c, None);
                    }
                }
                let c = gy(t, P0)[0];
                costs(t, n, &["Swamp"], 1, &[&[obj(c)]]);
                t.resolve_all();
                assert!(t.in_hand(P0, "Hill Giant"));
            }
            // Two of them make it cost {2} less too, once.
            *t = TestGame::new(2);
            t.library_top(P0, "Hill Giant");
            t.library_top(P0, "Grizzly Bears");
            t.g.mill(P0, 2);
            let c = gy(t, P0);
            costs(t, n, &["Swamp"], 1, &[&[obj(c[0]), obj(c[1])]]);
            // Last turn's doesn't count.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            kill(t, c);
            p0_next_main(t);
            let c = gy(t, P0)[0];
            costs(t, n, &["Swamp"], 3, &[&[obj(c)]]);
        }),
        // "Void — This spell costs {2} less to cast if a nonland permanent left the
        // battlefield this turn or a spell was warped this turn."
        ("Temporal Intervention", |t, n| {
            // A land left the battlefield, and a nonland card another zone.
            let l = t.battlefield(P0, "Forest");
            kill(t, l);
            t.library_top(P0, "Hill Giant");
            t.g.mill(P0, 1);
            let land = t.hand(P1, "Forest");
            let bears = t.hand(P1, "Grizzly Bears");
            let giant = t.hand(P1, "Hill Giant");
            costs(t, n, &["Swamp"], 2, &[&[pl(P1)]]);
            offers(t, &[pl(P1)], &[pl(P0)]);
            t.answer_choose(P0, &[obj(giant)]);
            t.resolve_all();
            let o = t
                .asked()
                .into_iter()
                .rev()
                .find_map(|(p, d)| match d {
                    Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
                    _ => None,
                })
                .expect("P0 chooses");
            assert!(o.contains(&obj(bears)) && !o.contains(&obj(land)));
            assert!(t.in_graveyard(P1, "Hill Giant"));
            assert_eq!(t.hand_size(P1), 2, "only that card");
            // An opponent's nonland permanent left (to the hand).
            *t = TestGame::new(2);
            let e = t.battlefield(P1, "Exploration");
            t.g.move_object(e, Zone::Hand(P1), events::MoveCause::Effect, None);
            let s = costs(t, n, &["Swamp"], 0, &[&[pl(P1)]]);
            ruling!(
                "Temporal Intervention",
                "The mana value of the spell remains unchanged, no matter what the total cost to cast it was"
            );
            assert_eq!(t.g.mana_value_of(s), 3);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Exploration"));
            // It left last turn.
            *t = TestGame::new(2);
            let e = t.battlefield(P1, "Hill Giant");
            kill(t, e);
            p0_next_main(t);
            costs(t, n, &["Swamp"], 2, &[&[pl(P1)]]);
            // A spell cast for its warp cost, or for its mana cost.
            for warp in [true, false] {
                *t = TestGame::new(2);
                let c = t.hand(P0, "Germinating Wurm");
                if warp {
                    t.lands(P0, "Forest", 2);
                    t.cast(P0, c)
                        .method(CastMethod::Keyword(keywords::KeywordKind::Warp))
                        .go();
                } else {
                    t.lands(P0, "Forest", 5);
                    t.cast(P0, c).go();
                }
                t.resolve_all();
                assert_eq!(count_named(t, P0, "Germinating Wurm"), 1);
                let generic = if warp { 0 } else { 2 };
                costs(t, n, &["Swamp"], generic, &[&[pl(P1)]]);
            }
        }),
        // "Raid — This spell costs {1} less to cast if you attacked this turn."
        ("Siren Reaver", |t, n| {
            ruling!(
                "Siren Reaver",
                "That creature doesn't have to still be on the battlefield."
            );
            costs(t, n, &["Island"], 3, &[]);
            t.resolve_all();
            for later in [false, true] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                attack_p1(t, &[c]);
                kill(t, c);
                t.advance_to(P0, Step::PostcombatMain);
                if later {
                    p0_next_main(t);
                }
                costs(t, n, &["Island"], if later { 3 } else { 2 }, &[]);
                t.resolve_all();
                assert_eq!(count_named(t, P0, n), 1);
            }
        }),
        // "This spell costs {2} less to cast if you've cast a noncreature spell this turn."
        ("Traxos, Academy Guardian", |t, n| {
            // Not a creature spell, artifact or not, nor an opponent's noncreature spell.
            cast_plain(t, P0, "Memnite");
            t.resolve_all();
            cast_plain(t, P0, "Savannah Lions");
            t.resolve_all();
            cast_at(t, P1, "Shock", pl(P0));
            t.resolve_all();
            costs(t, n, &["Island"], 3, &[]);
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 1);
            for later in [false, true] {
                *t = TestGame::new(2);
                cast_at(t, P0, "Shock", pl(P1));
                t.resolve_all();
                if later {
                    p0_next_main(t);
                }
                costs(t, n, &["Island"], if later { 3 } else { 1 }, &[]);
            }
        }),
    ]);
}

#[test]
fn static_cost_reductions_for_permanents() {
    cr!("601.2f", "604.1", "105.2", "109.2", "702.114a");
    cases(&[
        // "This spell costs {2} less to cast if an opponent controls a green permanent."
        ("Oakhame Adversary", |t, n| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Hill Giant");
            t.lands(P1, "Forest", 1);
            t.graveyard(P1, "Grizzly Bears");
            costs(t, n, &["Forest"], 3, &[]);
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 1);
            // Any green permanent, any opponent.
            for x in ["Grizzly Bears", "Exploration"] {
                *t = TestGame::new(3);
                t.battlefield(P2, x);
                costs(t, n, &["Forest"], 1, &[]);
            }
        }),
        // "This spell costs {2} less to cast if an opponent controls a multicolored
        // permanent."
        ("Ghostfire Slice", |t, n| {
            let mine = t.battlefield(P0, "Watchwolf");
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            let l = t.battlefield(P1, "Island");
            let s = costs(t, n, &["Mountain"], 2, &[&[pl(P1)]]);
            assert!(t.obj_now(s).chars.colors.iter().next().is_none(), "devoid");
            offers(t, &[pl(P1), pl(P0), obj(mine)], &[obj(l)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 16);
            *t = TestGame::new(3);
            t.battlefield(P2, "Watchwolf");
            costs(t, n, &["Mountain"], 0, &[&[pl(P1)]]);
            t.resolve_all();
            assert_eq!(t.life(P1), 16);
        }),
        // "This spell costs {1} less to cast if you control a legendary creature."
        ("Wrath of the Bloodmane", |t, n| {
            t.battlefield(P0, "Avacyn's Memorial");
            t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            let big = t.battlefield(P1, "Ancient Brontodon");
            costs(t, n, &["Mountain"], 2, &[&[obj(big)]]);
            t.resolve_all();
            assert_eq!(damage(t, big), 4);
            t.battlefield(P0, "Isamaru, Hound of Konda");
            let kiora = t.battlefield(P1, "Kiora, Behemoth Beckoner");
            costs(t, n, &["Mountain"], 1, &[&[obj(kiora)]]);
            offers(t, &[obj(kiora), obj(big), obj(theirs)], &[pl(P1)]);
            t.resolve_all();
            assert_eq!(t.counters(kiora, "loyalty"), 3, "4 damage");
        }),
        // "This spell costs {2} less to cast if you control a Vehicle."
        ("Truck Toss", |t, n| {
            t.battlefield(P0, "Bonesplitter");
            t.battlefield(P1, "Smuggler's Copter");
            let big = t.battlefield(P1, "Ancient Brontodon");
            let l = t.battlefield(P1, "Island");
            costs(t, n, &["Mountain", "Mountain"], 2, &[&[obj(big)]]);
            offers(t, &[obj(big), pl(P0), pl(P1)], &[obj(l)]);
            t.resolve_all();
            assert_eq!(damage(t, big), 4);
            // It needn't be a creature.
            t.battlefield(P0, "Smuggler's Copter");
            costs(t, n, &["Mountain", "Mountain"], 0, &[&[pl(P1)]]);
            t.resolve_all();
            assert_eq!(t.life(P1), 16);
        }),
        // "This spell costs {1} less to cast if you control an artifact creature."
        ("Machine Over Matter", |t, n| {
            t.battlefield(P0, "Bonesplitter");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Ornithopter");
            let e = t.battlefield(P1, "Exploration");
            let l = t.battlefield(P1, "Forest");
            costs(t, n, &["Island"], 1, &[&[obj(e)]]);
            offers(t, &[obj(e)], &[obj(l), pl(P1)]);
            t.resolve_all();
            assert!(t.in_hand(P1, "Exploration"), "its owner's hand");
            t.battlefield(P0, "Ornithopter");
            let b = t.battlefield(P1, "Grizzly Bears");
            costs(t, n, &["Island"], 0, &[&[obj(b)]]);
            t.resolve_all();
            assert!(t.in_hand(P1, "Grizzly Bears"));
        }),
        // "This spell costs {1} less to cast if you control two or more legendary
        // creatures."
        ("Arwen's Gift", |t, n| {
            t.battlefield(P0, "Isamaru, Hound of Konda");
            t.battlefield(P0, "Avacyn's Memorial");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Isamaru, Hound of Konda");
            costs(t, n, &["Island"], 3, &[]);
            t.resolve_all();
            t.battlefield(P0, "General Ferrous Rokiric");
            let c = t.library_top(P0, "Craw Wurm");
            let b = t.library_top(P0, "Grizzly Bears");
            let a = t.library_top(P0, "Hill Giant");
            let hand = t.hand_size(P0);
            costs(t, n, &["Island"], 2, &[]);
            // Scry 2 (the Giant to the bottom), then draw two cards.
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![b], vec![a]));
            t.resolve_all();
            assert_eq!(scries(t), [2, 2], "once for each casting");
            assert_eq!(t.hand_size(P0), hand + 2);
            assert!(is_in(t, b, Zone::Hand(P0)) && is_in(t, c, Zone::Hand(P0)));
            assert_eq!(t.g.player(P0).library[0], t.g.current(a), "on the bottom");
            // Three are "two or more" too, for the same {1}.
            t.battlefield(P0, "Yargle, Glutton of Urborg");
            costs(t, n, &["Island"], 2, &[]);
        }),
    ]);
}

#[test]
fn static_cost_changes_for_targets() {
    cr!("601.2c", "601.2f", "604.1", "118.7a", "514.2");
    cases(&[
        // "This spell costs {1} less to cast if it targets a blocking creature."
        ("Dark Endurance", |t, n| {
            for who in 0..3 {
                *t = TestGame::new(2);
                let attacker = t.battlefield(P1, "Craw Wurm");
                let blocker = t.battlefield(P0, "Hill Giant");
                let idle = t.battlefield(P0, "Hill Giant");
                let ring = t.battlefield(P0, "Bonesplitter");
                t.set_step(P1, Step::PrecombatMain);
                declare(t, &[(attacker, pl(P0))]);
                block(t, P0, &[(blocker, attacker)]);
                t.advance_to(P1, Step::DeclareBlockers);
                let target = [blocker, attacker, idle][who];
                let generic = if who == 0 { 0 } else { 1 };
                let s = costs(t, n, &["Swamp"], generic, &[&[obj(target)]]);
                // With just {B}, only the blocking creature can be paid for.
                if who == 0 {
                    offers(t, &[obj(blocker)], &[obj(attacker), obj(idle), obj(ring)]);
                } else {
                    let creatures = [obj(attacker), obj(blocker), obj(idle)];
                    offers(t, &creatures, &[obj(ring), pl(P0)]);
                }
                if who > 0 {
                    continue;
                }
                ruling!(
                    "Dark Endurance",
                    "The mana value of the spell remains unchanged, no matter what the total cost to cast it was"
                );
                assert_eq!(t.g.mana_value_of(s), 2);
                t.resolve_all();
                assert_eq!(pt(t, blocker), (5, 3));
                assert_eq!(pt(t, idle), (3, 3));
                // 6 damage doesn't destroy it; its 5 destroy the Wurm.
                t.advance_to(P1, Step::PostcombatMain);
                assert!(t.on_battlefield(blocker), "indestructible");
                assert!(!t.on_battlefield(attacker));
                t.advance_to(P0, Step::Upkeep);
                assert_eq!(pt(t, blocker), (3, 3), "until end of turn");
                kill(t, blocker);
                assert!(!t.on_battlefield(blocker));
            }
        }),
        // "This spell costs {2} less to cast if it targets a blue spell."
        ("Mystical Dispute", |t, n| {
            // P1's red spell costs the full {2}{U}; P1 can pay {2}, or {3}.
            for (blue, mana) in [(false, 2), (true, 2), (true, 3)] {
                *t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                t.battlefield(P1, "Merfolk of the Pearl Trident");
                let u = cast_plain(t, P1, "Divination");
                let r = cast_at(t, P1, "Shock", pl(P0));
                t.lands(P1, "Wastes", mana);
                let hand = t.hand_size(P1);
                let target = if blue { u } else { r };
                let generic = if blue { 0 } else { 2 };
                costs(t, n, &["Island"], generic, &[&[obj(target)]]);
                // With just {U}, only the blue spell can be paid for.
                if blue {
                    offers(t, &[obj(u)], &[obj(r)]);
                } else {
                    offers(t, &[obj(u), obj(r)], &[]);
                }
                t.answer_yes(P1, true);
                t.resolve_all();
                let paid = mana == 3;
                assert_eq!(free(t, P1), if paid { 0 } else { mana });
                assert_eq!(t.life(P0), if blue { 18 } else { 20 });
                let drew = if blue && !paid { 0 } else { 2 };
                assert_eq!(t.hand_size(P1), hand + drew);
            }
        }),
        // "This spell costs {2} less to cast if it targets a creature spell."
        ("Out of Air", |t, n| {
            for creature in [false, true] {
                *t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                let c = cast_plain(t, P1, "Hill Giant");
                let s = cast_at(t, P1, "Shock", pl(P0));
                let target = if creature { c } else { s };
                let generic = if creature { 0 } else { 2 };
                costs(t, n, &["Island", "Island"], generic, &[&[obj(target)]]);
                // With just {U}{U}, only the creature spell can be paid for.
                if creature {
                    offers(t, &[obj(c)], &[obj(s)]);
                } else {
                    offers(t, &[obj(c), obj(s)], &[]);
                }
                t.resolve_all();
                assert_eq!(count_named(t, P1, "Hill Giant"), !creature as usize);
                assert_eq!(t.in_graveyard(P1, "Hill Giant"), creature, "countered");
                assert_eq!(t.life(P0), if creature { 18 } else { 20 });
            }
        }),
        // "This spell costs {2} less to cast if it targets a Dinosaur you control."
        ("Savage Stomp", |t, n| {
            // The 3/4 Dinosaur becomes a 4/5 and fights a 0/7.
            let dino = t.battlefield(P0, "Orazca Raptor");
            let giant = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Looming Altisaur");
            let wall = t.battlefield(P1, "Wall of Ice");
            costs(t, n, &["Forest"], 0, &[&[obj(dino)], &[obj(wall)]]);
            let cs = target_choices(t, P0);
            let (first, second) = (&cs[cs.len() - 2], &cs[cs.len() - 1]);
            // (With just {G}, only the Dinosaur can be paid for.)
            assert_eq!(first, &[obj(dino)]);
            assert!(second.contains(&obj(theirs)) && !second.contains(&obj(giant)));
            t.resolve_all();
            assert_eq!(t.counters(dino, "+1/+1"), 1);
            assert_eq!(damage(t, wall), 4, "the counter first, then the fight");
            // P1's Dinosaur (1/7) as the other target doesn't make it cheaper.
            costs(t, n, &["Forest"], 2, &[&[obj(giant)], &[obj(theirs)]]);
            let cs = target_choices(t, P0);
            let first = &cs[cs.len() - 2];
            assert!(first.contains(&obj(giant)) && !first.contains(&obj(wall)));
            t.resolve_all();
            assert_eq!(pt(t, giant), (4, 4));
            assert_eq!((damage(t, giant), damage(t, theirs)), (1, 4));
        }),
        ("Savage Stomp", |t, n| {
            ruling!(
                "Savage Stomp",
                "You can't cast Savage Stomp unless you choose both a creature you control and a creature you don't control as targets."
            );
            let dino = t.battlefield(P0, "Orazca Raptor");
            t.lands(P0, "Forest", 3);
            let c = t.hand(P0, n);
            assert!(!attempt(t, c, &[&[obj(dino)]]), "no creature to fight");
            let wall = t.battlefield(P1, "Wall of Ice");
            assert!(attempt(t, c, &[&[obj(dino)], &[obj(wall)]]));
        }),
        // "This spell costs {1} less to cast if it targets a Mount or Vehicle you control."
        ("Run Over", |t, n| {
            // (P0's creature, its power, generic mana); P1's Mount is always the other
            // target.
            for (name, power, generic) in [
                ("Bridled Bighorn", 3, 0),
                ("Smuggler's Copter", 3, 0),
                ("Durkwood Boars", 4, 1),
            ] {
                *t = TestGame::new(2);
                let mine = t.battlefield(P0, name);
                let other = t.battlefield(P0, "Grizzly Bears");
                let theirs = t.battlefield(P1, "Bridled Bighorn");
                t.g.add_counters(obj(theirs), "+1/+1", 1, None);
                if name == "Smuggler's Copter" {
                    t.answer_choose(P0, &[obj(other)]);
                    t.activate(P0, mine, 0, &[]).expect("crew 1");
                    t.resolve_all();
                    assert!(is_a(t, mine, CardType::Creature));
                }
                costs(t, n, &["Forest"], generic, &[&[obj(mine)], &[obj(theirs)]]);
                let cs = target_choices(t, P0);
                let (first, second) = (&cs[cs.len() - 2], &cs[cs.len() - 1]);
                // (With just {G}, only a Mount or Vehicle can be paid for.)
                assert_eq!(first.contains(&obj(other)), generic > 0);
                assert!(first.contains(&obj(mine)) && !first.contains(&obj(theirs)));
                assert_eq!(second, &[obj(theirs)], "only an opponent's");
                t.resolve_all();
                assert_eq!(damage(t, theirs), power, "damage equal to its power");
                assert_eq!(damage(t, mine), 0, "not a fight");
            }
        }),
        // "This spell costs {1} less to cast if it targets a Spider."
        ("Grow Extra Arms", |t, n| {
            let mine = t.battlefield(P0, "Giant Spider");
            let theirs = t.battlefield(P1, "Giant Spider");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let axe = t.battlefield(P0, "Bonesplitter");
            for (c, generic) in [(mine, 0), (theirs, 0), (bears, 1)] {
                let before = pt(t, c);
                costs(t, n, &["Forest"], generic, &[&[obj(c)]]);
                offers(t, &[obj(mine), obj(theirs)], &[obj(axe)]);
                // (With just {G}, only a Spider can be paid for.)
                assert_eq!(offered(t).contains(&obj(bears)), generic > 0);
                t.resolve_all();
                assert_eq!(pt(t, c), (before.0 + 4, before.1 + 4));
            }
            after_turn(t);
            assert_eq!(pt(t, mine), (2, 4), "until end of turn");
        }),
        // "This spell costs {3} more to cast if it targets a creature."
        ("Vanish into Eternity", |t, n| {
            let axe = t.battlefield(P1, "Bonesplitter");
            let thopter = t.battlefield(P1, "Ornithopter");
            let l = t.battlefield(P1, "Forest");
            costs(t, n, &["Plains"], 2, &[&[obj(axe)]]);
            // (With three mana, no creature can be paid for.)
            offers(t, &[obj(axe)], &[obj(thopter), obj(l), pl(P1)]);
            t.resolve_all();
            assert!(t.in_exile("Bonesplitter") && t.on_battlefield(thopter));
            costs(t, n, &["Plains"], 5, &[&[obj(thopter)]]);
            offers(t, &[obj(thopter)], &[obj(l), pl(P1)]);
            t.resolve_all();
            assert!(t.in_exile("Ornithopter"), "an artifact creature");
        }),
    ]);
}

#[test]
fn static_additional_costs_with_a_choice() {
    cr!("118.8", "601.2b", "601.2f", "601.2h", "701.68a", "701.68b", "701.20a");
    cases(&[
        // "As an additional cost to cast this spell, blight 2 or pay {1}."
        ("Wild Unraveling", |t, n| {
            // Blight 2: just {U}{U}, and the counters go on a creature P0 controls.
            t.set_step(P1, Step::PrecombatMain);
            let s = cast_plain(t, P1, "Divination");
            let hand = t.hand_size(P1);
            let giant = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            t.lands(P0, "Island", 1);
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.answer_choose(P0, &[obj(giant)]);
            assert!(
                !attempt(t, c, &[&[obj(s)]]),
                "{{U}}{{U}} is still to be paid"
            );
            assert_eq!(t.counters(giant, "-1/-1"), 0);
            // (With just {U}{U}, {1} couldn't be paid: there'd be nothing to choose.)
            t.lands(P0, "Island", 1);
            t.lands(P0, "Wastes", 1);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.answer_choose(P0, &[obj(giant)]);
            assert!(attempt(t, c, &[&[obj(s)]]));
            let o = last_offered(t);
            assert!(o.contains(&obj(giant)) && o.contains(&obj(bears)));
            assert!(!o.contains(&obj(theirs)), "a creature you control");
            assert_eq!(t.counters(giant, "-1/-1"), 2, "paid on casting");
            assert_eq!(t.counters(bears, "-1/-1"), 0);
            assert_eq!(t.counters(theirs, "-1/-1"), 0, "only you blight");
            assert_eq!(free(t, P0), 1, "just {{U}}{{U}}");
            t.resolve_all();
            assert_eq!(pt(t, giant), (1, 1));
            assert_eq!(t.hand_size(P1), hand, "countered");
            assert!(t.in_graveyard(P1, "Divination"));
            // Pay {1}: {1}{U}{U}, no counters.
            t.lands(P0, "Island", 2);
            let s = cast_at(t, P1, "Shock", pl(P0));
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            assert!(attempt(t, c, &[&[obj(s)]]));
            assert_eq!(free(t, P0), 0, "{{1}}{{U}}{{U}}");
            assert_eq!(t.counters(bears, "-1/-1"), 0);
            assert_eq!(t.counters(giant, "-1/-1"), 2);
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "countered");
        }),
        ("Wild Unraveling", |t, n| {
            ruling!(
                "Wild Unraveling",
                "If you can't place -1/-1 counters on any creatures you control (probably because you control no creatures), you can't choose to blight."
            );
            t.battlefield(P1, "Hill Giant");
            let s = cast_at(t, P1, "Shock", pl(P0));
            costs(t, n, &["Island", "Island"], 1, &[&[obj(s)]]);
            t.resolve_all();
            assert_eq!(t.life(P0), 20, "countered");
            ruling!(
                "Wild Unraveling",
                "if you blight 2, you can choose to put the counters on a 1/1 creature you control"
            );
            let thopter = t.battlefield(P0, "Memnite");
            let s = cast_at(t, P1, "Shock", pl(P0));
            t.lands(P0, "Island", 2);
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.answer_choose(P0, &[obj(thopter)]);
            assert!(attempt(t, c, &[&[obj(s)]]));
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Memnite"));
            assert_eq!(t.life(P0), 20, "countered");
        }),
        // "As an additional cost to cast this spell, blight 1 or pay {3}."
        ("Bogslither's Embrace", |t, n| {
            // Without a creature to blight: {1}{B} and {3}.
            let a = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Bonesplitter");
            costs(t, n, &["Swamp"], 4, &[&[obj(a)]]);
            offers(t, &[obj(a)], &[obj(ring), pl(P1)]);
            t.resolve_all();
            assert!(t.in_exile("Craw Wurm"));
            // Blight 1.
            let giant = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Trained Armodon");
            t.lands(P0, "Swamp", 1);
            let c = t.hand(P0, n);
            t.answer_choose(P0, &[obj(giant)]);
            assert!(
                !attempt(t, c, &[&[obj(a)]]),
                "{{1}}{{B}} is still to be paid"
            );
            assert_eq!(t.counters(giant, "-1/-1"), 0);
            // ({3} is out of reach, so there's no choice between the costs.)
            t.lands(P0, "Swamp", 1);
            t.answer_choose(P0, &[obj(giant)]);
            assert!(attempt(t, c, &[&[obj(a)]]));
            let o = last_offered(t);
            assert!(o.contains(&obj(bears)) && !o.contains(&obj(a)));
            assert_eq!(free(t, P0), 0);
            assert_eq!(pt(t, giant), (2, 2), "one -1/-1 counter");
            assert_eq!(t.counters(a, "-1/-1"), 0, "only you blight");
            t.resolve_all();
            assert!(t.in_exile("Trained Armodon"));
            // Pay {3} though it could blight.
            let a = t.battlefield(P1, "Durkwood Boars");
            t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            assert!(attempt(t, c, &[&[obj(a)]]));
            assert_eq!(free(t, P0), 0, "{{4}}{{B}}");
            assert_eq!(t.counters(giant, "-1/-1") + t.counters(bears, "-1/-1"), 1);
            t.resolve_all();
            assert!(t.in_exile("Durkwood Boars"));
        }),
        // "As an additional cost to cast this spell, reveal a Goblin card from your hand or
        // pay {3}."
        ("Squeaking Pie Sneak", |t, n| {
            // Neither a non-Goblin card, a Goblin on the battlefield, one in an opponent's
            // hand, nor the Sneak itself: {1}{B} and {3}.
            t.hand(P0, "Grizzly Bears");
            t.battlefield(P0, "Raging Goblin");
            t.hand(P1, "Raging Goblin");
            costs(t, n, &["Swamp"], 4, &[]);
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 1);
            // Revealing one of two Goblin cards.
            *t = TestGame::new(2);
            let bears = t.hand(P0, "Grizzly Bears");
            let g1 = t.hand(P0, "Raging Goblin");
            let g2 = t.hand(P0, "Mogg Fanatic");
            t.lands(P0, "Swamp", 1);
            let c = t.hand(P0, n);
            t.answer_choose(P0, &[obj(g2)]);
            assert!(!attempt(t, c, &[]), "{{1}}{{B}} is still to be paid");
            t.lands(P0, "Swamp", 1);
            t.answer_choose(P0, &[obj(g2)]);
            assert!(attempt(t, c, &[]));
            assert_eq!(free(t, P0), 0);
            let mut o = last_offered(t);
            o.sort();
            assert_eq!(o, [obj(g1), obj(g2)], "only the other Goblin cards");
            assert!(is_revealed(&t.g, g2), "while the spell is on the stack");
            assert!(!is_revealed(&t.g, g1) && !is_revealed(&t.g, bears));
            t.resolve_all();
            assert_eq!(count_named(t, P0, n), 1);
            assert!(is_in(t, g2, Zone::Hand(P0)), "it stays in hand");
            assert!(!is_revealed(&t.g, g2));
            // Pay {3} though it could reveal.
            t.lands(P0, "Swamp", 5);
            let c = t.hand(P0, n);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            assert!(attempt(t, c, &[]));
            assert_eq!(free(t, P0), 0, "{{4}}{{B}}");
            assert!(!is_revealed(&t.g, g1) && !is_revealed(&t.g, g2));
        }),
    ]);
}
