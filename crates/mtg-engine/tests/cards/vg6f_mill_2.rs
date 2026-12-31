//! Structure-coverage tests (item `verified-gap-6`): triggered abilities that mill, scry or
//! surveil, each alone keeping a round-trip card from being verified: when a creature attacks
//! or becomes tapped, when permanents enter, leave or are turned face up, when you cast a
//! spell, draw a card, commit a crime or the Ring tempts you. Each case counts what triggers
//! for the event and its near misses, checks exactly which targets were offered, and lists
//! everything that changes in the game as the ability resolves.

use super::vg6f_common::*;

#[test]
fn an_equipped_or_saddled_creature_attacks_and_you_scry_or_surveil() {
    cr!("508.3a");
    cases(&[
        // "Equipped creature gets +1/+1. Whenever equipped creature attacks alone, untap it and
        // scry 1."
        ("S.H.I.E.L.D. Spy Kit", |t, n| {
            cr!("506.5", "701.22a");
            let (b, g) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P0, "Hill Giant"),
            );
            let e = t.battlefield(P0, n);
            {
                // (Modified by a counter.)
                let f = &mut fork(t);
                add(f, b, "+1/+1", 1);
                attack_n(f, &[b], 0);
            }
            attack_n(t, &[b], 0);
            end_combat(t);
            next_main(t, P0);
            attach(t, e, b);
            for v in [&[g][..], &[b, g]] {
                let f = &mut fork(t);
                attack_n(f, v, 0);
            }
            {
                // P1's creature, in P1's turn.
                let f = &mut fork(t);
                give(f, b, P1);
                let o = f.battlefield(P1, "Craw Wurm");
                next_main(f, P1);
                let h = &mut fork(f);
                attack_n(h, &[b, o], 0);
                attack_n(f, &[b], 1);
                sees(f, Scry, 1, &["Grizzly Bears@1 not tapped"]);
            }
            attack_n(t, &[b], 1);
            sees(t, Scry, 1, &["Grizzly Bears@0 not tapped"]);
            assert!(t.g.is_attacking(b));
        }),
        // "Equipped creature gets +1/+1. Whenever equipped creature attacks, surveil 1."
        ("Tricorder", |t, n| {
            cr!("701.25a");
            let (b, g) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P0, "Hill Giant"),
            );
            let e = t.battlefield(P0, n);
            attack_n(t, &[b], 0);
            end_combat(t);
            next_main(t, P0);
            attach(t, e, b);
            {
                let f = &mut fork(t);
                attack_n(f, &[g], 0);
                end_combat(f);
                // P1's creature, in P1's turn.
                give(f, b, P1);
                next_main(f, P1);
                attack_n(f, &[b], 1);
                sees(f, Surveil, 1, &[]);
            }
            attack_n(t, &[b, g], 1);
            sees(t, Surveil, 1, &[]);
        }),
        // "Whenever this creature attacks while saddled, it gains first strike until end of
        // turn. Scry 1." "Saddle 2"
        ("Trained Arynx", |t, n| {
            cr!("702.171b", "611.2a", "701.22a");
            ruling!("Trained Arynx", "will trigger only if that creature was saddled when it was declared as an attacker");
            let c = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Bridled Bighorn");
            let g = t.battlefield(P0, "Hill Giant");
            {
                // Saddled only once it attacks.
                let f = &mut fork(t);
                attack_n(f, &[c], 0);
                f.g.obj_mut(c).saddled = true;
                f.g.dirty = true;
                stacked(f, 0, "it wasn't saddled as it was declared");
            }
            {
                let f = &mut fork(t);
                tap_for(f, P0, m, "Saddle", &[g]).expect("saddle 2");
                f.resolve_all();
                attack_n(f, &[c, m], 1);
                counter_top(f);
                assert!(!kw(f, c, K::FirstStrike), "the Bighorn's own ability");
            }
            {
                let f = &mut fork(t);
                tap_for(f, P0, c, "Saddle", &[g]).expect("saddle 2");
                f.resolve_all();
                attack_n(&mut fork(f), &[m], 0);
                // Both are saddled: the Bighorn's own ability.
                f.g.obj_mut(m).saddled = true;
                f.g.dirty = true;
                attack_n(f, &[m], 1);
            }
            tap_for(t, P0, c, "Saddle", &[g]).expect("saddle 2");
            t.resolve_all();
            attack_n(t, &[c, m], 1);
            sees(t, Scry, 1, &["Trained Arynx@0 +first strike"]);
            lasts(t, c, (3, 1), &[K::FirstStrike]);
            over(t, c, (3, 1), &[]);
        }),
    ]);
}

