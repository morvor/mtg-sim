//! Structure-coverage tests (item `verified-gap-4`): abilities that put +1/+1 counters and
//! trigger when a player casts a spell, each alone keeping a round-trip card from being
//! verified. Each case counts what triggers for the spell and for spells differing in one
//! quality (card type, color, mana value, targets, caster, the zone it was cast from),
//! checks the counters on every candidate, the riders and their durations.

use super::vg4g_common::*;

/// P1 casts Counterspell at `spell`, and only that resolves: the spell is countered.
fn counter_it(t: &mut TestGame, spell: ObjectId) {
    let c = pay(t, P1, "Counterspell");
    let n = t.stack_len();
    t.cast(P1, c).target(obj(spell)).go();
    t.resolve();
    assert_eq!(t.stack_len(), n - 1, "the spell was countered");
    assert!(!t.g.stack.contains(&t.g.current(spell)));
}

#[test]
fn counters_when_a_spell_of_a_kind_is_cast() {
    cr!("603.2", "601.2i", "603.3b", "122.1a");
    cases(&[
        // "Flying"
        // "Whenever an opponent casts a spell, put a +1/+1 counter on this creature and you
        // gain 1 life."
        ("Sunscorch Regent", |t, n| {
            cr!("119.3", "305.1");
            *t = TestGame::new(3);
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            casts(t, P0, "Memnite", &[], 0);
            assert_eq!((n1(t, s), lives(t)), (0, vec![20, 20, 20]));
            p1_casts(t, "Memnite", &[], 1);
            assert_eq!((n1(t, s), lives(t)), (1, vec![21, 20, 20]));
            casts(t, P2, "Lightning Bolt", &[pl(P1)], 1);
            assert_eq!((n1(t, s), lives(t)), (2, vec![22, 17, 20]), "each opponent");
            assert_eq!(n1(t, b), 0);
            // Playing a land isn't casting a spell.
            jump(t, P1);
            let f = t.hand(P1, "Forest");
            t.play_land(P1, f).unwrap();
            stacked(t, 0, "a land was played");
        }),
        // "Whenever you cast a black spell, put a +1/+1 counter on each legendary creature
        // you control. They gain menace until end of turn." (And vigilance for a white spell.)
        ("Ardbert, Warrior of Darkness", |t, n| {
            cr!("105.2", "611.2a", "702.111b");
            ruling!(
                "Ardbert, Warrior of Darkness",
                "It resolves even if that spell is countered or otherwise leaves the stack."
            );
            let a = t.battlefield(P0, n);
            let i = t.battlefield(P0, "Isamaru, Hound of Konda");
            let b = t.battlefield(P0, "Grizzly Bears");
            let k = t.battlefield(P0, "Karakas");
            let theirs = t.battlefield(P1, "Isamaru, Hound of Konda");
            casts(t, P0, "Llanowar Elves", &[], 0);
            casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Diregraf Ghoul", &[], 0);
            let s = cast_n(t, P0, "Diregraf Ghoul", &[], 1);
            counter_it(t, s);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Diregraf Ghoul"));
            assert_eq!(ns(t, [a, i, b, k, theirs]), [1, 1, 0, 0, 0]);
            assert!(kw(t, a, K::Menace) && kw(t, i, K::Menace) && !kw(t, b, K::Menace));
            assert!(!kw(t, k, K::Menace) && !kw(t, theirs, K::Menace));
            assert!(!kw(t, a, K::Vigilance), "not a white spell");
            // One creature can't block it.
            let w = t.battlefield(P1, "Aegis Turtle");
            assert!(!could_block(t, i, w));
            assert_eq!(lives(t), [20, 17]);
            next_main(t, P0);
            assert!(!kw(t, i, K::Menace), "until end of turn");
            assert!(could_block(t, a, w));
            // A white spell has the other ability trigger.
            next_main(t, P0);
            casts(t, P0, "Suntail Hawk", &[], 1);
            assert!(kw(t, i, K::Vigilance) && !kw(t, i, K::Menace));
        }),
        // "Whenever you cast a noncreature spell, put a +1/+1 counter on each other creature
        // you control." (And flying, hexproof, prowess.)
        ("Monica Rambeau // Photon, Living Light", |t, n| {
            cr!("701.27a", "702.108a");
            let m = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            // Her front face has only prowess.
            let ring = casts(t, P0, "Sol Ring", &[], 1);
            assert_eq!(ns(t, [m, b]), [0, 0]);
            for l in ["Wastes", "Wastes", "Mountain", "Plains", "Plains"] {
                t.battlefield(P0, l);
            }
            act(t, P0, m, "transform", &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.obj(m).chars.name, "Photon, Living Light");
            let mem = casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Bonesplitter", &[], 0);
            assert_eq!(ns(t, [m, b, mem]), [0, 0, 0]);
            // Prowess and this ability.
            casts(t, P0, "Bonesplitter", &[], 2);
            assert_eq!(ns(t, [m, b, mem, theirs, ring]), [0, 1, 1, 0, 0]);
            assert_eq!(t.pt(m), (6, 6), "a 4/4, prowess twice this turn");
        }),
        // "Whenever you cast an artifact or Lesson spell, put a +1/+1 counter on Sokka."
        ("Sokka, Bold Boomeranger", |t, n| {
            let s = t.battlefield(P0, n);
            enters(t, P0, "Bonesplitter", 0);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Bonesplitter", &[], 0);
            p1_casts(t, "Introduction to Prophecy", &[], 0);
            assert_eq!(n1(t, s), 0);
            casts(t, P0, "Bonesplitter", &[], 1);
            assert_eq!(n1(t, s), 1, "an artifact spell");
            casts(t, P0, "Introduction to Prophecy", &[], 1);
            assert_eq!(n1(t, s), 2, "a Lesson spell");
        }),
        // "Whenever you cast an artifact spell with mana value 4 or greater, put a +1/+1
        // counter on each creature you control."
        ("Zuri, Warrior of Wakanda", |t, n| {
            cr!("202.3");
            let z = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let cameo = casts(t, P0, "Bloodstone Cameo", &[], 0);
            casts(t, P0, "Weave Fate", &[], 0);
            p1_casts(t, "Gilded Sentinel", &[], 0);
            assert_eq!(ns(t, [z, b]), [0, 0]);
            let g = casts(t, P0, "Gilded Sentinel", &[], 1);
            assert_eq!(ns(t, [z, b, theirs, g]), [1, 1, 0, 0], "mana value 4");
            casts(t, P0, "Stone Golem", &[], 1);
            assert_eq!(ns(t, [z, b, theirs, g]), [2, 2, 0, 1], "mana value 5");
            assert_eq!(n1(t, cameo), 0, "each creature");
        }),
        // "Whenever you cast an artifact spell with mana value 4 or greater, put two +1/+1
        // counters on T'Challa."
        ("T'Challa, the Black Panther", |t, n| {
            cr!("202.3");
            let z = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            casts(t, P0, "Bloodstone Cameo", &[], 0);
            casts(t, P0, "Weave Fate", &[], 0);
            p1_casts(t, "Gilded Sentinel", &[], 0);
            assert_eq!(ns(t, [z, b]), [0, 0]);
            casts(t, P0, "Gilded Sentinel", &[], 1);
            assert_eq!(ns(t, [z, b]), [2, 0], "mana value 4");
            casts(t, P0, "Stone Golem", &[], 1);
            assert_eq!(ns(t, [z, b]), [4, 0], "mana value 5");
        }),
        // "Flying"
        // "Whenever you cast an enchantment spell, put a +1/+1 counter on each creature you
        // control."
        ("Celestial Ancient", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Bonesplitter", &[], 0);
            enters(t, P0, "Intangible Virtue", 0);
            p1_casts(t, "Intangible Virtue", &[], 0);
            assert_eq!(ns(t, [c, b]), [0, 0]);
            casts(t, P0, "Intangible Virtue", &[], 1);
            casts(t, P0, "Holy Strength", &[obj(theirs)], 1);
            assert_eq!(ns(t, [c, b, theirs]), [2, 2, 0], "an Aura spell too");
            let axe = t.named_on_battlefield("Bonesplitter")[0];
            assert_eq!(n1(t, axe), 0, "each creature");
        }),
        // "Whenever you cast an enchantment spell, put a +1/+1 counter on target creature."
        ("Generous Visitor", |t, n| {
            cr!("115.1d");
            let v = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = casts(t, P0, "Sol Ring", &[], 0);
            enters(t, P0, "Intangible Virtue", 0);
            p1_casts(t, "Intangible Virtue", &[], 0);
            aim(t, theirs);
            casts(t, P0, "Intangible Virtue", &[], 1);
            offers(t, &[obj(v), obj(b), obj(theirs)], &[obj(ring), pl(P1)]);
            assert_eq!(ns(t, [v, b, theirs]), [0, 0, 1]);
        }),
        // "Whenever you cast a green spell and whenever a Forest you control enters, put a
        // +1/+1 counter on target creature you control."
        ("Necklace of Girion", |t, n| {
            cr!("105.2", "115.1d", "603.6a");
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Memnite", &[], 0);
            p1_casts(t, "Llanowar Elves", &[], 0);
            enters(t, P0, "Island", 0);
            enters(t, P0, "Llanowar Elves", 0);
            enters(t, P1, "Forest", 0);
            aim(t, b);
            casts(t, P0, "Llanowar Elves", &[], 1);
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(e)]);
            assert_eq!(ns(t, [b, g, theirs]), [1, 0, 0], "a green spell");
            aim(t, g);
            enters(t, P0, "Forest", 1);
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(e)]);
            aim(t, g);
            enters(t, P0, "Tropical Island", 1);
            assert_eq!(ns(t, [b, g, theirs]), [1, 2, 0], "a Forest, basic or not");
        }),
    ]);
}

