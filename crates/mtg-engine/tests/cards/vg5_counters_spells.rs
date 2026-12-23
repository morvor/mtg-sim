//! verified-gap-5: spells about counters: spells that put counters on what they affect
//! (stun, keyword, oil, charge, -2/-1 and poison counters) or read them, spells that exile
//! themselves with time counters on them, and "counter target spell" with a condition or a
//! cost. One activated ability paid with counters is here too.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_d::{mana, tap_out, ways};
use super::vg5_keywords_common::{mode_range, target_range};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// Gives `p` `n` poison counters.
pub fn poison(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.add_counters(pl(p), "poison", n, None);
}

/// The poison counters of the first `n` players.
pub fn poisons(t: &TestGame, n: usize) -> Vec<u32> {
    t.g.players[..n]
        .iter()
        .map(|p| p.counter("poison"))
        .collect()
}

/// The life totals of the first `n` players.
pub fn lives(t: &TestGame, n: usize) -> Vec<i32> {
    t.g.players[..n].iter().map(|p| p.life).collect()
}

/// Asserts that P0's `name`, which has resolved, is in exile with three time counters on it.
/// Returns it.
fn exiled_with_three(t: &TestGame, name: &str) -> ObjectId {
    let e = t.g.find_in_zone(Zone::Exile, name);
    assert_eq!(e.len(), 1, "{name} is in exile");
    assert!(!t.in_graveyard(P0, name), "not in the graveyard");
    assert_eq!(t.counters(e[0], "time"), 3, "three time counters");
    e[0]
}

/// The card has suspend, so it's suspended (CR 702.62b): P0's next upkeep removes one of
/// its three time counters, P1's upkeep before it doesn't.
fn counts_down(t: &mut TestGame, card: ObjectId) {
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!(t.counters(card, "time"), 3, "not in P1's upkeep");
    p0_upkeep(t);
    assert_eq!(t.counters(card, "time"), 2, "one removed in P0's upkeep");
}

#[test]
fn vg5_spells_exiled_with_time_counters() {
    cr!("608.2c", "702.62a", "702.62b");
    cases(&[
        ("Rousing Refrain", |t, n| {
            // "Add {R} for each card in target opponent's hand. Until end of turn, you don't
            // lose this mana as steps and phases end. Exile Rousing Refrain with three time
            // counters on it."
            cr!("500.5");
            *t = TestGame::new(3);
            for _ in 0..4 {
                t.hand(P1, "Opt");
            }
            t.lands(P2, "Forest", 1);
            t.hand(P2, "Opt");
            t.hand(P0, "Opt");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            let r = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::R);
            assert_eq!(r(t), 4, "one for each card in P1's hand");
            assert_eq!(t.g.player(P1).mana_pool.total(), 0, "for P0 only");
            let card = exiled_with_three(t, n);
            // Other mana is lost as the phase ends; this isn't until the turn ends.
            t.g.players[0].mana_pool.add_type(ManaType::G, 1);
            t.advance_to(P0, Step::BeginningOfCombat);
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::G), 0);
            assert_eq!(r(t), 4, "kept in combat");
            t.advance_to(P0, Step::End);
            assert_eq!(r(t), 4, "kept in the end step");
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(r(t), 0, "until end of turn");
            counts_down(t, card);
        }),
        ("Festering March", |t, n| {
            // "Creatures your opponents control get -1/-1 until end of turn. Exile Festering
            // March with three time counters on it."
            cr!("611.2c");
            *t = TestGame::new(3);
            let [mine, a, b] = [P0, P1, P2].map(|p| t.battlefield(p, "Hill Giant"));
            let one = t.battlefield(P2, "Raging Goblin");
            let vehicle = t.battlefield(P1, "Sky Skiff");
            cast_resolve(t, P0, n, &[]);
            crewed_later(t, vehicle);
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!(pt(t, mine), (3, 3), "P0's creature");
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (2, 2)), "each opponent's");
            assert_eq!(pt(t, late), (3, 3), "a creature that came later");
            assert!(!t.on_battlefield(one), "a 1/1 dies");
            let card = exiled_with_three(t, n);
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 3), (3, 3)));
            counts_down(t, card);
        }),
        ("Inspiring Refrain", |t, n| {
            // "Draw two cards. Exile Inspiring Refrain with three time counters on it."
            // It's suspended, so it's cast again for free when the last one is removed, and
            // is exiled with three time counters again.
            cast_resolve(t, P0, n, &[]);
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [2, 0]);
            let card = exiled_with_three(t, n);
            counts_down(t, card);
            t.advance_to(P1, Step::Upkeep);
            p0_upkeep(t);
            assert_eq!(t.counters(card, "time"), 1);
            t.advance_to(P1, Step::Upkeep);
            tap_out(t, P0);
            t.advance_to(P0, Step::Upkeep);
            let hand = t.hand_size(P0);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 2, "cast again");
            exiled_with_three(t, n);
        }),
        ("Venture Forth", |t, n| {
            // "Exile cards from the top of your library until you exile a land card. Put that
            // card onto the battlefield and the rest on the bottom of your library in a
            // random order. Exile Venture Forth with three time counters on it."
            let deeper = t.library_top(P0, "Forest");
            let land = t.library_top(P0, "Island");
            let rest = [t.library_top(P0, "Opt"), t.library_top(P0, "Hill Giant")];
            let size = t.library_size(P0);
            let theirs = t.library_top(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(top(t, P1), theirs, "your library");
            assert!(t.on_battlefield(land), "the first land card");
            assert_eq!(t.obj_now(land).controller, P0);
            assert!(!tapped(t, land));
            assert_eq!(top(t, P0), deeper, "nothing past the land was exiled");
            assert_eq!(t.library_size(P0), size - 1);
            let bottom: Vec<_> = t.g.player(P0).library[..2].to_vec();
            for c in rest {
                assert!(bottom.contains(&t.g.current(c)), "on the bottom");
            }
            let card = exiled_with_three(t, n);
            counts_down(t, card);
            // Each card is exiled, the land too, and one at a time.
            let mut t = TestGame::new(2);
            let laelia = t.battlefield(P0, "Laelia, the Blade Reforged");
            for c in ["Island", "Opt", "Hill Giant"] {
                t.library_top(P0, c);
            }
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.counters(laelia, "+1/+1"), 3);
            // With no land card in the library, no land comes and every card goes back.
            let mut t = TestGame::new(2);
            let size = t.library_size(P0);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(t.library_size(P0), size);
            exiled_with_three(&t, n);
            assert_eq!(t.g.find_in_zone(Zone::Exile, "Filler"), vec![]);
        }),
        ("Reality Strobe", |t, n| {
            // "Return target permanent to its owner's hand. Exile Reality Strobe with three
            // time counters on it."
            let mine = t.battlefield(P0, "Bonesplitter");
            let theirs = t.battlefield(P1, "Hill Giant");
            // P1 controls it, P0 owns it.
            t.g.objects[theirs.0 as usize].owner = P0;
            let stays = t.battlefield(P1, "Hill Giant");
            let land = t.battlefield(P1, "Forest");
            let card = t.graveyard(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(theirs)]);
            offers(
                t,
                &[obj(mine), obj(theirs), obj(land)],
                &[pl(P1), obj(card)],
            );
            assert_eq!(t.zone(theirs), Zone::Hand(P0), "its owner's hand");
            assert!([stays, land, mine].iter().all(|x| t.on_battlefield(*x)));
            let card = exiled_with_three(t, n);
            counts_down(t, card);
        }),
        ("Cyclical Evolution", |t, n| {
            // "Target creature gets +3/+3 until end of turn. Exile Cyclical Evolution with
            // three time counters on it."
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(theirs)]);
            offers(t, &[obj(mine), obj(theirs)], &[obj(axe), pl(P0)]);
            assert_eq!((pt(t, theirs), pt(t, mine)), ((6, 6), (3, 3)));
            let card = exiled_with_three(t, n);
            after_turn(t);
            assert_eq!(pt(t, theirs), (3, 3));
            counts_down(t, card);
        }),
    ]);
}