#[test]
fn permanents_leave_the_battlefield_and_you_scry_or_surveil_1() {
    cr!("603.6c", "603.10a", "603.2c");
    cases(&[
        // "Menace. Whenever one or more artifacts and/or creatures you control are put into a
        // graveyard from the battlefield, surveil 1."
        ("Seer of Stolen Sight", |t, n| {
            cr!("701.25a");
            let c = t.battlefield(P0, n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            for id in [a.seal, a.land, a.jace] {
                goes(t, id, Zone::Graveyard(P0), 0);
            }
            die_together(t, &[b.bear, b.ring], 0);
            goes(t, a.ring, Zone::Hand(P0), 0);
            discards_n(t, P0, &["Memnite"], 0);
            let r = t.battlefield(P0, "Sol Ring");
            {
                // The creature alone (a token too), the artifact alone, and the Seer itself.
                for id in [a.bear, r, c] {
                    let f = &mut fork(t);
                    die_n(f, id, 1);
                    sees(f, Surveil, 1, &[]);
                }
            }
            let theirs = t.battlefield(P1, "Hill Giant");
            give(t, theirs, P0);
            // Each time, in P1's turn too.
            jump(t, P1);
            let m = t.battlefield(P0, "Memnite");
            die_n(t, m, 1);
            sees(t, Surveil, 1, &[]);
            die_together(t, &[a.bear, r, theirs, c], 1);
            sees(t, Surveil, 1, &[]);
        }),
        // "Flying. Whenever one or more permanents you control leave the battlefield, scry 1."
        ("Nefarious Imp", |t, n| {
            cr!("701.22a");
            let c = t.battlefield(P0, n);
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            die_together(t, &[b.bear, b.ring], 0);
            goes(t, b.land, Zone::Hand(P1), 0);
            discards_n(t, P0, &["Memnite"], 0);
            let h = t.graveyard(P0, "Forest");
            goes(t, h, Zone::Exile, 0);
            let k = token_named(t, P0, "Food");
            for (id, z) in [
                (a.land, Zone::Hand(P0)),
                (a.seal, Zone::Exile),
                (a.jace, Zone::Graveyard(P0)),
                (k, Zone::Library(P0)),
                (c, Zone::Exile),
            ] {
                let f = &mut fork(t);
                f.g.move_object(id, z, MoveCause::Effect, None);
                stacked(f, 1, "it left the battlefield");
                sees(f, Scry, 1, &[]);
            }
            let theirs = t.battlefield(P1, "Hill Giant");
            give(t, theirs, P0);
            // Each time, in P1's turn too.
            jump(t, P1);
            let m = t.battlefield(P0, "Memnite");
            tap(t, m);
            die_n(t, m, 1);
            sees(t, Scry, 1, &[]);
            die_together(t, &[a.bear, a.ring, theirs, c], 1);
            sees(t, Scry, 1, &[]);
        }),
    ]);
}

#[test]
fn permanents_enter_and_you_scry_or_players_mill() {
    cr!("603.6a", "603.2c");
    cases(&[
        // "Whenever one or more other Rabbits, Bats, Birds, and/or Mice you control enter, scry
        // 1."
        ("Valley Questcaller", |t, n| {
            cr!("701.22a");
            ruling!("Valley Questcaller", "If Valley Questcaller enters at the same time as one or more other Rabbits, Bats, Birds, and/or Mice you control, its first ability will trigger.");
            let kinds = [
                "Vizzerdrix",
                "Vampire Bats",
                "Suntail Hawk",
                "Heartfire Hero",
            ];
            {
                let f = &mut fork(t);
                together(f, &[&[n], &kinds[..]].concat(), 1);
                assert_eq!(looks_so_far(f), 1);
            }
            enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Suntail Hawk", 0);
            for k in kinds.iter().chain(&["Woodland Changeling"]) {
                enters_n(t, k, 1);
                sees(t, Scry, 1, &[]);
            }
            // In P1's turn.
            jump(t, P1);
            enters_n(t, "Suntail Hawk", 1);
            t.resolve_all();
            // Another Questcaller is another Rabbit: the first one's ability triggers.
            enters_n(t, n, 1);
        }),
        // "Whenever this creature or another Ally you control enters, target player mills X
        // cards, where X is the number of Allies you control."
        ("Halimar Excavator", |_, n| {
            cr!("701.17a", "603.3d", "608.2h");
            let t = &mut TestGame::new(3);
            t.battlefield(P1, "Reckless Cohort");
            t.battlefield(P0, "Reckless Cohort");
            t.battlefield(P0, "Zulaport Chainmage");
            t.battlefield(P0, "Grizzly Bears");
            jump(t, P1);
            t.answer_targets(P0, &[pl(P2)]);
            let c = enters_n(t, n, 1);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            mills_here(t, &[0, 0, 3], &[]);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Reckless Cohort", 0);
            t.answer_targets(P0, &[pl(P0)]);
            enters_n(t, "Reckless Cohort", 1);
            // As it resolves (without the Excavator), "you" being P0 whoever controls that.
            vanish(t, c);
            t.battlefield(P0, "Zulaport Chainmage");
            mills(t, &[4], &[]);
        }),
        // "Whenever Elrond or another creature you control enters, scry 1. If this is the second
        // time this ability has resolved this turn, the Ring tempts you."
        ("Elrond, Lord of Rivendell", |t, n| {
            cr!("701.22a", "701.54a", "608.2i");
            ruling!(
                "Elrond, Lord of Rivendell",
                "As the Ring tempts you, you get an emblem named The Ring if you don't have one."
            );
            let c = enters_n(t, n, 1);
            sees(t, Scry, 1, &[]);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Sol Ring", 0);
            // One that's countered doesn't resolve.
            enters_n(t, "Memnite", 1);
            counter_top(t);
            enters_n(t, "Grizzly Bears", 1);
            sees_here(t, Scry, 1, &["new The Ring@C"]);
            chose_among(t, P0, (1, 1), &["Memnite", "Grizzly Bears", n]);
            enters_n(t, "Grizzly Bears", 1);
            sees(t, Scry, 1, &[]);
            assert_eq!(t.g.player(P0).ring_level, 1);
            // The next turn: the first time again.
            next_main(t, P1);
            enters_n(t, "Hill Giant", 1);
            sees(t, Scry, 1, &[]);
            assert_eq!(t.g.player(P0).ring_level, 1);
            enters_n(t, "Hill Giant", 1);
            sees_here(t, Scry, 1, &[]);
            assert_eq!(t.g.player(P0).ring_level, 2);
            assert_eq!(t.g.player(P1).ring_level, 0);
            // A new Elrond's ability is another one.
            vanish(t, c);
            enters_n(t, n, 1);
            sees(t, Scry, 1, &[]);
            assert_eq!(t.g.player(P0).ring_level, 2);
        }),
        // "Constellation — Whenever this creature or another enchantment you control enters,
        // target player mills two cards."
        ("Thassa's Devourer", |_, n| {
            cr!("701.17a", "603.3d");
            let t = &mut TestGame::new(3);
            jump(t, P1);
            for (e, p) in [(n, P2), ("Intangible Virtue", P1), ("Leafcrown Dryad", P0)] {
                t.answer_targets(P0, &[pl(p)]);
                enters_n(t, e, 1);
                offered(t, &[pl(P0), pl(P1), pl(P2)]);
                let v = [P0, P1, P2].map(|q| if q == p { 2 } else { 0 });
                mills(t, &v, &[]);
            }
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Intangible Virtue", 0);
        }),
        // "Flash. Whenever this creature or another Rogue you control enters, each opponent
        // mills two cards."
        ("Thieves' Guild Enforcer", |_, n| {
            cr!("701.17a");
            let t = &mut TestGame::new(3);
            jump(t, P1);
            for e in [n, "Triton Shorethief", "Woodland Changeling"] {
                enters_n(t, e, 1);
                mills(t, &[0, 2, 2], &[]);
            }
            enters(t, P0, "Coral Merfolk", 0);
            enters(t, P1, "Triton Shorethief", 0);
        }),
        // "Morph {2}{U}. Whenever this creature or another permanent is turned face up, you may
        // scry 2."
        ("Unblinking Bleb", |t, n| {
            cr!("708.8", "701.22a");
            enters(t, P0, n, 0);
            for c in t.named_on_battlefield(n) {
                vanish(t, c);
            }
            let c = face_down(t, n, K::Morph, 0);
            turn_up(t, P0, c, &["Island", "Wastes", "Wastes"], 1);
            res_may(&mut fork(t), false, &[]);
            sees_if(t, Scry, 2, &[true], &[]);
            // P0's other permanent, and P1's in P1's turn.
            let o = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, o, &["Island"], 1);
            sees_if(t, Scry, 2, &[true], &[]);
            jump(t, P1);
            t.lands(P1, "Wastes", 3);
            let h = t.hand(P1, "Scornful Egotist");
            cast_card_as(t, P1, h, CastMethod::FaceDown(K::Morph), &[], 0);
            t.resolve_all();
            let h = t.g.current(h);
            turn_up(t, P1, h, &["Island"], 1);
            sees_if(t, Scry, 2, &[true], &[]);
            // Transforming isn't being turned face up.
            let w = t.battlefield(P0, "Delver of Secrets // Insectile Aberration");
            mtg_engine::dfc::transform(&mut t.g, w);
            stacked(t, 0, "it transformed");
        }),
    ]);
}

