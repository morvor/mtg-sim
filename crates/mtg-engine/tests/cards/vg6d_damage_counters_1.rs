//! Structure-coverage tests (item `verified-gap-6`), continued from `vg6d_exile_2`: triggered
//! abilities that deal damage or put +1/+1 counters, each alone keeping a round-trip card from
//! being verified.

use super::vg6d_common::*;

/// Everything on the stack resolves: exactly `by` more +1/+1 counters are on each creature of
/// `who`, and `more` changes besides.
#[track_caller]
fn grow(t: &mut TestGame, who: &[(ObjectId, u32)], more: &[&str]) -> Snap {
    let mut want: Vec<String> = more.iter().map(|x| x.to_string()).collect();
    for (id, by) in who {
        let l = format!("{}@{}", t.obj_now(*id).chars.name, whose(t, *id).0);
        let ((a, b), n) = (t.pt(*id), p1(t, *id));
        want.push(format!("{l} {}/{}", a + *by as i32, b + *by as i32));
        want.push(format!("{l} +1/+1={}", n + by));
    }
    let want: Vec<&str> = want.iter().map(|x| x.as_str()).collect();
    res(t, &want)
}

/// The cards `names` enter for P0 at the same time (Eerie Ultimatum returns them from P0's
/// graveyard; the lands that paid for it are gone by then), and exactly `n` abilities trigger.
#[track_caller]
fn at_once(t: &mut TestGame, names: &[&str], n: usize) -> Vec<ObjectId> {
    let had = t.g.battlefield.clone();
    let cs: Vec<ObjectId> = names.iter().map(|c| t.graveyard(P0, c)).collect();
    t.answer_choose(P0, &objs(&cs));
    cast_n(t, P0, "Eerie Ultimatum", &[], 0);
    for l in t.g.battlefield.clone() {
        if !had.contains(&l) {
            vanish(t, l);
        }
    }
    t.resolve();
    stacked(t, n, "they entered");
    let v: Vec<ObjectId> = cs.iter().map(|c| t.g.current(*c)).collect();
    assert!(v.iter().all(|c| t.on_battlefield(*c)), "{names:?} entered");
    v
}

/// Who has drawn each of the last `n` cards drawn this turn.
fn drew(t: &TestGame, n: usize) -> Vec<PlayerId> {
    let of = |e: &Event| match e {
        Event::Drew { player, .. } => Some(*player),
        _ => None,
    };
    let v: Vec<PlayerId> = t.g.turn_events.iter().filter_map(of).collect();
    v[v.len() - n..].to_vec()
}

/// Puts `k` more counters of the kind `kind` on `id` (setup), in response to what's on the stack.
fn add(t: &mut TestGame, id: ObjectId, kind: &str, k: u32) {
    t.g.add_counters(obj(id), kind, k, None);
    t.settle();
}