/// How many yes/no questions `p` has been asked.
fn yes_no_asked(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Whether P0 was offered an optional additional cost.
fn cost_offered(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::OptionalCost { .. }))
}

/// Where P0's Dragon is as the counterspell is cast.
#[derive(Clone, Copy, PartialEq)]
enum Dragon {
    Nowhere,
    Hand,
    /// Controlled as the spell is cast, but gone before it resolves.
    Battlefield,
    /// Entering after the spell was cast.
    Late,
}

/// P1's Grizzly Bears spell meets P0's counterspell `n` while P1 has `spare` more mana and
/// is willing to pay or not; an optional additional cost P0 is offered is paid if `cost`.
/// Returns whether the Bears were countered, how much of P1's spare mana was spent, and
/// whether P1 was asked to pay.
fn unless_pays(
    n: &str,
    dragon: Dragon,
    cost: bool,
    spare: usize,
    pays: bool,
) -> (bool, usize, bool) {
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    // (P0 has a creature and spare mana, but isn't the one who may pay.)
    t.battlefield(P0, "Hill Giant");
    t.lands(P0, "Wastes", 4);
    let bears = pay(&mut t, P1, "Grizzly Bears");
    let s = t.cast(P1, bears).go();
    t.lands(P1, "Wastes", spare);
    // Neither an enchantment that only mentions Dragons nor P1's Dragon is one for P0.
    t.hand(P0, "Teeming Dragonstorm");
    t.battlefield(P1, "Shivan Dragon");
    t.hand(P1, "Shivan Dragon");
    let mine = match dragon {
        Dragon::Hand => Some(t.hand(P0, "Shivan Dragon")),
        Dragon::Battlefield => Some(t.battlefield(P0, "Shivan Dragon")),
        _ => None,
    };
    t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(cost));
    let c = pay(&mut t, P0, n);
    t.cast(P0, c).target(s).go();
    if let (Dragon::Hand, true) = (dragon, cost) {
        let m = mine.unwrap();
        assert!(mtg_engine::reveal::is_revealed(&t.g, m), "revealed");
        assert_eq!(t.zone(m), Zone::Hand(P0));
    }
    if matches!(dragon, Dragon::Nowhere | Dragon::Late) {
        assert!(!cost_offered(&t), "no Dragon card or permanent of P0's");
    }
    match dragon {
        Dragon::Battlefield => {
            let _ = t.g.destroy(mine.unwrap(), None);
            assert!(!t.on_battlefield(mine.unwrap()));
        }
        Dragon::Late => {
            t.battlefield(P0, "Shivan Dragon");
        }
        _ => {}
    }
    t.answer_yes(P1, pays);
    let before = yes_no_asked(&t, P1);
    let others = yes_no_asked(&t, P0);
    t.resolve_all();
    assert_eq!(yes_no_asked(&t, P0), others, "its controller pays");
    let countered = t.in_graveyard(P1, "Grizzly Bears");
    assert_eq!(
        t.named_on_battlefield("Grizzly Bears").len(),
        usize::from(!countered),
        "countered, or on the battlefield"
    );
    (
        countered,
        spare - untapped(&t, P1, "Wastes"),
        yes_no_asked(&t, P1) > before,
    )
}