#[test]
fn counters_when_you_cast_a_creature_spell() {
    cr!("603.2", "601.2i", "122.1a");
    cases(&[
        // "Whenever you cast a creature spell with mana value 5 or greater, that creature
        // enters with X additional +1/+1 counters on it, where X is its mana value minus 4."
        // "Creatures you control with three or more +1/+1 counters on them have haste."
        ("Runadi, Behemoth Caller", |t, n| {
            cr!("202.3", "614.1c", "122.6");
            let r = t.battlefield(P0, n);
            let a = casts(t, P0, "Gilded Sentinel", &[], 0);
            casts(t, P0, "Brilliant Plan", &[], 0);
            let theirs = p1_casts(t, "Stone Golem", &[], 0);
            let put = enters(t, P0, "Stone Golem", 0);
            let b = casts(t, P0, "Stone Golem", &[], 1);
            assert_eq!(ns(t, [a, theirs, put, b, r]), [0, 0, 0, 1, 0]);
            let w = casts(t, P0, "Craw Wurm", &[], 1);
            assert_eq!((n1(t, w), t.pt(w)), (2, (8, 6)), "mana value 6");
            let v = casts(t, P0, "Vizzerdrix", &[], 1);
            assert_eq!((n1(t, v), t.pt(v)), (3, (9, 9)), "mana value 7");
            assert_eq!(ns(t, [b, w, put]), [1, 2, 0], "that creature only");
            assert!(kw(t, v, K::Haste) && !kw(t, w, K::Haste), "three or more");
            // Another creature that enters before that one.
            let s = cast_n(t, P0, "Stone Golem", &[], 1);
            t.resolve();
            let x = t.enter(P0, "Grizzly Bears");
            stacked(t, 1, "the Golem is still a spell");
            t.resolve_all();
            assert_eq!(ns(t, [x, s]), [0, 1], "that creature");
        }),
        // "Trample"
        // "Whenever you cast a creature spell with mana value equal to Jackal's power, copy
        // that spell, except the copy isn't legendary. Then put a +1/+1 counter on Jackal.
        // (The copy becomes a token.)"
        ("Jackal, Genius Geneticist", |t, n| {
            cr!("202.3", "707.10", "707.10f", "608.3f");
            let j = t.battlefield(P0, n);
            let named = |t: &TestGame, s: &str| {
                let v = t.named_on_battlefield(s);
                let tok = v.iter().filter(|x| t.obj_now(**x).is_token()).count();
                (v.len(), tok)
            };
            casts(t, P0, "Memnite", &[], 0);
            casts(t, P0, "Sol Ring", &[], 0);
            p1_casts(t, "Llanowar Elves", &[], 0);
            // Mana value 1, power 1.
            casts(t, P0, "Isamaru, Hound of Konda", &[], 1);
            assert_eq!(named(t, "Isamaru, Hound of Konda"), (2, 1));
            for i in t.named_on_battlefield("Isamaru, Hound of Konda") {
                let o = t.obj_now(i);
                assert_eq!(o.chars.is_legendary(), !o.is_token());
                assert_eq!((o.controller, t.pt(i)), (P0, (2, 2)));
            }
            assert_eq!(n1(t, j), 1, "then a counter");
            // Power 2 now.
            casts(t, P0, "Llanowar Elves", &[], 0);
            casts(t, P0, "Hill Giant", &[], 0);
            casts(t, P0, "Grizzly Bears", &[], 1);
            assert_eq!(named(t, "Grizzly Bears"), (2, 1));
            assert_eq!(t.pt(j), (3, 3));
        }),
        ("Jackal, Genius Geneticist", |t, n| {
            cr!("202.3e", "707.10");
            ruling!("Jackal, Genius Geneticist", "If a spell has {X} in its mana cost, use the value chosen for that X to determine the mana value of that spell.");
            ruling!("Jackal, Genius Geneticist", "If the spell that's copied has an X whose value was determined as it was cast, the copy will have the same value of X.");
            let j = t.battlefield(P0, n);
            with_p1p1_on(t, j, 1);
            // "{X}. This creature enters with X +1/+1 counters on it.": X = 2 is mana value 2.
            t.lands(P0, "Wastes", 2);
            let e = t.hand(P0, "Endless One");
            t.cast(P0, e).x(2).go();
            stacked(t, 2, "mana value 2 equals power 2");
            t.resolve_all();
            let v = t.named_on_battlefield("Endless One");
            assert_eq!(v.len(), 2);
            assert!(v.iter().all(|x| t.pt(*x) == (2, 2)));
            // X = 2 again, and Jackal's power is 3.
            t.lands(P0, "Wastes", 2);
            let e = t.hand(P0, "Endless One");
            t.cast(P0, e).x(2).go();
            stacked(t, 1, "mana value 2, power 3");
        }),
        // "Pavitr's Sevā — Whenever you cast a creature spell, put a +1/+1 counter on target
        // creature you control. It gains flying until end of turn."
        ("Spider-Man India", |t, n| {
            cr!("115.1d", "611.2a");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = casts(t, P0, "Sol Ring", &[], 0);
            enters(t, P0, "Memnite", 0);
            p1_casts(t, "Memnite", &[], 0);
            aim(t, b);
            casts(t, P0, "Memnite", &[], 1);
            offers(t, &[obj(s), obj(b)], &[obj(theirs), obj(ring)]);
            assert_eq!(ns(t, [b, s]), [1, 0]);
            assert!(kw(t, b, K::Flying) && !kw(t, s, K::Flying));
            next_turn(t);
            assert!(!kw(t, b, K::Flying), "until end of turn");
            assert_eq!(n1(t, b), 1);
        }),
        // "Whenever you cast a creature spell, put a +1/+1 counter on Eshki. If that spell's
        // power is 4 or greater, draw a card. If that spell's power is 6 or greater, Eshki
        // deals damage equal to Eshki's power to each opponent."
        ("Eshki, Temur's Roar", |t, n| {
            cr!("608.2c", "120.3a", "121.1");
            *t = TestGame::new(3);
            let e = t.battlefield(P0, n);
            let now = |t: &TestGame, e| (n1(t, e), t.hand_size(P0), lives(t));
            casts(t, P0, "Sol Ring", &[], 0);
            p1_casts(t, "Craw Wurm", &[], 0);
            casts(t, P0, "Hill Giant", &[], 1);
            assert_eq!(now(t, e), (1, 0, vec![20, 20, 20]), "power 3");
            casts(t, P0, "Elvish Ranger", &[], 1);
            assert_eq!(now(t, e), (2, 1, vec![20, 20, 20]), "power 4");
            casts(t, P0, "Grizzled Outrider", &[], 1);
            assert_eq!(now(t, e), (3, 2, vec![20, 20, 20]), "power 5");
            casts(t, P0, "Craw Wurm", &[], 1);
            // Eshki is a 6/6 with the fourth counter.
            assert_eq!(now(t, e), (4, 3, vec![20, 14, 14]), "power 6");
            assert_eq!([t.hand_size(P1), t.hand_size(P2)], [0, 0], "you draw");
            casts(t, P0, "Vorstclaw", &[], 1);
            assert_eq!(now(t, e), (5, 4, vec![20, 7, 7]), "power 7");
        }),
    ]);
}

