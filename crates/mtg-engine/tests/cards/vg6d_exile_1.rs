//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger at the beginning
//! of a step, as a spell is cast, or as a permanent enters, attacks or dies, and exile
//! something, each alone keeping a round-trip card from being verified. Each case counts what
//! triggers for the event and its near misses, checks exactly which targets were offered, and
//! lists everything that changes in the game as the ability resolves (`vg6d_common::res`).

use super::vg6d_common::*;

/// What a graveyard gets in these cases: a creature, an artifact, an instant and a land card.
struct Yard {
    giant: ObjectId,
    ring: ObjectId,
    shock: ObjectId,
    land: ObjectId,
}

fn yard(t: &mut TestGame, p: PlayerId) -> Yard {
    Yard {
        giant: t.graveyard(p, "Hill Giant"),
        ring: t.graveyard(p, "Sol Ring"),
        shock: t.graveyard(p, "Shock"),
        land: t.graveyard(p, "Forest"),
    }
}

impl Yard {
    fn all(&self) -> Vec<Entity> {
        objs(&[self.giant, self.ring, self.shock, self.land])
    }
}

#[test]
fn at_the_beginning_of_a_step_exile() {
    cr!("503.1a", "603.2b");
    cases(&[
        // "At the beginning of combat on your turn, return up to one target artifact or creature
        // card from your graveyard to the battlefield. It gains haste. Exile it at the beginning
        // of the next end step."
        (
            "Ayara, Widow of the Realm // Ayara, Furnace Queen",
            |t, n| {
                cr!("603.7b", "603.7c", "702.10b");
                let ayara = back_face(t, P0, n);
                let (a, _) = (yard(t, P0), yard(t, P1));
                t.graveyard(P0, "Honor of the Pure");
                let mut f = fork(t);
                aim(t, a.giant);
                trigger_at(t, P0, Step::BeginningOfCombat, 1);
                offered_n(t, (0, 1), &objs(&[a.giant, a.ring]));
                res(t, &["Hill Giant@G0 -> B0"]);
                assert!(kw(t, a.giant, K::Haste));
                hasty_and_exiled_only_there(t, ayara, a.giant);
                {
                    // A second combat phase in the turn.
                    let f = &mut fork(t);
                    jump(f, P0);
                    aim(f, a.ring);
                    trigger_at(f, P0, Step::BeginningOfCombat, 1);
                    res(f, &["Sol Ring@G0 -> B0"]);
                }
                until_end_of(t, P0, &["Hill Giant@0 -> X"]);
                quiet(t, P1, Step::BeginningOfCombat);
                aim(t, a.ring);
                trigger_at(t, P0, Step::BeginningOfCombat, 1);
                res(t, &["Sol Ring@G0 -> B0"]);
                assert!(kw(t, a.ring, K::Haste));
                until_end_of(t, P0, &["Sol Ring@0 -> X"]);
                f.answer_targets(P0, &[]);
                trigger_at(&mut f, P0, Step::BeginningOfCombat, 1);
                res(&mut f, &[]);
            },
        ),
        // "When this enchantment enters, search your library for up to five land cards that have
        // different names, exile them, then shuffle. At the beginning of your end step, choose a
        // card at random exiled with this enchantment and put it onto the battlefield tapped."
        ("Omenpath Journey", |t, n| {
            ruling!(
                "Omenpath Journey",
                "You may search your library for only one land card and exile it, if you like."
            );
            let l = ["Island", "Taiga", "Mountain"].map(|c| t.library_top(P0, c));
            t.library_top(P0, "Shock");
            t.exile(P0, "Forest");
            let j = enters_n(t, n, 1);
            t.answer_choose(P0, &objs(&l));
            res(
                t,
                &[
                    "Island@L0 -> X",
                    "Taiga@L0 -> X",
                    "Mountain@L0 -> X",
                    "P0 shuffles",
                ],
            );
            let choices = entity_choices(t, P0).len();
            let one = |t: &mut TestGame, left: usize| {
                let s = snap(t);
                t.resolve_all();
                let v = s.changes(t);
                let new: Vec<_> = l
                    .iter()
                    .filter(|c| v == [format!("{}@X -> B0 tapped", t.obj_now(**c).chars.name)])
                    .collect();
                assert_eq!(new.len(), 1, "one of them: {v:?}");
                let out = l.iter().filter(|c| t.zone(**c) == Zone::Exile).count();
                assert_eq!(out, left);
            };
            for left in [2, 1, 0] {
                trigger_at(t, P0, Step::End, 1);
                {
                    // P1's enchantment by then, P0's ability all the same.
                    let f = &mut fork(t);
                    f.g.obj_mut(j).owner = P1;
                    give(f, j, P1);
                    one(f, left);
                }
                one(t, left);
                quiet(t, P1, Step::End);
            }
            trigger_at(t, P0, Step::End, 1);
            res(t, &[]);
            assert_eq!(entity_choices(t, P0).len(), choices, "at random");
        }),
        // "At the beginning of your upkeep, target opponent may exile a card from their
        // graveyard. If that player doesn't, you may draw a card."
        ("Gravestorm", |_, n| {
            cr!("118.3", "118.12", "608.2d");
            let t = &mut TestGame::new(3);
            t.battlefield(P0, n);
            yard(t, P0);
            let b = yard(t, P1);
            quiet(t, P1, Step::Upkeep);
            t.answer_targets(P0, &[pl(P1)]);
            trigger_at(t, P0, Step::Upkeep, 1);
            offered(t, &[pl(P1), pl(P2)]);
            // P1 does.
            let f = &mut fork(t);
            f.answer_choose(P1, &[obj(b.shock)]);
            res_who(f, &[(P1, true)], &["Shock@G1 -> X"]);
            chose(f, P1, (1, 1), &b.all());
            // P1 doesn't, or P2 can't.
            let draw = ["Filler@L0 -> H0"];
            let f = &mut fork(t);
            res_who(f, &[(P1, false), (P0, true)], &draw);
            res_who(t, &[(P1, false), (P0, false)], &[]);
            next_main(t, P0);
            t.answer_targets(P0, &[pl(P2)]);
            trigger_at(t, P0, Step::Upkeep, 1);
            res_who(t, &[(P0, true)], &draw);
        }),
        // "Hideaway 5. At the beginning of your upkeep, you may mill three cards. Then if there
        // are twenty or more cards in your graveyard, you may play the exiled card without
        // paying its mana cost."
        ("Cemetery Tampering", |t, n| {
            cr!("702.75a", "701.17a", "118.9");
            let bears = t.library_top(P0, "Grizzly Bears");
            enters_n(t, n, 1);
            t.answer_choose(P0, &[obj(bears)]);
            t.resolve_all();
            assert_eq!(t.zone(bears), Zone::Exile);
            t.exile(P0, "Hill Giant");
            quiet(t, P1, Step::Upkeep);
            for _ in 0..16 {
                t.graveyard(P0, "Forest");
            }
            for _ in 0..30 {
                t.graveyard(P1, "Forest");
            }
            trigger_at(t, P0, Step::Upkeep, 1);
            let mills = "3x Filler@L0 -> G0";
            // 16 and 3 are 19; 17 and 3 are 20.
            let f = &mut fork(t);
            res_may(f, true, &[mills]);
            t.graveyard(P0, "Forest");
            let f = &mut fork(t);
            res_yes(f, &[true, true], &[mills, "?@X -> B0"]);
            let f = &mut fork(t);
            res_yes(f, &[true, false], &[mills]);
            let f = &mut fork(t);
            res_may(f, false, &[]);
            // Twenty and more already.
            for _ in 0..5 {
                t.graveyard(P0, "Forest");
            }
            res_yes(t, &[false, true], &["?@X -> B0"]);
            assert_eq!(t.obj_now(bears).chars.name, "Grizzly Bears");
        }),
        // "I — Exile target artifact, enchantment, or tapped creature an opponent controls."
        ("Summon: Yojimbo", |t, n| {
            cr!("715.2b", "715.3a");
            ruling!(
                "Summon: Yojimbo",
                "As a Saga enters, its controller puts a lore counter on it."
            );
            ruling!("Summon: Yojimbo", "Once a chapter ability has triggered, the ability on the stack won't be affected if the Saga gains or loses counters, or if it leaves the battlefield.");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            for x in [a.bear, g, b.land, b.jace] {
                tap(t, x);
            }
            // (Artifacts: a tapped and an untapped one.)
            let stone = t.battlefield(P1, "Mind Stone");
            aim(t, g);
            let s = enters_n(t, n, 1);
            offered(t, &objs(&[b.ring, stone, b.seal, g]));
            let mut f = fork(t);
            res(t, &["Hill Giant@1 -> X"]);
            let mut left = fork(&f);
            vanish(&mut left, s);
            res(&mut left, &["Hill Giant@1 -> X"]);
            // Untapped it's an illegal target.
            untap(&mut f, g);
            res(&mut f, &[]);
            vanish(t, s);
            aim(t, b.ring);
            enters_n(t, n, 1);
            res(t, &["Sol Ring@1 -> X"]);
            aim(t, b.seal);
            enters_n(t, n, 1);
            res(t, &["Seal of Cleansing@1 -> X"]);
        }),
        // "III — Put all creature cards from all graveyards onto the battlefield under your
        // control. Exile this Saga, then return it to the battlefield (front face up)."
        ("Sheoldred // The True Scriptures", |_, n| {
            cr!("715.2b", "110.2a", "712.11");
            let t = &mut TestGame::new(3);
            let s = back_face(t, P0, n);
            for p in [P0, P1, P2] {
                yard(t, p);
            }
            t.graveyard(P1, "Darksteel Myr");
            t.battlefield(P1, "Grizzly Bears");
            t.exile(P1, "Grizzly Bears");
            t.hand(P0, "Grizzly Bears");
            lore(t, s, 2);
            jump(t, P1);
            trigger_at(t, P0, Step::PrecombatMain, 1);
            let all = [
                "Hill Giant@G0 -> B0",
                "Hill Giant@G1 -> B0",
                "Hill Giant@G2 -> B0",
                "Darksteel Myr@G1 -> B0",
            ];
            // The Saga is gone.
            let f = &mut fork(t);
            vanish(f, s);
            res(f, &all);
            // It's P1's card (and P1 controls it by the time the ability resolves): it returns
            // under P0's control all the same.
            for back in [false, true] {
                let f = &mut fork(t);
                f.g.obj_mut(s).owner = P1;
                if back {
                    give(f, s, P1);
                }
                let saga = format!("The True Scriptures@{} -> B0", u8::from(back));
                res1(f, &[&all[..], &[saga.as_str()]].concat());
                assert_eq!(f.obj_now(s).chars.name, "Sheoldred");
            }
            res1(t, &[&all[..], &["The True Scriptures@0 -> B0"]].concat());
            assert_eq!(t.obj_now(s).chars.name, "Sheoldred");
        }),
        // "Visit — Return target creature card from your graveyard to the battlefield. It gains
        // haste. Exile it at the beginning of your next end step."
        ("Haunted House", |t, n| {
            cr!("702.159a", "701.52a", "603.7b", "603.7c", "702.10b");
            let h = t.battlefield(P0, n);
            let wurm = t.graveyard(P0, "Craw Wurm");
            let (a, _) = (yard(t, P0), yard(t, P1));
            let roll = |t: &mut TestGame, p: PlayerId, r: u32, n: usize| {
                t.g.dice.loaded.push_back(r);
                mtg_engine::variants::roll_to_visit(&mut t.g, p);
                t.g.flush_events();
                stacked(t, n, "a roll to visit");
            };
            roll(t, P0, 1, 0);
            roll(t, P1, 6, 0);
            // (In P1's turn.)
            jump(t, P1);
            aim(t, a.giant);
            roll(t, P0, 6, 1);
            offered(t, &objs(&[a.giant, wurm]));
            res(t, &["Hill Giant@G0 -> B0"]);
            assert!(kw(t, a.giant, K::Haste));
            {
                // A second visit in the turn.
                let f = &mut fork(t);
                aim(f, wurm);
                roll(f, P0, 6, 1);
                res(f, &["Craw Wurm@G0 -> B0"]);
            }
            quiet(t, P1, Step::End);
            next_main(t, P0);
            vanish(t, h);
            assert!(kw(t, a.giant, K::Haste));
            hasty_and_exiled_only_there(t, h, a.giant);
            until_end_of(t, P0, &["Hill Giant@0 -> X"]);
        }),
    ]);
}