#[test]
fn vg5_counterspells() {
    cr!("701.6a", "601.2b");
    cases(&[
        ("Prohibit", |_, n| {
            // {1}{U} "Kicker {2} / Counter target spell if its mana value is 2 or less. If
            // this spell was kicked, counter that spell if its mana value is 4 or less
            // instead."
            cr!("702.33a", "702.33d", "608.2c");
            let countered = |spell: &str, kicked: bool| {
                let mut t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                let c = pay(&mut t, P1, spell);
                let s = t.cast(P1, c).go();
                mana(&mut t, P0, "UCCC");
                let c = t.hand(P0, n);
                t.cast(P0, c).kicked(kicked).target(s).go();
                assert_eq!(
                    t.g.max_mana_available(P0),
                    if kicked { 0 } else { 2 },
                    "the kicker {{2}}"
                );
                t.resolve_all();
                assert!(t.in_graveyard(P0, n), "Prohibit resolved");
                assert_eq!(
                    t.named_on_battlefield(spell).len() + t.g.player(P1).graveyard.len(),
                    1
                );
                t.in_graveyard(P1, spell)
            };
            // Mana values 1 to 5.
            let spells = [
                "Llanowar Elves",
                "Grizzly Bears",
                "Alpine Grizzly",
                "Hill Giant",
                "Air Elemental",
            ];
            assert_eq!(
                spells.map(|s| countered(s, false)),
                [true, true, false, false, false]
            );
            assert_eq!(
                spells.map(|s| countered(s, true)),
                [true, true, true, true, false]
            );
        }),
        ("Dispelling Exhale", |_, n| {
            // {1}{U} "As an additional cost to cast this spell, you may behold a Dragon. /
            // Counter target spell unless its controller pays {2}. If a Dragon was beheld,
            // counter that spell unless its controller pays {4} instead."
            cr!("701.4a", "701.4b", "118.12a");
            ruling!(
                "Dispelling Exhale",
                "Teeming Dragonstorm is a card that cares about Dragons and features Dragons in its art, but it isn’t a Dragon card"
            );
            ruling!(
                "Dispelling Exhale",
                "No matter what happens to that card or permanent after that, it was still beheld"
            );
            let go = |d, cost, spare, pays| unless_pays(n, d, cost, spare, pays);
            // Not beheld: {2}.
            for d in [Dragon::Nowhere, Dragon::Hand, Dragon::Battlefield] {
                assert_eq!(go(d, false, 5, true), (false, 2, true), "paid {{2}}");
            }
            assert_eq!(go(Dragon::Nowhere, false, 5, false), (true, 0, true));
            assert!(
                go(Dragon::Nowhere, false, 1, true).0,
                "one mana isn't enough"
            );
            // Beheld, in hand or on the battlefield: {4}.
            for d in [Dragon::Hand, Dragon::Battlefield] {
                assert_eq!(go(d, true, 5, true), (false, 4, true), "paid {{4}}");
                assert_eq!(go(d, true, 5, false), (true, 0, true), "declined");
                let (countered, spent, _) = go(d, true, 3, true);
                assert_eq!((countered, spent), (true, 0), "three mana isn't enough");
            }
        }),
        ("Silumgar's Scorn", |_, n| {
            // {U}{U} "As an additional cost to cast this spell, you may reveal a Dragon card
            // from your hand. / Counter target spell unless its controller pays {1}. If you
            // revealed a Dragon card or controlled a Dragon as you cast this spell, counter
            // that spell instead."
            cr!("118.12a", "601.2i");
            let go = |d, cost, spare, pays| unless_pays(n, d, cost, spare, pays);
            // Without a Dragon, or with a Dragon card that isn't revealed: {1}. A Dragon that
            // enters after the spell was cast doesn't count.
            for d in [Dragon::Nowhere, Dragon::Hand, Dragon::Late] {
                assert_eq!(go(d, false, 3, true), (false, 1, true), "paid {{1}}");
                assert_eq!(go(d, false, 3, false), (true, 0, true), "declined");
            }
            assert!(go(Dragon::Nowhere, false, 0, true).0, "it couldn't pay");
            // Revealed, or controlled as the spell was cast: countered, whatever P1 has.
            assert_eq!(go(Dragon::Hand, true, 3, true), (true, 0, false));
            assert_eq!(go(Dragon::Battlefield, false, 3, true), (true, 0, false));
        }),
    ]);
}

