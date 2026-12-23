//! Structure-coverage tests (item `verified-gap-5`): modal instants and sorceries one of
//! whose modes draws cards, Predict, and two activated abilities that draw a card, each
//! alone keeping a round-trip card from being verified. Every mode of every card is
//! checked: the exact set of legal targets, who draws how many cards, and each rider.

use super::structure_activated_2::act;
use super::vg5_common::*;
use mtg_engine::card::CardDef;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{Characteristics, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// The numbers of cards in `p`'s hand and library.
pub fn hl(t: &TestGame, p: PlayerId) -> (usize, usize) {
    (t.hand_size(p), t.library_size(p))
}

/// Puts `name`, owned by `owner`, onto the battlefield under `p`'s control.
pub fn owned_by(t: &mut TestGame, owner: PlayerId, name: &str, p: PlayerId) -> ObjectId {
    let id = t.battlefield(owner, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.base_controller = p;
    o.controller = p;
    t.g.recompute();
    id
}

/// A Sliver that isn't a creature (a kindred artifact) on `p`'s battlefield.
pub fn sliver_relic(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let chars = Characteristics {
        name: "Sliver Relic".into(),
        rules_text: "".into(),
        card_types: [CardType::Kindred, CardType::Artifact]
            .into_iter()
            .collect(),
        subtypes: ["Sliver".into()].into_iter().collect(),
        ..Default::default()
    };
    t.custom(p, CardDef::custom(chars), Zone::Battlefield)
}

/// The number of `p`'s untapped lands.
pub fn open_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(CardType::Land) && !o.tapped)
        .count()
}

pub fn objs(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(*i)).collect()
}

/// Asserts that two lists of entities hold the same entities.
pub fn same(got: &[Entity], want: &[Entity], what: &str) {
    let key = |e: &Entity| format!("{e:?}");
    let (mut g, mut w) = (got.to_vec(), want.to_vec());
    g.sort_by_key(key);
    w.sort_by_key(key);
    assert_eq!(g, w, "{what}");
}

/// Asserts that P0's `back`th target choice from the end (0 is the last one) offered
/// exactly `want`, of which `min` to `max` could be chosen.
pub fn targets_were(t: &TestGame, back: usize, want: &[Entity], (min, max): (u32, u32)) {
    let all: Vec<_> = t
        .asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if q == P0 => Some((candidates, min, max)),
            _ => None,
        })
        .collect();
    assert!(all.len() > back, "no target choice {back} from the end");
    let (c, lo, hi) = &all[all.len() - 1 - back];
    same(c, want, "the legal targets");
    assert_eq!((*lo, *hi), (min, max), "how many targets");
}

/// Every choice among cards or permanents asked of `p`: the candidates, and the least and
/// the most to choose.
pub fn choices_of(t: &TestGame, p: PlayerId) -> Vec<(Vec<Entity>, u32, u32)> {
    t.asked()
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

/// Asserts that `p`'s last choice offered exactly `want`, from `min` to `max` of them.
pub fn chose_among(t: &TestGame, p: PlayerId, want: &[ObjectId], (min, max): (u32, u32)) {
    let (c, lo, hi) = choices_of(t, p).pop().expect("no choice was asked");
    same(&c, &objs(want), "the choices");
    assert_eq!((lo, hi), (min, max), "how many");
}

/// The prompts of the yes/no questions asked of `p`.
pub fn questions(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::YesNo { prompt, .. } if q == p => Some(prompt),
            _ => None,
        })
        .collect()
}

/// Asserts that P0's last choice of modes was "choose one" with `which` available.
pub fn choose_one_of(t: &TestGame, which: &[usize]) {
    let m = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                available,
                ..
            } if p == P0 => Some((min, max, available)),
            _ => None,
        })
        .expect("no choice of modes");
    assert_eq!(m, (1, 1, which.to_vec()), "the modes offered");
}

/// P1 casts `name` (paid with the lands added for it) in their own main phase, or in
/// response if a spell is on the stack; it stays on the stack.
pub fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    if t.stack_len() == 0 {
        t.set_step(P1, Step::PrecombatMain);
    }
    let c = pay(t, P1, name);
    for e in targets {
        t.answer_targets(P1, &[*e]);
    }
    t.cast(P1, c).go()
}

