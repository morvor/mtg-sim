//! Structure-coverage tests (item `verified-gap-3`, round 2): triggered abilities that put
//! +1/+1 counters — on entering (with modes, conditions and riders), on other permanents
//! entering or dying, on spells, landfall, upkeep, end step and combat — each alone keeping
//! a round-trip card from being verified. Each case provokes its trigger, checks the
//! counters and riders, and provokes a near miss for every qualifier; every "may" is
//! declined once and every target restriction gets a decoy.

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

use KeywordKind as K;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

fn p1p1(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "+1/+1")
}

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

fn yes_no_asked(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
}

/// P1 casts `name` during its own turn (aimed at `targets`); it resolves.
fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) {
    t.set_step(P1, Step::PrecombatMain);
    cast_resolve(t, P1, name, targets);
}

/// `p` cycles the card `c` from its hand (paying with lands added for it).
fn cycle(t: &mut TestGame, p: PlayerId, c: ObjectId, land: &str, n: usize) {
    t.lands(p, land, n);
    super::structure_activated_2::act(t, p, c, "cycling", &[]).expect("cycling");
    t.resolve_all();
}

fn p1_upkeep(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
}

#[test]
fn counters_on_entering() {
    cr!("603.2", "603.6a", "122.1", "122.6");
    cases(&[
        // "When this creature enters, put a +1/+1 counter on target creature you don't
        // control."
        ("Hunter of Eyeblights", |t, n| {
            let mine = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(theirs)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(mine)) && !offered(t).contains(&obj(c)));
            assert_eq!((p1p1(t, theirs), p1p1(t, mine)), (1, 0));
        }),
        // "When this creature enters, mill two cards, then put a +1/+1 counter on this
        // creature for each artifact and/or creature card in your graveyard."
        ("Ooze Patrol", |t, n| {
            t.graveyard(P0, "Forest");
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P0, "Ornithopter");
            t.graveyard(P1, "Grizzly Bears");
            t.library_top(P0, "Sol Ring");
            t.library_top(P0, "Lightning Bolt");
            let c = etb(t, P0, n);
            assert_eq!(t.graveyard_size(P0), 5, "milled two");
            assert_eq!(
                p1p1(t, c),
                3,
                "Grizzly Bears, Sol Ring and Ornithopter (an artifact creature counts once), \
                 not the land, the instant or the opponent's card"
            );
        }),
        // "When this creature enters, put a +1/+1 counter on each other artifact creature
        // you control. Modular 2"
        ("Arcbound Shikari", |t, n| {
            let o = t.battlefield(P0, "Ornithopter");
            let theirs = t.battlefield(P1, "Ornithopter");
            let b = t.battlefield(P0, "Grizzly Bears");
            let c = etb(t, P0, n);
            assert_eq!(p1p1(t, o), 1);
            assert_eq!(
                (p1p1(t, theirs), p1p1(t, b)),
                (0, 0),
                "yours; artifact creatures"
            );
            assert_eq!(p1p1(t, c), 2, "modular 2 only: other artifact creatures");
        }),
        // "When this creature enters, put a number of +1/+1 counters on it equal to your
        // devotion to green."
        ("Reverent Hunter", |t, n| {
            ruling!("Reverent Hunter", "Numeric mana symbols ({0}, {1}, and so on) in mana costs of permanents you control don't count toward your devotion");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P1, "Llanowar Elves");
            let c = etb(t, P0, n);
            assert_eq!(p1p1(t, c), 3, "{{G}}, {{G}} and its own {{G}}");
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on this creature.
        // • You gain 4 life."
        ("Trufflesnout", |t, n| {
            mode(t, 0);
            let c = etb(t, P0, n);
            assert_eq!((p1p1(t, c), t.life(P0)), (1, 20));
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 1);
            let c = etb(&mut t2, P0, n);
            assert_eq!((p1p1(&t2, c), t2.life(P0)), (0, 24));
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on this creature.
        // • Return target artifact or enchantment card from your graveyard to your hand."
        ("Trusty Retriever", |t, n| {
            mode(t, 0);
            let c = etb(t, P0, n);
            assert_eq!(p1p1(t, c), 1);
            let mut t2 = TestGame::new(2);
            let r = t2.graveyard(P0, "Sol Ring");
            let b = t2.graveyard(P0, "Grizzly Bears");
            let a = t2.graveyard(P0, "Glorious Anthem");
            let theirs = t2.graveyard(P1, "Sol Ring");
            mode(&mut t2, 1);
            t2.answer_targets(P0, &[obj(r)]);
            let c = etb(&mut t2, P0, n);
            assert!(
                !offered(&t2).contains(&obj(b)),
                "an artifact or enchantment card"
            );
            assert!(offered(&t2).contains(&obj(a)), "an enchantment card");
            assert!(!offered(&t2).contains(&obj(theirs)), "your graveyard");
            assert!(t2.in_hand(P0, "Sol Ring"));
            assert_eq!(p1p1(&t2, c), 0);
        }),
        // "When this creature enters, choose one — • Put two +1/+1 counters on this
        // creature. • Destroy target artifact or enchantment. • You gain 4 life."
        ("Knight of Autumn", |t, n| {
            mode(t, 0);
            let c = etb(t, P0, n);
            assert_eq!((p1p1(t, c), t.life(P0)), (2, 20));
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 2);
            let c = etb(&mut t2, P0, n);
            assert_eq!((p1p1(&t2, c), t2.life(P0)), (0, 24));
            let mut t3 = TestGame::new(2);
            let r = t3.battlefield(P1, "Sol Ring");
            let a = t3.battlefield(P1, "Glorious Anthem");
            let b = t3.battlefield(P1, "Grizzly Bears");
            mode(&mut t3, 1);
            t3.answer_targets(P0, &[obj(a)]);
            let c = etb(&mut t3, P0, n);
            assert!(offered(&t3).contains(&obj(r)), "an artifact");
            assert!(
                !offered(&t3).contains(&obj(b)),
                "an artifact or enchantment"
            );
            assert!(!t3.on_battlefield(a) && t3.on_battlefield(r));
            assert_eq!((p1p1(&t3, c), t3.life(P0)), (0, 20));
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on this creature.
        // • Return target creature to its owner's hand."
        ("Aven Surveyor", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            mode(t, 0);
            let c = etb(t, P0, n);
            assert_eq!(p1p1(t, c), 1);
            assert!(t.on_battlefield(b));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            mode(&mut t2, 1);
            t2.answer_targets(P0, &[obj(b)]);
            let c = etb(&mut t2, P0, n);
            assert!(!offered(&t2).contains(&obj(r)), "a creature");
            assert_eq!(t2.zone(b), Zone::Hand(P1));
            assert_eq!(p1p1(&t2, c), 0);
        }),
        // "When this creature enters, put a +1/+1 counter on target creature and you gain
        // 1 life."
        ("Sunshower Druid", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, n);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!((p1p1(t, b), t.life(P0)), (1, 21));
        }),
        // "When this creature enters, you may put a +1/+1 counter on another target
        // creature."
        ("Living Totem", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(c)), "another");
            assert_eq!(p1p1(t, b), 1);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, n);
            assert_eq!(p1p1(&t2, b), 0, "declined");
        }),
        // "When this creature enters, return up to one target non-Faerie, nonland
        // permanent you control to its owner's hand. If a permanent was returned this way,
        // put a +1/+1 counter on this creature."
        ("Nurturing Pixie", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let f = t.battlefield(P0, "Plains");
            let fa = t.battlefield(P0, "Faerie Miscreant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            for d in [f, fa, theirs, c] {
                assert!(
                    !offered(t).contains(&obj(d)),
                    "non-Faerie, nonland, you control"
                );
            }
            assert_eq!(t.zone(b), Zone::Hand(P0));
            assert_eq!(p1p1(t, c), 1);
            let mut t2 = TestGame::new(2);
            t2.answer_targets(P0, &[]);
            let c = etb(&mut t2, P0, n);
            assert_eq!(p1p1(&t2, c), 0, "nothing returned");
        }),
        // "When this creature enters, return up to one other target permanent you control
        // to its owner's hand. If you do, put a +1/+1 counter on this creature."
        ("Mirkwood Nurturer", |t, n| {
            let f = t.battlefield(P0, "Plains");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(f)]);
            let c = etb(t, P0, n);
            assert!(!offered(t).contains(&obj(theirs)) && !offered(t).contains(&obj(c)));
            assert_eq!(t.zone(f), Zone::Hand(P0));
            assert_eq!(p1p1(t, c), 1);
            let mut t2 = TestGame::new(2);
            t2.answer_targets(P0, &[]);
            let c = etb(&mut t2, P0, n);
            assert_eq!(p1p1(&t2, c), 0, "nothing returned");
        }),
        // "When this creature enters, return up to one other target creature you control
        // to its owner's hand. If it was a Soldier, put a +1/+1 counter on this creature."
        ("Zephyr Sentinel", |t, n| {
            let s = t.battlefield(P0, "Elite Vanguard");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(s)]);
            let c = etb(t, P0, n);
            for d in [c, theirs, r] {
                assert!(
                    !offered(t).contains(&obj(d)),
                    "another creature you control"
                );
            }
            assert_eq!(t.zone(s), Zone::Hand(P0));
            assert_eq!(p1p1(t, c), 1);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_targets(P0, &[obj(b)]);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.zone(b), Zone::Hand(P0));
            assert_eq!(p1p1(&t2, c), 0, "not a Soldier");
        }),
        // "When this creature enters, bolster 2. Whenever a creature you control with a
        // +1/+1 counter on it attacks, tap target creature defending player controls."
        ("Elite Scaleguard", |t, n| {
            let e = t.battlefield(P0, "Llanowar Elves");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Llanowar Elves");
            let c = etb(t, P0, n);
            assert_eq!(
                (p1p1(t, e), p1p1(t, b), p1p1(t, c)),
                (2, 0, 0),
                "the least toughness you control"
            );
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(theirs)]);
            attack_p1(t, &[b]);
            assert!(!tapped(t, theirs), "no counter on the attacker");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            t.answer_targets(P0, &[obj(theirs)]);
            attack_p1(t, &[e]);
            assert!(!offered(t).contains(&obj(b)), "defending player controls");
            assert!(tapped(t, theirs));
            // An opponent's creature with a +1/+1 counter attacking: no trigger.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let mine = t2.battlefield(P0, "Grizzly Bears");
            t2.set_step(P1, Step::PrecombatMain);
            let x = t2.battlefield(P1, "Grizzly Bears");
            with_p1p1_add(&mut t2, x, 1);
            t2.attack(&[(x, pl(P0))], &[]);
            t2.resolve_all();
            assert!(target_choices(&t2, P0).is_empty(), "a creature you control");
            assert!(!tapped(&t2, mine));
        }),
        // "When this creature enters, choose one — • Destroy up to one target artifact.
        // • Sacrifice an artifact. If you do, put two +1/+1 counters on this creature."
        ("Gearbane Orangutan", |t, n| {
            let r = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Grizzly Bears");
            mode(t, 1);
            t.answer_choose(P0, &[obj(r)]);
            let c = etb(t, P0, n);
            assert_eq!(last_offered(t), vec![obj(r)], "an artifact");
            assert!(!t.on_battlefield(r) && t.on_battlefield(b), "sacrificed");
            assert_eq!(p1p1(t, c), 2);
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 1);
            let c = etb(&mut t2, P0, n);
            assert_eq!(p1p1(&t2, c), 0, "no artifact to sacrifice");
            let mut t3 = TestGame::new(2);
            let r = t3.battlefield(P1, "Sol Ring");
            let b = t3.battlefield(P1, "Grizzly Bears");
            mode(&mut t3, 0);
            t3.answer_targets(P0, &[obj(r)]);
            let c = etb(&mut t3, P0, n);
            assert!(!offered(&t3).contains(&obj(b)), "an artifact");
            assert!(!t3.on_battlefield(r));
            assert_eq!(p1p1(&t3, c), 0);
        }),
        // "When this Aura enters, put a +1/+1 counter on enchanted creature. At the
        // beginning of your upkeep, double the number of +1/+1 counters on enchanted
        // creature."
        ("Hydra's Growth", |t, n| {
            ruling!("Hydra's Growth", "To double the number of +1/+1 counters on a creature, put a number of +1/+1 counters on it equal to the number it already has.");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert_eq!(p1p1(t, b), 1);
            p1_upkeep(t);
            assert_eq!(p1p1(t, b), 1, "an opponent's upkeep");
            p0_upkeep(t);
            assert_eq!(p1p1(t, b), 2);
            next_turn(t);
            p0_upkeep(t);
            assert_eq!(p1p1(t, b), 4, "doubled: two more");
        }),
        // "When this creature enters, mill three cards. You may put a noncreature, nonland
        // card from among the cards milled this way into your hand. If you don't, put a
        // +1/+1 counter on this creature."
        ("Fallaji Archaeologist", |t, n| {
            let r = t.library_top(P0, "Sol Ring");
            let b = t.library_top(P0, "Grizzly Bears");
            let f = t.library_top(P0, "Forest");
            t.answer_choose_moved(P0, &[obj(r)]);
            let c = etb(t, P0, n);
            let o = last_offered(t);
            assert!(!o.contains(&obj(t.g.current(b))) && !o.contains(&obj(t.g.current(f))));
            assert!(t.in_hand(P0, "Sol Ring"));
            assert_eq!(p1p1(t, c), 0);
            let mut t2 = TestGame::new(2);
            t2.library_top(P0, "Sol Ring");
            t2.answer_choose(P0, &[]);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.graveyard_size(P0), 3);
            assert_eq!(p1p1(&t2, c), 1, "none taken");
        }),
        // "When this creature enters, sacrifice it unless an opponent was dealt damage
        // this turn. Whenever an opponent is dealt damage, put that many +1/+1 counters on
        // this creature."
        ("War Elemental", |t, n| {
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            let c = etb(t, P0, n);
            assert!(t.on_battlefield(c));
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(p1p1(t, c), 3);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(p1p1(t, c), 3, "you, not an opponent");
            let mut t2 = TestGame::new(2);
            let c = etb(&mut t2, P0, n);
            assert_eq!(
                t2.zone(c),
                Zone::Graveyard(P0),
                "no opponent was dealt damage"
            );
        }),
    ]);
}