#[test]
fn entering_or_a_step_or_combat_deals_damage() {
    cr!("120.3a", "603.2");
    cases(&[
        // "When this land enters untapped, choose one — • This land deals 1 damage to each
        // opponent. • Surveil 1."
        ("Quark's Bar", |_, n| {
            cr!("700.2b", "701.25a", "608.2h");
            ruling!("Quark's Bar", "those other lands are not counted when determining if this land enters tapped or untapped");
            let t = &mut TestGame::new(3);
            t.lands(P0, "Forest", 1);
            t.lands(P1, "Forest", 2);
            {
                let f = &mut fork(t);
                let v = at_once(f, &[n, "Taiga", "Desert"], 0);
                assert!(tapped(f, v[0]) && !tapped(f, v[1]));
            }
            // It enters tapped; then with two other lands.
            let q = enters(t, P0, n, 0);
            assert!(tapped(t, q));
            enters(t, P0, "Forest", 0);
            vanish(t, q);
            // (The last time P1's, in P1's turn.)
            for (m, p) in [(0, P0), (1, P0), (1, P1)] {
                let f = &mut fork(t);
                jump(f, p);
                modes(f, &[m]);
                f.answer(P0, DecisionKind::Surveil, Answer::Entities(vec![]));
                let q = enters_from(f, p, n);
                stacked(f, 1, "it entered");
                assert!(!tapped(f, q));
                assert_eq!(last_modes(f), (vec![0, 1], 1, 1), "choose one");
                if m == 0 {
                    // It deals the damage though it has left the battlefield.
                    let g = &mut fork_answered(f);
                    vanish(g, q);
                    for f in [f, g] {
                        res(f, &["P1 life -1", "P2 life -1"]);
                        assert_eq!(dealt(f, q, pl(P1)), 1);
                    }
                } else {
                    res(f, &[]);
                    assert_eq!(surveils(f), [1]);
                    assert_eq!(lives(f), [20, 20, 20]);
                    assert!(only_p0_looks(f));
                }
            }
        }),
        // "I, II, III — Each player draws a card. This Saga deals 2 damage to each player."
        ("Year of Hell", |_, n| {
            cr!("715.2b", "715.4", "121.2c");
            let t = &mut TestGame::new(3);
            {
                // In P1's turn.
                let f = &mut fork(t);
                next_main(f, P1);
                enters_n(f, n, 1);
                f.resolve_all();
                assert_eq!(drew(f, 3), [P1, P2, P0], "in turn order");
            }
            let s = enters_n(t, n, 1);
            let all = [
                "Filler@L0 -> H0",
                "Filler@L1 -> H1",
                "Filler@L2 -> H2",
                "P0 life -2",
                "P1 life -2",
                "P2 life -2",
            ];
            res(t, &all);
            assert_eq!(drew(t, 3), [P0, P1, P2], "in turn order");
            assert_eq!([P0, P1, P2].map(|p| dealt(t, s, pl(p))), [2, 2, 2]);
            quiet(t, P1, Step::PrecombatMain);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            res(t, &all);
            quiet(t, P1, Step::PrecombatMain);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            res(t, &[&all[..], &["Year of Hell@0 -> G0"]].concat());
        }),
        // "When this creature enters, you may sacrifice another nonland permanent. When you do,
        // this creature deals 2 damage to any target."
        ("Dahar Master", |t, n| {
            cr!("603.12", "701.21a", "115.4", "608.2d");
            ruling!(
                "Dahar Master",
                "You don't choose a target for Dahar Master's ability at the time it triggers."
            );
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let k = token(t, P0);
            // (Lands: a token and one of P1's too.)
            copy_token(t, P0, "Forest");
            let l = t.battlefield(P1, "Island");
            give(t, l, P0);
            let d = came(t, n);
            assert_eq!(aimed(t), 0, "no target yet");
            {
                let f = &mut fork(t);
                res1_may(f, false, &[]);
                stacked(f, 0, "P0 didn't");
                // Only lands are left.
                let f = &mut fork(t);
                for x in [a.bear, a.ring, a.seal, a.jace, g, k] {
                    vanish(f, x);
                }
                res(f, &[]);
            }
            t.answer_choose(P0, &[obj(a.seal)]);
            t.answer_targets(P0, &[pl(P1)]);
            res1_may(t, true, &["Seal of Cleansing@0 -> G0"]);
            chose(
                t,
                P0,
                (1, 1),
                &objs(&[a.bear, a.ring, a.seal, a.jace, g, k]),
            );
            stacked(t, 1, "a permanent was sacrificed");
            offered(
                t,
                &[
                    objs(&[a.bear, a.jace, b.bear, b.jace, g, k, d]),
                    vec![pl(P0), pl(P1)],
                ]
                .concat(),
            );
            res(t, &["P1 life -2"]);
            assert_eq!(dealt(t, d, pl(P1)), 2);
        }),
        // "Whenever a land an opponent controls with the same name as the exiled card enters,
        // this creature deals 2 damage to that player."
        ("Invader Parasite", |_, n| {
            cr!("607.2a", "201.2a");
            let t = &mut TestGame::new(3);
            let v = t.battlefield(P1, "Forest");
            // (Another one that has exiled nothing, and a card something else has exiled.)
            t.battlefield(P1, n);
            t.exile(P1, "Island");
            aim(t, v);
            let p = enters(t, P0, n, 1);
            assert_eq!(t.zone(v), Zone::Exile);
            enters(t, P0, "Forest", 0);
            enters(t, P2, "Island", 0);
            enters(t, P2, "Taiga", 0);
            enters_from(t, P1, "Forest");
            stacked(t, 0, "P0 controls it");
            for (q, want) in [(P2, "P2 life -2"), (P1, "P1 life -2")] {
                jump(t, q);
                let l = t.hand(q, "Forest");
                t.g.move_object(l, Zone::Battlefield, MoveCause::Effect, None);
                stacked(t, 1, "a Forest entered");
                // "That player" controlled it as it entered.
                let f = &mut fork(t);
                give(f, t.g.current(l), P0);
                res(f, &[want]);
                res(t, &[want]);
                assert_eq!(dealt(t, p, pl(q)), 2);
            }
            // A token, and a card of P0's.
            copy_token(t, P1, "Forest");
            stacked(t, 1, "a token entered");
            enters_under(t, P0, P2, "Forest");
            stacked(t, 2, "a card of P0's entered");
            res(t, &["P1 life -2", "P2 life -2"]);
        }),
        // "Whenever another Klingon or Warrior you control enters, this creature deals 1 damage
        // to each opponent."
        ("Gagh Slinger", |_, n| {
            let t = &mut TestGame::new(3);
            let g = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            jump(t, P1);
            enters(t, P1, "Munitions Enthusiast", 0);
            for c in ["Chancellor Gorkon", "Goblin Piker", "Munitions Enthusiast"] {
                enters_n(t, c, 1);
                res(t, &["P1 life -1", "P2 life -1"]);
            }
            // Another one, which doesn't see itself.
            enters_n(t, n, 1);
            res(t, &["P1 life -1", "P2 life -1"]);
            assert_eq!(dealt(t, g, pl(P1)), 4);
        }),
        // "Whenever you cast a noncreature spell, Crystal deals X damage to each opponent, where
        // X is the number of colors that spell is."
        ("Crystal, Inhuman Princess", |_, n| {
            cr!("105.2", "601.2i", "608.2h");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            casts(t, P0, "Watchwolf", &[], 0);
            p1_casts(t, "Lightning Helix", &[pl(P1)], 0);
            enters(t, P0, "Honor of the Pure", 0);
            for (s, x) in [
                ("Sol Ring", 0),
                ("Honor of the Pure", 1),
                ("Lightning Helix", 2),
                ("Maelstrom Nexus", 5),
                // ("This card has no color.")
                ("Kozilek's Return", 0),
            ] {
                let f = &mut fork(t);
                if x == 2 {
                    jump(f, P1);
                }
                let at: &[Entity] = if x == 2 { &[pl(P0)] } else { &[] };
                let s = cast_n(f, P0, s, at, 1);
                let g = &mut fork(f);
                let want = [format!("P1 life -{x}"), format!("P2 life -{x}")];
                let want: Vec<&str> = want.iter().filter(|_| x > 0).map(|w| &w[..]).collect();
                res1(f, &want);
                assert_eq!(dealt(f, c, pl(P1)), x);
                // The spell has left the stack: what it was counts.
                moves_only(g, s, Zone::Graveyard(P0));
                res1(g, &want);
            }
            for s in ["Honor of the Pure", "Opt"] {
                casts(t, P0, s, &[], 1);
            }
            assert_eq!(dealt(t, c, pl(P2)), 2, "1 and 1");
        }),
        // "Whenever you cast a spell, this creature deals 2 damage to each opponent."
        ("Invasion of Karsus // Refraction Elemental", |_, n| {
            cr!("601.2i");
            let t = &mut TestGame::new(3);
            let r = back_face(t, P0, n);
            p1_casts(t, "Memnite", &[], 0);
            enters(t, P0, "Memnite", 0);
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("a land is played");
            stacked(t, 0, "a land is no spell");
            for s in ["Memnite", "Divination"] {
                cast_n(t, P0, s, &[], 1);
                res1(t, &["P1 life -2", "P2 life -2"]);
                stacked(t, 1, "the spell");
                t.resolve_all();
            }
            assert_eq!(dealt(t, r, pl(P2)), 4);
            jump(t, P1);
            cast_n(t, P0, "Opt", &[], 1);
            res1(t, &["P1 life -2", "P2 life -2"]);
        }),
        // "Seek out — Whenever you draw your second card each turn, Ro Laren deals 2 damage to
        // each opponent."
        ("Ro Laren, Double Agent", |_, n| {
            cr!("121.2", "603.2");
            ruling!("Ro Laren, Double Agent", "A permanent with a seek out ability doesn't need to have been under your control when the first card is drawn for its ability to trigger.");
            let t = &mut TestGame::new(3);
            draws_n(t, P0, 1, 0);
            let r = t.battlefield(P0, n);
            draws_n(t, P1, 3, 0);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
            res(t, &["P1 life -2", "P2 life -2"]);
            assert_eq!(dealt(t, r, pl(P1)), 2);
            draws_n(t, P0, 2, 0);
            next_main(t, P1);
            draws_n(t, P0, 1, 0);
            t.g.draw_cards(P0, 2);
            stacked(t, 1, "two at once");
            res(t, &["P1 life -2", "P2 life -2"]);
        }),
    ]);
}