#[test]
fn counters_when_you_cast_a_spell_from_elsewhere() {
    cr!("603.2", "601.2i", "122.1a", "702.34a");
    cases(&[
        // "This creature enters with a +1/+1 counter on it."
        // "Paradox — Whenever you cast a spell from anywhere other than your hand, double the
        // number of +1/+1 counters on this creature."
        ("Sisterhood of Karn", |t, n| {
            cr!("701.10e", "707.10");
            ruling!("Sisterhood of Karn", "functions only on the battlefield, so it doesn't trigger when you cast that spell from a zone other than your hand.");
            ruling!(
                "Sisterhood of Karn",
                "that spell wasn't cast and won't be counted by paradox abilities"
            );
            // Cast from exile itself.
            let c = impulse(t, n);
            let s = cast_card_as(t, P0, c, CastMethod::Normal, &[], 0);
            t.resolve_all();
            let s = t.g.current(s);
            assert_eq!(n1(t, s), 1);
            t.g.add_counters(obj(s), "charge", 1, None);
            casts(t, P0, "Memnite", &[], 0);
            flashback_n(
                t,
                P1,
                "Think Twice",
                &["Wastes", "Wastes", "Island"],
                &[],
                0,
            );
            t.resolve_all();
            let three = ["Wastes", "Wastes", "Island"];
            let x = flashback_n(t, P0, "Think Twice", &three, &[], 1);
            t.resolve();
            assert_eq!(n1(t, s), 2);
            // Twincast is cast from a hand, and the copy isn't cast.
            cast_n(t, P0, "Twincast", &[obj(x)], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 2, "the copy triggers nothing");
            t.resolve_all();
            assert_eq!(n1(t, s), 2);
            flashback_n(t, P0, "Think Twice", &three, &[], 1);
            t.resolve_all();
            assert_eq!(n1(t, s), 4, "doubled: two more");
            assert_eq!(t.counters(s, "charge"), 1, "+1/+1 counters only");
        }),
        // "Paradox — Whenever you cast a spell from anywhere other than your hand, put a +1/+1
        // counter on target creature."
        // "Team TARDIS — At the beginning of your end step, untap each creature you control
        // with a counter on it."
        ("The Thirteenth Doctor", |t, n| {
            cr!("115.1d");
            ruling!(
                "The Thirteenth Doctor",
                "Paradox abilities count any spells cast from zones other than your hand."
            );
            let d = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.g.tap(b);
            t.g.tap(d);
            casts(t, P0, "Memnite", &[], 0);
            let three = ["Wastes", "Wastes", "Island"];
            flashback_n(t, P1, "Think Twice", &three, &[], 0);
            t.resolve_all();
            aim(t, theirs);
            flashback_n(t, P0, "Think Twice", &three, &[], 1);
            offers(t, &[obj(d), obj(b), obj(theirs)], &[obj(ring), pl(P1)]);
            t.resolve_all();
            assert_eq!(ns(t, [d, b, theirs]), [0, 0, 1], "from a graveyard");
            let c = impulse(t, "Memnite");
            aim(t, b);
            cast_card_as(t, P0, c, CastMethod::Normal, &[], 1);
            t.resolve_all();
            assert_eq!(ns(t, [d, b, theirs]), [0, 1, 1], "from exile");
            at(t, P0, Step::End);
            assert!(!tapped(t, b) && tapped(t, d), "with a counter on it");
        }),
        // "Paradox — Whenever you cast a spell from anywhere other than your hand, this
        // creature deals 2 damage to target player. That player discards a card, then draws a
        // card. Put a +1/+1 counter on this creature."
        ("Memory Worm", |t, n| {
            cr!("115.1d", "120.3a", "608.2c", "701.9b");
            *t = TestGame::new(3);
            let w = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            let x = t.hand(P2, "Forest");
            let keep = t.hand(P2, "Hill Giant");
            t.hand(P0, "Hill Giant");
            t.hand(P1, "Hill Giant");
            casts(t, P0, "Memnite", &[], 0);
            let two = ["Wastes", "Island"];
            // "Target player mills three cards." Flashback {1}{U}
            flashback_n(t, P1, "Dream Twist", &two, &[pl(P1)], 0);
            t.resolve_all();
            assert_eq!((lives(t), n1(t, w)), (vec![20, 20, 20], 0));
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_choose(P2, &[obj(x)]);
            flashback_n(t, P0, "Dream Twist", &two, &[pl(P0)], 1);
            offers(t, &[pl(P0), pl(P1), pl(P2)], &[obj(b), obj(w)]);
            let (lib, gy) = (t.library_size(P2), t.graveyard_size(P2));
            t.resolve_all();
            assert_eq!(lives(t), [20, 20, 18]);
            assert_eq!(t.zone(x), Zone::Graveyard(P2), "their choice");
            assert_eq!(t.zone(keep), Zone::Hand(P2));
            assert_eq!(t.hand_size(P2), 2, "then drew a card");
            assert_eq!(
                (t.library_size(P2), t.graveyard_size(P2)),
                (lib - 1, gy + 1)
            );
            assert_eq!([t.hand_size(P0), t.hand_size(P1)], [1, 1], "that player");
            assert_eq!(n1(t, w), 1);
        }),
        // "Paradox — Whenever you cast a spell from anywhere other than your hand, this
        // creature deals 3 damage to any target. Then put a +1/+1 counter on this creature."
        ("Flaming Tyrannosaurus", |t, n| {
            cr!("115.4", "120.3a", "120.3e", "608.2c");
            let f = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let ring = t.battlefield(P1, "Sol Ring");
            casts(t, P0, "Memnite", &[], 0);
            let two = ["Wastes", "Island"];
            flashback_n(t, P1, "Dream Twist", &two, &[pl(P1)], 0);
            t.resolve_all();
            aim(t, w);
            flashback_n(t, P0, "Dream Twist", &two, &[pl(P0)], 1);
            offers(
                t,
                &[pl(P0), pl(P1), obj(w), obj(b), obj(f), obj(pw)],
                &[obj(ring)],
            );
            t.resolve_all();
            assert_eq!((damage(t, w), n1(t, f), n1(t, w)), (3, 1, 0));
            t.answer_targets(P0, &[pl(P1)]);
            flashback_n(t, P0, "Dream Twist", &two, &[pl(P0)], 1);
            t.resolve_all();
            assert_eq!((lives(t), n1(t, f)), (vec![20, 17], 2));
        }),
        // "Firebending X, where X is Fire Lord Zuko's power."
        // "Whenever you cast a spell from exile and whenever a permanent you control enters
        // from exile, put a +1/+1 counter on each creature you control."
        ("Fire Lord Zuko", |t, n| {
            cr!("603.6a", "400.7");
            let z = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Ornithopter", &[], 0);
            let two = ["Wastes", "Island"];
            flashback_n(t, P0, "Dream Twist", &two, &[pl(P0)], 0);
            t.resolve_all();
            let x = t.graveyard(P0, "Bonesplitter");
            goes(t, x, Zone::Battlefield, 0);
            let x = t.exile(P1, "Bonesplitter");
            goes(t, x, Zone::Battlefield, 0);
            // An opponent casts a spell from exile.
            t.library_top(P1, "Memnite");
            jump(t, P1);
            casts(t, P1, "Reckless Impulse", &[], 0);
            let c = t.g.find_in_zone(Zone::Exile, "Memnite")[0];
            cast_card_as(t, P1, c, CastMethod::Normal, &[], 0);
            t.resolve_all();
            jump(t, P0);
            assert_eq!(ns(t, [z, b]), [0, 0]);
            // Cast from exile; it then enters from the stack.
            let c = impulse(t, "Memnite");
            let m = cast_card_as(t, P0, c, CastMethod::Normal, &[], 1);
            t.resolve();
            assert_eq!(ns(t, [z, b, theirs]), [1, 1, 0], "a spell from exile");
            t.resolve();
            assert_eq!(t.stack_len(), 0, "Memnite didn't enter from exile");
            assert_eq!(n1(t, m), 0);
            // Exiled and returned.
            cast_n(t, P0, "Cloudshift", &[obj(b)], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "a permanent entered from exile");
            t.resolve_all();
            assert_eq!(ns(t, [z, b, m, theirs]), [2, 1, 1, 0]);
            let x = t.exile(P0, "Bonesplitter");
            let x = goes(t, x, Zone::Battlefield, 1);
            assert_eq!(ns(t, [z, b, m, x]), [3, 2, 2, 0], "a noncreature permanent");
        }),
        // "Whenever a modified creature you control attacks, exile the top card of your
        // library. You may play that card this turn."
        // "Whenever you cast a spell from exile, put a +1/+1 counter on target creature you
        // control."
        ("Kami of Celebration", |t, n| {
            cr!("115.1d");
            let k = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            casts(t, P0, "Memnite", &[], 0);
            let two = ["Wastes", "Island"];
            flashback_n(t, P0, "Dream Twist", &two, &[pl(P0)], 0);
            t.resolve_all();
            // An opponent casts a spell from exile.
            t.library_top(P1, "Memnite");
            jump(t, P1);
            casts(t, P1, "Reckless Impulse", &[], 0);
            let c = t.g.find_in_zone(Zone::Exile, "Memnite")[0];
            cast_card_as(t, P1, c, CastMethod::Normal, &[], 0);
            t.resolve_all();
            jump(t, P0);
            let c = impulse(t, "Memnite");
            aim(t, b);
            cast_card_as(t, P0, c, CastMethod::Normal, &[], 1);
            offers(t, &[obj(k), obj(b)], &[obj(theirs), obj(ring)]);
            t.resolve_all();
            assert_eq!(ns(t, [k, b, theirs]), [0, 1, 0]);
            // The modified creature attacks: the exiled card, cast after combat.
            let top = t.library_top(P0, "Ornithopter");
            attacks(t, &[b], 1);
            assert_eq!(t.zone(top), Zone::Exile);
            t.advance_to(P0, Step::PostcombatMain);
            aim(t, k);
            let c = t.g.current(top);
            cast_card_as(t, P0, c, CastMethod::Normal, &[], 1);
            t.resolve_all();
            assert_eq!(ns(t, [k, b]), [1, 1]);
        }),
    ]);
}

