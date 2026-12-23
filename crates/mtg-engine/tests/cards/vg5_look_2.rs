//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that reveal the
//! top cards of a library and sort them into a hand, the battlefield and the graveyard,
//! that look at the top cards of a library and put them back in any order (an opponent's
//! too), that exile the top cards and let their controller play them, modal spells with such
//! a mode, and Tavern Brawler; each alone keeping a round-trip card from being verified.

use super::vg2c_common::treasure_works;
use super::vg5_common::*;
use super::vg5_look::*;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::facedown::can_look_at;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

const HAND: Zone = Zone::Hand(P0);

/// "Reveal the top ... cards of your library. Put `take.0` to `take.1` of [those at `yes`]
/// into your hand and the rest into your graveyard."
fn reveal<'a>(cards: &'a [&'a str], yes: &'a [usize], take: (u32, u32)) -> Look<'a> {
    Look {
        n: cards.len() - 1,
        cards,
        yes,
        take,
        to: HAND,
        shown: Shown::All,
        rest: Rest::Yard,
    }
}

/// "Look at the top ... cards of your library. Put one of them into your hand and the rest
/// into `rest`."
fn one<'a>(cards: &'a [&'a str], yes: &'a [usize], rest: Rest) -> Look<'a> {
    Look {
        n: cards.len() - 1,
        cards,
        yes,
        take: (1, 1),
        to: HAND,
        shown: Shown::Nothing,
        rest,
    }
}

/// Puts `cards` on top of `owner`'s library, and checks that `cast` has `by` look at all but
/// the last of them (revealing none) and put them back on top in the order `by` chooses (the
/// reverse of the order they were in).
fn put_back(
    t: &mut TestGame,
    by: PlayerId,
    owner: PlayerId,
    cards: &[&str],
    cast: impl FnOnce(&mut TestGame),
) {
    let k = cards.len() - 1;
    let ids = stack(t, owner, cards);
    let size = t.library_size(owner);
    let (asked, events) = (t.asked().len(), t.g.turn_events.len());
    reverse_order(t, by, k);
    cast(t);
    let want: Vec<String> = cards[..k].iter().map(|c| c.to_string()).collect();
    assert_eq!(orders(t, asked), vec![(by, want)], "who orders what");
    let mut v = ids[..k].to_vec();
    v.reverse();
    v.push(ids[k]);
    assert_eq!(top_n(t, owner, k + 1), now(t, &v), "{owner:?}'s library");
    assert_eq!(t.library_size(owner), size);
    assert_eq!(revealed_since(t, events), vec![]);
}

/// How `p` could play the card `id` now, among the actions offered.
fn way(t: &mut TestGame, p: PlayerId, id: ObjectId) -> Option<Action> {
    t.g.turn.priority = Some(p);
    let cur = t.g.current(id);
    t.g.legal_actions(p).into_iter().find(|a| match a {
        Action::PlayLand { card } | Action::Cast { card, .. } => *card == cur,
        _ => false,
    })
}

/// `p` plays the card `id` (with these targets) as it's offered, and it resolves.
fn play(t: &mut TestGame, p: PlayerId, id: ObjectId, targets: &[Entity]) {
    match way(t, p, id).expect("playable") {
        Action::PlayLand { card } => t.play_land(p, card).unwrap(),
        Action::Cast { card, method } => {
            for e in targets {
                t.answer_targets(p, &[*e]);
            }
            t.cast(p, card).method(method).go();
        }
        a => panic!("{a:?}"),
    }
    t.resolve_all();
}

/// Neither offered to `p` nor castable for its mana cost.
fn not_playable(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    let n = t.obj_now(id).chars.name.clone();
    assert_eq!(way(t, p, id), None, "{n} isn't playable by {p:?}");
    let cur = t.g.current(id);
    assert!(t.cast(p, cur).target(pl(P1)).try_go().is_err(), "{n}");
    t.clear_answers();
}

/// P0 moves to its next turn's precombat main phase.
fn my_next_main(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
}

/// P1 casts Shock at P0, with `n` more lands to pay for something.
fn p1_shock(t: &mut TestGame, n: usize) -> ObjectId {
    let c = pay(t, P1, "Shock");
    let s = t.cast(P1, c).target(P0).go();
    t.lands(P1, "Wastes", n);
    s
}

