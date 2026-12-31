//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that destroy
//! permanents, first part, each alone keeping a round-trip card from being verified. Each case
//! counts what triggers for the event and its near misses, checks exactly which targets were
//! offered, and lists everything that changes in the game as the ability resolves
//! (`vg6d_common::res`).

use super::vg6d_common::*;

#[test]
fn a_creature_enters_choose_one_with_a_destruction_1() {
    cr!("603.6a", "700.2", "700.2b", "603.3c", "701.8a");
    cases(&[
        // "When this creature enters, choose one — • Cure Wounds — You gain 2 life. • Dispel
        // Magic — Destroy target enchantment. • Gentle Repose — Exile target card from a
        // graveyard."
        ("Dawnbringer Cleric", |t, n| {
            // No enchantment and no card in a graveyard: only the first mode can be chosen.
            came_mode(t, n, 0, &[], &[0]);
            res(t, &["P0 life +2"]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 1, &[obj(b.seal)], &[0, 1]);
            offered(t, &objs(&[a.seal, b.seal]));
            may_regenerate(t, b.seal);
            res(t, &["Seal of Cleansing@1 -> G1"]);
            let mine = t.graveyard(P0, "Shock");
            let theirs = t.g.current(b.seal);
            came_mode(t, n, 2, &[obj(theirs)], &[0, 1, 2]);
            offered(t, &objs(&[mine, theirs]));
            res(t, &["Seal of Cleansing@G1 -> X"]);
        }),
        // "When this creature enters, choose one — • Destroy target artifact or enchantment. •
        // Draw a card."
        ("Coliseum Behemoth", |t, n| {
            came_mode(t, n, 1, &[], &[1]);
            res(t, &["Filler@L0 -> H0"]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 0, &[obj(b.ring)], &[0, 1]);
            offered(t, &objs(&[a.ring, a.seal, b.ring, b.seal]));
            may_regenerate(t, b.ring);
            res(t, &["Sol Ring@1 -> G1"]);
        }),
        // "When this creature enters, choose one — • Destroy target artifact. • Destroy target
        // enchantment. • Exile target card from a graveyard. • You gain 4 life."
        ("Cleanup Crew", |t, n| {
            came_mode(t, n, 3, &[], &[3]);
            res(t, &["P0 life +4"]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 0, &[obj(b.ring)], &[0, 1, 3]);
            offered(t, &objs(&[a.ring, b.ring]));
            may_regenerate(t, b.ring);
            res(t, &["Sol Ring@1 -> G1"]);
            came_mode(t, n, 1, &[obj(b.seal)], &[0, 1, 2, 3]);
            offered(t, &objs(&[a.seal, b.seal]));
            may_regenerate(t, b.seal);
            res(t, &["Seal of Cleansing@1 -> G1"]);
            let mine = t.graveyard(P0, "Shock");
            let theirs = [b.ring, b.seal].map(|x| t.g.current(x));
            came_mode(t, n, 2, &[obj(theirs[0])], &[0, 1, 2, 3]);
            offered(t, &objs(&[mine, theirs[0], theirs[1]]));
            res(t, &["Sol Ring@G1 -> X"]);
        }),
        // "When this creature enters, choose one — • Destroy target artifact. • This creature
        // gains haste until end of turn."
        ("Irreverent Revelers", |t, n| {
            my_main2(t);
            came_mode(t, n, 1, &[], &[1]);
            let s = res(t, &["Irreverent Revelers@0 +haste"]);
            s.fades(t, &[]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 0, &[obj(b.ring)], &[0, 1]);
            offered(t, &objs(&[a.ring, b.ring]));
            may_regenerate(t, b.ring);
            res(t, &["Sol Ring@1 -> G1"]);
        }),
        // "When this creature enters, choose one — • Destroy target creature that was dealt
        // damage this turn. • Exile up to two target cards from a single graveyard."
        ("Qutrub Forayer", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            hits(t, a.ring, obj(b.jace), 1);
            came_mode(t, n, 1, &[], &[1]);
            res(t, &[]);
            hits(t, a.ring, obj(g), 1);
            hits(t, a.ring, obj(a.bear), 1);
            came_mode(t, n, 0, &[obj(g)], &[0, 1]);
            offered(t, &objs(&[g, a.bear]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            // Damage of an earlier turn.
            fresh(t);
            let mine = [t.graveyard(P0, "Shock"), t.graveyard(P0, "Forest")];
            let x = t.graveyard(P1, "Island");
            let theirs = [t.g.current(g), t.graveyard(P1, "Shock")];
            t.answer_targets(P0, &objs(&theirs));
            came_mode(t, n, 1, &[], &[1]);
            offered_n(
                t,
                (0, 2),
                &objs(&[mine[0], mine[1], theirs[0], theirs[1], x]),
            );
            res(t, &["Hill Giant@G1 -> X", "Shock@G1 -> X"]);
            // Not from two graveyards.
            t.answer_targets(P0, &objs(&[mine[0], x]));
            came_mode(t, n, 1, &[], &[1]);
            let s = snap(t);
            t.resolve_all();
            let from: Vec<bool> = [mine[0], x].map(|c| t.zone(c) == Zone::Exile).to_vec();
            assert_ne!(from, [true, true], "{:?}", s.changes(t));
        }),
        // "When this creature enters, choose one — • Destroy target noncreature, nonland
        // permanent. • You gain 4 life."
        ("Archive Arbiter", |t, n| {
            t.battlefield(P1, "Ornithopter");
            t.battlefield(P1, "Forest");
            came_mode(t, n, 1, &[], &[1]);
            res(t, &["P0 life +4"]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 0, &[obj(b.jace)], &[0, 1]);
            offered(t, &objs(&[a.ring, a.seal, a.jace, b.ring, b.seal, b.jace]));
            may_regenerate(t, b.jace);
            res(t, &["Jace Beleren@1 -> G1"]);
        }),
    ]);
}

#[test]
fn a_creature_enters_choose_one_with_a_destruction_2() {
    cr!("603.6a", "700.2", "700.2b", "603.3c", "701.8a");
    cases(&[
        // "This creature enters with X +1/+1 counters on it. When this creature enters, choose
        // up to X — • Discard a card, then draw a card. • Target opponent loses 2 life. •
        // Destroy target token. • Each player sacrifices a creature of their choice."
        ("The Ruinous Wrecking Crew", |_, n| {
            cr!("701.21a", "101.4", "107.3m");
            // X is 0 (not cast): no mode.
            let t = &mut TestGame::new(3);
            t.enter(P0, n);
            t.settle();
            t.resolve_all();
            assert_eq!(last_modes(t).2, 0, "up to X");
            assert_eq!((lives(t), t.hand_size(P0)), (vec![20; 3], 0));
            // X is 2, with everything to choose from.
            for (picked, want) in [
                (
                    vec![0, 1],
                    vec!["Shock@H0 -> G0", "Filler@L0 -> H0", "P2 life -2"],
                ),
                (vec![1, 2], vec!["P2 life -2", "Soldier Token@1 -> gone"]),
                (
                    vec![3],
                    vec![
                        "Grizzly Bears@0 -> G0",
                        "Hill Giant@1 -> G1",
                        "Memnite@2 -> G2",
                    ],
                ),
                (vec![], vec![]),
            ] {
                let t = &mut TestGame::new(3);
                let (tok, own) = (token(t, P1), token(t, P0));
                t.battlefield(P0, "Sol Ring");
                t.battlefield(P1, "Sol Ring");
                let (m0, o1) = (
                    t.battlefield(P0, "Grizzly Bears"),
                    t.battlefield(P1, "Hill Giant"),
                );
                t.battlefield(P2, "Memnite");
                let cards = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
                t.hand(P1, "Shock");
                let c = pay(t, P0, n);
                t.lands(P0, "Wastes", 2);
                t.cast(P0, c).x(2).go();
                modes(t, &picked);
                if picked.contains(&1) {
                    t.answer_targets(P0, &[pl(P2)]);
                }
                if picked.contains(&2) {
                    t.answer_targets(P0, &[obj(tok)]);
                }
                t.resolve();
                stacked(t, usize::from(!picked.is_empty()), "it entered");
                assert_eq!(last_modes(t), (vec![0, 1, 2, 3], 0, 2), "up to X");
                p0_picks_modes(t);
                assert_eq!(p1(t, c), 2);
                if picked.contains(&1) {
                    let last = usize::from(picked.contains(&2));
                    nth_offer(t, last, (1, 1), &[pl(P1), pl(P2)]);
                }
                if picked.contains(&2) {
                    offered_as_they_are(t, (1, 1), &objs(&[tok, own]));
                    may_regenerate(t, tok);
                }
                if picked.contains(&0) {
                    t.answer_choose(P0, &[obj(cards[0])]);
                }
                if picked == [3] {
                    t.answer_choose(P0, &[obj(m0)]);
                    t.answer_choose(P1, &[obj(o1)]);
                }
                let c = t.g.current(c);
                res(t, &want);
                if picked.contains(&0) {
                    chose(t, P0, (1, 1), &objs(&cards));
                }
                if picked == [3] {
                    let of = entity_choices(t, P0).pop().expect("P0 chooses");
                    assert!(exactly(&of, &objs(&[m0, own, c])));
                    let of = entity_choices(t, P1).pop().expect("P1 chooses");
                    assert!(exactly(&of, &objs(&[o1, tok])));
                }
                // Other creatures enter (Memnite is historic too), one cast with an X of its own.
                let asked = modes_asked(t);
                enters(t, P0, "Watchwolf", 0);
                enters(t, P0, "Memnite", 0);
                let e = t.hand(P0, "Endless One");
                t.lands(P0, "Wastes", 2);
                t.cast(P0, e).x(2).go();
                t.resolve();
                stacked(t, 0, "another creature entered");
                assert_eq!(modes_asked(t), asked, "no modes to choose");
            }
            // Discarding comes first: with no card in hand the one drawn is kept.
            let t = &mut TestGame::new(2);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 1);
            t.cast(P0, c).x(1).go();
            modes(t, &[0]);
            t.resolve();
            res(t, &["Filler@L0 -> H0"]);
        }),
        // "When this creature enters, choose one — • Disintegration Ray — Destroy target
        // enchantment an opponent controls. You lose life equal to its mana value. • Death Ray
        // — Creatures you control gain deathtouch until end of turn."
        ("Ghastly Death Tyrant", |t, n| {
            cr!("611.2c", "202.3");
            let (_a, b) = (zoo(t, P0), zoo(t, P1));
            let doom = t.battlefield(P1, "Seal of Doom");
            let bident = t.battlefield(P1, "Bident of Thassa");
            came_mode(t, n, 0, &[obj(doom)], &[0, 1]);
            offered(t, &objs(&[b.seal, doom, bident]));
            may_regenerate(t, doom);
            res(t, &["Seal of Doom@1 -> G1", "P0 life -3"]);
            // Indestructible: P0 loses the life all the same.
            let god = t.battlefield(P1, "Heliod, God of the Sun");
            came_mode(t, n, 0, &[obj(god)], &[0, 1]);
            res(t, &["P0 life -4"]);
            // Its target gone, none of it happens (CR 608.2b).
            cr!("608.2b", "702.12b");
            came_mode(t, n, 0, &[obj(b.seal)], &[0, 1]);
            vanish(t, b.seal);
            res(t, &[]);
            for x in [bident, god] {
                vanish(t, x);
            }
            // Only the second mode: P0 controls a token and P1's Mystic, and P1 P0's Vanguard.
            token(t, P0);
            let v = [(P1, "Elvish Mystic", P0), (P0, "Elite Vanguard", P1)];
            for (owner, name, p) in v {
                let c = t.battlefield(owner, name);
                give(t, c, p);
            }
            my_main2(t);
            came_mode(t, n, 1, &[], &[1]);
            let s = res(
                t,
                &[
                    "4x Ghastly Death Tyrant@0 +deathtouch",
                    "Grizzly Bears@0 +deathtouch",
                    "Soldier Token@0 +deathtouch",
                    "Elvish Mystic@0 +deathtouch",
                ],
            );
            let late = t.enter(P0, "Hill Giant");
            t.g.recompute();
            assert!(!kw(t, late, K::Deathtouch), "it entered later");
            s.fades(t, &[]);
        }),
        // "When this creature enters, choose one — • Executioner Round — Destroy target
        // creature. • Hyperfrag Round — Creatures target player controls get -2/-2 until end of
        // turn."
        ("Primaris Eliminator", |t, n| {
            cr!("611.2c", "704.5f");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            let c = came_mode(t, n, 0, &[obj(b.bear)], &[0, 1]);
            offered(t, &objs(&[a.bear, b.bear, g, c]));
            may_regenerate(t, b.bear);
            res(t, &["Grizzly Bears@1 -> G1"]);
            t.battlefield(P1, "Ornithopter");
            let factory = t.battlefield(P1, "Mishra's Factory");
            // (P1 controls a token and P0's Phantom Monster too.)
            token(t, P1);
            let m = t.battlefield(P0, "Phantom Monster");
            give(t, m, P1);
            my_main2(t);
            came_mode(t, n, 1, &[pl(P1)], &[0, 1]);
            offered(t, &[pl(P0), pl(P1)]);
            let s = res(
                t,
                &[
                    "Hill Giant@1 1/1",
                    "Phantom Monster@1 1/1",
                    "Ornithopter@1 -> G1",
                    "Soldier Token@1 -> gone",
                ],
            );
            let late = t.enter(P1, "Hill Giant");
            t.g.recompute();
            assert_eq!(t.pt(late), (3, 3), "it entered later");
            wakes_unchanged(t, factory);
            my_main2(t);
            s.fades(t, &[]);
            came_mode(t, n, 1, &[pl(P0)], &[0, 1]);
            res(
                t,
                &["3x Primaris Eliminator@0 -> G0", "Grizzly Bears@0 -> G0"],
            );
        }),
        // "Flash. When this creature enters, choose one — • Target creature an opponent controls
        // gets -1/-1 until end of turn. • Destroy target creature an opponent controls that was
        // dealt damage this turn."
        ("Downwind Ambusher", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            hits(t, a.ring, obj(a.bear), 1);
            hits(t, a.ring, obj(b.jace), 1);
            came_mode(t, n, 0, &[obj(g)], &[0]);
            offered(t, &objs(&[b.bear, g]));
            res(t, &["Hill Giant@1 2/2"]);
            came_mode(t, n, 0, &[obj(b.bear)], &[0]);
            offered(t, &objs(&[b.bear, g]));
            let s = res(t, &["Grizzly Bears@1 1/1"]);
            let w = t.battlefield(P1, "Craw Wurm");
            hits(t, a.ring, obj(g), 1);
            hits(t, a.ring, obj(w), 1);
            my_main2(t);
            came_mode(t, n, 1, &[obj(g)], &[0, 1]);
            offered(t, &objs(&[g, w]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            s.fades(t, &[]);
            // Damage of an earlier turn.
            hits(t, a.ring, obj(b.bear), 1);
            fresh(t);
            came_mode(t, n, 0, &[obj(b.bear)], &[0]);
        }),
        // "Flash. When this creature enters, choose one — • You gain 3 life and surveil 3. •
        // Destroy target enchantment. • Counter target creature spell."
        ("Fangkeeper's Familiar", |t, n| {
            cr!("701.25a", "701.6a");
            came_mode(t, n, 0, &[], &[0]);
            let keep = [top(t, P0), t.library_top(P0, "Forest")];
            let shock = t.library_top(P0, "Shock");
            let split = Answer::Split(keep.to_vec(), vec![shock]);
            t.answer(P0, DecisionKind::Surveil, split);
            res(t, &["P0 life +3", "Shock@L0 -> G0"]);
            assert_eq!(surveils(t), [3]);
            assert!(only_p0_looks(t));
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 1, &[obj(b.seal)], &[0, 1]);
            offered(t, &objs(&[a.seal, b.seal]));
            may_regenerate(t, b.seal);
            res(t, &["Seal of Cleansing@1 -> G1"]);
            // Spells: a creature spell of each player's, and an instant.
            jump(t, P1);
            let theirs = cast_n(t, P1, "Watchwolf", &[], 0);
            let mine = pay(t, P0, "Ambush Viper");
            let mine = t.cast(P0, mine).go();
            cast_n(t, P1, "Shock", &[pl(P0)], 0);
            came_mode(t, n, 2, &[obj(theirs)], &[0, 1, 2]);
            offered(t, &objs(&[theirs, mine]));
            res1(t, &["Watchwolf@S -> G1"]);
        }),
        // "When this creature enters, choose one — • This creature gains haste until end of
        // turn. • Destroy target artifact or enchantment."
        ("Ravenous Sailback", |t, n| {
            my_main2(t);
            came_mode(t, n, 0, &[], &[0]);
            let s = res(t, &["Ravenous Sailback@0 +haste"]);
            s.fades(t, &[]);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            came_mode(t, n, 1, &[obj(b.seal)], &[0, 1]);
            offered(t, &objs(&[a.ring, a.seal, b.ring, b.seal]));
            may_regenerate(t, b.seal);
            res(t, &["Seal of Cleansing@1 -> G1"]);
        }),
    ]);
}

