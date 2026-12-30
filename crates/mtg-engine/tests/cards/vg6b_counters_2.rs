//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger on spells, draws
//! and crimes, on attacks, blocks and combat damage, or on this permanent or another, and that
//! put, remove, double or count counters other than +1/+1 counters; each alone keeping a
//! round-trip card from being verified.

use super::vg6b_common::*;

/// `p`'s experience counters.
fn experience(t: &TestGame, p: PlayerId) -> u32 {
    t.g.player(p).counter("experience")
}

#[test]
fn a_spell_a_crime_a_draw_or_a_sacrificed_clue() {
    cr!("603.2", "122.1");
    cases(&[
        // "Whenever you cast a spell during an opponent's turn, put a -1/-1 counter on up to one
        // target creature."
        ("Nightmare Sower", |_, n| {
            cr!("601.2i", "115.1d", "122.1a");
            let t = &mut TestGame::new(3);
            let s = t.battlefield(P0, n);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Jace Beleren");
            casts(t, P0, "Reach Through Mists", &[], 0);
            for (p, at, k) in [(P1, a, 1), (P2, b, 1)] {
                jump(t, p);
                casts(t, p, "Reach Through Mists", &[], 0);
                aim(t, at);
                casts(t, P0, "Reach Through Mists", &[], k);
                only_targets_of(t, (0, 1), &[s, a, b]);
            }
            assert_eq!(cs(t, "-1/-1", [a, b, s]), [1, 1, 0]);
            assert_eq!(pts(t, [a, b, s]), [(2, 2), (2, 2), (2, 3)]);
            t.answer_targets(P0, &[]);
            casts(t, P0, "Reach Through Mists", &[], 1);
            assert_eq!(cs(t, "-1/-1", [a, b, s]), [1, 1, 0]);
            unasked(t);
        }),
        // "Magecraft — Whenever you cast or copy an instant or sorcery spell, put a book counter on
        // this artifact."
        ("Spell Satchel", |t, n| {
            cr!("601.2i", "707.10", "207.2c");
            ruling!(
                "Spell Satchel",
                "If an effect creates a copy of an instant or sorcery spell, this will also cause"
            );
            let e = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Sol Ring");
            casts(t, P0, "Divination", &[], 1);
            casts(t, P0, "Reach Through Mists", &[], 1);
            assert_eq!(cs(t, "book", [e, other]), [2, 0]);
            no_magecraft(t);
            // P1's spell, copied by P0: one counter for the Twincast, one for the copy.
            let theirs = cast_n(t, P1, "Reach Through Mists", &[], 0);
            cast_n(t, P0, "Twincast", &[obj(theirs)], 1);
            t.resolve();
            t.resolve();
            stacked(t, 3, "P0 copied a spell");
            t.resolve_all();
            assert_eq!(t.counters(e, "book"), 4);
            // P1 copies P0's spell.
            let mine = cast_n(t, P0, "Reach Through Mists", &[], 1);
            t.resolve();
            cast_n(t, P1, "Twincast", &[obj(mine)], 0);
            t.resolve();
            stacked(t, 2, "P1 copied a spell");
            t.resolve_all();
            assert_eq!(cs(t, "book", [e, other]), [5, 0]);
            // P0 copies a sorcery spell, in an opponent's turn, and a creature spell.
            jump(t, P1);
            let theirs = cast_n(t, P1, "Divination", &[], 0);
            cast_n(t, P0, "Twincast", &[obj(theirs)], 1);
            t.resolve();
            t.resolve();
            stacked(t, 3, "P0 copied a sorcery spell");
            t.resolve_all();
            jump(t, P0);
            let mine = cast_n(t, P0, "Grizzly Bears", &[], 0);
            cast_n(t, P0, "Double Major", &[obj(mine)], 1);
            t.resolve();
            t.resolve();
            stacked(t, 2, "P0 copied a creature spell");
            t.resolve_all();
            assert_eq!(cs(t, "book", [e, other]), [8, 0]);
            unasked(t);
        }),
        // "Whenever you commit a crime, put a loot counter on this artifact. This ability triggers
        // only once each turn."
        ("Bandit's Haul", |t, n| {
            cr!("700.13", "603.2h");
            ruling!(
                "Bandit's Haul",
                "The spell or ability that constituted a crime doesn't have to have resolved yet"
            );
            let e = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Sol Ring");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            casts(t, P0, "Shock", &[obj(mine)], 0);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Shock", &[pl(P0)], 0);
            cast_n(t, P0, "Shock", &[obj(theirs)], 1);
            t.resolve();
            assert_eq!((t.stack_len(), t.counters(e, "loot")), (1, 1));
            t.resolve_all();
            casts(t, P0, "Shock", &[pl(P1)], 0);
            next_main(t, P1);
            casts(t, P0, "Shock", &[pl(P1)], 1);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            assert_eq!(cs(t, "loot", [e, other]), [2, 0]);
            unasked(t);
        }),
        // "Seek out — Whenever you draw your second card each turn, double the number of each kind
        // of counter on target artifact or creature you control."
        ("Chief Miles O'Brien", |t, n| {
            cr!("701.10e", "603.3d");
            ruling!(
                "Chief Miles O'Brien",
                "doesn't need to have been under your control when the first card is drawn"
            );
            let ring = t.battlefield(P0, "Sol Ring");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.battlefield(P0, "Glorious Anthem");
            for x in [ring, bears, theirs] {
                put(t, x, "charge", 3);
                put(t, x, "stun", 1);
            }
            draws_n(t, P0, 1, 0);
            let o = t.battlefield(P0, n);
            aim(t, ring);
            draws_n(t, P0, 1, 1);
            only_targets(t, &[ring, bears, o]);
            let all = [ring, bears, theirs, o];
            assert_eq!(cs(t, "charge", all), [6, 3, 3, 0]);
            assert_eq!(cs(t, "stun", all), [2, 1, 1, 0]);
            draws_n(t, P0, 1, 0);
            draws_n(t, P1, 2, 0);
            // In an opponent's turn.
            next_main(t, P1);
            aim(t, bears);
            draws_n(t, P0, 3, 1);
            assert_eq!(cs(t, "charge", all), [6, 6, 3, 0]);
            unasked(t);
        }),
        // "Whenever you sacrifice a Clue, target opponent gets two poison counters."
        ("Persuasive Interrogators", |_, n| {
            cr!("701.21a", "122.1f", "603.3d");
            ruling!(
                "Persuasive Interrogators",
                "trigger whenever you sacrifice a Clue for any reason"
            );
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            for p in [P0, P0, P0, P1] {
                jump(t, p);
                cast_resolve(t, p, "Thraben Inspector", &[]);
            }
            jump(t, P0);
            let clues = all_tokens(t, P0);
            let theirs = all_tokens(t, P1)[0];
            let ring = t.battlefield(P0, "Sol Ring");
            sacs(t, P0, ring, 0);
            sacs(t, P1, theirs, 0);
            dying(t, clues[0], 0);
            t.answer_targets(P0, &[pl(P2)]);
            sacs(t, P0, clues[1], 1);
            let c = target_choices(t, P0).pop().unwrap();
            assert!(exactly(&c, &[pl(P1), pl(P2)]));
            assert_eq!(super::vg4h_common::bounds(t), (1, 1));
            assert_eq!([P0, P1, P2].map(|p| poison(t, p)), [0, 0, 2]);
            // For its own ability.
            t.lands(P0, "Wastes", 2);
            t.answer_targets(P0, &[pl(P1)]);
            act(t, P0, clues[2], "draw a card", &[]).unwrap();
            stacked(t, 2, "the Clue was sacrificed");
            t.resolve_all();
            assert_eq!([P0, P1, P2].map(|p| poison(t, p)), [0, 2, 2]);
            // A Clue that isn't a token.
            ruling!(
                "Persuasive Interrogators",
                "it means any Clue artifact, not just a Clue artifact token"
            );
            let w = t.battlefield(P0, "Wrench");
            t.answer_targets(P0, &[pl(P1)]);
            sacs(t, P0, w, 1);
            assert_eq!([P0, P1, P2].map(|p| poison(t, p)), [0, 4, 2]);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_attacks_and_counters_count() {
    cr!("508.1m", "603.2", "122.1");
    cases(&[
        // "Corrupted — Whenever this creature attacks, if an opponent has three or more poison
        // counters, creatures you control get +1/+1 until end of turn."
        ("Incisor Glider", |_, n| {
            cr!("603.4", "122.1f", "611.2c", "514.2");
            let t = &mut TestGame::new(3);
            let g = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foe = t.battlefield(P1, "Hill Giant");
            for (p, k) in [(P0, 5), (P1, 2), (P2, 2)] {
                put_on_player(t, p, "poison", k);
            }
            attack_as(t, &[(g, pl(P1))], 0);
            end_combat(t);
            next_main(t, P0);
            put_on_player(t, P2, "poison", 2);
            attack_as(t, &[(bears, pl(P1))], 0);
            end_combat(t);
            untap(t, bears);
            t.set_step(P0, Step::PrecombatMain);
            attack_as(t, &[(g, pl(P1))], 1);
            t.resolve_all();
            assert_eq!(pts(t, [g, bears]), [(2, 4), (3, 3)], "four counters");
            again(t, g);
            t.g.player_mut(P2).counters.insert("poison".into(), 3);
            attack_as(t, &[(g, pl(P1))], 1);
            // No opponent has three any more.
            let mut f = fork(t);
            f.g.player_mut(P2).counters.insert("poison".into(), 2);
            f.resolve_all();
            assert_eq!(pts(&f, [g, bears]), [(2, 4), (3, 3)]);
            t.resolve_all();
            let late = t.battlefield(P0, "Grizzly Bears");
            t.g.recompute();
            assert_eq!(pts(t, [late, foe]), [(2, 2), (3, 3)]);
            let x: [(ObjectId, _, _, &[K]); 2] =
                [(g, (3, 5), (1, 3), &[]), (bears, (4, 4), (2, 2), &[])];
            wear_off(t, &x);
            unasked(t);
        }),
        // "Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the number
        // of permanents you control with oil counters on them."
        ("Kuldotha Cackler", |t, n| {
            cr!("608.2h", "611.2a", "514.2");
            let c = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let [r1, r2, r3] = ["Sol Ring"; 3].map(|x| t.battlefield(P0, x));
            let land = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Sol Ring");
            attacks(t, &[c], 1);
            assert_eq!(t.pt(c), (2, 3), "X is 0");
            again(t, c);
            for (x, kind, k) in [
                (r1, "oil", 4),
                (r2, "oil", 1),
                (land, "oil", 1),
                (r3, "charge", 1),
                (theirs, "oil", 1),
            ] {
                put(t, x, kind, k);
            }
            attack_n(t, &[c, bears], 1);
            // Counted as the ability resolves, and only then.
            put(t, bears, "oil", 1);
            t.resolve_all();
            put(t, r3, "oil", 1);
            assert_eq!(pts(t, [c, bears]), [(6, 3), (2, 2)]);
            wears_off(t, c, (6, 3), (2, 3), &[]);
            next_main(t, P0);
            attacks(t, &[bears], 0);
            assert_eq!(t.pt(c), (2, 3));
            unasked(t);
        }),
        // "Double strike. Whenever this creature attacks, put a double strike counter on another
        // target attacking creature."
        ("Avenging Huntbonder", |t, n| {
            cr!("122.1b", "702.4b", "603.3d");
            let h = t.battlefield(P0, n);
            let [a, b, idle] =
                ["Grizzly Bears", "Alpine Watchdog", "Runeclaw Bear"].map(|x| t.battlefield(P0, x));
            t.battlefield(P1, "Grizzly Bears");
            tap(t, idle);
            aim(t, a);
            attacks(t, &[h, a, b], 1);
            only_targets(t, &[a, b]);
            let all = [h, a, b, idle];
            assert_eq!(cs(t, "double strike", all), [0, 1, 0, 0]);
            assert_eq!(have(t, K::DoubleStrike, all), [true, true, false, false]);
            end_combat(t);
            assert_eq!(lives(t), [20, 20 - 6 - 4 - 2]);
            next_main(t, P0);
            attacks(t, &[a, b], 0);
            assert!(kw(t, a, K::DoubleStrike), "the counter stays");
            unasked(t);
        }),
        // "Genestealer's Kiss — Whenever this creature attacks, put an infection counter on target
        // creature defending player controls."
        ("Genestealer Patriarch", |_, n| {
            cr!("508.5", "802.2a", "603.3d");
            let t = &mut TestGame::new(3);
            let g = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let one = t.battlefield(P1, "Craw Wurm");
            let [a, b] = ["Hill Giant", "Grizzly Bears"].map(|x| t.battlefield(P2, x));
            let jace = t.battlefield(P2, "Jace Beleren");
            aim(t, a);
            attack_as(t, &[(g, pl(P2)), (mine, pl(P1))], 1);
            only_targets(t, &[a, b]);
            t.resolve_all();
            assert_eq!(cs(t, "infection", [a, b, one, mine, g]), [1, 0, 0, 0, 0]);
            again(t, g);
            aim(t, b);
            attack_as(t, &[(g, obj(jace))], 1);
            only_targets(t, &[a, b]);
            t.resolve_all();
            assert_eq!(cs(t, "infection", [a, b, one, mine, g]), [1, 1, 0, 0, 0]);
            end_combat(t);
            next_main(t, P0);
            attack_as(t, &[(mine, pl(P2))], 0);
            unasked(t);
        }),
        // "Whenever this creature attacks, put three stun counters on it and draw three cards."
        ("Ambling Stormshell", |t, n| {
            cr!("122.1d", "121.2", "502.3");
            let s = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[s, bears], 1);
            let old = have_now(t);
            t.resolve_all();
            assert_eq!(cs(t, "stun", [s, bears]), [3, 0]);
            assert_eq!(change(t, &old), [[0, 3, -3, 0], [0; 4]]);
            next_main(t, P0);
            assert_eq!((t.counters(s, "stun"), tapped(t, s)), (2, true));
            attacks(t, &[bears], 0);
            again(t, s);
            attacks(t, &[s], 1);
            assert_eq!(t.counters(s, "stun"), 5);
            unasked(t);
        }),
        // "Whenever Marchesa attacks, remove all counters from up to one target permanent."
        ("Invasion of Fiora // Marchesa, Resolute Monarch", |t, n| {
            cr!("115.1d");
            let m = back_face(t, P0, n);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            let land = t.battlefield(P1, "Forest");
            let anthem = t.battlefield(P0, "Glorious Anthem");
            let jace = t.battlefield(P1, "Jace Beleren");
            for x in [mine, ring, land] {
                put(t, x, "charge", 2);
                put(t, x, "stun", 5);
            }
            put_on_player(t, P1, "poison", 1);
            aim(t, ring);
            attacks(t, &[m], 1);
            only_targets_of(t, (0, 1), &[m, mine, ring, land, anthem, jace]);
            let all = [mine, ring, land, jace];
            assert_eq!(cs(t, "charge", all), [2, 0, 2, 0]);
            assert_eq!(cs(t, "stun", all), [5, 0, 5, 0]);
            assert_eq!((t.counters(jace, "loyalty"), poison(t, P1)), (3, 1));
            again(t, m);
            t.answer_targets(P0, &[]);
            attacks(t, &[m], 1);
            assert_eq!(cs(t, "charge", all), [2, 0, 2, 0]);
            again(t, m);
            attacks(t, &[mine], 0);
            unasked(t);
        }),
        // "Whenever Grim Reaper attacks, you may pay {3}{B}. When you do, return target creature
        // card from your graveyard to the battlefield tapped and attacking with a finality counter
        // on it."
        ("Grim Reaper, Lethal Legionnaire", |t, n| {
            cr!("603.12", "508.4", "122.1h", "118.12");
            let r = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let [a, b] = ["Hill Giant", "Craw Wurm"].map(|x| t.graveyard(P0, x));
            t.graveyard(P0, "Sol Ring");
            t.graveyard(P1, "Hill Giant");
            t.lands(P0, "Wastes", 2);
            let s = t.battlefield(P0, "Swamp");
            t.lands(P1, "Swamp", 4);
            may(t, true);
            attacks(t, &[r, bears], 1);
            t.clear_answers();
            assert_eq!(aimed(t), 0, "{{2}}{{B}} isn't enough");
            again(t, r);
            t.battlefield(P0, "Wastes");
            may(t, false);
            attacks(t, &[r], 1);
            assert_eq!((aimed(t), tapped(t, s)), (0, false));
            again(t, r);
            may(t, true);
            aim(t, a);
            attack_n(t, &[r], 1);
            assert_eq!(aimed(t), 0, "no target yet");
            t.resolve();
            stacked(t, 1, "the cost was paid");
            only_targets(t, &[a, b]);
            assert!(tapped(t, s));
            t.resolve_all();
            let x = t.g.current(a);
            assert!(t.on_battlefield(x) && tapped(t, x) && t.g.is_attacking(x));
            assert_eq!((whose(t, x), t.counters(x, "finality")), (P0, 1));
            assert_eq!(t.zone(b), Zone::Graveyard(P0));
            let life = t.life(P1);
            end_combat(t);
            assert_eq!(life - t.life(P1), 6);
            next_main(t, P0);
            attacks(t, &[bears], 0);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "Whenever this creature enters or attacks, put a slime counter on up to one other target
        // creature. Non-Horror creatures with slime counters on them lose all abilities and have
        // base power and toughness 2/2."
        ("Sludge Monster", |t, n| {
            cr!("603.6a", "115.1d", "613.1f");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Serra Angel");
            t.battlefield(P0, "Sol Ring");
            aim(t, theirs);
            let s = enters(t, P0, n, 1);
            only_targets_of(t, (0, 1), &[mine, theirs]);
            assert_eq!(cs(t, "slime", [mine, theirs, s]), [0, 1, 0]);
            assert_eq!((t.pt(theirs), kw(t, theirs, K::Flying)), ((2, 2), false));
            t.g.objects[s.0 as usize].summoning_sick = false;
            aim(t, mine);
            attacks(t, &[s], 1);
            only_targets_of(t, (0, 1), &[mine, theirs]);
            assert_eq!(cs(t, "slime", [mine, theirs, s]), [1, 1, 0]);
            end_combat(t);
            next_main(t, P0);
            attacks(t, &[mine], 0);
            end_combat(t);
            t.answer_targets(P0, &[]);
            enters(t, P0, n, 1);
            assert_eq!(cs(t, "slime", [mine, theirs, s]), [1, 1, 0]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_is_blocked_tapped_or_targeted() {
    cr!("603.2", "603.2e", "122.1");
    cases(&[
        // "Whenever this creature becomes blocked by a creature, put a -1/-1 counter on that
        // creature."
        ("Quagmire Lamprey", |t, n| {
            cr!("509.3d", "122.1a");
            let l = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let [a, b, c, d] = ["Hill Giant"; 4].map(|x| t.battlefield(P1, x));
            attack_n(t, &[l, bears], 0);
            block_n(t, &[(a, l), (b, l), (c, bears)], 2);
            t.resolve_all();
            assert_eq!(cs(t, "-1/-1", [a, b, c, d]), [1, 1, 0, 0]);
            assert_eq!(pts(t, [a, b, c, d]), [(2, 2), (2, 2), (3, 3), (3, 3)]);
            assert_eq!(cs(t, "-1/-1", [l, bears]), [0, 0]);
            end_combat(t);
            unasked(t);
            // Unblocked, and blocking.
            let t = &mut TestGame::new(2);
            let l = t.battlefield(P0, n);
            let foe = t.battlefield(P1, "Hill Giant");
            attack_n(t, &[l], 0);
            t.advance_to(P0, Step::DeclareBlockers);
            stacked(t, 0, "it wasn't blocked");
            end_combat(t);
            next_main(t, P1);
            untap(t, l);
            attack_n(t, &[foe], 0);
            block_n(t, &[(l, foe)], 0);
            assert_eq!(t.counters(foe, "-1/-1"), 0);
            unasked(t);
        }),
        // "Corrupted — Whenever this artifact becomes tapped, each opponent who has three or more
        // poison counters loses 1 life."
        ("Phyrexian Atlas", |_, n| {
            cr!("122.1f", "119.3", "701.26a");
            let t = &mut TestGame::new(4);
            let a = t.battlefield(P0, n);
            let ring = t.battlefield(P0, "Sol Ring");
            for (p, k) in [(P0, 5), (P1, 3), (P2, 2), (P3, 4)] {
                put_on_player(t, p, "poison", k);
            }
            t.g.tap(ring);
            stacked(t, 0, "another artifact");
            act(t, P0, a, "add one mana", &[]).unwrap();
            stacked(t, 1, "it was tapped for mana");
            t.resolve_all();
            assert_eq!(lives(t), [20, 19, 20, 19]);
            t.g.tap(a);
            stacked(t, 0, "already tapped");
            t.g.untap(a);
            stacked(t, 0, "untapped");
            t.g.tap(a);
            stacked(t, 1, "tapped again");
            t.resolve_all();
            assert_eq!(lives(t), [20, 18, 20, 18]);
            unasked(t);
        }),
        // "Whenever this creature becomes the target of a spell or ability, put a -1/-1 counter on
        // it."
        ("Segmented Wurm", |t, n| {
            cr!("115.1", "122.1a");
            let w = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            casts(t, P0, "Giant Growth", &[obj(w)], 1);
            assert_eq!((t.counters(w, "-1/-1"), t.pt(w)), (1, (7, 7)));
            casts(t, P1, "Giant Growth", &[obj(w)], 1);
            casts(t, P1, "Giant Growth", &[obj(bears)], 0);
            let s = t.battlefield(P1, "Prodigal Sorcerer");
            act(t, P1, s, "1 damage", &[obj(w)]).unwrap();
            stacked(t, 2, "an ability targets it");
            // Above the ability that targets it.
            t.resolve();
            assert_eq!((cs(t, "-1/-1", [w, bears]), damage(t, w)), ([3, 0], 0));
            t.resolve_all();
            untap(t, s);
            act(t, P1, s, "1 damage", &[pl(P0)]).unwrap();
            stacked(t, 1, "its controller is the target");
            unasked(t);
        }),
        // "Whenever this creature enters or becomes tapped, tap up to one target creature and put a
        // stun counter on it."
        ("Champions of the Shoal", |t, n| {
            cr!("603.6a", "115.1d", "122.1d");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            aim(t, theirs);
            let c = enters(t, P0, n, 1);
            only_targets_of(t, (0, 1), &[mine, theirs, c]);
            let all = [mine, theirs, c];
            assert_eq!(cs(t, "stun", all), [0, 1, 0]);
            assert_eq!(all.map(|x| tapped(t, x)), [false, true, false]);
            t.g.objects[c.0 as usize].summoning_sick = false;
            aim(t, theirs);
            attacks(t, &[c], 1);
            assert_eq!(cs(t, "stun", all), [0, 2, 0]);
            end_combat(t);
            t.g.tap(mine);
            stacked(t, 0, "another creature was tapped");
            t.answer_targets(P0, &[]);
            t.g.untap(c);
            t.g.tap(c);
            stacked(t, 1, "it was tapped");
            t.resolve_all();
            assert_eq!(cs(t, "stun", all), [0, 2, 0]);
            enters(t, P0, "Memnite", 0);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_deals_combat_damage_to_a_player() {
    cr!("510.2", "603.2", "122.1");
    cases(&[
        // "Whenever this creature deals combat damage to a player, they get four rad counters."
        ("Glowing One", |_, n| {
            cr!("122.1i");
            let t = &mut TestGame::new(3);
            let g = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P1, "Kraken Hatchling");
            strikes(t, P2, &[bears], 0);
            again(t, g);
            strikes(t, P2, &[g], 1);
            t.resolve_all();
            let rad = |t: &TestGame| [P0, P1, P2].map(|p| t.g.player(p).counter("rad"));
            assert_eq!(rad(t), [0, 0, 4]);
            end_combat(t);
            pings_n(t, g, pl(P1), 0);
            untap(t, g);
            t.set_step(P0, Step::PrecombatMain);
            blocked_quietly(t, g, wall);
            hits_you(t, g, 1);
            t.resolve_all();
            assert_eq!(rad(t), [4, 0, 4]);
            unasked(t);
        }),
        // "I. AM. TALKING! — Whenever The Eleventh Doctor deals combat damage to a player, you may
        // exile a card from your hand with a number of time counters on it equal to its mana value.
        // If it doesn't have suspend, it gains suspend."
        ("The Eleventh Doctor", |t, n| {
            cr!("702.62a", "702.62c", "202.3");
            ruling!(
                "The Eleventh Doctor",
                "Cards exiled with suspend are exiled face up"
            );
            let d = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let wall = t.battlefield(P1, "Kraken Hatchling");
            let [a, b] = ["Hill Giant", "Rift Bolt"].map(|x| t.hand(P0, x));
            let theirs = t.hand(P1, "Hill Giant");
            strikes(t, P1, &[bears], 0);
            again(t, d);
            strikes(t, P1, &[d], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(a)]);
            t.resolve_all();
            let c = last_offered(t);
            assert!(exactly(&c, &[obj(a), obj(b)]));
            assert_eq!((choice_bounds(t), last_asked(t)), ((1, 1), P0));
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [1, 0]);
            assert_eq!(t.zone(a), Zone::Exile);
            let x = t.g.current(a);
            assert_eq!((t.counters(x, "time"), instances(t, x, K::Suspend)), (4, 1));
            assert!(!t.obj(x).face_down);
            assert_eq!(
                [b, theirs].map(|c| t.zone(c)),
                [Zone::Hand(P0), Zone::Hand(P1)]
            );
            end_combat(t);
            // Its suspend works; a card with suspend gains no other.
            next_main(t, P0);
            assert_eq!(t.counters(x, "time"), 3);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            strikes(t, P1, &[d], 1);
            t.resolve_all();
            let y = t.g.current(b);
            assert_eq!(t.zone(y), Zone::Exile);
            assert_eq!((t.counters(y, "time"), instances(t, y, K::Suspend)), (3, 1));
            end_combat(t);
            // Declined; blocked; noncombat damage.
            next_main(t, P0);
            let hand = hand_ids(t, P0);
            assert!(!hand.is_empty());
            may(t, false);
            strikes(t, P1, &[d], 1);
            t.resolve_all();
            assert_eq!(hand_ids(t, P0), hand);
            end_combat(t);
            pings_n(t, d, pl(P1), 0);
            next_main(t, P0);
            blocked_quietly(t, d, wall);
            // It keeps suspend without the Doctor.
            let c = t.hand(P0, "Craw Wurm");
            hits_you(t, d, 1);
            may(t, true);
            t.answer_choose(P0, &[obj(c)]);
            t.resolve_all();
            vanish(t, d);
            next_main(t, P0);
            next_main(t, P0);
            let c = t.g.current(c);
            assert_eq!((t.counters(c, "time"), instances(t, c, K::Suspend)), (4, 1));
            assert_eq!(asked_yes(t, P1), 0);
        }),
        // "Whenever Hapatra deals combat damage to a player, you may put a -1/-1 counter on target
        // creature. Whenever you put one or more -1/-1 counters on a creature, create a 1/1 green
        // Snake creature token with deathtouch."
        ("Hapatra, Vizier of Poisons", |t, n| {
            cr!("603.5", "122.1a", "603.3d");
            let h = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foe = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            strikes(t, P1, &[bears], 0);
            again(t, h);
            aim(t, foe);
            strikes(t, P1, &[h], 1);
            only_targets(t, &[h, bears, foe]);
            may(t, true);
            t.resolve_all();
            assert_eq!(cs(t, "-1/-1", [h, bears, foe]), [0, 0, 1]);
            assert_eq!(t.pt(foe), (2, 2));
            assert_eq!(all_tokens(t, P0).len(), 1);
            end_combat(t);
            next_main(t, P0);
            aim(t, foe);
            may(t, false);
            strikes(t, P1, &[h], 1);
            t.resolve_all();
            assert_eq!(t.counters(foe, "-1/-1"), 1);
            end_combat(t);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            pings_n(t, h, pl(P1), 0);
            next_main(t, P0);
            aim(t, bears);
            hits_you(t, h, 1);
            may(t, true);
            t.resolve_all();
            assert_eq!(t.counters(bears, "-1/-1"), 1);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            next_main(t, P0);
            blocked_quietly(t, h, foe);
        }),
        // "Whenever U.S.S. Reliant enters or deals combat damage to a player, return target creature
        // card with mana value 4 or less from your graveyard to the battlefield with a finality
        // counter on it."
        ("U.S.S. Reliant, From Hell's Heart", |t, n| {
            cr!("603.6a", "202.3", "122.1h", "603.3d");
            let [a, b, big] =
                ["Hill Giant", "Grizzly Bears", "Air Elemental"].map(|x| t.graveyard(P0, x));
            t.graveyard(P0, "Sol Ring");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            aim(t, a);
            let r = enters(t, P0, n, 1);
            only_targets(t, &[a, b]);
            assert!(t.on_battlefield(a) && !tapped(t, a));
            assert_eq!((whose(t, a), t.counters(a, "finality")), (P0, 1));
            enters(t, P0, "Sol Ring", 0);
            put(t, r, "charge", 10);
            next_main(t, P0);
            let a = t.g.current(a);
            assert!(t.obj(r).is_creature());
            strikes(t, P1, &[a], 0);
            again(t, r);
            aim(t, b);
            strikes(t, P1, &[r], 1);
            only_targets(t, &[b]);
            t.resolve_all();
            assert_eq!((t.on_battlefield(b), t.counters(b, "finality")), (true, 1));
            assert!(!t.g.is_attacking(t.g.current(b)));
            assert_eq!(t.zone(big), Zone::Graveyard(P0));
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1));
            end_combat(t);
            let c = t.graveyard(P0, "Grizzly Bears");
            pings_n(t, r, pl(P1), 0);
            let bird = t.battlefield(P1, "Storm Crow");
            next_main(t, P0);
            blocked_quietly(t, r, bird);
            hits_you(t, r, 1);
            t.resolve_all();
            assert_eq!((t.on_battlefield(c), whose(t, c)), (true, P0));
            unasked(t);
        }),
    ]);
}

#[test]
fn it_enters_or_attacks_and_a_card_is_suspended() {
    cr!("603.6a", "508.1m", "122.1");
    cases(&[
        // "Whenever Kang Prime enters or attacks, exile cards from the top of your library until
        // you exile a nonland card. Put two time counters on that card. If it doesn't have suspend,
        // it gains suspend."
        ("Kang Prime", |t, n| {
            cr!("702.62a", "608.2c");
            let [z, y, x] = ["Sol Ring", "Hill Giant", "Forest"].map(|c| t.library_top(P0, c));
            let old = have_now(t);
            let k = enters(t, P0, n, 1);
            assert_eq!(change(t, &old), [[0, 0, -2, 0], [0; 4]]);
            assert_eq!([x, y].map(|c| t.zone(c)), [Zone::Exile; 2]);
            assert_eq!(cs(t, "time", [x, y, z]), [0, 2, 0]);
            assert_eq!(instances(t, t.g.current(y), K::Suspend), 1);
            assert_eq!(instances(t, t.g.current(x), K::Suspend), 0);
            assert_eq!(t.zone(z), Zone::Library(P0));
            unasked(t);
            // Two upkeeps later it's cast, Kang Prime or no.
            let mut f = fork(t);
            vanish(&mut f, k);
            next_main(&mut f, P0);
            may(&mut f, true);
            next_main(&mut f, P0);
            assert!(f.on_battlefield(y) && kw(&f, f.g.current(y), K::Haste));
            next_main(t, P0);
            assert_eq!(t.counters(y, "time"), 1);
            let bolt = t.library_top(P0, "Rift Bolt");
            attacks(t, &[k], 1);
            assert_eq!(t.counters(bolt, "time"), 2);
            assert_eq!(instances(t, t.g.current(bolt), K::Suspend), 1);
            end_combat(t);
            may(t, true);
            next_main(t, P0);
            assert!(t.on_battlefield(y));
            let y = t.g.current(y);
            assert!(kw(t, y, K::Haste));
            attacks(t, &[y], 0);
            enters(t, P0, "Memnite", 0);
            jump(t, P1);
            vanish(t, k);
            let old = have_now(t);
            t.library_top(P0, "Shock");
            enters(t, P0, n, 1);
            assert_eq!(change(t, &old), [[0; 4]; 2]);
        }),
    ]);
}

#[test]
fn it_or_another_enters_or_dies() {
    cr!("603.2", "122.1");
    cases(&[
        // "Whenever this artifact or another artifact you control enters, put a charge counter on
        // this artifact."
        ("Dragonspark Reactor", |t, n| {
            cr!("603.6a");
            let r = enters(t, P0, n, 1);
            assert_eq!(t.counters(r, "charge"), 1);
            let ring = enters(t, P0, "Sol Ring", 1);
            enters(t, P0, "Memnite", 1);
            assert_eq!(cs(t, "charge", [r, ring]), [3, 0]);
            enters(t, P1, "Sol Ring", 0);
            enters(t, P0, "Grizzly Bears", 0);
            jump(t, P1);
            enters(t, P0, "Sol Ring", 1);
            assert_eq!(cs(t, "charge", [r, ring]), [4, 0]);
            unasked(t);
        }),
        // "Flying. Whenever this creature or another Bird you control enters, exile up to one target
        // creature you control without flying. Return it to the battlefield under its owner's
        // control with a flying counter on it at the beginning of the next end step."
        ("Salvation Swan", |t, n| {
            cr!("603.7a", "603.7c", "122.1b", "400.7", "111.7");
            ruling!(
                "Salvation Swan",
                "If a token is exiled this way, it will cease to exist and won't return"
            );
            let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Craw Wurm");
            give(t, theirs, P0);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            put(t, a, "charge", 1);
            aim(t, a);
            enters(t, P0, n, 1);
            only_targets_of(t, (0, 1), &[a, b, theirs]);
            assert_eq!(t.zone(a), Zone::Exile);
            aim(t, theirs);
            enters(t, P0, "Suntail Hawk", 1);
            only_targets_of(t, (0, 1), &[b, theirs]);
            assert_eq!(t.zone(theirs), Zone::Exile);
            let s = soldiers(t, P0)[0];
            aim(t, s);
            enters(t, P0, "Suntail Hawk", 1);
            t.answer_targets(P0, &[]);
            enters(t, P0, "Suntail Hawk", 1);
            enters(t, P1, "Suntail Hawk", 0);
            enters(t, P0, "Memnite", 0);
            assert!(t.on_battlefield(b));
            at(t, P0, Step::PostcombatMain);
            assert_eq!([a, theirs].map(|x| t.zone(x)), [Zone::Exile; 2]);
            at(t, P0, Step::End);
            assert_eq!([a, theirs].map(|x| whose(t, x)), [P0, P1]);
            for x in [a, theirs] {
                assert!(t.on_battlefield(x) && kw(t, x, K::Flying) && !tapped(t, x));
            }
            assert_eq!(cs(t, "flying", [a, theirs, b]), [1, 1, 0]);
            assert_eq!(t.counters(a, "charge"), 0);
            assert_eq!(all_tokens(t, P0).len(), 1);
            next_main(t, P1);
            aim(t, b);
            enters(t, P0, "Suntail Hawk", 1);
            assert_eq!(t.zone(b), Zone::Exile);
            at(t, P1, Step::End);
            assert_eq!((t.on_battlefield(b), t.counters(b, "flying")), (true, 1));
            unasked(t);
        }),
        // "Whenever Azlask or another colorless creature you control dies, you get an experience
        // counter."
        ("Azlask, the Swelling Scourge", |t, n| {
            cr!("603.6c", "603.10a", "105.2c");
            let a = t.battlefield(P0, n);
            let [m, bears, ring, drone] =
                ["Memnite", "Grizzly Bears", "Sol Ring", "Vestige of Emrakul"]
                    .map(|x| t.battlefield(P0, x));
            let foe = t.battlefield(P1, "Memnite");
            dying(t, m, 1);
            dying(t, bears, 0);
            dying(t, ring, 0);
            dying(t, foe, 0);
            assert_eq!([P0, P1].map(|p| experience(t, p)), [1, 0]);
            // Both at the same time.
            t.g.destroy_all(vec![a, drone], None, false);
            stacked(t, 2, "it and another died");
            t.resolve_all();
            assert_eq!([P0, P1].map(|p| experience(t, p)), [3, 0]);
            let a = t.battlefield(P0, n);
            let m = t.battlefield(P0, "Memnite");
            jump(t, P1);
            dying(t, m, 1);
            assert_eq!([P0, P1].map(|p| experience(t, p)), [4, 0]);
            goes(t, a, Zone::Exile, 0);
            unasked(t);
        }),
        // "Constellation — Whenever this enchantment or another enchantment you control enters, put
        // a blessing counter on this enchantment. Creatures you control get +1/+1 for each blessing
        // counter on this enchantment."
        ("Boon of the Spirit Realm", |t, n| {
            cr!("603.6a", "207.2c");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let b = enters(t, P0, n, 1);
            assert_eq!((t.counters(b, "blessing"), t.pt(bears)), (1, (3, 3)));
            let e = enters(t, P0, "Intangible Virtue", 1);
            assert_eq!(cs(t, "blessing", [b, e]), [2, 0]);
            assert_eq!(t.pt(bears), (4, 4));
            enters(t, P1, "Intangible Virtue", 0);
            enters(t, P0, "Sol Ring", 0);
            jump(t, P1);
            enters(t, P0, "Glorious Anthem", 1);
            assert_eq!(cs(t, "blessing", [b, e]), [3, 0]);
            unasked(t);
        }),
    ]);
}