/// "Counter target spell unless its controller pays {`n`}": P1's Shock, with P1 paying,
/// declining, and unable to pay. `mode` is the counterspell's mode.
fn unless_pays(t: &mut TestGame, name: &str, mode: usize, n: usize) {
    for (lands, pays, life) in [(n, true, 18), (n, false, 20), (n - 1, true, 20)] {
        *t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let s = p1_shock(t, lands);
        t.answer_yes(P1, pays);
        cast_modes(t, name, &[mode], &[obj(s)]);
        offers(t, &[obj(s)], &[obj(bears)]);
        assert_eq!(t.life(P0), life, "{lands} lands, pays: {pays}");
        let left = untapped(t, P1, "Wastes");
        assert_eq!(left, if life == 18 { 0 } else { lands });
        assert!(t.in_graveyard(P1, "Shock"));
        t.clear_answers();
    }
}

#[test]
fn vg5_reveal_some_to_hand_rest_to_graveyard() {
    cr!("701.20a", "608.2d");
    cases(&[
        // "Reveal the top five cards of your library. Put up to two instant and/or sorcery
        // cards from among them into your hand and the rest into your graveyard."
        ("Pieces of the Puzzle", |t, n| {
            let cards = [
                "Shock",
                "Grizzly Bears",
                "Divination",
                "Forest",
                "Opt",
                "Fog",
            ];
            for take in [&[0, 2][..], &[4], &[]] {
                *t = TestGame::new(2);
                look(t, n, &reveal(&cards, &[0, 2, 4], (0, 2)), take);
            }
        }),
        // "Reveal the top five cards of your library. You may put a creature or enchantment
        // card from among them into your hand. Put the rest into your graveyard."
        ("Commune with the Gods", |t, n| {
            let cards = [
                "Shock",
                "Grizzly Bears",
                "Glorious Anthem",
                "Forest",
                "Sol Ring",
                "Hill Giant",
            ];
            for take in [&[1][..], &[2], &[]] {
                *t = TestGame::new(2);
                look(t, n, &reveal(&cards, &[1, 2], (0, 1)), take);
            }
        }),
        // "Reveal the top four cards of your library. You may put a permanent card from
        // among them into your hand. Put the rest into your graveyard. Create a 0/1
        // colorless Eldrazi Spawn creature token with 'Sacrifice this token: Add {C}.'"
        ("Malevolent Rumble", |t, n| {
            let a = ["Shock", "Grizzly Bears", "Forest", "Sol Ring", "Hill Giant"];
            let b = [
                "Divination",
                "Glorious Anthem",
                "Ajani Goldmane",
                "Invasion of Segovia",
                "Forest",
            ];
            for (cards, yes, take) in [
                (&a, &[1, 2, 3][..], &[2][..]),
                (&a, &[1, 2, 3], &[]),
                (&b, &[1, 2, 3], &[2]),
            ] {
                *t = TestGame::new(2);
                look(t, n, &reveal(cards, yes, (0, 1)), take);
                let ts = assert_tokens(t, P0, 1, "Spawn", Some((0, 1)), &[], CardType::Creature);
                assert!(t.obj_now(ts[0]).chars.has_subtype("Eldrazi"));
                sac_for_c(t, ts[0]);
            }
        }),
        // "Reveal the top six cards of your library. Put up to three enchantment cards from
        // among them into your hand and the rest of the revealed cards into your graveyard."
        ("Kruphix's Insight", |t, n| {
            let cards = [
                "Glorious Anthem",
                "Holy Strength",
                "Sol Ring",
                "Nyxborn Courser",
                "Propaganda",
                "Forest",
                "Exploration",
            ];
            for take in [&[0, 1, 3][..], &[4], &[]] {
                *t = TestGame::new(2);
                look(t, n, &reveal(&cards, &[0, 1, 3, 4], (0, 3)), take);
            }
        }),
        // "Reveal the top six cards of your library. You may put any number of snow
        // permanent cards from among them into your hand. Put the rest into your graveyard."
        ("Glacial Revelation", |t, n| {
            cr!("205.4g");
            // Frost Bite is a snow instant card.
            let cards = [
                "Snow-Covered Forest",
                "Frost Bite",
                "Boreal Druid",
                "Forest",
                "Icebind Pillar",
                "Grizzly Bears",
                "Snow-Covered Island",
            ];
            for take in [&[0, 2, 4][..], &[2], &[]] {
                *t = TestGame::new(2);
                look(t, n, &reveal(&cards, &[0, 2, 4], (0, 3)), take);
            }
        }),
        // "Reveal the top X cards of your library. Put all creature cards revealed this way
        // into your hand and the rest on the bottom of your library in any order."
        ("Enshrined Memories", |t, n| {
            cr!("107.3a", "401.4");
            let cards = [
                "Shock",
                "Grizzly Bears",
                "Forest",
                "Ornithopter",
                "Sol Ring",
                "Hill Giant",
            ];
            let ids = stack(t, P0, &cards);
            reverse_order(t, P0, 3);
            cast_x(t, n, 5, &[]);
            for (_, _, min, _) in picks(t, 0, &ids) {
                assert_eq!(min, 2, "no choice but all of them");
            }
            let got = now(t, &[ids[1], ids[3]]);
            assert_eq!(sorted(hand_ids(t, P0)), sorted(got));
            assert_eq!(sorted(revealed_since(t, 0)), sorted(ids[..5].to_vec()));
            let rest = [ids[0], ids[2], ids[4]];
            let named = names(t, &rest);
            assert_eq!(orders(t, 0), vec![(P0, named)]);
            // Listed top first and reversed: the Shock is at the very bottom.
            assert_eq!(bottom_n(t, P0, 3), now(t, &rest));
            assert_eq!(top(t, P0), ids[5]);
        }),
        // "Teamwork 5 / Reveal the top eight cards of your library. You may put a creature
        // card from among them onto the battlefield. If this spell was cast using teamwork,
        // put any number of creature cards from among them onto the battlefield instead. Put
        // the rest into your graveyard."
        ("Earth's Mightiest Heroes", |t, n| {
            cr!("702.194a", "702.194b");
            let cards = [
                "Shock",
                "Grizzly Bears",
                "Forest",
                "Hill Giant",
                "Sol Ring",
                "Ornithopter",
                "Glorious Anthem",
                "Opt",
                "Craw Wurm",
            ];
            for (team, max, take) in [
                (false, 1, &[3][..]),
                (false, 1, &[]),
                (true, 3, &[1, 3, 5]),
                (true, 3, &[1, 5]),
            ] {
                *t = TestGame::new(2);
                let w = t.battlefield(P0, "Colossal Dreadmaw");
                let l = Look {
                    to: Zone::Battlefield,
                    ..reveal(&cards, &[1, 3, 5], (0, max))
                };
                let ids = look_by(t, &l, take, |t| {
                    // (The creature tapped for teamwork is chosen before the cards.)
                    t.clear_answers();
                    let c = pay(t, P0, n);
                    t.cast(P0, c).kicked(team).go();
                    t.clear_answers();
                    let lib = top_n(t, P0, 8);
                    let es: Vec<Entity> = take.iter().map(|i| obj(lib[*i])).collect();
                    t.answer_choose(P0, &es);
                    t.resolve_all();
                });
                assert_eq!(tapped(t, w), team, "power 6 for teamwork 5");
                for i in take {
                    assert_eq!(t.obj_now(ids[*i]).controller, P0);
                    assert!(!tapped(t, ids[*i]));
                }
            }
        }),
    ]);
}

