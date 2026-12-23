//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that look at the
//! top cards of a library and put some of them into a hand or onto the battlefield, each
//! alone keeping a round-trip card from being verified. Each case checks the cards offered
//! (with a card just past those looked at), how many may be taken, which cards are revealed,
//! where the rest go and in whose order, the declined choice, and every rider.

use super::vg5_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;
use rand::SeedableRng;

/// Where the cards not taken go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rest {
    /// "on the bottom of your library in any order": P0 orders them.
    BottomAny,
    /// "on the bottom of your library in a random order": nobody orders them.
    BottomRandom,
    /// "on top of your library in any order".
    TopAny,
    /// "into your graveyard".
    Yard,
}

/// Which cards are revealed (CR 701.20a).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shown {
    /// "Look at": none.
    Nothing,
    /// "You may reveal a [quality] card from among them": those taken.
    Taken,
    /// "Reveal the top ...": all of them.
    All,
}

/// "Look at (or reveal) the top `n` cards of your library. Put `take.0` to `take.1` of the
/// cards at the indices `yes` into `to` and the rest into `rest`", with `cards` on top of
/// P0's library (the top card first, more than `n` of them).
pub struct Look<'a> {
    pub n: usize,
    pub cards: &'a [&'a str],
    pub yes: &'a [usize],
    pub take: (u32, u32),
    pub to: Zone,
    pub shown: Shown,
    pub rest: Rest,
}

/// Puts real cards on top of `p`'s library so that `names[0]` is the top card; returns them
/// top first.
pub fn stack(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(p, n)).collect();
    ids.reverse();
    ids
}

/// The top `n` cards of `p`'s library, top first.
pub fn top_n(t: &TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    let l = &t.g.player(p).library;
    l.iter().rev().take(n).copied().collect()
}

/// The bottom `n` cards of `p`'s library, bottom first.
pub fn bottom_n(t: &TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    t.g.player(p).library.iter().take(n).copied().collect()
}

/// `ids` as the objects they are now.
pub fn now(t: &TestGame, ids: &[ObjectId]) -> Vec<ObjectId> {
    ids.iter().map(|c| t.g.current(*c)).collect()
}

pub fn sorted(mut v: Vec<ObjectId>) -> Vec<ObjectId> {
    v.sort();
    v
}

pub fn names(t: &TestGame, ids: &[ObjectId]) -> Vec<String> {
    ids.iter()
        .map(|c| t.obj_now(*c).chars.name.to_string())
        .collect()
}

/// The cards revealed by the events of this turn from `from` on.
pub fn revealed_since(t: &TestGame, from: usize) -> Vec<ObjectId> {
    t.g.turn_events[from..]
        .iter()
        .filter_map(|e| match e {
            Event::Custom { name, obj, .. } if name == mtg_engine::reveal::REVEALED => *obj,
            _ => None,
        })
        .collect()
}

/// The orders of cards put on the top or bottom of a library asked for since the decision
/// `from`: who was asked, and the cards' names. (The order of cards put into a graveyard, or
/// of permanents entering, at the same time is asked too: CR 404.3, 613.7m.)
pub fn orders(t: &TestGame, from: usize) -> Vec<(PlayerId, Vec<String>)> {
    t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::Order { prompt, items } => {
                let library = ["top", "bottom", "library"];
                library.iter().any(|w| prompt.contains(w)).then(|| {
                    let name = |i: &String| i.split(" #").next().unwrap().to_string();
                    (*p, items.iter().map(name).collect())
                })
            }
            _ => None,
        })
        .collect()
}

/// The choices among cards `ids` since the decision `from`: who chose, the cards offered,
/// and the fewest and most that could be taken.
pub fn picks(
    t: &TestGame,
    from: usize,
    ids: &[ObjectId],
) -> Vec<(PlayerId, Vec<Entity>, u32, u32)> {
    t.asked()[from..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } if ids.iter().any(|i| candidates.contains(&obj(*i))) => {
                Some((*p, candidates.clone(), *min, *max))
            }
            _ => None,
        })
        .collect()
}