#[test]
fn counters_when_a_spell_with_a_target_is_cast() {
    cr!("603.2", "601.2c", "601.2i", "122.1a");
    cases(&[
        // "Double strike"
        // "Whenever you cast a spell that targets a creature you control, put a +1/+1 counter
        // on Mockingbird."
        ("Mockingbird, Ace Agent", |t, n| {
            cr!("115.1a", "115.1b");
            let m = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Giant Growth", &[obj(theirs)], 0);
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 0);
            casts(t, P0, "Memnite", &[], 0);
            let land = t.battlefield(P0, "Wastes");
            casts(t, P0, "Wild Growth", &[obj(land)], 0);
            casts(t, P1, "Giant Growth", &[obj(b)], 0);
            // An ability that targets isn't a spell.
            let e = t.battlefield(P0, "Bonesplitter");
            t.lands(P0, "Wastes", 1);
            act(t, P0, e, "equip", &[obj(b)]).unwrap();
            stacked(t, 1, "equip");
            t.resolve_all();
            assert_eq!(n1(t, m), 0);
            casts(t, P0, "Giant Growth", &[obj(b)], 1);
            assert_eq!(ns(t, [m, b]), [1, 0]);
            casts(t, P0, "Holy Strength", &[obj(m)], 1);
            assert_eq!(n1(t, m), 2, "an Aura spell; itself");
            // "Put a +1/+1 counter on target creature. Put a +1/+1 counter on target
            // creature.": two targets, one spell.
            casts(t, P0, "Common Bond", &[obj(b), obj(g)], 1);
            assert_eq!(ns(t, [m, b, g]), [3, 1, 1]);
        }),
        // "Whenever you cast a spell that targets a creature you control, put a +1/+1 counter
        // on Colleen Wing. Scry 1."
        ("Colleen Wing, Street Samurai", |t, n| {
            cr!("701.22a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Giant Growth", &[obj(theirs)], 0);
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 0);
            let land = t.battlefield(P0, "Wastes");
            casts(t, P0, "Wild Growth", &[obj(land)], 0);
            casts(t, P1, "Giant Growth", &[obj(b)], 0);
            assert_eq!((n1(t, c), scries(t)), (0, vec![]));
            let under = t.library_top(P0, "Forest");
            let top = t.library_top(P0, "Island");
            scry_away(t, &[top]);
            casts(t, P0, "Giant Growth", &[obj(b)], 1);
            assert_eq!((ns(t, [c, b]), scries(t)), ([1, 0], vec![1]));
            assert!(only_p0_looks(t));
            assert!(at_bottom(t, top) && super::vg3_common::top(t, P0) == under);
        }),
        // "Reach, vigilance"
        // "Whenever you cast a spell that targets a creature, put a +1/+1 counter on Hawkeye.
        // Scry 1."
        ("Hawkeye, Bowslinger", |t, n| {
            cr!("701.22a");
            let h = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            casts(t, P0, "Smelt", &[obj(ring)], 0);
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 0);
            casts(t, P1, "Giant Growth", &[obj(theirs)], 0);
            assert_eq!((n1(t, h), scries(t)), (0, vec![]));
            let under = t.library_top(P0, "Forest");
            let top = t.library_top(P0, "Island");
            scry_away(t, &[top]);
            casts(t, P0, "Giant Growth", &[obj(theirs)], 1);
            assert_eq!((ns(t, [h, theirs]), scries(t)), ([1, 0], vec![1]));
            assert!(only_p0_looks(t));
            assert!(at_bottom(t, top) && super::vg3_common::top(t, P0) == under);
            casts(t, P0, "Giant Growth", &[obj(b)], 1);
            assert_eq!((n1(t, h), scries(t)), (2, vec![1, 1]));
        }),
        // "Repartee — Whenever you cast an instant or sorcery spell that targets a creature,
        // put a +1/+1 counter on target creature you control."
        ("Graduation Day", |t, n| {
            cr!("115.1d", "603.3b");
            ruling!("Graduation Day", "A repartee ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack.");
            ruling!("Graduation Day", "As long as that spell targeted one or more creatures when it was cast, the repartee ability will trigger and later resolve.");
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 0);
            casts(t, P0, "Smelt", &[obj(ring)], 0);
            casts(t, P0, "Holy Strength", &[obj(b)], 0);
            casts(t, P1, "Giant Growth", &[obj(b)], 0);
            assert_eq!(ns(t, [b, g]), [0, 0]);
            // An instant, countered.
            aim(t, g);
            let s = cast_n(t, P0, "Giant Growth", &[obj(theirs)], 1);
            offers(t, &[obj(b), obj(g)], &[obj(theirs), obj(e)]);
            counter_it(t, s);
            t.resolve_all();
            assert_eq!(ns(t, [b, g, theirs]), [0, 1, 0]);
            assert_eq!(t.pt(theirs), (2, 2));
            // A sorcery, whose target leaves.
            aim(t, b);
            cast_n(t, P0, "Honor", &[obj(theirs)], 1);
            t.g.move_object(theirs, Zone::Exile, MoveCause::Effect, None);
            t.resolve();
            assert_eq!(t.stack_len(), 1, "the ability resolved before the spell");
            assert_eq!(ns(t, [b, g]), [1, 1]);
        }),
        // "Flying"
        // "Whenever you cast an instant or sorcery spell that targets an artifact or land,
        // copy that spell. You may choose new targets for the copy. Put two +1/+1 counters on
        // Fin Fang Foom."
        ("Fin Fang Foom", |t, n| {
            cr!("707.10", "707.10c");
            let f = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Craw Wurm");
            let r1 = t.battlefield(P1, "Sol Ring");
            let r2 = t.battlefield(P1, "Bonesplitter");
            casts(t, P0, "Lightning Bolt", &[obj(b)], 0);
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 0);
            let land = t.battlefield(P0, "Wastes");
            casts(t, P0, "Wild Growth", &[obj(land)], 0);
            let mine = t.battlefield(P0, "Bonesplitter");
            casts(t, P1, "Smelt", &[obj(mine)], 0);
            assert_eq!(n1(t, f), 0);
            // The copy gets a new target.
            t.answer_yes(P0, true);
            cast_n(t, P0, "Smelt", &[obj(r1)], 1);
            t.answer_targets(P0, &[obj(r2)]);
            t.resolve();
            assert_eq!((n1(t, f), t.stack_len()), (2, 2), "above the original");
            t.resolve();
            assert!(!t.on_battlefield(r2) && t.on_battlefield(r1));
            t.resolve();
            assert!(!t.on_battlefield(r1), "and the original");
            // A sorcery that targets a land, its copy with the same target.
            let l1 = t.battlefield(P1, "Forest");
            let l2 = t.battlefield(P1, "Forest");
            t.answer_yes(P0, false);
            let q = asked_yes(t, P0);
            casts(t, P0, "Craterize", &[obj(l1)], 1);
            assert_eq!(asked_yes(t, P0), q + 1);
            assert!(!t.on_battlefield(l1) && t.on_battlefield(l2), "declined");
            assert_eq!(n1(t, f), 4);
        }),
    ]);
}