#[test]
fn reviving_vapors_counts_the_card_put_into_your_hand() {
    cr!("701.20a", "608.2c", "202.3e");
    cases(&[
        // "Reveal the top three cards of your library and put one of them into your hand.
        // You gain life equal to that card's mana value. Put all other cards revealed this
        // way into your graveyard."
        ("Reviving Vapors", |t, n| {
            ruling!(
                "Reviving Vapors",
                "library has {X} in its mana cost, X is considered to be 0."
            );
            // Fireball costs {X}{R}.
            let cards = ["Craw Wurm", "Fireball", "Forest", "Hill Giant"];
            for (take, life) in [(0, 26), (1, 21), (2, 20)] {
                *t = TestGame::new(2);
                look(t, n, &reveal(&cards, &[0, 1, 2], (1, 1)), &[take]);
                assert_eq!((t.life(P0), t.life(P1)), (life, 20));
            }
        }),
    ]);
}

#[test]
fn vg5_look_and_put_back() {
    cr!("701.20e", "401.4");
    cases(&[
        // "Look at the top five cards of your library, then put them back in any order."
        ("Index", |t, n| {
            let five = ["Shock", "Forest", "Opt", "Grizzly Bears", "Sol Ring", "Fog"];
            put_back(t, P0, P0, &five, |t| {
                cast_resolve(t, P0, n, &[]);
            });
        }),
        // "Counter target spell. Look at the top four cards of your library, then put them
        // back in any order."
        ("Discombobulate", |t, n| {
            cr!("701.6a");
            let bears = t.battlefield(P1, "Grizzly Bears");
            let s = p1_shock(t, 0);
            let four = ["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"];
            put_back(t, P0, P0, &four, |t| {
                cast_resolve(t, P0, n, &[obj(s)]);
            });
            offers(t, &[obj(s)], &[obj(bears)]);
            assert_eq!(t.life(P0), 20, "countered");
            assert!(t.in_graveyard(P1, "Shock"));
        }),
        // "Look at the top three cards of target opponent's library, then put them back in
        // any order. That player looks at the top three cards of your library, then puts
        // them back in any order."
        ("Tahngarth's Glare", |t, n| {
            *t = TestGame::new(3);
            let theirs = stack(t, P1, &["Shock", "Forest", "Opt", "Fog"]);
            let mine = stack(t, P0, &["Sol Ring", "Island", "Divination", "Fog"]);
            reverse_order(t, P0, 3);
            // P1 puts the third card on top, then the first, then the second.
            t.answer(P1, DecisionKind::Order, Answer::Indices(vec![2, 0, 1]));
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            let three = |v: [&str; 3]| v.map(String::from).to_vec();
            assert_eq!(
                orders(t, 0),
                vec![
                    (P0, three(["Shock", "Forest", "Opt"])),
                    (P1, three(["Sol Ring", "Island", "Divination"])),
                ]
            );
            let a = [theirs[2], theirs[1], theirs[0], theirs[3]];
            let b = [mine[2], mine[0], mine[1], mine[3]];
            assert_eq!(top_n(t, P1, 4), a);
            assert_eq!(top_n(t, P0, 4), b);
            assert_eq!(revealed_since(t, 0), vec![]);
        }),
        // "Choose one — / • Look at the top five cards of target opponent's library, then
        // put them back in any order. / • Look at the top five cards of your library, then
        // put them back in any order. / Entwine {U}"
        ("Second Sight", |t, n| {
            cr!("700.2a", "702.42a");
            let five = ["Shock", "Forest", "Opt", "Grizzly Bears", "Sol Ring", "Fog"];
            *t = TestGame::new(3);
            put_back(t, P0, P1, &five, |t| {
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(false).modes(&[0]).target(P1).go();
                t.resolve_all();
            });
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            *t = TestGame::new(2);
            put_back(t, P0, P0, &five, |t| {
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(false).modes(&[1]).go();
                t.resolve_all();
            });
            // Entwined: both, for {U} more.
            *t = TestGame::new(2);
            let theirs = stack(t, P1, &["Shock", "Forest", "Fog"]);
            let mine = stack(t, P0, &["Sol Ring", "Island", "Fog"]);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Island");
            for _ in 0..2 {
                t.answer(
                    P0,
                    DecisionKind::Order,
                    Answer::Indices(vec![1, 0, 2, 3, 4]),
                );
            }
            t.cast(P0, c).kicked(true).target(P1).go();
            assert_eq!(untapped(t, P0, "Island"), 0, "{{2}}{{U}} and {{U}}");
            t.resolve_all();
            assert_eq!(top_n(t, P1, 3), [theirs[1], theirs[0], theirs[2]]);
            assert_eq!(top_n(t, P0, 3), [mine[1], mine[0], mine[2]]);
        }),
        // "Look at the top five cards of target opponent's library. Put one of those cards
        // into that player's graveyard and the rest on top of their library in any order."
        ("Cruel Fate", |t, n| {
            *t = TestGame::new(3);
            let five = ["Shock", "Forest", "Opt", "Grizzly Bears", "Sol Ring", "Fog"];
            let ids = stack(t, P1, &five);
            t.answer_choose(P0, &[obj(ids[2])]);
            reverse_order(t, P0, 4);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            let ps = picks(t, 0, &ids);
            let all: Vec<Entity> = ids[..5].iter().map(|c| obj(*c)).collect();
            assert_eq!(ps, vec![(P0, all, 1, 1)], "P0 chooses one of the five");
            assert_eq!(gy(t, P1), now(t, &[ids[2]]));
            assert_eq!(revealed_since(t, 0), vec![]);
            assert_eq!(t.library_size(P1), 35);
            // The spell's controller follows its instructions: P0 orders the rest.
            let rest = [ids[0], ids[1], ids[3], ids[4]];
            assert_eq!(orders(t, 0), vec![(P0, names(t, &rest))]);
            let v = [ids[4], ids[3], ids[1], ids[0], ids[5]];
            assert_eq!(top_n(t, P1, 5), v, "reversed, above the sixth card");
        }),
        // "Look at the top card of target player's library. You may put that card into their
        // graveyard."
        ("Eye Spy", |t, n| {
            for (who, yes) in [(P1, true), (P1, false), (P0, true)] {
                *t = TestGame::new(2);
                let ids = stack(t, who, &["Shock", "Forest"]);
                let bears = t.battlefield(P1, "Grizzly Bears");
                t.answer_yes(P0, yes);
                let c = cast_resolve(t, P0, n, &[pl(who)]);
                offers(t, &[pl(P0), pl(P1)], &[obj(bears)]);
                let z = if yes {
                    Zone::Graveyard(who)
                } else {
                    Zone::Library(who)
                };
                assert_eq!(t.zone(ids[0]), z);
                assert_eq!(top(t, who), ids[usize::from(yes)]);
                let asked = t.asked();
                let ys = asked
                    .iter()
                    .filter(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }));
                assert_eq!(ys.count(), 1, "P0 may");
                assert_eq!(revealed_since(t, 0), vec![]);
                assert_eq!(t.zone(c), Zone::Graveyard(P0));
            }
        }),
    ]);
}

