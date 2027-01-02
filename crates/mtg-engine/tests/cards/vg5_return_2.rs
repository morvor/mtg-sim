//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that return or
//! put onto the battlefield whole groups ("return all ...", "each player returns all ...",
//! "return any number of ..."), each alone keeping a round-trip card from being verified.
//! Each case has a member and a near miss for every word of the group's description, on
//! both sides and with owners and controllers that differ, and checks every rider.

use super::vg5_common::*;
use super::vg5_return::*;
use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The "choose entities" decisions asked of `p`: candidates, least and most to choose.
pub fn choices_of(t: &TestGame, p: PlayerId) -> Vec<(Vec<Entity>, u32, u32)> {
    t.offered()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } if q == p => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// Asserts that `p`'s last choice offered exactly the objects `want`, from `min` to `max`.
pub fn chose_among(t: &TestGame, p: PlayerId, want: &[ObjectId], (min, max): (u32, u32)) {
    let (c, lo, hi) = choices_of(t, p).pop().expect("no choice was asked");
    same(&c, &ents(want), "the choices");
    assert_eq!((lo, hi), (min, max), "how many");
}

/// The least and most that the last announcement of X allowed.
pub fn x_bounds(t: &TestGame) -> (i64, i64) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseX { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("X wasn't announced")
}

#[test]
fn return_everything_to_hands() {
    cr!("608.2c", "400.3", "400.7");
    cases(&[
        // "Return all creatures on the battlefield and all creature cards in graveyards to
        // their owners' hands."
        ("Soulquake", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = lent(t, P0, "Hill Giant", P1);
            let c = t.battlefield(P1, "Ornithopter");
            let ga = t.graveyard(P0, "Craw Wurm");
            let gb = t.graveyard(P1, "Grizzly Bears");
            let stay = [
                t.battlefield(P1, "Sol Ring"),
                t.battlefield(P0, "Glorious Anthem"),
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P1, "Shock"),
                t.exile(P0, "Grizzly Bears"),
            ];
            play(t, n, &[]);
            assert!(asked_targets(t).is_empty(), "no targets");
            went(t, &[a, b, ga], Zone::Hand(P0));
            went(t, &[c, gb], Zone::Hand(P1));
            unmoved(t, &stay);
            assert!(t.in_graveyard(P0, n));
        }),
        // "Return all noncreature, nonland permanents to their owners' hands."
        ("Filter Out", |t, n| {
            let a = lent(t, P0, "Sol Ring", P1);
            let b = t.battlefield(P0, "Glorious Anthem");
            let c = t.battlefield(P1, "Ajani Goldmane");
            let d = lent(t, P1, "Sol Ring", P0);
            let stay = [
                t.battlefield(P1, "Ornithopter"),
                t.battlefield(P0, "Nyxborn Seaguard"),
                t.battlefield(P1, "Forest"),
                t.battlefield(P1, "Dryad Arbor"),
                t.graveyard(P1, "Sol Ring"),
            ];
            play(t, n, &[]);
            went(t, &[a, b], Zone::Hand(P0));
            went(t, &[c, d], Zone::Hand(P1));
            unmoved(t, &stay);
        }),
        // "Return all nonland permanents target player controls to their owner's hand."
        ("River's Rebuke", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = lent(t, P0, "Sol Ring", P1);
            let e = lent(t, P2, "Glorious Anthem", P1);
            let stay = [
                t.battlefield(P1, "Forest"),
                t.battlefield(P1, "Dryad Arbor"),
                lent(t, P1, "Grizzly Bears", P0),
                t.battlefield(P2, "Sol Ring"),
            ];
            play(t, n, &[&[pl(P1)]]);
            legal_from_end(t, 0, &[pl(P0), pl(P1), pl(P2)], (1, 1));
            went(t, &[a], Zone::Hand(P1));
            went(t, &[b], Zone::Hand(P0));
            went(t, &[e], Zone::Hand(P2));
            unmoved(t, &stay);
        }),
        // "Return all permanents of the color of your choice to their owners' hands."
        ("Wash Out", |t, n| {
            cr!("105.2", "105.4");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = lent(t, P0, "Watchwolf", P1);
            let arbor = t.battlefield(P1, "Dryad Arbor");
            let aura = t.battlefield(P0, "Wild Growth");
            let land = t.battlefield(P1, "Forest");
            assert!(t.g.attach(aura, obj(land)));
            let red = t.battlefield(P1, "Hill Giant");
            let stay = [land, red, t.battlefield(P0, "Sol Ring")];
            // White, blue, black, red, green.
            t.answer(
                P0,
                DecisionKind::Option,
                mtg_engine::decision::Answer::Index(4),
            );
            play(t, n, &[]);
            assert!(asked_targets(t).is_empty(), "no targets");
            assert_eq!(
                last_options(t)
                    .iter()
                    .map(|o| o.to_lowercase())
                    .collect::<Vec<_>>(),
                ["white", "blue", "black", "red", "green"]
            );
            went(t, &[a, arbor], Zone::Hand(P1));
            went(t, &[b, aura], Zone::Hand(P0));
            unmoved(t, &stay);
        }),
        // "Return all Islands to their owners' hands. Each player sacrifices a Plains or a
        // white permanent of their choice for each white permanent they control."
        ("Omen of Fire", |t, n| {
            cr!("701.21a", "101.4");
            *t = TestGame::new(3);
            let i1 = lent(t, P1, "Island", P0);
            let dual = t.battlefield(P0, "Tundra");
            let i2 = t.battlefield(P1, "Island");
            // P0: two white permanents, one Plains.
            let plains = t.battlefield(P0, "Savannah");
            let hawk = t.battlefield(P0, "Suntail Hawk");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let bear = t.battlefield(P0, "Grizzly Bears");
            // P1: one white permanent, two Plains.
            let wolf = t.battlefield(P1, "Watchwolf");
            let p1 = [t.battlefield(P1, "Plains"), t.battlefield(P1, "Plains")];
            // P2: a Plains, but no white permanent.
            let p2 = [t.battlefield(P2, "Plains"), t.battlefield(P2, "Hill Giant")];
            t.answer_choose(P0, &ents(&[plains, hawk]));
            t.answer_choose(P1, &ents(&p1[..1]));
            play(t, n, &[]);
            went(t, &[i1, i2], Zone::Hand(P1));
            went(t, &[dual], Zone::Hand(P0));
            chose_among(t, P0, &[plains, hawk, anthem], (2, 2));
            chose_among(t, P1, &[wolf, p1[0], p1[1]], (1, 1));
            assert!(choices_of(t, P2).is_empty());
            went(t, &[plains, hawk], Zone::Graveyard(P0));
            went(t, &p1[..1], Zone::Graveyard(P1));
            unmoved(t, &[anthem, bear, wolf, p1[1], p2[0], p2[1]]);
        }),
    ]);
}