#[test]
fn counters_on_events() {
    cr!("603.2", "603.6a", "603.10a", "122.1");
    cases(&[
        // "Whenever an artifact is put into a graveyard from the battlefield, you may put
        // a +1/+1 counter on this creature."
        ("Moriok Rigger", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            let h = t.hand(P0, "Sol Ring");
            t.g.discard(P0, h, None);
            t.resolve_all();
            assert!(
                !yes_no_asked(t),
                "not an artifact; an artifact put into a graveyard from a hand"
            );
            let r = t.battlefield(P1, "Sol Ring");
            t.answer_yes(P0, true);
            kill(t, r);
            assert_eq!(p1p1(t, c), 1);
            let r = t.battlefield(P0, "Sol Ring");
            t.answer_yes(P0, false);
            kill(t, r);
            assert_eq!(p1p1(t, c), 1, "declined");
        }),
        // "Whenever a creature you control with power 5 or greater enters, you may put a
        // +1/+1 counter on this creature."
        ("Godtracker of Jund", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Craw Wurm");
            assert!(!yes_no_asked(t), "power 2; an opponent's creature");
            t.answer_yes(P0, true);
            etb(t, P0, "Spined Wurm");
            assert_eq!(p1p1(t, c), 1, "power 5");
            t.answer_yes(P0, false);
            etb(t, P0, "Craw Wurm");
            assert_eq!(p1p1(t, c), 1, "declined");
        }),
        // "Whenever one or more +1/+1 counters are put on this creature, draw a card. This
        // ability triggers only once each turn."
        ("Dusk Legion Duelist", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.add_counters(obj(b), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0, "another creature");
            t.g.add_counters(obj(c), "+1/+1", 2, None);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "only once each turn");
            next_turn(t);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 2, "again in a new turn");
        }),
        // "Whenever a land an opponent controls enters, that player loses 1 life. Put a
        // +1/+1 counter on this creature."
        ("Nightshade Harvester", |t, n| {
            let c = t.battlefield(P0, n);
            etb(t, P0, "Swamp");
            etb(t, P1, "Grizzly Bears");
            assert_eq!((t.life(P0), t.life(P1), p1p1(t, c)), (20, 20, 0));
            etb(t, P1, "Swamp");
            assert_eq!((t.life(P0), t.life(P1), p1p1(t, c)), (20, 19, 1));
        }),
        // "Whenever you cycle another card, put a +1/+1 counter on this creature."
        ("Flourishing Fox", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.hand(P1, n);
            t.set_step(P1, Step::PrecombatMain);
            cycle(t, P1, theirs, "Plains", 1);
            assert_eq!(p1p1(t, c), 0, "an opponent cycled");
            t.set_step(P0, Step::PrecombatMain);
            let other = t.hand(P0, n);
            cycle(t, P0, other, "Plains", 1);
            assert_eq!(p1p1(t, c), 1);
        }),
        // "Whenever a player cycles a card, you may put a +1/+1 counter on target
        // creature."
        ("Invigorating Boon", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let fox = t.hand(P1, "Flourishing Fox");
            t.set_step(P1, Step::PrecombatMain);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            cycle(t, P1, fox, "Plains", 1);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(p1p1(t, b), 1, "any player");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let fox = t2.hand(P0, "Flourishing Fox");
            t2.answer_targets(P0, &[obj(b)]);
            t2.answer_yes(P0, false);
            cycle(&mut t2, P0, fox, "Plains", 1);
            assert_eq!(p1p1(&t2, b), 0, "declined");
        }),
        // "Whenever you cast a creature spell with mana value 6 or greater, put three
        // +1/+1 counters on this creature."
        ("Kurgadon", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(p1p1(t, c), 0, "mana value 2");
            cast_resolve(t, P0, "Craw Wurm", &[]);
            assert_eq!(p1p1(t, c), 3);
            p1_casts(t, "Craw Wurm", &[]);
            assert_eq!(p1p1(t, c), 3, "an opponent's spell");
            t.set_step(P0, Step::PrecombatMain);
            cast_resolve(t, P0, "Overwhelming Forces", &[pl(P1)]);
            assert_eq!(p1p1(t, c), 3, "a noncreature spell with mana value 8");
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, put a +1/+1
        // counter on each creature you control."
        ("Phalanx Leader", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            assert_eq!(p1p1(t, c), 0, "targets another creature");
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!((p1p1(t, c), p1p1(t, b), p1p1(t, theirs)), (1, 1, 0));
            p1_casts(t, "Giant Growth", &[obj(c)]);
            assert_eq!(p1p1(t, c), 1, "an opponent's spell");
        }),
        // "Whenever you cast a Spirit or Arcane spell, put a +1/+1 counter on target
        // creature."
        ("Briarknit Kami", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(p1p1(t, b), 0, "a Bear spell");
            t.answer_targets(P0, &[obj(b)]);
            cast_resolve(t, P0, "Raging Poltergeist", &[]);
            assert_eq!(p1p1(t, b), 1, "a Spirit spell");
            t.answer_targets(P0, &[obj(b)]);
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, "Ethereal Haze", &[]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(p1p1(t, b), 2, "an Arcane spell");
            p1_casts(t, "Raging Poltergeist", &[]);
            assert!(
                target_choices(t, P0).len() == 2,
                "an opponent's Spirit spell"
            );
            assert_eq!(p1p1(t, b), 2);
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on this
        // creature. If that land is a Forest, put two +1/+1 counters on this creature
        // instead."
        ("Oran-Rief Hydra", |t, n| {
            ruling!(
                "Oran-Rief Hydra",
                "A landfall ability triggers whenever a land you control enters for any reason."
            );
            let c = t.battlefield(P0, n);
            etb(t, P1, "Forest");
            assert_eq!(p1p1(t, c), 0, "an opponent's land");
            etb(t, P0, "Plains");
            assert_eq!(p1p1(t, c), 1);
            etb(t, P0, "Forest");
            assert_eq!(p1p1(t, c), 3, "a Forest: two");
        }),
        // "Landfall — Whenever a land you control enters, choose one — • Put a +1/+1
        // counter on target creature. • You gain 2 life."
        ("Retreat to Kazandu", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            etb(t, P1, "Forest");
            assert_eq!((p1p1(t, b), t.life(P0)), (0, 20), "an opponent's land");
            mode(t, 0);
            t.answer_targets(P0, &[obj(b)]);
            let r = t.battlefield(P0, "Sol Ring");
            etb(t, P0, "Forest");
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!((p1p1(t, b), t.life(P0)), (1, 20));
            mode(t, 1);
            etb(t, P0, "Forest");
            assert_eq!((p1p1(t, b), t.life(P0)), (1, 22));
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on target
        // creature you control. If this is the second time this ability has resolved this
        // turn, double the number of +1/+1 counters on that creature instead."
        ("Scythecat Cub", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(c)]);
            etb(t, P0, "Forest");
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(p1p1(t, c), 1);
            t.answer_targets(P0, &[obj(c)]);
            with_p1p1_add(t, c, 2);
            etb(t, P0, "Forest");
            assert_eq!(p1p1(t, c), 6, "the second time: doubled (3 to 6)");
            t.answer_targets(P0, &[obj(c)]);
            etb(t, P0, "Forest");
            assert_eq!(p1p1(t, c), 7, "the third time: one");
            next_turn(t);
            t.answer_targets(P0, &[obj(c)]);
            etb(t, P0, "Forest");
            assert_eq!(p1p1(t, c), 8, "a new turn: the first time");
            t.answer_targets(P0, &[obj(c)]);
            etb(t, P0, "Forest");
            assert_eq!(p1p1(t, c), 16, "a new turn: the second time doubles");
        }),
        // "Whenever one or more other creatures die, put a +1/+1 counter on this creature.
        // This ability triggers only once each turn."
        ("Sengir Connoisseur", |t, n| {
            let c = t.battlefield(P0, n);
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            assert_eq!(p1p1(t, c), 0, "not a creature");
            let a = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, a);
            assert_eq!(p1p1(t, c), 1);
            kill(t, b);
            assert_eq!(p1p1(t, c), 1, "only once each turn");
            next_turn(t);
            let d = t.battlefield(P1, "Grizzly Bears");
            kill(t, d);
            assert_eq!(p1p1(t, c), 2, "a new turn");
        }),
        // "Whenever this creature becomes the target of a spell or ability an opponent
        // controls, put a +1/+1 counter on this creature."
        ("Mossdog", |t, n| {
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Giant Growth", &[obj(c)]);
            assert_eq!(p1p1(t, c), 0, "your own spell");
            p1_casts(t, "Giant Growth", &[obj(c)]);
            assert_eq!(p1p1(t, c), 1);
            // An ability an opponent controls.
            let s = t.battlefield(P1, "Prodigal Sorcerer");
            t.activate(P1, s, 0, &[obj(c)]).expect("Prodigal Sorcerer");
            t.resolve_all();
            assert_eq!(p1p1(t, c), 2, "an opponent's ability");
            assert!(t.on_battlefield(c));
        }),
        // "Whenever an opponent casts a creature spell, put a +1/+1 counter on enchanted
        // creature."
        ("Predatory Hunger", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(p1p1(t, b), 0, "your own spell");
            p1_casts(t, "Lightning Bolt", &[pl(P0)]);
            assert_eq!(p1p1(t, b), 0, "not a creature spell");
            p1_casts(t, "Grizzly Bears", &[]);
            assert_eq!(p1p1(t, b), 1);
        }),
        // "Whenever one or more +1/+1 counters are put on this creature, it gains double
        // strike until end of turn."
        ("Knighted Myr", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(!kw(t, c, K::DoubleStrike));
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.resolve_all();
            assert!(kw(t, c, K::DoubleStrike));
            next_turn(t);
            assert!(!kw(t, c, K::DoubleStrike), "until end of turn");
        }),
        // "Whenever this creature or another creature you control with flying enters, put
        // a +1/+1 counter on target creature you control without flying."
        ("Plumecreed Mentor", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let o = t.battlefield(P0, "Ornithopter");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            for d in [theirs, o, c] {
                assert!(!offered(t).contains(&obj(d)), "you control, without flying");
            }
            assert_eq!(p1p1(t, b), 1);
            etb(t, P0, "Grizzly Bears");
            etb(t, P1, "Ornithopter");
            assert_eq!(p1p1(t, b), 1, "no flying; an opponent's");
            t.answer_targets(P0, &[obj(b)]);
            etb(t, P0, "Ornithopter");
            assert_eq!(p1p1(t, b), 2);
        }),
        // "When this creature leaves the battlefield, put a +1/+1 counter on each creature
        // target player controls."
        ("Meadowboon", |t, n| {
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[pl(P0)]);
            kill(t, c);
            assert_eq!((p1p1(t, a), p1p1(t, b)), (1, 0));
        }),
        // "When you cycle this card and when this creature dies, you may put a +1/+1
        // counter on target creature."
        ("Naya Sojourners", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let c = t.battlefield(P0, n);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            kill(t, c);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(p1p1(t, b), 1, "dies");
            let h = t.hand(P0, n);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, true);
            t.battlefield(P0, "Forest");
            cycle(t, P0, h, "Wastes", 2);
            assert_eq!(p1p1(t, b), 2, "cycled");
            let c = t.battlefield(P0, n);
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            kill(t, c);
            assert_eq!(p1p1(t, b), 2, "declined");
        }),
        // "Whenever you gain life, you may pay {W}. If you do, put a +1/+1 counter on
        // target creature."
        ("Serene Steward", |t, n| {
            ruling!(
                "Serene Steward",
                "The ability triggers just once for each life-gaining event"
            );
            t.battlefield(P0, n);
            let w = t.battlefield(P0, "Plains");
            let w2 = t.battlefield(P0, "Plains");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            t.g.gain_life(P1, 2);
            t.resolve_all();
            assert!(!yes_no_asked(t), "an opponent gained life");
            for _ in 0..2 {
                t.answer_targets(P0, &[obj(b)]);
                t.answer_yes(P0, true);
            }
            t.g.gain_life(P0, 2);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(p1p1(t, b), 1, "2 life in one event: one trigger");
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(tapped(t, w) != tapped(t, w2), "paid {{W}} once");
            t.answer_targets(P0, &[obj(b)]);
            t.answer_yes(P0, false);
            t.g.gain_life(P0, 2);
            t.resolve_all();
            assert_eq!(p1p1(t, b), 1, "declined");
            assert!(
                !(tapped(t, w) && tapped(t, w2)),
                "declined: one Plains still untapped"
            );
        }),
    ]);
}