#[test]
fn vg5_poison_spells() {
    cr!("122.1", "608.2c");
    cases(&[
        ("Noxious Assault", |t, n| {
            // "Creatures you control get +2/+2 until end of turn. Whenever a creature blocks
            // this turn, its controller gets a poison counter."
            cr!("611.2c", "603.7b", "509.1h");
            let a = t.battlefield(P0, "Siege Mastodon");
            let b = t.battlefield(P0, "Craw Wurm");
            let [x, y, z] = [0; 3].map(|_| t.battlefield(P1, "Siege Mastodon"));
            let vehicle = t.battlefield(P0, "Ovalchase Dragster");
            cast_resolve(t, P0, n, &[]);
            crewed_later(t, vehicle);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!((pt(t, a), pt(t, b)), ((5, 7), (8, 6)));
            assert_eq!((pt(t, x), pt(t, late)), ((3, 5), (3, 3)));
            // Two creatures block, one doesn't.
            t.attack(&[(a, pl(P1)), (b, pl(P1))], &[(x, a), (y, a)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 12, "the Craw Wurm wasn't blocked");
            assert_eq!(damage(t, a), 6, "the Mastodon was, by two creatures");
            assert_eq!(poisons(t, 2), [0, 2], "one for each");
            assert!(t.on_battlefield(z));
            // The next turn neither lasts.
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((3, 5), (6, 4)));
            t.attack(&[(z, pl(P0))], &[(late, z)]);
            t.resolve_all();
            assert_eq!((damage(t, z), t.life(P0)), (3, 20), "it was blocked");
            assert_eq!(poisons(t, 2), [0, 2]);
        }),
        ("Feed the Infection", |t, n| {
            // "You draw three cards and you lose 3 life. / Corrupted — Each opponent who has
            // three or more poison counters loses 3 life."
            *t = TestGame::new(4);
            for (p, k) in [(P0, 4), (P1, 3), (P2, 2), (P3, 6)] {
                poison(t, p, k);
            }
            cast_resolve(t, P0, n, &[]);
            assert_eq!(lives(t, 4), [17, 17, 20, 17], "P0 lost 3 once");
            assert_eq!([P0, P1, P2, P3].map(|p| t.hand_size(p)), [3, 0, 0, 0]);
            assert_eq!(poisons(t, 4), [4, 3, 2, 6]);
        }),
        ("Infectious Bite", |t, n| {
            // "Target creature you control deals damage equal to its power to target creature
            // you don't control. Each opponent gets a poison counter."
            *t = TestGame::new(3);
            let mine = t.battlefield(P0, "Durkwood Boars");
            let other = t.battlefield(P0, "Craw Wurm");
            let a = t.battlefield(P1, "Siege Mastodon");
            let b = t.battlefield(P2, "Siege Mastodon");
            let axe = t.battlefield(P1, "Bonesplitter");
            let my_axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(mine), obj(b)]);
            let c = target_choices(t, P0);
            assert_eq!(c.len(), 2);
            let has = |l: &Vec<Entity>, e: ObjectId| l.contains(&obj(e));
            assert!(has(&c[0], mine) && has(&c[0], other));
            assert!(!has(&c[0], a) && !has(&c[0], b), "a creature you control");
            assert!(!has(&c[0], my_axe), "a creature");
            assert!(has(&c[1], a) && has(&c[1], b));
            assert!(!has(&c[1], mine) && !has(&c[1], other) && !has(&c[1], axe));
            assert_eq!((damage(t, b), damage(t, a)), (4, 0), "its power, 4");
            assert_eq!(damage(t, mine), 0, "it isn't a fight");
            assert_eq!(poisons(t, 3), [0, 1, 1]);
        }),
        ("Infectious Inquiry", |t, n| {
            // "You draw two cards and you lose 2 life. Each opponent gets a poison counter."
            *t = TestGame::new(3);
            cast_resolve(t, P0, n, &[]);
            assert_eq!([P0, P1, P2].map(|p| t.hand_size(p)), [2, 0, 0]);
            assert_eq!(lives(t, 3), [18, 20, 20]);
            assert_eq!(poisons(t, 3), [0, 1, 1]);
        }),
    ]);
}

/// Casts `n` at an opponent's Siege Mastodon (3/5): it gets +`p`/+`q` until end of turn, and
/// `k` `kind` counters, which stay, with the keyword `kw_` they give if any.
fn pump_and_counter(
    t: &mut TestGame,
    n: &str,
    (p, q): (i32, i32),
    (kind, k): (&str, u32),
    kw_: Option<KeywordKind>,
) {
    let theirs = t.battlefield(P1, "Siege Mastodon");
    let mine = t.battlefield(P0, "Siege Mastodon");
    let axe = t.battlefield(P0, "Bonesplitter");
    if let Some(w) = kw_ {
        assert!(!kw(t, theirs, w));
    }
    cast_resolve(t, P0, n, &[obj(theirs)]);
    offers(t, &[obj(theirs), obj(mine)], &[obj(axe), pl(P1)]);
    assert_eq!(pt(t, theirs), (3 + p, 5 + q), "{n}'s target");
    assert_eq!(pt(t, mine), (3, 5));
    assert_eq!(t.counters(theirs, kind), k, "{kind} counters");
    assert_eq!(t.counters(mine, kind), 0);
    if let Some(w) = kw_ {
        works(t, theirs, &[w]);
        assert!(!kw(t, mine, w));
    }
    after_turn(t);
    assert_eq!(pt(t, theirs), (3, 5), "until end of turn");
    assert_eq!(t.counters(theirs, kind), k, "the counters stay");
    if let Some(w) = kw_ {
        works(t, theirs, &[w]);
        t.g.remove_counters(obj(theirs), kind, 1);
        assert!(!kw(t, theirs, w), "only through the counter");
    }
}