#[test]
fn return_every_card_from_graveyards() {
    cr!("608.2c", "400.7", "110.2a");
    cases(&[
        // "Return all instant and sorcery cards from your graveyard to your hand. You have
        // no maximum hand size for the rest of the game. / Exile Wisdom of Ages."
        ("Wisdom of Ages", |t, n| {
            cr!("402.2", "514.1");
            let i = t.graveyard(P0, "Shock");
            let s = t.graveyard(P0, "Divination");
            let c = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Shock");
            for p in [P0, P1] {
                for _ in 0..9 {
                    t.hand(p, "Craw Wurm");
                }
            }
            let spell = play(t, n, &[]);
            went(t, &[i, s], Zone::Hand(P0));
            unmoved(t, &[c, theirs]);
            assert_eq!(t.zone(spell), Zone::Exile);
            assert_eq!(t.hand_size(P0), 11);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.hand_size(P0), 11, "nothing is discarded");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(t.hand_size(P1), 7, "P1 discards as usual");
            // For the rest of the game: P0's next turn, too.
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.hand_size(P0), 12);
        }),
        // "Return all nonland permanent cards from your graveyard to the battlefield."
        ("Return to the Light Realms", |t, n| {
            cr!("110.4a", "303.4f", "303.4g");
            let host = t.battlefield(P1, "Hill Giant");
            let c = t.graveyard(P0, "Grizzly Bears");
            let e = t.graveyard(P0, "Glorious Anthem");
            let pw = t.graveyard(P0, "Ajani Goldmane");
            let aura = t.graveyard(P0, "Holy Strength");
            let siege = t.graveyard(P0, "Invasion of Segovia");
            // No artifact to enchant: it stays in the graveyard.
            let bubble = t.graveyard(P0, "Inertia Bubble");
            let stay = [
                bubble,
                t.graveyard(P0, "Forest"),
                t.graveyard(P0, "Dryad Arbor"),
                t.graveyard(P0, "Shock"),
                t.graveyard(P0, "Divination"),
                t.graveyard(P1, "Sol Ring"),
            ];
            t.answer_choose(P0, &[obj(host)]);
            play(t, n, &[]);
            for id in [c, e, pw, aura, siege] {
                entered(t, id, P0, false);
            }
            assert_eq!(t.counters(pw, "loyalty"), 4);
            assert_eq!(t.counters(siege, "defense"), 4);
            assert_eq!(t.obj_now(aura).attached_to, Some(obj(host)));
            assert_eq!(pt(t, host), (4, 5));
            unmoved(t, &stay);
        }),
        // "Each player returns all artifact cards from their graveyard to the
        // battlefield."
        ("Roar of Reclamation", |t, n| {
            *t = TestGame::new(3);
            let a = t.graveyard(P0, "Sol Ring");
            let b = t.graveyard(P0, "Ornithopter");
            let c = t.graveyard(P1, "Mind Stone");
            let d = t.graveyard(P2, "Darksteel Colossus");
            let stay = [
                t.graveyard(P0, "Grizzly Bears"),
                t.graveyard(P1, "Glorious Anthem"),
                t.graveyard(P2, "Forest"),
            ];
            play(t, n, &[]);
            entered(t, a, P0, false);
            entered(t, b, P0, false);
            entered(t, c, P1, false);
            entered(t, d, P2, false);
            unmoved(t, &stay);
        }),
        // "Each player returns all creature cards from their graveyard to their hand."
        ("Empty the Catacombs", |t, n| {
            *t = TestGame::new(3);
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Ornithopter");
            let c = t.graveyard(P1, "Hill Giant");
            let d = t.graveyard(P2, "Dryad Arbor");
            let stay = [
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P1, "Shock"),
                t.graveyard(P2, "Forest"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            play(t, n, &[]);
            went(t, &[a, b], Zone::Hand(P0));
            went(t, &[c], Zone::Hand(P1));
            went(t, &[d], Zone::Hand(P2));
            unmoved(t, &stay);
        }),
        // "As an additional cost to cast this spell, pay X life. / Return each artifact and
        // creature card with mana value X from your graveyard to the battlefield."
        ("Fix What's Broken", |t, n| {
            cr!("202.3", "119.4", "601.2b");
            let a = t.graveyard(P0, "Grizzly Bears");
            let b = t.graveyard(P0, "Mind Stone");
            let zero = t.graveyard(P0, "Chalice of the Void");
            let zero2 = t.graveyard(P0, "Ornithopter");
            let stay = [
                t.graveyard(P0, "Centaur Courser"),
                t.graveyard(P0, "Sol Ring"),
                t.graveyard(P0, "Zombie Infestation"),
                t.graveyard(P0, "Counterspell"),
                t.graveyard(P0, "Forest"),
                t.graveyard(P1, "Grizzly Bears"),
            ];
            let c = pay(t, P0, n);
            t.cast(P0, c).x(2).go();
            assert_eq!(t.life(P0), 18, "2 life, paid as it's cast");
            t.resolve_all();
            entered(t, a, P0, false);
            entered(t, b, P0, false);
            unmoved(t, &stay);
            unmoved(t, &[zero, zero2]);
            ruling!(
                "Fix What's Broken",
                "If a card in a graveyard has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            let c = pay(t, P0, n);
            t.cast(P0, c).x(0).go();
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            entered(t, zero, P0, false);
            entered(t, zero2, P0, false);
            unmoved(t, &stay[..4]);
            // A player can't pay more life than they have.
            t.g.players[0].life = 3;
            let c = pay(t, P0, n);
            t.cast(P0, c).x(3).go();
            assert_eq!(x_bounds(t), (0, 3), "X is at most P0's life total");
            assert_eq!(t.life(P0), 0);
        }),
    ]);
}