#[test]
fn casting_cycling_or_dying_exiles() {
    cr!("603.2", "603.3d");
    cases(&[
        // "Whenever this creature attacks, choose one — • Discard a card. If you do, draw a
        // card. • Exile up to one target card from a graveyard."
        ("Territorial Kavu", |t, n| {
            cr!("508.3a", "700.2b", "701.9b");
            t.battlefield(P0, "Taiga");
            let k = t.battlefield(P0, n);
            let w = twin(t, k);
            attack_n(t, &[w], 0);
            fresh(t);
            let (a, b) = (yard(t, P0), yard(t, P1));
            empty_hand(t, P0);
            let cs = [t.hand(P0, "Shock"), t.hand(P0, "Forest")];
            t.hand(P1, "Shock");
            for yes in [true, false] {
                let f = &mut fork(t);
                modes(f, &[1]);
                f.answer_targets(P0, if yes { objs(&[b.shock]) } else { vec![] }.as_slice());
                attack_n(f, &[k], 1);
                assert_eq!(last_modes(f), (vec![0, 1], 1, 1));
                offered_n(f, (0, 1), &[a.all(), b.all()].concat());
                res(f, if yes { &["Shock@G1 -> X"] } else { &[] });
            }
            let f = &mut fork(t);
            for c in cs {
                f.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            }
            modes(f, &[0]);
            attack_n(f, &[k], 1);
            res(f, &[]);
            modes(t, &[0]);
            attack_n(t, &[k], 1);
            p0_picks_modes(t);
            t.answer_choose(P0, &[obj(cs[1])]);
            res(t, &["Forest@H0 -> G0", "Filler@L0 -> H0"]);
            chose(t, P0, (1, 1), &objs(&cs));
        }),
        // "When this creature enters, choose one — • Exile target card from a graveyard. •
        // Surveil 1."
        ("Dominion Assault Force", |t, n| {
            cr!("700.2b", "701.25a");
            came_mode(t, n, 1, &[], &[1]);
            let c = top(t, P0);
            t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![c]));
            res(t, &["Filler@L0 -> G0"]);
            assert_eq!(surveils(t), [1]);
            assert!(only_p0_looks(t));
            let c = t.g.current(c);
            let (a, b) = (yard(t, P0), yard(t, P1));
            came_mode(t, n, 0, &[obj(b.land)], &[0, 1]);
            offered(t, &[a.all(), b.all(), vec![obj(c)]].concat());
            res(t, &["Forest@G1 -> X"]);
        }),
        // "When you cast this spell, exile target artifact, enchantment, or land."
        ("World Breaker", |t, n| {
            cr!("601.2i", "701.6a");
            zoo(t, P0);
            let b = zoo(t, P1);
            casts(t, P0, "Craw Wurm", &[], 0);
            enters(t, P0, n, 0);
            for (at, want) in [
                (b.land, "Forest@1 -> X"),
                (b.ring, "Sol Ring@1 -> X"),
                (b.seal, "Seal of Cleansing@1 -> X"),
            ] {
                let f = &mut fork(t);
                aim(f, at);
                cast_n(f, P0, n, &[], 1);
                offered(
                    f,
                    &all(f, |o| {
                        o.is(CardType::Artifact)
                            || o.is(CardType::Enchantment)
                            || o.is(CardType::Land)
                    }),
                );
                res1(f, &[want]);
                stacked(f, 1, "the spell");
            }
            // The spell is countered in response.
            aim(t, b.land);
            let c = cast_n(t, P0, n, &[], 1);
            // (Not another spell, a colorless one with flash, while this one is on the stack.)
            cast_n(&mut fork(t), P0, "Shimmer Myr", &[], 0);
            cast_n(t, P1, "Counterspell", &[obj(c)], 0);
            t.resolve();
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            stacked(t, 1, "the ability");
            res(t, &["Forest@1 -> X"]);
        }),
        // "When you cast this spell, you may put a card an opponent owns from exile into that
        // player's graveyard. If you do, you gain 5 life."
        ("Ruin Processor", |_, n| {
            cr!("118.3", "118.11", "118.12", "601.2i");
            ruling!("Ruin Processor", "you can still put an exiled card into its opponent's graveyard. The card becomes a new object and remains in exile.");
            let t = &mut TestGame::new(3);
            t.exile(P0, "Shock");
            let (b, c) = (t.exile(P1, "Shock"), t.exile(P2, "Forest"));
            t.graveyard(P1, "Hill Giant");
            casts(t, P0, "Craw Wurm", &[], 0);
            enters(t, P0, n, 0);
            cast_n(t, P0, n, &[], 1);
            assert_eq!(aimed(t), 0, "no target");
            // (Not another spell, a colorless one with flash, while this one is on the stack.)
            cast_n(&mut fork(t), P0, "Shimmer Myr", &[], 0);
            // "If a card would be put into an opponent's graveyard from anywhere, exile it
            // instead."
            let f = &mut fork(t);
            f.battlefield(P0, "Leyline of the Void");
            f.answer_choose(P0, &[obj(c)]);
            res1_may(f, true, &["Forest@X -> X", "P0 life +5"]);
            let f = &mut fork(t);
            res1_may(f, false, &[]);
            let f = &mut fork(t);
            f.answer_choose(P0, &[obj(c)]);
            res1_may(f, true, &["Forest@X -> G2", "P0 life +5"]);
            chose(f, P0, (1, 1), &objs(&[b, c]));
            // There's no such card.
            for x in [b, c] {
                moves_only(t, x, Zone::Hand(P1));
            }
            res1(t, &[]);
        }),
        // "Cycling {5}{G}{W}{U}. When you cycle this card, exile up to two target attacking
        // creatures."
        ("Resounding Silence", |t, n| {
            cr!("702.29c", "508.1k");
            ruling!("Resounding Silence", "When you cycle this card, first the cycling ability goes on the stack, then the triggered ability goes on the stack on top of it. The triggered ability will resolve before you draw a card from the cycling ability.");
            ruling!("Resounding Silence", "You can cycle this card even if there are no legal targets for the triggered ability.");
            ruling!("Resounding Silence", "If the triggered ability doesn't resolve (because, for example, it has been countered, or all of its targets have become illegal), the cycling ability will still resolve, and you'll draw a card.");
            discards_plainly(t, n);
            t.graveyard(P0, n);
            cycle(t, "Barkhide Mauler", &["Wastes", "Wastes"]);
            stacked(t, 1, "another card was cycled");
            t.resolve_all();
            let cost = [
                "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Forest", "Plains", "Island",
            ];
            // No creature attacks: it triggers without a legal choice but none.
            {
                let f = &mut fork(t);
                cycle(f, n, &cost);
                res(f, &["Filler@L0 -> H0"]);
            }
            let (g, w) = (
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P1, "Craw Wurm"),
            );
            let v = ["Hill Giant", "Grizzly Bears", "Serra Angel"].map(|c| t.battlefield(P1, c));
            next_main(t, P1);
            attack_n(t, &v, 0);
            // The Angel (vigilance) is untapped, and two that don't attack are tapped.
            tap(t, g);
            tap(t, w);
            assert!(!tapped(t, v[2]));
            let mut f = fork(t);
            f.answer_targets(P0, &[]);
            t.answer_targets(P0, &objs(&v[..2]));
            cycle(t, n, &cost);
            stacked(t, 2, "cycling, and one ability above it");
            offered_n(t, (0, 2), &objs(&v));
            let mut gone = fork(t);
            res1(t, &["Hill Giant@1 -> X", "Grizzly Bears@1 -> X"]);
            res(t, &["Filler@L0 -> H0"]);
            for x in &v[..2] {
                vanish(&mut gone, *x);
            }
            res(&mut gone, &["Filler@L0 -> H0"]);
            cycle(&mut f, n, &cost);
            res(&mut f, &["Filler@L0 -> H0"]);
            assert_eq!(bounds(&f), (0, 2));
        }),
        // "When Chancellor Gorkon dies, exile up to two target creatures."
        ("Chancellor Gorkon", |t, n| {
            cr!("700.4", "603.10a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            let c = t.battlefield(P0, n);
            let w = twin(t, c);
            dying(t, w, 0);
            goes(&mut fork(t), c, Zone::Exile, 0);
            for (at, want) in [
                (
                    vec![a.bear, g],
                    vec!["Grizzly Bears@0 -> X", "Hill Giant@1 -> X"],
                ),
                (vec![g], vec!["Hill Giant@1 -> X"]),
                (vec![], vec![]),
            ] {
                let f = &mut fork(t);
                f.answer_targets(P0, &objs(&at));
                die_n(f, c, 1);
                offered_n(f, (0, 2), &objs(&[a.bear, b.bear, g]));
                res(f, &want);
            }
        }),
        // "When this creature dies, you may exile it. If you do, put another target card from
        // your graveyard on top of your library."
        ("Cavalier of Thorns", |t, n| {
            cr!("118.3", "118.12", "700.4", "603.10a", "115.1d");
            let (a, _) = (yard(t, P0), yard(t, P1));
            let c = t.battlefield(P0, n);
            let o = t.battlefield(P0, "Memnite");
            for x in [twin(t, c), o] {
                dying(t, x, 0);
            }
            goes(&mut fork(t), c, Zone::Exile, 0);
            aim(t, a.shock);
            {
                // P1's Cavalier, which P0 controls.
                let f = &mut fork_answered(t);
                f.g.obj_mut(c).owner = P1;
                die_n(f, c, 1);
                let want = ["Cavalier of Thorns@G1 -> X", "Shock@G0 -> L0 top"];
                res_may(f, true, &want);
            }
            die_n(t, c, 1);
            let o = t.g.current(o);
            offered(t, &[a.all(), vec![obj(o)]].concat());
            let f = &mut fork(t);
            res_may(f, false, &[]);
            let f = &mut fork(t);
            res_may(
                f,
                true,
                &["Cavalier of Thorns@G0 -> X", "Shock@G0 -> L0 top"],
            );
            // It isn't there any more.
            moves_only(t, c, Zone::Hand(P0));
            res(t, &[]);
        }),
        // "When this creature dies, you may exile it. If you do, shuffle all creature cards from
        // your graveyard into your library."
        ("Rooting Kavu", |t, n| {
            cr!("118.3", "118.12", "700.4", "603.10a", "701.24a");
            yard(t, P0);
            yard(t, P1);
            t.graveyard(P0, "Memnite");
            let c = t.battlefield(P0, n);
            for o in [twin(t, c), t.battlefield(P0, "Ornithopter")] {
                dying(t, o, 0);
            }
            goes(&mut fork(t), c, Zone::Exile, 0);
            let mine = [
                "Hill Giant@G0 -> L0",
                "Memnite@G0 -> L0",
                "Ornithopter@G0 -> L0",
                "P0 shuffles",
            ];
            {
                // P1's Kavu, which P0 controls.
                let f = &mut fork(t);
                f.g.obj_mut(c).owner = P1;
                die_n(f, c, 1);
                res_may(f, true, &[&mine[..], &["Rooting Kavu@G1 -> X"]].concat());
            }
            die_n(t, c, 1);
            let f = &mut fork(t);
            res_may(f, false, &[]);
            let f = &mut fork(t);
            res_may(f, true, &[&mine[..], &["Rooting Kavu@G0 -> X"]].concat());
            moves_only(t, c, Zone::Hand(P0));
            res(t, &[]);
        }),
    ]);
}