#[test]
fn vg5_pumps_with_counters() {
    cr!("122.1b", "613.1f", "613.4c", "514.2");
    cases(&[
        ("Heightened Reflexes", |t, n| {
            // "Target creature gets +1/+0 until end of turn. Put a first strike counter on
            // it."
            let k = KeywordKind::FirstStrike;
            pump_and_counter(t, n, (1, 0), ("first strike", 1), Some(k));
        }),
        ("Spontaneous Flight", |t, n| {
            // "Target creature gets +2/+2 until end of turn. Put a flying counter on it."
            pump_and_counter(t, n, (2, 2), ("flying", 1), Some(KeywordKind::Flying));
        }),
        ("Fully Grown", |t, n| {
            // "Target creature gets +3/+3 until end of turn. Put a trample counter on it."
            pump_and_counter(t, n, (3, 3), ("trample", 1), Some(KeywordKind::Trample));
        }),
        ("Free from Flesh", |t, n| {
            // "Target creature gets +2/+2 until end of turn. Put two oil counters on it."
            pump_and_counter(t, n, (2, 2), ("oil", 2), None);
        }),
        ("Revelation of Power", |t, n| {
            // "Target creature gets +2/+2 until end of turn. If it has a counter on it, it
            // also gains flying and lifelink until end of turn."
            let plain = t.battlefield(P1, "Siege Mastodon");
            let mine = t.battlefield(P0, "Siege Mastodon");
            let idle = t.battlefield(P0, "Siege Mastodon");
            let axe = t.battlefield(P0, "Bonesplitter");
            // Any kind of counter will do, but on the target.
            t.g.add_counters(obj(mine), "charge", 1, None);
            let both = |t: &mut TestGame, id| {
                (
                    kw(t, id, KeywordKind::Flying),
                    kw(t, id, KeywordKind::Lifelink),
                )
            };
            cast_resolve(t, P0, n, &[obj(plain)]);
            offers(t, &[obj(plain), obj(mine)], &[obj(axe), pl(P0)]);
            assert_eq!(pt(t, plain), (5, 7));
            assert_eq!(both(t, plain), (false, false), "no counter on it");
            assert_eq!(both(t, mine), (false, false), "not the target");
            cast_resolve(t, P0, n, &[obj(mine)]);
            assert_eq!(pt(t, mine), (5, 7));
            works(t, mine, &[KeywordKind::Flying, KeywordKind::Lifelink]);
            assert_eq!(pt(t, idle), (3, 5));
            assert_eq!(both(t, idle), (false, false), "not the target");
            let two = t.battlefield(P0, "Siege Mastodon");
            t.g.add_counters(obj(two), "charge", 2, None);
            cast_resolve(t, P0, n, &[obj(two)]);
            assert_eq!(both(t, two), (true, true), "two counters");
            after_turn(t);
            assert_eq!((pt(t, plain), pt(t, mine)), ((3, 5), (3, 5)));
            assert_eq!(both(t, mine), (false, false), "until end of turn");
        }),
        ("Double Jump // Flying Kick", |t, n| {
            // "Put a flying counter on target creature you control. Until end of turn, it has
            // base power and toughness 5/5."
            cr!("613.4b", "709.3");
            let mine = with_p1p1(t, P0, "Hill Giant", 1);
            let other = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P0, "Bonesplitter");
            let c = t.hand(P0, n);
            // {1}{U}: only that half can be cast with it.
            mana(t, P0, "UC");
            let w = ways(t, P0, c);
            assert_eq!(w.len(), 1);
            t.cast(P0, c).method(w[0].clone()).target(mine).go();
            offers(t, &[obj(mine), obj(other)], &[obj(theirs), obj(axe)]);
            t.resolve_all();
            assert_eq!(pt(t, mine), (6, 6), "base 5/5 and a +1/+1 counter");
            assert_eq!(t.counters(mine, "flying"), 1);
            works(t, mine, &[KeywordKind::Flying]);
            assert_eq!(pt(t, other), (3, 3));
            assert!(!kw(t, other, KeywordKind::Flying));
            after_turn(t);
            assert_eq!(pt(t, mine), (4, 4), "until end of turn");
            assert!(kw(t, mine, KeywordKind::Flying), "the counter stays");
        }),
    ]);
}