#[test]
fn entering_puts_counters() {
    cr!("122.6", "603.6a");
    cases(&[
        // "When Culber and Stamets enter, choose one — • Put a +1/+1 counter on target creature.
        // • Add two mana of any one color."
        ("Culber and Stamets, Star-Crossed", |t, n| {
            cr!("700.2b", "605.5a");
            ruling!("Culber and Stamets, Star-Crossed", "Culber and Stamets's ability isn't a mana ability even if the last mode is chosen.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let c = came_mode(t, n, 0, &[obj(b.bear)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear, c]));
            grow(t, &[(b.bear, 1)], &[]);
            vanish(t, c);
            came_mode(t, n, 1, &[], &[0, 1]);
            pick_color(t, "red");
            res(t, &["P0 mana R=2"]);
            assert_eq!(options(t), ["w", "u", "b", "r", "g"]);
        }),
        // "When this creature enters, choose one — • Put a +1/+1 counter on target creature. It
        // gains vigilance until end of turn. • Draw a card if you control a permanent with a
        // counter on it."
        ("Federation Field Medic", |t, n| {
            cr!("700.2b", "611.2a", "608.2c");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            plus(t, b.bear, 1);
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let k = token(t, P0);
            // (A Jace Beleren has loyalty counters.)
            vanish(t, a.jace);
            let m = came_mode(t, n, 1, &[], &[0, 1]);
            for (x, kind) in [
                (a.ring, "charge"),
                (a.land, "charge"),
                (g, "-1/-1"),
                (k, "+1/+1"),
            ] {
                let f = &mut fork(t);
                add(f, x, kind, 1);
                res(f, &["Filler@L0 -> H0"]);
            }
            {
                let f = &mut fork(t);
                add(f, m, "+1/+1", 1);
                res_here(f, &["Filler@L0 -> H0"]);
            }
            res(t, &[]);
            vanish(t, m);
            jump(t, P1);
            let m = came_mode(t, n, 0, &[obj(a.bear)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear, g, k, m]));
            let s = grow(t, &[(a.bear, 1)], &["Grizzly Bears@0 +vigilance"]);
            s.fades(t, &["Grizzly Bears@0 +1/+1=1", "Grizzly Bears@0 3/3"]);
        }),
        // "When this land enters untapped, put a +1/+1 counter on target creature you control."
        ("Idyllic Grange", |t, n| {
            cr!("614.1c");
            ruling!("Idyllic Grange", "As these lands are entering the battlefield, they check for lands that are already on the battlefield.");
            ruling!("Idyllic Grange", "If another effect puts these lands onto the battlefield tapped, they enter tapped, even if you control enough lands");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            t.lands(P0, "Plains", 2);
            t.lands(P1, "Plains", 3);
            {
                let f = &mut fork(t);
                let v = at_once(f, &[n, "Plains", "Savannah"], 0);
                assert!(tapped(f, v[0]) && !tapped(f, v[1]));
            }
            let l = enters(t, P0, n, 0);
            assert!(tapped(t, l));
            vanish(t, l);
            enters(t, P0, "Plains", 0);
            {
                // "Search your library for a Plains, Island, Swamp, or Mountain card, put it
                // onto the battlefield tapped, then shuffle."
                let f = &mut fork(t);
                let l = f.library_top(P0, n);
                f.answer_choose(P0, &[obj(l)]);
                cast_n(f, P0, "Farseek", &[], 0);
                f.resolve();
                assert!(f.on_battlefield(l) && tapped(f, l));
                stacked(f, 0, "it entered tapped");
            }
            jump(t, P1);
            aim(t, g);
            let l = enters_n(t, n, 1);
            assert!(!tapped(t, l));
            offered(t, &objs(&[a.bear, g]));
            grow(t, &[(g, 1)], &[]);
            enters(t, P0, "Plains", 0);
        }),
        // "Whenever a creature you control enters, put a quest counter on this enchantment. Put
        // a +1/+1 counter on that creature. If this enchantment has five or more quest counters
        // on it, instead put two +1/+1 counters on that creature."
        ("Support Mission", |t, n| {
            cr!("608.2c", "608.2h", "614.15");
            ruling!(
                "Support Mission",
                "use the number of quest counters it had on it before it left the battlefield"
            );
            let s = t.battlefield(P0, n);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Sol Ring", 0);
            add(t, s, "quest", 3);
            add(t, s, "charge", 2);
            jump(t, P1);
            let m = enters_n(t, "Memnite", 1);
            {
                let f = &mut fork(t);
                add(f, s, "quest", 1);
                vanish(f, s);
                grow(f, &[(m, 1)], &[]);
                // It had five.
                let f = &mut fork(t);
                add(f, s, "quest", 2);
                vanish(f, s);
                grow(f, &[(m, 2)], &[]);
            }
            grow(t, &[(m, 1)], &["Support Mission@0 quest=4"]);
            for q in [5, 6] {
                let m = enters_n(t, "Hill Giant", 1);
                grow(t, &[(m, 2)], &[&format!("Support Mission@0 quest={q}")]);
                vanish(t, m);
            }
            let m = enters_n(t, "Hill Giant", 1);
            vanish(t, m);
            res(t, &["Support Mission@0 quest=7"]);
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature
        // or Vehicle you control."
        ("Roaring Earth", |t, n| {
            cr!("301.7");
            ruling!(
                "Roaring Earth",
                "A landfall ability triggers whenever a land you control enters for any reason."
            );
            ruling!(
                "Roaring Earth",
                "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land."
            );
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let v = t.battlefield(P0, "Debris Beetle");
            t.battlefield(P1, "Debris Beetle");
            t.battlefield(P0, n);
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            // "Enchanted permanent is a colorless Forest land."
            let f = &mut fork(t);
            casts(f, P0, "Song of the Dryads", &[obj(a.ring)], 0);
            assert!(f.obj_now(a.ring).is(CardType::Land));
            jump(t, P1);
            aim(t, a.bear);
            enters_n(t, "Forest", 1);
            offered(t, &objs(&[a.bear, v]));
            grow(t, &[(a.bear, 1)], &[]);
            jump(t, P0);
            aim(t, v);
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("a land is played");
            stacked(t, 1, "a land was played");
            res(t, &["Debris Beetle@0 +1/+1=1"]);
        }),
        // "Landfall — Whenever a land you control enters, put a +1/+1 counter on target
        // creature. If that land is a Desert, that creature gains vigilance, hexproof, and haste
        // until end of turn."
        ("Chani, Blade of Sietch Tabr", |t, n| {
            cr!("611.2a", "608.2c", "608.2h");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let c = t.battlefield(P0, n);
            enters(t, P1, "Desert", 0);
            enters(t, P0, "Sol Ring", 0);
            jump(t, P1);
            aim(t, b.bear);
            enters_n(t, "Forest", 1);
            offered(t, &objs(&[a.bear, b.bear, c]));
            grow(t, &[(b.bear, 1)], &[]);
            jump(t, P0);
            aim(t, a.bear);
            let kws = ["vigilance", "hexproof", "haste"].map(|k| format!("Grizzly Bears@0 +{k}"));
            let kws = kws.each_ref().map(|k| &k[..]);
            // A card of P1's, a token, and one that has left the battlefield since.
            for i in 0..3 {
                let f = &mut fork_answered(t);
                let l = match i {
                    0 => enters_from(f, P1, "Desert"),
                    1 => copy_token(f, P0, "Desert"),
                    _ => f.enter(P0, "Desert"),
                };
                stacked(f, 1, "a Desert entered");
                if i == 2 {
                    vanish(f, l);
                }
                grow(f, &[(a.bear, 1)], &kws);
            }
            enters_n(t, "Desert", 1);
            let s = grow(t, &[(a.bear, 1)], &kws);
            s.fades(t, &["Grizzly Bears@0 +1/+1=1", "Grizzly Bears@0 3/3"]);
        }),
        // "Whenever Picard enters or attacks, put two +1/+1 counters on another target creature
        // you control."
        ("Picard, Steadfast Captain", |t, n| {
            cr!("508.3a");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            aim(t, g);
            let p = enters_n(t, n, 1);
            offered(t, &objs(&[a.bear, g]));
            grow(t, &[(g, 2)], &[]);
            enters(t, P0, "Memnite", 0);
            let w = twin(t, p);
            stacked(t, 0, "one that looks like Picard entered");
            fresh(t);
            attack_n(t, &[a.bear, w], 0);
            end_combat(t);
            fresh(t);
            aim(t, a.bear);
            attack_n(t, &[p], 1);
            grow(t, &[(a.bear, 2)], &[]);
        }),
    ]);
}

#[test]
fn at_the_beginning_of_a_phase_or_step_counters() {
    cr!("122.6", "603.2b");
    cases(&[
        // "Parley — At the beginning of combat on your turn, each player reveals the top card of
        // their library, then draws a card. For each nonland card revealed this way, put a +1/+1
        // counter on Ambassador K'Ehleyr."
        ("Ambassador K'Ehleyr", |_, n| {
            cr!("101.4", "121.2c", "608.2c", "701.20a");
            ruling!("Ambassador K'Ehleyr", "Except in some very unusual cases, the card each player reveals is the one they'll draw.");
            let t = &mut TestGame::new(3);
            let k = t.battlefield(P0, n);
            jump(t, P1);
            quiet(t, P1, Step::BeginningOfCombat);
            next_main(t, P0);
            for (p, c) in [(P0, "Forest"), (P1, "Shock"), (P2, "Hill Giant")] {
                stack_library(t, p, &[c]);
            }
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            let drawn = ["Forest@L0 -> H0", "Shock@L1 -> H1", "Hill Giant@L2 -> H2"];
            {
                let f = &mut fork(t);
                vanish(f, k);
                res(f, &drawn);
            }
            grow(t, &[(k, 2)], &drawn);
            assert_eq!(revealed_by(t), [P0, P1, P2]);
            assert_eq!(drew(t, 3), [P0, P1, P2]);
            quiet(t, P0, Step::PostcombatMain);
        }),
        // "At the beginning of combat on your turn, put a +1/+1 counter on target creature you
        // control. It gains vigilance until end of turn."
        ("Additive Evolution", |t, n| {
            cr!("611.2a");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            t.battlefield(P0, n);
            jump(t, P1);
            quiet(t, P1, Step::BeginningOfCombat);
            aim(t, g);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            offered(t, &objs(&[a.bear, g]));
            let s = grow(t, &[(g, 1)], &["Hill Giant@0 +vigilance"]);
            s.fades(t, &["Hill Giant@0 +1/+1=1", "Hill Giant@0 4/4"]);
        }),
        // "At the beginning of combat on your turn, put X +1/+1 counters on target creature you
        // control, where X is one plus the amount of life you gained this turn."
        ("Sickbay", |t, n| {
            cr!("608.2h");
            ruling!(
                "Sickbay",
                "The value of X is calculated only once, as Sickbay's last ability resolves."
            );
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            t.battlefield(P0, n);
            jump(t, P1);
            quiet(t, P1, Step::BeginningOfCombat);
            next_main(t, P0);
            t.g.gain_life(P0, 2);
            t.g.lose_life(P0, 1);
            t.g.gain_life(P1, 5);
            aim(t, g);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            offered(t, &objs(&[a.bear, g]));
            t.g.gain_life(P0, 1);
            grow(t, &[(g, 1 + 2 + 1)], &[]);
            // Life gained in another turn doesn't count.
            fresh(t);
            aim(t, a.bear);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            grow(t, &[(a.bear, 1)], &[]);
        }),
        // "At the beginning of combat on your turn, you may move a +1/+1 counter from this
        // creature onto target creature."
        ("Steel Dromedary", |t, n| {
            cr!("122.5", "608.2d");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let s = t.battlefield(P0, n);
            plus(t, s, 2);
            add(t, s, "charge", 1);
            jump(t, P1);
            quiet(t, P1, Step::BeginningOfCombat);
            {
                // Onto itself: there's nothing P0 may do.
                let f = &mut fork(t);
                aim(f, s);
                trigger_at(f, P0, Step::BeginningOfCombat, 1);
                res(f, &[]);
            }
            aim(t, b.bear);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            offered(t, &objs(&[a.bear, b.bear, s]));
            {
                let f = &mut fork(t);
                res_may(f, false, &[]);
                // None to move.
                let f = &mut fork(t);
                f.g.remove_counters(obj(s), "+1/+1", 2);
                res(f, &[]);
            }
            res_may(
                t,
                true,
                &[
                    "Steel Dromedary@0 +1/+1=1",
                    "Steel Dromedary@0 3/3",
                    "Grizzly Bears@1 +1/+1=1",
                    "Grizzly Bears@1 3/3",
                ],
            );
        }),
        // "At the beginning of combat on your turn, you may pay {1} and exile a card from your
        // graveyard. When you do, put a +1/+1 counter on target creature."
        ("Sylvia Tilly, Joy of Discovery", |t, n| {
            cr!("603.12", "118.3");
            ruling!("Sylvia Tilly, Joy of Discovery", "You don't choose a target for Sylvia Tilly's last ability at the time it triggers.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            for x in [a.ring, a.land] {
                vanish(t, x);
            }
            let s = t.battlefield(P0, n);
            t.graveyard(P1, "Shock");
            jump(t, P1);
            quiet(t, P1, Step::BeginningOfCombat);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            assert_eq!(aimed(t), 0, "no target yet");
            // With no card in the graveyard, or no mana, there's nothing to do.
            for (mana, card) in [(1, false), (0, true)] {
                let f = &mut fork(t);
                f.lands(P0, "Wastes", mana);
                if card {
                    f.graveyard(P0, "Shock");
                }
                res(f, &[]);
                stacked(f, 0, "it can't be paid");
            }
            t.lands(P0, "Wastes", 2);
            let g = ["Shock", "Forest"].map(|c| t.graveyard(P0, c));
            {
                let f = &mut fork(t);
                res1_may(f, false, &[]);
                stacked(f, 0, "P0 didn't");
            }
            t.answer_choose(P0, &[obj(g[1])]);
            aim(t, b.bear);
            res1_may(t, true, &["Forest@G0 -> X", "Wastes@0 tapped"]);
            chose(t, P0, (1, 1), &objs(&g));
            stacked(t, 1, "P0 did");
            offered(t, &objs(&[a.bear, b.bear, s]));
            grow(t, &[(b.bear, 1)], &[]);
            only_asked_p0(t);
        }),
        // "At the beginning of your first main phase, put a +1/+1 counter on Jadzia Dax, then
        // add an amount of {G} equal to the number of counters on her."
        ("Jadzia Dax, Living Legacy", |t, n| {
            cr!("505.1", "608.2h", "605.5a");
            ruling!(
                "Jadzia Dax, Living Legacy",
                "Jadzia Dax's first ability isn't a mana ability."
            );
            ruling!("Jadzia Dax, Living Legacy", "use the number of counters she had before she left the battlefield to determine how much {G} to add");
            let j = t.battlefield(P0, n);
            plus(t, j, 1);
            add(t, j, "charge", 2);
            quiet(t, P0, Step::PostcombatMain);
            quiet(t, P1, Step::PrecombatMain);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            {
                let f = &mut fork(t);
                vanish(f, j);
                res(f, &["P0 mana G=3"]);
            }
            grow(t, &[(j, 1)], &["P0 mana G=4"]);
        }),
    ]);
}

#[test]
fn something_dies_or_is_activated_or_cast_or_drawn_counters() {
    cr!("122.6", "603.2");
    cases(&[
        // "Whenever another creature dies, put a +1/+1 counter on this creature. This ability
        // triggers only once each turn."
        ("Battle-Scarred Survivalist", |t, n| {
            cr!("700.4", "603.2c");
            let b = t.battlefield(P0, n);
            let x = t.battlefield(P0, n);
            let v = ["Memnite", "Hill Giant", "Grizzly Bears"].map(|c| t.battlefield(P1, c));
            let ring = t.battlefield(P0, "Sol Ring");
            goes(t, v[0], Zone::Exile, 0);
            goes(t, ring, Zone::Graveyard(P0), 0);
            {
                // Two at the same time.
                let f = &mut fork(t);
                vanish(f, x);
                f.g.destroy_all(vec![v[1], v[2]], None, false);
                stacked(f, 1, "only once");
            }
            // The other one sees it die; it doesn't see itself.
            die_n(t, x, 1);
            grow(t, &[(b, 1)], &[]);
            dying(t, v[1], 0);
            next_main(t, P1);
            die_n(t, v[2], 1);
            grow(t, &[(b, 1)], &[]);
            fresh(t);
            let k = token(t, P0);
            die_n(t, k, 1);
        }),
        // "Whenever you activate an exhaust ability, put a +1/+1 counter on this creature."
        ("Adrenaline Jockey", |t, n| {
            cr!("702.177a", "602.2b");
            ruling!("Adrenaline Jockey", "If an ability triggers whenever you activate an exhaust ability, that ability resolves before the exhaust ability resolves.");
            ruling!("Adrenaline Jockey", "Exhaust abilities can be activated any time you could normally activate an ability.");
            ruling!(
                "Adrenaline Jockey",
                "it becomes a new object so its exhaust ability can be activated again"
            );
            let j = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Greenbelt Guardian");
            let h = t.battlefield(P1, "Greenbelt Guardian");
            for p in [P0, P1] {
                t.lands(p, "Forest", 9);
            }
            act(t, P0, g, "target creature gains", &[obj(g)]).expect("its other ability");
            stacked(t, 1, "not an exhaust ability");
            t.resolve_all();
            jump(t, P1);
            act(t, P1, h, "put three", &[]).expect("P1's exhaust ability");
            stacked(t, 1, "P1's");
            t.resolve_all();
            // P0's, in P1's turn.
            act(t, P0, g, "put three", &[]).expect("the exhaust ability");
            stacked(t, 2, "P0 activated an exhaust ability");
            res1(
                t,
                &["Adrenaline Jockey@0 +1/+1=1", "Adrenaline Jockey@0 4/4"],
            );
            assert_eq!((p1(t, j), p1(t, g)), (1, 0), "it resolves first");
            grow(t, &[(g, 3)], &[]);
            // "Activate only once." But it leaves and comes back.
            act(t, P0, g, "put three", &[]).expect_err("once");
            moves_only(t, g, Zone::Exile);
            let g = put_in(t, g, 0);
            act(t, P0, g, "put three", &[]).expect("another object's");
            stacked(t, 2, "P0 activated an exhaust ability again");
            grow(t, &[(j, 1), (g, 3)], &[]);
        }),
        // "Whenever you cast a Lesson, Saga, or Shrine spell, put a +1/+1 counter on another
        // target creature you control."
        ("Guru Pathik", |t, n| {
            cr!("601.2i");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let m = t.battlefield(P0, "Memnite");
            t.battlefield(P0, n);
            casts(t, P0, "Divination", &[], 0);
            casts(t, P0, "Honor of the Pure", &[], 0);
            p1_casts(t, "Environmental Sciences", &[], 0);
            enters(t, P0, "Honden of Night's Reach", 0);
            for s in [
                "Environmental Sciences",
                "History of Benalia",
                "Honden of Cleansing Fire",
            ] {
                let f = &mut fork(t);
                aim(f, g);
                cast_n(f, P0, s, &[], 1);
                offered(f, &objs(&[a.bear, g, m]));
                res1(f, &["Hill Giant@0 +1/+1=1", "Hill Giant@0 4/4"]);
                stacked(f, 1, "the spell");
            }
            for _ in 0..2 {
                aim(t, m);
                casts(t, P0, "Environmental Sciences", &[], 1);
            }
            assert_eq!(t.pt(m), (3, 3), "each time");
        }),
        // "Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on each
        // of up to three target creatures."
        ("Beverly Crusher, Ship's Doctor", |t, n| {
            cr!("121.2", "601.2c");
            ruling!("Beverly Crusher, Ship's Doctor", "As long as you control it when you draw your second card in a turn, that ability will trigger.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            draws_n(t, P0, 1, 0);
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P1, "Hill Giant");
            draws_n(t, P1, 3, 0);
            t.answer_targets(P0, &objs(&[a.bear, b.bear, g]));
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card");
            offered_n(t, (0, 3), &objs(&[a.bear, b.bear, g, c]));
            {
                let f = &mut fork(t);
                vanish(f, a.bear);
                grow(f, &[(b.bear, 1), (g, 1)], &[]);
            }
            grow(t, &[(a.bear, 1), (b.bear, 1), (g, 1)], &[]);
            draws_n(t, P0, 2, 0);
            next_main(t, P1);
            draws_n(t, P0, 1, 0);
            t.answer_targets(P0, &[]);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second card of another turn");
            res(t, &[]);
        }),
    ]);
}

#[test]
fn attacking_or_combat_damage_puts_counters() {
    cr!("122.6", "508.1m");
    cases(&[
        // "Whenever you attack while creatures you control have total power 8 or greater, put a
        // +1/+1 counter on target creature."
        ("Hologram Janeway", |t, n| {
            cr!("508.3d");
            ruling!("Hologram Janeway", "it doesn't matter what the total power of creatures you control is when Hologram Janeway's ability resolves");
            let j = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let m = t.battlefield(P0, "Memnite");
            let v = t.battlefield(P1, "Craw Wurm");
            // Power 7 (an uncrewed Vehicle is no creature), then 8.
            t.battlefield(P0, "Debris Beetle");
            attack_n(t, &[g], 0);
            end_combat(t);
            fresh(t);
            let k = t.battlefield(P0, "Memnite");
            fresh(t);
            aim(t, v);
            attack_n(t, &[g, m], 1);
            offered(t, &objs(&[j, g, m, k, v]));
            {
                // More than 8.
                let f = &mut fork(t);
                f.resolve_all();
                end_combat(f);
                f.battlefield(P0, "Craw Wurm");
                fresh(f);
                attack_n(f, &[g], 1);
            }
            vanish(t, j);
            grow(t, &[(v, 1)], &[]);
            // P1 attacks.
            let mut t = TestGame::new(2);
            for _ in 0..2 {
                t.battlefield(P0, "Craw Wurm");
            }
            t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Craw Wurm");
            p1_attacks_quietly(&mut t, w);
        }),
        // "Whenever you attack while creatures you control have total power 8 or greater, put a
        // +1/+1 counter on this creature. Untap it."
        ("Tactical Officer", |t, n| {
            cr!("508.3d", "701.26b");
            ruling!("Tactical Officer", "it doesn't matter what the total power of creatures you control is when Tactical Officer's ability resolves");
            let o = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Craw Wurm");
            t.battlefield(P1, "Craw Wurm");
            let h = t.battlefield(P0, "Memnite");
            {
                // 2 + 6 = 8 without the Memnite; 7 with it but without the Officer's 2.
                let f = &mut fork(t);
                vanish(f, h);
                attack_n(f, &[g], 1);
                grow(f, &[(o, 1)], &[]);
                let f = &mut fork(t);
                vanish(f, g);
                f.battlefield(P0, "Hill Giant");
                f.battlefield(P0, "Memnite");
                fresh(f);
                attack_n(f, &[h], 0);
            }
            attack_n(t, &[o, g], 1);
            assert!(tapped(t, o));
            vanish(t, h);
            vanish(t, g);
            grow(t, &[(o, 1)], &["Tactical Officer@0 not tapped"]);
            let mut t = TestGame::new(2);
            for _ in 0..2 {
                t.battlefield(P0, "Craw Wurm");
            }
            t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Craw Wurm");
            p1_attacks_quietly(&mut t, w);
        }),
        // "Battlefront — Whenever you attack, put a +1/+1 counter on each of up to X target
        // creatures you control, where X is the number of opponents you attacked this turn."
        ("Martok, Hero of the Empire", |_, n| {
            cr!("508.6");
            ruling!("Martok, Hero of the Empire", "Battlefront abilities won't count an opponent if you attacked only planeswalkers that player controlled");
            ruling!("Martok, Hero of the Empire", "Opponents you attacked this turn that left the game later in the turn are still counted by battlefront abilities.");
            let t = &mut TestGame::new(4);
            let p3 = PlayerId(3);
            let m = t.battlefield(P0, n);
            let v = ["Hill Giant", "Grizzly Bears", "Memnite"].map(|c| t.battlefield(P0, c));
            let j = t.battlefield(P1, "Jace Beleren");
            t.battlefield(P1, "Hill Giant");
            p1_attacks_quietly(&mut fork(t), t.named_on_battlefield("Hill Giant")[1]);
            let mine = objs(&[m, v[0], v[1], v[2]]);
            {
                let f = &mut fork(t);
                attack_as(f, &[(v[0], obj(j))], 1);
                assert!(target_choices(f, P0)
                    .last()
                    .map_or(true, |_| bounds(f) == (0, 0)));
                res(f, &[]);
                let f = &mut fork(t);
                f.answer_targets(P0, &[]);
                attack_as(f, &[(v[0], pl(P1))], 1);
                res(f, &[]);
            }
            t.answer_targets(P0, &objs(&[v[0], v[1]]));
            attack_as(t, &[(v[0], pl(P1)), (v[1], pl(P1)), (v[2], pl(P2))], 1);
            offered_n(t, (0, 2), &mine);
            grow(t, &[(v[0], 1), (v[1], 1)], &[]);
            end_combat(t);
            // One of them loses the game, and P0 attacks another one in the same turn.
            life_is(t, P1, 0);
            t.settle();
            jump(t, P0);
            t.answer_targets(P0, &objs(&[v[0], v[1], v[2]]));
            attack_as(t, &[(m, pl(p3))], 1);
            offered_n(t, (0, 3), &mine);
            grow(t, &[(v[0], 1), (v[1], 1), (v[2], 1)], &[]);
        }),
        // "Whenever this creature attacks while saddled, double the number of +1/+1 counters on
        // target creature."
        ("Ornery Tumblewagg", |t, n| {
            cr!("702.171b", "701.10e");
            ruling!("Ornery Tumblewagg", "To double the number of +1/+1 counters on a permanent, put a number of +1/+1 counters on it equal to the number it already has.");
            ruling!("Ornery Tumblewagg", "will trigger only if that creature was saddled when it was declared as an attacker");
            ruling!(
                "Ornery Tumblewagg",
                "Creatures with saddle can attack or block as normal even if they"
            );
            let w = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let v = t.battlefield(P1, "Hill Giant");
            plus(t, v, 2);
            add(t, v, "charge", 1);
            let begin = |t: &mut TestGame| {
                // "At the beginning of combat on your turn, put a +1/+1 counter on target
                // creature."
                aim(t, v);
                trigger_at(t, P0, Step::BeginningOfCombat, 1);
                grow(t, &[(v, 1)], &[]);
            };
            begin(t);
            attack_as(t, &[(w, pl(P1))], 0);
            end_combat(t);
            fresh(t);
            saddle(t, w, &[b]);
            begin(t);
            {
                let f = &mut fork(t);
                attack_as(f, &[(g, pl(P1))], 0);
            }
            aim(t, v);
            attack_as(t, &[(w, pl(P1))], 1);
            offered(t, &objs(&[w, g, b, v]));
            assert_eq!(p1(t, v), 4);
            grow(t, &[(v, 4)], &[]);
            // Saddled only until the end of the turn.
            fresh(t);
            begin(t);
            attack_as(t, &[(w, pl(P1))], 0);
        }),
        // "Whenever this creature deals combat damage to a player, put a +1/+1 counter on it for
        // each land that player controls."
        ("Planet Killer", |_, n| {
            cr!("510.3a");
            let t = &mut TestGame::new(3);
            let k = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Hill Giant");
            let w = twin(t, k);
            let z = zoo(t, P2);
            t.lands(P2, "Taiga", 2);
            t.lands(P1, "Forest", 1);
            t.lands(P0, "Forest", 4);
            // A token land, and one of P1's.
            copy_token(t, P2, "Forest");
            let l = t.battlefield(P1, "Forest");
            give(t, l, P2);
            life_is(t, P2, 60);
            pings_n(t, k, pl(P2), 0);
            pings_n(t, g, pl(P2), 0);
            {
                let f = &mut fork(t);
                attack_as(f, &[(k, obj(z.jace)), (g, pl(P2)), (w, pl(P2))], 0);
                end_combat(f);
                assert!(!f.on_battlefield(z.jace), "combat damage to a planeswalker");
            }
            strikes(t, P2, &[k, g, w], 1);
            grow(t, &[(k, 5)], &[]);
            strikes_me(t, k, 1);
            grow(t, &[(k, 4)], &[]);
        }),
    ]);
}
