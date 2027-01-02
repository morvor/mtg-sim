//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that put, remove or
//! count counters other than +1/+1 counters, second part: chapters, deaths, cycling, casting and
//! entering.

use super::vg6a_common::*;

#[test]
fn a_chapter_is_reached() {
    cr!("715.2b", "715.4", "603.2");
    cases(&[
        // "II — Return target legendary creature card from your graveyard to the battlefield. Put
        // your choice of a first strike, vigilance, or lifelink counter on it."
        ("The Night of the Doctor", |t, n| {
            cr!("122.1b", "608.2d", "603.3d");
            let all = [
                ("first strike", K::FirstStrike),
                ("vigilance", K::Vigilance),
                ("lifelink", K::Lifelink),
            ];
            for (i, (k, word)) in all.into_iter().enumerate() {
                let s = on_loan(t, n);
                lore(t, s, 1);
                let [a, b, c, d] = bury(
                    t,
                    [
                        "Isamaru, Hound of Konda",
                        "Sivitri Scarzam",
                        "Watchwolf",
                        "Embercleave",
                    ],
                );
                let e = t.graveyard(P1, "Isamaru, Hound of Konda");
                aim(t, a);
                jump(t, P1);
                next_chapter(t, s, 1);
                tgt(t, &[a, b]);
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                does(t, &[To(a, FIELD), Ctr(a, k, 1), To(s, Zone::Graveyard(P1))]);
                assert!(kw(t, a, word));
                for x in [a, b, c, d, e, s] {
                    vanish(t, x);
                }
            }
        }),
        // "II, III, IV — Tap up to one target creature and put a stun counter on it."
        ("Summon: Valefor", |t, n| {
            cr!("115.6", "122.1d", "715.2c");
            let c = table(t);
            let s = t.battlefield(P0, n);
            lore(t, s, 1);
            jump(t, P1);
            let all = [&c.mine[..], &c.theirs[..], &[s]].concat();
            let [x, y] = [c.theirs[0], c.mine[1]];
            ruling!(
                "Summon: Valefor",
                "Once the number of lore counters on a Saga is greater than or equal to the greatest number among its chapter abilities, the Saga's controller sacrifices it"
            );
            for (pick, want) in [
                (vec![], vec![]),
                (vec![x], vec![Taps(x), Ctr(x, "stun", 1)]),
                (vec![y], vec![Ctr(y, "stun", 1), To(s, GRAVE)]),
            ] {
                aims(t, &pick);
                next_chapter(t, s, 1);
                tgt_n(t, (0, 1), &all);
                does(t, &want);
            }
            // It stays tapped once.
            next_main(t, P1);
            assert_eq!((tapped(t, x), t.counters(x, "stun")), (true, 0));
            next_main(t, P1);
            assert!(!tapped(t, x));
            ruling!(
                "Summon: Valefor",
                "Once a chapter ability has triggered, the ability on the stack won't be affected if the Saga gains or loses counters, or if it leaves the battlefield."
            );
            let (s, x) = (on_loan(t, n), c.theirs[3]);
            lore(t, s, 1);
            aims(t, &[x]);
            next_chapter(t, s, 1);
            vanish(t, s);
            does(t, &[Taps(x), Ctr(x, "stun", 1)]);
        }),
        // "V — Ultimate End — Other creatures you control get +2/+2 until end of turn. Put an
        // indestructible counter on each of them."
        ("Summon: Knights of Round", |t, n| {
            cr!("122.1b", "611.2c", "514.2");
            let c = table(t);
            let factory = t.battlefield(P0, "Mishra's Factory");
            let s = on_loan(t, n);
            lore(t, s, 3);
            next_chapter(t, s, 1);
            clear_stack(t);
            next_chapter(t, s, 1);
            // With a lore counter fewer it stays; it isn't an "other creature".
            lore(t, s, 4);
            jump(t, P1);
            let mut want = vec![];
            for (x, a, b) in [(c.mine[0], 5, 5), (c.mine[1], 3, 3), (c.mine[2], 3, 3)] {
                want.extend([
                    Pt(x, a, b),
                    Gains(x, K::Indestructible),
                    Ctr(x, "indestructible", 1),
                ]);
            }
            does(t, &want);
            wakes_unchanged(t, factory);
            let late = t.battlefield(P0, "Watchwolf");
            assert_eq!(
                (t.pt(late), kw(t, late, K::Indestructible)),
                ((3, 3), false)
            );
            jump(t, P0);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(t.pt(c.mine[0]), (5, 5));
            next_main(t, P1);
            assert_eq!(
                (t.pt(c.mine[0]), kw(t, c.mine[0], K::Indestructible)),
                ((3, 3), true)
            );
        }),
    ]);
}

