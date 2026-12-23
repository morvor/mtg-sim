//! Structure-coverage tests (item `verified-gap-5`): static abilities that grant a
//! returning ability ("All Slivers have ...", "Equipped creature has ...", "each of those
//! creatures has ..."), that put a card from a hand onto the battlefield under a condition
//! (threshold, a station's 7+), or that replace a land's entering. Each case checks who
//! has the ability and who doesn't, before and after the source leaves or the condition
//! changes, and uses it: what it costs, what it moves and for whom.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_return_b::*;
use super::vg5_return_b2::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kw::soulbond::partner;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// How many of `id`'s activated or triggered abilities have a text containing `text`.
fn has_ability(t: &mut TestGame, id: ObjectId, text: &str) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| {
            matches!(
                a.kind,
                AbilityKind::Activated(_) | AbilityKind::Triggered(_)
            )
        })
        .filter(|a| a.text.to_lowercase().contains(text))
        .count()
}

/// The cards P0 has in hand for a "you may put a creature card ..." case: a creature card,
/// an artifact creature card, and decoys.
fn creatures_in_hand(t: &mut TestGame) -> (ObjectId, ObjectId, Vec<ObjectId>) {
    let a = t.hand(P0, "Hill Giant");
    let b = t.hand(P0, "Ornithopter");
    let d = ["Sol Ring", "Forest", "Shock"].map(|k| t.hand(P0, k));
    t.hand(P1, "Grizzly Bears");
    (a, b, d.to_vec())
}

/// Checks that P0's last choice was which of `a` and `b` to put onto the battlefield, and
/// that `a` entered and the rest stayed.
fn put_one(t: &TestGame, a: ObjectId, b: ObjectId, rest: &[ObjectId]) {
    let (o, lo, hi) = last_choice(t, P0);
    assert_eq!((lo, hi), (1, 1));
    same_set(&o, &objs(&[a, b]), "a creature card from your hand");
    entered(t, &[a], P0, false);
    stayed(t, &[b]);
    stayed(t, rest);
}

#[test]
fn statics_that_put_creature_cards_from_your_hand() {
    cr!("608.2d", "110.2a", "400.7", "611.3a");
    cases(&[
        // "7+ | Flying / Whenever this Spacecraft attacks, you may put a creature card from
        // your hand onto the battlefield." 4/5.
        ("Sledge-Class Seedship", |t, n| {
            cr!("722.2", "702.184a", "508.1");
            let ship = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let (a, b, rest) = creatures_in_hand(t);
            t.g.add_counters(obj(ship), "charge", 6, None);
            assert!(!is_a(t, ship, CardType::Creature), "six counters");
            assert!(!kw(t, ship, KeywordKind::Flying));
            assert_eq!(has_ability(t, ship, "whenever"), 0);
            // Stationed with a 2/2: eight.
            t.answer_choose(P0, &[obj(bear)]);
            t.activate(P0, ship, 0, &[]).expect("station");
            t.resolve_all();
            assert!(tapped(t, bear));
            assert_eq!(t.counters(ship, "charge"), 8);
            assert!(is_a(t, ship, CardType::Creature) && is_a(t, ship, CardType::Artifact));
            assert_eq!(pt(t, ship), (4, 5));
            assert!(kw(t, ship, KeywordKind::Flying));
            alone(t, ship);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(a)]);
            declared(t, &[ship]);
            put_one(t, a, b, &rest);
            // Exactly seven counters; declined.
            let mut t2 = TestGame::new(2);
            let ship = t2.battlefield(P0, n);
            t2.g.add_counters(obj(ship), "charge", 7, None);
            let a = t2.hand(P0, "Hill Giant");
            assert_eq!(pt(&mut t2, ship), (4, 5));
            works(&mut t2, ship, &[KeywordKind::Flying]);
            t2.answer_yes(P0, false);
            declared(&mut t2, &[ship]);
            assert_eq!(yes_nos(&t2, P0), 1, "you may");
            stayed(&t2, &[a]);
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, this
        // enchantment has 'Whenever an opponent casts a spell, you may put a creature card
        // from your hand onto the battlefield.'"
        ("Hunting Grounds", |t, n| {
            cr!("603.2");
            t.battlefield(P0, n);
            for _ in 0..6 {
                t.graveyard(P0, "Swamp");
            }
            for _ in 0..8 {
                t.graveyard(P1, "Swamp");
            }
            let (a, b, rest) = creatures_in_hand(t);
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            assert_eq!(yes_nos(t, P0), 0, "six cards");
            t.graveyard(P0, "Swamp");
            assert_eq!(gy(t, P0).len(), 7, "exactly seven");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(a)]);
            // It resolves before the spell.
            let c = pay(t, P1, "Shock");
            t.cast(P1, c).target(P0).go();
            t.resolve();
            assert_eq!(t.stack_len(), 1);
            put_one(t, a, b, &rest);
            t.resolve_all();
            // Your own spell doesn't trigger it.
            cast_resolve(t, P0, "Opt", &[]);
            assert_eq!(yes_nos(t, P0), 1, "an opponent casts");
            t.answer_yes(P0, false);
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            assert_eq!(yes_nos(t, P0), 2, "you may");
            stayed(t, &[b]);
            // Below seven again.
            let g = gy(t, P0);
            for id in &g[..2] {
                t.g.move_object(
                    *id,
                    Zone::Exile,
                    mtg_engine::events::MoveCause::Effect,
                    None,
                );
            }
            assert_eq!(gy(t, P0).len(), 6);
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            assert_eq!(yes_nos(t, P0), 2);
        }),
    ]);
}