#[test]
fn vg5_stun_counters() {
    cr!("122.1d", "701.26a", "608.2c");
    cases(&[
        ("Rapier Wit", |t, n| {
            // "Tap target creature. If it's your turn, put a stun counter on it. / Draw a
            // card."
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(theirs)]);
            offers(t, &[obj(mine), obj(theirs)], &[obj(axe), pl(P1)]);
            assert!(tapped(t, theirs) && !tapped(t, mine) && !tapped(t, axe));
            assert_eq!(t.counters(theirs, "stun"), 1);
            assert_eq!(t.counters(mine, "stun"), 0);
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [1, 0]);
            // The counter is removed instead of it untapping.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(tapped(t, theirs));
            assert_eq!(t.counters(theirs, "stun"), 0);
            // On an opponent's turn, no stun counter.
            let second = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(second)]);
            assert!(tapped(t, second));
            assert_eq!(t.counters(second, "stun"), 0);
            assert_eq!(t.hand_size(P0), 2);
            // Losing its only target, it doesn't resolve.
            ruling!("Rapier Wit", "You won't draw a card");
            let mut t = TestGame::new(2);
            let theirs = t.battlefield(P1, "Hill Giant");
            cast_losing_target(&mut t, n, theirs);
            assert_eq!(t.hand_size(P0), 0);
        }),
        ("Stall Out", |t, n| {
            // "Tap target creature or Vehicle, then put three stun counters on it."
            let theirs = t.battlefield(P1, "Hill Giant");
            let copter = t.battlefield(P1, "Smuggler's Copter");
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(copter)]);
            offers(t, &[obj(theirs), obj(copter), obj(mine)], &[obj(axe)]);
            assert!(tapped(t, copter) && !tapped(t, theirs));
            assert_eq!(t.counters(copter, "stun"), 3);
            // A tapped creature gets the counters too.
            t.g.tap(theirs);
            cast_resolve(t, P0, n, &[obj(theirs)]);
            assert_eq!(t.counters(theirs, "stun"), 3);
            assert_eq!(t.counters(mine, "stun"), 0);
            // One is removed each time they would untap.
            t.advance_to(P1, Step::PrecombatMain);
            assert!(tapped(t, theirs) && tapped(t, copter));
            assert_eq!(
                (t.counters(theirs, "stun"), t.counters(copter, "stun")),
                (2, 2)
            );
        }),
        ("Procrastinate", |t, n| {
            // {X}{U} "Tap target creature. Put twice X stun counters on it."
            cr!("107.3a");
            let theirs = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            cast_x(t, n, 3, &[obj(theirs)]);
            offers(t, &[obj(theirs), obj(mine)], &[obj(axe), pl(P1)]);
            assert_eq!(untapped(t, P0, "Wastes"), 0, "X was paid");
            assert!(tapped(t, theirs) && !tapped(t, mine));
            assert_eq!(t.counters(theirs, "stun"), 6);
            t.advance_to(P1, Step::PrecombatMain);
            assert!(tapped(t, theirs));
            assert_eq!(t.counters(theirs, "stun"), 5);
            // With X = 0 it's only tapped.
            t.set_step(P0, Step::PrecombatMain);
            cast_x(t, n, 0, &[obj(mine)]);
            assert!(tapped(t, mine));
            assert_eq!(t.counters(mine, "stun"), 0);
        }),
        ("Homesickness", |t, n| {
            // "Target player draws two cards. Tap up to two target creatures. Put a stun
            // counter on each of them."
            let [a, b, c] = [0; 3].map(|_| t.battlefield(P1, "Hill Giant"));
            let mine = t.battlefield(P0, "Hill Giant");
            let axe = t.battlefield(P1, "Bonesplitter");
            // One of them is tapped already: it gets a counter all the same.
            t.g.tap(b);
            let s = pay(t, P0, n);
            t.cast(P0, s).target(P1).targets(&[obj(a), obj(b)]).go();
            let ch = target_choices(t, P0);
            assert!(ch[0].contains(&pl(P0)) && ch[0].contains(&pl(P1)));
            offers(t, &[obj(a), obj(b), obj(c), obj(mine)], &[obj(axe), pl(P1)]);
            assert_eq!(target_range(t), (0, 2));
            t.resolve_all();
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [0, 2]);
            assert_eq!(
                [a, b, c, mine].map(|x| tapped(t, x)),
                [true, true, false, false]
            );
            assert_eq!([a, b, c, mine].map(|x| t.counters(x, "stun")), [1, 1, 0, 0]);
            // Up to two: none.
            let mut t = TestGame::new(2);
            let a = t.battlefield(P1, "Hill Giant");
            let s = pay(&mut t, P0, n);
            t.cast(P0, s).target(P0).targets(&[]).go();
            t.resolve_all();
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [2, 0]);
            assert!(!tapped(&t, a));
            assert_eq!(t.counters(a, "stun"), 0);
        }),
    ]);
}