/// The cards `p` milled this turn.
pub fn milled(t: &TestGame, p: PlayerId) -> usize {
    t.g.turn_events
        .iter()
        .map(|e| match e {
            Event::Milled { player, cards } if *player == p => cards.len(),
            _ => 0,
        })
        .sum()
}

/// Checks mode `mode` of `name`, "Counter target spell unless its controller pays {n}",
/// against P1's Shock: P1 can't pay with n - 1 lands, may decline with n, or pays.
fn counter_unless(name: &str, mode: usize, n: usize) {
    for (lands, pays) in [(n - 1, false), (n, false), (n, true)] {
        let mut t = TestGame::new(2);
        let s = p1_casts(&mut t, "Shock", &[pl(P0)]);
        t.lands(P1, "Wastes", lands);
        if lands == n {
            t.answer_yes(P1, pays);
        }
        cast_modes(&mut t, name, &[mode], &[obj(s)]);
        targets_were(&t, 0, &[obj(s)], (1, 1));
        assert_eq!(
            questions(&t, P1).len(),
            usize::from(lands == n),
            "asked only if it can be paid"
        );
        assert_eq!(t.zone(s), Zone::Graveyard(P1));
        assert_eq!(t.life(P0), if pays { 18 } else { 20 }, "countered or not");
        assert_eq!(open_lands(&t, P1), if pays { 0 } else { lands });
        assert_eq!(hl(&t, P0), (0, 30), "only the chosen mode");
    }
}

/// Checks mode `mode` of `name`, "Target player discards two cards": P1 chooses two of
/// their three cards.
fn target_discards_two(name: &str, mode: usize) {
    let mut t = TestGame::new(2);
    let h: Vec<_> = ["Shock", "Forest", "Divination"]
        .iter()
        .map(|c| t.hand(P1, c))
        .collect();
    let mine = t.hand(P0, "Shock");
    t.answer_choose(P1, &[obj(h[0]), obj(h[2])]);
    cast_modes(&mut t, name, &[mode], &[pl(P1)]);
    targets_were(&t, 0, &[pl(P0), pl(P1)], (1, 1));
    chose_among(&t, P1, &h, (2, 2));
    assert_eq!(t.zone(h[0]), Zone::Graveyard(P1));
    assert_eq!(t.zone(h[1]), Zone::Hand(P1));
    assert_eq!(t.zone(h[2]), Zone::Graveyard(P1));
    assert_eq!(t.zone(mine), Zone::Hand(P0));
    assert_eq!((hl(&t, P0), hl(&t, P1)), ((1, 30), (1, 30)), "nobody draws");
    assert_eq!((t.life(P0), t.life(P1)), (20, 20));
}

/// Checks mode `mode` of `name`, "Target player draws two cards", for either player, who
/// then has `life` life.
fn target_draws_two(name: &str, mode: usize, life: i32) {
    for (p, other) in [(P1, P0), (P0, P1)] {
        let mut t = TestGame::new(2);
        cast_modes(&mut t, name, &[mode], &[pl(p)]);
        targets_were(&t, 0, &[pl(P0), pl(P1)], (1, 1));
        assert_eq!((hl(&t, p), t.life(p)), ((2, 28), life));
        assert_eq!((hl(&t, other), t.life(other)), ((0, 30), 20));
    }
}