/// Queues `p`'s order for `n` cards: the reverse of the order they're listed in.
pub fn reverse_order(t: &mut TestGame, p: PlayerId, n: usize) {
    if n > 1 {
        t.answer(
            p,
            DecisionKind::Order,
            Answer::Indices((0..n).rev().collect()),
        );
    }
}

/// Stacks `l.cards` on P0's library, has P0 take the cards at `take` when `cast` casts and
/// resolves the spell, and checks everything `l` says. Returns the cards, top first.
pub fn look_by(
    t: &mut TestGame,
    l: &Look,
    take: &[usize],
    cast: impl Fn(&mut TestGame),
) -> Vec<ObjectId> {
    assert!(l.cards.len() > l.n, "a card past those looked at");
    let ids = stack(t, P0, l.cards);
    let size = t.library_size(P0);
    let hand_before = hand_ids(t, P0);
    let taken: Vec<ObjectId> = take.iter().map(|i| ids[*i]).collect();
    let rest: Vec<ObjectId> = (0..l.n)
        .filter(|i| !take.contains(i))
        .map(|i| ids[i])
        .collect();
    let (asked, events) = (t.asked().len(), t.g.turn_events.len());
    let es: Vec<Entity> = taken.iter().map(|i| obj(*i)).collect();
    t.answer_choose(P0, &es);
    if matches!(l.rest, Rest::BottomAny | Rest::TopAny) {
        reverse_order(t, P0, rest.len());
    }
    if l.rest == Rest::BottomRandom && rest.len() > 1 {
        // In a random order: with other random numbers, in another one.
        let mut seen = std::collections::BTreeSet::new();
        for seed in 0..12 {
            trial(t, |t| {
                t.g.rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed);
                t.answer_choose(P0, &es);
                cast(t);
                let bottom = bottom_n(t, P0, rest.len());
                let place = |c: &ObjectId| bottom.iter().position(|b| *b == t.g.current(*c));
                seen.insert(rest.iter().map(place).collect::<Vec<_>>());
            });
        }
        assert!(seen.len() > 1, "always in the same order");
    }
    cast(t);
    // The choice: P0's, among exactly the cards `yes`.
    let ps = picks(t, asked, &ids);
    assert_eq!(ps.len(), 1, "one choice: {ps:?}");
    let (who, offered, min, max) = ps[0].clone();
    let offered: Vec<ObjectId> = offered.iter().filter_map(|e| e.object()).collect();
    let yes: Vec<ObjectId> = l.yes.iter().map(|i| ids[*i]).collect();
    assert_eq!(who, P0);
    assert_eq!(
        names(t, &sorted(offered)),
        names(t, &sorted(yes)),
        "offered"
    );
    assert_eq!((min, max), l.take, "how many may be taken");
    // The cards taken, and only those.
    for id in &taken {
        assert_eq!(t.zone(*id), l.to, "{} taken", t.obj_now(*id).chars.name);
    }
    if l.to == Zone::Hand(P0) {
        let new: Vec<ObjectId> = hand_ids(t, P0)
            .into_iter()
            .filter(|c| !hand_before.contains(c))
            .collect();
        assert_eq!(sorted(new), sorted(now(t, &taken)), "P0's hand");
    }
    let shown = match l.shown {
        Shown::Nothing => vec![],
        Shown::Taken => taken.clone(),
        Shown::All => ids[..l.n].to_vec(),
    };
    assert_eq!(sorted(revealed_since(t, events)), sorted(shown), "revealed");
    check_rest(t, l.rest, &rest, ids[l.n], asked);
    let gone = taken.len() + if l.rest == Rest::Yard { rest.len() } else { 0 };
    assert_eq!(t.library_size(P0), size - gone, "P0's library");
    ids
}