#[test]
fn vg5_spells_that_put_or_use_counters() {
    cr!("122.1", "608.2c");
    cases(&[
        ("Firemind's Research", |t, n| {
            // "{1}{R}, Remove five charge counters from this enchantment: It deals 5 damage
            // to any target."
            cr!("602.2b", "115.4");
            let src = t.battlefield(P0, n);
            let other = t.battlefield(P0, n);
            t.g.add_counters(obj(src), "charge", 4, None);
            t.g.add_counters(obj(other), "charge", 5, None);
            let foes = t.battlefield(P1, "Colossal Dreadmaw");
            let walker = t.battlefield(P1, "Karn, Scion of Urza");
            let axe = t.battlefield(P1, "Bonesplitter");
            mana(t, P0, "RC");
            assert!(
                act(t, P0, src, "remove five", &[obj(foes)]).is_err(),
                "four counters on it (and five on another)"
            );
            t.clear_answers();
            t.g.add_counters(obj(src), "charge", 2, None);
            act(t, P0, src, "remove five", &[obj(foes)]).unwrap();
            offers(
                t,
                &[obj(foes), obj(walker), pl(P0), pl(P1)],
                &[obj(axe), obj(src)],
            );
            assert_eq!(t.counters(src, "charge"), 1, "five removed as a cost");
            assert_eq!(t.g.max_mana_available(P0), 0, "{{1}}{{R}} paid");
            t.resolve_all();
            assert_eq!(damage(t, foes), 5);
            assert_eq!(lives(t, 2), [20, 20]);
            // Not without the mana; at a player.
            assert!(act(t, P0, other, "remove five", &[pl(P1)]).is_err());
            t.clear_answers();
            // Only its controller can, at instant speed.
            t.set_step(P1, Step::Upkeep);
            mana(t, P1, "RC");
            assert!(act(t, P1, other, "remove five", &[pl(P0)]).is_err());
            t.clear_answers();
            mana(t, P0, "RC");
            act(t, P0, other, "remove five", &[pl(P1)]).unwrap();
            t.resolve_all();
            assert_eq!(lives(t, 2), [20, 15]);
            assert_eq!(t.counters(other, "charge"), 0);
        }),
        ("Drill Too Deep", |t, n| {
            // "Choose one — / • Put five charge counters on target Spacecraft or Planet you
            // control. / • Destroy target artifact."
            cr!("700.2a", "701.8a");
            let craft = t.battlefield(P0, "Wurmwall Sweeper");
            let planet = t.battlefield(P0, "Evendo, Waking Haven");
            let theirs = t.battlefield(P1, "Wurmwall Sweeper");
            let their_planet = t.battlefield(P1, "Evendo, Waking Haven");
            let axe = t.battlefield(P0, "Bonesplitter");
            let forest = t.battlefield(P0, "Forest");
            let their_axe = t.battlefield(P1, "Bonesplitter");
            let giant = t.battlefield(P1, "Hill Giant");
            for (target, other) in [(craft, planet), (planet, craft)] {
                let before = t.counters(other, "charge");
                cast_modes(t, n, &[0], &[obj(target)]);
                offers(
                    t,
                    &[obj(craft), obj(planet)],
                    &[obj(theirs), obj(their_planet), obj(axe), obj(forest)],
                );
                assert_eq!(t.counters(target, "charge"), 5);
                assert_eq!(t.counters(other, "charge"), before);
            }
            cast_modes(t, n, &[1], &[obj(their_axe)]);
            assert_eq!(mode_range(t), (1, 1, false));
            offers(
                t,
                &[obj(craft), obj(theirs), obj(axe), obj(their_axe)],
                &[obj(planet), obj(their_planet), obj(giant), obj(forest)],
            );
            assert_eq!(t.zone(their_axe), Zone::Graveyard(P1));
            assert!([craft, theirs, axe, planet]
                .iter()
                .all(|c| t.on_battlefield(*c)));
            assert_eq!(t.counters(theirs, "charge"), 0);
        }),
        ("Contagion", |t, n| {
            // "You may pay 1 life and exile a black card from your hand rather than pay this
            // spell's mana cost. / Distribute two -2/-1 counters among one or two target
            // creatures."
            cr!("601.2d", "122.1a", "118.9");
            t.graveyard(P0, "Vampire Nighthawk");
            t.hand(P1, "Vampire Nighthawk");
            let [a, b, c] = [0; 3].map(|_| t.battlefield(P1, "Siege Mastodon"));
            let mine = t.battlefield(P0, "Siege Mastodon");
            let axe = t.battlefield(P1, "Bonesplitter");
            let s = pay(t, P0, n);
            t.cast(P0, s).targets(&[obj(a), obj(b)]).go();
            offers(t, &[obj(a), obj(b), obj(c), obj(mine)], &[obj(axe), pl(P1)]);
            assert_eq!(target_range(t), (1, 2));
            t.resolve_all();
            assert_eq!([a, b, c].map(|x| pt(t, x)), [(1, 4), (1, 4), (3, 5)]);
            assert_eq!([a, b].map(|x| t.counters(x, "-2/-1")), [1, 1]);
            // Both on one creature; for 1 life and a black card from P0's hand, which the
            // blue one, the one in P0's graveyard and the one in P1's hand aren't.
            tap_out(t, P0);
            let s = t.hand(P0, n);
            let blue = t.hand(P0, "Divination");
            assert_eq!(ways(t, P0, s), vec![], "no black card but itself");
            let black = t.hand(P0, "Vampire Nighthawk");
            let w = ways(t, P0, s);
            assert_eq!(w.len(), 1);
            t.cast(P0, s).method(w[0].clone()).targets(&[obj(c)]).go();
            assert_eq!(lives(t, 2), [19, 20], "1 life paid");
            assert_eq!(t.zone(black), Zone::Exile);
            assert_eq!(t.zone(blue), Zone::Hand(P0));
            t.resolve_all();
            assert_eq!(t.counters(c, "-2/-1"), 2);
            after_turn(t);
            assert_eq!([a, c].map(|x| pt(t, x)), [(1, 4), (-1, 3)], "for good");
        }),
        ("Systems Override", |t, n| {
            // "Gain control of target artifact or creature until end of turn. Untap that
            // permanent. It gains haste until end of turn. If it's a Spacecraft, put ten
            // charge counters on it. If you do, remove ten charge counters from it at the
            // beginning of the next end step."
            cr!("613.1b", "702.10b", "603.7a", "514.2", "118.12");
            let wurm = t.battlefield(P1, "Craw Wurm");
            t.g.tap(wurm);
            let axe = t.battlefield(P1, "Bonesplitter");
            let forest = t.battlefield(P1, "Forest");
            let mine = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(wurm)]);
            offers(t, &[obj(wurm), obj(axe), obj(mine)], &[obj(forest), pl(P1)]);
            assert_eq!(t.obj_now(wurm).controller, P0);
            assert!(!tapped(t, wurm), "untapped");
            assert!(kw(t, wurm, KeywordKind::Haste));
            assert_eq!(t.counters(wurm, "charge"), 0, "not a Spacecraft");
            attack_p1(t, &[wurm]);
            assert_eq!(t.life(P1), 14, "it attacked its owner");
            after_turn(t);
            assert_eq!(t.obj_now(wurm).controller, P1);
            assert!(!kw(t, wurm, KeywordKind::Haste));

            // A Spacecraft with three charge counters: ten more, for this turn.
            let mut t = TestGame::new(2);
            let craft = t.battlefield(P1, "Wurmwall Sweeper");
            t.g.tap(craft);
            t.g.add_counters(obj(craft), "charge", 3, None);
            t.g.add_counters(obj(craft), "+1/+1", 11, None);
            let mine = t.battlefield(P0, "Hill Giant");
            t.g.add_counters(obj(mine), "charge", 12, None);
            assert!(!is_a(&mut t, craft, CardType::Creature));
            cast_resolve(&mut t, P0, n, &[obj(craft)]);
            assert_eq!(t.counters(craft, "charge"), 13);
            assert_eq!(t.obj_now(craft).controller, P0);
            assert!(!tapped(&t, craft) && kw(&mut t, craft, KeywordKind::Haste));
            assert!(is_a(&mut t, craft, CardType::Creature), "at 4+");
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.counters(craft, "charge"), 13);
            p0_end(&mut t);
            assert_eq!(t.counters(craft, "charge"), 3, "ten removed");
            assert_eq!(t.counters(mine, "charge"), 12, "not from another");
            assert_eq!(t.counters(craft, "+1/+1"), 11, "charge counters");
            after_turn(&mut t);
            assert_eq!(t.obj_now(craft).controller, P1);
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(t.counters(craft, "charge"), 3, "only once");

            // "If you do": counters that can't be put on it (Solemnity) aren't removed.
            let mut t = TestGame::new(2);
            let craft = t.battlefield(P1, "Wurmwall Sweeper");
            t.g.add_counters(obj(craft), "charge", 12, None);
            t.battlefield(P1, "Solemnity");
            cast_resolve(&mut t, P0, n, &[obj(craft)]);
            assert_eq!(t.obj_now(craft).controller, P0);
            assert_eq!(t.counters(craft, "charge"), 12);
            p0_end(&mut t);
            assert_eq!(t.counters(craft, "charge"), 12, "none put, none removed");
        }),
        ("Unbreakable Bond", |t, n| {
            // "Return target creature card from your graveyard to the battlefield with a
            // lifelink counter on it."
            cr!("122.1b", "122.6", "702.15b");
            let giant = t.graveyard(P0, "Hill Giant");
            let opt = t.graveyard(P0, "Opt");
            let theirs = t.graveyard(P1, "Hill Giant");
            let live = t.battlefield(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(giant)]);
            offers(t, &[obj(giant)], &[obj(opt), obj(theirs), obj(live)]);
            assert!(t.on_battlefield(giant));
            assert_eq!(t.obj_now(giant).controller, P0);
            assert_eq!(t.counters(giant, "lifelink"), 1);
            assert!(kw(t, giant, KeywordKind::Lifelink));
            assert!(!kw(t, live, KeywordKind::Lifelink));
            // Still in P0's next turn.
            p0_upkeep(t);
            let giant = t.g.current(giant);
            attack_p1(t, &[giant]);
            assert_eq!(lives(t, 2), [23, 17]);
        }),
    ]);
}

