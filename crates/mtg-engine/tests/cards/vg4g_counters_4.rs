//! Structure-coverage tests (item `verified-gap-4`): abilities that put +1/+1 counters and
//! trigger when creatures attack (or block, or "enters or attacks"), each alone keeping a
//! round-trip card from being verified. Each case counts what triggers for the attack and
//! for attacks differing in one quality, checks the counters on every candidate, the riders
//! and their durations, what each choice offered, and declines each "may".

use super::vg4g_common::*;

#[test]
fn counters_when_you_attack() {
    cr!("508.1m", "603.2", "122.1a");
    cases(&[
        // "Ascend"
        // "Whenever equipped creature attacks, put a +1/+1 counter on each creature you
        // control. If you have the city's blessing, put two +1/+1 counters on each creature
        // you control instead."
        // "Equip {3}"
        ("Andúril, Narsil Reforged", |t, n| {
            cr!("702.131b", "702.131c", "614.15");
            ruling!("Andúril, Narsil Reforged", "Once you have the city's blessing, you have it for the rest of the game, even if you lose control of some or all your permanents.");
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ls = t.lands(P0, "Wastes", 6);
            act(t, P0, e, "equip", &[obj(b)]).unwrap();
            t.resolve_all();
            attacks(t, &[g], 0);
            next_main(t, P0);
            // Nine permanents.
            attacks(t, &[b, g], 1);
            assert_eq!(ns(t, [b, g, theirs, e]), [1, 1, 0, 0]);
            assert!(!t.g.players[0].has_citys_blessing);
            next_main(t, P0);
            t.battlefield(P0, "Wastes");
            attacks(t, &[b], 1);
            assert_eq!(ns(t, [b, g, theirs, e]), [3, 3, 0, 0], "two instead");
            for l in ls {
                dying(t, l, 0);
            }
            next_main(t, P0);
            attacks(t, &[b], 1);
            assert_eq!(ns(t, [b, g, theirs]), [5, 5, 0], "for the rest of the game");
        }),
        // "Flying"
        // "Whenever one or more creatures you control with flying attack, draw a card, then
        // discard a card. When you discard a nonland card this way, put a +1/+1 counter on
        // target creature you control."
        ("Teo, Spirited Glider", |t, n| {
            cr!("115.1d", "121.1", "603.2c", "603.12", "701.9b");
            let te = t.battlefield(P0, n);
            let h = t.battlefield(P0, "Suntail Hawk");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Suntail Hawk");
            let ring = t.battlefield(P0, "Sol Ring");
            p1_attacks_quietly(t, theirs);
            next_main(t, P0);
            attacks(t, &[b], 0);
            next_main(t, P0);
            for x in hand_ids(t, P0) {
                goes(t, x, Zone::Exile, 0);
            }
            // The drawn card can be the discarded one.
            t.hand(P0, "Forest");
            let c = t.library_top(P0, "Grizzly Bears");
            t.answer_choose_moved(P0, &[obj(c)]);
            aim(t, b);
            attack_n(t, &[te, h, b], 1);
            let hand = hand_ids(t, P1);
            t.resolve();
            assert!(!hand.is_empty() && hand_ids(t, P1) == hand);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 1);
            stacked(t, 1, "a nonland card was discarded");
            offers(t, &[obj(te), obj(h), obj(b)], &[obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(ns(t, [te, h, b, theirs]), [0, 0, 1, 0]);
            // A land card.
            next_main(t, P0);
            let f = t.hand(P0, "Island");
            let (size, q) = (t.hand_size(P0), aimed(t));
            t.answer_choose(P0, &[obj(f)]);
            attacks(t, &[h], 1);
            assert_eq!(t.zone(f), Zone::Graveyard(P0));
            assert_eq!((t.hand_size(P0), aimed(t)), (size, q));
            assert_eq!(ns(t, [te, h, b]), [0, 0, 1]);
        }),
        // "When this enchantment enters and at the beginning of your upkeep, you lose 1 life
        // and create a Clue token."
        // "Whenever you attack, put X +1/+1 counters on target attacking creature, where X is
        // the number of permanents you've sacrificed this turn. If X is three or more, that
        // creature gains lifelink until end of turn."
        ("Obsessive Pursuit", |t, n| {
            cr!("115.1d", "608.2i", "611.2a", "702.15b");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let idle = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let sac = |t: &mut TestGame, p, c: &str| {
                let x = t.battlefield(p, c);
                sacs(t, p, x, 0);
            };
            sac(t, P0, "Sol Ring");
            sac(t, P0, "Forest");
            sac(t, P1, "Sol Ring");
            let x = t.battlefield(P0, "Sol Ring");
            dying(t, x, 0);
            t.g.gain_life(P1, 40);
            aim(t, b);
            attacks(t, &[b, g], 1);
            offers(t, &[obj(b), obj(g)], &[obj(idle), obj(theirs)]);
            assert_eq!(ns(t, [b, g, idle]), [2, 0, 0], "two you sacrificed");
            assert!(!kw(t, b, K::Lifelink));
            p1_attacks_quietly(t, theirs);
            next_main(t, P0);
            aim(t, g);
            attacks(t, &[b, g], 1);
            assert_eq!(ns(t, [b, g]), [2, 0], "none this turn");
            next_main(t, P0);
            for c in ["Sol Ring", "Forest", "Memnite"] {
                sac(t, P0, c);
            }
            aim(t, g);
            attacks(t, &[b, g], 1);
            assert_eq!(ns(t, [b, g]), [2, 3]);
            assert!(kw(t, g, K::Lifelink) && !kw(t, b, K::Lifelink));
            let life = t.life(P0);
            end_combat(t);
            assert_eq!(t.life(P0), life + 6, "a 6/6 with lifelink");
            next_turn(t);
            assert!(!kw(t, g, K::Lifelink), "until end of turn");
            next_main(t, P0);
            for _ in 0..4 {
                sac(t, P0, "Forest");
            }
            aim(t, b);
            attacks(t, &[b, g], 1);
            assert_eq!(ns(t, [b, g]), [6, 3], "four");
            assert!(kw(t, b, K::Lifelink) && !kw(t, g, K::Lifelink));
        }),
        // "When this enchantment enters, learn."
        // "Whenever you attack, put a +1/+1 counter on target attacking creature and untap
        // it."
        ("Sparring Regimen", |t, n| {
            cr!("115.1d", "701.26b");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let idle = t.battlefield(P0, "Craw Wurm");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            aim(t, g);
            attack_n(t, &[b, g], 1);
            offers(t, &[obj(b), obj(g)], &[obj(idle), obj(theirs)]);
            assert!(tapped(t, b) && tapped(t, g));
            t.resolve_all();
            assert_eq!(ns(t, [b, g, idle]), [0, 1, 0]);
            assert!(tapped(t, b) && !tapped(t, g));
            assert!(t.g.is_attacking(g));
            p1_attacks_quietly(t, theirs);
        }),
        // "When Urdnan enters, put a +1/+1 counter on target creature."
        // "Whenever you attack, target attacking creature with a +1/+1 counter on it gains
        // first strike until end of turn. If that creature has two or more +1/+1 counters on
        // it, it gains double strike until end of turn instead."
        ("Urdnan, Dromoka Warrior", |t, n| {
            cr!("115.1d", "603.3d", "611.2a", "614.15");
            let u = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = with_p1p1(t, P1, "Grizzly Bears", 1);
            t.g.gain_life(P1, 40);
            attacks(t, &[b, g], 0);
            p1_attacks_quietly(t, theirs);
            next_main(t, P0);
            with_p1p1_on(t, b, 1);
            with_p1p1_on(t, u, 1);
            let b2 = with_p1p1(t, P0, "Grizzly Bears", 1);
            aim(t, b);
            attacks(t, &[b, b2, g], 1);
            offers(t, &[obj(b), obj(b2)], &[obj(g), obj(u), obj(theirs)]);
            let strikes = |t: &TestGame, x| (kw(t, x, K::FirstStrike), kw(t, x, K::DoubleStrike));
            assert_eq!(strikes(t, b), (true, false), "one counter");
            assert_eq!(strikes(t, b2), (false, false));
            next_turn(t);
            assert_eq!(strikes(t, b), (false, false), "until end of turn");
            next_main(t, P0);
            with_p1p1_on(t, b, 1);
            aim(t, b);
            attacks(t, &[b, g], 1);
            assert_eq!(strikes(t, b), (false, true), "double strike instead");
            assert_eq!(strikes(t, g), (false, false));
            next_turn(t);
            assert_eq!(strikes(t, b), (false, false), "until end of turn");
            next_main(t, P0);
            with_p1p1_on(t, b, 1);
            aim(t, b);
            attacks(t, &[b, g], 1);
            assert_eq!((n1(t, b), strikes(t, b)), (3, (false, true)), "three");
        }),
        // "Flying, vigilance"
        // "Battalion — Whenever Captain America and at least two other creatures attack, put a
        // +1/+1 counter on each attacking creature. They gain indestructible until end of
        // turn."
        ("Captain America, Skybound", |t, n| {
            cr!("611.2a", "702.12b");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P0, "Craw Wurm");
            attacks(t, &[c, b], 0);
            next_main(t, P0);
            attacks(t, &[b, g, w], 0);
            next_main(t, P0);
            t.g.gain_life(P1, 40);
            attacks(t, &[c, b, g], 1);
            assert_eq!(ns(t, [c, b, g, w]), [1, 1, 1, 0]);
            let ind = |t: &TestGame| [c, b, g, w].map(|x| kw(t, x, K::Indestructible));
            assert_eq!(ind(t), [true, true, true, false]);
            t.g.destroy(b, None);
            assert!(t.on_battlefield(b));
            next_turn(t);
            assert_eq!(ind(t), [false; 4], "until end of turn");
            next_main(t, P0);
            attacks(t, &[c, b, g, w], 1);
            assert_eq!(ns(t, [c, b, g, w]), [2, 2, 2, 1], "with three others");
        }),
        // "Flying, lifelink"
        // "Battalion — Whenever Falcon and at least two other creatures attack, put a +1/+1
        // counter on him and scry 1."
        ("Falcon, Joaquin Torres", |t, n| {
            cr!("701.22a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P0, "Craw Wurm");
            attacks(t, &[c, b], 0);
            next_main(t, P0);
            attacks(t, &[b, g, w], 0);
            next_main(t, P0);
            t.g.gain_life(P1, 40);
            let under = t.library_top(P0, "Forest");
            let top = t.library_top(P0, "Island");
            scry_away(t, &[top]);
            attacks(t, &[c, b, g], 1);
            assert_eq!(ns(t, [c, b, g, w]), [1, 0, 0, 0]);
            assert_eq!(scries(t), [1]);
            assert!(only_p0_looks(t));
            assert!(at_bottom(t, top) && super::vg3_common::top(t, P0) == under);
            next_main(t, P0);
            attacks(t, &[c, b, g, w], 1);
            assert_eq!(n1(t, c), 2, "with three others");
        }),
    ]);
}

#[test]
fn counters_on_others_when_this_creature_attacks() {
    cr!("508.1m", "603.2", "122.1a");
    cases(&[
        // "Vigilance, trample, ward {3}"
        // "Whenever Voja attacks, put X +1/+1 counters on each creature you control, where X
        // is the number of Elves you control. Draw a card for each Wolf you control."
        ("Voja, Jaws of the Conclave", |t, n| {
            cr!("121.1", "608.2h");
            let v = t.battlefield(P0, n);
            let e = t.battlefield(P0, "Llanowar Elves");
            t.battlefield(P0, "Elvish Warrior");
            t.battlefield(P0, "Elvish Ranger");
            let w = t.battlefield(P0, "Watchwolf");
            t.battlefield(P0, "Watchwolf");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Llanowar Elves");
            t.battlefield(P1, "Watchwolf");
            attacks(t, &[w], 0);
            next_main(t, P0);
            let size = [P0, P1].map(|p| t.hand_size(p));
            attacks(t, &[v], 1);
            assert_eq!(ns(t, [v, e, w, theirs]), [3, 3, 3, 0], "three Elves");
            assert_eq!(n1(t, ring), 0);
            // Voja is a Wolf, too.
            let now = [P0, P1].map(|p| t.hand_size(p));
            assert_eq!(now, [size[0] + 3, size[1]], "three Wolves");
        }),
        // "Lifelink"
        // "Whenever Captain America attacks, put a +1/+1 counter on another target creature
        // you control. That creature gains indestructible until end of turn."
        ("Captain America, Steve Rogers", |t, n| {
            cr!("115.1d", "611.2a", "702.12b");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            attacks(t, &[g], 0);
            next_main(t, P0);
            aim(t, b);
            attacks(t, &[c], 1);
            offers(t, &[obj(b), obj(g)], &[obj(c), obj(theirs), obj(ring)]);
            assert_eq!(ns(t, [b, c, g]), [1, 0, 0]);
            assert!(kw(t, b, K::Indestructible) && !kw(t, c, K::Indestructible));
            t.g.destroy(b, None);
            assert!(t.on_battlefield(b));
            next_turn(t);
            assert!(!kw(t, b, K::Indestructible), "until end of turn");
        }),
        // "Hulk attacks each combat if able."
        // "Whenever Hulk attacks, put a +1/+1 counter on each other creature you control."
        ("Hulk, Brutal Brawler", |t, n| {
            cr!("508.1d");
            let h = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.advance_to(P0, Step::BeginningOfCombat);
            assert!(legal_attack(t, &[(h, pl(P1)), (b, pl(P1))]));
            assert!(!legal_attack(t, &[(b, pl(P1))]), "Hulk attacks if able");
            attacks(t, &[h, b], 1);
            assert_eq!(ns(t, [h, b, g, theirs, ring]), [0, 1, 1, 0, 0]);
            end_combat(t);
            next_main(t, P0);
            t.g.tap(h);
            attacks(t, &[b], 0);
            assert_eq!(ns(t, [h, b, g]), [0, 1, 1]);
        }),
        // "Menace. Ward—Discard a card."
        // "Whenever this creature attacks, put a +1/+1 counter on target creature an opponent
        // controls."
        ("Sunset Saboteur", |t, n| {
            cr!("115.1d");
            *t = TestGame::new(3);
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let x1 = t.battlefield(P1, "Grizzly Bears");
            let x2 = t.battlefield(P2, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            attacks(t, &[b], 0);
            next_main(t, P0);
            aim(t, x2);
            attacks(t, &[s], 1);
            offers(t, &[obj(x1), obj(x2)], &[obj(s), obj(b), obj(ring)]);
            assert_eq!(ns(t, [x1, x2, s, b]), [0, 1, 0, 0]);
        }),
        // "{1}{R}{W}: This land becomes a 2/2 red and white Ox creature until end of turn.
        // It's still a land."
        // "Whenever this land attacks, put a +1/+1 counter on target creature you control."
        ("Restless Bivouac", |t, n| {
            cr!("115.1d");
            ruling!("Restless Bivouac", "Counters on Restless Bivouac remain on it when it stops being a creature. If it becomes a creature later, they'll apply to it.");
            let r = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let animate = |t: &mut TestGame| {
                for l in ["Wastes", "Mountain", "Plains"] {
                    t.battlefield(P0, l);
                }
                act(t, P0, r, "becomes a 2/2", &[]).unwrap();
                t.resolve_all();
                assert!(!tapped(t, r));
            };
            attacks(t, &[b], 0);
            next_main(t, P0);
            animate(t);
            aim(t, r);
            attacks(t, &[r], 1);
            offers(t, &[obj(r), obj(b)], &[obj(theirs), obj(ring)]);
            assert_eq!((ns(t, [r, b]), t.pt(r)), ([1, 0], (3, 3)));
            next_main(t, P0);
            assert!(!t.obj(r).is_creature() && n1(t, r) == 1);
            animate(t);
            assert_eq!(t.pt(r), (3, 3));
            aim(t, b);
            attacks(t, &[r], 1);
            assert_eq!(ns(t, [r, b]), [1, 1]);
        }),
        // "When Bumi enters, earthbend 1."
        // "Whenever Bumi attacks, put two +1/+1 counters on each land creature you control."
        ("Bumi, Eclectic Earthbender", |t, n| {
            let f = t.battlefield(P0, "Forest");
            let plain = t.battlefield(P0, "Forest");
            let arbor = t.battlefield(P0, "Dryad Arbor");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Dryad Arbor");
            aim(t, f);
            let bu = enters(t, P0, n, 1);
            assert_eq!(t.pt(f), (1, 1), "earthbend 1");
            attacks(t, &[b], 0);
            next_main(t, P0);
            attacks(t, &[bu], 1);
            assert_eq!(ns(t, [f, arbor]), [3, 2], "each land creature");
            assert_eq!(ns(t, [plain, b, bu, theirs]), [0; 4]);
        }),
        // "Stowage — Whenever this Vehicle attacks, put two +1/+1 counters on another target
        // attacking creature."
        // "Crew 2"
        ("Goliath Truck", |t, n| {
            cr!("115.1d");
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let idle = t.battlefield(P0, "Craw Wurm");
            attacks(t, &[b], 0);
            next_main(t, P0);
            crew(t, v, &[idle]);
            aim(t, g);
            attacks(t, &[v, b, g], 1);
            offers(t, &[obj(b), obj(g)], &[obj(v), obj(idle)]);
            assert_eq!(ns(t, [g, b, v, idle]), [2, 0, 0, 0]);
        }),
        // "Whenever this Vehicle attacks, put a +1/+1 counter on target creature that crewed
        // it this turn. Then if that creature is a Mutant, Ninja, or Turtle, double the number
        // of +1/+1 counters on it."
        // "Crew 1"
        ("Turtle Van", |t, n| {
            cr!("115.1d", "701.10e", "702.122a");
            ruling!("Turtle Van", "To double the number of +1/+1 counters on a creature, put a number of +1/+1 counters on it equal to the number it already has.");
            let v = t.battlefield(P0, n);
            let idle = t.battlefield(P0, "Horned Turtle");
            // Another creature attacks after someone crewed the Vehicle.
            let mut last = t.battlefield(P0, "Hill Giant");
            crew(t, v, &[last]);
            attacks(t, &[idle], 0);
            next_main(t, P0);
            // Each has one counter before: 1 + 1, doubled or not.
            for (c, k) in [
                ("Grizzly Bears", 2),
                ("Horned Turtle", 4),
                ("Incurable Ogre", 4),
                ("Phantom Ninja", 4),
            ] {
                let x = with_p1p1(t, P0, c, 1);
                t.g.add_counters(obj(x), "charge", 1, None);
                let y = t.battlefield(P0, "Hill Giant");
                crew(t, v, &[x, y]);
                aim(t, x);
                t.g.gain_life(P1, 4);
                attacks(t, &[v], 1);
                offers(t, &[obj(x), obj(y)], &[obj(v), obj(idle), obj(last)]);
                assert_eq!((n1(t, x), n1(t, y)), (k, 0), "{c}");
                assert_eq!(t.counters(x, "charge"), 1, "+1/+1 counters only");
                last = x;
                next_main(t, P0);
            }
            assert_eq!(ns(t, [idle, v]), [0, 0]);
        }),
        // "Flying. Saddle 1"
        // "Whenever Lagorin attacks while saddled, put a +1/+1 counter on each of up to two
        // target Mounts and/or Vehicles."
        ("Lagorin, Soul of Alacria", |t, n| {
            cr!("115.1d", "702.171a", "702.171b");
            ruling!("Lagorin, Soul of Alacria", "will trigger only if that creature was saddled when it was declared as an attacker.");
            let l = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let v = t.battlefield(P0, "Sleek Schooner");
            let m = t.battlefield(P0, "Alacrian Jaguar");
            let theirs = t.battlefield(P1, "Alacrian Jaguar");
            saddle(t, l, &[b]);
            t.answer_targets(P0, &[obj(v), obj(theirs)]);
            attacks(t, &[l], 1);
            offers_n(t, (0, 2), &[obj(l), obj(v), obj(m), obj(theirs)], &[obj(b)]);
            assert_eq!(ns(t, [v, theirs, l, m, b]), [1, 1, 0, 0, 0]);
            // Saddled only until that turn's end.
            next_main(t, P0);
            attacks(t, &[l], 0);
            end_combat(t);
            next_main(t, P0);
            saddle(t, l, &[b]);
            attacks(t, &[m], 0);
            next_main(t, P0);
            saddle(t, l, &[b]);
            t.answer_targets(P0, &[obj(m)]);
            attacks(t, &[l], 1);
            assert_eq!(ns(t, [v, theirs, l, m, b]), [1, 1, 0, 1, 0], "one target");
            next_main(t, P0);
            saddle(t, l, &[b]);
            t.answer_targets(P0, &[]);
            attacks(t, &[l], 1);
            assert_eq!(ns(t, [v, theirs, l, m, b]), [1, 1, 0, 1, 0], "no target");
        }),
        // "Trample"
        // "Descend 4 — Whenever this creature attacks, if there are four or more permanent
        // cards in your graveyard, put a +1/+1 counter on target creature."
        ("Malamet Veteran", |t, n| {
            cr!("115.1d", "603.4", "110.4a");
            ruling!(
                "Malamet Veteran",
                "If it does trigger, it will check again as it tries to resolve."
            );
            let m = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            for c in ["Forest", "Grizzly Bears", "Sol Ring", "Lightning Bolt"] {
                t.graveyard(P0, c);
            }
            t.graveyard(P1, "Forest");
            attacks(t, &[m], 0);
            next_main(t, P0);
            let fourth = t.graveyard(P0, "Glorious Anthem");
            attacks(t, &[b], 0);
            next_main(t, P0);
            aim(t, theirs);
            attacks(t, &[m], 1);
            offers(t, &[obj(m), obj(b), obj(theirs)], &[obj(ring), pl(P1)]);
            assert_eq!(ns(t, [theirs, m, b]), [1, 0, 0]);
            next_main(t, P0);
            aim(t, b);
            attack_n(t, &[m], 1);
            t.g.move_object(fourth, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(ns(t, [theirs, m, b]), [1, 0, 0], "three as it resolves");
            next_main(t, P0);
            t.graveyard(P0, "Forest");
            t.graveyard(P0, "Forest");
            aim(t, b);
            attacks(t, &[m], 1);
            assert_eq!(ns(t, [theirs, m, b]), [1, 0, 1], "five");
        }),
        // "Whenever Winter Soldier attacks, return target creature card with mana value less
        // than or equal to Winter Soldier's power from your graveyard to the battlefield. If a
        // Hero enters this way, it enters with an additional +1/+1 counter on it."
        ("Winter Soldier, Reborn Avenger", |t, n| {
            cr!("115.1d", "202.3", "614.1c");
            let w = t.battlefield(P0, n);
            let x = t.battlefield(P0, "Hill Giant");
            let b = t.graveyard(P0, "Grizzly Bears");
            let hero = t.graveyard(P0, "Amateur Hero");
            let g = t.graveyard(P0, "Hill Giant");
            let cameo = t.graveyard(P0, "Bloodstone Cameo");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            attacks(t, &[x], 0);
            next_main(t, P0);
            aim(t, hero);
            attacks(t, &[w], 1);
            offers(
                t,
                &[obj(b), obj(hero)],
                &[obj(g), obj(cameo), obj(theirs), obj(x)],
            );
            assert!(plain(t, hero));
            assert_eq!((n1(t, hero), t.pt(hero)), (1, (4, 4)), "a Hero");
            // His power is 4 now: Hill Giant's mana value.
            next_main(t, P0);
            with_p1p1_on(t, w, 1);
            aim(t, b);
            attacks(t, &[w], 1);
            offers(t, &[obj(b), obj(g)], &[obj(cameo), obj(theirs)]);
            assert!(t.on_battlefield(b) && t.obj_now(b).controller == P0);
            assert_eq!(ns(t, [b, hero, w]), [0, 1, 1], "not a Hero");
        }),
    ]);
}

#[test]
fn counters_on_this_creature_when_it_attacks() {
    cr!("508.1m", "603.2", "122.1a");
    cases(&[
        // "Haste"
        // "Celebration — Whenever Ash attacks, if two or more nonland permanents entered the
        // battlefield under your control this turn, put a +1/+1 counter on Ash."
        ("Ash, Party Crasher", |t, n| {
            cr!("603.4", "608.2i");
            ruling!("Ash, Party Crasher", "They won't get more powerful if more than two permanents entered the battlefield under your control in a turn.");
            ruling!("Ash, Party Crasher", "The permanents that entered the battlefield don't need to remain on the battlefield or under your control.");
            let a = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            next_main(t, P0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Forest", 0);
            enters(t, P1, "Sol Ring", 0);
            attacks(t, &[a], 0);
            next_main(t, P0);
            enters(t, P0, "Sol Ring", 0);
            let x = enters(t, P0, "Memnite", 0);
            dying(t, x, 0);
            attacks(t, &[a], 1);
            assert_eq!(ns(t, [a, b]), [1, 0]);
            next_main(t, P0);
            attacks(t, &[a], 0);
            next_main(t, P0);
            for _ in 0..3 {
                enters(t, P0, "Sol Ring", 0);
            }
            attacks(t, &[b], 0);
            next_main(t, P0);
            for _ in 0..3 {
                enters(t, P0, "Sol Ring", 0);
            }
            attacks(t, &[a, b], 1);
            assert_eq!(ns(t, [a, b]), [2, 0]);
        }),
        // "Amplify 1"
        // "Whenever this creature attacks or blocks, you lose 1 life for each +1/+1 counter on
        // it."
        ("Embalmed Brawler", |t, n| {
            cr!("119.3", "509.1i", "608.2h");
            let e = t.battlefield(P0, n);
            let b = with_p1p1(t, P0, "Grizzly Bears", 1);
            let theirs = t.battlefield(P1, "Aegis Turtle");
            attacks(t, &[b], 0);
            next_main(t, P0);
            attacks(t, &[e], 1);
            assert_eq!(lives(t)[0], 20, "no counter");
            with_p1p1_on(t, e, 2);
            t.g.add_counters(obj(e), "charge", 1, None);
            next_main(t, P0);
            attacks(t, &[e], 1);
            assert_eq!(lives(t)[0], 18, "two +1/+1 counters");
            let p1 = t.life(P1);
            // It blocks in P1's turn; then another creature does.
            for (x, k) in [(e, 1), (b, 0)] {
                next_main(t, P1);
                t.g.untap(x);
                declare(t, &[(theirs, pl(P0))]);
                block(t, P0, &[(x, theirs)]);
                t.advance_to(P1, Step::DeclareAttackers);
                stacked(t, 0, "it attacks");
                t.advance_to(P1, Step::DeclareBlockers);
                assert!(t.g.is_blocking(x));
                stacked(t, k, "a creature blocks");
                t.resolve_all();
                end_combat(t);
            }
            assert_eq!(lives(t), [16, p1 - 4]);
        }),
        // "Whenever this Vehicle attacks, you may sacrifice another artifact or creature. If
        // you do, put a +1/+1 counter on this Vehicle and it gains menace until end of turn."
        // "Crew 2"
        ("Mukotai Soulripper", |t, n| {
            cr!("118.12", "603.5", "611.2a", "701.21a");
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let not = [
                v,
                t.battlefield(P0, "Glorious Anthem"),
                t.battlefield(P0, "Forest"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            t.g.gain_life(P1, 40);
            attacks(t, &[g], 0);
            next_main(t, P0);
            crew(t, v, &[g]);
            may_sac(t, None);
            attacks(t, &[v], 1);
            assert_eq!(asked_yes(t, P0), 1);
            assert_eq!((n1(t, v), kw(t, v, K::Menace)), (0, false), "declined");
            for x in [b, ring] {
                next_main(t, P0);
                crew(t, v, &[g]);
                may_sac(t, Some(x));
                attacks(t, &[v], 1);
                among(t, &last_offered(t), &[obj(x), obj(g)], &not.map(obj));
                assert!(!t.on_battlefield(x) && t.on_battlefield(g));
                assert!(kw(t, v, K::Menace));
                next_turn(t);
                t.g.recompute();
                assert!(!kw(t, v, K::Menace), "until end of turn");
            }
            assert_eq!(n1(t, v), 2);
        }),
        // "Whenever this creature attacks, you may sacrifice another creature or artifact. If
        // you do, draw a card and put a +1/+1 counter on this creature."
        ("Beetle-Headed Merchants", |t, n| {
            cr!("118.12", "121.1", "603.5", "701.21a");
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let g = t.battlefield(P0, "Hill Giant");
            let not = [
                v,
                t.battlefield(P0, "Glorious Anthem"),
                t.battlefield(P0, "Forest"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            attacks(t, &[g], 0);
            next_main(t, P0);
            let size = t.hand_size(P0);
            may_sac(t, None);
            attacks(t, &[v], 1);
            assert_eq!(asked_yes(t, P0), 1);
            assert_eq!((n1(t, v), t.hand_size(P0)), (0, size), "declined");
            for (i, x) in [b, ring].into_iter().enumerate() {
                next_main(t, P0);
                let size = t.hand_size(P0);
                let theirs = t.hand_size(P1);
                may_sac(t, Some(x));
                attacks(t, &[v], 1);
                among(t, &last_offered(t), &[obj(x), obj(g)], &not.map(obj));
                assert!(!t.on_battlefield(x) && t.on_battlefield(g));
                assert_eq!((n1(t, v), t.hand_size(P0)), (i as u32 + 1, size + 1));
                assert_eq!(t.hand_size(P1), theirs, "you draw");
            }
        }),
        // "Flying"
        // "Whenever this creature attacks, you may sacrifice another creature. If you do, put
        // a +1/+1 counter on this creature."
        // "Whenever another nontoken creature dies, draw a card."
        ("High-Society Hunter", |t, n| {
            cr!("118.12", "603.5", "701.21a");
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let not = [
                v,
                t.battlefield(P0, "Sol Ring"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            attacks(t, &[g], 0);
            next_main(t, P0);
            may_sac(t, None);
            attacks(t, &[v], 1);
            assert_eq!((asked_yes(t, P0), n1(t, v)), (1, 0), "declined");
            next_main(t, P0);
            let size = t.hand_size(P0);
            may_sac(t, Some(b));
            attacks(t, &[v], 1);
            among(t, &last_offered(t), &[obj(b), obj(g)], &not.map(obj));
            assert!(!t.on_battlefield(b) && t.on_battlefield(g));
            assert_eq!(n1(t, v), 1);
            assert_eq!(t.hand_size(P0), size + 1, "its other ability");
        }),
    ]);
}

#[test]
fn counters_when_it_enters_or_attacks() {
    cr!("508.1m", "603.2", "603.6a", "122.1a");
    cases(&[
        // "Vigilance"
        // "Whenever Aragorn and Arwen enters or attacks, put a +1/+1 counter on each other
        // creature you control. You gain 1 life for each other creature you control."
        ("Aragorn and Arwen, Wed", |t, n| {
            cr!("119.3");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let a = enters(t, P0, n, 1);
            assert_eq!(ns(t, [a, b, g, theirs]), [0, 1, 1, 0]);
            assert_eq!(lives(t), [22, 20]);
            enters(t, P0, "Memnite", 0);
            attacks(t, &[b], 0);
            next_main(t, P0);
            attacks(t, &[a], 1);
            assert_eq!(ns(t, [a, b, g, theirs, ring]), [0, 2, 2, 0, 0]);
            assert_eq!(lives(t)[0], 25, "three others");
        }),
        // "Whenever Haliya enters or attacks, put a +1/+1 counter on target creature you
        // control."
        // "Whenever one or more creatures you control with +1/+1 counters on them deal combat
        // damage to a player, draw a card."
        ("Haliya, Ascendant Cadet", |t, n| {
            cr!("115.1d");
            ruling!("Haliya, Ascendant Cadet", "A creature that deals combat damage to a player must have a +1/+1 counter on it at the time damage is dealt");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            aim(t, b);
            let h = enters(t, P0, n, 1);
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(ring)]);
            enters(t, P0, "Memnite", 0);
            assert_eq!(ns(t, [h, b, g]), [0, 1, 0]);
            strikes(t, P1, &[g], 0);
            next_main(t, P0);
            aim(t, h);
            attacks(t, &[h], 1);
            offers(t, &[obj(h), obj(b), obj(g)], &[obj(theirs), obj(ring)]);
            assert_eq!(ns(t, [h, b, g]), [1, 1, 0]);
            let size = t.hand_size(P0);
            t.advance_to(P0, Step::CombatDamage);
            stacked(t, 1, "she has a counter as the damage is dealt");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), size + 1);
        }),
        // "Trample"
        // "Whenever Felothar enters or attacks, you may sacrifice a nonland permanent. When
        // you do, put a +1/+1 counter on each creature you control."
        ("Felothar, Dawn of the Abzan", |t, n| {
            cr!("603.5", "603.12", "701.21a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let an = t.battlefield(P0, "Intangible Virtue");
            let f = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            may_sac(t, Some(ring));
            t.enter(P0, n);
            stacked(t, 1, "Felothar entered");
            t.resolve();
            let h = t.named_on_battlefield(n)[0];
            among(
                t,
                &last_offered(t),
                &[obj(b), obj(ring), obj(an), obj(h)],
                &[obj(f), obj(theirs)],
            );
            assert!(!t.on_battlefield(ring));
            assert_eq!((t.stack_len(), n1(t, b)), (1, 0), "when you do");
            t.resolve();
            assert_eq!(ns(t, [h, b, theirs, an]), [1, 1, 0, 0]);
            enters(t, P0, "Memnite", 0);
            attacks(t, &[b], 0);
            next_main(t, P0);
            may_sac(t, None);
            attacks(t, &[h], 1);
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!(ns(t, [h, b]), [1, 1], "declined");
            next_main(t, P0);
            may_sac(t, Some(an));
            attacks(t, &[h], 1);
            assert!(!t.on_battlefield(an));
            assert_eq!(ns(t, [h, b, theirs]), [2, 2, 0]);
        }),
        // "Whenever Hei Bai enters or attacks, you may sacrifice another creature or artifact.
        // If you do, put two +1/+1 counters on Hei Bai."
        // "When Hei Bai leaves the battlefield, put its counters on target creature you
        // control."
        ("Hei Bai, Spirit of Balance", |t, n| {
            cr!("118.12", "603.5", "603.10a", "701.21a");
            ruling!(
                "Hei Bai, Spirit of Balance",
                "puts all counters that were on Hei Bai onto the target creature, not just his +1/+1 counters."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let g = t.battlefield(P0, "Hill Giant");
            let not = [
                t.battlefield(P0, "Intangible Virtue"),
                t.battlefield(P0, "Forest"),
                t.battlefield(P1, "Grizzly Bears"),
            ];
            may_sac(t, Some(ring));
            let h = enters(t, P0, n, 1);
            among(
                t,
                &last_offered(t),
                &[obj(b), obj(g), obj(ring)],
                &not.map(obj),
            );
            among(t, &last_offered(t), &[], &[obj(h)]);
            assert!(!t.on_battlefield(ring));
            assert_eq!(ns(t, [h, b, g]), [2, 0, 0]);
            enters(t, P0, "Memnite", 0);
            attacks(t, &[g], 0);
            next_main(t, P0);
            may_sac(t, None);
            attacks(t, &[h], 1);
            assert_eq!((asked_yes(t, P0), n1(t, h)), (2, 2), "declined");
            next_main(t, P0);
            may_sac(t, Some(b));
            attacks(t, &[h], 1);
            assert!(!t.on_battlefield(b));
            assert_eq!(ns(t, [h, g]), [4, 0]);
            t.g.add_counters(obj(h), "charge", 3, None);
            aim(t, g);
            dying(t, h, 1);
            assert_eq!((n1(t, g), t.counters(g, "charge")), (4, 3));
        }),
    ]);
}