#[test]
fn activated_abilities_that_draw_a_card() {
    cr!("602.2b", "121.1");
    cases(&[
        // "Sacrifice two Saprolings: You gain 2 life and draw a card."
        ("Fungal Plots", |t, n| {
            cr!("601.2h", "701.21a", "119.3");
            let plots = t.battlefield(P0, n);
            cast_resolve(t, P0, "Sprout", &[]);
            cast_resolve(t, P1, "Sprout", &[]);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let sac = "Sacrifice two Saprolings";
            assert!(
                act(t, P0, plots, sac, &[]).is_err(),
                "P0 controls one Saproling, P1 the other"
            );
            // A nontoken Saproling will do.
            let elf = t.battlefield(P0, "Woodland Changeling");
            cast_resolve(t, P0, "Sprout", &[]);
            let toks = tokens(t, P0, "Saproling");
            assert_eq!(toks.len(), 2);
            let theirs = tokens(t, P1, "Saproling")[0];
            t.answer_choose(P0, &[obj(toks[0]), obj(elf)]);
            act(t, P0, plots, sac, &[]).expect("two Saprolings");
            chose_among(t, P0, &[toks[0], toks[1], elf], (2, 2));
            assert!(!t.on_battlefield(toks[0]));
            assert_eq!(t.zone(elf), Zone::Graveyard(P0), "sacrificed as a cost");
            assert!(t.on_battlefield(toks[1]) && t.on_battlefield(theirs));
            assert!(t.on_battlefield(bears));
            assert_eq!((t.life(P0), hl(t, P0)), (20, (0, 30)), "not yet resolved");
            t.resolve_all();
            assert_eq!((t.life(P0), hl(t, P0)), (22, (1, 29)));
            assert_eq!((t.life(P1), hl(t, P1)), (20, (0, 30)));
            assert!(act(t, P0, plots, sac, &[]).is_err(), "one is left");
        }),
        // "{T}: Draw a card. Activate only if you created a token this turn."
        ("Idol of Oblivion", |t, n| {
            cr!("111.2", "602.5");
            ruling!(
                "Idol of Oblivion",
                "even if the token you've created was created before Idol of Oblivion entered the battlefield or if the token has left the battlefield"
            );
            cast_resolve(t, P1, "Sprout", &[]);
            let early = t.battlefield(P0, n);
            assert!(
                act(t, P0, early, "Draw a card", &[]).is_err(),
                "an opponent created a token"
            );
            cast_resolve(t, P0, "Sprout", &[]);
            let tok = tokens(t, P0, "Saproling")[0];
            kill(t, tok);
            assert!(all_tokens(t, P0).is_empty());
            let a = t.battlefield(P0, n);
            let b = t.battlefield(P0, n);
            act(t, P0, a, "Draw a card", &[]).expect("a token was created");
            assert!(tapped(t, a));
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (0, 30)));
            assert!(act(t, P0, a, "Draw a card", &[]).is_err(), "{{T}}");
            // Another turn: that token doesn't count.
            next_turn(t);
            assert!(!tapped(t, b));
            assert!(act(t, P0, b, "Draw a card", &[]).is_err(), "this turn");
            cast_resolve(t, P0, "Sprout", &[]);
            act(t, P0, b, "Draw a card", &[]).expect("a token this turn");
            t.resolve_all();
            assert_eq!(hl(t, P0), (2, 28));
        }),
    ]);
}

#[test]
fn predict() {
    cr!("608.2d", "701.17a", "701.17c", "121.2");
    // "Choose a card name, then target player mills a card. If a card with the chosen name
    // was milled this way, you draw two cards. Otherwise, you draw a card."
    let n = "Predict";
    supported(n);
    let run = |t: &mut TestGame, name: &str, target: PlayerId| {
        let c = pay(t, P0, n);
        t.answer_targets(P0, &[pl(target)]);
        t.cast(P0, c).go();
        targets_were(t, 0, &[pl(P0), pl(P1)], (1, 1));
        let named = |t: &TestGame| {
            t.asked()
                .iter()
                .filter(|(p, d)| *p == P0 && matches!(d, Decision::NameCard { .. }))
                .count()
        };
        let before = named(t);
        t.answer(P0, DecisionKind::Name, Answer::Text(name.into()));
        t.resolve_all();
        assert_eq!(named(t), before + 1, "named as it resolves");
        assert!(t.in_graveyard(P0, n) || t.in_exile(n));
    };
    // The milled card has the chosen name.
    let mut t = TestGame::new(2);
    let second = t.library_top(P1, "Shock");
    let shock = t.library_top(P1, "Shock");
    run(&mut t, "Shock", P1);
    assert_eq!(t.zone(shock), Zone::Graveyard(P1));
    assert_eq!(t.zone(second), Zone::Library(P1), "one card is milled");
    assert_eq!((hl(&t, P0), hl(&t, P1)), ((2, 28), (0, 31)));
    // Another card is milled, though a card with that name was already in the graveyard
    // and is the next card of the library.
    let mut t = TestGame::new(2);
    t.graveyard(P1, "Shock");
    t.library_top(P1, "Shock");
    let giant = t.library_top(P1, "Hill Giant");
    run(&mut t, "Shock", P1);
    assert_eq!(t.zone(giant), Zone::Graveyard(P1));
    assert_eq!((hl(&t, P0), hl(&t, P1)), ((1, 29), (0, 31)));
    // P0 mills their own card and then draws.
    let mut t = TestGame::new(2);
    let next = t.library_top(P0, "Forest");
    let giant = t.library_top(P0, "Hill Giant");
    run(&mut t, "Hill Giant", P0);
    assert_eq!(t.zone(giant), Zone::Graveyard(P0));
    assert_eq!(t.zone(next), Zone::Hand(P0));
    assert_eq!(hl(&t, P0), (2, 29));
    // Nothing is milled: "otherwise".
    let mut t = TestGame::new(2);
    t.g.players[1].library.clear();
    run(&mut t, "Hill Giant", P1);
    assert_eq!(hl(&t, P0), (1, 29));
    // The milled card is found in exile, a public zone.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Rest in Peace");
    let shock = t.library_top(P1, "Shock");
    run(&mut t, "Shock", P1);
    assert_eq!(t.zone(shock), Zone::Exile);
    assert_eq!(hl(&t, P0), (2, 28));
}