/// Puts P0's Plains (or other `basic`) for a sweep card onto the battlefield: a basic, a
/// dual land of that type, one that P1 owns, and lands that aren't P0's or of that type.
/// Returns (the three P0 controls, the others).
fn sweep_lands(t: &mut TestGame, basic: &str, dual: &str, other: &str) -> [Vec<ObjectId>; 2] {
    let mine = vec![
        t.battlefield(P0, basic),
        t.battlefield(P0, dual),
        lent(t, P1, basic, P0),
    ];
    let not = vec![t.battlefield(P0, other), lent(t, P0, basic, P1)];
    [mine, not]
}

/// Asserts that P0's last choice offered exactly P0's lands of the type swept (`mine` and
/// the ones that paid for the spell), any number of them.
fn swept_among(t: &TestGame, mine: &[ObjectId], paid: &[ObjectId]) {
    let all: Vec<_> = mine.iter().chain(paid).copied().collect();
    chose_among(t, P0, &all, (0, all.len() as u32));
}

/// Casts sweep card `n` with `slots`, choosing `sweep`; returns the lands of type `sub`
/// that were added to pay for it.
fn cast_sweep(
    t: &mut TestGame,
    n: &str,
    sub: &str,
    sweep: &[ObjectId],
    slots: &[&[Entity]],
) -> Vec<ObjectId> {
    let before = subtype_ids(t, P0, sub);
    let c = pay(t, P0, n);
    let paid = subtype_ids(t, P0, sub)
        .into_iter()
        .filter(|l| !before.contains(l))
        .collect();
    t.answer_choose(P0, &ents(sweep));
    for s in slots {
        t.answer_targets(P0, s);
    }
    t.cast(P0, c).go();
    t.resolve_all();
    paid
}