#[test]
fn you_attack_or_a_spell_is_cast_and_creatures_change_and_you_look_at_cards() {
    cases(&[
        // "Whenever you attack, target attacking creature gets +1/+0 until end of turn. When
        // that creature dies this turn, surveil 1."
        ("Grim Javelineer", |t, n| {
            cr!("508.3d", "603.7a", "603.7b", "603.3d", "701.25a");
            let c = t.battlefield(P0, n);
            let (b, g) = (
                t.battlefield(P0, "Grizzly Bears"),
                t.battlefield(P0, "Hill Giant"),
            );
            let home = t.battlefield(P0, "Craw Wurm");
            tap(t, home);
            let v = t.battlefield(P0, "Alaborn Grenadier");
            let theirs = t.battlefield(P1, "Craw Wurm");
            aim(t, g);
            attack_n(t, &[b, g, v], 1);
            offered(t, &objs(&[b, g, v]));
            res(t, &["Hill Giant@0 4/3"]);
            {
                let f = &mut fork(t);
                goes(f, g, Zone::Exile, 0);
            }
            {
                // The turn it was is over.
                let f = &mut fork(t);
                lasts(f, g, (4, 3), &[]);
                over(f, g, (3, 3), &[]);
                dying(f, g, 0);
            }
            dying(t, b, 0);
            dying(t, theirs, 0);
            {
                // Without the Javelineer.
                let f = &mut fork(t);
                vanish(f, c);
                die_n(f, g, 1);
                sees(f, Surveil, 1, &[]);
            }
            die_n(t, g, 1);
            sees(t, Surveil, 1, &[]);
            next_main(t, P1);
            let w = t.battlefield(P1, "Craw Wurm");
            attack_n(t, &[w], 0);
        }),
        // "Vigilance. Whenever you cast a spell, creatures you control get +1/+0 until end of
        // turn. Scry 1."
        ("Gandalf, White Rider", |t, n| {
            cr!("603.3b", "611.2c", "701.22a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Smuggler's Copter");
            t.battlefield(P1, "Hill Giant");
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).expect("a land");
            stacked(t, 0, "a land isn't cast");
            jump(t, P1);
            casts(t, P1, "Divination", &[], 0);
            jump(t, P0);
            cast_n(t, P0, "Memnite", &[], 1);
            {
                // "Creatures you control": whoever controls Gandalf.
                let f = &mut fork(t);
                give(f, c, P1);
                sees1(f, Scry, 1, &["Grizzly Bears@0 3/2"]);
            }
            let theirs = t.battlefield(P0, "Craw Wurm");
            give(t, theirs, P1);
            sees1(
                t,
                Scry,
                1,
                &["Gandalf, White Rider@0 4/3", "Grizzly Bears@0 3/2"],
            );
            t.resolve_all();
            let m = t.named_on_battlefield("Memnite")[0];
            assert_eq!(t.pt(m), (1, 1), "it entered later");
            assert!(!t.obj(r).is_creature());
            // Each spell (a red sorcery here).
            cast_n(t, P0, "Lava Spike", &[pl(P1)], 1);
            sees1(
                t,
                Scry,
                1,
                &[
                    "Gandalf, White Rider@0 5/3",
                    "Grizzly Bears@0 4/2",
                    "Memnite@0 2/1",
                ],
            );
            lasts(t, b, (4, 2), &[]);
            over(t, b, (2, 2), &[]);
        }),
        // "Flying. Whenever you cast a Spirit or Arcane spell, you may have target player mill X
        // cards, where X is that spell's mana value."
        ("Cloudhoof Kirin", |_, n| {
            cr!("202.3", "603.3d", "701.17a", "608.2h");
            ruling!("Cloudhoof Kirin", "If the Spirit or Arcane spell has {X} in the mana cost, then you use the value of {X} on the stack.");
            no_spiritcraft(&mut {
                let mut t = TestGame::new(2);
                t.battlefield(P0, n);
                t
            });
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            t.answer_targets(P0, &[pl(P2)]);
            // {1}{W}
            cast_n(t, P0, "Kami of Ancient Law", &[], 1);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            res1_may(&mut fork(t), false, &[]);
            {
                // The spell has left the stack.
                let f = &mut fork(t);
                let s = f.g.stack[0];
                f.g.counter(s, None);
                mills_if(f, &[true], &[0, 0, 2], &[]);
            }
            mills1_may(t, true, &[0, 0, 2], &[]);
            t.resolve_all();
            // {X}{W}{W}, X being 2.
            t.lands(P0, "Plains", 4);
            let s = t.hand(P0, "Shining Shoal");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.cast(P0, s).x(2).go();
            stacked(t, 2, "an Arcane spell");
            mills1_may(t, true, &[0, 4], &[]);
        }),
        // "Repartee — Whenever you cast an instant or sorcery spell that targets a creature, this
        // creature gains flying until end of turn. Surveil 1."
        ("Inkling Mascot", |t, n| {
            cr!("115.9b", "611.2a", "701.25a");
            ruling!(
                "Inkling Mascot",
                "It resolves even if that spell is countered or otherwise leaves the stack."
            );
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            casts(t, P0, "Shock", &[pl(P1)], 0);
            casts(t, P0, "Divination", &[], 0);
            casts(t, P0, "Holy Strength", &[obj(b)], 0);
            // A creature spell, and a creature card.
            jump(t, P1);
            let s = cast_n(t, P1, "Memnite", &[], 0);
            casts(t, P0, "Essence Scatter", &[obj(s)], 0);
            jump(t, P0);
            let d = t.graveyard(P0, "Hill Giant");
            casts(t, P0, "Raise Dead", &[obj(d)], 0);
            jump(t, P1);
            casts(t, P1, "Shock", &[obj(c)], 0);
            jump(t, P0);
            let c = {
                vanish(t, c);
                t.battlefield(P0, n)
            };
            // One of each kind, an own and an opponent's creature.
            {
                let f = &mut fork(t);
                cast_n(f, P0, "Ghostly Visit", &[obj(b)], 1);
                vanish(f, b);
                let s = f.g.stack[0];
                f.g.counter(s, None);
                sees(f, Surveil, 1, &["Inkling Mascot@0 +flying"]);
            }
            cast_n(t, P0, "Giant Growth", &[obj(c)], 1);
            sees1(t, Surveil, 1, &["Inkling Mascot@0 +flying"]);
            t.resolve_all();
            cast_n(t, P0, "Shock", &[obj(b)], 1);
            t.resolve_all();
            lasts(t, c, (5, 5), &[K::Flying]);
            over(t, c, (2, 2), &[]);
        }),
        // "Flying, vigilance, ward {2}. Whenever you commit a crime, surveil 2. This ability
        // triggers only once each turn."
        ("Marauding Sphinx", |t, n| {
            cr!("700.13", "701.25a");
            ruling!("Marauding Sphinx", "As soon as you’re finished casting the spell, activating the ability, or putting the triggered ability on the stack, you’ve committed a crime.");
            ruling!("Marauding Sphinx", "at least one permanent, spell, or ability an opponent controls, and/or at least one card in an opponent’s graveyard");
            t.battlefield(P0, n);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Sol Ring");
            let (x, y) = (t.graveyard(P0, "Shock"), t.graveyard(P1, "Shock"));
            casts(t, P0, "Giant Growth", &[obj(a)], 0);
            casts(t, P0, "Coffin Purge", &[obj(x)], 0);
            casts(t, P0, "Divination", &[], 0);
            casts(t, P1, "Shock", &[pl(P0)], 0);
            {
                let f = &mut fork(t);
                cast_n(f, P0, "Coffin Purge", &[obj(y)], 1);
                sees1(f, Surveil, 2, &[]);
            }
            {
                let f = &mut fork(t);
                cast_n(f, P0, "Smash to Smithereens", &[obj(b)], 1);
                sees1(f, Surveil, 2, &[]);
            }
            {
                let f = &mut fork(t);
                let s = cast_n(f, P1, "Shock", &[pl(P0)], 0);
                cast_n(f, P0, "Cancel", &[obj(s)], 1);
                sees1(f, Surveil, 2, &[]);
            }
            {
                // An activated ability, and a triggered one.
                let f = &mut fork(t);
                let p = f.battlefield(P0, "Prodigal Sorcerer");
                f.activate(P0, p, 0, &[pl(P1)]).expect("a ping");
                stacked(f, 2, "an ability targets an opponent");
                let f = &mut fork(t);
                f.answer_targets(P0, &[obj(b)]);
                f.enter(P0, "Pestermite");
                stacked(f, 2, "a triggered ability targets an opponent's permanent");
            }
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            sees1(t, Surveil, 2, &[]);
            t.resolve_all();
            casts(t, P0, "Shock", &[pl(P1)], 0);
            jump(t, P1);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            next_main(t, P1);
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            sees1(t, Surveil, 2, &[]);
        }),
    ]);
}