#[test]
fn counter_a_spell_or_draw_cards() {
    cr!("700.2a", "700.2c", "701.6a", "121.2");
    cases(&[
        // "Choose one — / • Counter target noncreature spell unless its controller pays
        // {2}. / • Target creature gets -2/-2 until end of turn. / • Mill three cards, then
        // draw a card."
        ("Theorix Charm", |t, n| {
            cr!("118.12a", "701.17a", "611.2a", "704.5f");
            counter_unless(n, 0, 2);
            let giant = p1_casts(t, "Hill Giant", &[]);
            let shock = p1_casts(t, "Shock", &[pl(P0)]);
            cast_modes(t, n, &[0], &[obj(shock)]);
            choose_one_of(t, &[0, 2]);
            targets_were(t, 0, &[obj(shock)], (1, 1));
            assert_eq!(t.life(P0), 20);
            assert!(t.on_battlefield(giant), "a creature spell is no target");
            let g = t.g.current(giant);
            let r = t.battlefield(P1, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            cast_modes(t, n, &[1], &[obj(g)]);
            choose_one_of(t, &[1, 2]);
            targets_were(t, 0, &[obj(g), obj(bears)], (1, 1));
            assert_eq!((pt(t, g), pt(t, bears)), ((1, 1), (2, 2)));
            assert!(t.on_battlefield(r));
            cast_modes(t, n, &[1], &[obj(bears)]);
            assert_eq!(t.zone(bears), Zone::Graveyard(P0));
            assert_eq!(hl(t, P0), (0, 30), "only the chosen mode");
            t.advance_to(P0, Step::Upkeep);
            assert_eq!(pt(t, g), (3, 3), "until end of turn");
            // Mill three cards, then draw the next one.
            let next = t.library_top(P0, "Forest");
            let top3 = ["Shock", "Divination", "Hill Giant"].map(|c| t.library_top(P0, c));
            cast_modes(t, n, &[2], &[]);
            for c in top3 {
                assert_eq!(t.zone(c), Zone::Graveyard(P0));
            }
            assert_eq!(t.zone(next), Zone::Hand(P0));
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 30), (0, 30)));
        }),
        // "Choose one — / • Counter target spell. / • Surveil 2, then draw two cards."
        ("Spellgyre", |t, n| {
            cr!("701.25a");
            let giant = p1_casts(t, "Hill Giant", &[]);
            let shock = p1_casts(t, "Shock", &[pl(P0)]);
            t.lands(P1, "Wastes", 9);
            cast_modes(t, n, &[0], &[obj(giant)]);
            choose_one_of(t, &[0, 1]);
            targets_were(t, 0, &[obj(giant), obj(shock)], (1, 1));
            assert_eq!(t.zone(giant), Zone::Graveyard(P1), "countered");
            assert_eq!(t.life(P0), 18, "Shock resolves");
            assert_eq!((hl(t, P0), surveils(t)), ((0, 30), vec![]));
            let third = t.library_top(P0, "Forest");
            let second = t.library_top(P0, "Divination");
            let first = t.library_top(P0, "Hill Giant");
            t.answer(
                P0,
                DecisionKind::Surveil,
                Answer::Split(vec![first], vec![second]),
            );
            cast_modes(t, n, &[1], &[]);
            choose_one_of(t, &[1]);
            assert_eq!(surveils(t), vec![2]);
            assert_eq!(t.zone(second), Zone::Graveyard(P0));
            assert_eq!(t.zone(first), Zone::Hand(P0));
            assert_eq!(t.zone(third), Zone::Hand(P0), "surveil comes first");
            assert_eq!(hl(t, P0), (2, 30));
        }),
        // "Choose one — / • Counter target spell. / • Target player draws two cards. / • Gain
        // control of target nonland permanent with mana value 1 or less."
        ("Archmage's Charm", |t, n| {
            cr!("202.3e", "611.2a", "111.1");
            let giant = p1_casts(t, "Hill Giant", &[]);
            let shock = p1_casts(t, "Shock", &[pl(P0)]);
            cast_modes(t, n, &[0], &[obj(giant)]);
            targets_were(t, 0, &[obj(giant), obj(shock)], (1, 1));
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
            assert_eq!((t.life(P0), hl(t, P0)), (18, (0, 30)));
            target_draws_two(n, 1, 20);
            *t = TestGame::new(2);
            ruling!(
                "Archmage's Charm",
                "If a creature on the battlefield has {X} in its mana cost, X is considered to be 0."
            );
            ruling!(
                "Archmage's Charm",
                "The mana value of a token that isn't a copy of another object is 0."
            );
            let ballista = with_p1p1(t, P1, "Walking Ballista", 2);
            cast_resolve(t, P1, "Sprout", &[]);
            let sapling = tokens(t, P1, "Saproling")[0];
            let ring = t.battlefield(P1, "Sol Ring");
            let mine = t.battlefield(P0, "Ornithopter");
            let signet = t.battlefield(P1, "Arcane Signet");
            let bears = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[2], &[obj(ring)]);
            choose_one_of(t, &[1, 2]);
            // Not the Forest that paid for Sprout, nor the mana value 2 permanents.
            targets_were(t, 0, &objs(&[ballista, sapling, ring, mine]), (1, 1));
            cast_modes(t, n, &[2], &[obj(ballista)]);
            assert_eq!(hl(t, P0), (0, 30));
            t.advance_to(P0, Step::Upkeep);
            for (id, p) in [
                (ring, P0),
                (ballista, P0),
                (sapling, P1),
                (signet, P1),
                (bears, P1),
            ] {
                assert_eq!(t.obj_now(id).controller, p, "for as long as it's there");
            }
        }),
        // "Choose one — / • Counter target spell unless its controller pays {4}. / • Draw
        // two cards."
        ("Soul Read", |t, n| {
            cr!("118.12a");
            counter_unless(n, 0, 4);
            let giant = p1_casts(t, "Hill Giant", &[]);
            cast_modes(t, n, &[0], &[obj(giant)]);
            assert_eq!(t.zone(giant), Zone::Graveyard(P1), "a creature spell too");
            cast_modes(t, n, &[1], &[]);
            choose_one_of(t, &[1]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((2, 28), (0, 30)));
        }),
        // "Choose one — / • Counter target spell unless its controller pays {4}. / • Draw
        // two cards, then discard a card."
        ("Confusticate and Bebother", |t, n| {
            cr!("118.12a", "701.9b");
            counter_unless(n, 0, 4);
            let giant = p1_casts(t, "Hill Giant", &[]);
            cast_modes(t, n, &[0], &[obj(giant)]);
            assert_eq!(t.zone(giant), Zone::Graveyard(P1), "a creature spell too");
            let old = t.hand(P0, "Forest");
            let b = t.library_top(P0, "Divination");
            let a = t.library_top(P0, "Shock");
            t.answer_choose_moved(P0, &[obj(b)]);
            cast_modes(t, n, &[1], &[]);
            choose_one_of(t, &[1]);
            assert_eq!(t.zone(b), Zone::Graveyard(P0), "a card just drawn");
            assert_eq!(t.zone(a), Zone::Hand(P0));
            assert_eq!(t.zone(old), Zone::Hand(P0));
            let (c, lo, hi) = choices_of(t, P0).pop().unwrap();
            assert_eq!((c.len(), lo, hi), (3, 1, 1), "one of the three");
            assert_eq!(hl(t, P0), (2, 30));
        }),
        // "Choose one — / • Do Homework — Draw three cards. / • Fight Crime — Counter target
        // spell. Draw a card."
        ("School Daze", |t, n| {
            let giant = p1_casts(t, "Hill Giant", &[]);
            let shock = p1_casts(t, "Shock", &[pl(P0)]);
            cast_modes(t, n, &[1], &[obj(giant)]);
            choose_one_of(t, &[0, 1]);
            targets_were(t, 0, &[obj(giant), obj(shock)], (1, 1));
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
            assert_eq!((t.life(P0), hl(t, P0)), (18, (1, 29)));
            cast_modes(t, n, &[0], &[]);
            choose_one_of(t, &[0]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((4, 26), (0, 30)));
        }),
    ]);
}