/// "That much" is the number of counters the player lost.
#[test]
fn as_much_damage_as_the_player_lost_poison_counters() {
    cr!("120.3a", "608.2c");
    cases(&[("Leeches", |t, n| {
        // "Target player loses all poison counters. Leeches deals that much damage to
        // that player."
        *t = TestGame::new(3);
        for (p, k) in [(P0, 1), (P1, 4), (P2, 2)] {
            poison(t, p, k);
        }
        t.g.add_counters(pl(P1), "energy", 3, None);
        let bears = t.battlefield(P1, "Grizzly Bears");
        cast_resolve(t, P0, n, &[pl(P1)]);
        offers(t, &[pl(P0), pl(P1), pl(P2)], &[obj(bears)]);
        assert_eq!(poisons(t, 3), [1, 0, 2]);
        assert_eq!(lives(t, 3), [20, 16, 20]);
        assert_eq!(t.g.player(P1).counter("energy"), 3, "only poison counters");
        // It's damage (not loss of life), which can be prevented.
        let mut t = TestGame::new(2);
        poison(&mut t, P1, 4);
        cast_resolve(&mut t, P1, "Riot Control", &[]);
        assert_eq!(t.life(P1), 20);
        cast_resolve(&mut t, P0, n, &[pl(P1)]);
        assert_eq!((poisons(&t, 2)[1], t.life(P1)), (0, 20), "prevented");
    })]);
}