#[test]
fn you_draw_a_card_or_the_ring_tempts_you() {
    cases(&[
        // "Max speed — Whenever you draw a card, each opponent mills two cards."
        ("Aether Syphon", |_, n| {
            cr!("702.178a", "702.179e", "603.2c", "701.17a");
            ruling!(
                "Aether Syphon",
                "A player “has max speed” if their speed is 4."
            );
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            t.g.dirty = true;
            draws_n(t, P0, 1, 0);
            draws_n(t, P1, 1, 0);
            t.g.players[0].speed = Some(4);
            t.g.dirty = true;
            t.settle();
            draws_n(t, P1, 1, 0);
            t.g.draw_cards(P0, 2);
            stacked(t, 2, "P0 drew two cards");
            mills1(t, &[0, 2, 2], &[]);
            counter_top(t);
            jump(t, P1);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "P0 drew a card in another player's turn");
            mills(t, &[0, 2, 2], &[]);
        }),
        // "Whenever you draw your second card each turn, target player mills three cards."
        ("Master's Councillors", |_, n| {
            cr!("603.3d", "701.17a");
            ruling!("Master's Councillors", "It doesn't matter whether Master's Councillors was on the battlefield when the first card was drawn.");
            ruling!(
                "Master's Councillors",
                "It won't trigger when the third or fourth card is drawn."
            );
            let t = &mut TestGame::new(3);
            draws_n(t, P0, 1, 0);
            t.battlefield(P0, n);
            draws_n(t, P1, 2, 0);
            t.answer_targets(P0, &[pl(P2)]);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "P0's second card");
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            mills(t, &[0, 0, 3], &[]);
            draws_n(t, P0, 2, 0);
            next_main(t, P1);
            draws_n(t, P0, 1, 0);
            t.answer_targets(P0, &[pl(P0)]);
            t.g.draw_cards(P0, 1);
            stacked(t, 1, "the second one of another turn");
            mills(t, &[3], &[]);
        }),
        // "Whenever the Ring tempts you, if you chose a creature other than Galadriel as your
        // Ring-bearer, scry 3." "Whenever you scry, you may reveal the top card ..."
        ("Galadriel of Lothlórien", |t, n| {
            cr!("603.4", "701.54a", "701.54d", "701.22a");
            ruling!("Galadriel of Lothlórien", "If the creature you choose as your Ring-bearer was already your Ring-bearer, that still counts as choosing that creature");
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Hill Giant");
            tempts_n(t, P0, Some(c), 0);
            jump(t, P1);
            tempts_n(t, P1, Some(theirs), 0);
            jump(t, P0);
            let b = t.battlefield(P0, "Watchwolf");
            tempts_n(t, P0, Some(c), 0);
            for _ in 0..2 {
                tempts_n(t, P0, Some(b), 1);
                // (Then she sees P0 scry.)
                sees1(t, Scry, 3, &[]);
                stacked(t, 1, "P0 scryed");
                counter_top(t);
            }
            {
                // Without a creature P0 chooses none ("Enchanted permanent is an enchantment and
                // loses all other card types": it still has its abilities).
                let f = &mut fork(t);
                vanish(f, b);
                let i = f.battlefield(P0, "One with the Stars");
                attach(f, i, c);
                f.battlefield(P0, "Sol Ring");
                tempts_n(f, P0, None, 0);
            }
            tempts_n(t, P0, Some(c), 0);
        }),
    ]);
}