#[test]
fn sweep() {
    cr!("608.2c", "608.2d", "400.3", "305.6");
    cases(&[
        // "Sweep — Return any number of Plains you control to their owner's hand.
        // Creatures you control get +1/+1 until end of turn for each Plains returned this
        // way."
        ("Charge Across the Araba", |t, n| {
            let [mine, not] = sweep_lands(t, "Plains", "Tundra", "Forest");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = lent(t, P1, "Hill Giant", P0);
            let x = t.battlefield(P1, "Grizzly Bears");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            let paid = cast_sweep(t, n, "Plains", &mine, &[]);
            crewed_later(t, copter);
            swept_among(t, &mine, &paid);
            went(t, &mine[..2], Zone::Hand(P0));
            went(t, &mine[2..], Zone::Hand(P1));
            unmoved(t, &not);
            unmoved(t, &paid);
            assert_eq!((pt(t, a), pt(t, b)), ((5, 5), (6, 6)), "three returned");
            assert_eq!(pt(t, x), (2, 2));
            // "Any number": none.
            cast_sweep(t, n, "Plains", &[], &[]);
            assert_eq!(count_subtype(t, P0, "Plains"), 2, "both paid for a spell");
            assert_eq!(pt(t, a), (5, 5));
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (3, 3)));
        }),
        // "Sweep — Return any number of Plains you control to their owner's hand. Target
        // creature gets +1/+1 until end of turn for each Plains returned this way."
        ("Plow Through Reito", |t, n| {
            let [mine, not] = sweep_lands(t, "Plains", "Tundra", "Forest");
            let a = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            let paid = cast_sweep(t, n, "Plains", &mine[1..], &[&[obj(x)]]);
            legal(t, &[a, x]);
            swept_among(t, &mine, &paid);
            went(t, &mine[1..2], Zone::Hand(P0));
            went(t, &mine[2..], Zone::Hand(P1));
            unmoved(t, &not);
            unmoved(t, &mine[..1]);
            assert_eq!((pt(t, x), pt(t, a)), ((5, 5), (2, 2)), "two returned");
            cast_sweep(t, n, "Plains", &[], &[&[obj(a)]]);
            unmoved(t, &mine[..1]);
            assert_eq!(pt(t, a), (2, 2), "none returned");
            after_turn(t);
            assert_eq!(pt(t, x), (3, 3));
        }),
        // "Sweep — Return any number of Swamps you control to their owner's hand. Target
        // player discards a card for each Swamp returned this way."
        ("Sink into Takenuma", |t, n| {
            cr!("701.9b");
            let [mine, not] = sweep_lands(t, "Swamp", "Bayou", "Forest");
            let hand: Vec<_> = ["Shock", "Hill Giant", "Divination", "Forest"]
                .iter()
                .map(|c| t.hand(P1, c))
                .collect();
            let own = t.hand(P0, "Shock");
            t.answer_choose(P1, &ents(&[hand[3], hand[1]]));
            let paid = cast_sweep(t, n, "Swamp", &mine[..2], &[&[pl(P1)]]);
            legal_from_end(t, 0, &[pl(P0), pl(P1)], (1, 1));
            swept_among(t, &mine, &paid);
            went(t, &mine[..2], Zone::Hand(P0));
            unmoved(t, &mine[2..]);
            unmoved(t, &not);
            chose_among(t, P1, &hand, (2, 2));
            went(t, &[hand[1], hand[3]], Zone::Graveyard(P1));
            unmoved(t, &[hand[0], hand[2], own]);
            cast_sweep(t, n, "Swamp", &[], &[&[pl(P1)]]);
            unmoved(t, &[hand[0], hand[2]]);
        }),
    ]);
}