#[test]
fn a_step_begins_or_a_chapter_and_something_is_destroyed() {
    cr!("503.1a", "701.8a");
    cases(&[
        // "At the beginning of the upkeep of enchanted creature's controller, that player
        // reveals the top card of their library. If that card is a land card, destroy that
        // creature. Otherwise, it gets +3/+3 until end of turn."
        ("Paroxysm", |t, n| {
            cr!("701.20a", "701.20b");
            ruling!("Paroxysm", "The ability is not optional.");
            let (mine, g) = (
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P0, "Hill Giant"),
            );
            // P1 controls P0's Giant.
            give(t, g, P1);
            let e = t.battlefield(P0, n);
            attach(t, e, g);
            t.library_top(P0, "Forest");
            let seen = t.library_top(P1, "Craw Wurm");
            trigger_at(t, P1, Step::Upkeep, 1);
            let s = res(t, &["Hill Giant@1 6/6"]);
            assert_eq!(revealed_by(t), [P1]);
            assert!(was_revealed(t, seen));
            assert_eq!(top(t, P1), seen, "it stays on top");
            t.advance_to(P1, Step::End);
            assert_eq!(t.pt(g), (6, 6));
            // The upkeep of the Aura's controller, who owns the creature.
            quiet(t, P0, Step::Upkeep);
            s.diff(t, &["Craw Wurm@L1 -> H1"]);
            // A land card.
            t.library_top(P1, "Island");
            trigger_at(t, P1, Step::Upkeep, 1);
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G0", "Paroxysm@0 -> G0"]);
            // On a creature of its controller's.
            let e = t.battlefield(P0, n);
            attach(t, e, mine);
            t.library_top(P0, "Memnite");
            trigger_at(t, P0, Step::Upkeep, 1);
            res(t, &["Hill Giant@0 6/6"]).fades(t, &[]);
            quiet(t, P1, Step::Upkeep);
            // On a third player's, who reveals a land card that's a creature card too.
            let t = &mut TestGame::new(3);
            let g = t.battlefield(P2, "Hill Giant");
            let e = t.battlefield(P0, n);
            attach(t, e, g);
            t.library_top(P2, "Dryad Arbor");
            trigger_at(t, P2, Step::Upkeep, 1);
            res(t, &["Hill Giant@2 -> G2", "Paroxysm@0 -> G0"]);
            assert_eq!(revealed_by(t), [P2]);
        }),
        // "At the beginning of your end step, you may pay {1}. When you do, destroy target
        // creature with toughness X or less, where X is the number of Shrines you control."
        ("Go-Shintai of Hidden Cruelty", |t, n| {
            cr!("603.12", "608.2b");
            let c = t.battlefield(P0, n);
            let sanctum = t.battlefield(P0, "Sanctum of Calm Waters");
            let fangs = t.battlefield(P0, "Sanctum of Stone Fangs");
            t.battlefield(P1, "Sanctum of Shattered Heights");
            let theirs = zoo(t, P1);
            let small = t.battlefield(P1, "Memnite");
            let g = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Kraken Hatchling");
            // (Not a creature: a 3/3 Vehicle.)
            t.battlefield(P1, "Smuggler's Copter");
            let mine = t.battlefield(P0, "Phantom Monster");
            t.lands(P0, "Wastes", 2);
            trigger_at(t, P0, Step::End, 1);
            // Not paid.
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            assert_eq!(untapped(&f, P0, "Wastes"), 2);
            assert_eq!(aimed(&f), 0, "no ability triggered");
            quiet(&mut f, P1, Step::End);
            // Paid with no Shrine left: X is 0, and no creature has toughness 0 or less.
            let mut f = fork(t);
            for x in [c, sanctum, fangs] {
                vanish(&mut f, x);
            }
            res_may(&mut f, true, &["Wastes@0 tapped"]);
            assert_eq!(aimed(&f), 0, "no legal target");
            // Paid: three Shrines (an opponent's doesn't count).
            assert_eq!(aimed(t), 0, "the target is chosen later");
            aim(t, g);
            t.answer_yes(P0, true);
            t.resolve();
            stacked(t, 1, "P0 paid");
            assert_eq!((yn(t), untapped(t, P0, "Wastes")), (1, 1), "for {{1}}");
            offered(t, &objs(&[c, theirs.bear, g, mine, small]));
            may_regenerate(t, g);
            let mut f = fork(t);
            res_here(t, &["Hill Giant@1 -> G1"]);
            // With only two Shrines left the target is illegal.
            let mut f2 = fork(&f);
            vanish(&mut f, sanctum);
            res(&mut f, &[]);
            give(&mut f2, c, P1);
            res(&mut f2, &[]);
        }),
        // "Will of the council — At the beginning of your upkeep, starting with you, each player
        // votes for carnage or homage. If carnage gets more votes, sacrifice this artifact and
        // destroy all nonland permanents. If homage gets more votes or the vote is tied, draw a
        // card."
        ("Coercive Portal", |_, n| {
            cr!("701.38a", "701.21a", "702.12b");
            ruling!(
                "Coercive Portal",
                "No player votes until the spell or ability resolves."
            );
            ruling!(
                "Coercive Portal",
                "You must vote for one of the available options. You can't abstain."
            );
            for (votes, blown) in [
                (vec![0, 1, 0], true),
                (vec![1, 0, 0], true),
                (vec![0, 1, 1], false),
                (vec![1, 1, 1], false),
                (vec![0, 1], false),
                (vec![1, 0], false),
                (vec![0, 0], true),
            ] {
                let k = votes.len();
                let t = &mut TestGame::new(k);
                let last = PlayerId(k as u8 - 1);
                t.battlefield(P0, n);
                quiet(t, last, Step::Upkeep);
                // Artifacts P0 controls are indestructible: the Portal is sacrificed.
                t.battlefield(P0, "Darksteel Forge");
                zoo(t, P0);
                let z = zoo(t, P1);
                for (i, v) in votes.iter().enumerate() {
                    vote(t, PlayerId(i as u8), *v);
                }
                trigger_at(t, P0, Step::Upkeep, 1);
                assert!(voters(t).is_empty(), "before it resolves");
                {
                    // P1's card, which P0 controls.
                    let f = &mut fork_answered(t);
                    let portal = f.named_on_battlefield(n)[0];
                    f.g.obj_mut(portal).owner = P1;
                    f.resolve_all();
                    assert_eq!(voters(f), [P0, P1, P2][..k], "in turn order from P0");
                }
                if blown {
                    may_regenerate(t, z.bear);
                    let want = [
                        "Coercive Portal@0 -> G0",
                        "Grizzly Bears@0 -> G0",
                        "Seal of Cleansing@0 -> G0",
                        "Jace Beleren@0 -> G0",
                        "Grizzly Bears@1 -> G1",
                        "Seal of Cleansing@1 -> G1",
                        "Jace Beleren@1 -> G1",
                        "Sol Ring@1 -> G1",
                    ];
                    tokens_alike(t, &want);
                    res(t, &want);
                } else {
                    res(t, &["Filler@L0 -> H0"]);
                }
                assert_eq!(voters(t), [P0, P1, P2][..k], "in turn order from P0");
                assert_eq!(last_options(t).len(), 2, "carnage or homage");
            }
        }),
        // "III — Gigaflare — Destroy target permanent. Exile Bahamut, then return it to the
        // battlefield (front face up)."
        (
            "Dion, Bahamut's Dominant // Bahamut, Warden of Light",
            |t, n| {
                cr!("715.2b", "715.4", "712.11", "608.2b", "110.2a");
                ruling!("Dion, Bahamut's Dominant", "If the target permanent is an illegal target when Bahamut's third chapter ability tries to resolve, it won't resolve and none of its effects will happen.");
                let theirs = zoo(t, P1);
                let c = back_face(t, P0, n);
                assert_eq!(t.obj(c).chars.name, "Bahamut, Warden of Light");
                lore(t, c, 2);
                t.advance_to(P1, Step::Upkeep);
                tap(t, theirs.ring);
                aim(t, theirs.land);
                t.advance_to(P0, Step::PrecombatMain);
                stacked(t, 1, "chapter III");
                assert_eq!(t.counters(c, "lore"), 3);
                offered(
                    t,
                    &objs(&[
                        c,
                        theirs.bear,
                        theirs.ring,
                        theirs.seal,
                        theirs.land,
                        theirs.jace,
                    ]),
                );
                may_regenerate(t, theirs.land);
                let mut f = fork(t);
                // P1 owns it, and it's P1's turn: "return it" is P0's to do, under P0's control.
                {
                    let mut f = fork(t);
                    f.g.obj_mut(c).owner = P1;
                    jump(&mut f, P1);
                    f.resolve();
                    let d = f.g.current(c);
                    assert_eq!((f.zone(d), whose(&f, d)), (Zone::Battlefield, P0));
                    assert_eq!(f.obj(d).owner, P1);
                }
                res1(t, &["Forest@1 -> G1", "Bahamut, Warden of Light@0 -> B0"]);
                let d = t.g.current(c);
                assert_eq!(
                    t.obj(d).chars.name,
                    "Dion, Bahamut's Dominant",
                    "front face up"
                );
                assert_eq!((t.pt(d), t.counters(d, "lore")), ((3, 3), 0));
                assert!(t.g.exile.is_empty() && plain(t, d) && whose(t, d) == P0);
                // Dion's own ability: it entered.
                stacked(t, 1, "Dion entered");
                // The target is gone: Bahamut is sacrificed.
                vanish(&mut f, theirs.land);
                res(&mut f, &["Bahamut, Warden of Light@0 -> G0"]);
            },
        ),
    ]);
}