/// Puts a new Aura `n` on `on`, `owner`'s card under P0's control, with `k` counters of `kind`
/// and one of another kind.
fn aura(t: &mut TestGame, n: &str, owner: PlayerId, on: Entity, kind: &str, k: u32) -> ObjectId {
    let a = t.battlefield(owner, n);
    give(t, a, P0);
    assert!(t.g.attach(a, on));
    if k > 0 {
        put(t, a, kind, k);
    }
    put(t, a, "charge", 1);
    t.g.recompute();
    a
}

#[test]
fn something_dies_or_a_player_loses() {
    cr!("603.6c", "603.10a", "608.2h", "113.7a");
    cases(&[
        // "When enchanted creature dies, draw a card for each page counter on this Aura."
        ("Private Research", |t, n| {
            cr!("704.5m", "121.2");
            next_main(t, P1);
            let c = t.battlefield(P1, "Watchwolf");
            let a = aura(t, n, P1, obj(c), "page", 2);
            enchanted_dies(t, c, a);
            does(t, &[Draws(P0, 2)]);
        }),
        // "When enchanted creature dies, this Aura deals X damage to any target, where X is the
        // number of fuse counters on this Aura."
        ("Incendiary", |t, n| {
            cr!("704.5m", "115.4", "120.3a", "120.3e");
            next_main(t, P1);
            for to_player in [true, false] {
                // (Its lifelink and deathtouch aren't the Aura's.)
                let c = t.battlefield(P1, "Vampire Nighthawk");
                let x = t.battlefield(P0, "Craw Wurm");
                let ring = t.battlefield(P1, "Sol Ring");
                let a = aura(t, n, P1, obj(c), "fuse", 3);
                t.answer_targets(P0, &[if to_player { pl(P1) } else { obj(x) }]);
                enchanted_dies(t, c, a);
                could_target(t, P0, (1, 1), &[pl(P0), pl(P1), obj(x)]);
                does(t, &[if to_player { Life(P1, -3) } else { Dmg(x, 3) }]);
                vanish(t, x);
                vanish(t, ring);
            }
        }),
        // "When enchanted player loses the game, you gain X life and draw X cards, where X is the
        // number of spite counters on this Aura."
        ("Curse of Vengeance", |_, n| {
            cr!("104.3b", "303.4b", "303.4c", "603.10f", "800.4d");
            for p in [P1, P2] {
                let t = &mut TestGame::new(4);
                let c = aura(t, n, P3, pl(P1), "spite", 3);
                let other = t.battlefield(P0, "Sol Ring");
                put(t, other, "spite", 5);
                t.battlefield(P2, "Watchwolf");
                next_main(t, P2);
                next_main(t, P3);
                t.g.players[p.idx()].life = 0;
                stacked(t, usize::from(p == P1), "a player lost the game");
                assert!(t.has_lost(p));
                if p == P1 {
                    assert_eq!(t.zone(c), Zone::Graveyard(P3));
                    does(t, &[Life(P0, 3), Draws(P0, 3)]);
                }
            }
            ruling!(
                "Curse of Vengeance",
                "you'll lose the game before Curse of Vengeance's second triggered ability gives you more life."
            );
            let t = &mut TestGame::new(4);
            aura(t, n, P3, pl(P1), "spite", 3);
            t.g.players[0].life = -1;
            t.g.players[1].life = 0;
            stacked(t, 0, "both players lost the game");
            assert!(t.has_lost(P0) && t.has_lost(P1));
        }),
        // "When this creature dies, draw cards equal to the number of oil counters on it."
        ("Watchful Blisterzoa", |t, n| {
            cr!("121.2");
            let c = on_loan(t, n);
            counters_and_falls(t, c, "oil");
            does(t, &[Draws(P0, 3)]);
            // With none, but another counter.
            let c = on_loan(t, n);
            let k = t.counters(c, "oil");
            t.g.remove_counters(obj(c), "oil", k);
            put(t, c, "charge", 1);
            falls(t, c);
            does(t, &[]);
        }),
        // "When this creature dies, you gain 2 life for each age counter on it."
        ("Arctic Nishoba", |t, n| {
            cr!("119.3");
            let c = on_loan(t, n);
            counters_and_falls(t, c, "age");
            does(t, &[Life(P0, 6)]);
        }),
    ]);
}