#[test]
fn vg5_look_modes() {
    cr!("700.2a", "701.20e", "608.2c");
    cases(&[
        // "Choose one — / • Counter target spell unless its controller pays {3}. / • Look at
        // the top four cards of your library. Put one of them into your hand and the rest on
        // the bottom of your library in any order."
        ("Supreme Will", |t, n| {
            cr!("118.12a");
            unless_pays(t, n, 0, 3);
            *t = TestGame::new(2);
            let four = ["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"];
            look_by(t, &one(&four, &[0, 1, 2, 3], Rest::BottomAny), &[1], |t| {
                cast_modes(t, n, &[1], &[]);
            });
        }),
        // "Choose one — / • Look at the top four cards of your library. Put one of them into
        // your hand and the rest into your graveyard. / • Counter target spell unless its
        // controller pays {4}."
        ("Confounding Riddle", |t, n| {
            cr!("118.12a");
            let four = ["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"];
            look_by(t, &one(&four, &[0, 1, 2, 3], Rest::Yard), &[2], |t| {
                cast_modes(t, n, &[0], &[]);
            });
            unless_pays(t, n, 1, 4);
        }),
        // "Choose one — / • Look at the top five cards of your library. Put one of those
        // cards into your hand and the rest into your graveyard. / • Each opponent loses 3
        // life and you gain 3 life. / • ~ deals 5 damage to target creature or planeswalker."
        ("Maestros Charm", |t, n| {
            let five = ["Shock", "Forest", "Opt", "Grizzly Bears", "Sol Ring", "Fog"];
            let l = one(&five, &[0, 1, 2, 3, 4], Rest::Yard);
            look_by(t, &l, &[4], |t| cast_modes(t, n, &[0], &[]));
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            *t = TestGame::new(3);
            let w = t.battlefield(P1, "Colossal Dreadmaw");
            cast_modes(t, n, &[1], &[]);
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (23, 17, 17));
            assert_eq!(damage(t, w), 0);
            let pw = t.battlefield(P1, "Chandra Nalaar");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[2], &[obj(w)]);
            offers(t, &[obj(w), obj(pw)], &[obj(ring), pl(P1), pl(P0)]);
            assert_eq!(damage(t, w), 5);
            cast_modes(t, n, &[2], &[obj(pw)]);
            assert_eq!(t.counters(pw, "loyalty"), 1);
            assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (23, 17, 17));
        }),
        // "Choose one — / • Form a Party — Look at the top five cards of your library. You
        // may reveal any number of creature cards from among them and put them into your
        // hand. Put the rest on the bottom of your library in a random order. / • Start a
        // Brawl — Creatures you control get +2/+2 until end of turn."
        ("You Meet in a Tavern", |t, n| {
            let cards = [
                "Grizzly Bears",
                "Shock",
                "Hill Giant",
                "Ornithopter",
                "Forest",
                "Craw Wurm",
            ];
            let l = Look {
                take: (0, 3),
                shown: Shown::Taken,
                ..one(&cards, &[0, 2, 3], Rest::BottomRandom)
            };
            for take in [&[0, 2, 3][..], &[2], &[]] {
                *t = TestGame::new(2);
                look_by(t, &l, take, |t| cast_modes(t, n, &[0], &[]));
            }
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[1], &[]);
            crewed_later(t, copter);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (5, 5)));
            assert_eq!((pt(t, theirs), pt(t, late)), ((2, 2), (2, 2)));
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (3, 3)));
        }),
        // "Choose one — / • Target creature gains flying until end of turn. / • Target
        // creature becomes the creature type of your choice until end of turn. / • Look at
        // the top four cards of your library, then put them back in any order."
        ("Trickery Charm", |t, n| {
            let four = ["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"];
            put_back(t, P0, P0, &four, |t| cast_modes(t, n, &[2], &[]));
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(a)]);
            offers(t, &[obj(a), obj(b)], &[obj(ring), pl(P1)]);
            works(t, a, &[KeywordKind::Flying]);
            assert!(!kw(t, b, KeywordKind::Flying));
            // A trial finds the type's place among those offered.
            let place = {
                let mut trial = TestGame::new(2);
                let x = trial.battlefield(P0, "Grizzly Bears");
                cast_modes(&mut trial, n, &[1], &[obj(x)]);
                let i = last_options(&trial).iter().position(|o| o == "Goblin");
                i.expect("a creature type")
            };
            t.answer(P0, DecisionKind::Option, Answer::Index(place));
            cast_modes(t, n, &[1], &[obj(b)]);
            offers(t, &[obj(a), obj(b)], &[obj(ring), pl(P1)]);
            t.g.recompute();
            let types = |t: &TestGame, id: ObjectId| {
                let c = &t.obj_now(id).chars;
                (c.has_subtype("Goblin"), c.has_subtype("Bear"))
            };
            assert_eq!(types(t, b), (true, false), "it's only a Goblin");
            assert_eq!(types(t, a), (false, true));
            after_turn(t);
            assert_eq!(types(t, b), (false, true), "until end of turn");
            assert!(!kw(t, a, KeywordKind::Flying), "until end of turn");
        }),
        // "Choose one — / • Exile the top two cards of your library. You may play those
        // cards until your next end step. / • One or two target creatures each get +2/+0
        // until end of turn."
        ("Opera Love Song", |t, n| {
            cr!("611.2a", "406.3");
            ruling!(
                "Opera Love Song",
                "you may play it only during your main phase while the stack is empty"
            );
            // Cast on P0's turn: until that turn's end step.
            let ids = stack(t, P0, &["Forest", "Shock", "Opt"]);
            cast_modes(t, n, &[0], &[]);
            for id in &ids[..2] {
                assert_eq!(t.zone(*id), Zone::Exile);
                assert!(!t.obj_now(*id).face_down);
            }
            assert_eq!(top(t, P0), ids[2]);
            t.battlefield(P0, "Mountain");
            t.battlefield(P1, "Mountain");
            not_playable(t, P1, ids[1]);
            play(t, P0, ids[0], &[]);
            assert!(t.on_battlefield(ids[0]));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(way(t, P0, ids[1]).is_some());
            t.advance_to(P0, Step::End);
            not_playable(t, P0, ids[1]);
            // Cast on P1's turn: through P0's next turn until its end step.
            *t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            let ids = stack(t, P0, &["Forest", "Shock", "Opt"]);
            cast_modes(t, n, &[0], &[]);
            t.battlefield(P0, "Mountain");
            assert_eq!(way(t, P0, ids[0]), None, "a land on P1's turn");
            t.advance_to(P1, Step::End);
            assert!(way(t, P0, ids[1]).is_some(), "not P0's end step");
            t.advance_to(P0, Step::PrecombatMain);
            play(t, P0, ids[1], &[pl(P1)]);
            assert_eq!(t.life(P1), 18);
            play(t, P0, ids[0], &[]);
            assert!(t.on_battlefield(ids[0]));
            // The other mode.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let card = pay(t, P0, n);
            t.cast(P0, card).modes(&[1]).targets(&[obj(a), obj(b)]).go();
            t.resolve_all();
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(ring), pl(P0)]);
            let bounds = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                Decision::ChooseTargets { min, max, .. } => Some((min, max)),
                _ => None,
            });
            assert_eq!(bounds, Some((1, 2)), "one or two");
            assert_eq!((pt(t, a), pt(t, b), pt(t, c)), ((4, 2), (5, 3), (3, 3)));
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (3, 3)));
        }),
    ]);
}