#[test]
fn return_any_number_of_targets() {
    cr!("601.2c", "115.1a", "115.6", "608.2c");
    cases(&[
        // "Return any number of target Ally creature cards with total mana value 8 or less
        // from your graveyard to the battlefield."
        ("March from the Tomb", |t, n| {
            cr!("202.3");
            let six = t.graveyard(P0, "Tajuru Beastmaster");
            let two = t.graveyard(P0, "Kyoshi Warrior Guard");
            let three = t.graveyard(P0, "Water Tribe Captain");
            let two_b = t.graveyard(P0, "Merchant of Many Hats");
            // An Ally (changeling), but not a creature card.
            let core = t.graveyard(P0, "Firdoch Core");
            let stay = [
                core,
                t.graveyard(P0, "Grizzly Bears"),
                t.graveyard(P1, "Kyoshi Warrior Guard"),
            ];
            play(t, n, &[&ents(&[six, two])]);
            // The three smallest total 7; all four would be 13.
            legal_up_to(t, &[six, two, three, two_b], 3);
            entered(t, six, P0, false);
            entered(t, two, P0, false);
            unmoved(t, &stay);
            unmoved(t, &[three, two_b]);
            // Three cards, 7 in total.
            let four = t.graveyard(P0, "Kyoshi Warrior Guard");
            play(t, n, &[&ents(&[three, two_b, four])]);
            for id in [three, two_b, four] {
                entered(t, id, P0, false);
            }
            // 9 in total isn't allowed, and none at all is.
            let mut t2 = TestGame::new(2);
            let six = t2.graveyard(P0, "Tajuru Beastmaster");
            let three = t2.graveyard(P0, "Water Tribe Captain");
            play(&mut t2, n, &[&ents(&[six, three])]);
            legal_up_to(&t2, &[six, three], 1);
            assert!(
                !(t2.on_battlefield(six) && t2.on_battlefield(three)),
                "total mana value 9"
            );
            let mut t3 = TestGame::new(2);
            let six = t3.graveyard(P0, "Tajuru Beastmaster");
            play(&mut t3, n, &[&[]]);
            unmoved(&t3, &[six]);
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. / Return any
        // number of target creatures you control to their owner's hand."
        ("Scapegoat", |t, n| {
            cr!("601.2b", "601.2h");
            let r = t.battlefield(P0, "Sol Ring");
            let theirs = lent(t, P0, "Grizzly Bears", P1);
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).targets(&[]).try_go().is_err(), "no creature");
            t.clear_answers();
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = lent(t, P1, "Hill Giant", P0);
            let d = t.battlefield(P0, "Llanowar Elves");
            let goat = t.battlefield(P0, "Craw Wurm");
            t.answer_targets(P0, &ents(&[a, b]));
            t.answer_choose(P0, &[obj(goat)]);
            t.cast(P0, c).go();
            legal_up_to(t, &[a, b, d, goat], 4);
            ruling!(
                "Scapegoat",
                "You must sacrifice exactly one creature to cast this spell; you cannot cast it without sacrificing a creature, and you cannot sacrifice additional creatures."
            );
            chose_among(t, P0, &[a, b, d, goat], (1, 1));
            went(t, &[goat], Zone::Graveyard(P0));
            unmoved(t, &[a, b, d]);
            t.resolve_all();
            went(t, &[a], Zone::Hand(P0));
            went(t, &[b], Zone::Hand(P1));
            unmoved(t, &[d, r, theirs]);
        }),
        // "Strive — This spell costs {U} more to cast for each target beyond the first. /
        // Return any number of target enchantments to their owners' hands."
        ("Kiora's Dismissal", |t, n| {
            cr!("601.2f");
            let a = lent(t, P0, "Glorious Anthem", P1);
            let b = t.battlefield(P1, "Nyxborn Seaguard");
            let host = t.battlefield(P0, "Hill Giant");
            let c = t.battlefield(P1, "Pacifism");
            assert!(t.g.attach(c, obj(host)));
            let r = t.battlefield(P1, "Sol Ring");
            t.lands(P0, "Island", 2);
            let k = t.hand(P0, n);
            assert!(
                t.cast(P0, k).targets(&ents(&[a, b, c])).try_go().is_err(),
                "{{U}}{{U}}{{U}} for three"
            );
            t.clear_answers();
            t.battlefield(P0, "Island");
            t.cast(P0, k).targets(&ents(&[a, b, c])).go();
            legal_up_to(t, &[a, b, c], 3);
            assert_eq!(open_lands(t, P0), 0);
            t.resolve_all();
            went(t, &[a], Zone::Hand(P0));
            went(t, &[b, c], Zone::Hand(P1));
            unmoved(t, &[host, r]);
            // One target, or none: {U}.
            ruling!(
                "Kiora's Dismissal",
                "It's legal to cast such a spell with no targets, although this is rarely a good idea."
            );
            let e = t.battlefield(P1, "Glorious Anthem");
            t.lands(P0, "Island", 2);
            for (targets, left) in [(vec![], 1), (vec![e], 0)] {
                let k = t.hand(P0, n);
                t.cast(P0, k).targets(&ents(&targets)).go();
                t.resolve_all();
                assert_eq!(open_lands(t, P0), left);
                assert_eq!(t.on_battlefield(e), targets.is_empty());
            }
            ruling!(
                "Kiora's Dismissal",
                "If one or more of its targets are legal when it tries to resolve, the spell will resolve and affect only those legal targets."
            );
            let x = t.battlefield(P1, "Glorious Anthem");
            let y = t.battlefield(P1, "Zombie Infestation");
            t.lands(P0, "Island", 2);
            let k = t.hand(P0, n);
            t.cast(P0, k).targets(&ents(&[x, y])).go();
            t.g.destroy(x, None);
            t.resolve_all();
            went(t, &[x], Zone::Graveyard(P1));
            went(t, &[y], Zone::Hand(P1));
        }),
        // "Choose up to four target creature cards in your graveyard that were put there
        // from the battlefield this turn. Return them to the battlefield."
        ("Continue?", |t, n| {
            let old = t.battlefield(P0, "Craw Wurm");
            kill(t, old);
            t.advance_to(P0, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            let own: Vec<_> = (0..4).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
            let taken = lent(t, P0, "Hill Giant", P1);
            let borrowed = lent(t, P1, "Hill Giant", P0);
            let r = t.battlefield(P0, "Sol Ring");
            for id in own.iter().chain([&taken, &borrowed, &r]) {
                t.g.destroy(*id, None);
            }
            t.resolve_all();
            // Put there this turn, but not from the battlefield.
            let discarded = t.hand(P0, "Hill Giant");
            t.g.discard(P0, discarded, None);
            let dead: Vec<_> = own.iter().map(|c| t.g.current(*c)).collect();
            let taken = t.g.current(taken);
            let r = t.g.current(r);
            let spare = [t.g.current(old), t.g.current(discarded), r];
            assert_eq!(t.zone(borrowed), Zone::Graveyard(P1));
            play(t, n, &[&ents(&[dead[0], dead[1], dead[2], taken])]);
            let mut all = dead.clone();
            all.push(taken);
            legal_up_to(t, &all, 4);
            for id in [dead[0], dead[1], dead[2], taken] {
                entered(t, id, P0, false);
            }
            unmoved(t, &spare);
            unmoved(t, &dead[3..]);
            assert_eq!(t.zone(borrowed), Zone::Graveyard(P1));
            play(t, n, &[&[]]);
            unmoved(t, &dead[3..]);
        }),
    ]);
}

#[test]
fn return_for_each() {
    cr!("608.2c", "400.7");
    cases(&[
        // "For each color, return up to one target creature card of that color from your
        // graveyard to your hand."
        ("Rogues' Gallery", |t, n| {
            cr!("105.1", "105.2", "601.2c", "115.6");
            let w = t.graveyard(P0, "Suntail Hawk");
            let u = t.graveyard(P0, "Merfolk Looter");
            let b = t.graveyard(P0, "Bog Imp");
            let r = t.graveyard(P0, "Hill Giant");
            let g = t.graveyard(P0, "Grizzly Bears");
            let g2 = t.graveyard(P0, "Craw Wurm");
            let stay = [
                t.graveyard(P0, "Ornithopter"),
                t.graveyard(P0, "Glorious Anthem"),
                t.graveyard(P0, "Shock"),
                t.graveyard(P1, "Hill Giant"),
            ];
            play(t, n, &[&[obj(w)], &[obj(u)], &[], &[obj(r)], &[obj(g)]]);
            for (i, want) in [vec![w], vec![u], vec![b], vec![r], vec![g, g2]]
                .iter()
                .rev()
                .enumerate()
            {
                legal_from_end(t, i, &ents(want), (0, 1));
            }
            went(t, &[w, u, r, g], Zone::Hand(P0));
            unmoved(t, &[b, g2]);
            unmoved(t, &stay);
            // A card of two colors is a card of each: one green and white card as the white
            // card, and another as the green one. "Target" is written once: the white card
            // can't be the green one too.
            cr!("115.3");
            let mut t2 = TestGame::new(2);
            let gold = [0, 1].map(|_| t2.graveyard(P0, "Watchwolf"));
            play(&mut t2, n, &[&[obj(gold[0])], &[obj(gold[1])]]);
            legal_from_end(&t2, 1, &ents(&gold), (0, 1));
            legal_from_end(&t2, 0, &ents(&gold[1..]), (0, 1));
            assert_eq!(asked_targets(&t2).len(), 2, "no other color");
            went(&t2, &gold, Zone::Hand(P0));
            // With no white card, each may be the green one.
            let mut t3 = TestGame::new(2);
            let gold = [0, 1].map(|_| t3.graveyard(P0, "Watchwolf"));
            play(&mut t3, n, &[&[], &[obj(gold[0])]]);
            legal_from_end(&t3, 0, &ents(&gold), (0, 1));
            went(&t3, &gold[..1], Zone::Hand(P0));
            unmoved(&t3, &gold[1..]);
        }),
        // "For each Spirit, return it to its owner's hand unless that player pays {3}."
        ("Cut the Tethers", |t, n| {
            cr!("118.12a", "400.3");
            // P1 can pay for one of their two Spirits; P0 can't pay for theirs.
            let a = t.battlefield(P1, "Wandering Ones");
            let b = t.battlefield(P1, "Gnarled Mass");
            let core = t.battlefield(P0, "Firdoch Core");
            t.g.objects[core.0 as usize].tapped = true;
            let other = t.battlefield(P1, "Grizzly Bears");
            t.lands(P1, "Wastes", 3);
            t.answer_yes(P1, true).answer_yes(P1, true);
            play(t, n, &[]);
            assert!(asked_targets(t).is_empty(), "no targets");
            assert_eq!(open_lands(t, P1), 0, "P1 paid once");
            let left: Vec<_> = [a, b].into_iter().filter(|s| t.g.is_live(*s)).collect();
            assert_eq!(left.len(), 1, "one of P1's Spirits stays");
            let gone = if left[0] == a { b } else { a };
            went(t, &[gone], Zone::Hand(P1));
            // Every creature type: a Spirit, though not a creature.
            went(t, &[core], Zone::Hand(P0));
            unmoved(t, &[other]);
            // Able to pay, but declines.
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Gnarled Mass");
            t2.lands(P1, "Wastes", 3);
            t2.answer_yes(P1, false);
            play(&mut t2, n, &[]);
            went(&t2, &[a], Zone::Hand(P1));
            assert_eq!(open_lands(&t2, P1), 3);
            assert!(t2
                .asked()
                .iter()
                .any(|(p, d)| *p == P1 && matches!(d, Decision::YesNo { .. })));
        }),
        // "Each player mills three cards. Then you return up to two creature cards from
        // your graveyard to your hand."
        ("Unseal the Necropolis", |t, n| {
            cr!("701.17a", "608.2d");
            let old = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Hill Giant");
            let lib = stack_library(
                t,
                P0,
                &["Grizzly Bears", "Shock", "Ornithopter", "Craw Wurm"],
            );
            let lib1 = stack_library(t, P1, &["Grizzly Bears", "Swamp", "Shock", "Forest"]);
            t.answer_choose_moved(P0, &[obj(lib[0]), obj(old)]);
            play(t, n, &[]);
            assert!(asked_targets(t).is_empty(), "no targets");
            went(t, &lib1[..3], Zone::Graveyard(P1));
            went(t, &lib[1..3], Zone::Graveyard(P0));
            let (offer, min, max) = choices_of(t, P0).pop().unwrap();
            let names: Vec<_> = offer
                .iter()
                .map(|e| match e {
                    Entity::Object(o) => t.g.obj(*o).chars.name.to_string(),
                    Entity::Player(_) => panic!("a player"),
                })
                .collect();
            let mut sorted = names.clone();
            sorted.sort();
            assert_eq!(sorted, ["Grizzly Bears", "Hill Giant", "Ornithopter"]);
            assert_eq!((min, max), (0, 2));
            went(t, &[lib[0], old], Zone::Hand(P0));
            unmoved(t, &[theirs, lib[3], lib1[3]]);
            // "Up to": none.
            let c = t.graveyard(P0, "Hill Giant");
            t.answer_choose(P0, &[]);
            play(t, n, &[]);
            unmoved(t, &[c]);
            assert_eq!(t.library_size(P0), 28);
        }),
        // "This spell can't be countered. / Draw cards equal to the greatest toughness
        // among creatures you control, then put any number of creature cards from your hand
        // onto the battlefield."
        ("Last March of the Ents", |t, n| {
            cr!("121.1", "110.2a", "101.2");
            t.battlefield(P0, "Craw Wurm");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Yargle, Goliath of Otaria");
            let held = t.hand(P0, "Hill Giant");
            let kept = t.hand(P0, "Ornithopter");
            let other = [t.hand(P0, "Sol Ring"), t.hand(P1, "Grizzly Bears")];
            let lib = stack_library(
                t,
                P0,
                &["Centaur Courser", "Forest", "Shock", "Swamp", "Craw Wurm"],
            );
            let c = pay(t, P0, n);
            let s = t.cast(P0, c).go();
            let k = pay(t, P1, "Counterspell");
            t.cast(P1, k).target(s).go();
            t.answer_choose_moved(P0, &[obj(lib[0]), obj(held)]);
            t.resolve_all();
            // Craw Wurm has toughness 4 (and power 6).
            went(t, &lib[1..4], Zone::Hand(P0));
            unmoved(t, &lib[4..]);
            let (offer, min, max) = choices_of(t, P0).pop().unwrap();
            assert_eq!((offer.len(), min, max), (3, 0, 3));
            assert!(offer.contains(&obj(kept)) && offer.contains(&obj(held)));
            entered(t, lib[0], P0, false);
            entered(t, held, P0, false);
            unmoved(t, &[kept]);
            unmoved(t, &other);
            // No creature: no cards, but creature cards may be put onto the battlefield.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P1, "Craw Wurm");
            let c = t2.hand(P0, "Hill Giant");
            t2.answer_choose(P0, &[obj(c)]);
            play(&mut t2, n, &[]);
            assert_eq!(t2.library_size(P0), 30);
            entered(&t2, c, P0, false);
        }),
    ]);
}

#[test]
fn cut_the_tethers_asks_the_owner_to_pay() {
    cr!("118.12a", "400.3", "110.2");
    // "For each Spirit, return it to its owner's hand unless that player pays {3}": "that
    // player" is the only player mentioned, the Spirit's owner, whoever controls it.
    let n = "Cut the Tethers";
    supported(n);
    for payer in [P0, P1] {
        let mut t = TestGame::new(2);
        let s = lent(&mut t, P0, "Gnarled Mass", P1);
        t.lands(payer, "Wastes", 3);
        t.answer_yes(P0, true).answer_yes(P1, true);
        play(&mut t, n, &[]);
        if payer == P0 {
            unmoved(&t, &[s]);
            assert_eq!(open_lands(&t, P0), 0, "the owner paid");
        } else {
            went(&t, &[s], Zone::Hand(P0));
            assert_eq!(open_lands(&t, P1), 3, "its controller can't pay for it");
        }
    }
}