/// Checks that `rest` (top first) went where `r` says, in the reverse of the order offered
/// when P0 orders them, and that `next` is now below or on top.
fn check_rest(t: &TestGame, r: Rest, rest: &[ObjectId], next: ObjectId, asked: usize) {
    let want = now(t, rest);
    let k = rest.len();
    let os = orders(t, asked);
    if matches!(r, Rest::BottomAny | Rest::TopAny) && k > 1 {
        assert_eq!(os, vec![(P0, names(t, rest))], "P0 orders the rest");
    } else {
        assert_eq!(os, vec![], "nobody orders the rest");
    }
    match r {
        // Listed top first and reversed: the first of them is at the very bottom.
        Rest::BottomAny => assert_eq!(bottom_n(t, P0, k), want, "on the bottom"),
        Rest::BottomRandom => {
            assert_eq!(sorted(bottom_n(t, P0, k)), sorted(want), "on the bottom")
        }
        Rest::TopAny => {
            let mut v = want;
            v.reverse();
            v.push(t.g.current(next));
            assert_eq!(top_n(t, P0, k + 1), v, "on top");
            return;
        }
        Rest::Yard => {
            for id in rest {
                assert_eq!(t.zone(*id), Zone::Graveyard(P0));
            }
        }
    }
    assert_eq!(top_n(t, P0, 1), vec![t.g.current(next)], "not looked at");
}

/// [`look_by`] casting `name` (without targets) from P0's hand.
pub fn look(t: &mut TestGame, name: &str, l: &Look, take: &[usize]) -> Vec<ObjectId> {
    look_by(t, l, take, |t| {
        cast_resolve(t, P0, name, &[]);
    })
}

const HAND: Zone = Zone::Hand(P0);

/// "Put [`take`] of them into your hand and the rest ...", without revealing anything.
fn put<'a>(cards: &'a [&'a str], yes: &'a [usize], take: u32, rest: Rest) -> Look<'a> {
    Look {
        n: cards.len() - 1,
        cards,
        yes,
        take: (take, take),
        to: HAND,
        shown: Shown::Nothing,
        rest,
    }
}

/// "You may reveal a [quality] card from among them and put it into your hand. Put the
/// rest ...": the cards but the last are looked at, those at `yes` have the quality.
fn may<'a>(cards: &'a [&'a str], yes: &'a [usize], rest: Rest) -> Look<'a> {
    Look {
        n: cards.len() - 1,
        cards,
        yes,
        take: (0, 1),
        to: HAND,
        shown: Shown::Taken,
        rest,
    }
}

/// Casts `name` twice, taking the card at `take` and then (in a new game) none.
fn taken_and_declined(t: &mut TestGame, name: &str, l: &Look, take: usize) {
    assert!(l.yes.contains(&take));
    look(t, name, l, &[]);
    *t = TestGame::new(2);
    look(t, name, l, &[take]);
}