#[test]
fn statics_that_grant_a_returning_ability() {
    cr!("613.1f", "611.3a", "400.3", "400.7", "602.2b");
    cases(&[
        // "All Slivers have 'Pay 2 life: Return this permanent to its owner's hand.'"
        ("Hibernation Sliver", |t, n| {
            cr!("119.4");
            let hib = t.battlefield(P0, n);
            let mine = stolen(t, P1, "Metallic Sliver", P0);
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let other = t.battlefield(P1, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            for s in [hib, mine, theirs, other] {
                assert_eq!(has_ability(t, s, "return"), 1);
            }
            assert_eq!(has_ability(t, bear, "return"), 0, "not a Sliver");
            act(t, P0, mine, "return", &[]).unwrap();
            assert_eq!((t.life(P0), t.life(P1)), (18, 20), "2 life is paid");
            t.resolve_all();
            moved(t, &[mine], Zone::Hand(P1));
            stayed(t, &[hib, theirs, other]);
            // An opponent's Sliver has it too: only its controller uses it.
            assert!(act(t, P0, theirs, "return", &[]).is_err());
            act(t, P1, theirs, "return", &[]).unwrap();
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (18, 18));
            moved(t, &[theirs], Zone::Hand(P1));
            // Life that can't be paid.
            t.g.players[P1.idx()].life = 1;
            assert!(act(t, P1, other, "return", &[]).is_err());
            t.g.players[P1.idx()].life = 2;
            // The Hibernation Sliver returns itself; the others lose the ability.
            act(t, P0, hib, "return", &[]).unwrap();
            t.resolve_all();
            moved(t, &[hib], Zone::Hand(P0));
            assert_eq!(has_ability(t, other, "return"), 0);
        }),
        // "Equipped creature has '{1}, {T}: Tap target creature. Return Trusty Boomerang to
        // its owner's hand.'"
        ("Trusty Boomerang", |t, n| {
            cr!("702.6a", "302.6");
            let boom = stolen(t, P1, n, P0);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let elf = t.battlefield_sick(P0, "Goblin Piker");
            let foe = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Welding Jar");
            assert_eq!(has_ability(t, bear, "tap target"), 0, "not equipped");
            t.lands(P0, "Wastes", 1);
            // Equipping a creature that came under P0's control this turn: no {T} yet.
            assert!(t.g.attach(boom, obj(elf)));
            assert_eq!(has_ability(t, elf, "tap target"), 1);
            assert!(act(t, P0, elf, "tap target", &[obj(foe)]).is_err());
            t.clear_answers();
            assert!(t.g.attach(boom, obj(bear)));
            assert_eq!(has_ability(t, elf, "tap target"), 0, "no longer equipped");
            assert_eq!(has_ability(t, bear, "tap target"), 1);
            act(t, P0, bear, "tap target", &[obj(foe)]).unwrap();
            offers(t, &objs(&[foe, bear, elf]), &objs(&[ring, boom]));
            assert!(tapped(t, bear) && lands_left(t, P0) == 0, "the cost");
            stayed(t, &[boom]);
            t.resolve_all();
            assert!(tapped(t, foe));
            moved(t, &[boom], Zone::Hand(P1));
            stayed(t, &[bear, foe]);
            assert_eq!(has_ability(t, bear, "tap target"), 0);
            // Without the {1}.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            on(&mut t2, n, b);
            assert!(act(&mut t2, P0, b, "tap target", &[obj(b)]).is_err());
        }),
        // "As long as ~ is paired with another creature, each of those creatures has 'When
        // this creature dies, you may return it to the battlefield under its owner's
        // control at the beginning of your next upkeep.'"
        ("Breathkeeper Seraph", |t, n| {
            cr!("702.95a", "702.95e", "603.7a", "603.10a");
            let text = "dies";
            // The partner dies, then the Seraph, unpaired now, dies too.
            let (seraph, mate) = pair(t, n, true);
            let third = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Craw Wurm");
            assert_eq!(has_ability(t, seraph, text), 1);
            assert_eq!(has_ability(t, mate, text), 1);
            assert_eq!(has_ability(t, third, text), 0, "not paired");
            assert_eq!(has_ability(t, theirs, text), 0);
            t.answer_yes(P0, true);
            kill(t, mate);
            assert_eq!(has_ability(t, seraph, text), 0, "unpaired");
            kill(t, seraph);
            kill(t, third);
            assert_eq!(t.zone(mate), Zone::Graveyard(P1), "not yet");
            t.advance_to(P1, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.zone(mate), Zone::Graveyard(P1), "your upkeep");
            p0_upkeep(t);
            entered(t, &[mate], P1, false);
            for id in [seraph, third] {
                assert_eq!(t.zone(id), Zone::Graveyard(P0));
            }
            // The Seraph dies while paired: it has the ability too. The mate loses it.
            let mut t2 = TestGame::new(2);
            let (seraph, mate) = pair(&mut t2, n, true);
            t2.answer_yes(P0, true);
            kill(&mut t2, seraph);
            assert_eq!(has_ability(&mut t2, mate, text), 0);
            kill(&mut t2, mate);
            t2.advance_to(P1, Step::Upkeep);
            p0_upkeep(&mut t2);
            entered(&t2, &[seraph], P0, false);
            assert_eq!(t2.zone(mate), Zone::Graveyard(P1));
            // Declined; and never paired.
            let mut t3 = TestGame::new(2);
            let (_, mate) = pair(&mut t3, n, true);
            let k = yes_nos(&t3, P0);
            t3.answer_yes(P0, false);
            kill(&mut t3, mate);
            t3.advance_to(P1, Step::Upkeep);
            p0_upkeep(&mut t3);
            assert_eq!(yes_nos(&t3, P0), k + 1, "you may");
            assert_eq!(t3.zone(mate), Zone::Graveyard(P1));
            let mut t4 = TestGame::new(2);
            let (seraph, mate) = pair(&mut t4, n, false);
            assert_eq!(has_ability(&mut t4, seraph, text), 0);
            assert_eq!(has_ability(&mut t4, mate, text), 0);
        }),
    ]);
}