#[test]
fn vg5_exile_the_top_and_play() {
    cr!("611.2a", "406.3");
    cases(&[
        // "Teamwork 2 / Exile the top two cards of your library. Until the end of your next
        // turn, you may play those cards. If this spell was cast using teamwork, create a
        // Treasure token."
        ("Crossover Collaboration", |t, n| {
            cr!("702.194a", "702.194b", "111.10a");
            for team in [true, false] {
                *t = TestGame::new(2);
                let bears = t.battlefield(P0, "Grizzly Bears");
                let others = [
                    t.battlefield(P0, "Smuggler's Copter"),
                    t.battlefield(P1, "Hill Giant"),
                ];
                let ids = stack(t, P0, &["Shock", "Forest", "Opt"]);
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(team).go();
                if team {
                    assert_eq!(last_offered(t), [obj(bears)], "creatures P0 controls");
                }
                t.resolve_all();
                assert_eq!(tapped(t, bears), team);
                assert!(others.iter().all(|x| !tapped(t, *x)));
                assert_eq!(tokens(t, P0, "Treasure").len(), usize::from(team));
                assert_eq!(all_tokens(t, P0).len(), usize::from(team));
                for id in &ids[..2] {
                    assert_eq!(t.zone(*id), Zone::Exile);
                    assert!(!t.obj_now(*id).face_down);
                }
                assert_eq!(top(t, P0), ids[2]);
                t.battlefield(P0, "Mountain");
                t.battlefield(P1, "Mountain");
                not_playable(t, P1, ids[0]);
                assert!(way(t, P0, ids[0]).is_some(), "this turn");
                my_next_main(t);
                if team {
                    play(t, P0, ids[0], &[pl(P1)]);
                    assert_eq!(t.life(P1), 18);
                    play(t, P0, ids[1], &[]);
                    assert!(t.on_battlefield(ids[1]));
                    let treasure = tokens(t, P0, "Treasure")[0];
                    treasure_works(t, P0, treasure);
                } else {
                    t.advance_to(P0, Step::End);
                    assert!(way(t, P0, ids[0]).is_some(), "the end of P0's next turn");
                    t.advance_to(P1, Step::Upkeep);
                    not_playable(t, P0, ids[0]);
                }
            }
        }),
        // "~ deals 6 damage to target creature. / Delirium — If there are four or more card
        // types among cards in your graveyard, exile the top card of your library. You may
        // play it until the end of your next turn."
        ("Impossible Inferno", |t, n| {
            ruling!(
                "Impossible Inferno",
                "you may play it only during your main phase while the stack is empty."
            );
            // An artifact creature card and a land card: three types. P1's enchantment card
            // doesn't count, and the spell isn't in the graveyard yet.
            for delirium in [false, true] {
                *t = TestGame::new(2);
                let w = t.battlefield(P1, "Elder Gargaroth");
                t.g.add_counters(obj(w), "+1/+1", 1, None);
                let mine = t.battlefield(P0, "Elder Gargaroth");
                let pw = t.battlefield(P1, "Ajani Goldmane");
                t.graveyard(P0, "Ornithopter");
                t.graveyard(P0, "Forest");
                t.graveyard(P1, "Glorious Anthem");
                if delirium {
                    t.graveyard(P0, "Divination");
                }
                let ids = stack(t, P0, &["Forest", "Opt"]);
                cast_resolve(t, P0, n, &[obj(w)]);
                offers(t, &[obj(w), obj(mine)], &[obj(pw), pl(P1)]);
                assert_eq!((damage(t, w), damage(t, mine)), (6, 0));
                if !delirium {
                    assert_eq!(top(t, P0), ids[0]);
                    assert_eq!(t.g.exile.len(), 0);
                    continue;
                }
                assert_eq!(t.zone(ids[0]), Zone::Exile);
                assert_eq!(top(t, P0), ids[1]);
                t.advance_to(P1, Step::PrecombatMain);
                assert_eq!(way(t, P0, ids[0]), None, "a land, on P1's turn");
                t.advance_to(P0, Step::Upkeep);
                assert_eq!(way(t, P0, ids[0]), None, "not a main phase");
                t.advance_to(P0, Step::PostcombatMain);
                assert!(way(t, P0, ids[0]).is_some(), "until the end of that turn");
                my_next_main(t);
                assert_eq!(way(t, P0, ids[0]), None, "that turn has ended");
            }
        }),
        // "Look at the top card of each player's library, then exile those cards face down.
        // You may play them without paying their mana costs for as long as they remain
        // exiled."
        ("Extract Power", |t, n| {
            cr!("118.9");
            *t = TestGame::new(3);
            let mine = stack(t, P0, &["Forest", "Opt"]);
            let wurm = stack(t, P1, &["Craw Wurm", "Opt"]);
            let shock = stack(t, P2, &["Shock", "Opt"]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(revealed_since(t, 0), vec![]);
            for (p, c) in [(P0, &mine), (P1, &wurm), (P2, &shock)] {
                assert_eq!(t.zone(c[0]), Zone::Exile);
                assert!(t.obj_now(c[0]).face_down, "face down");
                assert_eq!(top(t, p), c[1]);
                let cur = t.g.current(c[0]);
                let see = [P0, P1, P2].map(|q| can_look_at(&t.g, q, cur));
                assert_eq!(see, [true, false, false], "only P0 looked");
            }
            assert_eq!(untapped(t, P0, "Wastes") + untapped(t, P0, "Island"), 0);
            t.lands(P2, "Mountain", 1);
            assert_eq!(way(t, P2, shock[0]), None, "its owner may not play it");
            play(t, P0, wurm[0], &[]);
            assert!(t.on_battlefield(wurm[0]), "for no mana");
            let w = t.obj_now(wurm[0]);
            assert_eq!((w.controller, w.owner, w.face_down), (P0, P1, false));
            play(t, P0, mine[0], &[]);
            assert!(t.on_battlefield(mine[0]), "a land played");
            // Two turns of P0's later (with its lands tapped).
            my_next_main(t);
            my_next_main(t);
            for l in t.g.battlefield.clone() {
                t.g.objects[l.0 as usize].tapped = true;
            }
            t.g.recompute();
            play(t, P0, shock[0], &[pl(P2)]);
            assert_eq!(t.life(P2), 18);
            assert_eq!(t.zone(shock[0]), Zone::Graveyard(P2));
        }),
    ]);
}

#[test]
fn vg5_static_commander_creatures_exile_the_top() {
    cr!("611.3a", "604.1", "202.3", "613.4c");
    cases(&[
        // "Commander creatures you own have 'At the beginning of your upkeep, exile the top
        // card of your library. This creature gets +X/+0 until end of turn, where X is that
        // card's mana value. You may play that card this turn.'"
        ("Tavern Brawler", |t, n| {
            ruling!(
                "Tavern Brawler",
                "you own more than one commander creature, each of them will have that ability"
            );
            let commander = |t: &mut TestGame, p: PlayerId, name: &str| {
                let id = t.battlefield(p, name);
                t.g.objects[id.0 as usize].is_commander = true;
                t.g.dirty = true;
                t.g.recompute();
                id
            };
            let brawler = t.battlefield(P0, n);
            t.g.objects[brawler.0 as usize].is_commander = true;
            let a = commander(t, P0, "Isamaru, Hound of Konda");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = commander(t, P1, "Grizzly Bears");
            let has = |t: &mut TestGame, id: ObjectId| {
                t.g.recompute();
                let v = &t.obj_now(id).chars.abilities;
                v.iter().any(|x| x.text.contains("exile the top card"))
            };
            // The Background itself isn't a creature.
            assert!(has(t, a) && !has(t, b) && !has(t, theirs));
            let k = t.obj_now(brawler).chars.abilities.len();
            let second = commander(t, P0, "Craw Wurm");
            assert!(has(t, second), "each commander creature");
            assert_eq!(t.obj_now(brawler).chars.abilities.len(), k);
            // P1 gains control of it: P0 still owns it.
            t.g.objects[second.0 as usize].base_controller = P1;
            t.g.dirty = true;
            t.g.recompute();
            assert_eq!(t.obj_now(second).controller, P1);
            assert!(has(t, second), "a commander creature P0 owns");
            t.g.move_object(
                second,
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            let ids = stack(t, P0, &["Hill Giant", "Opt", "Forest"]);
            let p1_top = top(t, P1);
            t.advance_to(P1, Step::Upkeep);
            t.settle();
            assert_eq!(t.stack_len(), 0, "your upkeep");
            assert_eq!(top(t, P1), p1_top);
            assert_eq!(t.zone(ids[0]), Zone::Library(P0));
            p0_upkeep(t);
            assert_eq!(t.zone(ids[0]), Zone::Exile);
            assert_eq!(top(t, P0), ids[1]);
            assert_eq!((pt(t, a), pt(t, b)), ((6, 2), (2, 2)), "mana value 4");
            t.advance_to(P0, Step::PrecombatMain);
            t.lands(P0, "Mountain", 4);
            play(t, P0, ids[0], &[]);
            assert!(t.on_battlefield(ids[0]));
            assert_eq!(untapped(t, P0, "Mountain"), 0, "paid for");
            after_turn(t);
            assert_eq!(pt(t, a), (2, 2), "until end of turn");
            // The next one (the Opt was drawn), not played that turn, isn't playable later.
            assert_eq!(t.zone(ids[1]), Zone::Hand(P0));
            p0_upkeep(t);
            assert_eq!(t.zone(ids[2]), Zone::Exile);
            assert_eq!(pt(t, a), (2, 2), "a land's mana value is 0");
            t.advance_to(P0, Step::PrecombatMain);
            assert!(way(t, P0, ids[2]).is_some());
            // Without the Brawler, nothing more is exiled.
            kill(t, brawler);
            assert!(!has(t, a));
            my_next_main(t);
            assert_eq!(way(t, P0, ids[2]), None, "only that turn");
            assert_eq!(t.g.exile.len(), 2, "that and the exiled Wurm");
        }),
    ]);
}