#[test]
fn counters_when_an_instant_or_sorcery_or_the_second_spell_is_cast() {
    cr!("603.2", "601.2i", "122.1a");
    cases(&[
        // "Flying"
        // "Opus — Whenever you cast an instant or sorcery spell, this creature gets +3/+0
        // until end of turn. If five or more mana was spent to cast that spell, put three
        // +1/+1 counters on this creature instead."
        ("Spectacular Skywhale", |t, n| {
            cr!("601.2h", "611.2a", "614.15", "702.66a");
            ruling!("Spectacular Skywhale", "An opus ability resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack.");
            let s = t.battlefield(P0, n);
            casts(t, P0, "Stone Golem", &[], 0);
            p1_casts(t, "Brilliant Plan", &[], 0);
            assert_eq!(t.pt(s), (1, 4));
            let x = cast_n(t, P0, "Weave Fate", &[], 1);
            t.resolve();
            assert_eq!((t.pt(s), t.stack_len()), ((4, 4), 1), "four mana");
            assert_eq!(n1(t, s), 0);
            t.resolve_all();
            assert!(t.in_graveyard(P0, "Weave Fate") && !t.g.is_live(x));
            next_turn(t);
            assert_eq!(t.pt(s), (1, 4), "until end of turn");
            next_main(t, P0);
            // Mana value 8, with seven cards exiled for it: one mana was spent.
            let gy: Vec<_> = (0..7).map(|_| obj(t.graveyard(P0, "Forest"))).collect();
            t.battlefield(P0, "Island");
            for l in t.named_on_battlefield("Wastes") {
                t.g.tap(l);
            }
            let c = t.hand(P0, "Treasure Cruise");
            t.answer_choose(P0, &gy);
            cast_card_as(t, P0, c, CastMethod::Normal, &[], 1);
            t.resolve_all();
            assert_eq!((t.pt(s), n1(t, s)), ((4, 4), 0), "one mana spent");
            let x = cast_n(t, P0, "Brilliant Plan", &[], 1);
            counter_it(t, x);
            t.resolve_all();
            assert_eq!((t.pt(s), n1(t, s)), ((7, 7), 3), "counters instead");
            casts(t, P0, "Opportunity", &[pl(P0)], 1);
            assert_eq!((t.pt(s), n1(t, s)), ((10, 10), 6), "six mana");
        }),
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, this creature
        // can't be blocked this turn. If that spell has mana value 5 or greater, put a +1/+1
        // counter on this creature."
        ("Prismari Apprentice", |t, n| {
            cr!("202.3", "509.1b", "611.2a", "707.10");
            ruling!("Prismari Apprentice", "If an effect creates a copy of an instant or sorcery spell, this will also cause the magecraft ability to trigger.");
            let a = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            casts(t, P0, "Stone Golem", &[], 0);
            p1_casts(t, "Brilliant Plan", &[], 0);
            casts(t, P0, "Weave Fate", &[], 1);
            assert_eq!(n1(t, a), 0, "mana value 4");
            assert_eq!(blockable(t, [a, g], w), [false, true]);
            assert_eq!(lives(t), [20, 15]);
            next_main(t, P0);
            // Twincast has mana value 2; the copy it makes has mana value 5.
            let s = cast_n(t, P0, "Brilliant Plan", &[], 1);
            t.resolve();
            assert_eq!(n1(t, a), 1, "mana value 5");
            cast_n(t, P0, "Twincast", &[obj(s)], 1);
            t.resolve();
            assert_eq!(n1(t, a), 1);
            t.resolve();
            stacked(t, 3, "the copy, and the ability for it");
            t.resolve();
            assert_eq!(n1(t, a), 2, "a copy");
            t.resolve_all();
            // The copy of a creature spell isn't an instant or sorcery spell.
            let s = cast_n(t, P0, "Colossal Dreadmaw", &[], 0);
            cast_n(t, P0, "Double Major", &[obj(s)], 1);
            t.resolve();
            t.resolve();
            stacked(t, 2, "the copy above the Dreadmaw");
            t.resolve_all();
            assert_eq!(n1(t, a), 2);
            // An instant, an opponent's copy of it, and P0's.
            let s = cast_n(t, P0, "Opportunity", &[pl(P0)], 1);
            t.resolve();
            assert_eq!(n1(t, a), 3, "mana value 6");
            cast_n(t, P1, "Twincast", &[obj(s)], 0);
            t.resolve();
            stacked(t, 2, "only the opponent's copy above the spell");
            t.resolve();
            cast_n(t, P0, "Twincast", &[obj(s)], 1);
            t.resolve();
            t.resolve();
            stacked(t, 3, "the copy, and the ability for it");
            t.resolve();
            assert_eq!(n1(t, a), 4);
            t.resolve_all();
            next_main(t, P0);
            assert!(could_block(t, a, w), "this turn only");
        }),
        // "Flurry — Whenever you cast your second spell each turn, put a +1/+1 counter on this
        // creature. Scry 1."
        ("Poised Practitioner", |t, n| {
            cr!("701.22a");
            ruling!("Poised Practitioner", "Spells that were cast before a permanent with flurry count. If that permanent was the first spell you cast that turn, the next spell you cast that turn is your second spell.");
            let p = casts(t, P0, n, &[], 0);
            // An opponent's spells aren't yours.
            casts(t, P1, "Lightning Bolt", &[pl(P1)], 0);
            casts(t, P1, "Lightning Bolt", &[pl(P1)], 0);
            assert_eq!((n1(t, p), scries(t)), (0, vec![]));
            let under = t.library_top(P0, "Forest");
            let top = t.library_top(P0, "Island");
            scry_away(t, &[top]);
            casts(t, P0, "Memnite", &[], 1);
            assert_eq!((n1(t, p), scries(t)), (1, vec![1]));
            assert!(only_p0_looks(t));
            assert!(at_bottom(t, top) && super::vg3_common::top(t, P0) == under);
            casts(t, P0, "Memnite", &[], 0);
            // Each turn: an opponent's turn too.
            next_main(t, P1);
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 0);
            casts(t, P0, "Lightning Bolt", &[pl(P1)], 1);
            assert_eq!(n1(t, p), 2);
        }),
    ]);
}