#[test]
fn vg5_look_put_into_hand() {
    cr!("701.20e", "401.4", "608.2d");
    cases(&[
        // "~ deals 5 damage to any target. Look at the top five cards of your library. Put
        // one of them into your hand and the rest on the bottom of your library in a random
        // order."
        ("Creative Outburst", |t, n| {
            let w = t.battlefield(P1, "Colossal Dreadmaw");
            let other = t.battlefield(P1, "Colossal Dreadmaw");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let ring = t.battlefield(P1, "Sol Ring");
            let l = put(
                &["Shock", "Forest", "Opt", "Grizzly Bears", "Sol Ring", "Fog"],
                &[0, 1, 2, 3, 4],
                1,
                Rest::BottomRandom,
            );
            look_by(t, &l, &[3], |t| {
                cast_resolve(t, P0, n, &[obj(w)]);
            });
            offers(t, &[obj(w), obj(pw), pl(P0), pl(P1)], &[obj(ring)]);
            assert_eq!((damage(t, w), damage(t, other)), (5, 0));
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
        }),
        // "~ deals 4 damage to any target. Look at the top four cards of your library. Put
        // one of those cards into your hand and the rest on the bottom of your library in
        // any order."
        ("Prophetic Bolt", |t, n| {
            let w = t.battlefield(P1, "Colossal Dreadmaw");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let ring = t.battlefield(P1, "Sol Ring");
            let l = put(
                &["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"],
                &[0, 1, 2, 3],
                1,
                Rest::BottomAny,
            );
            look_by(t, &l, &[1], |t| {
                cast_resolve(t, P0, n, &[pl(P1)]);
            });
            offers(t, &[obj(w), obj(pw), pl(P0), pl(P1)], &[obj(ring)]);
            assert_eq!((t.life(P0), t.life(P1)), (20, 16));
            assert_eq!(damage(t, w), 0);
        }),
        // "Look at the top five cards of your library. Put one of them into your hand and
        // the rest on top of your library in any order."
        ("Diabolic Vision", |t, n| {
            let l = put(
                &["Shock", "Forest", "Opt", "Grizzly Bears", "Sol Ring", "Fog"],
                &[0, 1, 2, 3, 4],
                1,
                Rest::TopAny,
            );
            look(t, n, &l, &[2]);
        }),
        // "Look at the top four cards of your library. Put one of them into your hand and
        // the rest into your graveyard. You gain 3 life."
        ("Commune with Evil", |t, n| {
            let l = put(
                &["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"],
                &[0, 1, 2, 3],
                1,
                Rest::Yard,
            );
            look(t, n, &l, &[3]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
        }),
        // "Look at the top four cards of your library. Put two of them into your hand and
        // the rest into your graveyard. You lose 2 life."
        ("Bitter Revelation", |t, n| {
            let l = put(
                &["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"],
                &[0, 1, 2, 3],
                2,
                Rest::Yard,
            );
            look(t, n, &l, &[1, 3]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
        }),
        // "Look at the top four cards of your library. Put two of them into your hand and
        // the rest on the bottom of your library in any order. You lose 2 life."
        ("Blood Price", |t, n| {
            let l = put(
                &["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"],
                &[0, 1, 2, 3],
                2,
                Rest::BottomAny,
            );
            look(t, n, &l, &[0, 2]);
            assert_eq!((t.life(P0), t.life(P1)), (18, 20));
        }),
        // "Look at the top three cards of your library. Put one of them into your hand and
        // the rest on the bottom of your library in any order. Proliferate."
        ("Experimental Augury", |t, n| {
            cr!("701.34a");
            ruling!(
                "Experimental Augury",
                "You don't have to choose every permanent or player that has a counter"
            );
            let a = with_p1p1(t, P0, "Grizzly Bears", 1);
            let b = with_p1p1(t, P1, "Grizzly Bears", 1);
            let none = t.battlefield(P0, "Hill Giant");
            t.g.add_counters(pl(P1), "poison", 2, None);
            let l = put(
                &["Shock", "Forest", "Opt", "Fog"],
                &[0, 1, 2],
                1,
                Rest::BottomAny,
            );
            look_by(t, &l, &[1], |t| {
                t.answer_choose(P0, &[obj(a), pl(P1)]);
                cast_resolve(t, P0, n, &[]);
            });
            let o = last_offered(t);
            assert_eq!(o.len(), 3, "those with counters: {o:?}");
            assert!(o.contains(&obj(b)) && !o.contains(&obj(none)));
            assert_eq!((pt(t, a), pt(t, b), pt(t, none)), ((4, 4), (3, 3), (3, 3)));
            assert_eq!(t.g.player(P1).counters.get("poison").copied(), Some(3));
        }),
        // "Look at the top three cards of your library. Put one of those cards into your
        // hand and the rest on the bottom of your library in any order. Put each of those
        // cards into your hand instead if there are three or more Lesson cards in your
        // graveyard."
        ("Accumulate Wisdom", |t, n| {
            let cards = ["Shock", "Forest", "Opt", "Fog"];
            // Two Lesson cards in P0's graveyard (this one is on the stack), three in P1's.
            for _ in 0..2 {
                t.graveyard(P0, "Environmental Sciences");
            }
            t.graveyard(P0, "Divination");
            for _ in 0..3 {
                t.graveyard(P1, "Environmental Sciences");
            }
            look(t, n, &put(&cards, &[0, 1, 2], 1, Rest::BottomAny), &[1]);
            // This one was the third.
            t.clear_answers();
            let ids = stack(t, P0, &cards);
            let asked = t.asked().len();
            let before = t.hand_size(P0);
            cast_resolve(t, P0, n, &[]);
            for (_, _, min, _) in picks(t, asked, &ids) {
                assert_eq!(min, 3, "no choice but each of those cards");
            }
            assert_eq!(orders(t, asked).len(), 0);
            assert_eq!(t.hand_size(P0), before + 3);
            assert!(ids[..3].iter().all(|c| t.zone(*c) == HAND));
            assert_eq!(top(t, P0), ids[3]);
        }),
        // "Look at the top X cards of your library, where X is three plus the number of
        // creatures in your party. Put three of those cards into your hand and the rest on
        // the bottom of your library in a random order."
        ("Skyclave Plunder", |t, n| {
            cr!("700.8a", "700.8b");
            ruling!(
                "Skyclave Plunder",
                "if you control a Cleric and a Cleric Wizard, the number of creatures in your party is two"
            );
            t.battlefield(P0, "Soul Warden");
            t.battlefield(P0, "Shieldmage Elder");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Goblin Piker"); // a Warrior
            let cards = ["Shock", "Forest", "Opt", "Fog", "Sol Ring", "Divination"];
            let l = put(&cards, &[0, 1, 2, 3, 4], 3, Rest::BottomRandom);
            look(t, n, &l, &[1, 3, 4]);
            // Nobody in the party: three cards, all of them taken.
            *t = TestGame::new(2);
            let ids = stack(t, P0, &cards);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(sorted(hand_ids(t, P0)), sorted(now(t, &ids[..3])));
            assert_eq!(top(t, P0), ids[3]);
        }),
        // "Domain — Look at the top X cards of your library, where X is the number of basic
        // land types among lands you control. Put up to two of them into your hand and the
        // rest into your graveyard. You lose 2 life."
        ("Shadow Prophecy", |t, n| {
            cr!("305.6");
            ruling!(
                "Shadow Prophecy",
                "Domain abilities count the number of basic land types among lands you control, not how many lands you control"
            );
            for take in [&[0, 3][..], &[2], &[]] {
                *t = TestGame::new(2);
                // Swamp (it pays for this), Mountain, and Forest twice: three types ...
                t.battlefield(P0, "Badlands");
                t.lands(P0, "Forest", 2);
                // ... and Plains; the Island is P1's.
                t.battlefield(P0, "Snow-Covered Plains");
                t.battlefield(P1, "Island");
                let l = Look {
                    take: (0, 2),
                    ..put(
                        &["Shock", "Forest", "Opt", "Grizzly Bears", "Fog"],
                        &[0, 1, 2, 3],
                        2,
                        Rest::Yard,
                    )
                };
                look(t, n, &l, take);
                assert_eq!((t.life(P0), t.life(P1)), (18, 20));
            }
        }),
    ]);
}

#[test]
fn vg5_look_may_reveal() {
    cr!("701.20a", "701.20e", "608.2d");
    cases(&[
        // "Look at the top five cards of your library. You may reveal a creature card from
        // among them and put it into your hand. Put the rest on the bottom of your library
        // in a random order. Create a 1/1 green and white Citizen creature token."
        ("Warm Welcome", |t, n| {
            let cards = [
                "Shock",
                "Grizzly Bears",
                "Forest",
                "Ornithopter",
                "Sol Ring",
                "Hill Giant",
            ];
            let l = may(&cards, &[1, 3], Rest::BottomRandom);
            for take in [&[][..], &[3]] {
                *t = TestGame::new(2);
                look(t, n, &l, take);
                assert_tokens(
                    t,
                    P0,
                    1,
                    "Citizen",
                    Some((1, 1)),
                    &[Color::White, Color::Green],
                    CardType::Creature,
                );
                assert_eq!(all_tokens(t, P1).len(), 0);
            }
        }),
        // "Look at the top five cards of your library. You may reveal a Dinosaur or land
        // card from among them and put it into your hand. Put the rest on the bottom of your
        // library in any order."
        ("Commune with Dinosaurs", |t, n| {
            ruling!(
                "Commune with Dinosaurs",
                "it refers only to a spell or card that has that subtype"
            );
            // Savage Stomp names Dinosaurs but isn't one; Firdoch Core (changeling) is one.
            let cards = [
                "Savage Stomp",
                "Colossal Dreadmaw",
                "Grizzly Bears",
                "Azorius Guildgate",
                "Firdoch Core",
                "Forest",
            ];
            taken_and_declined(t, n, &may(&cards, &[1, 3, 4], Rest::BottomAny), 1);
        }),
        // "Look at the top four cards of your library. You may reveal a Mutant, Ninja,
        // Turtle, or land card from among them and put it into your hand. Put the rest on
        // the bottom of your library in a random order."
        ("Cowabunga!", |t, n| {
            // A Plant Mutant, a Human Ninja, a Human Wizard, a Turtle Rogue.
            let a = [
                "Foe-liage",
                "Moonblade Shinobi",
                "Prodigal Sorcerer",
                "Daring Thunder-Thief",
                "Forest",
            ];
            taken_and_declined(t, n, &may(&a, &[0, 1, 3], Rest::BottomRandom), 3);
            *t = TestGame::new(2);
            let b = [
                "Shock",
                "Azorius Guildgate",
                "Merfolk Looter",
                "Sol Ring",
                "Forest",
            ];
            look(t, n, &may(&b, &[1], Rest::BottomRandom), &[1]);
        }),
        // "Look at the top four cards of your library. You may reveal an enchantment or land
        // card from among them and put it into your hand. Put the rest on the bottom of your
        // library in a random order."
        ("Commune with Spirits", |t, n| {
            let cards = [
                "Holy Strength",
                "Sol Ring",
                "Forest",
                "Grizzly Bears",
                "Glorious Anthem",
            ];
            taken_and_declined(t, n, &may(&cards, &[0, 2], Rest::BottomRandom), 0);
        }),
        // "Look at the top six cards of your library. You may reveal a creature card from
        // among them and put it into your hand. Put the rest on the bottom of your library
        // in a random order. You gain 3 life."
        ("Basic Conjuration", |t, n| {
            let cards = [
                "Shock",
                "Grizzly Bears",
                "Forest",
                "Sol Ring",
                "Glorious Anthem",
                "Hill Giant",
                "Craw Wurm",
            ];
            taken_and_declined(t, n, &may(&cards, &[1, 5], Rest::BottomRandom), 5);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
            // The life is gained with nothing taken too.
            *t = TestGame::new(2);
            look(t, n, &may(&cards, &[1, 5], Rest::BottomRandom), &[]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
        }),
        // "Look at the top three cards of your library. You may reveal a creature card from
        // among them and put it into your hand. Put the rest into your graveyard."
        ("Tapping at the Window", |t, n| {
            let cards = ["Forest", "Grizzly Bears", "Ornithopter", "Hill Giant"];
            taken_and_declined(t, n, &may(&cards, &[1, 2], Rest::Yard), 1);
        }),
        // "Look at the top three cards of your library. You may reveal an artifact,
        // creature, or land card from among them and put it into your hand. Put the rest on
        // the bottom of your library in any order."
        ("Commune with Beavers", |t, n| {
            let a = ["Sol Ring", "Grizzly Bears", "Forest", "Hill Giant"];
            taken_and_declined(t, n, &may(&a, &[0, 1, 2], Rest::BottomAny), 0);
            *t = TestGame::new(2);
            let b = ["Shock", "Forest", "Glorious Anthem", "Hill Giant"];
            look(t, n, &may(&b, &[1], Rest::BottomAny), &[1]);
        }),
        // "Look at the top X cards of your library, where X is the number of lands you
        // control. You may reveal a creature or land card from among them and put it into
        // your hand. Put the rest on the bottom of your library in a random order."
        ("Seismic Sense", |t, n| {
            for take in [&[][..], &[3]] {
                *t = TestGame::new(2);
                // The Forest that pays for it and three more lands; one of P1's.
                t.lands(P0, "Azorius Guildgate", 3);
                t.battlefield(P0, "Sol Ring");
                t.battlefield(P1, "Forest");
                let cards = ["Shock", "Grizzly Bears", "Sol Ring", "Forest", "Hill Giant"];
                look(t, n, &may(&cards, &[1, 3], Rest::BottomRandom), take);
            }
        }),
        // "Choose a creature type. Look at the top six cards of your library. You may reveal
        // any number of cards of the chosen type from among them and put the revealed cards
        // into your hand. Put the rest on the bottom of your library in a random order."
        ("For the Ancestors", |t, n| {
            // Goblins: two creature cards, a sorcery card, and a card of every type.
            let cards = [
                "Raging Goblin",
                "Grizzly Bears",
                "Boggart Birth Rite",
                "Firdoch Core",
                "Forest",
                "Goblin Piker",
                "Mons's Goblin Raiders",
            ];
            let l = Look {
                take: (0, 4),
                ..may(&cards, &[0, 2, 3, 5], Rest::BottomRandom)
            };
            for take in [&[0, 2, 5][..], &[0, 2, 3, 5], &[]] {
                *t = TestGame::new(2);
                look_by(t, &l, take, |t| {
                    let c = pay(t, P0, n);
                    t.cast(P0, c).go();
                    choose_type(t, "Goblin");
                    t.resolve_all();
                });
            }
        }),
    ]);
}

/// Queues P0's choice of the creature type `ty` (its place among the types offered is read
/// off a trial run of the same choice).
fn choose_type(t: &mut TestGame, ty: &str) {
    let mut trial = TestGame::new(2);
    let c = pay(&mut trial, P0, "For the Ancestors");
    trial.cast(P0, c).go();
    trial.resolve_all();
    let i = last_options(&trial)
        .iter()
        .position(|o| o == ty)
        .expect("a creature type");
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

#[test]
fn vg5_look_onto_the_battlefield() {
    cr!("701.20e", "608.2d", "110.2");
    cases(&[
        // "Look at the top five cards of your library. You may put up to two permanent cards
        // with mana value 5 or less from among them onto the battlefield. Put the rest on
        // the bottom of your library in a random order."
        ("Storm the Festival", |t, n| {
            cr!("202.3");
            // Mana values 5, 6, 0 and 2; Shock isn't a permanent card.
            let cards = [
                "Air Elemental",
                "Colossal Dreadmaw",
                "Forest",
                "Shock",
                "Mind Stone",
                "Grizzly Bears",
            ];
            let l = Look {
                take: (0, 2),
                to: Zone::Battlefield,
                shown: Shown::Nothing,
                ..may(&cards, &[0, 2, 4], Rest::BottomRandom)
            };
            for take in [&[0, 2][..], &[4], &[]] {
                *t = TestGame::new(2);
                let ids = look(t, n, &l, take);
                for i in take {
                    assert_eq!(t.obj_now(ids[*i]).controller, P0);
                    assert!(!tapped(t, ids[*i]));
                }
            }
        }),
        // "Look at the top seven cards of your library. Put up to two land cards from among
        // them onto the battlefield tapped. Put the rest on the bottom of your library in a
        // random order."
        ("Cartographer's Survey", |t, n| {
            let cards = [
                "Shock",
                "Forest",
                "Grizzly Bears",
                "Wastes",
                "Sol Ring",
                "Mishra's Factory",
                "Opt",
                "Island",
            ];
            let l = Look {
                take: (0, 2),
                to: Zone::Battlefield,
                shown: Shown::Nothing,
                ..may(&cards, &[1, 3, 5], Rest::BottomRandom)
            };
            for take in [&[1, 5][..], &[3], &[]] {
                *t = TestGame::new(2);
                let ids = look(t, n, &l, take);
                for i in take {
                    assert_eq!(t.obj_now(ids[*i]).controller, P0);
                    assert!(tapped(t, ids[*i]), "tapped");
                }
            }
        }),
        // "Look at the top seven cards of your library. Put up to two planeswalker cards
        // from among them onto the battlefield. Put the rest on the bottom of your library
        // in a random order."
        ("Deploy the Gatewatch", |t, n| {
            let cards = [
                "Shock",
                "Ajani Goldmane",
                "Grizzly Bears",
                "Chandra Nalaar",
                "Sol Ring",
                "Garruk Wildspeaker",
                "Forest",
                "Wrenn and Six",
            ];
            let l = Look {
                take: (0, 2),
                to: Zone::Battlefield,
                shown: Shown::Nothing,
                ..may(&cards, &[1, 3, 5], Rest::BottomRandom)
            };
            let ids = look(t, n, &l, &[1, 5]);
            for (i, loyalty) in [(1, 4), (5, 3)] {
                assert_eq!(t.obj_now(ids[i]).controller, P0);
                assert!(!tapped(t, ids[i]));
                assert_eq!(t.counters(ids[i], "loyalty"), loyalty);
            }
            *t = TestGame::new(2);
            look(t, n, &l, &[]);
        }),
        // "Look at the top four cards of your library. You may put a land card from among
        // them onto the battlefield tapped. If you don't, put a card from among them into
        // your hand. Put the rest on the bottom of your library in a random order."
        ("Planar Genesis", |t, n| {
            let cards = [
                "Shock",
                "Forest",
                "Grizzly Bears",
                "Mishra's Factory",
                "Opt",
            ];
            let l = Look {
                to: Zone::Battlefield,
                shown: Shown::Nothing,
                ..may(&cards, &[1, 3], Rest::BottomRandom)
            };
            let ids = look(t, n, &l, &[3]);
            assert!(tapped(t, ids[3]) && t.obj_now(ids[3]).controller == P0);
            assert_eq!(t.hand_size(P0), 0, "a land was put onto the battlefield");
            // P0 puts no land onto the battlefield, but one into their hand (Forest), or
            // another card.
            for i in [1, 2] {
                *t = TestGame::new(2);
                let ids = stack(t, P0, &cards);
                t.answer_choose(P0, &[]);
                t.answer_choose(P0, &[obj(ids[i])]);
                cast_resolve(t, P0, n, &[]);
                let ps = picks(t, 0, &ids);
                assert_eq!(ps.len(), 2);
                assert_eq!(ps[0], (P0, vec![obj(ids[1]), obj(ids[3])], 0, 1));
                let four: Vec<Entity> = ids[..4].iter().map(|c| obj(*c)).collect();
                assert_eq!(ps[1], (P0, four, 1, 1), "a card");
                assert_eq!(hand_ids(t, P0), now(t, &[ids[i]]));
                let rest: Vec<ObjectId> = (0..4).filter(|j| *j != i).map(|j| ids[j]).collect();
                check_rest(t, Rest::BottomRandom, &rest, ids[4], 0);
                assert_eq!(revealed_since(t, 0), vec![]);
            }
            // No land card among them: one of them goes to P0's hand.
            *t = TestGame::new(2);
            let ids = stack(t, P0, &["Shock", "Fog", "Sol Ring", "Divination", "Forest"]);
            t.answer_choose(P0, &[obj(ids[2])]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(hand_ids(t, P0), now(t, &[ids[2]]));
            check_rest(t, Rest::BottomRandom, &[ids[0], ids[1], ids[3]], ids[4], 0);
        }),
    ]);
}