#[test]
fn it_enters_and_exiles_for_good() {
    cr!("603.6a", "603.3d");
    cases(&[
        // "Exile Cannon — When this creature enters from a graveyard, exile up to one target
        // nonland permanent."
        ("Canoptek Tomb Sentinel", |t, n| {
            cr!("702.84a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let c = enters(t, P0, n, 0);
            vanish(t, c);
            let h = t.hand(P0, n);
            put_in(t, h, 0);
            vanish(t, h);
            let m = t.graveyard(P0, "Memnite");
            put_in(t, m, 0);
            let g = t.graveyard(P0, n);
            let mut f = fork(t);
            aim(t, b.jace);
            let c = put_in(t, g, 1);
            let m = t.g.current(m);
            let of = |z: &Zoo| vec![z.bear, z.ring, z.seal, z.jace];
            offered_n(t, (0, 1), &objs(&[of(&a), of(&b), vec![c, m]].concat()));
            res(t, &["Jace Beleren@1 -> X"]);
            let other = t.graveyard(P0, "Ornithopter");
            put_in(t, other, 0);
            // Unearthed.
            f.lands(P0, "Wastes", 7);
            f.answer_targets(P0, &[]);
            act(&mut f, P0, g, "unearth", &[]).expect("unearth");
            f.resolve();
            stacked(&mut f, 1, "it was unearthed");
            res(&mut f, &[]);
        }),
        // "When this creature enters or dies, exile target permanent."
        ("Ashen Rider", |t, n| {
            cr!("700.4", "603.10a");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let c = came_at(t, n, &[obj(b.land)]);
            let of = |z: &Zoo| vec![z.bear, z.ring, z.seal, z.land, z.jace];
            let both = [of(&a), of(&b)].concat();
            offered(t, &objs(&[both.clone(), vec![c]].concat()));
            res(t, &["Forest@1 -> X"]);
            goes(&mut fork(t), c, Zone::Exile, 0);
            let w = twin(t, c);
            dying(t, w, 0);
            aim(t, b.seal);
            die_n(t, c, 1);
            let left: Vec<_> = both.into_iter().filter(|x| *x != b.land).collect();
            offered(t, &objs(&left));
            res(t, &["Seal of Cleansing@1 -> X"]);
        }),
        // "When this creature enters, exile target green or white creature an opponent controls.
        // When this creature leaves the battlefield, return the exiled card to the battlefield
        // under its owner's control."
        ("Slithery Stalker", |t, n| {
            cr!("105.2", "607.2a");
            zoo(t, P0);
            let b = zoo(t, P1);
            let v = ["Savannah Lions", "Watchwolf"].map(|c| t.battlefield(P1, c));
            t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Memnite");
            // P1 controls P0's Watchwolf.
            let w = t.battlefield(P0, "Watchwolf");
            give(t, w, P1);
            let c = came_at(t, n, &[obj(w)]);
            offered(t, &objs(&[b.bear, v[0], v[1], w]));
            {
                // It left before that: its other ability resolves first, and returns nothing.
                let f = &mut fork(t);
                vanish(f, c);
                stacked(f, 2, "it left the battlefield");
                res1(f, &[]);
                res(f, &["Watchwolf@1 -> X"]);
            }
            res(t, &["Watchwolf@1 -> X"]);
            t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            stacked(t, 1, "it left the battlefield");
            res(t, &["Watchwolf@X -> B0"]);
        }),
        // "Converge — When this creature enters, exile target nonland permanent an opponent
        // controls with mana value less than or equal to the number of colors of mana spent to
        // cast this creature."
        ("Sundering Archaic", |t, n| {
            cr!("601.2h", "707.10", "118.9");
            ruling!("Sundering Archaic", "Colorless is not a color.");
            ruling!("Sundering Archaic", "If a spell with a converge ability is copied, no mana was spent to cast the copy, so the number of colors of mana spent to cast the spell will be zero.");
            ruling!(
                "Sundering Archaic",
                "then the number of colors spent to cast it will be zero"
            );
            zoo(t, P0);
            let b = zoo(t, P1);
            let o = t.battlefield(P1, "Ornithopter");
            t.battlefield(P1, "Trained Armodon");
            // Two colors, in three mana; and none.
            for (mana, of) in [
                (
                    [
                        ManaType::R,
                        ManaType::R,
                        ManaType::U,
                        ManaType::C,
                        ManaType::C,
                        ManaType::C,
                    ],
                    vec![b.bear, b.ring, b.seal, o],
                ),
                ([ManaType::C; 6], vec![o]),
            ] {
                let f = &mut fork(t);
                let c = f.hand(P0, n);
                for m in mana {
                    f.g.player_mut(P0).mana_pool.add_type(m, 1);
                }
                f.cast(P0, c).go();
                stacked(f, 1, "the spell");
                aim(f, of[0]);
                f.resolve();
                stacked(f, 1, "it entered");
                offered(f, &objs(&of));
                let was = format!("{}@1 -> X", f.obj(of[0]).chars.name);
                res(f, &[&was]);
            }
            // A copy of the spell, cast for three colors.
            let f = &mut fork(t);
            let c = f.hand(P0, n);
            for m in [ManaType::R, ManaType::U, ManaType::B] {
                f.g.player_mut(P0).mana_pool.add_type(m, 2);
            }
            let c = f.cast(P0, c).go();
            cast_n(f, P0, "Double Major", &[obj(c)], 0);
            f.resolve();
            aim(f, o);
            f.resolve();
            stacked(f, 2, "the spell, and the token's ability");
            offered(f, &[obj(o)]);
            res1(f, &["Ornithopter@1 -> X"]);
            aim(f, b.bear);
            f.resolve();
            let armodon = f.named_on_battlefield("Trained Armodon")[0];
            offered(f, &objs(&[b.bear, b.ring, b.seal, b.jace, armodon]));
            // Cast without paying its mana cost.
            let f = &mut fork(t);
            f.battlefield(P0, "Omniscience");
            let c = f.hand(P0, n);
            f.cast(P0, c).method(CastMethod::Free).go();
            aim(f, o);
            f.resolve();
            offered(f, &[obj(o)]);
            came_at(t, n, &[obj(o)]);
            offered(t, &[obj(o)]);
        }),
        // "When this creature enters, exile up to two target artifacts and/or enchantments."
        ("Angel of the Ruins", |t, n| {
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            for (at, want) in [
                (
                    vec![b.ring, b.seal],
                    vec!["Sol Ring@1 -> X", "Seal of Cleansing@1 -> X"],
                ),
                (vec![a.ring], vec!["Sol Ring@0 -> X"]),
                (vec![], vec![]),
            ] {
                let f = &mut fork(t);
                f.answer_targets(P0, &objs(&at));
                let c = came(f, n);
                offered_n(f, (0, 2), &objs(&[a.ring, a.seal, b.ring, b.seal, c]));
                res(f, &want);
            }
        }),
        // "When this creature enters, exile up to one target card from a graveyard. If a
        // creature card was exiled this way, each opponent loses 2 life and you gain 2 life."
        ("Diregraf Scavenger", |_, n| {
            cr!("119.3");
            let t = &mut TestGame::new(3);
            let (a, b) = (yard(t, P0), yard(t, P1));
            let of = [a.all(), b.all()].concat();
            let lose = ["P0 life +2", "P1 life -2", "P2 life -2"];
            for (at, want) in [
                (vec![b.giant], [&["Hill Giant@G1 -> X"][..], &lose].concat()),
                (vec![b.shock], vec!["Shock@G1 -> X"]),
                (vec![], vec![]),
            ] {
                let f = &mut fork(t);
                f.answer_targets(P0, &objs(&at));
                came(f, n);
                offered_n(f, (0, 1), &of);
                res(f, &want);
            }
        }),
        // "When this creature enters, exile up to two target cards from a single graveyard. If at
        // least one creature card was exiled this way, each opponent loses 2 life and you gain 2
        // life."
        ("Soul-Shackled Zombie", |_, n| {
            cr!("119.3", "601.2c");
            let t = &mut TestGame::new(3);
            let (a, b) = (yard(t, P0), yard(t, P1));
            let m = t.graveyard(P1, "Memnite");
            let of = [a.all(), b.all(), objs(&[m])].concat();
            let lose = ["P0 life +2", "P1 life -2", "P2 life -2"];
            for (at, want) in [
                (
                    vec![b.giant, b.shock],
                    [&["Hill Giant@G1 -> X", "Shock@G1 -> X"][..], &lose].concat(),
                ),
                (
                    vec![b.giant, m],
                    [&["Hill Giant@G1 -> X", "Memnite@G1 -> X"][..], &lose].concat(),
                ),
                (
                    vec![b.land, b.shock],
                    vec!["Forest@G1 -> X", "Shock@G1 -> X"],
                ),
                (vec![a.ring], vec!["Sol Ring@G0 -> X"]),
                (vec![], vec![]),
            ] {
                let f = &mut fork(t);
                f.answer_targets(P0, &objs(&at));
                came(f, n);
                offered_n(f, (0, 2), &of);
                res(f, &want);
            }
            {
                // The creature card left before: none was exiled this way.
                let f = &mut fork(t);
                f.answer_targets(P0, &objs(&[b.giant, b.shock]));
                came(f, n);
                moves_only(f, b.giant, Zone::Hand(P1));
                res(f, &["Shock@G1 -> X"]);
            }
            // Not cards of two graveyards.
            t.answer_targets(P0, &objs(&[a.shock, b.shock]));
            came(t, n);
            t.resolve_all();
            assert!(t.zone(a.shock) != Zone::Exile || t.zone(b.shock) != Zone::Exile);
        }),
        // "When this creature enters, exile up to one target card from a graveyard. Target
        // creature you control connives."
        ("Mechanical Mobster", |t, n| {
            cr!("701.50a", "601.2c", "608.2b");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let (y, z) = (yard(t, P0), yard(t, P1));
            let c = came_at(t, n, &[obj(z.shock), obj(a.bear)]);
            nth_offer(t, 1, (0, 1), &[y.all(), z.all()].concat());
            nth_offer(t, 0, (1, 1), &objs(&[a.bear, c]));
            let new = t.library_top(P0, "Divination");
            let l = t.hand(P0, "Forest");
            {
                // The creature left before: it doesn't connive (CR 608.2b).
                let f = &mut fork(t);
                vanish(f, a.bear);
                res(f, &["Shock@G1 -> X"]);
            }
            let mut f = fork(t);
            t.answer_choose_moved(P0, &[obj(new)]);
            res(
                t,
                &[
                    "Shock@G1 -> X",
                    "Divination@L0 -> G0",
                    "Grizzly Bears@0 +1/+1=1",
                    "Grizzly Bears@0 3/3",
                ],
            );
            // A land card is discarded.
            f.answer_choose(P0, &[obj(l)]);
            let want = ["Shock@G1 -> X", "Divination@L0 -> H0", "Forest@H0 -> G0"];
            res(&mut f, &want);
            assert!(t.on_battlefield(b.bear));
            let t = &mut TestGame::new(2);
            let g = t.battlefield(P0, "Hill Giant");
            t.answer_targets(P0, &[]);
            came_at(t, n, &[obj(g)]);
            res(
                t,
                &[
                    "Filler@L0 -> G0",
                    "Hill Giant@0 +1/+1=1",
                    "Hill Giant@0 4/4",
                ],
            );
        }),
        // "When this creature enters, look at target opponent's hand. You may choose a nonland
        // card from it. If you do, that player exiles that card, then draws a card."
        ("Salt Vampire", |_, n| {
            cr!("701.20e", "121.1");
            let t = &mut TestGame::new(3);
            for p in [P0, P1, P2] {
                t.hand(p, "Forest");
                t.hand(p, "Hill Giant");
            }
            let s = t.hand(P2, "Shock");
            came_at(t, n, &[pl(P2)]);
            offered(t, &[pl(P1), pl(P2)]);
            let f = &mut fork(t);
            f.answer_choose(P0, &[]);
            res(f, &[]);
            only_asked_p0(f);
            // There's no nonland card.
            let f = &mut fork(t);
            for c in f.g.player(P2).hand.clone() {
                if !f.obj(c).is(CardType::Land) {
                    f.g.move_object(c, Zone::Library(P2), MoveCause::Effect, None);
                }
            }
            res(f, &[]);
            assert_eq!(f.hand_size(P2), 1);
            t.answer_choose(P0, &[obj(s)]);
            res(t, &["Shock@H2 -> X", "Filler@L2 -> H2"]);
            only_asked_p0(t);
            let of = entity_choices(t, P0).pop().expect("P0 chooses");
            assert_eq!(of.len(), 2, "not the Forest");
            assert_eq!(choice_bounds(t), (0, 1), "a card");
            assert!(t
                .g
                .log
                .iter()
                .any(|l| l.text.contains("P0 looks at P2's hand")));
            assert!(!t
                .g
                .log
                .iter()
                .any(|l| l.text.contains("looks at P1's hand")));
            assert_eq!(t.hand_size(P2), 3);
            assert!(!was_revealed(t, s), "P0 only looks");
            let of = names(t, &of);
            assert_eq!(of, ["Hill Giant", "Shock"]);
        }),
    ]);
}

#[test]
fn it_enters_and_exiles_for_a_while() {
    cr!("603.6a", "603.3d");
    cases(&[
        // "When this enchantment enters and at the beginning of your end step, you may pay
        // {1}{W}. When you do, exile target creature you control, then return that card to the
        // battlefield under its owner's control."
        ("Quantum Entanglement", |t, n| {
            cr!("603.12", "400.7");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            tap(t, a.land);
            tap(t, a.ring);
            let c = t.battlefield(P1, "Hill Giant");
            give(t, c, P0);
            t.lands(P0, "Plains", 3);
            {
                // P0 pays as it enters, and again in the end step of the same turn.
                let f = &mut fork(t);
                enters_n(f, n, 1);
                aim(f, a.bear);
                res1_may(f, true, &["2x Plains@0 tapped"]);
                res(f, &["Grizzly Bears@0 -> B0"]);
                f.lands(P0, "Plains", 1);
                trigger_at(f, P0, Step::End, 1);
                aim(f, c);
                res1_may(f, true, &["2x Plains@0 tapped"]);
                res(f, &["Hill Giant@0 -> B1"]);
            }
            came(t, n);
            assert_eq!(aimed(t), 0, "no target yet");
            let mut f = fork(t);
            res_may(&mut f, false, &[]);
            assert_eq!((aimed(&f), untapped(&f, P0, "Plains")), (0, 3));
            quiet(&mut f, P1, Step::End);
            for (x, want) in [(a.bear, "Grizzly Bears@0 -> B0"), (c, "Hill Giant@0 -> B1")] {
                for at_end in [false, true] {
                    let t = &mut fork(if at_end { &f } else { t });
                    if at_end {
                        trigger_at(t, P0, Step::End, 1);
                        tap(t, a.land);
                        tap(t, a.ring);
                    }
                    aim(t, x);
                    res1_may(t, true, &["2x Plains@0 tapped"]);
                    stacked(t, 1, "P0 paid");
                    offered(t, &objs(&[a.bear, c]));
                    res(t, &[want]);
                    assert!(t.g.current(x) != x && plain(t, x), "a new object");
                }
            }
            assert!(t.on_battlefield(b.bear));
        }),
        // "When this creature enters, exile target artifact or creature an opponent controls
        // with mana value 3 or less until this creature leaves the battlefield."
        ("Annex Sentry", |t, n| {
            cr!("610.3", "610.3b", "610.3c");
            zoo(t, P0);
            let b = zoo(t, P1);
            // P1 controls P0's Armodon.
            let d = t.battlefield(P0, "Trained Armodon");
            give(t, d, P1);
            t.battlefield(P1, "Hill Giant");
            // (Artifacts: a tapped and an untapped one.)
            let stone = t.battlefield(P1, "Mind Stone");
            let c = came_at(t, n, &[obj(d)]);
            offered(t, &objs(&[b.bear, b.ring, stone, d]));
            let mut f = fork(t);
            res(t, &["Trained Armodon@1 -> X"]);
            fresh(t);
            leaves(t, c, &["Trained Armodon@X -> B0"]);
            // It left first.
            vanish(&mut f, c);
            res(&mut f, &[]);
        }),
        // "When Victor Mancha enters, exile target card from your graveyard. You may play it for
        // as long as you control Victor Mancha."
        ("Victor Mancha, Runaway", |t, n| {
            cr!("611.2b", "601.3");
            let (a, _) = (yard(t, P0), yard(t, P1));
            // A creature card: in P0's own turn, for its mana cost.
            let f = &mut fork(t);
            let c = came_at(f, n, &[obj(a.giant)]);
            res(f, &["Hill Giant@G0 -> X"]);
            assert!(!playable(f, P0, a.giant), "in P1's turn");
            next_main(f, P0);
            costs(
                f,
                P0,
                a.giant,
                &[ManaType::C, ManaType::C, ManaType::C, ManaType::R],
            );
            vanish(f, c);
            assert!(!playable(f, P0, a.giant));
            let c = came_at(t, n, &[obj(a.shock)]);
            offered(t, &a.all());
            {
                // P1's card, which P0 controls.
                let f = &mut fork(t);
                f.g.obj_mut(c).owner = P1;
                res(f, &["Shock@G0 -> X"]);
                assert!(playable(f, P0, a.shock) && !playable(f, P1, a.shock));
            }
            res(t, &["Shock@G0 -> X"]);
            assert!(playable(t, P0, a.shock) && !playable(t, P1, a.shock));
            costs(t, P0, a.shock, &[ManaType::R]);
            assert!(!playable(t, P0, a.ring));
            next_main(t, P0);
            next_main(t, P0);
            assert!(playable(t, P0, a.shock));
            {
                // Cast from there it goes to the graveyard.
                let f = &mut fork(t);
                f.lands(P0, "Mountain", 1);
                let shock = f.g.current(a.shock);
                cast_card_as(f, P0, shock, CastMethod::Normal, &[pl(P1)], 0);
                f.resolve();
                assert_eq!(f.zone(a.shock), Zone::Graveyard(P0));
            }
            let mut f = fork(t);
            give(&mut f, c, P1);
            assert!(!playable(&f, P0, a.shock) && !playable(&f, P1, a.shock));
            vanish(t, c);
            assert!(!playable(t, P0, a.shock));
            // A land card.
            let c = came_at(t, n, &[obj(a.land)]);
            res(t, &["Forest@G0 -> X"]);
            assert!(!playable_as_is(t, P0, a.land), "in P1's turn");
            next_main(t, P0);
            assert!(playable_as_is(t, P0, a.land));
            {
                let f = &mut fork(t);
                let land = f.g.current(a.land);
                f.g.perform_action(P0, Action::PlayLand { card: land })
                    .expect("P0 plays it");
                f.settle();
                assert!(f.on_battlefield(a.land) && !tapped(f, a.land));
                let other = f.hand(P0, "Forest");
                assert!(!playable_as_is(f, P0, other), "the land of this turn");
            }
            vanish(t, c);
            assert!(!playable_as_is(t, P0, a.land));
        }),
        // "When this enchantment enters, exile target nonland permanent an opponent controls and
        // all other nonland permanents your opponents control with the same name as that
        // permanent until this enchantment leaves the battlefield."
        ("Banishment", |_, n| {
            cr!("610.3", "201.2a");
            let t = &mut TestGame::new(3);
            zoo(t, P0);
            let (b, c) = (zoo(t, P1), zoo(t, P2));
            let extra = t.battlefield(P1, "Grizzly Bears");
            tap(t, extra);
            // "Enchanted permanent is a colorless Forest land": still called Grizzly Bears.
            let land = t.battlefield(P2, "Grizzly Bears");
            let song = t.battlefield(P0, "Song of the Dryads");
            attach(t, song, land);
            let e = came_at(t, n, &[obj(b.bear)]);
            let of = |z: &Zoo| vec![z.bear, z.ring, z.seal, z.jace];
            offered(t, &objs(&[of(&b), of(&c), vec![extra]].concat()));
            let mut f = fork(t);
            let mut g = fork(t);
            let gone = ["2x Grizzly Bears@1 -> X", "Grizzly Bears@2 -> X"];
            tokens_alike(t, &gone);
            res(t, &gone);
            fresh(t);
            leaves(t, e, &["2x Grizzly Bears@X -> B1", "Grizzly Bears@X -> B2"]);
            vanish(&mut f, e);
            res(&mut f, &[]);
            // The target is gone.
            vanish(&mut g, b.bear);
            res(&mut g, &[]);
        }),
        // "When this creature enters, exile up to one other target creature or artifact you
        // control. Return it to the battlefield under its owner's control at the beginning of
        // the next end step."
        ("Guardian of Ghirapur", |t, n| {
            cr!("603.7b", "400.7");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let c = came_at(t, n, &[obj(g)]);
            offered_n(t, (0, 1), &objs(&[a.bear, a.ring, g]));
            res(t, &["Hill Giant@0 -> X"]);
            // (In P1's turn.)
            until_end_of(t, P1, &["Hill Giant@X -> B1"]);
            vanish(t, c);
            let c = came_at(t, n, &[obj(a.ring)]);
            res(t, &["Sol Ring@0 -> X"]);
            // It returns though the Guardian has left.
            vanish(t, c);
            until_end_of(t, P0, &["Sol Ring@X -> B0"]);
            t.answer_targets(P0, &[]);
            came(t, n);
            res(t, &[]);
        }),
        // "Enchant creature you control. When this Aura enters, exile up to one target creature
        // other than enchanted creature until this Aura leaves the battlefield. Enchanted
        // creature becomes a copy of that creature until this Aura leaves the battlefield."
        ("Secret Invasion", |t, n| {
            cr!("610.3", "707.2");
            let (a, b) = (zoo(t, P0), zoo(t, P1));
            let d = t.battlefield(P1, "Serra Angel");
            let own = t.battlefield(P0, "Hill Giant");
            enters_with(t, n, a.bear, &[]);
            offered_n(t, (0, 1), &objs(&[b.bear, d, own]));
            res_here(t, &[]);
            assert_eq!(t.obj_now(a.bear).chars.name, "Grizzly Bears");
            let e = enters_with(t, n, a.bear, &[obj(d)]);
            let mut f = fork(t);
            let want = [
                "Serra Angel@1 -> X",
                "Grizzly Bears@0 4/4",
                "Grizzly Bears@0 +flying",
                "Grizzly Bears@0 +vigilance",
            ];
            res_here(t, &want);
            assert_eq!(t.obj_now(a.bear).chars.name, "Serra Angel");
            fresh(t);
            assert_eq!(t.pt(a.bear), (4, 4));
            // Another player controls both from now on: the Aura is still there.
            {
                let mut f = fork(t);
                for i in [a.bear, e] {
                    let o = f.g.obj_mut(i);
                    (o.controller, o.base_controller) = (P1, P1);
                }
                f.g.dirty = true;
                fresh(&mut f);
                assert_eq!((f.zone(d), f.pt(a.bear)), (Zone::Exile, (4, 4)));
                assert!(f.on_battlefield(e));
            }
            leaves(
                t,
                e,
                &[
                    "Serra Angel@X -> B1",
                    "Serra Angel@0 2/2",
                    "Serra Angel@0 -flying",
                    "Serra Angel@0 -vigilance",
                    "Serra Angel@0 -ward",
                ],
            );
            assert_eq!(t.obj_now(a.bear).chars.name, "Grizzly Bears");
            // The Aura left first.
            vanish(&mut f, e);
            res(&mut f, &[]);
            assert_eq!(f.obj_now(a.bear).chars.name, "Grizzly Bears");
        }),
        // "When this creature enters, exile up to one target non-Warrior creature you control,
        // then return it to the battlefield under its owner's control."
        ("Icewind Stalwart", |t, n| {
            cr!("400.7", "111.7");
            ruling!("Icewind Stalwart", "If a token is exiled this way, it will cease to exist and won't return to the battlefield.");
            ruling!("Icewind Stalwart", "Auras attached to the exiled creature will be put into their owners' graveyards. Any Equipment will become unattached and remain on the battlefield. Any counters on the exiled creature will cease to exist.");
            let (a, _) = (zoo(t, P0), zoo(t, P1));
            t.battlefield(P0, "Goblin Piker");
            let g = t.battlefield(P1, "Hill Giant");
            give(t, g, P0);
            let k = token(t, P0);
            t.g.add_counters(obj(g), "+1/+1", 2, None);
            let e = t.battlefield(P0, "Leonin Scimitar");
            let h = t.battlefield(P0, "Holy Strength");
            attach(t, e, g);
            attach(t, h, g);
            came_at(t, n, &[obj(g)]);
            offered_n(t, (0, 1), &objs(&[a.bear, g, k]));
            res(
                t,
                &[
                    "Hill Giant@0 -> B1",
                    "Holy Strength@0 -> G0",
                    "Leonin Scimitar@0 off",
                ],
            );
            came_at(t, n, &[obj(k)]);
            res(t, &["Soldier Token@0 -> gone"]);
            t.answer_targets(P0, &[]);
            came(t, n);
            res(t, &[]);
        }),
        // "When this creature enters, put target creature card from an opponent's graveyard onto
        // the battlefield under your control. It gains haste. At the beginning of your next end
        // step, exile it."
        ("Puppeteer Clique", |_, n| {
            cr!("603.7b", "603.7c", "702.10b");
            let t = &mut TestGame::new(3);
            yard(t, P0);
            let (b, c) = (yard(t, P1), yard(t, P2));
            let wurm = t.graveyard(P2, "Craw Wurm");
            // (In P1's turn.)
            let q = came_at(t, n, &[obj(c.giant)]);
            offered(t, &objs(&[b.giant, c.giant, wurm]));
            res(t, &["Hill Giant@G2 -> B0"]);
            assert!(kw(t, c.giant, K::Haste));
            quiet(t, P1, Step::End);
            quiet(t, P2, Step::End);
            next_main(t, P0);
            vanish(t, q);
            assert!(kw(t, c.giant, K::Haste));
            hasty_and_exiled_only_there(t, q, c.giant);
            until_end_of(t, P0, &["Hill Giant@0 -> X"]);
        }),
    ]);
}