/// Adds `n` +1/+1 counters to `id` without resolving anything.
fn with_p1p1_add(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.add_counters(obj(id), "+1/+1", n, None);
    t.g.recompute();
}

#[test]
fn counters_at_upkeep_end_step_and_combat() {
    cr!("503.1a", "513.1a", "508.1m", "603.2", "122.1");
    cases(&[
        // "At the beginning of each player's upkeep, that player may put a +1/+1 counter
        // on target creature of their choice."
        ("Ley Line", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P1, &[obj(theirs)]);
            t.answer_yes(P1, true);
            p1_upkeep(t);
            let offered = target_choices(t, P1).pop().expect("P1 chooses the target");
            assert!(!offered.contains(&obj(c)), "a creature");
            assert_eq!(p1p1(t, theirs), 1, "the upkeep's player chooses");
            let mine = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(mine)]);
            t.answer_yes(P0, false);
            p0_upkeep(t);
            assert_eq!(p1p1(t, mine), 0, "declined");
        }),
        // "At the beginning of your end step, put a +1/+1 counter on each Ooze you
        // control." (It enters with an Ooze token.)
        ("Biogenic Ooze", |t, n| {
            let c = etb(t, P0, n);
            let tok = tokens(t, P0, "Ooze")[0];
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, n);
            p0_end(t);
            assert_eq!((p1p1(t, c), p1p1(t, tok)), (1, 1));
            assert_eq!((p1p1(t, b), p1p1(t, theirs)), (0, 0), "Oozes you control");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert_eq!(p1p1(t, c), 1, "an opponent's end step");
        }),
        // "At the beginning of your end step, if an opponent lost life this turn, put a
        // +1/+1 counter on this creature and draw a card."
        ("Lion Vulture", |t, n| {
            let c = t.battlefield(P0, n);
            t.g.lose_life(P0, 1);
            p0_end(t);
            assert_eq!(
                (p1p1(t, c), t.hand_size(P0)),
                (0, 0),
                "you lost life, no opponent did"
            );
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.g.lose_life(P1, 1);
            p0_end(&mut t2);
            assert_eq!((p1p1(&t2, c), t2.hand_size(P0)), (1, 1));
            next_turn(&mut t2);
            t2.g.lose_life(P1, 1);
            t2.advance_to(P1, Step::End);
            t2.resolve_all();
            assert_eq!(
                (p1p1(&t2, c), t2.hand_size(P0)),
                (1, 1),
                "an opponent's end step"
            );
            // A later turn of yours in which no opponent lost life.
            t2.advance_to(P0, Step::End);
            t2.resolve_all();
            assert_eq!(p1p1(&t2, c), 1, "life lost in an earlier turn");
        }),
        // "At the beginning of your upkeep, put a +1/+1 counter on this creature. At the
        // beginning of your end step, destroy each creature with mana value equal to the
        // number of +1/+1 counters on this creature."
        ("Necroplasm", |t, n| {
            let c = t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!(p1p1(t, c), 0, "an opponent's upkeep");
            p0_upkeep(t);
            assert_eq!(p1p1(t, c), 1);
            let e = t.battlefield(P1, "Llanowar Elves");
            let b = t.battlefield(P1, "Grizzly Bears");
            p0_end(t);
            assert!(!t.on_battlefield(e), "mana value 1");
            assert!(t.on_battlefield(b) && t.on_battlefield(c));
            let e2 = t.battlefield(P1, "Llanowar Elves");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(t.on_battlefield(e2), "an opponent's end step");
        }),
        // "At the beginning of your upkeep, you may exile a creature card from a
        // graveyard. If you do, put a +1/+1 counter on this creature. If you don't, tap
        // this creature."
        ("Entrails Feaster", |t, n| {
            let c = t.battlefield(P0, n);
            let g = t.graveyard(P1, "Grizzly Bears");
            let f = t.graveyard(P1, "Forest");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(g)]);
            p0_upkeep(t);
            assert!(!last_offered(t).contains(&obj(f)), "a creature card");
            assert_eq!(t.zone(g), Zone::Exile);
            assert_eq!(p1p1(t, c), 1);
            assert!(!tapped(t, c));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.graveyard(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert_eq!(p1p1(&t2, c), 0);
            assert!(tapped(&t2, c), "didn't: tapped");
        }),
        // "At the beginning of your upkeep, you may sacrifice a nonartifact creature. If
        // you do, put a +1/+1 counter on this creature. If you don't, tap this creature."
        ("Ravenous Vampire", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let o = t.battlefield(P0, "Ornithopter");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(b)]);
            p0_upkeep(t);
            assert!(!last_offered(t).contains(&obj(o)), "a nonartifact creature");
            assert!(!t.on_battlefield(b) && t.on_battlefield(o));
            assert_eq!(p1p1(t, c), 1);
            assert!(!tapped(t, c));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert!(t2.on_battlefield(b));
            assert!(tapped(&t2, c), "didn't: tapped");
        }),
        // "At the beginning of combat on your turn, if you control an Ajani planeswalker,
        // put a +1/+1 counter on this creature."
        ("Ajani's Comrade", |t, n| {
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Ajani Goldmane");
            t.advance_to(P0, Step::BeginningOfCombat);
            t.resolve_all();
            assert_eq!(p1p1(t, c), 0, "an opponent's Ajani");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            t2.battlefield(P0, "Ajani Goldmane");
            t2.advance_to(P0, Step::BeginningOfCombat);
            t2.resolve_all();
            assert_eq!(p1p1(&t2, c), 1);
            t2.advance_to(P1, Step::BeginningOfCombat);
            t2.resolve_all();
            assert_eq!(p1p1(&t2, c), 1, "an opponent's turn");
        }),
        // "Whenever this creature enters or attacks, put a +1/+1 counter on target
        // creature you control with power 2 or less."
        ("Haazda Vigilante", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[obj(b)]);
            let c = etb(t, P0, n);
            for d in [w, theirs, c] {
                assert!(
                    !offered(t).contains(&obj(d)),
                    "you control, power 2 or less"
                );
            }
            assert_eq!(p1p1(t, b), 1);
            let e = t.battlefield(P0, "Llanowar Elves");
            t.answer_targets(P0, &[obj(e)]);
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[c]);
            assert_eq!(p1p1(t, e), 1, "attacks");
        }),
        // "Whenever you attack with two or more creatures, put a +1/+1 counter on this
        // creature and draw a card."
        ("Twenty-Toed Toad", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            assert_eq!((p1p1(t, c), t.hand_size(P0)), (0, 0), "one attacker");
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let a = t2.battlefield(P0, "Grizzly Bears");
            let b = t2.battlefield(P0, "Grizzly Bears");
            attack_p1(&mut t2, &[a, b]);
            assert_eq!(
                (p1p1(&t2, c), t2.hand_size(P0)),
                (1, 1),
                "the Toad needn't attack"
            );
            let mut t3 = TestGame::new(2);
            let c = t3.battlefield(P0, n);
            let a = t3.battlefield(P1, "Grizzly Bears");
            let b = t3.battlefield(P1, "Grizzly Bears");
            t3.set_step(P1, Step::PrecombatMain);
            t3.attack(&[(a, pl(P0)), (b, pl(P0))], &[]);
            t3.resolve_all();
            assert_eq!(
                (p1p1(&t3, c), t3.hand_size(P0)),
                (0, 0),
                "an opponent attacked with two"
            );
        }),
        // "Whenever enchanted creature blocks or becomes blocked, you may put a +1/+1
        // counter on it."
        ("Ferocity", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            let bl = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            t.attack(&[(b, pl(P1))], &[(bl, b)]);
            t.resolve_all();
            assert_eq!(p1p1(t, b), 1, "became blocked");
            assert!(t.on_battlefield(b), "3/3 survives");
            // Blocks.
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            t2.set_step(P1, Step::PrecombatMain);
            let a = t2.battlefield(P1, "Llanowar Elves");
            t2.answer_yes(P0, true);
            t2.attack(&[(a, pl(P0))], &[(b, a)]);
            t2.resolve_all();
            assert_eq!(p1p1(&t2, b), 1, "blocks");
            // Declined.
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t3, P0, n, &[obj(b)]);
            let bl = t3.battlefield(P1, "Llanowar Elves");
            t3.answer_yes(P0, false);
            t3.attack(&[(b, pl(P1))], &[(bl, b)]);
            t3.resolve_all();
            assert_eq!(p1p1(&t3, b), 0, "declined");
        }),
    ]);
}