#[test]
fn a_creature_attacks_and_cards_are_milled() {
    cr!("508.3a", "701.17a");
    cases(&[
        // "Whenever Six attacks, mill three cards. You may put a land card from among them into
        // your hand."
        ("Six", |t, n| {
            cr!("701.17c", "608.2d");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Jedit Ojanen");
            let o = t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[b, o], 0);
            end_combat(t);
            next_main(t, P0);
            t.graveyard(P0, "Swamp");
            let lib = ["Shock", "Forest", "Dryad Arbor", "Island"];
            let v = stack_library(t, P0, &lib);
            attack_n(t, &[c, b], 1);
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[]);
                res(
                    f,
                    &["Shock@L0 -> G0", "Forest@L0 -> G0", "Dryad Arbor@L0 -> G0"],
                );
                chose_among(f, P0, (0, 1), &["Forest", "Dryad Arbor"]);
            }
            {
                // No land card.
                let f = &mut fork(t);
                stack_library(f, P0, &["Shock", "Memnite", "Shock"]);
                res(f, &["2x Shock@L0 -> G0", "Memnite@L0 -> G0"]);
            }
            t.answer_choose_moved(P0, &[obj(v[1])]);
            res(
                t,
                &["Shock@L0 -> G0", "Forest@L0 -> H0", "Dryad Arbor@L0 -> G0"],
            );
            assert_eq!(went(t, "Forest"), [Zone::Graveyard(P0), Zone::Hand(P0)]);
        }),
        // "Flying. My Will Be Done — Whenever Szarekh attacks, mill three cards. You may put an
        // artifact creature card or Vehicle card from among the cards milled this way into your
        // hand."
        ("Szarekh, the Silent King", |t, n| {
            cr!("701.17c", "608.2d");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Jedit Ojanen");
            t.graveyard(P0, "Memnite");
            let o = t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[b, o], 0);
            end_combat(t);
            next_main(t, P0);
            let lib = [
                "Smuggler's Copter",
                "Sphinx Summoner",
                "Sol Ring",
                "Memnite",
            ];
            let v = stack_library(t, P0, &lib);
            attack_n(t, &[c, b], 1);
            let f = &mut fork(t);
            t.answer_choose_moved(P0, &[obj(v[0])]);
            res(
                t,
                &[
                    "Smuggler's Copter@L0 -> H0",
                    "Sphinx Summoner@L0 -> G0",
                    "Sol Ring@L0 -> G0",
                ],
            );
            chose_among(t, P0, (0, 1), &["Smuggler's Copter", "Sphinx Summoner"]);
            assert_eq!(
                went(t, "Smuggler's Copter"),
                [Zone::Graveyard(P0), Zone::Hand(P0)]
            );
            let v = stack_library(f, P0, &["Grizzly Bears", "Forest", "Memnite"]);
            let g = &mut fork(f);
            f.answer_choose_moved(P0, &[obj(v[2])]);
            res(
                f,
                &[
                    "Grizzly Bears@L0 -> G0",
                    "Forest@L0 -> G0",
                    "Memnite@L0 -> H0",
                ],
            );
            chose_among(f, P0, (0, 1), &["Memnite"]);
            g.answer_choose(P0, &[]);
            res(
                g,
                &[
                    "Grizzly Bears@L0 -> G0",
                    "Forest@L0 -> G0",
                    "Memnite@L0 -> G0",
                ],
            );
        }),
        // "{2}{U}{B}: Until end of turn, this land becomes a 4/4 blue and black Shark creature
        // ... Whenever this land attacks, target player mills four cards."
        ("Restless Reef", |_, n| {
            cr!("603.3d");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Jedit Ojanen");
            t.lands(P0, "Wastes", 2);
            t.battlefield(P0, "Island");
            t.battlefield(P0, "Swamp");
            act(t, P0, c, "becomes a 4/4", &[]).expect("it becomes a creature");
            t.resolve_all();
            attack_n(&mut fork(t), &[b], 0);
            t.answer_targets(P0, &[pl(P2)]);
            attack_n(t, &[c, b], 1);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            mills(t, &[0, 0, 4], &[]);
        }),
        // "Trample. Whenever this creature attacks, you may sacrifice a Food. If you do, mill
        // three cards. You may put a permanent card from among them into your hand."
        ("Bristlebud Farmer", |t, n| {
            cr!("118.12", "701.17c", "110.4a", "608.2d");
            ruling!("Bristlebud Farmer", "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token.");
            ruling!("Bristlebud Farmer", "A permanent card is an artifact, battle, creature, enchantment, land, or planeswalker card.");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Tough Cookie");
            attack_n(t, &[b], 0);
            end_combat(t);
            next_main(t, P0);
            {
                // Without a Food P0 isn't asked.
                let f = &mut fork(t);
                attack_n(f, &[c], 1);
                res(f, &[]);
            }
            let k = t.battlefield(P0, "Tough Cookie");
            let food = token_named(t, P0, "Food");
            let lib = ["Shock", "Forest", "Intangible Virtue", "Grizzly Bears"];
            let v = stack_library(t, P0, &lib);
            attack_n(t, &[c, b], 1);
            res_may(&mut fork(t), false, &[]);
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(food)]);
                f.answer_choose(P0, &[]);
                res_may(
                    f,
                    true,
                    &[
                        "Food Token@0 -> gone",
                        "Shock@L0 -> G0",
                        "Forest@L0 -> G0",
                        "Intangible Virtue@L0 -> G0",
                    ],
                );
            }
            t.answer_choose(P0, &[obj(k)]);
            t.answer_choose_moved(P0, &[obj(v[2])]);
            res_may(
                t,
                true,
                &[
                    "Tough Cookie@0 -> G0",
                    "Shock@L0 -> G0",
                    "Forest@L0 -> G0",
                    "Intangible Virtue@L0 -> H0",
                ],
            );
            chose_among(t, P0, (0, 1), &["Forest", "Intangible Virtue"]);
            let foods = vec!["Food Token".to_string(), "Tough Cookie".to_string()];
            assert_eq!(choice_names(t, 1), (P0, (1, 1), foods));
            assert_eq!(
                went(t, "Intangible Virtue"),
                [Zone::Graveyard(P0), Zone::Hand(P0)]
            );
        }),
        // "Whenever this creature attacks, you may sacrifice another creature or artifact. If you
        // do, surveil 2."
        ("Namazu Trader", |t, n| {
            cr!("118.12", "701.21a", "701.25a");
            let c = t.battlefield(P0, n);
            zoo(t, P1);
            {
                let f = &mut fork(t);
                for k in ["Seal of Cleansing", "Forest", "Jace Beleren"] {
                    f.battlefield(P0, k);
                }
                attack_n(f, &[c], 1);
                res(f, &[]);
            }
            let a = zoo(t, P0);
            attack_n(t, &[a.bear], 0);
            end_combat(t);
            next_main(t, P0);
            attack_n(t, &[c, a.bear], 1);
            {
                let f = &mut fork(t);
                let looks = looks_so_far(f);
                res_may(f, false, &[]);
                assert_eq!(looks_so_far(f), looks, "nothing was sacrificed");
            }
            tap(t, a.ring);
            {
                let f = &mut fork(t);
                f.answer_choose(P0, &[obj(a.bear)]);
                sees_if(f, Surveil, 2, &[true], &["Grizzly Bears@0 -> G0"]);
            }
            t.answer_choose(P0, &[obj(a.ring)]);
            sees_if(t, Surveil, 2, &[true], &["Sol Ring@0 -> G0"]);
            let v = vec!["Grizzly Bears".to_string(), "Sol Ring".to_string()];
            assert_eq!(choice_names(t, 0), (P0, (1, 1), v));
        }),
    ]);
}