#[test]
fn the_enchanted_creature_is_targeted_or_turned_up_or_the_card_is_cast_or_cycled() {
    cr!("701.8a");
    cases(&[
        // "Enchanted creature gets +3/+3. When enchanted creature becomes the target of a spell
        // or ability, destroy that creature. It can't be regenerated."
        ("Spinal Graft", |t, n| {
            cr!("603.2c", "701.19c", "115.1");
            for by in 0..4 {
                let t = &mut TestGame::new(2);
                let (g, other) = (
                    t.battlefield(P1, "Hill Giant"),
                    t.battlefield(P1, "Runeclaw Bear"),
                );
                shield(t, g);
                // The spell that becomes the Aura targets it before the Aura is there.
                cast_n(t, P0, n, &[obj(g)], 0);
                res(
                    t,
                    &["Spinal Graft@S -> B0 on Hill Giant@1", "Hill Giant@1 6/6"],
                );
                let e = t.named_on_battlefield(n)[0];
                match by {
                    0 => {
                        casts(t, P1, "Shock", &[obj(other)], 0);
                        casts(t, P0, "Divination", &[], 0);
                        cast_n(t, P1, "Giant Growth", &[obj(g)], 1);
                    }
                    1 => {
                        cast_n(t, P0, "Shock", &[obj(g)], 1);
                    }
                    2 => {
                        let tim = t.battlefield(P1, "Prodigal Sorcerer");
                        act(t, P1, tim, "1 damage", &[obj(g)]).expect("it's activated");
                        stacked(t, 2, "an ability targets it");
                    }
                    _ => {
                        casts(t, P1, "Disenchant", &[obj(e)], 0);
                        assert!(t.on_battlefield(g), "the Aura was the target");
                        continue;
                    }
                }
                // "That creature" was the target, wherever the Aura is by then.
                let mut f = fork(t);
                let w = f.battlefield(P1, "Craw Wurm");
                attach(&mut f, e, w);
                res1(&mut f, &["Hill Giant@1 -> G1"]);
                // It's destroyed first, despite the shield; then its Aura is put away.
                res1(t, &["Hill Giant@1 -> G1", "Spinal Graft@0 -> G0"]);
            }
            let _ = t;
        }),
        // "When enchanted creature is turned face up, destroy it. It can't be regenerated."
        ("Fatal Mutation", |t, n| {
            cr!("708.8", "701.19c");
            let (a, b) = (
                face_down(t, "Scornful Egotist", K::Morph, 0),
                face_down(t, "Battering Craghorn", K::Morph, 0),
            );
            shield(t, a);
            let e = t.battlefield(P0, n);
            attach(t, e, a);
            turn_up(t, P0, b, &["Mountain", "Mountain", "Wastes"], 0);
            turn_up(t, P0, a, &["Island"], 1);
            let mut f = fork(t);
            attach(&mut f, e, b);
            res(&mut f, &["Scornful Egotist@0 -> G0"]);
            res(t, &["Scornful Egotist@0 -> G0", "Fatal Mutation@0 -> G0"]);
        }),
        // "When you cast this spell, you may destroy target artifact or enchantment."
        ("Mockery of Nature", |t, n| {
            cr!("603.2", "601.2i");
            ruling!("Mockery of Nature", "An ability that triggers when a player casts a spell resolves before the spell that caused it to trigger. It resolves even if that spell is countered or otherwise leaves the stack without resolving.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            enters(t, P0, n, 0);
            aim(t, b.ring);
            let s = cast_n(t, P0, n, &[], 1);
            offered(t, &objs(&[a.ring, a.seal, b.ring, b.seal]));
            if_so_may_regenerate(t, b.ring);
            // Other spells while it's on the stack, one of them colorless.
            for (other, at) in [("Shock", vec![pl(P1)]), ("Shimmer Myr", vec![])] {
                cast_n(t, P0, other, &at, 0);
                t.resolve();
            }
            let mut f = fork(t);
            // The spell is countered: the ability still resolves.
            t.g.counter(s, None);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            res_may(t, true, &["Sol Ring@1 -> G1"]);
            // Before the spell; P0 may decline.
            res1_may(&mut f, false, &[]);
            assert_eq!((yn(&f), f.stack_len()), (1, 1));
            assert_eq!(f.zone(s), Zone::Stack);
            // An opponent casts it: that player's ability.
            jump(t, P1);
            let aims = aimed(t);
            cast_n(t, P1, n, &[], 1);
            assert_eq!((target_choices(t, P1).len(), aimed(t)), (1, aims));
        }),
        // "Cycling {6}{W}{W}. When you cycle this card, destroy all artifacts and enchantments."
        ("Dismantling Wave", |t, n| {
            cr!("702.29a", "702.29c");
            ruling!(
                "Dismantling Wave",
                "These triggered abilities resolve before you draw from the cycling ability."
            );
            let z = zoo(t, P0);
            tap(t, z.land);
            zoo(t, P1);
            t.battlefield(P1, "Ornithopter");
            discards_plainly(t, n);
            casts(t, P0, n, &[], 0);
            t.hand(P0, n);
            cycle(t, "Eternal Dragon", &["Wastes", "Wastes"]);
            assert_eq!(t.stack_len(), 1, "another card was cycled");
            t.resolve_all();
            let cost = [["Plains"; 2], ["Wastes"; 2], ["Wastes"; 2], ["Wastes"; 2]].concat();
            {
                // In P1's turn too.
                let f = &mut fork(t);
                jump(f, P1);
                cycle(f, n, &cost);
                assert_eq!(f.stack_len(), 2, "it was cycled");
            }
            cycle(t, n, &cost);
            assert_eq!(t.stack_len(), 2, "it was cycled");
            let want = [
                "Sol Ring@0 -> G0",
                "Seal of Cleansing@0 -> G0",
                "Sol Ring@1 -> G1",
                "Seal of Cleansing@1 -> G1",
                "Ornithopter@1 -> G1",
            ];
            let draw = ["Filler@L0 -> H0"];
            may_regenerate(t, z.ring);
            tokens_alike(t, &[&want[..], &draw].concat());
            res1(t, &want);
            res(t, &draw);
        }),
    ]);
}

#[test]
fn it_becomes_monstrous_or_dies_and_something_is_destroyed() {
    cr!("701.8a");
    cases(&[
        // "{3}{G}{G}{G}: Monstrosity 3. When this creature becomes monstrous, destroy target
        // creature with flying an opponent controls."
        ("Arbor Colossus", |t, n| {
            cr!("701.37a", "702.9a");
            ruling!("Arbor Colossus", "If the creature is already monstrous when the monstrosity ability resolves, nothing happens.");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Wind Drake");
            t.battlefield(P1, "Hill Giant");
            let drake = t.battlefield(P1, "Wind Drake");
            let angel = t.battlefield(P1, "Serra Angel");
            // (Not a creature: a Vehicle with flying.)
            t.battlefield(P1, "Smuggler's Copter");
            becomes_monstrous(t, "Nessian Asp", &[], 0);
            t.lands(P0, "Forest", 12);
            aim(t, drake);
            {
                // (In P1's turn too.)
                let f = &mut fork_answered(t);
                jump(f, P1);
                act(f, P0, c, "monstrosity", &[]).expect("monstrosity");
                f.resolve();
                stacked(f, 1, "it became monstrous");
            }
            act(t, P0, c, "monstrosity", &[]).expect("monstrosity");
            t.resolve();
            stacked(t, 1, "it became monstrous");
            assert_eq!(p1(t, c), 3);
            offered(t, &objs(&[drake, angel]));
            may_regenerate(t, drake);
            res(t, &["Wind Drake@1 -> G1"]);
            // Already monstrous.
            act(t, P0, c, "monstrosity", &[]).expect("monstrosity");
            t.resolve();
            stacked(t, 0, "it was monstrous already");
        }),
        // "{5}{B}{B}: Monstrosity 1. When this creature becomes monstrous, destroy target
        // non-Gorgon creature an opponent controls."
        ("Keepsake Gorgon", |t, n| {
            cr!("701.37a");
            ruling!("Keepsake Gorgon", "An ability that triggers when a creature becomes monstrous won't trigger if that creature isn't on the battlefield when its monstrosity ability resolves.");
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Gorgon Flail");
            t.battlefield(P1, "Gorgon Recluse");
            t.battlefield(P0, "Hill Giant");
            let z = zoo(t, P1);
            let g = t.battlefield(P1, "Hill Giant");
            becomes_monstrous(t, "Nessian Asp", &[], 0);
            t.lands(P0, "Swamp", 7);
            act(t, P0, c, "monstrosity", &[]).expect("monstrosity");
            let mut f = fork(t);
            vanish(&mut f, c);
            res(&mut f, &[]);
            aim(t, g);
            {
                // (In P1's turn too.)
                let f = &mut fork_answered(t);
                f.g.turn.active = P1;
                f.resolve();
                stacked(f, 1, "it became monstrous");
            }
            t.resolve();
            stacked(t, 1, "it became monstrous");
            offered(t, &objs(&[z.bear, g]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
        }),
        // "When this creature dies, destroy all creatures blocking or blocked by it. They can't
        // be regenerated."
        ("Abu Ja'far", |t, n| {
            cr!("603.10a", "701.19c", "509.1g", "509.1h");
            let abu = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let (g, r, w) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Runeclaw Bear"),
                t.battlefield(P1, "Craw Wurm"),
            );
            t.battlefield(P1, "Memnite");
            shield(t, g);
            attack_n(t, &[abu, bear], 0);
            block_n(t, &[(g, abu), (r, abu), (w, bear)], 0);
            let mut f = fork(t);
            die_n(&mut f, bear, 0);
            die_n(t, abu, 1);
            tokens_alike(t, &["Hill Giant@1 -> G1", "Runeclaw Bear@1 -> G1"]);
            res(t, &["Hill Giant@1 -> G1", "Runeclaw Bear@1 -> G1"]);
            // It leaves without dying.
            moves(&mut f, abu, Zone::Exile);
            assert!(f.on_battlefield(g));
            // It blocks.
            let t = &mut TestGame::new(2);
            next_main(t, P1);
            let abu = t.battlefield(P0, n);
            let bear = t.battlefield(P0, "Grizzly Bears");
            let (g, w) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Craw Wurm"),
            );
            attack_n(t, &[g, w], 0);
            block_n(t, &[(abu, g), (bear, w)], 0);
            die_n(t, abu, 1);
            res(t, &["Hill Giant@1 -> G1"]);
            // Not in combat.
            let t = &mut TestGame::new(2);
            let abu = t.battlefield(P0, n);
            t.battlefield(P1, "Hill Giant");
            die_n(t, abu, 1);
            res(t, &[]);
        }),
        // "When Ragnarok dies, destroy target permanent and return target nonlegendary
        // permanent card from your graveyard to the battlefield."
        ("Ragnarok, Divine Deliverance", |t, n| {
            cr!("603.10a", "115.1d", "608.2b");
            let z = zoo(t, P1);
            let r = t.battlefield(P0, n);
            let (b, f) = (t.graveyard(P0, "Hill Giant"), t.graveyard(P0, "Forest"));
            t.graveyard(P0, "Shock");
            t.graveyard(P0, "Isamaru, Hound of Konda");
            t.graveyard(P1, "Runeclaw Bear");
            let other = t.battlefield(P0, "Ornithopter");
            for o in [twin(t, r), other] {
                die_n(t, o, 0);
            }
            for e in [z.land, b] {
                aim(t, e);
            }
            {
                // P1's card, which P0 controlled.
                let f = &mut fork_answered(t);
                f.g.obj_mut(r).owner = P1;
                die_n(f, r, 1);
                res(f, &["Forest@1 -> G1", "Hill Giant@G0 -> B0"]);
            }
            die_n(t, r, 1);
            nth_offer(
                t,
                1,
                (1, 1),
                &objs(&[z.bear, z.ring, z.seal, z.land, z.jace]),
            );
            let fallen = t.g.current(other);
            nth_offer(t, 0, (1, 1), &objs(&[b, f, fallen]));
            may_regenerate(t, z.land);
            let mut g = fork(t);
            res(t, &["Forest@1 -> G1", "Hill Giant@G0 -> B0"]);
            // One target gone: the rest still happens.
            vanish(&mut g, z.land);
            res(&mut g, &["Hill Giant@G0 -> B0"]);
        }),
        // "Haunt. When this creature enters or the creature it haunts dies, destroy target
        // creature that was dealt damage this turn."
        ("Orzhov Euthanist", |t, n| {
            cr!("702.55a", "702.55c", "603.6a");
            let z = zoo(t, P1);
            let (g, w) = (
                t.battlefield(P1, "Hill Giant"),
                t.battlefield(P1, "Craw Wurm"),
            );
            let mine = t.battlefield(P0, "Hill Giant");
            // (Not a creature: a planeswalker that was dealt damage.)
            for x in [g, mine, z.jace] {
                hits(t, z.ring, obj(x), 1);
            }
            let c = came_at(t, n, &[obj(g)]);
            offered(t, &objs(&[g, mine]));
            may_regenerate(t, g);
            res(t, &["Hill Giant@1 -> G1"]);
            // It dies (only haunt triggers) and haunts the Bears.
            aim(t, z.bear);
            die_n(t, c, 1);
            offered(t, &objs(&[z.bear, w, mine]));
            res(t, &["Orzhov Euthanist@G0 -> X"]);
            // Another creature dies; then the haunted one.
            let m = t.battlefield(P1, "Memnite");
            die_n(t, m, 0);
            t.battlefield(P1, "Kraken Hatchling");
            hits(t, z.ring, obj(w), 1);
            aim(t, w);
            die_n(t, z.bear, 1);
            offered(t, &objs(&[w, mine]));
            may_regenerate(t, w);
            res(t, &["Craw Wurm@1 -> G1"]);
        }),
    ]);
}

#[test]
fn it_enters_and_destroys_one_or_all_of_a_kind() {
    cr!("603.6a", "701.8a");
    cases(&[
        // "When this Equipment enters, attach it to up to one target creature you control.
        // Destroy up to one other target creature. Equipped creature gets +1/+1 and has menace."
        ("Phantom Blade", |t, n| {
            cr!("701.3a", "115.1d", "601.2c");
            let (a, g) = (zoo(t, P0), t.battlefield(P1, "Hill Giant"));
            let mine = t.battlefield(P0, "Craw Wurm");
            came_at(t, n, &[obj(a.bear), obj(g)]);
            nth_offer(t, 1, (0, 1), &objs(&[a.bear, mine]));
            nth_offer(t, 0, (0, 1), &objs(&[mine, g]));
            may_regenerate(t, g);
            res(
                t,
                &[
                    "Phantom Blade@0 on Grizzly Bears@0",
                    "Grizzly Bears@0 3/3",
                    "Grizzly Bears@0 +menace",
                    "Hill Giant@1 -> G1",
                ],
            );
            // Only the one, only the other, neither.
            t.answer_targets(P0, &[]);
            came_at(t, n, &[obj(mine)]);
            nth_offer(t, 0, (0, 1), &objs(&[a.bear, mine]));
            res(t, &["Craw Wurm@0 -> G0"]);
            came_at(t, n, &[obj(a.bear)]);
            t.clear_answers();
            res(
                t,
                &[
                    "Phantom Blade@0 on Grizzly Bears@0",
                    "Grizzly Bears@0 4/4",
                    "Grizzly Bears@0 +menace",
                ],
            );
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[]);
            came(t, n);
            res(t, &[]);
        }),
        // "Kicker {W}{W}. When this creature enters, destroy all lands you control. If it was
        // kicked, destroy all lands instead."
        ("Desolation Angel", |t, n| {
            cr!("702.33a", "702.33d", "608.2c");
            ruling!("Desolation Angel", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it.");
            ruling!("Desolation Angel", "If a card or token enters as a copy of a permanent, the new permanent isn't kicked, even if the original was.");
            ruling!(
                "Desolation Angel",
                "the token the copy of that spell becomes when it enters is also kicked"
            );
            for kicked in [false, true] {
                let t = &mut TestGame::new(2);
                zoo(t, P0);
                zoo(t, P1);
                // A land of P1's that P0 controls, and the other way round.
                for (owner, of) in [(P1, P0), (P0, P1)] {
                    let l = t.battlefield(owner, "Island");
                    give(t, l, of);
                }
                let c = pay(t, P0, n);
                t.lands(P0, "Plains", 2);
                t.cast(P0, c).kicked(kicked).go();
                assert_eq!(untapped(t, P0, "Plains"), if kicked { 0 } else { 2 });
                t.resolve();
                stacked(t, 1, "it entered");
                let mut want = vec![
                    "2x Plains@0 -> G0",
                    "2x Swamp@0 -> G0",
                    "3x Wastes@0 -> G0",
                    "Forest@0 -> G0",
                    "Island@0 -> G1",
                ];
                if kicked {
                    want.extend(["Forest@1 -> G1", "Island@1 -> G0"]);
                }
                let l = t.named_on_battlefield("Forest")[usize::from(kicked)];
                may_regenerate(t, l);
                tokens_alike(t, &want);
                res(t, &want);
                // A copy of the kicked Angel wasn't kicked.
                let l = [P0, P1].map(|p| t.battlefield(p, "Forest"));
                let angel = t.named_on_battlefield(n)[0];
                t.answer_yes(P0, true);
                t.answer_choose(P0, &[obj(angel)]);
                t.enter(P0, "Clone");
                stacked(t, 1, "the Clone entered");
                res(t, &["Forest@0 -> G0"]);
                assert!(t.on_battlefield(l[1]));
            }
            // The copy of a kicked spell was.
            let f = &mut fork(t);
            let c = pay(f, P0, n);
            f.lands(P0, "Plains", 2);
            let c = f.cast(P0, c).kicked(true).go();
            cast_n(f, P0, "Double Major", &[obj(c)], 0);
            f.resolve();
            f.battlefield(P1, "Forest");
            f.resolve();
            stacked(f, 2, "a token entered");
            f.resolve();
            assert_eq!(f.named_on_battlefield("Forest").len(), 0);
            // Not cast.
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Forest");
            came(t, n);
            res(t, &["Forest@0 -> G0"]);
        }),
        // "Kicker {W}{W}. When this creature enters, destroy all other creatures you control. If
        // it was kicked, destroy all other creatures instead."
        ("Desolation Giant", |t, n| {
            cr!("702.33a", "702.33d", "608.2c");
            ruling!("Desolation Giant", "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it.");
            for kicked in [false, true] {
                let t = &mut TestGame::new(2);
                zoo(t, P0);
                let z = zoo(t, P1);
                let o = t.battlefield(P0, "Ornithopter");
                let stolen = t.battlefield(P1, "Hill Giant");
                give(t, stolen, P0);
                let c = pay(t, P0, n);
                t.lands(P0, "Plains", 2);
                t.cast(P0, c).kicked(kicked).go();
                t.resolve();
                stacked(t, 1, "it entered");
                let mut want = vec![
                    "Grizzly Bears@0 -> G0",
                    "Ornithopter@0 -> G0",
                    "Hill Giant@0 -> G1",
                ];
                may_regenerate(t, o);
                if kicked {
                    may_regenerate(t, z.bear);
                    want.push("Grizzly Bears@1 -> G1");
                }
                tokens_alike(t, &want);
                res(t, &want);
            }
            // Not cast.
            zoo(t, P0);
            zoo(t, P1);
            came(t, n);
            res(t, &["Grizzly Bears@0 -> G0"]);
        }),
    ]);
}