#[test]
fn draw_or_another_effect() {
    cr!("700.2a", "700.2c", "121.2");
    cases(&[
        // "Choose one — / • Draw cards equal to the greatest power among non-Human creatures
        // you control. / • Non-Human creatures you control get +3/+3 until end of turn."
        ("Return of the Wildspeaker", |t, n| {
            cr!("608.2h", "611.2c", "702.73a");
            cast_modes(t, n, &[0], &[]);
            assert_eq!(hl(t, P0), (0, 30), "no non-Human creature");
            let giant = t.battlefield(P0, "Hill Giant");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let human = t.battlefield(P0, "Sivitri Scarzam");
            let every = with_p1p1(t, P0, "Woodland Changeling", 3);
            let theirs = t.battlefield(P1, "Craw Wurm");
            // An 8/6 Vehicle isn't a creature until it's crewed.
            let train = t.battlefield(P0, "Aradara Express");
            cast_modes(t, n, &[0], &[]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((3, 27), (0, 30)));
            assert_eq!(pt(t, giant), (3, 3));
            cast_modes(t, n, &[1], &[]);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, giant), pt(t, bears)), ((6, 6), (5, 5)));
            assert_eq!((pt(t, human), pt(t, every)), ((6, 4), (5, 5)), "Humans");
            assert_eq!((pt(t, theirs), pt(t, late)), ((6, 4), (2, 2)));
            crewed_later(t, train);
            assert_eq!(hl(t, P0), (3, 27));
            after_turn(t);
            assert_eq!((pt(t, giant), pt(t, bears)), ((3, 3), (2, 2)));
        }),
        // "Choose one — / • Each player draws X cards. / • Each player mills X cards."
        ("Fascination", |t, n| {
            cr!("107.3a", "701.17a");
            *t = TestGame::new(3);
            for (mode, x, each) in [(0, 3, (3, 27)), (1, 2, (0, 28))] {
                *t = TestGame::new(3);
                let c = pay(t, P0, n);
                t.lands(P0, "Wastes", x as usize);
                t.cast(P0, c).x(x).modes(&[mode]).go();
                choose_one_of(t, &[0, 1]);
                assert_eq!(open_lands(t, P0), 0, "{{X}}{{U}}{{U}}");
                t.resolve_all();
                for p in [P0, P1, P2] {
                    assert_eq!(hl(t, p), each);
                    assert_eq!(milled(t, p), 30 - each.1 - each.0);
                }
            }
        }),
        // "Choose one — / • Each player shuffles their hand and graveyard into their
        // library. / • Each player draws seven cards. / Entwine {2}"
        ("Temporal Cascade", |t, n| {
            cr!("702.42a", "702.42b", "701.24a");
            let setup = |t: &mut TestGame| {
                *t = TestGame::new(2);
                let ids = vec![
                    t.hand(P0, "Shock"),
                    t.graveyard(P0, "Forest"),
                    t.hand(P1, "Shock"),
                    t.hand(P1, "Divination"),
                    t.graveyard(P1, "Forest"),
                ];
                t.exile(P0, "Hill Giant");
                (pay(t, P0, n), ids)
            };
            ruling!(
                "Temporal Cascade",
                "This card won’t be put into your graveyard until after it’s finished resolving"
            );
            let (c, ids) = setup(t);
            t.cast(P0, c).modes(&[0]).go();
            t.resolve_all();
            choose_one_of(t, &[0, 1]);
            for (i, id) in ids.iter().enumerate() {
                let owner = if i < 2 { P0 } else { P1 };
                assert_eq!(t.zone(*id), Zone::Library(owner));
            }
            assert_eq!((hl(t, P0), hl(t, P1)), ((0, 32), (0, 33)));
            assert!(shuffled(t, P0) && shuffled(t, P1));
            assert!(t.in_exile("Hill Giant"));
            assert_eq!(t.graveyard_size(P0), 1, "the spell itself");
            assert_eq!(t.graveyard_size(P1), 0);
            let (c, ids) = setup(t);
            t.cast(P0, c).modes(&[1]).go();
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((8, 23), (9, 23)));
            assert!(ids.iter().all(|id| t.g.is_live(*id)));
            assert!(!shuffled(t, P0));
            // Entwined with two more lands: shuffled in first, then seven cards drawn.
            let (c, _) = setup(t);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).kicked(true).go();
            assert_eq!(open_lands(t, P0), 0, "{{2}} more");
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((7, 25), (7, 26)));
            assert_eq!((t.graveyard_size(P0), t.graveyard_size(P1)), (1, 0));
            // One land short of the entwine cost: a single mode.
            let (c, _) = setup(t);
            t.lands(P0, "Wastes", 1);
            t.cast(P0, c).modes(&[1]).go();
            assert_eq!(open_lands(t, P0), 1);
            t.resolve_all();
            assert_eq!(hl(t, P0), (8, 23));
        }),
        // "Choose one — / • Pray for Protection — Creatures you control gain indestructible
        // until end of turn. / • Strike a Deal — You and target opponent each draw two
        // cards."
        ("Your Temple Is Under Attack", |t, n| {
            cr!("702.12b", "611.2c", "115.1a");
            *t = TestGame::new(3);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Ornithopter");
            let relic = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_modes(t, n, &[0], &[]);
            choose_one_of(t, &[0, 1]);
            let late = t.battlefield(P0, "Hill Giant");
            for c in [mine, ring, relic, theirs, late] {
                kill(t, c);
            }
            assert!(t.on_battlefield(mine) && t.on_battlefield(ring));
            for c in [relic, theirs, late] {
                assert!(!t.on_battlefield(c));
            }
            assert_eq!(hl(t, P0), (0, 30));
            cast_modes(t, n, &[1], &[pl(P2)]);
            targets_were(t, 0, &[pl(P1), pl(P2)], (1, 1));
            assert_eq!(
                (hl(t, P0), hl(t, P1), hl(t, P2)),
                ((2, 28), (0, 30), (2, 28))
            );
            after_turn(t);
            kill(t, mine);
            assert!(!t.on_battlefield(mine), "until end of turn");
        }),
        // "Choose one — / • Target player discards two cards. / • Target player draws two
        // cards and loses 2 life."
        ("Shredder's Revenge", |t, n| {
            cr!("701.9b", "119.3");
            target_discards_two(n, 0);
            target_draws_two(n, 1, 18);
            cast_modes(t, n, &[0], &[pl(P0)]);
            choose_one_of(t, &[0, 1]);
        }),
        // "Choose one — / • Target player draws a card at the beginning of the next turn's
        // upkeep. / • Target creature gains flying until end of turn. / • Target creature an
        // opponent controls phases out."
        ("Sapphire Charm", |t, n| {
            cr!("603.7a", "603.7b", "603.7d", "702.26b", "702.26a");
            cast_modes(t, n, &[0], &[pl(P1)]);
            choose_one_of(t, &[0]);
            targets_were(t, 0, &[pl(P0), pl(P1)], (1, 1));
            t.advance_to(P0, Step::End);
            assert_eq!(hl(t, P1), (0, 30), "not yet");
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(hl(t, P1), (0, 30));
            t.settle();
            assert_eq!(t.stack_len(), 1);
            assert_eq!(t.obj_now(t.g.stack[0]).controller, P0);
            // Cast during an upkeep: the next turn's, not this one.
            cast_modes(t, n, &[0], &[pl(P0)]);
            assert_eq!((hl(t, P0), hl(t, P1)), ((0, 30), (1, 29)));
            t.advance_to(P1, Step::PostcombatMain);
            assert_eq!((hl(t, P0), hl(t, P1)), ((0, 30), (2, 28)));
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!((hl(t, P0), hl(t, P1)), ((1, 29), (2, 28)));
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!(hl(t, P0).1, 28, "only P0's draw step since");
            assert_eq!(hl(t, P1), (2, 28), "it triggered only once");
            *t = TestGame::new(2);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let a = with_p1p1(t, P1, "Hill Giant", 1);
            let b = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(mine)]);
            targets_were(t, 0, &objs(&[mine, a, b]), (1, 1));
            works(t, mine, &[KeywordKind::Flying]);
            assert!(!kw(t, a, KeywordKind::Flying));
            t.g.tap(a);
            cast_modes(t, n, &[2], &[obj(a)]);
            choose_one_of(t, &[0, 1, 2]);
            targets_were(t, 0, &objs(&[a, b]), (1, 1));
            assert!(t.obj_now(a).phased_out && !t.obj_now(b).phased_out);
            assert!(!t.obj_now(r).phased_out && !t.obj_now(mine).phased_out);
            assert!(
                !t.g.permanents().any(|o| o.id == a),
                "treated as though it doesn't exist"
            );
            after_turn(t);
            assert!(!kw(t, mine, KeywordKind::Flying), "until end of turn");
            assert!(!t.obj_now(a).phased_out, "in its controller's untap step");
            assert!(!tapped(t, a), "before they untap");
            assert_eq!(pt(t, a), (4, 4));
        }),
        // "Choose one — / • Target player draws two cards. / • Target player discards two
        // cards."
        ("Consult the Necrosages", |t, n| {
            cr!("701.9b");
            target_draws_two(n, 0, 20);
            target_discards_two(n, 1);
            cast_modes(t, n, &[1], &[pl(P0)]);
            choose_one_of(t, &[0, 1]);
        }),
        // "Choose one — / • Target player draws two cards and loses 2 life. / • Target
        // creature gets +2/+2 and gains lifelink until end of turn."
        ("Reverent Howl", |t, n| {
            cr!("119.3", "702.15b", "611.2a");
            target_draws_two(n, 0, 18);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[1], &[obj(mine)]);
            choose_one_of(t, &[0, 1]);
            targets_were(t, 0, &objs(&[mine, theirs]), (1, 1));
            assert_eq!((pt(t, mine), pt(t, theirs)), ((4, 4), (3, 3)));
            assert!(!kw(t, theirs, KeywordKind::Lifelink));
            assert_eq!((hl(t, P0), t.life(P0)), ((0, 30), 20));
            attack_p1(t, &[mine]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 16));
            assert!(t.on_battlefield(r));
            after_turn(t);
            assert_eq!(pt(t, mine), (2, 2));
            assert!(!kw(t, mine, KeywordKind::Lifelink));
        }),
        // "Choose one — / • You draw two cards and you lose 2 life. / • Creatures your
        // opponents control get -1/-1 until end of turn."
        ("Gruesome Realization", |t, n| {
            cr!("119.3", "611.2c", "704.5f");
            *t = TestGame::new(3);
            cast_modes(t, n, &[0], &[]);
            choose_one_of(t, &[0, 1]);
            assert_eq!((hl(t, P0), t.life(P0)), ((2, 28), 18));
            assert_eq!((hl(t, P1), t.life(P1)), ((0, 30), 20));
            let mine = t.battlefield(P0, "Grizzly Bears");
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P2, "Grizzly Bears");
            let small = t.battlefield(P2, "Llanowar Elves");
            let train = t.battlefield(P1, "Aradara Express");
            cast_modes(t, n, &[1], &[]);
            let late = t.battlefield(P1, "Grizzly Bears");
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (1, 1)));
            assert_eq!(t.zone(small), Zone::Graveyard(P2));
            assert_eq!((pt(t, mine), pt(t, late)), ((2, 2), (2, 2)));
            crewed_later(t, train);
            assert_eq!((hl(t, P0), t.life(P0)), ((2, 28), 18));
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (2, 2)));
        }),
    ]);
}