/// The Breathkeeper Seraph `n` enters under P0's control and is paired (or not) with a
/// Hill Giant P0 controls and P1 owns; returns both.
fn pair(t: &mut TestGame, n: &str, paired: bool) -> (ObjectId, ObjectId) {
    let mate = stolen(t, P1, "Hill Giant", P0);
    let seraph = t.enter(P0, n);
    t.settle();
    if paired {
        t.answer_choose(P0, &[obj(mate)]);
    } else {
        t.answer_choose(P0, &[]);
    }
    t.resolve_all();
    t.clear_answers();
    assert_eq!(partner(&t.g, seraph), paired.then_some(mate));
    (seraph, mate)
}

#[test]
fn soldevi_excavations_enters_only_for_an_untapped_island() {
    cr!("614.1a", "614.6", "614.12a", "701.21a", "116.2a");
    let n = "Soldevi Excavations";
    supported(n);
    // "If this land would enter, sacrifice an untapped Island instead. If you do, put this
    // land onto the battlefield. If you don't, put it into its owner's graveyard."
    let mut t = TestGame::new(2);
    let a = t.battlefield(P0, "Island");
    let b = t.battlefield(P0, "Tropical Island");
    let used = t.battlefield(P0, "Island");
    t.g.objects[used.0 as usize].tapped = true;
    let f = t.battlefield(P0, "Forest");
    let theirs = t.battlefield(P1, "Island");
    let c = t.hand(P0, n);
    t.answer_choose(P0, &[obj(b)]);
    t.play_land(P0, c).unwrap();
    t.resolve_all();
    let (o, lo, hi) = last_choice(&t, P0);
    same_set(&o, &objs(&[a, b]), "an untapped Island you control");
    assert_eq!((lo, hi), (1, 1), "not a choice whether to");
    entered(&t, &[c], P0, false);
    moved(&t, &[b], Zone::Graveyard(P0));
    stayed(&t, &[a, used, f, theirs]);
    // Put onto the battlefield by an effect, it's the same. No untapped Island.
    for by_effect in [false, true] {
        let mut t = TestGame::new(2);
        let used = t.battlefield(P0, "Island");
        t.g.objects[used.0 as usize].tapped = true;
        let f = t.battlefield(P0, "Forest");
        let theirs = t.battlefield(P1, "Island");
        let c = t.hand(P0, n);
        if by_effect {
            t.lands(P0, "Wastes", 2);
            let j = t.hand(P0, "Joint Exploration");
            t.g.objects[used.0 as usize].tapped = false;
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(c)]);
            t.cast(P0, j).kicked(true).go();
        } else {
            t.play_land(P0, c).unwrap();
        }
        t.resolve_all();
        assert_eq!(t.zone(c), Zone::Graveyard(P0));
        assert!(t.named_on_battlefield(n).is_empty());
        stayed(&t, &[used, f, theirs]);
    }
}