/// Another creature dies and nothing triggers; then `c`, which the Aura `a` enchants, dies:
/// exactly one ability triggers, and `a` is put into the graveyard.
#[track_caller]
fn enchanted_dies(t: &mut TestGame, c: ObjectId, a: ObjectId) {
    for p in [P0, P1] {
        let o = t.battlefield(p, "Watchwolf");
        dying(t, o, 0);
    }
    t.g.destroy(c, None);
    stacked(t, 1, "the enchanted creature died");
    assert_eq!(t.zone(a), Zone::Graveyard(t.obj(a).owner));
}

/// `c` has three counters of `kind` (and other counters are around) as it dies.
#[track_caller]
fn counters_and_falls(t: &mut TestGame, c: ObjectId, kind: &str) {
    let other = t.battlefield(P0, "Sol Ring");
    put(t, other, kind, 5);
    let k = 3 - t.counters(c, kind);
    put(t, c, kind, k);
    put(t, c, "charge", 1);
    falls(t, c);
}

#[test]
fn it_is_cycled_or_cast() {
    cr!("603.2", "603.3d");
    cases(&[
        // "When you cycle this card, put a deathtouch counter on target creature you control."
        ("Void Beckoner", |t, n| {
            ruling!(
                "Void Beckoner",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            ruling!(
                "Void Beckoner",
                "You can cycle a card even if it has a triggered ability from cycling that won't have a legal target."
            );
            cycled(t, n, "Swamp", "deathtouch", K::Deathtouch);
        }),
        // "When you cycle this card, put a first strike counter on target creature you control."
        ("Sanctuary Smasher", |t, n| {
            ruling!(
                "Sanctuary Smasher",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            ruling!(
                "Sanctuary Smasher",
                "You can cycle a card even if it has a triggered ability from cycling that won't have a legal target."
            );
            cycled(t, n, "Mountain", "first strike", K::FirstStrike);
        }),
        // "When you cycle this card, put a flying counter on target creature you control."
        ("Avian Oddity", |t, n| {
            ruling!(
                "Avian Oddity",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            ruling!(
                "Avian Oddity",
                "You can cycle a card even if it has a triggered ability from cycling that won't have a legal target."
            );
            cycled(t, n, "Island", "flying", K::Flying);
        }),
        // "When you cast this spell, copy it for each kind of counter among permanents you
        // control. You may choose new targets for the copies."
        ("Storm of Forms", |t, n| {
            cr!("601.2i", "707.10", "707.10c", "122.1");
            let v =
                ["Watchwolf", "Memnite", "Sol Ring", "Hill Giant"].map(|c| t.battlefield(P1, c));
            let [a, b] = ["Watchwolf", "Glorious Anthem"].map(|c| on_loan(t, c));
            let (c, token) = (t.battlefield(P0, "Island"), one_token(t, P0));
            // Three kinds among P0's permanents (one only on P1's cards, one only on a land and
            // one only on a token); one more on P1's, on a player and in exile.
            put(t, a, "+1/+1", 3);
            put(t, b, "+1/+1", 1);
            put(t, c, "charge", 2);
            put(t, token, "time", 1);
            put(t, v[0], "stun", 1);
            t.g.add_counters(pl(P0), "energy", 2, None);
            let away = t.custom(P0, (*filler_card()).clone(), Zone::Exile);
            put(t, away, "page", 1);
            jump(t, P1);
            age(t);
            t.answer_targets(P0, &[obj(v[3])]);
            let (card, was) = (pay(t, P0, n), t.stack_len());
            let s = t.cast(P0, card).go();
            stacked(t, was + 2, "it was cast");
            let opt = pay(t, P0, "Opt");
            let opt = t.cast(P0, opt).go();
            stacked(t, was + 3, "another spell was cast");
            t.g.counter(opt, None);
            for x in &v[..3] {
                t.answer_yes(P0, true);
                t.answer_targets(P0, &[obj(*x)]);
            }
            t.resolve();
            assert_eq!((t.stack_len(), t.g.stack[0]), (4, s), "three copies");
            t.resolve();
            t.resolve();
            t.resolve();
            assert_eq!(t.stack_len(), 1);
            assert!(v[..3].iter().all(|x| t.zone(*x) == Zone::Hand(P1)));
            does(t, &[To(v[3], Zone::Hand(P1)), To(s, GRAVE)]);
        }),
    ]);
}

/// "When you cycle this card, put a [`kind`] counter on target creature you control." (Cycling
/// {2} and one mana of `land`)
#[track_caller]
fn cycled(t: &mut TestGame, n: &str, land: &str, kind: &'static str, word: K) {
    cr!("702.29a", "702.29c", "122.1b");
    let c = table(t);
    discards_plainly(t, n);
    let lands = [land, "Wastes", "Wastes"];
    for p in [P0, P1] {
        for l in lands {
            t.battlefield(p, l);
        }
    }
    // Another card; and an opponent cycles this one: their ability.
    let h = t.hand(P0, "Wasteland Scorpion");
    act(t, P0, h, "cycling", &[]).expect("cycling");
    stacked(t, 1, "another card was cycled");
    t.resolve_all();
    let h = t.hand(P1, n);
    t.answer_targets(P1, &[obj(c.theirs[1])]);
    act(t, P1, h, "cycling", &[]).expect("cycling");
    stacked(t, 2, "P1 cycled it");
    could_target(t, P1, (1, 1), &c.theirs.map(obj));
    top_does(t, &[Ctr(c.theirs[1], kind, 1), Gains(c.theirs[1], word)]);
    does(t, &[Draws(P1, 1)]);
    for l in ["Wastes", land] {
        t.lands(P0, l, 2);
    }
    aim(t, c.mine[0]);
    jump(t, P1);
    let h = t.hand(P0, n);
    act(t, P0, h, "cycling", &[]).expect("cycling");
    stacked(t, 2, "it was cycled");
    tgt(t, &c.mine);
    top_does(t, &[Ctr(c.mine[0], kind, 1), Gains(c.mine[0], word)]);
    does(t, &[Draws(P0, 1)]);
    // Without a creature, it's cycled all the same.
    for x in c.mine {
        vanish(t, x);
    }
    let h = t.hand(P0, n);
    untap_all(t, land);
    act(t, P0, h, "cycling", &[]).expect("cycling");
    stacked(t, 1, "it was cycled");
    does(t, &[Draws(P0, 1)]);
}

/// P0's lands named `land` or Wastes become untapped.
fn untap_all(t: &mut TestGame, land: &str) {
    for l in [land, "Wastes"] {
        for x in t.named_on_battlefield(l) {
            untap(t, x);
        }
    }
}

#[test]
fn it_enters_and_counters_are_put_or_counted() {
    cr!("603.6a");
    cases(&[
        // "When Hapatra enters, for each opponent, put X -1/-1 counters on up to one target
        // creature that player controls, where X is the greatest mana value among cards in your
        // graveyard."
        ("Hapatra, the Desert Fang", |_, n| {
            cr!("115.6", "806.1", "608.2h", "202.3e");
            let t = &mut TestGame::new(3);
            let [bears, ring, hydra, _] = bury(
                t,
                ["Grizzly Bears", "Sol Ring", "Voracious Hydra", "Forest"],
            );
            // (Mana value 3.)
            let mortify = t.graveyard(P0, "Mortify");
            t.graveyard(P1, "Craw Wurm");
            let [a, b, x, y] = each_opponents(t);
            for (pick, ks) in [(vec![], [0, 0]), (vec![x], [0, 1]), (vec![a, x], [1, 1])] {
                picks_each(t, &pick, &[a, b], &[x, y]);
                let h = arrives(t, n);
                each_offered(t, &[a, b], &[x, y]);
                let mut want = vec![];
                for (i, (c, (p, q))) in [(a, (6, 4)), (x, (6, 6))].into_iter().enumerate() {
                    if ks[i] == 1 {
                        want.push(Ctr(c, "-1/-1", 3));
                        want.push(Pt(c, p - 3, q - 3));
                    }
                }
                does(t, &want);
                for c in [a, x] {
                    let k = t.counters(c, "-1/-1");
                    t.g.remove_counters(obj(c), "-1/-1", k);
                }
                vanish(t, h);
            }
            // As it resolves: Mortify is gone, so two (the Bears').
            picks_each(t, &[a], &[a, b], &[x, y]);
            let h = comes(t, n);
            vanish(t, mortify);
            does(t, &[Ctr(a, "-1/-1", 2), Pt(a, 4, 2)]);
            vanish(t, h);
            for k in [0, 1] {
                let b = if k == 0 {
                    b
                } else {
                    t.battlefield(P1, "Memnite")
                };
                picks_each(t, &[b], &[a, b], &[x, y]);
                let h = comes(t, n);
                does(t, &[To(b, Zone::Graveyard(P1))]);
                vanish(t, h);
            }
            // With only a land card left, X is 0.
            for x in [bears, ring, hydra] {
                vanish(t, x);
            }
            let b = t.battlefield(P1, "Memnite");
            picks_each(t, &[b], &[a, b], &[x, y]);
            comes(t, n);
            does(t, &[]);
            // Her own card, of mana value 5, when she has died by then.
            picks_each(t, &[x], &[a, b], &[x, y]);
            let own = t.enter(P0, n);
            stacked(t, 1, "she entered");
            t.g.destroy(own, None);
            does(t, &[Ctr(x, "-1/-1", 5), Pt(x, 1, 1)]);
        }),
        // "When Hapatra enters, for each opponent, tap up to one target creature that player
        // controls. Put a stun counter on each of those creatures."
        ("Hapatra, the Desert Frost", |_, n| {
            cr!("115.6", "806.1", "122.1d", "701.26a");
            let t = &mut TestGame::new(3);
            let [a, b, x, y] = each_opponents(t);
            for pick in [vec![], vec![x], vec![a, x], vec![b], vec![b, x]] {
                picks_each(t, &pick, &[a, b], &[x, y]);
                let h = arrives(t, n);
                each_offered(t, &[a, b], &[x, y]);
                let mut want = vec![];
                for c in &pick {
                    want.push(Ctr(*c, "stun", 1));
                    if !tapped(t, *c) {
                        want.push(Taps(*c));
                    }
                }
                does(t, &want);
                vanish(t, h);
            }
            // P1's Craw Wurm got one and the Memnite two: it stays tapped twice.
            for (k, taps) in [(1, true), (0, true), (0, false)] {
                next_main(t, P1);
                assert_eq!((tapped(t, a), t.counters(a, "stun")), (k == 1, 0));
                assert_eq!((tapped(t, b), t.counters(b, "stun")), (taps, k));
            }
        }),
        // "When this creature enters, it deals X damage to any target, where X is the number of
        // permanents you control with oil counters on them."
        ("Urabrask's Anointer", |t, n| {
            cr!("115.4", "120.3a", "608.2h");
            let c = table(t);
            put(t, c.mine[0], "oil", 3);
            put(t, c.mine[1], "charge", 1);
            put(t, c.theirs[0], "oil", 1);
            let land = t.named_on_battlefield("Forest")[0];
            for x in [land, c.mine[2]] {
                put(t, x, "oil", 1);
            }
            let g = t.graveyard(P0, "Sol Ring");
            put(t, g, "oil", 1);
            t.answer_targets(P0, &[pl(P1)]);
            let v = arrives_on_loan(t, n);
            let mut all = vec![pl(P0), pl(P1), obj(v)];
            all.extend(c.mine.iter().chain(&c.theirs).map(|x| obj(*x)));
            could_target(t, P0, (1, 1), &all);
            // P1's Watchwolf, the land, the token and the Anointer itself.
            put(t, v, "oil", 1);
            does(t, &[Life(P1, -4)]);
            vanish(t, v);
            vanish(t, c.mine[2]);
            // As it resolves; and P1 controls the Anointer then.
            aim(t, c.theirs[3]);
            let v = comes(t, n);
            put(t, v, "oil", 1);
            put(t, c.mine[1], "oil", 1);
            does(t, &[Dmg(c.theirs[3], 3)]);
        }),
        // "When this artifact enters, put a -1/-1 counter on each creature target player
        // controls."
        ("Contagion Engine", |_, n| {
            cr!("122.1a", "115.1d", "704.5q");
            let t = &mut TestGame::new(3);
            let c = table(t);
            vanish(t, c.mine[1]);
            vanish(t, c.mine[2]);
            t.battlefield(P2, "Watchwolf");
            with_p1p1_on(t, c.theirs[0], 1);
            t.answer_targets(P0, &[pl(P1)]);
            let v = arrives(t, n);
            could_target(t, P0, (1, 1), &[pl(P0), pl(P1), pl(P2)]);
            let mut want = vec![To(c.theirs[2], Zone::Nowhere)];
            for (x, a, b) in [(c.theirs[1], 2, 2), (c.theirs[3], 5, 3)] {
                want.extend([Ctr(x, "-1/-1", 1), Pt(x, a, b)]);
            }
            // The +1/+1 counter and the -1/-1 counter are removed.
            ruling!(
                "Contagion Engine",
                "they're removed in pairs as a state-based action so that the permanent has only one of those kinds of counters on it."
            );
            let x = c.theirs[0];
            want.extend([Ctr(x, "+1/+1", -1), Pt(x, 3, 3)]);
            does(t, &want);
            vanish(t, v);
            t.answer_targets(P0, &[pl(P0)]);
            comes(t, n);
            does(t, &[Ctr(c.mine[0], "-1/-1", 1), Pt(c.mine[0], 2, 2)]);
            // As a creature P0 controls, the Engine gets one too.
            t.battlefield(P1, "March of the Machines");
            let ring = t.named_on_battlefield("Sol Ring")[0];
            t.answer_targets(P0, &[pl(P0)]);
            let own = t.enter(P0, n);
            stacked(t, 1, "it entered");
            let mut want = vec![To(ring, GRAVE)];
            for (x, a, b) in [(c.mine[0], 1, 1), (own, 5, 5)] {
                want.extend([Ctr(x, "-1/-1", 1), Pt(x, a, b)]);
            }
            does(t, &want);
        }),
        // "When this enchantment enters, put a flying counter on each face-down creature you
        // control."
        ("Veiled Ascension", |t, n| {
            cr!("122.1b", "708.2a");
            let a = face_down(t, "Infernal Caretaker", K::Morph);
            let b = face_down(t, "Monastery Loremaster", K::Morph);
            let x = face_down(t, "Infernal Caretaker", K::Morph);
            give(t, x, P1);
            // P1 casts one, too, which P0 controls then.
            t.lands(P1, "Wastes", 3);
            let c = t.hand(P1, "Infernal Caretaker");
            jump(t, P1);
            cast_card_as(t, P1, c, CastMethod::FaceDown(K::Morph), &[], 0);
            t.resolve();
            let c = t.g.current(c);
            give(t, c, P0);
            tap(t, b);
            // A face-down land isn't a creature.
            let yedora = t.battlefield(P0, "Yedora, Grave Gardener");
            let land = t.battlefield(P0, "Watchwolf");
            t.answer_yes(P0, true);
            dying(t, land, 1);
            assert!(t.obj_now(land).face_down && !t.obj_now(land).is_creature());
            vanish(t, yedora);
            table(t);
            arrives(t, n);
            let mut want = vec![];
            for c in [a, b, c] {
                want.extend([Ctr(c, "flying", 1), Gains(c, K::Flying)]);
            }
            does(t, &want);
        }),
        // "When this enchantment enters, put a rejection counter on each creature your opponents
        // control."
        ("Tolarian Contempt", |_, n| {
            cr!("122.1", "806.1");
            let t = &mut TestGame::new(3);
            let c = table(t);
            let x = t.battlefield(P2, "Watchwolf");
            arrives(t, n);
            let mut want = vec![Ctr(x, "rejection", 1)];
            want.extend(c.theirs.map(|x| Ctr(x, "rejection", 1)));
            does(t, &want);
        }),
        // "When this creature enters, put a shield counter on another target creature you
        // control."
        ("Singer of Swift Rivers", |t, n| {
            cr!("122.1c", "115.1d");
            let c = table(t);
            aim(t, c.mine[1]);
            arrives(t, n);
            tgt(t, &c.mine);
            does(t, &[Ctr(c.mine[1], "shield", 1)]);
            // An effect would destroy it: a shield counter is removed instead. So it is, one of
            // two, when damage would be dealt to it, and that damage is prevented.
            let s = Snap::of(t);
            t.g.destroy(c.mine[1], Some(c.theirs[0]));
            s.now(t, &[Ctr(c.mine[1], "shield", -1)]);
            put(t, c.mine[1], "shield", 2);
            ruling!(
                "Singer of Swift Rivers",
                "that damage is prevented and only one shield counter is removed."
            );
            let s = Snap::of(t);
            t.g.deal_damage(c.theirs[0], obj(c.mine[1]), 3, false);
            s.now(t, &[Ctr(c.mine[1], "shield", -1)]);
        }),
        // "When this creature enters, put an indestructible counter on another target creature you
        // control. Draw a card if that creature's power is 2 or less."
        ("Eagle of Deliverance", |t, n| {
            cr!("122.1b", "608.2h", "608.2c");
            let [a, b, c] = table(t).mine;
            put(t, c, "+1/+1", 1);
            let lent = on_loan(t, "Savannah Lions");
            for (x, draws) in [(a, false), (b, true), (c, true), (lent, true)] {
                aim(t, x);
                let e = arrives(t, n);
                tgt(t, &[a, b, c, lent]);
                let mut want = vec![Ctr(x, "indestructible", 1), Gains(x, K::Indestructible)];
                if draws {
                    want.push(Draws(P0, 1));
                }
                does(t, &want);
                vanish(t, e);
            }
        }),
        // "When this creature enters, put target creature card with mana value 4 or less from a
        // graveyard onto the battlefield under your control with a finality counter on it. That
        // creature gains menace, deathtouch, and haste. At the beginning of your next end step,
        // exile that creature."
        ("Coalstoke Gearhulk", |t, n| {
            cr!("122.1h", "611.2a", "603.7a", "603.7c", "202.3e");
            let [a, b, c, _, _] = bury(
                t,
                [
                    "Watchwolf",
                    "Memnite",
                    "Siege Rhino",
                    "Serra Angel",
                    "Sol Ring",
                ],
            );
            let [x, y] = ["Hill Giant", "Watchwolf"].map(|c| t.graveyard(P1, c));
            for (i, pick) in [x, a].into_iter().enumerate() {
                aim(t, pick);
                let g = arrives(t, n);
                let all = [a, b, c, y, x];
                tgt(t, &all[..5 - i]);
                let mut want = vec![To(pick, FIELD), Ctr(pick, "finality", 1)];
                if pick == x {
                    want.push(Under(x, P0));
                }
                does(t, &want);
                for k in [K::Menace, K::Deathtouch, K::Haste] {
                    assert!(kw(t, pick, k));
                }
                vanish(t, g);
                trigger_at(t, P1, Step::End, 0);
                next_main(t, P0);
                assert!(kw(t, pick, K::Haste));
                if i == 1 {
                    // It left and came back: not that creature any more.
                    moves(t, pick, HAND);
                    moves(t, pick, FIELD);
                }
                trigger_at(t, P0, Step::End, 1);
                if i == 0 {
                    does(t, &[To(pick, Zone::Exile)]);
                } else {
                    does(t, &[]);
                }
                trigger_at(t, P1, Step::End, 0);
                trigger_at(t, P0, Step::End, 0);
            }
            // It keeps the keywords as long as it's there.
            next_main(t, P1);
            aim(t, c);
            comes(t, n);
            t.resolve_all();
            trigger_at(t, P0, Step::End, 1);
            clear_stack(t);
            for p in [P1, P0, P1] {
                next_main(t, p);
            }
            assert!(kw(t, c, K::Menace) && kw(t, c, K::Haste));
        }),
    ]);
}

/// P1's Craw Wurm (6/4) and a tapped Memnite, and P2's Colossal Dreadmaw (6/6) and a Soldier
/// token; decoys.
fn each_opponents(t: &mut TestGame) -> [ObjectId; 4] {
    t.battlefield(P0, "Watchwolf");
    t.battlefield(P1, "Sol Ring");
    let [a, b] = ["Craw Wurm", "Memnite"].map(|c| t.battlefield(P1, c));
    let x = t.battlefield(P2, "Colossal Dreadmaw");
    let y = one_token(t, P2);
    tap(t, b);
    [a, b, x, y]
}

/// P0 will choose `pick` as the targets for each opponent in turn (P1's among `ones`, P2's among
/// `twos`), or none.
fn picks_each(t: &mut TestGame, pick: &[ObjectId], ones: &[ObjectId], twos: &[ObjectId]) {
    for of in [ones, twos] {
        let v: Vec<_> = pick.iter().copied().filter(|x| of.contains(x)).collect();
        aims(t, &v);
    }
}

/// Up to one of `ones` and up to one of `twos` could be chosen as targets, in turn.
#[track_caller]
fn each_offered(t: &TestGame, ones: &[ObjectId], twos: &[ObjectId]) {
    tgt_n(t, (0, 1), twos);
    tgt_n_back(t, 1, (0, 1), ones);
}