/// The zones the card called `name` that moved last this turn went to, one after the other,
/// from the library on.
fn went(t: &TestGame, name: &str) -> Vec<Zone> {
    let v: Vec<Zone> =
        t.g.turn_events
            .iter()
            .filter_map(|e| match e {
                Event::ZoneChange { new, to, .. } if t.g.obj(*new).chars.name == name => Some(*to),
                _ => None,
            })
            .collect();
    v[v.len() - 2..].to_vec()
}

#[test]
fn a_creature_becomes_tapped_or_enters_or_attacks_and_cards_are_looked_at_or_milled() {
    cases(&[
        // "Whenever this creature becomes tapped, surveil 1."
        ("Starfighter Pilot", |t, n| {
            cr!("603.2e", "701.25a");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            taps_n(t, b, 0);
            {
                // It attacks.
                let f = &mut fork(t);
                attack_n(f, &[c], 1);
                sees(f, Surveil, 1, &[]);
            }
            {
                // It enters tapped, and it untaps.
                let f = &mut fork(t);
                give(f, c, P1);
                f.g.objects[c.0 as usize].tapped = true;
                f.g.untap(c);
                stacked(f, 0, "it became untapped");
                f.battlefield(P1, "Thalia, Heretic Cathar");
                let k = enters(f, P0, n, 0);
                assert!(tapped(f, k));
            }
            jump(t, P1);
            taps_n(t, c, 1);
            sees(t, Surveil, 1, &[]);
            t.g.tap(c);
            stacked(t, 0, "it was tapped already");
        }),
        // "Prowess. Whenever Master Pakku becomes tapped, target player mills X cards, where X is
        // the number of Lesson cards in your graveyard."
        ("Master Pakku", |_, n| {
            cr!("603.2e", "603.3d", "701.17a", "608.2h");
            let t = &mut TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Jedit Ojanen");
            for k in ["Origin of Metalbending", "Shock", "How to Start a Riot"] {
                t.graveyard(P0, k);
                t.graveyard(P1, k);
                t.graveyard(P1, k);
            }
            let o = t.battlefield(P0, "Grizzly Bears");
            taps_n(t, b, 0);
            taps_n(t, o, 0);
            t.answer_targets(P0, &[pl(P2)]);
            taps_n(t, c, 1);
            offered(t, &[pl(P0), pl(P1), pl(P2)]);
            t.graveyard(P0, "Sokka's Sword Training");
            mills(t, &[0, 0, 3], &[]);
            t.g.untap(c);
            stacked(t, 0, "it became untapped");
            // Each time.
            t.answer_targets(P0, &[pl(P1)]);
            taps_n(t, c, 1);
            mills(t, &[0, 3, 0], &[]);
        }),
        // "Trample. Whenever this creature enters or attacks, mill five cards. You may put a
        // creature card and/or a land card from among them into your hand."
        ("Sludge Titan", |t, n| {
            cr!("603.6a", "508.3a", "701.17a", "701.17c", "608.2d");
            t.graveyard(P0, "Hill Giant");
            t.graveyard(P0, "Swamp");
            let lib = [
                "Grizzly Bears",
                "Shock",
                "Forest",
                "Island",
                "Memnite",
                "Plains",
            ];
            let v = stack_library(t, P0, &lib);
            let c = came(t, n);
            let mill = |to: &[&str]| -> Vec<String> {
                let z = |c: &&str| if to.contains(c) { "H0" } else { "G0" };
                lib[..5]
                    .iter()
                    .map(|c| format!("{c}@L0 -> {}", z(c)))
                    .collect()
            };
            for take in [&[0, 3][..], &[4], &[2], &[]] {
                let f = &mut fork(t);
                let ids: Vec<ObjectId> = take.iter().map(|i| v[*i]).collect();
                f.answer_choose_moved(P0, &objs(&ids));
                let took: Vec<&str> = take.iter().map(|i| lib[*i]).collect();
                let w = mill(&took);
                res(f, &w.iter().map(|x| x.as_str()).collect::<Vec<_>>());
            }
            chose_among(
                &{
                    let mut f = fork_answered(t);
                    f.resolve_all();
                    f
                },
                P0,
                (0, 2),
                &["Forest", "Grizzly Bears", "Island", "Memnite"],
            );
            t.resolve_all();
            let b = t.battlefield(P0, "Jedit Ojanen");
            next_main(t, P0);
            attack_n(&mut fork(t), &[b], 0);
            attack_n(t, &[c, b], 1);
        }),
        // "Deathtouch. Whenever this creature enters or attacks, mill two cards, then incubate X,
        // where X is the number of creature cards in your graveyard."
        ("Blight Titan", |t, n| {
            cr!("603.6a", "508.3a", "701.17a", "701.53a");
            for k in ["Hill Giant", "Shock", "Forest"] {
                t.graveyard(P0, k);
                t.graveyard(P1, "Hill Giant");
            }
            stack_library(t, P0, &["Memnite", "Grizzly Bears", "Hill Giant"]);
            let c = came(t, n);
            res(
                t,
                &[
                    "Memnite@L0 -> G0",
                    "Grizzly Bears@L0 -> G0",
                    "new Incubator Token@0",
                ],
            );
            let i = all_tokens(t, P0)[0];
            assert_eq!(n1(t, i), 3);
            t.lands(P0, "Wastes", 2);
            act(t, P0, i, "transform", &[]).expect("{2}: Transform this token.");
            t.resolve_all();
            assert_eq!(t.pt(i), (3, 3));
            let b = t.battlefield(P0, "Grizzly Bears");
            next_main(t, P0);
            attack_n(&mut fork(t), &[b], 0);
            attack_n(t, &[c, b], 1);
            mills(t, &[2], &["new Incubator Token@0"]);
            let new = *all_tokens(t, P0).last().expect("a token");
            assert_eq!((n1(t, new), all_tokens(t, P0).len()), (3, 2));
        }),
        // "Whenever Ultimecia enters or attacks, surveil 2."
        (
            "Ultimecia, Time Sorceress // Ultimecia, Omnipotent",
            |t, n| {
                cr!("603.6a", "508.3a", "701.25a");
                let c = came(t, n);
                sees(t, Surveil, 2, &[]);
                let b = t.battlefield(P0, "Jedit Ojanen");
                next_main(t, P0);
                attack_n(&mut fork(t), &[b], 0);
                attack_n(t, &[c, b], 1);
                sees(t, Surveil, 2, &[]);
            },
        ),
    ]);
}
